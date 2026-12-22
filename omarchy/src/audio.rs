//! Efeitos sintetizados e enviados ao PipeWire por `pacat` ou `pw-cat`. Sem amostras gravadas.
use crate::game::Sound;
use crate::rng::Rng;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::{Duration, Instant};

const RATE: usize = 44_100;
const CHUNK: usize = RATE / 100;

pub struct Audio {
    tx: Option<Sender<Sound>>,
}

impl Audio {
    /// Silêncio completo quando nenhum tocador está instalado.
    pub fn open() -> Self {
        let (tx, rx) = channel();
        let ok = std::thread::Builder::new()
            .name("som".into())
            .spawn(move || {
                if let Some(child) = player() {
                    run(child, &rx);
                }
            })
            .is_ok();
        Self {
            tx: ok.then_some(tx),
        }
    }

    pub fn play(&mut self, s: Sound) {
        if self.tx.as_ref().is_some_and(|t| t.send(s).is_err()) {
            self.tx = None;
        }
    }
}

fn player() -> Option<Child> {
    let rate = RATE.to_string();
    let tries: [(&str, Vec<String>); 2] = [
        (
            "pacat",
            [
                "--raw",
                "--format=s16le",
                "--channels=1",
                "--latency-msec=40",
                "--client-name=CPU Express",
            ]
            .iter()
            .map(ToString::to_string)
            .chain([format!("--rate={rate}")])
            .collect(),
        ),
        (
            "pw-cat",
            [
                "-p",
                "--raw",
                "--format=s16",
                "--channels=1",
                "--latency=40ms",
                "--rate",
            ]
            .iter()
            .map(ToString::to_string)
            .chain([rate, "-".into()])
            .collect(),
        ),
    ];
    tries.into_iter().find_map(|(bin, args)| {
        Command::new(bin)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()
    })
}

fn run(mut child: Child, rx: &Receiver<Sound>) {
    let Some(mut pipe) = child.stdin.take() else {
        return;
    };
    let mut voices: Vec<(Vec<f32>, usize)> = Vec::new();
    let mut rng = Rng::new(3);
    let start = Instant::now();
    let mut sent = 0u32;
    'fim: loop {
        loop {
            match rx.try_recv() {
                Ok(s) if voices.len() < 10 => voices.push((synth(s, &mut rng), 0)),
                Ok(_) => {}
                Err(TryRecvError::Empty) => break,
                // O painel fechou: encerra junto.
                Err(TryRecvError::Disconnected) => break 'fim,
            }
        }
        let mut buf = Vec::with_capacity(CHUNK * 2);
        for _ in 0..CHUNK {
            let mut v = 0.0;
            for (data, at) in &mut voices {
                v += data.get(*at).copied().unwrap_or(0.0);
                *at += 1;
            }
            let v = (v * 0.5).tanh() * 0.6;
            buf.extend(((v * 32_767.0) as i16).to_le_bytes());
        }
        voices.retain(|(d, at)| *at < d.len());
        if pipe.write_all(&buf).is_err() {
            break;
        }
        sent += 1;
        // Ritmo próprio: um cano cheio atrasaria os sons em quase um segundo.
        let due = start + Duration::from_millis(10) * sent.saturating_sub(4);
        std::thread::sleep(due.saturating_duration_since(Instant::now()));
    }
    drop(pipe);
    let _ = child.kill();
    let _ = child.wait();
}

/// Onda por nota: quadrada filtrada, com queda exponencial.
pub fn synth(s: Sound, rng: &mut Rng) -> Vec<f32> {
    let mut out = Vec::new();
    let mut tone = |at: f32, len: f32, f0: f32, f1: f32, vol: f32, noise: f32| {
        let (a, n) = ((at * RATE as f32) as usize, (len * RATE as f32) as usize);
        if out.len() < a + n {
            out.resize(a + n, 0.0);
        }
        let (mut phase, mut low) = (0.0f32, 0.0f32);
        for i in 0..n {
            let k = i as f32 / n as f32;
            phase += (f0 + (f1 - f0) * k) / RATE as f32;
            let sq = if phase.fract() < 0.5 { 1.0 } else { -1.0 };
            let raw = sq * (1.0 - noise) + (rng.unit() * 2.0 - 1.0) * noise;
            low += (raw - low) * 0.35;
            let attack = (i as f32 / 90.0).min(1.0);
            out[a + i] += low * vol * attack * (1.0 - k) * (1.0 - k);
        }
    };
    match s {
        Sound::Move => tone(0.0, 0.03, 620.0, 620.0, 0.16, 0.0),
        Sound::Select => {
            tone(0.0, 0.05, 520.0, 520.0, 0.25, 0.0);
            tone(0.05, 0.08, 780.0, 780.0, 0.25, 0.0);
        }
        Sound::Deny => tone(0.0, 0.12, 170.0, 110.0, 0.3, 0.1),
        Sound::Shot => tone(0.0, 0.07, 460.0, 190.0, 0.16, 0.35),
        Sound::Heavy => {
            tone(0.0, 0.34, 130.0, 38.0, 0.75, 0.35);
            tone(0.0, 0.12, 900.0, 200.0, 0.25, 0.9);
        }
        Sound::Perfect => {
            for (i, f) in [784.0, 988.0, 1318.0].into_iter().enumerate() {
                tone(i as f32 * 0.035, 0.12, f, f, 0.3, 0.0);
            }
        }
        Sound::Kill => tone(0.0, 0.14, 330.0, 70.0, 0.28, 0.6),
        Sound::Hurt => tone(0.0, 0.18, 150.0, 60.0, 0.5, 0.5),
        Sound::Whistle => {
            // Acorde de apito a vapor, com sopro.
            for f in [466.0, 554.0, 698.0] {
                tone(0.0, 0.2, f, f * 1.01, 0.22, 0.15);
                tone(0.24, 0.6, f, f * 0.985, 0.26, 0.15);
            }
        }
        Sound::Shield => tone(0.0, 0.16, 300.0, 640.0, 0.18, 0.0),
        Sound::Coin => {
            tone(0.0, 0.05, 988.0, 988.0, 0.25, 0.0);
            tone(0.05, 0.16, 1318.0, 1318.0, 0.25, 0.0);
        }
        Sound::Win => {
            for (i, f) in [523.0, 659.0, 784.0, 1046.0, 784.0, 1046.0]
                .into_iter()
                .enumerate()
            {
                tone(i as f32 * 0.12, 0.26, f, f, 0.35, 0.0);
            }
        }
        Sound::Lose => {
            for (i, f) in [392.0, 330.0, 262.0, 165.0].into_iter().enumerate() {
                tone(i as f32 * 0.18, 0.32, f, f * 0.96, 0.35, 0.05);
            }
        }
        Sound::Alarm => {
            for i in 0..3 {
                tone(i as f32 * 0.14, 0.1, 880.0, 660.0, 0.35, 0.0);
            }
        }
    }
    out
}
