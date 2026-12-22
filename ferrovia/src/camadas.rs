//! Rolagem lisa: cada camada fica pronta num rolo largo e só desliza, em pixels reais da tela.
//! O miolo (gente, água, bandeiras) se renova poucas vezes por segundo; o movimento, em todo quadro.
use crate::paisagem::{Lugar, Tela};
use cpu_express::art::Weather;
use cpu_express::theme::{Rgb, mix};
use std::cell::RefCell;

/// Sobra à direita de cada rolo, em pixels do jogo.
const SOBRA: i32 = 72;
/// Renovações de miolo por quadro: o trabalho se espalha em vez de vir em soluços.
const POR_QUADRO: u32 = 2;

/// Imagem com colunas em pixels da tela e linhas em pixels do jogo.
pub struct Fino {
    pub px: Vec<Rgb>,
    /// Largura em pixels da tela.
    pub w: i32,
    pub h: i32,
    pub esc: i32,
}

impl Fino {
    pub fn novo(w: i32, h: i32, esc: i32) -> Self {
        Self { px: vec![0; (w * esc * h) as usize], w: w * esc, h, esc }
    }

    /// Cola uma linha de origem `src` deslocada `anda` pixels da tela para a esquerda.
    fn linha(&mut self, y: i32, src: &[Rgb], anda: i64) {
        let esc = self.esc as usize;
        let ini = (y * self.w) as usize;
        let out = &mut self.px[ini..ini + self.w as usize];
        // Onde a origem começa dentro da linha de destino
        let (mut x, mut sx, mut gasto) =
            if anda >= 0 { (0, anda as usize / esc, anda as usize % esc) } else { (-anda as usize, 0, 0) };
        while x < out.len() && sx < src.len() {
            let c = src[sx];
            let fim = (x + esc - gasto).min(out.len());
            match c >> 24 {
                255 => out[x..fim].fill(c),
                0 => {}
                _ => {
                    for p in &mut out[x..fim] {
                        *p = sobre(*p, c);
                    }
                }
            }
            (x, sx, gasto) = (fim, sx + 1, 0);
        }
    }

    fn cola(&mut self, y: i32, src: &[Rgb], trechos: &[(u32, u32, bool)], anda: usize) {
        let w = self.w as usize;
        let ini = y as usize * w;
        let out = &mut self.px[ini..ini + w];
        for (a, b, cheio) in trechos {
            let (a, b) = ((*a as usize).max(anda), (*b as usize).min(anda + w));
            if a >= b {
                continue;
            }
            let destino = &mut out[a - anda..b - anda];
            if *cheio {
                destino.copy_from_slice(&src[a..b]);
            } else {
                for (p, c) in destino.iter_mut().zip(&src[a..b]) {
                    *p = sobre(*p, *c);
                }
            }
        }
    }

    /// Peça solta que anda por conta própria; `x` em pixels da tela.
    pub fn peca(&mut self, molde: &Tela, x: i64, y: i32, w: i32, h: i32, f: impl FnOnce(&mut Tela)) {
        if x >= i64::from(self.w) || x + i64::from(w * self.esc) <= 0 {
            return;
        }
        let mut px = vec![0; (w * h) as usize];
        f(&mut molde.igual(&mut px, w, h));
        for yy in 0..h {
            if (0..self.h).contains(&(y + yy)) {
                self.linha(y + yy, &px[(yy * w) as usize..((yy + 1) * w) as usize], -x);
            }
        }
    }

    /// Um quadro inteiro por cima, sem deslocamento.
    pub fn cobre(&mut self, px: &[Rgb], w: i32) {
        for y in 0..self.h {
            self.linha(y, &px[(y * w) as usize..((y + 1) * w) as usize], 0);
        }
    }

    pub fn mistura(&mut self, outro: &Self, k: f32) {
        for (a, b) in self.px.iter_mut().zip(&outro.px) {
            if a != b {
                *a = mix(*a, *b, k) | 0xff00_0000;
            }
        }
    }
}

/// Tinta translúcida sobre fundo cheio, em inteiros.
fn sobre(p: Rgb, c: Rgb) -> Rgb {
    let a = (c >> 24) + (c >> 31);
    let par = |p: u32, c: u32| ((p & 0xff_00ff) * (256 - a) + (c & 0xff_00ff) * a) >> 8 & 0xff_00ff;
    0xff00_0000 | par(p, c) | par(p >> 8, c >> 8) << 8
}

/// Pixels da tela já percorridos por algo que andou `off` pixels do jogo.
pub fn passo(off: f64, esc: i32) -> i64 {
    (off * f64::from(esc)).floor() as i64
}

#[derive(Clone, Copy, PartialEq)]
struct Chave {
    w: i32,
    h: i32,
    trilho: i32,
    l: Lugar,
    id: u32,
}

struct Rolo {
    chave: Chave,
    px: Vec<Rgb>,
    w: i32,
    /// Coluna do mundo onde cada linha começa.
    de: Vec<i64>,
    esc: i32,
    /// Por linha, os trechos pintados: início, fim e se são opacos. Em pixels da tela.
    trechos: Vec<Vec<(u32, u32, bool)>>,
    quando: f32,
    hora: f32,
    uso: u64,
}

impl Rolo {
    /// Passa o desenho para pixels da tela e anota onde há tinta: colar vira cópia de memória.
    fn amplia(&mut self, papel: &[Rgb]) {
        let esc = self.esc as usize;
        self.px.clear();
        self.trechos.clear();
        for linha in papel.chunks(self.w as usize) {
            let mut trechos: Vec<(u32, u32, bool)> = Vec::new();
            for (x, c) in linha.iter().enumerate() {
                self.px.extend(std::iter::repeat_n(*c, esc));
                if c >> 24 == 0 {
                    continue;
                }
                let (a, b, cheio) = ((x * esc) as u32, ((x + 1) * esc) as u32, c >> 24 == 255);
                match trechos.last_mut() {
                    Some(t) if t.1 == a && t.2 == cheio => t.1 = b,
                    _ => trechos.push((a, b, cheio)),
                }
            }
            self.trechos.push(trechos);
        }
    }
}

#[derive(Default)]
struct Estante {
    rolos: Vec<Rolo>,
    papel: Vec<Rgb>,
    quadro: u64,
    renovados: u32,
}

thread_local! {
    static ESTANTE: RefCell<Estante> = RefCell::default();
}

/// O que vale para todas as camadas de um quadro.
#[derive(Clone, Copy)]
pub struct Olhar {
    pub w: i32,
    pub h: i32,
    pub trilho: i32,
    pub l: Lugar,
    pub clima: Weather,
    pub tempo: f32,
    pub hora: f32,
}

impl Olhar {
    /// Tela sem tinta, só para emprestar a luz.
    pub fn molde(&self) -> Tela<'static> {
        Tela::nova(&mut [], 0, 0, self.clima, self.tempo, self.hora).em(self.l)
    }

    pub fn comeca(&self) {
        ESTANTE.with_borrow_mut(|e| {
            e.quadro += 1;
            e.renovados = 0;
            let q = e.quadro;
            e.rolos.retain(|r| r.uso + 240 > q);
        });
    }

    /// Camada que anda por igual; `vida` é o tempo entre renovações do miolo.
    pub fn camada(&self, alvo: &mut Fino, id: u32, off: f64, vida: f32, f: impl FnOnce(&mut Tela, i64)) {
        self.por_linha(alvo, id, |_| off, vida, |t, de| f(t, de[0]));
    }

    /// Camada em que cada linha tem a sua velocidade, como o chão em perspectiva.
    pub fn por_linha(
        &self,
        alvo: &mut Fino,
        id: u32,
        off: impl Fn(i32) -> f64,
        vida: f32,
        f: impl FnOnce(&mut Tela, &[i64]),
    ) {
        let chave = Chave { w: self.w, h: self.h, trilho: self.trilho, l: self.l, id };
        let largo = self.w + SOBRA;
        ESTANTE.with_borrow_mut(|e| {
            let achado = e.rolos.iter().position(|r| r.chave == chave);
            let serve = achado.is_some_and(|i| {
                let r = &e.rolos[i];
                let cabe = (0..self.h).all(|y| {
                    let o = off(y).floor() as i64 - r.de[y as usize];
                    (0..i64::from(SOBRA)).contains(&o)
                });
                let velho = (self.tempo - r.quando).abs() > vida || (self.hora - r.hora).abs() > 0.03;
                cabe && r.esc == alvo.esc && (!velho || e.renovados >= POR_QUADRO)
            });
            let i = match achado {
                Some(i) if serve => i,
                _ => {
                    e.renovados += 1;
                    let mut r = match achado {
                        Some(i) => e.rolos.swap_remove(i),
                        None => Rolo {
                            chave,
                            px: Vec::new(),
                            w: largo,
                            de: Vec::new(),
                            esc: 0,
                            trechos: Vec::new(),
                            quando: 0.0,
                            hora: 0.0,
                            uso: 0,
                        },
                    };
                    r.de = (0..self.h).map(|y| off(y).floor() as i64).collect();
                    e.papel.clear();
                    e.papel.resize((largo * self.h) as usize, 0);
                    let t = Tela::nova(&mut e.papel, largo, self.h, self.clima, self.tempo, self.hora);
                    f(&mut t.em(self.l), &r.de);
                    r.esc = alvo.esc;
                    r.amplia(&e.papel);
                    (r.quando, r.hora) = (self.tempo, self.hora);
                    e.rolos.push(r);
                    e.rolos.len() - 1
                }
            };
            e.rolos[i].uso = e.quadro;
            let r = &e.rolos[i];
            for y in 0..self.h {
                let trechos = &r.trechos[y as usize];
                if trechos.is_empty() {
                    continue;
                }
                let anda = passo(off(y), alvo.esc) - r.de[y as usize] * i64::from(alvo.esc);
                let largura = (r.w * r.esc) as usize;
                let src = &r.px[y as usize * largura..(y as usize + 1) * largura];
                alvo.cola(y, src, trechos, anda.max(0) as usize);
            }
        });
    }
}
