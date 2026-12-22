//! Uma viagem: mapa, paradas, recompensas e a composição do trem.
use crate::battle::{Battle, Car, Kind, Loadout, Outcome, all_different};
use crate::content::*;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

pub const LAYERS: usize = 8;
pub const TOTAL_STOPS: usize = LAYERS * 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stop {
    Battle,
    Elite,
    Shop,
    Workshop,
    Event,
    Treasure,
    Boss,
}

impl Stop {
    pub fn label(self) -> &'static str {
        match self {
            Stop::Battle => "Trecho infestado",
            Stop::Elite => "Processo descontrolado",
            Stop::Shop => "Estação com mercado",
            Stop::Workshop => "Oficina",
            Stop::Event => "Parada incerta",
            Stop::Treasure => "Bagagem perdida",
            Stop::Boss => "Fim da linha",
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            Stop::Battle => "Batalha. Ciclos e um vagão à escolha.",
            Stop::Elite => "Batalha difícil. Rende um dotfile.",
            Stop::Shop => "Compre vagões, dotfiles, reparos e vagas.",
            Stop::Workshop => "Repare o casco ou melhore um vagão.",
            Stop::Event => "Ninguém sabe o que há ali.",
            Stop::Treasure => "Um dotfile sem luta.",
            Stop::Boss => "O chefe do ato espera nos trilhos.",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node {
    pub stop: Stop,
    pub next: Vec<usize>,
    pub station: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Item {
    Car(Car),
    Dot(Dot),
    Repair,
    Slot,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    pub item: Item,
    pub price: i32,
    pub sold: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Phase {
    Map,
    Battle,
    Cars(Vec<Car>),
    Dots(Vec<Dot>),
    /// Trem cheio: escolher qual vagão sai para este entrar.
    Replace(Car),
    Upgrade,
    Shop(Vec<Offer>),
    Workshop,
    Event(usize),
    Told {
        event: usize,
        text: String,
    },
    Over {
        won: bool,
    },
}

/// Tudo que o jogador (ou o piloto automático) pode decidir.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cmd {
    Go(usize),
    Take(usize),
    Skip,
    Replace(usize),
    Buy(usize),
    Repair,
    Upgrade(usize),
    Choose(usize),
    Leave,
    Move(usize, bool),
    Sell(usize),
}

#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct Tally {
    pub kills: u32,
    pub perfects: u32,
    pub battles: u32,
    pub earned: i32,
    pub seconds: f32,
}

#[derive(Serialize, Deserialize)]
pub struct Run {
    pub seed: u64,
    pub loco: Loco,
    pub nice: u8,
    pub cars: Vec<Car>,
    pub dots: Vec<Dot>,
    pub slots: usize,
    pub hull: f32,
    pub max_hull: f32,
    pub gold: i32,
    pub act: usize,
    /// Parada atual dentro do ato; `None` antes da primeira.
    pub at: Option<(usize, usize)>,
    pub map: Vec<Vec<Node>>,
    pub phase: Phase,
    pub pending: Vec<Phase>,
    pub tally: Tally,
    pub killer: Option<String>,
    pub pool: Vec<Wagon>,
    /// Viagem conduzida pelo piloto automático em algum momento.
    pub assisted: bool,
    pub cargo_bonus: u32,
    battle_seed: u64,
    foe_name: Option<String>,
    rng: Rng,
    #[serde(skip)]
    pub battle: Option<Box<Battle>>,
    #[serde(skip)]
    pub linger: f32,
    /// Compasso do piloto automático entre decisões.
    #[serde(skip)]
    pub think: f32,
}

impl Run {
    pub fn new(loco: Loco, nice: u8, seed: u64, pool: Vec<Wagon>) -> Self {
        let def = loco.def();
        let mut rng = Rng::new(seed);
        let mut run = Self {
            seed,
            loco,
            nice,
            cars: def.start.iter().map(|w| Car::new(*w)).collect(),
            dots: Vec::new(),
            slots: START_SLOTS,
            hull: def.hull as f32,
            max_hull: def.hull as f32,
            gold: 20,
            act: 0,
            at: None,
            map: make_map(&mut rng),
            phase: Phase::Map,
            pending: Vec::new(),
            tally: Tally::default(),
            killer: None,
            pool,
            assisted: false,
            cargo_bonus: 0,
            battle_seed: 0,
            foe_name: None,
            rng,
            battle: None,
            linger: 0.0,
            think: 0.0,
        };
        if loco == Loco::Tux {
            // Pelo menos um ataque, ou a primeira batalha seria impossível.
            let attacks: Vec<Wagon> = run.pool.iter().copied().filter(|w| w.is_attack()).collect();
            run.cars
                .push(Car::new(run.rng.pick(&attacks).unwrap_or(Wagon::Kill)));
            while run.cars.len() < 3 {
                let car = run.roll_car(0);
                if run.cars.iter().all(|c| c.wagon != car.wagon) {
                    run.cars.push(Car::new(car.wagon));
                }
            }
            if let Some(d) = run.roll_dots(1).pop() {
                run.gain_dot(d);
            }
        }
        run
    }

    pub fn depth(&self) -> usize {
        self.act * LAYERS + self.at.map_or(0, |a| a.0)
    }

    pub fn has(&self, d: Dot) -> bool {
        self.dots.contains(&d)
    }

    /// Paradas alcançáveis a partir da posição atual, como índices da próxima camada.
    pub fn options(&self) -> Vec<usize> {
        match self.at {
            None => (0..self.map[0].len()).collect(),
            Some((l, n)) => self.map[l][n].next.clone(),
        }
    }

    pub fn next_layer(&self) -> usize {
        self.at.map_or(0, |a| a.0 + 1)
    }

    pub fn station(&self) -> &'static str {
        self.at
            .map_or(STATIONS[0], |(l, n)| STATIONS[self.map[l][n].station])
    }

    pub fn loadout(&self) -> Loadout {
        Loadout {
            loco: self.loco,
            cars: self.cars.clone(),
            dots: self.dots.clone(),
            hull: self.hull,
            max_hull: self.max_hull,
        }
    }

    pub fn score(&self) -> i32 {
        let won = matches!(self.phase, Phase::Over { won: true });
        let base = self.depth() as i32 * 10
            + self.tally.kills as i32
            + self.tally.perfects as i32
            + self.act as i32 * 40
            + if won { 200 } else { 0 };
        base * (10 + i32::from(self.nice)) / 10
    }

    /// Só aceita mexer no trem com ele parado.
    pub fn can_edit(&self) -> bool {
        !matches!(
            self.phase,
            Phase::Battle | Phase::Over { .. } | Phase::Replace(_)
        )
    }

    pub fn sell_price(car: Car) -> i32 {
        8 + 6 * i32::from(car.wagon.def().rarity) + 8 * (i32::from(car.level) - 1)
    }

    /// `foe_name` identifica o processo real mais pesado da máquina no momento.
    pub fn act(&mut self, cmd: Cmd, foe_name: Option<String>) -> bool {
        match (self.phase.clone(), cmd) {
            (_, Cmd::Move(i, right)) if self.can_edit() => {
                let j = if right { i + 1 } else { i.wrapping_sub(1) };
                if i < self.cars.len() && j < self.cars.len() {
                    self.cars.swap(i, j);
                    return true;
                }
                false
            }
            (_, Cmd::Sell(i)) if self.can_edit() => {
                // O trem nunca pode ficar sem nenhum ataque.
                let attacks = self.cars.iter().filter(|c| c.wagon.is_attack()).count();
                if i >= self.cars.len() || (attacks <= 1 && self.cars[i].wagon.is_attack()) {
                    return false;
                }
                let car = self.cars.remove(i);
                self.gold += Self::sell_price(car);
                true
            }
            (Phase::Map, Cmd::Go(n)) if self.options().contains(&n) => {
                self.arrive(n, foe_name);
                true
            }
            (Phase::Cars(options), Cmd::Take(i)) if i < options.len() => {
                self.next_phase();
                self.gain_car(options[i]);
                true
            }
            (Phase::Cars(_), Cmd::Skip) => {
                self.gold += 8;
                self.next_phase();
                true
            }
            (Phase::Dots(options), Cmd::Take(i)) if i < options.len() => {
                self.gain_dot(options[i]);
                self.next_phase();
                true
            }
            (Phase::Dots(_) | Phase::Upgrade, Cmd::Skip) => {
                self.next_phase();
                true
            }
            (Phase::Replace(car), Cmd::Replace(i)) if i < self.cars.len() => {
                let others = self
                    .cars
                    .iter()
                    .enumerate()
                    .any(|(k, c)| k != i && c.wagon.is_attack());
                if !others && !car.wagon.is_attack() {
                    return false;
                }
                self.gold += Self::sell_price(self.cars[i]);
                self.cars[i] = car;
                self.next_phase();
                true
            }
            (Phase::Replace(car), Cmd::Skip) => {
                self.gold += Self::sell_price(car);
                self.next_phase();
                true
            }
            (Phase::Upgrade, Cmd::Upgrade(i)) => {
                if !self.upgrade(i) {
                    return false;
                }
                self.next_phase();
                true
            }
            (Phase::Shop(mut offers), Cmd::Buy(i)) if i < offers.len() => {
                let offer = &mut offers[i];
                if offer.sold || offer.price > self.gold {
                    return false;
                }
                match offer.item.clone() {
                    Item::Repair if self.hull >= self.max_hull => return false,
                    Item::Repair => {
                        self.hull = (self.hull + 15.0).min(self.max_hull);
                        self.gold -= offer.price;
                        offer.price += 6;
                        self.phase = Phase::Shop(offers);
                    }
                    Item::Slot => {
                        self.gold -= offer.price;
                        self.slots = (self.slots + 1).min(MAX_SLOTS);
                        offer.sold = true;
                        self.phase = Phase::Shop(offers);
                    }
                    Item::Dot(d) => {
                        self.gold -= offer.price;
                        offer.sold = true;
                        self.gain_dot(d);
                        self.phase = Phase::Shop(offers);
                    }
                    Item::Car(car) => {
                        self.gold -= offer.price;
                        offer.sold = true;
                        self.phase = Phase::Shop(offers);
                        self.gain_car(car);
                    }
                }
                true
            }
            (Phase::Shop(_), Cmd::Leave) => {
                self.next_phase();
                true
            }
            (Phase::Workshop, Cmd::Repair) => {
                self.hull = (self.hull + (self.max_hull * 0.4).round()).min(self.max_hull);
                self.next_phase();
                true
            }
            (Phase::Workshop, Cmd::Upgrade(i)) => {
                if !self.upgrade(i) {
                    return false;
                }
                self.next_phase();
                true
            }
            (Phase::Workshop, Cmd::Leave) => {
                self.next_phase();
                true
            }
            (Phase::Event(id), Cmd::Choose(i)) if i < EVENTS[id].choices.len() => {
                let c = &EVENTS[id].choices[i];
                if !self.affordable(c) {
                    return false;
                }
                let good = self.rng.unit() < c.odds;
                let (effects, text) = if good {
                    (c.good, c.good_text)
                } else {
                    (c.bad, c.bad_text)
                };
                self.pending.push(Phase::Map);
                self.phase = Phase::Told {
                    event: id,
                    text: text.to_string(),
                };
                for e in effects {
                    self.apply(*e);
                }
                true
            }
            (Phase::Told { .. }, Cmd::Leave) => {
                self.next_phase();
                true
            }
            _ => false,
        }
    }

    pub fn affordable(&self, c: &Choice) -> bool {
        c.good
            .iter()
            .all(|e| !matches!(e, Eff::Gold(g) if *g < 0 && self.gold < -g))
    }

    fn next_phase(&mut self) {
        self.phase = self.pending.pop().unwrap_or(Phase::Map);
        self.think = 0.0;
    }

    fn upgrade(&mut self, i: usize) -> bool {
        match self.cars.get_mut(i) {
            Some(c) if c.level < MAX_LEVEL => {
                c.level += 1;
                true
            }
            _ => false,
        }
    }

    pub fn can_upgrade(&self) -> bool {
        self.cars.iter().any(|c| c.level < MAX_LEVEL)
    }

    /// Cópia do mesmo comando melhora o vagão existente; trem cheio pede substituição.
    fn gain_car(&mut self, car: Car) {
        if let Some(own) = self
            .cars
            .iter_mut()
            .find(|c| c.wagon == car.wagon && c.level < MAX_LEVEL)
        {
            own.level = (own.level + car.level).min(MAX_LEVEL);
        } else if self.cars.len() < self.slots {
            self.cars.push(car);
        } else {
            let back = std::mem::replace(&mut self.phase, Phase::Replace(car));
            self.pending.push(back);
        }
    }

    fn gain_dot(&mut self, d: Dot) {
        if self.has(d) {
            return;
        }
        if d == Dot::Profile {
            self.max_hull += 15.0;
            self.hull += 15.0;
        }
        self.dots.push(d);
    }

    fn apply(&mut self, e: Eff) {
        match e {
            Eff::Gold(g) => self.gold = (self.gold + g).max(0),
            // Evento machuca, mas nunca encerra a viagem sozinho.
            Eff::Hull(h) => self.hull = (self.hull + h as f32).clamp(1.0, self.max_hull),
            Eff::MaxHull(h) => {
                self.max_hull = (self.max_hull + h as f32).max(20.0);
                self.hull = (self.hull + h.max(0) as f32).min(self.max_hull);
            }
            Eff::Dotfile => {
                let options = self.roll_dots(1);
                match options.first() {
                    Some(d) => self.gain_dot(*d),
                    None => self.gold += 30,
                }
            }
            Eff::Wagon(r) => {
                let car = self.roll_car_of(r);
                self.pending.push(Phase::Cars(vec![car]));
            }
            Eff::Upgrade => {
                if self.can_upgrade() {
                    self.pending.push(Phase::Upgrade);
                } else {
                    self.gold += 20;
                }
            }
            Eff::LoseWagon => {
                let safe: Vec<usize> = (0..self.cars.len())
                    .filter(|i| {
                        self.cars
                            .iter()
                            .enumerate()
                            .any(|(k, c)| k != *i && c.wagon.is_attack())
                    })
                    .collect();
                if let Some(i) = self.rng.pick(&safe) {
                    self.cars.remove(i);
                }
            }
            Eff::Slot => {
                if self.slots < MAX_SLOTS {
                    self.slots += 1;
                } else {
                    self.gold += 40;
                }
            }
        }
    }

    // ---- sorteios ---------------------------------------------------------

    fn roll_car_of(&mut self, rarity: u8) -> Car {
        for r in (0..=rarity).rev() {
            let c: Vec<Wagon> = self
                .pool
                .iter()
                .copied()
                .filter(|w| w.def().rarity == r)
                .collect();
            if let Some(w) = self.rng.pick(&c) {
                return Car::new(w);
            }
        }
        Car::new(Wagon::Kill)
    }

    fn roll_car(&mut self, bonus: u8) -> Car {
        let r = self.rng.unit() + 0.06 * self.act as f32 + 0.12 * f32::from(bonus);
        let mut car = self.roll_car_of(if r > 0.93 {
            2
        } else if r > 0.58 {
            1
        } else {
            0
        });
        // Quem já está no trem aparece um pouco mais: especializar-se deve ser possível.
        if self.rng.chance(0.22) {
            let own: Vec<Wagon> = self
                .cars
                .iter()
                .filter(|c| c.level < MAX_LEVEL)
                .map(|c| c.wagon)
                .collect();
            if let Some(w) = self.rng.pick(&own) {
                car = Car::new(w);
            }
        }
        if self.rng.chance(0.14 * self.act as f32) {
            car.level = 2;
        }
        car
    }

    fn roll_cars(&mut self, n: usize, bonus: u8) -> Vec<Car> {
        let mut out: Vec<Car> = Vec::new();
        for _ in 0..80 {
            if out.len() == n {
                break;
            }
            let car = self.roll_car(bonus);
            let maxed = self
                .cars
                .iter()
                .any(|c| c.wagon == car.wagon && c.level == MAX_LEVEL);
            if !maxed && out.iter().all(|c| c.wagon != car.wagon) {
                out.push(car);
            }
        }
        out
    }

    fn roll_dots(&mut self, n: usize) -> Vec<Dot> {
        let mut all: Vec<Dot> = DOTS
            .iter()
            .map(|d| d.id)
            .filter(|d| !self.has(*d))
            .collect();
        self.rng.shuffle(&mut all);
        all.truncate(n);
        all
    }

    fn choice_count(&self) -> usize {
        if self.has(Dot::Plan) { 4 } else { 3 }
    }

    // ---- paradas ----------------------------------------------------------

    fn arrive(&mut self, n: usize, foe_name: Option<String>) {
        let layer = self.next_layer();
        self.at = Some((layer, n));
        self.pending.clear();
        self.phase = match self.map[layer][n].stop {
            Stop::Battle | Stop::Elite | Stop::Boss => {
                self.battle_seed = self.rng.draw();
                self.foe_name = foe_name;
                Phase::Battle
            }
            Stop::Shop => self.stock_shop(),
            Stop::Workshop => Phase::Workshop,
            Stop::Event => Phase::Event(self.rng.below(EVENTS.len())),
            Stop::Treasure => Phase::Dots(self.roll_dots(2)),
        };
        if self.phase == Phase::Dots(Vec::new()) {
            self.gold += 40;
            self.phase = Phase::Map;
        }
        self.start_battle();
    }

    fn stock_shop(&mut self) -> Phase {
        let mut offers = Vec::new();
        for car in self.roll_cars(4, 1) {
            let base = [26, 40, 60][car.wagon.def().rarity as usize];
            let price = base * (1 + i32::from(car.level)) / 2 + self.rng.below(6) as i32;
            offers.push(Offer {
                item: Item::Car(car),
                price,
                sold: false,
            });
        }
        for d in self.roll_dots(2) {
            offers.push(Offer {
                item: Item::Dot(d),
                price: 54 + self.rng.below(10) as i32,
                sold: false,
            });
        }
        offers.push(Offer {
            item: Item::Repair,
            price: 14,
            sold: false,
        });
        if self.slots < MAX_SLOTS {
            offers.push(Offer {
                item: Item::Slot,
                price: 45 + 25 * (self.slots - START_SLOTS) as i32,
                sold: false,
            });
        }
        Phase::Shop(offers)
    }

    /// (Re)cria a batalha da parada atual; também usado ao abrir um save no meio dela.
    pub fn start_battle(&mut self) {
        if self.phase != Phase::Battle || self.battle.is_some() {
            return;
        }
        let Some((l, n)) = self.at else { return };
        let kind = match self.map[l][n].stop {
            Stop::Elite => Kind::Elite,
            Stop::Boss => Kind::Boss,
            _ => Kind::Normal,
        };
        self.linger = 0.0;
        self.battle = Some(Box::new(Battle::new(
            self.loadout(),
            kind,
            self.act,
            self.depth(),
            self.nice,
            self.battle_seed,
            self.foe_name.clone(),
        )));
    }

    /// Avança a batalha em um passo fixo. Devolve `true` quando a fase mudou.
    pub fn tick(&mut self, cpu: f32) -> bool {
        self.start_battle();
        let Some(b) = &mut self.battle else {
            return false;
        };
        b.cpu = cpu.clamp(0.0, 1.0);
        if b.outcome == Outcome::Running {
            b.step();
            self.tally.seconds += crate::battle::DT;
            return false;
        }
        // Um respiro para ver a última explosão antes da próxima tela.
        self.linger += crate::battle::DT;
        if self.linger < 1.4 {
            return false;
        }
        self.finish_battle();
        true
    }

    fn finish_battle(&mut self) {
        let Some(b) = self.battle.take() else { return };
        self.hull = b.hull;
        self.tally.kills += b.kills;
        self.tally.perfects += b.perfects;
        self.tally.battles += 1;
        self.think = 0.0;
        if b.outcome == Outcome::Lost {
            self.killer = b
                .enemies
                .iter()
                .max_by(|x, y| x.max_hp.total_cmp(&y.max_hp))
                .map(|e| match &e.name {
                    Some(n) => format!("{} ({n})", e.kind.def().name),
                    None => e.kind.def().name.to_string(),
                });
            self.phase = Phase::Over { won: false };
            return;
        }
        let depth = self.depth() as i32;
        let mut gold = match b.kind {
            Kind::Normal => 12 + self.rng.below(6) as i32 + depth / 3,
            Kind::Elite => 24 + self.rng.below(8) as i32 + depth / 3,
            Kind::Boss => 45,
        } + b.gold;
        if self.has(Dot::Netrc) {
            gold += 8;
        }
        self.gold += gold;
        self.tally.earned += gold;
        self.pending = vec![Phase::Map];
        let n = self.choice_count();
        match b.kind {
            Kind::Normal => {
                let cars = self.roll_cars(n, 0);
                self.pending.push(Phase::Cars(cars));
            }
            Kind::Elite => {
                let cars = self.roll_cars(n, 2);
                self.pending.push(Phase::Cars(cars));
                let dots = self.roll_dots(2);
                self.pending.push(Phase::Dots(dots));
            }
            Kind::Boss => {
                if self.act == 2 {
                    self.phase = Phase::Over { won: true };
                    return;
                }
                let dots = self.roll_dots(3);
                self.pending.push(Phase::Dots(dots));
                self.act += 1;
                self.at = None;
                self.map = make_map(&mut self.rng);
                self.hull = (self.hull + (self.max_hull * 0.5).round()).min(self.max_hull);
                self.slots = (self.slots + 1).min(MAX_SLOTS);
            }
        }
        self.pending.retain(|p| {
            !matches!(p, Phase::Dots(d) if d.is_empty())
                && !matches!(p, Phase::Cars(c) if c.is_empty())
        });
        self.next_phase();
    }

    // ---- piloto automático --------------------------------------------------

    /// Decisão razoável para a fase atual. Também é o jogador dos testes de balanceamento.
    pub fn autopilot(&mut self) -> Option<Cmd> {
        self.assisted = true;
        if self.can_edit() {
            self.arrange();
        }
        match &self.phase {
            Phase::Map => {
                let layer = self.next_layer();
                let health = self.hull / self.max_hull;
                self.options()
                    .into_iter()
                    .map(|n| {
                        let v = match self.map[layer][n].stop {
                            Stop::Battle => 5.0,
                            Stop::Elite if health > 0.65 => 6.5,
                            Stop::Elite => 0.5,
                            Stop::Shop if self.gold >= 40 => 7.0,
                            Stop::Shop => 3.0,
                            Stop::Workshop => 4.5 + 5.0 * (1.0 - health),
                            Stop::Event => 5.0,
                            Stop::Treasure => 8.0,
                            Stop::Boss => 1.0,
                        };
                        (n, v)
                    })
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(n, _)| Cmd::Go(n))
            }
            Phase::Battle | Phase::Over { .. } => None,
            Phase::Cars(options) => {
                let best = options
                    .iter()
                    .enumerate()
                    .map(|(i, c)| (i, self.gain_from(*c)))
                    .max_by(|a, b| a.1.total_cmp(&b.1))?;
                Some(if best.1 > 0.0 {
                    Cmd::Take(best.0)
                } else {
                    Cmd::Skip
                })
            }
            Phase::Dots(_) => Some(Cmd::Take(0)),
            Phase::Replace(car) => {
                let best = (0..self.cars.len())
                    .map(|i| {
                        let mut cars = self.cars.clone();
                        cars[i] = *car;
                        (i, best_order(&self.dots, self.loco, &cars).1)
                    })
                    .max_by(|a, b| a.1.total_cmp(&b.1))?;
                let now = strength(&self.dots, self.loco, &self.cars);
                Some(if best.1 > now {
                    Cmd::Replace(best.0)
                } else {
                    Cmd::Skip
                })
            }
            Phase::Upgrade => Some(self.best_upgrade().map_or(Cmd::Skip, Cmd::Upgrade)),
            Phase::Workshop => {
                if self.hull / self.max_hull < 0.7 {
                    Some(Cmd::Repair)
                } else {
                    Some(self.best_upgrade().map_or(Cmd::Repair, Cmd::Upgrade))
                }
            }
            Phase::Shop(offers) => {
                let mut best: Option<(usize, f32)> = None;
                for (i, o) in offers.iter().enumerate() {
                    if o.sold || o.price > self.gold {
                        continue;
                    }
                    let v = match &o.item {
                        Item::Car(c) => self.gain_from(*c) * 1.3,
                        Item::Dot(_) => 6.0,
                        Item::Slot if self.cars.len() >= self.slots => 7.0,
                        Item::Slot => 1.0,
                        Item::Repair if self.hull < self.max_hull * 0.6 => 9.0,
                        Item::Repair => 0.0,
                    };
                    if v > 1.5 && best.is_none_or(|b| v > b.1) {
                        best = Some((i, v));
                    }
                }
                Some(best.map_or(Cmd::Leave, |b| Cmd::Buy(b.0)))
            }
            Phase::Event(id) => (0..EVENTS[*id].choices.len())
                .rev()
                .filter(|i| self.affordable(&EVENTS[*id].choices[*i]))
                .max_by_key(|i| {
                    let c = &EVENTS[*id].choices[*i];
                    (c.odds * 10.0) as i32 + i32::from(!c.good.is_empty()) * 4
                })
                .map(Cmd::Choose),
            Phase::Told { .. } => Some(Cmd::Leave),
        }
    }

    fn best_upgrade(&self) -> Option<usize> {
        (0..self.cars.len())
            .filter(|i| self.cars[*i].level < MAX_LEVEL)
            .map(|i| {
                let mut cars = self.cars.clone();
                cars[i].level += 1;
                (i, strength(&self.dots, self.loco, &cars))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|b| b.0)
    }

    /// Quanto o trem melhora com este vagão, já contando a troca se estiver cheio.
    fn gain_from(&self, car: Car) -> f32 {
        let now = strength(&self.dots, self.loco, &self.cars);
        let mut cars = self.cars.clone();
        if let Some(own) = cars
            .iter_mut()
            .find(|c| c.wagon == car.wagon && c.level < MAX_LEVEL)
        {
            own.level = (own.level + car.level).min(MAX_LEVEL);
            return best_order(&self.dots, self.loco, &cars).1 - now;
        }
        if cars.len() < self.slots {
            cars.push(car);
            return best_order(&self.dots, self.loco, &cars).1 - now;
        }
        (0..cars.len())
            .map(|i| {
                let mut c = cars.clone();
                c[i] = car;
                best_order(&self.dots, self.loco, &c).1 - now
            })
            .fold(f32::MIN, f32::max)
    }

    fn arrange(&mut self) {
        self.cars = best_order(&self.dots, self.loco, &self.cars).0;
    }
}

/// Estimativa de força do pipeline em dano por segundo equivalente.
pub fn strength(dots: &[Dot], loco: Loco, cars: &[Car]) -> f32 {
    let has = |d| dots.contains(&d);
    let mut power = vec![1.0f32; cars.len()];
    let mut rate = vec![1.0f32; cars.len()];
    for i in 0..cars.len() {
        if i > 0 && cars[i - 1].wagon == Wagon::Sudo {
            power[i] += cars[i - 1].value() / 100.0;
        }
        if has(Dot::Tmux) && i + 1 == cars.len() {
            power[i] += 0.45;
        }
        if has(Dot::Hypr) && all_different(cars) {
            power[i] += 0.2;
        }
        if loco == Loco::Porto {
            power[i] += 0.15;
        }
        for j in [i.wrapping_sub(1), i + 1] {
            if let Some(n) = cars.get(j)
                && n.wagon == Wagon::Nice
            {
                rate[i] += n.value() / 100.0;
            }
        }
        rate[i] *= 1.0 + 0.09 * f32::from(cars[i].level - 1);
    }
    // Valor de um disparo, contando alvos múltiplos típicos.
    let shot = |i: usize| -> f32 {
        let v = cars[i].value() * power[i];
        v * match cars[i].wagon {
            Wagon::Cat => 2.8,
            Wagon::Xargs => 3.2,
            Wagon::Rm => 3.0,
            Wagon::Curl => 1.7,
            Wagon::Sed => 1.35,
            Wagon::Sleep => 3.2,
            Wagon::Chmod => 5.0,
            Wagon::Sort => 1.3,
            Wagon::Find => 1.15,
            Wagon::Yes => 1.6,
            Wagon::Top => 1.3,
            Wagon::Ufw => 3.4,
            Wagon::Fsck => 8.0,
            Wagon::Cache => 10.0,
            Wagon::Nice | Wagon::Sudo | Wagon::Tee | Wagon::Cron | Wagon::History => 0.0,
            _ => 1.0,
        }
    };
    let best_attack = (0..cars.len())
        .filter(|i| cars[*i].wagon.is_attack())
        .map(shot)
        .fold(0.0, f32::max);
    let mut total = 0.0;
    for i in 0..cars.len() {
        let cd = cars[i].wagon.def().cooldown;
        if cd == 0.0 {
            continue;
        }
        let per = rate[i] / cd;
        let mut value = match cars[i].wagon {
            Wagon::Cron if i + 1 < cars.len() => shot(i + 1) * cars[i].value(),
            Wagon::History => best_attack * 0.7 * cars[i].value() / 100.0,
            _ => shot(i),
        };
        if i + 1 < cars.len() && cars[i + 1].wagon == Wagon::Tee {
            value *= 1.0 + cars[i + 1].value() / 100.0;
        }
        total += value * per;
    }
    total
}

/// Melhor ordem do trem por subida de encosta com trocas e deslocamentos.
pub fn best_order(dots: &[Dot], loco: Loco, cars: &[Car]) -> (Vec<Car>, f32) {
    let mut best = cars.to_vec();
    let mut score = strength(dots, loco, &best);
    loop {
        let mut improved = false;
        for i in 0..best.len() {
            for j in 0..best.len() {
                if i == j {
                    continue;
                }
                let mut moved = best.clone();
                let c = moved.remove(i);
                moved.insert(j, c);
                let mut swapped = best.clone();
                swapped.swap(i, j);
                for t in [moved, swapped] {
                    let s = strength(dots, loco, &t);
                    if s > score + 1e-3 {
                        score = s;
                        best = t;
                        improved = true;
                    }
                }
            }
        }
        if !improved {
            return (best, score);
        }
    }
}

fn make_map(rng: &mut Rng) -> Vec<Vec<Node>> {
    let mut stations: Vec<usize> = (0..STATIONS.len()).collect();
    rng.shuffle(&mut stations);
    let mut layers: Vec<Vec<Node>> = Vec::new();
    let mut k = 0;
    for l in 0..LAYERS {
        let width = match l {
            0 => 2,
            _ if l == LAYERS - 1 => 1,
            _ => 2 + rng.below(2),
        };
        let mut row: Vec<Node> = Vec::new();
        for n in 0..width {
            let stop = loop {
                let s = match l {
                    0 => Stop::Battle,
                    _ if l == LAYERS - 1 => Stop::Boss,
                    // Véspera do chefe: sempre dá para se preparar.
                    _ if l == LAYERS - 2 => {
                        if n % 2 == 0 {
                            Stop::Workshop
                        } else {
                            Stop::Shop
                        }
                    }
                    _ => match rng.below(100) {
                        0..=41 => Stop::Battle,
                        42..=56 if l >= 2 => Stop::Elite,
                        42..=74 => Stop::Event,
                        75..=86 if l >= 2 => Stop::Shop,
                        87..=93 if l >= 2 => Stop::Workshop,
                        94..=99 if l >= 3 => Stop::Treasure,
                        _ => Stop::Battle,
                    },
                };
                // Uma camada só com paradas iguais não é escolha.
                let boring = n > 0 && n + 1 == width && row.iter().all(|o| o.stop == s);
                if !boring || l == 0 || l >= LAYERS - 2 {
                    break s;
                }
            };
            row.push(Node {
                stop,
                next: Vec::new(),
                station: stations[k % stations.len()],
            });
            k += 1;
        }
        layers.push(row);
    }
    for l in 0..LAYERS - 1 {
        let (a, b) = (layers[l].len(), layers[l + 1].len());
        for (n, node) in layers[l].iter_mut().enumerate() {
            let mid = if a == 1 {
                0
            } else {
                (n * (b - 1) + (a - 1) / 2) / (a - 1)
            };
            let mut next = vec![mid];
            if rng.chance(0.65) {
                let side = if rng.chance(0.5) {
                    mid + 1
                } else {
                    mid.wrapping_sub(1)
                };
                if side < b {
                    next.push(side);
                }
            }
            next.sort_unstable();
            node.next = next;
        }
        for m in 0..b {
            if layers[l].iter().all(|n| !n.next.contains(&m)) {
                let n = if b == 1 { 0 } else { m * (a - 1) / (b - 1) };
                layers[l][n].next.push(m);
                layers[l][n].next.sort_unstable();
            }
        }
    }
    layers
}
