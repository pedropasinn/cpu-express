//! O som da viagem, sintetizado: trilho, máquina, chuva, água, mata e mar. Tudo baixo e sem pressa.
use cpu_express::audio::synth;
use cpu_express::game::Sound;
use cpu_express::rng::Rng;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::{Duration, Instant};

pub const TAXA: usize = 44_100;
const BLOCO: usize = TAXA / 50;

/// O que se ouve agora; o som desliza até lá, sem saltos.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Ambiente {
    /// Volume geral, de 0 a 1.
    pub volume: f32,
    /// Pixels por segundo, como em `Mundo::vel`.
    pub vel: f32,
    pub vapor: f32,
    pub esforco: f32,
    pub chuva: f32,
    pub agua: f32,
    pub mar: f32,
    pub mata: f32,
    pub noite: f32,
    pub tunel: f32,
    /// Motor a óleo: um ronco contínuo no lugar das baforadas.
    pub diesel: f32,
    /// Vagão de tábua, que range nas curvas.
    pub madeira: f32,
}

impl Ambiente {
    fn segue(&mut self, a: &Self, k: f32) {
        for (x, y) in [
            (&mut self.volume, a.volume),
            (&mut self.vel, a.vel),
            (&mut self.vapor, a.vapor),
            (&mut self.esforco, a.esforco),
            (&mut self.chuva, a.chuva),
            (&mut self.agua, a.agua),
            (&mut self.mar, a.mar),
            (&mut self.mata, a.mata),
            (&mut self.noite, a.noite),
            (&mut self.tunel, a.tunel),
            (&mut self.diesel, a.diesel),
            (&mut self.madeira, a.madeira),
        ] {
            *x += (y - *x) * k;
        }
    }
}

/// Passa-baixas de um polo.
#[derive(Default)]
struct Filtro(f32);

impl Filtro {
    fn passa(&mut self, x: f32, k: f32) -> f32 {
        self.0 += (x - self.0) * k;
        self.0
    }
}

/// Onda contínua: guarda a fase para não perder precisão com as horas.
#[derive(Default)]
struct Giro(f32);

impl Giro {
    fn passa(&mut self, hz: f32) -> f32 {
        self.0 = (self.0 + hz / TAXA as f32).fract();
        (self.0 * std::f32::consts::TAU).sin()
    }
}

pub struct Mesa {
    rng: Rng,
    agora: Ambiente,
    alvo: Ambiente,
    f: [Filtro; 9],
    g: [Giro; 9],
    /// Pixels até a próxima emenda e a próxima baforada.
    emenda: f32,
    bafo: f32,
    batidas: Vec<(f32, f32)>,
    sopro: f32,
    gota: f32,
    /// Canto em andamento: tempo, frequência inicial e final, duração.
    canto: Option<(f32, f32, f32, f32)>,
    silencio: f32,
}

impl Mesa {
    pub fn nova(inicio: Ambiente) -> Self {
        Self {
            rng: Rng::new(9),
            agora: Ambiente { volume: 0.0, ..inicio },
            alvo: inicio,
            f: Default::default(),
            g: Default::default(),
            emenda: 40.0,
            bafo: 10.0,
            batidas: Vec::new(),
            sopro: 0.0,
            gota: 0.0,
            canto: None,
            silencio: 2.0,
        }
    }

    pub fn alvo(&mut self, a: Ambiente) {
        self.alvo = a;
    }

    pub fn amostra(&mut self) -> f32 {
        const DT: f32 = 1.0 / TAXA as f32;
        self.agora.segue(&self.alvo, DT / 0.9);
        let a = self.agora;
        let r = self.rng.unit() * 2.0 - 1.0;
        let anda = (a.vel / 60.0).clamp(0.0, 1.6);
        let mut v = 0.0;

        // Rolar: ruído grave, que o túnel engrossa
        let grave = self.f[0].passa(r, 0.018);
        let grave = self.f[1].passa(grave, 0.05);
        v += grave * 0.62 * anda * (1.0 + a.tunel * 1.2);
        v += self.f[2].passa(r, 0.12) * 0.020 * anda * (1.0 + a.tunel);

        // Tá-tum, a cada emenda
        self.emenda -= a.vel * DT;
        if self.emenda <= 0.0 && a.vel > 4.0 {
            self.emenda += 118.0;
            let volta = 9.0 / a.vel;
            for (k, forca) in [(0.0, 1.0), (volta, 0.8), (volta * 5.4, 0.62), (volta * 6.4, 0.5)] {
                self.batidas.push((-k, forca));
            }
        }
        let mut bate = 0.0;
        for (t, forca) in &mut self.batidas {
            if *t >= 0.0 {
                let cai = (-*t * 34.0).exp();
                bate +=
                    (*t * 92.0 * std::f32::consts::TAU).sin() * cai * *forca + r * (-*t * 190.0).exp() * *forca * 0.35;
            }
            *t += DT;
        }
        self.batidas.retain(|b| b.0 < 0.25);
        v += bate * 0.075 * anda.min(1.0) * (1.0 + a.tunel * 0.6);

        // Vapor: as baforadas acompanham a roda, mais fundas na subida
        self.bafo -= a.vel * DT;
        if self.bafo <= 0.0 && a.vel > 2.0 {
            self.bafo += 24.0;
            self.sopro = 1.0;
        }
        self.sopro *= 1.0 - DT * 11.0;
        let puf = self.f[3].passa(r, 0.09 - 0.04 * a.esforco);
        v += puf * self.sopro * a.vapor * (0.12 + 0.26 * a.esforco);

        // Diesel: dois tons graves que quase coincidem, e sobem com o esforço
        if a.diesel > 0.01 {
            let hz = 41.0 + 9.0 * anda + 8.0 * a.esforco;
            let motor = self.g[6].passa(hz) + 0.7 * self.g[7].passa(hz * 1.52);
            v += (motor * 1.6).tanh() * a.diesel * (0.012 + 0.012 * anda + 0.010 * a.esforco);
        }
        // Madeira: um rangido curto e raro, mais frequente em movimento
        if a.madeira > 0.01 {
            let balanco = self.g[8].passa(0.31 + 0.1 * anda).max(0.0).powi(14);
            v += grave * balanco * a.madeira * anda.min(1.0) * 0.9;
        }

        // Chuva: véu agudo e pingos no vidro
        let fino = r - self.f[4].passa(r, 0.35);
        v += fino * 0.085 * a.chuva * (1.0 - 0.9 * a.tunel);
        if self.rng.chance(a.chuva * 26.0 * DT) {
            self.gota = 0.5 + 0.5 * self.rng.unit();
        }
        self.gota *= 1.0 - DT * 240.0;
        v += self.gota * r * 0.10 * a.chuva;

        // Rio: ruído médio que respira; mar: ondas longas
        let medio = self.f[5].passa(r, 0.10) - self.f[6].passa(r, 0.02);
        let respira = 0.7 + 0.3 * self.g[0].passa(0.14) * self.g[1].passa(0.059);
        v += medio * 0.30 * a.agua * respira;
        let onda = self.g[2].passa(0.083).max(0.0).powi(2) + 0.25;
        v += self.f[7].passa(r, 0.06) * 0.24 * a.mar * onda;

        // De dia um passarinho de vez em quando; de noite, grilos
        let vivo = a.mata * (1.0 - a.chuva).max(0.0) * (1.0 - a.tunel);
        self.silencio -= DT;
        if self.silencio <= 0.0 {
            let f = self.rng.range(1900.0, 3300.0);
            self.canto = Some((0.0, f, f * self.rng.range(0.75, 1.35), self.rng.range(0.07, 0.16)));
            self.silencio = if self.rng.chance(0.6) { 0.22 } else { self.rng.range(3.0, 11.0) };
        }
        if let Some((t, f0, f1, dura)) = &mut self.canto {
            let k = *t / *dura;
            // Fase integrada: a varredura não estala.
            let fase = (*f0 + (*f1 - *f0) * k * 0.5) * *t * std::f32::consts::TAU;
            v += fase.sin() * (k * std::f32::consts::PI).sin().max(0.0) * 0.050 * vivo * (1.0 - a.noite);
            *t += DT;
            if *t >= *dura {
                self.canto = None;
            }
        }
        let trilo = self.g[3].passa(31.0).max(0.0) * self.g[4].passa(0.27).max(0.0);
        v += self.g[5].passa(4150.0) * trilo * 0.040 * vivo * a.noite;

        // Tudo passa por uma parede fina: estamos do lado de dentro
        self.f[8].passa(v, 0.42) * a.volume
    }
}

/// O efeito como soa neste trem: o diesel buzina onde o vapor apita.
pub fn efeito(s: Sound, a: &Ambiente, rng: &mut Rng) -> Vec<f32> {
    if s != Sound::Whistle || a.diesel < 0.5 {
        return synth(s, rng);
    }
    // Três cornetas em acorde, um toque curto e um longo
    let mut v = vec![0.0f32; TAXA * 12 / 10];
    let mut lp = Filtro::default();
    for (i, x) in v.iter_mut().enumerate() {
        let t = i as f32 / TAXA as f32;
        let forca = [(0.0, 0.22), (0.34, 0.78)].iter().fold(0.0f32, |f, (de, dura)| {
            let k = t - de;
            f.max((k / 0.03).min((dura - k) / 0.09).clamp(0.0, 1.0))
        });
        let acorde: f32 =
            [277.0, 329.6, 415.3].iter().map(|f| ((f * t * std::f32::consts::TAU).sin() * 2.6).tanh()).sum();
        *x = lp.passa(acorde, 0.16) * forca * 0.13;
    }
    v
}

enum Recado {
    Efeito(Sound),
    Clima(Ambiente),
}

pub struct Som {
    tx: Option<Sender<Recado>>,
}

impl Som {
    /// Silêncio completo quando nenhum tocador está instalado.
    pub fn abrir(inicio: Ambiente) -> Self {
        let (tx, rx) = channel();
        let ok = std::thread::Builder::new()
            .name("som".into())
            .spawn(move || {
                if let Some(p) = tocador() {
                    toca(p, &rx, inicio);
                }
            })
            .is_ok();
        Self { tx: ok.then_some(tx) }
    }
    fn manda(&mut self, r: Recado) {
        if self.tx.as_ref().is_some_and(|t| t.send(r).is_err()) {
            self.tx = None;
        }
    }
    pub fn efeito(&mut self, s: Sound) {
        self.manda(Recado::Efeito(s));
    }
    pub fn clima(&mut self, a: Ambiente) {
        self.manda(Recado::Clima(a));
    }
}

fn tocador() -> Option<Child> {
    let taxa = TAXA.to_string();
    let r = format!("--rate={taxa}");
    let tentativas: [(&str, Vec<&str>); 2] = [
        (
            "pacat",
            vec!["--raw", "--format=s16le", "--channels=1", "--latency-msec=80", "--client-name=CPU Express", &r],
        ),
        ("pw-cat", vec!["-p", "--raw", "--format=s16", "--channels=1", "--latency=80ms", &r, "-"]),
    ];
    tentativas.into_iter().find_map(|(bin, args)| {
        Command::new(bin).args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()
    })
}

/// Blocos do sumiço final.
const SOME: u32 = 26;

fn toca(mut filho: Child, rx: &Receiver<Recado>, inicio: Ambiente) {
    let Some(mut cano) = filho.stdin.take() else { return };
    let mut mesa = Mesa::nova(inicio);
    let mut vozes: Vec<(Vec<f32>, usize)> = Vec::new();
    let mut rng = Rng::new(3);
    let comeco = Instant::now();
    let mut blocos = 0u32;
    // Ao fechar, some em meio segundo em vez de estalar.
    let mut fim: Option<u32> = None;
    while fim != Some(0) {
        loop {
            match rx.try_recv() {
                Ok(Recado::Efeito(s)) if vozes.len() < 8 => vozes.push((efeito(s, &mesa.alvo, &mut rng), 0)),
                Ok(Recado::Efeito(_)) => {}
                Ok(Recado::Clima(a)) => mesa.alvo(a),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    fim = fim.or(Some(SOME));
                    break;
                }
            }
        }
        let some = |i: usize| fim.map_or(1.0, |f| ((f as f32 - i as f32 / BLOCO as f32) / SOME as f32).max(0.0));
        let mut buf = Vec::with_capacity(BLOCO * 2);
        for i in 0..BLOCO {
            let mut v = 0.0;
            for (som, em) in &mut vozes {
                v += som.get(*em).copied().unwrap_or(0.0) * 0.32;
                *em += 1;
            }
            let v = ((v + mesa.amostra()) * some(i)).tanh() * 0.8;
            buf.extend(((v * 32_767.0) as i16).to_le_bytes());
        }
        vozes.retain(|(d, em)| *em < d.len());
        if cano.write_all(&buf).is_err() {
            break;
        }
        fim = fim.map(|f| f.saturating_sub(1));
        blocos = blocos.wrapping_add(1);
        let hora = comeco + Duration::from_millis(20) * blocos.saturating_sub(4);
        std::thread::sleep(hora.saturating_duration_since(Instant::now()));
    }
    drop(cano);
    std::thread::sleep(Duration::from_millis(120));
    let _ = filho.kill();
    let _ = filho.wait();
}
