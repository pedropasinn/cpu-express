//! O diário de viagem: o que aconteceu no dia, os carimbos das paradas e o passaporte das ferrovias.
use crate::atlas;
use crate::epoca::Epoca;
use crate::linha::{self, Estacao, Regiao};
use crate::mundo::{Dia, Mundo, Passagem};
use crate::ui::{BILHETE, data_extenso};
use cpu_express::canvas::{Canvas, LINE_H, clip_text, width, wrap};
use cpu_express::rng::hash;
use cpu_express::sprites::natural;
use cpu_express::theme::{Rgb, mix};

const PAPEL: Rgb = 0xfaf4e2;
/// Tinta do carimbo de cada região: verde, azul e vermelho.
const TINTAS: [Rgb; 3] = [0x2f7a56, 0x35609c, 0xb0402f];
/// Carimbos por folha do diário.
pub const POR_FOLHA: usize = 12;

fn relogio(h: f32) -> String {
    format!("{}h{:02}", h as i32, (h.fract() * 60.0) as i32)
}

pub fn folhas(d: &Dia) -> usize {
    d.paradas.len().div_ceil(POR_FOLHA).max(1)
}

/// Um carimbo: o emblema da placa, o nome e a hora, numa tinta só, nunca bem alinhado.
fn carimbo(c: &mut Canvas, x: i32, y: i32, e: &Estacao, regiao: Regiao, p: &Passagem) {
    let r = hash(e.semente(), 9107);
    let (x, y) = (x + (r % 3) as i32 - 1, y + (r >> 5) as i32 % 5 - 2);
    let (w, h) = (66, 40);
    // Só a primeira visita leva tinta forte
    let tinta = mix(TINTAS[regiao as usize], PAPEL, if p.nova { 0.0 } else { 0.55 });
    let leve = mix(tinta, PAPEL, 0.55);
    let falha = |x: i32, y: i32| hash(i64::from(x) + r as i64 % 900, i64::from(y) + 311).is_multiple_of(9);
    let mut ponto = |x: i32, y: i32, c2: Rgb| c.set(x, y, if falha(x, y) { mix(c2, PAPEL, 0.6) } else { c2 });
    let redondo = (r >> 9).is_multiple_of(2);
    for k in 0..w {
        for (dy, t) in [(0, tinta), (2, leve), (h - 3, leve), (h - 1, tinta)] {
            let canto = if redondo { 4 } else { 1 };
            if k >= canto && k < w - canto {
                ponto(x + k, y + dy, t);
            }
        }
    }
    for k in 0..h {
        for (dx, t) in [(0, tinta), (2, leve), (w - 3, leve), (w - 1, tinta)] {
            let canto = if redondo { 4 } else { 1 };
            if k >= canto && k < h - canto {
                ponto(x + dx, y + k, t);
            }
        }
    }
    if redondo {
        for (a, b) in [(1, 3), (2, 2), (3, 1)] {
            for (px, py) in [(a, b), (w - 1 - a, b), (a, h - 1 - b), (w - 1 - a, h - 1 - b)] {
                ponto(x + px, y + py, tinta);
            }
        }
    }
    for (j, l) in e.placa.emblema.iter().enumerate() {
        for (i, ch) in l.bytes().enumerate() {
            if ch != b'.' {
                ponto(x + 7 + i as i32, y + 7 + j as i32, tinta);
            }
        }
    }
    let hora = if p.epoca == Epoca::Hoje { relogio(p.hora) } else { p.epoca.curto().into() };
    c.text(x + w - 7 - width(&hora), y + 8, &hora, tinta);
    let antigo = crate::placas::nome_antigo(e, p.epoca);
    let mudou = p.epoca != Epoca::Hoje && antigo != e.nome.to_uppercase();
    let nome = wrap(if mudou { &antigo } else { e.curto }, 10);
    let topo = if nome.len() > 1 { 20 } else { 25 };
    for (i, s) in nome.iter().take(2).enumerate() {
        c.text_center(x + w / 2, y + topo + i as i32 * 9, &clip_text(s, 10), tinta);
    }
}

/// Caderno aberto: à esquerda o dia, à direita os carimbos.
pub fn dia(c: &mut Canvas, x: i32, y: i32, d: &Dia, vista: Option<&Canvas>, lidas: usize, folha: usize) {
    let n = natural();
    let (w, h) = BILHETE;
    c.window(x, y, w, h, |c| {
        c.rect(0, 0, w, h, PAPEL);
        let meio = w / 2;
        for k in 0..7 {
            let s = mix(0xcdb98a, PAPEL, k as f32 / 7.0);
            c.rect(meio - k, 0, 1, h, s);
            c.rect(meio + k, 0, 1, h, s);
        }
        let largo = meio - 24;
        c.text(12, 10, &data_extenso(&d.data), n.ink);
        let mut yy = 24;
        if let Some(v) = vista {
            // O pedaço da vista em que a locomotiva aparece
            let (fw, fh) = (largo, 70);
            let dx = (v.w - fw - 40).max(0);
            for py in 0..fh {
                for px in 0..fw.min(v.w) {
                    let (sx, sy) = (px + dx, py + (v.h - fh).max(0));
                    if sx < v.w && sy < v.h {
                        c.set(12 + px, yy + py, v.px[(sy * v.w + sx) as usize] & 0xff_ffff);
                    }
                }
            }
            c.frame(12, yy, fw, fh, 0xd9c79a);
            yy += fh + 8;
        }
        // As notas mais recentes que couberem, de baixo para cima
        let fim = h - 22;
        let cols = ((largo - 38) / 6) as usize;
        let mut cabem = Vec::new();
        let mut sobra = fim - yy;
        for (i, q) in d.notas.iter().enumerate().rev() {
            let linhas = wrap(&q.texto, cols);
            let alto = linhas.len() as i32 * LINE_H + 3;
            if alto > sobra {
                break;
            }
            sobra -= alto;
            cabem.push((i, q, linhas));
        }
        if d.notas.is_empty() {
            c.paragraph(12, yy, largo, "Dia calmo: trilho, janela e paisagem.", n.brown);
        }
        for (i, q, linhas) in cabem.into_iter().rev() {
            let nova = i >= lidas;
            c.text(12, yy, &relogio(q.hora), if nova { TINTAS[2] } else { n.brown });
            for l in linhas {
                c.text(50, yy, &l, n.ink);
                yy += LINE_H;
            }
            yy += 3;
        }
        c.text(12, h - 15, &format!("{:.0} km, {} entregas", d.km, d.entregas), n.brown);

        let x0 = meio + 12;
        let novas = d.paradas.iter().filter(|p| p.nova).count();
        let s = match (d.paradas.len(), novas) {
            (0, _) => "Nenhuma parada ainda".to_string(),
            (1, _) => "1 parada".into(),
            (t, 0) => format!("{t} paradas"),
            (t, 1) => format!("{t} paradas, 1 nova"),
            (t, v) => format!("{t} paradas, {v} novas"),
        };
        c.text(x0, 10, &s, n.ink);
        let total = folhas(d);
        let folha = folha.min(total - 1);
        if total > 1 {
            c.text_right(w - 12, 10, &format!("{} de {total}", folha + 1), n.brown);
        }
        // A folha 0 é a mais recente
        let fim = d.paradas.len() - folha * POR_FOLHA;
        let ini = fim.saturating_sub(POR_FOLHA);
        for (k, p) in d.paradas[ini..fim].iter().enumerate() {
            let Some(l) = linha::achar(&p.linha) else { continue };
            let Some(e) = l.estacoes.get(p.pos) else { continue };
            carimbo(c, x0 + (k as i32 % 3) * 68, 27 + (k as i32 / 3) * 49, e, l.regiao, p);
        }
    });
}

/// Ferrovias na ordem do passaporte.
pub fn todas() -> Vec<&'static linha::Linha> {
    Regiao::TODAS.into_iter().flat_map(atlas::da_regiao).collect()
}

/// Cada ferrovia é uma casa que se enche conforme o trem para nela.
/// Devolve onde ficou cada casa, para o clique.
pub fn passaporte(c: &mut Canvas, x: i32, y: i32, m: &Mundo, cur: usize) -> Vec<(i32, i32, i32, i32)> {
    let n = natural();
    let (w, h) = BILHETE;
    let v = todas();
    let cur = cur.min(v.len() - 1);
    let mut zonas = Vec::new();
    c.window(x, y, w, h, |c| {
        c.rect(0, 0, w, h, PAPEL);
        c.frame(4, 4, w - 8, h - 8, 0xcdb98a);
        let paradas: usize = v.iter().map(|l| m.carimbos_em(l.id)).sum();
        let total: usize = v.iter().map(|l| l.n()).sum();
        let feitas = v.iter().filter(|l| m.voltas_em(l.id) > 0).count();
        c.text_big(14, 13, &format!("{feitas} de {} ferrovias", v.len()), n.ink, 2);
        c.text_right(w - 14, 17, &format!("{paradas} de {total} paradas"), n.brown);
        let (cw, ch, por) = (21, 16, 17);
        let (mut yy, mut i) = (40, 0);
        for r in Regiao::TODAS {
            let q = atlas::da_regiao(r);
            c.text(14, yy + 4, if r == Regiao::Eua { "EUA" } else { r.nome() }, TINTAS[r as usize]);
            for (k, l) in q.iter().enumerate() {
                let (zx, zy) = (62 + (k % por) as i32 * (cw + 1), yy + (k / por) as i32 * (ch + 1));
                let tem = m.carimbos_em(l.id) as i32;
                let tinta = TINTAS[r as usize];
                c.rect(zx, zy, cw, ch, 0xece0c2);
                let cheio = (ch - 2) * tem / l.n() as i32;
                c.rect(
                    zx + 1,
                    zy + ch - 1 - cheio.max(i32::from(tem > 0)),
                    cw - 2,
                    cheio.max(i32::from(tem > 0)),
                    mix(tinta, PAPEL, 0.45),
                );
                if m.voltas_em(l.id) > 0 {
                    c.rect(zx, zy, cw, ch, tinta);
                    c.text(zx + 8, zy + 4, "✓", PAPEL);
                }
                if l.id == m.linha {
                    // O trem está aqui
                    c.rect(zx + 5, zy + 6, 11, 5, n.red);
                    c.rect(zx + 12, zy + 4, 4, 7, n.red);
                    c.rect(zx + 6, zy + 11, 2, 1, n.ink);
                    c.rect(zx + 13, zy + 11, 2, 1, n.ink);
                }
                if i == cur {
                    c.frame(zx - 1, zy - 1, cw + 2, ch + 2, n.ink);
                }
                zonas.push((x + zx, y + zy, cw, ch));
                i += 1;
            }
            yy += (q.len().div_ceil(por) as i32) * (ch + 1) + 8;
        }
        let l = v[cur];
        let y0 = h - 60;
        c.rect(14, y0 - 6, w - 28, 1, 0xcdb98a);
        c.text(14, y0, l.nome, n.ink);
        let voltas = match m.voltas_em(l.id) {
            0 => String::new(),
            1 => "percorrida uma vez".into(),
            k => format!("percorrida {k} vezes"),
        };
        c.text_right(w - 14, y0, &voltas, n.brown);
        c.paragraph(14, y0 + 12, w - 28, l.rota, n.brown);
        let s = format!(
            "{} de {} paradas, {} de {} lembranças, {:.0} km",
            m.carimbos_em(l.id),
            l.n(),
            m.estante(l.id),
            l.n(),
            l.km()
        );
        c.text(14, y0 + 38, &s, n.ink);
        if let Some(v) = m.anos.get(l.id) {
            let tem: u32 = v.iter().map(|b| b.count_ones()).sum();
            c.text_right(w - 14, y0 + 38, &format!("{tem} de {} nos quatro anos", l.n() * 4), n.brown);
        }
    });
    zonas
}
