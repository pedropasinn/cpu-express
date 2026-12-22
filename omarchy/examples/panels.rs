//! Todas as telas do painel: `cargo run --example panels -- pasta-de-saida colors.toml`
use cpu_express::{battle::Car, canvas::*, content::*, game::*, run::*, theme::Theme};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let theme = a
        .get(2)
        .and_then(|p| Theme::parse(&std::fs::read_to_string(p).ok()?));
    let shot = |name: &str, f: &dyn Fn(&mut Game)| {
        let mut g = Game::new(None, 9);
        if let Some(t) = &theme {
            g.theme = t.clone();
        }
        g.scene.hour = 17.6;
        g.scene.cpu = 0.35;
        g.start();
        let r = g.run.as_mut().unwrap();
        r.cars = [
            Wagon::Kill,
            Wagon::Cron,
            Wagon::Dd,
            Wagon::Sudo,
            Wagon::Curl,
        ]
        .map(Car::new)
        .to_vec();
        r.cars[2].level = 2;
        r.slots = 6;
        r.gold = 88;
        f(&mut g);
        for _ in 0..(60 * 7) {
            g.update(1.0 / 60.0);
        }
        let mut c = Canvas::new(PANEL_W, PANEL_H);
        g.draw_panel(&mut c);
        save(&format!("{}/{name}.png", a[1]), &c, 2);
    };
    let phase = |p: Phase| move |g: &mut Game| g.run.as_mut().unwrap().phase = p.clone();
    shot("patio", &|g| g.run = None);
    shot("mapa", &|_| {});
    shot("batalha", &|g| {
        g.send(Cmd::Go(0));
    });
    shot(
        "vagoes",
        &phase(Phase::Cars(
            [Wagon::Xargs, Wagon::Dd, Wagon::Nice]
                .map(Car::new)
                .to_vec(),
        )),
    );
    shot("dotfiles", &phase(Phase::Dots(vec![Dot::Vimrc, Dot::Ssh])));
    shot("troca", &phase(Phase::Replace(Car::new(Wagon::Top))));
    shot("oficina", &phase(Phase::Workshop));
    shot("evento", &phase(Phase::Event(0)));
    shot(
        "mercado",
        &phase(Phase::Shop(vec![
            Offer {
                item: Item::Car(Car::new(Wagon::Rm)),
                price: 60,
                sold: false,
            },
            Offer {
                item: Item::Car(Car::new(Wagon::Sed)),
                price: 28,
                sold: true,
            },
            Offer {
                item: Item::Dot(Dot::Bashrc),
                price: 95,
                sold: false,
            },
            Offer {
                item: Item::Repair,
                price: 14,
                sold: false,
            },
            Offer {
                item: Item::Slot,
                price: 45,
                sold: false,
            },
        ])),
    );
    shot("fim", &phase(Phase::Over { won: false }));
    shot("trem", &|g| g.screen = Screen::Train);
    shot("manual", &|g| g.screen = Screen::Manual);
    if let Some(dir) = a.get(3) {
        // Quadros de uma luta avançada, para o GIF do README.
        let mut g = Game::new(None, 9);
        if let Some(t) = &theme {
            g.theme = t.clone();
        }
        g.scene.hour = 18.4;
        g.scene.cpu = 0.6;
        g.start();
        let r = g.run.as_mut().unwrap();
        r.act = 1;
        r.at = Some((6, 0));
        r.seed = 3;
        r.cars = [
            Wagon::Cat,
            Wagon::Cron,
            Wagon::Dd,
            Wagon::Tee,
            Wagon::Sudo,
            Wagon::Curl,
        ]
        .map(|w| Car { wagon: w, level: 2 })
        .to_vec();
        r.slots = 7;
        let go = r.options()[0];
        g.send(Cmd::Go(go));
        g.meta.runs = 9;
        let mut c = Canvas::new(PANEL_W, PANEL_H);
        for i in 0..60 * 13 {
            g.update(1.0 / 60.0);
            if i % 40 == 0
                && let Some(b) = g.run.as_mut().and_then(|r| r.battle.as_mut())
                && let Some(k) = (0..b.slots.len()).find(|k| b.slots[*k].charge >= 0.75)
            {
                b.overclock(k);
            }
            if i >= 60 * 6 && i % 5 == 0 {
                g.draw_panel(&mut c);
                save(&format!("{dir}/{i:04}.png"), &c, 2);
            }
        }
    }
    shot("ajuda", &|g| g.screen = Screen::Help);
}
include!("save.inc");
