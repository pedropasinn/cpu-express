//! Imagens do README e da página: `cargo run --release --example vitrine -- pasta`
//! Os quadros da animação saem em RGB cru, prontos para o ffmpeg.
use cpu_express::canvas::Canvas;
use cpu_express::game::Key;
use ferrovia::cena::Vista;
use ferrovia::comboio;
use ferrovia::disco::png;
use ferrovia::figura::Pose;
use ferrovia::historias::Maquina;
use ferrovia::jogo::Jogo;
use ferrovia::mundo::Dia;
use ferrovia::placas;
use ferrovia::trem::{Carro, Tipo};
use std::io::Write;
use std::path::PathBuf;

fn jogo(pos: usize, feito: f32, hora: f32) -> Jogo {
    let mut j = Jogo::novo(None, 11);
    j.mundo.dia = Dia::novo("2026-12-22");
    j.mundo.trem = [Tipo::Cargueiro, Tipo::Dormitorio, Tipo::Restaurante, Tipo::Passageiros].map(Carro::novo).to_vec();
    j.mundo.pos = pos;
    j.mundo.parado = None;
    j.mundo.ofertas.clear();
    j.mundo.feito = feito;
    j.mundo.vel = 60.0;
    j.cena.cpu = 0.25;
    j.cena.hora = hora;
    j.cena.assentar(&j.mundo);
    j
}

fn cena(j: &Jogo, w: i32, h: i32, chao: i32) -> Canvas {
    let mut c = Canvas::new(w, h);
    let v = Vista { w, h, trilho: h - chao, painel: true, foco: None, esc: 1, placar: None };
    j.cena.desenhar(&mut c, &v, &j.mundo);
    c
}

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("pasta de saída"));
    let mut j = jogo(5, 1.2, 17.4);
    for _ in 0..120 {
        j.avancar(0.05);
    }
    png(&dir.join("capa.png"), &cena(&j, 480, 252, 40), 3).unwrap();

    let mut c = Canvas::new(32, 32);
    c.rect(0, 0, 32, 32, 0x8fc4cc);
    c.rect(0, 26, 32, 6, 0x4c7254);
    c.rect(0, 26, 32, 1, 0x20282c);
    comboio::retrato_maquina(&mut c, -66, 26, Maquina::default());
    png(&dir.join("icone.png"), &c, 4).unwrap();

    // O atlas, com o trem no Pantanal
    let mut j = Jogo::novo(None, 3);
    j.mundo.mudar_de_linha("noroeste");
    j.mundo.pos = 5;
    j.cena.assentar(&j.mundo);
    j.abrir(true);
    j.tecla(Key::Char('3'));
    j.tecla(Key::Enter);
    let mut c = Canvas::new(480, 270);
    j.desenhar_painel(&mut c);
    png(&dir.join("atlas.png"), &c, 2).unwrap();

    // Uma placa de cada ferrovia, em duas colunas
    let mut c = Canvas::new(284, 7 * 28 + 8);
    c.rect(0, 0, 284, 7 * 28 + 8, 0x14211f);
    for (i, l) in ferrovia::linha::linhas()
        .iter()
        .step_by(5)
        .chain(ferrovia::linha::linhas().iter().skip(3).step_by(5))
        .enumerate()
    {
        placas::no_papel(
            &mut c,
            14 + (i as i32 / 7) * 140,
            12 + (i as i32 % 7) * 28,
            &l.estacoes[l.n() / 2],
            ferrovia::epoca::Epoca::Hoje,
        );
    }
    png(&dir.join("placas.png"), &c, 3).unwrap();

    // Moradores de várias linhas, lado a lado
    let mut c = Canvas::new(480, 126);
    c.rect(0, 0, 480, 126, 0xb8aa8c);
    for f in 0..2 {
        c.rect(0, 56 + f * 63, 480, 7, 0x8a7a60);
        c.rect(0, 56 + f * 63, 480, 1, 0xe8dcc0);
    }
    let gente: Vec<_> = ferrovia::linha::linhas().iter().flat_map(|l| &l.estacoes).collect();
    for k in 0..24 {
        let quem = gente[k * 15 % gente.len()].parada.quem;
        quem.inteira(&mut c, 19 + k as i32 % 12 * 40, 58 + k as i32 / 12 * 63, Pose::Parado, 1.0 + k as f32);
    }
    png(&dir.join("pessoas.png"), &c, 3).unwrap();

    // A faixa, um dia inteiro em doze segundos
    let mut f = std::fs::File::create(dir.join("faixa.rgb")).unwrap();
    let mut j = jogo(8, 0.6, 5.0);
    for k in 0..240 {
        j.cena.hora = 5.0 + 17.0 * k as f32 / 240.0;
        for _ in 0..3 {
            j.avancar(1.0 / 60.0);
        }
        let mut c = Canvas::new(480, 48);
        j.desenhar_faixa(&mut c);
        let b: Vec<u8> = c.px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
        f.write_all(&b).unwrap();
    }
}
