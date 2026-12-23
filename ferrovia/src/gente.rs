//! Quem viaja junto, o que espera na plataforma e quem aparece na janela do vagão.
use crate::epoca::Epoca;
use crate::figura::{Baixo, Chapeu, Corte, Figura, Objeto, Pose, Roupa, Traje};
use crate::historias::Quem;
use crate::paisagem::Tela;
use crate::trem::{Especie, Lote};
use cpu_express::canvas::Canvas;
use cpu_express::rng::hash;
use cpu_express::theme::{Rgb, mix};

const TINTA: Rgb = 0x263738;

/// Meio corpo numa janela só para a pessoa. `x`,`y` é o canto de um vidro de 11×8.
pub fn busto(p: &mut Tela, x: i32, y: i32, q: Quem, t: f32) {
    let Figura { roupa, pele, cabelo, .. } = Figura::de(q);
    let vidro = if p.escuro() { 0xffd98a } else { 0xbfe0e2 };
    p.r(x - 1, y - 1, 13, 10, 0xf5e6c0);
    let mut acende = |x0: i32, y0: i32, w: i32, h: i32, c: Rgb| {
        for yy in y0..y0 + h {
            for xx in x0..x0 + w {
                p.cru(x + xx, y + yy, c);
            }
        }
    };
    acende(0, 0, 11, 8, vidro);
    // Olha para fora, e de tempos em tempos muda de lado
    let vira = i32::from((t * 0.23 + q as i32 as f32).sin() > 0.2);
    acende(3, 1, 5, 5, pele);
    acende(3, 0, 5, 2, cabelo);
    acende(if vira == 1 { 3 } else { 7 }, 1, 1, 3, cabelo);
    acende(4 + vira, 3, 1, 1, TINTA);
    acende(6 + vira, 3, 1, 1, TINTA);
    acende(2, 6, 7, 2, roupa);
    match q {
        Quem::Cida => acende(9, 5, 2, 3, 0xd9b04c),
        Quem::Anselmo => {
            acende(2, 0, 7, 1, 0x2f4c7c);
            acende(4, 5, 3, 1, cabelo);
        }
        Quem::Teo => {
            acende(9, 0, 1, 5, 0x5a3424);
            acende(8, 5, 3, 3, 0xb0603c);
        }
        Quem::Lia => acende(1, 0, 9, 1, 0xf2c94e),
        Quem::Nono => acende(0, 5, 5, 3, 0xfaf4e2),
    }
}

// ---- plataforma do painel, em blocos de 2×2 ---------------------------------

struct Bloco<'a> {
    c: &'a mut Canvas,
    x: i32,
    y: i32,
}

impl Bloco<'_> {
    /// `alto` conta para cima a partir do chão.
    fn r(&mut self, x: i32, alto: i32, w: i32, h: i32, c: Rgb) {
        self.c.rect(self.x + x * 2, self.y - alto * 2, w * 2, h * 2, c);
    }
    /// Um pixel de cada vez, na mesma posição de um bloco.
    fn f(&mut self, x: i32, alto: i32, w: i32, h: i32, c: Rgb) {
        self.c.rect(self.x + x, self.y - alto, w, h, c);
    }
    fn barril(&mut self, x: i32, y: i32, c: Rgb) {
        let (x, y) = (x * 2, y * 2);
        for k in 0..19 {
            // Bojo no meio, aduelas e a luz da esquerda
            let m = [1, 1, 0, 0][(k.min(18 - k) / 2).min(3) as usize];
            self.f(x + m, y + 19 - k, 15 - 2 * m, 1, c);
            self.f(x + m, y + 19 - k, 1, 1, mix(c, TINTA, 0.55));
            self.f(x + m + 1, y + 19 - k, 2, 1, mix(c, 0xffffff, 0.32));
            self.f(x + 11 - m, y + 19 - k, 3, 1, mix(c, TINTA, 0.28));
            self.f(x + 14 - m, y + 19 - k, 1, 1, mix(c, TINTA, 0.6));
            for a in [5, 9] {
                self.f(x + a, y + 19 - k, 1, 1, mix(c, TINTA, 0.14));
            }
        }
        for k in [16, 5] {
            self.f(x + 1, y + k, 13, 2, mix(c, TINTA, 0.55));
            self.f(x + 2, y + k, 3, 1, 0xb8c0c0);
        }
        self.f(x + 1, y + 20, 13, 1, mix(c, TINTA, 0.55));
        self.f(x + 2, y + 19, 11, 1, mix(c, 0xffffff, 0.45));
        self.f(x + 1, y + 1, 13, 1, mix(c, TINTA, 0.6));
    }
    fn caixa(&mut self, x: i32, y: i32, topo: Option<Rgb>) {
        let (x, y) = (x * 2, y * 2);
        let (c, e) = (0xc8945c, 0x7c5436);
        self.f(x, y + 15, 19, 15, e);
        for k in 0..3 {
            self.f(x + 1, y + 14 - k * 5, 17, 4, c);
            self.f(x + 1, y + 14 - k * 5, 17, 1, 0xe4b880);
            self.f(x + 4 + k * 3, y + 12 - k * 5, 5, 1, 0xb07c48);
        }
        for dx in [1, 15] {
            self.f(x + dx, y + 14, 3, 13, 0xd8a870);
            self.f(x + dx + 2, y + 14, 1, 13, 0xa8764a);
            for k in [13, 8, 3] {
                self.f(x + dx + 1, y + k, 1, 1, 0x4a4a50);
            }
        }
        if let Some(t) = topo {
            for k in 0..5 {
                let a = 16 + k % 2;
                self.f(x + 2 + k * 3, y + a + 2, 4, 4, mix(t, TINTA, 0.35));
                self.f(x + 2 + k * 3, y + a + 2, 3, 3, t);
                self.f(x + 2 + k * 3, y + a + 2, 1, 1, mix(t, 0xffffff, 0.55));
            }
        }
    }
    fn saco(&mut self, x: i32, y: i32, c: Rgb) {
        let (x, y) = (x * 2, y * 2);
        let e = mix(c, TINTA, 0.5);
        for (k, m) in [5, 4, 5, 3, 2, 1, 1, 0, 0, 0, 0, 0, 1].into_iter().enumerate() {
            let a = y + 15 - k as i32;
            self.f(x + m, a, 17 - 2 * m, 1, c);
            self.f(x + m, a, 1, 1, e);
            self.f(x + m + 1, a, 1, 1, mix(c, 0xffffff, 0.45));
            self.f(x + 14 - m, a, 2, 1, mix(c, TINTA, 0.22));
            self.f(x + 16 - m, a, 1, 1, e);
        }
        self.f(x + 5, y + 14, 7, 1, 0xc4573f);
        self.f(x + 1, y + 2, 15, 1, e);
        self.f(x + 5, y + 9, 1, 4, mix(c, TINTA, 0.18));
        self.f(x + 9, y + 8, 4, 3, mix(c, TINTA, 0.16));
    }
}

/// Gente que viaja junta se veste de acordo.
fn do_grupo(nome: &str, k: i32, s: i64) -> Figura {
    let mut f = Figura::qualquer(s * 13 + i64::from(k));
    let h = hash(s + i64::from(k), 811);
    let t = &mut f.traje;
    let sorteia = |v: &[&'static str]| v[(h >> 7) as usize % v.len()];
    let mut veste = |s: &str, objeto: Objeto| {
        let novo = Traje::ler(&format!("{} {s} nada", ["curto", "longo", "cacheado", "rabo"][(h >> 12) as usize % 4]));
        if let Some(n) = novo {
            (t.roupa, t.baixo, t.chapeu, t.objeto) = (n.roupa, n.baixo, n.chapeu, objeto);
            t.mais.cachecol = false;
        }
    };
    let par = |v: [Objeto; 3]| v[(k as usize + s.unsigned_abs() as usize) % 3];
    use Objeto as O;
    match nome {
        "estudantes" => {
            veste(
                sorteia(&["sueter calca nada", "camiseta bermuda bone", "camisa saia nada"]),
                par([O::Livro, O::Sacola, O::Livro]),
            );
            f.roupa = [0x3f66a0, 0xc4573f, 0x4f8a72][k as usize % 3];
        }
        "um time de futsal" => {
            veste("listrada bermuda nada", if k == 0 { O::Bola } else { O::Nada });
            f.roupa = 0x3f66a0;
        }
        "um coral" => {
            veste("uniforme saialonga nada", O::Livro);
            t.mais.crianca = false;
            t.roupa = Roupa::Sueter;
            f.roupa = 0x9c3f50;
        }
        "ferroviários de folga" => {
            veste(
                sorteia(&["uniforme calca quepe", "jardineira botas bone", "colete calca quepe"]),
                par([O::Lanterna, O::Mala, O::Jornal]),
            );
            t.mais.crianca = false;
            f.roupa = 0x4c6a94;
        }
        "vigias" => {
            veste("uniforme calca quepe", par([O::Lanterna, O::Xicara, O::Lanterna]));
            t.mais.crianca = false;
            f.roupa = 0x46567c;
        }
        "enfermeiras do plantão" => {
            veste(sorteia(&["jaleco saia nada", "jaleco calca nada"]), par([O::Xicara, O::Sacola, O::Nada]));
            t.corte = [Corte::Coque, Corte::Rabo, Corte::Chanel, Corte::Cacheado][k as usize % 4];
            (t.mais.crianca, t.mais.barba, t.mais.bigode) = (false, false, false);
            f.roupa = 0x7cb4b8;
        }
        "padeiros" => {
            veste("avental calca cozinheiro", par([O::Pao, O::Cesto, O::Pao]));
            t.mais.crianca = false;
            f.roupa = 0xf2ece0;
        }
        "músicos da noite" => {
            veste(
                sorteia(&["paleto calca feltro", "colete calca nada", "casaco calca boina"]),
                par([O::Violao, O::Sanfona, O::Mala]),
            );
            t.mais.crianca = false;
        }
        "uma excursão de avós" => {
            t.mais.idoso = true;
            t.mais.crianca = false;
            t.objeto = par([O::Bengala, O::Sacola, O::Flores]);
            f.cabelo = [0xe4dfd4, 0xc8c4bc, 0xf0ece4][k as usize % 3];
        }
        "famílias" => {
            t.mais.crianca = k % 3 == 2;
            t.mais.alto = k == 0;
            t.objeto = [O::Mala, O::Cesto, O::Bola, O::Sacola][k as usize % 4];
        }
        "recém-casados" => {
            (t.mais.crianca, t.mais.idoso, t.mais.cachecol) = (false, false, false);
            t.chapeu = Chapeu::Nada;
            if k % 2 == 0 {
                (t.corte, t.roupa, t.baixo, t.objeto) = (Corte::Coque, Roupa::Vestido, Baixo::SaiaLonga, O::Flores);
                (t.mais.barba, t.mais.bigode, t.mais.brinco) = (false, false, true);
                f.roupa = 0xf8f4ec;
            } else {
                (t.corte, t.roupa, t.baixo, t.objeto) = (Corte::Repartido, Roupa::Paleto, Baixo::Calca, O::Mala);
                f.roupa = 0x3a4658;
            }
        }
        "turistas" | "fotógrafos" => {
            veste(
                sorteia(&["camiseta bermuda palha", "camisa bermuda bone", "listrada saia palha"]),
                par([O::Camera, O::Mapa, O::Camera]),
            );
            if nome == "fotógrafos" {
                t.objeto = O::Camera;
            }
        }
        "observadores de aves" => {
            veste(sorteia(&["colete botas palha", "xadrez botas feltro", "casaco calca bone"]), O::Binoculo);
            f.roupa = [0x6b8a54, 0x8a7a4c, 0x4f7a72][k as usize % 3];
        }
        "trilheiros" => {
            veste(
                sorteia(&["xadrez botas gorro", "casaco bermuda bone", "camiseta botas nada"]),
                par([O::Bengala, O::Sacola, O::Bengala]),
            );
        }
        "feirantes" => {
            veste(sorteia(&["avental calca palha", "avental saia lenco", "xadrez botas palha"]), O::Cesto);
            t.mais.crianca = false;
        }
        _ => {}
    }
    if matches!(t.baixo, Baixo::Saia | Baixo::SaiaLonga) {
        (t.mais.barba, t.mais.bigode, t.mais.cavanhaque) = (false, false, false);
        if matches!(t.corte, Corte::Curto | Corte::Careca | Corte::Espetado) {
            t.corte = Corte::Ondulado;
        }
    }
    f
}

/// O grupo ou a carga de uma oferta, de pé na plataforma. `x` é o centro da vaga de largura `w`.
pub fn grupo(c: &mut Canvas, x: i32, base: i32, w: i32, l: &Lote, t: f32, ano: Epoca) {
    let nome = l.nome.as_str();
    let s = nome.bytes().fold(7i64, |a, b| a * 31 + i64::from(b)) + l.destino as i64;
    if l.especie.gente() {
        let cabem = ((w - 6) / 22).clamp(1, 4);
        let n = if nome == "recém-casados" { 2 } else { (l.quantos as i32 / 5).clamp(2, 4) }.min(cabem);
        let passo = (w - 24) / n.max(2);
        let passo = passo.min(27);
        for k in 0..n {
            let meio = x - (n - 1) * passo / 2 + k * passo - 2;
            let f = do_grupo(nome, k, s);
            // Noiva, padeiro e enfermeira se vestem do mesmo jeito em qualquer ano.
            let oficio = matches!(nome, "recém-casados" | "padeiros" | "enfermeiras do plantão" | "um coral");
            let f = if oficio { f } else { f.na_epoca(ano) };
            f.inteira(c, meio, base - (k & 1), Pose::Parado, t + k as f32 * 1.3);
        }
        return;
    }
    let mut b = Bloco { c, x: x - 22, y: base };
    match (l.especie, nome) {
        (Especie::Liquido, _) => {
            let cor = match nome {
                "leite" => 0xd4d8d4,
                "querosene" => 0xc4573f,
                "cachaça de Morretes" => 0xa8703c,
                _ => 0x5c9cc0,
            };
            b.barril(0, 0, cor);
            b.barril(8, 0, cor);
            b.barril(16, 0, cor);
            b.barril(4, 10, cor);
        }
        (Especie::Granel, _) => {
            let cor = match nome {
                "carvão" => 0x3c3c42,
                "sal" => 0xf0eee6,
                "milho" => 0xe8b83c,
                "areia" => 0xd9c08a,
                _ => 0x9a958a,
            };
            // Monte com encosta em sombra e grãos soltos
            for k in 0..24 {
                let m = 23 - k + (24 - k) / 6 - i32::from(k > 20);
                let h = (hash(i64::from(k), 53) % 3) as i32;
                let (e, w) = (22 - m + h / 2, 2 * m + 1 - h);
                b.f(e, k + 1, w, 1, cor);
                b.f(e, k + 1, (w / 6).max(1), 1, mix(cor, 0xffffff, 0.35));
                b.f(e + w * 6 / 10, k + 1, w - w * 6 / 10, 1, mix(cor, TINTA, 0.16));
                b.f(e + w - 1, k + 1, 1, 1, mix(cor, TINTA, 0.4));
            }
            for i in 0..44 {
                let h = hash(i, 71);
                let alto = 2 + (h % 18) as i32;
                let dx = (h >> 8) as i32 % (2 * (20 - alto) + 5) - (20 - alto) - 2;
                let c = if h >> 20 & 1 == 0 { mix(cor, TINTA, 0.28) } else { mix(cor, 0xffffff, 0.4) };
                b.f(22 + dx, alto, 1 + (h >> 24 & 1) as i32, 1, c);
            }
        }
        (Especie::Malote, "jornais" | "revistas") => {
            for k in 0..5 {
                b.r(1 + k % 2, 2 + k * 3, 9, 2, 0xf4efe2);
                b.r(12 - k % 2, 2 + k * 3, 9, 2, 0xe4dcc8);
                b.r(5, 2 + k * 3, 1, 2, 0xc4573f);
                b.r(16, 2 + k * 3, 1, 2, 0xc4573f);
            }
        }
        (Especie::Malote, _) => {
            b.saco(0, 0, 0xe6d6ae);
            b.saco(9, 0, 0xd9c79a);
            b.saco(5, 7, 0xe6d6ae);
            b.r(15, 13, 7, 5, 0xfaf4e2);
            b.r(17, 12, 3, 1, 0xc4573f);
        }
        (_, "erva-mate" | "pinhão") => {
            let cor = if nome == "pinhão" { 0xb0764c } else { 0x7a9c5a };
            b.saco(0, 0, cor);
            b.saco(9, 0, cor);
            b.saco(14, 0, mix(cor, TINTA, 0.12));
            b.saco(5, 7, cor);
        }
        (_, "bicicletas") => {
            for (dx, cor) in [(0, 0xc4573f), (20, 0x3f7f8c)] {
                for rx in [dx + 5, dx + 20] {
                    for a in 0..32 {
                        let g = a as f32 * std::f32::consts::TAU / 32.0;
                        let (x, y) = ((g.cos() * 5.2).round() as i32, (g.sin() * 5.2).round() as i32);
                        b.f(rx + x, 7 + y, 1, 1, TINTA);
                    }
                    b.f(rx - 4, 7, 9, 1, 0x8a949a);
                    b.f(rx, 11, 1, 9, 0x8a949a);
                    b.f(rx, 7, 1, 1, 0xe8ecec);
                }
                let (x0, y0) = (b.x + dx, b.y);
                for ((ax, ay), (bx, by)) in [
                    ((5, 7), (9, 15)),
                    ((9, 15), (18, 15)),
                    ((9, 15), (12, 7)),
                    ((12, 7), (18, 15)),
                    ((5, 7), (12, 7)),
                    ((20, 7), (17, 18)),
                ] {
                    b.c.line(x0 + ax, y0 - ay, x0 + bx, y0 - by, cor);
                }
                b.f(dx + 6, 18, 6, 2, 0x4a342c);
                b.f(dx + 9, 17, 1, 2, 0x8a949a);
                b.f(dx + 16, 20, 5, 1, TINTA);
                b.f(dx + 20, 19, 1, 2, TINTA);
            }
        }
        (_, "cerâmica") => {
            for (dx, alto, cor) in [(0, 24, 0xb8674c), (16, 18, 0x4c7a94), (30, 26, 0xd9a86c)] {
                for k in 0..alto {
                    // Boca, gargalo, bojo e pé
                    let p = k * 100 / alto;
                    let m = match p {
                        0..=7 => 4,
                        8..=18 => 2,
                        19..=29 => 4,
                        30..=39 => 6,
                        40..=69 => 7,
                        70..=84 => 6,
                        85..=94 => 4,
                        _ => 5,
                    };
                    let faixa = matches!(p, 44..=49 | 60..=65);
                    let c = if faixa { 0xf4ecd6 } else { cor };
                    b.f(dx + 7 - m, alto - k, 2 * m + 1, 1, c);
                    b.f(dx + 7 - m, alto - k, 1, 1, mix(cor, TINTA, 0.5));
                    b.f(dx + 8 - m, alto - k, 2, 1, mix(c, 0xffffff, 0.35));
                    b.f(dx + 5 + m, alto - k, 2, 1, mix(c, TINTA, 0.25));
                    b.f(dx + 7 + m, alto - k, 1, 1, mix(cor, TINTA, 0.55));
                }
                for k in 0..4 {
                    b.f(dx + 2 + k * 3, alto * 47 / 100, 2, 2, mix(cor, 0xc4573f, 0.5));
                }
            }
        }
        _ => {
            let topo = match nome {
                "bananas" => Some(0xf0cc44),
                "livros usados" => Some(0xb0505c),
                "balas de banana" => Some(0xe89ab0),
                _ => None,
            };
            b.caixa(0, 0, None);
            b.caixa(10, 0, topo);
            b.caixa(4, 7, topo);
        }
    }
}

// ---- gente sem nome e carregadores, na escala da faixa ----------------------

/// Carregador de boné empurrando a carga num carrinho.
pub fn carrinho(p: &mut Tela, x: i32, base: i32, e: Especie, t: f32) {
    let mut quem = Figura::qualquer(e as i64 + 40);
    (quem.traje.chapeu, quem.traje.objeto, quem.traje.baixo) = (Chapeu::Bone, Objeto::Nada, Baixo::Calca);
    quem.traje.mais.crianca = false;
    quem.traje.roupa = Roupa::Jardineira;
    quem.roupa = 0x4c6a94;
    quem.mini(p, x - 2, base, Pose::Anda, t);
    p.r(x + 3, base - 6, 3, 1, 0x6d7a80);
    p.r(x + 5, base - 2, 10, 1, 0x6d7a80);
    p.r(x + 6, base - 1, 2, 1, TINTA);
    p.r(x + 12, base - 1, 2, 1, TINTA);
    match e {
        Especie::Liquido => {
            for k in [0, 4] {
                p.r(x + 6 + k, base - 8, 4, 6, 0x5c8cac);
                p.r(x + 6 + k, base - 6, 4, 1, 0xd4d8d4);
            }
        }
        Especie::Malote => {
            for (dx, dy) in [(0, 0), (4, 0), (2, 3)] {
                p.r(x + 6 + dx, base - 5 - dy, 4, 3, 0xe6d6ae);
                p.r(x + 7 + dx, base - 5 - dy, 1, 1, 0xc4573f);
            }
        }
        Especie::Granel => {
            for k in 0..4 {
                p.r(x + 5 + k, base - 3 - k, 10 - k * 2, 1, if k % 2 == 0 { 0x9a8a74 } else { 0x7c6e5c });
            }
        }
        _ => {
            for (dx, dy) in [(0, 0), (5, 0), (2, 4)] {
                p.r(x + 5 + dx, base - 6 - dy, 4, 4, 0xc8945c);
                p.r(x + 5 + dx, base - 6 - dy, 4, 1, 0xe8bc84);
            }
        }
    }
}

/// A banca de lembranças: toldo listrado e mercadoria na cor da cidade.
pub fn banca(c: &mut Canvas, x: i32, base: i32, (toldo, mercadoria): (Rgb, Rgb), vazia: bool) {
    let mut b = Bloco { c, x, y: base };
    for dx in [2, 40] {
        b.f(dx, 37, 2, 37, 0x7a5644);
        b.f(dx, 37, 1, 37, 0xa87a56);
    }
    // Sombra debaixo do toldo e prateleira do fundo
    b.f(4, 34, 36, 3, 0x8c7c64);
    b.f(4, 25, 36, 1, 0x8a6044);
    for k in 0..6 {
        let h = 3 + k * 5 % 4;
        b.f(6 + k * 6, 25 + h, 3, h, mix(mercadoria, [0x3f7f8c, 0xf4ecd8, 0xc4573f][k as usize % 3], 0.55));
    }
    // Balcão de tábuas, com placa
    b.f(1, 16, 41, 16, 0xa87a56);
    for k in (6..41).step_by(5) {
        b.f(k, 13, 1, 13, 0x86603f);
        b.f(k + 1, 13, 1, 13, 0xb88a62);
    }
    b.f(0, 16, 43, 3, 0xd0a478);
    b.f(0, 16, 43, 1, 0xecc89c);
    b.f(0, 13, 43, 1, 0x7a5640);
    b.f(1, 1, 41, 1, 0x6a4a34);
    b.f(14, 11, 15, 7, 0xf4ecd8);
    b.f(14, 5, 15, 1, 0xc8bca0);
    b.f(19, 9, 5, 3, mercadoria);
    b.f(19, 9, 2, 1, mix(mercadoria, 0xffffff, 0.5));
    // Toldo de gomos arredondados
    for k in 0..11 {
        let c = if k % 2 == 0 { toldo } else { 0xfaf4e2 };
        b.f(k * 4, 43, 4, 7, c);
        b.f(k * 4, 43, 4, 1, mix(c, 0xffffff, 0.35));
        b.f(k * 4, 37, 4, 2, mix(c, TINTA, 0.18));
        b.f(k * 4, 35, 4, 1, mix(c, TINTA, 0.25));
        b.f(k * 4 + 1, 34, 2, 1, mix(c, TINTA, 0.32));
    }
    b.f(0, 44, 44, 1, 0x7a5644);
    for k in 0..if vazia { 2 } else { 6 } {
        let dx = 4 + k * 6 + k % 2;
        b.f(dx, 21, 5, 5, mix(mercadoria, TINTA, 0.45));
        b.f(dx, 21, 4, 5, mercadoria);
        b.f(dx, 21, 2, 1, mix(mercadoria, 0xffffff, 0.55));
        b.f(dx + 1, 18, 2, 1, mix(mercadoria, 0xffffff, 0.3));
    }
}

pub fn sino(c: &mut Canvas, x: i32, base: i32, balanca: i32) {
    let mut b = Bloco { c, x, y: base };
    let ferro = 0x46565f;
    b.f(9, 40, 2, 40, ferro);
    b.f(9, 40, 1, 40, 0x76868e);
    b.f(5, 2, 10, 2, ferro);
    b.f(7, 4, 6, 2, ferro);
    b.f(7, 42, 6, 2, 0x76868e);
    b.f(9, 39, 17, 2, ferro);
    b.f(9, 39, 17, 1, 0x76868e);
    // Voluta que segura o braço
    for (dx, a) in [(12, 34), (13, 35), (14, 36), (16, 37), (11, 32), (11, 30), (12, 29), (13, 29), (14, 30), (14, 31)]
    {
        b.f(dx, a, 2, 1, ferro);
    }
    let dx = 21 + balanca * 2;
    b.f(dx - 1, 37, 3, 2, 0x8a6430);
    for (k, m) in [2, 3, 4, 4, 4, 5, 5, 5, 6, 7].into_iter().enumerate() {
        let a = 35 - k as i32;
        b.f(dx - m, a, 2 * m + 1, 1, 0xe4b04c);
        b.f(dx - m, a, 1, 1, 0x9a6c2c);
        b.f(dx - m + 1, a, 2, 1, 0xfae4a0);
        b.f(dx + m - 2, a, 2, 1, 0xb8863c);
        b.f(dx + m, a, 1, 1, 0x80581f);
    }
    b.f(dx - 7, 25, 15, 1, 0x9a6c2c);
    b.f(dx - 1 + balanca * 2, 24, 3, 2, 0x6a4a24);
    b.f(dx + balanca * 2, 22, 1, 8, 0xd8ccb0);
    b.f(dx + balanca * 2, 14, 1, 2, 0xc4573f);
}
