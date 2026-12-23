//! Quem aparece no jogo: um traje descrito em palavras vira uma pessoa desenhada pixel a pixel.
//! A mesma pessoa tem dois tamanhos: inteira, no painel, e miúda, na faixa.
use crate::epoca::Epoca;
use crate::historias::Quem;
use crate::paisagem::Tela;
use cpu_express::canvas::Canvas;
use cpu_express::rng::hash;
use cpu_express::theme::{Rgb, mix};

const TINTA: Rgb = 0x22303a;
const CREME: Rgb = 0xf4ecd8;

macro_rules! palavras {
    ($nome:ident { $($v:ident $s:literal),* $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $nome { $($v),* }
        impl $nome {
            pub const TODAS: &'static [Self] = &[$(Self::$v),*];
            pub fn de_nome(s: &str) -> Option<Self> {
                match s { $($s => Some(Self::$v),)* _ => None }
            }
        }
    };
}

palavras!(Corte {
    Curto "curto", Repartido "repartido", Careca "careca", Cacheado "cacheado", Black "black", Longo "longo",
    Rabo "rabo", Coque "coque", Trancas "trancas", Chanel "chanel", Ondulado "ondulado", Espetado "espetado",
});
palavras!(Roupa {
    Camisa "camisa", Camiseta "camiseta", Listrada "listrada", Xadrez "xadrez", Casaco "casaco", Paleto "paleto",
    Colete "colete", Jardineira "jardineira", Avental "avental", Sueter "sueter", Uniforme "uniforme",
    Jaleco "jaleco", Poncho "poncho", Vestido "vestido",
});
palavras!(Baixo {
    Calca "calca", Saia "saia", SaiaLonga "saialonga", Bermuda "bermuda", Botas "botas",
});
palavras!(Chapeu {
    Cartola "cartola", Nada "nada", Palha "palha", Boina "boina", Quepe "quepe", Bone "bone", Feltro "feltro", Gorro "gorro",
    Couro "couro", Cozinheiro "cozinheiro", Lenco "lenco", Cowboy "cowboy", Capacete "capacete",
});
palavras!(Objeto {
    Nada "nada", Mala "mala", Sacola "sacola", Jornal "jornal", Cesto "cesto", Lanterna "lanterna",
    Violao "violao", Camera "camera", Livro "livro", Bengala "bengala", Chave "chave", Vara "vara",
    Flores "flores", Xicara "xicara", Sanfona "sanfona", Remo "remo", Pao "pao", Relogio "relogio",
    Binoculo "binoculo", Pincel "pincel", Tecido "tecido", Martelo "martelo", Vassoura "vassoura",
    Bandeira "bandeira", GuardaChuva "guardachuva", Peixe "peixe",
    Contrabaixo "contrabaixo", Mapa "mapa", Bola "bola",
});

#[derive(Clone, Copy, Debug, Default)]
pub struct Detalhes {
    pub oculos: bool,
    pub barba: bool,
    pub bigode: bool,
    pub cavanhaque: bool,
    pub brinco: bool,
    pub cachecol: bool,
    pub suspensorio: bool,
    pub gravata: bool,
    pub sardas: bool,
    pub idoso: bool,
    pub crianca: bool,
    pub alto: bool,
    pub baixinho: bool,
    pub largo: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Traje {
    pub corte: Corte,
    pub roupa: Roupa,
    pub baixo: Baixo,
    pub chapeu: Chapeu,
    pub objeto: Objeto,
    pub mais: Detalhes,
}

impl Traje {
    /// `coque avental saia lenco cesto idoso brinco`
    pub fn ler(s: &str) -> Option<Self> {
        let mut p = s.split_whitespace();
        let mut t = Self {
            corte: Corte::de_nome(p.next()?)?,
            roupa: Roupa::de_nome(p.next()?)?,
            baixo: Baixo::de_nome(p.next()?)?,
            chapeu: Chapeu::de_nome(p.next()?)?,
            objeto: Objeto::de_nome(p.next()?)?,
            mais: Detalhes::default(),
        };
        let m = &mut t.mais;
        for d in p {
            *match d {
                "oculos" => &mut m.oculos,
                "barba" => &mut m.barba,
                "bigode" => &mut m.bigode,
                "cavanhaque" => &mut m.cavanhaque,
                "brinco" => &mut m.brinco,
                "cachecol" => &mut m.cachecol,
                "suspensorio" => &mut m.suspensorio,
                "gravata" => &mut m.gravata,
                "sardas" => &mut m.sardas,
                "idoso" => &mut m.idoso,
                "crianca" => &mut m.crianca,
                "alto" => &mut m.alto,
                "baixinho" => &mut m.baixinho,
                "largo" => &mut m.largo,
                _ => return None,
            } = true;
        }
        Some(t)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    Parado,
    Anda,
    Acena,
    Fala,
}

#[derive(Clone, Copy, Debug)]
pub struct Figura {
    pub traje: Traje,
    pub roupa: Rgb,
    pub pele: Rgb,
    pub cabelo: Rgb,
}

const PELES: [Rgb; 7] = [0xf6d3b0, 0xf0c49a, 0xdfa577, 0xc98a5c, 0xa86c48, 0x855338, 0x643d2b];
const CABELOS: [Rgb; 7] = [0x2b2320, 0x3f2a20, 0x6a4430, 0x9a5a34, 0xc98a4a, 0xdcb468, 0xb9b4ac];
const ROUPAS: [Rgb; 10] =
    [0xc4573f, 0x3f7f8c, 0xe0a94c, 0x6b8a54, 0x8a5f94, 0xd9c8a4, 0x4a6a9c, 0xd98a7c, 0x4f8a72, 0x9c4458];
const CALCAS: [Rgb; 6] = [0x3d4f66, 0x5c4a3c, 0x4a545c, 0x56604a, 0x76644c, 0x343c4a];

fn vivo(c: Rgb, k: u32) -> Rgb {
    ROUPAS[((c >> 3) ^ (c >> 13) ^ k) as usize % 10]
}
fn luz(c: Rgb) -> Rgb {
    mix(c, 0xfff2d0, 0.28)
}
fn sombra(c: Rgb) -> Rgb {
    mix(c, 0x1f2c44, 0.30)
}

impl Figura {
    /// Alguém qualquer, sempre o mesmo para o mesmo número.
    pub fn qualquer(k: i64) -> Self {
        let h = |i: i64| hash(k, 8210 + i);
        let de = |i: i64, n: usize| (h(i) >> 9) as usize % n;
        let corte = Corte::TODAS[de(0, 12)];
        let saia = matches!(corte, Corte::Longo | Corte::Coque | Corte::Chanel | Corte::Trancas) && de(1, 5) < 3;
        let mut roupa = Roupa::TODAS[[0, 1, 2, 3, 4, 5, 6, 9, 4, 0, 7][de(2, 11)]];
        let baixo = match (saia, de(3, 6)) {
            (true, 0) => Baixo::SaiaLonga,
            (true, _) => Baixo::Saia,
            (false, 0) => Baixo::Bermuda,
            (false, 1) => Baixo::Botas,
            _ => Baixo::Calca,
        };
        if saia && de(4, 2) == 0 {
            roupa = Roupa::Vestido;
        }
        use Chapeu as C;
        let chapeu =
            [C::Nada, C::Nada, C::Nada, C::Palha, C::Boina, C::Bone, C::Feltro, C::Nada, C::Gorro, C::Nada][de(5, 10)];
        use Objeto as O;
        let objeto =
            [O::Mala, O::Nada, O::Sacola, O::Jornal, O::Mala, O::Livro, O::Flores, O::Nada, O::GuardaChuva][de(6, 9)];
        let barbudo = matches!(corte, Corte::Curto | Corte::Repartido | Corte::Careca | Corte::Cacheado) && !saia;
        let mais = Detalhes {
            oculos: de(7, 5) == 0,
            barba: barbudo && de(8, 4) == 0,
            bigode: barbudo && de(8, 4) == 1,
            brinco: de(9, 4) == 0,
            cachecol: de(10, 7) == 0,
            idoso: de(11, 6) == 0,
            crianca: de(12, 11) == 0,
            alto: de(13, 5) == 0,
            baixinho: de(13, 5) == 1,
            largo: de(14, 5) == 0,
            ..Detalhes::default()
        };
        let pele = PELES[de(15, 7)];
        let cabelo = CABELOS[de(16, if pele < 0xb00000 { 3 } else { 7 })];
        Self { traje: Traje { corte, roupa, baixo, chapeu, objeto, mais }, roupa: ROUPAS[de(17, 10)], pele, cabelo }
    }

    pub fn de(q: Quem) -> Self {
        let (s, roupa, pele, cabelo) = match q {
            Quem::Cida => ("coque sueter saialonga nada livro oculos idoso brinco", 0xa8649c, 0xb67a52, 0xd8d3c8),
            Quem::Anselmo => ("curto uniforme calca quepe lanterna barba idoso alto", 0x3f66a0, 0xe0ac7e, 0xf0eadc),
            Quem::Teo => ("black casaco calca nada contrabaixo cavanhaque alto", 0x4f8a62, 0x8a5636, 0x2b2320),
            Quem::Lia => ("longo jardineira botas palha flores sardas", 0x76b066, 0xf0c49a, 0xb4532e),
            Quem::Nono => ("espetado listrada bermuda nada mapa crianca", 0xe8923e, 0xd79c6c, 0x5a3a24),
        };
        Self { traje: Traje::ler(s).unwrap_or_else(|| unreachable!("traje de {q:?}")), roupa, pele, cabelo }
    }

    fn calca(&self) -> Rgb {
        match self.traje.roupa {
            Roupa::Jardineira | Roupa::Vestido => self.roupa,
            Roupa::Uniforme => mix(self.roupa, 0x1c2430, 0.35),
            _ => CALCAS[((self.roupa >> 4) ^ (self.cabelo >> 9) ^ (self.pele >> 11)) as usize % 6],
        }
    }
    fn saia(&self) -> Rgb {
        if self.traje.roupa == Roupa::Vestido { self.roupa } else { mix(vivo(self.roupa, 5), 0x3a3a50, 0.25) }
    }
    fn fio(&self) -> Rgb {
        if self.traje.mais.idoso && self.traje.corte != Corte::Black {
            mix(self.cabelo, 0xe2ded4, 0.55)
        } else {
            self.cabelo
        }
    }
    fn cor_do_chapeu(&self) -> Rgb {
        match self.traje.chapeu {
            Chapeu::Nada => self.cabelo,
            Chapeu::Palha => 0xe9cf8c,
            Chapeu::Cartola => 0x24262c,
            Chapeu::Quepe => mix(self.roupa, 0x1c2a48, 0.55),
            Chapeu::Feltro => [0x6a5040, 0x4c5660, 0x7a6a4c][(self.roupa >> 5) as usize % 3],
            Chapeu::Couro => 0xa86c40,
            Chapeu::Cowboy => 0xb08a5c,
            Chapeu::Cozinheiro => 0xfaf6ea,
            Chapeu::Capacete => 0xf0b83c,
            _ => vivo(self.roupa, 3),
        }
    }

    // ---- na faixa ---------------------------------------------------------

    /// Miúda: 11 pixels de altura e o chapéu. `x` é a esquerda de um corpo de 5.
    pub fn mini(&self, p: &mut Tela, x: i32, base: i32, pose: Pose, t: f32) {
        if p.epoca != Epoca::Hoje {
            let f = self.na_epoca(p.epoca);
            return f.miuda(p, x, base, pose, t);
        }
        self.miuda(p, x, base, pose, t);
    }

    /// Pelo que veste e pelo cabelo; decide só o figurino de outros anos.
    pub fn feminina(&self) -> bool {
        use Corte::{Chanel, Coque, Longo, Ondulado, Rabo, Trancas};
        matches!(self.traje.baixo, Baixo::Saia | Baixo::SaiaLonga)
            || matches!(self.traje.corte, Longo | Coque | Chanel | Trancas | Rabo | Ondulado)
    }

    /// A mesma pessoa, vestida como se vestia então.
    #[must_use]
    pub fn na_epoca(&self, e: Epoca) -> Self {
        let k = i64::from(self.roupa ^ self.pele << 3 ^ self.cabelo << 1) + self.traje.corte as i64 * 77;
        let de = |i: i64, n: usize| (hash(k, 8310 + i) >> 9) as usize % n;
        let mut f = *self;
        let mulher = self.feminina();
        let t = &mut f.traje;
        let uniforme = t.roupa == Roupa::Uniforme;
        match e {
            Epoca::Hoje => return f,
            Epoca::Abertura => {
                const TONS: [Rgb; 7] = [0x4a4038, 0x6a4a3c, 0x3c4654, 0x7a6248, 0x5c3a40, 0x4c5a48, 0x8a7a64];
                if mulher {
                    t.corte = if de(0, 4) == 0 { Corte::Trancas } else { Corte::Coque };
                    t.roupa = [Roupa::Vestido, Roupa::Vestido, Roupa::Avental][de(1, 3)];
                    t.baixo = Baixo::SaiaLonga;
                    t.chapeu = [Chapeu::Lenco, Chapeu::Lenco, Chapeu::Palha, Chapeu::Nada][de(2, 4)];
                } else if !uniforme {
                    t.corte = if matches!(t.corte, Corte::Espetado | Corte::Black) { Corte::Curto } else { t.corte };
                    t.roupa = [Roupa::Colete, Roupa::Paleto, Roupa::Camisa, Roupa::Casaco][de(1, 4)];
                    t.baixo = if de(3, 2) == 0 { Baixo::Botas } else { Baixo::Calca };
                    t.chapeu = match (t.roupa, de(2, 4)) {
                        (Roupa::Paleto, 0..=2) => Chapeu::Cartola,
                        (_, 0) => Chapeu::Palha,
                        (_, 1) => Chapeu::Boina,
                        _ => Chapeu::Feltro,
                    };
                    t.mais.barba |= !t.mais.crianca && de(4, 2) == 0;
                }
                if !uniforme {
                    f.roupa = TONS[de(5, 7)];
                }
            }
            Epoca::Trinta => {
                const TONS: [Rgb; 7] = [0x5a6470, 0x7a5c48, 0x8a7c64, 0x4c5c50, 0x7c4448, 0x9a8c78, 0x46506a];
                if mulher {
                    t.corte = [Corte::Chanel, Corte::Ondulado, Corte::Coque][de(0, 3)];
                    t.roupa = [Roupa::Vestido, Roupa::Vestido, Roupa::Casaco][de(1, 3)];
                    t.baixo = if de(3, 2) == 0 { Baixo::Saia } else { Baixo::SaiaLonga };
                    t.chapeu = [Chapeu::Boina, Chapeu::Nada, Chapeu::Feltro][de(2, 3)];
                } else if !uniforme {
                    t.corte = Corte::Repartido;
                    t.roupa = [Roupa::Paleto, Roupa::Paleto, Roupa::Colete, Roupa::Casaco][de(1, 4)];
                    t.baixo = Baixo::Calca;
                    t.chapeu = [Chapeu::Feltro, Chapeu::Feltro, Chapeu::Boina, Chapeu::Palha][de(2, 4)];
                    t.mais.gravata = de(4, 2) == 0;
                }
                if !uniforme {
                    f.roupa = TONS[de(5, 7)];
                }
            }
            Epoca::Sessenta => {
                const TONS: [Rgb; 7] = [0xe08a4c, 0x4c9aa4, 0xe4c454, 0xd46a7c, 0x5c8a5c, 0xeae0c8, 0x4c6aa0];
                if mulher {
                    t.corte = [Corte::Chanel, Corte::Chanel, Corte::Rabo][de(0, 3)];
                    t.roupa = [Roupa::Vestido, Roupa::Vestido, Roupa::Sueter][de(1, 3)];
                    t.baixo = Baixo::Saia;
                    t.chapeu = if de(2, 4) == 0 { Chapeu::Lenco } else { Chapeu::Nada };
                } else if !uniforme {
                    t.corte = [Corte::Repartido, Corte::Curto][de(0, 2)];
                    t.roupa = [Roupa::Camisa, Roupa::Paleto, Roupa::Sueter, Roupa::Listrada][de(1, 4)];
                    t.baixo = Baixo::Calca;
                    t.chapeu = if de(2, 5) == 0 { Chapeu::Feltro } else { Chapeu::Nada };
                }
                if !uniforme {
                    f.roupa = TONS[de(5, 7)];
                }
            }
        }
        f
    }

    fn miuda(&self, p: &mut Tela, x: i32, base: i32, pose: Pose, t: f32) {
        let tr = &self.traje;
        let base0 = base;
        let passo = pose == Pose::Anda && (t * 7.0) as i32 % 2 == 0;
        let (calca, sapato) = (self.calca(), 0x2a2a30);
        let perna = if tr.mais.crianca { 2 } else { 3 };
        let (a, b) = if passo { (0, 4) } else { (1, 3) };
        match tr.baixo {
            Baixo::Saia | Baixo::SaiaLonga => {
                let longa = tr.baixo == Baixo::SaiaLonga;
                p.r(x + 1, base - 1, 1, 1, sapato);
                p.r(x + 3, base - 1, 1, 1, sapato);
                p.r(x + 1, base - perna, 1, perna - 1, self.pele);
                p.r(x + 3, base - perna, 1, perna - 1, self.pele);
                let s = self.saia();
                p.r(x + 1, base - perna - 1, 3, 1, s);
                let h = if longa { perna - 1 } else { 1 };
                p.r(x, base - perna, 5, h, s);
                p.r(x + 4, base - perna, 1, h, sombra(s));
            }
            _ => {
                for (dx, c) in [(a, calca), (b, sombra(calca))] {
                    p.r(x + dx, base - perna, 1, perna - 1, if tr.baixo == Baixo::Bermuda { self.pele } else { c });
                    p.r(x + dx, base - 1, 1, 1, if tr.baixo == Baixo::Botas { 0x7a4c30 } else { sapato });
                }
                p.r(x + 1, base - perna - 1, 3, 1, calca);
            }
        }
        let base = base - perna - 1;
        let tronco = if tr.mais.crianca { 2 } else { 3 };
        let r = self.roupa;
        let (corpo, manga) = match tr.roupa {
            Roupa::Colete => (r, CREME),
            Roupa::Jaleco => (0xf6f4ec, 0xf6f4ec),
            Roupa::Jardineira => (r, vivo(r, 1)),
            _ => (r, r),
        };
        p.r(x + 1, base - tronco, 3, tronco, corpo);
        p.r(x + 3, base - tronco, 1, tronco, sombra(corpo));
        let sobe = pose == Pose::Acena && (t * 5.0) as i32 % 2 == 0;
        p.r(x, base - tronco, 1, tronco - 1, manga);
        p.r(x, base - 1, 1, 1, self.pele);
        if pose == Pose::Acena {
            p.r(x + 4, base - tronco - 1, 1, 2, manga);
            p.r(x + 5, base - tronco - 2 - i32::from(sobe), 1, 2, self.pele);
        } else {
            p.r(x + 4, base - tronco, 1, tronco - 1, sombra(manga));
            p.r(x + 4, base - 1, 1, 1, mix(self.pele, TINTA, 0.15));
        }
        match tr.roupa {
            Roupa::Avental => p.r(x + 1, base - tronco + 1, 3, tronco + 1, CREME),
            Roupa::Listrada => p.r(x + 1, base - tronco + 1, 3, 1, CREME),
            Roupa::Xadrez => p.r(x + 2, base - tronco, 1, tronco, sombra(r)),
            Roupa::Casaco | Roupa::Paleto => p.r(x + 2, base - tronco, 1, tronco - 1, CREME),
            Roupa::Uniforme => p.r(x + 2, base - tronco, 1, 1, 0xf0c860),
            Roupa::Poncho => {
                p.r(x, base - 1, 5, 1, r);
                p.r(x, base - 2, 5, 1, luz(vivo(r, 2)));
            }
            _ => {}
        }
        if tr.mais.cachecol {
            p.r(x + 1, base - tronco, 3, 1, vivo(r, 7));
        }
        // Cabeça de quatro por quatro, com um olho para o lado em que se anda
        let y = base - tronco - 4;
        let fio = self.fio();
        p.r(x + 1, y + 1, 3, 3, self.pele);
        p.r(x + 4, y + 1, 1, 2, self.pele);
        p.r(x + 3, y + 2, 1, 1, TINTA);
        let calvo = tr.corte == Corte::Careca;
        if !calvo {
            p.r(x + 1, y, 3, 1, fio);
            p.r(x, y + 1, 1, 2, fio);
            p.r(x + 1, y + 1, 1, 1, fio);
        }
        match tr.corte {
            Corte::Black | Corte::Cacheado => {
                p.r(x, y - 1, 5, 2, fio);
                p.r(x - 1, y, 2, 3, fio);
            }
            Corte::Longo | Corte::Ondulado | Corte::Trancas => p.r(x, y + 1, 1, 5, fio),
            Corte::Chanel => p.r(x, y, 1, 4, fio),
            Corte::Rabo => p.r(x - 1, y + 1, 1, 4, fio),
            Corte::Coque if tr.chapeu == Chapeu::Nada => p.r(x, y - 1, 2, 2, fio),
            Corte::Espetado => p.r(x + 2, y - 1, 1, 1, fio),
            _ => {}
        }
        if tr.mais.barba {
            p.r(x + 1, y + 3, 3, 1, fio);
        }
        let c = self.cor_do_chapeu();
        match tr.chapeu {
            Chapeu::Nada => {}
            Chapeu::Cartola => {
                p.r(x, y, 6, 1, c);
                p.r(x + 1, y - 3, 3, 3, c);
                p.r(x + 1, y - 1, 3, 1, 0x8a7a6a);
            }
            Chapeu::Palha | Chapeu::Feltro | Chapeu::Cowboy | Chapeu::Couro => {
                p.r(x - 1, y, 7, 1, c);
                p.r(x + 1, y - 1, 3, 1, luz(c));
            }
            Chapeu::Cozinheiro => {
                p.r(x + 1, y - 1, 3, 2, c);
                p.r(x, y - 2, 5, 1, c);
            }
            Chapeu::Quepe | Chapeu::Bone => {
                p.r(x + 1, y - 1, 3, 1, c);
                p.r(x + 1, y, 5, 1, sombra(c));
            }
            _ => {
                p.r(x + 1, y - 1, 3, 1, c);
                p.r(x, y, 5, 1, c);
            }
        }
        let (mx, my) = (x + 4, base);
        match tr.objeto {
            Objeto::Mala => {
                p.r(mx + 1, base0 - 4, 4, 3, 0x9a6440);
                p.r(mx + 2, base0 - 4, 1, 3, 0x6a4430);
                p.r(mx + 2, base0 - 5, 2, 1, 0x5a4034);
            }
            Objeto::Sacola | Objeto::Cesto => p.r(mx + 1, my, 3, 3, 0xd9b04c),
            Objeto::Bengala | Objeto::GuardaChuva => p.r(mx + 1, my - 1, 1, base0 - my + 1, 0x6a4430),
            Objeto::Remo | Objeto::Vassoura | Objeto::Vara => p.r(mx + 1, my - 9, 1, base0 - my + 9, 0xa87a4c),
            Objeto::Flores => {
                p.r(mx, my - 2, 1, 2, 0x5a8a54);
                p.r(mx, my - 4, 2, 2, 0xe07a94);
            }
            Objeto::Jornal | Objeto::Livro | Objeto::Mapa => p.r(mx - 1, my - 2, 3, 2, CREME),
            Objeto::Lanterna => {
                p.r(mx + 1, my, 2, 3, 0x46525a);
                p.brilho(mx + 1, my + 1, 6, 0.4);
                p.cru(mx + 1, my + 1, 0xffd27a);
            }
            Objeto::Contrabaixo => {
                p.r(x - 4, base0 - 9, 3, 4, 0xb0603c);
                p.r(x - 5, base0 - 5, 5, 4, 0xb0603c);
                p.r(x - 5, base0 - 2, 5, 1, 0x7a3f28);
                p.r(x - 3, base0 - 16, 1, 7, 0x5a3424);
                p.r(x - 4, base0 - 16, 3, 1, 0x5a3424);
            }
            Objeto::Violao => {
                p.r(x + 1, my - 1, 4, 2, 0xb8743c);
                p.r(x - 2, my - 3, 3, 1, 0x5a3424);
            }
            _ => {}
        }
    }

    // ---- no painel --------------------------------------------------------

    /// Inteira, com uns 45 pixels de altura. `x` é o centro do corpo.
    pub fn inteira(&self, c: &mut Canvas, x: i32, base: i32, pose: Pose, t: f32) {
        let f = Folha::pintar(self, pose, t);
        f.passar(c, x - MEIO, base - CHAO, (0, 0, W, H), 1);
    }

    /// Cabeça e ombros num quadro de 26×28 (vezes `k`).
    pub fn retrato(&self, c: &mut Canvas, x: i32, y: i32, k: i32, t: f32) {
        let mut so = *self;
        so.traje.objeto = Objeto::Nada;
        so.traje.mais.alto = false;
        so.traje.mais.baixinho = false;
        so.traje.mais.crianca = false;
        let f = Folha::pintar(&so, Pose::Parado, t);
        f.passar(c, x, y, (MEIO - 13, 6, 26, 28), k);
    }
}

const W: i32 = 64;
const H: i32 = 60;
const MEIO: i32 = 28;
const CHAO: i32 = 57;
const VAZIO: Rgb = Rgb::MAX;

struct Folha {
    px: Vec<Rgb>,
}

/// Onde ficam as partes do corpo dentro da folha.
#[derive(Clone, Copy)]
struct Corpo {
    /// Primeira linha da cabeça, dos ombros e da cintura.
    cabeca: i32,
    ombro: i32,
    cintura: i32,
    /// Meia largura do tronco.
    s: i32,
}

impl Folha {
    fn p(&mut self, x: i32, y: i32, c: Rgb) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.px[(y * W + x) as usize] = c;
        }
    }
    fn em(&self, x: i32, y: i32) -> Rgb {
        if (0..W).contains(&x) && (0..H).contains(&y) { self.px[(y * W + x) as usize] } else { VAZIO }
    }
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.p(xx, yy, c);
            }
        }
    }
    /// Faixa centrada no corpo, de meia largura `m`.
    fn meia(&mut self, y: i32, m: i32, c: Rgb) {
        self.r(MEIO - m, y, 2 * m + 1, 1, c);
    }
    fn risco(&mut self, (x0, y0): (i32, i32), (x1, y1): (i32, i32), c: Rgb) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            self.p(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, c);
        }
    }
    fn disco(&mut self, cx: i32, cy: i32, r2: i32, c: Rgb) {
        for y in -9..=9 {
            for x in -9..=9 {
                if x * x + y * y <= r2 {
                    self.p(cx + x, cy + y, c);
                }
            }
        }
    }

    /// Contorno fino na cor de quem está ao lado, escurecida: solta a pessoa do fundo sem engrossar.
    fn contornar(&mut self) {
        let antes = self.px.clone();
        let em = |x: i32, y: i32| {
            if (0..W).contains(&x) && (0..H).contains(&y) { antes[(y * W + x) as usize] } else { VAZIO }
        };
        for y in 0..CHAO {
            for x in 0..W {
                if em(x, y) != VAZIO {
                    continue;
                }
                let v = [em(x, y + 1), em(x - 1, y), em(x + 1, y), em(x, y - 1)];
                if let Some(c) = v.into_iter().find(|c| *c != VAZIO) {
                    self.p(x, y, mix(c, 0x1a2430, 0.74));
                }
            }
        }
    }

    fn passar(&self, c: &mut Canvas, x: i32, y: i32, (rx, ry, rw, rh): (i32, i32, i32, i32), k: i32) {
        for yy in 0..rh {
            for xx in 0..rw {
                let cor = self.em(rx + xx, ry + yy);
                if cor != VAZIO {
                    c.rect(x + xx * k, y + yy * k, k, k, cor);
                }
            }
        }
    }

    fn pintar(f: &Figura, pose: Pose, t: f32) -> Self {
        let mut o = Self { px: vec![VAZIO; (W * H) as usize] };
        let tr = &f.traje;
        let m = &tr.mais;
        let fase = (f.roupa ^ f.cabelo ^ f.pele.rotate_left(7)) as f32 % 17.0;
        let respira = i32::from((t * 1.7 + fase).sin() > 0.55);
        let (perna, tronco) = match (m.crianca, m.alto, m.baixinho) {
            (true, ..) => (9, 11),
            (_, true, _) => (16, 15),
            (_, _, true) => (12, 14),
            _ => (14, 15),
        };
        let s = if m.crianca { 4 } else { 5 + i32::from(m.largo) + i32::from(m.largo && !m.alto) };
        let cintura = CHAO - perna;
        let ombro = cintura - tronco + respira;
        let q = Corpo { cabeca: ombro - 14 + i32::from(m.idoso && !m.alto), ombro, cintura, s };

        o.cabelo_atras(f, &q);
        o.atras(f, &q);
        o.pernas(f, &q);
        o.tronco(f, &q);
        let erguido = matches!(pose, Pose::Acena | Pose::Fala);
        o.braco(
            f,
            &q,
            -1,
            if erguido && (pose == Pose::Acena || ocupa(tr.objeto)) { Gesto::Acena } else { gesto_esquerdo(tr.objeto) },
            t,
        );
        o.cabeca(f, &q, pose, t, fase);
        o.cabelo(f, &q);
        o.chapeu(f, &q);
        let g = gesto(tr.objeto);
        let livre = !ocupa(tr.objeto);
        if g == Gesto::Frente {
            o.objeto(f, &q, t);
            o.braco(f, &q, 1, g, t);
        } else {
            o.braco(f, &q, 1, if erguido && livre && pose == Pose::Fala { Gesto::Acena } else { g }, t);
            o.objeto(f, &q, t);
        }
        o.contornar();
        o.fumaca(f, &q, t);
        o
    }

    // ---- corpo ------------------------------------------------------------

    fn pernas(&mut self, f: &Figura, q: &Corpo) {
        let tr = &f.traje;
        let sapato = [0x4a342c, 0x2c2c34, 0x6a4430][(f.roupa >> 6) as usize % 3];
        let c = f.calca();
        let topo = q.cintura;
        let l = (q.s - 1).clamp(3, 5);
        let calcado = |o: &mut Self, cor: Rgb| {
            for (x, w) in [(MEIO - l - 1, l + 1), (MEIO + 1, l + 1)] {
                o.r(x, CHAO - 2, w, 2, cor);
                o.r(x, CHAO - 2, w, 1, luz(cor));
                o.r(x, CHAO - 1, w, 1, mix(cor, TINTA, 0.4));
            }
        };
        match tr.baixo {
            Baixo::Saia | Baixo::SaiaLonga => {
                let s = f.saia();
                let alto = if tr.baixo == Baixo::SaiaLonga { CHAO - topo - 3 } else { (CHAO - topo) * 6 / 10 };
                let meia = if f.cabelo & 32 == 0 { f.pele } else { mix(s, 0x2a3040, 0.55) };
                for x in [MEIO - 3, MEIO + 1] {
                    self.r(x, topo + alto, 3, CHAO - 2 - topo - alto, meia);
                    self.r(x + 2, topo + alto, 1, CHAO - 2 - topo - alto, sombra(meia));
                    self.r(x, CHAO - 2, 3, 2, sapato);
                    self.p(x, CHAO - 2, luz(sapato));
                }
                for k in 0..alto {
                    let m = q.s - 1 + (k * 3 + 2) / alto.max(1);
                    self.meia(topo + k, m, s);
                    // Pregas
                    for p in [-3, 1, 4] {
                        if k > 1 {
                            self.p(MEIO + p * (m + 2) / (q.s + 2), topo + k, sombra(s));
                        }
                    }
                    self.r(MEIO + m - 1, topo + k, 2, 1, sombra(s));
                    self.p(MEIO - m, topo + k, luz(s));
                }
                let m = q.s - 1 + ((alto - 1) * 3 + 2) / alto.max(1);
                if tr.roupa == Roupa::Vestido {
                    // Florido, com barra clara
                    self.meia(topo + alto - 2, m, luz(luz(s)));
                    for k in 0..alto - 3 {
                        for x in -m..=m {
                            if (x + 20 + (k % 6) / 3 * 2) % 4 == 0 && k % 3 == 1 {
                                self.p(MEIO + x, topo + k, CREME);
                            }
                        }
                    }
                } else {
                    self.meia(topo + alto - 1, m, sombra(s));
                }
            }
            b => {
                let fim = match b {
                    Baixo::Bermuda => topo + (CHAO - topo) / 2,
                    Baixo::Botas => CHAO - 7,
                    _ => CHAO - 2,
                };
                self.meia(topo, q.s - 1, c);
                self.meia(topo + 1, q.s - 1, c);
                for (x, claro) in [(MEIO - l, true), (MEIO + 1, false)] {
                    self.r(x, topo + 2, l, CHAO - 4 - topo, f.pele);
                    self.r(x + l - 1, topo + 2, 1, CHAO - 4 - topo, sombra(f.pele));
                    self.r(x, topo + 2, l, fim - topo - 2, c);
                    self.r(x + l - 1, topo + 2, 1, fim - topo - 2, sombra(c));
                    if claro {
                        self.r(x, topo + 2, 1, fim - topo - 2, luz(c));
                    }
                }
                self.r(MEIO, topo + 2, 1, fim - topo - 2, mix(c, TINTA, 0.6));
                if b == Baixo::Botas {
                    let bota = 0x7c4e32;
                    for x in [MEIO - l - 1, MEIO + 1] {
                        self.r(x, CHAO - 7, l + 1, 7, bota);
                        self.r(x, CHAO - 7, l + 1, 1, luz(bota));
                        self.r(x + l, CHAO - 6, 1, 6, sombra(bota));
                        self.r(x, CHAO - 1, l + 1, 1, 0x3a2820);
                    }
                    self.r(MEIO, CHAO - 7, 1, 6, 0x2c2420);
                } else {
                    calcado(self, sapato);
                    if b == Baixo::Bermuda {
                        for x in [MEIO - l, MEIO + 1] {
                            self.r(x, CHAO - 4, l, 2, CREME);
                        }
                    }
                }
            }
        }
    }

    fn largura(&self, q: &Corpo, k: i32) -> i32 {
        let alto = q.cintura - q.ombro;
        match k {
            0 => q.s - 1,
            _ if k > alto / 2 => q.s - 1 + i32::from(q.s > 6),
            _ => q.s,
        }
    }

    fn tronco(&mut self, f: &Figura, q: &Corpo) {
        use Roupa as R;
        let tr = &f.traje;
        let (r, y0) = (f.roupa, q.ombro);
        let alto = q.cintura - y0;
        let camisa = if r >> 16 > 0xd0 { 0x6f94b4 } else { CREME };
        let base = match tr.roupa {
            R::Jardineira => vivo(r, 1),
            R::Colete => camisa,
            R::Jaleco => 0xf6f4ec,
            _ => r,
        };
        // Pescoço
        self.r(MEIO - 2, y0 - 2, 5, 3, sombra(f.pele));
        for k in 0..alto {
            let m = self.largura(q, k);
            self.meia(y0 + k, m, base);
            self.p(MEIO - m, y0 + k, luz(base));
            self.r(MEIO + m - 1, y0 + k, 2, 1, sombra(base));
        }
        let barra = |o: &mut Self, mais: i32, c: Rgb| {
            for k in 0..mais {
                let m = q.s - 1 + i32::from(k > 1);
                o.meia(q.cintura + k, m, c);
                o.p(MEIO - m, q.cintura + k, luz(c));
                o.r(MEIO + m - 1, q.cintura + k, 2, 1, sombra(c));
                o.p(MEIO, q.cintura + k, mix(c, TINTA, 0.55));
            }
        };
        match tr.roupa {
            R::Camisa => {
                self.gola(q, luz(luz(r)));
                for k in (3..alto).step_by(3) {
                    self.p(MEIO, y0 + k, mix(r, TINTA, 0.45));
                }
                self.r(MEIO + 2, y0 + 5, 2, 1, sombra(r));
            }
            R::Camiseta => {
                self.r(MEIO - 2, y0, 5, 1, f.pele);
                self.r(MEIO - 1, y0 + 1, 3, 1, sombra(f.pele));
                let e = vivo(r, 6);
                self.r(MEIO - 2, y0 + 5, 5, 3, luz(e));
                self.r(MEIO - 1, y0 + 6, 3, 1, e);
            }
            R::Listrada => {
                self.r(MEIO - 2, y0, 5, 1, f.pele);
                for k in (2..alto).step_by(3) {
                    let m = self.largura(q, k);
                    self.meia(y0 + k, m, CREME);
                    self.r(MEIO + m - 1, y0 + k, 2, 1, sombra(CREME));
                }
            }
            R::Xadrez => {
                for k in 1..alto {
                    let m = self.largura(q, k);
                    for x in -m..=m {
                        let (a, b) = ((x + 20) % 4 == 0, k % 4 == 2);
                        if a || b {
                            self.p(MEIO + x, y0 + k, if a && b { mix(r, TINTA, 0.5) } else { sombra(r) });
                        }
                    }
                }
                self.gola(q, luz(r));
            }
            R::Casaco | R::Jaleco => {
                let dentro = if tr.roupa == R::Jaleco { r } else { camisa };
                let c = base;
                for k in 0..alto {
                    self.r(MEIO - 1, y0 + k, 3, 1, dentro);
                }
                self.r(MEIO - 1, y0, 3, 1, f.pele);
                let longo = if tr.roupa == R::Jaleco { 7 } else { 3 };
                barra(self, longo, c);
                for k in 0..5 {
                    self.p(MEIO - 3 + k / 3, y0 + k, luz(c));
                    self.p(MEIO + 3 - k / 3, y0 + k, luz(c));
                }
                for x in [MEIO - 2, MEIO + 2] {
                    self.r(x, y0 + 4, 1, alto - 4 + longo, mix(c, TINTA, 0.35));
                }
                self.r(MEIO - q.s + 1, q.cintura - 2, 2, 1, mix(c, TINTA, 0.4));
                self.r(MEIO + q.s - 2, q.cintura - 2, 2, 1, mix(c, TINTA, 0.4));
            }
            R::Paleto => {
                for k in 0..6 {
                    let m = 2 - k / 3;
                    self.r(MEIO - m, y0 + k, 2 * m + 1, 1, camisa);
                    self.p(MEIO - m - 1, y0 + k, sombra(r));
                    self.p(MEIO + m + 1, y0 + k, mix(r, TINTA, 0.45));
                }
                let g = vivo(r, 4);
                self.r(MEIO, y0 + 1, 1, 6, g);
                self.r(MEIO - 1, y0, 3, 1, g);
                barra(self, 2, r);
                for k in [7, 10] {
                    self.p(MEIO + 1, y0 + k, 0xe8cc80);
                }
                self.r(MEIO + 3, y0 + 5, 2, 1, CREME);
            }
            R::Colete => {
                self.gola(q, luz(camisa));
                for k in 1..alto {
                    let m = self.largura(q, k) - 1;
                    let v = (4 - k / 2).max(0);
                    self.r(MEIO - m, y0 + k, m - v, 1, r);
                    self.r(MEIO + v + 1, y0 + k, m - v, 1, sombra(r));
                    if v == 0 {
                        self.p(MEIO, y0 + k, r);
                    }
                }
                for k in (8..alto).step_by(2) {
                    self.p(MEIO, y0 + k, 0xe8cc80);
                }
            }
            R::Jardineira => {
                self.gola(q, luz(base));
                for x in [MEIO - 3, MEIO + 3] {
                    self.r(x, y0, 1, 6, r);
                }
                self.r(MEIO - 3, y0 + 5, 7, alto - 5, r);
                self.r(MEIO - 3, y0 + 5, 7, 1, luz(r));
                self.r(MEIO + 3, y0 + 6, 1, alto - 6, sombra(r));
                self.r(MEIO - 1, y0 + 7, 3, 3, sombra(r));
                self.r(MEIO - 1, y0 + 7, 3, 1, luz(r));
                self.p(MEIO - 3, y0 + 5, 0xe8cc80);
                self.p(MEIO + 3, y0 + 5, 0xe8cc80);
                self.meia(q.cintura - 2, q.s - 1, r);
                self.meia(q.cintura - 1, q.s - 1, r);
            }
            R::Avental => {
                self.gola(q, luz(r));
                let a = if r == CREME || r >> 16 > 0xe0 { vivo(r, 8) } else { 0xf2e8d0 };
                for x in [MEIO - 2, MEIO + 2] {
                    self.r(x, y0, 1, 4, a);
                }
                self.r(MEIO - 3, y0 + 4, 7, 5, a);
                self.r(MEIO - q.s + 2, y0 + 9, 2 * q.s - 3, alto - 9 + 7, a);
                self.r(MEIO + 3, y0 + 4, 1, 5, sombra(a));
                self.r(MEIO + q.s - 2, y0 + 9, 1, alto - 2, sombra(a));
                self.r(MEIO - q.s + 1, y0 + 9, 2 * q.s - 1, 1, mix(a, TINTA, 0.35));
                self.r(MEIO - 2, q.cintura + 1, 5, 1, mix(a, TINTA, 0.35));
                self.p(MEIO - 2, q.cintura + 2, sombra(a));
                self.p(MEIO + 2, q.cintura + 2, sombra(a));
            }
            R::Sueter => {
                self.meia(y0, 3, luz(r));
                self.r(MEIO - 2, y0 - 1, 5, 1, luz(r));
                let e = luz(vivo(r, 2));
                for x in -q.s..=q.s {
                    if self.em(MEIO + x, y0 + 5) == VAZIO {
                        continue;
                    }
                    self.p(MEIO + x, y0 + 4 + (x + 20) % 2, e);
                    if (x + 20) % 4 == 0 {
                        self.p(MEIO + x, y0 + 7, e);
                    }
                }
                self.meia(q.cintura - 1, q.s - 1, sombra(r));
                for x in (1 - q.s..q.s).step_by(2) {
                    self.p(MEIO + x, q.cintura - 1, r);
                }
            }
            R::Uniforme => {
                self.gola(q, mix(r, TINTA, 0.35));
                for k in (2..alto - 1).step_by(3) {
                    self.p(MEIO - 1, y0 + k, 0xf2cc68);
                    self.p(MEIO + 2, y0 + k, 0xf2cc68);
                }
                self.r(MEIO - q.s, y0 + 1, 2, 1, 0xf2cc68);
                self.r(MEIO + q.s - 1, y0 + 1, 2, 1, 0xf2cc68);
                self.meia(q.cintura - 2, q.s - 1, 0x3a2c28);
                self.r(MEIO - 1, q.cintura - 2, 3, 1, 0xe8cc80);
            }
            R::Vestido => {
                self.r(MEIO - 2, y0, 5, 1, f.pele);
                self.r(MEIO - 1, y0 + 1, 3, 1, f.pele);
                for (x, k) in [(-3, 4), (1, 5), (-1, 8), (3, 8), (-4, 7)] {
                    self.p(MEIO + x, y0 + k, CREME);
                }
                self.meia(q.cintura - 2, q.s - 1, mix(r, TINTA, 0.4));
            }
            R::Poncho => {}
        }
        if tr.mais.suspensorio && !matches!(tr.roupa, R::Jardineira | R::Poncho) {
            for x in [MEIO - 3, MEIO + 3] {
                self.r(x, y0, 1, alto, 0x6a3c30);
            }
        }
        if tr.mais.gravata && tr.roupa != R::Paleto {
            let g = vivo(r, 4);
            self.r(MEIO - 1, y0, 3, 2, g);
            self.r(MEIO, y0 + 2, 1, 5, g);
            self.r(MEIO, y0 + 6, 2, 1, sombra(g));
        }
    }

    fn gola(&mut self, q: &Corpo, c: Rgb) {
        self.r(MEIO - 3, q.ombro, 2, 1, c);
        self.r(MEIO + 2, q.ombro, 2, 1, c);
        self.p(MEIO - 2, q.ombro + 1, c);
        self.p(MEIO + 2, q.ombro + 1, c);
    }

    fn poncho(&mut self, f: &Figura, q: &Corpo) {
        let r = f.roupa;
        let e = luz(vivo(r, 2));
        for k in 0..14 {
            let m = (3 + k).min(q.s + 3);
            let c = if matches!(k, 6 | 10) {
                e
            } else if k == 8 {
                mix(r, TINTA, 0.4)
            } else {
                r
            };
            self.meia(q.ombro + k, m, c);
            self.p(MEIO - m, q.ombro + k, luz(c));
            self.r(MEIO + m - 1, q.ombro + k, 2, 1, sombra(c));
        }
        for x in (-q.s - 3..=q.s + 3).step_by(2) {
            self.p(MEIO + x, q.ombro + 14, e);
        }
        for k in 1..6 {
            self.p(MEIO, q.ombro + k, mix(r, TINTA, 0.4));
        }
    }

    // ---- braços -----------------------------------------------------------

    fn braco(&mut self, f: &Figura, q: &Corpo, lado: i32, g: Gesto, t: f32) {
        let tr = &f.traje;
        if tr.roupa == Roupa::Poncho {
            if lado < 0 {
                self.poncho(f, q);
            }
            if g != Gesto::Acena {
                return;
            }
        }
        let r = f.roupa;
        let (manga, curta) = match tr.roupa {
            Roupa::Camiseta | Roupa::Listrada | Roupa::Vestido => (r, true),
            Roupa::Colete => (if r >> 16 > 0xd0 { 0x6f94b4 } else { CREME }, false),
            Roupa::Jaleco => (0xf6f4ec, false),
            Roupa::Jardineira => (vivo(r, 1), true),
            _ => (r, false),
        };
        let dobrada = matches!(tr.roupa, Roupa::Xadrez | Roupa::Avental | Roupa::Colete);
        let escuro = |c: Rgb| if lado > 0 { mix(c, 0x1f2c44, 0.16) } else { c };
        let (manga, pele) = (escuro(manga), escuro(f.pele));
        let tam = q.cintura - q.ombro;
        // Eixo do braço, do ombro à mão, com três pixels de grossura
        let x0 = MEIO + lado * (q.s + 1);
        let pontos: Vec<(i32, i32)> = match g {
            Gesto::Solto => (1..tam).map(|k| (x0 + lado * i32::from(k > 3), q.ombro + k)).collect(),
            Gesto::Frente => {
                let cot = tam / 2 + 1;
                let mut v: Vec<_> = (1..cot).map(|k| (x0, q.ombro + k)).collect();
                v.extend((0..5).map(|k| (x0 - lado * k, q.ombro + cot - i32::from(k > 2))));
                v
            }
            Gesto::Fora => {
                let cot = tam / 2;
                let mut v: Vec<_> = (1..cot).map(|k| (x0 + lado * i32::from(k > 2), q.ombro + k)).collect();
                v.extend((0..4).map(|k| (x0 + lado * (1 + k), q.ombro + cot - k / 2)));
                v
            }
            Gesto::Acena => {
                let vai = i32::from((t * 9.0).sin() > 0.0);
                let mut v: Vec<_> = (0..4).map(|k| (x0 + lado * k, q.ombro + 3 - k / 2)).collect();
                v.extend((0..8).map(|k| (x0 + lado * (4 + if k > 3 { vai } else { 0 }), q.ombro + 1 - k)));
                v
            }
        };
        let n = pontos.len();
        for (i, (x, y)) in pontos.iter().enumerate() {
            let na_manga = i < if curta {
                5
            } else if dobrada {
                n * 6 / 10
            } else {
                n - 2
            };
            let c = if na_manga { manga } else { pele };
            let fim = curta && i == 4 || dobrada && i + 1 == n * 6 / 10 || !curta && !dobrada && i + 3 == n;
            let c = if fim { luz(c) } else { c };
            self.r(x - 1, *y, 3, 1, c);
            self.p(x + 1, *y, sombra(c));
            if tr.roupa == Roupa::Listrada && na_manga && i % 3 == 2 {
                self.r(x - 1, *y, 3, 1, escuro(CREME));
            }
            if tr.roupa == Roupa::Xadrez && na_manga && i % 4 == 2 {
                self.r(x - 1, *y, 3, 1, sombra(c));
            }
        }
        // A mão, um pouco mais larga, e a linha que separa o braço do corpo
        if let Some((x, y)) = pontos.last() {
            match g {
                Gesto::Acena => {
                    self.r(x - 1, y - 2, 3, 3, pele);
                    self.p(x - lado, y - 1, pele);
                }
                _ => self.r(x - 1, y - 1, 3, 3, pele),
            }
            self.p(x + 1, y + 1, sombra(pele));
        }
        if g == Gesto::Solto {
            for k in 3..tam - 1 {
                let x = MEIO + lado * (q.s + i32::from(k > 3) - 1);
                let c = self.em(x, q.ombro + k);
                if c != VAZIO {
                    self.p(x, q.ombro + k, mix(c, TINTA, 0.38));
                }
            }
        }
    }

    // ---- cabeça -----------------------------------------------------------

    fn cabeca(&mut self, f: &Figura, q: &Corpo, pose: Pose, t: f32, fase: f32) {
        let (y, pele, m) = (q.cabeca, f.pele, &f.traje.mais);
        let s = sombra(pele);
        for (k, l) in [3, 4, 5, 5, 5, 5, 5, 5, 5, 5, 4, 3, 2].into_iter().enumerate() {
            let k = k as i32;
            self.meia(y + k, l, pele);
            self.p(MEIO + l, y + k, mix(pele, s, 0.8));
            if k > 7 {
                self.p(MEIO + l - 1, y + k, mix(pele, s, 0.5));
            }
        }
        for x in [MEIO - 6, MEIO + 6] {
            self.r(x, y + 6, 1, 3, if x < MEIO { pele } else { s });
        }
        self.p(MEIO - 5, y + 7, mix(pele, s, 0.6));
        let corada = mix(pele, 0xe0604c, 0.30);
        self.r(MEIO - 4, y + 9, 2, 1, corada);
        self.r(MEIO + 3, y + 9, 2, 1, corada);
        // Olhar que passeia e pisca
        let olha = i32::from((t * 0.31 + fase).sin() > 0.35) - i32::from((t * 0.31 + fase).sin() < -0.75);
        let pisca = (t + fase * 0.7).rem_euclid(4.1) < 0.14;
        let sobr = mix(f.fio(), TINTA, 0.35);
        for lado in [-3, 3] {
            let x = MEIO + lado + olha;
            if pisca {
                self.r(x, y + 8, 1, 1, mix(pele, TINTA, 0.6));
            } else {
                self.r(x, y + 7, 1, 2, TINTA);
            }
            self.r(MEIO + lado - i32::from(lado < 0), y + 5, 2, 1, sobr);
        }
        if m.idoso {
            self.p(MEIO - 4, y + 10, mix(pele, s, 0.7));
            self.p(MEIO + 4, y + 10, s);
        }
        if m.sardas {
            for (dx, dy) in [(-4, 9), (-2, 9), (2, 9), (4, 9), (-3, 10), (3, 10)] {
                self.p(MEIO + dx, y + dy, mix(pele, 0xa0482c, 0.45));
            }
        }
        self.r(MEIO + i32::from(olha > 0), y + 8, 1, 2, mix(pele, s, 0.85));
        let boca = mix(pele, 0x8c2a2a, 0.72);
        if m.barba {
            let b = f.fio();
            self.r(MEIO - 5, y + 8, 1, 3, b);
            self.r(MEIO + 5, y + 8, 1, 3, sombra(b));
            self.meia(y + 10, 4, b);
            self.meia(y + 11, 4, b);
            self.meia(y + 12, 3, b);
            self.meia(y + 13, 2, sombra(b));
            for x in [-3, 0, 2] {
                self.p(MEIO + x, y + 12, sombra(b));
            }
        }
        if m.bigode || m.barba {
            self.r(MEIO - 3, y + 10, 7, 1, luz(f.fio()));
            self.p(MEIO, y + 10, sombra(f.fio()));
        }
        if m.cavanhaque {
            self.r(MEIO - 1, y + 12, 3, 2, f.fio());
        }
        if pose == Pose::Fala && (t * 7.0).sin() > -0.2 {
            self.r(MEIO - 1, y + 10 + i32::from(m.bigode || m.barba), 3, 2, 0x6a2424);
            self.r(MEIO - 1, y + 10 + i32::from(m.bigode || m.barba), 3, 1, 0xfaf4e8);
        } else if m.barba || m.bigode {
            self.r(MEIO - 1, y + 11, 3, 1, boca);
        } else {
            self.r(MEIO - 1, y + 11, 3, 1, boca);
            self.p(MEIO + 2, y + 10, boca);
        }
        if m.oculos {
            for x in [MEIO - 5, MEIO + 1] {
                for (dx, dy) in [(1, 0), (2, 0), (3, 0), (0, 1), (0, 2), (4, 1), (4, 2), (1, 3), (2, 3), (3, 3)] {
                    self.p(x + dx, y + 6 + dy, 0x3a3440);
                }
                for (dx, dy) in [(1, 1), (3, 1), (1, 2), (3, 2)] {
                    let c = self.em(x + dx, y + 6 + dy);
                    if c != TINTA {
                        self.p(x + dx, y + 6 + dy, mix(c, 0xd8f0f6, 0.55));
                    }
                }
            }
            self.p(MEIO, y + 7, 0x3a3440);
        }
        if m.brinco {
            for x in [MEIO - 6, MEIO + 6] {
                self.p(x, y + 9, 0xf4cc5c);
            }
        }
        if m.cachecol {
            let c = vivo(f.roupa, 7);
            self.meia(y + 13, 4, c);
            self.meia(y + 14, 5, sombra(c));
            self.r(MEIO + 2, y + 15, 3, 7, c);
            for k in [1, 4] {
                self.r(MEIO + 2, y + 15 + k, 3, 1, luz(luz(c)));
            }
            self.p(MEIO + 3, y + 22, c);
        }
    }

    fn cabelo_atras(&mut self, f: &Figura, q: &Corpo) {
        let (y, c) = (q.cabeca, sombra(f.fio()));
        match f.traje.corte {
            Corte::Black => {
                self.disco(MEIO, y + 3, 74, f.fio());
            }
            Corte::Longo => {
                for k in 0..19 {
                    self.meia(y + k, 7 - i32::from(k == 0 || k == 18), c);
                }
            }
            Corte::Ondulado => {
                for k in 0..16 {
                    let v = i32::from(k / 3 % 2 == 0);
                    self.r(MEIO - 7 - v, y + k, 15 + 2 * v, 1, c);
                }
            }
            Corte::Chanel => {
                for k in 0..12 {
                    self.meia(y + k, 7, c);
                }
            }
            Corte::Rabo => {
                for k in 0..13 {
                    let l = [2, 3, 4, 4, 4, 4, 4, 4, 3, 3, 3, 2, 1][k as usize];
                    self.r(MEIO + 6 + k / 5, y + 1 + k, l, 1, if k % 4 == 3 { c } else { f.fio() });
                }
            }
            _ => {}
        }
    }

    fn cabelo(&mut self, f: &Figura, q: &Corpo) {
        use Corte as C;
        let (y, c) = (q.cabeca, f.fio());
        let (e, l) = (sombra(c), mix(c, 0xffe2b0, 0.30));
        let corte = f.traje.corte;
        if corte == C::Careca {
            for x in [MEIO - 6, MEIO + 5] {
                self.r(x, y + 4, 2, 4, c);
            }
            self.r(MEIO - 3, y + 1, 3, 1, luz(luz(f.pele)));
            return;
        }
        // A calota, comum a quase todos, com o brilho do lado da luz
        for (k, m) in [(-2, 3), (-1, 5), (0, 6), (1, 6), (2, 6)] {
            self.meia(y + k, m, c);
            self.r(MEIO + m - 1, y + k, 2, 1, e);
        }
        self.r(MEIO - 4, y, 4, 1, l);
        self.r(MEIO - 5, y + 1, 2, 1, l);
        let lados = |o: &mut Self, ate: i32, w: i32| {
            o.r(MEIO - 6, y + 3, w, ate - 3, c);
            o.r(MEIO + 7 - w, y + 3, w, ate - 3, e);
        };
        match corte {
            C::Curto => {
                lados(self, 6, 1);
                self.r(MEIO - 5, y + 3, 7, 1, c);
                self.p(MEIO - 5, y + 4, c);
                self.p(MEIO + 5, y + 3, e);
            }
            C::Repartido => {
                lados(self, 6, 1);
                self.r(MEIO - 3, y - 1, 1, 4, e);
                self.r(MEIO - 2, y + 3, 8, 1, c);
                self.r(MEIO + 2, y + 4, 4, 1, c);
                self.r(MEIO - 6, y + 3, 2, 1, c);
            }
            C::Cacheado => {
                for (dx, dy) in
                    [(-6, 0), (-4, -3), (-1, -4), (2, -4), (5, -2), (6, 1), (-7, 3), (7, 4), (-6, 6), (6, 7)]
                {
                    self.disco(MEIO + dx, y + dy, 3, c);
                    self.p(MEIO + dx - 1, y + dy - 1, l);
                    self.p(MEIO + dx + 1, y + dy + 1, e);
                }
                for x in [-4, -2, 0, 2, 4] {
                    self.p(MEIO + x, y + 3, c);
                    self.p(MEIO + x, y + 1, e);
                }
            }
            C::Black => {
                self.r(MEIO - 5, y + 3, 11, 1, c);
                lados(self, 6, 1);
                for i in 0..26 {
                    let h = hash(i, 97);
                    let (dx, dy) = ((h % 17) as i32 - 8, (h >> 8) as i32 % 9 - 6);
                    if self.em(MEIO + dx, y + dy) == c {
                        self.p(MEIO + dx, y + dy, if dx < 1 { l } else { e });
                    }
                }
            }
            C::Longo | C::Ondulado => {
                self.r(MEIO - 5, y + 3, 4, 1, c);
                self.r(MEIO + 1, y + 3, 5, 1, c);
                self.p(MEIO - 5, y + 4, c);
                self.p(MEIO + 5, y + 4, c);
                let ate = if corte == C::Longo { 18 } else { 15 };
                for k in 3..ate {
                    let v = if corte == C::Ondulado { i32::from(k / 3 % 2 == 0) } else { 0 };
                    self.r(MEIO - 7 - v, y + k, 2, 1, c);
                    self.r(MEIO + 6 + v, y + k, 2, 1, e);
                    if k % 5 == 1 {
                        self.p(MEIO - 7 - v, y + k, l);
                    }
                }
            }
            C::Rabo => {
                lados(self, 5, 1);
                self.r(MEIO - 5, y + 3, 5, 1, c);
                self.r(MEIO + 6, y + 1, 2, 2, vivo(f.roupa, 9));
            }
            C::Coque => {
                lados(self, 6, 1);
                self.r(MEIO - 5, y + 3, 3, 1, c);
                self.r(MEIO + 3, y + 3, 3, 1, e);
                self.disco(MEIO + 1, y - 4, 9, c);
                self.r(MEIO - 1, y - 6, 2, 1, l);
                self.r(MEIO, y - 3, 3, 1, e);
            }
            C::Trancas => {
                lados(self, 7, 1);
                self.r(MEIO - 5, y + 3, 5, 1, c);
                self.r(MEIO + 1, y + 3, 5, 1, c);
                for k in 0..12 {
                    let v = i32::from(k % 3 == 2);
                    self.r(MEIO - 8, y + 6 + k, 3 - v, 1, if v == 1 { e } else { c });
                    self.r(MEIO + 6 + v, y + 6 + k, 3 - v, 1, if v == 1 { e } else { c });
                }
                for x in [MEIO - 8, MEIO + 6] {
                    self.r(x, y + 16, 3, 1, vivo(f.roupa, 9));
                }
            }
            C::Chanel => {
                self.r(MEIO - 5, y + 3, 11, 1, c);
                for x in [-5, -3, -1, 1, 3, 5] {
                    self.p(MEIO + x, y + 4, c);
                }
                for k in 1..12 {
                    self.r(MEIO - 7, y + k, 2, 1, if k == 3 { l } else { c });
                    self.r(MEIO + 6, y + k, 2, 1, e);
                }
                self.p(MEIO - 5, y + 11, c);
                self.p(MEIO + 5, y + 11, e);
            }
            C::Espetado => {
                lados(self, 5, 1);
                for x in [-6, -3, 0, 3, 6] {
                    self.r(MEIO + x - 1, y - 3, 2, 2, c);
                    self.p(MEIO + x, y - 4, l);
                }
                for x in [-5, -3, 0, 2, 5] {
                    self.r(MEIO + x, y + 3, 1, 1 + (x + 6) % 2, c);
                }
            }
            C::Careca => {}
        }
    }

    fn chapeu(&mut self, f: &Figura, q: &Corpo) {
        let h = f.traje.chapeu;
        if h == Chapeu::Nada {
            return;
        }
        let (y, c) = (q.cabeca, f.cor_do_chapeu());
        let (l, e) = (luz(c), sombra(c));
        // O cabelo de cima some debaixo do chapéu
        for yy in 0..y {
            for x in 0..W {
                self.p(x, yy, VAZIO);
            }
        }
        let copa = |o: &mut Self, linhas: &[i32], de: i32| {
            for (k, m) in linhas.iter().enumerate() {
                let yy = y + de + k as i32;
                o.meia(yy, *m, c);
                o.r(MEIO - m, yy, 2, 1, l);
                o.r(MEIO + m - 1, yy, 2, 1, e);
            }
        };
        match h {
            Chapeu::Nada => {}
            Chapeu::Cartola => {
                copa(self, &[6, 5, 5, 5, 5, 5, 5], -8);
                self.meia(y - 1, 5, 0x8a7a6a);
                self.meia(y, 9, c);
                self.meia(y + 1, 8, e);
            }
            Chapeu::Palha => {
                copa(self, &[4, 5, 5, 5, 5], -4);
                self.meia(y, 5, vivo(f.roupa, 2));
                self.meia(y + 1, 10, c);
                self.meia(y + 2, 9, e);
                for x in (-10..=10).step_by(3) {
                    self.p(MEIO + x, y + 1, l);
                }
                for x in [-3, 0, 3] {
                    self.p(MEIO + x, y - 2, e);
                }
            }
            Chapeu::Boina => {
                copa(self, &[4, 7, 8, 8, 7], -4);
                self.meia(y + 1, 6, e);
                self.p(MEIO + 1, y - 5, e);
            }
            Chapeu::Quepe => {
                copa(self, &[6, 7, 7, 6, 6], -5);
                self.meia(y, 6, mix(c, 0xf0c860, 0.75));
                self.meia(y + 1, 6, 0x20242c);
                self.meia(y + 2, 6, 0x30363e);
                self.r(MEIO - 1, y - 3, 3, 2, 0xf4cc5c);
                self.p(MEIO, y - 4, 0xf4cc5c);
            }
            Chapeu::Bone => {
                copa(self, &[4, 6, 6, 6, 6, 6], -4);
                self.r(MEIO - 2, y + 2, 11, 1, e);
                self.r(MEIO - 1, y + 1, 9, 1, c);
                self.r(MEIO - 1, y - 2, 3, 2, CREME);
                self.p(MEIO, y - 5, e);
            }
            Chapeu::Feltro => {
                copa(self, &[3, 5, 5, 5, 5], -5);
                self.p(MEIO, y - 5, e);
                self.meia(y, 5, mix(c, TINTA, 0.6));
                self.meia(y + 1, 8, c);
                self.meia(y + 2, 8, e);
                self.p(MEIO + 4, y - 1, 0xd8504c);
            }
            Chapeu::Gorro => {
                copa(self, &[3, 5, 6, 6, 6], -4);
                self.meia(y + 1, 6, luz(l));
                self.meia(y + 2, 6, l);
                for x in (-6..=6).step_by(2) {
                    self.p(MEIO + x, y + 1, c);
                    self.p(MEIO + x, y + 2, e);
                }
                self.disco(MEIO, y - 6, 5, luz(l));
            }
            Chapeu::Couro => {
                copa(self, &[4, 6, 7, 7], -4);
                self.meia(y, 9, c);
                self.meia(y + 1, 10, c);
                self.meia(y + 2, 7, e);
                self.r(MEIO - 10, y - 1, 2, 2, l);
                self.r(MEIO + 9, y - 1, 2, 2, e);
                for (dx, dy) in [(0, -1), (-3, -2), (3, -2), (-5, 0), (5, 0)] {
                    self.p(MEIO + dx, y + dy, 0xf4dca0);
                }
            }
            Chapeu::Cozinheiro => {
                copa(self, &[4, 7, 8, 8, 7, 5, 5, 5], -7);
                for x in [-4, 0, 4] {
                    self.r(MEIO + x, y - 5, 1, 3, 0xd8d6cc);
                }
                self.meia(y + 1, 6, 0xe4e0d4);
            }
            Chapeu::Lenco => {
                copa(self, &[3, 5, 6, 7, 7, 7], -2);
                self.meia(y + 3, 6, e);
                self.r(MEIO - 7, y + 4, 2, 5, c);
                self.r(MEIO + 6, y + 4, 2, 5, e);
                for (dx, dy) in [(-3, 0), (1, 0), (4, 1), (-5, 2), (-1, 2), (3, 3)] {
                    self.p(MEIO + dx, y + dy, CREME);
                }
            }
            Chapeu::Cowboy => {
                copa(self, &[3, 4, 5, 5, 5, 5], -6);
                self.p(MEIO, y - 6, VAZIO);
                self.p(MEIO, y - 5, e);
                self.meia(y, 5, 0x6a4430);
                self.meia(y + 1, 10, c);
                self.meia(y + 2, 7, e);
                self.r(MEIO - 11, y - 1, 2, 2, l);
                self.r(MEIO + 10, y - 1, 2, 2, e);
            }
            Chapeu::Capacete => {
                copa(self, &[4, 5, 6, 6, 6], -4);
                self.meia(y + 1, 8, e);
                self.r(MEIO - 1, y - 5, 3, 5, l);
                self.r(MEIO - 1, y - 1, 3, 2, 0xfff4c0);
            }
        }
    }

    // ---- o que se leva ----------------------------------------------------

    /// O que fica atrás do corpo.
    fn atras(&mut self, f: &Figura, q: &Corpo) {
        if f.traje.objeto == Objeto::Contrabaixo {
            let (x, c, e) = (MEIO + 14, 0xb8643c, 0x7a3f28);
            self.r(x - 1, 8, 3, 28, 0x4a2c24);
            self.r(x - 2, 6, 5, 3, 0x6a3c2a);
            for (dx, dy) in [(-3, 6), (3, 6), (-3, 8), (3, 8)] {
                self.p(x + dx, dy, 0xd8c8a0);
            }
            for (k, m) in [3, 5, 6, 6, 6, 5, 4, 4, 5, 6, 7, 8, 8, 8, 8, 7, 6, 4].into_iter().enumerate() {
                let y = 36 + k as i32;
                self.r(x - m, y, 2 * m + 1, 1, c);
                self.r(x - m, y, 1, 1, luz(c));
                self.r(x + m - 1, y, 2, 1, e);
            }
            self.r(x, 9, 1, 40, 0xe8dcb8);
            self.r(x - 2, 47, 5, 1, 0x3a2420);
            for dx in [-4, 4] {
                self.r(x + dx, 42, 1, 4, 0x3a2420);
            }
            self.r(x, 54, 1, 3, TINTA);
        }
        let _ = q;
    }

    #[allow(clippy::too_many_lines)]
    fn objeto(&mut self, f: &Figura, q: &Corpo, t: f32) {
        use Objeto as O;
        let acento = vivo(f.roupa, 6);
        // Mão de quem pende o braço, mão de quem o estende
        let (bx, by) = (MEIO + q.s + 2, q.cintura);
        let (fx, fy) = (MEIO + q.s + 5, q.ombro + (q.cintura - q.ombro) / 2 - 1);
        let (mx, my) = (MEIO + 2, q.ombro + 7);
        let madeira = 0xa8764a;
        match f.traje.objeto {
            O::Nada | O::Contrabaixo => {}
            O::Mala => {
                let c = [0x9a6440, 0x4c6a7c, 0x8c4a40][(f.roupa >> 7) as usize % 3];
                self.r(bx - 1, by + 1, 5, 1, 0x4a342c);
                self.r(bx - 3, by + 2, 10, 8, c);
                self.r(bx - 3, by + 2, 10, 1, luz(c));
                self.r(bx + 6, by + 3, 1, 7, sombra(c));
                for x in [bx - 1, bx + 4] {
                    self.r(x, by + 2, 1, 8, mix(c, TINTA, 0.45));
                    self.p(x, by + 5, 0xf0d088);
                }
            }
            O::Sacola => {
                self.r(bx - 1, by + 1, 1, 2, 0x6a5038);
                self.r(bx + 2, by + 1, 1, 2, 0x6a5038);
                self.r(bx - 2, by + 3, 7, 7, acento);
                self.r(bx - 2, by + 3, 7, 1, luz(acento));
                self.r(bx + 4, by + 4, 1, 6, sombra(acento));
                self.r(bx, by + 5, 3, 2, CREME);
                self.r(bx - 1, by + 1, 2, 2, 0x5a8a54);
            }
            O::Bengala | O::GuardaChuva => {
                let c = if f.traje.objeto == O::Bengala { 0x6a4430 } else { acento };
                self.r(bx + 1, by, 1, CHAO - by, c);
                self.r(bx + 1, by - 2, 3, 1, 0x4a3024);
                self.p(bx + 3, by - 1, 0x4a3024);
                if f.traje.objeto == O::GuardaChuva {
                    self.r(bx, by + 2, 3, CHAO - by - 6, c);
                    self.r(bx + 2, by + 2, 1, CHAO - by - 6, sombra(c));
                    self.r(bx, by + 5, 3, 1, luz(c));
                }
            }
            O::Lanterna => {
                self.r(bx - 1, by + 2, 4, 1, 0x3a464e);
                self.r(bx - 2, by + 3, 6, 1, 0x4c5a62);
                self.r(bx - 1, by + 4, 4, 5, 0xffd27a);
                self.r(bx, by + 5, 2, 3, 0xfff6d0);
                self.r(bx - 2, by + 9, 6, 1, 0x4c5a62);
            }
            O::Peixe => {
                let c = 0x9ab8c4;
                for (k, w) in [1, 2, 3, 4, 4, 4, 3, 2, 1, 3, 4].into_iter().enumerate() {
                    self.r(bx + 1 - w / 2, by + 1 + k as i32, w, 1, c);
                    self.p(bx + 1 - w / 2, by + 1 + k as i32, luz(c));
                }
                self.p(bx + 1, by + 3, TINTA);
                self.r(bx + 1, by + 6, 1, 3, 0xe08a6c);
            }
            O::Jornal | O::Mapa => {
                let mapa = f.traje.objeto == O::Mapa;
                let (w, h) = if mapa { (19, 12) } else { (12, 9) };
                let x = if mapa { MEIO - 7 } else { mx - 3 };
                self.r(x, my - 1, w, h, 0xfaf4e2);
                self.r(x + w - 1, my - 1, 1, h, 0xd0c8b0);
                self.r(x + w / 2, my - 1, 1, h, 0xd8d0ba);
                if mapa {
                    self.r(x + 2, my + 1, 5, 3, 0xa8cc98);
                    self.r(x + 11, my + 5, 6, 4, 0x9cc8d8);
                    self.risco((x + 3, my + 8), (x + 15, my + 1), 0xc4573f);
                    self.r(x + 14, my + 1, 2, 2, 0xc4573f);
                } else {
                    self.r(x + 1, my, w - 3, 1, 0x4a4a50);
                    self.r(x + 1, my + 2, 4, 3, 0x9aa4a8);
                    for k in [2, 4, 6] {
                        self.r(x + 7, my + k, 4, 1, 0xa8a49a);
                    }
                    self.r(x + 1, my + 6, 4, 1, 0xa8a49a);
                }
            }
            O::Livro => {
                self.r(mx - 2, my - 1, 9, 9, acento);
                self.r(mx - 2, my - 1, 1, 9, luz(acento));
                self.r(mx + 6, my, 1, 8, 0xf4ecd8);
                self.r(mx - 1, my + 7, 7, 1, 0xf4ecd8);
                self.r(mx + 1, my + 1, 3, 1, 0xf2d488);
                self.r(mx + 1, my + 3, 3, 2, mix(acento, 0xf2d488, 0.5));
            }
            O::Cesto => {
                let (x, y) = (mx - 3, my + 3);
                for (k, dx) in [0, 3, 6, 9].into_iter().enumerate() {
                    self.r(x + dx, y - 2 - k as i32 % 2, 3, 3, acento);
                    self.p(x + dx, y - 2 - k as i32 % 2, luz(luz(acento)));
                }
                self.r(x - 1, y, 14, 1, 0xd8ac6c);
                for k in 1..6 {
                    self.r(x + k / 3, y + k, 12 - k / 3 * 2, 1, if k % 2 == 0 { 0xc09050 } else { 0xa87a40 });
                    for i in (k % 2..12 - k / 3 * 2).step_by(3) {
                        self.p(x + k / 3 + i, y + k, 0x8a6034);
                    }
                }
            }
            O::Flores => {
                let (x, y) = (mx + 2, my);
                self.r(x - 1, y + 2, 4, 6, 0xf4ecd8);
                self.r(x, y + 8, 2, 2, 0x5a8a54);
                self.r(x + 2, y + 2, 1, 6, 0xd8ccb0);
                for (dx, dy, c) in
                    [(-3, 0, 0xe87a94), (1, -2, 0xf4d06c), (4, 0, 0xe87a94), (-1, -4, 0xf0f0f4), (3, -5, 0xc884c8)]
                {
                    self.r(x + dx, y + dy + 1, 1, 3, 0x5a8a54);
                    self.disco(x + dx, y + dy, 2, c);
                    self.p(x + dx, y + dy, if c == 0xf4d06c { 0xa86c30 } else { 0xf4d06c });
                }
            }
            O::Xicara => {
                self.r(mx + 1, my + 1, 6, 5, 0xfaf6ec);
                self.r(mx + 6, my + 1, 1, 5, 0xd0ccc0);
                self.r(mx + 7, my + 2, 2, 1, 0xfaf6ec);
                self.r(mx + 8, my + 3, 1, 1, 0xfaf6ec);
                self.r(mx + 7, my + 4, 2, 1, 0xfaf6ec);
                self.r(mx + 2, my + 1, 4, 1, 0x5a3424);
                self.r(mx + 1, my + 3, 5, 1, acento);
            }
            O::Pao => {
                self.r(mx - 1, my + 1, 9, 9, 0xcaa474);
                self.r(mx + 7, my + 1, 1, 9, 0xa07c50);
                for (dx, h) in [(0, 7), (3, 9), (6, 6)] {
                    self.r(mx - 1 + dx, my + 1 - h, 2, h, 0xe0a454);
                    self.p(mx - 1 + dx, my + 2 - h, 0xf4d08c);
                    for k in (2..h).step_by(3) {
                        self.p(mx + dx, my + 1 - k, 0xb0763c);
                    }
                }
            }
            O::Relogio => {
                let (x, y) = (mx + 3, my + 2);
                self.disco(x, y, 20, 0xd8a848);
                self.disco(x, y, 11, 0xfaf6e8);
                self.r(x, y - 2, 1, 3, TINTA);
                self.r(x, y, 3, 1, TINTA);
                self.r(x - 1, y - 6, 3, 1, 0xa87c30);
            }
            O::Tecido => {
                self.r(mx - 4, my + 2, 12, 9, acento);
                self.r(mx - 4, my + 2, 12, 1, luz(acento));
                self.r(mx + 7, my + 3, 1, 8, sombra(acento));
                for y in [4, 7] {
                    for x in (0..11).step_by(3) {
                        self.r(mx - 4 + x + y % 2, my + y, 2, 1, CREME);
                    }
                }
                for x in (0..12).step_by(2) {
                    self.p(mx - 4 + x, my + 11, luz(acento));
                }
            }
            O::Camera | O::Binoculo => {
                let y = q.ombro + 6;
                self.risco((MEIO - 3, q.ombro), (MEIO - 3, y), 0x4a342c);
                self.risco((MEIO + 3, q.ombro), (MEIO + 3, y), 0x4a342c);
                if f.traje.objeto == O::Camera {
                    self.r(MEIO - 4, y, 9, 6, 0x2c343c);
                    self.r(MEIO - 4, y, 9, 1, 0xb8c0c4);
                    self.r(MEIO - 1, y - 1, 3, 1, 0xb8c0c4);
                    self.r(MEIO - 1, y + 2, 3, 3, 0x86b4c8);
                    self.p(MEIO - 1, y + 2, 0xe0f4fa);
                } else {
                    for x in [MEIO - 4, MEIO + 1] {
                        self.r(x, y, 4, 5, 0x2c343c);
                        self.r(x, y + 4, 4, 1, 0x86b4c8);
                        self.r(x, y, 1, 4, 0x56626c);
                    }
                    self.r(MEIO, y + 1, 1, 2, 0x56626c);
                }
            }
            O::Violao => {
                let c = 0xc8844a;
                let y = q.cintura - 3;
                self.risco((MEIO - 4, y - 3), (MEIO - 15, y - 9), 0x5a3424);
                self.risco((MEIO - 4, y - 2), (MEIO - 15, y - 8), 0x7a4a30);
                self.r(MEIO - 17, y - 11, 3, 4, 0x4a2c24);
                self.disco(MEIO - 2, y - 1, 14, c);
                self.disco(MEIO + 4, y + 1, 25, c);
                self.disco(MEIO + 4, y + 2, 14, luz(c));
                self.disco(MEIO, y, 3, 0x4a2c24);
                self.r(MEIO + 5, y, 1, 4, 0x4a2c24);
                self.risco((MEIO - 14, y - 8), (MEIO + 5, y + 2), 0xf0e4c0);
                self.r(MEIO + 6, y - 3, 3, 3, f.pele);
            }
            O::Sanfona => {
                let y = q.ombro + 5;
                let abre = ((t * 2.2).sin() * 1.5) as i32;
                for x in -8 - abre..=8 + abre {
                    let c = match (x + 40) % 3 {
                        0 => 0x8c2f34,
                        1 => 0xc4484c,
                        _ => 0xf0dcc0,
                    };
                    self.r(MEIO + x, y + 1, 1, 9, c);
                }
                for (x, dentro) in [(MEIO - 12 - abre, 0xfaf4e8), (MEIO + 8 + abre, 0x2c343c)] {
                    self.r(x, y, 5, 11, 0x3a2c34);
                    self.r(x + 1, y + 1, 3, 9, dentro);
                    for k in [2, 4, 6, 8] {
                        self.p(x + 2, y + k, if dentro == 0xfaf4e8 { TINTA } else { 0xf0dcc0 });
                    }
                }
                self.r(MEIO - 13 - abre, y + 4, 2, 4, f.pele);
                self.r(MEIO + 12 + abre, y + 4, 2, 4, sombra(f.pele));
            }
            O::Remo | O::Vassoura => {
                self.r(fx, q.ombro - 13, 1, CHAO - q.ombro + 13, madeira);
                self.r(fx + 1, q.ombro - 13, 1, CHAO - q.ombro + 13, sombra(madeira));
                if f.traje.objeto == O::Remo {
                    self.r(fx - 1, q.ombro - 19, 4, 11, luz(madeira));
                    self.r(fx + 2, q.ombro - 18, 1, 10, madeira);
                    self.r(fx - 1, q.ombro - 13, 4, 2, 0xc4573f);
                } else {
                    for k in 0..7 {
                        self.r(
                            fx - k / 2,
                            CHAO - 7 + k,
                            2 + k / 2 * 2,
                            1,
                            if k % 2 == 0 { 0xe0bc68 } else { 0xc49c4c },
                        );
                    }
                    self.r(fx - 1, CHAO - 8, 4, 1, 0xc4573f);
                }
                self.r(fx - 1, fy - 1, 3, 3, f.pele);
            }
            O::Vara => {
                self.risco((fx, fy + 6), (fx + 7, q.ombro - 18), madeira);
                self.risco((fx + 1, fy + 6), (fx + 5, q.ombro - 6), sombra(madeira));
                self.r(fx - 1, fy + 2, 4, 3, 0x56626c);
                self.r(fx, fy - 1, 3, 3, f.pele);
            }
            O::Chave => {
                self.r(fx, fy - 9, 2, 14, 0x98a6ac);
                self.r(fx + 1, fy - 8, 1, 13, 0x6c7a82);
                self.r(fx - 2, fy - 13, 2, 4, 0xb4c0c4);
                self.r(fx + 2, fy - 13, 2, 4, 0x98a6ac);
                self.r(fx - 1, fy - 10, 4, 2, 0xb4c0c4);
                self.r(fx - 1, fy - 1, 3, 3, f.pele);
            }
            O::Martelo => {
                self.r(fx, fy - 9, 2, 14, madeira);
                self.r(fx + 1, fy - 9, 1, 14, sombra(madeira));
                self.r(fx - 3, fy - 13, 8, 4, 0x7c8a92);
                self.r(fx - 3, fy - 13, 8, 1, 0xb4c0c4);
                self.r(fx - 1, fy - 1, 3, 3, f.pele);
            }
            O::Pincel => {
                self.r(fx, fy - 8, 2, 13, 0xd8a860);
                self.r(fx - 1, fy - 11, 4, 3, 0xa8b4b8);
                self.r(fx - 1, fy - 15, 4, 4, acento);
                self.p(fx, fy - 16, acento);
                self.r(fx + 2, fy - 14, 1, 3, sombra(acento));
                self.r(fx - 1, fy - 1, 3, 3, f.pele);
            }
            O::Bandeira => {
                let vai = i32::from((t * 5.0).sin() > 0.0);
                self.r(fx, fy - 17, 1, 22, madeira);
                for x in 0..9 {
                    let dy = i32::from((x + vai * 2) / 3 % 2 == 1);
                    self.r(fx + 1 + x, fy - 17 + dy, 1, 7, if x > 6 { sombra(acento) } else { acento });
                    self.p(fx + 1 + x, fy - 14 + dy, CREME);
                }
                self.r(fx - 1, fy - 1, 3, 3, f.pele);
            }
            O::Bola => {
                self.disco(bx + 4, CHAO - 4, 12, 0xfaf6ec);
                self.disco(bx + 4, CHAO - 4, 1, TINTA);
                for (dx, dy) in [(-3, -1), (3, -1), (-1, 3), (2, 3)] {
                    self.p(bx + 4 + dx, CHAO - 4 + dy, TINTA);
                }
            }
        }
    }

    /// Vapor da xícara e linha de pesca, finos demais para ter contorno.
    fn fumaca(&mut self, f: &Figura, q: &Corpo, t: f32) {
        match f.traje.objeto {
            Objeto::Xicara => {
                for k in 0..6 {
                    let v = (t * 2.4 + k as f32 * 0.9).sin();
                    let (x, y) = (MEIO + 5 + (v * 1.4) as i32, q.ombro + 5 - k);
                    let c = self.em(x, y);
                    self.p(x, y, if c == VAZIO { 0xece6da } else { mix(c, 0xffffff, 0.5) });
                }
            }
            Objeto::Vara => {
                let x = MEIO + q.s + 12;
                self.r(x, q.ombro - 17, 1, 27, 0xe4e8e4);
                self.r(x - 1, q.ombro + 10, 3, 2, 0xc4573f);
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Gesto {
    Solto,
    Frente,
    Fora,
    Acena,
}

/// Quem está com as duas mãos no serviço não larga para acenar com a direita.
fn ocupa(o: Objeto) -> bool {
    !matches!(o, Objeto::Nada | Objeto::Camera | Objeto::Binoculo | Objeto::Bola)
}

fn gesto(o: Objeto) -> Gesto {
    use Objeto as O;
    match o {
        O::Jornal | O::Cesto | O::Livro | O::Flores | O::Xicara | O::Pao | O::Relogio | O::Tecido | O::Mapa => {
            Gesto::Frente
        }
        O::Remo | O::Vassoura | O::Vara | O::Chave | O::Martelo | O::Pincel | O::Bandeira | O::Contrabaixo => {
            Gesto::Fora
        }
        O::Violao | O::Sanfona => Gesto::Frente,
        _ => Gesto::Solto,
    }
}

fn gesto_esquerdo(o: Objeto) -> Gesto {
    use Objeto as O;
    match o {
        O::Jornal | O::Cesto | O::Livro | O::Pao | O::Tecido | O::Mapa | O::Sanfona => Gesto::Frente,
        O::Violao => Gesto::Fora,
        _ => Gesto::Solto,
    }
}
