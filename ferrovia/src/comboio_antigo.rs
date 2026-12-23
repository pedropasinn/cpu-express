//! Os mesmos vagões, como seriam em outro ano. O desenho é livre; o uso de cada um não muda.
use super::{ACO, CREME, FERRO, NOITE, OURO, Peca};
use crate::epoca::Epoca;
use crate::trem::{Especie, Tipo};
use cpu_express::rng::hash;
use cpu_express::theme::{Rgb, mix};

impl Peca<'_, '_> {
    /// Verdadeiro se este vagão tem desenho próprio na época.
    pub(super) fn vagao_antigo(&mut self, l: i32, tipo: Tipo, carga: Option<(Especie, u32)>, k: i64) -> bool {
        let gente = carga.map_or(0, |c| c.1.div_ceil(3).max(1) as i32);
        match (self.t.epoca, tipo) {
            (Epoca::Hoje, _) | (_, Tipo::Gondola) => return false,
            (Epoca::Abertura, Tipo::Tanque) => {
                self.chassi(l);
                self.plataforma(l);
                // Pipas deitadas, amarradas em berços
                for i in 0..(l - 4) / 13 {
                    let x = 3 + i * 13;
                    for (n, rec) in [2, 1, 0, 0, 0, 0, 0, 1, 2].into_iter().enumerate() {
                        let c = mix(0xb07c4c, NOITE, n as f32 * 0.05);
                        self.r(x + rec, 18 - n as i32, 11 - rec * 2, 1, c);
                    }
                    self.r(x + 2, 18, 1, 9, 0x5a4a40);
                    self.r(x + 8, 18, 1, 9, 0x5a4a40);
                }
            }
            (_, Tipo::Tanque) => return false,
            (_, Tipo::Cargueiro) => {
                self.chassi(l);
                self.plataforma(l);
                if carga.is_some() {
                    let mut x = 3;
                    let mut i = 0;
                    while x < l - 9 {
                        let h = hash(k * 9 + i, 621);
                        let w = (9 + (h % 6) as i32).min(l - 2 - x);
                        match h >> 8 & 3 {
                            0 => {
                                // Toras
                                for y in 0..3 {
                                    self.r(x + y, 12 + y * 3, w - y * 2, 3, 0x8a5c3c);
                                    self.r(x + y, 12 + y * 3, w - y * 2, 1, 0xb08050);
                                    self.r(x + y, 11 + y * 3, 1, 1, 0xd8b07c);
                                }
                            }
                            1 => {
                                // Barricas
                                for q in (0..w - 3).step_by(5) {
                                    self.r(x + q, 15, 4, 6, 0xb88450);
                                    self.r(x + q, 14, 4, 1, 0x5a4a40);
                                    self.r(x + q, 11, 4, 1, 0x5a4a40);
                                }
                            }
                            2 => {
                                // Sacos
                                for y in 0..3 {
                                    for q in (y..w - 3 - y).step_by(4) {
                                        self.r(x + q, 11 + y * 2, 4, 2, 0xd8c49c);
                                        self.r(x + q + 3, 11 + y * 2, 1, 2, 0xa8926c);
                                    }
                                }
                            }
                            _ => {
                                self.casco(x, 17, w, 8, 0xc08c58);
                                for q in (2..w - 1).step_by(3) {
                                    self.r(x + q, 16, 1, 6, 0x8f6446);
                                }
                            }
                        }
                        x += w + 1;
                        i += 1;
                    }
                }
            }
            (Epoca::Sessenta, _) => self.aco(l, tipo, gente, carga.is_some(), k),
            _ => self.madeira(l, tipo, gente, carga.is_some(), k),
        }
        true
    }

    fn plataforma(&mut self, l: i32) {
        self.r(0, 9, l, 2, 0x7a5644);
        self.r(0, 9, l, 1, 0xa87a56);
    }

    /// Carro de madeira com varandins abertos nas pontas e lanternim corrido.
    fn madeira(&mut self, l: i32, tipo: Tipo, gente: i32, cheio: bool, k: i64) {
        self.chassi(l);
        let velho = self.t.epoca.lamparina();
        let (c, friso): (Rgb, Rgb) = match (tipo, velho) {
            (Tipo::Correio, _) => (0x9a7a4c, 0x5a4030),
            (Tipo::Restaurante, true) => (0x6a4030, 0xd8b070),
            (Tipo::Dormitorio, true) => (0x5a4a34, 0xd8b070),
            (_, true) => (0x9a6238, 0xe0bc7c),
            (Tipo::Restaurante, _) => (0x3c4c3c, OURO),
            (Tipo::Dormitorio, _) => (0x3c3840, OURO),
            _ => (0x5c2c28, OURO),
        };
        // Tirantes de ferro sob o estrado
        for i in 0..l - 24 {
            let y = if i < 6 || i > l - 31 { 6 } else { 5 };
            self.r(12 + i, y, 1, 1, 0x5a5048);
        }
        self.r(0, 9, l, 2, mix(c, NOITE, 0.4));
        self.casco(5, 18, l - 10, 10, c);
        for x in (7..l - 6).step_by(2) {
            self.r(x, 11, 1, 3, mix(c, NOITE, 0.2));
        }
        self.r(5, 12, l - 10, 1, friso);
        self.r(5, 18, l - 10, 1, friso);
        // Varandins: grade, colunas e degraus
        for x in [0, l - 5] {
            self.r(x, 13, 5, 1, FERRO);
            for i in [0, 2, 4] {
                self.r(x + i, 13, 1, 5, FERRO);
            }
            self.r(if x == 0 { 0 } else { l - 1 }, 18, 1, 10, 0x4a4038);
            self.r(x, 6, 5, 1, 0x7a5c44);
        }
        let teto = if velho { 0x6a625c } else { 0x4a4a4c };
        self.teto(0, 18, l, teto);
        self.r(7, 21, l - 14, 1, mix(teto, NOITE, 0.25));
        for x in (9..l - 9).step_by(5) {
            if self.t.escuro() {
                self.aceso(x, 21, 2, 1, 0xf0a850);
            } else {
                self.r(x, 21, 2, 1, 0x9cb4b0);
            }
        }
        self.r(6, 22, l - 12, 1, teto);
        self.r(8, 23, l - 16, 1, mix(teto, CREME, 0.3));
        if tipo == Tipo::Correio {
            self.correio(l, c, cheio, k);
            return;
        }
        // Janelas altas e estreitas, de guilhotina
        let n = (l - 14) / 6;
        let sobra = (l - n * 6 + 2) / 2;
        for i in 0..n {
            let x = sobra + i * 6;
            self.r(x - 1, 17, 6, 5, mix(c, friso, 0.55));
            if self.t.escuro() {
                self.aceso(x, 17, 4, 4, if velho { 0xe09a48 } else { 0xffd27a });
            } else {
                self.vidro(x, 17, 4, 4, i);
            }
            if (i * 5 + k as i32).rem_euclid(n) < gente.min(n) {
                self.pessoa(x + 1, 16, k * 31 + i64::from(i));
            }
            if tipo == Tipo::Dormitorio {
                self.r(x, 17, 4, 1, 0x8a3c40);
            }
            if tipo == Tipo::Panoramico {
                self.r(x, 17, 4, 1, CREME);
            }
        }
        if tipo == Tipo::Restaurante {
            self.r(10, 25, 2, 4, 0x4a4240);
            self.vapor(11, 26, 12);
        }
    }

    /// Carro de aço: laterais lisas, cantos arredondados e uma fita de janelas.
    fn aco(&mut self, l: i32, tipo: Tipo, gente: i32, cheio: bool, k: i64) {
        self.chassi(l);
        let c = match tipo {
            Tipo::Restaurante => 0xb8503c,
            Tipo::Dormitorio => 0x2f4a7c,
            Tipo::Correio => 0x7a8488,
            _ => 0x3c6a94,
        };
        self.casco(0, 18, l, 12, 0xe8e0c8);
        self.r(0, 11, l, 5, c);
        self.r(0, 11, l, 1, mix(c, 0xffffff, 0.3));
        self.r(0, 7, l, 1, mix(c, NOITE, 0.4));
        self.r(0, 19, l, 1, 0x8a9498);
        self.r(1, 20, l - 2, 1, 0xaab4b6);
        self.r(3, 21, l - 6, 1, 0xc8d0d0);
        for x in (10..l - 8).step_by(12) {
            self.r(x, 22, 4, 1, 0x7a868a);
        }
        if tipo == Tipo::Correio {
            self.correio(l, c, cheio, k);
            return;
        }
        let n = (l - 14) / 7;
        let sobra = (l - n * 7 + 1) / 2;
        self.r(sobra - 1, 17, n * 7 + 1, 6, 0x4a5a62);
        for i in 0..n {
            let x = sobra + i * 7;
            self.vidro(x, 16, 6, 4, i);
            if (i * 5 + k as i32).rem_euclid(n) < gente.min(n) {
                self.pessoa(x + 2, 15, k * 31 + i64::from(i));
            }
            if tipo == Tipo::Dormitorio {
                self.r(x, 16, 1, 4, 0xd8c8a0);
                self.r(x + 5, 16, 1, 4, 0xd8c8a0);
            }
        }
        for x in [1, l - 6] {
            self.r(x, 17, 4, 11, mix(c, NOITE, 0.15));
            self.vidro(x + 1, 16, 2, 3, x);
        }
        self.sanfona(l);
    }

    fn correio(&mut self, l: i32, c: Rgb, cheio: bool, k: i64) {
        let m = l / 2;
        self.r(m - 7, 17, 14, 9, 0x3c302c);
        if cheio {
            for (dx, dy) in [(-6, 0), (-2, 0), (2, 0), (-4, 3), (0, 3)] {
                self.r(m + dx, 11 + dy, 4, 3, 0xd8c49c);
                self.r(m + dx + 1, 11 + dy, 1, 2, 0x8a7450);
            }
            self.pessoa(m + 4, 16, k + 5);
        } else {
            self.r(m - 7, 17, 13, 9, mix(c, NOITE, 0.15));
        }
        for x in [10, l - 14] {
            self.vidro(x, 16, 4, 3, x);
            self.r(x + 2, 16, 1, 3, 0x4a4038);
        }
    }

    /// Mogul de 1884: três eixos, guia de um, chaminé alta de balão e cabine de madeira.
    pub(super) fn mogul(&mut self) {
        let (caldeira, latao) = (0x2e3a40, 0xe0b04c);
        // Tênder com lenha
        self.chassi(30);
        for y in 0..3 {
            for x in (3 + y..27 - y).step_by(3) {
                self.r(x, 18 + y * 2, 3, 2, if (x + y) % 2 == 0 { 0x9a6a44 } else { 0x7a5034 });
                self.r(x, 18 + y * 2, 1, 1, 0xd0a474);
            }
        }
        self.casco(1, 16, 28, 9, 0x6a3830);
        self.r(3, 14, 24, 1, latao);
        self.r(3, 9, 24, 1, latao);
        let s = self.s;
        self.s = 0;
        let brasa = 0.35 + 0.6 * self.m.cpu + 0.08 * (self.t.t * 9.0).sin();
        self.r(33, 7, 56, 1, FERRO);
        self.r(38, 6, 8, 2, mix(0x5a2c20, 0xff9c3c, brasa.min(1.0)));
        for e in [51, 61, 71] {
            self.roda(e, 4, 0xb8483c);
        }
        self.roda(84, 2, 0xb8483c);
        self.s = s;
        // Cabine de madeira envernizada
        self.casco(33, 23, 15, 16, 0x8a5434);
        for x in [36, 42] {
            self.r(x - 1, 21, 5, 6, 0xd8b070);
            self.vidro(x, 20, 3, 4, x);
        }
        self.maquinista(37, 20);
        self.r(35, 12, 11, 1, latao);
        self.r(31, 24, 19, 1, 0x4a3428);
        self.r(32, 25, 17, 1, 0x7a5a44);
        // Caldeira fina
        for (i, k) in [0.3, 0.42, 0.18, 0.02, -0.1, -0.24, -0.38, -0.5].into_iter().enumerate() {
            let c = if k >= 0.0 { mix(caldeira, 0xf4f0d0, k) } else { mix(caldeira, 0x0c161c, -k) };
            self.r(48, 19 - i as i32, 32, 1, c);
            self.r(80, 19 - i as i32, 7, 1, mix(c, 0x20282e, 0.7));
        }
        for x in [54, 63, 72, 79] {
            self.r(x, 19, 1, 8, latao);
        }
        // Domos de latão, sino e apito
        self.r(55, 23, 6, 4, latao);
        self.r(56, 24, 4, 1, mix(latao, 0xffffff, 0.45));
        self.r(66, 22, 5, 3, 0x6a3830);
        self.r(67, 23, 3, 1, latao);
        self.r(74, 23, 3, 2, latao);
        self.r(75, 24, 1, 1, 0x5a5048);
        self.r(51, 23, 1, 4, latao);
        // Chaminé de balão, larga em cima para reter fagulhas
        self.r(82, 23, 4, 5, FERRO);
        for (i, w) in [4, 6, 8, 10, 8].into_iter().enumerate() {
            self.r(84 - w / 2, 24 + i as i32, w, 1, if i == 3 { latao } else { 0x3c464c });
        }
        self.r(82, 29, 4, 1, 0x1c2428);
        // Farol grande, de querosene
        self.r(87, 23, 5, 5, 0x6a3830);
        self.r(87, 24, 5, 1, latao);
        if self.t.escuro() {
            self.aceso(91, 22, 2, 4, 0xffd890);
        } else {
            self.r(91, 22, 2, 4, 0xf7efd3);
        }
        self.s = 0;
        self.r(76, 9, 9, 4, 0x56636a);
        self.r(76, 9, 9, 1, latao);
        let a = (self.m.dist / 4.0).rem_euclid(std::f64::consts::TAU) as f32;
        let (dx, dy) = ((a.cos() * 2.6).round() as i32, (a.sin() * 2.6).round() as i32);
        self.r(51 + dx, 5 - dy, 21, 1, 0xd8dcd6);
        self.r(71 + dx, 7, (77 - 71 - dx).max(1), 1, ACO);
        // Limpa-trilhos comprido, em leque
        self.r(86, 7, 4, 2, 0x8c4438);
        for i in 0..6 {
            self.r(88, 6 - i, 4 + i, 1, if i % 2 == 0 { 0x8c4438 } else { 0xd8b070 });
        }
    }
}
