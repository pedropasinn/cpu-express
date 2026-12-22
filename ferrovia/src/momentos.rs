//! Coisas raras que passam pela janela. Ninguém avisa: ou se vê, ou se lê depois no bilhete.
use crate::paisagem::Lugar;
use crate::vista::{Flora, Vista};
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
    pub fn cabe(self, l: Lugar, noite: bool) -> bool {
        use Vista as V;
        let v = l.vista;
        let sul = l.flora != Flora::Temperada;
        match self {
            Self::Cachorro => {
                !noite && !matches!(v, V::Cascata | V::Abismo | V::Mangue | V::Pantanal | V::Pantano | V::Amazonia)
            }
            Self::Temporal => !l.neve,
            Self::ArcoIris => false,
            Self::Botos => !noite && matches!(v, V::Litoral | V::Praia | V::Amazonia | V::Mediterraneo | V::Pacifico),
            Self::Guaras => !noite && sul && matches!(v, V::Arrozal | V::Mangue | V::Litoral),
            Self::Cadente => noite,
            Self::Vagalumes => noite && !l.neve && v.mata() && v != V::Abismo,
        }
    }
}
