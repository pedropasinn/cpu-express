//! Catorze estações baixas, no traço da paisagem, com quem de fato espera nelas.
use crate::gente::{self, Pose};
use crate::historias::Quem;
use crate::paisagem::Tela;
use crate::paradas::PARADAS;
use crate::placas;
use crate::trem::Especie;
use cpu_express::rng::hash;
use cpu_express::theme::{Rgb, mix};

pub const LARGURA: i32 = 88;
/// Plataforma inteira: o prédio, a banca, o banco e o posto do chefe.
pub const PLATAFORMA: i32 = 158;

/// Quem está na plataforma agora.
#[derive(Default)]
pub struct Espera {
    pub pessoas: Vec<Quem>,
    pub reservas: Vec<Quem>,
    pub gente: u32,
    pub cargas: Vec<Especie>,
    /// Segundos até a partida, com o trem na plataforma.
    pub resta: Option<f32>,
    pub lembranca: bool,
}

const TELHA: Rgb = 0xb0553f;
const CAL: Rgb = 0xf6eedb;
const MADEIRA: Rgb = 0x7a5644;

struct Obra<'a, 'b> {
    t: &'a mut Tela<'b>,
    x: i32,
    /// Piso da plataforma.
    y: i32,
}

impl Obra<'_, '_> {
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        self.t.r(self.x + x, self.y - y, w, h, c);
    }
    /// Parede de `w` por `h`, com a lateral direita na sombra.
    fn corpo(&mut self, x: i32, w: i32, h: i32, c: Rgb) {
        self.r(x, h, w, h, c);
        self.r(x + w - 4, h, 4, h, mix(c, 0x4c5c70, 0.26));
        self.r(x, 2, w, 2, mix(c, 0x5a5048, 0.45));
        self.r(x, h, w, 1, mix(c, 0x4c5c70, 0.35));
    }
    fn telhado(&mut self, x: i32, w: i32, h: i32, alto: i32, inclina: i32, c: Rgb) {
        for i in 0..alto {
            let rec = i * inclina;
            let larg = (w + 4 - rec * 2).max(1);
            let tom = if i == 0 {
                mix(c, 0x30242c, 0.42)
            } else if i % 2 == 0 {
                c
            } else {
                mix(c, 0x30242c, 0.10)
            };
            self.r(x - 2 + rec, h + 1 + i, larg, 1, tom);
            self.r(x - 2 + rec, h + 1 + i, (larg / 3).min(4), 1, mix(tom, 0xffe0a0, 0.22));
        }
    }
    /// Lambrequim: a renda de madeira no beiral das casas do Paraná.
    fn lambrequim(&mut self, x: i32, w: i32, h: i32) {
        for i in 0..w + 4 {
            if i % 2 == 0 {
                self.r(x - 2 + i, h, 1, 1 + i / 2 % 2, CAL);
            }
        }
    }
    fn janela(&mut self, x: i32, h: i32, k: u64) {
        self.r(x - 1, h + 1, 5, 6, CAL);
        self.t.janela(self.x + x, self.y - h, 3, 4, k * 3 + 1);
    }
    fn arco(&mut self, x: i32, w: i32, h: i32) {
        self.r(x + 1, h, w - 2, 1, 0x4d6470);
        self.t.janela(self.x + x, self.y - h + 1, w, h - 1, 1);
        self.r(x + w / 2, h - 1, 1, h - 1, CAL);
    }
    fn porta(&mut self, x: i32, h: i32, c: Rgb) {
        self.r(x, h, 5, h, c);
        self.r(x + 1, h - 1, 3, 2, mix(c, 0xffe0a0, 0.4));
        self.r(x + 2, h - 1, 1, h - 1, mix(c, 0x20242c, 0.35));
    }
    fn relogio(&mut self, x: i32, h: i32) {
        self.t.copa(self.x + x, self.y - h, 3, 0x40505a);
        self.r(x - 1, h + 2, 3, 5, CAL);
        self.r(x - 2, h + 1, 5, 3, CAL);
        self.r(x, h + 1, 1, 2, 0x263738);
        self.r(x, h, 2, 1, 0x263738);
        let (cx, cy) = (self.x + x, self.y - h);
        self.t.brilho(cx, cy, 8, 0.5);
    }
    /// Cobertura de plataforma, com mãos-francesas de ferro.
    fn cobertura(&mut self, x: i32, w: i32, h: i32, c: Rgb) {
        self.r(x, h + 2, w, 1, mix(c, 0xffe0a0, 0.3));
        self.r(x - 1, h + 1, w + 2, 1, c);
        self.r(x - 1, h, w + 2, 1, mix(c, 0x20242c, 0.4));
        let vaos = (w / 18).max(1);
        for i in 0..=vaos {
            let px = x + 1 + (w - 3) * i / vaos;
            self.r(px, h - 1, 1, h - 1, 0x40505a);
            self.r(px - 1, h - 1, 3, 1, 0x40505a);
            self.r(px - 2, h, 1, 1, 0x40505a);
            self.r(px + 2, h, 1, 1, 0x40505a);
        }
    }
    fn lampiao(&mut self, x: i32) {
        self.r(x, 13, 1, 13, 0x34444c);
        self.r(x - 1, 15, 3, 3, if self.t.escuro() { 0xffffff } else { 0xe6dcb8 });
        self.r(x - 1, 16, 3, 1, 0x34444c);
        let (cx, cy) = (self.x + x, self.y - 14);
        self.t.brilho(cx, cy, 13, 0.55);
        if self.t.escuro() {
            self.t.cru(cx, cy, 0xffe8a8);
            self.t.cru(cx, cy + 1, 0xffd070);
        }
    }
    fn banco(&mut self, x: i32) {
        self.r(x, 5, 9, 1, 0x9a6a48);
        self.r(x, 3, 9, 1, 0xb58258);
        self.r(x + 1, 2, 1, 2, 0x34444c);
        self.r(x + 7, 2, 1, 2, 0x34444c);
    }
    fn vaso(&mut self, x: i32, flor: Rgb) {
        self.r(x, 2, 4, 2, TELHA);
        self.r(x, 4, 4, 2, 0x5a8a54);
        self.r(x + 1, 5, 1, 1, flor);
        self.r(x + 3, 4, 1, 1, flor);
    }
    fn chamine(&mut self, x: i32, h: i32) {
        self.r(x, h, 3, 4, 0x8a5a4c);
        for i in 0..8 {
            let s = (self.t.t * 1.2 + i as f32 * 0.8).sin();
            let (px, py) = (self.x + x + 1 + i / 2 + s as i32, self.y - h - 1 - i);
            self.t.mistura(px, py, 0xe9e6dc, 0.45 - i as f32 * 0.05);
        }
    }
    fn bandeira(&mut self, x: i32, h: i32, c: Rgb) {
        self.r(x, h, 1, h, 0x5a5048);
        for i in 0..6 {
            let o = ((self.t.t * 4.0 - i as f32 * 0.9).sin() * 0.9) as i32;
            self.r(x + 1 + i, h - o, 1, 4, if i % 3 == 2 { mix(c, 0x20242c, 0.2) } else { c });
        }
    }
}

/// `x` é a borda esquerda da plataforma.
pub fn desenhar(t: &mut Tela, x: i32, trilho: i32, i: usize, espera: &Espera) {
    let mut o = Obra { t, x, y: trilho - 3 };
    // Plataforma de pedra, com a faixa clara na beira
    o.r(-4, 0, PLATAFORMA + 8, 1, 0xe6dcc4);
    o.r(-4, -1, PLATAFORMA + 8, 2, 0x9c9484);
    for k in (0..PLATAFORMA + 8).step_by(7) {
        o.r(-4 + k, -1, 1, 2, 0x7d776c);
    }
    match i {
        0 => {
            // Curitiba: duas alas, torre do relógio e gare de ferro
            o.corpo(2, 58, 14, 0xf0d9a4);
            o.telhado(2, 58, 14, 3, 2, TELHA);
            for k in [6, 14, 41, 49] {
                o.arco(k, 5, 9);
            }
            o.corpo(23, 14, 21, 0xf7e6bc);
            o.telhado(23, 14, 21, 4, 2, 0x47706c);
            o.relogio(30, 16);
            o.porta(28, 8, 0x47706c);
            o.cobertura(62, 25, 11, 0x47706c);
        }
        1 => {
            // Pinhais: tijolo e platibanda
            o.corpo(6, 40, 13, 0xb8674c);
            o.r(4, 15, 44, 2, CAL);
            o.r(20, 18, 12, 3, CAL);
            for k in [10, 17, 33, 40] {
                o.janela(k, 9, k as u64);
            }
            o.porta(24, 8, 0x3f5a78);
            o.cobertura(50, 34, 11, 0x3f5a78);
            o.banco(60);
        }
        2 => {
            // Piraquara: madeira amarela com lambrequim
            o.corpo(8, 36, 11, 0xe9bf62);
            for k in (10..42).step_by(4) {
                o.r(k, 10, 1, 8, 0xd3a650);
            }
            o.telhado(8, 36, 11, 7, 2, TELHA);
            o.lambrequim(8, 36, 11);
            o.janela(13, 8, 2);
            o.janela(34, 8, 3);
            o.porta(23, 8, 0x47706c);
            o.chamine(36, 19);
            o.banco(50);
            o.vaso(62, 0xd98fb0);
            o.lampiao(74);
        }
        3 => {
            // Roça Nova: abrigo de toras e lenha empilhada
            o.corpo(10, 26, 10, 0x9a6a48);
            for k in 0..5 {
                o.r(10, 9 - k * 2, 26, 1, 0x7d5540);
            }
            o.telhado(10, 26, 10, 7, 2, 0x6b6f66);
            o.janela(14, 7, 4);
            o.porta(26, 7, 0x5a4034);
            for l in 0..3 {
                for k in 0..5 - l {
                    o.r(44 + k * 4 + l * 2, 3 + l * 3, 3, 3, 0xc09468);
                    o.r(45 + k * 4 + l * 2, 2 + l * 3, 1, 1, 0x7a5644);
                }
            }
            o.lampiao(74);
        }
        4 => {
            // Banhado: posto de serviço e caixa d'água
            o.corpo(4, 24, 10, 0xd3d6cc);
            o.telhado(4, 24, 10, 5, 2, 0x47706c);
            o.janela(9, 7, 1);
            o.porta(18, 7, MADEIRA);
            for k in [42, 54] {
                o.r(k, 14, 1, 14, 0x5a5048);
            }
            for k in 0..12 {
                o.r(43 + k, 2 + k, 1, 1, 0x7a6a58);
                o.r(54 - k, 2 + k, 1, 1, 0x7a6a58);
            }
            o.r(39, 23, 19, 9, 0xa86a4c);
            o.r(52, 23, 6, 9, 0x86503e);
            o.r(39, 21, 19, 1, 0x40505a);
            o.r(39, 17, 19, 1, 0x40505a);
            o.telhado(41, 15, 23, 2, 4, 0x40505a);
            o.r(36, 15, 4, 1, 0x40505a);
            o.banco(68);
        }
        5 => {
            // Véu de Noiva: mirante com telhado de sapê
            o.r(6, 7, 48, 1, MADEIRA);
            o.r(6, 4, 48, 1, MADEIRA);
            for k in (6..55).step_by(6) {
                o.r(k, 7, 1, 7, MADEIRA);
            }
            for k in [18, 41] {
                o.r(k, 14, 2, 14, 0x5f4538);
            }
            o.telhado(14, 32, 14, 8, 2, 0xb89a62);
            o.r(26, 7, 3, 2, 0x34444c);
            o.r(27, 5, 1, 5, 0x34444c);
            o.vaso(60, 0xf4ecf0);
            o.lampiao(74);
        }
        6 => {
            // Cadeado: capela de pedra na beira do abismo
            o.corpo(14, 22, 12, 0xc6c3b6);
            for k in 0..9 {
                o.r(15 + (k * 7) % 17, 3 + k, 3, 1, 0xa9a698);
            }
            o.telhado(14, 22, 12, 8, 1, 0x5f6f78);
            o.r(24, 26, 1, 6, 0xf6eedb);
            o.r(22, 24, 5, 1, 0xf6eedb);
            o.arco(22, 6, 9);
            o.t.brilho(x + 25, trilho - 8, 10, 0.5);
            o.banco(44);
            o.vaso(58, 0xe5bd4e);
            o.lampiao(74);
        }
        7 => {
            // Marumbi: chalé de montanha
            o.corpo(8, 32, 9, 0xefe4cc);
            for k in [8, 18, 28, 38] {
                o.r(k, 9, 1, 9, MADEIRA);
            }
            o.telhado(8, 32, 9, 13, 1, 0x8c4a3c);
            o.janela(22, 15, 1);
            o.janela(12, 7, 4);
            o.janela(32, 7, 1);
            o.porta(22, 7, MADEIRA);
            o.chamine(34, 21);
            // Mochilas de quem vai subir
            for (k, c) in [(48, 0xc4573f), (54, 0x3f7f8c), (60, 0xe0a94c)] {
                o.r(k, 5, 4, 5, c);
                o.r(k, 6, 4, 1, 0xc9c6bc);
            }
            o.bandeira(76, 20, 0xe0a94c);
        }
        8 => {
            // Engenheiro Lange: casa velha tomada pela hera
            o.corpo(8, 34, 12, 0xd9c9a8);
            o.telhado(8, 34, 12, 4, 3, 0x8a6a5c);
            o.janela(13, 8, 3);
            o.janela(33, 8, 4);
            o.porta(23, 8, 0x47706c);
            for k in 0..46 {
                let h = hash(k, 401);
                let (hx, hy) = ((h % 15) as i32, (h >> 8) as i32 & 15);
                o.r(
                    7 + hx * hx / 14,
                    14 - hy * (15 - hx) / 16,
                    2,
                    2,
                    if h >> 20 & 1 == 0 { 0x5a8a54 } else { 0x3f6b4a },
                );
            }
            o.cobertura(46, 24, 10, 0x6b6f66);
            o.lampiao(80);
        }
        9 => {
            // Porto de Cima: casa caiada de azul e branco
            o.corpo(6, 42, 11, CAL);
            o.r(6, 3, 42, 3, 0x4c7aa4);
            o.telhado(6, 42, 11, 4, 2, TELHA);
            for k in [11, 19, 32, 40] {
                o.r(k - 1, 9, 5, 6, 0x4c7aa4);
                o.janela(k, 8, k as u64);
            }
            o.porta(25, 8, 0x4c7aa4);
            o.vaso(52, 0xc4573f);
            o.banco(60);
            o.lampiao(78);
        }
        10 => {
            // Morretes: sobrado colonial rosado
            o.corpo(8, 38, 19, 0xe9b09c);
            o.r(6, 10, 42, 1, CAL);
            o.telhado(8, 38, 19, 3, 3, TELHA);
            for k in [12, 20, 28, 36] {
                o.janela(k, 16, k as u64 / 3);
                o.arco(k - 1, 5, 7);
            }
            o.cobertura(50, 34, 10, TELHA);
            o.vaso(56, 0xe5bd4e);
            o.vaso(74, 0xd98fb0);
        }
        11 => {
            // Saquarema: palafita à beira do mangue
            for k in [10, 20, 30, 40] {
                o.r(k, 5, 1, 5, 0x5f4538);
            }
            o.r(6, 5, 40, 1, MADEIRA);
            o.r(9, 13, 32, 8, 0x8fb8b0);
            for k in (11..40).step_by(4) {
                o.r(k, 13, 1, 8, 0x7aa39c);
            }
            o.telhado(9, 32, 13, 5, 2, 0xb89a62);
            o.janela(14, 11, 1);
            o.janela(32, 11, 4);
            o.r(23, 12, 5, 7, 0xc4573f);
            // Rede e remos secando
            o.r(54, 9, 1, 9, 0x5f4538);
            o.r(72, 9, 1, 9, 0x5f4538);
            for k in 0..17 {
                let cai = (k * (17 - k)) / 18;
                o.r(55 + k, 8 - cai, 1, 1, CAL);
                if k % 2 == 0 {
                    o.r(55 + k, 7 - cai / 2, 1, 1, 0xcfc8b4);
                }
            }
        }
        12 => {
            // Alexandra: madeira verde
            o.corpo(8, 34, 11, 0x86b08a);
            for k in (10..40).step_by(3) {
                o.r(k, 10, 1, 8, 0x739c7a);
            }
            o.telhado(8, 34, 11, 6, 2, 0xa8553f);
            o.lambrequim(8, 34, 11);
            o.janela(13, 8, 1);
            o.janela(32, 8, 3);
            o.porta(22, 8, CAL);
            o.banco(48);
            o.bandeira(66, 19, 0x4c7a94);
            o.lampiao(80);
        }
        _ => {
            // Paranaguá: fachada neoclássica de frente para o porto
            o.corpo(2, 62, 15, 0xf2cf78);
            o.r(0, 17, 66, 2, CAL);
            for k in 0..8 {
                o.r(3 + k * 8, 14, 1, 14, CAL);
                if k != 3 && k != 4 {
                    o.arco(5 + k * 8, 5, 10);
                }
            }
            o.corpo(24, 17, 18, 0xf7e2a4);
            for k in 0..6 {
                o.r(22 + k * 2, 19 + k, 21 - k * 4, 1, CAL);
            }
            o.relogio(32, 15);
            o.porta(30, 8, 0x47706c);
            o.cobertura(67, 20, 11, 0x47706c);
        }
    }
    anexo(&mut o, i, espera);
    plataforma(&mut o, i, espera);
    if trilho >= 56 {
        // Há céu de sobra: a placa vira um pórtico sobre a estação.
        placas::fincar(o.t, x + 44 - placas::largura(i) / 2, o.y, i, 47);
    } else {
        placas::fincar(o.t, x + PLATAFORMA + 8, o.y, i, 25);
    }
}

/// O que acontece ao lado do prédio: banca, banco, bicho, semáforo e o chefe da estação.
fn anexo(o: &mut Obra, i: usize, e: &Espera) {
    let p = &PARADAS[i];
    let (toldo, mercadoria) = p.banca;
    // Banca
    o.r(92, 6, 18, 6, 0xa87a56);
    o.r(92, 6, 18, 1, 0xd0a478);
    o.r(92, 14, 1, 8, 0x7a5644);
    o.r(109, 14, 1, 8, 0x7a5644);
    for k in 0..10 {
        let c = if k % 2 == 0 { toldo } else { 0xfaf4e2 };
        o.r(91 + k * 2, 17, 2, 3, c);
        o.r(91 + k * 2, 14, 2, 1, mix(c, 0x20242c, 0.25));
    }
    for k in 0..if e.lembranca { 2 } else { 5 } {
        o.r(94 + k * 3, 8, 2, 2, mercadoria);
    }
    let (roupa, pele, cabelo) = p.cores;
    figura(o, 99, 0, (roupa, pele, cabelo), 9, false);
    o.r(92, 5, 18, 5, 0xa87a56);
    o.t.brilho(o.x + 100, o.y - 11, 16, 0.5);
    o.lampiao(116);
    o.banco(121);
    // Bicho da casa
    let r = hash(i as i64, 431);
    let bx = 123 + (r >> 4) as i32 % 5;
    let rabo = i32::from((o.t.t * 2.0).sin() > 0.4);
    if r.is_multiple_of(2) {
        let c = [0xe09a4c, 0x3c3c44, 0xd8d0c0][(r >> 8) as usize % 3];
        o.r(bx, 8, 4, 2, c);
        o.r(bx + 4, 9, 2, 2, c);
        o.r(bx + 4, 10, 1, 1, c);
        o.r(bx - 1, 8 + rabo, 1, 2, c);
    } else {
        for k in 0..3 {
            let bica = i32::from((o.t.t * 2.6 + k as f32 * 2.0).sin() > 0.2);
            o.r(bx + 9 + k * 4, 2 + bica, 2, 1, 0x8a94a0);
            o.r(bx + 9 + k * 4 + 2, 3 - (1 - bica) * 2, 1, 1, 0x5c6874);
        }
    }
    // Chefe da estação: levanta a bandeira verde quando o trem vai sair
    let sai = e.resta.is_some_and(|s| s < 6.0);
    figura(o, 141, 0, (0x2c4468, 0xd79c6c, 0xe8e2d2), 3, false);
    o.r(140, 10, 5, 1, 0xc4573f);
    if sai {
        let o2 = ((o.t.t * 6.0).sin() * 1.2) as i32;
        o.r(145, 15, 1, 9, 0x5a5048);
        o.r(146, 15 + o2, 5, 4, 0x3fa35c);
    } else {
        o.r(145, 6, 1, 5, 0x5a5048);
        o.r(145, 6, 2, 3, 0xc4573f);
    }
    // Sinal de saída
    o.r(152, 22, 1, 22, 0x40505a);
    o.r(151, 25, 3, 7, 0x20282c);
    let (h, c) = if sai { (20, 0x5cf08c) } else { (24, 0xff5a44) };
    for k in 0..2 {
        o.t.cru(o.x + 152, o.y - h + k, c);
    }
    o.t.brilho(o.x + 152, o.y - h, 7, 0.4);
}

fn plataforma(o: &mut Obra, i: usize, e: &Espera) {
    // Cargas encostadas na ponta de lá
    let mut cx = LARGURA - 6;
    for especie in &e.cargas {
        cx -= match especie {
            Especie::Liquido => {
                for k in 0..2 {
                    o.r(cx - k * 5, 6, 4, 6, 0x4c7a94);
                    o.r(cx - k * 5, 5, 4, 1, 0xc9c6bc);
                    o.r(cx - k * 5, 2, 4, 1, 0xc9c6bc);
                }
                11
            }
            Especie::Malote => {
                for (k, h) in [(0, 0), (5, 0), (2, 3)] {
                    o.r(cx - k, 4 + h, 5, 4, 0xe6d6ae);
                    o.r(cx - k + 1, 3 + h, 3, 1, 0xc4573f);
                }
                12
            }
            Especie::Granel => {
                for k in 0..5 {
                    o.r(cx - 6 + k, 1 + k, 11 - k * 2, 1, if k % 2 == 0 { 0x8a7a66 } else { 0x6e6254 });
                }
                13
            }
            _ => {
                for (k, h) in [(0, 0), (6, 0), (3, 5)] {
                    o.r(cx - k, 5 + h, 5, 5, 0xc8945c);
                    o.r(cx - k, 5 + h, 5, 1, 0xe0b47c);
                    o.r(cx - k + 2, 4 + h, 1, 4, 0x8f6446);
                }
                13
            }
        };
        if cx < 50 {
            break;
        }
    }
    for k in 0..e.gente.min(7) as i32 {
        let h = hash(i as i64 * 40 + i64::from(k), 411);
        let x = 5 + k * 9 + (h % 5) as i32;
        const ROUPA: [Rgb; 6] = [0xc4573f, 0x3f7f8c, 0xe0a94c, 0x6b8a54, 0x8a5f94, 0xd9c8a4];
        const PELE: [Rgb; 4] = [0xf0c49a, 0xd79c6c, 0xa86c48, 0x7a4c34];
        const CABELO: [Rgb; 4] = [0x2b2320, 0x6a4430, 0xb9b4ac, 0xc98a4a];
        let cor = (ROUPA[(h >> 8) as usize % 6], PELE[(h >> 14) as usize % 4], CABELO[(h >> 18) as usize % 4]);
        figura(o, x, 0, cor, h >> 24, (h >> 30).is_multiple_of(4));
    }
    for (k, q) in e.pessoas.iter().enumerate() {
        // Na beira da plataforma, um passo à frente dos outros
        let x = 5 + k as i32 * 15;
        gente::corpo(o.t, o.x + x, o.y, *q, Pose::Parado, o.t.t);
        if e.reservas.contains(q) {
            // Já tem passagem: segura o bilhete
            o.r(x + 5, 8, 3, 2, 0xf7efd3);
            o.r(x + 6, 8, 1, 1, 0xc4573f);
            continue;
        }
        // Um balão chama a atenção sem gritar
        let pula = i32::from((o.t.t * 3.0 + k as f32).sin() > 0.3);
        o.r(x - 1, 20 + pula, 5, 6, 0xf7efd3);
        o.r(x + 1, 14 + pula, 1, 1, 0xf7efd3);
        o.r(x + 1, 19 + pula, 1, 2, 0xc4573f);
        o.r(x + 1, 16 + pula, 1, 1, 0xc4573f);
    }
}

fn figura(o: &mut Obra, x: i32, baixo: i32, (roupa, pele, cabelo): (Rgb, Rgb, Rgb), k: u64, mala: bool) {
    let respira = i32::from((o.t.t * 1.6 + k as f32 * 1.3).sin() > 0.6);
    let h = 9 - baixo;
    o.r(x, 3, 1, 3, 0x3c4a54);
    o.r(x + 2, 3, 1, 3, 0x3c4a54);
    o.r(x, h - 3, 3, h - 5, roupa);
    o.r(x + 2, h - 3, 1, h - 5, mix(roupa, 0x20303c, 0.3));
    o.r(x, h - 1 + respira, 3, 2, pele);
    o.r(x, h + respira, 3, 1, cabelo);
    o.r(x, h - 1 + respira, 1, 1, cabelo);
    if mala {
        o.r(x + 4, 3, 4, 3, 0x8f6446);
        o.r(x + 5, 4, 2, 1, 0x5a4034);
    }
}
