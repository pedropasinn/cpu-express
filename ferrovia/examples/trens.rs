//! Locomotivas e vagões de perto: `cargo run --release --example trens -- pasta`
use cpu_express::art::Weather;
use cpu_express::canvas::Canvas;
use ferrovia::comboio::{self, MAQUINA, Marcha, PASSO};
use ferrovia::disco::png;
use ferrovia::historias::MAQUINAS;
use ferrovia::paisagem::Tela;
use ferrovia::trem::{Carro, Especie, FICHAS, Lote};

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let (w, h) = (PASSO * 4 + 6, 36);
    let mut c = Canvas::new(w, h * 6);
    let mut quadro = |linha: i32, hora: f32, f: &dyn Fn(&mut Tela)| {
        let mut px = vec![if hora > 20.0 { 0x1c2a48 } else { 0xa9c8cc }; (w * h) as usize];
        f(&mut Tela::nova(&mut px, w, h, Weather::Clear, 3.0, hora).realce());
        for (i, p) in px.iter().enumerate() {
            c.set(i as i32 % w, linha * h + i as i32 / w, *p);
        }
    };
    let m = Marcha { dist: 7.0, vel: 60.0, cpu: 0.5 };
    let carro = |i: usize| {
        let mut c = Carro::novo(FICHAS[i].tipo);
        c.lote = Some(Lote {
            especie: Especie::Gente,
            nome: String::new(),
            quantos: 14 + i as u32,
            destino: 2,
            base: 1.0,
            km: 1.0,
            ganho: 0.0,
            quem: None,
        });
        c
    };
    for (l, hora) in [(0, 12.0), (2, 23.0)] {
        for k in 0..2 {
            quadro(l + k, hora, &|t| {
                (0..4).for_each(|i| comboio::vagao(t, 3 + i as i32 * PASSO, 33, i, &carro(k as usize * 4 + i), m))
            });
        }
    }
    for k in 0..2 {
        quadro(4 + k, 12.0, &|t| {
            (0..3).for_each(|i| comboio::maquina(t, 2 + i as i32 * (MAQUINA - 16), 33, MAQUINAS[k as usize * 3 + i], m))
        });
    }
    png(&dir.join("trens.png"), &c, 5).unwrap();
}
