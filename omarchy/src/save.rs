//! Progresso permanente e viagem em curso, gravados de forma atômica.
use crate::content::*;
use crate::run::{Phase, Run};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};

pub const VERSION: u32 = 1;
pub const MAX_NICE: u8 = 10;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Meta {
    pub xp: u32,
    pub runs: u32,
    pub wins: u32,
    pub best: i32,
    pub kills: u32,
    pub deliveries: u32,
    /// Maior dificuldade liberada; vencer em N libera N+1.
    pub nice: u8,
    pub last_loco: Loco,
    pub last_nice: u8,
    pub muted: bool,
    pub auto: bool,
}

impl Default for Meta {
    fn default() -> Self {
        Self {
            xp: 0,
            runs: 0,
            wins: 0,
            best: 0,
            kills: 0,
            deliveries: 0,
            nice: 0,
            last_loco: Loco::Aurora,
            last_nice: 0,
            muted: false,
            auto: false,
        }
    }
}

pub fn xp_for(level: u32) -> u32 {
    60 * level * (level - 1)
}

impl Meta {
    pub fn level(&self) -> u32 {
        (1..100)
            .take_while(|l| self.xp >= xp_for(*l))
            .last()
            .unwrap_or(1)
    }

    pub fn pool(&self) -> Vec<Wagon> {
        let level = self.level();
        WAGONS
            .iter()
            .map(|w| w.id)
            .filter(|w| unlock_level(*w) <= level)
            .collect()
    }

    /// Contabiliza uma viagem encerrada; devolve o que foi liberado.
    pub fn finish(&mut self, run: &Run) -> Vec<String> {
        let Phase::Over { won } = run.phase else {
            return Vec::new();
        };
        let before = self.level();
        let score = run.score();
        let gain = if run.assisted { score / 2 } else { score };
        self.xp += gain.max(5) as u32;
        self.runs += 1;
        self.kills += run.tally.kills;
        self.best = self.best.max(score);
        let mut news = Vec::new();
        if won {
            self.wins += 1;
            if run.nice == self.nice && self.nice < MAX_NICE {
                self.nice += 1;
                news.push(format!("dificuldade nice {}", self.nice));
            }
        }
        for l in before + 1..=self.level() {
            for (at, w) in &UNLOCKS {
                if *at == l {
                    news.push(format!("vagão {}", w.def().cmd));
                }
            }
            for loco in &LOCOS {
                if loco.level == l {
                    news.push(loco.name.to_string());
                }
            }
        }
        news
    }
}

pub fn unlock_level(w: Wagon) -> u32 {
    UNLOCKS.iter().find(|u| u.1 == w).map_or(1, |u| u.0)
}

#[derive(Serialize, Deserialize)]
struct File {
    version: u32,
    meta: Meta,
    run: Option<Run>,
}

#[derive(Serialize)]
struct FileRef<'a> {
    version: u32,
    meta: &'a Meta,
    run: Option<&'a Run>,
}

pub fn state_dir() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state")
        })
        .join("cpu-express")
}

pub struct Store {
    path: PathBuf,
    /// Arquivo de versão futura: nunca sobrescrever.
    frozen: bool,
}

impl Store {
    pub fn new(dir: &Path) -> Self {
        Self {
            path: dir.join("save.json"),
            frozen: false,
        }
    }

    /// Save ilegível é preservado ao lado e o jogo começa do zero.
    pub fn load(&mut self) -> (Meta, Option<Run>) {
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return Default::default();
        };
        let version = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| v.get("version")?.as_u64());
        if version.is_some_and(|v| v > u64::from(VERSION)) {
            eprintln!(
                "cpu-express: o save é de uma versão mais nova; nada será gravado nesta sessão"
            );
            self.frozen = true;
            return Default::default();
        }
        match serde_json::from_str::<File>(&text) {
            Ok(f) => (f.meta, f.run.filter(sane)),
            Err(e) => {
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                let aside = self.path.with_extension(format!("danificado-{stamp}.json"));
                eprintln!(
                    "cpu-express: save ilegível ({e}); guardado em {}",
                    aside.display()
                );
                self.frozen = std::fs::rename(&self.path, &aside).is_err();
                Default::default()
            }
        }
    }

    pub fn save(&self, meta: &Meta, run: Option<&Run>) -> io::Result<()> {
        if self.frozen {
            return Ok(());
        }
        let file = FileRef {
            version: VERSION,
            meta,
            run,
        };
        let text = serde_json::to_string(&file).map_err(io::Error::other)?;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("tmp");
        let mut f = std::fs::File::create(&tmp)?;
        io::Write::write_all(&mut f, text.as_bytes())?;
        f.sync_all()?;
        std::fs::rename(&tmp, &self.path)
    }
}

/// Um save editado à mão não pode derrubar o jogo por índice fora da faixa.
fn sane(run: &Run) -> bool {
    let at_ok = run
        .at
        .is_none_or(|(l, n)| run.map.get(l).is_some_and(|r| n < r.len()));
    let event_ok = match run.phase {
        Phase::Event(id) | Phase::Told { event: id, .. } => id < EVENTS.len(),
        _ => true,
    };
    let edges = run.map.windows(2).all(|w| {
        w[0].iter()
            .all(|n| !n.next.is_empty() && n.next.iter().all(|m| *m < w[1].len()))
    });
    run.act < ACTS.len()
        && run.map.len() == crate::run::LAYERS
        && run
            .map
            .iter()
            .all(|r| !r.is_empty() && r.iter().all(|n| n.station < STATIONS.len()))
        && at_ok
        && event_ok
        && edges
        && !run.cars.is_empty()
        && run.cars.len() <= MAX_SLOTS
        && run.cars.iter().all(|c| (1..=MAX_LEVEL).contains(&c.level))
        && run.hull.is_finite()
        && run.max_hull > 0.0
}
