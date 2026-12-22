//! Pessoas em três tamanhos: na plataforma da faixa, na janela do vagão e na plataforma do painel.
use crate::historias::Quem;
use crate::paisagem::Tela;
use crate::trem::{Especie, Lote};
use cpu_express::canvas::Canvas;
use cpu_express::rng::hash;
use cpu_express::theme::{Rgb, mix};

const TINTA: Rgb = 0x263738;
const PELE: [Rgb; 4] = [0xf0c49a, 0xd79c6c, 0xa86c48, 0x7a4c34];
const CABELO: [Rgb; 4] = [0x2b2320, 0x6a4430, 0xb9b4ac, 0xc98a4a];
const ROUPA: [Rgb; 6] = [0xc4573f, 0x3f7f8c, 0xe0a94c, 0x6b8a54, 0x8a5f94, 0xd9c8a4];

/// Roupa, pele e cabelo, as mesmas em todo lugar: é por elas que se reconhece alguém de longe.
pub fn cores(q: Quem) -> (Rgb, Rgb, Rgb) {
    match q {
        Quem::Cida => (0xa8649c, 0xb67a52, 0xd8d3c8),
        Quem::Anselmo => (0x3f66a0, 0xe0ac7e, 0xf0eadc),
        Quem::Teo => (0x4f8a62, 0x8a5636, 0x2b2320),
        Quem::Lia => (0x76b066, 0xf0c49a, 0xb4532e),
        Quem::Nono => (0xe8923e, 0xd79c6c, 0x5a3a24),
    }
}

fn chapeu(q: Quem) -> Option<Rgb> {
    match q {
        Quem::Anselmo => Some(0x2f4c7c),
        Quem::Lia => Some(0xf2c94e),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    Parado,
    Anda,
    Acena,
}

/// Corpo inteiro de 11 pixels, para a faixa. `t` é o relógio de quem anda ou acena.
pub fn corpo(p: &mut Tela, x: i32, base: i32, q: Quem, pose: Pose, t: f32) {
    let (roupa, pele, cabelo) = cores(q);
    let baixo = if q == Quem::Nono { 2 } else { 0 };
    let topo = base - 11 + baixo;
    let passo = pose == Pose::Anda && (t * 7.0) as i32 % 2 == 0;
    let (a, b) = if passo { (0, 3) } else { (1, 2) };
    p.r(x + a, base - 3, 1, 3, 0x3c4a54);
    p.r(x + b, base - 3, 1, 3, 0x2c3840);
    p.r(x, topo + 4, 4, base - 3 - topo - 4, roupa);
    p.r(x + 3, topo + 4, 1, base - 3 - topo - 4, mix(roupa, 0x20303c, 0.3));
    p.r(x, topo + 1, 4, 3, pele);
    p.r(x, topo, 4, 1, cabelo);
    p.r(x, topo + 1, 1, 2, cabelo);
    if let Some(c) = chapeu(q) {
        p.r(x - 1, topo, 6, 1, c);
        p.r(x, topo - 1, 4, 1, c);
    }
    match q {
        Quem::Cida => {
            // Coque e a sacola de livros
            p.r(x - 1, topo, 2, 2, cabelo);
            p.r(x - 3, base - 5, 3, 3, 0xd9b04c);
        }
        Quem::Teo => {
            // Contrabaixo nas costas, mais alto do que ele
            p.r(x - 3, base - 8, 3, 3, 0xb0603c);
            p.r(x - 4, base - 5, 5, 4, 0xb0603c);
            p.r(x - 4, base - 2, 5, 1, 0x7a3f28);
            p.r(x - 2, base - 15, 1, 8, 0x5a3424);
            p.r(x - 3, base - 15, 3, 1, 0x5a3424);
        }
        Quem::Lia => p.r(x - 2, topo + 4, 2, 4, 0x8a5a3c),
        Quem::Anselmo => p.r(x + 5, base - 5, 2, 3, 0xffd27a),
        // O mapa aberto, maior do que os braços
        Quem::Nono => p.r(x + 2, topo + 5, 5, 3, 0xfaf4e2),
    }
    if pose == Pose::Acena {
        let alto = if (t * 5.0) as i32 % 2 == 0 { 2 } else { 0 };
        p.r(x + 4, topo + 3, 1, 2, roupa);
        p.r(x + 5, topo + 1 - alto / 2, 1, 2, pele);
    }
}

/// Meio corpo numa janela só para a pessoa. `x`,`y` é o canto de um vidro de 11×8.
pub fn busto(p: &mut Tela, x: i32, y: i32, q: Quem, t: f32) {
    let (roupa, pele, cabelo) = cores(q);
    let vidro = if p.escuro() { 0xffd98a } else { 0xbfe0e2 };
    p.r(x - 1, y - 1, 13, 10, 0xf5e6c0);
    let mut acende = |x0: i32, y0: i32, w: i32, h: i32, c: Rgb| {
        for yy in y0..y0 + h {
            for xx in x0..x0 + w {
                p.cru(x + xx, y + yy, c);
            }
        }
    };
    acende(0, 0, 11, 8, vidro);
    // Olha para fora, e de tempos em tempos muda de lado
    let vira = i32::from((t * 0.23 + q as i32 as f32).sin() > 0.2);
    acende(3, 1, 5, 5, pele);
    acende(3, 0, 5, 2, cabelo);
    acende(if vira == 1 { 3 } else { 7 }, 1, 1, 3, cabelo);
    acende(4 + vira, 3, 1, 1, TINTA);
    acende(6 + vira, 3, 1, 1, TINTA);
    acende(2, 6, 7, 2, roupa);
    match q {
        Quem::Cida => acende(9, 5, 2, 3, 0xd9b04c),
        Quem::Anselmo => {
            acende(2, 0, 7, 1, 0x2f4c7c);
            acende(4, 5, 3, 1, cabelo);
        }
        Quem::Teo => {
            acende(9, 0, 1, 5, 0x5a3424);
            acende(8, 5, 3, 3, 0xb0603c);
        }
        Quem::Lia => acende(1, 0, 9, 1, 0xf2c94e),
        Quem::Nono => acende(0, 5, 5, 3, 0xfaf4e2),
    }
}

// ---- plataforma do painel, em blocos de 2×2 ---------------------------------

struct Bloco<'a> {
    c: &'a mut Canvas,
    x: i32,
    y: i32,
}

impl Bloco<'_> {
    /// `alto` conta para cima a partir do chão.
    fn r(&mut self, x: i32, alto: i32, w: i32, h: i32, c: Rgb) {
        self.c.rect(self.x + x * 2, self.y - alto * 2, w * 2, h * 2, c);
    }
    fn barril(&mut self, x: i32, y: i32, c: Rgb) {
        self.r(x, y + 9, 7, 9, c);
        self.r(x, y + 9, 1, 9, mix(c, 0xffffff, 0.3));
        self.r(x + 6, y + 9, 1, 9, mix(c, TINTA, 0.4));
        self.r(x, y + 7, 7, 1, mix(c, TINTA, 0.45));
        self.r(x, y + 3, 7, 1, mix(c, TINTA, 0.45));
        self.r(x + 1, y + 10, 5, 1, mix(c, 0xffffff, 0.45));
    }
    fn caixa(&mut self, x: i32, y: i32, topo: Option<Rgb>) {
        let c = 0xc8945c;
        self.r(x, y + 7, 9, 7, c);
        for k in [6, 3] {
            self.r(x, y + k, 9, 1, 0x9c6c44);
        }
        self.r(x, y + 7, 1, 7, 0xe0b47c);
        self.r(x + 8, y + 7, 1, 7, 0x8f6446);
        if let Some(t) = topo {
            for k in 0..4 {
                self.r(x + 1 + k * 2, y + 8 + k % 2, 2, 2, if k % 2 == 0 { t } else { mix(t, 0xffffff, 0.3) });
            }
        }
    }
    fn saco(&mut self, x: i32, y: i32, c: Rgb) {
        self.r(x + 1, y + 7, 6, 1, c);
        self.r(x, y + 6, 8, 6, c);
        self.r(x, y + 6, 1, 5, mix(c, 0xffffff, 0.35));
        self.r(x + 7, y + 6, 1, 6, mix(c, TINTA, 0.35));
        self.r(x + 3, y + 8, 2, 1, 0xc4573f);
    }
}

fn anonimo(b: &mut Bloco, x: i32, h: u64, nome: &str, k: i32) {
    let mut roupa = ROUPA[(h >> 8) as usize % 6];
    let pele = PELE[(h >> 14) as usize % 4];
    let mut cabelo = CABELO[(h >> 18) as usize % 4];
    let alto = 15 + (h >> 22) as i32 % 3;
    match nome {
        "um time de futsal" => roupa = 0x3f66a0,
        "um coral" => roupa = 0x8c3f4c,
        "ferroviários de folga" => roupa = 0x4c6a94,
        "enfermeiras do plantão" | "padeiros" => roupa = 0xf4efe2,
        "uma excursão de avós" => cabelo = 0xe4dfd4,
        "recém-casados" => roupa = if k % 2 == 0 { 0xfaf6ec } else { 0x2c3440 },
        _ => {}
    }
    b.r(x + 1, 5, 2, 5, 0x34444c);
    b.r(x + 4, 5, 2, 5, 0x2a383f);
    b.r(x, alto - 4, 7, alto - 9, roupa);
    b.r(x + 6, alto - 4, 1, alto - 9, mix(roupa, TINTA, 0.35));
    b.r(x + 1, alto, 5, 4, pele);
    b.r(x + 1, alto + 1, 5, 2, cabelo);
    b.r(x + 1, alto - 1, 1, 2, cabelo);
    b.r(x + 3, alto - 2, 1, 1, TINTA);
    b.r(x + 5, alto - 2, 1, 1, TINTA);
    match nome {
        "estudantes" | "trilheiros" => b.r(x - 2, alto - 4, 2, 6, 0xd98a48),
        "turistas" | "fotógrafos" => {
            b.r(x + 2, alto - 6, 3, 2, TINTA);
            b.r(x + 3, alto - 6, 1, 1, 0x9cc8d8);
            b.r(x, alto + 1, 7, 1, 0xe8d49a);
        }
        "observadores de aves" => {
            b.r(x + 2, alto - 2, 5, 1, TINTA);
            b.r(x, alto + 1, 7, 1, 0x6b8a54);
        }
        "padeiros" => b.r(x + 1, alto + 3, 5, 2, 0xffffff),
        "enfermeiras do plantão" => b.r(x + 3, alto - 6, 1, 3, 0xc4573f),
        "ferroviários de folga" | "vigias" => b.r(x, alto + 1, 7, 1, 0x2f4c7c),
        "músicos da noite" => {
            b.r(x + 7, 8, 3, 7, 0x5a3424);
            b.r(x + 8, 11, 1, 4, 0x5a3424);
        }
        "recém-casados" if k % 2 == 0 => {
            b.r(x - 1, 7, 9, 5, 0xfaf6ec);
            b.r(x, alto - 6, 3, 2, 0xe08a9c);
        }
        "feirantes" => {
            b.r(x + 7, 6, 5, 4, 0xb58258);
            b.r(x + 7, 7, 5, 1, 0x8fb858);
        }
        "um time de futsal" if k == 0 => {
            b.r(x + 8, 3, 3, 3, 0xf4efe2);
            b.r(x + 9, 2, 1, 1, TINTA);
        }
        _ if h >> 26 & 1 == 1 => b.r(x + 7, 4, 4, 4, 0x8f6446),
        _ => {}
    }
}

/// O grupo ou a carga de uma oferta, de pé na plataforma. `x` é o centro; altura de uns 40 pixels.
pub fn grupo(c: &mut Canvas, x: i32, base: i32, l: &Lote) {
    let nome = l.nome.as_str();
    let s = nome.bytes().fold(7i64, |a, b| a * 31 + i64::from(b)) + l.destino as i64;
    if l.especie.gente() {
        let n = if nome == "recém-casados" { 2 } else { (l.quantos as i32 / 5).clamp(2, 4) };
        let mut b = Bloco { c, x: x - n * 9 - 1, y: base };
        for k in 0..n {
            anonimo(&mut b, k * 9 + 1, hash(s + i64::from(k), 811), nome, k);
        }
        return;
    }
    let mut b = Bloco { c, x: x - 22, y: base };
    match (l.especie, nome) {
        (Especie::Liquido, _) => {
            let cor = match nome {
                "leite" => 0xd4d8d4,
                "querosene" => 0xc4573f,
                "cachaça de Morretes" => 0xa8703c,
                _ => 0x5c9cc0,
            };
            b.barril(0, 0, cor);
            b.barril(8, 0, cor);
            b.barril(16, 0, cor);
            b.barril(4, 10, cor);
        }
        (Especie::Granel, _) => {
            let cor = match nome {
                "carvão" => 0x3c3c42,
                "sal" => 0xf0eee6,
                "milho" => 0xe8b83c,
                "areia" => 0xd9c08a,
                _ => 0x9a958a,
            };
            for k in 0..11 {
                b.r(k, k + 1, 22 - k * 2, 1, if k % 3 == 0 { mix(cor, TINTA, 0.18) } else { cor });
                b.r(k, k + 1, 2, 1, mix(cor, 0xffffff, 0.35));
            }
        }
        (Especie::Malote, "jornais" | "revistas") => {
            for k in 0..5 {
                b.r(1 + k % 2, 2 + k * 3, 9, 2, 0xf4efe2);
                b.r(12 - k % 2, 2 + k * 3, 9, 2, 0xe4dcc8);
                b.r(5, 2 + k * 3, 1, 2, 0xc4573f);
                b.r(16, 2 + k * 3, 1, 2, 0xc4573f);
            }
        }
        (Especie::Malote, _) => {
            b.saco(0, 0, 0xe6d6ae);
            b.saco(9, 0, 0xd9c79a);
            b.saco(5, 7, 0xe6d6ae);
            b.r(15, 13, 7, 5, 0xfaf4e2);
            b.r(17, 12, 3, 1, 0xc4573f);
        }
        (_, "erva-mate" | "pinhão") => {
            let cor = if nome == "pinhão" { 0xb0764c } else { 0x7a9c5a };
            b.saco(0, 0, cor);
            b.saco(9, 0, cor);
            b.saco(14, 0, mix(cor, TINTA, 0.12));
            b.saco(5, 7, cor);
        }
        (_, "bicicletas") => {
            for (dx, cor) in [(0, 0xc4573f), (9, 0x3f7f8c)] {
                for r in [dx, dx + 8] {
                    b.r(r + 1, 6, 3, 1, TINTA);
                    b.r(r + 1, 1, 3, 1, TINTA);
                    b.r(r, 5, 1, 4, TINTA);
                    b.r(r + 4, 5, 1, 4, TINTA);
                }
                b.r(dx + 2, 8, 8, 1, cor);
                b.r(dx + 3, 7, 1, 4, cor);
                b.r(dx + 6, 5, 1, 2, cor);
                b.r(dx + 2, 10, 3, 1, TINTA);
                b.r(dx + 9, 11, 1, 4, cor);
                b.r(dx + 9, 11, 3, 1, TINTA);
            }
        }
        (_, "cerâmica") => {
            for (dx, h, cor) in [(0, 12, 0xb8674c), (8, 9, 0x4c7a94), (15, 13, 0xd9a86c)] {
                b.r(dx + 1, h, 5, 1, cor);
                b.r(dx + 2, h - 1, 3, 2, mix(cor, TINTA, 0.2));
                b.r(dx, h - 3, 7, h - 4, cor);
                b.r(dx + 1, 1, 5, 1, cor);
                b.r(dx, h / 2, 7, 1, 0xf4ecd6);
            }
        }
        _ => {
            let topo = match nome {
                "bananas" => Some(0xf0cc44),
                "livros usados" => Some(0xb0505c),
                "balas de banana" => Some(0xe89ab0),
                _ => None,
            };
            b.caixa(0, 0, None);
            b.caixa(10, 0, topo);
            b.caixa(4, 7, topo);
        }
    }
}

/// O que cada um carrega, ao lado do retrato grande.
pub fn bagagem(c: &mut Canvas, x: i32, base: i32, q: Quem) {
    let mut b = Bloco { c, x, y: base };
    match q {
        Quem::Teo => {
            b.r(3, 27, 3, 2, 0x4a2c24);
            b.r(4, 26, 1, 12, 0x4a2c24);
            b.r(1, 16, 7, 6, 0xb0603c);
            b.r(2, 11, 5, 2, 0xb0603c);
            b.r(0, 9, 9, 8, 0xb0603c);
            b.r(8, 9, 1, 8, 0x7a3f28);
            b.r(4, 15, 1, 11, 0xe8d8b0);
            b.r(4, 1, 1, 1, TINTA);
        }
        Quem::Cida => {
            b.r(0, 7, 8, 7, 0xd9b04c);
            b.r(2, 9, 1, 2, 0xa8843c);
            b.r(5, 9, 1, 2, 0xa8843c);
            b.r(3, 9, 2, 2, 0xc4573f);
        }
        Quem::Anselmo => {
            b.r(1, 8, 5, 7, 0x34444c);
            b.r(2, 7, 3, 4, 0xffd27a);
            b.r(2, 10, 3, 1, 0x34444c);
        }
        Quem::Lia => {
            b.r(0, 5, 8, 5, 0x8a5a3c);
            b.r(1, 8, 1, 3, 0x5a8a54);
            b.r(3, 10, 1, 5, 0x5a8a54);
            b.r(3, 11, 2, 2, 0xd98fb0);
            b.r(6, 7, 1, 2, 0x5a8a54);
        }
        Quem::Nono => {
            b.r(0, 11, 11, 7, 0xfaf4e2);
            b.r(1, 9, 3, 1, 0x4c7a94);
            b.r(4, 8, 3, 1, 0xc4573f);
            b.r(7, 7, 2, 1, 0x5a8a54);
            b.r(3, 6, 6, 1, 0x4c7a94);
        }
    }
}

/// Corpo para o retrato de 26×28 feito pelo painel, que vai por cima.
pub fn torso(c: &mut Canvas, x: i32, base: i32, q: Quem) {
    let (roupa, ..) = cores(q);
    let mut b = Bloco { c, x, y: base };
    let perna = if q == Quem::Nono { 3 } else { 5 };
    b.r(3, perna, 3, perna, 0x34444c);
    b.r(7, perna, 3, perna, 0x2a383f);
    b.r(1, perna + 6, 11, 6, roupa);
    b.r(11, perna + 6, 1, 6, mix(roupa, TINTA, 0.35));
}

// ---- gente sem nome e carregadores, na escala da faixa ----------------------

pub fn passageiro(p: &mut Tela, x: i32, base: i32, k: i64, t: f32) {
    let h = hash(k, 821);
    let (roupa, pele, cabelo) =
        (ROUPA[(h >> 8) as usize % 6], PELE[(h >> 14) as usize % 4], CABELO[(h >> 18) as usize % 4]);
    let passo = (t * 7.0 + k as f32) as i32 % 2 == 0;
    let (a, b) = if passo { (0, 2) } else { (1, 1) };
    p.r(x + a, base - 3, 1, 3, 0x3c4a54);
    p.r(x + b, base - 3, 1, 3, 0x2c3840);
    p.r(x, base - 7, 3, 4, roupa);
    p.r(x, base - 9, 3, 2, pele);
    p.r(x, base - 10, 3, 1, cabelo);
    match h >> 22 & 3 {
        0 => p.r(x + 3, base - 4, 3, 3, 0x8f6446),
        1 => p.r(x - 2, base - 7, 2, 3, 0xd98a48),
        2 => p.r(x - 1, base - 10, 5, 1, 0xe8d49a),
        _ => {}
    }
}

/// Carregador de boné empurrando a carga num carrinho.
pub fn carrinho(p: &mut Tela, x: i32, base: i32, e: Especie, t: f32) {
    let passo = (t * 7.0) as i32 % 2 == 0;
    p.r(x + i32::from(!passo), base - 3, 1, 3, 0x3c4a54);
    p.r(x + if passo { 2 } else { 1 }, base - 3, 1, 3, 0x2c3840);
    p.r(x, base - 7, 3, 4, 0x4c6a94);
    p.r(x, base - 9, 3, 2, 0xd79c6c);
    p.r(x, base - 10, 4, 1, 0xc4573f);
    p.r(x + 3, base - 6, 3, 1, 0x6d7a80);
    p.r(x + 5, base - 2, 10, 1, 0x6d7a80);
    p.r(x + 6, base - 1, 2, 1, TINTA);
    p.r(x + 12, base - 1, 2, 1, TINTA);
    match e {
        Especie::Liquido => {
            for k in [0, 4] {
                p.r(x + 6 + k, base - 8, 4, 6, 0x5c8cac);
                p.r(x + 6 + k, base - 6, 4, 1, 0xd4d8d4);
            }
        }
        Especie::Malote => {
            for (dx, dy) in [(0, 0), (4, 0), (2, 3)] {
                p.r(x + 6 + dx, base - 5 - dy, 4, 3, 0xe6d6ae);
                p.r(x + 7 + dx, base - 5 - dy, 1, 1, 0xc4573f);
            }
        }
        Especie::Granel => {
            for k in 0..4 {
                p.r(x + 5 + k, base - 3 - k, 10 - k * 2, 1, if k % 2 == 0 { 0x9a8a74 } else { 0x7c6e5c });
            }
        }
        _ => {
            for (dx, dy) in [(0, 0), (5, 0), (2, 4)] {
                p.r(x + 5 + dx, base - 6 - dy, 4, 4, 0xc8945c);
                p.r(x + 5 + dx, base - 6 - dy, 4, 1, 0xe8bc84);
            }
        }
    }
}

/// Uma figura solta na plataforma do painel: morador, em blocos de 2×2.
pub fn morador(c: &mut Canvas, x: i32, base: i32, (roupa, pele, cabelo): (Rgb, Rgb, Rgb), fala: bool) {
    let mut b = Bloco { c, x, y: base };
    b.r(1, 5, 2, 5, 0x34444c);
    b.r(5, 5, 2, 5, 0x2a383f);
    b.r(0, 12, 8, 7, roupa);
    b.r(7, 12, 1, 7, mix(roupa, TINTA, 0.35));
    b.r(1, 17, 6, 5, pele);
    b.r(1, 18, 6, 2, cabelo);
    b.r(1, 16, 1, 2, cabelo);
    b.r(3, 15, 1, 1, TINTA);
    b.r(5, 15, 1, 1, TINTA);
    if fala {
        b.r(3, 13, 3, 1, 0x9b4438);
        b.r(8, 13, 1, 2, roupa);
        b.r(9, 15, 1, 2, pele);
    }
}

/// A banca de lembranças: toldo listrado e mercadoria na cor da cidade.
pub fn banca(c: &mut Canvas, x: i32, base: i32, (toldo, mercadoria): (Rgb, Rgb), vazia: bool) {
    let mut b = Bloco { c, x, y: base };
    b.r(1, 18, 1, 18, 0x7a5644);
    b.r(20, 18, 1, 18, 0x7a5644);
    b.r(1, 7, 20, 7, 0xa87a56);
    b.r(1, 7, 20, 1, 0xd0a478);
    for k in (3..20).step_by(4) {
        b.r(k, 5, 1, 5, 0x8a6044);
    }
    for k in 0..11 {
        let c = if k % 2 == 0 { toldo } else { 0xfaf4e2 };
        b.r(k * 2, 21, 2, 4, c);
        b.r(k * 2, 17, 2, 1, mix(c, TINTA, 0.25));
    }
    for k in 0..if vazia { 2 } else { 5 } {
        b.r(3 + k * 3 + k / 2, 9, 2, 2, mercadoria);
        b.r(3 + k * 3 + k / 2, 9, 1, 1, mix(mercadoria, 0xffffff, 0.45));
    }
}

pub fn sino(c: &mut Canvas, x: i32, base: i32, balanca: i32) {
    let mut b = Bloco { c, x, y: base };
    b.r(4, 20, 2, 20, 0x40505a);
    b.r(4, 20, 9, 1, 0x40505a);
    b.r(2, 1, 6, 1, 0x40505a);
    b.r(10 + balanca, 19, 2, 1, 0xb8863c);
    b.r(9 + balanca, 18, 4, 3, 0xe9bd5c);
    b.r(8 + balanca, 15, 6, 2, 0xe9bd5c);
    b.r(8 + balanca, 14, 6, 1, 0xb8863c);
    b.r(10 + balanca * 2, 13, 2, 1, 0x6a4a24);
}
