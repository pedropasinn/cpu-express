//! Cinco pessoas que voltam. Cada uma espera na plataforma até você poder levá-la.
use crate::trem::{Carro, Tipo};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Quem {
    Cida,
    Anselmo,
    Teo,
    Lia,
    Nono,
}

/// O que a pessoa pede do trem para embarcar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pedido {
    Nada,
    Restaurante,
    Panoramico,
    SemCarga,
    Cauda,
    Frente,
    Dormitorio,
}

impl Pedido {
    pub fn texto(self) -> &'static str {
        match self {
            Self::Nada => "qualquer vagão de gente",
            Self::Restaurante => "vagão de gente ao lado do restaurante",
            Self::Panoramico => "um panorâmico",
            Self::SemCarga => "vagão de gente sem carga ao lado",
            Self::Cauda => "vagão de gente na cauda do trem",
            Self::Frente => "vagão de gente colado na locomotiva",
            Self::Dormitorio => "um dormitório",
        }
    }

    pub fn serve(self, trem: &[Carro], i: usize) -> bool {
        let t = trem[i].tipo;
        let viz = |f: &dyn Fn(Tipo) -> bool| i > 0 && f(trem[i - 1].tipo) || trem.get(i + 1).is_some_and(|c| f(c.tipo));
        t.gente()
            && match self {
                Self::Nada => true,
                Self::Restaurante => viz(&|t| t == Tipo::Restaurante),
                Self::Panoramico => t == Tipo::Panoramico,
                Self::SemCarga => !viz(&Tipo::carga),
                Self::Cauda => i == 0,
                Self::Frente => i + 1 == trem.len(),
                Self::Dormitorio => t == Tipo::Dormitorio,
            }
    }
}

pub struct Capitulo {
    pub de: usize,
    pub para: usize,
    pub pedido: Pedido,
    pub embarque: &'static str,
    pub chegada: &'static str,
}

pub struct Pessoa {
    pub quem: Quem,
    pub nome: &'static str,
    pub oficio: &'static str,
    pub capitulos: [Capitulo; 4],
    /// Locomotiva que a pessoa deixa de presente no fim.
    pub presente: Maquina,
}

const fn c(de: usize, para: usize, pedido: Pedido, embarque: &'static str, chegada: &'static str) -> Capitulo {
    Capitulo { de, para, pedido, embarque, chegada }
}

pub static PESSOAS: [Pessoa; 5] = [
    Pessoa {
        quem: Quem::Cida,
        nome: "Dona Cida",
        oficio: "professora",
        presente: Maquina::Serra,
        capitulos: [
            c(
                1,
                10,
                Pedido::Nada,
                "Trinta anos de sala de aula e nunca vi o mar. Hoje vou só até Morretes, para treinar.",
                "Desceu, comprou um saco de balas de banana e ficou olhando o rio até o trem sumir.",
            ),
            c(
                10,
                13,
                Pedido::Restaurante,
                "Me chamaram para ensinar adultos a ler, no porto. Aceitei antes de ter medo.",
                "Cinco alunos na primeira noite. O mais velho tem 71 e trouxe o próprio lápis, já apontado.",
            ),
            c(
                13,
                1,
                Pedido::SemCarga,
                "Vou buscar meus livros. Preciso de sossego: tenho trinta redações para corrigir.",
                "Uma das redações começava assim: \"Hoje eu li a placa da estação sozinho.\"",
            ),
            c(
                1,
                13,
                Pedido::Restaurante,
                "Desta vez a passagem é só de ida. Trouxe até a samambaia.",
                "Na plataforma, um senhor de 71 anos segurava uma folha onde se lia, bem grande: BEM-VINDA.",
            ),
        ],
    },
    Pessoa {
        quem: Quem::Anselmo,
        nome: "Seu Anselmo",
        oficio: "maquinista aposentado",
        presente: Maquina::Pedreiras,
        capitulos: [
            c(
                2,
                5,
                Pedido::Frente,
                "Conduzi esta linha por 38 anos. Quero sentar onde se escuta a máquina.",
                "\"Está puxando para a esquerda\", ele disse. Ninguém mais tinha notado.",
            ),
            c(
                5,
                0,
                Pedido::Nada,
                "O médico pediu que eu evitasse altura. Não falou nada sobre viaduto.",
                "Saiu do consultório e voltou direto para a estação, só para ver o trem das cinco.",
            ),
            c(
                0,
                7,
                Pedido::Panoramico,
                "Passei a vida olhando os trilhos. Nunca olhei para o lado. Hoje eu quero a janela.",
                "No viaduto ele tirou o boné. \"Então era isso que eles vinham ver.\"",
            ),
            c(
                7,
                2,
                Pedido::Frente,
                "Trouxe uma coisa da oficina velha. É para você, mas só abro quando a gente chegar.",
                "Era a chave de uma locomotiva parada havia vinte anos. \"Ela pega de primeira. Eu cuidei.\"",
            ),
        ],
    },
    Pessoa {
        quem: Quem::Teo,
        nome: "Téo",
        oficio: "contrabaixista",
        presente: Maquina::Porto,
        capitulos: [
            c(
                0,
                9,
                Pedido::Cauda,
                "O contrabaixo ocupa dois lugares e eu pago um. Lá no fundo ninguém repara, né?",
                "Repararam. Ele tocou para a cauda inteira e ninguém cobrou o segundo lugar.",
            ),
            c(
                9,
                13,
                Pedido::Nada,
                "Arrumei um bar que paga em peixe. É um começo.",
                "Tocou para quatro pessoas e um cachorro. O cachorro ficou até o fim.",
            ),
            c(
                13,
                3,
                Pedido::Dormitorio,
                "Virei três noites tocando. Se eu roncar, é em lá menor.",
                "Dormiu a serra inteira e acordou com uma melodia no ritmo das emendas do trilho.",
            ),
            c(
                3,
                13,
                Pedido::Restaurante,
                "Terminei a música. Queria estrear aqui, no meio de gente comendo e conversando.",
                "Chama-se \"Serra Abaixo\". O cozinheiro parou a frigideira para ouvir o final.",
            ),
        ],
    },
    Pessoa {
        quem: Quem::Lia,
        nome: "Lia",
        oficio: "botânica",
        presente: Maquina::Campos,
        capitulos: [
            c(
                0,
                7,
                Pedido::Panoramico,
                "Procuro uma orquídea vista uma única vez, em 1911. Preciso de janela dos dois lados.",
                "Nada de orquídea. Mas anotou onze musgos e voltou com lama até o joelho.",
            ),
            c(
                7,
                4,
                Pedido::Nada,
                "Um telegrafista do Banhado desenhou uma flor no livro de ponto. Quero ver esse livro.",
                "O desenho estava lá, com data e tudo. Ao lado: \"perto da água, onde o trem apita\".",
            ),
            c(
                4,
                8,
                Pedido::SemCarga,
                "Se eu ouvir direito, acho o ponto em que o apito volta da pedra.",
                "Ela ouviu. Desceu com um caderno, uma lanterna e o endereço de um eco.",
            ),
            c(
                8,
                0,
                Pedido::Panoramico,
                "Achei. São sete. Não vou contar onde, nem para você. Só queria dividir a viagem.",
                "No relatório oficial ela escreveu: \"Localidade preservada a pedido das flores.\"",
            ),
        ],
    },
    Pessoa {
        quem: Quem::Nono,
        nome: "Nonô",
        oficio: "nove anos, cartógrafo",
        presente: Maquina::Expresso,
        capitulos: [
            c(
                10,
                6,
                Pedido::Panoramico,
                "Estou fazendo o mapa da linha toda. Minha avó vem junto porque ela tem o dinheiro.",
                "O mapa tem o viaduto, o rio e um dragão. O dragão é \"para completar\".",
            ),
            c(
                6,
                11,
                Pedido::Nada,
                "Falta Saquarema. Minha avó falou que não tem nada lá. É isso que eu quero ver.",
                "Tinha: um poço, três galinhas e um menino que também fazia mapas.",
            ),
            c(
                11,
                1,
                Pedido::Frente,
                "O maquinista sabe o nome de todas as curvas. Preciso perguntar uma por uma.",
                "Anotou 41 curvas. Uma não tinha nome, então agora ela se chama Avó.",
            ),
            c(
                1,
                13,
                Pedido::Restaurante,
                "Acabou o mapa. Vou entregar no porto, que é onde o papel acaba também.",
                "Deixou uma cópia com você. No lugar do dragão, ele desenhou este trem.",
            ),
        ],
    },
];

impl Quem {
    pub fn pessoa(self) -> &'static Pessoa {
        &PESSOAS[self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Maquina {
    #[default]
    Aurora,
    Serra,
    Pedreiras,
    Porto,
    Campos,
    Expresso,
}

pub const MAQUINAS: [Maquina; 6] =
    [Maquina::Aurora, Maquina::Serra, Maquina::Pedreiras, Maquina::Porto, Maquina::Campos, Maquina::Expresso];

impl Maquina {
    pub fn nome(self) -> &'static str {
        match self {
            Self::Aurora => "Vapor Aurora",
            Self::Serra => "Elétrica da Serra",
            Self::Pedreiras => "Vapor das Pedreiras",
            Self::Porto => "Diesel do Porto",
            Self::Campos => "Automotriz dos Campos",
            Self::Expresso => "Vapor Expresso",
        }
    }
    pub fn a_vapor(self) -> bool {
        matches!(self, Self::Aurora | Self::Pedreiras | Self::Expresso)
    }
    /// Boca da chaminé, a partir do engate traseiro e do trilho.
    pub fn chamine(self) -> Option<(i32, i32)> {
        match self {
            Self::Aurora | Self::Pedreiras | Self::Expresso => Some((84, 30)),
            Self::Porto => Some((25, 25)),
            _ => None,
        }
    }
}
