//! O atlas, as estações e as placas de todas as linhas: `cargo run --release --example linhas -- pasta [id]`
use cpu_express::canvas::Canvas;
use cpu_express::game::Key;
use ferrovia::disco::png;
use ferrovia::jogo::{Aba, Jogo};
use ferrovia::linha::{Regiao, linhas};
use ferrovia::mundo::Dia;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(&a[1]);
    for l in linhas().iter().filter(|l| a.get(2).is_none_or(|s| l.id.starts_with(s.as_str()))) {
        // Cada estação com o prédio, a placa e a gente dela
        let mut c = Canvas::new(3 * 484, (l.n() as i32 + 2) / 3 * 108);
        for i in 0..l.n() {
            let mut j = Jogo::novo(None, 3);
            j.mundo.dia = Dia::novo("2026-05-12");
            j.mundo.mudar_de_linha(l.id);
            j.mundo.pos = i;
            j.mundo.desce = i + 1 < l.n();
            j.cena.hora = 10.0;
            j.cena.assentar(&j.mundo);
            j.ir_para(Aba::Mapa);
            let mut p = Canvas::new(480, 270);
            j.desenhar_painel(&mut p);
            for y in 0..104 {
                for x in 0..480 {
                    c.set(i as i32 % 3 * 484 + x, i as i32 / 3 * 108 + y, p.px[((y + 14) * 480 + x) as usize]);
                }
            }
        }
        png(&dir.join(format!("est-{}.png", l.id)), &c, 1).unwrap();
    }
    for r in Regiao::TODAS {
        let Some(l) = linhas().iter().rev().find(|l| l.regiao == r) else { continue };
        let mut j = Jogo::novo(None, 3);
        j.mundo.mudar_de_linha(l.id);
        j.cena.assentar(&j.mundo);
        j.ir_para(Aba::Mapa);
        let mut p = Canvas::new(480, 270);
        j.desenhar_painel(&mut p);
        png(&dir.join(format!("perfil-{}.png", r as usize)), &p, 2).unwrap();
        j.tecla(Key::Enter);
        j.desenhar_painel(&mut p);
        png(&dir.join(format!("atlas-{}.png", r as usize)), &p, 2).unwrap();
    }
}
