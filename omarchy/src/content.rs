//! Todo o conteúdo do jogo em tabelas: vagões, dotfiles, inimigos, locomotivas e eventos.
use serde::{Deserialize, Serialize};

pub const MAX_LEVEL: u8 = 3;
pub const START_SLOTS: usize = 4;
pub const MAX_SLOTS: usize = 7;

/// Papel visual da cor; o tema do Omarchy decide o tom real.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hue {
    Red,
    Orange,
    Yellow,
    Green,
    Cyan,
    Blue,
    Magenta,
    Brown,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Wagon {
    Kill,
    Sed,
    Ping,
    Cat,
    Ufw,
    Fsck,
    Cache,
    Make,
    Sleep,
    Nice,
    Grep,
    Curl,
    Sort,
    Sudo,
    Tee,
    Cron,
    Chmod,
    Find,
    Xargs,
    Yes,
    Dd,
    Top,
    History,
    Rm,
}

pub struct WagonDef {
    pub id: Wagon,
    pub cmd: &'static str,
    pub name: &'static str,
    /// 0 comum, 1 incomum, 2 raro.
    pub rarity: u8,
    /// Segundos entre disparos; 0 marca um vagão passivo.
    pub cooldown: f32,
    pub power: [f32; 3],
    pub hue: Hue,
    /// `{p}` é trocado pelo poder no nível atual.
    pub desc: &'static str,
    pub man: &'static str,
}

const fn lv(p: f32) -> [f32; 3] {
    [p, p * 1.7, p * 2.8]
}

macro_rules! w {
    ($id:ident $cmd:literal $name:literal rarity $r:literal cd $cd:literal $pow:expr, $hue:ident, $desc:literal, $man:literal) => {
        WagonDef {
            id: Wagon::$id,
            cmd: $cmd,
            name: $name,
            rarity: $r,
            cooldown: $cd,
            power: $pow,
            hue: Hue::$hue,
            desc: $desc,
            man: $man,
        }
    };
}

pub static WAGONS: [WagonDef; 24] = [
    w!(Kill "kill" "Canhão" rarity 0 cd 2.0 lv(7.0), Red, "{p} de dano no inimigo mais próximo.", "Sinal 9. Sem discussão."),
    w!(Sed "sed" "Serra" rarity 0 cd 1.3 lv(4.5), Orange, "{p} de dano no mais próximo. Dobro em quem já agarrou o trem.", "s/bug//g"),
    w!(Ping "ping" "Radar" rarity 0 cd 0.8 lv(2.9), Cyan, "{p} de dano em alvo aleatório, muito rápido.", "64 bytes de dano, ttl=64."),
    w!(Cat "cat" "Gataria" rarity 0 cd 2.6 lv(4.0), Yellow, "Três gatos saltam: {p} de dano cada, alvos diferentes.", "Concatena arranhões."),
    w!(Ufw "ufw" "Muralha" rarity 0 cd 5.0 lv(6.0), Blue, "+{p} de escudo.", "Status: active."),
    w!(Fsck "fsck" "Oficina" rarity 0 cd 6.0 lv(2.0), Green, "Repara {p} de casco.", "Rode desmontado. Ou não."),
    w!(Cache "cache" "Tênder" rarity 0 cd 5.0 [1.0, 1.6, 2.4], Blue, "+{p} de vapor para overclock.", "Memória livre é memória desperdiçada."),
    w!(Make "make" "Fornalha" rarity 0 cd 2.5 lv(9.0), Orange, "Incendeia o alvo: {p} de dano ao longo do tempo.", "-j$(nproc) e reza."),
    w!(Sleep "sleep" "Geladeira" rarity 0 cd 4.0 lv(4.0), Cyan, "Congela 2 inimigos por 3s (metade da velocidade) e causa {p}.", "Só mais cinco minutos."),
    w!(Nice "nice" "Maquinista" rarity 0 cd 0.0 [25.0, 40.0, 55.0], Green, "Passivo: vizinhos dos dois lados recarregam {p}% mais rápido.", "Gentileza gera throughput."),
    w!(Grep "grep" "Arpão" rarity 1 cd 3.2 lv(17.0), Magenta, "{p} de dano no inimigo com mais vida.", "Acha a agulha. Fura a agulha."),
    w!(Curl "curl" "Catapulta" rarity 1 cd 3.5 lv(9.0), Red, "{p} de dano em área.", "... | sh. O que pode dar errado?"),
    w!(Sort "sort" "Guilhotina" rarity 1 cd 2.2 lv(9.0), Magenta, "{p} de dano no mais fraco. Se eliminar, recarrega quase na hora.", "Ordem crescente de sobrevivência."),
    w!(Sudo "sudo" "Autoridade" rarity 1 cd 0.0 [50.0, 80.0, 120.0], Yellow, "Passivo: o PRÓXIMO vagão tem +{p}% de poder.", "Com grandes poderes..."),
    w!(Tee "tee" "Duplicador" rarity 1 cd 0.0 [45.0, 70.0, 100.0], Cyan, "Passivo: repete o disparo do vagão ANTERIOR com {p}% do poder.", "Uma cópia para cada saída."),
    w!(Cron "cron" "Relógio" rarity 1 cd 5.0 [1.0, 1.35, 1.75], Yellow, "Dispara o PRÓXIMO vagão imediatamente (x{p}).", "* * * * * alguma coisa explode."),
    w!(Chmod "chmod" "Holofote" rarity 1 cd 3.6 lv(3.0), Yellow, "{p} de dano e expõe o alvo por 4s: ele sofre +50%.", "777. O número da imprudência."),
    w!(Find "find" "Garimpo" rarity 1 cd 2.8 lv(8.0), Green, "{p} de dano. Cada eliminação rende +1 ciclo.", "find / -name fortuna"),
    w!(Xargs "xargs" "Metralha" rarity 1 cd 4.0 lv(4.5), Red, "{p} de dano em CADA inimigo.", "Um argumento para cada um."),
    w!(Yes "yes" "Matraca" rarity 1 cd 1.6 lv(4.2), Orange, "{p} de dano. Cada disparo na batalha acelera 6% (até 3x).", "y y y y y y y y y y"),
    w!(Dd "dd" "Obus" rarity 2 cd 6.5 lv(44.0), Red, "{p} de dano brutal no mais próximo.", "Confira o of= duas vezes."),
    w!(Top "top" "Reator" rarity 2 cd 2.4 lv(9.0), Magenta, "{p} de dano, até 2,5x conforme a SUA CPU real.", "Compilar kernel virou estratégia."),
    w!(History "history" "Fonógrafo" rarity 2 cd 3.0 [100.0, 140.0, 190.0], Blue, "Repete o último ataque de outro vagão com {p}% do poder.", "!!"),
    w!(Rm "rm -rf" "Aniquilador" rarity 2 cd 9.0 lv(24.0), Red, "{p} de dano em TODOS os inimigos.", "Não existe lixeira."),
];

impl Wagon {
    pub fn def(self) -> &'static WagonDef {
        &WAGONS[self as usize]
    }
    pub fn is_attack(self) -> bool {
        !matches!(
            self,
            Wagon::Ufw
                | Wagon::Fsck
                | Wagon::Cache
                | Wagon::Nice
                | Wagon::Sudo
                | Wagon::Tee
                | Wagon::Cron
                | Wagon::History
        )
    }
    pub fn describe(self, level: u8) -> String {
        let p = self.def().power[(level.clamp(1, MAX_LEVEL) - 1) as usize];
        self.def().desc.replace("{p}", &number(p))
    }
}

/// Número curto com vírgula decimal, como se lê em português.
pub fn number(v: f32) -> String {
    let r = (v * 10.0).round() / 10.0;
    if r >= 10.0 || r.fract() == 0.0 {
        format!("{}", r.round() as i32)
    } else {
        format!("{r:.1}").replace('.', ",")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Dot {
    Bashrc,
    Vimrc,
    Ssh,
    Gitconfig,
    Profile,
    Cache,
    Tmux,
    Xinitrc,
    ZshHistory,
    Env,
    Netrc,
    Xresources,
    Gitignore,
    Nanorc,
    Hypr,
    Cookies,
    Plan,
    Docker,
}

pub struct DotDef {
    pub id: Dot,
    pub file: &'static str,
    pub desc: &'static str,
}

macro_rules! d {
    ($id:ident $f:literal $d:literal) => {
        DotDef {
            id: Dot::$id,
            file: $f,
            desc: $d,
        }
    };
}

pub static DOTS: [DotDef; 18] = [
    d!(Bashrc ".bashrc" "Todos os vagões recarregam 10% mais rápido."),
    d!(Vimrc ".vimrc" "Overclock perfeito causa x2,5 em vez de x2."),
    d!(Ssh ".ssh" "Comece cada batalha com 15 de escudo."),
    d!(Gitconfig ".gitconfig" "Uma vez por batalha, abaixo de 30% do casco: git revert repara 15."),
    d!(Profile ".profile" "+15 de casco máximo."),
    d!(Cache ".cache" "+3 de vapor máximo e comece as batalhas com vapor cheio."),
    d!(Tmux ".tmux.conf" "O último vagão tem +45% de poder."),
    d!(Xinitrc ".xinitrc" "Todos os vagões começam a batalha carregados."),
    d!(ZshHistory ".zsh_history" "A cada 10 disparos, o próximo sai em dobro."),
    d!(Env ".env" "+2 de dano em todo acerto. Não faça commit disso."),
    d!(Netrc ".netrc" "+8 ciclos por batalha vencida."),
    d!(Xresources ".Xresources" "Fogo causa o dobro de dano."),
    d!(Gitignore ".gitignore" "Ignore os 4 primeiros golpes de cada batalha."),
    d!(Nanorc ".nanorc" "O apito recarrega 40% mais rápido."),
    d!(Hypr "hyprland.conf" "Com todos os vagões diferentes: +20% de poder."),
    d!(Cookies "cookies.sqlite" "A cada 4 eliminações, repare 1 de casco."),
    d!(Plan ".plan" "Uma opção a mais em toda recompensa de vagão."),
    d!(Docker ".dockerenv" "O trem sofre 20% menos dano."),
];

impl Dot {
    pub fn def(self) -> &'static DotDef {
        &DOTS[self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Foe {
    Bug,
    Zombie,
    Leak,
    Fork,
    Child,
    Race,
    Deadlock,
    Daemon,
    Heisen,
    Legacy,
    Segfault,
    Oom,
    Panic,
}

pub struct FoeDef {
    pub id: Foe,
    pub name: &'static str,
    pub hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub interval: f32,
    pub air: bool,
    /// Meia largura e altura em pixels virtuais.
    pub half_w: f32,
    pub height: f32,
    /// Custo no orçamento da onda.
    pub cost: f32,
    pub desc: &'static str,
}

macro_rules! f {
    ($id:ident $n:literal hp $hp:literal v $v:literal dmg $dm:literal / $int:literal air $air:literal box $w:literal $h:literal cost $c:literal $d:literal) => {
        FoeDef {
            id: Foe::$id,
            name: $n,
            hp: $hp,
            speed: $v,
            damage: $dm,
            interval: $int,
            air: $air,
            half_w: $w,
            height: $h,
            cost: $c,
            desc: $d,
        }
    };
}

pub static FOES: [FoeDef; 13] = [
    f!(Bug "bug" hp 13.0 v 42.0 dmg 2.0 / 1.6 air false box 6.0 8.0 cost 1.0 "Anda, agarra, morde. O clássico."),
    f!(Zombie "zumbi" hp 20.0 v 24.0 dmg 3.0 / 1.8 air false box 5.0 13.0 cost 2.0 "Processo já morto. Levanta uma vez com 40% da vida."),
    f!(Leak "vazamento" hp 13.0 v 20.0 dmg 2.0 / 1.6 air false box 7.0 9.0 cost 1.8 "Cresce sem parar enquanto ninguém o libera."),
    f!(Fork "fork bomb" hp 16.0 v 32.0 dmg 2.0 / 1.5 air false box 6.0 10.0 cost 2.2 "Ao morrer, vira dois processos filhos."),
    f!(Child "filho" hp 6.0 v 52.0 dmg 1.0 / 1.4 air false box 4.0 6.0 cost 0.6 "Órfão, pequeno e apressado."),
    f!(Race "race condition" hp 7.0 v 115.0 dmg 1.0 / 0.9 air true box 5.0 7.0 cost 1.1 "Chega antes de você perceber."),
    f!(Deadlock "deadlock" hp 24.0 v 38.0 dmg 1.0 / 2.0 air false box 6.0 11.0 cost 2.4 "Trava o vagão que agarrar até ser destruído."),
    f!(Daemon "daemon" hp 17.0 v 46.0 dmg 2.5 / 2.4 air true box 6.0 11.0 cost 2.4 "Fica em segundo plano cuspindo fogo."),
    f!(Heisen "heisenbug" hp 18.0 v 44.0 dmg 3.0 / 1.6 air true box 6.0 10.0 cost 2.4 "Some quando observado: intangível a cada poucos segundos."),
    f!(Legacy "legado" hp 42.0 v 17.0 dmg 5.0 / 2.2 air false box 10.0 13.0 cost 3.6 "Casca grossa: cada acerto perde 2 de dano. Ninguém tem coragem de mexer."),
    f!(Segfault "SEGFAULT" hp 250.0 v 70.0 dmg 5.0 / 2.0 air false box 16.0 34.0 cost 99.0 "Verme que emerge em endereços inválidos e pare bugs."),
    f!(Oom "OOM KILLER" hp 1000.0 v 30.0 dmg 6.0 / 2.6 air true box 14.0 36.0 cost 99.0 "Marca um vagão e o mata por 6s. Faça overclock no vagão marcado para escapar."),
    f!(Panic "KERNEL PANIC" hp 960.0 v 14.0 dmg 7.0 / 2.4 air true box 20.0 38.0 cost 99.0 "not syncing: Attempted to kill init! Trava tudo ao mudar de fase."),
];

impl Foe {
    pub fn def(self) -> &'static FoeDef {
        &FOES[self as usize]
    }
    pub fn boss(self) -> bool {
        matches!(self, Foe::Segfault | Foe::Oom | Foe::Panic)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Loco {
    Aurora,
    Serra,
    Porto,
    Tux,
}

pub struct LocoDef {
    pub id: Loco,
    pub name: &'static str,
    pub prompt: &'static str,
    pub hull: i32,
    pub start: &'static [Wagon],
    pub perk: &'static str,
    pub level: u32,
}

pub static LOCOS: [LocoDef; 4] = [
    LocoDef {
        id: Loco::Aurora,
        name: "Vapor Aurora",
        prompt: "aurora",
        hull: 60,
        start: &[Wagon::Kill, Wagon::Sed],
        perk: "O apito recarrega 25% mais rápido.",
        level: 1,
    },
    LocoDef {
        id: Loco::Serra,
        name: "Elétrica da Serra",
        prompt: "serra",
        hull: 60,
        start: &[Wagon::Ping, Wagon::Cache, Wagon::Kill],
        perk: "Vapor regenera 40% mais rápido.",
        level: 2,
    },
    LocoDef {
        id: Loco::Porto,
        name: "Diesel do Porto",
        prompt: "porto",
        hull: 70,
        start: &[Wagon::Kill, Wagon::Make],
        perk: "+15% de poder, mas os vagões recarregam 8% mais devagar.",
        level: 4,
    },
    LocoDef {
        id: Loco::Tux,
        name: "Expresso Tux",
        prompt: "tux",
        hull: 55,
        start: &[],
        perk: "Começa com 3 vagões sorteados e um dotfile.",
        level: 7,
    },
];

impl Loco {
    pub fn def(self) -> &'static LocoDef {
        &LOCOS[self as usize]
    }
}

/// Vagões liberados desde a primeira viagem; os demais chegam com o nível de maquinista.
pub static UNLOCKS: [(u32, Wagon); 8] = [
    (2, Wagon::Find),
    (3, Wagon::Xargs),
    (3, Wagon::Yes),
    (4, Wagon::Top),
    (5, Wagon::History),
    (6, Wagon::Tee),
    (7, Wagon::Rm),
    (8, Wagon::Sleep),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Eff {
    Gold(i32),
    Hull(i32),
    MaxHull(i32),
    Dotfile,
    Wagon(u8),
    Upgrade,
    LoseWagon,
    Slot,
}

pub struct Choice {
    pub label: &'static str,
    pub hint: &'static str,
    /// Chance de `good`; 1.0 significa sem risco.
    pub odds: f32,
    pub good: &'static [Eff],
    pub good_text: &'static str,
    pub bad: &'static [Eff],
    pub bad_text: &'static str,
}

pub struct Event {
    pub title: &'static str,
    pub text: &'static str,
    pub choices: &'static [Choice],
}

const fn sure(
    label: &'static str,
    hint: &'static str,
    good: &'static [Eff],
    good_text: &'static str,
) -> Choice {
    Choice {
        label,
        hint,
        odds: 1.0,
        good,
        good_text,
        bad: &[],
        bad_text: "",
    }
}

pub static EVENTS: [Event; 11] = [
    Event {
        title: "Pacote suspeito no AUR",
        text: "Na plataforma há uma caixa sem remetente. O PKGBUILD tem 400 linhas e um comentário: \"confia\".",
        choices: &[
            Choice {
                label: "yay -S --noconfirm",
                hint: "60%: vagão raro. 40%: -14 de casco.",
                odds: 0.6,
                good: &[Eff::Wagon(2)],
                good_text: "Era legítimo! O mantenedor só era tímido.",
                bad: &[Eff::Hull(-14)],
                bad_text: "Era um minerador de cripto. Com dinamite.",
            },
            sure(
                "Ler o PKGBUILD",
                "+12 ciclos",
                &[Eff::Gold(12)],
                "Você achou o bug, reportou e ganhou uma gorjeta.",
            ),
        ],
    },
    Event {
        title: "O homem que não sai do Vim",
        text: "Um passageiro está preso no Vim desde 2009. Ele aperta ESC e olha para você com esperança.",
        choices: &[
            sure(
                "Ensinar :q!",
                "Melhora um vagão",
                &[Eff::Upgrade],
                "Ele chora, agradece e regula um dos seus vagões.",
            ),
            sure(
                "Oferecer o nano",
                "+8 de casco",
                &[Eff::Hull(8)],
                "Ele aceita. Em silêncio, solda umas chapas no trem.",
            ),
            sure(
                "Sentar e aprender com ele",
                "+6 de casco máximo, -10 ciclos",
                &[Eff::MaxHull(6), Eff::Gold(-10)],
                "Horas depois você também não sabe sair, mas o trem está mais firme.",
            ),
        ],
    },
    Event {
        title: "Pull request de 14.000 linhas",
        text: "\"Pequeno ajuste de estilo\", diz a descrição. O autor espera na plataforma, sorrindo.",
        choices: &[
            Choice {
                label: "LGTM",
                hint: "50%: +1 vaga no trem. 50%: -16 de casco.",
                odds: 0.5,
                good: &[Eff::Slot],
                good_text: "Contra toda probabilidade, funciona. E veio com um engate extra.",
                bad: &[Eff::Hull(-16)],
                bad_text: "O estilo ajustado era o da caldeira.",
            },
            sure(
                "Revisar linha por linha",
                "-8 de casco, dotfile",
                &[Eff::Hull(-8), Eff::Dotfile],
                "Exaustivo. Na linha 13.998 havia um dotfile esquecido.",
            ),
            sure(
                "Pedir para dividir em partes",
                "Nada acontece",
                &[],
                "Ele nunca mais responde.",
            ),
        ],
    },
    Event {
        title: "node_modules",
        text: "Uma montanha bloqueia os trilhos. Ela pesa mais que o trem. Ela pesa mais que a estação.",
        choices: &[
            sure(
                "rm -rf",
                "-6 de casco, +25 ciclos",
                &[Eff::Hull(-6), Eff::Gold(25)],
                "Você recupera 40 GB e muita sucata vendável.",
            ),
            Choice {
                label: "Procurar algo útil",
                hint: "70%: vagão incomum. 30%: -10 de casco.",
                odds: 0.7,
                good: &[Eff::Wagon(1)],
                good_text: "Entre 900 cópias de left-pad, um vagão inteiro!",
                bad: &[Eff::Hull(-10)],
                bad_text: "Dependência circular. Você passou pelo mesmo lugar três vezes.",
            },
        ],
    },
    Event {
        title: "sudo me faça um sanduíche",
        text: "O vagão-restaurante só atende com privilégios elevados.",
        choices: &[
            sure(
                "sudo sanduíche",
                "+18 de casco",
                &[Eff::Hull(18)],
                "Tudo bem.",
            ),
            sure(
                "Pedir com educação",
                "+15 ciclos",
                &[Eff::Gold(15)],
                "\"Faça você mesmo.\" Mas o cozinheiro deixa cair a carteira.",
            ),
        ],
    },
    Event {
        title: "A máquina do colega",
        text: "\"Na minha máquina funciona\", ele jura. A máquina dele está ali, à venda.",
        choices: &[
            sure(
                "Comprar a máquina dele",
                "-25 ciclos, dotfile",
                &[Eff::Gold(-25), Eff::Dotfile],
                "De fato, nela funciona. O segredo era um dotfile.",
            ),
            Choice {
                label: "Pedir para mostrar",
                hint: "50%: melhora um vagão. 50%: nada.",
                odds: 0.5,
                good: &[Eff::Upgrade],
                good_text: "Funcionou mesmo! Você anota tudo.",
                bad: &[],
                bad_text: "\"Ué, ontem funcionava.\"",
            },
        ],
    },
    Event {
        title: "Deploy de sexta-feira",
        text: "São 17h58 de sexta. O botão é verde. O chefe de estação já foi embora.",
        choices: &[
            Choice {
                label: "Apertar",
                hint: "45%: +60 ciclos. 55%: -15 de casco.",
                odds: 0.45,
                good: &[Eff::Gold(60)],
                good_text: "Nenhum alerta. Você não confia, mas aceita o bônus.",
                bad: &[Eff::Hull(-15)],
                bad_text: "O pager toca. E toca. E toca.",
            },
            sure(
                "Ir para casa",
                "+10 de casco",
                &[Eff::Hull(10)],
                "Sabedoria. O trem descansa no fim de semana.",
            ),
        ],
    },
    Event {
        title: "Distro hopper",
        text: "Ela já trocou de sistema três vezes desde que você chegou. Quer trocar um vagão com você também.",
        choices: &[
            sure(
                "Trocar um vagão sorteado",
                "Perde um vagão, ganha um raro",
                &[Eff::LoseWagon, Eff::Wagon(2)],
                "\"Esse aqui é o definitivo\", ela diz, e já olha para o próximo.",
            ),
            sure(
                "Mostrar o seu Hyprland",
                "+12 ciclos",
                &[Eff::Gold(12)],
                "Ela pede os dotfiles. Paga por eles.",
            ),
        ],
    },
    Event {
        title: "Sexta-feira de ricing",
        text: "Quatro pessoas discutem o raio ideal das bordas. O consenso é impossível.",
        choices: &[
            sure(
                "Raio 0, sem gaps",
                "+8 de casco máximo",
                &[Eff::MaxHull(8)],
                "Compacto. Nada passa entre as chapas.",
            ),
            sure(
                "Raio 12, blur, sombra",
                "Dotfile, -8 de casco máximo",
                &[Eff::Dotfile, Eff::MaxHull(-8)],
                "Lindo. Frágil. Lindo.",
            ),
        ],
    },
    Event {
        title: "O último backup",
        text: "Um cofre empoeirado: \"backup_final_v2_AGORA_VAI.tar.gz\". Ninguém nunca testou a restauração.",
        choices: &[
            Choice {
                label: "tar xzf",
                hint: "65%: +25 de casco. 35%: -8 ciclos.",
                odds: 0.65,
                good: &[Eff::Hull(25)],
                good_text: "Restaurado! Até as chapas antigas voltaram.",
                bad: &[Eff::Gold(-8)],
                bad_text: "gzip: unexpected end of file.",
            },
            sure(
                "Vender como antiguidade",
                "+18 ciclos",
                &[Eff::Gold(18)],
                "Um colecionador adora o nome do arquivo.",
            ),
        ],
    },
    Event {
        title: "Cinco minutos de documentação",
        text: "Uma placa diz: \"Você pode poupar 5 minutos de leitura com apenas 6 horas de depuração\".",
        choices: &[
            sure(
                "RTFM",
                "Melhora um vagão, -4 de casco",
                &[Eff::Upgrade, Eff::Hull(-4)],
                "Estava tudo na página 3.",
            ),
            Choice {
                label: "Depurar por 6 horas",
                hint: "50%: dotfile. 50%: -10 de casco.",
                odds: 0.5,
                good: &[Eff::Dotfile],
                good_text: "Você não achou o bug, mas configurou o editor inteiro.",
                bad: &[Eff::Hull(-10)],
                bad_text: "Era um ponto e vírgula.",
            },
        ],
    },
];

/// Nomes dos três atos, tratados como diretórios do mundo.
pub static ACTS: [(&str, &str); 3] = [
    ("/home", "Campos da Serra"),
    ("/var", "Mangue dos Logs"),
    ("/dev", "Cidade das Máquinas"),
];

pub static STATIONS: [&str; 12] = [
    "Vila Aurora",
    "Pinhal do Shell",
    "Porto Pipe",
    "Serra do Mar",
    "Morro do Inode",
    "Barra do Tab",
    "São Tux",
    "Ponte do Socket",
    "Cais das Conchas",
    "Mirante Root",
    "Vale do Commit",
    "Campo Bin",
];
