//! As estações da Serra do Mar antes de serem as de hoje.
//! Madeira de imbuia na abertura; quase todas refeitas em alvenaria nos anos 1940.
//! O que se sabe de cada uma está em `TERCEIROS.md`.
use super::{CAL, MADEIRA, Obra, Predio, TELHA};
use crate::epoca::Epoca;
use cpu_express::theme::{Rgb, mix};

const IMBUIA: Rgb = 0x86583c;
const SAPE: Rgb = 0xb39a62;

pub(super) fn predio(o: &mut Obra, qual: Predio) {
    let e = o.t.epoca;
    let abertura = e == Epoca::Abertura;
    let trinta = e == Epoca::Trinta;
    match qual {
        Predio::Tijolo if e == Epoca::Sessenta => {
            // Pinhais refeita nos anos 1940
            alvenaria(o, 4, 46, 0xe4d2ac, 0xa85c48, 4);
            o.banco(56);
            o.lampiao(74);
            pilha_de_tijolos(o, 64);
        }
        Predio::Tijolo => {
            // Pinhais: a primeira, com o desvio da serraria e da cerâmica ao lado
            tabuado(o, 8, 32, 10, if abertura { 0xb48a5c } else { 0xa8604a });
            o.telhado(8, 32, 10, 6, 2, TELHA);
            o.janela(13, 7, 2);
            o.janela(31, 7, 4);
            o.porta(22, 7, 0x4a5c4c);
            if abertura {
                toras(o, 48, 4);
            } else {
                pilha_de_tijolos(o, 46);
                pilha_de_tijolos(o, 57);
            }
            o.lampiao(74);
        }
        Predio::Madeira if e == Epoca::Sessenta => {
            alvenaria(o, 4, 52, 0xf0d890, 0x5c7a6c, 5);
            o.vaso(60, 0xd98fb0);
            o.banco(66);
            o.lampiao(80);
        }
        Predio::Madeira => {
            // Piraquara: pedra, tijolo e cal, e o pátio cheio de pinho
            o.corpo(6, 40, 12, if abertura { 0xf2ece0 } else { 0xe8cfa0 });
            for k in 0..9 {
                o.r(7 + (k * 11) % 36, 3 + k % 3, 3, 1, 0x9a9284);
            }
            o.r(6, 4, 40, 1, 0xa89e8c);
            o.telhado(6, 40, 12, 5, 2, 0xa8543f);
            for k in [11, 18, 32, 39] {
                o.arco(k - 1, 5, 8);
            }
            o.porta(24, 8, 0x5a4438);
            toras(o, 50, if abertura { 3 } else { 5 });
            o.lampiao(80);
        }
        Predio::Toras => {
            // Roça Nova: parada de serviço no ponto mais alto
            if abertura {
                tabuado(o, 12, 22, 9, IMBUIA);
                o.telhado(12, 22, 9, 6, 2, 0x8a6a4a);
                o.porta(20, 7, 0x4a3428);
                lenha(o, 42);
                caixa_dagua(o, 62);
            } else if trinta {
                tabuado(o, 8, 32, 10, 0xc8a060);
                o.telhado(8, 32, 10, 6, 2, TELHA);
                o.lambrequim(8, 32, 10);
                o.janela(13, 7, 1);
                o.janela(32, 7, 3);
                o.porta(22, 7, 0x4a5c4c);
                lenha(o, 48);
                caixa_dagua(o, 66);
            } else {
                alvenaria(o, 6, 38, 0xd0d4c0, 0x6a7a6c, 5);
                o.banco(52);
                lenha(o, 64);
            }
        }
        Predio::Posto if e == Epoca::Sessenta => {
            // Banhado: fim do fio elétrico, casas da vila ferroviária
            alvenaria(o, 2, 40, 0xd8d8cc, 0x5a7a84, 4);
            for k in [50, 68] {
                o.corpo(k, 13, 8, 0xe0c890);
                o.telhado(k, 13, 8, 4, 2, TELHA);
                o.janela(k + 2, 6, k as u64);
                o.r(k + 8, 5, 3, 5, MADEIRA);
            }
        }
        Predio::Posto => {
            tabuado(o, 6, 28, 10, if abertura { IMBUIA } else { 0x9a7450 });
            o.telhado(6, 28, 10, 5, 2, if abertura { 0x8a6a4a } else { TELHA });
            o.janela(10, 7, 1);
            o.janela(26, 7, 2);
            o.porta(17, 7, 0x4a3428);
            caixa_dagua(o, 44);
            if abertura {
                lenha(o, 64);
            } else {
                o.banco(66);
            }
        }
        Predio::Mirante if e == Epoca::Sessenta => {
            alvenaria(o, 4, 40, 0xe8e4d8, 0x4c7a84, 5);
            // O parapeito de onde se vê a queda
            o.r(50, 7, 32, 1, 0xe8e4d8);
            for k in 0..9 {
                o.r(50 + k * 4, 7, 1, 7, 0xe8e4d8);
            }
            o.lampiao(66);
        }
        Predio::Mirante => {
            // Ypiranga: posto telegráfico na mata
            tabuado(o, 10, 24, 9, if abertura { IMBUIA } else { 0xa87c50 });
            o.telhado(10, 24, 9, 5, 2, if abertura { SAPE } else { TELHA });
            o.janela(14, 7, 1);
            o.porta(24, 7, 0x4a3428);
            // Os fios entram pela empena
            o.r(40, 22, 1, 22, 0x6a5446);
            for h in [21, 18] {
                o.r(37, h, 7, 1, 0x6a5446);
                o.r(37, h + 1, 1, 1, 0xd8e4e0);
                o.r(43, h + 1, 1, 1, 0xd8e4e0);
            }
            for k in 0..7 {
                o.r(34 + k, 13 + k, 1, 1, 0x3c4a4c);
            }
            if trinta {
                o.r(52, 6, 28, 1, MADEIRA);
                for k in 0..8 {
                    o.r(52 + k * 4, 6, 1, 6, MADEIRA);
                }
                o.lampiao(70);
            } else {
                lenha(o, 54);
            }
        }
        Predio::Capela => {
            // Cadeado: a casinha onde os príncipes pousaram em 1884; a capela é de 1965
            if e == Epoca::Sessenta {
                o.corpo(16, 20, 11, 0xf6f2e6);
                for k in 0..11 {
                    o.r(14 + k, 12 + k, 24 - k * 2, 1, if k == 0 { 0x6a3c34 } else { 0xb85c44 });
                }
                o.r(25, 30, 1, 7, 0xf6f2e6);
                o.r(23, 28, 5, 1, 0xf6f2e6);
                o.arco(23, 6, 9);
                for k in [18, 32] {
                    o.r(k, 8, 2, 4, [0x4c7a94, 0xc4573f][(k / 32) as usize]);
                }
                let (cx, cy) = (o.x + 26, o.y - 5);
                o.t.brilho(cx, cy, 10, 0.5);
                o.vaso(46, 0xe5bd4e);
                o.vaso(54, 0xf4ecf0);
                o.lampiao(74);
            } else {
                tabuado(o, 14, 24, 9, if abertura { IMBUIA } else { 0x8f7a5c });
                o.telhado(14, 24, 9, 6, 2, if abertura { 0x8a6a4a } else { TELHA });
                o.janela(18, 7, 1);
                o.janela(31, 7, 2);
                o.porta(24, 7, 0x4a3428);
                // Guarda-corpo sobre o abismo
                o.r(46, 6, 34, 1, if abertura { IMBUIA } else { 0xd4d0c0 });
                for k in 0..9 {
                    o.r(46 + k * 4, 6, 1, 6, if abertura { IMBUIA } else { 0xd4d0c0 });
                }
                if abertura {
                    o.bandeira(42, 20, 0x3f8a4c);
                } else {
                    o.lampiao(64);
                }
            }
        }
        Predio::Chale => {
            // Marumbi: rancho provisório; imbuia de 1913; alvenaria dos anos 1940
            if abertura {
                o.r(8, 11, 1, 11, MADEIRA);
                o.r(39, 11, 1, 11, MADEIRA);
                tabuado(o, 10, 18, 8, IMBUIA);
                o.telhado(8, 32, 11, 5, 2, SAPE);
                o.porta(16, 7, 0x4a3428);
                blocos(o, 50);
            } else if trinta {
                tabuado(o, 6, 36, 10, 0x9a6440);
                o.telhado(6, 36, 10, 8, 2, TELHA);
                o.lambrequim(6, 36, 10);
                o.janela(11, 7, 1);
                o.janela(34, 7, 2);
                o.porta(22, 7, 0xe8dcc0);
                blocos(o, 48);
                mochilas(o, 66);
            } else {
                alvenaria(o, 4, 46, 0xe8dcc4, 0x7a8478, 6);
                for k in 0..7 {
                    o.r(5 + k * 6, 4 + k % 2, 5, 3, 0x9a9c94);
                }
                mochilas(o, 56);
                o.bandeira(78, 20, 0xe0a94c);
            }
        }
        Predio::Hera => {
            // Volta Grande: rancho, ferraria e casas de turma; estação de verdade, só em 1935
            if abertura {
                tabuado(o, 6, 20, 8, IMBUIA);
                o.telhado(6, 20, 8, 5, 2, SAPE);
                o.porta(12, 6, 0x4a3428);
                // Ferraria aberta, com a forja acesa
                for k in [36, 58] {
                    o.r(k, 11, 1, 11, MADEIRA);
                }
                o.telhado(36, 23, 11, 4, 2, 0x7a5a40);
                o.r(41, 4, 7, 4, 0x6a625c);
                o.r(43, 6, 3, 2, 0xf09a3c);
                let (cx, cy) = (o.x + 44, o.y - 6);
                o.t.brilho(cx, cy, 14, 0.7);
                o.chamine(44, 16);
                o.r(52, 3, 4, 1, 0x2c3034);
                o.r(53, 2, 2, 2, 0x2c3034);
                lenha(o, 66);
            } else if trinta {
                alvenaria(o, 6, 34, 0xf0e0b8, 0xb07a50, 4);
                tabuado(o, 50, 16, 8, IMBUIA);
                o.telhado(50, 16, 8, 4, 2, TELHA);
                o.lampiao(74);
            } else {
                alvenaria(o, 4, 44, 0xdce0cc, 0x5c7a6c, 5);
                o.r(4, 7, 5, 5, 0x5a8a54);
                o.r(5, 9, 3, 3, 0x3f6b4a);
                o.banco(56);
                o.lampiao(76);
            }
        }
        Predio::Caiada => {
            // Porto de Cima: pequeno edifício de imbuia
            if e == Epoca::Sessenta {
                alvenaria(o, 4, 48, 0xf4f0e4, 0x4c7aa4, 5);
                o.vaso(58, 0xc4573f);
                o.banco(64);
                o.lampiao(80);
            } else {
                tabuado(o, 10, 28, 10, if abertura { IMBUIA } else { 0xd8c8a0 });
                o.telhado(10, 28, 10, 6, 2, TELHA);
                if trinta {
                    o.lambrequim(10, 28, 10);
                }
                o.janela(14, 7, 1);
                o.janela(31, 7, 3);
                o.porta(22, 7, 0x4c6a7c);
                if abertura {
                    barricas(o, 46, 4);
                } else {
                    cachos(o, 48);
                }
                o.lampiao(76);
            }
        }
        Predio::Sobrado => {
            if e == Epoca::Sessenta {
                // Morretes nova, por volta de 1950
                o.corpo(2, 60, 13, 0xe8dcbc);
                o.telhado(2, 60, 13, 4, 3, TELHA);
                for k in 0..6 {
                    o.arco(4 + k * 10, 7, 10);
                }
                o.r(2, 14, 60, 1, CAL);
                o.r(0, 12, 86, 2, 0xc8c4b4);
                for k in [68, 82] {
                    o.r(k, 10, 1, 10, 0x8a9290);
                }
                cachos(o, 70);
            } else {
                // A primeira: dois pavimentos, o agente mora em cima; armazém e caixa-d'água
                o.corpo(4, 32, 20, if abertura { 0xf4eee0 } else { 0xe8c89c });
                o.r(3, 11, 34, 1, 0xa89880);
                o.telhado(4, 32, 20, 4, 2, 0xa8543f);
                for k in [8, 15, 22, 29] {
                    o.janela(k, 17, k as u64);
                }
                for k in [8, 27] {
                    o.arco(k - 1, 6, 8);
                }
                o.porta(17, 8, 0x5a4438);
                tabuado(o, 40, 24, 10, 0xa87c58);
                o.telhado(40, 24, 10, 4, 2, TELHA);
                o.r(48, 8, 9, 8, 0x5a4034);
                caixa_dagua(o, 68);
            }
        }
        Predio::Palafita => {
            if abertura {
                // Ainda não havia estação: um rancho e uma tábua com o quilômetro
                for k in [12, 34] {
                    o.r(k, 10, 1, 10, MADEIRA);
                }
                o.telhado(12, 23, 10, 6, 2, SAPE);
                o.banco(18);
                o.r(46, 1, 22, 1, 0x7a4a30);
                o.r(48, 2, 18, 1, 0x5a3424);
            } else {
                let c = if trinta { IMBUIA } else { 0x9ab0a4 };
                tabuado(o, 8, 34, 10, c);
                o.telhado(8, 34, 10, 5, 2, TELHA);
                o.janela(13, 7, 1);
                o.janela(33, 7, 2);
                o.porta(23, 7, 0xe8dcc0);
                if trinta {
                    pilha_de_tijolos(o, 50);
                    pilha_de_tijolos(o, 62);
                } else {
                    o.banco(50);
                    cachos(o, 64);
                }
                o.lampiao(78);
            }
        }
        Predio::Tabuas => {
            // Alexandra: dois pavimentos, com o agente em cima; quase não mudou
            let c = [0xf0e6cc, 0xe6cc98, 0xd4dcc8][(e as usize).min(2)];
            o.corpo(8, 28, 19, c);
            o.r(7, 10, 30, 1, mix(c, 0x5a4438, 0.4));
            o.telhado(8, 28, 19, 5, 2, if e == Epoca::Sessenta { TELHA } else { 0xc4684a });
            for k in [12, 20, 28] {
                o.janela(k, 16, k as u64);
            }
            o.janela(12, 7, 1);
            o.janela(29, 7, 3);
            o.porta(19, 8, 0x4a6a54);
            // Parreira da colônia
            for k in [44, 56, 68] {
                o.r(k, 9, 1, 9, MADEIRA);
            }
            o.r(43, 10, 28, 1, MADEIRA);
            for k in 0..14 {
                o.r(43 + k * 2, 10 + k % 2, 2, 2 + k % 3, if k % 3 == 0 { 0x3f6b4a } else { 0x5a8a54 });
                if k % 4 == 1 && !abertura {
                    o.r(43 + k * 2, 8, 2, 2, 0x6a3a78);
                }
            }
            o.lampiao(78);
        }
        Predio::Neoclassica => {
            if abertura {
                // Paranaguá de 1883, incorporada depois ao prédio novo
                o.corpo(2, 44, 12, 0xf4eee0);
                o.telhado(2, 44, 12, 4, 2, 0xa8543f);
                for k in [6, 14, 30, 38] {
                    o.arco(k - 1, 5, 8);
                }
                o.porta(21, 8, 0x4a5c4c);
                tabuado(o, 50, 26, 10, 0xa87c58);
                o.telhado(50, 26, 10, 4, 2, TELHA);
                o.r(57, 8, 10, 8, 0x5a4034);
                barricas(o, 76, 2);
            } else {
                // O prédio de 1922
                let c = if trinta { 0xf0e4c4 } else { 0xd8ccb0 };
                o.corpo(2, 62, 16, c);
                o.r(0, 18, 66, 2, CAL);
                for k in 0..8 {
                    o.r(3 + k * 8, 15, 1, 15, CAL);
                    if k != 3 && k != 4 {
                        o.arco(5 + k * 8, 5, 10);
                    }
                }
                o.corpo(24, 17, 20, mix(c, 0xffffff, 0.35));
                for k in 0..6 {
                    o.r(22 + k * 2, 21 + k, 21 - k * 4, 1, CAL);
                }
                o.arco(30, 6, 9);
                o.janela(27, 17, 1);
                o.janela(35, 17, 2);
                if trinta {
                    o.cobertura(66, 20, 11, 0x4c5c58);
                    barricas(o, 70, 3);
                } else {
                    o.r(65, 12, 22, 2, 0xc8ccc4);
                    o.r(85, 10, 1, 10, 0x9aa29e);
                    sacas(o, 68);
                }
            }
        }
        _ => gare(o),
    }
}

/// Parede de tábua com mata-junta.
fn tabuado(o: &mut Obra, x: i32, w: i32, h: i32, c: Rgb) {
    o.corpo(x, w, h, c);
    for k in (x + 2..x + w - 1).step_by(3) {
        o.r(k, h - 1, 1, h - 2, mix(c, 0x2a1c14, 0.22));
    }
}

/// A estação padrão dos anos 1940: alvenaria, embasamento e beiral largo sobre a plataforma.
fn alvenaria(o: &mut Obra, x: i32, w: i32, c: Rgb, barra: Rgb, alto: i32) {
    o.corpo(x, w, 12, c);
    o.r(x, 4, w, 4, barra);
    o.telhado(x, w, 12, alto, 2, TELHA);
    o.r(x - 3, 12, w + 6, 1, 0x7a4a3c);
    let n = w / 11;
    for k in 0..n {
        let px = x + 4 + k * (w - 6) / n;
        if k == n / 2 {
            o.porta(px, 9, barra);
        } else {
            o.r(px - 1, 10, 6, 6, CAL);
            let (jx, jy) = (o.x + px, o.y - 9);
            o.t.janela(jx, jy, 4, 4, k as u64 * 2 + 1);
        }
    }
    for k in [x - 2, x + w + 1] {
        o.r(k, 11, 1, 11, 0x6a5446);
    }
}

fn toras(o: &mut Obra, x: i32, n: i32) {
    for l in 0..3 {
        for k in 0..n - l {
            o.r(x + k * 5 + l * 2, 4 + l * 4, 4, 4, 0xb8875c);
            o.r(x + 1 + k * 5 + l * 2, 3 + l * 4, 2, 2, 0xe0b888);
        }
    }
}

/// Lenha para a fornalha.
fn lenha(o: &mut Obra, x: i32) {
    for l in 0..4 {
        for k in 0..6 {
            o.r(x + k * 2, 2 + l * 2, 2, 2, if (k + l) % 2 == 0 { 0xb8875c } else { 0x7a5640 });
        }
    }
}

fn pilha_de_tijolos(o: &mut Obra, x: i32) {
    for l in 0..4 {
        o.r(x, 2 + l * 2, 9, 2, 0xc06a4c);
        o.r(x + l % 2 * 2 + 2, 2 + l * 2, 1, 2, 0x8c4a3a);
        o.r(x, 1 + l * 2, 9, 1, 0x9c5440);
    }
}

fn blocos(o: &mut Obra, x: i32) {
    for (k, l) in [(0, 0), (6, 0), (12, 0), (3, 4), (9, 4)] {
        o.r(x + k, 4 + l, 5, 4, 0xb0b2a8);
        o.r(x + k, 4 + l, 5, 1, 0xd4d6cc);
        o.r(x + k + 4, 4 + l, 1, 4, 0x868a84);
    }
}

fn barricas(o: &mut Obra, x: i32, n: i32) {
    for k in 0..n {
        o.r(x + k * 5, 6, 4, 6, 0xc0925c);
        o.r(x + k * 5, 5, 4, 1, 0x6a4a34);
        o.r(x + k * 5, 2, 4, 1, 0x6a4a34);
    }
}

fn sacas(o: &mut Obra, x: i32) {
    for l in 0..3 {
        for k in 0..3 - l {
            o.r(x + k * 5 + l * 2, 3 + l * 3, 5, 3, 0xe0d0a4);
            o.r(x + k * 5 + l * 2, 1 + l * 3, 5, 1, 0xb8a47c);
        }
    }
}

/// Banana, que descia e subia a serra em cachos.
fn cachos(o: &mut Obra, x: i32) {
    for k in 0..4 {
        o.r(x + k * 4, 5 - k % 2, 3, 5 - k % 2, if k % 2 == 0 { 0xb8c45c } else { 0xe5c84e });
        o.r(x + 1 + k * 4, 6 - k % 2, 1, 1, 0x7a5a34);
    }
}

fn mochilas(o: &mut Obra, x: i32) {
    for (k, c) in [(0, 0x8a7a50), (6, 0x6a5a40), (12, 0xa85c40)] {
        o.r(x + k, 6, 4, 6, c);
        o.r(x + k, 7, 4, 1, 0xd8ccb0);
    }
}

/// Onde a locomotiva a vapor bebe.
fn caixa_dagua(o: &mut Obra, x: i32) {
    for k in [1, 11] {
        o.r(x + k, 12, 1, 12, MADEIRA);
    }
    for k in 0..10 {
        o.r(x + 1 + k, 2 + k, 1, 1, 0x6a5040);
    }
    o.r(x - 1, 21, 15, 9, 0x9a6a48);
    o.r(x + 10, 21, 4, 9, 0x74503a);
    o.r(x - 1, 19, 15, 1, 0x40505a);
    o.r(x - 1, 14, 15, 1, 0x40505a);
    o.r(x - 5, 14, 4, 1, 0x40505a);
    o.r(x - 5, 13, 1, 2, 0x40505a);
}

fn gare(o: &mut Obra) {
    match o.t.epoca {
        Epoca::Abertura => {
            o.corpo(2, 82, 12, 0xf4f1e6);
            o.telhado(2, 82, 12, 4, 2, 0xa8543f);
            for k in [6, 15, 24, 55, 64, 73] {
                o.arco(k, 5, 8);
            }
            // Corpo central, um palmo à frente
            o.corpo(33, 18, 14, 0xfbf8ee);
            o.telhado(33, 18, 14, 4, 2, 0xb8604a);
            for k in [35, 41, 47] {
                o.porta(k - 1, 8, 0x5a4438);
            }
            o.r(33, 11, 18, 1, 0xc8c0ac);
        }
        e => {
            let c = if e == Epoca::Trinta { 0xe8d2a4 } else { 0xdcd8c4 };
            o.corpo(2, 82, 21, c);
            o.r(2, 12, 82, 1, CAL);
            o.telhado(2, 82, 21, 4, 2, TELHA);
            for k in [6, 15, 24, 34, 48, 57, 66, 75] {
                o.arco(k, 5, 8);
                o.janela(k + 1, 18, k as u64);
            }
            o.corpo(40, 7, 23, mix(c, 0xffffff, 0.4));
            o.telhado(40, 7, 23, 2, 2, TELHA);
            o.porta(41, 8, 0x5a4438);
            o.janela(42, 19, 1);
            if e == Epoca::Trinta {
                o.cobertura(4, 78, 11, 0x8a4a3c);
            } else {
                // Marquise de concreto, fina, com luz fria
                o.r(0, 12, 86, 2, 0xc8ccc4);
                o.r(0, 10, 86, 1, 0x8a9290);
                for k in [4, 30, 56, 82] {
                    o.r(k, 9, 1, 9, 0x9aa29e);
                }
                for k in [12, 38, 64] {
                    o.r(k, 9, 10, 1, 0xe8f4f0);
                    let (cx, cy) = (o.x + k + 5, o.y - 8);
                    o.t.brilho(cx, cy, 12, 0.45);
                }
            }
        }
    }
}

/// Sinal de braço: baixa para dar passagem, com lente colorida à noite.
pub(super) fn braco(o: &mut Obra, sai: bool) {
    o.r(152, 24, 1, 24, 0x5a4638);
    o.r(151, 25, 3, 1, 0x3a3430);
    for i in 0..8 {
        let cai = if sai { i * 3 / 4 } else { 0 };
        o.r(151 - i, 23 - cai, 1, 2, if i == 5 || i == 6 { 0xf6eedb } else { 0xc4402f });
    }
    let c = if sai { 0x5cf08c } else { 0xff5a44 };
    o.t.cru(o.x + 153, o.y - 22, c);
    o.t.brilho(o.x + 153, o.y - 22, 6, 0.35);
}
