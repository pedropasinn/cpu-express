//! Superfície de pixels virtuais, com texto e sprites. Nada aqui conhece Wayland.
use crate::theme::{Rgb, Theme, mix};

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Rgb>,
    clip: (i32, i32, i32, i32),
    off: (i32, i32),
}

pub const CHAR_W: i32 = 6;
pub const LINE_H: i32 = 10;

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        let (w, h) = (w.max(1), h.max(1));
        Self {
            w,
            h,
            px: vec![0; (w * h) as usize],
            clip: (0, 0, w, h),
            off: (0, 0),
        }
    }

    /// Restringe e desloca o desenho a uma janela; `f` usa coordenadas locais.
    pub fn window(&mut self, x: i32, y: i32, w: i32, h: i32, f: impl FnOnce(&mut Self)) {
        let old = (self.clip, self.off);
        let (ax, ay) = (x + self.off.0, y + self.off.1);
        self.clip = (
            old.0.0.max(ax),
            old.0.1.max(ay),
            old.0.2.min(ax + w),
            old.0.3.min(ay + h),
        );
        self.off = (ax, ay);
        f(self);
        (self.clip, self.off) = old;
    }

    pub fn shift(&mut self, dx: i32, dy: i32) {
        self.off.0 += dx;
        self.off.1 += dy;
    }

    #[inline]
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x + self.off.0, y + self.off.1);
        let c = self.clip;
        (x >= c.0 && y >= c.1 && x < c.2 && y < c.3).then(|| (y * self.w + x) as usize)
    }

    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if let Some(i) = self.at(x, y) {
            self.px[i] = c;
        }
    }

    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, c: Rgb, t: f32) {
        if let Some(i) = self.at(x, y) {
            self.px[i] = mix(self.px[i], c, t);
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        let (x0, y0) = (
            (x + self.off.0).max(self.clip.0),
            (y + self.off.1).max(self.clip.1),
        );
        let x1 = (x + w + self.off.0).min(self.clip.2);
        let y1 = (y + h + self.off.1).min(self.clip.3);
        for yy in y0..y1 {
            if x1 > x0 {
                let row = (yy * self.w) as usize;
                self.px[row + x0 as usize..row + x1 as usize].fill(c);
            }
        }
    }

    pub fn shade(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, t: f32) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.blend(xx, yy, c, t);
            }
        }
    }

    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w - 1, y, 1, h, c);
    }

    pub fn disc(&mut self, cx: i32, cy: i32, r: i32, c: Rgb) {
        for y in -r..=r {
            for x in -r..=r {
                if x * x + y * y <= r * r + r / 2 {
                    self.set(cx + x, cy + y, c);
                }
            }
        }
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            self.set(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, c);
        }
    }

    /// Linhas de caracteres; espaço e `.` são transparentes. `flash` clareia o sprite inteiro.
    #[allow(clippy::too_many_arguments)]
    pub fn sprite(
        &mut self,
        art: &[&str],
        x: i32,
        y: i32,
        t: &Theme,
        main: Rgb,
        flip: bool,
        tint: Option<(Rgb, f32)>,
    ) {
        for (j, row) in art.iter().enumerate() {
            let n = row.len() as i32;
            for (i, ch) in row.bytes().enumerate() {
                if let Some(mut c) = t.ink_of(ch, main) {
                    if let Some((tc, k)) = tint {
                        c = mix(c, tc, k);
                    }
                    let xx = if flip { n - 1 - i as i32 } else { i as i32 };
                    self.set(x + xx, y + j as i32, c);
                }
            }
        }
    }

    // ---- texto ----------------------------------------------------------

    pub fn text(&mut self, x: i32, y: i32, s: &str, c: Rgb) -> i32 {
        let mut cx = x;
        for ch in s.chars() {
            self.glyph(cx, y, ch, c, 1);
            cx += CHAR_W;
        }
        cx
    }

    pub fn text_big(&mut self, x: i32, y: i32, s: &str, c: Rgb, k: i32) {
        for (i, ch) in s.chars().enumerate() {
            self.glyph(x + i as i32 * CHAR_W * k, y, ch, c, k);
        }
    }

    pub fn text_right(&mut self, x: i32, y: i32, s: &str, c: Rgb) {
        self.text(x - width(s), y, s, c);
    }

    pub fn text_center(&mut self, x: i32, y: i32, s: &str, c: Rgb) {
        self.text(x - width(s) / 2, y, s, c);
    }

    /// Texto com contorno, legível sobre o cenário.
    pub fn text_outline(&mut self, x: i32, y: i32, s: &str, c: Rgb, ink: Rgb) {
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            self.text(x + dx, y + dy, s, ink);
        }
        self.text(x, y, s, c);
    }

    /// Etiqueta escura translúcida: legível sobre qualquer paisagem.
    pub fn tag(&mut self, x: i32, y: i32, s: &str, c: Rgb, ink: Rgb) {
        self.shade(x - 3, y - 2, width(s) + 5, 11, ink, 0.68);
        self.text(x, y, s, c);
    }

    /// Quebra por palavras; devolve quantas linhas usou.
    pub fn paragraph(&mut self, x: i32, y: i32, w: i32, s: &str, c: Rgb) -> i32 {
        let lines = wrap(s, (w / CHAR_W).max(1) as usize);
        for (i, l) in lines.iter().enumerate() {
            self.text(x, y + i as i32 * LINE_H, l, c);
        }
        lines.len() as i32
    }

    fn glyph(&mut self, x: i32, y: i32, ch: char, c: Rgb, k: i32) {
        let (base, mark) = decompose(ch);
        let cols = match symbol(base) {
            Some(cols) => cols,
            None => {
                let i = (base as u32).wrapping_sub(32) as usize;
                *FONT.get(i).unwrap_or(&FONT[('?' as usize) - 32])
            }
        };
        // Maiúsculas ocupam a altura toda; o acento sobe um pouco mais.
        let upper = base.is_ascii_uppercase();
        for (i, col) in cols.iter().enumerate() {
            for j in 0..8 {
                if col >> j & 1 == 1 {
                    self.rect(x + i as i32 * k, y + j * k, k, k, c);
                }
            }
        }
        let top = if upper { -2 } else { 0 };
        let dots: &[(i32, i32)] = match mark {
            Mark::None => &[],
            Mark::Acute => &[(3, 0), (2, 1)],
            Mark::Grave => &[(1, 0), (2, 1)],
            Mark::Trema => &[(1, 1), (3, 1)],
            Mark::Circ => &[(2, 0), (1, 1), (3, 1)],
            Mark::Caron => &[(1, 0), (3, 0), (2, 1)],
            Mark::Comma => &[(2, 8), (1, 9)],
            Mark::Slash => &[(1, 5), (2, 4), (3, 3)],
            Mark::Ring => &[(2, -1), (1, 0), (3, 0), (2, 1)],
            Mark::Tilde => &[(1, 0), (2, 0), (4, 0), (0, 1), (3, 1)],
            Mark::Cedilla => &[(2, 7), (1, 8)],
        };
        for (dx, dy) in dots {
            let dy = if matches!(mark, Mark::Cedilla | Mark::Comma | Mark::Slash) { *dy } else { dy + top };
            self.rect(x + dx * k, y + dy * k, k, k, c);
        }
    }
}

pub fn width(s: &str) -> i32 {
    s.chars().count() as i32 * CHAR_W
}

pub fn wrap(s: &str, cols: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        let n = word.chars().count();
        if !line.is_empty() && line.chars().count() + 1 + n > cols {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

pub fn clip_text(s: &str, cols: usize) -> String {
    if s.chars().count() <= cols {
        s.to_string()
    } else {
        s.chars()
            .take(cols.saturating_sub(1))
            .chain(['~'])
            .collect()
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Mark {
    None,
    Acute,
    Grave,
    Circ,
    Trema,
    Ring,
    Caron,
    Comma,
    Slash,
    Tilde,
    Cedilla,
}

fn decompose(ch: char) -> (char, Mark) {
    let table = [
        ("áéíóúÁÉÍÓÚ", "aeiouAEIOU", Mark::Acute),
        ("àèìòùÀÈÌÒÙ", "aeiouAEIOU", Mark::Grave),
        ("âêîôûÂÊÎÔÛ", "aeiouAEIOU", Mark::Circ),
        ("äëïöüÄËÏÖÜ", "aeiouAEIOU", Mark::Trema),
        ("ćńśźýĆŃŚŹÝ", "cnszyCNSZY", Mark::Acute),
        ("čšžřěňČŠŽŘĚŇ", "cszrenCSZREN", Mark::Caron),
        ("șțȘȚ", "stST", Mark::Comma),
        ("łŁøØ", "lLoO", Mark::Slash),
        ("åÅ", "aA", Mark::Ring),
        ("ãõñÃÕÑ", "aonAON", Mark::Tilde),
        ("çÇ", "cC", Mark::Cedilla),
    ];
    for (from, to, mark) in table {
        if let Some(i) = from.chars().position(|c| c == ch) {
            let base = to.chars().nth(i).unwrap_or('?');
            // "í" perde o pingo.
            return (if base == 'i' { 'ı' } else { base }, mark);
        }
    }
    (ch, Mark::None)
}

/// Ícones de uma célula usados na interface.
fn symbol(ch: char) -> Option<[u8; 5]> {
    Some(match ch {
        'ı' => [0x00, 0x44, 0x7C, 0x40, 0x00],
        '♥' => [0x0E, 0x1F, 0x3E, 0x1F, 0x0E],
        '◆' => [0x08, 0x1C, 0x3E, 0x1C, 0x08],
        '●' => [0x1C, 0x3E, 0x3E, 0x3E, 0x1C],
        '○' => [0x1C, 0x22, 0x22, 0x22, 0x1C],
        '★' => [0x24, 0x3C, 0x1F, 0x3C, 0x24],
        '▸' => [0x00, 0x7F, 0x3E, 0x1C, 0x08],
        '←' => [0x08, 0x1C, 0x2A, 0x08, 0x08],
        '→' => [0x08, 0x08, 0x2A, 0x1C, 0x08],
        '↑' => [0x04, 0x02, 0x7F, 0x02, 0x04],
        '↓' => [0x10, 0x20, 0x7F, 0x20, 0x10],
        '█' => [0x7F, 0x7F, 0x7F, 0x7F, 0x7F],
        '·' => [0x00, 0x00, 0x08, 0x00, 0x00],
        '—' => [0x08, 0x08, 0x08, 0x08, 0x08],
        '✓' => [0x10, 0x20, 0x10, 0x08, 0x04],
        '✗' => [0x22, 0x14, 0x08, 0x14, 0x22],
        '⛨' => [0x1F, 0x3F, 0x7F, 0x3F, 0x1F],
        _ => return None,
    })
}

/// Fonte 5x7 clássica, uma coluna por byte, bit 0 no topo. ASCII 32..=126.
#[rustfmt::skip]
static FONT: [[u8; 5]; 95] = [
    [0,0,0,0,0],[0,0,0x5F,0,0],[0,7,0,7,0],[0x14,0x7F,0x14,0x7F,0x14],[0x24,0x2A,0x7F,0x2A,0x12],
    [0x23,0x13,8,0x64,0x62],[0x36,0x49,0x56,0x20,0x50],[0,8,7,3,0],[0,0x1C,0x22,0x41,0],[0,0x41,0x22,0x1C,0],
    [0x2A,0x1C,0x7F,0x1C,0x2A],[8,8,0x3E,8,8],[0,0x80,0x70,0x30,0],[8,8,8,8,8],[0,0,0x60,0x60,0],
    [0x20,0x10,8,4,2],[0x3E,0x51,0x49,0x45,0x3E],[0,0x42,0x7F,0x40,0],[0x72,0x49,0x49,0x49,0x46],[0x21,0x41,0x49,0x4D,0x33],
    [0x18,0x14,0x12,0x7F,0x10],[0x27,0x45,0x45,0x45,0x39],[0x3C,0x4A,0x49,0x49,0x31],[0x41,0x21,0x11,9,7],[0x36,0x49,0x49,0x49,0x36],
    [0x46,0x49,0x49,0x29,0x1E],[0,0,0x14,0,0],[0,0x40,0x34,0,0],[0,8,0x14,0x22,0x41],[0x14,0x14,0x14,0x14,0x14],
    [0,0x41,0x22,0x14,8],[2,1,0x59,9,6],[0x3E,0x41,0x5D,0x59,0x4E],[0x7C,0x12,0x11,0x12,0x7C],[0x7F,0x49,0x49,0x49,0x36],
    [0x3E,0x41,0x41,0x41,0x22],[0x7F,0x41,0x41,0x41,0x3E],[0x7F,0x49,0x49,0x49,0x41],[0x7F,9,9,9,1],[0x3E,0x41,0x41,0x51,0x73],
    [0x7F,8,8,8,0x7F],[0,0x41,0x7F,0x41,0],[0x20,0x40,0x41,0x3F,1],[0x7F,8,0x14,0x22,0x41],[0x7F,0x40,0x40,0x40,0x40],
    [0x7F,2,0x1C,2,0x7F],[0x7F,4,8,0x10,0x7F],[0x3E,0x41,0x41,0x41,0x3E],[0x7F,9,9,9,6],[0x3E,0x41,0x51,0x21,0x5E],
    [0x7F,9,0x19,0x29,0x46],[0x26,0x49,0x49,0x49,0x32],[3,1,0x7F,1,3],[0x3F,0x40,0x40,0x40,0x3F],[0x1F,0x20,0x40,0x20,0x1F],
    [0x3F,0x40,0x38,0x40,0x3F],[0x63,0x14,8,0x14,0x63],[3,4,0x78,4,3],[0x61,0x59,0x49,0x4D,0x43],[0,0x7F,0x41,0x41,0x41],
    [2,4,8,0x10,0x20],[0,0x41,0x41,0x41,0x7F],[4,2,1,2,4],[0x40,0x40,0x40,0x40,0x40],[0,3,7,8,0],
    [0x20,0x54,0x54,0x78,0x40],[0x7F,0x28,0x44,0x44,0x38],[0x38,0x44,0x44,0x44,0x28],[0x38,0x44,0x44,0x28,0x7F],[0x38,0x54,0x54,0x54,0x18],
    [0,8,0x7E,9,2],[0x18,0xA4,0xA4,0x9C,0x78],[0x7F,8,4,4,0x78],[0,0x44,0x7D,0x40,0],[0x20,0x40,0x40,0x3D,0],
    [0x7F,0x10,0x28,0x44,0],[0,0x41,0x7F,0x40,0],[0x7C,4,0x78,4,0x78],[0x7C,8,4,4,0x78],[0x38,0x44,0x44,0x44,0x38],
    [0xFC,0x18,0x24,0x24,0x18],[0x18,0x24,0x24,0x18,0xFC],[0x7C,8,4,4,8],[0x48,0x54,0x54,0x54,0x24],[4,4,0x3F,0x44,0x24],
    [0x3C,0x40,0x40,0x20,0x7C],[0x1C,0x20,0x40,0x20,0x1C],[0x3C,0x40,0x30,0x40,0x3C],[0x44,0x28,0x10,0x28,0x44],[0x4C,0x90,0x90,0x90,0x7C],
    [0x44,0x64,0x54,0x4C,0x44],[0,8,0x36,0x41,0],[0,0,0x7F,0,0],[0,0x41,0x36,8,0],[2,1,2,4,2],
];
