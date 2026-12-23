//! Fundo próprio da ferrovia: camadas com profundidade, dimensionadas pela altura disponível.
//! Tudo nasce de ruído determinístico: o mesmo lugar do mundo tem sempre a mesma cara.
use crate::camadas::{Fino, Olhar};
use crate::epoca::Epoca;
use crate::quadros::{self, Cx};
use crate::vista::{Flora, Vista, Zona};
use cpu_express::art::Weather;
use cpu_express::rng::hash;
use cpu_express::theme::{Rgb, mix};

/// Um trecho da linha, no tempo que faz lá e no humor do dia.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lugar {
    pub vista: Vista,
    pub epoca: Epoca,
    /// Duas vistas iguais em trechos diferentes têm sementes diferentes.
    pub semente: i64,
    pub flora: Flora,
    /// Neve no chão e nos galhos.
    pub neve: bool,
    /// Terra baixa: o mesmo rio, sem montanhas em volta.
    pub plano: bool,
    /// Castelo na colina, só na Europa.
    pub europa: bool,
    /// Longe demais dos trópicos para haver palmeira na praia.
    pub frio: bool,
    pub nivel: u8,
    pub clima: Weather,
    /// Sorteio do dia: 0 comum, 1 florada, 2 dourado, 3 verde e úmido.
    pub var: u8,
    pub mes: u8,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Especial {
    Nada,
    Predios,
    Represa,
    VeuDeNoiva,
    /// Viaduto sobre um mar de nuvens.
    Abismo,
    Rio,
    Arrozal,
    Mangue,
    Baia,
    Porto,
    Lavoura(Lavra),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Lavra {
    Cana,
    Cafe,
    Trigo,
    Milho,
    Vinha,
    Tulipa,
}

/// O feitio das montanhas ao longe.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Feitio {
    Mata,
    Nevado,
    /// Chapadas de topo reto, em camadas de cor.
    Mesa,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Item {
    Araucaria,
    Pinhal,
    Ipe,
    Quaresmeira,
    Arvore,
    Palmeira,
    Coqueiral,
    Bananeira,
    Bambu,
    Mangue,
    Moita,
    Pedra,
    Vacas,
    Cavalo,
    Capivaras,
    Guaras,
    Feno,
    Horta,
    Moinho,
    Cerca,
    Galpao,
    CaixaDagua,
    Barraca,
    Canoa,
    Outdoor,
    Buriti,
    Cupim,
    Mandacaru,
    Saguaro,
    Castanheira,
    Tuiuius,
    Jacares,
    Abetos,
    Cipreste,
    Oliveira,
    Betulas,
    Sequoia,
    Ovelhas,
    Bisoes,
    MoinhoDeVento,
    CasaVermelha,
}

/// Tudo o que faz um trecho ser aquele trecho.
pub(crate) struct Receita {
    /// Altura das duas cadeias de montanhas e quanto ar há na frente delas.
    serras: [(f32, f32); 2],
    rocha: Rgb,
    pub mata: (Rgb, f32),
    pub campo: (Rgb, Rgb),
    esp: Especial,
    pub itens: &'static [Item],
    feitio: Feitio,
    /// Mata de pontas: abetos e pinheiros.
    conifera: bool,
    outono: bool,
    primavera: bool,
}

fn receita(l: Lugar) -> Receita {
    use Especial as E;
    use Item::*;
    const AZUL: Rgb = 0x5d86a0;
    let c = |s1: (f32, f32), s2: (f32, f32), rocha, mata, campo, esp, itens| Receita {
        serras: [s1, s2],
        rocha,
        mata,
        campo,
        esp,
        itens,
        feitio: Feitio::Mata,
        conifera: false,
        outono: false,
        primavera: false,
    };
    let mut q = match l.vista {
        // Curitiba, Pinhais, Piraquara
        Vista::Metropole => c(
            (0.30, 0.62),
            (0.18, 0.45),
            AZUL,
            (0x6f9a62, 0.13),
            (0xa3b566, 0x86a058),
            E::Predios,
            match l.epoca {
                Epoca::Abertura => &[Pinhal, Araucaria, Cerca, Araucaria, Moita, Arvore],
                Epoca::Trinta => &[Araucaria, Ipe, Horta, Arvore, Cerca, Arvore],
                Epoca::Sessenta => &[Araucaria, Ipe, Arvore, Outdoor, Moita],
                Epoca::Hoje => &[Araucaria, Ipe, Araucaria, Arvore, Outdoor, Moita, Arvore],
            },
        ),
        Vista::Planalto => c(
            (0.34, 0.60),
            (0.20, 0.40),
            AZUL,
            (0x7da468, 0.12),
            (0xb3bd6a, 0x94a65c),
            E::Nada,
            &[Horta, Vacas, Araucaria, Galpao, Feno, CaixaDagua, Arvore, Cerca, Cavalo],
        ),
        Vista::Pinhais => c(
            (0.46, 0.55),
            (0.28, 0.36),
            0x5c8596,
            (0x4f7f58, 0.22),
            (0x9ab062, 0x7d9a56),
            E::Nada,
            &[Pinhal, Pinhal, Araucaria, Pinhal, Moinho, Vacas, Cerca, Araucaria],
        ),
        // Serra do Mar
        Vista::Serra => c(
            (0.90, 0.42),
            (0.62, 0.22),
            AZUL,
            (0x4c7d58, 0.24),
            (0x6c945a, 0x557f52),
            E::Nada,
            &[Araucaria, Arvore, Bambu, Pinhal, Quaresmeira, Pedra, Arvore],
        ),
        Vista::Represa => c(
            (0.96, 0.40),
            (0.66, 0.24),
            AZUL,
            (0x3f7355, 0.10),
            (0x6a955c, 0x527e52),
            E::Represa,
            &[Arvore, Capivaras, Moita, Bambu, Quaresmeira, Canoa, Pedra],
        ),
        Vista::Cascata => c(
            (1.0, 0.44),
            (0.92, 0.18),
            0x567f8c,
            (0x3b6e50, 0.15),
            (0x5f8c56, 0x4a774e),
            E::VeuDeNoiva,
            &[Palmeira, Arvore, Pedra, Bambu, Quaresmeira, Moita],
        ),
        Vista::Abismo => c((1.0, 0.34), (0.70, 0.16), 0x56809c, (0x3f7355, 0.0), (0x5f8c56, 0x4a774e), E::Abismo, &[]),
        Vista::Pico => c(
            (1.12, 0.26),
            (0.66, 0.18),
            0x7b8794,
            (0x3a6a4e, 0.17),
            (0x648f58, 0x4c784e),
            E::Nada,
            &[Arvore, Pedra, Barraca, Palmeira, Ipe, Pedra, Moita, Bambu],
        ),
        Vista::Rio => c(
            (0.94, 0.42),
            (0.60, 0.22),
            AZUL,
            (0x3f7355, 0.20),
            (0x5f8c56, 0x4a774e),
            E::Rio,
            &[Pedra, Arvore, Palmeira, Quaresmeira, Bambu, Pedra, Capivaras],
        ),
        // Litoral
        Vista::Varzea => c(
            (0.84, 0.46),
            (0.44, 0.30),
            AZUL,
            (0x5c9266, 0.16),
            (0x93b56a, 0x74a05e),
            E::Rio,
            &[Palmeira, Bananeira, Arvore, Canoa, Ipe, Cavalo],
        ),
        Vista::Arrozal => c(
            (0.74, 0.52),
            (0.30, 0.40),
            AZUL,
            (0x5c9266, 0.15),
            (0x9cc06a, 0x7aa85e),
            E::Arrozal,
            &[Bananeira, Bananeira, Palmeira, Galpao, Bananeira, Vacas, Cerca],
        ),
        Vista::Mangue => c(
            (0.60, 0.60),
            (0.18, 0.50),
            AZUL,
            (0x4c8260, 0.10),
            (0x86a868, 0x5f8f60),
            E::Mangue,
            &[Mangue, Mangue, Guaras, Mangue, Canoa, Mangue, Moita],
        ),
        // Outros Brasis
        Vista::Cerrado => c(
            (0.30, 0.60),
            (0.16, 0.46),
            0x8a8a78,
            (0x8c9a54, 0.10),
            (0xc9b566, 0xb09a54),
            E::Nada,
            &[Ipe, Buriti, Cupim, Arvore, Cupim, Vacas, Ipe, Moita, Buriti],
        ),
        Vista::Sertao => c(
            (0.42, 0.54),
            (0.20, 0.40),
            0x9a7f6c,
            (0x9a9258, 0.05),
            (0xd2ab70, 0xb98a58),
            E::Nada,
            &[Mandacaru, Pedra, Arvore, Mandacaru, Moita, Cavalo, Pedra, Cerca, Mandacaru],
        ),
        Vista::Pampa => c(
            (0.12, 0.62),
            (0.10, 0.44),
            0x7d9a86,
            (0x7fa062, 0.04),
            (0xb4c46c, 0x98b05c),
            E::Nada,
            &[Vacas, Cavalo, Cerca, Arvore, Ovelhas, Vacas, Moinho, Feno, Cavalo],
        ),
        Vista::Pantanal => c(
            (0.16, 0.64),
            (0.08, 0.50),
            0x6d9298,
            (0x5f8f58, 0.12),
            (0x9cb868, 0x7aa05c),
            E::Mangue,
            &[Tuiuius, Jacares, Buriti, Capivaras, Tuiuius, Moita, Arvore, Jacares, Canoa],
        ),
        Vista::Amazonia => c(
            (0.14, 0.62),
            (0.10, 0.48),
            0x5c8a88,
            (0x357050, 0.34),
            (0x5f9458, 0x477c4c),
            E::Represa,
            &[Castanheira, Palmeira, Arvore, Canoa, Castanheira, Bananeira, Arvore],
        ),
        Vista::Minas => c(
            (0.92, 0.44),
            (0.72, 0.26),
            0x6d8c9c,
            (0x5f8e58, 0.12),
            (0x9fb562, 0x7f9c54),
            E::Nada,
            &[Quaresmeira, Vacas, Arvore, Bananeira, Pedra, Ipe, Cavalo, Bambu],
        ),
        Vista::Canavial => c(
            (0.22, 0.60),
            (0.14, 0.42),
            AZUL,
            (0x6d9c5c, 0.06),
            (0xa8bc60, 0x8ca456),
            E::Lavoura(Lavra::Cana),
            &[Palmeira, Galpao, Arvore, CaixaDagua, Palmeira, Moita],
        ),
        Vista::Cafezal => c(
            (0.40, 0.56),
            (0.26, 0.36),
            0x6d8c9c,
            (0x5c8a54, 0.10),
            (0xb58a5c, 0x9c7048),
            E::Lavoura(Lavra::Cafe),
            &[Arvore, Galpao, Ipe, Cavalo, Moinho, Arvore],
        ),
        Vista::Praia => c(
            (0.20, 0.64),
            (0.10, 0.52),
            AZUL,
            (0x6aa060, 0.0),
            (0xf0dca4, 0xdcc488),
            E::Baia,
            &[Coqueiral, Palmeira, Canoa, Coqueiral, Moita, Palmeira],
        ),
        // Europa
        Vista::Cidadela => c(
            (0.30, 0.62),
            (0.20, 0.44),
            AZUL,
            (0x6c965c, 0.12),
            (0xa2ba68, 0x86a45a),
            E::Nada,
            &[Arvore, Betulas, Cerca, Arvore, Moita, Horta],
        ),
        Vista::Alpes => c(
            (1.10, 0.30),
            (0.66, 0.20),
            0x7a90a4,
            (0x3f6e58, 0.18),
            (0x8fbf62, 0x72a456),
            E::Nada,
            &[Abetos, Vacas, Pedra, Abetos, Cerca, Abetos, Feno],
        ),
        Vista::LagoAlpino => c(
            (1.12, 0.32),
            (0.70, 0.22),
            0x7a90a4,
            (0x3f6e58, 0.10),
            (0x86b45e, 0x6a9a54),
            E::Represa,
            &[Abetos, Pedra, Canoa, Abetos, Betulas],
        ),
        Vista::Bocage => c(
            (0.18, 0.62),
            (0.14, 0.44),
            0x7d9a96,
            (0x5f8e54, 0.10),
            (0xaac468, 0x8cb05a),
            E::Nada,
            &[Ovelhas, Arvore, Cerca, Vacas, Arvore, Feno, Ovelhas, Moita],
        ),
        Vista::Vinhedo => c(
            (0.38, 0.56),
            (0.24, 0.38),
            0x8a90a0,
            (0x7a9558, 0.06),
            (0xc8b070, 0xac9458),
            E::Lavoura(Lavra::Vinha),
            &[Cipreste, Oliveira, Cipreste, Pedra, Oliveira, Cipreste],
        ),
        Vista::Planicie => c(
            (0.06, 0.66),
            (0.05, 0.54),
            0x8aa4a4,
            (0x6f9c5c, 0.05),
            (0xa8c866, 0x8cb45a),
            E::Lavoura(Lavra::Tulipa),
            &[MoinhoDeVento, Vacas, Betulas, Arvore, Ovelhas, MoinhoDeVento, Betulas],
        ),
        Vista::Taiga => c(
            (0.34, 0.56),
            (0.22, 0.38),
            0x64869c,
            (0x3c6a54, 0.22),
            (0x86a462, 0x6c8c54),
            E::Nada,
            &[Abetos, Betulas, CasaVermelha, Abetos, Pedra, Betulas, Abetos],
        ),
        Vista::Mediterraneo => c(
            (0.40, 0.58),
            (0.12, 0.52),
            0x8a90a4,
            (0x7a9560, 0.0),
            (0xd4c080, 0xb8a264),
            E::Baia,
            &[Oliveira, Cipreste, Pedra, Palmeira, Oliveira, Canoa],
        ),
        Vista::Charneca => c(
            (0.74, 0.40),
            (0.50, 0.26),
            0x74808c,
            (0x7a7c54, 0.03),
            (0xa08a64, 0x86704f),
            E::Nada,
            &[Ovelhas, Pedra, Moita, Ovelhas, Pedra, Betulas],
        ),
        Vista::Floresta => c(
            (0.52, 0.48),
            (0.36, 0.28),
            0x5c8088,
            (0x44704f, 0.26),
            (0x7fa45c, 0x64884f),
            E::Nada,
            &[Abetos, Arvore, Betulas, Abetos, Pedra, Arvore],
        ),
        // Estados Unidos
        Vista::Deserto => c(
            (0.72, 0.42),
            (0.42, 0.22),
            0xc07850,
            (0xa89a60, 0.02),
            (0xe0b078, 0xcc9058),
            E::Nada,
            &[Saguaro, Pedra, Moita, Saguaro, Pedra, Saguaro],
        ),
        Vista::Rochosas => c(
            (1.12, 0.28),
            (0.70, 0.18),
            0x8088a0,
            (0x3c6650, 0.20),
            (0xa4aa60, 0x868e50),
            E::Nada,
            &[Abetos, Pedra, Abetos, Bisoes, Abetos, Pedra],
        ),
        Vista::Pradaria => c(
            (0.08, 0.64),
            (0.06, 0.52),
            0x9aa07c,
            (0xa09c58, 0.03),
            (0xd6bc68, 0xbca052),
            E::Lavoura(Lavra::Trigo),
            &[Moinho, Bisoes, Galpao, Cerca, Moinho, Cavalo, Feno],
        ),
        Vista::Milharal => c(
            (0.08, 0.64),
            (0.06, 0.52),
            0x8a9c84,
            (0x6f9a54, 0.05),
            (0xa8b45c, 0x8c9c50),
            E::Lavoura(Lavra::Milho),
            &[Galpao, Moinho, Arvore, CaixaDagua, Vacas, Galpao],
        ),
        Vista::Outono => c(
            (0.44, 0.50),
            (0.32, 0.32),
            0x7c8494,
            (0xb87840, 0.24),
            (0xb0a85c, 0x948c4c),
            E::Nada,
            &[Arvore, Betulas, Cerca, Arvore, Pedra, Arvore, Abetos],
        ),
        Vista::Pantano => c(
            (0.06, 0.62),
            (0.06, 0.50),
            0x7a9484,
            (0x587c50, 0.26),
            (0x86985a, 0x6a7e4c),
            E::Mangue,
            &[Mangue, Tuiuius, Jacares, Mangue, Moita, Canoa, Mangue],
        ),
        Vista::Sequoias => c(
            (0.56, 0.44),
            (0.40, 0.26),
            0x5c7c80,
            (0x3a6248, 0.34),
            (0x74904f, 0x587444),
            E::Nada,
            &[Sequoia, Abetos, Sequoia, Moita, Sequoia],
        ),
        Vista::Pacifico => c(
            (0.34, 0.58),
            (0.10, 0.52),
            0x8a94a0,
            (0x7c9058, 0.0),
            (0xccb870, 0xb09c5c),
            E::Baia,
            &[Cipreste, Pedra, Moita, Cipreste, Palmeira, Pedra],
        ),
        Vista::Litoral => c(
            (0.56, 0.60),
            (0.16, 0.52),
            AZUL,
            (0x5c9266, 0.0),
            (0xa6bc78, 0x86a868),
            E::Porto,
            &[Palmeira, Coqueiral, Galpao, Moita, Palmeira, Canoa],
        ),
    };
    q.feitio = match l.vista {
        Vista::Alpes | Vista::LagoAlpino | Vista::Rochosas => Feitio::Nevado,
        Vista::Abismo if l.flora == Flora::Temperada => Feitio::Nevado,
        Vista::Deserto => Feitio::Mesa,
        _ if l.neve => Feitio::Nevado,
        _ => Feitio::Mata,
    };
    q.conifera = l.flora == Flora::Temperada
        && matches!(
            l.vista,
            Vista::Alpes
                | Vista::LagoAlpino
                | Vista::Rochosas
                | Vista::Taiga
                | Vista::Floresta
                | Vista::Sequoias
                | Vista::Rio
                | Vista::Pacifico
        );
    q.outono = outonal(l) && !q.conifera;
    q.primavera = matches!(l.mes, 4 | 5);
    if l.plano {
        for s in &mut q.serras {
            s.0 *= 0.32;
        }
    }
    if l.nivel >= 3 && q.esp == E::Nada {
        q.esp = E::Predios;
    }
    // O dia e o mês mudam a cor de tudo o que cresce.
    let tom = |q: &mut Receita, c: Rgb, k: f32| {
        q.mata.0 = mix(q.mata.0, c, k * 0.7);
        q.campo = (mix(q.campo.0, c, k), mix(q.campo.1, c, k));
    };
    match l.mes {
        _ if l.neve => {
            tom(&mut q, 0xe6eef2, 0.55);
            q.campo = (mix(q.campo.0, 0xf2f6f9, 0.80), mix(q.campo.1, 0xd4e0e8, 0.80));
        }
        _ if l.flora == Flora::Temperada => match l.mes {
            12 | 1 | 2 if !q.conifera => tom(&mut q, 0xa89c7c, 0.26),
            3..=5 => tom(&mut q, 0x9ccc5c, 0.18),
            _ => {}
        },
        6..=8 => tom(&mut q, 0xb8a878, 0.22),
        3..=5 if l.zona() == Zona::Planalto => tom(&mut q, 0xc88a4c, 0.20),
        _ => {}
    }
    match l.var {
        _ if l.neve => {}
        2 => tom(&mut q, 0xe0bc5c, 0.34),
        3 => tom(&mut q, 0x3c8a5c, 0.28),
        _ => {}
    }
    q
}

/// Folhas vermelhas e amarelas: sempre na Nova Inglaterra, em outubro e novembro no resto do norte.
fn outonal(l: Lugar) -> bool {
    let mes = matches!(l.mes, 10 | 11) && !l.vista.seco() && l.vista.zona() != Zona::Litoral;
    !l.neve && (l.vista == Vista::Outono || l.flora == Flora::Temperada && mes)
}

impl Lugar {
    fn zona(self) -> Zona {
        self.vista.zona()
    }
}

#[derive(Clone, Copy)]
pub struct Luz {
    ceu: [Rgb; 3],
    amb: [f32; 3],
    noite: f32,
}

fn luz(hora: f32, clima: Weather) -> Luz {
    type Quadro = (f32, [Rgb; 3], [f32; 3], f32);
    const Q: [Quadro; 9] = [
        (0.0, [0x0d1630, 0x182747, 0x2b4163], [0.34, 0.43, 0.68], 1.0),
        (4.8, [0x0f1934, 0x1d2c4e, 0x37486a], [0.36, 0.44, 0.68], 1.0),
        (6.0, [0x35507e, 0xc58c8c, 0xf5c594], [0.80, 0.70, 0.74], 0.25),
        (7.6, [0x6aa4c8, 0xa8d0d8, 0xf4e6c4], [1.00, 0.95, 0.88], 0.0),
        (12.0, [0x58a0cc, 0x92c8de, 0xd9ece4], [1.00, 1.00, 1.00], 0.0),
        (16.6, [0x64a0c6, 0xb2d0ce, 0xf5dfb2], [1.02, 0.96, 0.85], 0.0),
        (18.8, [0x4b5a90, 0xda826e, 0xfabf76], [0.92, 0.70, 0.62], 0.15),
        (20.0, [0x1f2c56, 0x5b507e, 0xb8747c], [0.52, 0.51, 0.70], 0.7),
        (21.2, [0x0d1630, 0x182747, 0x2b4163], [0.34, 0.43, 0.68], 1.0),
    ];
    let h = hora.rem_euclid(24.0);
    let i = Q.iter().rposition(|q| q.0 <= h).unwrap_or(0);
    let (a, b) = (Q[i], Q[(i + 1) % Q.len()]);
    let fim = if b.0 > a.0 { b.0 } else { 24.0 };
    let k = ((h - a.0) / (fim - a.0)).clamp(0.0, 1.0);
    let mut l = Luz {
        ceu: [0, 1, 2].map(|j| mix(a.1[j], b.1[j], k)),
        amb: [0, 1, 2].map(|j| a.2[j] + (b.2[j] - a.2[j]) * k),
        noite: a.3 + (b.3 - a.3) * k,
    };
    let (cinza, forca) = match clima {
        Weather::Cloudy => (0xb9c4c6, 0.35),
        Weather::Fog => (0xd2dad6, 0.50),
        Weather::Snow => (0xc4ced6, 0.55),
        Weather::Rain => (0x8499a4, 0.62),
        Weather::Thunderstorm => (0x4a5868, 0.80),
        _ => (0, 0.0),
    };
    if forca > 0.0 {
        let c = tinge(cinza, l.amb);
        l.ceu = l.ceu.map(|x| mix(x, c, forca));
        let escuro = if clima == Weather::Thunderstorm { 0.68 } else { 1.0 - 0.18 * forca };
        l.amb = l.amb.map(|x| x * escuro);
    }
    l
}

fn tinge(c: Rgb, a: [f32; 3]) -> Rgb {
    let f = |s: u32, k: f32| ((((c >> s) & 255) as f32 * k).min(255.0) as u32) << s;
    f(16, a[0]) | f(8, a[1]) | f(0, a[2])
}

/// Ruído suave de uma dimensão, 0..1.
pub(crate) fn onda(x: i64, periodo: i64, semente: i64) -> f32 {
    let i = x.div_euclid(periodo);
    let f = x.rem_euclid(periodo) as f32 / periodo as f32;
    let v = |k: i64| (hash(k, semente) % 1024) as f32 / 1023.0;
    let f = f * f * (3.0 - 2.0 * f);
    v(i) + (v(i + 1) - v(i)) * f
}

const BAYER: [[f32; 4]; 4] =
    [[0.03, 0.53, 0.16, 0.66], [0.78, 0.28, 0.91, 0.41], [0.22, 0.72, 0.09, 0.59], [0.97, 0.47, 0.84, 0.34]];

pub struct Tela<'a> {
    px: &'a mut [Rgb],
    pub w: i32,
    pub h: i32,
    luz: Luz,
    /// Cor do ar no horizonte e quanto dela cobre a camada atual.
    ar: Rgb,
    longe: f32,
    pub t: f32,
    flora: Flora,
    pub(crate) neve: bool,
    /// Lugar quente o bastante para palmeiras.
    palma: bool,
    outono: bool,
    pub(crate) vista: Vista,
    pub(crate) epoca: Epoca,
}

impl<'a> Tela<'a> {
    /// Para desenhar por cima de um fundo já pronto, na mesma luz.
    pub fn nova(px: &'a mut [Rgb], w: i32, h: i32, clima: Weather, tempo: f32, hora: f32) -> Self {
        let luz = luz(hora, clima);
        let ar = luz.ceu[2];
        Self {
            px,
            w,
            h,
            luz,
            ar,
            longe: 0.0,
            t: tempo,
            flora: Flora::Sul,
            neve: false,
            palma: true,
            outono: false,
            vista: Vista::Planalto,
            epoca: Epoca::Hoje,
        }
    }
    /// Com as plantas e a neve daquele lugar.
    pub fn em(mut self, l: Lugar) -> Self {
        self.flora = l.flora;
        self.vista = l.vista;
        self.epoca = l.epoca;
        self.outono = outonal(l);
        self.neve = l.neve;
        self.palma = !l.frio
            && (l.flora != Flora::Temperada
                || matches!(l.vista, Vista::Mediterraneo | Vista::Pacifico | Vista::Pantano | Vista::Deserto));
        self
    }
    /// A mesma luz, em outro quadro.
    pub fn igual<'c>(&self, px: &'c mut [Rgb], w: i32, h: i32) -> Tela<'c> {
        Tela { px, w, h, longe: 0.0, ..*self }
    }
    /// O trem é o assunto: escurece menos que a paisagem.
    pub fn realce(mut self) -> Self {
        self.luz.amb = self.luz.amb.map(|a| 1.0 + (a - 1.0) * 0.5);
        self
    }
    /// Outra mão sobre a mesma tinta, com a luz do trem.
    pub fn realcada(&mut self) -> Tela<'_> {
        Tela { px: &mut *self.px, longe: 0.0, ..*self }.realce()
    }
    pub fn neva(&self) -> bool {
        self.neve
    }
    pub fn escuro(&self) -> bool {
        self.luz.noite > 0.3
    }
    pub fn brilho(&mut self, cx: i32, cy: i32, r: i32, forca: f32) {
        if !self.escuro() {
            return;
        }
        for y in -r..=r {
            for x in -r..=r {
                let d = ((x * x + y * y) as f32).sqrt() / r as f32;
                if d < 1.0 {
                    self.mistura(cx + x, cy + y, 0xffd98a, forca * (1.0 - d));
                }
            }
        }
    }

    pub fn cor(&self, c: Rgb) -> Rgb {
        mix(tinge(c, self.luz.amb), self.ar, self.longe)
    }
    pub fn cru(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c | 0xff00_0000;
        }
    }
    /// A tinta que já está ali, se houver.
    pub fn le(&self, x: i32, y: i32) -> Option<Rgb> {
        let c = self.px[(y * self.w + x) as usize];
        (c >> 24 == 255).then_some(c)
    }
    pub fn p(&mut self, x: i32, y: i32, c: Rgb) {
        let c = self.cor(c);
        self.cru(x, y, c);
    }
    pub fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        let c = self.cor(c) | 0xff00_0000;
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                self.px[(yy * self.w + xx) as usize] = c;
            }
        }
    }
    pub fn mistura(&mut self, x: i32, y: i32, c: Rgb, k: f32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let i = (y * self.w + x) as usize;
            let velho = self.px[i];
            // Sobre tinta, mistura; sobre o vazio, vira tinta translúcida.
            self.px[i] = match velho >> 24 {
                255 => mix(velho, c, k) | 0xff00_0000,
                0 => (c & 0xff_ffff) | ((k.clamp(0.0, 1.0) * 255.0) as u32) << 24,
                a => {
                    let a = a as f32 / 255.0;
                    let k = k.clamp(0.0, 1.0);
                    let soma = k + a * (1.0 - k);
                    mix(velho, c, k / soma.max(0.001)) & 0xff_ffff | ((soma * 255.0) as u32) << 24
                }
            };
        }
    }
    /// Copa: luz no alto à esquerda, sombra embaixo.
    pub fn copa(&mut self, cx: i32, cy: i32, r: i32, c: Rgb) {
        let (claro, escuro) = (if self.neve { 0xf4f8fa } else { mix(c, 0xf6e7a0, 0.26) }, mix(c, 0x14303a, 0.34));
        for y in -r..=r {
            for x in -r..=r {
                if x * x + y * y > r * r + r / 2 {
                    continue;
                }
                let l = -x - y * 2 + ((x * 7 + y * 5 + cx) & 3) - 1;
                let c = if l > r {
                    claro
                } else if l < -r {
                    escuro
                } else {
                    c
                };
                self.p(cx + x, cy + y, c);
            }
        }
    }
    pub fn janela(&mut self, x: i32, y: i32, w: i32, h: i32, k: u64) {
        let k = if self.epoca.lamparina() && k % 2 == 1 { 3 } else { k };
        // À noite, umas acendem e outras já dormem.
        // Cada casa acende na sua hora, ao longo do anoitecer.
        let hora = 0.12 + (hash(k as i64, 919) % 64) as f32 / 64.0 * 0.6;
        if self.luz.noite > hora && !k.is_multiple_of(3) {
            let c = mix(0xffcf70, self.ar, self.longe * 0.6);
            for yy in y..y + h {
                for xx in x..x + w {
                    self.cru(xx, yy, c);
                }
            }
        } else {
            self.r(x, y, w, h, 0x4d6470);
        }
    }

    // ---- árvores ----------------------------------------------------------

    /// Araucária: tronco reto e a taça de galhos curvados para cima.
    pub fn araucaria(&mut self, x: i32, base: i32, h: i32, k: u64) {
        match self.flora {
            // No pampa e à beira-mar não há araucária.
            Flora::Sul if self.vista == Vista::Pampa || self.vista.zona() == Zona::Litoral => {
                return self.arvore(x, base, h, [0x5a9450, 0x7a9c4c, 0x47805a][(k >> 1) as usize % 3], k);
            }
            Flora::Sul => {}
            Flora::Tropical if k & 1 == 0 => return self.palmeira(x, base, h, k),
            Flora::Tropical => {
                return self.arvore(x, base, h, [0x5a9450, 0x7a9c4c, 0x47805a][(k >> 1) as usize % 3], k);
            }
            Flora::Temperada if self.vista == Vista::Sequoias && k & 1 == 0 => return self.sequoia(x, base, h, k),
            Flora::Temperada if self.vista == Vista::Deserto => return self.cacto(x, base, h.min(20), k, 2),
            Flora::Temperada => return self.abeto(x, base, h, k),
        }
        let topo = base - h;
        let andares = if h > 22 { 3 } else { 2 };
        self.r(x, topo + 1, if h > 16 { 2 } else { 1 }, h - 1, 0x5f493d);
        for a in (0..andares).rev() {
            // O andar de cima é o mais largo; cada galho termina num tufo de grimpas.
            let meia = (h * (10 - a * 3) / 24).max(3) + i32::from(k >> a & 1 == 1);
            let y = topo + 3 + a * (h / 6).max(4);
            let sobe = |d: i32| (d * d * (h / 9).max(1)) / (meia * meia);
            for d in -meia..=meia {
                self.p(x + d, y - sobe(d) + 1, 0x4a4238);
            }
            let tufos = if h > 22 { 5 } else { 3 };
            for n in 0..tufos {
                let d = -meia + 2 * meia * n / (tufos - 1);
                let (cx, cy) = (x + d, y - sobe(d));
                let (larg, c) = (if h > 22 { 3 } else { 2 }, if n * 2 < tufos { 0x5b8752 } else { 0x46754e });
                self.r(cx - larg, cy, larg * 2 + 1, 1, 0x2c5344);
                self.r(cx - larg, cy - 1, larg * 2 + 1, 1, c);
                self.r(cx - larg + 1, cy - 2, larg * 2 - 1, 1, mix(c, 0xe8dc90, 0.28));
            }
        }
    }

    pub fn arvore(&mut self, x: i32, base: i32, h: i32, c: Rgb, k: u64) {
        // Ipê e quaresmeira são daqui; no norte a mesma árvore é só verde.
        let tropical = matches!(c, 0xe5bd4e | 0xa877b4 | 0xd98fb0);
        let c = if tropical && self.flora == Flora::Temperada { 0x74a058 } else { c };
        if self.vista == Vista::Deserto {
            return self.cacto(x, base, (h * 2 / 3).min(20), k, 2);
        }
        let c = if self.outono { [0xd06a30, 0xe4a83c, 0xb04a30, 0xc88c3c][(x as u64 ^ k) as usize % 4] } else { c };
        let r = (h / 3).max(2);
        self.r(x, base - h / 2, if h > 14 { 2 } else { 1 }, h / 2, 0x5d4a3c);
        self.copa(x + r / 2 + 1, base - h + r + 1 + (k & 1) as i32, (r * 4 / 5).max(1), c);
        self.copa(x - r / 2, base - h + r, r, c);
    }

    pub fn palmeira(&mut self, x: i32, base: i32, h: i32, k: u64) {
        if !self.palma {
            return self.betula(x, base, h, k);
        }
        let lado = if k & 1 == 0 { 1 } else { -1 };
        for i in 0..h {
            self.p(x + lado * i * i / (h * 5).max(1), base - i, if i % 3 == 0 { 0x6e5a48 } else { 0x92785c });
        }
        let (tx, ty) = (x + lado * h / 5, base - h);
        let g = (h / 3).clamp(3, 8);
        for (dx, cai) in [(-1, 3), (1, 3), (-1, 1), (1, 1)] {
            for i in 0..=g {
                let y = ty - (if cai == 1 { i.min(g - i + 1) / 2 + 1 } else { 0 }) + i * i * cai / (g * 3);
                self.p(tx + dx * i, y, if dx < 0 { 0x7aa65c } else { 0x4a7d54 });
                self.p(tx + dx * i, y + 1, 0x3a6a50);
            }
        }
        self.p(tx, ty + 1, 0xc98a4a);
    }

    pub fn bananeira(&mut self, x: i32, base: i32, h: i32) {
        if self.flora == Flora::Temperada {
            return self.copa(x, base - 2, 2, 0x6a9450);
        }
        self.r(x, base - h + 3, 1, h - 3, 0x8a9a58);
        for (dx, dy) in [(-3, 2), (-2, 0), (-1, -1), (0, -2), (1, -1), (2, 0), (3, 1), (4, 3)] {
            let c = if dx < 1 { 0x9cc85c } else { 0x5f9a50 };
            self.r(x + dx, base - h + 2 + dy, 1, 3, c);
        }
        self.r(x + 1, base - h + 6, 1, 2, 0xe5c84e);
    }

    pub fn bambu(&mut self, x: i32, base: i32, h: i32, k: u64) {
        if self.flora == Flora::Temperada {
            return self.abeto(x, base, h, k);
        }
        for i in 0..7i32 {
            let alto = h - (k >> i & 3) as i32 - (i - 3).abs();
            for j in 0..alto {
                let verga = (i - 3) * j * j / (h * h / 2).max(1);
                let c = if j % 4 == 0 { 0x5a7a44 } else { 0x9ab85c };
                self.p(x + i * 2 + verga, base - j, c);
                if j > alto / 2 && (j + i) % 3 == 0 {
                    self.r(x + i * 2 + verga - 1, base - j, 3, 1, 0x6f9c50);
                }
            }
        }
    }

    /// Abeto: saias de galhos, mais largas embaixo; no inverno, neve na ponta de cada uma.
    pub fn abeto(&mut self, x: i32, base: i32, h: i32, k: u64) {
        let c = [0x3f6e54, 0x4a7a56, 0x386050][k as usize % 3];
        self.r(x, base - 2, 1, 2, 0x5d4a3c);
        let saia = (h / 4).max(3);
        for i in 0..h - 2 {
            let y = base - h + i;
            let meia = (i * h / 3 / h.max(1) + i % saia).min(h / 3 + 1) * 2 / 3;
            self.r(x - meia, y, meia * 2 + 1, 1, c);
            self.p(x - meia, y, mix(c, 0xf6e7a0, 0.22));
            self.r(x + meia / 2, y, meia - meia / 2 + 1, 1, mix(c, 0x14303a, 0.30));
            if self.neve && (i % saia == saia - 1 || i < 2) {
                self.r(x - meia, y, meia * 3 / 2 + 1, 1, 0xf4f8fa);
            }
        }
    }

    /// Bétula: tronco branco riscado, copa leve.
    pub fn betula(&mut self, x: i32, base: i32, h: i32, k: u64) {
        for i in 0..h * 2 / 3 {
            self.p(x, base - i, if (i + k as i32 % 3) % 4 == 0 { 0x4c4c4c } else { 0xf0ece0 });
        }
        let r = (h / 5).max(2);
        self.copa(x + 1, base - h + r + r, r, 0x8fb45c);
        self.copa(x, base - h + r, (r - 1).max(1), 0xa4c268);
    }

    /// Cipreste: uma chama escura e estreita.
    pub fn cipreste(&mut self, x: i32, base: i32, h: i32) {
        if self.neve || !self.palma && self.vista.zona() == Zona::Litoral {
            return self.abeto(x, base, h, x as u64);
        }
        for i in 0..h {
            let k = i as f32 / h as f32;
            let meia = ((k * std::f32::consts::PI * 0.86).sin() * (h as f32 / 9.0 + 1.0)) as i32;
            self.r(x - meia, base - h + i, meia * 2 + 1, 1, 0x3f6248);
            self.p(x - meia, base - h + i, 0x64865a);
        }
        self.r(x, base - 1, 1, 1, 0x5d4a3c);
    }

    pub fn oliveira(&mut self, x: i32, base: i32, h: i32) {
        let r = (h / 4).max(2);
        self.r(x, base - r, 2, r, 0x7a6858);
        self.p(x - 1, base - r - 1, 0x7a6858);
        self.copa(x - r + 1, base - r * 2, r, 0x8a9c74);
        self.copa(x + r, base - r * 2 - 1, (r - 1).max(1), 0x9aac80);
    }

    /// Buriti: haste reta e uma cabeça de leques.
    pub fn buriti(&mut self, x: i32, base: i32, h: i32) {
        self.r(x, base - h, 1, h, 0x8a7460);
        let g = (h / 4).clamp(3, 6);
        for n in 0..9 {
            let a = n as f32 / 8.0 * std::f32::consts::PI * 1.24 - 0.38;
            for q in 1..=g {
                let (px, py) = ((a.cos() * q as f32).round() as i32, (a.sin() * q as f32).round() as i32);
                self.p(x + px, base - h - py, if q == g { 0xa8bc60 } else { 0x5a8c50 });
            }
        }
        self.r(x - 1, base - h + 1, 3, 2, 0x9c5a34);
    }

    /// Castanheira: tronco sem galhos até bem acima da mata.
    pub fn castanheira(&mut self, x: i32, base: i32, h: i32, k: u64) {
        let h = h * 5 / 4;
        self.r(x, base - h + 3, 2, h - 3, 0x8a7a68);
        let r = (h / 7).max(2);
        for (dx, dy) in [(-r - 1, 1), (r + 1, 0), (0, -r / 2)] {
            self.copa(x + dx, base - h + r + dy, r, if k & 1 == 0 { 0x3f8054 } else { 0x4f8c50 });
        }
    }

    /// Cacto de braços: mandacaru na caatinga, saguaro no deserto.
    pub fn cacto(&mut self, x: i32, base: i32, h: i32, k: u64, bracos: i32) {
        // O deserto frio, de Utah para cima, não tem saguaro: tem artemísia.
        if self.flora == Flora::Temperada && !self.palma {
            let w = 4 + (k % 4) as i32;
            self.r(x - w / 2, base - 2, w, 2, 0x7c8c70);
            self.r(x - w / 2 + 1, base - 3, w - 2, 1, 0x9cac88);
            self.r(x, base, 1, 1, 0x6a5a48);
            return;
        }
        let (c, l) = (0x5a8a5c, 0x86ae70);
        let largo = if h > 12 { 2 } else { 1 };
        self.r(x, base - h, largo, h, c);
        self.r(x, base - h, 1, h, l);
        for n in 0..bracos {
            let lado = if (n + k as i32) % 2 == 0 { 1 } else { -1 };
            let (y, longe) = (base - h / 3 - n * h / (bracos * 2).max(1), 2 + n % 2);
            let ini = if lado > 0 { x + largo } else { x - longe };
            self.r(ini, y, longe, 1, c);
            let bx = if lado > 0 { x + largo + longe - 1 } else { x - longe };
            self.r(bx, y - h / 4, 1, h / 4, l);
        }
        if k.is_multiple_of(3) {
            self.p(x, base - h - 1, 0xe0607c);
        }
    }

    pub fn sequoia(&mut self, x: i32, base: i32, h: i32, k: u64) {
        let h = h * 3 / 2;
        let w = (h / 9).max(2);
        self.r(x, base - h * 2 / 3, w, h * 2 / 3, 0x9a5a40);
        self.r(x + w - 1, base - h * 2 / 3, 1, h * 2 / 3, 0x6e4034);
        self.r(x - 1, base - 2, w + 2, 2, 0x8a5040);
        let r = (h / 8).max(2);
        for i in 0..4 {
            let lado = if (i + k as i32) % 2 == 0 { -1 } else { 1 };
            self.copa(x + w / 2 + lado * r * i / 4, base - h + r + i * r, r * (3 + i) / 5 + 1, 0x4a7650);
        }
    }

    /// Moinho de quatro pás, com varanda.
    pub fn moinho_de_vento(&mut self, x: i32, base: i32, h: i32, k: u64) {
        let h = h.max(12);
        for i in 0..h * 2 / 3 {
            let meia = 2 + (h * 2 / 3 - i) / 5;
            self.r(x - meia, base - i, meia * 2 + 1, 1, if i < h / 4 { 0xa8604c } else { 0x6a5a4c });
            self.r(x + meia - 1, base - i, 2, 1, 0x4c4038);
        }
        self.r(x - 5, base - h / 4, 11, 1, 0xf0ece0);
        let (cx, cy) = (x, base - h * 2 / 3);
        self.r(cx - 2, cy - 2, 5, 3, 0x8a7a4c);
        for n in 0..4 {
            let a = self.t * 0.7 + (k % 7) as f32 + n as f32 * std::f32::consts::FRAC_PI_2;
            for q in 1..h / 2 {
                let (px, py) = ((a.cos() * q as f32).round() as i32, (a.sin() * q as f32).round() as i32);
                self.p(cx + px, cy + py, 0xf4ecd6);
                if q > 2 {
                    self.p(
                        cx + px - (a.sin() * 1.3).round() as i32,
                        cy + py + (a.cos() * 1.3).round() as i32,
                        0xc9b48a,
                    );
                }
            }
        }
    }

    pub fn mangue(&mut self, x: i32, base: i32, h: i32, k: u64) {
        // Raízes em arco, firmes na água
        for i in -4i32..=4 {
            let y = base - 5 + i * i / 3;
            self.r(x + i, y, 1, if i % 2 == 0 { base - y } else { 1 }, 0x6a5044);
        }
        self.r(x, base - h + 3, 1, h - 6, 0x6a5044);
        self.copa(x - 4, base - h + 3, 3, 0x4c8a5c);
        self.copa(x + 4, base - h + 4 - (k & 1) as i32, 3, 0x3f7a56);
        self.copa(x, base - h + 2, 3, 0x5c9a60);
    }

    pub fn cavalo(&mut self, x: i32, base: i32, k: u64) {
        let c = [0x8a5a3c, 0xd9c8a4, 0x5a4038][k as usize % 3];
        let pasta = (self.t * 0.4 + (k & 7) as f32).sin() > 0.0;
        self.r(x, base - 6, 7, 3, c);
        for dx in [0, 2, 5, 6] {
            self.r(x + dx, base - 3, 1, 3, mix(c, 0x20303c, 0.3));
        }
        self.r(x - 1, base - 6, 1, 3, 0x3c3034);
        if pasta {
            self.r(x + 7, base - 5, 1, 3, c);
            self.r(x + 8, base - 3, 2, 2, c);
        } else {
            self.r(x + 6, base - 9, 2, 4, c);
            self.r(x + 8, base - 9, 2, 2, c);
            self.r(x + 5, base - 9, 1, 3, 0x3c3034);
        }
    }

    pub fn moinho(&mut self, x: i32, base: i32, h: i32) {
        for i in 0..h {
            let meia = (h - i) / 6;
            self.p(x - meia, base - i, 0x8a8f8c);
            self.p(x + meia, base - i, 0x6a7276);
            if i % 4 == 0 {
                self.r(x - meia, base - i, meia * 2 + 1, 1, 0x7a8286);
            }
        }
        for n in 0..8 {
            let a = self.t * 1.3 + n as f32 * std::f32::consts::FRAC_PI_4;
            for q in 1..5 {
                let (px, py) = ((a.cos() * q as f32).round() as i32, (a.sin() * q as f32).round() as i32);
                self.p(x + px, base - h + py, if n % 2 == 0 { 0xf0e8d4 } else { 0xc9c6bc });
            }
        }
        self.r(x + 4, base - h, 4, 1, 0xc4573f);
    }

    // ---- construções ------------------------------------------------------

    pub fn casa(&mut self, x: i32, base: i32, k: u64, colonial: bool) {
        const MADEIRA: [Rgb; 4] = [0xd9b98a, 0xb9cbb4, 0xe6d3a6, 0xc58f6c];
        const COLONIAL: [Rgb; 5] = [0xf4ecd6, 0xf0cf7c, 0xa9cbd6, 0xe9b3a0, 0xbdd3a4];
        let w = 13 + resto(k >> 4, 7);
        let h = if colonial { 9 } else { 7 };
        let parede = if colonial { COLONIAL[(k >> 9) as usize % 5] } else { MADEIRA[(k >> 9) as usize % 4] };
        let telha = [0xb0553f, 0x9c4a3c, 0xc06a48][(k >> 13) as usize % 3];
        let telha = if self.neve { 0xeef4f8 } else { telha };
        self.r(x, base - h, w, h, parede);
        self.r(x + w - 3, base - h, 3, h, mix(parede, 0x54606c, 0.28));
        self.r(x, base - 1, w, 1, mix(parede, 0x40504c, 0.5));
        let alto = if colonial { 3 } else { 5 };
        for i in 0..alto {
            let recuo = i * if colonial { 1 } else { 2 };
            let c = if i == 0 { mix(telha, 0x3a2a30, 0.4) } else { telha };
            self.r(x - 1 + recuo, base - h - i, w + 2 - recuo * 2, 1, c);
            self.p(x - 1 + recuo, base - h - i, mix(telha, 0xffe0a0, 0.35));
        }
        let porta = x + 2 + resto(k >> 17, w - 7);
        self.r(porta, base - 5, 3, 5, if colonial { 0x47706c } else { 0x6e4c3c });
        for (n, jx) in [x + 2, x + w / 2, x + w - 5].into_iter().enumerate() {
            if (jx - porta).abs() > 3 {
                self.janela(jx, base - h + 2, 2, 3, k >> (20 + n));
            }
        }
        if !colonial && k & 7 < 3 {
            // Fogão a lenha aceso
            self.r(x + 3, base - h - 6, 2, 3, 0x8a6a5c);
            for i in 0..7 {
                let s = (self.t * 1.4 + i as f32 * 0.9).sin();
                let c = self.cor(0xe9e6dc);
                self.mistura(x + 4 + i / 2 + s as i32, base - h - 7 - i, c, 0.5 - i as f32 * 0.06);
            }
        }
    }

    pub fn igreja(&mut self, x: i32, base: i32, h: i32) {
        self.r(x + 5, base - 9, 14, 9, 0xf4ecd6);
        self.r(x + 4, base - 11, 16, 2, 0xb0553f);
        self.r(x, base - h, 7, h, 0xfaf4e2);
        self.r(x + 5, base - h, 2, h, 0xc9c6bc);
        if self.flora == Flora::Temperada {
            // Flecha de ardósia
            for i in 0..h / 2 {
                let meia = 3 - i * 7 / h.max(1);
                self.r(x + 3 - meia, base - h - 1 - i, meia * 2 + 1, 1, if self.neve { 0xe6eef2 } else { 0x4c6070 });
            }
            self.janela(x + 2, base - h + 3, 3, 4, 1);
            self.r(x + 2, base - 4, 3, 4, 0x6e4c3c);
            return;
        }
        for i in 0..4 {
            self.r(x + i, base - h - 1 - i, 7 - i * 2, 1, 0x47706c);
        }
        self.r(x + 3, base - h - 7, 1, 3, 0x5a5048);
        self.r(x + 2, base - h - 6, 3, 1, 0x5a5048);
        self.janela(x + 2, base - h + 3, 3, 4, 1);
        self.r(x + 2, base - 4, 3, 4, 0x6e4c3c);
    }

    pub fn vaca(&mut self, x: i32, base: i32, k: u64) {
        let c = if k & 1 == 0 { 0xf2ead8 } else { 0x9a6446 };
        self.r(x, base - 4, 6, 3, c);
        self.r(x + 2, base - 4, 2, 2, 0x4a3c38);
        self.r(x + 6, base - 3 + (k >> 3 & 1) as i32, 2, 2, c);
        self.p(x, base - 1, 0x4a3c38);
        self.p(x + 5, base - 1, 0x4a3c38);
    }

    pub fn barco(&mut self, x: i32, y: i32, k: u64) {
        let y = y + ((self.t + (k & 7) as f32).sin() > 0.4) as i32;
        let c = [0xc4573f, 0x3f7f8c, 0xe0a94c][(k >> 5) as usize % 3];
        self.r(x, y - 1, 11, 1, c);
        self.r(x + 1, y, 9, 1, mix(c, 0x20303c, 0.4));
        self.r(x + 3, y - 3, 4, 2, 0xf4ecd6);
        self.r(x + 8, y - 6, 1, 5, 0x5a5048);
    }

    pub fn guindaste(&mut self, x: i32, base: i32, h: i32) {
        let (c, s) = (0xd98a48, 0x9c5a3c);
        self.r(x, base - h, 1, h, c);
        self.r(x + 6, base - h, 1, h, s);
        for i in (0..h).step_by(5) {
            self.r(x + 1, base - i, 5, 1, s);
        }
        self.r(x - 14, base - h, 26, 1, c);
        self.r(x - 14, base - h + 1, 26, 1, s);
        for i in 0..5 {
            self.p(x + 3 - i * 3, base - h - 4 + i, c);
            self.p(x + 3 + i, base - h - 4 + i, c);
        }
        let cabo = 3 + ((self.t * 0.4 + x as f32 * 0.01).sin() * 2.0) as i32;
        self.r(x - 11, base - h + 2, 1, cabo, 0x46525a);
        self.r(x - 13, base - h + 2 + cabo, 5, 3, 0x4c7a94);
    }
}

/// Monta o quadro inteiro atrás do trem. `dist` é a via percorrida.
pub fn compor(alvo: &mut Fino, o: &Olhar, dist: f64) {
    let (l, trilho, hora) = (o.l, o.trilho, o.hora);
    let q = &receita(l);
    let zona = l.zona();
    let serrana = (l.vista.montanha() || l.vista == Vista::Abismo) && !l.plano;
    // Linha onde o campo encontra as camadas de trás.
    let chao = trilho - (2 + trilho / 9);
    let alto = chao as f32;
    let tempo = f64::from(o.tempo);
    let molde = o.molde();
    o.camada(alvo, 0, 0.0, 0.4, |t, _| {
        ceu(t, chao, l, hora, o.w);
        // Fundo cheio: nada fica sem tinta.
        t.r(0, chao + 1, t.w, t.h, q.campo.1);
    });
    o.camada(alvo, 1, dist * 0.015 + tempo * 0.8, 1.0, |t, d| nuvens(t, chao, l, d));

    // Cada trecho tem as suas montanhas; de perto do mar a serra continua lá, azul.
    let sem = 11 + l.semente * 40;
    // Numa faixa baixa, montanhas mais estreitas continuam parecendo montanhas.
    let larg = |p: f32| (p * (alto / 80.0).clamp(0.42, 1.0)) as i64;
    let [(a1, l1), (a2, l2)] = q.serras;
    o.camada(alvo, 2, dist * 0.03, 5.0, |t, d| {
        serra(
            t,
            chao,
            alto * a1,
            d,
            larg(if l.vista == Vista::Pico { 120.0 } else { 90.0 }),
            sem,
            q.rocha,
            l1,
            q.feitio,
        );
    });
    if serrana {
        o.camada(alvo, 3, dist * 0.05, 0.3, |t, d| {
            nevoa(t, chao - (alto * 0.44) as i32, (alto * 0.16) as i32, d, 0.55);
        });
    }
    let caem = serrana && q.esp != Especial::Abismo;
    o.camada(alvo, 4, dist * 0.08, if caem { 0.1 } else { 5.0 }, |t, d| {
        let verde = if l.vista.seco() { mix(q.rocha, q.campo.1, 0.35) } else { mix(0x4b7c74, q.mata.0, 0.25) };
        let feitio = if q.feitio == Feitio::Nevado && !l.neve { Feitio::Mata } else { q.feitio };
        serra(t, chao, alto * a2, d, larg(64.0), sem + 12, verde, l2, feitio);
        if caem {
            cachoeiras(t, chao, alto * a2, d, larg(64.0), sem + 12, q.esp == Especial::VeuDeNoiva);
        }
    });
    if caem {
        let forca = if l.var == 3 { 0.7 } else { 0.45 };
        o.camada(alvo, 5, dist * 0.10, 0.3, |t, d| {
            nevoa(t, chao - (alto * 0.20) as i32, (alto * 0.13) as i32, d, forca);
        });
    }
    visitas(alvo, &molde, chao, zona, hora, l.clima);
    match q.esp {
        Especial::Predios if l.epoca != Epoca::Hoje => {
            for c in 0..2 {
                let vel = 0.14 * (1.0 + c as f64 / 3.0);
                o.camada(alvo, 6 + c as u32, dist * vel, 0.4, |t, d| {
                    t.longe = [0.58f32, 0.36][c as usize];
                    quadros::antigos::horizonte(t, chao, alto, c, d, l);
                });
            }
        }
        Especial::Predios => {
            for c in 0..2 {
                let vel = 0.14 * (1.0 + c as f64 / 3.0);
                o.camada(alvo, 6 + c as u32, dist * vel, 5.0, |t, d| predios(t, chao, alto, c, d, l));
            }
        }
        Especial::Baia | Especial::Porto => {}
        _ if !serrana => {
            for f in 0..2 {
                let vel = 0.16 * (1.0 + f as f64 / 2.0);
                o.camada(alvo, 6 + f as u32, dist * vel, 0.4, |t, d| longinquo(t, chao, alto, f, d, q, l));
            }
        }
        _ => {}
    }
    match q.esp {
        Especial::Baia | Especial::Porto => {
            o.camada(alvo, 8, dist * 0.22, 0.12, |t, d| mar(t, chao, alto, d, q.esp == Especial::Porto, l));
        }
        Especial::Represa => o.camada(alvo, 8, dist * 0.20, 0.15, |t, d| {
            let margem = chao - (alto * 0.13) as i32;
            mata(t, margem, alto, 0, d, q, zona, l);
            mata(t, margem, alto, 1, d, q, zona, l);
            lago(t, margem, chao, d);
        }),
        Especial::Abismo => {
            for (f, vel) in [0.12, 0.24, 0.42].into_iter().enumerate() {
                o.camada(alvo, 8 + f as u32, dist * vel, 0.3, |t, d| nuvens_abaixo(t, chao, trilho, alto, f as i64, d));
            }
            o.camada(alvo, 12, dist, 5.0, |t, d| viaduto(t, trilho, d));
            return;
        }
        _ => {
            for f in 0..2 {
                let vel = 0.24 * (1.0 + f as f64 / 6.0);
                o.camada(alvo, 8 + f as u32, dist * vel, 5.0, |t, d| mata(t, chao, alto, f, d, q, zona, l));
            }
        }
    }
    let perto = dist * 0.62;
    // O chão se abre em perspectiva: junto da via, corre com o trem.
    let abre = |y: i32| f64::from((y - chao).clamp(0, trilho - chao)) / f64::from((trilho - chao).max(1));
    o.por_linha(alvo, 10, |y| dist * (0.62 + 0.38 * abre(y)), 5.0, |t, de| campo(t, chao, trilho, de, q, l, hora));
    let rua = l.vista.estrada();
    o.camada(alvo, 11, perto, 0.1, |t, d| {
        match q.esp {
            Especial::Rio => rio(t, chao, trilho, d),
            Especial::Arrozal => arrozal(t, chao, trilho, d),
            Especial::Mangue => lago(t, chao, trilho - 1, d),
            Especial::Lavoura(o) => lavoura(t, chao, trilho, d, o, l),
            _ => {}
        }
        // Árvores crescem com a janela, mas nunca passam muito do teto do trem na faixa.
        t.longe = 0.06;
        let arv = (chao * 5 / 9).clamp(14, 36);
        let colonial = matches!(l.vista, Vista::Minas | Vista::Praia | Vista::Mediterraneo) || zona == Zona::Litoral;
        let cx = Cx { l, dia: i64::from(l.var), colonial: colonial && l.vista != Vista::Pantano, q };
        quadros::pintar(t, chao + 1, d, arv, &cx);
        if rua {
            quadros::leito(t, chao + 2, d, l);
        }
    });
    if rua {
        quadros::estrada(alvo, &molde, chao + 2, perto, o.w, l);
    }
    if l.clima == Weather::Fog {
        o.camada(alvo, 13, dist * 0.2, 0.2, |t, d| {
            nevoa(t, chao - (alto * 0.25) as i32, (alto * 0.35) as i32, d, 0.55);
        });
    }
    o.camada(alvo, 12, dist, 0.1, |t, d| {
        via(t, trilho, d, q, l);
        quadros::beira(t, trilho, d, l.semente, rua);
        if l.vista.dupla() {
            t.longe = 0.0;
            t.r(0, trilho - 3, t.w, 1, 0xb9b4a4);
            t.r(0, trilho - 2, t.w, 1, 0x7a6e60);
        }
    });
}

/// Quanto o sol está baixo, de 0 a 1, sem nuvem na frente.
pub fn sol_baixo(hora: f32, clima: Weather) -> f32 {
    if clima != Weather::Clear {
        return 0.0;
    }
    let perto = |h: f32, larg: f32| (1.0 - (hora - h).abs() / larg).max(0.0);
    (perto(7.0, 1.3).max(perto(17.9, 1.7)) * 1.6).min(1.0)
}

/// De vez em quando passa alguém no céu: uma janela de dois minutos por visita.
fn visitas(alvo: &mut Fino, t: &Tela, chao: i32, zona: Zona, hora: f32, clima: Weather) {
    let vez = (t.t / 60.0) as i64;
    let r = hash(vez, 201);
    let k = (t.t / 60.0).fract();
    if matches!(clima, Weather::Rain | Weather::Thunderstorm | Weather::Snow) || t.escuro() || r % 5 == 4 {
        return;
    }
    let tela = f64::from(alvo.w + 80 * alvo.esc);
    let voa = ((1.0 - f64::from(k)) * tela) as i64 - i64::from(60 * alvo.esc);
    let y = chao / 5 + resto(r >> 8, (chao / 4).max(1)) + 3;
    alvo.peca(t, voa, 0, 96, chao, |t| {
        t.longe = 0.18;
        let x = 24;
        match (r >> 16) % 5 {
            0 if (6.0..18.5).contains(&hora) && chao > 40 && t.epoca == Epoca::Hoje => {
                // Balão de ar quente
                let y = y + ((t.t * 0.3).sin() * 3.0) as i32;
                let c = [0xc4573f, 0xe0a94c, 0x4c7a94][(r >> 20) as usize % 3];
                for yy in -7i32..=7 {
                    let meia = if yy > 3 { 7 - yy + 2 } else { ((49 - yy * yy) as f32).sqrt() as i32 };
                    for xx in -meia..=meia {
                        let gomo = (xx + 9) / 3 % 2 == 0;
                        t.p(x + xx, y + yy, if gomo { c } else { 0xf7efd3 });
                    }
                }
                t.r(x - 1, y + 10, 3, 2, 0x6e5040);
            }
            1 if t.epoca >= Epoca::Trinta => {
                // Avião pequeno, com rastro
                t.r(x, y, 7, 1, 0xf7efd3);
                t.p(x + 6, y - 1, 0xc4573f);
                t.r(x + 2, y + 1, 2, 1, 0x7a8a94);
                for i in 0..26 {
                    t.mistura(x + 8 + i, y, 0xffffff, 0.5 - i as f32 * 0.018);
                }
            }
            2 if zona == Zona::Litoral => {
                for i in 0..4i32 {
                    let bate = (t.t * 1.2 + i as f32).sin() > 0.5;
                    let (gx, gy) = (x + i * 13, y + (i * 5) % 7);
                    t.r(gx - 2, gy - i32::from(bate), 2, 1, 0xf7f7f0);
                    t.r(gx + 1, gy - i32::from(bate), 2, 1, 0x8a989c);
                    t.p(gx, gy, 0xf7f7f0);
                }
            }
            _ => {
                // Bando em V
                for i in 0..7i32 {
                    let (n, lado) = ((i + 1) / 2, if i % 2 == 0 { 1 } else { -1 });
                    let (bx, by) = (x + n * 6, y + n * lado * 2);
                    let bate = i32::from((t.t * 7.0 + i as f32).sin() > 0.0);
                    for (dx, dy) in [(-2, -bate), (-1, 0), (0, 0), (1, 0), (2, -bate)] {
                        t.p(bx + dx, by + dy, 0x3c4a54);
                    }
                }
            }
        }
    });
}

fn agua(t: &mut Tela, x: i32, y: i32, wx: i64, k: f32) {
    let c = mix(mix(tinge(0x6fb0bc, t.luz.amb), t.luz.ceu[1], 0.45), tinge(0x3a7c86, t.luz.amb), k);
    let q = hash((wx + (t.t * 2.0) as i64).div_euclid(5), i64::from(y) * 7 + (t.t * 0.8) as i64);
    t.cru(x, y, if q.is_multiple_of(11) { mix(c, t.luz.ceu[2], 0.6) } else { c });
}

/// Água parada, com o reflexo tremido do que está acima dela.
fn lago(t: &mut Tela, de: i32, ate: i32, d: i64) {
    for y in de.max(1)..ate.min(t.h) {
        let k = (y - de) as f32 / (ate - de).max(1) as f32;
        for x in 0..t.w {
            agua(t, x, y, d + i64::from(x), k);
            let espelho = de - 1 - (y - de) * 2;
            let treme = ((y as f32 * 1.7 + t.t * 1.5).sin() * 1.4) as i32;
            if espelho >= 0
                && k < 0.8
                && let Some(c) = t.le((x + treme).clamp(0, t.w - 1), espelho)
            {
                t.mistura(x, y, c, 0.45 * (1.0 - k));
            }
        }
    }
}

fn rio(t: &mut Tela, chao: i32, trilho: i32, d: i64) {
    let esp = ((trilho - chao) / 2).clamp(2, 6);
    for x in 0..t.w {
        let wx = d + i64::from(x);
        let y0 = chao + ((onda(wx, 70, 301) - 0.3) * (trilho - chao) as f32 * 0.6) as i32;
        for i in 0..esp {
            agua(t, x, y0 + i, wx, i as f32 / esp as f32);
        }
        if hash(wx.div_euclid(3), 303).is_multiple_of(17) {
            t.p(x, y0 + 1 + resto(hash(wx, 304), esp), 0xaab0a4);
        }
        t.p(x, y0 - 1, 0xd8cc98);
    }
}

/// Lavouras em talhões, com carreadores entre eles; cada cultura tem o seu porte.
fn lavoura(t: &mut Tela, chao: i32, trilho: i32, d: i64, qual: Lavra, l: Lugar) {
    t.longe = 0.0;
    const TALHAO: i64 = 170;
    let fileiras = ((trilho - chao) / 3).max(1);
    for f in 0..fileiras {
        let y = chao + 2 + f * 3;
        for x in 0..t.w {
            let wx = d + i64::from(x);
            let (talhao, dentro) = (wx.div_euclid(TALHAO), wx.rem_euclid(TALHAO));
            if dentro < 9 || hash(talhao, 821 + l.semente).is_multiple_of(4) {
                continue;
            }
            let r = hash(wx, 822 + i64::from(f));
            // Debaixo da neve sobra a palha da colheita
            if l.neve && qual != Lavra::Vinha {
                if r.is_multiple_of(3) {
                    t.r(x, y - 1 - resto(r >> 5, 2), 1, 2, 0xb8a47c);
                }
                continue;
            }
            let vento = i32::from((t.t * 1.4 + wx as f32 * 0.07).sin() > 0.5);
            match qual {
                Lavra::Cana => {
                    let h = 5 + resto(r, 4);
                    t.r(x, y - h, 1, h, if r >> 8 & 1 == 0 { 0x8cb84c } else { 0x6a9c48 });
                    if r >> 9 & 15 == 0 {
                        t.r(x + vento, y - h - 2, 1, 2, 0xe6dcc4);
                    }
                }
                Lavra::Trigo => {
                    let h = 3 + resto(r, 2);
                    t.r(x, y - h, 1, h, if r >> 8 & 1 == 0 { 0xd8b04c } else { 0xc4983c });
                    t.p(x + vento, y - h, 0xf0d47c);
                }
                Lavra::Milho if wx % 2 == 0 => {
                    let h = 6 + resto(r, 3);
                    t.r(x, y - h, 1, h, if r >> 8 & 1 == 0 { 0x6c9c48 } else { 0x588844 });
                    if r >> 9 & 7 == 0 {
                        t.r(x + 1, y - h / 2, 1, 2, 0xf0cc4c);
                    }
                    t.p(x, y - h - 1, 0xd8bc6c);
                }
                Lavra::Vinha if dentro % 3 != 2 => {
                    t.p(x, y - 1, 0x6e5644);
                    t.r(x, y - 4 + resto(r, 2), 1, 2, if r >> 8 & 1 == 0 { 0x7a9c4c } else { 0x5c8448 });
                    if r >> 9 & 7 == 0 {
                        t.p(x, y - 2, 0x6a3a68);
                    }
                }
                Lavra::Cafe if dentro % 7 < 5 => {
                    let h = [2, 4, 4, 3, 2][(dentro % 7) as usize];
                    t.r(x, y - h, 1, h, if dentro % 7 < 2 { 0x5c8c50 } else { 0x3f6c44 });
                    if r >> 9 & 7 == 0 {
                        t.p(x, y - h + 1, 0xc8402c);
                    }
                }
                Lavra::Tulipa if !l.neve => {
                    let cor = [0xd84c54, 0xf0c44c, 0xe88ab0, 0xf4f0ea, 0x9a5cac]
                        [(talhao + i64::from(f)).rem_euclid(5) as usize];
                    t.p(x, y, 0x6a9c4c);
                    if wx % 2 == 0 {
                        t.p(x, y - 1, cor);
                    }
                }
                _ => {}
            }
        }
    }
}

fn arrozal(t: &mut Tela, chao: i32, trilho: i32, d: i64) {
    for y in chao + 1..trilho - 1 {
        for x in 0..t.w {
            let wx = d + i64::from(x);
            let quadra = wx.div_euclid(54);
            if wx.rem_euclid(54) < 2 {
                continue;
            }
            // Quadras alagadas espelham o céu; as outras já brotaram.
            if hash(quadra, 311).is_multiple_of(2) {
                agua(t, x, y, wx, 0.2);
                if wx % 4 == 0 && y % 2 == 0 {
                    t.p(x, y, if t.neve { 0xb8a47c } else { 0x8fbf5c });
                }
            } else if (wx + i64::from(y)) % 3 != 0 && !t.neve {
                t.p(x, y, if y % 2 == 0 { 0xa9cc66 } else { 0x7fae58 });
            }
        }
    }
}

/// Mar de nuvens no vale, com copas de morro furando como ilhas.
fn nuvens_abaixo(t: &mut Tela, chao: i32, trilho: i32, alto: f32, fila: i64, ds: i64) {
    let sobe = [0.22f32, 0.10, -0.02][fila as usize];
    {
        let d = ds + (t.t * (1.0 + fila as f32)) as i64;
        t.longe = 0.25 - 0.10 * fila as f32;
        for c in ds.div_euclid(150) - 1..(ds + i64::from(t.w)).div_euclid(150) + 2 {
            let r = hash(c, 321 + fila);
            if r % 5 < 3 {
                let x = (c * 150 - ds) as i32 + resto(r >> 8, 60);
                for i in -16i32..=16 {
                    let h = (((256 - i * i) as f32).sqrt() * alto * 0.010) as i32;
                    let topo = chao - (alto * sobe) as i32 - h;
                    t.r(x + i, topo, 1, h + 4, if i < 3 { 0x558a62 } else { 0x3a6a54 });
                    t.p(x + i, topo - (r >> (i & 7) & 1) as i32, 0x4a7d5a);
                }
            }
        }
        let branco = mix(tinge(0xfbf8ee, t.luz.amb), t.luz.ceu[2], 0.30 - 0.12 * fila as f32);
        let sombra = mix(branco, tinge(0x7f9db4, t.luz.amb), 0.5);
        let sombra = mix(branco, sombra, 0.55);
        let meio = mix(branco, sombra, 0.5);
        for x in 0..t.w {
            let wx = d + i64::from(x);
            let gomo = (wx.rem_euclid(13) - 6) as f32 / 6.5;
            let bola = (1.0 - gomo * gomo).max(0.0).sqrt() * 2.6;
            let y = chao - (alto * sobe) as i32 - (onda(wx, 46, 331 + fila) * alto * 0.10 + bola) as i32;
            for yy in y..t.h.min(trilho + 20) {
                let k = yy - y;
                t.cru(
                    x,
                    yy,
                    if k < 2 {
                        branco
                    } else if k < 5 {
                        meio
                    } else {
                        sombra
                    },
                );
            }
        }
    }
}

/// Ponte de ferro: guarda-corpo, viga treliçada e o vazio embaixo.
fn viaduto(t: &mut Tela, trilho: i32, d: i64) {
    t.longe = 0.0;
    // A mesma ponte, com a tinta de cada tempo.
    let (ferro, claro) = match t.epoca {
        Epoca::Abertura => (0x3c444a, 0x66727a),
        Epoca::Trinta => (0x5c4038, 0x86604c),
        Epoca::Sessenta => (0x7a868a, 0xb4bec0),
        Epoca::Hoje => (0x8c4a3c, 0xb56a50),
    };
    for x in 0..t.w {
        let wx = d + i64::from(x);
        if wx.rem_euclid(12) == 0 {
            t.r(x, trilho - 6, 1, 6, ferro);
        }
        t.p(x, trilho - 6, claro);
        t.p(x, trilho - 3, ferro);
        t.p(x, trilho, 0xc9c4b4);
        t.p(x, trilho + 1, if wx.rem_euclid(6) < 3 { 0x6e5040 } else { 0x4c4a48 });
        t.r(x, trilho + 2, 1, 2, claro);
        let fundo = (t.h - trilho - 5).clamp(2, 10);
        let z = wx.rem_euclid(i64::from(fundo) * 2) as i32;
        let y = if z < fundo { z } else { fundo * 2 - 1 - z };
        t.r(x, trilho + 4 + y, 1, 2, ferro);
        t.p(x, trilho + 4 + fundo, claro);
    }
}

fn ceu(t: &mut Tela, chao: i32, l: Lugar, hora: f32, vista: i32) {
    let faixas = 15.0;
    for y in 0..t.h.min(chao + 1) {
        let mut quatro = [0; 4];
        for (x, cor) in quatro.iter_mut().enumerate() {
            // Poucas cores e pontilhado: céu de pixel art, sem degradê liso.
            let k = (y as f32 / chao as f32).min(1.0) * faixas;
            let limiar = BAYER[(y & 3) as usize][x];
            let k = (k.floor() + f32::from(u8::from(k.fract() > limiar))) / faixas;
            *cor = if k < 0.5 {
                mix(t.luz.ceu[0], t.luz.ceu[1], k * 2.0)
            } else {
                mix(t.luz.ceu[1], t.luz.ceu[2], k * 2.0 - 1.0)
            };
        }
        let ini = (y * t.w) as usize;
        for bloco in t.px[ini..ini + t.w as usize].chunks_mut(4) {
            for (p, c) in bloco.iter_mut().zip(quatro) {
                *p = c | 0xff00_0000;
            }
        }
    }
    let fechado = matches!(l.clima, Weather::Rain | Weather::Thunderstorm | Weather::Snow);
    if t.luz.noite > 0.4 && !fechado {
        for k in 0..i64::from(t.w * chao) / 170 {
            let r = hash(k, 77);
            let (x, y) = ((r % t.w as u64) as i32, resto(r >> 20, (chao * 3 / 4).max(1)));
            let pisca = (t.t * 1.5 + (r >> 40 & 15) as f32).sin() > -0.7;
            if pisca {
                t.mistura(x, y, 0xfdf3d6, t.luz.noite * if r & 3 == 0 { 0.9 } else { 0.45 });
            }
        }
    }
    if !fechado {
        // Sol e lua atravessam a faixa de ponta a ponta ao longo do dia.
        let dia = (6.0..19.3).contains(&hora);
        let k = if dia { (hora - 6.0) / 13.3 } else { (hora - 19.3).rem_euclid(24.0) / 10.7 };
        let r = (chao / 9).clamp(3, 8);
        let cx = (vista as f32 * (0.06 + 0.88 * k)) as i32;
        let cy = chao - r - ((k * std::f32::consts::PI).sin() * (chao - 2 * r - 3) as f32) as i32;
        let c = if dia { 0xfff0c0 } else { 0xf2efe0 };
        for y in -r * 3..=r * 3 {
            for x in -r * 3..=r * 3 {
                let d = ((x * x + y * y) as f32).sqrt();
                if d <= r as f32 + 0.3 {
                    let cratera = !dia && (x + 1) * (x + 1) + (y + 1) * (y + 1) < r * r / 5;
                    t.cru(cx + x, cy + y, if cratera { 0xcfd0cc } else { c });
                } else if d < r as f32 * 3.0 {
                    t.mistura(cx + x, cy + y, c, 0.26 * (1.0 - d / (r as f32 * 3.0)));
                }
            }
        }
    }
}

/// Nuvens baixas e compridas, de base reta.
fn nuvens(t: &mut Tela, chao: i32, l: Lugar, desl: i64) {
    let cheio = match l.clima {
        Weather::Clear => 45,
        Weather::Fog => 20,
        _ => 90,
    };
    let passo = 110;
    let claro = mix(tinge(0xfffaf0, t.luz.amb), t.luz.ceu[2], 0.15);
    let sombra = mix(claro, t.luz.ceu[1], 0.45);
    for c in desl.div_euclid(passo) - 1..(desl + i64::from(t.w)).div_euclid(passo) + 2 {
        let r = hash(c, 31);
        if r % 100 >= cheio {
            continue;
        }
        let x = (c * passo - desl) as i32 + (r >> 8 & 63) as i32;
        let y = chao / 8 + 3 + resto(r >> 16, (chao / 3).max(2));
        let larg = [16, 30, 44, 84][(r >> 24 & 3) as usize] + (r >> 26 & 15) as i32;
        for i in 0..larg {
            let borda = i.min(larg - i) as f32 / (larg as f32 / 2.0);
            let cresce = borda.sqrt()
                * (1.5 + (2.0 + (r >> 32 & 7) as f32) * onda(i64::from(i) + c * 99, 9, 5))
                * (chao as f32 / 60.0).clamp(0.7, 1.4);
            for j in 0..cresce as i32 {
                t.mistura(x + i, y - j, if j == 0 { sombra } else { claro }, 0.85);
            }
        }
    }
}

fn crista(x: i64, alto: f32, periodo: i64, semente: i64) -> i32 {
    // O terreno se estica e encolhe: maciços largos, depois agulhas, depois vales abertos.
    let xx = x + (onda(x, periodo * 5, semente + 5) * periodo as f32 * 4.0) as i64;
    let porte = 0.42 + 0.72 * onda(x, periodo * 4, semente + 6);
    let pico = 1.0 - (onda(xx, periodo, semente) * 2.0 - 1.0).abs();
    let v = pico * 0.62 + onda(xx, periodo / 3, semente + 1) * 0.26 + onda(x, periodo / 9 + 1, semente + 2) * 0.12;
    (alto * (0.18 + 0.82 * v * porte.min(1.0))) as i32
}

/// Uma cadeia de montanhas com encostas de luz e de sombra.
#[allow(clippy::too_many_arguments)]
fn serra(t: &mut Tela, chao: i32, alto: f32, d: i64, periodo: i64, semente: i64, cor: Rgb, longe: f32, feitio: Feitio) {
    t.longe = longe;
    let (claro, escuro) = (t.cor(mix(cor, 0xf2e2a8, 0.24)), t.cor(mix(cor, 0x18303c, 0.26)));
    let base = t.cor(cor);
    let ar = t.ar;
    let relevo = |x: i64| match feitio {
        Feitio::Mesa => chapada(x, alto, periodo, semente),
        _ => crista(x, alto, periodo, semente),
    };
    let camadas = [cor, mix(cor, 0xf0c890, 0.30), mix(cor, 0x7a3a34, 0.30)].map(|c| t.cor(c));
    let (neve, neve_sombra) = (t.cor(0xf6f9fb), t.cor(0xb8cad8));
    let topos: Vec<i32> = (-3..t.w + 3).map(|x| relevo(d + i64::from(x))).collect();
    for x in 0..t.w {
        let wx = d + i64::from(x);
        let i = x as usize;
        let (topo, sobe) = (topos[i + 3], topos[i + 6] - topos[i]);
        for y in 0..topo {
            let limiar = BAYER[(y & 3) as usize][(wx & 3) as usize];
            // O relevo da crista desce pela encosta e se desfaz no meio do caminho.
            let k = (sobe as f32 * 0.22 * (1.0 - y as f32 / topo as f32 * 0.7)).clamp(-1.0, 1.0);
            let c = if k > limiar {
                claro
            } else if -k > limiar {
                escuro
            } else {
                base
            };
            let altura = topo - y;
            let c = match feitio {
                Feitio::Mesa => mix(camadas[(altura / 3 + (altura / 7) * 2) as usize % 3], c, 0.35),
                // A neve desce mais nas dobras e se rasga na borda.
                Feitio::Nevado
                    if altura as f32 > alto * (0.40 + 0.22 * onda(wx, 9, semente + 7)) + (wx & 1) as f32 * 2.0 =>
                {
                    if -k > limiar { neve_sombra } else { neve }
                }
                _ => c,
            };
            // Quanto mais baixo, mais ar no caminho.
            let ar_k = (y as f32 / topo.max(1) as f32).powi(2) * 0.45;
            t.cru(x, chao - topo + y, mix(c, ar, ar_k));
        }
    }
}

/// Chapadas: topo reto, paredão e um pé de entulho.
fn chapada(x: i64, alto: f32, periodo: i64, semente: i64) -> i32 {
    let v = onda(x, periodo, semente);
    let porte = 0.55 + 0.45 * onda(x.div_euclid(periodo * 2) * 97, 5, semente + 3);
    let degrau = |de: f32, k: f32| ((v - de) / k).clamp(0.0, 1.0);
    let h = 0.10
        + 0.08 * onda(x, periodo / 4 + 1, semente + 1)
        + 0.16 * degrau(0.40, 0.18)
        + 0.62 * porte * degrau(0.56, 0.05);
    (alto * h) as i32
}

fn nevoa(t: &mut Tela, y: i32, esp: i32, d: i64, forca: f32) {
    let c = mix(t.ar, tinge(0xf6f6ee, t.luz.amb), 0.6);
    let d = d + (t.t * 1.6) as i64;
    for x in 0..t.w {
        let wx = d + i64::from(x);
        let e = esp as f32 * (0.25 + 1.1 * onda(wx, 58, 91));
        let cy = y as f32 + (onda(wx, 83, 92) - 0.5) * esp as f32;
        for yy in (cy - e) as i32..=(cy + e) as i32 {
            let k = 1.0 - ((yy as f32 - cy) / e.max(1.0)).abs();
            t.mistura(x, yy, c, forca * k.max(0.0));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn cachoeiras(t: &mut Tela, chao: i32, alto: f32, d: i64, periodo: i64, semente: i64, grande: bool) {
    let passo = if grande { 210 } else { 330 };
    for c in d.div_euclid(passo) - 1..(d + i64::from(t.w)).div_euclid(passo) + 2 {
        let wx = c * passo + (hash(c, 41) % 200) as i64;
        let x = (wx - d) as i32;
        let topo = chao - crista(wx, alto, periodo, semente) + if grande { 6 } else { 3 };
        for y in topo..chao {
            // Fios verticais de larguras próprias, que caem em ritmos diferentes.
            let larg = if grande { 4 + (y - topo) / 9 } else { 1 + (y - topo) / 9 };
            for i in 0..larg.min(if grande { 8 } else { 4 }) {
                let fio = hash(i64::from(i), c * 7 + 43);
                let desce = y - (t.t * (14.0 + (fio % 9) as f32)) as i32 + resto(fio >> 8, 19);
                let vivo = desce.rem_euclid(19) < 13;
                let cor = tinge(if vivo { 0xf6fbf6 } else { 0xd3e6e6 }, t.luz.amb);
                let borda = grande && (i == 0 || i == larg.min(8) - 1);
                t.mistura(x + i - larg.min(8) / 2, y, cor, if borda { 0.5 } else { 0.9 });
            }
        }
        if grande {
            for k in 0..14 {
                let s = (t.t * 0.8 + k as f32 * 1.7).sin();
                let (nx, ny) = (x - 12 + k * 2 + (s * 3.0) as i32, chao - (alto * 0.16) as i32 - (k * 5 % 7));
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)] {
                    t.mistura(nx + dx, ny + dy, 0xf6fbf6, 0.35);
                }
            }
        }
    }
}

/// Curitiba: prédios claros e recortados, atrás da mata, sem competir com o trem.
fn predios(t: &mut Tela, chao: i32, alto: f32, camada: i64, d: i64, l: Lugar) {
    let longe = [0.62f32, 0.40][camada as usize];
    {
        t.longe = longe;
        let passo = 17 + camada * 6;
        let d = d + camada * 40;
        for c in d.div_euclid(passo) - 1..(d + i64::from(t.w)).div_euclid(passo) + 2 {
            let r = hash(c, 51 + camada + l.semente * 10);
            // O centro se adensa e rareia em ondas.
            let centro = onda(c * passo, 260, 57);
            if r % 100 > 40 + (centro * 60.0) as u64 {
                continue;
            }
            let x = (c * passo - d) as i32 + (r >> 8 & 3) as i32;
            let lg = 9 + resto(r >> 12, 7);
            let teto = if camada == 0 { 0.80 } else { 0.62 };
            let h = (alto * (0.20 + (teto - 0.20) * centro * (0.45 + (r >> 20 & 127) as f32 / 230.0))) as i32;
            let cor = [0xd9d4c4, 0xb8c6c8, 0xcdb9a4, 0xa9bcb4][(r >> 30) as usize % 4];
            t.r(x, chao - h, lg, h, cor);
            t.r(x + lg - 3, chao - h, 3, h, mix(cor, 0x40586c, 0.35));
            if r >> 34 & 3 == 0 {
                t.r(x + lg / 2, chao - h - 4, 1, 4, 0x6a7a80);
            } else {
                t.r(x + 2, chao - h - 1, lg - 5, 1, mix(cor, 0x40586c, 0.35));
            }
            for jy in (chao - h + 2..chao - 2).step_by(3) {
                for jx in (x + 1..x + lg - 4).step_by(3) {
                    let q = hash(i64::from(jx - x) + c * 31, i64::from(chao - jy));
                    if t.luz.noite > 0.3 {
                        if q % 5 < 2 {
                            let c = mix(0xffcf70, t.ar, longe * 0.5);
                            t.cru(jx, jy, c);
                        }
                    } else {
                        t.p(jx, jy, mix(cor, 0x40586c, 0.45));
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn mata(t: &mut Tela, chao: i32, alto: f32, fila: i64, d: i64, q: &Receita, zona: Zona, l: Lugar) {
    let (cor, tam) = q.mata;
    t.longe = 0.20;
    // Copas em duas fileiras, do fundo para a frente.
    {
        let c0 = mix(cor, 0x2a5048, fila as f32 * 0.28);
        let passo = 6 + fila;
        let d = d + fila * 17;
        for c in d.div_euclid(passo) - 2..(d + i64::from(t.w)).div_euclid(passo) + 3 {
            let r = hash(c, 61 + fila);
            let x = (c * passo - d) as i32 + (r & 3) as i32;
            let morro = onda(c * passo, 120, 63 + fila) * (0.3 + 1.1 * onda(c * passo, 530, 65 + fila));
            let gigante = if r >> 20 & 31 == 0 { alto * 0.10 } else { 0.0 };
            let h = (alto * tam * (0.22 + 1.15 * morro) + gigante) as i32 - fila as i32 * 2;
            let raio = 2 + (r >> 6 & 3).min(2) as i32 + i32::from(gigante > 0.0);
            let tom = if q.outono {
                [0xc8642c, 0xe0a23c, 0xa8442c, 0xb88a3c, 0x8a8c48][(r >> 9) as usize % 5]
            } else {
                mix(c0, if r >> 9 & 1 == 0 { 0x8fae62 } else { 0x2f5c50 }, 0.22)
            };
            t.r(x - raio - 1, chao - h, raio * 2 + 5, h.max(0), mix(c0, 0x24443f, 0.35));
            if q.conifera && r >> 16 & 3 != 0 {
                t.abeto(x, chao - h + 4, (alto * 0.10) as i32 + 6 + (r >> 18 & 3) as i32, r >> 12);
            } else {
                t.copa(x, chao - h, raio, tom);
            }
            let flor = if l.var == 1 { 9 } else { 23 };
            // Araucárias furam a mata do planalto; ipês e quaresmeiras pontuam a serra.
            if fila == 0 && zona == Zona::Planalto && l.flora == Flora::Sul && r.is_multiple_of(11) {
                t.araucaria(x, chao - h + 2, (alto * 0.26) as i32 + 5, r >> 12);
            }
            let florida = zona != Zona::Planalto || matches!(l.vista, Vista::Cerrado | Vista::Minas);
            if fila == 1 && florida && l.flora != Flora::Temperada && r.is_multiple_of(flor) {
                t.copa(x, chao - h, raio, if r >> 14 & 1 == 0 { 0xe5bd4e } else { 0xa877b4 });
            }
        }
    }
}

fn mar(t: &mut Tela, chao: i32, alto: f32, d: i64, porto: bool, l: Lugar) {
    let topo = chao - (alto * 0.20) as i32 - 2;
    let (fundo, perto) = (mix(tinge(0x5fa3b4, t.luz.amb), t.ar, 0.45), tinge(0x3f8a9c, t.luz.amb));
    for y in topo..chao {
        let k = (y - topo) as f32 / (chao - topo).max(1) as f32;
        for x in 0..t.w {
            let wx = d + i64::from(x) + (t.t * 2.0) as i64;
            let c = mix(fundo, perto, (k * 4.0).floor() / 4.0);
            let q = hash(wx.div_euclid(5), i64::from(y) * 7 + (t.t * 0.8) as i64);
            t.cru(x, y, if q.is_multiple_of(13) { mix(c, t.luz.ceu[2], 0.6) } else { c });
        }
    }
    // Ilhas da baía
    t.longe = 0.42;
    for c in d.div_euclid(210) - 1..(d + i64::from(t.w)).div_euclid(210) + 2 {
        let r = hash(c, 71);
        let (x, larg) = ((c * 210 - d) as i32 + (r & 63) as i32, 40 + (r >> 8 & 31) as i32);
        for i in 0..larg {
            let k = (i as f32 / larg as f32 * std::f32::consts::PI).sin();
            let h = (k * alto * 0.13 + onda(i64::from(i) + c * 77, 5, 72) * 2.0 * k) as i32;
            t.r(x + i, topo + 1 - h, 1, h, if i * 2 < larg { 0x5f9468 } else { 0x467a60 });
        }
    }
    t.longe = 0.12;
    let passo = 150;
    for c in d.div_euclid(passo) - 1..(d + i64::from(t.w)).div_euclid(passo) + 2 {
        let r = hash(c, 73);
        let x = (c * passo - d) as i32 + (r >> 4 & 63) as i32;
        if l.epoca != Epoca::Hoje && r % 3 != 1 {
            quadros::antigos::navio(t, x, chao - 1, topo, alto, r, porto && r.is_multiple_of(3));
        } else if porto && r.is_multiple_of(3) {
            // Cargueiro atracado e guindastes
            let y = chao - 1;
            t.r(x, y - 5, 58, 5, 0x9c4438);
            t.r(x - 2, y - 7, 62, 2, 0x34485a);
            t.r(x + 46, y - 13, 9, 6, 0xf4ecd6);
            for k in 0..3 {
                t.janela(x + 47 + k * 3, y - 11, 1, 2, u64::from(k as u32));
            }
            for k in 0..7 {
                let cor = [0xd98a48, 0x4c7a94, 0x6d9459, 0xe0bd5c][(r >> (12 + k * 2)) as usize % 4];
                t.r(x + 2 + k * 6, y - 10, 5, 3, cor);
                if r >> k & 1 == 0 {
                    t.r(x + 2 + k * 6, y - 13, 5, 3, mix(cor, 0x34485a, 0.3));
                }
            }
            t.guindaste(x + 24, chao, (alto * 0.62) as i32);
        } else if r % 3 != 1 {
            t.barco(x, topo + 3 + resto(r >> 20, (chao - topo - 3).max(1)), r >> 8);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn campo(t: &mut Tela, chao: i32, trilho: i32, de: &[i64], q: &Receita, l: Lugar, hora: f32) {
    t.longe = 0.0;
    let (mut a, mut b) = q.campo;
    if matches!(l.mes, 6..=8) && l.zona() == Zona::Planalto && l.flora == Flora::Sul && (5.0..9.0).contains(&hora) {
        // Manhã de geada
        (a, b) = (mix(a, 0xf2f6f6, 0.62), mix(b, 0xe2ecee, 0.5));
    }
    let (claro, escuro) = (mix(a, 0xf6e7a0, 0.30), mix(b, 0x24443f, 0.32));
    let [a, b, claro, escuro] = [a, b, claro, escuro].map(|c| t.cor(c));
    for y in chao..t.h.min(trilho + 6) {
        let k = (y - chao) as f32 / (trilho - chao).max(1) as f32;
        for x in 0..t.w {
            // Manchas compridas no pasto; perto da via o chão corre junto com o trem.
            let wx = i64::from(x) + de[y as usize];
            let m = onda(wx, 26, 80 + i64::from(y / 2));
            let c = if m > 0.78 {
                claro
            } else if m < 0.2 {
                escuro
            } else if k > 0.5 {
                b
            } else {
                a
            };
            t.cru(x, y, c);
            if l.var == 1 && !l.neve {
                let q = hash(wx, i64::from(y) + 340);
                if q.is_multiple_of(19) {
                    t.p(x, y, [0xf2d05c, 0xf4ecf0, 0xd98fb0, 0xc070b0][(q >> 8) as usize % 4]);
                }
            }
        }
    }
}

/// Morros lavrados e povoados ao longe, entre a serra e a mata.
fn longinquo(t: &mut Tela, chao: i32, alto: f32, fila: i64, d: i64, q: &Receita, l: Lugar) {
    let longe = [0.50f32, 0.36][fila as usize];
    {
        t.longe = longe;
        let sem = 351 + l.semente * 3 + fila;
        let topo = |x: i64| (alto * (0.14 + 0.05 * (1 - fila) as f32) + alto * 0.24 * onda(x, 190, sem) + 1.0) as i32;
        for x in 0..t.w {
            let wx = d + i64::from(x);
            let h = topo(wx);
            // Talhões de cores diferentes, com cerca viva na divisa
            let talhao = wx + (onda(wx, 70, sem + 9) * 60.0) as i64;
            let r = hash(talhao.div_euclid(47), sem + 20);
            let c = mix([0xa9bc62, 0x7fa45c, 0xd0b868, 0x628f58, 0xb98a5c, 0x8fae62][(r % 6) as usize], q.mata.0, 0.4);
            let c =
                if l.vista.seco() { mix(c, q.campo.0, if l.vista == Vista::Deserto { 0.92 } else { 0.6 }) } else { c };
            // Antes das roças, a mata cobria os morros.
            let c = match l.epoca {
                Epoca::Abertura => mix(c, mix(q.mata.0, 0x2f5c50, 0.25), 0.78),
                Epoca::Trinta => mix(c, q.mata.0, 0.3),
                _ => c,
            };
            let c = if t.neve { mix(c, 0xeef4f8, 0.75) } else { c };
            let c = if talhao.rem_euclid(47) < 2 { mix(q.mata.0, 0x24443f, 0.3) } else { c };
            t.r(x, chao - h, 1, h, c);
            t.p(x, chao - h, mix(c, 0xf6e7a0, 0.35));
        }
        if l.epoca == Epoca::Abertura {
            // Copa fechada até o alto do morro
            for c in d.div_euclid(5) - 1..(d + i64::from(t.w)).div_euclid(5) + 2 {
                let r = hash(c, sem + 40);
                let (x, h) = ((c * 5 - d) as i32, topo(c * 5));
                let verde = mix(q.mata.0, if r & 1 == 0 { 0x8fae62 } else { 0x2f5c50 }, 0.3);
                t.copa(x, chao - h, 2 + (r >> 4 & 1) as i32, verde);
                t.copa(x + 2, chao - h * 2 / 3 + (r >> 8 & 3) as i32, 2, mix(verde, 0x24443f, 0.15));
            }
        }
        for c in d.div_euclid(155) - 1..(d + i64::from(t.w)).div_euclid(155) + 1 {
            let r = hash(c, sem + 30);
            let wx = c * 155 + (r & 127) as i64;
            let (x, y) = ((wx - d) as i32, chao - topo(wx) + 1);
            let g = (alto * 0.16) as i32;
            match (r >> 8) % 8 {
                0 | 1 | 3 if l.epoca == Epoca::Abertura && r >> 12 & 3 != 0 => {}
                0 => {
                    for i in 0..5 {
                        t.casa(x + i * 14, y + i % 2, r >> (i * 5), false);
                    }
                }
                1 => t.igreja(x, y, 7 + g / 2),
                2 if t.epoca < Epoca::Hoje => {}
                2 => {
                    // Antena no alto do morro
                    t.r(x, y - g * 2, 1, g * 2, 0xc4573f);
                    t.r(x - 1, y - g, 3, 1, 0xf0ece0);
                    if t.escuro() && (t.t * 2.0).sin() > 0.0 {
                        t.cru(x, y - g * 2, 0xff5040);
                    }
                }
                3 => {
                    for i in 0..9 {
                        t.copa(x + i * 4, y - 1, 2, q.mata.0);
                    }
                }
                4 if l.zona() == Zona::Planalto => {
                    for i in 0..4 {
                        t.araucaria(x + i * 12, y, 8 + g / 2 + i % 2 * 3, r >> i);
                    }
                }
                5 if !l.vista.seco() => t.arvore(x, y, 7 + g, q.mata.0, r),
                _ => {}
            }
        }
    }
}

/// Uma peça solta de cenário.
#[allow(clippy::too_many_lines)]
pub(crate) fn item(t: &mut Tela, item: Item, x: i32, base: i32, h: i32, k: u64, q: &Receita) {
    use Item::*;
    let folha = mix(q.mata.0, 0x5f9858, 0.5);
    // O que ainda não tinha sido inventado, ou ainda não tinha chegado ali.
    let item = match item {
        Outdoor | CaixaDagua | Barraca if t.epoca < Epoca::Sessenta => Moita,
        Moinho | Galpao if t.epoca.lamparina() => Arvore,
        _ => item,
    };
    {
        match item {
            Araucaria => t.araucaria(x, base, h, k),
            Pinhal => {
                t.araucaria(x + 24, base - 1, h * 3 / 5, k >> 5);
                t.araucaria(x, base, h, k);
                t.araucaria(x + 13, base + 1, h * 3 / 4, k >> 2);
            }
            Ipe | Quaresmeira if t.neve => t.araucaria(x, base, h, k),
            // No norte não há ipê: são cerejeiras, floridas só na primavera.
            Ipe | Quaresmeira if t.flora == Flora::Temperada => {
                let flor = if k & 3 == 0 { 0xf4e4ea } else { 0xeab4c8 };
                t.arvore(x, base, h * 3 / 4, if q.primavera { flor } else { folha }, k);
            }
            Ipe => t.arvore(x, base, h * 3 / 4, if k & 3 == 0 { 0xd98fb0 } else { 0xe5bd4e }, k),
            Quaresmeira => t.arvore(x, base, h * 3 / 4, 0xa877b4, k),
            Arvore => t.arvore(x, base, h, folha, k),
            Palmeira => t.palmeira(x, base, h, k),
            Coqueiral => {
                t.palmeira(x, base, h, 0);
                t.palmeira(x + 8, base + 1, h * 3 / 4, 1);
                t.palmeira(x + 19, base, h * 7 / 8, k);
            }
            Bananeira => {
                for i in 0..4 {
                    t.bananeira(x + i * 8, base + (i & 1), 8 + (k >> i & 3) as i32);
                }
            }
            Bambu => t.bambu(x, base, h, k),
            Mangue => t.mangue(x, base + 2, h * 2 / 3, k),
            Moita => {
                t.copa(x, base - 1, 2, folha);
                t.copa(x + 4, base, 1, folha);
            }
            Pedra => {
                t.copa(x, base - 1, 3, 0x8f958e);
                t.copa(x + 6, base, 2, 0x7d867f);
                t.r(x - 3, base + 1, 13, 2, mix(q.campo.1, 0x24443f, 0.2));
            }
            Vacas => {
                t.vaca(x, base + 1, k);
                t.vaca(x + 14, base + 2, k >> 1);
            }
            Cavalo => t.cavalo(x, base + 1, k),
            Capivaras => {
                for i in 0..3 {
                    let m = i32::from(i == 2);
                    let y = base + 1 + (i & 1);
                    t.r(x + i * 9, y - 3 + m, 6 - m, 3 - m, 0x94694a);
                    t.r(x + i * 9 + 5 - m, y - 4 + m, 3 - m, 2, 0xa87a56);
                    t.p(x + i * 9, y, 0x5a4034);
                    t.p(x + i * 9 + 4 - m, y, 0x5a4034);
                }
            }
            Guaras => {
                // Guarás: o vermelho que voltou ao litoral do Paraná
                for i in 0..4i32 {
                    let gx = x + i * 7;
                    let come = (t.t * 0.7 + i as f32 * 2.1).sin() > 0.3;
                    t.r(gx, base - 4, 4, 2, 0xe0452f);
                    t.p(gx + 1, base - 2, 0x3c3434);
                    t.p(gx + 1, base - 1, 0x3c3434);
                    if come {
                        t.r(gx + 4, base - 3, 1, 3, 0xe0452f);
                    } else {
                        t.r(gx + 4, base - 6, 1, 3, 0xe0452f);
                        t.r(gx + 5, base - 6, 2, 1, 0x3c3434);
                    }
                }
            }
            Feno => {
                for i in 0..3 {
                    t.copa(x + i * 11, base - 2 + (i & 1), 3, 0xd9b45c);
                }
            }
            Horta => {
                for i in 0..5 {
                    t.r(x + i * 6, base - 1, 4, 4, 0x7a5a44);
                    t.r(x + i * 6 + (i & 1), base - 2, 3, 2, if k >> i & 1 == 0 { 0x7fb45c } else { 0x5a9a58 });
                }
                // Espantalho
                t.r(x + 33, base - 7, 1, 8, 0x6e5040);
                t.r(x + 30, base - 5, 7, 1, 0xc4573f);
                t.r(x + 32, base - 9, 3, 2, 0xe6c988);
            }
            Moinho => t.moinho(x, base, h),
            Cerca => {
                for i in 0..6 {
                    t.r(x + i * 6, base - 3, 1, 4, 0xe9dfc8);
                }
                t.r(x, base - 2, 31, 1, 0xe9dfc8);
            }
            Galpao => {
                t.r(x, base - 8, 24, 8, 0xa8553f);
                t.r(x + 19, base - 8, 5, 8, 0x86443a);
                for i in 0..4 {
                    t.r(x - 1 + i * 2, base - 9 - i, 26 - i * 4, 1, 0xc9c6bc);
                }
                t.r(x + 7, base - 6, 7, 6, 0x5a3a34);
                t.r(x + 7, base - 6, 7, 1, 0xf4ecd6);
            }
            CaixaDagua => {
                for dx in [0, 7] {
                    t.r(x + dx, base - h * 2 / 3, 1, h * 2 / 3, 0x6a7a80);
                }
                t.r(x - 1, base - h, 10, h / 3, 0xb9c8ca);
                t.r(x + 6, base - h, 3, h / 3, 0x8fa2a8);
                t.r(x, base - h - 1, 8, 1, 0x7a8a90);
            }
            Barraca => {
                let c = [0xe0a94c, 0xc4573f, 0x4c8a94][k as usize % 3];
                for i in 0..6 {
                    t.r(x + 5 - i, base - 6 + i, 1 + i * 2, 1, if i == 5 { mix(c, 0x20303c, 0.3) } else { c });
                }
                t.r(x + 5, base - 3, 1, 3, 0x3c3a40);
                t.p(x + 15, base - 1, 0xe0702f);
                t.r(x + 14, base, 3, 1, 0x5a4034);
                t.brilho(x + 15, base - 1, 9, 0.6);
            }
            Canoa => {
                t.r(x, base, 14, 1, 0x9c5a3c);
                t.r(x + 1, base + 1, 12, 1, 0x6e3e30);
                t.p(x - 1, base - 1, 0x9c5a3c);
                t.p(x + 14, base - 1, 0x9c5a3c);
            }
            Buriti => {
                t.buriti(x, base, h);
                t.buriti(x + 9, base + 1, h * 3 / 4);
                t.buriti(x + 15, base, h * 7 / 8);
            }
            Cupim => {
                for (dx, a) in [(0, 6), (11, 4), (19, 5)] {
                    for i in 0..a {
                        t.r(x + dx - i / 2, base - a + i, 2 + i / 2, 1, if i < 2 { 0xc88a5c } else { 0xa86c48 });
                    }
                }
            }
            Mandacaru => t.cacto(x, base, h * 2 / 3, k, 4),
            Saguaro => t.cacto(x, base, h * 3 / 4, k, 2),
            Castanheira => t.castanheira(x, base, h, k),
            Tuiuius => {
                for i in 0..2i32 {
                    let (gx, y) = (x + i * 13, base + i);
                    let pesca = (t.t * 0.6 + i as f32 * 2.4).sin() > 0.4;
                    t.r(gx, y - 7, 5, 3, 0xf6f4ec);
                    t.r(gx + 1, y - 4, 1, 4, 0x2c2c30);
                    t.r(gx + 3, y - 4, 1, 4, 0x2c2c30);
                    if pesca {
                        t.r(gx + 5, y - 6, 1, 3, 0xc8402c);
                        t.r(gx + 6, y - 4, 1, 3, 0x2c2c30);
                    } else {
                        t.r(gx + 5, y - 10, 1, 3, 0xc8402c);
                        t.r(gx + 5, y - 12, 2, 2, 0x2c2c30);
                        t.r(gx + 7, y - 11, 2, 1, 0x2c2c30);
                    }
                }
            }
            Jacares => {
                for i in 0..2 {
                    let y = base + 1 + i;
                    t.r(x + i * 17, y - 1, 9, 1, 0x5a6a44);
                    t.r(x + i * 17 + 9, y, 4, 1, 0x4a5a3c);
                    t.p(x + i * 17 + 1, y - 2, 0x7a8a54);
                    for z in 0..4 {
                        t.p(x + i * 17 + 3 + z * 2, y - 2, 0x3f4e34);
                    }
                }
            }
            Abetos => {
                t.abeto(x + 20, base - 1, h * 3 / 5, k >> 5);
                t.abeto(x, base, h, k);
                t.abeto(x + 11, base + 1, h * 3 / 4, k >> 2);
            }
            Cipreste => {
                t.cipreste(x, base, h);
                t.cipreste(x + 9, base + 1, h * 4 / 5);
                t.cipreste(x + 17, base, h * 2 / 3);
            }
            Oliveira => {
                t.oliveira(x, base, h * 2 / 3);
                t.oliveira(x + 17, base + 1, h * 3 / 5);
            }
            Betulas => {
                for i in 0..4 {
                    t.betula(x + i * 6, base + (i & 1), h * (4 - i % 2) / 5, k >> i);
                }
            }
            Sequoia => t.sequoia(x, base, h, k),
            Ovelhas => {
                for i in 0..4 {
                    let (gx, y) = (x + i * 9 + (k >> i & 3) as i32, base + 1 + (i & 1));
                    t.r(gx, y - 4, 5, 3, 0xf2ede0);
                    t.r(gx + 1, y - 5, 3, 1, 0xfaf6ec);
                    t.r(gx + 5, y - 4, 1, 2, 0x3c3438);
                    t.p(gx + 1, y - 1, 0x3c3438);
                    t.p(gx + 4, y - 1, 0x3c3438);
                }
            }
            Bisoes => {
                for i in 0..2 {
                    let (gx, y) = (x + i * 15, base + 1 + i);
                    t.r(gx, y - 5, 8, 4, 0x6e4c38);
                    t.r(gx + 4, y - 7, 4, 3, 0x583a2c);
                    t.r(gx + 8, y - 5, 2, 3, 0x40291f);
                    t.p(gx + 9, y - 6, 0xe6dcc4);
                    t.p(gx + 1, y - 1, 0x40291f);
                    t.p(gx + 6, y - 1, 0x40291f);
                }
            }
            MoinhoDeVento => t.moinho_de_vento(x + 8, base, h.min(24), k),
            CasaVermelha => {
                t.r(x, base - 8, 18, 8, 0xb0463a);
                t.r(x + 14, base - 8, 4, 8, 0x8a3830);
                for i in 0..5 {
                    t.r(x - 1 + i * 2, base - 9 - i, 20 - i * 4, 1, if t.neve { 0xf4f8fa } else { 0x4c5a64 });
                }
                for i in [2, 11] {
                    t.r(x + i - 1, base - 7, 5, 5, 0xf6f2e6);
                    t.janela(x + i, base - 6, 3, 3, k + i as u64);
                }
                t.r(x + 7, base - 5, 3, 5, 0xf6f2e6);
            }
            Outdoor => {
                t.r(x + 3, base - 6, 1, 6, 0x6a5446);
                t.r(x + 15, base - 6, 1, 6, 0x6a5446);
                t.r(x, base - 14, 19, 9, 0xf4ecd6);
                t.r(x + 1, base - 13, 17, 7, [0xc4573f, 0x3f7f8c, 0xd9a03c][k as usize % 3]);
                t.r(x + 3, base - 11, 8, 1, 0xf7efd3);
                t.r(x + 3, base - 9, 5, 1, 0xf7efd3);
                t.copa(x + 14, base - 10, 1, 0xf7efd3);
            }
        }
    }
}

/// Postes de telégrafo, lastro, dormentes e o mato rente à via.
fn via(t: &mut Tela, trilho: i32, d: i64, q: &Receita, l: Lugar) {
    t.longe = 0.0;
    let passo = 128;
    let alto = (trilho * 2 / 3).clamp(18, 34);
    let fio = t.cor(0x3c4a4c);
    for c in d.div_euclid(passo) - 1..(d + i64::from(t.w)).div_euclid(passo) + 2 {
        let x = (c * passo - d) as i32;
        t.r(x, trilho - alto, 1, alto, 0x6a5446);
        t.r(x - 3, trilho - alto + 2, 7, 1, 0x6a5446);
        if matches!(l.epoca, Epoca::Trinta | Epoca::Sessenta) {
            // O telégrafo ganhou companhia
            t.r(x - 4, trilho - alto + 5, 9, 1, 0x6a5446);
            for k in [-4, -2, 2, 4] {
                t.p(x + k, trilho - alto + 4, 0xd8e4e0);
            }
        }
        for i in 0..passo as i32 {
            let k = i as f32 / passo as f32;
            let cai = (4.0 * k * (1.0 - k) * 5.0) as i32;
            t.mistura(x + i, trilho - alto + 1 + cai, fio, 0.45);
        }
    }
    if l.epoca == Epoca::Sessenta
        && matches!(l.vista, Vista::Metropole | Vista::Planalto | Vista::Pinhais | Vista::Serra)
    {
        // De 1953 a cerca de 1970 a linha foi elétrica de Curitiba a Banhado
        let topo = trilho - alto - 3;
        t.r(0, topo + 5, t.w, 1, 0x3c4a4c);
        for x in 0..t.w {
            let k = (d + i64::from(x)).rem_euclid(64) as f32 / 64.0;
            t.mistura(x, topo + 1 + (4.0 * k * (1.0 - k) * 3.0) as i32, fio, 0.7);
        }
        for c in d.div_euclid(64)..=(d + i64::from(t.w)).div_euclid(64) {
            let x = (c * 64 - d) as i32;
            t.r(x, topo - 2, 1, trilho - topo + 2, 0x7a868a);
            t.r(x, topo, 8, 1, 0x7a868a);
            t.p(x + 2, topo + 2, 0x7a868a);
            t.p(x + 4, topo + 3, 0x7a868a);
        }
    }
    let seco = l.vista.seco() || l.neve;
    let mato = mix(q.campo.1, 0x3a6a48, if seco { 0.08 } else { 0.4 });
    t.r(0, trilho - 1, t.w, 1, 0x8c8270);
    t.r(0, trilho, t.w, 1, 0xc9c4b4);
    t.r(0, trilho + 1, t.w, 1, 0x4c4a48);
    t.r(0, trilho + 2, t.w, 2, 0x9a8e78);
    for x in 0..t.w {
        let wx = d + i64::from(x);
        if wx.rem_euclid(6) < 3 {
            t.r(x, trilho + 1, 1, 2, 0x6e5040);
        }
        let q = hash(wx, 95);
        if q.is_multiple_of(5) {
            t.p(x, trilho + 2 + (q >> 8 & 1) as i32, 0xb9ad94);
        }
        let folha = resto(q >> 12, 3);
        let c = if q & 1 == 0 { mato } else { mix(mato, 0xe8d98c, 0.25) };
        t.r(x, trilho + 5 - folha.min(1), 1, t.h, c);
        if l.var == 1 && !l.neve && q.is_multiple_of(23) {
            t.p(x, trilho + 5, [0xf2d05c, 0xf4ecf0, 0xd98fb0][(q >> 16) as usize % 3]);
        }
        if t.h - trilho > 10 {
            // No painel sobra chão na frente: o mato escurece rumo à câmera.
            t.r(
                x,
                trilho + 9 - folha,
                1,
                t.h,
                mix(mato, if seco { 0x6e5a4c } else { 0x24443f }, if l.neve { 0.12 } else { 0.4 }),
            );
        }
    }
}

/// Sorteio em `0..n`; converter antes de dividir daria números negativos.
pub(crate) fn resto(r: u64, n: i32) -> i32 {
    (r % n.max(1) as u64) as i32
}

pub fn chuva(t: &mut Tela, forte: bool) {
    t.longe = 0.0;
    for i in 0..t.w * t.h / if forte { 170 } else { 330 } {
        let r = hash(i64::from(i), 781);
        let v = 70.0 + (r >> 40 & 31) as f32;
        let y = (resto(r, t.h + 12) + (t.t * v) as i32).rem_euclid(t.h + 12) - 6;
        let x = (resto(r >> 20, t.w) - (t.t * v * 0.4) as i32).rem_euclid(t.w);
        for k in 0..4 {
            t.mistura(x - k / 2, y + k, 0xe0eef0, 0.38);
        }
    }
}

/// Flocos lentos, de três tamanhos de pressa.
pub fn nevando(t: &mut Tela) {
    t.longe = 0.0;
    for i in 0..t.w * t.h / 150 {
        let r = hash(i64::from(i), 783);
        let v = 7.0 + (r >> 40 & 7) as f32;
        let y = (resto(r, t.h) + (t.t * v) as i32).rem_euclid(t.h);
        let balanca = ((t.t * 0.9 + (r >> 30 & 7) as f32).sin() * 3.0) as i32;
        let x = (resto(r >> 20, t.w) - (t.t * v * 0.5) as i32 + balanca).rem_euclid(t.w);
        t.mistura(x, y, 0xffffff, if r >> 44 & 1 == 0 { 0.9 } else { 0.55 });
    }
}
