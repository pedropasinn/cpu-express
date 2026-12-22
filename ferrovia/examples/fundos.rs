//! Paisagens por trecho e horário: `cargo run --release --example fundos -- pasta`
use cpu_express::canvas::Canvas;
use ferrovia::disco::png;
use ferrovia::jogo::Jogo;
use ferrovia::mundo::Dia;

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let casos = [
        (0usize, 15.7f32, 0u32),
        (1, 10.0, 5),
        (2, 18.7, 0),
        (4, 8.0, 0),
        (6, 12.0, 0),
        (8, 22.0, 5),
        (10, 17.0, 5),
        (12, 19.4, 13),
    ];
    let mut baixa = Canvas::new(1280, casos.len() as i32 * 42);
    for (k, (pos, hora, v)) in casos.into_iter().enumerate() {
        let mut j = Jogo::novo(None, 3);
        j.mundo.dia = Dia::novo("2026-12-22");
        j.mundo.pos = pos;
        j.mundo.vilas = vec![v; 14];
        j.mundo.parado = None;
        j.mundo.feito = if k == 0 { 0.35 } else { 1.4 };
        j.mundo.vel = 60.0;
        j.cena.hora = hora;
        j.cena.assentar(&j.mundo);
        for _ in 0..(200 + k * 700) {
            j.cena.passo(0.05, &j.mundo);
        }
        let mut f = Canvas::new(1280, 38);
        j.desenhar_faixa(&mut f);
        for y in 0..38 {
            for x in 0..1280 {
                baixa.set(x, k as i32 * 42 + y, f.px[(y * 1280 + x) as usize]);
            }
        }
        if [0, 2, 4, 7].contains(&k) {
            let mut c = Canvas::new(480, 270);
            j.desenhar_painel(&mut c);
            let mut p = Canvas::new(480, 104);
            for y in 0..104 {
                for x in 0..480 {
                    p.set(x, y, c.px[((y + 14) * 480 + x) as usize]);
                }
            }
            png(&dir.join(format!("painel-{k}.png")), &p, 3).unwrap();
        }
    }
    png(&dir.join("faixas.png"), &baixa, 2).unwrap();
}
