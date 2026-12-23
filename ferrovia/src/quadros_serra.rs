//! A linha fora de Curitiba em outros anos: turmas, tropas, olarias, canoas, armazéns e piqueniques.
use super::super::{Q, agua, fumaca, poste, vario};
use super::{carro, carrocao, cavalo, gente, sombra};
use crate::epoca::Epoca;
use crate::paisagem::{Tela, resto};
use crate::vista::Vista;
use cpu_express::rng::hash;
use cpu_express::theme::{Rgb, mix};

pub(super) fn baralho(v: Vista, e: Epoca) -> Option<&'static [Q]> {
    use Epoca::*;
    use Q::*;
    use Vista as V;
    Some(match (v, e) {
        (V::Planalto, Abertura) => &[Derrubada, Tropa, Pinheiral, Colonia, Clareira, Cabocla, Pinheiral, Bosque],
        (V::Planalto, Trinta) => &[Olaria, Colonia, Pinheiral, Haras, Serraria, Olaria, Capela, Cabocla],
        (V::Planalto, Sessenta) => {
            &[Loteamento, Olaria, Fazenda, Campinho, PostoDeGasolina, Colonia, Loteamento, Bosque]
        }
        (V::Pinhais, Abertura) => &[Pinheiral, Derrubada, Tropa, Pinheiral, Cabocla, Bosque, Clareira],
        (V::Pinhais, Trinta) => &[Serraria, Reservatorio, Pinheiral, Colonia, Capela, Derrubada, Haras],
        (V::Pinhais, Sessenta) => &[Reservatorio, Fazenda, Pinheiral, Loteamento, Haras, Campinho, Lavoura, Flores],
        (V::Serra, Abertura) => &[Turma, Bosque, Pinheiral, Derrubada, Clareira, Paredao, Bosque],
        (V::Serra, Trinta) => &[Serraria, Bosque, Cabocla, Paredao, Turma, Pinheiral, Clareira],
        (V::Serra, Sessenta) => &[Bosque, Paredao, Cabocla, Flores, Serraria, Clareira, Excursao, Bosque],
        (V::Represa, Abertura) => &[Bosque, Turma, Clareira, Paredao, Bosque, Cabocla],
        (V::Represa, Trinta) => &[Bosque, Pesca, Turma, Clareira, Flores, Paredao, Cabocla],
        (V::Represa, Sessenta) => &[Pesca, Bosque, Camping, Lagoa, Flores, Clareira, Paredao],
        (V::Cascata, Abertura) => &[Paredao, Turma, Bosque, Cascata, Clareira, Bosque],
        (V::Cascata, Trinta) => &[Piquenique, Paredao, Bosque, Cascata, Turma, Flores, Clareira],
        (V::Cascata, Sessenta) => &[Piquenique, Cascata, Camping, Paredao, Flores, Bosque, Pensil],
        (V::Pico, Abertura) => &[Bosque, Paredao, Turma, Cascata, Bosque, Clareira],
        (V::Pico, Trinta) => &[Excursao, Paredao, Bosque, Cabocla, Cascata, Clareira, Flores],
        (V::Pico, Sessenta) => &[Camping, Excursao, Paredao, Bosque, Cascata, Flores, Clareira, Capela],
        (V::Rio, Abertura) => &[Turma, Paredao, Bosque, Canoas, Cascata, Clareira, Bosque],
        (V::Rio, Trinta) => &[Bosque, Turma, Pensil, Cabocla, Paredao, Cascata, Flores],
        (V::Rio, Sessenta) => &[Ruina, Pensil, Pesca, Piquenique, Bosque, Cascata, Flores, Paredao],
        (V::Varzea, Abertura) => &[Canoas, Tropa, Engenho, Cabocla, Bosque, Vila, Canoas, Clareira],
        (V::Varzea, Trinta) => &[Engenho, Bananal, Vila, Canoas, Cabocla, Capela, Bosque],
        (V::Varzea, Sessenta) => &[Vila, Bananal, Pesca, Campinho, Piquenique, Capela, Engenho, Bosque],
        (V::Arrozal, Abertura) => &[Engenho, Canoas, Matriz, Cabocla, Tropa, Bosque, Colonia],
        (V::Arrozal, Trinta) => &[Casario, Engenho, Bananal, Matriz, Canoas, Lavoura, Cabocla],
        (V::Arrozal, Sessenta) => &[Casario, Bananal, Feira, Lavoura, PostoDeGasolina, Matriz, Engenho, Haras],
        (V::Mangue, Abertura) => &[Manguezal, Canoas, Cabocla, Manguezal, Bosque, Restinga],
        (V::Mangue, Trinta) => &[Manguezal, Pesca, Cabocla, Manguezal, Canoas, Bananal, Restinga],
        (V::Mangue, Sessenta) => &[Manguezal, Pesca, Palafitas, Bananal, Manguezal, Estaleiro, Restinga],
        (V::Litoral, Abertura) => &[Armazem, Canoas, Restinga, Matriz, Cabocla, Colonia, Pesca],
        (V::Litoral, Trinta) => &[Armazem, Casario, Pesca, Restinga, Matriz, Armazem, Farol, Colonia],
        (V::Litoral, Sessenta) => &[Armazem, Estaleiro, Casario, Campinho, Armazem, Obras, Pesca, Feira],
        _ => return None,
    })
}

/// Carro de boi: duas juntas e a carga alta. Ocupa 38 pixels, anda para a direita.
pub(super) fn carro_de_boi(t: &mut Tela, x: i32, base: i32, k: u64) {
    t.r(x, base - 5, 17, 2, 0x8a5f40);
    t.r(x + 16, base - 4, 20, 1, 0x5a4030);
    match k % 3 {
        0 => {
            for (dx, dy) in [(1, 0), (5, 0), (9, 0), (3, 3), (7, 3)] {
                t.copa(x + dx + 2, base - 7 - dy, 1, 0xc09468);
            }
        }
        1 => {
            for i in 0..4 {
                t.r(x + 1 + i * 4, base - 9, 3, 4, 0xe0d0a4);
            }
        }
        _ => {
            t.r(x + 1, base - 9, 14, 4, 0x9fae58);
            t.r(x + 3, base - 10, 10, 1, 0xb8c46c);
        }
    }
    t.copa(x + 8, base - 2, 2, 0x5a4030);
    t.p(x + 8, base - 2, 0xc09468);
    for i in 0..2 {
        let bx = x + 20 + i * 9;
        let c = [0xe8dcc4, 0x9a6446, 0xc89a68][(k >> (4 + i * 2)) as usize % 3];
        let passo = i32::from((t.t * 2.4 + i as f32).sin() > 0.0);
        t.r(bx, base - 6, 7, 3, c);
        t.r(bx + 6, base - 7, 2, 2, c);
        t.p(bx + 7, base - 8, 0xf4ecd6);
        t.r(bx + 1, base - 3, 1, 3 - passo, sombra(c));
        t.r(bx + 5, base - 3, 1, 2 + passo, sombra(c));
    }
}

/// Caminhão de cabine redonda, carregado de sacas ou de cachos.
pub(super) fn caminhao(t: &mut Tela, x: i32, base: i32, dir: i32, k: u64) {
    let e = |dx: i32, w: i32| if dir > 0 { x + dx } else { x + 25 - dx - w };
    let c = [0x3c6a8c, 0xc4573f, 0x5c7a58, 0xd8a848][k as usize % 4];
    t.r(e(0, 17), base - 4, 17, 2, 0x7a5644);
    for i in 0..4 {
        if k >> 3 & 1 == 0 {
            t.r(e(1 + i * 4, 3), base - 8, 3, 4, 0xe0d0a4);
            t.r(e(1 + i * 4, 3), base - 6, 3, 1, 0xb8a47c);
        } else {
            t.r(e(1 + i * 4, 3), base - 7 - i % 2, 3, 3 + i % 2, if i % 2 == 0 { 0x9fb850 } else { 0xe0c44c });
        }
    }
    t.r(e(18, 4), base - 9, 4, 7, c);
    t.r(e(17, 5), base - 9, 5, 1, mix(c, 0xffffff, 0.3));
    t.r(e(20, 2), base - 7, 2, 2, 0xb0ccd0);
    t.r(e(22, 3), base - 5, 3, 3, c);
    for dx in [2, 6, 19] {
        t.r(e(dx, 3), base - 2, 3, 2, 0x1e2024);
    }
    super::super::farois(t, x, base, 25, dir);
}

/// Casa de caboclo: barro, sapê, e o fogo por dentro.
fn cabocla(t: &mut Tela, x: i32, base: i32, k: u64) {
    t.r(x, base - 7, 22, 7, 0xb58a62);
    for i in 0..5 {
        t.r(x + 2 + i * 4, base - 7, 1, 7, 0x8f6a4a);
    }
    for i in 0..7 {
        t.r(x - 3 + i, base - 8 - i, 28 - i * 2, 1, if i % 2 == 0 { 0xb39a62 } else { 0x9a834f });
    }
    t.r(x + 13, base - 5, 4, 5, 0x4a3428);
    t.janela(x + 5, base - 5, 3, 3, 1);
    fumaca(t, x + 16 + (k & 3) as i32, base - 15, 10);
}

/// Barraca de lona de quem abria a linha.
fn barraca(t: &mut Tela, x: i32, base: i32) {
    for i in 0..8 {
        t.r(x + 7 - i, base - 8 + i, 1 + i * 2, 1, if i == 7 { 0xb8ab8c } else { 0xe8dec4 });
        t.p(x + 7 + i, base - 8 + i, 0xb8ab8c);
    }
    t.r(x + 6, base - 4, 3, 4, 0x4a4038);
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn quadro(t: &mut Tela, qual: Q, x: i32, base: i32, h: i32, s: u64, folha: Rgb) {
    let k = |n: i64| hash(s as i64 & 0xffff, 2131 + n);
    let e = t.epoca;
    match qual {
        Q::Olaria => {
            // Fornos redondos, galpão de secagem e pilhas de tijolo
            for (i, dx) in [40, 74].into_iter().enumerate() {
                for j in 0..26i32 {
                    let a = ((169 - (j - 13) * (j - 13)) as f32).sqrt() as i32;
                    t.r(x + dx + j, base - a, 1, a, if j < 16 { 0xb8654a } else { 0x8c4a3a });
                    if a > 4 && j % 4 == 0 {
                        t.r(x + dx + j, base - a + 2, 1, a - 2, 0x9c5440);
                    }
                }
                t.r(x + dx + 10, base - 6, 6, 6, 0x3a2824);
                t.r(x + dx + 12, base - 3, 3, 3, 0xf09a3c);
                t.brilho(x + dx + 13, base - 3, 12, 0.6 - i as f32 * 0.2);
            }
            let a = (h + 6).min(36);
            t.r(x + 104, base - a, 5, a, 0xa85c48);
            t.r(x + 107, base - a, 2, a, 0x7c4238);
            t.r(x + 103, base - a, 7, 2, 0x6a3c34);
            fumaca(t, x + 106, base - a - 2, 24);
            for i in 0..5 {
                t.r(x + 122 + i * 14, base - 9, 1, 9, 0x6a4a34);
            }
            for i in 0..4 {
                t.r(x + 118 + i * 2, base - 10 - i, 66 - i * 4, 1, if i == 0 { 0x7a3c30 } else { 0xb0553f });
            }
            for i in 0..4 {
                for y in 0..3 {
                    t.r(x + 124 + i * 14, base - 2 - y * 2, 10, 1, 0xc8785a);
                }
            }
            for i in 0..3 {
                let a = 4 + resto(k(i), 5);
                t.r(x + 196 + i as i32 * 13, base - a, 11, a, 0xc06a4c);
                for y in (1..a).step_by(2) {
                    t.r(x + 196 + i as i32 * 13, base - y, 11, 1, 0x9c5440);
                }
            }
            gente(t, x + 116, base + 1, k(4));
            gente(t, x + 188, base + 1, k(5));
            if e == Epoca::Sessenta {
                caminhao(t, x + 236, base + 1, 1, k(6));
            } else {
                carrocao(t, x + 236, base + 1, 1, k(6) | 1);
            }
            t.araucaria(x + 18, base, h, k(7));
        }
        Q::Turma => {
            // Quem abriu e quem conserva a linha
            t.arvore(x + 12, base, h, folha, s);
            if e == Epoca::Abertura {
                for i in 0..3 {
                    barraca(t, x + 34 + i * 22, base - i % 2);
                }
            } else {
                // Casa de turma, igual em toda a linha
                t.r(x + 36, base - 9, 46, 9, if e == Epoca::Trinta { 0xd8b070 } else { 0xd8d4c0 });
                t.r(x + 36, base - 2, 46, 2, 0x7a4a3c);
                for i in 0..5 {
                    t.r(x + 34 + i * 2, base - 10 - i, 50 - i * 4, 1, if i == 0 { 0x7a3c30 } else { 0xb0553f });
                }
                for i in [40, 52, 64, 75] {
                    t.janela(x + i, base - 7, 3, 3, i as u64);
                }
                t.r(x + 58, base - 6, 4, 6, 0x5a4034);
                fumaca(t, x + 76, base - 15, 10);
            }
            t.r(x + 100, base - 2, 5, 1, 0x4a3428);
            t.r(x + 101, base - 4, 3, 2, 0xf09a3c);
            t.brilho(x + 102, base - 4, 14, 0.7);
            fumaca(t, x + 102, base - 5, 12);
            // Dormentes empilhados e trilhos à espera
            for y in 0..4 {
                for i in 0..5 - y {
                    t.r(
                        x + 116 + i * 7 + y * 3,
                        base - 2 - y * 2,
                        6,
                        2,
                        if (i + y) % 2 == 0 { 0x7a5640 } else { 0x8f6a4c },
                    );
                }
            }
            t.r(x + 158, base - 1, 40, 1, 0x6a7478);
            t.r(x + 161, base - 2, 40, 1, 0x8a9498);
            // Picareta sobe e desce
            for i in 0..4i32 {
                let gx = x + 166 + i * 17;
                gente(t, gx, base + 1, k(i64::from(i)) | 1);
                let sobe = (t.t * 2.6 + i as f32 * 1.3).sin();
                let (px, py) = (gx + 4 + i32::from(sobe < 0.0), base - 5 - (sobe * 4.0) as i32);
                t.r(px, py, 1, (base - 3 - py).max(1), 0x8f6a4c);
                t.r(px - 1, py, 3, 1, 0x5a646a);
            }
            // Vagonete de terra
            t.r(x + 240, base - 6, 14, 4, 0x8a5f40);
            t.r(x + 242, base - 8, 10, 2, 0xa87a50);
            t.r(x + 242, base - 2, 2, 2, 0x2a2e34);
            t.r(x + 250, base - 2, 2, 2, 0x2a2e34);
            t.arvore(x + 272, base, vario(h, k(9)), folha, s >> 3);
        }
        Q::Derrubada => {
            // Pinheiros no chão e a junta de bois que leva a tora
            for i in 0..5 {
                let px = x + 14 + i * 21 + resto(k(i64::from(i)), 7);
                t.r(px, base - 3, 4, 3, 0x8a5f40);
                t.r(px, base - 3, 4, 1, 0xd0a878);
            }
            for i in 0..3 {
                let (px, py) = (x + 30 + i * 26, base - i % 2);
                t.r(px, py - 3, 44, 3, 0x8a6448);
                t.r(px, py - 3, 44, 1, 0xa87c58);
                t.r(px, py - 3, 2, 3, 0xd8b484);
            }
            for i in 0..3 {
                t.copa(x + 128 + i * 6, base - 2, 2, 0xc09468);
            }
            t.copa(x + 131, base - 6, 2, 0xc09468);
            t.copa(x + 137, base - 6, 2, 0xc09468);
            carro_de_boi(t, x + 154, base + 1, k(6) / 3 * 3);
            gente(t, x + 200, base + 1, k(7));
            gente(t, x + 112, base + 1, k(8) | 1);
            fumaca(t, x + 98, base - 3, 18);
            for i in 0..3 {
                t.araucaria(x + 214 + i * 25, base, vario(h, k(i64::from(i) + 10)).max(14) * 5 / 4, k(i64::from(i)));
            }
        }
        Q::Cabocla => {
            cabocla(t, x + 66, base, k(1));
            t.arvore(x + 20, base, h, folha, s);
            // Milho e mandioca atrás da casa
            for i in 0..17 {
                let a = 4 + i % 3;
                t.r(x + 102 + i * 4, base - a, 1, a, 0x7a9a48);
                t.p(x + 101 + i * 4, base - a + 1, 0xa8bc5c);
                t.p(x + 103 + i * 4, base - a + 2, 0xa8bc5c);
            }
            for i in 0..3 {
                let bx = x + 96 + i * 5 + ((t.t * 0.8 + i as f32 * 2.0).sin() * 2.0) as i32;
                t.r(bx, base, 2, 1, [0xf4ecd6, 0xb0553f, 0x4a3428][i as usize]);
            }
            gente(t, x + 58, base + 1, k(2) | 1);
            gente(t, x + 128, base + 1, k(3));
            if e != Epoca::Abertura {
                t.r(x + 178, base - 8, 1, 8, 0x6a5044);
                t.r(x + 202, base - 8, 1, 8, 0x6a5044);
                t.r(x + 179, base - 8, 23, 1, 0xd9d4c4);
                for i in 0..4 {
                    t.r(x + 181 + i * 5, base - 7, 4, 4 - i % 2, [0xf4ecd6, 0x4c7a94, 0xc4573f, 0xe0c890][i as usize]);
                }
            } else {
                cavalo(t, x + 180, base + 1, -1, k(5));
            }
            t.arvore(x + 226, base, vario(h, k(4)), folha, s >> 2);
            t.arvore(x + 254, base, h, folha, s >> 4);
        }
        Q::Canoas => {
            // Porto de rio: canoas, barricas e quem embarca
            agua(t, x + 20, base - 1, 180, 5);
            for i in 0..4 {
                let cx = x + 34 + i * 32 + ((t.t * 0.25 + i as f32 * 1.7).sin() * 5.0) as i32;
                t.r(cx, base, 20, 1, 0x7a4a30);
                t.r(cx + 2, base + 1, 16, 1, 0x5a3424);
                t.p(cx - 1, base - 1, 0x7a4a30);
                t.p(cx + 20, base - 1, 0x7a4a30);
                if i % 2 == 0 {
                    for j in 0..3 {
                        t.r(cx + 3 + j * 4, base - 3, 3, 3, 0xc0925c);
                        t.r(cx + 3 + j * 4, base - 2, 3, 1, 0x6a4a34);
                    }
                }
                gente(t, cx + 16, base, k(i64::from(i)) | 1);
                t.r(cx + 19, base - 10, 1, 11, 0x9a7a54);
            }
            t.r(x + 168, base - 2, 56, 1, 0x9a6a48);
            for i in 0..6 {
                t.r(x + 170 + i * 10, base - 1, 1, 4, 0x6a5044);
            }
            for i in 0..4 {
                t.r(x + 186 + i * 5, base - 7, 4, 5, 0xc0925c);
                t.r(x + 186 + i * 5, base - 5, 4, 1, 0x6a4a34);
            }
            gente(t, x + 178, base - 2, k(8));
            cabocla(t, x + 232, base, k(9));
            t.palmeira(x + 262, base, h, k(10));
            t.palmeira(x + 10, base, h * 4 / 5, k(11));
        }
        Q::Armazem => {
            // Armazéns do porto: barricas de mate, depois sacas, depois caminhões
            let c = [0xe8d8b0, 0xb06a50, 0xd4d4c4][(e as usize).min(2)];
            for i in 0..3 {
                let px = x + 26 + i * 56;
                t.r(px, base - 13, 54, 13, c);
                t.r(px + 50, base - 13, 4, 13, sombra(c));
                if e == Epoca::Sessenta {
                    // Abóbada de concreto
                    for j in 0..54i32 {
                        let a = (1.0 - ((j - 27) as f32 / 27.0).powi(2)) * 6.0;
                        t.r(px + j, base - 14 - a as i32, 1, a as i32 + 1, if j < 36 { 0xb8bcb4 } else { 0x949a96 });
                    }
                } else {
                    for j in 0..6 {
                        t.r(px + j * 4, base - 14 - j, 54 - j * 8, 1, if j % 2 == 0 { 0x8a4a3c } else { 0xb0553f });
                    }
                }
                for j in [8, 30] {
                    t.r(px + j, base - 9, 12, 9, 0x4c4038);
                    t.r(px + j, base - 9, 5, 9, [0x3c5c54, 0x7a4038, 0x5a7a84][(e as usize).min(2)]);
                }
                t.janela(px + 24, base - 10, 3, 2, i as u64 + 1);
            }
            for i in 0..7 {
                let px = x + 34 + i * 7;
                if e == Epoca::Abertura {
                    t.r(px, base - 5, 5, 6, 0xc0925c);
                    t.r(px, base - 3, 5, 1, 0x6a4a34);
                } else {
                    for y in 0..1 + i % 3 {
                        t.r(px, base - 2 - y * 3, 6, 3, 0xe0d0a4);
                        t.r(px, base - y * 3, 6, 1, 0xb8a47c);
                    }
                }
            }
            for i in 0..5 {
                let gx = x + 96 + i * 18;
                gente(t, gx, base + 2, k(i64::from(i)) & !1);
                t.r(gx - 1, base - 8, 4, 2, 0xe0d0a4);
            }
            match e {
                Epoca::Abertura => carrocao(t, x + 204, base + 1, 1, k(8) | 1),
                Epoca::Trinta => {
                    carro_de_boi(t, x + 200, base + 1, 1);
                    poste(t, x + 196, base + 1);
                }
                _ => {
                    caminhao(t, x + 200, base + 1, 1, k(8) & !8);
                    caminhao(t, x + 232, base + 1, 1, k(9) & !8);
                    poste(t, x + 196, base + 1);
                }
            }
            t.palmeira(x + 264, base, h, k(10));
        }
        Q::Piquenique => {
            // Domingo na serra: toalha no chão, chapéus e sombrinhas
            t.arvore(x + 24, base, h * 6 / 5, folha, s);
            t.arvore(x + 246, base, h, folha, s >> 2);
            for i in 0..3 {
                let px = x + 62 + i * 58;
                for j in 0..20 {
                    t.r(px + j, base + 1 + i % 2, 1, 2, if j / 2 % 2 == 0 { 0xc4573f } else { 0xf4ecd8 });
                }
                t.r(px + 8, base - 2 + i % 2, 5, 3, 0xb8864c);
                t.r(px + 9, base - 3 + i % 2, 3, 1, 0x8a5f34);
                gente(t, px - 5, base + 1, k(i64::from(i)) | 1);
                gente(t, px + 22, base + 1, k(i64::from(i) + 5) | 1);
                gente(t, px + 28, base + 1, k(i64::from(i) + 9) | 1);
                if e == Epoca::Trinta {
                    let c = [0xe0b04c, 0xd98fb0, 0x7ca8ac][i as usize];
                    for z in 0..4 {
                        t.r(px + 24 - z, base - 13 + z, 1 + z * 2, 1, c);
                    }
                    t.r(px + 24, base - 9, 1, 6, 0x5a5048);
                } else {
                    // Rádio de pilha
                    t.r(px + 15, base - 1 + i % 2, 3, 2, 0x4c8a94);
                    t.r(px + 17, base - 4 + i % 2, 1, 3, 0xc8ccc4);
                }
            }
            // A máquina no tripé
            t.r(x + 226, base - 7, 3, 3, 0x2c2c30);
            t.r(x + 225, base - 4, 1, 4, 0x6a5044);
            t.r(x + 229, base - 4, 1, 4, 0x6a5044);
            gente(t, x + 232, base + 1, k(20) | 1);
        }
        Q::Excursao => {
            // Cordada a pé, com cajado, rumo ao Marumbi
            for i in 0..210 {
                let m = (i as f32 / 210.0 * std::f32::consts::PI).sin();
                let a = (m * h as f32 * 0.6) as i32;
                t.r(x + 34 + i, base - a, 1, a, if i < 90 { mix(folha, 0xf0e8a0, 0.25) } else { folha });
                if i % 3 == 0 {
                    t.p(x + 34 + i, base - a * 2 / 3, 0xc8a878);
                }
            }
            for i in 0..6i32 {
                let dx = (28 + i * 11 + (t.t * 1.2) as i32) % 180;
                let sobe = ((dx as f32 / 210.0 * std::f32::consts::PI).sin() * h as f32 * 0.6) as i32;
                gente(t, x + 34 + dx, base - sobe + 1, k(i64::from(i)) & !1);
                t.r(x + 32 + dx, base - sobe - 4, 2, 3, [0x8a7a50, 0xa85c40, 0x5c7a58][i as usize % 3]);
                t.r(x + 38 + dx, base - sobe - 6, 1, 7, 0x8f6a4c);
            }
            t.arvore(x + 14, base, h, folha, s);
            t.arvore(x + 252, base, vario(h, k(8)), folha, s >> 2);
            t.arvore(x + 272, base, h * 3 / 4, folha, s >> 3);
        }
        Q::Reservatorio => {
            // Água da serra: tanque de pedra, casa de registro e adutora
            t.r(x + 60, base - 8, 100, 8, 0xc8c0a8);
            t.r(x + 60, base - 9, 100, 1, 0xf0e8d4);
            t.r(x + 152, base - 8, 8, 8, 0x9a9484);
            for i in 0..12 {
                t.r(x + 64 + i * 8, base - 8, 1, 8, 0xa8a08c);
            }
            for i in 0..24 {
                t.r(x + 62 + i * 4, base - 12, 1, 3, 0x40505a);
            }
            t.r(x + 60, base - 12, 98, 1, 0x40505a);
            t.r(x + 100, base - 19, 18, 11, 0xf0e4c4);
            for i in 0..4 {
                t.r(x + 98 + i * 2, base - 20 - i, 22 - i * 4, 1, 0xa8503c);
            }
            t.janela(x + 103, base - 16, 3, 4, 1);
            t.janela(x + 112, base - 16, 3, 4, 2);
            for i in 0..80 {
                t.r(x + 160 + i, base - 3, 1, 2, if i % 16 < 2 { 0x2c3438 } else { 0x4c565c });
            }
            agua(t, x + 20, base, 40, 3);
            t.r(x + 58, base - 4, 3, 4, 0xc4e2e0);
            gente(t, x + 142, base + 1, k(1));
            t.araucaria(x + 184, base, h, k(2));
            t.araucaria(x + 214, base, h * 5 / 4, k(3));
            t.araucaria(x + 250, base, h, k(4));
            t.arvore(x + 10, base, h, folha, s);
        }
        Q::Loteamento => {
            // Casas iguais numa rua ainda de terra
            for i in 0..7 {
                let px = x + 14 + i * 36;
                let c = [0xe8dcc0, 0xa8c8c4, 0xe0b89c, 0xd8d49c][(k(i64::from(i)) % 4) as usize];
                t.r(px, base - 8, 20, 8, c);
                t.r(px + 17, base - 8, 3, 8, sombra(c));
                for z in 0..4 {
                    t.r(px - 1 + z * 2, base - 9 - z, 22 - z * 4, 1, if z == 0 { 0x8a4a3c } else { 0xc06a4c });
                }
                t.janela(px + 3, base - 6, 4, 3, k(i64::from(i)) >> 4);
                t.r(px + 10, base - 6, 4, 6, 0x5c7a84);
                t.r(px + 16, base - 17, 1, 6, 0x5a646a);
                t.r(px + 14, base - 17, 5, 1, 0x5a646a);
                for j in 0..5 {
                    t.r(px + 22 + j * 3, base - 3, 1, 3, 0xe4dcc8);
                }
                if i % 3 == 1 {
                    t.arvore(px + 28, base, h / 2, folha, k(i64::from(i)));
                }
            }
            for i in 0..4 {
                gente(t, x + 40 + i * 58, base + 2, k(i64::from(i) + 10));
                poste(t, x + 34 + i * 72, base + 1);
            }
            carro(t, x + 120, base + 2, 1, k(20));
        }
        _ => {}
    }
}
