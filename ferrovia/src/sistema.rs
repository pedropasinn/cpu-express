//! O computador visto pelo trem: CPU, memória, bateria, relógio e repositórios escolhidos.
use crate::mundo::Projeto;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
#[cfg(target_os = "linux")]
use std::time::Duration;

/// Fração de memória em uso.
pub fn memoria() -> Option<f32> {
    ler_memoria(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

pub fn ler_memoria(t: &str) -> Option<f32> {
    let v = |k: &str| -> Option<f32> { t.lines().find(|l| l.starts_with(k))?.split_whitespace().nth(1)?.parse().ok() };
    let total = v("MemTotal:")?;
    (total > 0.0).then_some(1.0 - v("MemAvailable:")? / total)
}

pub fn na_bateria() -> bool {
    let Ok(d) = std::fs::read_dir("/sys/class/power_supply") else { return false };
    d.flatten().any(|e| {
        std::fs::read_to_string(e.path().join("type")).is_ok_and(|t| t.trim() == "Battery")
            && std::fs::read_to_string(e.path().join("status")).is_ok_and(|s| s.trim() == "Discharging")
    })
}

/// Data (AAAA-MM-DD) e hora locais, pelo utilitário que já conhece o fuso.
pub fn agora() -> Option<(String, f32)> {
    let o = Command::new("date").arg("+%F %H %M").output().ok()?;
    let t = String::from_utf8(o.stdout).ok()?;
    let mut it = t.split_whitespace();
    let data = it.next()?.to_string();
    let h: f32 = it.next()?.parse().ok()?;
    let m: f32 = it.next()?.parse().ok()?;
    Some((data, h + m / 60.0))
}

fn git(dir: &str, args: &[&str]) -> Option<String> {
    let o = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// Raiz do repositório que contém `dir`.
pub fn raiz(dir: &Path) -> Option<String> {
    git(dir.to_str()?, &["rev-parse", "--show-toplevel"])
}

/// Só datas e contagens: mensagens, autores e arquivos nunca são lidos.
pub fn ler_projeto(caminho: &str) -> Option<Projeto> {
    let datas = git(caminho, &["log", "--format=%ct"])?;
    let mut semanas = std::collections::BTreeMap::new();
    let mut commits = 0;
    for t in datas.lines().filter_map(|l| l.parse::<u64>().ok()) {
        *semanas.entry((t / 604_800) as u32).or_insert(0) += 1;
        commits += 1;
    }
    let versoes = git(caminho, &["tag"]).map_or(0, |t| t.lines().count() as u32);
    Some(Projeto {
        caminho: caminho.into(),
        nome: Path::new(caminho).file_name()?.to_string_lossy().into_owned(),
        commits,
        versoes,
        semanas: semanas.into_iter().collect(),
        lido: true,
    })
}

/// Perguntas lentas ao sistema (a bateria chega a levar 100 ms) ficam longe do desenho.
#[derive(Clone, Default)]
pub struct Vigia(Arc<Visto>);

#[derive(Default)]
struct Visto {
    bateria: AtomicBool,
    coberta: AtomicBool,
    monitor: Mutex<Option<String>>,
}

impl Vigia {
    pub fn novo() -> Self {
        let v = Self::default();
        #[cfg(target_os = "linux")]
        let fraco = Arc::downgrade(&v.0);
        #[cfg(target_os = "linux")]
        std::thread::spawn(move || {
            let hypr = cpu_express::hypr::Hypr::find();
            // Termina sozinho quando o jogo fecha.
            while let Some(v) = fraco.upgrade() {
                let monitor = v.monitor.lock().ok().and_then(|m| m.clone());
                let coberta = hypr.as_ref().zip(monitor).is_some_and(|(h, m)| h.covered(&m));
                v.coberta.store(coberta, Ordering::Relaxed);
                v.bateria.store(na_bateria(), Ordering::Relaxed);
                drop(v);
                std::thread::sleep(Duration::from_secs(1));
            }
        });
        v
    }
    pub fn bateria(&self) -> bool {
        self.0.bateria.load(Ordering::Relaxed)
    }
    pub fn coberta(&self) -> bool {
        self.0.coberta.load(Ordering::Relaxed)
    }
    pub fn monitor(&self, nome: Option<String>) {
        if let Ok(mut m) = self.0.monitor.lock() {
            *m = nome;
        }
    }
}
