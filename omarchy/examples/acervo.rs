//! Acervo original portado: `cargo run --example acervo -- saida.png`
use cpu_express::{
    art::{SceneryTag as T, *},
    canvas::*,
    theme::Theme,
};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (w, h) = (640, 70);
    let sets: [(&'static [T], Biome); 18] = [
        (&[], Biome::GreenValley),
        (&[], Biome::Forest),
        (&[], Biome::Coast),
        (&[], Biome::HighDesert),
        (&[T::Farmland, T::Village], Biome::GreenValley),
        (&[T::Plain, T::River], Biome::GreenValley),
        (&[T::Forest, T::Mountain], Biome::Forest),
        (&[T::Bridge, T::River, T::Forest], Biome::Forest),
        (&[T::Town, T::Farmland], Biome::GreenValley),
        (&[T::Viaduct, T::Mountain], Biome::Forest),
        (&[T::Coast], Biome::Coast),
        (&[T::Port], Biome::Coast),
        (&[T::Coast, T::Village], Biome::Coast),
        (&[T::River, T::Forest], Biome::Coast),
        (&[T::Plateau], Biome::HighDesert),
        (&[T::City, T::Urban], Biome::GreenValley),
        (&[T::Industrial], Biome::HighDesert),
        (&[T::Tunnel, T::Mountain], Biome::Forest),
    ];
    let t = Theme::default();
    let mut out = Canvas::new(w, sets.len() as i32 * (h + 2));
    let mut st = Stage::new(w, 0);
    let engines = [
        EngineStyle::Steam,
        EngineStyle::Diesel,
        EngineStyle::Electric,
        EngineStyle::ExpressSteam,
        EngineStyle::RackElectric,
        EngineStyle::FreightSteam,
        EngineStyle::Shunter,
        EngineStyle::Railcar,
        EngineStyle::TwinDiesel,
        EngineStyle::ArticulatedSteam,
    ];
    for (i, (tags, biome)) in sets.iter().enumerate() {
        let land = Land {
            biome: *biome,
            tags,
            weather: Weather::Clear,
            seed: 7 + i as u64,
        };
        let m = Moment {
            distance: 2000.0 + i as f64 * 100.0,
            seconds: 40.0,
            hour: [9.0, 12.5, 18.1, 22.0][i % 4],
        };
        st.landscape(&land, &land, 0.0, m);
        for k in 0..7 {
            let n = (i * 7 + k) % 19;
            st.coach(20 + k as i32 * 42, CoachStyle::ALL[n], k, 0.4, m.lamps());
        }
        st.engine(20 + 7 * 42 - 2, engines[i % 10], 0.4, m.lamps());
        if i % 3 == 0 {
            st.station(420, Some(StationStyle::ALL[i / 3]), i, 0.3, false, &land, m);
        }
        for (k, c) in st.px.iter().enumerate() {
            out.set(k as i32 % w, i as i32 * (h + 2) + k as i32 / w, c.0);
        }
        out.text(
            4,
            i as i32 * (h + 2) + 2,
            &format!("{tags:?} {:?}", CoachStyle::ALL[i % 19]),
            t.ink,
        );
    }
    save(&a[1], &out, 2);
}
include!("save.inc");
