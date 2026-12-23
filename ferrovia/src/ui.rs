//! Painel de 480×270 pixels virtuais. A cena usa a arte do jogo; a moldura, o tema do Omarchy.
use crate::atlas;
use crate::cena::Vista;
use crate::comboio;
use crate::diario;
use crate::epoca::{self, Epoca};
use crate::figura::{Figura, Pose};
use crate::gente;
use crate::historias::{MAQUINAS, Maquina, PESSOAS, Quem};
use crate::jogo::{Aba, Face, Jogo, PAINEL_H, PAINEL_W};
use crate::linha::{self, Estacao, PARANA};
use crate::mundo::{CRESCE, Dia, Mundo, Projeto};
use crate::placas;
use crate::trem::{Carro, FICHAS, Tipo, fator, nota, total};
use cpu_express::canvas::{Canvas, LINE_H, clip_text, width, wrap};
use cpu_express::game::Key;
use cpu_express::sprites::natural;
use cpu_express::theme::{Rgb, Theme, mix};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Alvo {
    Aba(Aba),
    /// Linha e coluna do cursor; clicar no que já está escolhido confirma.
    Item(usize, usize),
    Tecla(Key),
    /// Vagão clicado na própria cena.
    Vagao(usize),
    /// Região do atlas.
    Regiao(usize),
    /// Ano da linha; `None` deixa o condutor escolher.
    Ano(Option<Epoca>),
}

type Zona = (i32, i32, i32, i32, Alvo);

pub const CENA_Y: i32 = 14;
const CENA_H: i32 = 104;
const CORPO: i32 = CENA_Y + CENA_H + 1;
const PE: i32 = PAINEL_H - 13;
const COL: i32 = 296;

struct Pincel<'a> {
    c: &'a mut Canvas,
    t: Theme,
    leve: Rgb,
    zonas: Vec<Zona>,
}

impl Pincel<'_> {
    fn cartao(&mut self, x: i32, y: i32, w: i32, h: i32, on: bool) {
        let (fundo, borda) = if on { (self.t.lifted, self.t.accent) } else { (self.t.panel, self.t.lifted) };
        self.c.rect(x, y, w, h, fundo);
        self.c.frame(x, y, w, h, borda);
    }
    fn zona(&mut self, x: i32, y: i32, w: i32, h: i32, a: Alvo) {
        self.zonas.push((x, y, w, h, a));
    }
    fn vagao(&mut self, x: i32, trilho: i32, l: i32, t: Tipo, apagado: bool) {
        comboio::retrato(self.c, x, trilho, l, t, apagado.then_some(self.t.panel));
    }
    fn pontos(&mut self, x: i32, y: i32, n: i32) {
        let cor = match n {
            1.. => self.t.green,
            0 => self.leve,
            _ => self.t.red,
        };
        self.c.text(x, y, &sinal(n), cor);
    }
}

fn sinal(n: i32) -> String {
    if n > 0 { format!("+{n}") } else { n.to_string() }
}

pub fn maiuscula(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |p| p.to_uppercase().chain(c).collect())
}

pub fn vista(j: &Jogo, esc: i32) -> Vista {
    let foco = (j.aba == Aba::Trem && j.cursor.0 == 0).then_some(j.cursor.1);
    Vista { w: PAINEL_W, h: CENA_H, trilho: CENA_H - 13, painel: true, foco, esc, placar: None }
}

pub fn desenhar(j: &mut Jogo, c: &mut Canvas) {
    let t = j.tema.clone();
    let mut p = Pincel { leve: mix(t.fg, t.bg, 0.32), t, c, zonas: Vec::new() };
    p.c.rect(0, 0, PAINEL_W, PAINEL_H, p.t.bg);
    abas(j, &mut p);
    if matches!(j.aba, Aba::Viagem | Aba::Trem) {
        if !j.cena_a_parte || !j.cartas.is_empty() {
            let v = vista(j, 1);
            p.c.window(0, CENA_Y, PAINEL_W, CENA_H, |c| j.cena.desenhar(c, &v, &j.mundo));
        }
        for (i, x, w) in j.cena.vagoes(PAINEL_W, &j.mundo) {
            p.zona(x, CENA_Y + 60, w, 40, Alvo::Vagao(i));
        }
        p.c.rect(0, CENA_Y - 1, PAINEL_W, 1, p.t.lifted);
        p.c.rect(0, CORPO - 1, PAINEL_W, 1, p.t.lifted);
    }
    match j.aba {
        Aba::Viagem if j.mundo.parado.is_some() => plataforma(j, &mut p),
        Aba::Viagem => a_bordo(j, &mut p),
        Aba::Trem => oficina(j, &mut p),
        Aba::Mapa => mapa(j, &mut p),
        Aba::Pessoas => pessoas(j, &mut p),
        Aba::Bilhete => {
            for (i, (x, y, w, h)) in face(j, p.c, 12, 20).into_iter().enumerate() {
                p.zona(x, y, w, h, Alvo::Item(0, i));
            }
        }
        Aba::Ramais => ramais(j, &mut p),
    }
    rodape(j, &mut p);
    if let Some((q, k)) = j.cartas.first() {
        carta(j, *q, *k, &mut p);
    }
    p.c.frame(0, 0, PAINEL_W, PAINEL_H, p.t.accent);
    j.zonas = p.zonas;
}

/// A face aberta do diário; do passaporte, volta onde está cada ferrovia.
pub fn face(j: &mut Jogo, c: &mut Canvas, x: i32, y: i32) -> Vec<(i32, i32, i32, i32)> {
    let d = j.pagina_cheia();
    match j.face {
        Face::Dia => {
            let lidas = if d.data == j.mundo.dia.data { j.marca } else { usize::MAX };
            let folha = j.cursor.1;
            let vista = if d.postal.is_some() { j.vista() } else { None };
            diario::dia(c, x, y, &d, vista, lidas, folha);
        }
        Face::Postal => postal(c, x, y, &d, j.vista()),
        Face::Numeros => {
            let trem: Vec<Carro> = d.formacao.iter().map(|t| Carro::novo(*t)).collect();
            bilhete(c, x, y, &d, d.maquina.unwrap_or_default(), &trem);
        }
        Face::Passaporte => return diario::passaporte(c, x, y, &j.mundo, j.cursor.1),
    }
    Vec::new()
}

fn abas(j: &Jogo, p: &mut Pincel) {
    let mut x = 6;
    for (i, a) in Aba::TODAS.into_iter().enumerate() {
        let x0 = x;
        x = p.c.text(x, 4, &(i + 1).to_string(), if a == j.aba { p.t.accent } else { p.t.muted });
        x = p.c.text(x + 2, 4, a.nome(), if a == j.aba { p.t.fg } else { p.leve });
        if a == Aba::Bilhete && j.novidades() > 0 && a != j.aba {
            p.c.rect(x + 1, 3, 3, 3, p.t.orange);
        }
        p.zona(x0 - 3, 0, x - x0 + 6, 13, Alvo::Aba(a));
        x += 10;
    }
    let m = format!("{}◆", j.mundo.moedas);
    p.c.text_right(PAINEL_W - 6, 4, &m, p.t.yellow);
    if j.pausado {
        p.c.text_right(PAINEL_W - 14 - width(&m), 4, "pausado", p.t.red);
    }
}

fn rodape(j: &Jogo, p: &mut Pincel) {
    use Key::{Char, Enter, Esc, Left, Right};
    let teclas: Vec<(&str, &str, Key)> = if !j.cartas.is_empty() {
        vec![("Enter", "guardar no caderno", Enter)]
    } else {
        let mut v = match j.aba {
            Aba::Viagem if j.mundo.parado.is_some() => {
                vec![("Enter", "escolher", Enter)]
            }
            Aba::Trem if j.cursor.0 == 0 => {
                vec![("H/L", "mover", Char('L')), ("Enter", "guardar", Enter), ("t", "locomotiva", Char('t'))]
            }
            Aba::Trem => vec![("Enter", "comprar/engatar", Enter), ("t", "locomotiva", Char('t'))],
            Aba::Mapa if j.atlas.is_some() => {
                let viagem = if j.mundo.seguir { "ficar na linha" } else { "seguir viagem" };
                vec![
                    ("←→", "região", Right),
                    ("Enter", "ir já", Enter),
                    ("r", "pôr no roteiro", Char('r')),
                    ("v", viagem, Char('v')),
                    ("Esc", "voltar", Esc),
                ]
            }
            Aba::Mapa => {
                let mut v = vec![
                    ("Enter", "outras linhas", Enter),
                    ("v", if j.mundo.seguir { "ficar na linha" } else { "seguir viagem" }, Char('v')),
                ];
                if j.mundo.linha == PARANA {
                    v.push(("e", "ano", Char('e')));
                }
                v
            }
            Aba::Bilhete => {
                let (a, b) = if j.face == Face::Passaporte { ("ferrovia", "") } else { ("dia anterior", "seguinte") };
                let mut v = vec![("←", a, Left), ("→", b, Right)];
                if j.face == Face::Dia && diario::folhas(j.pagina()) > 1 {
                    v.push(("↓", "carimbos", Key::Down));
                }
                v.extend([("Enter", j.face.seguinte().nome(), Enter), ("s", "salvar", Char('s'))]);
                v
            }
            _ => Vec::new(),
        };
        if j.aba == Aba::Viagem {
            let faixa = if j.mundo.som_faixa { "calar a faixa" } else { "som na faixa" };
            v.extend([("a", "apito", Char('a')), ("n", faixa, Char('n'))]);
        }
        if j.aba == Aba::Mapa && j.atlas.is_some() {
            v.truncate(5);
        } else if j.aba == Aba::Bilhete {
            v.push(("Esc", "fechar", Esc));
        } else {
            v.extend([
                ("p", "pausa", Char('p')),
                ("m", if j.mundo.mudo { "ligar som" } else { "mudo" }, Char('m')),
                ("Esc", "fechar", Esc),
            ]);
        }
        v
    };
    p.c.rect(0, PE, PAINEL_W, 13, p.t.panel);
    let mut x = 6;
    for (tecla, oque, k) in teclas {
        let x0 = x;
        x = p.c.text(x, PE + 3, tecla, p.t.accent);
        x = p.c.text(x + 4, PE + 3, oque, p.leve);
        p.zona(x0 - 2, PE, x - x0 + 4, 13, Alvo::Tecla(k));
        x += 12;
    }
}

// ---- viagem ---------------------------------------------------------------

/// Morador, banca e sino: estão em toda parada, depois das ofertas.
pub const FIXOS: usize = 3;
const PISO: i32 = CORPO + 72;

/// A plataforma é um palco: tudo o que está nela se escolhe com um clique ou com as setas.
fn plataforma(j: &Jogo, p: &mut Pincel) {
    let m = &j.mundo;
    let par = &m.aqui().parada;
    let n = m.ofertas.len();
    let cur = j.cursor.1.min(n + FIXOS - 1);
    placas::no_papel(p.c, 10, CORPO + 3, m.aqui(), m.ano());
    let antigo = epoca::morador(m.aqui(), m.ano());
    let resta = match m.parado {
        Some(s) if !m.ha_embarque() => format!("sai em {}s", s.ceil() as i32),
        _ => "à sua espera".to_string(),
    };
    p.c.text_right(
        PAINEL_W - 8,
        CORPO + 7,
        &format!("rumo a {}, {resta}", m.segue().map_or(m.adiante().nome, |l| l.nome)),
        p.leve,
    );

    // Parede da estação, com rodapé de madeira, e o piso de pedra
    let topo = CORPO + 20;
    let parede = mix(par.parede, p.t.bg, 0.30);
    p.c.rect(1, topo, PAINEL_W - 2, PISO - topo, parede);
    p.c.rect(1, topo, PAINEL_W - 2, 1, mix(parede, 0xffffff, 0.3));
    p.c.rect(1, PISO - 14, PAINEL_W - 2, 14, mix(parede, 0x3a2418, 0.32));
    p.c.rect(1, PISO - 14, PAINEL_W - 2, 1, mix(parede, 0x3a2418, 0.5));
    p.c.rect(1, PISO, PAINEL_W - 2, 4, 0xb8ae9a);
    p.c.rect(1, PISO, PAINEL_W - 2, 1, 0xe6dcc4);
    for x in (6..PAINEL_W - 4).step_by(14) {
        p.c.rect(x, PISO + 1, 1, 3, 0x8c8474);
    }

    let livre = 326;
    let w = (livre / n.max(1) as i32).min(92);
    for (k, l) in m.ofertas.iter().enumerate() {
        let x = 4 + (livre - n as i32 * w) / 2 + k as i32 * w;
        let on = k == cur;
        let cabe = m.lugar(l).is_some();
        escolha(p, x, w, on, k);
        let meio = x + w / 2;
        let cor = if let Some(q) = l.quem {
            let pose = if on { Pose::Acena } else { Pose::Parado };
            let dx = if q == Quem::Teo { 6 } else { 0 };
            Figura::de(q).inteira(p.c, meio - dx, PISO, pose, j.cena.tempo);
            if m.reservado(q) {
                p.c.rect(meio + 10, PISO - 46, 13, 8, 0xfaf4e2);
                p.c.rect(meio + 12, PISO - 43, 9, 1, 0x5a8a54);
                p.c.rect(meio + 12, PISO - 41, 6, 1, 0x5a8a54);
            }
            p.t.orange
        } else {
            gente::grupo(p.c, meio, PISO, w, l, j.cena.tempo, m.ano());
            if cabe { p.t.fg } else { p.leve }
        };
        let cols = ((w - 2) / 6) as usize;
        // Três linhas para o nome e o destino, divididas como precisarem.
        let para = wrap(&format!("→{}", m.estacao(l.destino).curto), cols);
        let nome: Vec<String> = wrap(&maiuscula(&l.nome), cols).into_iter().take(3 - para.len().min(2)).collect();
        let linhas = nome.iter().map(|s| (s, cor)).chain(para.iter().take(2).map(|s| (s, p.t.accent)));
        for (i, (s, cor)) in linhas.enumerate() {
            p.c.text_center(meio, PISO + 8 + i as i32 * 9, &clip_text(s, cols), cor);
        }
    }
    if n == 0 {
        let s = m.segue().map_or("Todos a bordo.".into(), |l| format!("Fim da linha. A seguir: {}.", l.nome));
        p.c.text_center(livre / 2, PISO - 34, &s, p.t.ink);
    }

    let nova = !m.lembrancas.contains(&(m.pos as u8));
    let fixos = [
        (334, 48, antigo.as_ref().map_or(par.morador, |a| a.0.nome).split(',').next().unwrap_or("")),
        (384, 52, "Banca"),
        (438, 38, "Sino"),
    ];
    for (i, (x, w, nome)) in fixos.into_iter().enumerate() {
        let k = n + i;
        let on = k == cur;
        escolha(p, x, w, on, k);
        match i {
            0 => {
                let pose = if on && j.conversa { Pose::Fala } else { Pose::Parado };
                antigo.as_ref().map_or(par.quem, |a| a.1).inteira(p.c, x + w / 2 - 3, PISO, pose, j.cena.tempo);
            }
            1 => gente::banca(p.c, x + 4, PISO, par.banca, !nova),
            _ => {
                let bate = if on { ((j.cena.tempo * 5.0).sin() * 1.4) as i32 } else { 0 };
                gente::sino(p.c, x + 4, PISO, bate);
            }
        }
        let cols = (w / 6) as usize;
        for (r, s) in wrap(nome, cols).iter().take(2).enumerate() {
            p.c.text_center(x + w / 2, PISO + 8 + r as i32 * 9, &clip_text(s, cols), if on { p.t.fg } else { p.leve });
        }
    }
    detalhe(j, cur, p);
}

/// Vaga do palco: o fundo clareia quando ela está escolhida.
fn escolha(p: &mut Pincel, x: i32, w: i32, on: bool, k: usize) {
    if on {
        p.c.shade(x, CORPO + 21, w, PISO - CORPO - 21, 0xffffff, 0.28);
        p.c.frame(x, CORPO + 20, w, PISO - CORPO + 17, p.t.accent);
    }
    p.zona(x, CORPO + 20, w, PISO - CORPO + 17, Alvo::Item(0, k));
}

/// Três linhas no pé do palco sobre o que está escolhido.
fn detalhe(j: &Jogo, cur: usize, p: &mut Pincel) {
    let m = &j.mundo;
    let par = &m.aqui().parada;
    let (x, y, w) = (8, PISO + 38, PAINEL_W - 16);
    let Some(l) = m.ofertas.get(cur) else {
        match cur - m.ofertas.len() {
            0 => {
                let antigo = epoca::morador(m.aqui(), m.ano());
                p.c.text(x, y, antigo.as_ref().map_or(par.morador, |a| a.0.nome), p.t.fg);
                if j.conversa {
                    let k = m.conversas as usize;
                    let fala = antigo.map_or(par.falas[k % 3], |a| a.0.falas[k % 2]);
                    p.c.paragraph(x, y + LINE_H, w, fala, p.leve);
                } else {
                    p.c.text(x, y + LINE_H, "Enter para conversar.", p.leve);
                }
            }
            1 => {
                let fim = p.c.text(x, y, par.lembranca, p.t.fg);
                p.c.text(fim + 12, y, &format!("{} de {} na estante", m.lembrancas.len(), m.n()), p.leve);
                p.c.paragraph(x, y + LINE_H, w, par.conta, p.leve);
                let ja = m.lembrancas.contains(&(m.pos as u8));
                let (s, cor) =
                    if ja { ("Já está na sua estante.", p.t.green) } else { ("Enter para levar.", p.t.accent) };
                p.c.text(x, y + 2 * LINE_H, s, cor);
            }
            _ => {
                let outra = m.segue();
                let s = format!("Tocar o sino e partir para {}.", outra.map_or(m.adiante().nome, |l| l.nome));
                p.c.text(x, y, &s, p.t.fg);
                if let Some(l) = outra {
                    p.c.paragraph(x, y + LINE_H, w, l.rota, p.leve);
                    return;
                }
                let km = format!("São {:.0} km, uns {:.0} minutos.", m.trecho_km(), (m.falta_s() / 60.0).max(1.0));
                p.c.text(x, y + LINE_H, &km, p.leve);
            }
        }
        return;
    };
    if let Some(q) = l.quem {
        let Some(cap) = m.capitulo(q) else { return };
        let n = p.c.paragraph(x, y, w, cap.embarque, p.t.fg).min(2);
        let pede = format!("Pede {}.", cap.pedido.texto());
        let (s, cor) = match m.falta(q) {
            Some(t) => (format!("{pede} Falta {} no trem.", t.ficha().nome.to_lowercase()), p.t.orange),
            None if m.reservado(q) => (format!("{pede} Embarca assim que vagar lugar."), p.t.green),
            None => (format!("{pede} Enter para embarcar."), p.t.green),
        };
        p.c.text(x, y + n * LINE_H, &clip_text(&s, 77), cor);
        return;
    }
    let que = format!("{} {}", l.quantos, if l.especie.gente() { "lugares" } else { "volumes" });
    let fim = p.c.text(x, y, &format!("{} para {}", maiuscula(&l.nome), m.estacao(l.destino).nome), p.t.fg);
    p.c.text(fim + 12, y, &que, p.leve);
    let Some((i, n)) = m.lugar(l) else {
        let ocupado = m.trem.iter().any(|c| c.tipo.aceita(l.especie));
        let s = if ocupado {
            format!("Vagão ocupado: {} já está em uso.", l.especie.vagao())
        } else {
            format!("Falta um vagão: {}. Veja em 2 Trem.", l.especie.vagao())
        };
        p.c.paragraph(x, y + LINE_H, w, &s, p.leve);
        return;
    };
    let ganho = format!("{}◆", (l.base * fator(n)).round() as i32);
    p.c.text_right(PAINEL_W - 8, y, &ganho, p.t.yellow);
    let mut trem = m.trem.clone();
    trem[i].lote = Some(l.clone());
    let mut xx = p.c.text(x, y + LINE_H, trem[i].tipo.ficha().nome, p.leve) + 10;
    for (s, k) in &nota(&trem, i, m.serra()).1 {
        p.pontos(xx, y + LINE_H, *k);
        xx = p.c.text(xx + width(&sinal(*k)) + 4, y + LINE_H, s, p.leve) + 10;
    }
    p.c.text(
        x,
        y + 2 * LINE_H,
        &format!("Rende {}%. Enter para embarcar.", (fator(n) * 100.0).round() as i32),
        p.t.accent,
    );
}

fn motivos(trem: &[Carro], i: usize, serra: bool, x: i32, y: i32, w: i32, p: &mut Pincel) {
    let (n, porque) = nota(trem, i, serra);
    let mut yy = y;
    for (s, k) in &porque {
        p.pontos(x, yy, *k);
        p.c.text(x + 18, yy, s, p.leve);
        yy += LINE_H + 1;
    }
    p.c.rect(x, yy + 1, w, 1, p.t.lifted);
    p.c.text(x, yy + 5, &format!("Rende {}%", (fator(n) * 100.0).round() as i32), p.t.fg);
}

fn tempo_de(s: f32) -> String {
    if s < 60.0 { format!("{:.0} s", s.ceil()) } else { format!("{:.0} min", s / 60.0) }
}

fn a_bordo(j: &Jogo, p: &mut Pincel) {
    let m = &j.mundo;
    p.c.text(8, CORPO + 5, &format!("Rumo a {}", m.rumo()), p.t.fg);
    p.c.text_right(COL - 6, CORPO + 5, &tempo_de(m.falta_s()), p.leve);
    let cur = j.cursor.1.min(m.trem.len() - 1);
    // Da locomotiva para a cauda, como se lê o trem andando.
    for (k, i) in (0..m.trem.len()).rev().enumerate() {
        let y = CORPO + 18 + k as i32 * 16;
        let c = &m.trem[i];
        p.cartao(6, y, COL - 12, 15, k == cur);
        match &c.lote {
            Some(l) => {
                let cor = if l.quem.is_some() { p.t.orange } else { p.t.fg };
                p.c.text(12, y + 4, &clip_text(&maiuscula(&l.nome), 22), cor);
                p.c.text_right(COL - 42, y + 4, m.estacao(l.destino).nome, p.leve);
                p.c.text_right(COL - 11, y + 4, &format!("{}◆", l.ganho.round() as i32), p.t.yellow);
            }
            None if c.tipo == Tipo::Restaurante => {
                p.c.text(12, y + 4, "Café passado na hora", p.leve);
            }
            None => {
                p.c.text(12, y + 4, &format!("{}: vazio", c.tipo.ficha().nome), p.leve);
            }
        }
        p.zona(6, y, COL - 12, 15, Alvo::Item(0, k));
    }
    let perto = m.reservas.iter().filter_map(|q| Some((*q, m.passa_em(*q)?))).min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((q, s)) = perto.filter(|_| m.trem.len() < 7)
        && let Some(cap) = m.capitulo(q)
    {
        let s = format!("{} sobe em {}, em {}", q.pessoa().nome, casa(cap.de).curto, tempo_de(s));
        p.c.text(8, PE - 11, &s, p.t.orange);
    }
    let i = m.trem.len() - 1 - cur;
    let (x, y, w) = (COL + 4, CORPO + 5, PAINEL_W - COL - 12);
    p.c.rect(COL - 2, CORPO + 4, 1, PE - CORPO - 8, p.t.lifted);
    p.c.text(x, y, m.trem[i].tipo.ficha().nome, p.t.fg);
    comboio::ampliado(p.c, x + (w - 124) / 2, y + 74, 2, &m.trem[i], j.cena.tempo);
    if m.trem[i].tipo == Tipo::Restaurante {
        p.c.paragraph(x, y + 82, w, Tipo::Restaurante.ficha().regra, p.leve);
    } else {
        motivos(&m.trem, i, m.serra(), x, y + 82, w, p);
    }
}

// ---- trem -----------------------------------------------------------------

fn oficina(j: &Jogo, p: &mut Pincel) {
    let m = &j.mundo;
    let (linha, col) = j.cursor;
    p.c.text(8, CORPO + 4, "cauda", p.t.muted);
    let s = format!("composição {}", sinal(total(&m.trem)));
    p.c.text_center(PAINEL_W / 2, CORPO + 4, &s, p.t.green);
    p.c.text_right(PAINEL_W - 8, CORPO + 4, "locomotiva", p.t.muted);
    let passo = 66;
    let x0 = PAINEL_W - 9 - m.vagas as i32 * passo;
    for k in 0..m.vagas {
        let x = x0 + k as i32 * passo;
        let y = CORPO + 14;
        // Vagas livres ficam do lado da cauda.
        let Some(i) = (k + m.trem.len()).checked_sub(m.vagas) else {
            p.c.frame(x, y, passo - 3, 44, p.t.lifted);
            p.c.text_center(x + 32, y + 18, "vaga", p.t.muted);
            continue;
        };
        let on = linha == 0 && col.min(m.trem.len() - 1) == i;
        p.cartao(x, y, passo - 3, 44, on);
        p.vagao(x + 4, y + 32, 55, m.trem[i].tipo, false);
        if m.trem[i].lote.is_some() {
            p.c.rect(x + 4, y + 37, 3, 3, p.t.yellow);
        }
        let n = nota(&m.trem, i, false).0;
        if m.trem[i].tipo == Tipo::Restaurante {
            p.c.text_center(x + 32, y + 35, "apoio", p.leve);
        } else {
            p.pontos(x + 32 - width(&sinal(n)) / 2, y + 35, n);
        }
        p.zona(x, y, passo - 3, 44, Alvo::Item(0, i));
    }
    let y = CORPO + 76;
    for (i, f) in FICHAS.iter().enumerate() {
        let x = 6 + i as i32 * 52;
        let on = linha == 1 && col == i;
        let tem = m.patio.iter().filter(|t| **t == f.tipo).count();
        p.cartao(x, y, 50, 44, on);
        p.vagao(x + 3, y + 31, 44, f.tipo, tem == 0 && m.moedas < f.preco);
        if tem > 0 {
            p.c.text_center(x + 25, y + 34, &format!("pátio {tem}"), p.t.green);
        } else {
            let cor = if m.moedas >= f.preco { p.t.yellow } else { p.t.muted };
            p.c.text_center(x + 25, y + 34, &format!("{}◆", f.preco), cor);
        }
        p.zona(x, y, 50, 44, Alvo::Item(1, i));
    }
    let x = 6 + 8 * 52;
    p.cartao(x, y, 50, 44, linha == 1 && col == 8);
    p.c.text_center(x + 25, y + 10, "+1", p.t.fg);
    p.c.text_center(x + 25, y + 20, "vaga", p.t.fg);
    match m.preco_vaga() {
        Some(v) => {
            let cor = if m.moedas >= v { p.t.yellow } else { p.t.muted };
            p.c.text_center(x + 25, y + 34, &format!("{v}◆"), cor);
        }
        None => p.c.text_center(x + 25, y + 34, "máximo", p.t.muted),
    }
    p.zona(x, y, 50, 44, Alvo::Item(1, 8));
    // Uma linha explica o que está escolhido.
    let y = CORPO + 63;
    let tipo = if linha == 0 { Some(m.trem[col.min(m.trem.len() - 1)].tipo) } else { FICHAS.get(col).map(|f| f.tipo) };
    match tipo {
        Some(t) => {
            let f = t.ficha();
            let x = p.c.text(8, y, f.nome, p.t.fg);
            p.c.text(x + 8, y, f.regra, p.leve);
        }
        None => {
            p.c.text(8, y, "Um lugar a mais na composição.", p.leve);
        }
    }
}

// ---- mapa -----------------------------------------------------------------

/// O mapa de uma região, com as linhas que existem nela.
/// Quantas ferrovias a lista do atlas mostra de uma vez.
pub const LISTA: usize = 16;

fn linhas(j: &Jogo, p: &mut Pincel, regiao: usize) {
    const X: i32 = 300;
    let m = &j.mundo;
    let r = linha::Regiao::TODAS[regiao];
    let v = atlas::da_regiao(r);
    let cur = j.cursor.1.min(v.len().saturating_sub(1));
    let trem = (m.l().regiao == r).then(|| {
        let (a, b, k) = (m.aqui(), m.adiante(), (m.feito / m.trecho_km()).clamp(0.0, 1.0));
        (a.lon + (b.lon - a.lon) * k, a.lat + (b.lat - a.lat) * k)
    });
    let alto = PE - 14;
    p.c.window(0, 14, X - 4, alto, |c| {
        atlas::mapa(c, X - 4, alto, r, v.get(cur).map_or("", |l| l.id), trem, j.cena.tempo)
    });
    let mut x = X;
    for (i, q) in linha::Regiao::TODAS.into_iter().enumerate() {
        let nome = if q == linha::Regiao::Eua { "EUA" } else { q.nome() };
        if atlas::da_regiao(q).is_empty() {
            continue;
        }
        let fim = p.c.text(x, 19, nome, if i == regiao { p.t.accent } else { p.leve });
        if i == regiao {
            p.c.rect(x, 29, fim - x - 1, 1, p.t.accent);
        }
        p.zona(x - 3, 14, fim - x + 6, 18, Alvo::Regiao(i));
        x = fim + 14;
    }
    let cabem = v.len().min(LISTA);
    let passo = (112 / cabem.max(1) as i32).clamp(9, 12);
    let topo = 35;
    for (k, l) in v.iter().skip(j.rolo).take(cabem).enumerate() {
        let (i, y) = (k + j.rolo, topo + k as i32 * passo);
        if i == cur {
            p.c.rect(X - 3, y - 2, PAINEL_W - X + 1, passo, p.t.lifted);
        }
        let aqui = l.id == m.linha;
        let cor = if aqui {
            p.t.green
        } else if i == cur {
            p.t.fg
        } else {
            p.leve
        };
        p.c.text(X, y, l.nome, cor);
        if let Some(k) = m.roteiro.iter().position(|r| r == l.id) {
            p.c.text_right(PAINEL_W - 9, y, &(k + 1).to_string(), p.t.orange);
        } else if m.voltas_em(l.id) > 0 {
            p.c.text_right(PAINEL_W - 9, y, "✓", p.leve);
        }
        p.zona(X - 3, y - 2, PAINEL_W - X + 1, passo, Alvo::Item(0, i));
    }
    if v.len() > cabem {
        let (tudo, n) = (cabem as i32 * passo, v.len() as i32);
        p.c.rect(PAINEL_W - 4, topo - 2, 2, tudo, p.t.lifted);
        p.c.rect(PAINEL_W - 4, topo - 2 + tudo * j.rolo as i32 / n, 2, tudo * cabem as i32 / n, p.t.accent);
    }
    let Some(l) = v.get(cur) else { return };
    let w = PAINEL_W - X - 4;
    let mut y = topo + cabem as i32 * passo + 4;
    p.c.rect(X, y - 3, w, 1, p.t.lifted);
    y += p.c.paragraph(X, y + 1, w, l.rota, p.t.fg) * LINE_H + 3;
    p.c.paragraph(X, y + 1, w, l.nota, p.leve);
    // Números no canto do mapa, onde sempre há mar ou vizinho
    let depois = m.linha_seguinte().filter(|_| m.seguir).map(|l| format!("a seguir: {}", l.nome));
    if let Some(s) = depois {
        p.c.rect(4, PE - 39, width(&s) + 10, 11, p.t.bg);
        p.c.text(9, PE - 36, &s, p.t.orange);
    }
    p.c.rect(4, PE - 28, 124, 24, p.t.bg);
    p.c.text(9, PE - 24, &format!("{:.0} km, {} paradas", l.km(), l.n()), p.t.fg);
    p.c.text(9, PE - 14, &format!("{} de {} lembranças", m.estante(l.id), l.n()), p.leve);
}

fn casa(i: usize) -> &'static Estacao {
    &linha::achar(PARANA).unwrap_or(&linha::linhas()[0]).estacoes[i]
}

/// Os anos desta linha: o que está fixado, em que ano o trem está e quais já têm carimbo nesta parada.
fn anos(m: &Mundo, cur: usize, p: &mut Pincel) {
    let mut x = p.c.text(214, PE - 11, "ano", p.leve) + 6;
    let opcoes = Epoca::TODAS.into_iter().map(Some).chain([None]);
    for e in opcoes {
        let nome = e.map_or("condutor escolhe", Epoca::curto);
        let fixo = m.ano_fixo == e;
        let x0 = x;
        x = p.c.text(x, PE - 11, nome, if fixo { p.t.accent } else { p.leve });
        if e == Some(m.epoca) {
            p.c.rect(x0, PE - 2, x - x0 - 1, 1, p.t.green);
        }
        if e.is_some_and(|e| m.anos_em(cur) >> e as u8 & 1 == 1) {
            p.c.rect(x0, PE - 14, 3, 2, p.t.orange);
        }
        p.zona(x0 - 3, PE - 15, x - x0 + 6, 14, Alvo::Ano(e));
        x += 9;
    }
}

fn mapa(j: &Jogo, p: &mut Pincel) {
    if let Some(r) = j.atlas {
        return linhas(j, p, r);
    }
    let m = &j.mundo;
    let (l, tantas) = (m.l(), m.n());
    let cur = j.cursor.1.min(tantas - 1);
    // Alturas reais, espremidas na faixa; linha plana fica plana.
    let (min, max) = l.estacoes.iter().fold((f32::MAX, f32::MIN), |(a, b), e| (a.min(e.alt), b.max(e.alt)));
    let faixa = (max - min).max(260.0);
    let perfil = |i: usize| (4.0 + (l.estacoes[i].alt - min) / faixa * 60.0) as i32;
    let n = natural();
    let vao = 429.0 / (tantas - 1) as f32;
    let xs = |i: usize| 24 + (i as f32 * vao) as i32;
    let ys = |i: usize| 162 - perfil(i) * 3 / 7;
    let altura = |x: i32| {
        let k = ((x - 24) as f32 / vao).clamp(0.0, (tantas - 1) as f32 - 0.001);
        let (i, f) = (k as usize, k.fract());
        let f = f * f * (3.0 - 2.0 * f);
        ys(i) as f32 + (ys(i + 1) - ys(i)) as f32 * f
    };
    p.c.window(1, 14, PAINEL_W - 2, 104, |c| j.cena.postal(c, PAINEL_W - 2, 104, m, cur));
    p.c.window(1, 118, PAINEL_W - 2, 54, |c| {
        c.shift(-1, -118);
        c.rect(0, 118, PAINEL_W, 54, 0xe9dfbf);
        for x in 0..PAINEL_W {
            let via = altura(x) as i32;
            c.rect(x, via + 2, 1, 60, 0xa9c08a);
            c.rect(x, via + 7, 1, 60, 0x8fae7c);
            let (praia, cais) = (l.vista(0).mar(), l.vista(tantas - 1).mar());
            if x > 440 && cais || x < 40 && praia {
                c.rect(x, 166, 1, 8, 0x82b5bc);
            }
            c.rect(x, via, 1, 2, if x % 4 < 2 { n.ink } else { n.brown });
        }
        for i in 0..tantas {
            // Casas brotam com as entregas.
            for k in 0..i32::from(m.nivel(i)) * 2 {
                // Metade de cada lado da estação, para o círculo respirar.
                let lado = if k % 2 == 0 { -1 } else { 1 };
                let hx = xs(i) + lado * (8 + k / 2 * 6) - 2;
                let y = altura(hx + 2) as i32 - 4;
                c.rect(hx, y, 4, 4, 0xf7ecd0);
                c.rect(hx + 3, y, 1, 4, 0xcdb994);
                c.rect(hx - 1, y - 1, 6, 1, n.red);
                c.rect(hx, y - 2, 4, 1, n.red);
                c.set(hx + 1, y + 2, n.ink);
            }
            let r = if i == cur { 4 } else { 3 };
            c.disc(xs(i), ys(i), r, n.ink);
            c.disc(xs(i), ys(i), r - 1, if i == cur { n.yellow } else { n.white });
        }
        let k = (m.feito / m.trecho_km()).clamp(0.0, 1.0);
        let tx = xs(m.pos) as f32 + (xs(m.proxima()) - xs(m.pos)) as f32 * k;
        let ty = altura(tx as i32) as i32;
        c.rect(tx as i32 - 7, ty - 11, 15, 9, n.ink);
        c.rect(tx as i32 - 6, ty - 10, 13, 7, n.red);
        c.text(tx as i32 - 2, ty - 10, if m.desce { "→" } else { "←" }, n.white);
    });
    let mut fins = [-9; 3];
    for i in 0..tantas {
        let y = 175 + (i as i32 % 3) * 11;
        let e = m.estacao(i);
        // Três fileiras; se o nome encostar no anterior da fileira, vai o curto.
        let lugar = |s: &str| xs(i).clamp(6 + width(s) / 2, PAINEL_W - 6 - width(s) / 2);
        let fim = &mut fins[i % 3];
        let nome = if lugar(e.nome) - width(e.nome) / 2 < *fim + 6 { e.curto } else { e.nome };
        *fim = lugar(nome) + width(nome) / 2;
        let w = width(nome);
        let x = xs(i).clamp(6 + w / 2, PAINEL_W - 6 - w / 2);
        p.c.text_center(x, y, nome, if i == cur { p.t.accent } else { p.leve });
        p.zona(xs(i) - 16, 118, vao as i32, 54, Alvo::Item(0, i));
        p.zona(x - w / 2, y - 2, w, 11, Alvo::Item(0, i));
    }
    for (q, k) in m.esperando() {
        let i = q.pessoa().capitulos[k].de;
        let pula = ((j.cena.tempo * 3.0 + i as f32).sin() * 1.5) as i32;
        let lado =
            m.esperando().take_while(|x| x.0 != q).filter(|x| x.0.pessoa().capitulos[x.1].de == i).count() as i32;
        rosto(p.c, xs(i) - 6 + lado * 14, (ys(i) - 20 + pula).max(119), q);
    }
    let y = 211;
    p.c.rect(8, y - 3, PAINEL_W - 16, 1, p.t.lifted);
    let nivel = m.nivel(cur);
    let titulo = ["Parada", "Vila", "Cidade", "Cidade grande"][nivel as usize];
    let x = p.c.text(8, y + 3, m.estacao(cur).nome, p.t.fg);
    p.c.text(x + 8, y + 3, titulo, p.leve);
    if l.id == PARANA {
        anos(m, cur, p);
    } else {
        p.c.text_right(PAINEL_W - 8, PE - 11, l.nome, p.leve);
    }
    let feitas = m.vilas[cur];
    let s = match CRESCE.get(nivel as usize) {
        Some(meta) => {
            p.c.rect(8, y + 16, 200, 4, p.t.lifted);
            p.c.rect(8, y + 16, (200 * feitas / meta) as i32, 4, p.t.green);
            format!("{feitas} de {meta} entregas para crescer")
        }
        None => format!("{feitas} entregas"),
    };
    p.c.text(8, y + 25, &s, p.leve);
    if m.lembrancas.contains(&(cur as u8)) {
        p.c.text(8, y + 36, &format!("Na estante: {}", m.estacao(cur).parada.lembranca), p.t.fg);
    }
    let com_anos = m.linha == PARANA;
    let mut yy = y + 3;
    for (q, k) in m.esperando().filter(|x| x.0.pessoa().capitulos[x.1].de == cur) {
        p.c.text(230, yy, &format!("{} espera aqui", q.pessoa().nome), p.t.orange);
        let cap = &q.pessoa().capitulos[k];
        p.c.text(230, yy + 11, &format!("para {}", casa(cap.para).nome), p.leve);
        yy += 24;
    }
    for l in m.trem.iter().filter_map(|c| c.lote.as_ref()).filter(|l| l.destino == cur) {
        if yy < PE - if com_anos { 24 } else { 10 } {
            p.c.text(230, yy, &format!("a caminho: {}", l.nome), p.t.fg);
            yy += 11;
        }
    }
}

// ---- pessoas --------------------------------------------------------------

fn pessoas(j: &Jogo, p: &mut Pincel) {
    let m = &j.mundo;
    let cur = j.cursor.1.min(4);
    for (i, g) in PESSOAS.iter().enumerate() {
        let y = 20 + i as i32 * 46;
        let k = m.capitulos[i];
        p.cartao(6, y, 136, 42, i == cur);
        Figura::de(g.quem).retrato(p.c, 12, y + 7, 1, j.cena.tempo);
        p.c.text(44, y + 8, g.nome, p.t.fg);
        for q in 0..4 {
            let cor = if q < i32::from(k) { p.t.accent } else { p.t.bg };
            p.c.rect(44 + q * 14, y + 24, 11, 4, cor);
        }
        if m.reservado(g.quem) {
            p.c.text(44, y + 31, "reservado", p.t.green);
        }
        p.zona(6, y, 136, 42, Alvo::Item(0, i));
    }
    let g = &PESSOAS[cur];
    let (x, w) = (154, PAINEL_W - 164);
    let k = usize::from(m.capitulos[cur]);
    let mut y = 24;
    p.c.text(x, y, &maiuscula(g.oficio), p.leve);
    y += 14;
    for cap in &g.capitulos[..k.min(4)] {
        let s = format!("{} → {}", casa(cap.de).nome, casa(cap.para).nome);
        p.c.text(x, y, &s, p.t.accent);
        y += 11;
        y += p.c.paragraph(x, y, w, cap.chegada, p.t.fg) * LINE_H + 6;
    }
    let Some(cap) = g.capitulos.get(k) else {
        p.c.paragraph(x, y + 2, w, &format!("Deixou de presente: {}.", g.presente.nome()), p.t.green);
        return;
    };
    if m.trem.iter().filter_map(|c| c.lote.as_ref()).any(|l| l.quem == Some(g.quem)) {
        p.c.paragraph(x, y + 2, w, &format!("Está a bordo, rumo a {}.", casa(cap.para).nome), p.t.orange);
        return;
    }
    let s = format!("Espera em {}, para ir a {}. Pede {}.", casa(cap.de).nome, casa(cap.para).nome, cap.pedido.texto());
    y += 2 + p.c.paragraph(x, y + 2, w, &s, p.t.orange) * LINE_H;
    if let Some(s) = m.passa_em(g.quem) {
        let s =
            if s < 1.0 { "O trem está lá agora.".into() } else { format!("O trem passa lá em {}.", tempo_de(s)) };
        p.c.text(x, y + 2, &s, p.leve);
    } else if !m.em_casa() {
        let s = match (m.ano(), m.reservado(g.quem)) {
            _ if m.linha != PARANA => "Só na linha de Curitiba a Paranaguá.",
            (_, false) => "O trem está em outro ano. Com a reserva, volta a hoje.",
            _ => "O trem vai voltar a hoje num dos próximos túneis.",
        };
        p.c.text(x, y + 2, s, p.leve);
        if m.linha != PARANA {
            return;
        }
    }
    let b = PE - 20;
    let reservado = m.reservado(g.quem);
    let s = if reservado { "Cancelar reserva" } else { "Reservar lugar" };
    p.cartao(x, b, width(s) + 12, 15, true);
    p.c.text(x + 6, b + 4, s, p.t.accent);
    p.zona(x, b, width(s) + 12, 15, Alvo::Tecla(Key::Enter));
    let xx = x + width(s) + 22;
    match m.falta(g.quem) {
        Some(t) => p.c.text(xx, b + 4, &format!("Falta {} no trem.", t.ficha().nome.to_lowercase()), p.t.orange),
        None if reservado => p.c.text(xx, b + 4, "O condutor cuida do embarque.", p.t.green),
        None => 0,
    };
}

/// Cartão-postal do lugar aonde a pessoa chegou.
fn carta(j: &Jogo, q: Quem, k: usize, p: &mut Pincel) {
    let g = q.pessoa();
    let cap = &g.capitulos[k.min(3)];
    const FOTO: i32 = 92;
    let (w, h) = (330, 96 + FOTO);
    let (x, y) = ((PAINEL_W - w) / 2, 32);
    p.zonas.clear();
    p.zona(0, 0, PAINEL_W, PAINEL_H, Alvo::Tecla(Key::Enter));
    p.c.shade(0, 0, PAINEL_W, PAINEL_H, 0x000000, 0.45);
    let n = natural();
    p.c.rect(x, y, w, h, n.white);
    p.c.window(x + 6, y + 6, w - 12, FOTO, |c| j.cena.postal(c, w - 12, FOTO, &j.mundo, cap.para));
    p.c.frame(x + 6, y + 6, w - 12, FOTO, 0xd9c79a);
    let (y, h) = (y + FOTO, h - FOTO);
    Figura::de(q).retrato(p.c, x + 14, y + 16, 2, j.cena.tempo);
    p.c.text(x + 76, y + 14, g.nome, n.ink);
    p.c.text_right(x + w - 14, y + 14, casa(cap.para).nome, n.brown);
    p.c.paragraph(x + 76, y + 30, w - 90, cap.chegada, n.ink);
    if k == 3 {
        p.c.text(x + 76, y + h - 18, &format!("Presente: {}", g.presente.nome()), n.red);
    }
}

/// Retratos de 13×14, desenhados para o jogo. `k` é o tamanho do pixel.
/// Alfinete do mapa: só o rosto, em 13×14.
fn rosto(c: &mut Canvas, x: i32, y: i32, q: Quem) {
    #[rustfmt::skip]
    let (arte, cabelo, pele, roupa): ([&str; 14], Rgb, Rgb, Rgb) = match q {
        Quem::Cida => ([
            "....KKKKK....", "...KhhhhhK...", "..KhhhhhhhK..", "..KhhhhhhhK..", ".KhhsssshhhK.",
            ".KhsssssshhK.", ".KhKKsKKshhK.", ".KhKWKWKshhK.", "..KssssssK...", "..KsssmssK...",
            "...KssssK....", "..KrrwwrrK...", ".KrrrwwrrrK..", ".KrrrrrrrrK.."], 0xb9b4ac, 0xb67a52, 0x96638f),
        Quem::Anselmo => ([
            "...KKKKKKK...", "..KrrrrrrrK..", "..KrrrYrrrK..", ".KKKKKKKKKKK.", "..KhssssshK..",
            "..KssssssshK.", "..KsKsssKsK..", "..KsssSsssK..", "..KshhhhhsK..", "..KhhhmhhhK..",
            "...KhhhhhK...", "..KrrKKKrrK..", ".KrrrrYrrrrK.", ".KrrrrYrrrrK."], 0xe8e2d2, 0xe0ac7e, 0x3f5a78),
        Quem::Teo => ([
            "...KKKKKKK...", "..KhhhhhhhK..", ".KhhhhhhhhhK.", ".KhhhhhhhhhK.", ".KhhsssssshK.",
            "..KsssssssK..", "..KsKsssKsK..", "..KsssSsssK..", "..KsssssssK..", "...KsmmmsK...",
            "...KhhhhhK...", "..KwwKhKwwK..", ".KrrwwwwwrrK.", ".KrrrwwwrrrK."], 0x2b2320, 0x8a5636, 0x4f6e58),
        Quem::Lia => ([
            "...KKKKKKK...", "..KYYYYYYYK..", ".KYYYYYYYYYK.", "KKKKKKKKKKKKK", ".KhhssssshhK.",
            ".KhsssssssHK.", ".KhsKsssKshK.", ".KhsssSssshK.", ".KhssssssshK.", ".KhhssmsshhK.",
            ".KhhKsssKhhK.", "..KrrrsrrrK..", ".KrrGrrrrrrK.", ".KrrrrrrrrrK."], 0x9c4a2c, 0xf0c49a, 0x6b9a62),
        Quem::Nono => ([
            ".............", "....KKKKK....", "..KKhhhhhKK..", ".KhhhhhhhhhK.", ".KhhhhhhhhhK.",
            ".KhsshsshshK.", "..KsKsssKsK..", "..KsssSsssK..", "..KssssssSK..", "..KssmmmssK..",
            "...KsssssK...", "...KrrrrrK...", "..KrwrwrwrK..", "..KrrrrrrrK.."], 0x5a3a24, 0xd79c6c, 0xd88e4f),
    };
    for (j, linha) in arte.iter().enumerate() {
        for (i, ch) in linha.bytes().enumerate() {
            let cor = match ch {
                b'K' => 0x263738,
                b'h' | b'H' => cabelo,
                b's' => pele,
                b'S' => mix(pele, 0x40201a, 0.3),
                b'm' => 0x9b4438,
                b'r' => roupa,
                b'w' | b'W' => 0xf7efd3,
                b'Y' => 0xefc270,
                b'G' => 0xd98fb0,
                _ => continue,
            };
            c.set(x + i as i32, y + j as i32, cor);
        }
    }
}

// ---- bilhete --------------------------------------------------------------

pub const BILHETE: (i32, i32) = (456, 230);

/// Frente do bilhete: a vista mais bonita do dia.
pub fn postal(c: &mut Canvas, x: i32, y: i32, d: &Dia, vista: Option<&Canvas>) {
    let n = natural();
    let (w, h) = BILHETE;
    let (fw, fh) = (w - 16, 104);
    c.window(x, y, w, h, |c| {
        c.rect(0, 0, w, h, 0xfaf4e2);
        match vista {
            Some(v) => {
                let corta = (v.w - fw).max(0) / 2;
                for yy in 0..fh.min(v.h) {
                    for xx in 0..fw.min(v.w) {
                        c.set(8 + xx, 8 + yy, v.px[((yy * v.w) + xx + corta) as usize] & 0xff_ffff);
                    }
                }
            }
            None => {
                c.rect(8, 8, fw, fh, 0xd9e0d4);
                c.text_center(w / 2, 56, "A imagem deste dia não está mais na pasta.", n.brown);
            }
        }
        c.frame(8, 8, fw, fh, 0xd9c79a);
        let legenda = d.postal.as_ref().map_or("", |p| p.legenda.as_str());
        c.text_big(16, 124, &data_extenso(&d.data), n.ink, 2);
        let k = c.paragraph(16, 148, 330, legenda, n.ink);
        let mut yy = 154 + k * LINE_H;
        let mut vistos = Vec::new();
        for v in &d.vistos {
            if !vistos.contains(v) {
                vistos.push(*v);
            }
        }
        for v in vistos.iter().take(3) {
            c.text(16, yy, v.texto(), n.brown);
            yy += LINE_H + 1;
        }
        let s = format!("{:.0} km, {} entregas, {} pessoas", d.km, d.entregas, d.pessoas);
        c.text(16, h - 18, &s, n.brown);
        // Selo com a locomotiva do dia
        let (sx, sy) = (w - 92, 124);
        c.rect(sx, sy, 76, 58, 0xffffff);
        for k in (0..76).step_by(5) {
            c.rect(sx + k, sy, 2, 1, 0xd9c79a);
            c.rect(sx + k, sy + 57, 2, 1, 0xd9c79a);
        }
        for k in (0..58).step_by(5) {
            c.rect(sx, sy + k, 1, 2, 0xd9c79a);
            c.rect(sx + 75, sy + k, 1, 2, 0xd9c79a);
        }
        c.rect(sx + 4, sy + 4, 68, 50, 0xbfd8d4);
        c.rect(sx + 4, sy + 44, 68, 10, 0x7c9c74);
        c.window(sx + 4, sy + 4, 68, 50, |c| {
            c.shift(-(sx + 4), -(sy + 4));
            comboio::retrato_maquina(c, sx - 33, sy + 44, d.maquina.unwrap_or_default());
        });
    });
}

/// O dia inteiro num bilhete. As montanhas são a CPU de cada quarto de hora.
pub fn bilhete(c: &mut Canvas, x: i32, y: i32, d: &Dia, maq: Maquina, trem: &[Carro]) {
    let n = natural();
    let (w, h) = BILHETE;
    let papel = 0xf4e8c8;
    c.window(x, y, w, h, |c| {
        c.rect(0, 0, w, h, papel);
        c.frame(4, 4, w - 8, h - 8, 0xcdb98a);
        c.text_big(14, 12, "CPU EXPRESS", n.ink, 2);
        c.text_right(w - 14, 16, &data_extenso(&d.data), n.brown);
        let (px, py, pw, ph) = (14, 38, w - 28, 104);
        let base = py + ph - 14;
        c.window(px, py, pw, ph, |c| {
            c.shift(-px, -py);
            for k in 0..ph {
                c.rect(px, py + k, pw, 1, mix(0x9cc0c4, 0xf6d9a4, k as f32 / ph as f32));
            }
            c.disc(px + pw - 52, py + 24, 9, 0xf7efd3);
            // Interpola os quartos de hora; horas sem jogo viram planície.
            let alt = |x: i32, desvio: f32| {
                let q = (x - px) as f32 / pw as f32 * 95.0 + desvio;
                let v = |i: i32| d.altura(i.clamp(0, 95) as usize).unwrap_or(0.0).sqrt();
                let (i, f) = (q.floor() as i32, q - q.floor());
                v(i) + (v(i + 1) - v(i)) * f
            };
            for x in px..px + pw {
                let rug = ((x as f32 * 0.9).sin() + (x as f32 * 0.37).cos()) * 1.2;
                let tras = (alt(x, 2.0) * 46.0 + 9.0 + (x as f32 / 31.0).sin() * 4.0) as i32;
                c.rect(x, base - tras, 1, tras + 20, 0xa9b9a0);
                let a = alt(x, 0.0);
                let topo = (a * 66.0 + rug * a * 2.0) as i32 + 3;
                c.rect(x, base - topo, 1, topo + 20, 0x5f8a62);
                let encosta = alt(x + 3, 0.0) < a;
                if encosta {
                    c.rect(x, base - topo + 2, 1, topo, 0x4c7254);
                }
                if a > 0.80 {
                    c.rect(x, base - topo, 1, 5, n.white);
                }
            }
            c.rect(px, base, pw, 20, 0x3f6048);
            c.rect(px, base + 7, pw, 1, n.ink);
            for x in (px..px + pw).step_by(4) {
                c.rect(x, base + 8, 2, 1, n.brown);
            }
            let mut tx = px + 24;
            for t in trem {
                comboio::retrato(c, tx, base + 7, 41, t.tipo, None);
                tx += 45;
            }
            comboio::retrato_maquina(c, tx, base + 7, maq);
        });
        for hora in [0, 6, 12, 18, 24] {
            let s = format!("{hora}h");
            let x = px + pw * hora / 24;
            c.text_center(x.clamp(px + width(&s) / 2, px + pw - width(&s) / 2), py + ph + 4, &s, n.brown);
        }
        let dados = [
            (format!("{:.0}", d.km), "km"),
            (d.entregas.to_string(), "entregas"),
            (d.pessoas.to_string(), "pessoas"),
            (format!("{}◆", d.moedas), "ganhos"),
            (d.comandos.to_string(), "comandos"),
            (d.commits.to_string(), "commits"),
        ];
        for (k, (v, nome)) in dados.iter().enumerate() {
            let x = 14 + k as i32 * 72;
            c.text_big(x, 162, v, n.ink, 2);
            c.text(x, 180, nome, n.brown);
        }
        let mut s = match d.pico() {
            Some((q, a)) => format!("Pico às {}h{:02}: {:.0}% de CPU.", q / 4, q % 4 * 15, a * 100.0),
            None => String::new(),
        };
        if let Some((q, k)) = d.historias.last() {
            let cap = &q.pessoa().capitulos[usize::from(*k).min(3)];
            s += &format!(" {} chegou a {}.", q.pessoa().nome, casa(cap.para).nome);
        }
        for (i, l) in wrap(&s, 70).iter().take(2).enumerate() {
            c.text(14, 198 + i as i32 * 11, l, n.ink);
        }
        // Picote nas laterais
        for yy in (8..h).step_by(12) {
            c.disc(0, yy, 2, 0xcdb98a);
            c.disc(w - 1, yy, 2, 0xcdb98a);
        }
    });
}

pub fn data_extenso(d: &str) -> String {
    const MES: [&str; 12] = [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ];
    let v: Vec<usize> = d.split('-').filter_map(|p| p.parse().ok()).collect();
    match v[..] {
        [a, m @ 1..=12, dia] => format!("{dia} de {} de {a}", MES[m - 1]),
        _ => d.to_string(),
    }
}

// ---- ramais ---------------------------------------------------------------

fn ramais(j: &Jogo, p: &mut Pincel) {
    let ps = &j.mundo.projetos;
    if ps.is_empty() {
        p.c.text(8, 24, "Seus projetos viram ramais: cada commit assenta 1 km de trilho.", p.t.fg);
        p.c.text(8, 44, "Dentro da pasta de um projeto, rode:", p.leve);
        p.c.text(8, 58, "ferrovia projeto .", p.t.accent);
        p.c.text(8, 78, "O jogo lê só as datas dos commits e a lista de versões, neste computador.", p.leve);
        return;
    }
    let ate = ps.iter().filter_map(|x| x.semanas.last()).map(|s| s.0).max().unwrap_or(0).max(j.semana);
    let de = ps.iter().filter_map(|x| x.semanas.first()).map(|s| s.0).min().unwrap_or(ate);
    let de = de.max(ate.saturating_sub(51)).min(ate.saturating_sub(7));
    for (i, pr) in ps.iter().take(6).enumerate() {
        ramal(pr, 20 + i as i32 * 39, de, ate, p);
    }
    if ps.len() > 6 {
        p.c.text_right(PAINEL_W - 8, PE - 10, &format!("e mais {}", ps.len() - 6), p.leve);
    }
}

fn ramal(pr: &Projeto, y: i32, de: u32, ate: u32, p: &mut Pincel) {
    p.c.text(8, y + 8, &clip_text(&pr.nome, 17), p.t.fg);
    let s = if pr.lido { format!("{} km", pr.commits) } else { "lendo...".into() };
    p.c.text(8, y + 20, &s, p.leve);
    let (x0, w) = (118, PAINEL_W - 128);
    let n = (ate - de + 1) as i32;
    let trilho = y + 31;
    let ini = pr.semanas.first().map_or(ate, |s| s.0).max(de);
    let xs = |s: u32| x0 + (s - de) as i32 * w / n;
    p.c.rect(x0, trilho, w, 1, p.t.lifted);
    if pr.semanas.is_empty() {
        return;
    }
    p.c.rect(xs(ini), trilho, x0 + w - xs(ini), 1, p.t.fg);
    for x in (xs(ini)..x0 + w).step_by(4) {
        p.c.rect(x, trilho + 1, 2, 1, p.t.brown);
    }
    let q = natural();
    for (s, c) in pr.semanas.iter().filter(|s| s.0 >= de) {
        // Uma semana parada é campo; uma semana cheia é uma cidade.
        let largo = (w / n).clamp(3, 22);
        let casas = ((*c as f32).sqrt().ceil() as i32).clamp(1, (largo / 3).max(1));
        for k in 0..casas {
            let alto = (4.0 + (*c as f32).sqrt() * 2.6) as i32;
            let h = (alto - (k * 5 + *s as i32) % 5).clamp(4, 27);
            let x = xs(*s) + k * (largo / casas).max(3);
            let cw = (largo / casas - 1).clamp(2, 6);
            p.c.rect(x, trilho - h, cw, h, if k % 2 == 0 { 0xf0dfb4 } else { 0xd9c79a });
            p.c.rect(x, trilho - h, cw, 2, q.red);
            for jy in (trilho - h + 4..trilho - 2).step_by(4) {
                p.c.set(x + 1, jy, q.ink);
            }
        }
    }
}

pub fn maquina_seguinte(m: &Mundo) -> Maquina {
    let i = MAQUINAS.iter().position(|x| *x == m.maquina).unwrap_or(0);
    (1..=MAQUINAS.len())
        .map(|k| MAQUINAS[(i + k) % MAQUINAS.len()])
        .find(|x| m.maquinas.contains(x))
        .unwrap_or_default()
}
