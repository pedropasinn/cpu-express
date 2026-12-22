//! O mundo em movimento: cenário em paralaxe, trem, inimigos e partículas.
//! O mesmo estado é desenhado na faixa e no painel.
use crate::art::{
    Biome, Color32, Land, Moment, ROWS, SceneryTag as Tag, Stage, StationStyle, Weather,
};
use crate::battle::{Battle, Car, Fx, Kind, Outcome, PITCH, SWEET, Shot, slot_x, train_len};
use crate::canvas::{Canvas, width};
use crate::content::*;
use crate::rng::{Rng, hash};
use crate::run::{Phase, Run, Stop};
use crate::sprites::{self, Pose};
use crate::theme::{Rgb, Theme, mix};
use std::cell::RefCell;

struct Bit {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max: f32,
    size: f32,
    grow: f32,
    gravity: f32,
    color: Tone,
}

/// Cor resolvida só na hora de desenhar, para a troca de tema valer na hora.
#[derive(Clone, Copy)]
enum Tone {
    Hue(Hue),
    Smoke,
    White,
}

struct Label {
    x: f32,
    y: f32,
    text: String,
    tone: Tone,
    life: f32,
}

#[derive(Clone, Copy)]
struct Bolt {
    x: f32,
    y: f32,
    slot: usize,
    life: f32,
}

/// Encomenda real em andamento, ligada a `cpu-express carga <comando>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Parcel {
    pub id: u64,
    pub label: String,
    /// Relógio real: o comando não para quando o jogo pausa.
    pub since: std::time::Instant,
}

pub struct Scene {
    pub dist: f64,
    pub speed: f32,
    pub time: f32,
    pub turn: f32,
    /// Hora local, 0..24.
    pub hour: f32,
    pub cpu: f32,
    pub shake: f32,
    /// Vagões do trem parado no pátio, sem viagem em curso.
    pub idle_cars: usize,
    pub flash: f32,
    station: f64,
    stopped: bool,
    building: Option<Stop>,
    bits: Vec<Bit>,
    labels: Vec<Label>,
    bolts: Vec<Bolt>,
    facing: Vec<bool>,
    hurt: Vec<f32>,
    smoke: f32,
    pub parcels: Vec<Parcel>,
    pub banner: Option<(String, bool, f32)>,
    rng: Rng,
    natural: Theme,
    now: Land,
    next: Land,
    fade: f32,
    docked: f32,
    /// Névoa que recua o cenário em combate, 0..1.
    haze: f32,
    stage: [RefCell<Stage>; 2],
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            dist: 0.0,
            speed: 0.0,
            time: 0.0,
            turn: 0.0,
            hour: 12.0,
            cpu: 0.0,
            shake: 0.0,
            idle_cars: 2,
            flash: 0.0,
            station: -1e9,
            stopped: false,
            building: None,
            bits: Vec::new(),
            labels: Vec::new(),
            bolts: Vec::new(),
            facing: vec![true; MAX_SLOTS],
            hurt: vec![0.0; MAX_SLOTS + 1],
            smoke: 0.0,
            parcels: Vec::new(),
            banner: None,
            rng: Rng::new(7),
            natural: sprites::natural(),
            now: land(0, 0, 1),
            next: land(0, 0, 1),
            fade: 1.0,
            docked: 0.0,
            haze: 0.0,
            stage: [
                RefCell::new(Stage::new(16, 0)),
                RefCell::new(Stage::new(16, 0)),
            ],
        }
    }
}

/// Paisagens de cada ato, parada por parada. A última é a do chefe.
static LANDS: [[(Biome, &[Tag]); 8]; 3] = [
    [
        (Biome::GreenValley, &[Tag::Farmland, Tag::Village]),
        (Biome::GreenValley, &[]),
        (Biome::GreenValley, &[Tag::Plain, Tag::River]),
        (Biome::Forest, &[]),
        (Biome::GreenValley, &[Tag::Town, Tag::Farmland]),
        (Biome::Forest, &[Tag::Bridge, Tag::River, Tag::Forest]),
        (Biome::Forest, &[Tag::Viaduct, Tag::Mountain]),
        (Biome::Forest, &[Tag::Forest, Tag::Mountain]),
    ],
    [
        (Biome::Coast, &[Tag::River, Tag::Forest]),
        (Biome::Coast, &[]),
        (Biome::Coast, &[Tag::Coast, Tag::Village]),
        (Biome::GreenValley, &[Tag::Plain, Tag::River]),
        (Biome::Coast, &[Tag::Coast]),
        (Biome::Coast, &[Tag::Port]),
        (Biome::Coast, &[Tag::Coast, Tag::Town]),
        (Biome::Coast, &[Tag::Port, Tag::Industrial]),
    ],
    [
        (Biome::HighDesert, &[Tag::Plateau]),
        (Biome::HighDesert, &[]),
        (Biome::HighDesert, &[Tag::Industrial]),
        (Biome::GreenValley, &[Tag::Suburb, Tag::Town]),
        (Biome::Forest, &[Tag::Viaduct, Tag::Mountain]),
        (Biome::GreenValley, &[Tag::City, Tag::Urban]),
        (Biome::HighDesert, &[Tag::Industrial, Tag::Suburb]),
        (Biome::GreenValley, &[Tag::City, Tag::Industrial]),
    ],
];

pub fn land(act: usize, layer: usize, seed: u64) -> Land {
    let (biome, tags) = LANDS[act % 3][layer % 8];
    // O tempo é da viagem, não um julgamento: chuva não altera regra nenhuma.
    let weather = match (act, layer, hash(seed as i64, (act * 8 + layer) as i64) % 10) {
        (2, 7, _) => Weather::Thunderstorm,
        (1, 7, _) => Weather::Rain,
        (1, _, 0..=3) => Weather::Rain,
        (0, _, 0) | (2, _, 0..=1) => Weather::Cloudy,
        (0, 3 | 5, 1..=2) => Weather::Fog,
        _ => Weather::Clear,
    };
    Land {
        biome,
        tags,
        weather,
        seed: seed.wrapping_add((act * 8 + layer) as u64),
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

pub struct View {
    pub w: i32,
    pub h: i32,
    /// Linha do trilho, contada do topo.
    pub rail: i32,
    pub panel: bool,
}

impl View {
    pub fn cam(&self, cars: usize) -> i32 {
        ((self.w as f32 - train_len(cars)) / 2.0).round() as i32
    }
}

impl Scene {
    /// Avança o mundo; consome os avisos da batalha.
    pub fn step(&mut self, dt: f32, run: Option<&mut Run>, cruise: bool) -> Vec<Fx> {
        self.time += dt;
        self.shake = (self.shake - dt * 14.0).max(0.0);
        self.flash = (self.flash - dt * 3.0).max(0.0);
        for h in &mut self.hurt {
            *h = (*h - dt * 5.0).max(0.0);
        }
        if let Some(b) = &mut self.banner {
            b.2 -= dt;
            if b.2 <= 0.0 {
                self.banner = None;
            }
        }
        let goal = match run.as_deref() {
            Some(r) => {
                let layer = r.at.map_or(0, |a| a.0);
                land(r.act, layer, r.seed)
            }
            None => {
                let k = (self.dist / 2600.0) as usize;
                land(k / 8 % 3, k % 8, 11)
            }
        };
        if self.fade >= 1.0 && goal != self.next {
            self.now = self.next;
            self.next = goal;
            self.fade = 0.0;
        }
        self.fade = (self.fade + dt / 5.0).min(1.0);
        let fight = run.as_deref().is_some_and(|r| r.battle.is_some());
        let step = if fight { dt } else { -dt };
        self.haze = (self.haze + step / 1.5).clamp(0.0, 1.0);
        let cars = run.as_deref().map_or(self.idle_cars, |r| r.cars.len());
        let mut events = Vec::new();
        let mut loco = Loco::Aurora;
        let mut fighting = false;
        if let Some(run) = run {
            loco = run.loco;
            if let Some(b) = &mut run.battle {
                fighting = true;
                events = std::mem::take(&mut b.fx);
                for s in &b.shots {
                    if let Some(k) = (0..b.load.cars.len()).min_by(|x, y| {
                        (slot_x(x + 1, cars) - s.x)
                            .abs()
                            .total_cmp(&(slot_x(y + 1, cars) - s.x).abs())
                    }) && s.age < 0.05
                        && let Some(e) = b.enemies.iter().find(|e| e.id == s.target)
                    {
                        self.facing[k] = e.x > s.x;
                    }
                }
                for e in &events {
                    self.react(e, cars, loco);
                }
                for e in &b.enemies {
                    if e.burn > 0.0 && self.rng.chance(dt * 14.0) {
                        self.puff(e.x, e.y + 6.0, 22.0, Tone::Hue(Hue::Orange), 0.4);
                    }
                }
                if b.outcome == Outcome::Lost && self.rng.chance(dt * 20.0) {
                    let x = self.rng.range(0.0, train_len(b.load.cars.len()));
                    self.puff(x, 14.0, 26.0, Tone::Smoke, 1.2);
                    self.puff(x, 10.0, 18.0, Tone::Hue(Hue::Orange), 0.5);
                }
            }
            let stop = run.at.map(|(l, n)| run.map[l][n].stop);
            let dead = matches!(run.phase, Phase::Over { won: false });
            self.travel(dt, fighting || cruise, stop, dead);
        } else {
            self.travel(dt, true, None, false);
        }
        // Fumaça acompanha a CPU real: em repouso, um fio; compilando, uma nuvem.
        if let Some((cx, cy)) = sprites::chimney(loco) {
            self.smoke += dt * (2.5 + 26.0 * self.cpu) * (0.35 + self.speed / 90.0);
            let cx = cx + cars as i32 * PITCH as i32;
            while self.smoke >= 1.0 {
                self.smoke -= 1.0;
                let vx = -self.speed * 0.55 + self.rng.range(-3.0, 3.0);
                let vy = self.rng.range(6.0, 13.0);
                self.bits.push(Bit {
                    x: cx as f32,
                    y: cy as f32,
                    vx,
                    vy,
                    life: 1.7,
                    max: 1.7,
                    size: 1.0,
                    grow: 1.6,
                    gravity: -2.0,
                    color: Tone::Smoke,
                });
                if self.cpu > 0.75 && self.rng.chance(0.5) {
                    self.puff(cx as f32, cy as f32, 30.0, Tone::Hue(Hue::Orange), 0.5);
                }
            }
        }
        for b in &mut self.bits {
            b.life -= dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.vy -= b.gravity * dt;
            b.size += b.grow * dt;
            if b.y < 0.0 {
                b.y = 0.0;
                b.vy *= -0.4;
            }
        }
        self.bits.retain(|b| b.life > 0.0);
        if self.bits.len() > 420 {
            let extra = self.bits.len() - 420;
            self.bits.drain(..extra);
        }
        for l in &mut self.labels {
            l.life -= dt;
            l.y += 15.0 * dt;
        }
        self.labels.retain(|l| l.life > 0.0);
        for b in &mut self.bolts {
            b.life -= dt;
        }
        self.bolts.retain(|b| b.life > 0.0);
        events
    }

    fn travel(&mut self, dt: f32, moving: bool, stop: Option<Stop>, dead: bool) {
        if moving {
            self.stopped = false;
            let goal = 46.0 + 95.0 * self.cpu;
            self.speed += (goal - self.speed) * (dt * 0.9).min(1.0);
        } else if dead {
            self.speed = (self.speed - 60.0 * dt).max(0.0);
        } else {
            if !self.stopped {
                self.stopped = true;
                self.building = stop;
                self.station = self.dist + f64::from(self.speed.max(24.0)) * 1.1;
            }
            let left = (self.station - self.dist) as f32;
            self.speed = (left * 1.5).clamp(0.0, 140.0);
            if left < 0.3 {
                self.speed = 0.0;
            }
        }
        self.dist += f64::from(self.speed * dt);
        self.turn += self.speed * dt / 3.0;
        self.docked = if self.stopped { self.docked + dt } else { 0.0 };
    }

    fn puff(&mut self, x: f32, y: f32, v: f32, tone: Tone, life: f32) {
        let (vx, vy) = (self.rng.range(-v, v), self.rng.range(v * 0.3, v * 1.4));
        self.bits.push(Bit {
            x,
            y,
            vx,
            vy,
            life,
            max: life,
            size: 1.0,
            grow: 0.4,
            gravity: 30.0,
            color: tone,
        });
    }

    fn burst(&mut self, x: f32, y: f32, n: usize, v: f32, tone: Tone) {
        for _ in 0..n {
            let life = self.rng.range(0.3, 0.8);
            self.puff(x, y, v, tone, life);
        }
    }

    fn label(&mut self, x: f32, y: f32, text: String, tone: Tone) {
        if self.labels.len() < 28 {
            self.labels.push(Label {
                x,
                y,
                text,
                tone,
                life: 0.75,
            });
        }
    }

    fn react(&mut self, e: &Fx, cars: usize, loco: Loco) {
        let slot_x = |slot| slot_x(slot, cars);
        match *e {
            Fx::Hit { x, y, damage, crit } => {
                self.burst(x, y, if crit { 6 } else { 2 }, 40.0, Tone::White);
                if crit || damage >= 5.0 {
                    let jx = self.rng.range(-5.0, 5.0);
                    let tone = if crit {
                        Tone::Hue(Hue::Yellow)
                    } else {
                        Tone::White
                    };
                    self.label(
                        x + jx,
                        y + 5.0,
                        format!("{}{}", number(damage), if crit { "!" } else { "" }),
                        tone,
                    );
                }
                if damage > 35.0 {
                    self.shake = self.shake.max(3.0);
                }
            }
            Fx::Kill { x, y, kind } => {
                let tone = Tone::Hue(sprites::foe_hue(kind));
                self.burst(x, y, if kind.boss() { 90 } else { 14 }, 62.0, tone);
                if kind.boss() {
                    self.shake = 7.0;
                    self.flash = 1.0;
                }
            }
            Fx::Hull { slot, damage } => {
                let x = slot_x(slot);
                self.hurt[slot] = 1.0;
                self.burst(x, 14.0, 5, 45.0, Tone::Hue(Hue::Orange));
                self.label(x, 26.0, format!("-{}", number(damage)), Tone::Hue(Hue::Red));
                self.shake = self.shake.max((damage * 0.35).min(4.0));
            }
            Fx::Blocked { slot } => {
                self.burst(slot_x(slot), 16.0, 4, 35.0, Tone::Hue(Hue::Blue));
            }
            Fx::Shield { slot, amount } => {
                let x = slot_x(slot + 1);
                self.label(
                    x,
                    30.0,
                    format!("+{}", number(amount)),
                    Tone::Hue(Hue::Blue),
                );
            }
            Fx::Heal { slot, amount } => {
                let x = slot_x(slot);
                self.label(
                    x,
                    30.0,
                    format!("+{}", number(amount)),
                    Tone::Hue(Hue::Green),
                );
                self.burst(x, 20.0, 4, 20.0, Tone::Hue(Hue::Green));
            }
            Fx::Steam { slot } => {
                self.burst(slot_x(slot + 1), 24.0, 6, 22.0, Tone::Smoke);
            }
            Fx::Perfect { slot } => {
                let x = slot_x(slot + 1);
                self.label(x, 38.0, "PERFEITO".into(), Tone::Hue(Hue::Yellow));
                self.burst(x, 24.0, 12, 50.0, Tone::Hue(Hue::Yellow));
            }
            Fx::Overclock { slot } => {
                self.burst(slot_x(slot + 1), 24.0, 5, 30.0, Tone::Smoke);
            }
            Fx::Fizzle { slot } => {
                self.label(slot_x(slot + 1), 28.0, "✗".into(), Tone::Hue(Hue::Red));
            }
            Fx::Saved { slot } => {
                let x = slot_x(slot + 1);
                self.label(x, 38.0, "SALVO".into(), Tone::Hue(Hue::Green));
                self.burst(x, 20.0, 16, 50.0, Tone::Hue(Hue::Green));
            }
            Fx::Doom { slot } => {
                self.burst(slot_x(slot + 1), 18.0, 26, 60.0, Tone::Hue(Hue::Magenta));
                self.label(slot_x(slot + 1), 38.0, "KILLED".into(), Tone::Hue(Hue::Red));
                self.shake = 4.0;
            }
            Fx::Whistle => {
                let (mx, my) = sprites::chimney(loco).unwrap_or((40, 24));
                let mouth = (cars as f32 * PITCH + mx as f32, my as f32);
                for k in 0..24 {
                    let a = k as f32 / 24.0 * std::f32::consts::TAU;
                    self.bits.push(Bit {
                        x: mouth.0,
                        y: mouth.1,
                        vx: a.cos() * 150.0,
                        vy: a.sin() * 60.0,
                        life: 0.6,
                        max: 0.6,
                        size: 1.0,
                        grow: 3.0,
                        gravity: 0.0,
                        color: Tone::White,
                    });
                }
                self.shake = 3.0;
            }
            Fx::Spawn { x, y } => {
                self.burst(x, y + 5.0, 10, 30.0, Tone::Hue(Hue::Magenta));
            }
            Fx::Bolt { x, y, slot } => {
                self.bolts.push(Bolt {
                    x,
                    y,
                    slot,
                    life: 0.18,
                });
            }
            Fx::Phase => {
                self.flash = 0.8;
                self.shake = 6.0;
            }
            Fx::Gold { x, y } => {
                self.label(x, y + 8.0, "+1◆".into(), Tone::Hue(Hue::Yellow));
            }
            Fx::Fire { slot, .. } => {
                let x = slot_x(slot + 1);
                self.burst(x, 26.0, 1, 14.0, Tone::Smoke);
            }
        }
    }

    /// Aviso de encomenda entregue (ou descarrilada) sobre o trem.
    pub fn announce(&mut self, text: String, ok: bool) {
        self.banner = Some((text, ok, 7.0));
        let tone = Tone::Hue(if ok { Hue::Green } else { Hue::Red });
        self.burst(40.0, 34.0, 26, 55.0, tone);
    }

    pub fn clear_fx(&mut self) {
        self.bits.clear();
        self.labels.clear();
        self.bolts.clear();
    }

    // ---- desenho ----------------------------------------------------------

    fn tone(&self, t: &Theme, tone: Tone) -> Rgb {
        match tone {
            Tone::Hue(h) => t.hue(h),
            Tone::Smoke => 0xfff5d8,
            Tone::White => t.white,
        }
    }

    fn moment(&self) -> Moment {
        Moment {
            // A via da arte original corre a metade da distância percorrida.
            distance: self.dist * 2.0,
            seconds: f64::from(self.time),
            hour: self.hour,
        }
    }

    pub fn draw(&self, c: &mut Canvas, v: &View, loco: Loco, cars: &[Car], run: Option<&Run>) {
        let t = &self.natural;
        let battle = run.and_then(|r| r.battle.as_deref());
        let m = self.moment();
        let lit = m.lamps() || self.fade_land().weather == Weather::Thunderstorm;
        // A arte tem 70 linhas com o trilho na 57; a vista recorta ou acrescenta céu.
        let crop = crate::art::RAIL - v.rail;
        let mut stage = self.stage[usize::from(v.panel)].borrow_mut();
        stage.fit(v.w, (-crop).max(0));
        stage.landscape(&self.now, &self.next, smooth(0.0, 1.0, self.fade), m);
        let cam = v.cam(cars.len());
        let len = train_len(cars.len()) as i32;
        let away = (self.station - self.dist) as f32;
        if let Some(stop) = self.building
            && away.abs() < v.w as f32
        {
            let style = match stop {
                Stop::Workshop => Some(StationStyle::ServicePost),
                Stop::Event => Some(StationStyle::TimberHalt),
                Stop::Treasure => Some(StationStyle::Plateau),
                _ if self.fade_land().biome == Biome::Coast => Some(StationStyle::PortTerminal),
                _ => Some(StationStyle::ALL[(self.station as usize / 97) % 6]),
            };
            stage.station(
                cam + len + 10 + away as i32,
                style,
                self.station as usize % 251,
                (self.docked / 9.0).clamp(0.0, 1.0),
                !self.stopped,
                self.fade_land(),
                m,
            );
        }
        stage.rain(self.fade_land(), m);
        if self.haze > 0.0 {
            // Só o que fica atrás da via recua; trem, inimigos e trilhos seguem nítidos.
            let air = Stage::palette(self.fade_land(), m).sky[2];
            let rows = (stage.pad + crate::art::RAIL - 1) * v.w;
            for p in &mut stage.px[..rows as usize] {
                *p = crate::art::blend(*p, air, 0.34 * self.haze);
            }
        }
        let clean = stage.px.clone();
        self.stock(&mut stage, cam, loco, cars, battle, lit);
        c.window(0, 0, v.w, v.h, |c| {
            if v.panel && self.shake > 0.2 {
                let k = self.shake;
                let dx = ((self.time * 71.0).sin() * k * 0.6).round() as i32;
                let dy = ((self.time * 93.0).cos() * k * 0.4).round() as i32;
                c.shift(dx, dy);
            }
            let top = crop.max(0) + stage.pad.min(crop.max(0));
            for y in -8..v.h + 8 {
                let row = (y + top).clamp(0, ROWS + stage.pad - 1) * v.w;
                for x in -6..v.w + 6 {
                    let i = (row + x.clamp(0, v.w - 1)) as usize;
                    let mut p = stage.px[i];
                    if p != clean[i] {
                        p = self.stain(p, x - cam, cars.len(), battle);
                    }
                    c.set(x, y, p.0);
                }
            }
            self.lights(c, v, cam, len, cars, lit, battle);
            self.outfit(c, t, v, cam, cars, battle);
            if let Some(b) = battle {
                self.enemies(c, t, v, cam, b);
            }
            self.effects(c, t, v, cam);
            if v.panel {
                self.verge(c, v);
            }
            let bolt = self.fade_land().weather == Weather::Thunderstorm
                && hash((self.time * 7.0) as i64, 17).is_multiple_of(61);
            let flash = self.flash.max(if bolt { 0.35 } else { 0.0 });
            if flash > 0.0 {
                c.shade(-8, -8, v.w + 16, v.h + 16, t.white, flash * 0.55);
            }
        });
    }

    fn fade_land(&self) -> &Land {
        if self.fade < 0.5 {
            &self.now
        } else {
            &self.next
        }
    }

    fn bob(&self, i: usize) -> i32 {
        let moving = (self.speed / 60.0).min(1.0);
        i32::from(((self.dist as f32 / 26.0) + i as f32 * 1.3).sin() * moving > 0.9)
    }

    /// Trem do acervo original, com quantos vagões a composição tiver.
    fn stock(
        &self,
        stage: &mut Stage,
        cam: i32,
        loco: Loco,
        cars: &[Car],
        battle: Option<&Battle>,
        lit: bool,
    ) {
        let phase = f64::from(self.turn);
        for (i, car) in cars.iter().enumerate() {
            let (style, variant) = sprites::coach(car.wagon);
            let on = lit && !battle.is_some_and(|b| b.locked(i));
            stage.coach(cam + i as i32 * PITCH as i32 + 2, style, variant, phase, on);
        }
        // Encomendas reais viajam na cauda.
        for k in 0..self.parcels.len().min(3) as i32 {
            let x = cam - (k + 1) * PITCH as i32 + 2;
            stage.coach(x, crate::art::CoachStyle::Freight, 0, phase, lit);
        }
        let x = cam + cars.len() as i32 * PITCH as i32;
        stage.engine(x, sprites::engine(loco), phase, lit);
    }

    /// Dano clareia o vagão atingido; travamento o apaga.
    fn stain(&self, p: Color32, x: i32, cars: usize, battle: Option<&Battle>) -> Color32 {
        let k = x.div_euclid(PITCH as i32);
        let slot = if k >= cars as i32 {
            0
        } else {
            (k + 1).max(0) as usize
        };
        if x < 0 {
            return p;
        }
        let hurt = self.hurt[slot.min(MAX_SLOTS)];
        if hurt > 0.0 {
            return crate::art::blend(p, Color32(0xfff4d8), hurt * 0.6);
        }
        let Some(b) = battle else { return p };
        if b.outcome == Outcome::Lost || slot > 0 && b.locked(slot - 1) {
            return crate::art::blend(p, Color32(0x1c2a30), 0.55);
        }
        p
    }

    /// Farol, brilho das janelas e brasa da caldeira.
    #[allow(clippy::too_many_arguments)]
    fn lights(
        &self,
        c: &mut Canvas,
        v: &View,
        cam: i32,
        len: i32,
        cars: &[Car],
        lit: bool,
        battle: Option<&Battle>,
    ) {
        if battle.is_some_and(|b| b.outcome == Outcome::Lost) {
            return;
        }
        // Sombra do trem sobre o lastro
        c.shade(cam + 1, v.rail + 1, len - 2, 2, 0x20302c, 0.30);
        let glow = |c: &mut Canvas, cx: i32, cy: i32, r: i32, a: f32, col: Rgb| {
            for y in -r..=r {
                for x in -r..=r {
                    let d = ((x * x + y * y) as f32).sqrt() / r as f32;
                    if d < 1.0 {
                        c.blend(cx + x, cy + y, col, a * (1.0 - d));
                    }
                }
            }
        };
        let ember = 0.10 + 0.22 * self.cpu + 0.05 * (self.time * 9.0).sin();
        let cab = cam + cars.len() as i32 * PITCH as i32 + 11;
        glow(c, cab, v.rail - 13, 9, ember, 0xffb060);
        if !lit {
            return;
        }
        let nose = cam + len - 3;
        for i in 0..90i32 {
            let spread = 1 + i / 8;
            for dy in -spread..=spread {
                let edge = 1.0 - (dy.abs() as f32 / (spread + 1) as f32) * 0.6;
                let a = 0.30 * (1.0 - i as f32 / 90.0) * edge;
                c.blend(nose + i, v.rail - 13 + dy + i / 12, 0xfff0b8, a);
            }
        }
        for (i, car) in cars.iter().enumerate() {
            use crate::art::CoachStyle as C;
            let (style, _) = sprites::coach(car.wagon);
            if matches!(
                style,
                C::Passenger | C::Sleeper | C::Observation | C::Dining
            ) {
                let x = cam + i as i32 * PITCH as i32 + 21;
                glow(c, x, v.rail - 13, 20, 0.16, 0xffdc92);
                // Luz das janelas escorrendo pelo lastro
                c.shade(x - 15, v.rail + 1, 30, 3, 0xffdc92, 0.14);
            }
        }
    }

    /// Moitas rentes à câmera, mais rápidas que a via.
    fn verge(&self, c: &mut Canvas, v: &View) {
        let p = Stage::palette(self.fade_land(), self.moment());
        let off = (self.dist * 1.5) as i64;
        for k in off / 37 - 1..(off + i64::from(v.w)) / 37 + 2 {
            let r = hash(k, 61);
            if r.is_multiple_of(3) {
                continue;
            }
            let x = (k * 37 - off) as i32 + (r >> 8 & 15) as i32;
            let h = 3 + (r >> 16 & 3) as i32;
            for i in 0..7 {
                let lean = (i - 3) / 2 + ((self.time * 1.3 + k as f32).sin() * 0.8) as i32;
                let blade = h - (i - 3).abs() / 2;
                let col = if i % 2 == 0 {
                    p.foreground_shadow
                } else {
                    p.foliage
                };
                c.line(x + i, v.h, x + i + lean, v.h - blade, col.0);
            }
        }
    }

    fn outfit(
        &self,
        c: &mut Canvas,
        t: &Theme,
        v: &View,
        cam: i32,
        cars: &[Car],
        battle: Option<&Battle>,
    ) {
        for (i, car) in cars.iter().enumerate() {
            let x = cam + i as i32 * PITCH as i32 + 2;
            let off = battle.is_some_and(|b| b.locked(i) || b.outcome == Outcome::Lost);
            let hurt = self.hurt[i + 1];
            let tint = if hurt > 0.0 {
                Some((t.white, hurt * 0.6))
            } else if off {
                Some((t.ink, 0.55))
            } else {
                None
            };
            sprites::equipment(
                c,
                t,
                car.wagon,
                car.level,
                x,
                v.rail - self.bob(i),
                battle.map_or(0.0, |b| b.slots[i].kick),
                self.facing[i.min(MAX_SLOTS - 1)],
                tint,
            );
        }
        let Some(b) = battle else { return };
        if b.outcome == Outcome::Lost {
            return;
        }
        if b.shield > 0.5 {
            let (x0, x1) = (cam - 5, cam + b.train_len() as i32 + 4);
            let a = 0.25 + (b.shield / 60.0) * 0.4;
            for x in x0..=x1 {
                let edge = (x - x0).min(x1 - x).min(12);
                let y = v.rail - 26 - edge;
                c.blend(x, y, t.cyan, a + 0.25);
                c.blend(x, y + 1, t.cyan, a * 0.5);
                if edge < 3 {
                    for yy in y..v.rail - 2 {
                        c.blend(x, yy, t.cyan, a * (0.6 - edge as f32 * 0.15));
                    }
                }
            }
        }
        for (i, s) in b.slots.iter().enumerate() {
            let x = cam + i as i32 * PITCH as i32 + 2;
            let y = v.rail + 4;
            if b.load.cars[i].wagon.def().cooldown > 0.0 {
                c.rect(x, y, 38, 3, t.ink);
                let zone = (36.0 * SWEET) as i32;
                c.rect(x + 1 + zone, y + 1, 36 - zone, 1, t.dim(t.yellow));
                let fill = (36.0 * s.charge.min(1.0)) as i32;
                let col = if b.locked(i) {
                    t.red
                } else if s.charge >= SWEET {
                    t.yellow
                } else {
                    t.cyan
                };
                c.rect(x + 1, y + 1, fill, 1, col);
                if s.charge >= SWEET && !b.locked(i) {
                    c.rect(x + 1 + zone, y, fill - zone, 3, t.yellow);
                }
            }
            if let Some((slot, left)) = b.doomed
                && slot == i
            {
                let col = if (left * 8.0) as i32 % 2 == 0 {
                    t.red
                } else {
                    t.white
                };
                c.frame(x - 1, v.rail - 27, 40, 27, col);
                let s = format!("kill -{}", left.ceil() as i32);
                c.text_outline(x + 19 - width(&s) / 2, v.rail - 37, &s, col, t.ink);
            }
        }
    }

    fn enemies(&self, c: &mut Canvas, t: &Theme, v: &View, cam: i32, b: &Battle) {
        let mid = b.train_len() / 2.0;
        for e in &b.enemies {
            let x = cam + e.x.round() as i32;
            let y = v.rail - e.y.round() as i32;
            let mut tint = None;
            if e.flash > 0.0 {
                tint = Some((t.white, 0.8));
            } else if e.slow > 0.0 {
                tint = Some((t.cyan, 0.5));
            } else if e.burn > 0.0 && (self.time * 12.0) as i32 % 2 == 0 {
                tint = Some((t.orange, 0.45));
            }
            if e.intangible() && !e.kind.boss() {
                // Só o contorno pontilhado denuncia um heisenbug.
                if (self.time * 20.0) as i32 % 3 != 0 {
                    continue;
                }
                tint = Some((t.cyan, 0.6));
            }
            let pose = Pose {
                x,
                y,
                age: e.age,
                flip: e.x < mid,
                tint,
                big: e.elite,
                phase: e.phase,
            };
            let h = if e.elite { 2 } else { 1 } * e.kind.def().height as i32;
            if e.kind == Foe::Segfault {
                // O corpo só aparece acima do chão.
                let (w, rail) = (v.w, v.rail);
                c.window(0, 0, w, rail + 1, |c| sprites::foe(c, t, e.kind, &pose));
            } else {
                sprites::foe(c, t, e.kind, &pose);
            }
            if e.mark > 0.0 {
                let r = (h / 2 + 3).max(7);
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    for k in r - 3..r {
                        c.set(x + dx * k, y - h / 2 + dy * k, t.yellow);
                    }
                }
            }
            if e.kind.boss() {
                continue;
            }
            let w = if e.elite { 24 } else { 11 };
            let top = (y - h - 4).max(1);
            c.rect(x - w / 2 - 1, top, w + 2, 3, t.ink);
            let f = (w as f32 * (e.hp / e.max_hp).clamp(0.0, 1.0)).ceil() as i32;
            c.rect(x - w / 2, top + 1, f, 1, t.red);
            if let (true, Some(name)) = (v.panel, &e.name) {
                c.text_outline(x - width(name) / 2, y - h - 14, name, t.red, t.ink);
            }
        }
        for s in &b.shots {
            if s.age >= 0.0 {
                self.shot(
                    c,
                    t,
                    cam + s.x as i32,
                    v.rail - s.y as i32,
                    s.shot,
                    s.crit,
                    s.age,
                );
            }
        }
        for bolt in &self.bolts {
            let (x1, y1) = (
                cam + slot_x(bolt.slot, b.load.cars.len()) as i32,
                v.rail - 14,
            );
            let (mut x, mut y) = (cam + bolt.x as i32, v.rail - bolt.y as i32);
            for k in 1..=5 {
                let jitter = (hash(k, (self.time * 40.0) as i64) % 9) as i32 - 4;
                let nx = cam + bolt.x as i32 + (x1 - cam - bolt.x as i32) * k as i32 / 5 + jitter;
                let ny = v.rail - bolt.y as i32 + (y1 - v.rail + bolt.y as i32) * k as i32 / 5;
                c.line(x, y, nx, ny, if k % 2 == 0 { t.orange } else { t.yellow });
                (x, y) = (nx, ny);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn shot(&self, c: &mut Canvas, t: &Theme, x: i32, y: i32, s: Shot, crit: bool, age: f32) {
        let hot = if crit { t.yellow } else { t.white };
        let blink = (age * 30.0) as i32 % 2 == 0;
        match s {
            Shot::Shell => c.disc(x, y, 1, hot),
            Shot::Huge => {
                c.disc(x, y, 4, t.ink);
                c.disc(x, y, 3, if blink { t.orange } else { hot });
            }
            Shot::Bomb => {
                c.disc(x, y, 2, t.ink);
                c.set(x, y - 3, if blink { t.yellow } else { t.red });
            }
            Shot::Saw => {
                c.rect(x - 2, y, 5, 1, t.white);
                c.rect(x, y - 2, 1, 5, t.white);
                c.set(x, y, t.ink);
            }
            Shot::Pulse => c.rect(x - 2, y, 5, 1, t.cyan),
            Shot::Cat => {
                c.sprite(
                    &["Y.Y..", "YYYYY", "YwYYY", ".Y..Y"],
                    x - 2,
                    y - 2,
                    t,
                    t.yellow,
                    blink,
                    None,
                );
            }
            Shot::Flame => {
                c.disc(x, y, 2, t.orange);
                c.set(x, y, t.yellow);
            }
            Shot::Ice => {
                c.disc(x, y, 1, t.cyan);
                c.set(x, y, t.white);
            }
            Shot::Harpoon => {
                c.rect(x - 5, y, 10, 1, t.magenta);
                c.rect(x - 1, y - 1, 3, 3, hot);
            }
            Shot::Blade => {
                c.line(x - 3, y - 2, x + 3, y + 2, t.white);
                c.line(x - 3, y - 1, x + 2, y + 2, t.magenta);
            }
            Shot::Light => c.disc(x, y, 3, t.yellow),
            Shot::Tack => {
                c.rect(x - 1, y, 3, 1, hot);
                c.set(x, y - 1, t.orange);
            }
            Shot::Beam => {
                c.disc(x, y, 2, t.magenta);
                c.set(x, y, t.white);
            }
            Shot::Wipe => c.rect(x - 1, y - 6, 2, 12, t.red),
        }
    }

    fn effects(&self, c: &mut Canvas, t: &Theme, v: &View, cam: i32) {
        for b in &self.bits {
            let k = (b.life / b.max).clamp(0.0, 1.0);
            let (x, y) = (cam + b.x as i32, v.rail - b.y as i32);
            let col = self.tone(t, b.color);
            let smoke = matches!(b.color, Tone::Smoke);
            let r = b.size as i32;
            if r <= 1 {
                c.blend(x, y, col, if smoke { k * 0.55 } else { k });
                if smoke {
                    c.blend(x + 1, y, col, k * 0.4);
                    c.blend(x, y - 1, col, k * 0.4);
                }
            } else {
                for yy in -r..=r {
                    for xx in -r..=r {
                        if xx * xx + yy * yy <= r * r {
                            c.blend(x + xx, y + yy, col, k * 0.32);
                        }
                    }
                }
            }
        }
        for l in &self.labels {
            let x = cam + l.x as i32 - width(&l.text) / 2;
            let y = (v.rail - l.y as i32 - 8).max(1);
            c.text_outline(x, y, &l.text, self.tone(t, l.tone), t.ink);
        }
    }

    /// Placar da faixa: dos dois lados do trem, discreto fora de combate.
    pub fn strip_hud(&self, c: &mut Canvas, v: &View, run: &Run, auto: bool, paused: bool) {
        let t = &self.natural;
        let tag = |c: &mut Canvas, x: i32, y: i32, s: &str, col: Rgb| {
            c.tag(x, y, s, col, t.ink);
        };
        let fg = t.white;
        let (hull, shield) = run
            .battle
            .as_ref()
            .map_or((run.hull, 0.0), |b| (b.hull, b.shield));
        let hurt = hull / run.max_hull < 0.35;
        let mut line = format!("♥{}/{}", hull.ceil() as i32, run.max_hull as i32);
        if shield >= 1.0 {
            line += &format!(" ⛨{}", shield as i32);
        }
        tag(c, 5, 4, &line, if hurt { t.red } else { fg });
        tag(c, 5, 15, &format!("◆{}", run.gold), t.yellow);
        if let Some(b) = &run.battle {
            for k in 0..b.max_steam as i32 {
                let on = b.steam >= (k + 1) as f32;
                c.rect(3 + k * 4, 27, 3, 5, t.ink);
                c.rect(3 + k * 4, 27, 3, 4, if on { t.cyan } else { t.steel[0] });
            }
        }
        let right = v.w - 5;
        let (dir, _) = ACTS[run.act];
        let place = format!("~{dir} {}/{}", (run.next_layer()).min(8), 8);
        c.tag(right - width(&place), 4, &place, fg, t.ink);
        let state = if paused {
            Some(("pausado".to_string(), t.muted))
        } else if auto {
            Some(("autopilot".to_string(), t.green))
        } else {
            None
        };
        if let Some((s, col)) = state {
            c.tag(right - width(&s), 15, &s, mix(col, t.white, 0.25), t.ink);
        }
        if let Some(b) = &run.battle {
            let w = 70;
            let (label, col) = match b.boss() {
                Some(e) => (e.kind.def().name.to_string(), t.red),
                None if b.kind == Kind::Elite => ("elite".to_string(), t.orange),
                None => (String::new(), t.accent),
            };
            if !label.is_empty() {
                c.tag(right - width(&label), 26, &label, col, t.ink);
            }
            c.rect(right - w - 1, 38, w + 2, 4, t.ink);
            c.rect(right - w, 39, (w as f32 * b.progress()) as i32, 2, col);
        } else if !matches!(run.phase, Phase::Over { .. }) && !auto {
            // Trem parado à espera de uma decisão.
            let x = v.cam(run.cars.len()) + train_len(run.cars.len()) as i32 - 40;
            let hop = ((self.time * 4.0).sin() * 1.5) as i32;
            c.rect(x, 3 + hop, 13, 12, t.ink);
            c.rect(x + 1, 4 + hop, 11, 10, t.white);
            c.rect(x + 5, 14 + hop, 3, 2, t.white);
            c.text(x + 4, 6 + hop, "!", t.red);
        }
    }

    pub fn draw_banner(&self, c: &mut Canvas, v: &View) {
        let t = &self.natural;
        if let Some((text, ok, left)) = &self.banner {
            let w = width(text) + 14;
            let x = (v.w - w) / 2;
            let y = 3 - ((0.3 - left).max(0.0) * 60.0) as i32;
            c.rect(x, y, w, 13, t.ink);
            c.frame(x, y, w, 13, if *ok { t.green } else { t.red });
            c.text(x + 7, y + 3, text, t.white);
        }
    }
}
