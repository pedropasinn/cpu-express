//! Painel de 480×270 pixels virtuais. A cena usa a arte do jogo; a moldura, o tema do Omarchy.
use crate::art;
use crate::battle::{Battle, Car, Kind, SWEET};
use crate::canvas::{Canvas, LINE_H, clip_text, width, wrap};
use crate::content::*;
use crate::game::{Game, Key, PANEL_H, PANEL_W, Screen, choices, clock};
use crate::run::{Item, LAYERS, Phase, Run, Stop};
use crate::save::{unlock_level, xp_for};
use crate::scene::View;
use crate::sprites;
use crate::theme::{Rgb, Theme, mix};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Pick(usize),
    Slot(usize),
    Key(Key),
}

#[derive(Default)]
pub struct Ui {
    pub cursor: usize,
    zones: Vec<(i32, i32, i32, i32, Hit)>,
}

impl Ui {
    pub fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        self.zones
            .iter()
            .rev()
            .find(|z| x >= z.0 && y >= z.1 && x < z.0 + z.2 && y < z.1 + z.3)
            .map(|z| z.4)
    }
}

const SCENE_Y: i32 = 14;
const SCENE_H: i32 = 104;
const BODY: i32 = SCENE_Y + SCENE_H + 1;
const FOOT: i32 = PANEL_H - 13;

/// Pincel com tema e zonas clicáveis.
struct Pen<'a> {
    c: &'a mut Canvas,
    t: Theme,
    soft: Rgb,
    zones: Vec<(i32, i32, i32, i32, Hit)>,
}

impl Pen<'_> {
    fn zone(&mut self, x: i32, y: i32, w: i32, h: i32, hit: Hit) {
        self.zones.push((x, y, w, h, hit));
    }

    fn card(&mut self, x: i32, y: i32, w: i32, h: i32, on: bool) {
        let t = &self.t;
        self.c.rect(x, y, w, h, if on { t.lifted } else { t.panel });
        let edge = if on { t.accent } else { t.lifted };
        self.c.frame(x, y, w, h, edge);
        if on {
            self.c
                .frame(x + 1, y + 1, w - 2, h - 2, mix(t.accent, t.bg, 0.55));
        }
    }

    fn button(&mut self, x: i32, y: i32, s: &str, on: bool, hit: Hit) -> i32 {
        let w = width(s) + 11;
        self.card(x, y, w, 13, on);
        let col = if on { self.t.accent } else { self.t.fg };
        self.c.text(x + 6, y + 3, s, col);
        self.zone(x, y, w, 13, hit);
        x + w + 4
    }

    fn coach(&mut self, x: i32, rail: i32, car: Car, ghost: bool) {
        let natural = sprites::natural();
        let fade = |p: Rgb| if ghost { mix(p, self.t.panel, 0.7) } else { p };
        art::portrait(Ok(sprites::coach(car.wagon)), |dx, dy, p| {
            self.c.set(x + dx, rail + dy, fade(p.0));
        });
        let tint = ghost.then_some((self.t.panel, 0.7));
        sprites::equipment(
            self.c, &natural, car.wagon, car.level, x, rail, 0.0, true, tint,
        );
    }

    fn engine(&mut self, x: i32, rail: i32, loco: Loco, ghost: bool) {
        art::portrait(Err(sprites::engine(loco)), |dx, dy, p| {
            let p = if ghost {
                mix(p.0, self.t.panel, 0.7)
            } else {
                p.0
            };
            self.c.set(x + dx, rail + dy, p);
        });
    }

    fn stars(&mut self, x: i32, y: i32, level: u8) {
        for k in 0..MAX_LEVEL {
            let col = if k < level {
                self.t.yellow
            } else {
                self.t.lifted
            };
            self.c.rect(x + i32::from(k) * 4, y, 3, 3, col);
        }
    }

    fn rarity(&self, w: Wagon) -> (Rgb, &'static str) {
        match w.def().rarity {
            0 => (self.soft, "comum"),
            1 => (self.t.cyan, "incomum"),
            _ => (self.t.magenta, "raro"),
        }
    }

    fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, k: f32, col: Rgb) {
        self.c.rect(x, y, w, h, self.t.lifted);
        let fill = (w as f32 * k.clamp(0.0, 1.0)).round() as i32;
        self.c.rect(x, y, fill, h, col);
    }
}

pub fn draw(g: &mut Game, c: &mut Canvas) {
    let t = g.theme.clone();
    let mut p = Pen {
        soft: mix(t.fg, t.bg, 0.32),
        t,
        c,
        zones: Vec::new(),
    };
    p.c.rect(0, 0, PANEL_W, PANEL_H, p.t.bg);
    header(g, &mut p);
    match g.screen {
        Screen::Manual => manual(g, &mut p),
        Screen::Help => help(&mut p),
        _ => {
            stage(g, &mut p);
            match (&g.run, g.screen) {
                (Some(run), Screen::Train) => train(g, run, &mut p),
                (Some(run), _) => body(g, run, &mut p),
                (None, _) => depot(g, &mut p),
            }
        }
    }
    footer(g, &mut p);
    p.c.frame(0, 0, PANEL_W, PANEL_H, p.t.accent);
    if g.confirm {
        let s = "Abandonar esta viagem?  s = sim   outra tecla = não";
        let w = width(s) + 20;
        let x = (PANEL_W - w) / 2;
        p.c.rect(x, 124, w, 26, p.t.bg);
        p.c.frame(x, 124, w, 26, p.t.red);
        p.c.text(x + 10, 134, s, p.t.fg);
        p.zones.clear();
        p.zone(0, 0, PANEL_W, PANEL_H, Hit::Key(Key::Esc));
        p.zone(x, 124, w / 2, 26, Hit::Key(Key::Char('s')));
    }
    g.ui.zones = p.zones;
}

fn header(g: &Game, p: &mut Pen) {
    let t = p.t.clone();
    let mut x = p.c.text(6, 4, "cpu-express", t.accent);
    if let Some(run) = &g.run {
        let (dir, name) = ACTS[run.act];
        x = p.c.text(x + 6, 4, dir, t.green);
        let place = if run.at.is_some() {
            run.station()
        } else {
            name
        };
        p.c.text(x + 6, 4, place, p.soft);
        let hull = run.battle.as_ref().map_or(run.hull, |b| b.hull);
        let mut parts = vec![
            (format!("◆{}", run.gold), t.yellow),
            (
                format!("♥{}/{}", hull.ceil() as i32, run.max_hull as i32),
                if hull / run.max_hull < 0.35 {
                    t.red
                } else {
                    t.fg
                },
            ),
        ];
        if run.nice > 0 {
            parts.push((format!("nice {}", run.nice), t.orange));
        }
        if g.meta.auto {
            parts.push(("autopilot".into(), t.green));
        }
        if g.paused {
            parts.push(("PAUSADO".into(), t.red));
        }
        let mut x = PANEL_W - 6;
        for (s, col) in parts {
            p.c.text_right(x, 4, &s, col);
            x -= width(&s) + 9;
        }
    } else {
        let s = format!("maquinista nível {}", g.meta.level());
        p.c.text_right(PANEL_W - 6, 4, &s, p.soft);
    }
}

fn footer(g: &Game, p: &mut Pen) {
    use Key::*;
    let run = g.run.as_ref();
    let fight = run.is_some_and(|r| r.battle.is_some());
    let keys: Vec<(&str, &str, Key)> = match g.screen {
        Screen::Help => vec![("Esc", "voltar", Esc)],
        Screen::Manual => vec![("hjkl", "navegar", Right), ("Esc", "voltar", Esc)],
        Screen::Train => vec![
            ("H/L", "mover vagão", Char('L')),
            ("x", "vender", Char('x')),
            ("R", "abandonar viagem", Char('R')),
            ("Tab", "voltar", Tab),
        ],
        Screen::Main if fight => vec![
            ("1-7", "overclock", Char('0')),
            ("Espaço", "apito", Char(' ')),
            ("p", "pausa", Char('p')),
            ("a", "autopilot", Char('a')),
            ("?", "ajuda", Char('?')),
            ("Esc", "fechar", Esc),
        ],
        Screen::Main if run.is_some() => vec![
            ("Enter", "escolher", Enter),
            ("Tab", "trem", Tab),
            ("b", "manual", Char('b')),
            ("a", "autopilot", Char('a')),
            ("?", "ajuda", Char('?')),
            ("Esc", "fechar", Esc),
        ],
        Screen::Main => vec![
            ("Enter", "embarcar", Enter),
            ("jk", "dificuldade", Up),
            ("b", "manual", Char('b')),
            (
                "m",
                if g.meta.muted { "ligar som" } else { "mudo" },
                Char('m'),
            ),
            ("?", "ajuda", Char('?')),
            ("Esc", "fechar", Esc),
        ],
    };
    p.c.rect(0, FOOT, PANEL_W, 13, p.t.panel);
    let mut x = 6;
    for (key, what, k) in keys {
        let x0 = x;
        x = p.c.text(x, FOOT + 3, key, p.t.accent);
        x = p.c.text(x + 4, FOOT + 3, what, p.soft);
        p.zone(x0 - 2, FOOT, x - x0 + 4, 13, Hit::Key(k));
        x += 13;
    }
}

fn stage(g: &Game, p: &mut Pen) {
    let v = View {
        w: PANEL_W,
        h: SCENE_H,
        rail: SCENE_H - 13,
        panel: true,
    };
    let (loco, cars) = g.train();
    let run = g.run.as_ref();
    p.c.window(0, SCENE_Y, PANEL_W, SCENE_H, |c| {
        g.scene.draw(c, &v, loco, &cars, run);
        let ink = sprites::natural();
        if let Some(b) = run.and_then(|r| r.battle.as_ref()) {
            let (label, col) = match b.boss() {
                Some(e) => (e.kind.def().name.to_string(), ink.red),
                None if b.kind == Kind::Elite => ("processo descontrolado".into(), ink.orange),
                None if b.kind == Kind::Boss => ("fim da linha".into(), ink.red),
                None => ("trecho infestado".into(), ink.yellow),
            };
            c.rect(149, 6, 182, 6, ink.ink);
            c.rect(150, 7, (180.0 * b.progress()) as i32, 4, col);
            c.text_outline(240 - width(&label) / 2, 14, &label, ink.white, ink.ink);
        }
        if run.is_none() {
            let s = "CPU EXPRESS";
            let x = 240 - width(s) * 3 / 2;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (2, 2)] {
                c.text_big(x + dx * 2, 9 + dy * 2, s, ink.ink, 3);
            }
            c.text_big(x, 9, s, ink.white, 3);
        }
        g.scene.draw_banner(c, &v);
    });
    p.c.rect(0, SCENE_Y - 1, PANEL_W, 1, p.t.lifted);
    p.c.rect(0, BODY - 1, PANEL_W, 1, p.t.lifted);
}

fn title(p: &mut Pen, s: &str, sub: &str) {
    p.c.text(8, BODY + 4, s, p.t.fg);
    p.c.text_right(PANEL_W - 8, BODY + 4, sub, p.soft);
}

fn body(g: &Game, run: &Run, p: &mut Pen) {
    let cur = g.ui.cursor.min(choices(run).len().saturating_sub(1));
    match &run.phase {
        Phase::Battle => match &run.battle {
            Some(b) => battle(g, run, b, p),
            None => title(p, "Preparando o trecho...", ""),
        },
        Phase::Map => map(run, cur, p),
        Phase::Cars(offers) => {
            title(p, "Engate um vagão", "um só; os outros ficam na estação");
            let n = offers.len() as i32;
            for (i, car) in offers.iter().enumerate() {
                let w = (PANEL_W - 12 - (n - 1) * 4) / n.max(3);
                car_card(p, run, *car, 6 + i as i32 * (w + 4), BODY + 15, w, cur == i);
                p.zone(6 + i as i32 * (w + 4), BODY + 15, w, 104, Hit::Pick(i));
            }
            let i = offers.len();
            p.button(
                6,
                FOOT - 15,
                "Seguir sem engatar (+8◆)",
                cur == i,
                Hit::Pick(i),
            );
        }
        Phase::Dots(dots) => {
            title(p, "Escolha um dotfile", "vale até o fim da viagem");
            for (i, d) in dots.iter().enumerate() {
                let (x, w) = (6 + i as i32 * 157, 153);
                p.card(x, BODY + 17, w, 84, cur == i);
                scroll(p, x + w / 2 - 8, BODY + 24, p.t.yellow);
                p.c.text_center(x + w / 2, BODY + 46, d.def().file, p.t.green);
                p.c.paragraph(x + 8, BODY + 60, w - 14, d.def().desc, p.t.fg);
                p.zone(x, BODY + 17, w, 84, Hit::Pick(i));
            }
            let i = dots.len();
            p.button(6, FOOT - 15, "Deixar para trás", cur == i, Hit::Pick(i));
        }
        Phase::Replace(new) => {
            let what = format!(
                "Trem cheio: quem sai para o {} entrar?",
                new.wagon.def().cmd
            );
            title(p, &what, "o que sai é vendido");
            cars_row(p, &run.cars, cur, BODY + 16);
            let y = BODY + 78;
            line_about(p, *new, "entra", 8, y);
            if let Some(old) = run.cars.get(cur) {
                line_about(p, *old, "sai", 8, y + 21);
            }
            let s = format!("Vender o novo (+{}◆)", Run::sell_price(*new));
            let i = run.cars.len();
            p.button(6, FOOT - 15, &s, cur == i, Hit::Pick(i));
        }
        Phase::Upgrade => {
            title(p, "Melhore um vagão", "o nível máximo é 3");
            upgrade(run, cur, p);
            let i = run.cars.len();
            p.button(6, FOOT - 15, "Dispensar", cur == i, Hit::Pick(i));
        }
        Phase::Workshop => {
            title(
                p,
                "Oficina: um serviço só",
                "melhore um vagão ou repare o casco",
            );
            upgrade(run, cur, p);
            let i = run.cars.len();
            let gain = (run.max_hull * 0.4).round().min(run.max_hull - run.hull) as i32;
            let s = format!("Reparar +{gain}♥");
            let x = p.button(6, FOOT - 15, &s, cur == i, Hit::Pick(i));
            p.button(
                x,
                FOOT - 15,
                "Seguir viagem",
                cur == i + 1,
                Hit::Pick(i + 1),
            );
        }
        Phase::Shop(offers) => {
            title(p, "Mercado da estação", "");
            for (i, o) in offers.iter().enumerate() {
                let y = BODY + 16 + i as i32 * 12;
                let on = cur == i;
                let poor = o.price > run.gold;
                if on {
                    p.c.rect(6, y - 2, 196, 12, p.t.lifted);
                    p.c.rect(6, y - 2, 2, 12, p.t.accent);
                }
                let (s, col) = match &o.item {
                    Item::Car(c) => {
                        let lv = if c.level > 1 {
                            format!(" nv{}", c.level)
                        } else {
                            String::new()
                        };
                        (
                            format!("vagão {}{lv}", c.wagon.def().cmd),
                            p.rarity(c.wagon).0,
                        )
                    }
                    Item::Dot(d) => (d.def().file.to_string(), p.t.green),
                    Item::Repair => ("reparo +15♥".into(), p.t.fg),
                    Item::Slot => ("+1 vaga no trem".into(), p.t.fg),
                };
                let col = if o.sold { p.t.lifted } else { col };
                p.c.text(12, y, &s, col);
                let (s, col) = if o.sold {
                    ("vendido".to_string(), p.t.lifted)
                } else {
                    (
                        format!("{}◆", o.price),
                        if poor { p.t.red } else { p.t.yellow },
                    )
                };
                p.c.text_right(198, y, &s, col);
                p.zone(6, y - 2, 196, 12, Hit::Pick(i));
            }
            let i = offers.len();
            let y = BODY + 17 + i as i32 * 12;
            if cur == i {
                p.c.rect(6, y - 2, 196, 12, p.t.lifted);
                p.c.rect(6, y - 2, 2, 12, p.t.accent);
            }
            p.c.text(
                12,
                y,
                "Partir →",
                if cur == i { p.t.accent } else { p.t.fg },
            );
            p.zone(6, y - 2, 196, 12, Hit::Pick(i));
            match offers.get(cur).map(|o| &o.item) {
                Some(Item::Car(c)) => car_card(p, run, *c, 212, BODY + 6, 262, false),
                Some(Item::Dot(d)) => {
                    p.c.text(214, BODY + 20, d.def().file, p.t.green);
                    p.c.paragraph(214, BODY + 34, 250, d.def().desc, p.t.fg);
                }
                Some(Item::Repair) => {
                    p.c.paragraph(
                        214,
                        BODY + 20,
                        250,
                        "Solda, chapa e silêncio. O preço sobe a cada reparo.",
                        p.t.fg,
                    );
                }
                Some(Item::Slot) => {
                    let s = format!(
                        "Engate extra: o trem passa a levar {} vagões.",
                        run.slots + 1
                    );
                    p.c.paragraph(214, BODY + 20, 250, &s, p.t.fg);
                }
                None => {
                    p.c.paragraph(
                        214,
                        BODY + 20,
                        250,
                        "Próxima parada: decidir o caminho no mapa.",
                        p.soft,
                    );
                }
            }
        }
        Phase::Event(id) => {
            let e = &EVENTS[*id];
            title(p, e.title, "");
            let n = p.c.paragraph(8, BODY + 18, PANEL_W - 16, e.text, p.soft);
            let mut y = BODY + 24 + n * LINE_H;
            for (i, ch) in e.choices.iter().enumerate() {
                let can = run.affordable(ch);
                p.card(6, y, PANEL_W - 12, 24, cur == i);
                p.c.text(14, y + 4, ch.label, if can { p.t.fg } else { p.t.muted });
                let hint = if can {
                    ch.hint.to_string()
                } else {
                    format!("{} (faltam ciclos)", ch.hint)
                };
                p.c.text(14, y + 14, &hint, if can { p.t.yellow } else { p.t.muted });
                p.zone(6, y, PANEL_W - 12, 24, Hit::Pick(i));
                y += 27;
            }
        }
        Phase::Told { event, text } => {
            title(p, EVENTS[*event].title, "");
            p.c.paragraph(8, BODY + 24, PANEL_W - 16, text, p.t.fg);
            p.button(6, FOOT - 15, "Seguir viagem", true, Hit::Pick(0));
        }
        Phase::Over { won } => over(g, run, *won, p),
    }
}

fn scroll(p: &mut Pen, x: i32, y: i32, col: Rgb) {
    let t = p.t.clone();
    p.c.rect(x, y, 16, 18, t.ink);
    p.c.rect(x + 1, y + 1, 14, 16, t.white);
    for k in 0..5 {
        let w = [10, 7, 9, 5, 8][k as usize];
        p.c.rect(x + 3, y + 3 + k * 3, w, 1, t.steel[0]);
    }
    p.c.rect(x + 11, y + 11, 4, 6, col);
}

fn car_card(p: &mut Pen, run: &Run, car: Car, x: i32, y: i32, w: i32, on: bool) {
    p.card(x, y, w, 104, on);
    let def = car.wagon.def();
    p.coach(x + 6, y + 38, car, false);
    let (col, rank) = p.rarity(car.wagon);
    let tx = x + 52;
    let cols = ((x + w - tx - 3) / 6) as usize;
    p.c.text(tx, y + 7, &clip_text(def.cmd, cols), p.t.green);
    p.c.text(tx, y + 17, &clip_text(def.name, cols), p.t.fg);
    p.c.text(tx, y + 27, rank, col);
    p.stars(tx, y + 38, car.level);
    let desc = car.wagon.describe(car.level);
    let n = p.c.paragraph(x + 6, y + 47, w - 10, &desc, p.t.fg);
    let own = run
        .cars
        .iter()
        .find(|c| c.wagon == car.wagon && c.level < MAX_LEVEL);
    let foot = match own {
        Some(o) => Some((
            format!(
                "Junta com o seu: nível {}",
                (o.level + car.level).min(MAX_LEVEL)
            ),
            p.t.yellow,
        )),
        None if run.cars.len() >= run.slots => Some(("Trem cheio: troca um".into(), p.t.orange)),
        None if def.cooldown > 0.0 => Some((format!("a cada {}s", number(def.cooldown)), p.soft)),
        None => None,
    };
    if let Some((s, col)) = foot
        && n <= 5
    {
        let lines = wrap(&s, ((w - 10) / 6) as usize);
        let y0 = y + 101 - lines.len() as i32 * LINE_H;
        if y0 >= y + 47 + n * LINE_H {
            p.c.paragraph(x + 6, y0, w - 10, &s, col);
        }
    }
}

/// Fichas dos vagões na mesma ordem do trem.
fn cars_row(p: &mut Pen, cars: &[Car], cur: usize, y: i32) {
    for (i, car) in cars.iter().enumerate() {
        let x = 6 + i as i32 * 67;
        p.card(x, y, 65, 58, cur == i);
        p.c.text(
            x + 5,
            y + 4,
            &format!("{} {}", i + 1, car.wagon.def().cmd),
            p.t.fg,
        );
        p.coach(x + 13, y + 51, *car, false);
        p.zone(x, y, 65, 58, Hit::Pick(i));
    }
}

fn line_about(p: &mut Pen, car: Car, tag: &str, x: i32, y: i32) {
    let col = if tag == "sai" { p.t.red } else { p.t.green };
    let head = format!("{tag} {} nv{}", car.wagon.def().cmd, car.level);
    let end = p.c.text(x, y, &head, col);
    let left = PANEL_W - 8 - end - 8;
    p.c.paragraph(end + 8, y, left, &car.wagon.describe(car.level), p.t.fg);
}

fn upgrade(run: &Run, cur: usize, p: &mut Pen) {
    cars_row(p, &run.cars, cur, BODY + 16);
    let y = BODY + 79;
    let Some(car) = run.cars.get(cur) else { return };
    if car.level >= MAX_LEVEL {
        p.c.text(8, y, "Já está no nível máximo.", p.t.orange);
        return;
    }
    let next = Car {
        level: car.level + 1,
        ..*car
    };
    line_about(p, *car, "hoje", 8, y);
    line_about(p, next, "depois", 8, y + 20);
}

fn battle(g: &Game, run: &Run, b: &Battle, p: &mut Pen) {
    let y = BODY + 5;
    for (i, car) in run.cars.iter().enumerate() {
        let x = 6 + i as i32 * 67;
        let s = &b.slots[i];
        let locked = b.locked(i);
        let ready = car.wagon.def().cooldown > 0.0 && s.charge >= SWEET && !locked;
        let doomed = b.doomed.is_some_and(|d| d.0 == i);
        p.card(x, y, 65, 74, ready && b.steam >= 1.0);
        let key = if ready { p.t.yellow } else { p.soft };
        p.c.text(x + 5, y + 5, &format!("{}", i + 1), key);
        p.c.text(x + 17, y + 5, car.wagon.def().cmd, p.t.fg);
        p.coach(x + 13, y + 52, *car, locked);
        if car.wagon.def().cooldown > 0.0 {
            let col = if locked {
                p.t.red
            } else if ready {
                p.t.yellow
            } else {
                p.t.cyan
            };
            p.bar(x + 5, y + 60, 55, 5, s.charge.min(1.0), col);
            // A janela perfeita começa neste risco.
            p.c.rect(x + 5 + (55.0 * SWEET) as i32, y + 58, 1, 9, p.t.fg);
        } else {
            p.c.text(x + 5, y + 60, "passivo", p.soft);
        }
        if doomed {
            p.c.frame(x, y, 65, 74, p.t.red);
            p.c.rect(x + 3, y + 24, 59, 11, p.t.red);
            p.c.text(x + 6, y + 26, "SALVE-ME!", p.t.bg);
        } else if locked {
            p.c.rect(x + 9, y + 24, 47, 11, p.t.bg);
            p.c.text(x + 12, y + 26, "travado", p.t.red);
        }
        p.zone(x, y, 65, 74, Hit::Slot(i));
    }
    let y = y + 82;
    p.c.text(8, y, "vapor", p.soft);
    let n = b.max_steam.max(1.0) as i32;
    for k in 0..n {
        p.bar(44 + k * 13, y, 11, 7, b.steam - k as f32, p.t.cyan);
    }
    let x = 44 + n * 13 + 14;
    p.c.text(x, y, "apito", p.soft);
    let k = 1.0 - b.whistle / b.whistle_max.max(0.1);
    p.bar(
        x + 36,
        y,
        70,
        7,
        k,
        if k >= 1.0 { p.t.yellow } else { p.t.accent },
    );
    p.zone(x, y - 3, 108, 13, Hit::Key(Key::Char(' ')));
    if b.shield >= 1.0 {
        p.c.text(
            x + 118,
            y,
            &format!("⛨{} de escudo", b.shield as i32),
            p.t.blue,
        );
    }
    let cpu = format!("CPU {}%", (b.cpu * 100.0) as i32);
    p.c.text_right(PANEL_W - 8, y, &cpu, p.soft);
    prompt(p, run, 8, y + 14);
    // Quem joga pela primeira vez aprende uma coisa por vez, dentro da batalha.
    let latched = b.enemies.iter().any(|e| e.latched && !e.kind.boss());
    let tip = if g.meta.auto {
        "O autopilot decide e rende metade da experiência. Aperte a para assumir."
    } else if b.doomed.is_some() {
        "O OOM KILLER marcou um vagão: faça overclock nele para salvá-lo!"
    } else if latched && b.whistle <= 0.0 {
        "Agarraram o trem! Espaço apita e arremessa todos para longe."
    } else if g.meta.runs < 3 || b.steam >= b.max_steam {
        "Barra amarela? Aperte o número do vagão: dispara agora com força dobrada."
    } else {
        ""
    };
    p.c.text(8, y + 28, tip, p.t.yellow);
}

/// O trem escrito como o shell o leria.
fn prompt(p: &mut Pen, run: &Run, x: i32, y: i32) {
    let mut x = p.c.text(x, y, "$ ", p.t.accent);
    for car in &run.cars {
        let col = p.t.hue(car.wagon.def().hue);
        x = p.c.text(x, y, car.wagon.def().cmd, col);
        x = p.c.text(x, y, " | ", p.soft);
    }
    p.c.text(x, y, run.loco.def().prompt, p.t.fg);
}

#[rustfmt::skip]
fn stop_icon(s: Stop) -> &'static [&'static str] {
    match s {
        Stop::Battle => &["k.....k", ".k...k.", "..k.k..", "...k...", "..k.k..", "kk...kk", "kk...kk"],
        Stop::Elite => &["k.....k", "kk.k.kk", "kkkkkkk", "k.kkk.k", "kkkkkkk", ".kk.kk.", "..kkk.."],
        Stop::Shop => &[".kkkkk.", "k.k.k.k", "kkkkkkk", ".k...k.", ".k.kkk.", ".k.k.k.", ".kkkkk."],
        Stop::Workshop => &[".kk.kk.", "kk...kk", "kk...kk", ".kkkkk.", "..kkk..", "..kkk..", "..kkk.."],
        Stop::Event => &["..kkk..", ".kk.kk.", "....kk.", "...kk..", "...k...", ".......", "...k..."],
        Stop::Treasure => &[".kkkkk.", "k.....k", "kkkkkkk", "kkk.kkk", "kkk.kkk", "kkkkkkk", "kkkkkkk"],
        Stop::Boss => &[".kkkkk.", "kkkkkkk", "k..k..k", "k..k..k", "kkkkkkk", ".kkkkk.", ".k.k.k."],
    }
}

fn stop_color(t: &Theme, s: Stop) -> Rgb {
    match s {
        Stop::Battle => t.fg,
        Stop::Elite => t.orange,
        Stop::Shop => t.yellow,
        Stop::Workshop => t.green,
        Stop::Event => t.magenta,
        Stop::Treasure => t.cyan,
        Stop::Boss => t.red,
    }
}

fn map(run: &Run, cur: usize, p: &mut Pen) {
    let t = p.t.clone();
    let options = run.options();
    let next = run.next_layer();
    let (dir, name) = ACTS[run.act];
    title(
        p,
        &format!("Para onde? {dir} — {name}"),
        &format!("ato {} de 3", run.act + 1),
    );
    let top = BODY + 17;
    let spot = |l: usize, n: usize| {
        let rows = run.map[l].len() as i32;
        let x = 24 + l as i32 * 61;
        let y = top + 40 + (2 * n as i32 - rows + 1) * 13;
        (x, y)
    };
    for l in 0..LAYERS - 1 {
        for (n, node) in run.map[l].iter().enumerate() {
            let (x0, y0) = spot(l, n);
            for m in &node.next {
                let (x1, y1) = spot(l + 1, *m);
                let here = run.at == Some((l, n));
                let col = if here && options.get(cur) == Some(m) {
                    t.accent
                } else if here {
                    t.fg
                } else if l < next {
                    t.lifted
                } else {
                    mix(t.muted, t.bg, 0.3)
                };
                p.c.line(x0 + 10, y0, x1 - 10, y1, col);
                // Dormentes: o caminho é uma ferrovia.
                for k in 1..5 {
                    let (sx, sy) = (x0 + 10 + (x1 - x0 - 20) * k / 5, y0 + (y1 - y0) * k / 5);
                    p.c.rect(sx, sy - 1, 1, 3, col);
                }
            }
        }
    }
    for (l, layer) in run.map.iter().enumerate() {
        for (n, node) in layer.iter().enumerate() {
            let (x, y) = spot(l, n);
            let pick = (l == next)
                .then(|| options.iter().position(|o| *o == n))
                .flatten();
            let past = l < next;
            let on = pick == Some(cur);
            let here = run.at == Some((l, n));
            let mut col = stop_color(&t, node.stop);
            if past || (l == next && pick.is_none()) {
                col = mix(col, t.bg, 0.7);
            }
            p.c.rect(x - 9, y - 7, 19, 15, if on { t.lifted } else { t.bg });
            let edge = if on {
                t.accent
            } else if here {
                t.fg
            } else if pick.is_some() {
                t.muted
            } else {
                t.lifted
            };
            p.c.frame(x - 9, y - 7, 19, 15, edge);
            for (j, row) in stop_icon(node.stop).iter().enumerate() {
                for (i, ch) in row.bytes().enumerate() {
                    if ch == b'k' {
                        p.c.set(x - 3 + i as i32, y - 3 + j as i32, col);
                    }
                }
            }
            if let Some(i) = pick {
                p.c.text(
                    x - 2,
                    y - 17,
                    &format!("{}", i + 1),
                    if on { t.accent } else { p.soft },
                );
                p.zone(x - 13, y - 18, 27, 28, Hit::Pick(i));
            }
        }
    }
    if let Some(n) = options.get(cur) {
        let node = &run.map[next][*n];
        let y = FOOT - 24;
        p.c.rect(1, y - 5, PANEL_W - 2, 1, t.lifted);
        let x = p.c.text(8, y, node.stop.label(), stop_color(&t, node.stop));
        p.c.text(x + 8, y, STATIONS[node.station], t.fg);
        p.c.text(8, y + 11, node.stop.hint(), p.soft);
    }
}

fn train(g: &Game, run: &Run, p: &mut Pen) {
    let cur = g.ui.cursor.min(run.cars.len().saturating_sub(1));
    title(
        p,
        &format!("Seu trem: {} de {} vagões", run.cars.len(), run.slots),
        "a ordem importa",
    );
    cars_row(p, &run.cars, cur, BODY + 15);
    if let Some(car) = run.cars.get(cur) {
        let y = BODY + 77;
        let s = format!(
            "{} nv{} — vende por {}◆",
            car.wagon.def().name,
            car.level,
            Run::sell_price(*car)
        );
        p.c.text(8, y, &s, p.t.green);
        p.c.paragraph(
            8,
            y + 10,
            PANEL_W - 16,
            &car.wagon.describe(car.level),
            p.t.fg,
        );
        if run.battle.is_some() {
            p.c.text_right(PANEL_W - 8, y, "em combate: não dá para mexer", p.t.orange);
        }
    }
    let dots: Vec<&str> = run.dots.iter().map(|d| d.def().file).collect();
    let s = if dots.is_empty() {
        "nenhum dotfile ainda".into()
    } else {
        dots.join("  ")
    };
    p.c.paragraph(8, BODY + 108, PANEL_W - 16, &format!("~ {s}"), p.soft);
}

fn depot(g: &Game, p: &mut Pen) {
    let level = g.meta.level();
    for (i, l) in LOCOS.iter().enumerate() {
        let (x, y, w, h) = (6 + i as i32 * 118, BODY + 5, 114, 92);
        let open = l.level <= level;
        p.card(x, y, w, h, g.loco == l.id);
        p.engine(x + 28, y + 36, l.id, !open);
        p.c.text(x + 6, y + 42, l.name, if open { p.t.fg } else { p.soft });
        if open {
            p.c.paragraph(x + 6, y + 53, w - 9, l.perk, p.soft);
        } else {
            p.c.text(x + 6, y + 53, &format!("nível {}", l.level), p.t.orange);
        }
        p.zone(x, y, w, h, Hit::Pick(i));
    }
    let y = BODY + 104;
    let mut x = p.c.text(8, y, &format!("nice {}", g.nice), p.t.orange);
    let what = match g.nice {
        0 => "o percurso normal",
        1..=3 => "inimigos mais fortes, pontos melhores",
        4..=6 => "exige um trem bem montado",
        _ => "só para quem compila o kernel por esporte",
    };
    p.c.text(x + 8, y, what, p.soft);
    if g.meta.nice == 0 {
        p.c.text_right(PANEL_W - 8, y, "vença para liberar nice 1", p.soft);
    } else {
        p.c.text_right(PANEL_W - 8, y, &format!("↑↓ até {}", g.meta.nice), p.soft);
    }
    x = p.button(6, y + 13, "▸ Embarcar", true, Hit::Key(Key::Enter));
    let m = &g.meta;
    let (a, b) = (xp_for(level), xp_for(level + 1));
    p.c.text(x + 6, y + 16, &format!("nv {level}"), p.soft);
    p.bar(
        x + 42,
        y + 17,
        70,
        5,
        (m.xp - a) as f32 / (b - a) as f32,
        p.t.accent,
    );
    let s = format!(
        "{} viagens  {} vitórias  recorde {}",
        m.runs, m.wins, m.best
    );
    p.c.text_right(PANEL_W - 8, y + 16, &s, p.soft);
}

fn over(g: &Game, run: &Run, won: bool, p: &mut Pen) {
    let t = p.t.clone();
    let y = BODY + 8;
    let (s, col) = if won {
        ("KERNEL SALVO", t.green)
    } else {
        ("DESCARRILOU", t.red)
    };
    p.c.text_big(8, y, s, col, 2);
    let why = match &run.killer {
        _ if won => "O trem cruzou /home, /var e /dev. exit 0.".to_string(),
        Some(k) => format!("{} em {}. exit 1.", k, run.station()),
        None => "exit 1.".into(),
    };
    p.c.paragraph(8, y + 22, 270, &why, t.fg);
    prompt(p, run, 8, y + 46);
    let rows = [
        ("inimigos", run.tally.kills.to_string()),
        ("batalhas", run.tally.battles.to_string()),
        ("overclocks perfeitos", run.tally.perfects.to_string()),
        ("tempo em combate", clock(run.tally.seconds)),
        ("pontos", run.score().to_string()),
    ];
    for (i, (k, v)) in rows.iter().enumerate() {
        let ry = y + i as i32 * 11;
        p.c.text(300, ry, k, p.soft);
        p.c.text_right(PANEL_W - 8, ry, v, if i == 4 { t.yellow } else { t.fg });
    }
    let level = g.meta.level();
    let (a, b) = (xp_for(level), xp_for(level + 1));
    p.c.text(300, y + 60, &format!("nível {level}"), p.soft);
    p.bar(
        360,
        y + 61,
        112,
        5,
        (g.meta.xp - a) as f32 / (b - a) as f32,
        t.accent,
    );
    if run.assisted {
        p.c.text(8, y + 60, "com autopilot: metade da experiência", p.soft);
    }
    if !g.news.is_empty() {
        let s = format!("★ Liberado: {}", g.news.join(", "));
        p.c.paragraph(8, y + 76, PANEL_W - 16, &s, t.yellow);
    }
    p.button(6, FOOT - 15, "Voltar ao pátio", true, Hit::Pick(0));
}

fn manual(g: &Game, p: &mut Pen) {
    const COLS: usize = 11;
    let t = p.t.clone();
    let level = g.meta.level();
    let total = WAGONS.len() + FOES.len() + DOTS.len();
    let cur = g.ui.cursor.min(total - 1);
    for i in 0..total {
        let (x, y) = (6 + (i % COLS) as i32 * 43, 18 + (i / COLS) as i32 * 34);
        p.card(x, y, 41, 32, i == cur);
        p.zone(x, y, 41, 32, Hit::Pick(i));
        if let Some(w) = WAGONS.get(i) {
            let open = unlock_level(w.id) <= level;
            let art = sprites::gadget(w.id);
            if open {
                let hue = sprites::natural().hue(w.hue);
                p.c.sprite(art, x + 11, y + 6, &sprites::natural(), hue, false, None);
                p.c.text_center(x + 21, y + 21, w.cmd, t.fg);
            } else {
                p.c.text_center(x + 21, y + 12, "???", t.muted);
            }
        } else if let Some(f) = FOES.get(i - WAGONS.len()) {
            let pose = sprites::Pose {
                x: x + 20,
                y: y + 26 + if f.id.boss() { 12 } else { 0 },
                age: g.scene.time,
                flip: false,
                tint: None,
                big: false,
                phase: 0,
            };
            p.c.window(x + 1, y + 1, 39, 30, |c| {
                let q = sprites::Pose {
                    x: pose.x - x - 1,
                    y: pose.y - y - 1,
                    ..pose
                };
                sprites::foe(c, &sprites::natural(), f.id, &q);
            });
        } else {
            scroll(p, x + 13, y + 7, t.green);
        }
    }
    let y = 192;
    p.c.rect(1, y - 5, PANEL_W - 2, 1, t.lifted);
    let (head, sub, text, man) = if let Some(w) = WAGONS.get(cur) {
        let need = unlock_level(w.id);
        if need > level {
            (
                "???".into(),
                format!("libera no nível {need}"),
                String::new(),
                "",
            )
        } else {
            let cd = if w.cooldown > 0.0 {
                format!("{} — a cada {}s", w.name, number(w.cooldown))
            } else {
                w.name.to_string()
            };
            let p3 = w.power.map(number).join(" / ");
            (w.cmd.to_string(), cd, w.desc.replace("{p}", &p3), w.man)
        }
    } else if let Some(f) = FOES.get(cur - WAGONS.len()) {
        let s = format!("{} de vida, {} de dano", number(f.hp), number(f.damage));
        (f.name.to_string(), s, f.desc.to_string(), "")
    } else {
        let d = &DOTS[cur - WAGONS.len() - FOES.len()];
        (d.file.to_string(), "dotfile".into(), d.desc.to_string(), "")
    };
    let x = p.c.text(8, y, &head, t.green);
    p.c.text(x + 10, y, &sub, p.soft);
    let n = p.c.paragraph(8, y + 13, PANEL_W - 16, &text, t.fg);
    p.c.text(8, y + 17 + n * LINE_H, man, p.soft);
}

fn help(p: &mut Pen) {
    let t = p.t.clone();
    let rows: [(&str, &str); 7] = [
        (
            "O trem",
            "Seu trem é um pipeline: cada vagão é um comando e dispara sozinho quando carrega. A ordem importa: cron | dd dispara o dd de graça, sudo reforça o próximo, tee repete o anterior.",
        ),
        (
            "Overclock",
            "Teclas 1 a 7 disparam um vagão na hora. Com a barra amarela, custa 1 de vapor e sai em dobro. Antes disso custa 3.",
        ),
        (
            "Apito",
            "Espaço joga longe tudo que agarrou o trem. Demora para recarregar.",
        ),
        (
            "Viagem",
            "Três atos, oito paradas cada, um chefe no fim. Escolha o caminho, engate vagões e junte dois iguais para subir de nível.",
        ),
        (
            "Faixa",
            "Com o painel fechado o jogo continua na faixa. Clique num vagão para overclock, na locomotiva para apitar, no resto para abrir; o botão direito pausa.",
        ),
        (
            "Encomendas",
            "cpu-express carga make -j8 engata um vagão que acompanha o comando real e avisa quando termina. Entregas de mais de 5s rendem ciclos.",
        ),
        (
            "Teclas",
            "p pausa, a autopilot, Tab trem, b manual, m som, Esc fecha.",
        ),
    ];
    let mut y = 20;
    for (k, s) in rows {
        p.c.text(8, y, k, t.accent);
        let n = p.c.paragraph(84, y, PANEL_W - 92, s, t.fg);
        y += n * LINE_H + 5;
    }
}

/// Todas as decisões mostradas têm uma zona clicável correspondente.
pub fn picks(ui: &Ui) -> usize {
    ui.zones
        .iter()
        .filter(|z| matches!(z.4, Hit::Pick(_)))
        .count()
}
