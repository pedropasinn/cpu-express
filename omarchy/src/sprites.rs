//! Inimigos e equipamentos, na paleta e no traço do acervo original (`art`).
//! Todos são desenhados olhando para a esquerda e espelhados quando preciso.
use crate::art::{CoachStyle, EngineStyle};
use crate::canvas::Canvas;
use crate::content::{Foe, Hue, Loco, Wagon};
use crate::theme::{Rgb, Theme, mix};

/// Caixa com contorno, luz em cima e sombra embaixo.
fn plate(c: &mut Canvas, t: &Theme, x: i32, y: i32, w: i32, h: i32, fill: Rgb) {
    c.rect(x, y, w, h, t.ink);
    c.rect(x + 1, y + 1, w - 2, h - 2, fill);
    if h > 4 {
        c.rect(x + 1, y + 1, w - 2, 1, mix(fill, t.white, 0.35));
        c.rect(x + 1, y + h - 2, w - 2, 1, t.dim(fill));
    }
}

/// Paleta dos sprites do jogo, tirada das cores autorais do trem original.
pub fn natural() -> Theme {
    let ink = 0x263738;
    Theme {
        bg: 0x263738,
        fg: 0xf7efd3,
        accent: 0xefc270,
        muted: 0x6c7c6f,
        red: 0xba5a44,
        orange: 0xd88e4f,
        yellow: 0xefc270,
        green: 0x6b9a62,
        cyan: 0x82b5bc,
        blue: 0x4d76a0,
        magenta: 0x96638f,
        brown: 0x8f6446,
        light: false,
        ink,
        panel: 0x2e4142,
        lifted: 0x3c5250,
        white: 0xf7efd3,
        steel: [0x506053, 0x728977, 0xb2bea8],
    }
}

/// Vagão do acervo original que carrega cada comando.
pub fn coach(w: Wagon) -> (CoachStyle, usize) {
    use CoachStyle as C;
    match w {
        Wagon::Kill | Wagon::Dd => (C::Gondola, 0),
        Wagon::Sed => (C::Timber, 0),
        Wagon::Ping | Wagon::History => (C::Mail, 0),
        Wagon::Cat => (C::Livestock, 0),
        Wagon::Ufw => (C::Container, 0),
        Wagon::Fsck => (C::Crane, 0),
        Wagon::Cache => (C::Tank, 0),
        Wagon::Make | Wagon::Rm => (C::Hopper, 0),
        Wagon::Sleep => (C::Refrigerator, 0),
        Wagon::Nice => (C::Dining, 0),
        Wagon::Grep => (C::Coil, 0),
        Wagon::Curl => (C::Autorack, 0),
        Wagon::Sort => (C::Passenger, 0),
        Wagon::Sudo => (C::Observation, 0),
        Wagon::Tee | Wagon::Top => (C::PressureTank, 0),
        Wagon::Cron => (C::Passenger, 2),
        Wagon::Chmod => (C::Sleeper, 0),
        Wagon::Find => (C::Bicycle, 0),
        Wagon::Xargs => (C::Passenger, 1),
        Wagon::Yes => (C::Fair, 0),
    }
}

/// Altura do teto sobre o trilho, onde o equipamento é aparafusado.
fn roof(style: CoachStyle) -> i32 {
    use CoachStyle as C;
    match style {
        C::Gondola => 17,
        C::Timber | C::Coil => 20,
        C::Observation => 25,
        C::Autorack => 24,
        C::Hopper => 22,
        C::Tank | C::PressureTank => 21,
        C::Bicycle => 21,
        _ => 22,
    }
}

pub fn engine(l: Loco) -> EngineStyle {
    match l {
        Loco::Aurora => EngineStyle::Steam,
        Loco::Serra => EngineStyle::RackElectric,
        Loco::Porto => EngineStyle::Diesel,
        Loco::Tux => EngineStyle::ExpressSteam,
    }
}

/// Boca da chaminé, relativa ao engate traseiro da locomotiva.
pub fn chimney(kind: Loco) -> Option<(i32, i32)> {
    match kind {
        Loco::Aurora | Loco::Tux => Some((40, 27)),
        Loco::Porto => Some((12, 25)),
        Loco::Serra => None,
    }
}

/// Equipamento de combate sobre o vagão; `x` é a borda esquerda do corpo de 38 px.
#[allow(clippy::too_many_arguments)]
pub fn equipment(
    c: &mut Canvas,
    t: &Theme,
    w: Wagon,
    level: u8,
    x: i32,
    rail: i32,
    kick: f32,
    flip: bool,
    tint: Option<(Rgb, f32)>,
) {
    let (style, _) = coach(w);
    if !matches!(w, Wagon::Fsck | Wagon::Sleep) {
        let art = gadget(w);
        let gw = art.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
        let gx = x + (38 - gw) / 2;
        let base = rail - roof(style);
        // Base de latão que fixa a peça ao teto
        c.rect(gx + 2, base, gw - 5, 1, t.ink);
        c.rect(gx + 3, base - 1, gw - 7, 1, t.dim(t.yellow));
        let sink = (kick * 2.0).round() as i32;
        let hue = t.hue(w.def().hue);
        c.sprite(art, gx, base - art.len() as i32 + sink, t, hue, flip, tint);
    }
    // Rebites de latão contam o nível na longarina
    for k in 0..i32::from(level) {
        let px = x + 19 - (i32::from(level) - 1) * 2 + k * 4;
        c.rect(px - 1, rail - 7, 3, 3, t.ink);
        c.rect(px - 1, rail - 6, 2, 1, t.yellow);
        c.set(px, rail - 7, t.white);
    }
}

/// Superestrutura de cada comando.
#[rustfmt::skip]
pub fn gadget(w: Wagon) -> &'static [&'static str] {
    match w {
        Wagon::Kill => &[
            ".kkk..............",
            "kllmk.............",
            "klmmmkk...........",
            ".kkmmmmkk.........",
            "...kkmmmmkk.......",
            ".....kkmmmmkkk....",
            ".......kkmmmmmk...",
            "......kAAkkmmmk...",
            ".....kAAAAAkkk....",
            "....kAAAAAAAak....",
        ],
        Wagon::Sed => &[
            "......k.k.k.k.....",
            ".....kwkwkwkwk....",
            "....kwllllllwk....",
            "...kwllllllllwk...",
            "....kllkkkllmk....",
            "...kwlkAAAklmwk...",
            "....klkAAAklmk....",
            "...kwllkkklmmwk...",
            "....kwlllmmmwk....",
            ".kkkkkkkkkkkkkkkk.",
        ],
        Wagon::Ping => &[
            "..kk..........*...",
            ".klk.........k....",
            ".klmk.......kk....",
            ".kllmk....kkk.....",
            "..kllmkkkkkk......",
            "..kkllmmmk........",
            "....kkkkk.........",
            ".......kmk........",
            "......kAAak.......",
            ".....kAAAAak......",
        ],
        Wagon::Cat => &[
            "...k..k...........",
            "..kYkkYk......kk..",
            "..kYYYYk.....kYk..",
            "..kwYkYk......kYk.",
            ".kPYYYYk.kkkkkkYk.",
            "..kkYYYkkYYyYYyk..",
            "....kYYYYYyYYyYk..",
            "....kYYYYYYYYYYk..",
            "....kYkkYkkYkkYk..",
            "...kAAAAAAAAAAAAk.",
        ],
        Wagon::Ufw => &[
            "kkkk..kkkkk..kkkk.",
            "klAk..klAAk..kAak.",
            "klAkkkklAAkkkkAak.",
            "klAAkAAAAkAAAkAak.",
            "kkkkkkkkkkkkkkkkk.",
            "klAAAAklAAAkAAAak.",
            "kkkkkkkkkkkkkkkkk.",
            "kAAklAAAklAAAklak.",
            "kkkkkkkkkkkkkkkkk.",
        ],
        Wagon::Fsck => &[
            "..........kk.kk...",
            "..........klklk...",
            "..........kllmk...",
            "....kkkk...kmk....",
            "...kwwwwk..klk....",
            "...kwRRwk..klk....",
            "..kkRRRRkk.klk....",
            "..kwwRRwwk.klk....",
            "..kAAAAAAkkkkkkk..",
            "..kAAaaAAAAAAaak..",
        ],
        Wagon::Cache => &[
            "...kkkkkkkkkkkk...",
            "..kllAAAAAAAAaak..",
            ".klAAAAAAAAAAAaak.",
            ".klAwkkkkkkkkAaak.",
            ".kAAk*******kAaak.",
            ".kAAk***yyyykAaak.",
            ".kAAkkkkkkkkkAaak.",
            ".kaAAAAAAAAAAaaak.",
            "..kaaaaaaaaaaaak..",
        ],
        Wagon::Make => &[
            "......*...........",
            "...*.OO..*........",
            "...OOYOO.OO.......",
            "..OOYY*YOYO.......",
            ".kkkkkkkkkkkk.....",
            ".kdOY**YOYdmk.kkk.",
            "..kdOYYYOdmkkkmk..",
            "...kddddddmmmmk...",
            "...kAAAAAAkkkk....",
            "..kAAAAAAaak......",
        ],
        Wagon::Sleep => &[
            ".......w..........",
            "....w..C..w.......",
            ".....C.C.C........",
            "...wCCCwCCCw......",
            ".....C.C.C...kk...",
            "....w..C..w.kCCk..",
            ".kkkkkkwkkkkCwCCk.",
            ".kwCCCCCCCCCCCCak.",
            ".kCCCcCCCcCCCcaak.",
            ".kkkkkkkkkkkkkkkk.",
        ],
        Wagon::Nice => &[
            "......kkkkkk......",
            ".....kAAAAAak.....",
            "....kkkkkkkkkk....",
            ".....kOOOOOk......",
            ".....kkOkOOk......",
            ".....kOOOOOk......",
            "......kwwwk.......",
            "....kkAwwwAkk.....",
            "...kAAAAwAAAAkkk..",
            "...kAkAAwAAkAAAOk.",
        ],
        Wagon::Grep => &[
            "kk................",
            "klkk..............",
            "kllwkk............",
            ".kkllwkkk.........",
            "..kwkkllwkkk......",
            "...kk.kkllwkkk....",
            ".........kkllmk...",
            "........kAAkkkk...",
            ".......kAAAAak....",
            "......kAAAAAAak...",
        ],
        Wagon::Curl => &[
            "..kkk.............",
            ".kdddk............",
            ".kddddkk..........",
            "..kkkkNNk.........",
            "......kNNk........",
            ".......kNNk.......",
            "....kk..kNNk......",
            "...kNNkkkkNNk.....",
            "..kNkkAAAAkNNk....",
            ".kNNNNNNNNNNNNnk..",
        ],
        Wagon::Sort => &[
            "..kkkkkkkkkkkkk...",
            "..kNkkkkkkkkkNk...",
            "..kNklllllllkNk...",
            "..kNklllllwkkNk...",
            "..kNkllwwkk.kNk...",
            "..kNkwwkk...kNk...",
            "..kNkkk.....kNk...",
            "..kNk.......kNk...",
            "..kNkAAAAAAAkNk...",
            "..kNkkkkkkkkkNk...",
        ],
        Wagon::Sudo => &[
            ".....k...k...k....",
            "....kYk.kYk.kYk...",
            "....kYYkYYYkYYk...",
            "....kYYYYYYYYyk...",
            "....kYRYYBYYRyk...",
            "....kYYYYYYYyyk...",
            "....kkkkkkkkkkk...",
            "...kPPPPPPPPPPpk..",
            "..kPPPPPPPPPPPPpk.",
        ],
        Wagon::Tee => &[
            ".kkkk........kkkk.",
            "kClCck......kClCck",
            ".kkCCkk....kkCCkk.",
            "...kCCkk..kkCCk...",
            "....kkCCkkCCkk....",
            "......kCCCCk......",
            ".......kCCk.......",
            ".......kCCk.......",
            "......kkCckk......",
            ".....kAAAAaak.....",
        ],
        Wagon::Cron => &[
            ".....kkkkkkk......",
            "...kkwwwkwwwkk....",
            "..kwwwwwkwwwwwk...",
            "..kwwwwwkwwwwwk...",
            ".kwwwwwwkwwwwwwk..",
            ".kkwwwwwkkkkwwkk..",
            ".kwwwwwwwwwwwwwk..",
            "..kwwwwwwwwwwwk...",
            "..kkwwwwkwwwwkk...",
            "...kAkkkkkkkAk....",
        ],
        Wagon::Chmod => &[
            "*.................",
            "***..kkkk.........",
            "*****kllmkkk......",
            "*****w*llmmmk.....",
            "*****w*llmmmk.....",
            "***..kllmkkk......",
            "*.....kkkk........",
            "........kmk.......",
            ".......kAAak......",
            "......kAAAAak.....",
        ],
        Wagon::Find => &[
            "....kkkkk.........",
            "...kwCCCCk........",
            "..kwCCCCCCk.......",
            "..kCCCCCCCk.......",
            "..kCCCCCCCk.......",
            "...kCCCCck........",
            "....kkkkkNk..YY...",
            "........kNNkYYYY..",
            ".........kNkYyYY..",
            "...kGGGGGkkkkkkk..",
        ],
        Wagon::Xargs => &[
            "kkk..kkk..kkk.....",
            "klmkkklmkkklmk....",
            ".klmkkklmkkklmk...",
            "..klmkkklmkkklmk..",
            "...klmkkklmkkklmk.",
            "....kkkkkkkkkkkkk.",
            "....kAAAAAAAAAAak.",
            "....kAYAYAYAYAYak.",
            "....kAAAAAAAAAAak.",
        ],
        Wagon::Yes => &[
            "kkkkkkkkk.........",
            "klllllllmkkkkk....",
            "kkkkkkkkkAAAAAk...",
            "kmmmmmmmkAAAAAAk..",
            "kkkkkkkkkAAkAAAk..",
            "klllllllmAAAAAk...",
            "kkkkkkkkkkkkkk....",
            ".......kkmmk.YyY..",
            "......kAAAAakyYk..",
        ],
        Wagon::Dd => &[
            ".kkkkk............",
            "kdddddkk..........",
            "kdllmmmmkkk.......",
            "kdlmmmmmmmmkkk....",
            ".kklmmmmmmmmmmkk..",
            "...kkkmmmmmmmmmmk.",
            "......kkkmmmmmmmk.",
            ".....kAAAkkmmmmmk.",
            "....kAAAAAAkkkkk..",
            "...kAAAAAAAAAAak..",
        ],
        Wagon::Top => &[
            "......kkkkkk......",
            "....kkPPPPPPkk....",
            "...kPPw****PPpk...",
            "..kPPw******PPpk..",
            "..kPP***ww**PPpk..",
            "..kPP***ww**PPpk..",
            "..kPP*******PPpk..",
            "...kPP*****PPpk...",
            "....kkPPPPppkk....",
            "...kllkkkkkkmmk...",
        ],
        Wagon::History => &[
            "kkkkkk............",
            "kYYYyykk..........",
            ".kkYYyyykk........",
            "...kkYYyyykk......",
            ".....kkkYyyyk.....",
            "........kkYyk.....",
            ".........kYk......",
            "..kkkkkkkkYkkkkk..",
            "..kddddddddddddk..",
            "..kNNNNNNNNNNNnk..",
        ],
        Wagon::Rm => &[
            "......kkkkkkk.....",
            "....kkwwwwwwwkk...",
            "...kwwwwwwwwwwwk..",
            "...kwRRkwwwRRkwk..",
            "...kwRRkwwwRRkwk..",
            "...kwwwwwkwwwwwk..",
            "....kkwwwwwwwkk...",
            ".....kwkwkwkwk....",
            ".....kwkwkwkwk....",
            "...kAAkkkkkkkAak..",
        ],
    }
}

#[rustfmt::skip]
fn foe_art(f: Foe) -> &'static [&'static str] {
    match f {
        Foe::Bug => &[
            ".k..........",
            "..k.kkkkk...",
            "...kRRkRRkk.",
            ".kkRRRkRRRrk",
            "kwkkRRkRRRrk",
            "kkkkkkkkkkk.",
        ],
        Foe::Zombie => &[
            "...kkkkk..",
            "..kGGGGgk.",
            "..kRGRGgk.",
            "..kGGGGgk.",
            "..kGkkGgk.",
            "...kkkkk..",
            "kkkkBBBbk.",
            "GGGGBBBbk.",
            "kkkkBBbbk.",
            "...kBBBbk.",
        ],
        Foe::Leak => &[
            ".....kk......",
            "....kCCk.....",
            "...kCwCCk....",
            "..kCwCCCCk...",
            ".kCCCCCCCck..",
            ".kCkCCkCCck..",
            "kCCCCCCCCcck.",
            "kCCkkkkCCcck.",
            "kkkkkkkkkkkk.",
        ],
        Foe::Fork => &[
            ".kkk....kkk.",
            "kPPpk..kPPpk",
            "kwPwk..kwPwk",
            "kPPpkkkkPPpk",
            ".kkPPPPPPkk.",
            "..kPPPPPpk..",
            "..kPPkPPpk..",
            "..kPPPPPpk..",
        ],
        Foe::Child => &[
            "..kkk...",
            ".kPPpk..",
            ".kwPwpk.",
            ".kPPPpk.",
            "..kkkk..",
        ],
        Foe::Race => &[
            "...kwwk.kwk.",
            "...kwwwkwwk.",
            "....kkkkkk..",
            "..kkYkYkYYk.",
            ".kRkYkYkYYyk",
            "..kkkkkkkkk.",
        ],
        Foe::Deadlock => &[
            "...kkkkkk...",
            "..klkkkklk..",
            "..kk....kk..",
            "..kk....kk..",
            ".kkkkkkkkkk.",
            ".kYYYYYYYyk.",
            ".kYkkYkkYyk.",
            ".kYRkYRkYyk.",
            ".kYYYYYYYyk.",
            ".kYkwkwkkyk.",
            ".kkkkkkkkkk.",
        ],
        Foe::Daemon => &[
            "..k....k.....",
            "..kk..kk.kkk.",
            "..kOOOOkkOok.",
            ".kOYOYOkOok..",
            ".kOOOOOkook..",
            "..kwkwkkok...",
            "..kOOOOkk....",
            "..kOOOOok....",
            "...kOkOk.....",
        ],
        Foe::Heisen => &[
            "...kkkkk...",
            "..kwwwwwk..",
            ".kwkwwkwwk.",
            ".kwkwwkwwk.",
            ".kwwwwwwwk.",
            ".kwwkkwwwk.",
            ".kwwwwwwwk.",
            ".kwkwwkwwk.",
            ".kk.kk.kk..",
        ],
        Foe::Legacy => &[
            ".......kkkkkk......",
            ".....kkNNkNNNkk....",
            "....kNNNNkNNNNnk...",
            "...kNkkkkkkkkkNnk..",
            "...kNNNNkNNNNkNnk..",
            ".kkkNNNNkNNNNkNnk..",
            "kGGkkkkkkkkkkkkkkk.",
            "kkGGGgkGGGGGGgkGGk.",
            "kGGGgkkkkkkkkkkkk..",
            ".kkkk.kGgk..kGgk...",
        ],
        Foe::Oom => &[
            "..kkkkkkkk................",
            ".klllllllwkk..............",
            "kllkkkkkkllwk.............",
            "klk......kklwk............",
            "kk.........klk..kkkkk.....",
            "............kNkkpppppkk...",
            "............kNkppppppppk..",
            "............kNkppkkkkppk..",
            "............kNkpkwwwwkpk..",
            "............kNkpkRwRwkpk..",
            "............kNkpkwwwwkpk..",
            "............kNkpkkwwkkpk..",
            "............kNkppkkkkppk..",
            "...........kwwkkppppppkk..",
            "...........kwwppppppppppk.",
            "............kNkkkppppppppk",
            "............kNk.kpppPpppPk",
            "............kNk.kppPpppPpk",
            "............kNk.kpPpppPppk",
            "............kNk.kPpppPpppk",
            "............kNk.kpppPpppk.",
            "............kNk..kpPpppPk.",
            "............kNk..kPpppPk..",
            "............kNk...kppPk...",
            "............kNk....kPk....",
            ".............k......k.....",
        ],
        Foe::Segfault | Foe::Panic => &[],
    }
}

pub fn foe_hue(f: Foe) -> Hue {
    match f {
        Foe::Bug | Foe::Segfault => Hue::Red,
        Foe::Zombie => Hue::Green,
        Foe::Leak | Foe::Heisen => Hue::Cyan,
        Foe::Fork | Foe::Child | Foe::Oom => Hue::Magenta,
        Foe::Race | Foe::Deadlock => Hue::Yellow,
        Foe::Daemon => Hue::Orange,
        Foe::Legacy => Hue::Brown,
        Foe::Panic => Hue::Blue,
    }
}

pub struct Pose {
    pub x: i32,
    /// Linha dos pés.
    pub y: i32,
    pub age: f32,
    pub flip: bool,
    pub tint: Option<(Rgb, f32)>,
    /// Tamanho relativo: 2 para elites.
    pub big: bool,
    pub phase: u8,
}

pub fn foe(c: &mut Canvas, t: &Theme, f: Foe, p: &Pose) {
    let main = t.hue(foe_hue(f));
    let tint = |col: Rgb| p.tint.map_or(col, |(tc, k)| mix(col, tc, k));
    match f {
        Foe::Segfault => {
            // Corpo em arco saindo da terra, anel por anel.
            let dir = if p.flip { 1.0 } else { -1.0 };
            for i in 0..9 {
                let k = i as f32 / 8.0;
                let sway = (p.age * 3.0 + k * 3.0).sin() * 2.0;
                let bx = p.x as f32 + dir * (k * k * 12.0 - 6.0) + sway * k;
                let by = p.y as f32 + 2.0 - k * 26.0;
                let r = 8 - i / 3;
                let col = if i % 2 == 0 { t.red } else { t.dim(t.red) };
                c.disc(bx as i32, by as i32, r + 1, t.ink);
                c.disc(bx as i32, by as i32, r, tint(col));
            }
            let hx = p.x as f32 + dir * 8.0 + (p.age * 3.0 + 3.0).sin() * 2.0;
            let (hx, hy) = (hx as i32, p.y - 27);
            c.disc(hx, hy, 10, t.ink);
            c.disc(hx, hy, 9, tint(t.red));
            let open = 2 + ((p.age * 5.0).sin() * 2.0) as i32;
            let d = dir as i32;
            for k in 0..9i32 {
                let w = open * (9 - (k - 4).abs()) / 9 + 1;
                c.rect(hx + d * k, hy + 3 - w / 2, 1, w + 2, t.ink);
                if k % 2 == 0 && k > 1 {
                    c.set(hx + d * k, hy + 3 - w / 2, t.white);
                    c.set(hx + d * k, hy + 4 + w / 2, t.white);
                }
            }
            c.disc(hx + d * 2, hy - 4, 2, t.white);
            c.rect(hx + d * 3, hy - 4, 1, 2, t.ink);
        }
        Foe::Panic => {
            // Um monitor possuído com cabos no lugar de tentáculos.
            for i in 0..6 {
                let bx = p.x - 15 + i * 6;
                for j in 0..12 {
                    let s = (p.age * 2.5 + i as f32 + j as f32 * 0.35).sin() * 2.2;
                    let col = if j == 11 { t.yellow } else { t.steel[0] };
                    c.rect(bx + s as i32, p.y - 3 + j, 2, 1, col);
                }
            }
            plate(c, t, p.x - 20, p.y - 34, 40, 32, t.steel[1]);
            let blink = p.phase > 0 && (p.age * (4.0 + f32::from(p.phase) * 4.0)) as i32 % 2 == 0;
            let screen = if blink { t.red } else { t.blue };
            c.rect(p.x - 17, p.y - 31, 34, 23, t.ink);
            c.rect(p.x - 16, p.y - 30, 32, 21, tint(mix(screen, t.ink, 0.35)));
            for (ex, d) in [(-9, 1), (9, -1)] {
                for k in -3..=3 {
                    c.rect(p.x + ex + k, p.y - 23 + k, 2, 1, t.white);
                    c.rect(p.x + ex + k * d * d, p.y - 23 - k, 2, 1, t.white);
                }
            }
            for k in 0..11 {
                let up = if k % 2 == 0 { 0 } else { 2 };
                c.rect(p.x - 11 + k * 2, p.y - 14 + up, 2, 2, t.white);
            }
            for y in (p.y - 29..p.y - 9).step_by(3) {
                for x in p.x - 16..p.x + 16 {
                    c.blend(x, y, t.ink, 0.25);
                }
            }
            c.rect(p.x + 14, p.y - 6, 2, 2, t.red);
        }
        _ => {
            let art = foe_art(f);
            let w = art.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
            let h = art.len() as i32;
            let step = (p.age * 9.0) as i32 % 2;
            let legs = matches!(f, Foe::Bug | Foe::Zombie | Foe::Fork | Foe::Child);
            let base = p.y - h - if legs { 2 } else { 0 };
            if p.big {
                big_sprite(
                    c,
                    t,
                    art,
                    p.x - w,
                    p.y - h * 2 - if legs { 3 } else { 0 },
                    main,
                    p,
                );
            } else {
                c.sprite(art, p.x - w / 2, base, t, main, p.flip, p.tint);
            }
            if legs {
                let k = if p.big { 2 } else { 1 };
                for i in 0..3 {
                    let lx = p.x + (i - 1) * 3 * k + if (i + step) % 2 == 0 { -1 } else { 1 };
                    c.rect(lx, p.y - 2 * k, k, 2 * k, t.ink);
                }
            }
        }
    }
}

fn big_sprite(c: &mut Canvas, t: &Theme, art: &[&str], x: i32, y: i32, main: Rgb, p: &Pose) {
    for (j, row) in art.iter().enumerate() {
        let n = row.len() as i32;
        for (i, ch) in row.bytes().enumerate() {
            if let Some(mut col) = t.ink_of(ch, main) {
                if let Some((tc, k)) = p.tint {
                    col = mix(col, tc, k);
                }
                let xx = if p.flip { n - 1 - i as i32 } else { i as i32 };
                c.rect(x + xx * 2, y + j as i32 * 2, 2, 2, col);
            }
        }
    }
}
