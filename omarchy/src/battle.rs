//! Simulação de batalha: determinística, em passos fixos, sem nenhuma dependência de tela.
//!
//! O eixo x corre ao longo dos trilhos, com 0 na cauda. A locomotiva puxa pela direita,
//! então o trem se lê como um pipeline que termina nela: `kill | cron | dd | aurora`.
use crate::content::{Dot, Foe, Loco, MAX_LEVEL, Wagon};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

pub const DT: f32 = 1.0 / 60.0;
pub const LOCO_W: f32 = 58.0;
pub const PITCH: f32 = 42.0;
pub const SPAWN_DISTANCE: f32 = 230.0;
/// Fração da recarga a partir da qual o overclock é "perfeito".
pub const SWEET: f32 = 0.72;
pub const BASE_STEAM: f32 = 10.0;
const WHISTLE: f32 = 14.0;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Car {
    pub wagon: Wagon,
    pub level: u8,
}

/// O que a batalha precisa saber sobre o trem; nada aqui muda durante o combate.
#[derive(Clone, Debug)]
pub struct Loadout {
    pub loco: Loco,
    pub cars: Vec<Car>,
    pub dots: Vec<Dot>,
    pub hull: f32,
    pub max_hull: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Normal,
    Elite,
    Boss,
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: u32,
    pub kind: Foe,
    pub hp: f32,
    pub max_hp: f32,
    pub x: f32,
    pub y: f32,
    pub age: f32,
    /// Vagão perseguido; 0 é a locomotiva.
    pub slot: usize,
    pub latched: bool,
    pub cooldown: f32,
    pub burn: f32,
    pub slow: f32,
    pub mark: f32,
    pub stun: f32,
    pub flash: f32,
    pub elite: bool,
    pub revived: bool,
    pub phase: u8,
    /// Nome do processo real que emprestou a identidade a este inimigo.
    pub name: Option<String>,
}

impl Enemy {
    /// Heisenbugs somem em janelas regulares; vermes são intocáveis enquanto cavam.
    pub fn intangible(&self) -> bool {
        match self.kind {
            Foe::Heisen => self.age % 3.0 > 1.9,
            Foe::Segfault => !self.latched && self.age > 1.0,
            _ => self.age < 0.35,
        }
    }
    fn alive(&self) -> bool {
        self.hp > 0.0
    }
    fn targetable(&self) -> bool {
        self.alive() && !self.intangible()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shot {
    Shell,
    Saw,
    Pulse,
    Cat,
    Flame,
    Ice,
    Harpoon,
    Bomb,
    Blade,
    Light,
    Tack,
    Huge,
    Beam,
    Wipe,
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub shot: Shot,
    pub x: f32,
    pub y: f32,
    pub target: u32,
    pub damage: f32,
    pub wagon: Wagon,
    pub crit: bool,
    pub age: f32,
}

/// Avisos para quem desenha e toca som; não influenciam a simulação.
#[derive(Clone, Debug, PartialEq)]
pub enum Fx {
    Fire {
        slot: usize,
        wagon: Wagon,
    },
    Perfect {
        slot: usize,
    },
    Overclock {
        slot: usize,
    },
    Fizzle {
        slot: usize,
    },
    Hit {
        x: f32,
        y: f32,
        damage: f32,
        crit: bool,
    },
    Kill {
        x: f32,
        y: f32,
        kind: Foe,
    },
    Spawn {
        x: f32,
        y: f32,
    },
    Hull {
        slot: usize,
        damage: f32,
    },
    Blocked {
        slot: usize,
    },
    Shield {
        slot: usize,
        amount: f32,
    },
    Heal {
        slot: usize,
        amount: f32,
    },
    Steam {
        slot: usize,
    },
    Whistle,
    Bolt {
        x: f32,
        y: f32,
        slot: usize,
    },
    Doom {
        slot: usize,
    },
    Saved {
        slot: usize,
    },
    Phase,
    Gold {
        x: f32,
        y: f32,
    },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    Running,
    Won,
    Lost,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Slot {
    /// 0..1; dispara ao chegar em 1.
    pub charge: f32,
    pub disabled: f32,
    pub spin: f32,
    pub kick: f32,
}

pub struct Battle {
    pub load: Loadout,
    pub kind: Kind,
    pub hull: f32,
    pub shield: f32,
    pub steam: f32,
    pub max_steam: f32,
    pub whistle: f32,
    pub whistle_max: f32,
    pub slots: Vec<Slot>,
    pub enemies: Vec<Enemy>,
    pub shots: Vec<Projectile>,
    pub fx: Vec<Fx>,
    pub time: f32,
    pub gold: i32,
    pub kills: u32,
    pub perfects: u32,
    pub outcome: Outcome,
    /// CPU real da máquina, 0..1.
    pub cpu: f32,
    /// Vagão marcado pelo OOM Killer e tempo restante.
    pub doomed: Option<(usize, f32)>,
    queue: Vec<(f32, Foe, bool)>,
    total: usize,
    scale: f32,
    fury: f32,
    ignores: u32,
    reverted: bool,
    fired: u32,
    double_next: bool,
    last: Option<(Wagon, f32)>,
    next_id: u32,
    rng: Rng,
    elite_name: Option<String>,
}

/// Inimigos disponíveis por ato, do mais comum ao mais raro.
fn roster(act: usize) -> &'static [Foe] {
    match act {
        0 => &[Foe::Bug, Foe::Bug, Foe::Race, Foe::Zombie, Foe::Fork],
        1 => &[
            Foe::Bug,
            Foe::Leak,
            Foe::Race,
            Foe::Fork,
            Foe::Zombie,
            Foe::Daemon,
            Foe::Deadlock,
        ],
        _ => &[
            Foe::Race,
            Foe::Fork,
            Foe::Daemon,
            Foe::Heisen,
            Foe::Deadlock,
            Foe::Legacy,
            Foe::Leak,
            Foe::Zombie,
        ],
    }
}

impl Battle {
    /// `depth` é o número de paradas já percorridas na viagem inteira.
    pub fn new(
        load: Loadout,
        kind: Kind,
        act: usize,
        depth: usize,
        nice: u8,
        seed: u64,
        name: Option<String>,
    ) -> Self {
        let mut rng = Rng::new(seed);
        let d = depth as f32;
        let hard = nice as f32;
        let scale = (1.0 + 0.07 * d + 0.0034 * d * d) * (1.0 + 0.065 * hard);
        let fury = 0.72 * (1.0 + 0.04 * d) * (1.0 + 0.05 * hard);
        let has = |dot| load.dots.contains(&dot);
        let max_steam = BASE_STEAM + if has(Dot::Cache) { 3.0 } else { 0.0 };
        let mut whistle_max = WHISTLE;
        if load.loco == Loco::Aurora {
            whistle_max *= 0.75;
        }
        if has(Dot::Nanorc) {
            whistle_max *= 0.6;
        }
        let start = if has(Dot::Xinitrc) { 0.98 } else { 0.0 };

        let mut queue = Vec::new();
        let budget = match kind {
            Kind::Normal => 7.6 + 0.95 * d,
            Kind::Elite => 8.0 + 0.75 * d,
            Kind::Boss => 0.0,
        };
        if kind == Kind::Boss {
            queue.push((
                1.0,
                [Foe::Segfault, Foe::Oom, Foe::Panic][act.min(2)],
                false,
            ));
        } else {
            let pool = roster(act);
            let pair = [rng.pick(pool), rng.pick(pool), Some(Foe::Bug)];
            let mut left = budget;
            let mut t = 0.8;
            while left > 0.3 {
                // Ondas: um punhado de criaturas juntas, depois uma folga.
                let wave = 2 + rng.below(3);
                for _ in 0..wave {
                    let foe = rng.pick(&pair).flatten().unwrap_or(Foe::Bug);
                    queue.push((t, foe, false));
                    left -= foe.def().cost;
                    t += rng.range(0.25, 0.7);
                    if left <= 0.3 {
                        break;
                    }
                }
                t += rng.range(2.8, 4.4);
            }
            if kind == Kind::Elite {
                let foe = pool[pool.len() - 1 - rng.below(2)];
                queue.push((3.0, foe, true));
                queue.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
        }
        let total = queue.len();
        Self {
            hull: load.hull,
            shield: if has(Dot::Ssh) { 15.0 } else { 0.0 },
            steam: if has(Dot::Cache) { max_steam } else { 4.0 },
            max_steam,
            whistle: 0.0,
            whistle_max,
            slots: vec![
                Slot {
                    charge: start,
                    ..Slot::default()
                };
                load.cars.len()
            ],
            enemies: Vec::new(),
            shots: Vec::new(),
            fx: Vec::new(),
            time: 0.0,
            gold: 0,
            kills: 0,
            perfects: 0,
            outcome: Outcome::Running,
            cpu: 0.0,
            doomed: None,
            queue,
            total,
            scale,
            fury,
            ignores: if has(Dot::Gitignore) { 4 } else { 0 },
            reverted: false,
            fired: 0,
            double_next: false,
            last: None,
            next_id: 1,
            rng,
            elite_name: name,
            kind,
            load,
        }
    }

    fn has(&self, dot: Dot) -> bool {
        self.load.dots.contains(&dot)
    }

    pub fn train_len(&self) -> f32 {
        train_len(self.load.cars.len())
    }

    /// Fração da batalha já vencida, para a barra de percurso.
    pub fn progress(&self) -> f32 {
        if let Some(b) = self.boss() {
            return 1.0 - b.hp / b.max_hp;
        }
        let left = self.queue.len() as f32 + self.enemies.len() as f32 * 0.6;
        (1.0 - left / (self.total.max(1)) as f32).clamp(0.0, 1.0)
    }

    pub fn boss(&self) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.kind.boss())
    }

    pub fn power(&self, i: usize) -> f32 {
        let car = self.load.cars[i];
        let mut m = 1.0;
        if i > 0 && self.load.cars[i - 1].wagon == Wagon::Sudo {
            m += self.load.cars[i - 1].value() / 100.0;
        }
        if self.has(Dot::Tmux) && i + 1 == self.load.cars.len() {
            m += 0.45;
        }
        if self.has(Dot::Hypr) && all_different(&self.load.cars) {
            m += 0.2;
        }
        if self.load.loco == Loco::Porto {
            m += 0.15;
        }
        if car.wagon == Wagon::Top {
            m *= 1.0 + 1.5 * self.cpu;
        }
        m
    }

    /// Velocidade de recarga relativa do vagão `i`.
    pub fn rate(&self, i: usize) -> f32 {
        let mut r = 1.0 + 0.12 * self.cpu;
        for j in [i.wrapping_sub(1), i + 1] {
            if let Some(n) = self.load.cars.get(j)
                && n.wagon == Wagon::Nice
            {
                r += n.value() / 100.0;
            }
        }
        if self.has(Dot::Bashrc) {
            r += 0.1;
        }
        if self.load.loco == Loco::Porto {
            r -= 0.08;
        }
        if self.load.cars[i].wagon == Wagon::Yes {
            r *= 1.0 + self.slots[i].spin;
        }
        r
    }

    pub fn locked(&self, i: usize) -> bool {
        self.slots[i].disabled > 0.0
            || self
                .enemies
                .iter()
                .any(|e| e.kind == Foe::Deadlock && e.latched && e.alive() && e.slot == i + 1)
    }

    /// Overclock manual: dispara já. Na janela perfeita sai em dobro e custa menos vapor.
    pub fn overclock(&mut self, i: usize) -> bool {
        if self.outcome != Outcome::Running || i >= self.slots.len() {
            return false;
        }
        if let Some((slot, _)) = self.doomed
            && slot == i
            && self.steam >= 1.0
        {
            self.steam -= 1.0;
            self.doomed = None;
            self.fx.push(Fx::Saved { slot: i });
            return true;
        }
        let def = self.load.cars[i].wagon.def();
        if def.cooldown == 0.0 || self.locked(i) {
            self.fx.push(Fx::Fizzle { slot: i });
            return false;
        }
        let perfect = self.slots[i].charge >= SWEET;
        let cost = if perfect { 1.0 } else { 3.0 };
        if self.steam < cost {
            self.fx.push(Fx::Fizzle { slot: i });
            return false;
        }
        self.steam -= cost;
        self.slots[i].charge = 0.0;
        let mult = match (perfect, self.has(Dot::Vimrc)) {
            (true, true) => 2.5,
            (true, false) => 2.0,
            _ => 1.0,
        };
        if perfect {
            self.perfects += 1;
            self.fx.push(Fx::Perfect { slot: i });
        } else {
            self.fx.push(Fx::Overclock { slot: i });
        }
        self.fire(i, mult, 0);
        true
    }

    /// Apito: arremessa tudo que estiver agarrado ao trem.
    pub fn blow_whistle(&mut self) -> bool {
        if self.whistle > 0.0 || self.outcome != Outcome::Running {
            return false;
        }
        self.whistle = self.whistle_max;
        self.fx.push(Fx::Whistle);
        let len = self.train_len();
        for e in &mut self.enemies {
            if e.kind.boss() {
                e.stun = e.stun.max(0.8);
                e.flash = 0.2;
                continue;
            }
            if e.latched || (e.x > -40.0 && e.x < len + 40.0) {
                e.latched = false;
                e.stun = 1.6;
                let left = e.x < len / 2.0;
                e.x = if left {
                    (e.x - 70.0).min(-50.0)
                } else {
                    (e.x + 70.0).max(len + 50.0)
                };
                e.flash = 0.2;
            }
        }
        true
    }

    pub fn step(&mut self) {
        if self.outcome != Outcome::Running {
            return;
        }
        self.time += DT;
        self.whistle = (self.whistle - DT).max(0.0);
        let regen = 0.34
            * (1.0 + 0.6 * self.cpu)
            * if self.load.loco == Loco::Serra {
                1.4
            } else {
                1.0
            };
        self.steam = (self.steam + regen * DT).min(self.max_steam);
        while self.queue.first().is_some_and(|q| q.0 <= self.time) {
            let (_, foe, elite) = self.queue.remove(0);
            let front = self.rng.chance(0.5);
            self.spawn(foe, elite, front);
        }
        self.step_doom();
        for i in 0..self.slots.len() {
            let s = &mut self.slots[i];
            s.disabled = (s.disabled - DT).max(0.0);
            s.kick = (s.kick - DT * 5.0).max(0.0);
            let cd = self.load.cars[i].wagon.def().cooldown;
            if cd == 0.0 || self.locked(i) {
                continue;
            }
            let faster = 1.0 + 0.09 * (self.load.cars[i].level - 1) as f32;
            self.slots[i].charge += DT / cd * self.rate(i) * faster;
            if self.slots[i].charge >= 1.0 {
                if self.load.cars[i].wagon.is_attack()
                    && !self.enemies.iter().any(Enemy::targetable)
                {
                    self.slots[i].charge = 1.0;
                    continue;
                }
                self.slots[i].charge = 0.0;
                self.fire(i, 1.0, 0);
            }
        }
        self.step_shots();
        self.step_enemies();
        self.reap();
        if self.has(Dot::Gitconfig)
            && !self.reverted
            && self.hull > 0.0
            && self.hull < self.load.max_hull * 0.3
        {
            self.reverted = true;
            self.heal(0, 15.0);
        }
        if self.hull <= 0.0 {
            self.hull = 0.0;
            self.outcome = Outcome::Lost;
        } else if self.queue.is_empty() && self.enemies.is_empty() {
            self.outcome = Outcome::Won;
        }
    }

    fn step_doom(&mut self) {
        if let Some((slot, left)) = self.doomed {
            if left <= DT {
                self.doomed = None;
                self.slots[slot].disabled = 6.0;
                self.damage_hull(slot + 1, 4.0 * self.fury);
                self.fx.push(Fx::Doom { slot });
            } else {
                self.doomed = Some((slot, left - DT));
            }
        }
    }

    fn spawn(&mut self, foe: Foe, elite: bool, front: bool) {
        let def = foe.def();
        let slots = self.load.cars.len() + 1;
        let len = self.train_len();
        let slot = self.rng.below(slots);
        let mut hp = def.hp * self.scale * if elite { 4.2 } else { 1.0 };
        if foe.boss() {
            // Chefes já nascem com vida própria; a profundidade pesa menos.
            hp = def.hp * (1.0 + (self.scale - 1.0) * 0.35);
        }
        let x = match foe {
            Foe::Segfault => slot_x(slot, self.load.cars.len()),
            Foe::Oom | Foe::Panic => len + 100.0,
            _ if front => -SPAWN_DISTANCE - self.rng.range(0.0, 40.0),
            _ => len + SPAWN_DISTANCE + self.rng.range(0.0, 40.0),
        };
        let y = if def.air {
            self.rng.range(26.0, 34.0)
        } else {
            0.0
        };
        self.fx.push(Fx::Spawn { x, y });
        let e = Enemy {
            id: self.next_id,
            kind: foe,
            hp,
            max_hp: hp,
            x,
            y,
            age: 0.0,
            slot,
            latched: false,
            cooldown: def.interval,
            burn: 0.0,
            slow: 0.0,
            mark: 0.0,
            stun: 0.0,
            flash: 0.0,
            elite,
            revived: false,
            phase: 0,
            name: if elite || foe.boss() {
                self.elite_name.clone()
            } else {
                None
            },
        };
        self.next_id += 1;
        self.enemies.push(e);
    }

    fn spawn_near(&mut self, foe: Foe, x: f32, n: usize) {
        for k in 0..n {
            self.spawn(foe, false, true);
            if let Some(e) = self.enemies.last_mut() {
                e.x = x + (k as f32 - (n as f32 - 1.0) / 2.0) * 16.0;
                e.age = 0.2;
            }
        }
    }

    // ---- vagões ---------------------------------------------------------

    fn fire(&mut self, i: usize, mult: f32, depth: u8) {
        if depth > 3 {
            return;
        }
        let car = self.load.cars[i];
        self.slots[i].kick = 1.0;
        let mut m = mult * self.power(i);
        self.fired += 1;
        if self.double_next {
            self.double_next = false;
            m *= 2.0;
        }
        if self.has(Dot::ZshHistory) && self.fired.is_multiple_of(10) {
            self.double_next = true;
        }
        let v = car.value();
        self.fx.push(Fx::Fire {
            slot: i,
            wagon: car.wagon,
        });
        match car.wagon {
            Wagon::Ufw => {
                let amount = v * m;
                self.shield = (self.shield + amount).min(60.0);
                self.fx.push(Fx::Shield { slot: i, amount });
            }
            Wagon::Fsck => self.heal(i + 1, v * m),
            Wagon::Cache => {
                self.steam = (self.steam + v * m).min(self.max_steam);
                self.fx.push(Fx::Steam { slot: i });
            }
            Wagon::Cron => {
                if i + 1 < self.load.cars.len()
                    && self.load.cars[i + 1].wagon.def().cooldown > 0.0
                    && !self.locked(i + 1)
                {
                    self.fire(i + 1, v * m, depth + 1);
                }
            }
            Wagon::History => {
                if let Some((w, value)) = self.last {
                    self.attack(i, w, value * v / 100.0 * m, mult > 1.0);
                }
            }
            Wagon::Nice | Wagon::Sudo | Wagon::Tee => {}
            w => {
                if w == Wagon::Yes {
                    self.slots[i].spin = (self.slots[i].spin + 0.06).min(2.0);
                }
                self.last = Some((w, v * self.power(i)));
                self.attack(i, w, v * m, mult > 1.0);
            }
        }
        if let Some(next) = self.load.cars.get(i + 1)
            && next.wagon == Wagon::Tee
            && !self.locked(i + 1)
        {
            let copy = next.value() / 100.0 * self.power(i + 1);
            self.slots[i + 1].kick = 1.0;
            // A cópia sai do duplicador, mas não gera outra cópia.
            let v = v * m * copy;
            match car.wagon {
                Wagon::Ufw => self.shield = (self.shield + v).min(60.0),
                Wagon::Fsck => self.heal(i + 2, v),
                Wagon::Cache => self.steam = (self.steam + v).min(self.max_steam),
                Wagon::History => {
                    if let Some((w, value)) = self.last {
                        self.attack(i + 1, w, value * v / 100.0, false);
                    }
                }
                w if w.is_attack() => self.attack(i + 1, w, v, false),
                _ => {}
            }
        }
    }

    fn attack(&mut self, i: usize, wagon: Wagon, damage: f32, crit: bool) {
        let x = slot_x(i + 1, self.load.cars.len());
        let shot = match wagon {
            Wagon::Sed => Shot::Saw,
            Wagon::Ping => Shot::Pulse,
            Wagon::Cat => Shot::Cat,
            Wagon::Make => Shot::Flame,
            Wagon::Sleep => Shot::Ice,
            Wagon::Grep => Shot::Harpoon,
            Wagon::Curl => Shot::Bomb,
            Wagon::Sort => Shot::Blade,
            Wagon::Chmod => Shot::Light,
            Wagon::Find | Wagon::Yes | Wagon::Xargs => Shot::Tack,
            Wagon::Dd => Shot::Huge,
            Wagon::Top => Shot::Beam,
            Wagon::Rm => Shot::Wipe,
            _ => Shot::Shell,
        };
        let mut live: Vec<(u32, f32, f32)> = self
            .enemies
            .iter()
            .filter(|e| e.targetable())
            .map(|e| (e.id, (e.x - x).abs(), e.hp))
            .collect();
        if live.is_empty() {
            return;
        }
        let targets: Vec<u32> = match wagon {
            Wagon::Ping => self.rng.pick(&live).map(|t| t.0).into_iter().collect(),
            Wagon::Cat | Wagon::Sleep => {
                let n = if wagon == Wagon::Cat { 3 } else { 2 };
                self.rng.shuffle(&mut live);
                (0..n)
                    .filter(|k| wagon == Wagon::Cat || *k < live.len())
                    .map(|k| live[k % live.len()].0)
                    .collect()
            }
            Wagon::Grep => live
                .iter()
                .max_by(|a, b| a.2.total_cmp(&b.2))
                .map(|t| t.0)
                .into_iter()
                .collect(),
            Wagon::Sort => live
                .iter()
                .min_by(|a, b| a.2.total_cmp(&b.2))
                .map(|t| t.0)
                .into_iter()
                .collect(),
            Wagon::Xargs | Wagon::Rm => live.iter().map(|t| t.0).collect(),
            _ => live
                .iter()
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|t| t.0)
                .into_iter()
                .collect(),
        };
        for (k, target) in targets.into_iter().enumerate() {
            self.shots.push(Projectile {
                shot,
                x: x + (k as f32 - 1.0) * 3.0,
                y: 27.0,
                target,
                damage,
                wagon,
                crit,
                age: -(k as f32) * 0.05,
            });
        }
    }

    fn step_shots(&mut self) {
        let mut landed = Vec::new();
        for (k, s) in self.shots.iter_mut().enumerate() {
            s.age += DT;
            if s.age < 0.0 {
                continue;
            }
            let Some(e) = self.enemies.iter().find(|e| e.id == s.target && e.alive()) else {
                // Alvo sumiu: redireciona para o mais próximo do projétil.
                match self
                    .enemies
                    .iter()
                    .filter(|e| e.targetable())
                    .min_by(|a, b| (a.x - s.x).abs().total_cmp(&(b.x - s.x).abs()))
                {
                    Some(e) => s.target = e.id,
                    None => landed.push((k, None)),
                }
                continue;
            };
            let (tx, ty) = (e.x, e.y + e.kind.def().height * 0.5);
            let speed = match s.shot {
                Shot::Beam | Shot::Light | Shot::Wipe => 1400.0,
                Shot::Bomb | Shot::Huge => 330.0,
                Shot::Cat => 240.0,
                _ => 420.0,
            };
            let (dx, dy) = (tx - s.x, ty - s.y);
            let dist = (dx * dx + dy * dy).sqrt();
            let go = speed * DT;
            if dist <= go + 3.0 {
                landed.push((k, Some(e.id)));
            } else {
                s.x += dx / dist * go;
                s.y += dy / dist * go;
            }
        }
        for (k, hit) in landed.into_iter().rev() {
            let s = self.shots.swap_remove(k);
            if let Some(id) = hit {
                self.land(s, id);
            }
        }
    }

    fn land(&mut self, s: Projectile, id: u32) {
        let flat = if self.has(Dot::Env) { 2.0 } else { 0.0 };
        let Some(pos) = self.enemies.iter().position(|e| e.id == id) else {
            return;
        };
        let (cx, latched) = (self.enemies[pos].x, self.enemies[pos].latched);
        match s.wagon {
            Wagon::Make => {
                let burn = s.damage + flat;
                self.enemies[pos].burn += burn;
                self.hurt(pos, 1.0, s.crit, s.wagon);
            }
            Wagon::Sleep => {
                self.enemies[pos].slow = 3.0;
                self.hurt(pos, s.damage + flat, s.crit, s.wagon);
            }
            Wagon::Chmod => {
                self.hurt(pos, s.damage + flat, s.crit, s.wagon);
                self.enemies[pos].mark = 4.0;
            }
            Wagon::Sed => {
                let m = if latched { 2.0 } else { 1.0 };
                self.hurt(pos, s.damage * m + flat, s.crit, s.wagon);
            }
            Wagon::Curl => {
                for k in 0..self.enemies.len() {
                    if (self.enemies[k].x - cx).abs() < 42.0 && self.enemies[k].targetable() {
                        self.hurt(k, s.damage + flat, s.crit, s.wagon);
                    }
                }
            }
            _ => self.hurt(pos, s.damage + flat, s.crit, s.wagon),
        }
    }

    fn hurt(&mut self, k: usize, damage: f32, crit: bool, by: Wagon) {
        let e = &mut self.enemies[k];
        if e.hp <= 0.0 {
            return;
        }
        let mut d = damage;
        if e.mark > 0.0 {
            d *= 1.5;
        }
        if e.kind == Foe::Legacy {
            d = (d - 2.0).max(1.0);
        }
        e.hp -= d;
        e.flash = 0.12;
        let (x, y) = (e.x, e.y + e.kind.def().height * 0.7);
        let dead = e.hp <= 0.0;
        self.fx.push(Fx::Hit {
            x,
            y,
            damage: d,
            crit,
        });
        if dead {
            if by == Wagon::Find {
                self.gold += 1;
                self.fx.push(Fx::Gold { x, y });
            }
            if by == Wagon::Sort {
                for (c, s) in self.load.cars.iter().zip(&mut self.slots) {
                    if c.wagon == Wagon::Sort {
                        s.charge = s.charge.max(0.85);
                    }
                }
            }
        }
    }

    fn heal(&mut self, slot: usize, amount: f32) {
        self.hull = (self.hull + amount).min(self.load.max_hull);
        self.fx.push(Fx::Heal { slot, amount });
    }

    fn damage_hull(&mut self, slot: usize, damage: f32) {
        if self.ignores > 0 {
            self.ignores -= 1;
            self.fx.push(Fx::Blocked { slot });
            return;
        }
        let mut d = damage;
        if self.has(Dot::Docker) {
            d *= 0.8;
        }
        // Rede de segurança: depois de 75s os inimigos se enfurecem e a batalha termina.
        d *= 1.0 + ((self.time - 75.0) / 20.0).max(0.0);
        let absorbed = d.min(self.shield);
        self.shield -= absorbed;
        d -= absorbed;
        if d > 0.0 {
            self.hull -= d;
            self.fx.push(Fx::Hull { slot, damage: d });
        } else {
            self.fx.push(Fx::Blocked { slot });
        }
    }

    // ---- inimigos -------------------------------------------------------

    fn step_enemies(&mut self) {
        let cars = self.load.cars.len();
        let len = self.train_len();
        let burn_mult = if self.has(Dot::Xresources) { 2.0 } else { 1.0 };
        let mut hits: Vec<(usize, f32)> = Vec::new();
        let mut births: Vec<(Foe, f32, usize)> = Vec::new();
        let mut doom = false;
        let mut freeze = false;
        for k in 0..self.enemies.len() {
            let roll = self.rng.unit();
            let next_slot = self.rng.below(cars + 1);
            let e = &mut self.enemies[k];
            if e.hp <= 0.0 {
                continue;
            }
            let def = e.kind.def();
            e.age += DT;
            e.flash = (e.flash - DT).max(0.0);
            e.mark = (e.mark - DT).max(0.0);
            e.slow = (e.slow - DT).max(0.0);
            if e.burn > 0.0 {
                let tick = (e.burn * 0.5).max(3.0) * DT;
                let tick = tick.min(e.burn);
                e.burn -= tick;
                e.hp -= tick * burn_mult;
            }
            if e.stun > 0.0 {
                e.stun -= DT;
                continue;
            }
            let time = if e.slow > 0.0 { 0.5 } else { 1.0 };
            if e.kind == Foe::Leak && e.max_hp < def.hp * self.scale * 3.0 {
                let grow = 1.1 * self.scale * DT;
                e.hp += grow;
                e.max_hp += grow;
            }
            let bite = def.damage * self.fury * if e.elite { 1.7 } else { 1.0 };
            let goal = slot_x(e.slot, cars);
            match e.kind {
                Foe::Segfault => {
                    // Emerge, morde algumas vezes, mergulha e reaparece em outro vagão.
                    if !e.latched {
                        e.x += (goal - e.x).clamp(-def.speed * DT, def.speed * DT);
                        e.y = (e.y - 60.0 * DT).max(-30.0);
                        if (goal - e.x).abs() < 1.0 && e.y <= -29.0 || e.age < 1.0 {
                            e.latched = true;
                            e.cooldown = 1.2;
                            e.phase = 0;
                        }
                    } else {
                        e.y = (e.y + 90.0 * DT).min(0.0);
                        e.cooldown -= DT * time;
                        if e.cooldown <= 0.0 {
                            e.cooldown = def.interval;
                            hits.push((e.slot, bite));
                            e.phase += 1;
                            if e.phase == 2 {
                                births.push((Foe::Bug, e.x, 2));
                            }
                            if e.phase >= 4 {
                                e.latched = false;
                                e.slot = next_slot;
                            }
                        }
                    }
                }
                Foe::Oom => {
                    let goal = len * 0.5 + (e.age * 0.5).sin() * len * 0.45;
                    e.x += (goal - e.x).clamp(-60.0 * DT, 60.0 * DT);
                    e.y = 30.0 + (e.age * 1.7).sin() * 3.0;
                    e.cooldown -= DT * time;
                    if e.cooldown <= 0.0 {
                        e.phase = e.phase.wrapping_add(1);
                        e.cooldown = def.interval;
                        match e.phase % 3 {
                            1 => doom = true,
                            2 => {
                                hits.push((nearest_slot(e.x, cars), bite));
                                self.fx.push(Fx::Bolt {
                                    x: e.x,
                                    y: e.y,
                                    slot: nearest_slot(e.x, cars),
                                });
                            }
                            _ => births.push((
                                if roll < 0.5 { Foe::Zombie } else { Foe::Leak },
                                if roll < 0.25 || roll > 0.75 {
                                    -90.0
                                } else {
                                    len + 90.0
                                },
                                2,
                            )),
                        }
                    }
                }
                Foe::Panic => {
                    let goal = len * 0.5 + (e.age * 0.3).sin() * len * 0.3;
                    e.x += (goal - e.x).clamp(-50.0 * DT, 50.0 * DT);
                    e.y = 29.0 + (e.age * 1.2).sin() * 2.0;
                    let stage = ((1.0 - e.hp / e.max_hp) * 3.0) as u8;
                    if stage > e.phase {
                        e.phase = stage;
                        freeze = true;
                        births.push((Foe::Daemon, -80.0, 1));
                        births.push((Foe::Heisen, len + 80.0, 1 + stage as usize));
                    }
                    e.cooldown -= DT * time;
                    if e.cooldown <= 0.0 {
                        e.cooldown = def.interval - 0.45 * e.phase as f32;
                        self.fx.push(Fx::Bolt {
                            x: e.x,
                            y: e.y + 12.0,
                            slot: next_slot,
                        });
                        hits.push((next_slot, bite));
                        if roll < 0.28 {
                            births.push((
                                Foe::Race,
                                if roll < 0.14 { -150.0 } else { len + 150.0 },
                                2,
                            ));
                        }
                    }
                }
                Foe::Daemon => {
                    let side = if e.x < goal { -34.0 } else { 34.0 };
                    let dest = goal + side;
                    e.x += (dest - e.x).clamp(-def.speed * DT * time, def.speed * DT * time);
                    e.y = 30.0 + (e.age * 2.0).sin() * 3.0;
                    if (dest - e.x).abs() < 6.0 {
                        e.cooldown -= DT * time;
                        if e.cooldown <= 0.0 {
                            e.cooldown = def.interval;
                            hits.push((e.slot, bite));
                            self.fx.push(Fx::Bolt {
                                x: e.x,
                                y: e.y + 5.0,
                                slot: e.slot,
                            });
                        }
                    }
                }
                _ => {
                    if e.latched {
                        e.x = goal + ((e.id % 5) as f32 - 2.0) * 4.0;
                        e.cooldown -= DT * time;
                        if e.cooldown <= 0.0 {
                            e.cooldown = def.interval;
                            hits.push((e.slot, bite));
                        }
                    } else {
                        // Quem vem por terra agarra a primeira ponta do trem e sobe até o alvo.
                        e.x += (goal - e.x).clamp(-def.speed * DT * time, def.speed * DT * time);
                        if def.air {
                            let near = (1.0 - (goal - e.x).abs() / 90.0).clamp(0.0, 1.0);
                            e.y = 30.0 - near * 12.0 + (e.age * 5.0).sin() * 3.0;
                        } else {
                            let on_train = e.x > -4.0 && e.x < len + 4.0;
                            let top = if on_train { 17.0 } else { 0.0 };
                            e.y += (top - e.y).clamp(-80.0 * DT, 110.0 * DT);
                        }
                        if (goal - e.x).abs() < 2.0 {
                            e.latched = true;
                            e.cooldown = def.interval * 0.6;
                        }
                    }
                }
            }
        }
        for (slot, damage) in hits {
            self.damage_hull(slot, damage);
        }
        for (foe, x, n) in births {
            if self.enemies.len() < 14 {
                self.spawn_near(foe, x, n);
            }
        }
        if doom && self.doomed.is_none() && cars > 0 {
            let slot = self.rng.below(cars);
            self.doomed = Some((slot, 3.0));
        }
        if freeze {
            self.fx.push(Fx::Phase);
            for s in &mut self.slots {
                s.disabled = s.disabled.max(2.0);
            }
        }
    }

    fn reap(&mut self) {
        let mut k = 0;
        while k < self.enemies.len() {
            if self.enemies[k].hp > 0.0 {
                k += 1;
                continue;
            }
            if self.enemies[k].kind == Foe::Zombie && !self.enemies[k].revived {
                let e = &mut self.enemies[k];
                e.revived = true;
                e.hp = e.max_hp * 0.4;
                e.stun = 1.1;
                e.burn = 0.0;
                k += 1;
                continue;
            }
            let e = self.enemies.swap_remove(k);
            self.kills += 1;
            if self.has(Dot::Cookies) && self.kills.is_multiple_of(4) {
                self.heal(0, 1.0);
            }
            self.fx.push(Fx::Kill {
                x: e.x,
                y: e.y + e.kind.def().height * 0.5,
                kind: e.kind,
            });
            if e.kind == Foe::Fork {
                self.spawn_near(Foe::Child, e.x, if e.elite { 5 } else { 2 });
            }
            if e.kind.boss() {
                // A queda do chefe leva os lacaios junto.
                for other in self.enemies.drain(..) {
                    self.fx.push(Fx::Kill {
                        x: other.x,
                        y: other.y + 5.0,
                        kind: other.kind,
                    });
                }
                self.queue.clear();
                self.doomed = None;
                return;
            }
        }
    }
}

impl Car {
    pub fn new(wagon: Wagon) -> Self {
        Self { wagon, level: 1 }
    }
    pub fn value(self) -> f32 {
        self.wagon.def().power[(self.level.clamp(1, MAX_LEVEL) - 1) as usize]
    }
}

pub fn train_len(cars: usize) -> f32 {
    LOCO_W + cars as f32 * PITCH
}

/// Centro do vagão num trem de `cars` vagões; o slot 0 é a locomotiva.
pub fn slot_x(slot: usize, cars: usize) -> f32 {
    if slot == 0 {
        cars as f32 * PITCH + LOCO_W * 0.5
    } else {
        (slot as f32 - 0.5) * PITCH
    }
}

fn nearest_slot(x: f32, cars: usize) -> usize {
    (0..=cars)
        .min_by(|a, b| {
            (slot_x(*a, cars) - x)
                .abs()
                .total_cmp(&(slot_x(*b, cars) - x).abs())
        })
        .unwrap_or(0)
}

pub fn all_different(cars: &[Car]) -> bool {
    cars.iter()
        .enumerate()
        .all(|(i, c)| cars[..i].iter().all(|o| o.wagon != c.wagon))
}
