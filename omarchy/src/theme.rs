//! O tema ativo do Omarchy vira a paleta do mundo.
use crate::content::Hue;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub type Rgb = u32;

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = (t.clamp(0.0, 1.0) * 256.0) as u32;
    let ch = |s: u32| ((((a >> s) & 255) * (256 - t) + ((b >> s) & 255) * t) >> 8) << s;
    ch(16) | ch(8) | ch(0)
}

pub fn luma(c: Rgb) -> f32 {
    let f = |s: u32| ((c >> s) & 255) as f32 / 255.0;
    0.3 * f(16) + 0.59 * f(8) + 0.11 * f(0)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub bg: Rgb,
    pub fg: Rgb,
    pub accent: Rgb,
    pub muted: Rgb,
    pub red: Rgb,
    pub orange: Rgb,
    pub yellow: Rgb,
    pub green: Rgb,
    pub cyan: Rgb,
    pub blue: Rgb,
    pub magenta: Rgb,
    pub brown: Rgb,
    pub light: bool,
    // Derivados
    /// Contorno dos sprites: sempre escuro, em qualquer tema.
    pub ink: Rgb,
    /// Fundo elevado para cartões e seleção.
    pub panel: Rgb,
    pub lifted: Rgb,
    pub white: Rgb,
    pub steel: [Rgb; 3],
}

impl Default for Theme {
    /// Tokyo Night, o padrão do Omarchy.
    fn default() -> Self {
        Self::parse("background = \"#1a1b26\"\nforeground = \"#a9b1d6\"\naccent = \"#7aa2f7\"\nmuted = \"#414868\"\nred = \"#f7768e\"\nyellow = \"#e0af68\"\norange = \"#eb927b\"\ngreen = \"#9ece6a\"\ncyan = \"#449dab\"\nblue = \"#7aa2f7\"\nmagenta = \"#ad8ee6\"\nbrown = \"#75493d\"\n")
            .expect("tema embutido válido")
    }
}

fn parse_hex(v: &str) -> Option<Rgb> {
    let v = v.trim().trim_matches(['"', '\'']);
    let v = v.strip_prefix('#').or_else(|| v.strip_prefix("0x"))?;
    let v = v.get(..6)?;
    u32::from_str_radix(v, 16).ok()
}

/// Lê `chave = "valor"`, prefixando a seção quando houver.
pub fn flat_toml(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut section = String::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.split(']').next()) {
            section = format!("{}.", name.trim());
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let v = v.trim();
        // Comentário no fim da linha só vale fora de aspas.
        let v = match v.chars().next() {
            Some(q @ ('"' | '\'')) => v[1..].split(q).next().unwrap_or(""),
            _ => v.split('#').next().unwrap_or("").trim(),
        };
        out.insert(
            format!("{section}{}", k.trim().trim_matches('"')),
            v.to_string(),
        );
    }
    out
}

impl Theme {
    /// Aceita `colors.toml` do Omarchy 4 (nomes), do Omarchy 3 (`color0..15`) e `alacritty.toml`.
    pub fn parse(text: &str) -> Option<Self> {
        let map = flat_toml(text);
        let get = |keys: &[&str]| {
            keys.iter()
                .find_map(|k| map.get(*k).and_then(|v| parse_hex(v)))
        };
        let bg = get(&["background", "colors.primary.background"])?;
        let fg = get(&["foreground", "colors.primary.foreground"])?;
        let light = luma(bg) > luma(fg);
        let mid = mix(bg, fg, 0.35);
        let red = get(&["red", "color1", "colors.normal.red"]).unwrap_or(mid);
        let yellow = get(&["yellow", "color3", "colors.normal.yellow"]).unwrap_or(mid);
        let green = get(&["green", "color2", "colors.normal.green"]).unwrap_or(mid);
        let blue = get(&["blue", "color4", "colors.normal.blue"]).unwrap_or(mid);
        let magenta = get(&["magenta", "color5", "colors.normal.magenta"]).unwrap_or(mid);
        let cyan = get(&["cyan", "color6", "colors.normal.cyan"]).unwrap_or(mid);
        let orange = get(&["orange"]).unwrap_or_else(|| mix(red, yellow, 0.5));
        let black = if light {
            mix(fg, 0x000000, 0.45)
        } else {
            mix(bg, 0x000000, 0.45)
        };
        let brown = get(&["brown"]).unwrap_or_else(|| mix(orange, black, 0.5));
        let bright = if light { bg } else { fg };
        let white = mix(bright, 0xffffff, 0.45);
        Some(Self {
            bg,
            fg,
            accent: get(&["accent"]).unwrap_or(blue),
            muted: get(&["muted", "color8", "colors.bright.black"]).unwrap_or(mid),
            red,
            orange,
            yellow,
            green,
            cyan,
            blue,
            magenta,
            brown,
            light,
            ink: black,
            panel: mix(bg, fg, 0.06),
            lifted: mix(bg, fg, 0.15),
            white,
            steel: [
                mix(black, white, 0.28),
                mix(black, white, 0.48),
                mix(black, white, 0.7),
            ],
        })
    }

    pub fn hue(&self, h: Hue) -> Rgb {
        match h {
            Hue::Red => self.red,
            Hue::Orange => self.orange,
            Hue::Yellow => self.yellow,
            Hue::Green => self.green,
            Hue::Cyan => self.cyan,
            Hue::Blue => self.blue,
            Hue::Magenta => self.magenta,
            Hue::Brown => self.brown,
        }
    }

    pub fn dim(&self, c: Rgb) -> Rgb {
        mix(c, self.ink, 0.42)
    }

    /// Cor de um caractere de sprite. Minúscula é a sombra da maiúscula.
    /// `A`/`a` é a cor principal do objeto desenhado.
    pub fn ink_of(&self, ch: u8, main: Rgb) -> Option<Rgb> {
        Some(match ch {
            b'k' => self.ink,
            b'd' => self.steel[0],
            b'm' => self.steel[1],
            b'l' => self.steel[2],
            b'w' => self.white,
            b'A' => main,
            b'a' => self.dim(main),
            b'R' => self.red,
            b'r' => self.dim(self.red),
            b'O' => self.orange,
            b'o' => self.dim(self.orange),
            b'Y' => self.yellow,
            b'y' => self.dim(self.yellow),
            b'G' => self.green,
            b'g' => self.dim(self.green),
            b'C' => self.cyan,
            b'c' => self.dim(self.cyan),
            b'B' => self.blue,
            b'b' => self.dim(self.blue),
            b'P' => self.magenta,
            b'p' => self.dim(self.magenta),
            b'N' => self.brown,
            b'n' => self.dim(self.brown),
            b'*' => mix(self.yellow, 0xffffff, 0.35),
            _ => return None,
        })
    }
}

/// Procura o tema ativo e percebe quando ele muda.
pub struct Watcher {
    home: PathBuf,
    seen: Option<(PathBuf, SystemTime, u64)>,
}

impl Watcher {
    pub fn new() -> Self {
        Self::at(PathBuf::from(std::env::var_os("HOME").unwrap_or_default()))
    }

    pub fn at(home: PathBuf) -> Self {
        Self { home, seen: None }
    }

    fn candidates(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        // Omarchy 4 guarda o tema ativo em estado; o 3 guardava na configuração.
        for dir in [
            ".local/state/omarchy/current/theme",
            ".config/omarchy/current/theme",
        ] {
            for file in ["colors.toml", "alacritty.toml"] {
                out.push(self.home.join(dir).join(file));
            }
        }
        out
    }

    /// Devolve um tema novo se o arquivo ativo mudou desde a última consulta.
    pub fn poll(&mut self) -> Option<Theme> {
        for path in self.candidates() {
            let Some(stamp) = stamp(&path) else { continue };
            if self.seen.as_ref() == Some(&stamp) {
                return None;
            }
            let theme = std::fs::read_to_string(&path)
                .ok()
                .and_then(|t| Theme::parse(&t));
            if theme.is_some() {
                self.seen = Some(stamp);
                return theme;
            }
        }
        None
    }

    pub fn forget(&mut self) {
        self.seen = None;
    }
}

impl Default for Watcher {
    fn default() -> Self {
        Self::new()
    }
}

fn stamp(path: &Path) -> Option<(PathBuf, SystemTime, u64)> {
    let real = path.canonicalize().ok()?;
    let meta = real.metadata().ok()?;
    Some((real, meta.modified().ok()?, meta.len()))
}
