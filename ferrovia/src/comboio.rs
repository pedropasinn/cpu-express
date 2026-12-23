//! O trem: vagões compridos, com interior à vista, e seis locomotivas de verdade.
//! Alturas contam para cima a partir do trilho.
use crate::epoca::Epoca;
use crate::gente;
use crate::historias::Maquina;
use crate::paisagem::Tela;
use crate::trem::{Carro, Especie, Tipo};
use cpu_express::art::Weather;
use cpu_express::canvas::Canvas;
use cpu_express::rng::hash;
use cpu_express::theme::{Rgb, mix};

#[path = "comboio_antigo.rs"]
mod antigo;

/// Comprimento de um vagão com engate e da locomotiva com tênder.
pub const PASSO: i32 = 62;
pub const CORPO: i32 = PASSO - 4;
pub const MAQUINA: i32 = 100;

const FERRO: Rgb = 0x2c363c;
const ACO: Rgb = 0x8d999c;
const OURO: Rgb = 0xe9bd5c;
const CREME: Rgb = 0xf5e6c0;
const NOITE: Rgb = 0x18222c;
const LUZ: Rgb = 0xffd27a;
const VIDRO: Rgb = 0x86b2bf;

#[derive(Clone, Copy, Default)]
pub struct Marcha {
    pub dist: f64,
    pub vel: f32,
    pub cpu: f32,
}

struct Peca<'a, 'b> {
    t: &'a mut Tela<'b>,
    x: i32,
    y: i32,
    /// A caixa sobe um pixel quando a roda passa na emenda do trilho.
    s: i32,
    m: Marcha,
}

impl Peca<'_, '_> {
    fn r(&mut self, x: i32, topo: i32, w: i32, h: i32, c: Rgb) {
        self.t.r(self.x + x, self.y - topo - self.s, w, h, c);
    }
    /// Luz própria: não escurece com a noite.
    fn aceso(&mut self, x: i32, topo: i32, w: i32, h: i32, c: Rgb) {
        for yy in 0..h {
            for xx in 0..w {
                self.t.cru(self.x + x + xx, self.y - topo - self.s + yy, c);
            }
        }
    }
    fn casco(&mut self, x: i32, topo: i32, w: i32, h: i32, c: Rgb) {
        self.r(x, topo, w, h, c);
        self.r(x, topo, w, 1, mix(c, 0xffe9b8, 0.35));
        self.r(x, topo - h + 2, w, 2, mix(c, NOITE, 0.34));
        self.r(x, topo, 1, h, mix(c, 0xffe9b8, 0.22));
        self.r(x + w - 1, topo, 1, h, mix(c, NOITE, 0.4));
    }
    fn teto(&mut self, x: i32, topo: i32, w: i32, c: Rgb) {
        self.r(x - 1, topo + 1, w + 2, 1, mix(c, NOITE, 0.45));
        self.r(x, topo + 2, w, 1, c);
        self.r(x + 2, topo + 3, w - 4, 1, mix(c, 0xffe9b8, 0.35));
    }
    fn lanternim(&mut self, x: i32, topo: i32, w: i32, c: Rgb) {
        self.r(x, topo + 1, w, 1, mix(c, NOITE, 0.2));
        self.r(x - 1, topo + 2, w + 2, 1, mix(c, 0xffe9b8, 0.2));
        for k in (1..w - 1).step_by(4) {
            if self.t.escuro() {
                self.aceso(x + k, topo + 1, 2, 1, LUZ);
            } else {
                self.r(x + k, topo + 1, 2, 1, VIDRO);
            }
        }
    }
    fn roda(&mut self, cx: i32, raio: i32, aro: Rgb) {
        let (px, py) = (self.x + cx, self.y - 1 - raio);
        let lim = raio * raio + raio / 2 + i32::from(raio > 2);
        for y in -raio..=raio {
            for x in -raio..=raio {
                let d = x * x + y * y;
                if d <= lim {
                    let borda = d > (raio - 1) * (raio - 1) + (raio - 1) / 2;
                    self.t.p(px + x, py + y, if borda { aro } else { FERRO });
                }
            }
        }
        // Raios que giram de verdade com a distância andada
        let a = (self.m.dist / f64::from(raio)).rem_euclid(std::f64::consts::TAU) as f32;
        let n = if raio > 3 { 5 } else { 2 };
        for k in 0..n {
            let b = a + k as f32 * std::f32::consts::TAU / n as f32;
            for q in 1..raio {
                let (dx, dy) = ((b.cos() * q as f32).round() as i32, (b.sin() * q as f32).round() as i32);
                self.t.p(px + dx, py + dy, mix(aro, FERRO, 0.25));
            }
        }
        self.t.p(px, py, 0xd8cfb8);
    }
    fn truque(&mut self, x: i32) {
        self.t.r(self.x + x - 2, self.y - 6, 15, 2, 0x3d474c);
        self.roda(x, 2, ACO);
        self.roda(x + 10, 2, ACO);
        self.t.r(self.x + x, self.y - 4, 11, 1, 0x56636a);
        self.t.r(self.x + x + 4, self.y - 5, 3, 3, 0x6d7a80);
    }
    fn chassi(&mut self, l: i32) {
        self.t.r(self.x - 2, self.y - 6, l + 4, 1, 0x4a5358);
        self.r(0, 7, l, 2, FERRO);
        self.truque(4);
        self.truque(l - 15);
        if l > 48 {
            // Tirante, bateria e reservatório de ar
            self.t.r(self.x + l / 2 - 8, self.y - 5, 7, 3, 0x46525a);
            self.t.r(self.x + l / 2 + 2, self.y - 5, 8, 2, 0x6d7a80);
            self.t.r(self.x + l / 2 + 2, self.y - 5, 8, 1, 0x9aa6a8);
        }
    }
    fn sanfona(&mut self, l: i32) {
        self.r(l, 18, 4, 12, 0x3a3436);
        self.r(l + 1, 18, 1, 12, 0x5c5254);
        self.r(l + 3, 18, 1, 12, 0x5c5254);
    }
    fn vidro(&mut self, x: i32, topo: i32, w: i32, h: i32, k: i32) {
        if self.t.escuro() {
            self.aceso(x, topo, w, h, LUZ);
            self.aceso(x, topo, w, 1, 0xffe7a8);
        } else {
            self.r(x, topo, w, h, VIDRO);
            // O reflexo da paisagem corre pelas janelas
            let q = (self.m.dist as i32 / 3 + k * 7).rem_euclid(23);
            if q < w {
                self.r(x + q, topo, 1, h, 0xc9e2e2);
            }
            self.r(x, topo, w, 1, 0x5b8290);
        }
    }
    fn pessoa(&mut self, x: i32, topo: i32, k: i64) {
        let h = hash(k, 611);
        let pele = [0xf0c49a, 0xd79c6c, 0xa86c48, 0x7a4c34][(h & 3) as usize];
        let cabelo = [0x2b2320, 0x6a4430, 0xc9c2b4, 0x9c4a2c][(h >> 3 & 3) as usize];
        let roupa = [0xc4573f, 0x3f7f8c, 0xe0a94c, 0x6b8a54, 0x8a5f94][(h >> 6) as usize % 5];
        let olha = i32::from((self.t.t * 0.5 + (h >> 10 & 15) as f32).sin() > 0.5);
        self.r(x, topo, 2, 1, cabelo);
        self.r(x, topo - 1, 2, 2, pele);
        self.r(x + olha, topo - 1, 1, 1, mix(pele, cabelo, 0.5));
        self.r(x - 1, topo - 3, 4, 1, roupa);
    }
    fn porta(&mut self, x: i32, c: Rgb) {
        self.r(x, 17, 5, 10, mix(c, NOITE, 0.25));
        self.vidro(x + 1, 16, 3, 4, x);
        self.r(x + 5, 15, 1, 7, OURO);
        self.t.r(self.x + x, self.y - 5, 5, 1, 0x6d7a80);
    }
    fn vapor(&mut self, x: i32, topo: i32, n: i32) {
        for i in 0..n {
            let s = (self.t.t * 1.2 + i as f32 * 0.8).sin();
            let (px, py) = (self.x + x - i * (1 + self.m.vel as i32 / 45) + s as i32, self.y - topo - i / 4);
            // Cada baforada engorda enquanto se desfaz.
            let raio = 1 + i / 5;
            for dy in -raio..=raio {
                for dx in -raio..=raio {
                    if dx * dx + dy * dy <= raio * raio {
                        self.t.mistura(px + dx, py + dy, 0xe9e6dc, 0.26 * (1.0 - i as f32 / n as f32));
                    }
                }
            }
        }
    }

    // ---- vagões -----------------------------------------------------------

    /// Fileira de janelas com gente dentro, na proporção de quem embarcou.
    #[allow(clippy::too_many_arguments)]
    fn janelas(&mut self, x: i32, ate: i32, w: i32, topo: i32, h: i32, gente: i32, k: i64) {
        let passo = w + 2;
        let n = ((ate - x) / passo).max(1);
        let sobra = (ate - x - n * passo + 2) / 2;
        for i in 0..n {
            let jx = x + sobra + i * passo;
            self.r(jx - 1, topo + 1, w + 2, h + 2, CREME);
            self.vidro(jx, topo, w, h, i);
            // Espalha quem embarcou em vez de encher da ponta
            if (i * 5 + k as i32).rem_euclid(n) < gente.min(n) {
                self.pessoa(jx + (w - 2) / 2, topo - 1, k * 31 + i64::from(i));
            }
            self.r(jx - 1, topo - h, w + 2, 1, 0xc8b48c);
        }
    }

    fn vagao(&mut self, l: i32, tipo: Tipo, carga: Option<(Especie, u32)>, k: i64) {
        if self.vagao_antigo(l, tipo, carga, k) {
            return;
        }
        self.chassi(l);
        let gente = carga.map_or(0, |c| c.1.div_ceil(3).max(1) as i32);
        match tipo {
            Tipo::Passageiros => {
                let c = 0xa33d33;
                self.casco(0, 18, l, 12, c);
                self.r(0, 17, l, 7, CREME);
                self.r(0, 10, l, 1, OURO);
                self.teto(0, 18, l, 0x4e5f62);
                self.lanternim(6, 21, l - 12, 0x4e5f62);
                self.porta(1, c);
                self.porta(l - 7, c);
                self.janelas(8, l - 8, 5, 16, 5, gente, k);
                self.sanfona(l);
            }
            Tipo::Restaurante => {
                let c = 0x2f6655;
                self.casco(0, 18, l, 12, c);
                self.r(0, 10, l, 1, OURO);
                self.r(0, 8, l, 1, OURO);
                self.teto(0, 18, l, 0x7a4a3c);
                // Cozinha: janelinha, chaminé e fumaça
                self.vidro(3, 16, 4, 4, 0);
                self.r(9, 17, 1, 10, mix(c, NOITE, 0.4));
                self.r(4, 24, 3, 4, 0x8a5a4c);
                self.r(3, 25, 5, 1, 0x5a3a34);
                self.vapor(5, 26, 12);
                let n = (l - 13) / 15;
                for i in 0..n {
                    let jx = 12 + i * 15;
                    self.r(jx - 1, 18, 14, 8, OURO);
                    self.vidro(jx, 17, 12, 6, i);
                    // Mesa posta, abajur e um casal
                    self.r(jx + 4, 13, 4, 1, 0xfaf4e2);
                    self.r(jx + 5, 12, 1, 1, 0x7a5644);
                    self.aceso(jx + 5, 15, 2, 1, 0xff9c5c);
                    self.pessoa(jx + 1, 15, k * 17 + i64::from(i) * 2);
                    if (i64::from(i) + k) % 2 == 0 {
                        self.pessoa(jx + 9, 15, k * 17 + i64::from(i) * 2 + 1);
                    }
                }
                // O garçom vai e volta pelo corredor
                let vai = ((self.t.t * 0.35).sin() * 0.5 + 0.5) * (l - 26) as f32;
                self.r(12 + vai as i32, 16, 2, 2, 0xd79c6c);
                self.r(12 + vai as i32, 14, 2, 2, 0xfaf4e2);
                self.sanfona(l);
            }
            Tipo::Dormitorio => {
                let c = 0x2f4a7c;
                self.casco(0, 18, l, 12, c);
                self.r(0, 17, l, 1, OURO);
                self.r(0, 9, l, 1, OURO);
                self.teto(0, 18, l, 0x39434e);
                self.lanternim(10, 21, l - 20, 0x39434e);
                self.porta(1, c);
                let n = (l - 10) / 8;
                for i in 0..n {
                    let jx = 9 + i * 8;
                    self.r(jx - 1, 16, 7, 6, 0xd8c48c);
                    self.vidro(jx, 15, 5, 4, i);
                    let dorme = (i * 3 + k as i32).rem_euclid(n) < gente;
                    if dorme {
                        // Cortina fechada até a metade; um Z sobe de vez em quando
                        self.r(jx, 15, 5, 2, 0x9c3f4c);
                        self.pessoa(jx + 1, 13, k * 13 + i64::from(i));
                    } else {
                        self.r(jx, 15, 1, 4, 0x9c3f4c);
                        self.r(jx + 4, 15, 1, 4, 0x9c3f4c);
                    }
                }
                self.r(l / 2 - 1, 8, 3, 1, OURO);
                self.sanfona(l);
            }
            Tipo::Panoramico => {
                let c = 0x2c7f80;
                self.casco(0, 13, l, 7, c);
                self.r(0, 10, l, 1, CREME);
                // Cúpula de vidro de ponta a ponta
                let noite = self.t.escuro();
                for i in 0..10 {
                    let rec = [5, 3, 2, 1, 1, 0, 0, 0, 0, 0][i as usize];
                    let cor = mix(if noite { 0xd8b070 } else { 0xa9d3d8 }, 0x4f8c98, i as f32 * 0.06);
                    if noite {
                        self.aceso(3 + rec, 23 - i, l - 6 - rec * 2, 1, cor);
                    } else {
                        self.r(3 + rec, 23 - i, l - 6 - rec * 2, 1, cor);
                    }
                }
                for i in 0..(l - 12) / 7 {
                    let px = 7 + i * 7;
                    self.r(px - 1, 17, 1, 4, 0x8a4a34);
                    self.r(px - 1, 15, 4, 2, 0xb5593f);
                    if (i * 3 + k as i32).rem_euclid((l - 12) / 7) < gente {
                        self.pessoa(px + 1, 18, k * 11 + i64::from(i));
                    }
                }
                for px in (3..l - 3).step_by(9) {
                    self.r(px, 22, 1, 9, 0xe6efe8);
                }
                self.r(7, 24, l - 14, 1, 0xe6efe8);
                self.r(9, 22, l / 3, 1, 0xf4fbf6);
                self.sanfona(l);
            }
            Tipo::Correio => {
                let c = 0xd0963a;
                self.casco(0, 18, l, 12, c);
                self.r(0, 10, l, 3, 0x34557c);
                self.teto(0, 18, l, 0x4e5f62);
                for px in [4, l - 9] {
                    self.r(px - 1, 17, 7, 6, 0x7a5a30);
                    self.vidro(px, 16, 5, 4, px);
                    self.r(px + 1, 16, 1, 4, 0x4a5358);
                    self.r(px + 3, 16, 1, 4, 0x4a5358);
                }
                // Porta de correr: aberta quando há malotes
                let m = l / 2;
                self.r(m - 8, 17, 16, 10, 0x4a3a34);
                if carga.is_some() {
                    for (dx, dy) in [(-7, 0), (-3, 0), (1, 0), (-5, 3), (-1, 3)] {
                        self.r(m + dx, 11 + dy, 4, 3, 0xe6d6ae);
                        self.r(m + dx + 1, 12 + dy, 2, 1, 0xc4573f);
                    }
                    self.pessoa(m + 4, 15, k + 5);
                    self.r(m + 3, 12, 4, 4, 0x34557c);
                } else {
                    self.r(m - 8, 17, 15, 10, mix(c, NOITE, 0.12));
                    self.r(m - 1, 17, 1, 10, mix(c, NOITE, 0.4));
                }
                // Envelope pintado na lateral
                let e = if l > 50 { 12 } else { 11 };
                self.r(e, 16, 7, 5, 0xfaf4e2);
                for (dx, dy) in [(0, 0), (1, 1), (2, 2), (3, 2), (4, 2), (5, 1), (6, 0)] {
                    self.r(e + dx, 16 - dy, 1, 1, 0xc4573f);
                }
                self.lanternim(l / 2 - 8, 21, 16, 0x4e5f62);
            }
            Tipo::Cargueiro => {
                self.r(0, 9, l, 2, 0x7a5644);
                self.r(0, 9, l, 1, 0xa87a56);
                for px in (0..l).step_by(9) {
                    self.r(px, 13, 1, 5, 0x5a4a44);
                }
                if carga.is_some() {
                    let mut px = 2;
                    let mut i = 0;
                    while px < l - 9 {
                        let h = hash(k * 9 + i, 621);
                        let w = (9 + (h % 8) as i32).min(l - 2 - px);
                        let alto = 7 + (h >> 4 & 3) as i32;
                        match h >> 8 & 3 {
                            0 => {
                                // Lona amarrada
                                let c = [0x3f7f78, 0x4c6a94, 0x8a5f4c][(h >> 12) as usize % 3];
                                self.casco(px, 9 + alto - 1, w, alto - 1, c);
                                self.r(px + 2, 9 + alto, w - 4, 1, mix(c, 0xffe9b8, 0.3));
                                for q in (2..w - 1).step_by(4) {
                                    self.r(px + q, 8 + alto, 1, alto - 1, mix(c, NOITE, 0.35));
                                }
                            }
                            1 => {
                                // Contêiner corrugado
                                let c = [0xc4573f, 0xd98a48, 0x4c7a94, 0x6d9459][(h >> 12) as usize % 4];
                                self.casco(px, 9 + alto, w, alto, c);
                                for q in (1..w - 1).step_by(2) {
                                    self.r(px + q, 8 + alto, 1, alto - 2, mix(c, NOITE, 0.16));
                                }
                                self.r(px + 2, 7 + alto, 4, 1, 0xf5e6c0);
                            }
                            _ => {
                                // Caixotes empilhados
                                for (qy, sobe) in [(0, 0), (5, 1)] {
                                    if qy < alto - 2 {
                                        for q in (sobe..w - 4).step_by(5) {
                                            self.casco(px + q, 14 + qy, 5, 5, 0xc8945c);
                                            self.r(px + q + 2, 13 + qy, 1, 3, 0x8f6446);
                                        }
                                    }
                                }
                            }
                        }
                        px += w + 1;
                        i += 1;
                    }
                }
            }
            Tipo::Tanque => {
                let c = 0xd9d4c2;
                for (i, k) in
                    [0.0, 0.35, 0.2, 0.0, -0.1, -0.16, -0.24, -0.34, -0.45, -0.55, -0.62].into_iter().enumerate()
                {
                    let i = i as i32;
                    let rec = match i {
                        0 | 10 => 3,
                        1 | 9 => 1,
                        _ => 0,
                    };
                    let cor = if k >= 0.0 { mix(c, 0xffffff, k) } else { mix(c, 0x3a4c5c, -k) };
                    self.r(2 + rec, 19 - i, l - 4 - rec * 2, 1, cor);
                }
                for px in [8, l / 2 - 8, l / 2 + 7, l - 9] {
                    self.r(px, 19, 1, 11, 0x9a9788);
                }
                self.r(3, 14, l - 6, 2, 0xc4573f);
                self.r(l / 2 - 5, 22, 10, 3, 0xb9b4a2);
                self.r(l / 2 - 4, 23, 8, 1, 0xe9e4d2);
                self.r(6, 20, l - 12, 1, 0x5a6468);
                for q in (6..l - 6).step_by(6) {
                    self.r(q, 22, 1, 2, 0x5a6468);
                }
                self.r(6, 22, l / 2 - 12, 1, 0x7a868a);
                self.r(l / 2 + 6, 22, l / 2 - 12, 1, 0x7a868a);
                for q in 0..6 {
                    self.r(l / 2 + 3, 18 - q * 2, 3, 1, 0x5a6468);
                }
                // Losango de aviso
                for (i, w) in [1, 3, 5, 3, 1].into_iter().enumerate() {
                    self.r(14 - w / 2, 16 - i as i32, w, 1, OURO);
                }
                self.r(14, 15, 1, 2, FERRO);
            }
            Tipo::Gondola => {
                if carga.is_some() {
                    let (a, b) =
                        [(0x39393d, 0x6a6a6c), (0xa8643c, 0xd08c58), (0xcdb98a, 0xf0e0b4)][k.rem_euclid(3) as usize];
                    for q in 3..l - 3 {
                        let monte = ((q as f32 / l as f32 * 9.4).sin().abs() * 3.5) as i32;
                        let alto = 1 + monte + (hash(i64::from(q) + k * 80, 631) & 1) as i32;
                        self.r(q, 17 + alto, 1, alto + 1, if hash(i64::from(q), 632) & 3 == 0 { b } else { a });
                    }
                }
                let c = 0x8c4438;
                self.casco(0, 17, l, 11, c);
                self.r(0, 17, l, 1, 0xc9745c);
                for px in (3..l - 2).step_by(6) {
                    self.r(px, 16, 2, 9, mix(c, NOITE, 0.26));
                    self.r(px, 16, 1, 9, mix(c, 0xffe9b8, 0.18));
                }
                self.r(l / 2 - 7, 14, 14, 4, mix(c, NOITE, 0.1));
                self.r(l / 2 - 5, 13, 3, 2, CREME);
                self.r(l / 2 - 1, 13, 2, 2, CREME);
                self.r(l / 2 + 2, 13, 4, 2, CREME);
            }
        }
    }

    // ---- locomotivas ------------------------------------------------------

    fn maquinista(&mut self, x: i32, topo: i32) {
        self.r(x, topo, 3, 1, 0x34557c);
        self.r(x, topo - 1, 3, 2, 0xe0ac7e);
        self.r(x - 1, topo - 3, 4, 2, 0x4c6a94);
    }

    fn tender(&mut self, c: Rgb, faixa: Rgb) {
        self.chassi(32);
        for q in 3..29 {
            let alto = 1 + ((q as f32 * 0.21).sin().abs() * 3.0) as i32 + (hash(i64::from(q), 641) & 1) as i32;
            self.r(q, 18 + alto, 1, alto + 1, if q % 5 == 0 { 0x6a6a6c } else { 0x2e2e34 });
        }
        self.casco(0, 18, 32, 12, c);
        self.r(2, 16, 28, 1, faixa);
        self.r(2, 9, 28, 1, faixa);
        self.r(2, 16, 1, 8, faixa);
        self.r(29, 16, 1, 8, faixa);
        // Estrela da companhia
        for (dx, dy, w) in [(0, 0, 1), (-2, 1, 5), (-1, 2, 3), (-1, 3, 1), (1, 3, 1)] {
            self.r(16 + dx, 14 - dy, w, 1, faixa);
        }
    }

    fn vapor_maquina(&mut self, tipo: Maquina) {
        let (caldeira, faixa, aro, saia) = match tipo {
            Maquina::Pedreiras => (0x3a4248, 0xd98a48, 0xb8573f, 0x8c4438),
            Maquina::Expresso => (0x2f5488, OURO, 0xd9d4c2, 0x2f5488),
            _ => (0x24604e, OURO, 0xc4573f, 0xa33d33),
        };
        self.tender(caldeira, faixa);
        let s = self.s;
        self.s = 0;
        // Fornalha acesa por baixo da cabine: brilha com a CPU
        let brasa = 0.35 + 0.6 * self.m.cpu + 0.08 * (self.t.t * 9.0).sin();
        self.r(34, 7, 58, 2, FERRO);
        self.r(37, 6, 8, 2, mix(0x5a2c20, 0xff9c3c, brasa.min(1.0)));
        let (raio, eixos): (i32, &[i32]) = match tipo {
            Maquina::Pedreiras => (3, &[49, 57, 65, 73]),
            Maquina::Expresso => (5, &[51, 63, 75]),
            _ => (4, &[50, 60, 70]),
        };
        self.roda(39, 2, aro);
        for e in eixos {
            self.roda(*e, raio, aro);
        }
        self.roda(81, 2, aro);
        self.roda(88, 2, aro);
        // Cabine
        self.s = s;
        self.casco(34, 23, 15, 16, saia);
        self.r(36, 21, 5, 6, CREME);
        self.r(43, 21, 4, 6, CREME);
        self.vidro(37, 20, 3, 4, 3);
        self.vidro(44, 20, 2, 4, 5);
        self.maquinista(37, 20);
        self.r(36, 13, 11, 1, faixa);
        self.r(36, 9, 11, 1, faixa);
        self.r(32, 24, 19, 1, mix(saia, NOITE, 0.5));
        self.r(33, 25, 17, 1, 0x4e5f62);
        self.r(35, 26, 13, 1, 0x7d8f90);
        // Caldeira com volume de cilindro
        for (i, k) in [0.10, 0.42, 0.22, 0.06, 0.0, -0.10, -0.2, -0.32, -0.44, -0.55].into_iter().enumerate() {
            let cor = if k >= 0.0 { mix(caldeira, 0xf4f0d0, k) } else { mix(caldeira, 0x0c161c, -k) };
            self.r(49, 21 - i as i32, 31, 1, cor);
            self.r(80, 21 - i as i32, 10, 1, mix(cor, 0x20282e, 0.72));
        }
        for bx in [54, 62, 70, 79] {
            self.r(bx, 21, 1, 10, faixa);
        }
        self.r(50, 18, 38, 1, 0xc9c6bc);
        self.r(49, 11, 42, 1, 0xa8553f);
        // Domos, sino, válvulas e chaminé
        self.r(56, 24, 6, 3, faixa);
        self.r(57, 25, 4, 1, mix(faixa, 0xffffff, 0.4));
        self.r(66, 23, 5, 2, caldeira);
        self.r(67, 24, 3, 1, mix(caldeira, 0xf4f0d0, 0.3));
        self.r(74, 24, 1, 3, 0x5a5048);
        self.r(73, 23, 3, 2, OURO);
        self.r(52, 23, 1, 2, OURO);
        if tipo == Maquina::Expresso {
            // Carenagem: capô baixo e nariz em cunha
            self.r(50, 23, 36, 2, caldeira);
            self.r(50, 23, 36, 1, mix(caldeira, 0xf4f0d0, 0.35));
            self.r(82, 25, 6, 2, FERRO);
            for i in 0..12 {
                self.r(88, 21 - i, 2 + i * 2 / 3, 1, mix(caldeira, 0xf4f0d0, 0.25 - i as f32 * 0.03));
            }
            self.r(50, 15, 44, 1, 0xf5e6c0);
            self.r(50, 13, 45, 1, OURO);
        } else {
            self.r(82, 27, 4, 6, FERRO);
            self.r(81, 28, 6, 1, 0x56636a);
            self.r(81, 29, 6, 1, faixa);
            self.r(82, 27, 1, 5, 0x56636a);
            self.r(90, 20, 1, 8, 0x56636a);
            self.r(91, 18, 1, 4, OURO);
        }
        // Farol
        self.r(89, 24, 4, 4, 0x3d474c);
        if self.t.escuro() {
            self.aceso(92, 24, 2, 4, 0xfff3c4);
        } else {
            self.r(92, 24, 2, 4, 0xf7efd3);
        }
        // Cilindro, cruzeta e bielas presas às rodas
        self.s = 0;
        self.r(79, 10, 10, 5, 0x56636a);
        self.r(79, 10, 10, 1, 0x9aa6a8);
        self.r(80, 8, 8, 1, faixa);
        let a = (self.m.dist / f64::from(raio)).rem_euclid(std::f64::consts::TAU) as f32;
        let braco = raio as f32 - 1.4;
        let (dx, dy) = ((a.cos() * braco).round() as i32, (a.sin() * braco).round() as i32);
        let (e0, en) = (eixos[0], eixos[eixos.len() - 1]);
        let yb = raio + 1 - dy;
        self.r(e0 + dx, yb, en - e0 + 1, 1, 0xd8dcd6);
        for e in eixos {
            self.r(e + dx, yb, 1, 1, OURO);
        }
        let cruz = 76 + dx;
        let pino = eixos[eixos.len() / 2] + dx;
        for i in 0..=(cruz - pino).max(1) {
            let y = yb as f32 + (7 - yb) as f32 * i as f32 / (cruz - pino).max(1) as f32;
            self.r(pino + i, y.round() as i32, 1, 1, 0xf2f2ea);
        }
        self.r(cruz, 8, 3, 2, ACO);
        self.r(cruz + 2, 7, (80 - cruz).max(1), 1, ACO);
        // Limpa-trilhos
        self.r(89, 7, 5, 2, saia);
        for i in 0..5 {
            self.r(91 + i / 2, 5 - i, 3 + i, 1, if i % 2 == 0 { saia } else { mix(saia, CREME, 0.35) });
        }
        // Purga de vapor ao arrancar
        if self.m.vel > 0.5 && self.m.vel < 34.0 {
            for i in 0..26 {
                let q = (self.t.t * 14.0 + i as f32 * 3.1) % 16.0;
                let (px, py) = (self.x + 86 - q as i32 + i % 5, self.y - 2 - (i * 7 % 6));
                self.t.mistura(px, py, 0xffffff, 0.6 * (1.0 - q / 16.0));
                self.t.mistura(px + 1, py, 0xffffff, 0.45 * (1.0 - q / 16.0));
            }
        }
    }

    fn farois(&mut self, x: i32, topo: i32) {
        if self.t.escuro() {
            self.aceso(x, topo, 2, 2, 0xfff3c4);
        } else {
            self.r(x, topo, 2, 2, 0xf7efd3);
        }
    }

    fn eletrica(&mut self) {
        let c = 0x2f7a5c;
        self.r(2, 7, 94, 2, FERRO);
        for x in [6, 16, 26, 60, 70, 80] {
            self.roda(x + 3, 3, ACO);
        }
        self.t.r(self.x + 6, self.y - 5, 27, 1, 0x56636a);
        self.t.r(self.x + 60, self.y - 5, 27, 1, 0x56636a);
        self.r(40, 6, 16, 3, 0x46525a);
        self.casco(3, 20, 92, 14, c);
        self.r(3, 14, 92, 2, CREME);
        self.r(3, 9, 92, 1, OURO);
        self.teto(5, 20, 88, 0x5a666a);
        for q in (22..76).step_by(5) {
            self.r(q, 18, 3, 3, 0x1f5442);
            self.r(q, 18, 3, 1, 0x4a9676);
        }
        for x in [6, 86] {
            self.r(x - 1, 20, 8, 6, CREME);
            self.vidro(x, 19, 6, 4, x);
        }
        self.maquinista(88, 19);
        // Pantógrafos em losango, com faísca no fio
        for x in [22, 68] {
            for i in 0..4 {
                self.r(x + i, 24 + i, 1, 1, 0xc4573f);
                self.r(x + 9 - i, 24 + i, 1, 1, 0xc4573f);
            }
            self.r(x, 28, 10, 1, 0xd8dcd6);
            if hash((self.t.t * 12.0) as i64, 651 + i64::from(x)).is_multiple_of(23) && self.m.vel > 5.0 {
                self.aceso(x + 4, 30, 3, 2, 0xd4f1ff);
            }
        }
        self.r(40, 24, 12, 2, 0x8d999c);
        self.farois(94, 13);
        self.farois(94, 22);
        self.r(94, 8, 4, 3, 0xc4573f);
    }

    fn diesel(&mut self) {
        let (c, d) = (0xd9803a, 0x2f4a68);
        self.r(2, 7, 95, 2, FERRO);
        for x in [7, 16, 25, 64, 73, 82] {
            self.roda(x + 2, 3, ACO);
        }
        self.t.r(self.x + 7, self.y - 5, 24, 1, 0x56636a);
        self.t.r(self.x + 64, self.y - 5, 24, 1, 0x56636a);
        self.casco(37, 6, 24, 4, d);
        // Capô do motor com grades e ventiladores
        self.casco(3, 19, 62, 12, c);
        self.r(3, 11, 62, 3, d);
        self.r(3, 12, 62, 1, CREME);
        for q in (8..60).step_by(9) {
            for i in 0..3 {
                self.r(q, 18 - i * 2, 6, 1, mix(c, NOITE, 0.4));
            }
        }
        for x in [14, 30, 46] {
            self.r(x, 21, 8, 2, 0x56636a);
            let gira = (self.t.t * 10.0) as i32 % 6;
            self.r(x + 1 + gira, 21, 1, 1, 0xd8dcd6);
        }
        self.r(24, 23, 3, 4, FERRO);
        // Cabine alta e nariz curto
        self.casco(65, 24, 17, 17, d);
        self.r(64, 25, 19, 1, 0x20303c);
        self.r(65, 26, 17, 1, 0x7d8f90);
        self.r(66, 23, 7, 7, CREME);
        self.vidro(67, 22, 5, 5, 1);
        self.r(75, 23, 6, 7, CREME);
        self.vidro(76, 22, 5, 5, 2);
        self.maquinista(77, 22);
        self.casco(82, 17, 13, 10, c);
        for i in 0..5 {
            self.r(84 + i * 2, 16 - i, 2, 6, if i % 2 == 0 { CREME } else { d });
        }
        self.r(70, 27, 6, 1, OURO);
        for q in (4..64).step_by(8) {
            self.r(q, 12, 1, 5, 0xf0e0b4);
        }
        self.r(4, 13, 60, 1, 0xf0e0b4);
        self.farois(94, 16);
        self.farois(80, 26);
        self.r(94, 8, 4, 4, 0xe9bd5c);
    }

    fn automotriz(&mut self) {
        let c = 0xd8dcd6;
        self.chassi(94);
        for i in 0..15 {
            // Nariz arredondado
            let rec = [6, 4, 3, 2, 1, 1, 0, 0, 0, 0, 0, 1, 1, 2, 3][i as usize];
            self.r(
                0,
                21 - i,
                96 - rec,
                1,
                if i < 2 {
                    0xf6f8f2
                } else if i > 10 {
                    0x98a4a6
                } else {
                    c
                },
            );
        }
        self.r(0, 11, 96, 3, 0xb8433a);
        self.r(0, 8, 95, 1, 0xb8433a);
        for q in (0..92).step_by(3) {
            self.r(q, 7, 1, 1, 0x7a868a);
        }
        self.r(4, 23, 76, 2, 0x8d999c);
        self.r(4, 23, 76, 1, 0xc9d0cc);
        for i in 0..9 {
            self.vidro(6 + i * 8, 18, 6, 5, i);
            if i % 3 != 1 {
                self.pessoa(8 + i * 8, 17, 900 + i64::from(i));
            }
        }
        self.vidro(82, 19, 9, 6, 9);
        self.r(85, 19, 1, 6, c);
        self.maquinista(87, 18);
        self.farois(94, 13);
        self.r(92, 6, 5, 3, 0x46525a);
    }
}

fn salto(m: Marcha, x: i32) -> i32 {
    i32::from(m.vel > 12.0 && (m.dist as i64 + i64::from(x)).rem_euclid(260) < 9)
}

pub fn vagao(t: &mut Tela, x: i32, trilho: i32, i: usize, c: &Carro, m: Marcha) {
    let carga = c.lote.as_ref().map(|l| (l.especie, l.quantos));
    let k = c.lote.as_ref().map_or(i as i64, |l| i64::from(l.quantos) + l.destino as i64 * 7);
    let s = salto(m, x);
    Peca { t: &mut *t, x, y: trilho, s, m }.vagao(
        CORPO,
        c.tipo,
        carga.filter(|_| c.lote.as_ref().is_none_or(|l| l.quem.is_none())),
        k,
    );
    // Quem tem nome ganha uma janela em que dá para reconhecê-lo da outra ponta da mesa.
    if let Some(q) = c.lote.as_ref().and_then(|l| l.quem) {
        let topo = if c.tipo == Tipo::Panoramico { 21 } else { 17 };
        gente::busto(t, x + janela_de(c.tipo), trilho - topo - s, q, t.t);
    }
}

/// Centro da porta por onde se embarca, a partir da esquerda do vagão.
pub fn porta_de(t: Tipo) -> i32 {
    match t {
        Tipo::Passageiros | Tipo::Restaurante | Tipo::Panoramico => 53,
        Tipo::Dormitorio => 3,
        _ => 29,
    }
}

/// Trem parado: a porta aberta, com a luz de dentro e o estribo.
pub fn porta_aberta(t: &mut Tela, x: i32, trilho: i32, c: Tipo) {
    if c.carga() {
        return;
    }
    let x = x + porta_de(c) - 2;
    t.r(x, trilho - 17, 5, 12, 0x2a2024);
    t.r(x + 1, trilho - 16, 3, 10, 0x6a4a34);
    for y in 0..10 {
        t.mistura(x + 1, trilho - 16 + y, 0xffd27a, 0.5);
        t.mistura(x + 2, trilho - 16 + y, 0xffd27a, 0.65);
        t.mistura(x + 3, trilho - 16 + y, 0xffd27a, 0.5);
    }
    t.r(x - 1, trilho - 4, 7, 1, 0xb8bcb4);
    t.r(x, trilho - 2, 5, 1, 0x8d999c);
}

/// Onde fica a janela de quem tem nome.
fn janela_de(t: Tipo) -> i32 {
    if t == Tipo::Dormitorio { 15 } else { 23 }
}

/// Um vagão ampliado `k` vezes, com quem está dentro.
pub fn ampliado(c: &mut Canvas, x: i32, trilho: i32, k: i32, carro: &Carro, tempo: f32) {
    recorte(
        CORPO + 6,
        |t| {
            t.t = tempo;
            vagao(t, 2, 33, 1, carro, Marcha::default());
        },
        |dx, dy, cor| c.rect(x + dx * k, trilho + dy * k, k, k, cor),
    );
}

/// Vagão de serviço de um comando real, com giroflex.
pub fn servico(t: &mut Tela, x: i32, trilho: i32, m: Marcha) {
    let mut p = Peca { t, x, y: trilho, s: salto(m, x), m };
    p.chassi(CORPO);
    p.casco(0, 18, CORPO, 12, 0xe0b13c);
    for q in (0..CORPO - 6).step_by(10) {
        for i in 0..4 {
            p.r(q + i + 1, 10 - i, 5, 1, FERRO);
        }
    }
    p.teto(0, 18, CORPO, 0x4e5f62);
    p.r(6, 16, 22, 6, 0x20303c);
    // Terminal aberto: linhas de texto correndo
    for i in 0..3 {
        let w = 4 + (hash((p.t.t * 3.0) as i64 + i, 661) % 14) as i32;
        p.aceso(8, 15 - i as i32 * 2, w, 1, 0x8fe08c);
    }
    p.vidro(33, 16, 8, 5, 1);
    p.pessoa(36, 15, 77);
    p.porta(46, 0xe0b13c);
    let pisca = (p.t.t * 6.0).sin() > 0.0;
    p.aceso(27, 23, 4, 2, if pisca { 0xffa030 } else { 0x9c5a28 });
}

pub fn maquina(t: &mut Tela, x: i32, trilho: i32, tipo: Maquina, m: Marcha) {
    let mut p = Peca { t, x, y: trilho, s: salto(m, x), m };
    match tipo {
        Maquina::Serra => p.eletrica(),
        Maquina::Porto => p.diesel(),
        Maquina::Campos => p.automotriz(),
        _ if p.t.epoca == Epoca::Abertura => p.mogul(),
        _ => p.vapor_maquina(tipo),
    }
}

/// Outro trem na linha ao lado, em sentido contrário: máquina à esquerda.
pub fn cruzando(t: &mut Tela, x: i32, trilho: i32, semente: u64, m: Marcha) {
    let n = 9 + (semente % 8) as i32;
    let passageiro = semente >> 5 & 3 == 0;
    let l = CORPO - 6;
    for i in 0..n {
        let vx = x + 100 + i * (l + 4);
        if vx > t.w || vx + l < 0 {
            continue;
        }
        let h = hash(semente as i64 + i64::from(i), 671);
        let tipo = if passageiro {
            [Tipo::Passageiros, Tipo::Dormitorio, Tipo::Restaurante, Tipo::Passageiros][(h % 4) as usize]
        } else {
            // Blocos do mesmo vagão, como numa composição de carga
            let bloco = hash(semente as i64 + i64::from(i / 3), 672);
            [Tipo::Gondola, Tipo::Tanque, Tipo::Cargueiro, Tipo::Cargueiro][(bloco % 4) as usize]
        };
        let esp = if passageiro { Especie::Gente } else { Especie::Caixas };
        let mut p = Peca { t, x: vx, y: trilho, s: salto(m, vx), m };
        p.vagao(l, tipo, Some((esp, 6 + (h >> 8 & 15) as u32)), (h >> 14 & 63) as i64);
    }
    // A máquina é desenhada para a direita; vira num quadro à parte.
    if x > -MAQUINA && x < t.w {
        let mut px = vec![VAZIO; (MAQUINA * 34) as usize];
        let mut q = t.igual(&mut px, MAQUINA, 34);
        let tipo = match t.epoca {
            Epoca::Hoje => [Maquina::Porto, Maquina::Pedreiras, Maquina::Serra][(semente >> 8) as usize % 3],
            Epoca::Sessenta => [Maquina::Porto, Maquina::Pedreiras][(semente >> 8) as usize % 2],
            _ => Maquina::Pedreiras,
        };
        maquina(&mut q, 0, 33, tipo, Marcha { dist: -m.dist, ..m });
        for yy in 0..34 {
            for xx in 0..MAQUINA {
                let c = px[(yy * MAQUINA + MAQUINA - 1 - xx) as usize];
                if c >> 24 != 0 {
                    t.cru(x + xx, trilho - 33 + yy, c);
                }
            }
        }
    }
}

/// Sem tinta.
const VAZIO: Rgb = 0;

fn recorte(w: i32, f: impl FnOnce(&mut Tela), mut cola: impl FnMut(i32, i32, Rgb)) {
    let mut px = vec![VAZIO; (w * 34) as usize];
    f(&mut Tela::nova(&mut px, w, 34, Weather::Clear, 0.0, 12.0));
    for y in 0..34 {
        for x in 0..w {
            let c = px[(y * w + x) as usize];
            if c >> 24 != 0 {
                cola(x - 2, y - 33, c & 0xff_ffff);
            }
        }
    }
}

/// Vagão carregado, de lado, para cartões e bilhete.
pub fn retrato(c: &mut Canvas, x: i32, trilho: i32, l: i32, tipo: Tipo, apaga: Option<Rgb>) {
    let desenha = |t: &mut Tela| {
        Peca { t, x: 2, y: 33, s: 0, m: Marcha::default() }.vagao(l, tipo, Some((Especie::Gente, 14)), 1);
    };
    recorte(l + 6, desenha, |dx, dy, cor| {
        let cor = apaga.map_or(cor, |f| mix(cor, f, 0.6));
        c.set(x + dx, trilho + dy, cor);
    });
}

pub fn retrato_maquina(c: &mut Canvas, x: i32, trilho: i32, tipo: Maquina) {
    recorte(MAQUINA + 4, |t| maquina(t, 2, 33, tipo, Marcha::default()), |dx, dy, cor| c.set(x + dx, trilho + dy, cor));
}
