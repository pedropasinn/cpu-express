//! Quadros compostos do plano médio: fazendas, vilas, feiras, fábricas, paredões.
//! Cada trecho tem o seu baralho e só repete uma carta depois de mostrar todas.
use crate::camadas::{Fino, passo};
use crate::epoca::Epoca;
use crate::paisagem::{Item, Lugar, Receita, Tela, item, onda, resto};
use crate::vista::{Flora, Vista, Zona};
use cpu_express::rng::hash;
use cpu_express::theme::{Rgb, mix};

#[path = "quadros_antigos.rs"]
pub(crate) mod antigos;

pub const LARGO: i64 = 290;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Q {
    Bosque,
    Pinheiral,
    Clareira,
    Fazenda,
    Lavoura,
    Eolicas,
    Capela,
    Vila,
    Bairro,
    Fabrica,
    Serraria,
    Campinho,
    Feira,
    Estufas,
    Haras,
    Lagoa,
    Paredao,
    Cascata,
    Pensil,
    Camping,
    Ruina,
    Flores,
    Pesca,
    Bananal,
    Engenho,
    Palafitas,
    Manguezal,
    Restinga,
    Silos,
    Patio,
    Estaleiro,
    Farol,
    Jardim,
    Olho,
    Torre,
    Avenida,
    Linhao,
    Aldeia,
    Castelo,
    Moinhos,
    Cactos,
    Veredas,
    MataAlta,
    Barroco,
    Rancho,
    Bombas,
    // De outros tempos
    Tropa,
    Colonia,
    Ervateira,
    Matriz,
    Casario,
    Chamines,
    Cinema,
    Conjunto,
    PostoDeGasolina,
    Obras,
    Olaria,
    Turma,
    Derrubada,
    Cabocla,
    Canoas,
    Armazem,
    Piquenique,
    Excursao,
    Reservatorio,
    Loteamento,
}

fn baralho(l: Lugar) -> &'static [Q] {
    use Q::*;
    use Vista as V;
    if let Some(b) = antigos::baralho(l) {
        return b;
    }
    match l.vista {
        // O Jardim Botânico, o Olho e a torre são de Curitiba.
        V::Metropole if l.semente < 100 => {
            &[Bairro, Jardim, Avenida, Bosque, Olho, Campinho, Fabrica, Lagoa, Torre, Bairro, Feira]
        }
        V::Metropole => &[Bairro, Avenida, Bosque, Campinho, Fabrica, Bairro, Lagoa, Feira, Patio, Avenida, Linhao],
        V::Planalto => {
            &[Fazenda, Estufas, Bairro, Campinho, Linhao, Fabrica, Haras, Clareira, Lavoura, Feira, Pinheiral]
        }
        V::Pinhais => &[Pinheiral, Fazenda, Eolicas, Haras, Lagoa, Lavoura, Capela, Clareira, Serraria, Flores, Linhao],
        V::Serra => &[Bosque, Serraria, Paredao, Pinheiral, Fazenda, Flores, Capela, Lagoa, Clareira, Ruina],
        V::Represa => &[Lagoa, Bosque, Pesca, Paredao, Flores, Camping, Clareira, Linhao, Ruina],
        V::Cascata => &[Paredao, Bosque, Cascata, Flores, Pensil, Ruina, Clareira, Camping],
        V::Abismo => &[Clareira],
        V::Pico => &[Camping, Paredao, Bosque, Cascata, Flores, Fazenda, Clareira, Capela, Paredao, Pensil],
        V::Rio => &[Ruina, Paredao, Pensil, Bosque, Cascata, Pesca, Capela, Flores, Clareira],
        V::Varzea => &[Vila, Pesca, Bananal, Pensil, Bosque, Capela, Engenho, Flores, Campinho, Clareira],
        V::Arrozal => &[Bananal, Lavoura, Engenho, Vila, Haras, Lagoa, Feira, Fazenda, Capela, Clareira, Estufas],
        V::Mangue => &[Manguezal, Palafitas, Restinga, Pesca, Bosque, Manguezal, Estaleiro, Clareira, Bananal],
        V::Litoral => &[Vila, Silos, Restinga, Patio, Pesca, Farol, Estaleiro, Fabrica, Feira, Campinho, Palafitas],
        V::Praia => &[Restinga, Vila, Farol, Pesca, Restinga, Feira, Campinho, Estaleiro, Clareira],
        V::Cerrado => &[Veredas, Fazenda, Clareira, Silos, Haras, Veredas, Eolicas, Capela, Lagoa, Lavoura, Linhao],
        V::Sertao => &[Cactos, Capela, Clareira, Haras, Cactos, Lagoa, Vila, Eolicas, Paredao, Fazenda, Feira],
        V::Pampa => &[Haras, Clareira, Fazenda, Eolicas, Lagoa, Rancho, Silos, Capela, Bosque, Lavoura],
        V::Pantanal => &[Veredas, Palafitas, Clareira, Pesca, Haras, Veredas, Lagoa, Bosque, Pensil],
        V::Amazonia => &[MataAlta, Palafitas, Bosque, Pesca, MataAlta, Estaleiro, Clareira, Bananal, Vila],
        V::Minas => &[Barroco, Fazenda, Bosque, Capela, Paredao, Feira, Haras, Barroco, Ruina, Lagoa, Flores, Clareira],
        V::Canavial => &[Engenho, Clareira, Vila, Silos, Capela, Fabrica, Clareira, Lagoa, Campinho, Linhao],
        V::Cafezal => &[Fazenda, Clareira, Capela, Vila, Serraria, Haras, Clareira, Lagoa, Feira, Bosque],
        V::Cidadela => &[Aldeia, Castelo, Feira, Aldeia, Bosque, Capela, Patio, Aldeia, Lagoa, Flores],
        V::Alpes => &[Aldeia, Paredao, Bosque, Cascata, Capela, Pinheiral, Flores, Haras, Pensil, Camping],
        V::LagoAlpino => &[Aldeia, Pesca, Pinheiral, Castelo, Bosque, Lagoa, Capela, Camping],
        V::Bocage => &[Fazenda, Aldeia, Bosque, Haras, Lagoa, Capela, Castelo, Lavoura, Flores, Clareira],
        V::Vinhedo => &[Aldeia, Clareira, Castelo, Capela, Flores, Clareira, Aldeia, Fazenda, Lagoa],
        V::Planicie => &[Moinhos, Clareira, Aldeia, Estufas, Lagoa, Moinhos, Eolicas, Haras, Clareira, Fazenda],
        V::Taiga => &[Pinheiral, Lagoa, Serraria, Aldeia, Bosque, Camping, Pinheiral, Pesca, Clareira, Paredao],
        V::Mediterraneo => &[Aldeia, Pesca, Farol, Estaleiro, Clareira, Castelo, Feira, Restinga, Capela],
        V::Charneca => &[Clareira, Lagoa, Castelo, Haras, Ruina, Paredao, Clareira, Aldeia, Cascata],
        V::Floresta => &[Pinheiral, Bosque, Aldeia, Lagoa, Serraria, Castelo, Capela, Clareira, Paredao, Camping],
        V::Deserto => &[Cactos, Clareira, Paredao, Bombas, Cactos, Rancho, Ruina, Clareira, Linhao, Camping],
        V::Rochosas => &[Pinheiral, Paredao, Camping, Bosque, Cascata, Serraria, Rancho, Lagoa, Pensil, Clareira],
        V::Pradaria => &[Rancho, Silos, Clareira, Bombas, Haras, Eolicas, Clareira, Capela, Linhao, Lagoa],
        V::Milharal => &[Rancho, Clareira, Silos, Vila, Fazenda, Eolicas, Lagoa, Campinho, Rancho, Capela],
        V::Outono => &[Bosque, Rancho, Capela, Lagoa, Pensil, Bosque, Vila, Serraria, Clareira, Pinheiral],
        V::Pantano => &[Manguezal, Palafitas, Bosque, Pesca, Manguezal, Clareira, Vila, Lagoa],
        V::Sequoias => &[Pinheiral, Camping, Bosque, Serraria, Lagoa, Cascata, Clareira, Pensil],
        V::Pacifico => &[Farol, Clareira, Restinga, Vila, Bosque, Haras, Pesca, Clareira, Flores],
    }
}

/// Uma volta inteira do baralho antes de repetir; cada volta sai em outra ordem.
fn carta(l: Lugar, b: i64, dia: i64) -> Q {
    let q = sorteio(l, b, dia);
    let q = if l.neve && matches!(q, Q::Flores | Q::Bananal | Q::Campinho) { Q::Pinheiral } else { q };
    let q = if !l.europa && q == Q::Castelo { Q::Capela } else { q };
    let q = if l.plano && matches!(q, Q::Paredao | Q::Cascata) { Q::Bosque } else { q };
    // Na virada do baralho, um respiro no lugar de duas cartas iguais.
    if q == sorteio(l, b - 1, dia) { Q::Clareira } else { q }
}

fn sorteio(l: Lugar, b: i64, dia: i64) -> Q {
    let m = baralho(l);
    let n = m.len() as i64;
    let (volta, i) = (b.div_euclid(n), b.rem_euclid(n));
    let mut ordem: Vec<i64> = (0..n).collect();
    for k in (1..n).rev() {
        let j = (hash(volta * 64 + k, 701 + l.semente + dia) % (k as u64 + 1)) as i64;
        ordem.swap(k as usize, j as usize);
    }
    m[ordem[i as usize] as usize]
}

pub(crate) struct Cx<'a> {
    pub l: Lugar,
    pub dia: i64,
    pub colonial: bool,
    pub q: &'a Receita,
}

pub(crate) fn pintar(t: &mut Tela, base: i32, d: i64, h: i32, cx: &Cx) {
    for b in d.div_euclid(LARGO) - 1..(d + i64::from(t.w)).div_euclid(LARGO) + 1 {
        let s = hash(b, 711 + cx.l.semente);
        let mut qual = carta(cx.l, b, cx.dia);
        // A cidade avança sobre os quadros conforme a estação cresce.
        if cx.l.epoca == Epoca::Hoje && s % 100 < 15 * u64::from(cx.l.nivel) {
            qual = if cx.l.nivel >= 3 && s >> 9 & 1 == 0 {
                Q::Bairro
            } else if cx.l.flora == Flora::Temperada && cx.l.semente % 2 == 0 {
                Q::Aldeia
            } else {
                Q::Vila
            };
        }
        quadro(t, qual, (b * LARGO - d) as i32, base, h, s >> 8, cx);
    }
}

/// Alturas bem desiguais: de arbusto a gigante.
fn vario(h: i32, k: u64) -> i32 {
    h * (52 + resto(k, 84)) / 100
}

fn gente(t: &mut Tela, x: i32, base: i32, k: u64) {
    const ROUPA: [Rgb; 6] = [0xc4573f, 0x3f7f8c, 0xe0a94c, 0xf4ecd6, 0x8a5f94, 0x6b8a54];
    const PELE: [Rgb; 3] = [0xe6b88c, 0xb57c50, 0x7a4c34];
    if t.epoca != Epoca::Hoje {
        return antigos::gente(t, x, base, k);
    }
    let anda = i32::from((t.t * 4.0 + (k & 7) as f32).sin() > 0.0);
    const CABELO: [Rgb; 4] = [0x2b2320, 0x6a4430, 0xc98a4a, 0xe4dfd4];
    let roupa = ROUPA[(k >> 5) as usize % 6];
    let anda = if k & 1 == 0 { anda } else { 0 };
    t.r(x, base - 2, 1, 2, 0x3c4650);
    t.r(x + 1 - anda, base - 2, 1, 2, 0x2c3640);
    if k >> 11 & 3 == 0 {
        t.r(x - 1, base - 2, 4, 1, roupa);
    }
    t.r(x, base - 5, 2, 3, roupa);
    t.r(x + 1, base - 4, 1, 2, mix(roupa, 0x20303c, 0.3));
    t.r(x, base - 7, 2, 2, PELE[(k >> 3) as usize % 3]);
    match k >> 13 & 3 {
        0 => t.r(x - 1, base - 8, 4, 1, 0xe9cf8c),
        1 => t.r(x, base - 8, 2, 1, ROUPA[(k >> 8) as usize % 6]),
        _ => t.r(x, base - 8, 2, 1, CABELO[(k >> 9) as usize % 4]),
    }
}

fn poste(t: &mut Tela, x: i32, base: i32) {
    let base = base + 4 * i32::from(t.epoca.lamparina());
    t.r(x, base - 11, 1, 11, 0x46525a);
    t.r(x, base - 12, 3, 1, 0x46525a);
    t.p(x + 2, base - 11, 0xf4ecc0);
    t.brilho(x + 2, base - 10, 9, 0.6);
}

/// Bandeirinhas entre dois pontos.
fn varal(t: &mut Tela, x: i32, y: i32, w: i32) {
    for i in 0..w {
        let cai = i * (w - i) * 4 / (w * w / 3).max(1) / 3;
        t.p(x + i, y + cai, 0x5a5048);
        if i % 3 == 1 {
            t.r(x + i, y + cai + 1, 2, 2, [0xc4573f, 0xe0a94c, 0x3f7f8c, 0x6d9459][(i / 3) as usize % 4]);
        }
    }
}

fn fumaca(t: &mut Tela, x: i32, y: i32, n: i32) {
    let c = t.cor(0xe4e2da);
    for i in 0..n {
        let s = (t.t * 0.9 + i as f32 * 0.6 + x as f32).sin();
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 0)] {
            t.mistura(x + i + s as i32 + dx, y - i * 2 / 3 + dy, c, 0.5 * (1.0 - i as f32 / n as f32));
        }
    }
}

fn agua(t: &mut Tela, x: i32, y: i32, w: i32, h: i32) {
    for yy in 0..h {
        let rec = [2, 0, 0, 1, 3][(yy * 5 / h.max(1)) as usize % 5] * w / 24;
        for xx in rec..w - rec {
            let brilha = hash(i64::from(xx / 4) + (t.t * 0.9) as i64, i64::from(yy) + 721).is_multiple_of(9);
            t.p(
                x + xx,
                y + yy,
                if brilha {
                    0xc4e2e0
                } else if yy < 2 {
                    0x7db8c0
                } else {
                    0x4c8fa0
                },
            );
        }
    }
}

/// Rocha com estratos, luz de um lado e musgo no topo.
fn rocha(t: &mut Tela, x: i32, base: i32, w: i32, h: i32, k: i64) {
    let deserto = t.vista == Vista::Deserto;
    let topo = match (t.neve, deserto) {
        (true, _) => (0xf2f6f8, 0xd8e4ec),
        (_, true) => (0xe0a878, 0xc98a60),
        _ => (0x7fa45c, 0x568050),
    };
    for i in 0..w {
        let b = (i.min(w - i) as f32 / (w as f32 * 0.22)).min(1.0);
        let a = (h as f32 * b.sqrt() * (0.62 + 0.38 * onda(i64::from(i), 17, k))) as i32;
        for y in 0..a {
            let bloco = hash(i64::from(i / 7) + k, i64::from((y + i / 5) / 4)) % 5;
            let c = [0x9a9a90, 0x8a8c86, 0xa8a598, 0x7b8280, 0x93938a][bloco as usize];
            let c = if deserto { mix(c, 0xc87850, 0.6) } else { c };
            let c = if (y + i / 5) % 4 == 0 { mix(c, 0x34444c, 0.35) } else { c };
            t.p(x + i, base - a + y, if i * 3 > w * 2 { mix(c, 0x2c4048, 0.28) } else { c });
        }
        let musgo = 1 + (hash(i64::from(i / 2), k) % 4) as i32;
        t.r(x + i, base - a, 1, musgo.min(a), if i % 3 == 0 { topo.0 } else { topo.1 });
    }
}

/// Casa grande com varanda.
fn sede(t: &mut Tela, x: i32, base: i32) {
    t.r(x, base - 10, 34, 10, 0xf6eedb);
    t.r(x + 29, base - 10, 5, 10, 0xc9c0a8);
    for i in 0..5 {
        t.r(x - 2 + i * 2, base - 11 - i, 38 - i * 4, 1, if i == 0 { 0x7a3c30 } else { 0xb0553f });
    }
    t.r(x - 3, base - 7, 40, 1, 0x9c4a3c);
    for i in 0..6 {
        t.r(x - 2 + i * 7, base - 6, 1, 6, 0x3f6a8c);
    }
    for i in [3, 10, 24] {
        t.janela(x + i, base - 5, 3, 4, i as u64);
    }
    t.r(x + 17, base - 6, 4, 6, 0x3f6a8c);
}

fn silo(t: &mut Tela, x: i32, base: i32, w: i32, h: i32) {
    t.r(x, base - h, w, h, 0xc4cccc);
    t.r(x, base - h, 1, h, 0xe6ecea);
    t.r(x + w - w / 3, base - h, w / 3, h, 0x8c9a9e);
    for y in (2..h).step_by(3) {
        t.r(x, base - y, w, 1, 0xa3afb0);
    }
    for i in 0..w / 2 {
        t.r(x + i, base - h - 1 - i / 2, w - i * 2, 1, 0xa3afb0);
    }
}

fn trator(t: &mut Tela, x: i32, base: i32) {
    if t.epoca < Epoca::Sessenta {
        return antigos::arado(t, x, base);
    }
    t.r(x, base - 5, 7, 3, 0xc4573f);
    t.r(x, base - 8, 4, 3, 0x9c4038);
    t.r(x + 1, base - 7, 2, 2, 0xbfd8d8);
    t.copa(x + 1, base - 2, 1, 0x3a3a40);
    t.r(x + 6, base - 2, 2, 2, 0x3a3a40);
    t.r(x + 6, base - 8, 1, 3, 0x46525a);
}

fn predinho(t: &mut Tela, x: i32, base: i32, w: i32, h: i32, k: u64) {
    let c = [0xe9cfa4, 0xd9a48c, 0xb9cbc4, 0xf0e4c8, 0xa9b8c8, 0xe0bd84][k as usize % 6];
    t.r(x, base - h, w, h, c);
    t.r(x + w - 3, base - h, 3, h, mix(c, 0x40586c, 0.32));
    t.r(x - 1, base - h - 1, w + 2, 1, mix(c, 0x40384c, 0.5));
    for (n, y) in (3..h - 4).step_by(5).enumerate() {
        for (m, jx) in (2..w - 4).step_by(4).enumerate() {
            t.janela(x + jx, base - h + y, 2, 3, k >> (n * 3 + m) & 7);
            if k >> 9 & 1 == 0 {
                t.r(x + jx - 1, base - h + y + 3, 4, 1, mix(c, 0x40384c, 0.3));
            }
        }
    }
    // Loja no térreo, com toldo
    t.r(x + 1, base - 4, w - 4, 4, 0x4a5c66);
    t.r(x, base - 5, w - 2, 1, [0xc4573f, 0x3f7f8c, 0xe0a94c][(k >> 5) as usize % 3]);
    if k >> 7 & 3 == 0 {
        t.r(x + w / 2, base - h - 5, 4, 4, 0x8d9ca0);
    }
}

fn eolica(t: &mut Tela, x: i32, base: i32, h: i32, k: u64) {
    t.r(x, base - h, 1, h, 0xf2f4ee);
    t.r(x + 1, base - h * 2 / 3, 1, h * 2 / 3, 0xc4ced0);
    t.r(x - 1, base - h - 1, 4, 2, 0xf2f4ee);
    let pa = (h as f32 * 0.42).max(6.0);
    for n in 0..3 {
        let a = t.t * 0.9 + k as f32 + n as f32 * 2.0944;
        for q in 1..pa as i32 {
            t.p(x + (a.cos() * q as f32) as i32, base - h + (a.sin() * q as f32) as i32, 0xfafaf4);
        }
    }
}

#[allow(clippy::too_many_lines)]
fn quadro(t: &mut Tela, qual: Q, x: i32, base: i32, h: i32, s: u64, cx: &Cx) {
    let q = cx.q;
    let folha = mix(q.mata.0, 0x5f9858, 0.5);
    let k = |n: i64| hash(s as i64 & 0xffff, 731 + n);
    let serrana = cx.l.vista.zona() == Zona::Serra && cx.l.flora != Flora::Temperada;
    let conifera = cx.l.flora == Flora::Temperada && cx.l.vista.zona() == Zona::Serra;
    let mato = |t: &mut Tela, x: i32, n: i64| {
        let r = k(n + 40);
        let it = q.itens[r as usize % q.itens.len().max(1)];
        item(t, it, x, base, vario(h, r >> 8), r >> 16, q);
    };
    match qual {
        Q::Tropa
        | Q::Colonia
        | Q::Ervateira
        | Q::Matriz
        | Q::Casario
        | Q::Chamines
        | Q::Cinema
        | Q::Conjunto
        | Q::PostoDeGasolina
        | Q::Obras
        | Q::Olaria
        | Q::Turma
        | Q::Derrubada
        | Q::Cabocla
        | Q::Canoas
        | Q::Armazem
        | Q::Piquenique
        | Q::Excursao
        | Q::Reservatorio
        | Q::Loteamento => antigos::quadro(t, qual, x, base, h, s, folha),
        Q::Bosque => {
            for i in 0..19 {
                let r = k(i);
                let (tx, ty) = (x + i as i32 * 15 + resto(r, 11), base - i32::from(i % 3 == 0));
                let alto = vario(h, r >> 8);
                match (r >> 16) % if serrana { 9 } else { 6 } {
                    0 if conifera || cx.l.flora == Flora::Sul && cx.l.vista <= Vista::Serra => {
                        t.araucaria(tx, ty, alto.max(10), r >> 20)
                    }
                    1 if cx.l.flora == Flora::Tropical || cx.l.vista >= Vista::Cascata => {
                        t.palmeira(tx, ty, alto.max(9), r >> 20)
                    }
                    7 => t.bambu(tx, ty, alto.max(9), r >> 20),
                    8 => t.arvore(tx, ty, alto * 3 / 4, 0xa877b4, r >> 20),
                    v => t.arvore(
                        tx,
                        ty,
                        alto,
                        mix(folha, [0x8fae5c, 0x2f6450, 0xb0b45c, 0x4c8a68][v as usize % 4], 0.35),
                        r >> 20,
                    ),
                }
            }
        }
        Q::Pinheiral => {
            for i in 0..13 {
                let r = k(i);
                t.araucaria(x + i as i32 * 22 + resto(r, 14), base - (i & 1) as i32, vario(h, r >> 8).max(10), r >> 16);
            }
            item(t, Item::Moita, x + 60, base, h, 1, q);
        }
        Q::Clareira => {
            // Respiro: uma árvore enorme e quase mais nada
            t.arvore(x + 90 + resto(s, 80), base, h * 5 / 4, folha, s);
            mato(t, x + 30, 1);
            mato(t, x + 220, 2);
        }
        Q::Fazenda => {
            t.arvore(x + 4, base, h, folha, s);
            sede(t, x + 30, base);
            t.arvore(x + 72, base, vario(h, s >> 3), 0xe5bd4e, s);
            item(t, Item::Galpao, x + 92, base, h, s, q);
            silo(t, x + 122, base, 8, h * 9 / 10);
            silo(t, x + 132, base, 8, h * 7 / 10);
            for i in 0..14 {
                t.r(x + 148 + i * 9, base - 4, 1, 4, 0xe9dfc8);
            }
            t.r(x + 148, base - 3, 118, 1, 0xe9dfc8);
            for i in 0..4 {
                t.vaca(x + 156 + i * 26 + resto(k(i64::from(i)), 9), base + 1, k(i64::from(i)) >> 4);
            }
            let vai = ((t.t * 0.05 + s as f32).sin() * 40.0) as i32;
            trator(t, x + 200 + vai, base + 2);
        }
        Q::Lavoura => {
            // Morro lavrado em curvas de nível
            let (a, b) = [(0x9cc060, 0x6f9c50), (0xe0c468, 0xc09a4c), (0xb07a54, 0x8f5f44)][s as usize % 3];
            for i in 0..250 {
                let m = (i as f32 / 250.0 * std::f32::consts::PI).sin();
                let alto = (m * h as f32 * 0.62) as i32;
                for y in 0..alto {
                    let faixa = (y * 10 / alto.max(1) + i / 60) % 2 == 0;
                    t.p(x + 20 + i, base - alto + y, if faixa { a } else { b });
                }
                if i % 5 == 0 && alto > 3 {
                    t.p(x + 20 + i, base - alto - 1, a);
                }
            }
            t.arvore(x + 148, base - h * 3 / 5, vario(h, s) * 3 / 5, folha, s);
            trator(t, x + 90 + (t.t * 1.5) as i32 % 70, base - h / 3);
        }
        Q::Eolicas => {
            for (i, dx) in [20, 95, 175, 250].into_iter().enumerate() {
                eolica(t, x + dx, base, h * (15 - i as i32 % 2 * 4) / 10, s >> i & 7);
            }
            item(t, Item::Vacas, x + 60, base, h, s, q);
            item(t, Item::Cerca, x + 130, base, h, s, q);
        }
        Q::Capela => {
            for i in 0..150 {
                let m = (i as f32 / 150.0 * std::f32::consts::PI).sin();
                let alto = (m * h as f32 * 0.5) as i32;
                t.r(x + 60 + i, base - alto, 1, alto, if i < 70 { mix(q.campo.0, 0xf0e8a0, 0.2) } else { q.campo.1 });
            }
            t.igreja(x + 124, base - h / 2 + 1, (h * 3 / 5).clamp(10, 18));
            for (i, dx) in [108, 150, 160].into_iter().enumerate() {
                let a = h / 2 - i as i32;
                t.r(x + dx, base - h / 2 - a + 3, 3, a, 0x3f6b4a);
                t.r(x + dx + 1, base - h / 2 - a + 1, 1, 3, 0x5a8a54);
            }
            mato(t, x + 14, 1);
            mato(t, x + 232, 2);
        }
        Q::Vila => {
            let mut px = x + 6;
            for i in 0..9 {
                let r = k(i);
                if i == 4 {
                    t.igreja(px + 2, base, (h * 9 / 10).clamp(14, 30));
                    px += 30;
                    continue;
                }
                t.casa(px, base, r, cx.colonial);
                px += 22 + resto(r >> 30, 9);
                if r >> 20 & 3 == 0 {
                    t.arvore(px - 3, base, vario(h, r >> 24), folha, r);
                    px += 9;
                }
            }
            for i in 0..5 {
                poste(t, x + 24 + i * 56, base + 1);
                gente(t, x + 38 + i * 50 + resto(k(i64::from(i) + 20), 20), base + 2, k(i64::from(i) + 20));
            }
            varal(t, x + 136, base - 9, 44);
        }
        Q::Bairro => {
            let mut px = x + 2;
            for i in 0..11 {
                let r = k(i);
                let w = 15 + resto(r, 12);
                if r >> 30 & 3 == 0 {
                    t.arvore(px + 6, base, vario(h, r >> 8), if r & 1 == 0 { 0xe5bd4e } else { folha }, r);
                    px += 15;
                } else {
                    predinho(t, px, base, w, 9 + resto(r >> 8, (h * 4 / 5).max(4)), r >> 16);
                    px += w + 2 + resto(r >> 40, 4);
                }
            }
            for i in 0..4 {
                poste(t, x + 30 + i * 70, base + 1);
                gente(t, x + 50 + i * 63, base + 2, k(i64::from(i) + 20));
            }
        }
        Q::Fabrica => {
            // Telhado em dente de serra, chaminés de tijolo
            t.r(x + 60, base - 11, 90, 11, 0xb06a50);
            t.r(x + 142, base - 11, 8, 11, 0x86503e);
            for i in 0..9 {
                for j in 0..5 {
                    t.r(x + 60 + i * 10 + j, base - 12 - j, 10 - j, 1, if j == 4 { 0x5a666a } else { 0x9fb4b8 });
                }
                t.janela(x + 63 + i * 10, base - 7, 5, 3, i as u64);
            }
            for (i, dx) in [158, 172].into_iter().enumerate() {
                let a = h * (12 - i as i32 * 3) / 10;
                t.r(x + dx, base - a, 5, a, 0xa85c48);
                t.r(x + dx + 3, base - a, 2, a, 0x7d4438);
                t.r(x + dx - 1, base - a, 7, 2, CREME);
                fumaca(t, x + dx + 2, base - a - 2, 22);
            }
            for i in 0..3 {
                silo(t, x + 186 + i * 13, base, 11, 11 + i % 2 * 3);
            }
            item(t, Item::Outdoor, x + 26, base, h, s, q);
            t.arvore(x + 8, base, h * 2 / 3, folha, s);
            t.arvore(x + 246, base, h * 3 / 4, folha, s);
        }
        Q::Serraria => {
            for (dx, n) in [(20, 4), (180, 3)] {
                for l in 0..n {
                    for i in 0..n - l {
                        let (px, py) = (x + dx + i * 5 + l * 2, base - 2 - l * 4);
                        t.copa(px, py, 2, 0xc09468);
                        t.p(px, py, 0x7a5644);
                    }
                }
            }
            t.r(x + 66, base - 6, 1, 6, 0x5f4538);
            t.r(x + 100, base - 6, 1, 6, 0x5f4538);
            for i in 0..5 {
                t.r(x + 60 + i * 2, base - 7 - i, 50 - i * 4, 1, 0x7a868a);
            }
            // Serra girando
            t.copa(x + 82, base - 4, 3, 0xc9d0cc);
            let a = t.t * 9.0;
            t.p(x + 82 + (a.cos() * 3.0) as i32, base - 4 + (a.sin() * 3.0) as i32, 0x46525a);
            t.r(x + 72, base - 2, 26, 2, 0x9a6a48);
            gente(t, x + 104, base, s);
            for i in 0..4 {
                t.araucaria(x + 126 + i * 13, base, vario(h, k(i64::from(i))).max(10), s >> i);
            }
            t.araucaria(x + 236, base, h * 5 / 4, s);
        }
        Q::Campinho => {
            t.r(x + 60, base - 1, 150, 4, 0x7fb45c);
            t.r(x + 134, base - 1, 1, 4, 0xf4f8ec);
            for (dx, w) in [(62, 1), (200, 1)] {
                t.r(x + dx, base - 7, 1, 7, 0xf4f8ec);
                t.r(x + dx + 8, base - 7, 1, 7, 0xf4f8ec);
                t.r(x + dx, base - 7, 9, w, 0xf4f8ec);
            }
            // Pelada: dois times atrás da mesma bola
            let bx = x + 134 + ((t.t * 0.45).sin() * 52.0 + (t.t * 1.3).cos() * 9.0) as i32;
            for i in 0..10i32 {
                let casa = x + 74 + i * 13;
                let px = casa + (bx - casa) * (2 + i % 3) / 9 + ((t.t * 1.7 + i as f32).sin() * 3.0) as i32;
                gente(t, px, base + i % 3, ((i as u64 * 8) & 24) | if i % 2 == 0 { 0 } else { 2 << 5 });
            }
            t.p(bx, base + 1 - ((t.t * 5.0).sin().abs() * 3.0) as i32, 0xffffff);
            for i in 0..9 {
                gente(t, x + 14 + i * 5, base - 1 - i % 2, k(i64::from(i)));
            }
            varal(t, x + 12, base - 10, 44);
            t.arvore(x + 238, base, h, folha, s);
            t.arvore(x + 262, base, h * 2 / 3, folha, s >> 3);
        }
        Q::Feira => {
            for i in 0..8 {
                let px = x + 24 + i * 28;
                let c = [0xc4573f, 0x3f7f8c, 0xe0a94c, 0x6d9459][(k(i64::from(i)) % 4) as usize];
                t.r(px, base - 7, 1, 7, 0x5a5048);
                t.r(px + 17, base - 7, 1, 7, 0x5a5048);
                for j in 0..9 {
                    t.r(px - 1 + j * 2 + j / 4, base - 9, 2, 3, if j % 2 == 0 { c } else { 0xf4ecd6 });
                }
                t.r(px + 1, base - 3, 16, 3, 0x9a6a48);
                for j in 0..5 {
                    t.r(
                        px + 2 + j * 3,
                        base - 4,
                        2,
                        1,
                        [0xe0702f, 0x7fb45c, 0xe5c84e, 0xb8433a][(j as usize + i as usize) % 4],
                    );
                }
                gente(t, px + 8, base - 1, k(i64::from(i) + 10));
                gente(t, px + 22, base + 2, k(i64::from(i) + 20));
            }
            varal(t, x + 20, base - 14, 74);
            varal(t, x + 96, base - 14, 74);
            varal(t, x + 172, base - 14, 74);
            t.arvore(x + 262, base, h, folha, s);
        }
        Q::Estufas => {
            for i in 0..6 {
                let px = x + 16 + i * 32;
                for j in 0..27i32 {
                    let a = (((169 - (j - 13) * (j - 13)) as f32).sqrt() * 0.7) as i32;
                    t.r(
                        px + j,
                        base - a,
                        1,
                        a,
                        if j % 5 == 0 {
                            0x9ab0b0
                        } else if j < 13 {
                            0xe6f0e8
                        } else {
                            0xc4d6d2
                        },
                    );
                    if j % 3 == 1 && a > 3 {
                        t.r(px + j, base - 2, 1, 2, 0x7fb45c);
                    }
                }
            }
            item(t, Item::Horta, x + 214, base, h, s, q);
            item(t, Item::CaixaDagua, x + 262, base, h, s, q);
        }
        Q::Haras => {
            for i in 0..34 {
                t.r(x + i * 8, base - 5, 1, 6, 0xf4f0e4);
            }
            t.r(x, base - 4, 270, 1, 0xf4f0e4);
            t.r(x, base - 2, 270, 1, 0xf4f0e4);
            for i in 0..5 {
                t.cavalo(x + 14 + i * 34 + resto(k(i64::from(i)), 14), base + 2, k(i64::from(i)) >> 5);
            }
            item(t, Item::Galpao, x + 196, base - 1, h, s, q);
            t.araucaria(x + 236, base, h * 11 / 10, s);
            item(t, Item::Ipe, x + 258, base, h, s, q);
        }
        Q::Lagoa => {
            t.arvore(x + 24, base, h * 11 / 10, folha, s);
            agua(t, x + 44, base - 1, 170, 5);
            for i in 0..4 {
                let px = x + 74 + i * 26 + ((t.t * 0.3 + i as f32).sin() * 8.0) as i32;
                t.r(px, base - 1, 3, 1, 0xfaf8ee);
                t.r(px + 2, base - 3, 1, 2, 0xfaf8ee);
                t.p(px + 3, base - 2, 0xe0902f);
            }
            for i in 0..9 {
                t.r(x + 48 + i * 2, base - 5 - (i * 7 % 4), 1, 6, 0x7a9a50);
                t.p(x + 48 + i * 2, base - 6 - (i * 7 % 4), 0x7a5a44);
            }
            // Trapiche e quem pesca
            t.r(x + 182, base - 2, 34, 1, 0x9a6a48);
            for i in 0..4 {
                t.r(x + 184 + i * 9, base - 1, 1, 3, 0x6a5044);
            }
            gente(t, x + 184, base - 2, s & !1);
            t.r(x + 178, base - 7, 6, 1, 0x5a5048);
            for i in 0..4 {
                t.arvore(x + 218 + i * 18, base, vario(h, k(i64::from(i))), folha, s >> i);
            }
        }
        Q::Paredao | Q::Cascata => {
            rocha(t, x + 20, base, 190, h * 13 / 10, s as i64 & 255);
            rocha(t, x + 150, base, 110, h * 4 / 5, s as i64 >> 8 & 255);
            if qual == Q::Cascata {
                let alto = h;
                for i in 0..9 {
                    let f = hash(i, 741);
                    for y in 0..alto {
                        let cai = (y - (t.t * (18.0 + (f % 9) as f32)) as i32 + resto(f, 17)).rem_euclid(17);
                        t.p(x + 104 + i as i32, base - alto + y, if cai < 11 { 0xf4fbf8 } else { 0xb9dadc });
                    }
                }
                agua(t, x + 84, base - 1, 50, 4);
                for i in 0..22 {
                    let v = (t.t * 1.4 + i as f32 * 1.9).sin();
                    t.mistura(x + 92 + i * 3 / 2 + (v * 3.0) as i32, base - 2 - i * 5 % 7, 0xffffff, 0.45);
                }
            } else if t.epoca >= Epoca::Sessenta {
                // Alpinistas na corda
                for i in 0..2 {
                    let y = h / 4 + ((t.t * 0.06 + i as f32 * 1.6).sin().abs() * h as f32 * 0.6) as i32;
                    t.r(x + 88 + i * 30, base - h, 1, h - y, 0xe0a94c);
                    gente(t, x + 88 + i * 30, base - y + 3, k(i64::from(i)));
                }
            }
            for i in 0..5 {
                let dx = [6, 40, 214, 240, 268][i as usize];
                t.arvore(x + dx, base, vario(h, k(i)) * 3 / 4, folha, s >> i);
            }
        }
        Q::Pensil => {
            for dx in [50, 210] {
                t.r(x + dx, base - h, 2, h, 0x7a5644);
                t.r(x + dx + 5, base - h, 2, h, 0x5f4538);
                t.r(x + dx - 1, base - h, 9, 1, 0x9a6a48);
            }
            for i in 0..160 {
                let m = i as f32 / 160.0;
                let cabo = base - h + (4.0 * m * (1.0 - m) * h as f32 * 0.55) as i32;
                let piso = base - h / 3 + (4.0 * m * (1.0 - m) * 3.0) as i32;
                t.p(x + 54 + i, cabo, 0x46525a);
                t.p(x + 54 + i, piso, if i % 3 == 0 { 0x6a5044 } else { 0xb58258 });
                if i % 8 == 0 {
                    t.r(x + 54 + i, cabo, 1, piso - cabo, 0x7a868a);
                }
            }
            for i in 0..3 {
                let px = (t.t * 3.0) as i32 + i * 53;
                gente(t, x + 54 + px % 160, base - h / 3 + 2, k(i64::from(i)) & !1);
            }
            agua(t, x + 70, base, 130, 4);
            for i in 0..4 {
                t.arvore(x + [8, 30, 232, 262][i as usize], base, vario(h, k(i)), folha, s >> i);
            }
        }
        Q::Camping => {
            for i in 0..6 {
                item(
                    t,
                    Item::Barraca,
                    x + 30 + i * 36 + resto(k(i64::from(i)), 12),
                    base - i % 2,
                    h,
                    k(i64::from(i)) >> 8,
                    q,
                );
                gente(t, x + 52 + i * 34, base + 1, k(i64::from(i) + 9));
            }
            fumaca(t, x + 116, base - 3, 16);
            t.r(x + 252, base - h, 1, h, 0x5a5048);
            t.r(x + 253, base - h, 8, 4, 0xe0a94c);
            for i in 0..3 {
                t.arvore(x + [4, 238, 270][i as usize], base, vario(h, k(i)), folha, s >> i);
            }
        }
        Q::Ruina => {
            // Arcos de pedra de uma ponte que não existe mais
            for i in 0..5 {
                let a = h * [10, 9, 6, 8, 4][i as usize] / 10;
                let px = x + 44 + i * 36;
                t.r(px, base - a, 9, a, 0xa9a596);
                t.r(px + 6, base - a, 3, a, 0x7f8078);
                for y in (0..a).step_by(4) {
                    t.r(px, base - y, 9, 1, 0x8c8a7e);
                }
                if a * 10 >= h * 8 {
                    for j in 0..27i32 {
                        let sobe = ((j as f32 / 27.0 * std::f32::consts::PI).sin() * 5.0) as i32;
                        t.r(px + 9 + j, base - a, 1, 6 - sobe, 0x9a978a);
                    }
                }
                for j in 0..9 {
                    t.r(px + j, base - a, 1, 1 + resto(k(i64::from(i * 9 + j)), 7), 0x5a8a54);
                }
            }
            for i in 0..6 {
                t.arvore(x + 8 + i * 48, base, vario(h, k(i64::from(i))) * 3 / 4, folha, s >> i);
            }
        }
        Q::Flores => {
            for i in 0..40 {
                let r = k(i);
                let c = [0x6f8fd0, 0x9a7fd0, 0xd98fc0, 0x8fb0e6, 0xf4ecf4][(r % 5) as usize];
                let (px, r2) = (x + 12 + i as i32 * 6, 1 + (r >> 4 & 1) as i32);
                t.copa(px, base - r2, r2 + 1, folha);
                t.copa(px, base - r2 - 1, r2, c);
            }
            for i in 0..3 {
                t.arvore(x + 40 + i * 92, base - 1, vario(h, k(i64::from(i) + 50)), 0xa877b4, s >> i);
                let (a, b) = ((t.t * 1.1 + i as f32 * 2.0).sin(), (t.t * 2.3 + i as f32).cos());
                t.r(x + 80 + i * 70 + (a * 14.0) as i32, base - 9 + (b * 3.0) as i32, 2, 1, 0xf2d05c);
            }
        }
        Q::Pesca => {
            for i in 0..3 {
                t.r(x + 24 + i * 26, base - 5, 18, 2, [0x3f7f8c, 0xc4573f, 0xe0a94c][i as usize]);
                t.r(x + 26 + i * 26, base - 3, 14, 1, 0x4a3c38);
                t.r(x + 28 + i * 26, base - 2, 1, 2, 0x6a5044);
                t.r(x + 37 + i * 26, base - 2, 1, 2, 0x6a5044);
            }
            // Rancho de sapê e redes
            t.r(x + 112, base - 8, 30, 8, 0xb58258);
            for i in 0..7 {
                t.r(x + 108 + i * 2, base - 9 - i, 38 - i * 4, 1, if i % 2 == 0 { 0xc9ab70 } else { 0xb0925c });
            }
            t.r(x + 122, base - 6, 5, 6, 0x5f4538);
            for i in 0..4 {
                t.r(x + 156 + i * 16, base - 9, 1, 9, 0x5f4538);
                for j in 0..16 {
                    let cai = j * (16 - j) / 16;
                    t.p(x + 156 + i * 16 + j, base - 8 + cai, 0xe6dcc4);
                    if j % 2 == 0 {
                        t.r(x + 156 + i * 16 + j, base - 7 + cai / 2, 1, 1, 0xc4b99c);
                    }
                }
                gente(t, x + 90 + i * 42, base + 1, k(i64::from(i)));
            }
            t.palmeira(x + 238, base, h, s);
            t.palmeira(x + 252, base, h * 3 / 4, s >> 1);
            mato(t, x + 6, 3);
        }
        Q::Bananal => {
            for i in 0..34 {
                let r = k(i64::from(i));
                t.bananeira(x + 6 + i * 8, base - i % 3, 8 + resto(r, 7));
            }
            gente(t, x + 120, base + 2, s);
            t.r(x + 126, base, 8, 2, 0x9a6a48);
            t.r(x + 127, base - 1, 6, 1, 0xe5c84e);
        }
        Q::Engenho => {
            let r = (h * 2 / 5).clamp(6, 13);
            t.r(x + 90, base - 11, 46, 11, 0xc6b79a);
            for i in 0..6 {
                t.r(x + 88 + i * 2, base - 12 - i, 50 - i * 4, 1, if i == 0 { 0x7a3c30 } else { 0xb0553f });
                t.r(x + 92 + i * 7, base - 3 - i % 3 * 3, 4, 1, 0x9a8a70);
            }
            t.janela(x + 100, base - 8, 4, 4, 1);
            t.janela(x + 124, base - 8, 4, 4, 2);
            t.r(x + 112, base - 7, 5, 7, 0x5f4538);
            t.r(x + 142, base - h, 5, h, 0xa85c48);
            fumaca(t, x + 144, base - h - 1, 16);
            // Roda-d'água
            let (cx0, cy) = (x + 78, base - r);
            for n in 0..48 {
                let a = n as f32 * std::f32::consts::TAU / 48.0;
                t.p(cx0 + (a.cos() * r as f32) as i32, cy + (a.sin() * r as f32) as i32, 0x7a5644);
            }
            for n in 0..8 {
                let a = t.t * 0.7 + n as f32 * std::f32::consts::FRAC_PI_4;
                for j in 0..r {
                    t.p(cx0 + (a.cos() * j as f32) as i32, cy + (a.sin() * j as f32) as i32, 0x9a6a48);
                }
            }
            agua(t, x + 40, base - 1, 52, 4);
            item(t, Item::Bananeira, x + 160, base, h, s, q);
            item(t, Item::Bananeira, x + 200, base, h, s >> 3, q);
            t.arvore(x + 18, base, h, folha, s);
            t.palmeira(x + 256, base, h, s);
        }
        Q::Palafitas => {
            agua(t, x + 4, base - 1, 260, 5);
            for i in 0..5 {
                let px = x + 14 + i * 50;
                let c = [0x8fb8b0, 0xe0a98c, 0xe9cf7c, 0xa9bcd6][(k(i64::from(i)) % 4) as usize];
                let a = 4 + i % 2 * 2;
                for j in 0..4 {
                    t.r(px + 1 + j * 7, base - a, 1, a + 2, 0x5f4538);
                }
                t.r(px, base - a - 8, 24, 8, c);
                t.r(px + 20, base - a - 8, 4, 8, mix(c, 0x40586c, 0.3));
                for j in 0..4 {
                    t.r(px - 2 + j * 2, base - a - 9 - j, 28 - j * 4, 1, 0xa86a4c);
                }
                t.janela(px + 4, base - a - 6, 3, 3, i as u64 + 1);
                t.r(px + 12, base - a - 6, 4, 6, 0x5f4538);
                t.r(px + 24, base - 4, 26, 1, 0x9a6a48);
            }
            t.barco(x + 116 + ((t.t * 0.15).sin() * 30.0) as i32, base + 2, s);
        }
        Q::Manguezal => {
            for i in 0..17 {
                let r = k(i);
                t.mangue(x + 8 + i as i32 * 16 + resto(r, 9), base + 2, vario(h, r >> 6).max(9), r >> 12);
            }
            item(t, Item::Guaras, x + 60 + resto(s, 60), base + 2, h, s, q);
            item(t, Item::Guaras, x + 200, base + 2, h, s, q);
        }
        Q::Restinga => {
            for i in 0..280i32 {
                let a = (onda(i64::from(i), 41, s as i64 & 255)
                    * h as f32
                    * 0.45
                    * (i as f32 / 280.0 * std::f32::consts::PI).sin()) as i32;
                t.r(x + i, base - a, 1, a + 2, if i % 41 < 20 { 0xf0dfb0 } else { 0xdcc794 });
                if i % 6 == 0 {
                    t.r(x + i, base - a - 2, 1, 3, 0x8fa860);
                }
            }
            for i in 0..4 {
                t.palmeira(x + 40 + i * 62, base - 1, vario(h, k(i64::from(i))).max(9), k(i64::from(i)) >> 9);
            }
            t.r(x + 150, base - 7, 1, 7, 0xf4ecd6);
            for i in 0..4 {
                t.r(x + 150 - i * 2, base - 9 + i, 1 + i * 4, 1, if i % 2 == 0 { 0xc4573f } else { 0xf4ecd6 });
            }
            gente(t, x + 156, base + 1, s);
        }
        Q::Silos => {
            for i in 0..7 {
                silo(t, x + 40 + i * 21, base, 19, h * 11 / 10);
            }
            t.r(x + 36, base - h * 13 / 10, 160, 2, 0x7a868a);
            t.r(x + 190, base - h * 13 / 10, 10, h * 13 / 10, 0xb9b4a2);
            t.r(x + 197, base - h * 13 / 10, 3, h * 13 / 10, 0x8c8a7e);
            for i in 0..50 {
                t.r(x + 200 + i, base - h + i * h / 60, 1, 2, 0x5a666a);
            }
            for i in 0..5 {
                t.janela(x + 192, base - h + i * 5, 3, 2, i as u64 + 1);
            }
            t.palmeira(x + 16, base, h * 3 / 4, s);
        }
        Q::Patio => {
            for i in 0..16 {
                let r = k(i64::from(i));
                for j in 0..1 + resto(r, (h / 6).clamp(2, 5)) {
                    let c = [0xc4573f, 0x3f7f8c, 0xe0a94c, 0x6d9459, 0x8a5f94, 0xd9d4c4]
                        [((r >> 8) as usize + j as usize * 5) % 6];
                    let (px, py) = (x + 8 + i * 15, base - 5 - j * 5);
                    t.r(px, py, 14, 5, c);
                    t.r(px, py + 4, 14, 1, mix(c, 0x20303c, 0.4));
                    for m in (2..13).step_by(3) {
                        t.r(px + m, py + 1, 1, 3, mix(c, 0x20303c, 0.18));
                    }
                }
            }
            t.guindaste(x + 90, base, h * 13 / 10);
            t.guindaste(x + 210, base, h * 12 / 10);
        }
        Q::Estaleiro => {
            t.r(x + 60, base - 9, 60, 5, 0x3f7f8c);
            t.r(x + 63, base - 4, 54, 2, 0xb8433a);
            t.r(x + 58, base - 10, 64, 1, 0xf4ecd6);
            t.r(x + 96, base - 16, 14, 6, 0xf4ecd6);
            t.janela(x + 98, base - 14, 3, 2, 1);
            t.janela(x + 104, base - 14, 3, 2, 2);
            t.r(x + 76, base - h, 1, h - 10, 0x7a5644);
            for i in 0..7 {
                t.r(x + 64 + i * 8, base - 2, 1, 2, 0x5f4538);
            }
            // Solda
            if hash((t.t * 9.0) as i64, 751).is_multiple_of(3) {
                t.cru(x + 70, base - 6, 0xffffff);
                t.cru(x + 71, base - 5, 0xffd070);
                t.brilho(x + 70, base - 6, 8, 0.7);
            }
            gente(t, x + 68, base + 1, s);
            item(t, Item::Galpao, x + 140, base, h, s, q);
            item(t, Item::Canoa, x + 180, base, h, s, q);
            t.palmeira(x + 214, base, h, s);
            t.palmeira(x + 250, base, h * 4 / 5, s >> 2);
            mato(t, x + 14, 3);
        }
        Q::Farol => {
            rocha(t, x + 90, base, 90, h / 3, 9);
            let (fx, a) = (x + 130, h * 12 / 10);
            for y in 0..a {
                let w = 5 + (a - y) * 3 / a;
                t.r(fx - w / 2, base - 2 - (a - y), w, 1, if y / 5 % 2 == 0 { 0xf6f2e6 } else { 0xc4483a });
                t.p(fx + w / 2, base - 2 - (a - y), 0x9a8a88);
            }
            t.r(fx - 3, base - a - 6, 6, 4, 0xffe9a0);
            t.r(fx - 4, base - a - 7, 8, 1, 0x3c4650);
            if t.escuro() {
                let gira = (t.t * 0.8).cos();
                for i in 0..90 {
                    let abre = i / 9;
                    for dy in -abre..=abre {
                        let px = fx + if gira > 0.0 { i } else { -i };
                        t.mistura(px, base - a - 4 + dy, 0xfff0b8, gira.abs() * 0.35 * (1.0 - i as f32 / 90.0));
                    }
                }
            }
            t.casa(x + 186, base, s, true);
            t.palmeira(x + 40, base, h, s);
            t.palmeira(x + 60, base, h * 3 / 4, s >> 1);
            t.palmeira(x + 240, base, h, s >> 2);
        }
        Q::Jardim => {
            // Estufa do Jardim Botânico, com três cúpulas e canteiros franceses
            let a = h * 9 / 10;
            for (dx, w, alto) in [(96, 34, a * 6 / 10), (160, 34, a * 6 / 10), (124, 44, a)] {
                for i in 0..w {
                    let m = ((i as f32 + 0.5) / w as f32 * std::f32::consts::PI).sin().powf(0.6);
                    let y = (m * alto as f32) as i32;
                    let c = if i % 5 == 0 {
                        0xf6fbf6
                    } else if i * 2 < w {
                        0xc4e2dc
                    } else {
                        0x93bfc0
                    };
                    t.r(x + dx + i, base - y, 1, y, c);
                    for v in (0..y).step_by(4) {
                        t.p(x + dx + i, base - v, 0xf6fbf6);
                    }
                    if (i * 7) % 4 == 0 && y > 4 {
                        t.r(x + dx + i, base - 3, 1, 3, 0x6fae78);
                    }
                }
            }
            t.brilho(x + 146, base - a / 2, a, 0.4);
            for i in 0..46 {
                let c = [0x4c8a4c, 0xc4573f, 0x4c8a4c, 0xe5c84e][(i / 2 % 4) as usize];
                t.r(x + 6 + i * 2, base + i % 2, 2, 1, c);
                t.r(x + 196 + i * 2, base + i % 2, 2, 1, c);
            }
            for i in 0..5 {
                gente(t, x + 20 + i * 54, base + 2, k(i64::from(i)));
            }
            t.arvore(x + 14, base, h, 0xe5bd4e, s);
            t.arvore(x + 262, base, h * 4 / 5, folha, s);
            t.araucaria(x + 44, base, h, s);
        }
        Q::Olho => {
            // Museu do Olho sobre o seu pedestal amarelo
            let a = h * 8 / 10;
            t.r(x + 134, base - a / 2, 12, a / 2, 0xe9c23c);
            for i in 0..80i32 {
                let m = (i as f32 / 80.0 * std::f32::consts::PI).sin();
                let (sobe, desce) = ((m * a as f32 * 0.42) as i32, (m * a as f32 * 0.24) as i32);
                let y = base - a * 2 / 3;
                t.r(x + 100 + i, y - sobe, 1, sobe + desce, 0x34444e);
                t.p(x + 100 + i, y - sobe, 0xf6f4ea);
                t.p(x + 100 + i, y + desce, 0xf6f4ea);
                if i % 6 == 3 {
                    t.r(x + 100 + i, y - sobe + 1, 1, sobe + desce - 1, 0x5a6e78);
                }
            }
            t.brilho(x + 140, base - a * 2 / 3, 18, 0.45);
            t.r(x + 30, base - 6, 62, 6, 0xf0ece0);
            for i in 0..9 {
                t.janela(x + 33 + i * 6, base - 4, 4, 3, i as u64);
            }
            agua(t, x + 100, base, 82, 3);
            for i in 0..4 {
                gente(t, x + 40 + i * 50, base + 2, k(i64::from(i)));
                t.araucaria(x + 196 + i * 23, base, vario(h, k(i64::from(i) + 9)).max(10), s >> i);
            }
        }
        Q::Torre => {
            let a = h * 3 / 2;
            t.r(x + 140, base - a, 4, a, 0xc9c6bc);
            t.r(x + 143, base - a, 2, a, 0x8f9896);
            t.r(x + 134, base - a, 16, 3, 0xdad8ce);
            t.r(x + 132, base - a - 3, 20, 3, 0x5f8a9a);
            t.r(x + 135, base - a - 5, 14, 2, 0xdad8ce);
            t.r(x + 141, base - a - 12, 1, 7, 0xc4573f);
            for i in 0..7 {
                t.janela(x + 133 + i * 3, base - a - 2, 2, 1, i as u64 + 1);
            }
            let r = k(3);
            for i in 0..5 {
                predinho(t, x + 10 + i * 24, base, 18, 8 + resto(r >> (i * 5), h / 2), r >> (i * 4));
                predinho(t, x + 160 + i * 24, base, 18, 8 + resto(r >> (i * 6), h / 2), r >> (i * 7));
            }
        }
        Q::Avenida => {
            // Estação-tubo e gente esperando
            for i in 0..2 {
                let px = x + 50 + i * 120;
                t.r(px, base - 9, 40, 8, 0xb9dcd8);
                t.r(px, base - 10, 40, 1, 0x5f7a80);
                t.r(px, base - 9, 40, 1, 0xe9f6f0);
                for j in 0..8 {
                    t.r(px + j * 6, base - 9, 1, 8, 0x7d9a9c);
                }
                t.r(px - 1, base - 1, 42, 1, 0x5f6a70);
                for j in 0..4 {
                    gente(t, px + 6 + j * 9, base - 1, k(i64::from(i * 5 + j)) & !1);
                }
                t.r(px + 44, base - 13, 1, 13, 0x46525a);
                t.r(px + 42, base - 15, 6, 4, 0xc4573f);
                t.arvore(px - 14, base, h, 0xe5bd4e, s >> i);
            }
            for i in 0..5 {
                poste(t, x + 20 + i * 58, base + 1);
            }
            predinho(t, x + 244, base, 22, h * 4 / 5, s);
            predinho(t, x + 112, base, 24, h * 9 / 10, s >> 4);
        }
        Q::Aldeia => {
            // Casas de empena alta, coladas, em volta da igreja de flecha
            let mut px = x + 10;
            for i in 0..10 {
                let r = k(i);
                if i == 4 {
                    t.igreja(px + 2, base, (h * 9 / 10).clamp(14, 26));
                    px += 27;
                    continue;
                }
                let (w, a) = (12 + resto(r, 6), 8 + resto(r >> 8, 5));
                let frio = cx.l.vista.zona() == Zona::Litoral || cx.l.vista == Vista::Vinhedo;
                let parede = if frio {
                    [0xf0d8a8, 0xe8b890, 0xf4ecd6, 0xe0a07c]
                } else {
                    [0xf4ecd6, 0xe6d3a6, 0xd9c0a0, 0xc9d2cc]
                }[(r >> 12) as usize % 4];
                let telha = if t.neva() { 0xeef4f8 } else { [0xa8503c, 0x8c4a3c, 0x5c6470][(r >> 15) as usize % 3] };
                t.r(px, base - a, w, a, parede);
                t.r(px + w - 3, base - a, 3, a, mix(parede, 0x54606c, 0.28));
                if !frio && r >> 18 & 1 == 0 {
                    for q in [0, w / 2, w - 1] {
                        t.r(px + q, base - a, 1, a, 0x6e4c3c);
                    }
                    t.r(px, base - a / 2, w, 1, 0x6e4c3c);
                }
                let alto = if frio { 3 } else { w / 2 };
                for z in 0..alto {
                    let rec = if frio { z * 2 } else { z };
                    t.r(px - 1 + rec, base - a - 1 - z, (w + 2 - rec * 2).max(1), 1, telha);
                }
                t.janela(px + 2, base - a + 2, 2, 3, r >> 20);
                t.janela(px + w - 6, base - a + 2, 2, 3, r >> 23);
                t.r(px + w / 2 - 1, base - 4, 3, 4, 0x4c6a64);
                px += w + 1 + resto(r >> 30, 5);
                if r >> 34 & 3 == 0 {
                    mato(t, px + 4, i);
                    px += 22;
                }
            }
            for i in 0..4 {
                gente(t, x + 40 + i * 58, base + 2, k(i64::from(i) + 20));
            }
        }
        Q::Castelo => {
            // Um outeiro com muralha e torres
            for i in 0..170 {
                let m = (i as f32 / 170.0 * std::f32::consts::PI).sin();
                let alto = (m * h as f32 * 0.55) as i32;
                t.r(x + 50 + i, base - alto, 1, alto, if i < 80 { mix(q.campo.0, 0xf0e8a0, 0.15) } else { q.campo.1 });
            }
            let topo = base - h * 11 / 20 + 1;
            let (p, s2) = (0xc9c0ac, 0x9a9488);
            t.r(x + 104, topo - 8, 62, 10, p);
            for i in 0..16 {
                t.r(x + 104 + i * 4, topo - 10, 2, 2, p);
            }
            for (dx, a, w) in [(98, 17, 9), (128, 24, 11), (160, 15, 9)] {
                t.r(x + dx, topo - a, w, a + 3, p);
                t.r(x + dx + w - 3, topo - a, 3, a + 3, s2);
                for z in 0..w / 2 + 2 {
                    let telha = if t.neva() { 0xeef4f8 } else { 0x5c6880 };
                    t.r(x + dx - 1 + z * 4 / 5, topo - a - 1 - z, (w + 2 - z * 8 / 5).max(1), 1, telha);
                }
                t.janela(x + dx + w / 2 - 1, topo - a + 4, 2, 4, dx as u64);
            }
            t.r(x + 146, topo - 4, 6, 6, 0x5a4a40);
            for i in 0..6 {
                mato(t, x + 8 + i * 8 + if i > 2 { 200 } else { 0 }, i64::from(i));
            }
        }
        Q::Moinhos => {
            agua(t, x + 10, base - 1, 250, 4);
            for i in 0..3 {
                t.moinho_de_vento(x + 48 + i * 78, base - 1, (h * 5 / 4 - i % 2 * 4).min(30), k(i64::from(i)));
            }
            for i in 0..5 {
                t.r(x + 80 + i * 41 % 200, base - 3, 1, 3, 0x6a8a4c);
            }
            item(t, Item::Vacas, x + 86, base - 2, h, s, q);
            item(t, Item::Ovelhas, x + 170, base - 2, h, s >> 4, q);
        }
        Q::Cactos => {
            for i in 0..9 {
                let r = k(i);
                let (tx, ty) = (x + 8 + i as i32 * 31 + resto(r, 14), base - (i & 1) as i32);
                match (r >> 12) % 4 {
                    0 => item(t, Item::Pedra, tx, ty, h, r, q),
                    1 => item(t, Item::Moita, tx, ty, h, r, q),
                    _ => t.cacto(
                        tx,
                        ty,
                        vario(h, r >> 8).clamp(8, 26),
                        r >> 20,
                        if cx.l.vista == Vista::Deserto { 2 } else { 4 },
                    ),
                }
            }
        }
        Q::Veredas => {
            agua(t, x + 70, base, 130, 3);
            for i in 0..12 {
                let r = k(i);
                t.buriti(x + 40 + i as i32 * 17 + resto(r, 9), base - (i & 1) as i32, vario(h, r >> 8).max(12));
            }
            for i in 0..14 {
                let r = k(i + 20);
                t.r(x + 60 + resto(r, 150), base - 3 - resto(r >> 8, 3), 1, 5, 0x9ab85c);
            }
            mato(t, x + 10, 1);
            mato(t, x + 262, 2);
        }
        Q::MataAlta => {
            for i in 0..22 {
                let r = k(i);
                let (tx, ty) = (x + i as i32 * 13 + resto(r, 9), base - i32::from(i % 3 == 0));
                match (r >> 16) % 6 {
                    0 => t.castanheira(tx, ty, h, r >> 20),
                    1 | 2 => t.palmeira(tx, ty, vario(h, r >> 8).max(10), r >> 20),
                    v => t.arvore(
                        tx,
                        ty,
                        vario(h, r >> 8),
                        mix(folha, [0x2f6a48, 0x4c8c50, 0x6a9c4c][v as usize % 3], 0.5),
                        r >> 20,
                    ),
                }
            }
        }
        Q::Barroco => {
            // Igreja de duas torres no alto da ladeira e o casario em volta
            for i in 0..190 {
                let m = (i as f32 / 190.0 * std::f32::consts::PI).sin();
                let alto = (m * h as f32 * 0.36) as i32;
                t.r(x + 45 + i, base - alto, 1, alto, mix(q.campo.0, 0xb0a08c, 0.35));
            }
            let b = base - h * 9 / 25 + 1;
            let a = (h * 3 / 5).clamp(10, 18);
            t.r(x + 130, b - a, 24, a, 0xfaf4e2);
            t.r(x + 139, b - a - 3, 6, 3, 0xfaf4e2);
            t.r(x + 141, b - a - 6, 1, 3, 0x5a5048);
            for dx in [126, 151] {
                t.r(x + dx, b - a - 4, 7, a + 4, 0xf4ecd6);
                t.r(x + dx, b - a - 4, 1, a + 4, 0xb08a5c);
                t.r(x + dx + 6, b - a - 4, 1, a + 4, 0xb08a5c);
                for z in 0..4 {
                    t.r(x + dx + z, b - a - 5 - z, 7 - z * 2, 1, 0x8c6a50);
                }
                t.janela(x + dx + 2, b - a - 1, 3, 3, 1);
            }
            t.r(x + 139, b - 6, 6, 6, 0x47706c);
            t.copa(x + 142, b - a + 4, 2, 0x8fb4c4);
            for (i, dx) in [52, 76, 100, 164, 188, 212].into_iter().enumerate() {
                let sobe = (((dx - 45) as f32 / 190.0 * std::f32::consts::PI).sin() * h as f32 * 0.30) as i32;
                t.casa(x + dx, base - sobe, k(i as i64), true);
            }
            mato(t, x + 14, 1);
            mato(t, x + 252, 2);
        }
        Q::Rancho => {
            // Celeiro vermelho, silo e cata-vento
            let (c, e) = (0xb0463a, 0x8a3830);
            t.r(x + 90, base - 14, 34, 14, c);
            t.r(x + 118, base - 14, 6, 14, e);
            for z in 0..9 {
                let rec = if z < 5 { z } else { 5 + (z - 5) * 4 };
                t.r(x + 88 + rec, base - 15 - z, 38 - rec * 2, 1, if t.neva() { 0xf0f5f8 } else { 0x5c5a60 });
            }
            t.r(x + 101, base - 9, 11, 9, 0xf4ecd6);
            t.r(x + 102, base - 8, 9, 8, e);
            for z in 0..8 {
                t.p(x + 102 + z, base - 8 + z, 0xf4ecd6);
                t.p(x + 110 - z, base - 8 + z, 0xf4ecd6);
            }
            t.janela(x + 104, base - 18, 4, 3, 1);
            silo(t, x + 130, base, 10, 24.min(h + 6));
            t.moinho(x + 62, base, h.max(16));
            t.casa(x + 168, base, k(3), false);
            for i in 0..14 {
                t.r(x + 196 + i * 6, base - 4, 1, 5, 0xf0ece0);
            }
            t.r(x + 196, base - 3, 79, 1, 0xf0ece0);
            t.cavalo(x + 210, base, k(4));
            t.cavalo(x + 236, base + 1, k(5));
            mato(t, x + 22, 1);
        }
        Q::Bombas => {
            // Cavalos de pau tirando petróleo, cada um no seu tempo
            for i in 0..3 {
                let bx = x + 50 + i * 80;
                let v = ((t.t * 1.3 + i as f32 * 1.9).sin() * 4.0).round() as i32;
                t.r(bx, base - 12, 2, 12, 0x5a5a60);
                for z in 0..6 {
                    t.p(bx - z, base - 12 + z * 2, 0x5a5a60);
                    t.p(bx + 1 + z, base - 12 + z * 2, 0x5a5a60);
                }
                for z in -10i32..=10 {
                    t.r(bx + z, base - 13 + z * v / 10, 1, 2, 0xc4573f);
                }
                t.r(bx + 10, base - 16 + v, 3, 7, 0xa84434);
                t.r(bx + 11, base - 10 + v, 1, (10 - v).max(1), 0x3c3c40);
                t.r(bx - 13, base - 14 - v, 4, 5, 0x4c4c54);
                t.r(bx - 16, base - 3, 9, 3, 0x8a8478);
            }
            mato(t, x + 14, 1);
            mato(t, x + 268, 2);
        }
        Q::Linhao => {
            for i in 0..3 {
                let px = x + 30 + i * 100;
                let a = h * 14 / 10;
                for y in 0..a {
                    let m = 1 + -(a - y) / 9 + a / 9;
                    let m = (m * y / a).max(0) + 1;
                    t.p(px - m, base - a + y, 0x8d9ca0);
                    t.p(px + m, base - a + y, 0x5f6e74);
                    if y % 4 == 0 {
                        t.r(px - m, base - a + y, m * 2, 1, 0x7d8c90);
                    }
                }
                for j in 0..2 {
                    t.r(px - 7, base - a + 3 + j * 5, 15, 1, 0x7d8c90);
                    for c in 0..100 {
                        let f = c as f32 / 100.0;
                        t.mistura(px + 7 + c, base - a + 4 + j * 5 + (4.0 * f * (1.0 - f) * 6.0) as i32, 0x3c4a4c, 0.4);
                    }
                }
            }
            mato(t, x + 60, 1);
            mato(t, x + 170, 2);
            item(t, Item::Vacas, x + 206, base, h, s, q);
        }
    }
}

const CREME: Rgb = 0xf5e6c0;

// ---- trânsito --------------------------------------------------------------

fn carro(t: &mut Tela, x: i32, base: i32, k: u64, dir: i32) {
    let c = [0xc4573f, 0xf0ece0, 0x3f6a8c, 0xe0a94c, 0x5f7a5c, 0x8a8f94][k as usize % 6];
    t.r(x, base - 3, 10, 2, c);
    t.r(x + 2, base - 5, 6, 2, c);
    t.r(x + 3, base - 5, 2, 2, 0xb0ccd0);
    t.r(x + 6, base - 5, 1, 2, 0xb0ccd0);
    farois(t, x, base, 10, dir);
    t.r(x + 1, base - 1, 2, 1, 0x2a2e34);
    t.r(x + 7, base - 1, 2, 1, 0x2a2e34);
}

fn farois(t: &mut Tela, x: i32, base: i32, w: i32, dir: i32) {
    if t.escuro() {
        let (f, r) = if dir > 0 { (x + w, x) } else { (x - 1, x + w - 1) };
        t.cru(r, base - 3, 0xff5040);
        for i in 0..14 {
            t.mistura(f + i * dir, base - 3, 0xfff0b8, 0.7 - i as f32 * 0.05);
            t.mistura(f + i * dir, base - 2, 0xfff0b8, 0.5 - i as f32 * 0.035);
        }
    }
}

pub fn leito(t: &mut Tela, base: i32, d: i64, l: Lugar) {
    t.r(
        0,
        base,
        t.w,
        1,
        if l.neve {
            0xd0d8de
        } else if l.epoca == Epoca::Abertura {
            0xb08a62
        } else if l.epoca == Epoca::Trinta {
            0x9a8c7c
        } else if matches!(l.vista, Vista::Metropole | Vista::Cidadela) {
            0x6a7074
        } else {
            0xb39a74
        },
    );
    if l.epoca == Epoca::Trinta && l.vista == Vista::Metropole {
        antigos::rede(t, base, d);
    }
}

/// Estrada paralela à via, com cada um no seu passo. `w` em pixels do jogo.
pub fn estrada(alvo: &mut Fino, molde: &Tela, chao: i32, off: f64, w: i32, l: Lugar) {
    let volta = f64::from(w + 260);
    for i in 0..(w / 190).max(2) as i64 {
        let r = hash(i, 761 + l.semente);
        let dir = if r & 1 == 0 { 1 } else { -1 };
        let v = 16.0 + (r >> 4 & 31) as f64;
        // Carroça não tem pressa.
        let v = if l.epoca == Epoca::Abertura { 5.0 + v * 0.2 } else { v };
        // Em relação ao chão, e não à câmera: carro e estrada não tremem um contra o outro.
        let lugar = (r >> 12) as f64 % volta + f64::from(molde.t) * v * f64::from(dir);
        let voltas = ((lugar - off) / volta).floor() * volta;
        let x = passo(lugar - voltas, alvo.esc) - passo(off, alvo.esc) - i64::from(80 * alvo.esc);
        alvo.peca(molde, x, chao - 14, 86, 16, |t| {
            if l.epoca == Epoca::Hoje {
                veiculo(t, 20, 14, r, dir, l);
            } else {
                antigos::veiculo(t, 20, 14, r, dir);
            }
        });
    }
}

fn veiculo(t: &mut Tela, px: i32, base: i32, r: u64, dir: i32, l: Lugar) {
    {
        match (r >> 40) % 7 {
            0 if matches!(l.vista, Vista::Metropole | Vista::Cidadela) => {
                // Biarticulado vermelho em Curitiba; bonde nas outras cidades
                let c = if l.semente < 100 { 0xc4382f } else { [0xe0b04c, 0x3f7a5c, 0x3f6c9c][l.semente as usize % 3] };
                t.r(px, base - 7, 46, 6, c);
                t.r(px, base - 7, 46, 1, 0xf0ece0);
                for j in 0..11 {
                    if j % 4 != 3 {
                        t.janela(px + 2 + j * 4, base - 5, 3, 2, 1);
                    }
                }
                t.r(px + 14, base - 7, 2, 6, 0x4a3c3c);
                t.r(px + 30, base - 7, 2, 6, 0x4a3c3c);
                for j in [3, 11, 19, 27, 35, 42] {
                    t.r(px + j, base - 1, 2, 1, 0x2a2e34);
                }
                farois(t, px, base, 46, dir);
            }
            0 | 1 => {
                // Caminhão
                let c = [0xe0a94c, 0x4c7a94, 0xf0ece0][(r >> 44) as usize % 3];
                let cab = if dir > 0 { 17 } else { 0 };
                t.r(px + if dir > 0 { 0 } else { 6 }, base - 8, 16, 7, c);
                t.r(px + cab, base - 6, 5, 5, 0xc4573f);
                t.r(px + cab + 1, base - 5, 3, 2, 0xb0ccd0);
                for j in [2, 5, 13, 19] {
                    t.r(px + j, base - 1, 2, 1, 0x2a2e34);
                }
                farois(t, px, base, 22, dir);
            }
            2 => {
                // Ciclista
                t.r(px, base - 2, 2, 2, 0x3a3a40);
                t.r(px + 4, base - 2, 2, 2, 0x3a3a40);
                t.r(px + 1, base - 3, 4, 1, 0xc4573f);
                t.r(px + 2, base - 6, 2, 3, 0x3f7f8c);
                t.r(px + 2, base - 7, 2, 1, 0xd79c6c);
            }
            _ => carro(t, px, base, r >> 20, dir),
        }
    }
}

/// À beira da via: semáforos, marcos, passagens de nível e crianças que acenam.
pub fn beira(t: &mut Tela, trilho: i32, d: i64, semente: i64, estrada: bool) {
    let vao = 410;
    for c in d.div_euclid(vao) - 1..(d + i64::from(t.w)).div_euclid(vao) + 1 {
        let r = hash(c, 771 + semente);
        let x = (c * vao - d) as i32 + resto(r, 200);
        let b = trilho - 1;
        match (r >> 10) % 6 {
            0 | 1 if estrada => {
                // Passagem de nível: cancela baixa e luz piscando
                for i in 0..16 {
                    t.r(x + i, b - 4, 1, 5, 0x8a8478);
                }
                let pisca = (t.t * 5.0).sin() > 0.0;
                for (dx, l) in [(-3, true), (18, false)] {
                    t.r(x + dx, b - 13, 1, 13, 0xf0ece0);
                    t.r(x + dx - 2, b - 14, 5, 1, 0xc4382f);
                    t.r(x + dx - 1, b - 15, 3, 1, 0xf0ece0);
                    if t.epoca >= Epoca::Sessenta {
                        t.cru(x + dx - 1, b - 11, if pisca == l { 0xff4030 } else { 0x5a2420 });
                        t.cru(x + dx + 1, b - 11, if pisca == l { 0x5a2420 } else { 0xff4030 });
                    }
                }
                for i in 0..20 {
                    t.p(x - 2 + i, b - 6, if i / 3 % 2 == 0 { 0xc4382f } else { 0xf6f2e6 });
                }
                if t.epoca == Epoca::Hoje {
                    carro(t, x + 24, b - 2, r >> 20, -1);
                } else {
                    antigos::espera_na_cancela(t, x + 24, b - 2, r >> 20);
                }
            }
            2 => {
                // Semáforo de braço
                t.r(x, b - 19, 1, 19, 0xd9d4c4);
                t.r(x - 7, b - 18, 7, 2, 0xc4382f);
                t.r(x - 5, b - 18, 1, 2, 0xf6f2e6);
                t.cru(x + 1, b - 17, 0x60e080);
                t.r(x - 1, b - 3, 4, 3, 0x7a868a);
            }
            3 => {
                for i in 0..4i32 {
                    let k = r >> (16 + i * 4);
                    gente(t, x + i * 5, b, k);
                    if (t.t * 6.0 + i as f32).sin() > 0.0 {
                        t.p(x + i * 5 + 1, b - 6, 0xd79c6c);
                    }
                }
            }
            4 => {
                t.r(x, b - 6, 5, 6, 0x9aa6a8);
                t.r(x, b - 7, 5, 1, 0x6d7a80);
                t.r(x + 8, b - 4, 3, 4, 0xf0ece0);
            }
            _ => {
                t.r(x, b - 5, 3, 5, 0xf0ece0);
                t.r(x, b - 4, 3, 1, 0x3c4650);
            }
        }
    }
}
