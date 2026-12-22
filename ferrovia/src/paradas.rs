//! O que cada parada tem de seu: quem mora ali, o que se leva de lembrança e a cor da banca.
//! Moradores e objetos são ficção do jogo.
use cpu_express::theme::Rgb;

pub struct Parada {
    /// Nome que cabe debaixo de um grupo na plataforma.
    pub curto: &'static str,
    pub morador: &'static str,
    /// Roupa, pele e cabelo do morador.
    pub cores: (Rgb, Rgb, Rgb),
    pub falas: [&'static str; 3],
    pub lembranca: &'static str,
    pub conta: &'static str,
    /// Toldo e mercadoria da banca.
    pub banca: (Rgb, Rgb),
    /// Parede da estação vista da plataforma.
    pub parede: Rgb,
}

macro_rules! p {
    ($curto:expr, $m:expr, $cores:expr, [$a:expr, $b:expr, $c:expr], $l:expr, $conta:expr, $banca:expr, $parede:expr) => {
        Parada {
            curto: $curto,
            morador: $m,
            cores: $cores,
            falas: [$a, $b, $c],
            lembranca: $l,
            conta: $conta,
            banca: $banca,
            parede: $parede,
        }
    };
}

pub static PARADAS: [Parada; 14] = [
    p!(
        "Curitiba",
        "Dirceu, jornaleiro",
        (0x5a6a4c, 0xe0ac7e, 0x6a6a6c),
        [
            "O relógio da torre adianta dois minutos. É de propósito: assim ninguém perde o trem.",
            "Previsão de sol. Eu trouxe casaco, capa e cachecol.",
            "Vendi mais jornal no dia em que o trem atrasou do que na semana inteira."
        ],
        "Cone de pinhão",
        "Ainda quente, num cone feito com o jornal de ontem.",
        (0x2f6655, 0xb0764c),
        0xf0d9a4
    ),
    p!(
        "Pinhais",
        "Neusa, costureira",
        (0xc4573f, 0xa86c48, 0x2b2320),
        [
            "Trem bom é o que passa na hora do café. O seu passou.",
            "Eu conto os vagões. Se der ímpar, chove. Funciona metade das vezes.",
            "Meu neto acha que o maquinista me conhece. Dá uma buzinada, vai."
        ],
        "Retalho de cortina",
        "Sobrou de uma cortina de vagão-dormitório. Tem estrelas miúdas.",
        (0x3f5a78, 0xe0a94c),
        0xc67a5c
    ),
    p!(
        "Piraquara",
        "Seu Olavo, da nascente",
        (0x4c7a94, 0xd79c6c, 0xe8e2d2),
        [
            "A água que Curitiba bebe passa primeiro por aqui. Eu cumprimento cada balde.",
            "Está vendo aquele morro? Não dá para ver. Mas ele está lá.",
            "De manhã a neblina senta no banco antes de mim."
        ],
        "Garrafinha d'água",
        "Água da nascente, com a data escrita a lápis no rótulo.",
        (0xe0a94c, 0x86c4d8),
        0xe9bf62
    ),
    p!(
        "Roça Nova",
        "Bastião, lenhador",
        (0x9c4a3c, 0xe0ac7e, 0x9c4a2c),
        [
            "Daqui para baixo é serra. Segure o chapéu.",
            "O túnel é escuro, mas é curto. A maioria das coisas é assim.",
            "Lenha empilhada direito aguenta até a próxima geada."
        ],
        "Apito de madeira",
        "Tem dois furos e uma nota só, a do trem chegando.",
        (0x6b8a54, 0xc09468),
        0x9a6a48
    ),
    p!(
        "Banhado",
        "Ivone, telegrafista",
        (0x3f7f8c, 0xf0c49a, 0xb9b4ac),
        [
            "O telégrafo está desligado faz anos. Eu ainda respondo.",
            "A garça chega às seis e vai embora com o trem. Nunca comprou passagem.",
            "Já mandei a mesma mensagem três vezes: tudo bem por aqui."
        ],
        "Fita de telegrama",
        "Traço, ponto, traço. Ivone garante que é um elogio.",
        (0x47706c, 0xf4ecd6),
        0xd3d6cc
    ),
    p!(
        "Véu de Noiva",
        "Marlene, fotógrafa",
        (0x8a5f94, 0x7a4c34, 0x2b2320),
        [
            "A cachoeira nunca saiu igual em duas fotos. Eu tenho quatrocentas.",
            "Fique do lado esquerdo. Confie em mim.",
            "Já fotografei onze pedidos de casamento. Dez disseram sim."
        ],
        "Foto molhada",
        "A lente respingou bem na hora. Ficou melhor assim.",
        (0xd9e4ea, 0x5c9cc0),
        0xb9bdb4
    ),
    p!(
        "Cadeado",
        "Horácio, guarda-chaves",
        (0x34444c, 0xd79c6c, 0xe8e2d2),
        [
            "Perguntam se tem cadeado. Tem. Perdi a chave em 1974.",
            "Em dia de nuvem baixa, isto aqui é uma ilha.",
            "Quando você passa no viaduto, eu paro de varrer."
        ],
        "Chave sem porta",
        "Pesada, de ferro. Horácio diz que um dia aparece a porta.",
        (0x8c4438, 0xb9b4a4),
        0xa9a596
    ),
    p!(
        "Marumbi",
        "Janaína, montanhista",
        (0xd98a48, 0xa86c48, 0x2b2320),
        [
            "Subi hoje cedo. Lá de cima o seu trem parece uma lagarta educada.",
            "Regra da montanha: o topo é metade do caminho.",
            "Se vir uma lanterna lá em cima, pisque o farol. É a minha irmã."
        ],
        "Pedrinha do cume",
        "Cinza, com um risco branco. Foi emprestada pela montanha.",
        (0xd98a48, 0x8a8f8c),
        0xb98a5c
    ),
    p!(
        "Eng. Lange",
        "Tomé, desenhista",
        (0xf4efe2, 0xe0ac7e, 0x5a3a24),
        [
            "Desenho esta ponte desde menino. Ela melhorou bastante.",
            "Todo trilho reto é só uma curva com paciência.",
            "O engenheiro errou uma conta em 1884. Não digo onde. A ponte está ótima."
        ],
        "Lápis azul",
        "Gasto até a metade, com uma marca de dente.",
        (0x3f66a0, 0xf4ecd6),
        0xc9b48c
    ),
    p!(
        "Porto de Cima",
        "Dona Alzira, canoeira",
        (0x3f7f78, 0x7a4c34, 0xd8d3c8),
        [
            "Antes do trem, tudo subia a serra no lombo. As mulas aposentaram contentes.",
            "O rio hoje está para conversa.",
            "Se cair o chapéu na água, me avise. Eu sei onde ele vai parar."
        ],
        "Remo de miniatura",
        "Cabe na mão. Serve para mexer café.",
        (0x3f7f78, 0xb58258),
        0xf0e6cc
    ),
    p!(
        "Morretes",
        "Zico, do barreado",
        (0xfaf4e2, 0xd79c6c, 0x2b2320),
        [
            "O barreado ficou doze horas no fogo. Você ficou quarenta segundos na estação. Pense nisso.",
            "Vire o prato. Se cair, a casa paga. Nunca caiu.",
            "Bala de banana não estraga. Também não sobra."
        ],
        "Bala de banana",
        "Embrulhada em papel amarelo. Provavelmente não chega ao porto.",
        (0xe0bd4c, 0xf0cc44),
        0xf4d8a8
    ),
    p!(
        "Saquarema",
        "Guto, catador de caranguejo",
        (0x6b8a54, 0xa86c48, 0x6a4430),
        [
            "Aqui não tem nada, dizem. Tem mangue, tem guará e tem eu.",
            "O caranguejo anda de lado porque não tem pressa de chegar.",
            "Maré cheia às cinco. O trem passa, a água nem repara."
        ],
        "Pena vermelha",
        "De guará. Caiu sozinha e chegou antes do vento.",
        (0xc4573f, 0xe8604c),
        0xa9b89a
    ),
    p!(
        "Alexandra",
        "Nonna Giulia, das uvas",
        (0x6d4a7c, 0xf0c49a, 0xe8e2d2),
        [
            "Minha avó veio da Itália e desceu aqui por engano. Que engano bonito.",
            "Come alguma coisa, você está magro. E o trem também.",
            "A parreira é mais velha do que a estação. Ela que manda."
        ],
        "Rolha escrita",
        "De uma garrafa aberta numa festa. Alguém anotou: \"foi bom\".",
        (0x5a8a54, 0x8a4a7c),
        0xe8c8a0
    ),
    p!(
        "Paranaguá",
        "Jorge, estivador",
        (0x34557c, 0x7a4c34, 0x2b2320),
        [
            "Tudo que chega aqui queria ir para longe. Menos eu.",
            "O mar é a última estação. Ou a primeira, depende do lado.",
            "Navio apita grosso, trem apita fino. De noite eles conversam."
        ],
        "Nó de marinheiro",
        "Um pedaço de corda com um nó que não se desfaz.",
        (0x34557c, 0xd9c08a),
        0xe6d8b8
    ),
];
