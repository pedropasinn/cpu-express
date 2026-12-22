//! Uma placa para cada cidade: forma, material, letra e emblema próprios.
use crate::linha::ESTACOES;
use crate::paisagem::Tela;
use cpu_express::art::Weather;
use cpu_express::canvas::{Canvas, width};
use cpu_express::theme::{Rgb, mix};

pub const ALTURA: i32 = 15;

struct Placa {
    fundo: Rgb,
    borda: Rgb,
    letra: Rgb,
    /// Sombra da letra, um pixel abaixo.
    sulco: Option<Rgb>,
    emblema: [&'static str; 9],
}

#[rustfmt::skip]
static PLACAS: [Placa; 14] = [
    // Curitiba: esmalte verde sobre calçada de petit-pavé, com o pinhão
    Placa { fundo: 0x1f5a48, borda: 0xf4f0e2, letra: 0xffffff, sulco: Some(0x123a2e), emblema: [
        "....W....", "...WNW...", "..WNNNW..", "..WNONW..", ".WNNONNW.", ".WNNONNW.", "..WNNNW..", "...WNW...", "....W...."] },
    // Pinhais: tijolo com chapa azul e o pinheiro
    Placa { fundo: 0x27477c, borda: 0xb8674c, letra: 0xf7e6bc, sulco: Some(0x16294a), emblema: [
        "....G....", "...GGG...", "..GGGGG..", "...GGG...", "..GGGGG..", ".GGGGGGG.", "GGGGGGGGG", "....N....", "....N...."] },
    // Piraquara: madeira amarela com lambrequim e a gota da nascente
    Placa { fundo: 0xf0c45c, borda: 0x9c6a30, letra: 0x4a3018, sulco: None, emblema: [
        "....B....", "....B....", "...BbB...", "...BbB...", "..BbbBB..", ".BbWbBBB.", ".BbWbBBB.", ".BbbBBBB.", "..BBBBB.."] },
    // Roça Nova: tora entalhada a fogo
    Placa { fundo: 0xb07a4c, borda: 0x6a4428, letra: 0x3a2010, sulco: Some(0xd8a874), emblema: [
        ".......CC", "......CCC", "..N..CCC.", "...NCCC..", "....NC...", "...N.N...", "..N......", ".N.......", "N........"] },
    // Banhado: esmalte de posto telegráfico e a garça
    Placa { fundo: 0xf6f4ea, borda: 0x2c6a78, letra: 0x1c4a58, sulco: None, emblema: [
        "..CC.....", ".OCCC....", "...CC....", "...C.....", "..CCCCC..", "...CCCCC.", "....CC...", "....O.O..", "...bObOb."] },
    // Véu de Noiva: pedra clara, com a queda-d'água escorrendo do lado
    Placa { fundo: 0x3f7f8c, borda: 0xc9d2cc, letra: 0xffffff, sulco: Some(0x265560), emblema: [
        "CC.WWW.CC", "CCCWWbCCC", ".CCWbWCC.", ".CCWWbCC.", "..CbWWC..", "..CWbWC..", "..WWWbW..", ".WbWWWbW.", "WWWbWWWWW"] },
    // Cadeado: chapa de ferro rebitada, pendurada em correntes
    Placa { fundo: 0x3a444a, borda: 0x7a868a, letra: 0xe8c878, sulco: Some(0x1c2226), emblema: [
        "...CCC...", "..C...C..", "..C...C..", ".YYYYYYY.", ".YYYKYYY.", ".YYKKKYY.", ".YYYKYYY.", ".YYYKYYY.", ".YYYYYYY."] },
    // Marumbi: o recorte do maciço no topo
    Placa { fundo: 0xe07a34, borda: 0x5a4a44, letra: 0xfff6e0, sulco: Some(0x9c4a1c), emblema: [
        "....W....", "...WWC...", "...WCC...", "..CWCCC..", ".CCCCWC..", ".CCCWWCC.", "CCCCCCCCC", "CCGCCGCCC", "GGGGGGGGG"] },
    // Engenheiro Lange: prancha azul de projeto, com o compasso
    Placa { fundo: 0x2f5a9c, borda: 0xdce8f4, letra: 0xf4f8ff, sulco: None, emblema: [
        "....Y....", "...YYY...", "....Y....", "...W.W...", "...W.W...", "..W...W..", "..W...W..", ".W.....W.", ".W.WWW.W."] },
    // Porto de Cima: madeira de canoa e o rio
    Placa { fundo: 0x2f7468, borda: 0xc89058, letra: 0xf8ecc8, sulco: Some(0x1c4a42), emblema: [
        "......N..", ".....N...", "....N....", "N..N....N", "NN.N...NN", ".NNNNNNN.", "..NNNNN..", "bb.bbb.bb", ".bbb.bbb."] },
    // Morretes: azulejo colonial, azul e branco, com a bananeira
    Placa { fundo: 0xfcfaf0, borda: 0x2c5cb0, letra: 0x244c98, sulco: Some(0xc8d4ec), emblema: [
        ".......N.", "......N..", ".Y...YN..", ".YY..YY..", ".YYY.YYY.", "..YYYYYY.", "..YYYYY..", "...YYY...", "........."] },
    // Saquarema: tábuas lavadas pela maré e o caranguejo
    Placa { fundo: 0xb8b09c, borda: 0x7c7464, letra: 0x9c3424, sulco: Some(0xdcd6c4), emblema: [
        "RR.....RR", "R.R...R.R", "RR.....RR", ".R.K.K.R.", "..RRRRR..", ".RRRRRRR.", "R.RRRRR.R", ".R.R.R.R.", "R..R.R..R"] },
    // Alexandra: a colônia italiana, com fita e cacho de uva
    Placa { fundo: 0xf8efd8, borda: 0x6a3a5c, letra: 0x5a2a4c, sulco: None, emblema: [
        "....N.G..", "....NGGG.", "..PPNGG..", ".PPpPP...", ".PpPPpP..", "..PPpPP..", "..PpPP...", "...PPP...", "....P...."] },
    // Paranaguá: costado de navio, cordame e âncora
    Placa { fundo: 0x1c3558, borda: 0xe0c898, letra: 0xffffff, sulco: Some(0xb03a30), emblema: [
        "...YYY...", "...Y.Y...", "...YYY...", ".YYYYYYY.", "....Y....", "Y...Y...Y", "YY..Y..YY", ".YYYYYYY.", "...YYY..."] },
];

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

fn nome(i: usize) -> String {
    ESTACOES[i].nome.to_uppercase()
}

pub fn largura(i: usize) -> i32 {
    // Alexandra leva a fita na ponta.
    width(&nome(i)) + if i == 12 { 31 } else { 22 }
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
pub fn chapa(t: &mut Tela, x: i32, y: i32, i: usize) {
    let p = &PLACAS[i];
    let (w, h) = (largura(i), ALTURA);
    let claro = mix(p.borda, 0xffffff, 0.35);
    let escuro = mix(p.borda, 0x10181c, 0.4);
    t.r(x, y, w, h, p.borda);
    t.r(x, y, w, 1, claro);
    t.r(x, y + h - 1, w, 1, escuro);
    t.r(x + 2, y + 2, w - 4, h - 4, p.fundo);
    match i {
        0 => {
            // Ondas de petit-pavé em cima e embaixo
            for k in 0..w {
                let onda = i32::from(k % 8 < 4);
                t.r(x + k, y + onda, 1, 1, 0x20282a);
                t.r(x + k, y + h - 1 - onda, 1, 1, 0x20282a);
            }
        }
        1 => {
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
        2 => {
            t.r(x + w / 3, y + 2, 1, h - 4, 0xd8a848);
            t.r(x + w * 2 / 3, y + 2, 1, h - 4, 0xd8a848);
            for k in 0..w {
                t.r(x + k, y + h, 1, 1 + (k % 4).min(1) + i32::from(k % 4 == 2), 0xfaf4e2);
            }
        }
        3 => {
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
        4 => {
            // Isoladores e o fio
            for k in [6, w - 9] {
                t.r(x + k, y - 3, 3, 3, 0x9cd0c8);
                t.r(x + k + 1, y - 4, 1, 1, 0xffffff);
            }
            t.r(x + 3, y + 3, w - 6, 1, 0xd8d6c8);
        }
        5 => {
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
        6 => {
            for k in [3, w / 2, w - 5] {
                for yy in [0, h - 2] {
                    t.r(x + k, y + yy, 2, 2, 0xc8d0d0);
                    t.r(x + k + 1, y + yy + 1, 1, 1, 0x2c3438);
                }
            }
        }
        7 => {
            for k in 0..w {
                let a = (k as f32 / w as f32 * 3.0 * std::f32::consts::PI).sin().abs();
                let b = (k as f32 / 7.0).sin().abs();
                let alto = (a * 4.0 + b * 2.0) as i32;
                t.r(x + k, y - alto, 1, alto, p.borda);
                t.r(x + k, y - alto, 1, 1, 0x9a8a80);
            }
        }
        8 => {
            for k in (5..w - 2).step_by(5) {
                t.r(x + k, y + 2, 1, h - 4, 0x3f6cb0);
            }
            for yy in [4, 9] {
                t.r(x + 2, y + yy, w - 4, 1, 0x3f6cb0);
            }
        }
        9 => {
            // Proa e popa
            for k in 0..5 {
                t.r(x - 1 - k, y + k, 1, h - k * 2 - 1, mix(p.borda, 0x3a2010, k as f32 * 0.08));
                t.r(x + w + k, y + k, 1, h - k * 2 - 1, mix(p.borda, 0x3a2010, 0.2 + k as f32 * 0.08));
            }
        }
        10 => {
            for k in (0..w).step_by(4) {
                for yy in [0, h - 2] {
                    t.r(x + k, y + yy, 2, 2, 0xffffff);
                    t.r(x + k + i32::from(yy > 0), y + yy, 1, 1, 0x7c9cd8);
                }
            }
        }
        11 => {
            for yy in [5, 10] {
                t.r(x, y + yy, w, 1, 0x948c78);
            }
            // Tábuas de comprimentos diferentes
            t.r(x + w, y + 1, 3, 4, p.fundo);
            t.r(x - 2, y + 6, 2, 4, p.fundo);
            t.r(x + w, y + 11, 2, 3, p.fundo);
        }
        12 => {
            for (k, c) in [0x3a8a4c, 0xffffff, 0xc83c34].into_iter().enumerate() {
                t.r(x + w - 9 + k as i32 * 2, y - 2, 2, h + 4, c);
            }
            for k in [12, 30, 48] {
                if k < w - 16 {
                    t.r(x + k, y - 1, 3, 2, 0x5a9c54);
                    t.r(x + k + 3, y - 2, 1, 1, 0x7c3a78);
                }
            }
        }
        _ => {
            // Cabo trançado e linha-d'água vermelha
            for k in 0..w {
                for yy in [0, h - 1] {
                    t.r(x + k, y + yy, 1, 1, if k % 3 == 0 { 0x9c7c4c } else { p.borda });
                }
            }
            t.r(x + 2, y + h - 4, w - 4, 1, 0xc84438);
        }
    }
    for (j, linha) in p.emblema.iter().enumerate() {
        for (k, ch) in linha.bytes().enumerate() {
            if let Some(c) = tinta(ch) {
                t.p(x + 4 + k as i32, y + 3 + j as i32, c);
            }
        }
    }
    let s = nome(i);
    if let Some(c) = p.sulco {
        letras(t, x + 17, y + 5, &s, c);
    }
    letras(t, x + 17, y + 4, &s, p.letra);
}

/// Com postes, fincada na plataforma. Em janela alta vira pórtico sobre a estação.
pub fn fincar(t: &mut Tela, x: i32, piso: i32, i: usize, alto: i32) {
    let w = largura(i);
    let topo = piso - alto;
    let ferro = if matches!(i, 2 | 3 | 9 | 11) { 0x6a4a34 } else { 0x40505a };
    for k in [x + 5, x + w - 7] {
        let de = if i == 6 { topo - 4 } else { topo };
        t.r(k, de, 2, piso - de, ferro);
        t.r(k, de, 1, piso - de, mix(ferro, 0xffffff, 0.2));
    }
    if i == 6 {
        t.r(x + 1, topo - 5, w - 2, 1, ferro);
    }
    // Tem lâmpada própria: pintada ao meio-dia, escurece só um pouco com a noite.
    let (pw, ph) = (w + 16, ALTURA + 16);
    let mut px = vec![0; (pw * ph) as usize];
    chapa(&mut Tela::nova(&mut px, pw, ph, Weather::Clear, t.t, 12.0), 6, 8, i);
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

/// A mesma placa no painel.
pub fn no_papel(c: &mut Canvas, x: i32, y: i32, i: usize) {
    let (w, h) = (largura(i) + 14, ALTURA + 12);
    let mut px = vec![0; (w * h) as usize];
    chapa(&mut Tela::nova(&mut px, w, h, Weather::Clear, 0.0, 12.0), 6, 7, i);
    for (k, p) in px.iter().enumerate() {
        if p >> 24 != 0 {
            c.set(x - 6 + k as i32 % w, y - 7 + k as i32 / w, p & 0xff_ffff);
        }
    }
}
