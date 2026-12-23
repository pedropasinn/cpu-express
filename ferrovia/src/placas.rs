//! Uma placa para cada cidade: forma, material, letra e emblema próprios.
use crate::epoca::Epoca;
use crate::linha::Estacao;
use crate::paisagem::Tela;
use cpu_express::art::Weather;
use cpu_express::canvas::{Canvas, width};
use cpu_express::theme::{Rgb, mix};

pub const ALTURA: i32 = 15;

pub struct Placa {
    pub forma: Forma,
    pub fundo: Rgb,
    pub borda: Rgb,
    pub letra: Rgb,
    /// Sombra da letra, um pixel abaixo.
    pub sulco: Option<Rgb>,
    /// As três fitas da forma `bandeira`.
    pub fitas: Option<[Rgb; 3]>,
    pub emblema: [&'static str; 9],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Forma {
    Petitpave,
    Tijolo,
    Lambrequim,
    Tora,
    Fio,
    Cascata,
    Rebites,
    Montanha,
    Trama,
    Barco,
    Azulejo,
    Tabuas,
    Bandeira,
    Cordame,
    Lisa,
    Esmalte,
    Neon,
    Ferro,
    Neve,
    Estrela,
}

impl Forma {
    pub fn de_nome(s: &str) -> Option<Self> {
        use Forma::*;
        Some(match s {
            "petitpave" => Petitpave,
            "tijolo" => Tijolo,
            "lambrequim" => Lambrequim,
            "tora" => Tora,
            "fio" => Fio,
            "cascata" => Cascata,
            "rebites" => Rebites,
            "montanha" => Montanha,
            "trama" => Trama,
            "barco" => Barco,
            "azulejo" => Azulejo,
            "tabuas" => Tabuas,
            "bandeira" => Bandeira,
            "cordame" => Cordame,
            "lisa" => Lisa,
            "esmalte" => Esmalte,
            "neon" => Neon,
            "ferro" => Ferro,
            "neve" => Neve,
            "estrela" => Estrela,
            _ => return None,
        })
    }
    fn madeira(self) -> bool {
        matches!(self, Self::Lambrequim | Self::Tora | Self::Barco | Self::Tabuas)
    }
}

fn tinta(ch: u8) -> Option<Rgb> {
    Some(match ch {
        b'W' => 0xffffff,
        b'K' => 0x1c2428,
        b'N' => 0x7a4c2c,
        b'O' => 0xe09a48,
        b'G' => 0x5a9c54,
        b'B' => 0x2f74b8,
        b'b' => 0x9cd4ec,
        b'C' => 0xa8b0b0,
        b'Y' => 0xf0c44c,
        b'R' => 0xd84c34,
        b'P' => 0x7c3a78,
        b'p' => 0xb478b0,
        _ => return None,
    })
}

fn nome(e: &Estacao) -> String {
    e.nome.to_uppercase()
}

pub fn largura(e: &Estacao) -> i32 {
    // A bandeira na ponta pede espaço.
    width(&nome(e)) + if e.placa.forma == Forma::Bandeira { 31 } else { 22 }
}

pub fn largura_no_ano(e: &Estacao, ano: Epoca) -> i32 {
    if ano == Epoca::Hoje { largura(e) } else { width(&nome_antigo(e, ano)) + 14 }
}

pub fn letras(t: &mut Tela, x: i32, y: i32, s: &str, c: Rgb) {
    let mut papel = Canvas::new(width(s) + 8, 16);
    papel.text(4, 4, s, 1);
    for (i, p) in papel.px.iter().enumerate() {
        if *p == 1 {
            t.cru(x - 4 + i as i32 % papel.w, y - 4 + i as i32 / papel.w, c);
        }
    }
}

/// Só a chapa. `x`,`y` é o canto de cima à esquerda.
pub fn chapa(t: &mut Tela, x: i32, y: i32, e: &Estacao) {
    let p = &e.placa;
    let (w, h) = (largura(e), ALTURA);
    let claro = mix(p.borda, 0xffffff, 0.35);
    let escuro = mix(p.borda, 0x10181c, 0.4);
    t.r(x, y, w, h, p.borda);
    t.r(x, y, w, 1, claro);
    t.r(x, y + h - 1, w, 1, escuro);
    t.r(x + 2, y + 2, w - 4, h - 4, p.fundo);
    match p.forma {
        Forma::Petitpave => {
            // Ondas de petit-pavé em cima e embaixo
            for k in 0..w {
                let onda = i32::from(k % 8 < 4);
                t.r(x + k, y + onda, 1, 1, 0x20282a);
                t.r(x + k, y + h - 1 - onda, 1, 1, 0x20282a);
            }
        }
        Forma::Tijolo => {
            for k in 0..w {
                for yy in [0, h - 1] {
                    if (k + yy) % 6 == 0 {
                        t.r(x + k, y + yy, 1, 1, 0xe8d8c0);
                    }
                }
            }
            for yy in (0..h).step_by(3) {
                t.r(x, y + yy, 2, 1, 0xe8d8c0);
                t.r(x + w - 2, y + yy, 2, 1, 0xe8d8c0);
            }
        }
        Forma::Lambrequim => {
            t.r(x + w / 3, y + 2, 1, h - 4, 0xd8a848);
            t.r(x + w * 2 / 3, y + 2, 1, h - 4, 0xd8a848);
            for k in 0..w {
                t.r(x + k, y + h, 1, 1 + (k % 4).min(1) + i32::from(k % 4 == 2), 0xfaf4e2);
            }
        }
        Forma::Tora => {
            // Pontas roliças e veios da tora
            for (yy, k) in [(0, 3), (1, 1), (h - 2, 1), (h - 1, 3)] {
                t.r(x - 4 + k, y + yy, 6, 1, p.borda);
                t.r(x + w - 2, y + yy, 6 - k, 1, p.borda);
            }
            t.r(x - 4, y + 2, 4, h - 4, 0xd8a874);
            t.r(x - 3, y + 5, 2, h - 10, 0x9c6a40);
            t.r(x + w, y + 2, 4, h - 4, p.borda);
            for k in 0..w / 11 {
                t.r(x + 4 + k * 11, y + 3 + k * 5 % 9, 6, 1, 0x986438);
            }
        }
        Forma::Fio => {
            // Isoladores e o fio
            for k in [6, w - 9] {
                t.r(x + k, y - 3, 3, 3, 0x9cd0c8);
                t.r(x + k + 1, y - 4, 1, 1, 0xffffff);
            }
            t.r(x + 3, y + 3, w - 6, 1, 0xd8d6c8);
        }
        Forma::Cascata => {
            let q = (t.t * 9.0) as i32;
            for k in 0..5 {
                for yy in 0..h + 6 {
                    let c = if (yy - q + k * 3).rem_euclid(6) < 3 { 0xffffff } else { 0xb8dce8 };
                    t.mistura(x + w - 1 + k, y + yy + k / 2, c, if yy > h { 0.4 } else { 0.9 });
                }
            }
            for k in (0..w).step_by(9) {
                t.r(x + k, y, 1, 2, 0x8a948e);
                t.r(x + k + 4, y + h - 2, 1, 2, 0x8a948e);
            }
        }
        Forma::Rebites => {
            for k in [3, w / 2, w - 5] {
                for yy in [0, h - 2] {
                    t.r(x + k, y + yy, 2, 2, 0xc8d0d0);
                    t.r(x + k + 1, y + yy + 1, 1, 1, 0x2c3438);
                }
            }
        }
        Forma::Montanha => {
            for k in 0..w {
                let a = (k as f32 / w as f32 * 3.0 * std::f32::consts::PI).sin().abs();
                let b = (k as f32 / 7.0).sin().abs();
                let alto = (a * 4.0 + b * 2.0) as i32;
                t.r(x + k, y - alto, 1, alto, p.borda);
                t.r(x + k, y - alto, 1, 1, 0x9a8a80);
            }
        }
        Forma::Trama => {
            for k in (5..w - 2).step_by(5) {
                t.r(x + k, y + 2, 1, h - 4, mix(p.fundo, 0xffffff, 0.14));
            }
            for yy in [4, 9] {
                t.r(x + 2, y + yy, w - 4, 1, mix(p.fundo, 0xffffff, 0.14));
            }
        }
        Forma::Barco => {
            // Proa e popa
            for k in 0..5 {
                t.r(x - 1 - k, y + k, 1, h - k * 2 - 1, mix(p.borda, 0x3a2010, k as f32 * 0.08));
                t.r(x + w + k, y + k, 1, h - k * 2 - 1, mix(p.borda, 0x3a2010, 0.2 + k as f32 * 0.08));
            }
        }
        Forma::Azulejo => {
            for k in (0..w).step_by(4) {
                for yy in [0, h - 2] {
                    t.r(x + k, y + yy, 2, 2, 0xffffff);
                    t.r(x + k + i32::from(yy > 0), y + yy, 1, 1, 0x7c9cd8);
                }
            }
        }
        Forma::Tabuas => {
            for yy in [5, 10] {
                t.r(x, y + yy, w, 1, 0x948c78);
            }
            // Tábuas de comprimentos diferentes
            t.r(x + w, y + 1, 3, 4, p.fundo);
            t.r(x - 2, y + 6, 2, 4, p.fundo);
            t.r(x + w, y + 11, 2, 3, p.fundo);
        }
        Forma::Bandeira => {
            for (k, c) in p.fitas.unwrap_or([p.borda, 0xffffff, p.letra]).into_iter().enumerate() {
                t.r(x + w - 9 + k as i32 * 2, y - 2, 2, h + 4, c);
            }
            for k in [12, 30, 48] {
                if p.fitas.is_some() && k < w - 16 {
                    t.r(x + k, y - 1, 3, 2, 0x5a9c54);
                    t.r(x + k + 3, y - 2, 1, 1, 0x7c3a78);
                }
            }
        }
        Forma::Cordame => {
            // Cabo trançado e linha-d'água vermelha
            for k in 0..w {
                for yy in [0, h - 1] {
                    t.r(x + k, y + yy, 1, 1, if k % 3 == 0 { 0x9c7c4c } else { p.borda });
                }
            }
            t.r(x + 2, y + h - 4, w - 4, 1, 0xc84438);
        }
        Forma::Lisa => t.r(x + 2, y + 2, w - 4, 1, mix(p.fundo, 0xffffff, 0.3)),
        Forma::Esmalte => {
            // Cantos cortados, filete interno e parafusos
            for (cx, cy) in [(0, 0), (w - 2, 0), (0, h - 1), (w - 2, h - 1)] {
                t.r(x + cx, y + cy, 2, 1, escuro);
            }
            t.r(x + 3, y + 2, w - 6, 1, p.letra);
            t.r(x + 3, y + h - 3, w - 6, 1, p.letra);
        }
        Forma::Neon => {
            // Moldura de lâmpadas que correm
            let passo = (t.t * 4.0) as i32;
            for k in (0..w).step_by(3) {
                let c = |v: i32| if (v / 3 + passo) % 3 == 0 { 0xfff4b0 } else { p.borda };
                t.r(x + k, y, 1, 1, c(k));
                t.r(x + k, y + h - 1, 1, 1, c(k + 3));
            }
            t.r(x + w / 2 - 5, y - 2, 10, 2, p.borda);
        }
        Forma::Ferro => {
            // Volutas de ferro batido
            for k in (4..w - 6).step_by(12) {
                t.r(x + k, y - 2, 5, 1, p.borda);
                t.r(x + k - 1, y - 1, 1, 1, p.borda);
                t.r(x + k + 5, y - 3, 1, 2, p.borda);
                t.r(x + k + 1, y + h, 4, 1, p.borda);
            }
        }
        Forma::Neve => {
            for k in 0..w {
                let alto = 2 + i32::from(k % 7 > 1) + i32::from(k % 11 > 6);
                t.r(x + k, y - alto + 1, 1, alto, 0xffffff);
                if k % 9 == 4 {
                    t.r(x + k, y + h, 1, 2 + k % 3, 0xdceef6);
                }
            }
        }
        Forma::Estrela => {
            for (cx, cy) in [(1, 1), (w - 4, 1), (1, h - 4), (w - 4, h - 4)] {
                t.r(x + cx + 1, y + cy, 1, 3, p.letra);
                t.r(x + cx, y + cy + 1, 3, 1, p.letra);
            }
            t.r(x + w / 2 - 6, y - 2, 12, 2, p.borda);
        }
    }
    for (j, linha) in p.emblema.iter().enumerate() {
        for (k, ch) in linha.bytes().enumerate() {
            if let Some(c) = tinta(ch) {
                t.p(x + 4 + k as i32, y + 3 + j as i32, c);
            }
        }
    }
    let s = nome(e);
    if let Some(c) = p.sulco {
        letras(t, x + 17, y + 5, &s, c);
    }
    letras(t, x + 17, y + 4, &s, p.letra);
}

/// Com postes, fincada na plataforma, com o meio em `meio`. Em janela alta vira pórtico sobre a estação.
pub fn fincar(t: &mut Tela, meio: i32, piso: i32, e: &Estacao, alto: i32) {
    let w = if t.epoca == Epoca::Hoje { largura(e) } else { width(&nome_antigo(e, t.epoca)) + 14 };
    let x = meio - w / 2;
    let topo = piso - alto;
    let ferro = if e.placa.forma.madeira() { 0x6a4a34 } else { 0x40505a };
    for k in [x + 5, x + w - 7] {
        let de = if e.placa.forma == Forma::Rebites { topo - 4 } else { topo };
        t.r(k, de, 2, piso - de, ferro);
        t.r(k, de, 1, piso - de, mix(ferro, 0xffffff, 0.2));
    }
    if e.placa.forma == Forma::Rebites {
        t.r(x + 1, topo - 5, w - 2, 1, ferro);
    }
    // Tem lâmpada própria: pintada ao meio-dia, escurece só um pouco com a noite.
    let (pw, ph) = (w + 16, ALTURA + 16);
    let mut px = vec![0; (pw * ph) as usize];
    let mut papel = Tela::nova(&mut px, pw, ph, Weather::Clear, t.t, 12.0);
    if t.epoca == Epoca::Hoje {
        chapa(&mut papel, 6, 8, e);
    } else {
        chapa_antiga(&mut papel, 6, 8, e, t.epoca);
    }
    for (k, c) in px.iter().enumerate().filter(|c| c.1 >> 24 != 0) {
        let c = c & 0xff_ffff;
        t.cru(x - 6 + k as i32 % pw, topo - 8 + k as i32 / pw, mix(t.cor(c), c, 0.6));
    }
    if t.escuro() {
        for k in [x + w / 4, x + w * 3 / 4] {
            t.brilho(k, topo + 2, 22, 0.34);
            t.cru(k, topo - 1, 0xfff0c0);
        }
    }
}

/// O nome que a parada tinha naquele ano, onde se sabe qual era.
pub fn nome_antigo(e: &Estacao, epoca: Epoca) -> String {
    use Epoca::{Abertura, Trinta};
    match (e.nome, epoca) {
        // Curityba e Corityba se escreviam assim até 1919.
        ("Curitiba", Abertura) => "CURITYBA",
        // O nome de hoje veio "provavelmente nos anos 1930".
        ("Véu de Noiva", Abertura | Trinta) => "YPIRANGA",
        ("Marumbi", Abertura) => "TAQUARAL",
        ("Engenheiro Lange", Abertura) => "VOLTA GRANDE",
        // A estação é dos anos 1920; antes, só o quilômetro da linha.
        ("Saquarema", Abertura) => "KM 24",
        ("Saquarema", Trinta) => "CARIJÓS",
        ("Alexandra", Abertura | Trinta) => "JACAREHY",
        _ => return nome(e),
    }
    .into()
}

/// Antes de cada cidade ter a sua, a placa era a da ferrovia.
fn chapa_antiga(t: &mut Tela, x: i32, y: i32, e: &Estacao, epoca: Epoca) {
    let s = nome_antigo(e, epoca);
    let (w, h) = (width(&s) + 14, ALTURA);
    let (fundo, borda, letra) = match epoca {
        Epoca::Abertura => (0xf0e8d2, 0x6a4a34, 0x2c2420),
        Epoca::Trinta => (0x24457a, 0xf4f0e4, 0xf8f6ee),
        _ => (0xe4e4da, 0x8a9290, 0x2a3a44),
    };
    t.r(x, y, w, h, borda);
    t.r(x + 1, y + 1, w - 2, h - 2, fundo);
    match epoca {
        Epoca::Abertura => {
            // Tábuas pintadas de branco, com moldura
            for yy in [5, 9] {
                t.r(x + 1, y + yy, w - 2, 1, 0xdcd0b4);
            }
            t.r(x - 2, y - 1, w + 4, 1, borda);
        }
        Epoca::Trinta => t.r(x + 2, y + 2, w - 4, 1, mix(fundo, 0xffffff, 0.25)),
        _ => {
            t.r(x + 1, y + h - 3, w - 2, 2, 0xc4573f);
        }
    }
    letras(t, x + (w - width(&s)) / 2, y + 4 - i32::from(epoca == Epoca::Sessenta), &s, letra);
}

/// A mesma placa no painel, com o nome que tinha naquele ano.
pub fn no_papel(c: &mut Canvas, x: i32, y: i32, e: &Estacao, ano: Epoca) {
    let (w, h) = (largura_no_ano(e, ano) + 14, ALTURA + 12);
    let mut px = vec![0; (w * h) as usize];
    let mut t = Tela::nova(&mut px, w, h, Weather::Clear, 0.0, 12.0);
    if ano == Epoca::Hoje {
        chapa(&mut t, 6, 7, e);
    } else {
        chapa_antiga(&mut t, 6, 7, e, ano);
    }
    for (k, p) in px.iter().enumerate() {
        if p >> 24 != 0 {
            c.set(x - 6 + k as i32 % w, y - 7 + k as i32 / w, p & 0xff_ffff);
        }
    }
}
