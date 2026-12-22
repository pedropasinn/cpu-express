//! Cada vista, no painel e na faixa: `cargo run --release --example vistas -- pasta [mes] [hora] [linha]`
use cpu_express::canvas::Canvas;
use ferrovia::disco::png;
use ferrovia::jogo::Jogo;
use ferrovia::linha::linhas;
use ferrovia::mundo::Dia;
use ferrovia::vista::Vista;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(&a[1]);
    let mes = a.get(2).map_or("12", |s| s.as_str());
    let hora: f32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(10.0);
    let so = a.get(4);
    // Um exemplo de cada vista nova, ou todos os trechos de uma linha.
    let mut v: Vec<(&str, usize, Vista)> = Vec::new();
    for l in linhas() {
        for i in 0..l.n() - 1 {
            let novo = !v.iter().any(|x| x.2 == l.vista(i)) && l.vista(i) >= Vista::Praia;
            if so.map_or(novo, |s| l.id == s) {
                v.push((l.id, i, l.vista(i)));
            }
        }
    }
    let n = v.len() as i32;
    let mut altos = Canvas::new(484 * 2, (n + 1) / 2 * 118);
    let mut faixas = Canvas::new(960, n * 50);
    for (k, (id, i, vista)) in v.into_iter().enumerate() {
        let k = k as i32;
        let mut j = Jogo::novo(None, 3);
        j.mundo.dia = Dia::novo(&format!("2026-{mes}-{:02}", 2 + k % 20));
        j.mundo.mudar_de_linha(id);
        j.mundo.pos = i;
        j.mundo.parado = None;
        j.mundo.feito = j.mundo.trecho_km() * 0.2;
        j.mundo.vel = 60.0;
        j.cena.hora = hora;
        j.cena.assentar(&j.mundo);
        for _ in 0..400 {
            j.cena.passo(0.05, &j.mundo);
        }
        let nome = format!("{} {} {i}", vista.nome(), id);
        let mut c = Canvas::new(480, 270);
        j.desenhar_painel(&mut c);
        for y in 0..104 {
            for x in 0..480 {
                altos.set(k % 2 * 484 + x, k / 2 * 118 + 11 + y, c.px[((y + 14) * 480 + x) as usize]);
            }
        }
        altos.text(k % 2 * 484 + 2, k / 2 * 118 + 1, &nome, 0xffffff);
        let mut f = Canvas::new(960, 38);
        j.desenhar_faixa(&mut f);
        for y in 0..38 {
            for x in 0..960 {
                faixas.set(x, k * 50 + 10 + y, f.px[(y * 960 + x) as usize]);
            }
        }
        faixas.text(2, k * 50 + 1, &nome, 0xffffff);
    }
    png(&dir.join("vistas.png"), &altos, 2).unwrap();
    png(&dir.join("vistas-faixa.png"), &faixas, 2).unwrap();
}
