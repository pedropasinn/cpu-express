//! As paradas, as placas, os momentos raros e o som, sem abrir janela:
//! `cargo run --release --example vida -- pasta`
use cpu_express::canvas::Canvas;
use cpu_express::game::Key;
use ferrovia::ambiente::{Ambiente, Mesa, TAXA};
use ferrovia::disco::png;
use ferrovia::historias::Quem;
use ferrovia::jogo::{Aba, Jogo};
use ferrovia::momentos::MOMENTOS;
use ferrovia::mundo::Dia;
use ferrovia::trem::{Carro, Especie, Tipo};
use std::path::PathBuf;

fn novo(pos: usize, hora: f32) -> Jogo {
    let mut j = Jogo::novo(None, 3 + pos as u64);
    j.mundo.dia = Dia::novo("2026-12-22");
    j.mundo.moedas = 95;
    j.mundo.vagas = 5;
    j.mundo.trem = [Tipo::Tanque, Tipo::Dormitorio, Tipo::Restaurante, Tipo::Passageiros].map(Carro::novo).to_vec();
    j.mundo.pos = pos;
    j.cena.cpu = 0.3;
    j.cena.hora = hora;
    j
}

/// Chega de verdade à estação, para as ofertas serem as dela.
fn chega(pos: usize, hora: f32) -> Jogo {
    let mut j = novo(pos.saturating_sub(1), hora);
    if pos == 0 {
        j.mundo.pos = 1;
        j.mundo.desce = false;
    }
    j.mundo.parado = None;
    j.mundo.ofertas.clear();
    j.mundo.feito = j.mundo.trecho_km() - 0.02;
    j.cena.assentar(&j.mundo);
    j.abrir(true);
    for _ in 0..600 {
        j.avancar(0.05);
        if j.mundo.parado.is_some() {
            break;
        }
    }
    j
}

fn faixas(quadros: &[Canvas], arq: PathBuf) {
    let (w, h) = (quadros[0].w, quadros[0].h + 4);
    let mut c = Canvas::new(w, h * quadros.len() as i32);
    for (k, f) in quadros.iter().enumerate() {
        for y in 0..f.h {
            for x in 0..w {
                c.set(x, y + k as i32 * h, f.px[(y * w + x) as usize]);
            }
        }
    }
    png(&arq, &c, 2).unwrap();
}

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("pasta de saída"));
    let mut todas = Vec::new();
    for pos in 0..14 {
        let mut j = chega(pos, [10.0, 8.0, 15.0, 17.6, 21.0, 11.0, 18.3][pos % 7]);
        j.cena.movimento(Especie::Gente, 3, false, &j.mundo);
        j.cena.movimento(Especie::Caixas, 0, true, &j.mundo);
        for _ in 0..50 {
            j.avancar(0.05);
        }
        let mut f = Canvas::new(1280, 38);
        j.desenhar_faixa(&mut f);
        let mut recorte = Canvas::new(760, 38);
        for y in 0..38 {
            for x in 0..760 {
                recorte.set(x, y, f.px[(y * 1280 + x + 420) as usize]);
            }
        }
        todas.push(recorte);
    }
    faixas(&todas[..7], dir.join("paradas-a.png"));
    faixas(&todas[7..], dir.join("paradas-b.png"));

    let painel = |j: &mut Jogo, nome: &str| {
        let mut c = Canvas::new(480, 270);
        j.desenhar_painel(&mut c);
        png(&dir.join(format!("{nome}.png")), &c, 2).unwrap();
    };
    let mut j = chega(0, 10.0);
    painel(&mut j, "palco-carga");
    if let Some(k) = j.mundo.ofertas.iter().position(|l| l.quem.is_some()) {
        j.cursor.1 = k;
        painel(&mut j, "palco-pessoa");
    }
    let n = j.mundo.ofertas.len();
    j.cursor.1 = n;
    j.tecla(Key::Enter);
    painel(&mut j, "palco-conversa");
    j.cursor.1 = n + 1;
    painel(&mut j, "palco-banca");
    let mut j = chega(10, 18.3);
    j.cursor.1 = j.mundo.ofertas.len() + 2;
    painel(&mut j, "palco-sino");
    j.tecla(Key::Char(' '));
    j.mundo.reservas = vec![Quem::Teo];
    for _ in 0..200 {
        j.avancar(0.05);
    }
    painel(&mut j, "bordo");
    j.tecla(Key::Char('4'));
    j.tecla(Key::Down);
    j.tecla(Key::Down);
    painel(&mut j, "pessoas");
    j.aba = Aba::Bilhete;
    j.mundo.dia.vistos = vec![MOMENTOS[0], MOMENTOS[2]];
    painel(&mut j, "postal");

    // Os momentos raros, cada um onde ele acontece
    let mut raros = Vec::new();
    let lugar = |t| {
        let j = novo(t, 14.0);
        j.cena.aqui()
    };
    for m in MOMENTOS {
        let noite = (0..13).all(|t| !m.cabe(lugar(t), false));
        let Some(pos) = (0..13).find(|t| m.cabe(lugar(*t), noite)) else { continue };
        let mut j = novo(pos, if noite { 22.0 } else { 14.0 });
        j.mundo.parado = None;
        j.mundo.feito = 1.0;
        j.mundo.vel = 60.0;
        j.cena.assentar(&j.mundo);
        j.cena.momento = Some((m, 0.0));
        for _ in 0..140 {
            j.avancar(0.05);
        }
        let mut f = Canvas::new(1280, 38);
        j.desenhar_faixa(&mut f);
        raros.push(f);
    }
    let mut j = novo(4, 15.0);
    j.mundo.parado = None;
    j.mundo.feito = 1.0;
    j.mundo.vel = 60.0;
    j.cena.assentar(&j.mundo);
    j.cena.entrar_no_tunel(900.0);
    let mut dentro = 0;
    for _ in 0..900 {
        j.avancar(0.05);
        dentro += i32::from(j.cena.no_tunel());
        if dentro > 30 {
            break;
        }
    }
    let mut f = Canvas::new(1280, 38);
    j.desenhar_faixa(&mut f);
    raros.push(f);
    faixas(&raros, dir.join("raros.png"));

    // O som, medido em vez de tocado
    let base = Ambiente { volume: 0.8, vel: 60.0, vapor: 1.0, ..Ambiente::default() };
    for (nome, a) in [
        ("parado", Ambiente { vel: 0.0, mata: 1.0, ..base }),
        ("andando", base),
        ("subida", Ambiente { esforco: 1.0, vel: 40.0, ..base }),
        ("chuva", Ambiente { chuva: 1.2, ..base }),
        ("tunel", Ambiente { tunel: 1.0, ..base }),
        ("rio", Ambiente { agua: 1.0, ..base }),
        ("mar", Ambiente { mar: 1.0, ..base }),
        ("noite", Ambiente { noite: 1.0, mata: 1.0, vel: 0.0, ..base }),
    ] {
        let mut m = Mesa::nova(a);
        let v: Vec<f32> = (0..TAXA * 12).map(|_| m.amostra()).collect();
        let v = &v[TAXA * 4..];
        let rms = (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
        let pico = v.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let media = v.iter().sum::<f32>() / v.len() as f32;
        println!("{nome:8} rms {:6.1} dB  pico {:6.1} dB  média {media:.5}", 20.0 * rms.log10(), 20.0 * pico.log10());
        assert!(v.iter().all(|x| x.is_finite()));
        let cru: Vec<u8> = v.iter().flat_map(|x| ((x.tanh() * 0.8 * 32_767.0) as i16).to_le_bytes()).collect();
        std::fs::write(dir.join(format!("som-{nome}.raw")), cru).unwrap();
    }
}
