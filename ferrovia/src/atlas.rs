//! O mapa das ferrovias: contornos reais, com cada linha no seu lugar.
use crate::linha::{Linha, Regiao, linhas};
use cpu_express::canvas::Canvas;
use cpu_express::theme::{Rgb, mix};
use std::sync::OnceLock;

type Ponto = (f32, f32);

struct Contorno {
    /// Oeste, sul, leste e norte.
    caixa: [f32; 4],
    terra: Vec<Vec<Ponto>>,
    vizinhos: Vec<Vec<Ponto>>,
    divisas: Vec<Vec<Ponto>>,
    lagos: Vec<Vec<Ponto>>,
}

fn contornos() -> &'static [Contorno; 4] {
    static C: OnceLock<[Contorno; 4]> = OnceLock::new();
    C.get_or_init(|| {
        let mut v: Vec<Contorno> = Vec::new();
        for l in include_str!("../dados/contornos.txt").lines().filter(|l| !l.starts_with('#')) {
            let (tipo, resto) = l.split_once(' ').unwrap_or((l, ""));
            if tipo.starts_with('@') {
                let n: Vec<f32> = resto.split(' ').filter_map(|x| x.parse().ok()).collect();
                let caixa = n.try_into().unwrap_or([0.0, 0.0, 1.0, 1.0]);
                v.push(Contorno {
                    caixa,
                    terra: Vec::new(),
                    vizinhos: Vec::new(),
                    divisas: Vec::new(),
                    lagos: Vec::new(),
                });
                continue;
            }
            let p = resto.split(' ').filter_map(|p| p.split_once(','));
            let p: Vec<Ponto> = p.filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).collect();
            if let Some(c) = v.last_mut() {
                match tipo {
                    "t" => c.terra.push(p),
                    "v" => c.vizinhos.push(p),
                    "l" => c.lagos.push(p),
                    _ => c.divisas.push(p),
                }
            }
        }
        v.try_into().unwrap_or_else(|_| panic!("contornos: faltam regiões"))
    })
}

pub fn da_regiao(r: Regiao) -> Vec<&'static Linha> {
    linhas().iter().filter(|l| l.regiao == r).collect()
}

/// Leva longitude e latitude para o quadro `w`×`h`, sem deformar o meio do mapa.
struct Projecao {
    x0: f32,
    y0: f32,
    kx: f32,
    ky: f32,
}

impl Projecao {
    fn nova([o, s, l, n]: [f32; 4], w: i32, h: i32) -> Self {
        let aperta = ((s + n) / 2.0).to_radians().cos();
        let k = (w as f32 / ((l - o) * aperta)).min(h as f32 / (n - s));
        let (kx, ky) = (k * aperta, k);
        Self { x0: (w as f32 - (l - o) * kx) / 2.0 - o * kx, y0: (h as f32 - (n - s) * ky) / 2.0 + n * ky, kx, ky }
    }
    fn em(&self, (lon, lat): Ponto) -> (i32, i32) {
        ((self.x0 + lon * self.kx).round() as i32, (self.y0 - lat * self.ky).round() as i32)
    }
}

fn preenche(c: &mut Canvas, p: &[(i32, i32)], h: i32, cor: Rgb) {
    for y in 0..h {
        let meio = y as f32 + 0.5;
        let mut xs: Vec<f32> = (0..p.len())
            .filter_map(|i| {
                let ((ax, ay), (bx, by)) = (p[i], p[(i + 1) % p.len()]);
                let (ax, ay, bx, by) = (ax as f32, ay as f32, bx as f32, by as f32);
                ((ay <= meio) != (by <= meio)).then(|| ax + (meio - ay) / (by - ay) * (bx - ax))
            })
            .collect();
        xs.sort_by(f32::total_cmp);
        for [a, b] in xs.as_chunks::<2>().0 {
            let (a, b) = (a.round() as i32, b.round() as i32);
            c.rect(a, y, (b - a).max(1), 1, cor);
        }
    }
}

fn traco(
    c: &mut Canvas,
    (mut x, mut y): (i32, i32),
    (bx, by): (i32, i32),
    mut pinta: impl FnMut(&mut Canvas, i32, i32),
) {
    let (dx, dy) = ((bx - x).abs(), -(by - y).abs());
    let (sx, sy) = ((bx - x).signum(), (by - y).signum());
    let mut e = dx + dy;
    loop {
        pinta(c, x, y);
        if (x, y) == (bx, by) {
            return;
        }
        let d = e * 2;
        if d >= dy {
            e += dy;
            x += sx;
        }
        if d <= dx {
            e += dx;
            y += sy;
        }
    }
}

/// O Alasca fica longe demais: vai num quadro à parte, como nos mapas de escola.
fn no_alasca(lat: f32, r: Regiao) -> bool {
    r == Regiao::Eua && lat > 54.0
}

/// Desenha a região. `trem` é onde o trem está, se a linha dele é desta região.
pub fn mapa(c: &mut Canvas, w: i32, h: i32, r: Regiao, acesa: &str, trem: Option<(f32, f32)>, tempo: f32) {
    let (longe, perto): (Vec<_>, Vec<_>) = da_regiao(r).into_iter().partition(|l| no_alasca(l.estacoes[0].lat, r));
    let la = trem.filter(|p| no_alasca(p.1, r));
    quadro(c, (w, h), &contornos()[r as usize], &perto, acesa, trem.filter(|_| la.is_none()), tempo);
    if longe.is_empty() {
        return;
    }
    let (lw, lh) = (82, 58);
    let y = h - lh - 32;
    c.rect(3, y - 1, lw + 2, lh + 2, 0x6e5a40);
    c.window(4, y, lw, lh, |c| quadro(c, (lw, lh), &contornos()[3], &longe, acesa, la, tempo));
}

fn quadro(
    c: &mut Canvas,
    (w, h): (i32, i32),
    k: &Contorno,
    linhas: &[&Linha],
    acesa: &str,
    trem: Option<Ponto>,
    tempo: f32,
) {
    const MAR: Rgb = 0x9cc4cc;
    let pr = Projecao::nova(k.caixa, w, h);
    c.rect(0, 0, w, h, MAR);
    for y in (3..h).step_by(9) {
        for x in ((y * 7 % 23)..w).step_by(23) {
            c.rect(x, y, 4, 1, 0xaed0d6);
        }
    }
    let em = |v: &[Ponto]| v.iter().map(|p| pr.em(*p)).collect::<Vec<_>>();
    for (lista, cor) in [(&k.vizinhos, 0xc9cbb4), (&k.terra, 0xe9dfbf)] {
        for p in lista {
            let p = em(p);
            let sombra: Vec<_> = p.iter().map(|(x, y)| (x + 1, y + 2)).collect();
            preenche(c, &sombra, h, 0x7fa9b2);
        }
        for p in lista {
            let p = em(p);
            preenche(c, &p, h, cor);
            for i in 0..p.len() {
                traco(c, p[i], p[(i + 1) % p.len()], |c, x, y| c.set(x, y, mix(cor, 0x6e5a40, 0.45)));
            }
        }
    }
    for p in &k.divisas {
        for q in em(p).windows(2) {
            traco(c, q[0], q[1], |c, x, y| c.set(x, y, 0xd2c39c));
        }
    }
    for p in &k.lagos {
        let p = em(p);
        preenche(c, &p, h, MAR);
        for i in 0..p.len() {
            traco(c, p[i], p[(i + 1) % p.len()], |c, x, y| c.set(x, y, 0x84aeb8));
        }
    }
    for l in linhas.iter().filter(|l| l.id != acesa).chain(linhas.iter().filter(|l| l.id == acesa)) {
        let viva = l.id == acesa;
        let p: Vec<_> = l.estacoes.iter().map(|e| pr.em((e.lon, e.lat))).collect();
        let mut n = 0;
        for q in p.windows(2) {
            traco(c, q[0], q[1], |c, x, y| {
                n += 1;
                if viva {
                    c.rect(x - 1, y - 1, 3, 3, 0x5a2c24);
                } else if n % 3 != 0 {
                    c.set(x, y, 0x8a6a50);
                }
            });
        }
        if viva {
            for q in p.windows(2) {
                traco(c, q[0], q[1], |c, x, y| c.set(x, y, 0xe8583c));
            }
            for (x, y) in &p {
                c.rect(x - 1, y - 1, 3, 3, 0x3a2420);
                c.set(*x, *y, 0xfff4d0);
            }
        } else {
            for (x, y) in [p[0], p[p.len() - 1]] {
                c.rect(x - 1, y - 1, 2, 2, 0x5a4434);
            }
        }
    }
    if let Some(p) = trem {
        let (x, y) = pr.em(p);
        let pula = i32::from((tempo * 3.0).sin() > 0.0);
        c.rect(x - 4, y - 9 - pula, 9, 7, 0x2a2024);
        c.rect(x - 3, y - 8 - pula, 7, 5, 0xd83a2c);
        c.rect(x - 2, y - 7 - pula, 2, 2, 0xfff4d0);
        c.rect(x + 1, y - 7 - pula, 2, 2, 0xfff4d0);
        c.set(x, y - 2 - pula, 0x2a2024);
    }
}
