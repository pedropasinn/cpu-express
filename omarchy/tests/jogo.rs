//! Garantias do jogo sem janela: regras, persistência, temas e telas.
use cpu_express::battle::{Battle, Car, Kind, Outcome, SWEET, slot_x, train_len};
use cpu_express::canvas::Canvas;
use cpu_express::config::{Config, MODELO};
use cpu_express::content::*;
use cpu_express::game::*;
use cpu_express::hypr::is_fullscreen;
use cpu_express::ipc::{self, Request};
use cpu_express::rng::Rng;
use cpu_express::run::{Cmd, Offer, Phase, Run};
use cpu_express::save::{Meta, Store};
use cpu_express::theme::{Theme, Watcher};
use cpu_express::{audio, ui, wayland};
use std::path::PathBuf;

fn all() -> Vec<Wagon> {
    WAGONS.iter().map(|w| w.id).collect()
}

/// Pasta própria por teste, limpa ao entrar.
fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cpu-express-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run_with(cars: &[Wagon]) -> Run {
    let mut r = Run::new(Loco::Aurora, 0, 4, all());
    r.cars = cars.iter().map(|w| Car::new(*w)).collect();
    r
}

fn battle(cars: &[Wagon], kind: Kind, seed: u64) -> Battle {
    Battle::new(run_with(cars).loadout(), kind, 0, 0, 0, seed, None)
}

/// Joga até o fim como o piloto automático.
fn play(run: &mut Run) -> bool {
    for _ in 0..4_000_000 {
        if let Phase::Over { won } = run.phase {
            return won;
        }
        if run.battle.is_some() {
            run.tick(0.3);
        } else {
            let cmd = run.autopilot().expect("sempre há uma decisão");
            assert!(
                run.act(cmd, None),
                "decisão recusada: {cmd:?} em {:?}",
                run.phase
            );
        }
    }
    panic!("viagem sem fim");
}

#[test]
fn tabelas_estao_na_ordem_dos_enums() {
    assert!(WAGONS.iter().enumerate().all(|(i, w)| w.id as usize == i));
    assert!(DOTS.iter().enumerate().all(|(i, d)| d.id as usize == i));
    assert!(FOES.iter().enumerate().all(|(i, f)| f.id as usize == i));
    assert!(LOCOS.iter().enumerate().all(|(i, l)| l.id as usize == i));
}

#[test]
fn batalha_e_deterministica() {
    let go = || {
        let mut b = battle(&[Wagon::Kill, Wagon::Cat, Wagon::Curl], Kind::Normal, 77);
        while b.outcome == Outcome::Running {
            b.step();
            b.fx.clear();
        }
        (b.time.to_bits(), b.hull.to_bits(), b.kills)
    };
    assert_eq!(go(), go());
}

#[test]
fn toda_viagem_termina_e_o_piloto_nunca_trava() {
    std::thread::scope(|s| {
        for loco in &LOCOS {
            s.spawn(move || {
                for seed in 0..12 {
                    let nice = (seed % 3 * 5) as u8;
                    let mut run = Run::new(loco.id, nice, seed, all());
                    play(&mut run);
                    assert!(run.cars.len() <= MAX_SLOTS && !run.cars.is_empty());
                    assert!(run.score() >= 0);
                }
            });
        }
    });
}

#[test]
fn ordem_do_pipeline_importa() {
    let b = battle(&[Wagon::Sudo, Wagon::Dd], Kind::Normal, 1);
    let inverso = battle(&[Wagon::Dd, Wagon::Sudo], Kind::Normal, 1);
    assert!(b.power(1) > inverso.power(0) * 1.3);
    let b = battle(&[Wagon::Kill, Wagon::Nice, Wagon::Kill], Kind::Normal, 1);
    assert!(b.rate(0) > 1.1 && b.rate(2) > 1.1);
}

#[test]
fn overclock_perfeito_custa_menos_que_o_apressado() {
    let mut b = battle(&[Wagon::Kill], Kind::Normal, 1);
    while b.enemies.is_empty() {
        b.step();
    }
    b.steam = 5.0;
    b.slots[0].charge = SWEET;
    assert!(b.overclock(0));
    assert_eq!((b.steam, b.perfects), (4.0, 1));
    b.slots[0].charge = 0.1;
    assert!(b.overclock(0));
    assert_eq!((b.steam, b.perfects), (1.0, 1));
    b.slots[0].charge = 0.1;
    assert!(!b.overclock(0), "sem vapor não dispara");
    assert!(!b.overclock(99));
}

#[test]
fn apito_solta_quem_agarrou() {
    let mut b = battle(&[Wagon::Fsck, Wagon::Ufw], Kind::Normal, 3);
    while !b.enemies.iter().any(|e| e.latched) {
        assert_eq!(b.outcome, Outcome::Running);
        b.step();
    }
    assert!(b.blow_whistle());
    assert!(!b.enemies.iter().any(|e| e.latched));
    assert!(!b.blow_whistle(), "precisa recarregar");
}

#[test]
fn trem_desenha_a_locomotiva_na_frente() {
    assert!(slot_x(0, 3) > slot_x(3, 3) && slot_x(1, 3) < slot_x(2, 3));
    assert!(slot_x(0, 3) < train_len(3));
}

#[test]
fn trem_nunca_fica_sem_ataque() {
    let mut r = run_with(&[Wagon::Kill, Wagon::Ufw]);
    assert!(!r.act(Cmd::Sell(0), None));
    assert!(r.act(Cmd::Sell(1), None));
    assert!(!r.act(Cmd::Sell(0), None));
    r.phase = Phase::Replace(Car::new(Wagon::Ufw));
    assert!(!r.act(Cmd::Replace(0), None));
}

#[test]
fn vagao_repetido_sobe_de_nivel_e_trem_cheio_pede_troca() {
    let mut r = run_with(&[Wagon::Kill]);
    r.phase = Phase::Cars(vec![Car::new(Wagon::Kill)]);
    assert!(r.act(Cmd::Take(0), None));
    assert_eq!((r.cars.len(), r.cars[0].level), (1, 2));
    r.slots = 1;
    r.phase = Phase::Cars(vec![Car::new(Wagon::Dd)]);
    assert!(r.act(Cmd::Take(0), None));
    assert!(matches!(r.phase, Phase::Replace(_)));
}

#[test]
fn loja_recusa_fiado() {
    let mut r = run_with(&[Wagon::Kill]);
    r.gold = 10;
    let offer = Offer {
        item: cpu_express::run::Item::Slot,
        price: 11,
        sold: false,
    };
    r.phase = Phase::Shop(vec![offer]);
    assert!(!r.act(Cmd::Buy(0), None));
    r.gold = 11;
    assert!(r.act(Cmd::Buy(0), None));
    assert!(!r.act(Cmd::Buy(0), None), "vendido uma vez só");
    assert_eq!((r.gold, r.slots), (0, START_SLOTS + 1));
}

#[test]
fn save_volta_igual_no_meio_da_batalha() {
    let d = dir("save");
    let mut g = Game::new(Some(&d), 5);
    g.start();
    assert!(g.send(Cmd::Go(0)));
    g.save();
    let hp = |g: &Game| g.run.as_ref().unwrap().battle.as_ref().unwrap().hull;
    let mut h = Game::new(Some(&d), 99);
    assert_eq!(hp(&g), hp(&h));
    // A batalha recomeça com a mesma semente: mesmo resultado nas duas cópias.
    let end = |g: &mut Game| {
        let r = g.run.as_mut().unwrap();
        while r.battle.is_some() {
            r.tick(0.0);
        }
        (r.hull.to_bits(), r.gold, format!("{:?}", r.phase))
    };
    assert_eq!(end(&mut g), end(&mut h));
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn save_estragado_ou_do_futuro_nunca_e_perdido() {
    let d = dir("estragado");
    let file = d.join("save.json");
    std::fs::write(&file, "{ isto não é json").unwrap();
    let mut s = Store::new(&d);
    assert_eq!(s.load().0, Meta::default());
    s.save(&Meta::default(), None).unwrap();
    let kept = std::fs::read_dir(&d)
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .contains("danificado")
        })
        .count();
    assert_eq!(kept, 1);

    let future = r#"{"version":999,"meta":{},"run":null}"#;
    std::fs::write(&file, future).unwrap();
    let mut s = Store::new(&d);
    s.load();
    s.save(&Meta::default(), None).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), future);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn viagem_encerrada_rende_experiencia_uma_vez_so() {
    let mut g = Game::new(None, 5);
    g.start();
    g.run.as_mut().unwrap().phase = Phase::Over { won: true };
    for _ in 0..200 {
        g.update(1.0 / 60.0);
    }
    assert_eq!((g.meta.runs, g.meta.wins, g.meta.nice), (1, 1, 1));
    g.key(Key::Enter);
    assert!(g.run.is_none());
}

#[test]
fn pausa_e_suspensao_nao_acumulam_progresso() {
    let mut g = Game::new(None, 5);
    g.start();
    g.send(Cmd::Go(0));
    let time = |g: &Game| g.run.as_ref().unwrap().battle.as_ref().unwrap().time;
    g.update(3600.0);
    assert!(time(&g) <= 0.11);
    let t = time(&g);
    g.paused = true;
    g.update(0.1);
    assert_eq!(time(&g), t);
}

#[test]
fn autopilot_joga_uma_viagem_inteira_pela_interface() {
    let mut g = Game::new(None, 8);
    g.meta.auto = true;
    for _ in 0..60 * 60 * 40 {
        g.update(1.0 / 60.0);
        g.sounds.clear();
        if g.meta.runs == 1 {
            return;
        }
    }
    panic!("nenhuma viagem terminou em 40 minutos simulados");
}

#[test]
fn teclado_sozinho_atravessa_todas_as_telas() {
    let mut g = Game::new(None, 21);
    let mut rng = Rng::new(9);
    let mut c = Canvas::new(PANEL_W, PANEL_H);
    let mut strip = Canvas::new(960, STRIP_H);
    let keys = [
        Key::Enter,
        Key::Left,
        Key::Right,
        Key::Up,
        Key::Down,
        Key::Tab,
        Key::Char('1'),
        Key::Char('2'),
        Key::Char('9'),
        Key::Char(' '),
        Key::Char('x'),
        Key::Char('H'),
        Key::Char('L'),
        Key::Char('b'),
        Key::Char('?'),
        Key::Char('R'),
        Key::Char('é'),
    ];
    for i in 0..9000 {
        g.key(rng.pick(&keys).unwrap());
        g.update(0.1);
        g.sounds.clear();
        if i % 9 == 0 {
            g.draw_panel(&mut c);
            g.draw_strip(&mut strip);
            // Clique em qualquer lugar também é seguro.
            g.click_panel(rng.below(480) as i32, rng.below(270) as i32);
            g.click_strip(rng.below(960) as i32, rng.below(52) as i32, 960);
        }
    }
}

#[test]
fn cada_decisao_tem_onde_clicar() {
    let car = Car::new(Wagon::Dd);
    let phases = [
        Phase::Map,
        Phase::Cars(vec![car; 4]),
        Phase::Dots(vec![Dot::Ssh; 3]),
        Phase::Replace(car),
        Phase::Upgrade,
        Phase::Workshop,
        Phase::Told {
            event: 0,
            text: "ok".into(),
        },
        Phase::Over { won: true },
    ]
    .into_iter()
    .chain((0..EVENTS.len()).map(Phase::Event));
    let mut c = Canvas::new(PANEL_W, PANEL_H);
    for phase in phases {
        let mut g = Game::new(None, 5);
        g.start();
        g.run.as_mut().unwrap().phase = phase.clone();
        g.draw_panel(&mut c);
        assert_eq!(
            ui::picks(&g.ui),
            choices(g.run.as_ref().unwrap()).len(),
            "{phase:?}"
        );
    }
}

#[test]
fn encomendas_premiam_so_comandos_longos_e_bem_sucedidos() {
    let mut g = Game::new(None, 5);
    g.start();
    let gold = |g: &Game| g.run.as_ref().unwrap().gold;
    let before = gold(&g);
    g.parcel_start(1, "make".into());
    g.parcel_end(1, 0);
    assert_eq!(gold(&g), before, "rápido demais");
    for (id, code, gain) in [(2, 1, 0), (3, 0, 6), (4, 0, 12), (5, 0, 18), (6, 0, 18)] {
        g.parcel_start(id, "make".into());
        g.scene.parcels[0].since -= std::time::Duration::from_secs(30);
        g.parcel_end(id, code);
        assert_eq!(gold(&g), before + gain);
    }
    g.parcel_end(42, 0);
}

#[test]
fn status_e_json_valido() {
    let mut g = Game::new(None, 5);
    for class in ["idle", "waiting", "battle"] {
        let v: serde_json::Value = serde_json::from_str(&g.status()).unwrap();
        assert_eq!(v["class"], class);
        assert!(v["text"].is_string() && v["tooltip"].is_string());
        if class == "idle" {
            g.start();
        } else {
            g.send(Cmd::Go(0));
        }
    }
}

#[test]
fn temas_do_omarchy_4_do_3_e_do_alacritty() {
    let v4 = "accent = \"#7aa2f7\"\nbackground = \"#1a1b26\"\nforeground = \"#a9b1d6\"\nred = \"#f7768e\" # x\n";
    let t = Theme::parse(v4).unwrap();
    assert_eq!(
        (t.bg, t.accent, t.red, t.light),
        (0x1a1b26, 0x7aa2f7, 0xf7768e, false)
    );
    let v3 =
        "background = '#ffffff'\nforeground = '#111111'\ncolor1 = '#aa0000'\ncolor4 = '#0000aa'";
    let t = Theme::parse(v3).unwrap();
    assert_eq!((t.red, t.accent, t.light), (0xaa0000, 0x0000aa, true));
    let ala = "[colors.primary]\nbackground = \"0x000000\"\nforeground = \"#eeeeee\"\n[colors.normal]\nred = \"#ff0000\"";
    assert_eq!(Theme::parse(ala).unwrap().red, 0xff0000);
    assert!(Theme::parse("nada = 1").is_none());
}

#[test]
fn troca_de_tema_e_percebida_uma_vez() {
    let d = dir("tema");
    let at = d.join(".local/state/omarchy/current/theme");
    std::fs::create_dir_all(&at).unwrap();
    let write = |bg: &str| {
        std::fs::write(
            at.join("colors.toml"),
            format!(
                "background = \"{bg}\"\nforeground = \"#ffffff\"\naccent = \"#123456\"{}\n",
                " ".repeat(bg.len() - 6)
            ),
        )
        .unwrap();
    };
    let mut w = Watcher::at(d.clone());
    assert!(w.poll().is_none());
    write("#101010");
    assert_eq!(w.poll().unwrap().bg, 0x101010);
    assert!(w.poll().is_none());
    write("#202020ff");
    assert_eq!(w.poll().unwrap().bg, 0x202020);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn configuracao_modelo_equivale_ao_padrao() {
    assert_eq!(Config::parse(MODELO), Config::default());
    let c =
        Config::parse("posicao = \"topo\"\nfps = 999\npixel = -3\nmonitor = \"DP-1\"\nsom = false");
    assert_eq!((c.top, c.fps, c.pixel, c.sound), (true, 60, 0, false));
    assert_eq!(c.monitor.as_deref(), Some("DP-1"));
}

#[test]
fn protocolo_vai_e_volta() {
    for r in [
        Request::Toggle,
        Request::Open,
        Request::Close,
        Request::Strip,
        Request::Pause,
        Request::Auto,
        Request::Status,
        Request::ReloadTheme,
        Request::Quit,
        Request::ParcelStart {
            id: 7,
            label: "cargo build".into(),
        },
        Request::ParcelEnd { id: 7, code: -1 },
    ] {
        assert_eq!(Request::decode(&r.encode()), Some(r));
    }
    for bad in ["", "parcel-start", "parcel-end x 1", "rm -rf"] {
        assert_eq!(Request::decode(bad), None);
    }
}

#[test]
fn socket_atende_e_substitui_arquivo_orfao() {
    let d = dir("socket");
    let p = d.join("s.sock");
    assert_eq!(ipc::send(&p, &Request::Status).unwrap(), None);
    drop(ipc::listen(&p).unwrap());
    assert!(p.exists(), "o arquivo fica para trás quando o processo cai");
    let l = ipc::listen(&p).unwrap();
    let t = {
        let p = p.clone();
        std::thread::spawn(move || ipc::send(&p, &Request::Status).unwrap())
    };
    while !t.is_finished() {
        ipc::serve(&l, |r| format!("{r:?}"));
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(t.join().unwrap().as_deref(), Some("Status"));
    assert!(ipc::listen(&p).is_err(), "uma instância só");
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn tela_cheia_conta_maximizada_nao() {
    let j = |s: &str| serde_json::from_str(s).unwrap();
    assert!(is_fullscreen(&j(r#"{"fullscreen":2}"#)));
    assert!(is_fullscreen(&j(r#"{"fullscreen":true}"#)));
    for s in [r#"{"fullscreen":1}"#, r#"{"fullscreen":0}"#, "{}"] {
        assert!(!is_fullscreen(&j(s)));
    }
}

#[test]
fn pixels_do_jogo_caem_em_pixels_inteiros_da_tela() {
    for (h, k) in [(768, 1), (1080, 2), (1440, 3), (2160, 4)] {
        assert_eq!(wayland::strip_pixel(h), k);
    }
    for scale in [120, 150, 160, 180, 200, 240] {
        for k in 1..=5 {
            let px = STRIP_H * k;
            assert!(wayland::physical(wayland::logical(px, scale), scale) >= px);
        }
    }
    let mut c = Canvas::new(2, 1);
    c.px.copy_from_slice(&[0x112233, 0x445566]);
    let mut out = vec![0; 5 * 3 * 4];
    wayland::upscale(&c, 2, 5, &mut out);
    let px =
        |x: usize, y: usize| u32::from_le_bytes(out[(y * 5 + x) * 4..][..4].try_into().unwrap());
    assert_eq!(
        [px(1, 0), px(2, 1), px(4, 2)],
        [0xff112233, 0xff445566, 0xff445566]
    );
}

#[test]
fn todo_som_e_audivel_e_nao_estoura() {
    use Sound::*;
    let mut rng = Rng::new(1);
    for s in [
        Move, Select, Deny, Shot, Heavy, Perfect, Kill, Hurt, Whistle, Shield, Coin, Win, Lose,
        Alarm,
    ] {
        let peak = audio::synth(s, &mut rng)
            .iter()
            .fold(0.0f32, |a, v| a.max(v.abs()));
        assert!((0.03..1.5).contains(&peak), "{s:?}: {peak}");
    }
}
