//! Vagões e o quebra-cabeça da composição: a posição decide quanto cada um rende.
use crate::historias::Quem;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Tipo {
    Passageiros,
    Restaurante,
    Dormitorio,
    Panoramico,
    Correio,
    Cargueiro,
    Tanque,
    Gondola,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Especie {
    Gente,
    Turistas,
    Noturnos,
    Malote,
    Caixas,
    Liquido,
    Granel,
}

pub struct Ficha {
    pub tipo: Tipo,
    pub nome: &'static str,
    pub regra: &'static str,
    pub leva: &'static str,
    pub preco: u32,
}

pub static FICHAS: [Ficha; 8] = [
    Ficha {
        tipo: Tipo::Passageiros,
        nome: "Passageiros",
        regra: "Ganha com restaurante ao lado; perde com carga ao lado.",
        leva: "gente",
        preco: 40,
    },
    Ficha {
        tipo: Tipo::Restaurante,
        nome: "Restaurante",
        regra: "+2 para cada vagão de gente vizinho.",
        leva: "ninguém",
        preco: 60,
    },
    Ficha {
        tipo: Tipo::Dormitorio,
        nome: "Dormitório",
        regra: "+1 por vagão entre ele e a locomotiva, até 3.",
        leva: "gente",
        preco: 110,
    },
    Ficha {
        tipo: Tipo::Panoramico,
        nome: "Panorâmico",
        regra: "+2 sem carga ao lado. Na serra, +1.",
        leva: "gente",
        preco: 90,
    },
    Ficha { tipo: Tipo::Correio, nome: "Correio", regra: "+3 colado na locomotiva.", leva: "malotes", preco: 60 },
    Ficha {
        tipo: Tipo::Cargueiro,
        nome: "Cargueiro",
        regra: "+1 para cada vagão de carga vizinho.",
        leva: "caixas",
        preco: 40,
    },
    Ficha {
        tipo: Tipo::Tanque,
        nome: "Tanque",
        regra: "+3 na cauda; -3 colado na locomotiva.",
        leva: "líquidos",
        preco: 80,
    },
    Ficha { tipo: Tipo::Gondola, nome: "Gôndola", regra: "+2 para cada gôndola vizinha.", leva: "granel", preco: 50 },
];

impl Tipo {
    pub fn ficha(self) -> &'static Ficha {
        &FICHAS[self as usize]
    }
    pub fn gente(self) -> bool {
        matches!(self, Self::Passageiros | Self::Dormitorio | Self::Panoramico)
    }
    pub fn carga(self) -> bool {
        !self.gente() && self != Self::Restaurante
    }
    pub fn aceita(self, e: Especie) -> bool {
        match e {
            Especie::Gente | Especie::Turistas | Especie::Noturnos => self.gente(),
            Especie::Malote => self == Self::Correio,
            Especie::Caixas => self == Self::Cargueiro,
            Especie::Liquido => self == Self::Tanque,
            Especie::Granel => self == Self::Gondola,
        }
    }
}

impl Especie {
    pub fn gente(self) -> bool {
        matches!(self, Self::Gente | Self::Turistas | Self::Noturnos)
    }
    /// Vagão que este grupo prefere, com o bônus que ele traz.
    pub fn prefere(self) -> Option<Tipo> {
        match self {
            Self::Turistas => Some(Tipo::Panoramico),
            Self::Noturnos => Some(Tipo::Dormitorio),
            _ => None,
        }
    }
    pub fn vagao(self) -> &'static str {
        match self {
            Self::Gente => "gente",
            Self::Turistas => "panorâmico",
            Self::Noturnos => "dormitório",
            Self::Malote => "correio",
            Self::Caixas => "cargueiro",
            Self::Liquido => "tanque",
            Self::Granel => "gôndola",
        }
    }
}

/// Um grupo ou lote a bordo. Ocupa um vagão até o destino.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lote {
    pub especie: Especie,
    pub nome: String,
    pub quantos: u32,
    pub destino: usize,
    pub base: f32,
    pub km: f32,
    /// Já ganho, trecho a trecho, com a nota que o vagão tinha em cada um.
    pub ganho: f32,
    pub quem: Option<Quem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Carro {
    pub tipo: Tipo,
    pub lote: Option<Lote>,
}

impl Carro {
    pub fn novo(tipo: Tipo) -> Self {
        Self { tipo, lote: None }
    }
}

/// Pontos da posição `i` e o motivo de cada um. `trem[0]` é a cauda; o último engata na máquina.
pub fn nota(trem: &[Carro], i: usize, serra: bool) -> (i32, Vec<(&'static str, i32)>) {
    let Some(c) = trem.get(i) else {
        return (0, Vec::new());
    };
    let viz: Vec<Tipo> =
        [i.checked_sub(1), Some(i + 1)].into_iter().flatten().filter_map(|k| trem.get(k).map(|c| c.tipo)).collect();
    let conta = |f: &dyn Fn(Tipo) -> bool| viz.iter().filter(|t| f(**t)).count() as i32;
    let cargas = conta(&Tipo::carga);
    let frente = trem.len() - 1 - i;
    let mut m: Vec<(&'static str, i32)> = Vec::new();
    if c.tipo.gente() {
        m.push(("restaurante ao lado", 2 * conta(&|t| t == Tipo::Restaurante)));
        m.push(("carga ao lado", -cargas));
        if let Some(l) = &c.lote
            && l.especie.prefere() == Some(c.tipo)
        {
            m.push(("vagão preferido", 2));
        }
    }
    match c.tipo {
        Tipo::Dormitorio => m.push(("longe da locomotiva", frente.min(3) as i32)),
        Tipo::Panoramico => {
            m.push(("vista livre", if cargas == 0 { 2 } else { 0 }));
            m.push(("trecho de serra", i32::from(serra)));
        }
        Tipo::Correio => m.push(("colado na locomotiva", if frente == 0 { 3 } else { 0 })),
        Tipo::Cargueiro => m.push(("carga ao lado", cargas)),
        Tipo::Tanque => {
            m.push(("na cauda", if i == 0 && trem.len() > 1 { 3 } else { 0 }));
            m.push(("colado na locomotiva", if frente == 0 { -3 } else { 0 }));
        }
        Tipo::Gondola => m.push(("gôndola ao lado", 2 * conta(&|t| t == Tipo::Gondola))),
        _ => {}
    }
    m.retain(|x| x.1 != 0);
    (m.iter().map(|x| x.1).sum(), m)
}

/// Cada ponto vale 20%; o pior vagão ainda rende 40%.
pub fn fator(pontos: i32) -> f32 {
    (1.0 + 0.2 * pontos as f32).max(0.4)
}

pub fn total(trem: &[Carro]) -> i32 {
    (0..trem.len()).map(|i| nota(trem, i, false).0).sum()
}
