//! Faixas de exemplo em vários temas: `cargo run --example strips -- saida.png pasta-de-temas tema...`
use cpu_express::{canvas::*, content::*, run::*, scene::*, theme::Theme};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let themes: Vec<Theme> = a[3..]
        .iter()
        .map(|n| {
            Theme::parse(&std::fs::read_to_string(format!("{}/{n}/colors.toml", a[2])).unwrap())
                .unwrap()
        })
        .collect();
    let (w, h) = (800, 52);
    let mut out = Canvas::new(w, themes.len() as i32 * 3 * (h + 4));
    for (ti, _) in themes.iter().enumerate() {
        for act in 0..3usize {
            let mut run = Run::new(
                LOCOS[act].id,
                0,
                5 + act as u64,
                WAGONS.iter().map(|w| w.id).collect(),
            );
            run.act = act;
            run.seed = 5;
            run.slots = 7;
            for w in [Wagon::Cron, Wagon::Dd, Wagon::Tee, Wagon::Cat, Wagon::Ufw] {
                run.cars.push(cpu_express::battle::Car {
                    wagon: w,
                    level: 1 + act as u8,
                });
            }
            run.cars.truncate(6);
            run.hull = 40.0;
            let mut sc = Scene::default();
            sc.hour = [10.0, 18.2, 23.0][act];
            sc.cpu = 0.3;
            sc.dist = 3000.0;
            let cmd = Cmd::Go(0);
            run.act(cmd, Some("firefox".into()));
            for _ in 0..(60 * (7 + act * 2)) {
                run.tick(0.3);
                sc.step(1.0 / 60.0, Some(&mut run), false);
            }
            if ti % 2 == 1 && act == 0 {
                run.battle = None;
                run.phase = Phase::Workshop;
                for _ in 0..400 {
                    sc.step(1.0 / 60.0, Some(&mut run), false);
                }
            }
            let v = View {
                w,
                h: 52,
                rail: 45,
                panel: false,
            };
            let y = (ti * 3 + act) as i32 * (h + 4);
            out.window(0, y, w, h, |c| {
                sc.draw(c, &v, run.loco, &run.cars, Some(&run));
                sc.strip_hud(c, &v, &run, false, false);
            });
        }
    }
    save(&a[1], &out, 2);
}
include!("save.inc");
