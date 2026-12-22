//! Leitura local de `/proc`. Nada sai da máquina e nenhum nome de processo é gravado em log.
use crate::rng::Rng;
use std::collections::HashMap;
use std::fs;

#[derive(Default)]
pub struct Machine {
    last: Option<(u64, u64)>,
    pub cpu: f32,
}

impl Machine {
    /// Deve ser chamado cerca de uma vez por segundo.
    pub fn sample(&mut self) {
        if let Some(now) = fs::read_to_string("/proc/stat")
            .ok()
            .as_deref()
            .and_then(parse_stat)
        {
            if let Some((busy, total)) = self.last {
                let span = now.1.saturating_sub(total);
                if span > 0 {
                    let load = now.0.saturating_sub(busy) as f32 / span as f32;
                    self.cpu += (load.clamp(0.0, 1.0) - self.cpu) * 0.45;
                }
            }
            self.last = Some(now);
        }
    }
}

/// (ocupado, total) da linha agregada de `/proc/stat`.
pub fn parse_stat(text: &str) -> Option<(u64, u64)> {
    let line = text.lines().find(|l| l.starts_with("cpu "))?;
    let v: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .take(8)
        .map_while(|n| n.parse().ok())
        .collect();
    if v.len() < 5 {
        return None;
    }
    let total: u64 = v.iter().sum();
    Some((total - v[3] - v[4], total))
}

/// Um dos processos mais pesados em memória: ele batiza a próxima elite.
pub fn heavy_process(rng: &mut Rng) -> Option<String> {
    let mut by_name: HashMap<String, u64> = HashMap::new();
    for entry in fs::read_dir("/proc").ok()?.flatten() {
        let name = entry.file_name();
        if !name.to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let path = entry.path();
        let rss: u64 = fs::read_to_string(path.join("statm"))
            .ok()
            .and_then(|s| s.split_whitespace().nth(1)?.parse().ok())
            .unwrap_or(0);
        if rss < 2000 {
            continue;
        }
        if let Ok(comm) = fs::read_to_string(path.join("comm")) {
            *by_name.entry(tidy(&comm)).or_default() += rss;
        }
    }
    by_name.remove("cpu-express");
    by_name.remove("");
    let mut all: Vec<(u64, String)> = by_name.into_iter().map(|(n, r)| (r, n)).collect();
    all.sort_by(|a, b| b.cmp(a));
    all.truncate(5);
    let k = rng.below(all.len());
    all.into_iter().nth(k).map(|p| p.1)
}

fn tidy(comm: &str) -> String {
    comm.trim()
        .chars()
        .filter(|c| c.is_ascii_graphic())
        .take(14)
        .collect()
}

/// Hora local (0..24) pelo utilitário do sistema, que já conhece o fuso.
pub fn local_hour() -> Option<f32> {
    let out = std::process::Command::new("date")
        .arg("+%H %M")
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let mut it = text.split_whitespace();
    let h: f32 = it.next()?.parse().ok()?;
    let m: f32 = it.next()?.parse().ok()?;
    Some(h + m / 60.0)
}
