//! O que se vê pela janela. Cada trecho de cada linha aponta para uma destas vistas.
use cpu_express::art::Weather;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zona {
    Planalto,
    Serra,
    Litoral,
}

/// As plantas do lugar: a mesma vista muda de árvore conforme a latitude.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flora {
    /// Araucárias e geada.
    Sul,
    Tropical,
    Temperada,
}

macro_rules! vistas {
    ($($v:ident $n:literal),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug)]
        pub enum Vista { $($v),* }
        impl Vista {
            pub const TODAS: &'static [Self] = &[$(Self::$v),*];
            pub fn nome(self) -> &'static str {
                match self { $(Self::$v => $n),* }
            }
        }
    };
}

vistas! {
    Metropole "metropole", Planalto "planalto", Pinhais "pinhais", Serra "serra", Represa "represa",
    Cascata "cascata", Abismo "abismo", Pico "pico", Rio "rio", Varzea "varzea", Arrozal "arrozal",
    Mangue "mangue", Litoral "litoral",
    Praia "praia", Cerrado "cerrado", Sertao "sertao", Pampa "pampa", Pantanal "pantanal", Amazonia "amazonia",
    Minas "minas", Canavial "canavial", Cafezal "cafezal",
    Cidadela "cidadela", Alpes "alpes", LagoAlpino "lagoalpino", Bocage "bocage", Vinhedo "vinhedo",
    Planicie "planicie", Taiga "taiga", Mediterraneo "mediterraneo", Charneca "charneca", Floresta "floresta",
    Deserto "deserto", Rochosas "rochosas", Pradaria "pradaria", Milharal "milharal", Outono "outono",
    Pantano "pantano", Sequoias "sequoias", Pacifico "pacifico",
}

use Vista as V;

impl Vista {
    pub fn de_nome(s: &str) -> Option<Self> {
        Self::TODAS.iter().copied().find(|v| v.nome() == s)
    }

    pub fn zona(self) -> Zona {
        match self {
            V::Serra | V::Represa | V::Cascata | V::Abismo | V::Pico | V::Rio => Zona::Serra,
            V::Alpes | V::LagoAlpino | V::Rochosas | V::Floresta | V::Sequoias | V::Taiga | V::Charneca => Zona::Serra,
            V::Varzea | V::Arrozal | V::Mangue | V::Litoral | V::Praia | V::Pantanal | V::Amazonia => Zona::Litoral,
            V::Mediterraneo | V::Pantano | V::Pacifico => Zona::Litoral,
            _ => Zona::Planalto,
        }
    }

    /// Montanha de verdade: neblina na encosta, cachoeira, túnel.
    pub fn montanha(self) -> bool {
        matches!(self, V::Serra | V::Represa | V::Cascata | V::Pico | V::Rio | V::Alpes | V::LagoAlpino | V::Rochosas)
    }

    /// Estrada de carros ao lado da via.
    pub fn estrada(self) -> bool {
        matches!(
            self,
            V::Metropole | V::Planalto | V::Pinhais | V::Arrozal | V::Litoral | V::Praia | V::Cidadela | V::Bocage
        ) || matches!(self, V::Cafezal | V::Canavial | V::Pradaria | V::Milharal | V::Deserto | V::Planicie | V::Pampa)
    }

    /// Via dupla, onde os trens se cruzam.
    pub fn dupla(self) -> bool {
        !matches!(self, V::Cascata | V::Abismo | V::Rio | V::Varzea | V::Mangue | V::Pantanal | V::Amazonia)
            && !matches!(self, V::Charneca | V::Taiga | V::Pantano | V::Sertao)
    }

    /// Água rasa entre a via e a janela.
    pub fn alagado(self) -> bool {
        matches!(self, V::Represa | V::Rio | V::Mangue | V::Litoral | V::Pantanal | V::Pantano | V::LagoAlpino)
            || matches!(self, V::Amazonia)
    }

    pub fn agua(self) -> bool {
        matches!(self, V::Represa | V::Cascata | V::Rio | V::Varzea | V::LagoAlpino | V::Pantanal | V::Amazonia)
    }

    pub fn mar(self) -> bool {
        matches!(self, V::Mangue | V::Litoral | V::Praia | V::Mediterraneo | V::Pacifico)
    }

    pub fn mata(self) -> bool {
        self.zona() == Zona::Serra || matches!(self, V::Varzea | V::Amazonia | V::Pantano)
    }

    pub fn seco(self) -> bool {
        matches!(self, V::Deserto | V::Sertao | V::Cerrado | V::Pradaria)
    }

    /// Quanto vale guardar a vista num postal.
    pub fn beleza(self) -> i32 {
        match self {
            V::Abismo => 4,
            V::Cascata | V::Litoral | V::Alpes | V::LagoAlpino | V::Mediterraneo | V::Pacifico | V::Rochosas => 3,
            V::Represa | V::Pico | V::Rio | V::Mangue | V::Praia | V::Pantanal | V::Deserto | V::Vinhedo => 2,
            V::Outono | V::Charneca | V::Sequoias | V::Minas => 2,
            V::Planalto => 0,
            _ => 1,
        }
    }

    /// O andamento que o relevo pede; `sobe` pesa na serra.
    pub fn ritmo(self, sobe: bool) -> f32 {
        match (self, self.zona()) {
            (V::Abismo, _) => 0.62,
            (_, Zona::Serra) => {
                if sobe {
                    0.72
                } else {
                    0.92
                }
            }
            (_, Zona::Litoral) => 1.12,
            _ => 1.0,
        }
    }

    /// O tempo que costuma fazer; `r` é um sorteio de 0 a 11.
    pub fn tempo(self, r: u64, neva: bool) -> Weather {
        let mata = matches!(self.zona(), Zona::Serra) || self == V::Varzea;
        let umido = mata || self.zona() == Zona::Litoral;
        match r {
            0..=3 if mata && self != V::Alpes => Weather::Fog,
            4..=5 | 8 if neva => Weather::Snow,
            4..=5 if umido => Weather::Rain,
            6..=7 if !matches!(self, V::Deserto | V::Sertao) => Weather::Cloudy,
            _ => Weather::Clear,
        }
    }
}
