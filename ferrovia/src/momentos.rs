//! Coisas raras que passam pela janela. Ninguém avisa: ou se vê, ou se lê depois no bilhete.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Momento {
    Cachorro,
    Temporal,
    ArcoIris,
    Botos,
    Guaras,
    Cadente,
    Vagalumes,
}

pub const MOMENTOS: [Momento; 7] = [
    Momento::Cachorro,
    Momento::Temporal,
    Momento::ArcoIris,
    Momento::Botos,
    Momento::Guaras,
    Momento::Cadente,
    Momento::Vagalumes,
];

impl Momento {
    pub fn texto(self) -> &'static str {
        match self {
            Self::Cachorro => "Um cachorro correu ao lado do trem.",
            Self::Temporal => "Um temporal desabou sobre a linha.",
            Self::ArcoIris => "Saiu um arco-íris depois da chuva.",
            Self::Botos => "Três botos saltaram na baía.",
            Self::Guaras => "Uma revoada de guarás cruzou o céu.",
            Self::Cadente => "Choveram estrelas cadentes.",
            Self::Vagalumes => "A mata se encheu de vaga-lumes.",
        }
    }
    /// Segundos em cena.
    pub fn dura(self) -> f32 {
        match self {
            Self::Cachorro => 17.0,
            Self::Temporal => 80.0,
            Self::ArcoIris => 60.0,
            Self::Botos => 24.0,
            Self::Guaras => 20.0,
            Self::Cadente => 16.0,
            Self::Vagalumes => 50.0,
        }
    }
    /// Onde e quando faz sentido. O arco-íris só vem depois do temporal.
    pub fn cabe(self, trecho: usize, noite: bool) -> bool {
        match self {
            Self::Cachorro => !noite && !matches!(trecho, 5 | 6 | 11),
            Self::Temporal => true,
            Self::ArcoIris => false,
            Self::Botos => !noite && trecho == 12,
            Self::Guaras => !noite && trecho >= 10,
            Self::Cadente => noite,
            Self::Vagalumes => noite && (3..=9).contains(&trecho) && trecho != 6,
        }
    }
}
