//! Todas as telas em PNG: `cargo run --release --example telas -- pasta [colors.toml]`
use cpu_express::canvas::Canvas;
use cpu_express::game::Key;
use cpu_express::theme::Theme;
use ferrovia::disco::png;
use ferrovia::historias::Quem;
use ferrovia::jogo::Jogo;
use ferrovia::mundo::{Dia, Projeto};
use ferrovia::trem::{Carro, Tipo};
use std::path::PathBuf;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(&a[1]);
    let mut j = Jogo::novo(None, 3);
    if let Some(t) = a.get(2).and_then(|p| Theme::parse(&std::fs::read_to_string(p).ok()?)) {
        j.tema = t;
    }
    j.mundo.dia = Dia::novo("2026-12-22");
    j.cena.hora = 10.0;
    j.cena.cpu = 0.3;
    j.abrir(true);
    let foto = |j: &mut Jogo, nome: &str| {
        let mut c = Canvas::new(480, 270);
        j.desenhar_painel(&mut c);
        png(&dir.join(format!("{nome}.png")), &c, 2).unwrap();
    };
    foto(&mut j, "1-estacao");
    j.tecla(Key::Enter);
    j.tecla(Key::Enter);
    j.tecla(Key::Char(' '));
    for _ in 0..200 {
        j.avancar(0.1);
    }
    foto(&mut j, "2-viagem");
    j.mundo.moedas = 95;
    j.mundo.vagas = 6;
    j.mundo.trem = [Tipo::Tanque, Tipo::Dormitorio, Tipo::Restaurante, Tipo::Passageiros, Tipo::Cargueiro]
        .map(Carro::novo)
        .to_vec();
    j.mundo.patio = vec![Tipo::Panoramico];
    j.tecla(Key::Char('2'));
    foto(&mut j, "3-trem");
    j.mundo.vilas = vec![30, 13, 5, 1, 0, 4, 0, 12, 2, 5, 27, 4, 1, 14];
    j.mundo.capitulos = vec![1, 0, 4, 2, 0];
    j.tecla(Key::Char('3'));
    foto(&mut j, "4-mapa");
    j.tecla(Key::Char('4'));
    j.tecla(Key::Down);
    j.tecla(Key::Down);
    foto(&mut j, "5-pessoas");
    #[allow(clippy::needless_range_loop)]
    for q in 34..88 {
        let h = q as f32 / 4.0;
        let v = 0.12 + 0.3 * (h * 1.7).sin().abs() + if (56..61).contains(&q) { 0.55 } else { 0.0 };
        j.mundo.dia.cpu[q] = (v, 1);
    }
    j.mundo.dia = Dia {
        km: 212.4,
        entregas: 31,
        pessoas: 188,
        moedas: 412,
        comandos: 7,
        commits: 9,
        historias: vec![(Quem::Cida, 1)],
        ..j.mundo.dia.clone()
    };
    j.tecla(Key::Char('5'));
    foto(&mut j, "6-bilhete");
    j.semana = 2972;
    for (k, (nome, de)) in [("cpu-express", 2966u32), ("slate", 2950), ("margem", 2940)].into_iter().enumerate() {
        let semanas: Vec<(u32, u32)> =
            (de..=2971).filter(|s| !(s * 7 + k as u32).is_multiple_of(4)).map(|s| (s, s * 13 % 37 + 1)).collect();
        j.mundo.projetos.push(Projeto {
            nome: nome.into(),
            commits: semanas.iter().map(|s| s.1).sum(),
            semanas,
            lido: true,
            ..Projeto::default()
        });
    }
    j.tecla(Key::Char('6'));
    foto(&mut j, "7-ramais");
    j.cartas.push((Quem::Teo, 3));
    j.tecla(Key::Char('9'));
    j.cartas.push((Quem::Teo, 3));
    foto(&mut j, "8-carta");
    j.cartas.clear();
    // A faixa em três momentos: manhã na serra, tarde, noite no litoral.
    let mut c = Canvas::new(1280, 3 * 56);
    for (k, (pos, hora)) in [(4usize, 9.0f32), (6, 17.9), (11, 22.0)].into_iter().enumerate() {
        j.mundo.pos = pos;
        j.mundo.feito = if k == 1 { 0.0 } else { 1.0 };
        j.mundo.parado = (k == 1).then_some(18.0);
        j.mundo.vel = 60.0;
        j.cena.hora = hora;
        j.cena.assentar(&j.mundo);
        j.cena.passo(3.0, &j.mundo);
        let mut f = Canvas::new(1280, 52);
        j.desenhar_faixa(&mut f);
        c.window(0, k as i32 * 56, 1280, 52, |c| {
            for y in 0..52 {
                for x in 0..1280 {
                    c.set(x, y, f.px[(y * 1280 + x) as usize]);
                }
            }
        });
    }
    png(&dir.join("9-faixa.png"), &c, 1).unwrap();
}
