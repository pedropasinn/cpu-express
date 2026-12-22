//! Milissegundos por quadro da faixa e tremor do cenário: `cargo run --release --example custo`
use ferrovia::jogo::Jogo;
fn main() {
    for pos in [0usize, 5, 6, 12] {
        let mut j = Jogo::novo(None, 3);
        j.mundo.pos = pos;
        j.mundo.vel = 60.0;
        j.mundo.parado = None;
        j.mundo.feito = 1.0;
        j.cena.assentar(&j.mundo);
        let mut tempos = Vec::new();
        for _ in 0..900 {
            j.cena.passo(1.0 / 60.0, &j.mundo);
            let t = std::time::Instant::now();
            std::hint::black_box(j.faixa_fina(1280, 38, 2));
            tempos.push(t.elapsed().as_secs_f32() * 1000.0);
        }
        tempos.sort_by(f32::total_cmp);
        let media = tempos.iter().sum::<f32>() / 900.0;
        println!("trecho {pos}: média {media:.2} ms, p99 {:.2}, pior {:.2}", tempos[891], tempos[899]);
    }
}
