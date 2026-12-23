//! O que se via da mesma janela em outros anos: campina, casario, bondes, cinemas e obras.
use super::{Q, agua, fumaca, poste, silo, vario};
use crate::epoca::Epoca;
use crate::figura::{Figura, Pose};
use crate::paisagem::{Lugar, Tela, onda, resto};
use crate::vista::Vista;
use cpu_express::rng::hash;
use cpu_express::theme::{Rgb, mix};

#[path = "quadros_serra.rs"]
mod serra;

/// `None` onde a época ainda não tem baralho próprio.
pub(super) fn baralho(l: Lugar) -> Option<&'static [Q]> {
    use Q::*;
    if l.semente >= 100 {
        return None;
    }
    if l.vista != Vista::Metropole {
        return serra::baralho(l.vista, l.epoca);
    }
    Some(match l.epoca {
        Epoca::Hoje => return None,
        Epoca::Abertura => &[Tropa, Pinheiral, Colonia, Ervateira, Clareira, Colonia, Matriz, Lagoa, Bosque],
        Epoca::Trinta => &[Casario, Matriz, Chamines, Casario, Bosque, Cinema, Casario, Colonia],
        Epoca::Sessenta => &[Conjunto, Cinema, PostoDeGasolina, Casario, Obras, Bosque, Campinho, Conjunto],
    })
}

fn sombra(c: Rgb) -> Rgb {
    mix(c, 0x40485c, 0.34)
}

/// Gente do plano médio, com sete pixels: a roupa diz o ano.
pub(super) fn gente(t: &mut Tela, x: i32, base: i32, k: u64) {
    Figura::qualquer((k % 7919) as i64).mini(t, x, base, if k & 1 == 0 { Pose::Anda } else { Pose::Parado }, t.t);
}

/// Um cavalo de nove pixels; `dir` é para onde ele olha.
fn cavalo(t: &mut Tela, x: i32, base: i32, dir: i32, k: u64) {
    let c = [0x7a4c30, 0x4a3428, 0xb89468, 0xd8d0c0][k as usize % 4];
    let e = |dx: i32, w: i32| if dir > 0 { x + dx } else { x + 10 - dx - w };
    let passo = i32::from((t.t * 5.0 + k as f32).sin() > 0.0);
    t.r(e(1, 7), base - 6, 7, 3, c);
    t.r(e(1, 7), base - 4, 7, 1, sombra(c));
    t.r(e(7, 2), base - 8, 2, 3, c);
    t.r(e(8, 3), base - 9, 3, 2, c);
    t.r(e(7, 1), base - 9, 1, 3, 0x2c2420);
    t.r(e(0, 1), base - 6, 1, 4, 0x2c2420);
    for (dx, a) in [(1, passo), (3, 1 - passo), (6, passo), (7, 1 - passo)] {
        t.r(e(dx, 1), base - 3, 1, 3 - a, sombra(c));
    }
}

/// Roda de raios de carroça.
fn roda(t: &mut Tela, cx: i32, base: i32, raio: i32) {
    let cy = base - raio;
    for y in -raio..=raio {
        for x in -raio..=raio {
            let d = x * x + y * y;
            if d <= raio * raio + 1 && (d > (raio - 1) * (raio - 1) || x == 0 || y == 0) {
                t.p(cx + x, cy + y, 0x4a3428);
            }
        }
    }
}

/// Carroção de colono, com toldo ou carregado, e o cavalo à frente. Ocupa 27 pixels.
fn carrocao(t: &mut Tela, x: i32, base: i32, dir: i32, k: u64) {
    let e = |dx: i32, w: i32| if dir > 0 { x + dx } else { x + 27 - dx - w };
    t.r(e(0, 15), base - 6, 15, 3, 0x9a6a44);
    t.r(e(0, 15), base - 6, 15, 1, 0xc08c5c);
    t.r(e(14, 4), base - 4, 4, 1, 0x5a4030);
    if k & 1 == 0 {
        for (i, rec) in [0, 0, 0, 1, 2].into_iter().enumerate() {
            t.r(e(rec, 12 - rec * 2), base - 7 - i as i32, 12 - rec * 2, 1, 0xf0e6ce);
        }
        t.r(e(4, 1), base - 11, 1, 5, 0xc8bca0);
        t.r(e(8, 1), base - 11, 1, 5, 0xc8bca0);
    } else {
        for i in 0..4 {
            t.r(e(i * 3, 3), base - 9 + i % 2, 3, 3 - i % 2, if i % 2 == 0 { 0x7a9450 } else { 0xb8a058 });
        }
    }
    t.r(e(12, 2), base - 9, 2, 3, 0x4a4a54);
    t.r(e(12, 2), base - 11, 2, 2, 0xd79c6c);
    t.r(e(11, 4), base - 12, 4, 1, 0x3a3028);
    roda(t, e(2, 1), base, 2);
    roda(t, e(11, 1), base, 2);
    cavalo(t, e(16, 11), base, dir, k >> 3);
}

fn cavaleiro(t: &mut Tela, x: i32, base: i32, dir: i32, k: u64) {
    cavalo(t, x, base, dir, k);
    t.r(x + 4, base - 10, 2, 4, [0x4a5a6c, 0x7a4038, 0x5a5040][k as usize % 3]);
    t.r(x + 4, base - 12, 2, 2, 0xd79c6c);
    t.r(x + 3, base - 13, 4, 1, 0x3a3028);
}

/// Carro de cada época, com 12 pixels.
fn carro(t: &mut Tela, x: i32, base: i32, dir: i32, k: u64) {
    let e = |dx: i32, w: i32| if dir > 0 { x + dx } else { x + 12 - dx - w };
    if t.epoca == Epoca::Trinta {
        // Cabine alta, para-lamas e capô comprido
        let c = [0x2c3036, 0x2c3036, 0x5a2c30, 0x38503c][k as usize % 4];
        t.r(e(1, 7), base - 7, 7, 5, c);
        t.r(e(0, 8), base - 8, 8, 1, mix(c, 0xc8b890, 0.3));
        t.r(e(2, 2), base - 6, 2, 2, 0xb0ccd0);
        t.r(e(5, 2), base - 6, 2, 2, 0xb0ccd0);
        t.r(e(8, 3), base - 4, 3, 2, c);
        t.r(e(8, 3), base - 5, 3, 1, mix(c, 0xffffff, 0.2));
        t.r(e(11, 1), base - 4, 1, 2, 0xe0d8b0);
        t.r(e(0, 12), base - 2, 12, 1, 0x1e2024);
        for dx in [1, 8] {
            t.r(e(dx, 3), base - 3, 3, 3, 0x1e2024);
            t.r(e(dx + 1, 1), base - 2, 1, 1, 0xd8c890);
        }
    } else if k.is_multiple_of(3) {
        // Perua de dois tons
        let c = [0xc4573f, 0x4c8a94, 0x7a9a5c][(k >> 2) as usize % 3];
        t.r(e(0, 12), base - 7, 12, 3, 0xf4ecd8);
        t.r(e(0, 12), base - 4, 12, 3, c);
        for dx in [1, 4, 7, 10] {
            t.r(e(dx, 2), base - 6, 2, 2, 0x9cc0c8);
        }
        t.r(e(2, 2), base - 1, 2, 1, 0x1e2024);
        t.r(e(8, 2), base - 1, 2, 1, 0x1e2024);
    } else {
        // Besouro: costas redondas
        let c = [0x8ab0b8, 0xe8dcc0, 0xb8443c, 0x5c7a58, 0x3c5a88][(k >> 2) as usize % 5];
        for (i, (de, w)) in [(0, 12), (0, 12), (1, 9), (3, 6), (4, 4)].into_iter().enumerate() {
            t.r(e(de, w), base - 2 - i as i32, w, 1, if i > 2 { mix(c, 0xffffff, 0.2) } else { c });
        }
        t.r(e(4, 2), base - 5, 2, 2, 0x9cc0c8);
        t.r(e(7, 2), base - 5, 2, 2, 0x9cc0c8);
        t.r(e(1, 3), base - 2, 3, 2, 0x1e2024);
        t.r(e(8, 3), base - 2, 3, 2, 0x1e2024);
        t.p(e(2, 1), base - 1, 0xd8dcd8);
        t.p(e(9, 1), base - 1, 0xd8dcd8);
    }
    super::farois(t, x, base, 12, dir);
}

/// O que passa na rua.
pub(super) fn veiculo(t: &mut Tela, x: i32, base: i32, r: u64, dir: i32) {
    let (q, k) = ((r >> 40) % 7, r >> 44);
    match t.epoca {
        Epoca::Abertura if q < 4 => carrocao(t, x, base, dir, k),
        Epoca::Abertura | Epoca::Trinta if q == 4 && dir > 0 && t.vista != Vista::Metropole => {
            serra::carro_de_boi(t, x, base, k)
        }
        Epoca::Abertura => cavaleiro(t, x, base, dir, k),
        Epoca::Trinta if q < 3 && t.vista == Vista::Metropole => {
            // Bonde elétrico, com o trole no fio
            t.r(x, base - 9, 32, 7, 0xe0b04c);
            t.r(x, base - 5, 32, 3, 0x8a4030);
            t.r(x - 1, base - 10, 34, 1, 0x5a4a44);
            t.r(x + 3, base - 11, 26, 1, 0x8a7a70);
            for j in 0..7 {
                t.janela(x + 2 + j * 4, base - 9, 3, 3, 1);
            }
            for j in [5, 9, 21, 25] {
                t.r(x + j, base - 2, 2, 2, 0x1e2024);
            }
            for i in 0..3 {
                t.p(x + 16 - i * dir * 2, base - 12 - i, 0x3c4a4c);
            }
            super::farois(t, x, base, 32, dir);
        }
        Epoca::Sessenta if q == 2 || q == 3 => serra::caminhao(t, x, base, dir, k),
        Epoca::Trinta if q <= 3 => carrocao(t, x, base, dir, k),
        Epoca::Sessenta if q < 2 => {
            // Ônibus de nariz arredondado
            let c = [0x3c6a9c, 0xc4573f, 0x4c8a5c][k as usize % 3];
            t.r(x, base - 9, 28, 8, 0xf0e8d4);
            t.r(x, base - 5, 28, 3, c);
            t.r(x + 1, base - 10, 26, 1, c);
            for j in 0..6 {
                t.janela(x + 2 + j * 4, base - 8, 3, 3, 1);
            }
            t.r(x + 4, base - 2, 3, 2, 0x1e2024);
            t.r(x + 21, base - 2, 3, 2, 0x1e2024);
            super::farois(t, x, base, 28, dir);
        }
        _ => carro(t, x, base, dir, k),
    }
}

/// Quem espera o trem passar, parado na passagem de nível e virado para a esquerda.
pub(super) fn espera_na_cancela(t: &mut Tela, x: i32, base: i32, k: u64) {
    if t.epoca == Epoca::Abertura {
        carrocao(t, x, base, -1, k);
    } else {
        carro(t, x, base, -1, k);
    }
}

/// Fio do bonde sobre a rua.
pub(super) fn rede(t: &mut Tela, base: i32, d: i64) {
    let c = t.cor(0x3c4a4c);
    for x in 0..t.w {
        t.mistura(x, base - 15, c, 0.5);
        if (d + i64::from(x)).rem_euclid(84) == 0 {
            t.r(x, base - 17, 1, 17, 0x6a5446);
            t.r(x, base - 16, 4, 1, 0x4a4644);
        }
    }
}

/// O fundo onde hoje estão as torres.
pub(crate) fn horizonte(t: &mut Tela, chao: i32, alto: f32, camada: i64, d: i64, l: Lugar) {
    let passo = match l.epoca {
        Epoca::Abertura => 58 + camada * 26,
        _ => 15 + camada * 6,
    };
    let d = d + camada * 40;
    for c in d.div_euclid(passo) - 2..(d + i64::from(t.w)).div_euclid(passo) + 2 {
        let r = hash(c, 51 + camada + l.semente * 10);
        let x = (c * passo - d) as i32 + (r >> 8 & 7) as i32;
        let centro = onda(c * passo, 260, 57);
        let k = r >> 20;
        match l.epoca {
            Epoca::Abertura => {
                // Campina: pinheiros esparsos e uma casa aqui, outra bem adiante
                if r.is_multiple_of(5) {
                    t.casa(x, chao, k, false);
                    t.araucaria(x - 5, chao, (alto * 0.30) as i32 + 4, k);
                } else {
                    for i in 0..(r >> 12 & 3) as i32 {
                        t.araucaria(x + i * 11, chao, (alto * 0.24) as i32 + 4 + (k >> i & 7) as i32, k >> i);
                    }
                }
            }
            _ => predio_antigo(t, x, chao, alto, centro, r, l.epoca),
        }
    }
}

fn predio_antigo(t: &mut Tela, x: i32, chao: i32, alto: f32, centro: f32, r: u64, e: Epoca) {
    let trinta = e == Epoca::Trinta;
    let w = 10 + resto(r >> 12, 7);
    // Nos anos 60 os altos se juntam num centro só; em volta, casario.
    let teto = if trinta { 0.22 } else { 0.40 * (centro * 1.5 - 0.45).clamp(0.0, 1.0) };
    let raro = (r >> 24 & 7) as f32 / 7.0;
    let h = (alto * (0.10 + teto * centro * raro)) as i32 + 5;
    let c = if trinta {
        [0xe6d6b4, 0xd8b898, 0xc8c4ac, 0xe0c8a0][(r >> 30) as usize % 4]
    } else {
        [0xdcdcd0, 0xc4d0cc, 0xe0ccb0, 0xb8c4cc][(r >> 30) as usize % 4]
    };
    t.r(x, chao - h, w, h, c);
    t.r(x + w - 3, chao - h, 3, h, sombra(c));
    if trinta || h < 14 {
        // Telhado de barro
        for i in 0..3 {
            t.r(x - 1 + i * 2, chao - h - 1 - i, w + 2 - i * 4, 1, if i == 0 { 0x8a4a3c } else { 0xb86048 });
        }
        for jy in (chao - h + 2..chao - 2).step_by(4) {
            for jx in (x + 1..x + w - 4).step_by(4) {
                t.janela(jx, jy, 2, 2, r >> (jx - x) & 7);
            }
        }
    } else {
        // Moderno: fitas de janela e laje reta
        for jy in (chao - h + 2..chao - 2).step_by(3) {
            t.janela(x + 1, jy, w - 5, 1, r >> (jy & 7) & 7);
        }
        t.r(x + 2, chao - h - 2, 4, 2, sombra(c));
    }
    if !trinta && r >> 40 & 1 == 0 {
        // Antena de televisão
        t.r(x + w / 2, chao - h - 6, 1, 6, 0x5a646a);
        t.r(x + w / 2 - 2, chao - h - 6, 5, 1, 0x5a646a);
        t.r(x + w / 2 - 1, chao - h - 4, 3, 1, 0x5a646a);
    }
    if trinta && r >> 40 & 15 == 0 {
        t.r(x + 3, chao - h - 12, 2, 12, 0x9a5a48);
        fumaca(t, x + 3, chao - h - 13, 14);
    }
}

/// Sobrado de rua, com platibanda, sacada e loja embaixo.
fn sobrado(t: &mut Tela, x: i32, base: i32, k: u64) -> i32 {
    let w = 17 + resto(k >> 4, 9);
    let alto = 12 + 5 * i32::from(k & 1 == 0);
    let c = [0xe8d0a0, 0xd8a48c, 0xb8c8b4, 0xecdcc0, 0xc4b4a0, 0xdcb870][(k >> 8) as usize % 6];
    t.r(x, base - alto, w, alto, c);
    t.r(x + w - 3, base - alto, 3, alto, sombra(c));
    t.r(x - 1, base - alto - 1, w + 2, 1, 0xf6eedb);
    t.r(x + w / 2 - 3, base - alto - 3, 7, 2, c);
    t.r(x + w / 2 - 2, base - alto - 4, 5, 1, 0xf6eedb);
    let mut jy = base - alto + 2;
    while jy < base - 8 {
        for jx in (x + 2..x + w - 4).step_by(5) {
            t.r(jx - 1, jy - 1, 4, 5, 0xf6eedb);
            t.janela(jx, jy, 2, 3, k >> (jx - x) & 7);
        }
        jy += 5;
    }
    t.r(x, base - 7, w, 1, sombra(c));
    for jx in (x + 2..x + w - 5).step_by(6) {
        t.r(jx, base - 5, 4, 5, [0x5a4034, 0x3c5c54][(k >> 12) as usize & 1]);
        t.janela(jx + 1, base - 5, 2, 2, 1);
    }
    if k >> 14 & 1 == 0 {
        for i in 0..w - 2 {
            t.r(x + i, base - 7, 1, 2, if i / 2 % 2 == 0 { 0xc4573f } else { 0xf4ecd8 });
        }
    }
    w
}

#[allow(clippy::too_many_arguments)]
pub(super) fn quadro(t: &mut Tela, qual: Q, x: i32, base: i32, h: i32, s: u64, folha: Rgb) {
    let k = |n: i64| hash(s as i64 & 0xffff, 1731 + n);
    let abertura = t.epoca == Epoca::Abertura;
    match qual {
        Q::Tropa => {
            // Tropa de mulas na campina, com o fogo do pouso
            t.araucaria(x + 26, base, h, k(1));
            t.araucaria(x + 48, base, h * 3 / 4, k(2));
            t.araucaria(x + 262, base, h, k(3));
            for i in 0..6 {
                let mx = x + 78 + i * 17;
                cavalo(t, mx, base + i % 2, 1, k(i64::from(i) + 4));
                t.r(mx + 2, base - 8 + i % 2, 2, 4, 0xc8a468);
                t.r(mx + 5, base - 8 + i % 2, 2, 4, 0xb08c54);
            }
            cavaleiro(t, x + 184, base + 1, 1, k(12));
            t.r(x + 216, base - 1, 5, 1, 0x4a3428);
            t.r(x + 218, base - 3, 2, 2, 0xf09a3c);
            t.brilho(x + 218, base - 3, 14, 0.7);
            fumaca(t, x + 218, base - 4, 12);
            gente(t, x + 208, base, k(13) & !1 | 1);
            gente(t, x + 226, base, k(14) & !1 | 1);
        }
        Q::Colonia => {
            // Casas de imigrantes, com poço, roça e cerca de lascas
            t.araucaria(x + 14, base, h, k(1));
            t.casa(x + 40, base, k(2) & !7, false);
            t.casa(x + 176, base, k(3), false);
            for i in 0..5 {
                for j in 0..11 {
                    t.r(x + 78 + j * 6 + i, base - 1 + i, 3, 1, if i % 2 == 0 { 0x6f9a4c } else { 0x8a6a48 });
                }
            }
            t.r(x + 160, base - 3, 6, 3, 0x9a9488);
            t.r(x + 159, base - 8, 1, 6, 0x6a4a34);
            t.r(x + 166, base - 8, 1, 6, 0x6a4a34);
            t.r(x + 158, base - 9, 10, 1, 0x8a5a40);
            for i in 0..14 {
                t.r(x + 206 + i * 4, base - 4 - i % 2, 1, 4 + i % 2, 0x7a5c44);
            }
            t.r(x + 205, base - 3, 56, 1, 0x8a6a50);
            carrocao(t, x + 212, base, -1, k(4));
            gente(t, x + 96, base + 1, k(5));
            gente(t, x + 118, base + 2, k(6));
            t.araucaria(x + 272, base, h * 4 / 5, k(7));
        }
        Q::Ervateira => {
            // Engenho de mate: galpão, roda-d'água e barricas
            t.r(x + 60, base - 15, 70, 15, 0xa87c58);
            for i in (62..128).step_by(4) {
                t.r(x + i, base - 14, 1, 14, 0x8a6448);
            }
            for i in 0..6 {
                t.r(x + 57 + i * 3, base - 16 - i, 76 - i * 6, 1, if i % 2 == 0 { 0x8a4a3c } else { 0xb0553f });
            }
            for i in [70, 86, 116] {
                t.janela(x + i, base - 10, 3, 4, i as u64);
            }
            t.r(x + 98, base - 9, 9, 9, 0x4a3830);
            t.r(x + 120, base - 30, 4, 12, 0x9a5a48);
            fumaca(t, x + 121, base - 31, 18);
            agua(t, x + 28, base - 1, 30, 4);
            let (cx, cy) = (x + 50, base - 8);
            for n in 0..8 {
                let a = t.t * 0.5 + n as f32 * std::f32::consts::FRAC_PI_4;
                for q in 1..8 {
                    let q = q as f32;
                    t.p(cx + (a.cos() * q) as i32, cy + (a.sin() * q) as i32, 0x5a4030);
                }
                let (px, py) = (cx + (a.cos() * 8.0) as i32, cy + (a.sin() * 8.0) as i32);
                t.r(px - 1, py - 1, 3, 2, 0x7a5840);
            }
            for i in 0..5 {
                t.r(x + 138 + i * 5, base - 5, 4, 5, 0xc0925c);
                t.r(x + 138 + i * 5, base - 3, 4, 1, 0x6a4a34);
            }
            carrocao(t, x + 172, base + 1, 1, k(1) | 1);
            gente(t, x + 134, base + 1, k(2));
            t.arvore(x + 226, base, h, folha, s);
            t.araucaria(x + 256, base, h, k(3));
        }
        Q::Matriz => {
            // Largo da igreja
            t.igreja(x + 126, base, h.clamp(18, 30));
            let mut px = x + 24;
            for i in 0..3 {
                if abertura {
                    t.casa(px, base, k(i), true);
                    px += 28;
                } else {
                    px += sobrado(t, px, base, k(i)) + 2;
                }
            }
            t.casa(x + 168, base, k(6), true);
            t.casa(x + 196, base, k(7), true);
            for i in 0..5i32 {
                gente(t, x + 112 + i * 17, base + 1 + i % 2, k(i64::from(i) + 10));
            }
            t.arvore(x + 108, base, h * 2 / 3, folha, s);
            t.araucaria(x + 244, base, h, k(8));
        }
        Q::Casario => {
            let mut px = x + 8;
            let mut i = 0;
            while px < x + 246 {
                if i == 4 {
                    t.arvore(px + 8, base, vario(h, k(30)) * 2 / 3, folha, s);
                    px += 20;
                }
                px += sobrado(t, px, base, k(i)) + if k(i) >> 20 & 3 == 0 { 5 } else { 1 };
                i += 1;
            }
            for i in 0..4 {
                gente(t, x + 26 + i * 62, base + 2, k(i64::from(i) + 40));
            }
            poste(t, x + 90, base + 1);
            poste(t, x + 210, base + 1);
        }
        Q::Chamines => {
            // Fábrica de tijolo com dentes de serra
            t.r(x + 40, base - 14, 110, 14, 0xa85c48);
            t.r(x + 40, base - 1, 110, 1, 0x6a3c34);
            for i in 0..7 {
                for y in 0..6 {
                    t.r(x + 40 + i * 16, base - 15 - y, 16 - y * 2, 1, if y == 0 { 0x6a3c34 } else { 0x8a8078 });
                }
                t.janela(x + 43 + i * 16, base - 11, 7, 5, i as u64 * 3 + 1);
            }
            for (dx, a) in [(156, 38), (170, 30)] {
                let a = a.min(h + 8);
                t.r(x + dx, base - a, 5, a, 0xa85c48);
                t.r(x + dx + 3, base - a, 2, a, 0x7c4238);
                t.r(x + dx - 1, base - a, 7, 2, 0x6a3c34);
                fumaca(t, x + dx + 2, base - a - 2, 24);
            }
            for i in 0..6 {
                gente(t, x + 184 + i * 9, base + 1, k(i64::from(i)));
            }
            carrocao(t, x + 238, base, -1, k(9) | 1);
        }
        Q::Cinema => {
            let c = if t.epoca == Epoca::Trinta { 0xe0c890 } else { 0x7ca8ac };
            t.r(x + 90, base - 22, 48, 22, c);
            t.r(x + 135, base - 22, 3, 22, sombra(c));
            for (rec, y) in [(8, 24), (15, 26)] {
                t.r(x + 90 + rec, base - y, 48 - rec * 2, 2, c);
                t.r(x + 90 + rec, base - y, 48 - rec * 2, 1, 0xf6eedb);
            }
            for i in 0..5 {
                t.janela(x + 98 + i * 7, base - 18, 3, 6, 1);
            }
            // Marquise com lâmpadas que correm
            t.r(x + 86, base - 10, 56, 3, 0xb8443c);
            for i in 0..14 {
                let on = (i + (t.t * 4.0) as i32) % 3 != 0;
                t.p(x + 87 + i * 4, base - 8, if on { 0xffe08c } else { 0x9a6a3c });
            }
            t.brilho(x + 114, base - 8, 26, 0.6);
            t.r(x + 96, base - 7, 36, 7, 0x4a3438);
            t.r(x + 100, base - 6, 5, 5, 0xf0d8a0);
            t.r(x + 122, base - 6, 5, 5, 0x9cc4c0);
            t.r(x + 142, base - 24, 4, 14, 0xb8443c);
            for y in 0..4 {
                t.p(x + 143, base - 23 + y * 3, 0xffe8b0);
                t.p(x + 144, base - 23 + y * 3, 0xffe8b0);
            }
            for i in 0..7 {
                gente(t, x + 60 + i * 7, base + 1, k(i64::from(i)) | 1);
            }
            let mut px = x + 154;
            for i in 0..4 {
                px += sobrado(t, px, base, k(i + 20)) + 2;
            }
            sobrado(t, x + 12, base, k(29));
            poste(t, x + 48, base + 1);
        }
        Q::Conjunto => {
            // Blocos novos, com brise e gramado
            for (i, dx) in [30, 98, 166].into_iter().enumerate() {
                let c = [0xf0e8d4, 0xd8e0d8, 0xe8d0b0][i];
                let a = 24 + resto(k(i as i64), 9);
                t.r(x + dx, base - a, 46, a - 4, c);
                t.r(x + dx + 42, base - a, 4, a - 4, sombra(c));
                for y in (2..a - 6).step_by(5) {
                    t.r(x + dx + 1, base - a + y + 3, 40, 1, [0x4c8a94, 0xc4774c, 0x7a9450][i]);
                    for j in 0..8 {
                        t.janela(x + dx + 2 + j * 5, base - a + y, 3, 3, k(i as i64) >> (j + y) & 7);
                    }
                }
                for j in 0..5 {
                    t.r(x + dx + 3 + j * 9, base - 4, 1, 4, 0xc4c4bc);
                }
            }
            t.arvore(x + 86, base, h * 2 / 3, folha, s);
            t.araucaria(x + 238, base, h, k(8));
            for i in 0..4 {
                gente(t, x + 50 + i * 47, base + 1, k(i64::from(i) + 9));
            }
            carro(t, x + 82, base + 2, 1, k(14));
        }
        Q::PostoDeGasolina => {
            // Cobertura em asa e bombas redondas
            for i in 0..56 {
                t.r(x + 92 + i, base - 15 - i / 9, 1, 2, 0xf4ecd8);
                t.p(x + 92 + i, base - 13 - i / 9, 0xc4573f);
            }
            t.r(x + 104, base - 13, 2, 13, 0xb8bcb4);
            t.r(x + 136, base - 17, 2, 17, 0xb8bcb4);
            t.r(x + 152, base - 11, 32, 11, 0xe8dcc0);
            t.r(x + 152, base - 12, 32, 1, 0x4c8a94);
            t.janela(x + 155, base - 8, 12, 5, 1);
            t.r(x + 172, base - 7, 5, 7, 0x4c8a94);
            for dx in [114, 124] {
                t.r(x + dx, base - 7, 4, 7, 0xc4573f);
                t.r(x + dx + 1, base - 6, 2, 2, 0xf4ecd8);
                t.copa(x + dx + 1, base - 9, 1, 0xf4ecd8);
            }
            t.brilho(x + 120, base - 10, 22, 0.6);
            carro(t, x + 128, base + 1, 1, k(1));
            carro(t, x + 60, base + 1, 1, k(2));
            gente(t, x + 110, base + 1, k(3) | 1);
            t.arvore(x + 30, base, h, folha, s);
            sobrado(t, x + 200, base, k(5));
            sobrado(t, x + 230, base, k(6));
        }
        Q::Obras => {
            // Um esqueleto de concreto subindo
            let a = (h + 14).clamp(26, 44);
            for y in (0..a).step_by(7) {
                t.r(x + 100, base - y - 1, 44, 1, 0xb4b0a4);
            }
            for i in 0..5 {
                t.r(x + 101 + i * 10, base - a + 5, 2, a - 5, 0x9a968c);
            }
            t.r(x + 101, base - 14, 20, 13, 0xc88460);
            for i in 0..4 {
                t.r(x + 148 + i, base - a - 4, 1, a + 4, if i % 3 == 0 { 0xb07c4c } else { continue });
            }
            for y in (0..a + 4).step_by(4) {
                t.r(x + 148, base - y, 4, 1, 0xb07c4c);
            }
            let sobe = ((t.t * 0.3).sin() * 0.5 + 0.5) * (a - 6) as f32;
            t.r(x + 149, base - 4 - sobe as i32, 2, 3, 0xe0a94c);
            silo(t, x + 160, base, 8, 13);
            t.r(x + 176, base - 2, 14, 2, 0xd8c08c);
            t.r(x + 179, base - 4, 8, 2, 0xe4d0a0);
            for i in 0..4 {
                gente(t, x + 80 + i * 32, base + 1, k(i64::from(i)));
            }
            sobrado(t, x + 30, base, k(8));
            sobrado(t, x + 58, base, k(9));
            t.arvore(x + 226, base, h, folha, s);
        }
        _ => serra::quadro(t, qual, x, base, h, s, folha),
    }
}

/// Quem ara: bois até o trator chegar.
pub(super) fn arado(t: &mut Tela, x: i32, base: i32) {
    serra::carro_de_boi(t, x - 12, base, 2);
}

/// No mar: veleiros e escuna, vapores de chaminé, cargueiros de pau de carga.
pub(crate) fn navio(t: &mut Tela, x: i32, base: i32, topo: i32, alto: f32, r: u64, atracado: bool) {
    let y = if atracado { base } else { topo + 4 + resto(r >> 20, (base - topo - 4).max(1)) };
    let y = y + i32::from(!atracado && (t.t * 0.8 + (r & 7) as f32).sin() > 0.4);
    if !atracado && r >> 11 & 1 == 0 {
        // Barco pequeno: vela até os anos 30, motor depois
        if t.epoca == Epoca::Sessenta {
            return t.barco(x, y, r >> 8);
        }
        t.r(x, y - 1, 12, 2, 0x7a4a30);
        t.r(x + 5, y - 11, 1, 10, 0x5a4030);
        for i in 0..8 {
            t.r(x + 6, y - 10 + i, 1 + i * 2 / 3, 1, 0xf0e4c8);
            t.r(x + 4 - i / 2, y - 9 + i, 1 + i / 2, 1, 0xdccca8);
        }
        return;
    }
    let mastro = ((alto * 0.42) as i32).clamp(9, 26);
    match t.epoca {
        Epoca::Abertura => {
            // Três mastros
            t.r(x, y - 4, 44, 4, 0x4a3428);
            t.r(x - 3, y - 6, 48, 2, 0x7a5640);
            t.r(x, y - 5, 44, 1, 0xe8dcc0);
            t.r(x + 45, y - 8, 6, 1, 0x5a4030);
            for (i, dx) in [8, 21, 34].into_iter().enumerate() {
                let m = mastro - i32::from(i != 1) * 3;
                t.r(x + dx, y - 6 - m, 1, m, 0x5a4030);
                for v in 0..3 {
                    let (w, vy) = (11 - v * 2, y - 8 - (v + 1) * (m - 2) / 3);
                    t.r(x + dx - w / 2, vy, w, 1, 0x5a4030);
                    if !atracado {
                        t.r(x + dx - w / 2 + 1, vy + 1, w - 1, (m / 3 - 1).max(1), 0xf0e6ce);
                        t.r(x + dx + w / 2 - 1, vy + 1, 1, (m / 3 - 1).max(1), 0xc8bc9c);
                    }
                }
            }
        }
        _ => {
            let trinta = t.epoca == Epoca::Trinta;
            let casco = if trinta { 0x26282c } else { 0x3c5a70 };
            t.r(x, y - 5, 58, 5, casco);
            t.r(x, y - 1, 58, 1, 0xa04438);
            t.r(x - 2, y - 7, 62, 2, casco);
            t.r(x - 2, y - 7, 62, 1, 0xe8e0cc);
            t.r(x + 23, y - 12, 15, 5, 0xf0e8d4);
            for k in 0..4 {
                t.janela(x + 25 + k * 3, y - 10, 1, 2, k as u64);
            }
            if trinta {
                t.r(x + 28, y - 21, 4, 9, 0x26282c);
                t.r(x + 28, y - 19, 4, 2, 0xc4573f);
                fumaca(t, x + 30, y - 22, 24);
            } else {
                t.r(x + 28, y - 17, 5, 5, 0xe0a94c);
                t.r(x + 28, y - 17, 5, 1, 0x26282c);
            }
            // Mastros com pau de carga
            for (dx, s) in [(12, 1), (48, -1)] {
                t.r(x + dx, y - 7 - mastro * 3 / 4, 1, mastro * 3 / 4, 0x8a7a58);
                for i in 0..mastro / 2 {
                    t.p(x + dx + i * s, y - 9 - i, 0xb8a478);
                }
            }
            for k in 0..4 {
                t.r(x + 3 + k * 5, y - 9, 4, 2, 0xe0d0a4);
            }
        }
    }
}
