//! O jogo completo sem janela: recebe tempo e teclas, devolve pixels e avisos.
use crate::battle::{Car, DT, Fx, Outcome, SWEET};
use crate::canvas::Canvas;
use crate::content::*;
use crate::machine::{self, Machine};
use crate::rng::Rng;
use crate::run::{Cmd, Phase, Run};
use crate::save::{Meta, Store};
use crate::scene::{Parcel, Scene, View};
use crate::theme::Theme;
use crate::ui::{Hit, Ui};
use std::path::Path;

pub const STRIP_H: i32 = 52;
pub const STRIP_RAIL: i32 = 45;
pub const PANEL_W: i32 = 480;
pub const PANEL_H: i32 = 270;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Enter,
    Esc,
    Tab,
    Char(char),
}

/// O que a camada de janela precisa fazer depois de uma entrada.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ask {
    Nothing,
    OpenPanel,
    ClosePanel,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Main,
    Train,
    Manual,
    Help,
}

/// Sons pedidos à camada de áudio.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sound {
    Move,
    Select,
    Deny,
    Shot,
    Heavy,
    Perfect,
    Kill,
    Hurt,
    Whistle,
    Shield,
    Coin,
    Win,
    Lose,
    Alarm,
}

pub struct Game {
    pub run: Option<Run>,
    pub meta: Meta,
    pub scene: Scene,
    pub theme: Theme,
    pub ui: Ui,
    pub screen: Screen,
    pub paused: bool,
    pub news: Vec<String>,
    pub sounds: Vec<Sound>,
    pub loco: Loco,
    pub nice: u8,
    machine: Machine,
    store: Option<Store>,
    acc: f32,
    sampled: f32,
    clocked: f32,
    rng: Rng,
    settled: bool,
    over_for: f32,
    pub confirm: bool,
    dirty: bool,
    reflex: f32,
}

impl Game {
    /// `dir` ausente roda sem tocar no disco (testes e imagens).
    pub fn new(dir: Option<&Path>, seed: u64) -> Self {
        let mut store = dir.map(Store::new);
        let (meta, run) = store.as_mut().map(Store::load).unwrap_or_default();
        let settled = run
            .as_ref()
            .is_some_and(|r| matches!(r.phase, Phase::Over { .. }));
        let mut g = Self {
            loco: meta.last_loco,
            nice: meta.last_nice.min(meta.nice),
            run,
            meta,
            scene: Scene::default(),
            theme: Theme::default(),
            ui: Ui::default(),
            screen: Screen::Main,
            paused: false,
            news: Vec::new(),
            sounds: Vec::new(),
            machine: Machine::default(),
            store,
            acc: 0.0,
            sampled: 9.0,
            clocked: 1e9,
            rng: Rng::new(seed),
            settled,
            over_for: 0.0,
            confirm: false,
            dirty: false,
            reflex: 0.0,
        };
        if let Some(r) = &mut g.run {
            r.start_battle();
        }
        g
    }

    pub fn save(&mut self) {
        self.dirty = false;
        if let Some(s) = &self.store
            && let Err(e) = s.save(&self.meta, self.run.as_ref())
        {
            eprintln!("cpu-express: não foi possível salvar: {e}");
        }
    }

    /// Avança o jogo; `dt` já vem limitado, então suspensão não acumula progresso.
    pub fn update(&mut self, dt: f32) {
        let dt = dt.min(0.1);
        self.sampled += dt;
        if self.sampled >= 1.0 && self.store.is_some() {
            self.sampled = 0.0;
            self.machine.sample();
            self.scene.cpu = self.machine.cpu;
        }
        self.clocked += dt;
        if self.clocked > 120.0 && self.store.is_some() {
            self.clocked = 0.0;
            if let Some(h) = machine::local_hour() {
                self.scene.hour = h;
            }
        }
        if self.paused {
            return;
        }
        self.acc += dt;
        while self.acc >= DT {
            self.acc -= DT;
            self.tick();
        }
        if self.dirty {
            self.save();
        }
    }

    fn tick(&mut self) {
        let cpu = self.scene.cpu;
        if self.meta.auto {
            self.drive();
        }
        if let Some(run) = &mut self.run {
            if run.tick(cpu) {
                self.ui.cursor = 0;
                self.dirty = true;
                self.screen = Screen::Main;
                match self.run.as_ref().map(|r| &r.phase) {
                    Some(Phase::Over { won: true }) => self.sounds.push(Sound::Win),
                    Some(Phase::Over { .. }) => self.sounds.push(Sound::Lose),
                    _ => self.sounds.push(Sound::Coin),
                }
            }
            self.settle();
        }
        self.scene.idle_cars = self.train().1.len();
        let events = self.scene.step(DT, self.run.as_mut(), false);
        for e in &events {
            if let Some(s) = sound_of(e) {
                self.sounds.push(s);
            }
        }
    }

    /// Credita uma viagem encerrada exatamente uma vez.
    fn settle(&mut self) {
        let Some(run) = &self.run else { return };
        if matches!(run.phase, Phase::Over { .. }) && !self.settled {
            self.settled = true;
            self.over_for = 0.0;
            self.news = self.meta.finish(run);
            self.dirty = true;
        }
    }

    fn drive(&mut self) {
        let Some(run) = &mut self.run else {
            self.over_for += DT;
            if self.over_for > 6.0 {
                self.start();
            }
            return;
        };
        if matches!(run.phase, Phase::Over { .. }) {
            self.over_for += DT;
            if self.over_for > 14.0 {
                self.start();
            }
            return;
        }
        if let Some(b) = &mut run.battle {
            // Reflexos medianos: um maquinista ocupado, não um robô.
            self.reflex -= DT;
            if self.reflex <= 0.0 && b.outcome == Outcome::Running {
                self.reflex = 0.45;
                run.assisted = true;
                if let Some((slot, _)) = b.doomed {
                    b.overclock(slot);
                } else if b.enemies.iter().filter(|e| e.latched).count() >= 3 && b.whistle <= 0.0 {
                    b.blow_whistle();
                } else if let Some(i) = (0..b.slots.len())
                    .filter(|i| {
                        b.slots[*i].charge >= SWEET
                            && !b.locked(*i)
                            && b.load.cars[*i].wagon.is_attack()
                    })
                    .max_by(|x, y| b.load.cars[*x].value().total_cmp(&b.load.cars[*y].value()))
                    && b.steam >= 1.0
                    && !b.enemies.is_empty()
                {
                    b.overclock(i);
                }
            }
            return;
        }
        run.think += DT;
        if run.think < 2.2 {
            return;
        }
        run.think = 0.0;
        if let Some(cmd) = run.autopilot() {
            self.send(cmd);
        }
    }

    pub fn start(&mut self) {
        if self.loco.def().level > self.meta.level() {
            self.sounds.push(Sound::Deny);
            return;
        }
        self.meta.last_loco = self.loco;
        self.meta.last_nice = self.nice;
        let seed = self.rng.draw();
        self.run = Some(Run::new(self.loco, self.nice, seed, self.meta.pool()));
        self.settled = false;
        self.news.clear();
        self.over_for = 0.0;
        self.scene.clear_fx();
        self.ui.cursor = 0;
        self.screen = Screen::Main;
        self.sounds.push(Sound::Whistle);
        self.dirty = true;
    }

    /// Envia uma decisão à viagem e cuida de som, cursor e gravação.
    pub fn send(&mut self, cmd: Cmd) -> bool {
        let Some(run) = &mut self.run else {
            return false;
        };
        let foe = matches!(cmd, Cmd::Go(_))
            .then(|| {
                if self.store.is_some() {
                    machine::heavy_process(&mut self.rng)
                } else {
                    Some("firefox".into())
                }
            })
            .flatten();
        let gold = run.gold;
        let same = std::mem::discriminant(&run.phase);
        let ok = run.act(cmd, foe);
        if ok {
            self.sounds.push(if run.gold != gold {
                Sound::Coin
            } else {
                Sound::Select
            });
            if std::mem::discriminant(&run.phase) != same {
                self.ui.cursor = 0;
            }
            self.dirty = true;
        } else {
            self.sounds.push(Sound::Deny);
        }
        ok
    }

    pub fn overclock(&mut self, i: usize) {
        if let Some(b) = self.run.as_mut().and_then(|r| r.battle.as_mut())
            && !self.paused
        {
            b.overclock(i);
        }
    }

    pub fn whistle(&mut self) {
        if let Some(b) = self.run.as_mut().and_then(|r| r.battle.as_mut())
            && !self.paused
            && !b.blow_whistle()
        {
            self.sounds.push(Sound::Deny);
        }
    }

    pub fn toggle_auto(&mut self) {
        self.meta.auto = !self.meta.auto;
        self.over_for = 0.0;
        self.dirty = true;
        self.sounds.push(Sound::Select);
    }

    pub fn key(&mut self, key: Key) -> Ask {
        if self.confirm {
            self.confirm = false;
            if matches!(key, Key::Char('s' | 'S' | 'y')) {
                self.abandon();
            }
            return Ask::Nothing;
        }
        match key {
            Key::Char('p') => {
                self.paused = !self.paused;
                return Ask::Nothing;
            }
            Key::Char('a') => {
                self.toggle_auto();
                return Ask::Nothing;
            }
            Key::Char('m') => {
                self.meta.muted = !self.meta.muted;
                self.dirty = true;
                self.sounds.push(Sound::Select);
                return Ask::Nothing;
            }
            Key::Char('?') => {
                self.flip(Screen::Help);
                return Ask::Nothing;
            }
            Key::Char('b') => {
                self.flip(Screen::Manual);
                return Ask::Nothing;
            }
            Key::Tab if self.run.is_some() => {
                self.flip(Screen::Train);
                return Ask::Nothing;
            }
            Key::Esc | Key::Char('q') => {
                if self.screen == Screen::Main {
                    return Ask::ClosePanel;
                }
                self.flip(Screen::Main);
                return Ask::Nothing;
            }
            _ => {}
        }
        self.navigate(key);
        // Confirmar algo pausado parece travamento; qualquer ação retoma.
        if key == Key::Enter {
            self.paused = false;
        }
        if self.dirty {
            self.save();
        }
        Ask::Nothing
    }

    fn flip(&mut self, to: Screen) {
        self.screen = if self.screen == to { Screen::Main } else { to };
        self.ui.cursor = 0;
        self.sounds.push(Sound::Move);
    }

    pub fn abandon(&mut self) {
        self.run = None;
        self.settled = false;
        self.over_for = 0.0;
        self.scene.clear_fx();
        self.screen = Screen::Main;
        self.ui.cursor = 0;
        self.save();
    }

    fn step_cursor(&mut self, key: Key, n: usize, cols: usize) -> bool {
        let c = self.ui.cursor.min(n.saturating_sub(1));
        let next = match key {
            Key::Left | Key::Char('h') => c.checked_sub(1),
            Key::Right | Key::Char('l') => Some(c + 1),
            Key::Up | Key::Char('k') => c.checked_sub(cols),
            Key::Down | Key::Char('j') => Some(c + cols),
            _ => return false,
        };
        if let Some(k) = next
            && k < n
        {
            self.ui.cursor = k;
            self.sounds.push(Sound::Move);
        }
        true
    }

    fn navigate(&mut self, key: Key) {
        match self.screen {
            Screen::Help => {}
            Screen::Manual => {
                self.step_cursor(key, WAGONS.len() + FOES.len() + DOTS.len(), 11);
            }
            Screen::Train => self.edit_train(key),
            Screen::Main if self.run.is_none() => match key {
                Key::Left | Key::Char('h') | Key::Right | Key::Char('l') => {
                    let i = self.loco as usize;
                    let j = if matches!(key, Key::Left | Key::Char('h')) {
                        i.saturating_sub(1)
                    } else {
                        (i + 1).min(LOCOS.len() - 1)
                    };
                    self.loco = LOCOS[j].id;
                    self.sounds.push(Sound::Move);
                }
                Key::Up | Key::Char('k') => self.nice = (self.nice + 1).min(self.meta.nice),
                Key::Down | Key::Char('j') => self.nice = self.nice.saturating_sub(1),
                Key::Enter | Key::Char(' ') => self.start(),
                Key::Char(d @ '1'..='4') => self.loco = LOCOS[d as usize - '1' as usize].id,
                _ => {}
            },
            Screen::Main => self.play(key),
        }
    }

    fn play(&mut self, key: Key) {
        let Some(run) = &self.run else { return };
        if matches!(run.phase, Phase::Battle) {
            match key {
                Key::Char(d @ '1'..='9') => self.overclock(d as usize - '1' as usize),
                Key::Char(' ') | Key::Enter => self.whistle(),
                _ => {}
            }
            return;
        }
        let cmds = choices(run);
        let cols = match run.phase {
            Phase::Shop(_) | Phase::Event(_) => 1,
            _ => cmds.len().max(1),
        };
        let over = matches!(run.phase, Phase::Over { .. });
        if self.step_cursor(key, cmds.len(), cols) {
            return;
        }
        let pick = match key {
            Key::Enter | Key::Char(' ') => Some(self.ui.cursor.min(cmds.len().saturating_sub(1))),
            Key::Char(d @ '1'..='9') => Some(d as usize - '1' as usize),
            Key::Char('x') => cmds
                .iter()
                .position(|c| matches!(c, Cmd::Skip | Cmd::Leave)),
            _ => return,
        };
        if over {
            self.run = None;
            self.over_for = 0.0;
            self.news.clear();
            self.dirty = true;
            return;
        }
        if let Some(cmd) = pick.and_then(|i| cmds.get(i).copied()) {
            if let Some(i) = pick {
                self.ui.cursor = i;
            }
            self.send(cmd);
        }
    }

    fn edit_train(&mut self, key: Key) {
        let Some(run) = &self.run else { return };
        let n = run.cars.len();
        let i = self.ui.cursor.min(n.saturating_sub(1));
        match key {
            Key::Char('H' | 'L') => {
                let right = key == Key::Char('L');
                if self.send(Cmd::Move(i, right)) {
                    self.ui.cursor = if right { i + 1 } else { i - 1 };
                }
            }
            Key::Char('x') => {
                self.send(Cmd::Sell(i));
            }
            Key::Char('R') => self.confirm = true,
            Key::Enter => self.flip(Screen::Main),
            _ => {
                self.step_cursor(key, n, n);
            }
        }
    }

    /// Clique no painel, em pixels virtuais.
    pub fn click_panel(&mut self, x: i32, y: i32) -> Ask {
        match self.ui.hit(x, y) {
            Some(Hit::Pick(i)) => {
                if self.screen == Screen::Main {
                    if self.run.is_none() {
                        self.loco = LOCOS[i.min(LOCOS.len() - 1)].id;
                        return Ask::Nothing;
                    }
                    // Primeiro clique seleciona e mostra os detalhes; o segundo confirma.
                    if self.ui.cursor == i {
                        return self.key(Key::Enter);
                    }
                }
                self.ui.cursor = i;
                self.sounds.push(Sound::Move);
                Ask::Nothing
            }
            Some(Hit::Slot(i)) => {
                self.overclock(i);
                Ask::Nothing
            }
            Some(Hit::Key(k)) => self.key(k),
            None => Ask::Nothing,
        }
    }

    /// Clique na faixa: vagão em combate faz overclock; o resto abre o painel.
    pub fn click_strip(&mut self, x: i32, y: i32, w: i32) -> Ask {
        if let Some(run) = &self.run
            && run.battle.is_some()
            && !self.paused
            && y > STRIP_RAIL - 30
        {
            let v = strip_view(w);
            let rel = (x - v.cam(run.cars.len())) as f32;
            let tail = run.cars.len() as f32 * crate::battle::PITCH;
            if (tail..tail + crate::battle::LOCO_W).contains(&rel) {
                self.whistle();
                return Ask::Nothing;
            }
            let slot = (rel / crate::battle::PITCH).floor();
            if (0.0..run.cars.len() as f32).contains(&slot) {
                self.overclock(slot as usize);
                return Ask::Nothing;
            }
        }
        Ask::OpenPanel
    }

    pub fn train(&self) -> (Loco, Vec<Car>) {
        match &self.run {
            Some(r) => (r.loco, r.cars.clone()),
            None => {
                let cars = match self.loco {
                    Loco::Tux => vec![Wagon::Cat, Wagon::Top, Wagon::Sleep],
                    l => l.def().start.to_vec(),
                };
                (self.loco, cars.into_iter().map(Car::new).collect())
            }
        }
    }

    pub fn draw_strip(&self, c: &mut Canvas) {
        let v = strip_view(c.w);
        let t = crate::sprites::natural();
        let (loco, cars) = self.train();
        self.scene.draw(c, &v, loco, &cars, self.run.as_ref());
        match &self.run {
            Some(run) => {
                self.scene
                    .strip_hud(c, &v, run, self.meta.auto, self.paused);
                if let Phase::Over { won } = run.phase {
                    let s = if won {
                        "KERNEL SALVO — clique para ver a viagem"
                    } else {
                        "DESCARRILOU — clique para tentar de novo"
                    };
                    let col = if won { t.green } else { t.red };
                    c.tag((c.w - crate::canvas::width(s)) / 2, 4, s, col, t.ink);
                }
            }
            None => {
                let s = "Clique ou SUPER+R para embarcar";
                c.tag(5, 4, s, t.white, t.ink);
            }
        }
        self.scene.draw_banner(c, &v);
    }

    /// Desenha o painel e atualiza as zonas clicáveis.
    pub fn draw_panel(&mut self, c: &mut Canvas) {
        crate::ui::draw(self, c);
    }

    // ---- encomendas: comandos reais embrulhados por `cpu-express carga` ---------

    pub fn parcel_start(&mut self, id: u64, label: String) {
        self.scene.parcels.retain(|p| p.id != id);
        self.scene.parcels.push(Parcel {
            id,
            label,
            since: std::time::Instant::now(),
        });
    }

    pub fn parcel_end(&mut self, id: u64, code: i32) {
        let Some(k) = self.scene.parcels.iter().position(|p| p.id == id) else {
            return;
        };
        let p = self.scene.parcels.remove(k);
        let ok = code == 0;
        let age = p.since.elapsed().as_secs_f32();
        let mut text = if ok {
            format!("✓ {} chegou em {}", p.label, clock(age))
        } else {
            format!("✗ {} descarrilou (código {code})", p.label)
        };
        if ok {
            self.meta.deliveries += 1;
            if let Some(run) = &mut self.run
                && age >= 5.0
                && run.cargo_bonus < 3 * (run.act as u32 + 1)
            {
                run.cargo_bonus += 1;
                run.gold += 6;
                text += " +6◆";
            }
        }
        self.sounds
            .push(if ok { Sound::Whistle } else { Sound::Lose });
        self.scene.announce(text, ok);
        self.save();
    }

    /// JSON aceito pelo módulo `command` da barra do Omarchy 4 e pelo `custom` da Waybar.
    pub fn status(&self) -> String {
        let (text, class, tip) = match &self.run {
            None => (
                "󰔬".to_string(),
                "idle",
                "CPU Express: trem no pátio".to_string(),
            ),
            Some(r) => {
                let hull = r.battle.as_ref().map_or(r.hull, |b| b.hull).ceil() as i32;
                let pct = hull * 100 / (r.max_hull as i32).max(1);
                let pipe = r
                    .cars
                    .iter()
                    .map(|c| c.wagon.def().cmd)
                    .collect::<Vec<_>>()
                    .join(" | ");
                let (class, what) = match &r.phase {
                    Phase::Battle => ("battle", "em combate"),
                    Phase::Over { won: true } => ("won", "viagem completa"),
                    Phase::Over { .. } => ("lost", "descarrilou"),
                    _ if self.meta.auto => ("auto", "piloto automático"),
                    _ => ("waiting", "esperando sua decisão"),
                };
                let mark = if class == "waiting" { " !" } else { "" };
                (
                    format!("󰔬 {pct}%{mark}"),
                    class,
                    format!(
                        "CPU Express: {what}\n{} {}/{}\n{pipe}",
                        ACTS[r.act].0,
                        r.next_layer().min(8),
                        8
                    ),
                )
            }
        };
        let class = if self.paused { "paused" } else { class };
        serde_json::json!({ "text": text, "tooltip": tip, "class": class }).to_string()
    }
}

pub fn strip_view(w: i32) -> View {
    View {
        w,
        h: STRIP_H,
        rail: STRIP_RAIL,
        panel: false,
    }
}

pub fn clock(secs: f32) -> String {
    let s = secs.round() as u32;
    if s >= 60 {
        format!("{}m{:02}s", s / 60, s % 60)
    } else {
        format!("{s}s")
    }
}

/// Decisões da fase atual, na ordem em que o painel as mostra.
pub fn choices(run: &Run) -> Vec<Cmd> {
    match &run.phase {
        Phase::Map => run.options().into_iter().map(Cmd::Go).collect(),
        Phase::Battle => Vec::new(),
        Phase::Cars(o) => (0..o.len()).map(Cmd::Take).chain([Cmd::Skip]).collect(),
        Phase::Dots(o) => (0..o.len()).map(Cmd::Take).chain([Cmd::Skip]).collect(),
        Phase::Replace(_) => (0..run.cars.len())
            .map(Cmd::Replace)
            .chain([Cmd::Skip])
            .collect(),
        Phase::Upgrade => (0..run.cars.len())
            .map(Cmd::Upgrade)
            .chain([Cmd::Skip])
            .collect(),
        Phase::Workshop => (0..run.cars.len())
            .map(Cmd::Upgrade)
            .chain([Cmd::Repair, Cmd::Leave])
            .collect(),
        Phase::Shop(o) => (0..o.len()).map(Cmd::Buy).chain([Cmd::Leave]).collect(),
        Phase::Event(id) => (0..EVENTS[*id].choices.len()).map(Cmd::Choose).collect(),
        Phase::Told { .. } => vec![Cmd::Leave],
        Phase::Over { .. } => vec![Cmd::Leave],
    }
}

fn sound_of(e: &Fx) -> Option<Sound> {
    Some(match e {
        Fx::Fire {
            wagon: Wagon::Dd | Wagon::Rm | Wagon::Curl,
            ..
        } => Sound::Heavy,
        Fx::Fire { wagon, .. } if wagon.is_attack() => Sound::Shot,
        Fx::Perfect { .. } => Sound::Perfect,
        Fx::Kill { .. } => Sound::Kill,
        Fx::Hull { .. } => Sound::Hurt,
        Fx::Shield { .. } | Fx::Saved { .. } | Fx::Heal { .. } => Sound::Shield,
        Fx::Whistle => Sound::Whistle,
        Fx::Gold { .. } => Sound::Coin,
        Fx::Phase | Fx::Doom { .. } => Sound::Alarm,
        Fx::Fizzle { .. } => Sound::Deny,
        _ => return None,
    })
}
