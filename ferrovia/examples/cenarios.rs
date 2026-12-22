//! Os 13 trechos e as 14 estações: `cargo run --release --example cenarios -- pasta`
use cpu_express::canvas::Canvas;
use cpu_express::game::Key;
use ferrovia::disco::png;
use ferrovia::historias::MAQUINAS;
use ferrovia::jogo::Jogo;
use ferrovia::linha::N;
use ferrovia::mundo::Dia;
use ferrovia::trem::{Carro, FICHAS};

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let horas = [10.0f32, 9.0, 16.8, 8.0, 11.0, 13.0, 7.2, 18.4, 15.0, 10.0, 17.2, 18.9, 20.3];
    let mut altos = Canvas::new(480 * 2 + 4, 7 * 108);
    let mut faixas = Canvas::new(1280, 13 * 41);
    for k in 0..N - 1 {
        let mut j = Jogo::novo(None, 3);
        j.mundo.dia = Dia::novo(&format!("2026-12-{:02}", 2 + k));
        j.mundo.pos = k;
        j.mundo.vel = 60.0;
        j.mundo.moedas = 0;
        j.mundo.maquina = MAQUINAS[k % 6];
        let t = |i: usize| Carro::novo(FICHAS[(k * 3 + i) % 8].tipo);
        j.mundo.trem = (0..3 + k % 4).map(t).collect();
        j.cena.hora = horas[k];
        j.cena.cpu = 0.3;
        j.mundo.vilas = vec![[0, 5, 0, 5][k % 4]; N];
        j.cena.assentar(&j.mundo);
        for _ in 0..600 + k * 90 {
            j.cena.passo(0.05, &j.mundo);
        }
        j.mundo.vel = 0.0;
        let mut c = Canvas::new(480, 270);
        j.desenhar_painel(&mut c);
        for y in 0..104 {
            for x in 0..480 {
                altos.set((k as i32 % 2) * 484 + x, k as i32 / 2 * 108 + y, c.px[((y + 14) * 480 + x) as usize]);
            }
        }
        let mut f = Canvas::new(1280, 38);
        j.desenhar_faixa(&mut f);
        for y in 0..38 {
            for x in 0..1280 {
                faixas.set(x, k as i32 * 41 + y, f.px[(y * 1280 + x) as usize]);
            }
        }
        if k == 9 {
            j.abrir(true);
            j.tecla(Key::Char('3'));
            j.desenhar_painel(&mut c);
            png(&dir.join("mapa.png"), &c, 2).unwrap();
        }
    }
    png(&dir.join("cenarios.png"), &altos, 2).unwrap();
    png(&dir.join("cenarios-faixa.png"), &faixas, 2).unwrap();
}
