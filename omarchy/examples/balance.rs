//! Simulador de balanceamento: joga viagens inteiras sem tela.
//! `cargo run --release --example balance -- [viagens] [nice]`
use cpu_express::battle::{Battle, DT, Outcome, SWEET};
use cpu_express::content::*;
use cpu_express::rng::Rng;
use cpu_express::run::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hands {
    /// Ninguém toca no teclado durante a batalha.
    Idle,
    /// Overclock perfeito nos vagões fortes e apito em aperto.
    Active,
}

fn play(b: &mut Battle, skill: f32, rng: &mut Rng) {
    if !rng.chance(skill * DT * 6.0) {
        return;
    }
    if let Some((slot, _)) = b.doomed {
        b.overclock(slot);
        return;
    }
    if b.enemies.iter().filter(|e| e.latched).count() >= 3 {
        b.blow_whistle();
    }
    let best = (0..b.slots.len())
        .filter(|i| {
            b.slots[*i].charge >= SWEET && !b.locked(*i) && b.load.cars[*i].wagon.is_attack()
        })
        .max_by(|x, y| b.load.cars[*x].value().total_cmp(&b.load.cars[*y].value()));
    if let Some(i) = best {
        b.overclock(i);
    }
}

fn main() {
    let mut seen = [[0u32; 2]; 24];
    let args: Vec<String> = std::env::args().collect();
    let n: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(200);
    let nice: u8 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(0);
    let pool: Vec<Wagon> = WAGONS.iter().map(|w| w.id).collect();
    for loco in [Loco::Aurora, Loco::Serra, Loco::Porto, Loco::Tux] {
        for (hands, smart) in [
            (Hands::Idle, false),
            (Hands::Idle, true),
            (Hands::Active, true),
        ] {
            let (mut wins, mut acts, mut secs, mut battles, mut stuck) = (0, [0; 3], 0.0, 0, 0);
            let mut worst = 0.0f32;
            for seed in 0..n {
                let mut run = Run::new(loco, nice, seed * 7 + 1, pool.clone());
                let mut rng = Rng::new(seed);
                let mut guard = 0;
                while !matches!(run.phase, Phase::Over { .. }) {
                    guard += 1;
                    if guard > 3_000_000 {
                        stuck += 1;
                        break;
                    }
                    if run.phase == Phase::Battle {
                        if hands == Hands::Active
                            && let Some(b) = &mut run.battle
                        {
                            play(b, 0.9, &mut rng);
                        }
                        if let Some(b) = &run.battle
                            && b.outcome != Outcome::Running
                        {
                            worst = worst.max(b.time);
                        }
                        run.tick(0.15);
                        continue;
                    }
                    let cmd = if smart {
                        run.autopilot()
                    } else {
                        random(&run, &mut rng)
                    };
                    let Some(cmd) = cmd else {
                        panic!("sem decisão em {:?}", run.phase)
                    };
                    if !run.act(cmd, None) && smart {
                        panic!("decisão recusada {cmd:?} em {:?}", run.phase);
                    }
                }
                if smart && run.act == 2 {
                    for c in &run.cars {
                        let s = &mut seen[c.wagon as usize];
                        s[0] += 1;
                        s[1] += u32::from(run.phase == Phase::Over { won: true });
                    }
                }
                acts[run.act] += 1;
                wins += usize::from(run.phase == Phase::Over { won: true });
                secs += run.tally.seconds;
                battles += run.tally.battles;
            }
            println!(
                "{:?} {:?} {} vitórias {:>3}%  fim no ato {:?}  {:.0}s de batalha/viagem  {:.0}s/batalha  pior {:.0}s travadas {}",
                loco,
                hands,
                if smart { "hábil   " } else { "aleatório" },
                wins * 100 / n as usize,
                acts,
                secs / n as f32,
                secs / battles as f32,
                worst,
                stuck
            );
        }
    }
    println!("\nvagões em trens que chegaram ao ato 3 (presenças, vitórias):");
    for w in &WAGONS {
        let [n, v] = seen[w.id as usize];
        print!("{:>8} {n:>4} {:>3}%", w.cmd, v * 100 / n.max(1));
        if w.id as usize % 4 == 3 {
            println!()
        } else {
            print!("  |")
        }
    }
}

fn random(run: &Run, rng: &mut Rng) -> Option<Cmd> {
    Some(match &run.phase {
        Phase::Map => Cmd::Go(rng.pick(&run.options())?),
        Phase::Cars(c) => Cmd::Take(rng.below(c.len())),
        Phase::Dots(c) => Cmd::Take(rng.below(c.len())),
        Phase::Replace(_) => match rng.below(2) {
            0 => Cmd::Skip,
            _ => Cmd::Replace(rng.below(run.cars.len())),
        },
        Phase::Upgrade => match rng.below(6) {
            0 => Cmd::Skip,
            _ => Cmd::Upgrade(rng.below(run.cars.len())),
        },
        Phase::Shop(o) => match rng.below(5) {
            0 => Cmd::Leave,
            _ => Cmd::Buy(rng.below(o.len())),
        },
        Phase::Workshop => match rng.below(2) {
            0 => Cmd::Repair,
            _ => Cmd::Upgrade(rng.below(run.cars.len())),
        },
        Phase::Event(id) => Cmd::Choose(rng.below(EVENTS[*id].choices.len())),
        Phase::Told { .. } => Cmd::Leave,
        _ => return None,
    })
}
