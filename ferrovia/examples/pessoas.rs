//! Todas as pessoas do jogo, para conferir de olho: `cargo run --release --example pessoas -- pasta`
use cpu_express::canvas::Canvas;
use ferrovia::disco::png;
use ferrovia::figura::{Figura, Pose};
use ferrovia::linha::{Regiao, linhas};

fn folha(v: &[(String, Figura)], arq: std::path::PathBuf) {
    let col = 16;
    let mut c = Canvas::new(col * 56, (v.len() as i32 + col - 1) / col * 66);
    c.rect(0, 0, c.w, c.h, 0xb8aa8c);
    for (k, (nome, f)) in v.iter().enumerate() {
        let (x, y) = (k as i32 % col * 56, k as i32 / col * 66);
        let pose = [Pose::Parado, Pose::Fala, Pose::Parado, Pose::Acena][k % 4];
        f.inteira(&mut c, x + 24, y + 54, pose, k as f32 * 0.37 + 1.0);
        c.text(x + 2, y + 56, &nome.chars().take(9).collect::<String>(), 0x22303a);
    }
    png(&arq, &c, 2).unwrap();
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("pasta de saída"));
    for r in Regiao::TODAS {
        let v: Vec<_> = (linhas().iter().filter(|l| l.regiao == r).flat_map(|l| &l.estacoes))
            .map(|e| (e.parada.morador.split(", ").last().unwrap_or("").to_string(), e.parada.quem))
            .collect();
        for (i, parte) in v.chunks(112).enumerate() {
            folha(parte, dir.join(format!("gente-{}-{i}.png", r as usize)));
        }
    }
    let v: Vec<_> = (0..112).map(|k| (k.to_string(), Figura::qualquer(k))).collect();
    folha(&v, dir.join("gente-qualquer.png"));
}
