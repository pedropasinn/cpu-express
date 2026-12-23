//! O mesmo jogo da faixa, exposto à página por funções simples e memória compartilhada.
//! Uma linha de execução só: o estado vive num `thread_local`.
use cpu_express::canvas::Canvas;
use cpu_express::game::{Ask, Key};
use cpu_express::rng::Rng;
use ferrovia::ambiente::{Ambiente, Mesa, efeito};
use ferrovia::atlas;
use ferrovia::cena::Vista;
use ferrovia::epoca::{self, Epoca};
use ferrovia::jogo::{Jogo, PAINEL_H, PAINEL_W};
use ferrovia::linha::{PARANA, linhas as todas};
use ferrovia::placas;
use std::cell::RefCell;

struct Palco {
    j: Jogo,
    tela: Vec<u8>,
    onda: Vec<f32>,
    texto: String,
    mesa: Mesa,
    vozes: Vec<(Vec<f32>, usize)>,
    rng: Rng,
}

thread_local! {
    static PALCO: RefCell<Option<Palco>> = const { RefCell::new(None) };
}

fn com<T: Default>(f: impl FnOnce(&mut Palco) -> T) -> T {
    PALCO.with_borrow_mut(|p| p.as_mut().map(f).unwrap_or_default())
}

impl Palco {
    fn pinta(&mut self, px: impl Iterator<Item = (u32, u8)>) -> usize {
        self.tela.clear();
        self.tela.extend(px.flat_map(|(c, a)| [(c >> 16) as u8, (c >> 8) as u8, c as u8, a]));
        self.tela.as_ptr() as usize
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nasce(semente: u32, ano: u32, mes: u32, dia: u32, hora: f32) {
    let mut j = Jogo::novo(None, u64::from(semente));
    j.mundo.hoje(&format!("{ano:04}-{mes:02}-{dia:02}"));
    j.cena.hora = hora;
    j.cena.cpu = 0.2;
    j.cena.assentar(&j.mundo);
    // A página tem o seu próprio mapa: o trem fica na linha que a pessoa escolheu.
    j.mundo.seguir = false;
    j.abrir(true);
    PALCO.with_borrow_mut(|p| {
        *p = Some(Palco {
            j,
            tela: Vec::new(),
            onda: Vec::new(),
            texto: String::new(),
            mesa: Mesa::nova(Ambiente::default()),
            vozes: Vec::new(),
            rng: Rng::new(u64::from(semente)),
        });
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn hora(h: f32) {
    com(|p| p.j.cena.hora = h.clamp(0.0, 23.99));
}

#[unsafe(no_mangle)]
pub extern "C" fn cpu(v: f32) {
    com(|p| p.j.cena.cpu = v.clamp(0.0, 1.0));
}

#[unsafe(no_mangle)]
pub extern "C" fn avancar(dt: f32) {
    com(|p| p.j.avancar(dt));
}

/// Quem olha o painel segura o trem na plataforma; quem só assiste, não.
#[unsafe(no_mangle)]
pub extern "C" fn olhando(sim: u32) {
    com(|p| p.j.painel = sim != 0);
}

/// Paisagem aberta: `w` e `h` em pixels do jogo; devolve RGBA com `w * esc` colunas e `h` linhas.
#[unsafe(no_mangle)]
pub extern "C" fn paisagem(w: i32, h: i32, chao: i32, esc: i32) -> usize {
    com(|p| {
        let v = Vista { w, h, trilho: h - chao, painel: true, foco: None, esc, placar: None };
        let f = p.j.cena.compor(&v, &p.j.mundo);
        p.pinta(f.px.into_iter().map(|c| (c, 255)))
    })
}

/// A faixa como ela aparece na borda da tela.
#[unsafe(no_mangle)]
pub extern "C" fn faixa(w: i32, h: i32, esc: i32) -> usize {
    com(|p| {
        let f = p.j.faixa_fina(w, h, esc);
        p.pinta(f.px.into_iter().map(|c| (c, 255)))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn painel() -> usize {
    com(|p| {
        let mut c = Canvas::new(PAINEL_W, PAINEL_H);
        p.j.desenhar_painel(&mut c);
        p.pinta(c.px.into_iter().map(|c| (c, 255)))
    })
}

/// Código Unicode, ou de 1 a 7 para esquerda, direita, cima, baixo, Enter, Esc e Tab.
#[unsafe(no_mangle)]
pub extern "C" fn tecla(k: u32) -> u32 {
    let k = match k {
        1 => Key::Left,
        2 => Key::Right,
        3 => Key::Up,
        4 => Key::Down,
        5 => Key::Enter,
        6 => Key::Esc,
        7 => Key::Tab,
        // Salvar imagem e som são da página, não do jogo.
        k => match char::from_u32(k) {
            Some(c) if !"sqmn".contains(c) => Key::Char(c),
            _ => return 0,
        },
    };
    com(|p| u32::from(p.j.tecla(k) == Ask::ClosePanel))
}

#[unsafe(no_mangle)]
pub extern "C" fn clique(x: i32, y: i32) {
    com(|p| {
        p.j.clique(x, y);
    });
}

/// Leva o trem até a entrada de uma estação e deixa que ele chegue sozinho.
#[unsafe(no_mangle)]
pub extern "C" fn viajar(i: u32) {
    com(|p| {
        let i = (i as usize).min(p.j.mundo.n() - 1);
        let m = &mut p.j.mundo;
        m.desce = i > 0;
        m.pos = if i == 0 { 1 } else { i - 1 };
        m.parado = None;
        m.ligacao = None;
        m.ofertas.clear();
        for c in &mut m.trem {
            c.lote = None;
        }
        m.vel = 60.0;
        m.feito = m.trecho_km() - 0.34;
        p.j.cartas.clear();
        p.j.pausado = false;
        p.j.cena.assentar(&p.j.mundo);
        p.j.tecla(Key::Char('1'));
        p.j.sons.clear();
    });
}

/// A placa de uma cidade, com fundo transparente. A largura vem de `placa_largura`.
#[unsafe(no_mangle)]
pub extern "C" fn placa(i: u32) -> usize {
    const VAZIO: u32 = 0x01_0203;
    com(|p| {
        let i = (i as usize).min(p.j.mundo.n() - 1);
        let mut c =
            Canvas::new(placas::largura_no_ano(p.j.mundo.estacao(i), p.j.mundo.ano()) + 14, placas::ALTURA + 12);
        c.px.fill(VAZIO);
        placas::no_papel(&mut c, 6, 7, p.j.mundo.estacao(i), p.j.mundo.ano());
        p.pinta(c.px.into_iter().map(|c| if c == VAZIO { (0, 0) } else { (c, 255) }))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn placa_largura(i: u32) -> i32 {
    com(|p| placas::largura_no_ano(p.j.mundo.estacao((i as usize).min(p.j.mundo.n() - 1)), p.j.mundo.ano()) + 14)
}

/// `n` amostras de som a 44,1 kHz; os efeitos pendentes entram na mistura.
#[unsafe(no_mangle)]
pub extern "C" fn som(n: usize, volume: f32) -> usize {
    com(|p| {
        let clima = p.j.cena.ambiente(&p.j.mundo, if p.j.pausado { 0.0 } else { volume });
        p.mesa.alvo(clima);
        for s in std::mem::take(&mut p.j.sons) {
            if p.vozes.len() < 6 {
                p.vozes.push((efeito(s, &clima, &mut p.rng), 0));
            }
        }
        p.onda.clear();
        for _ in 0..n {
            let mut v = 0.0;
            for (som, em) in &mut p.vozes {
                v += som.get(*em).copied().unwrap_or(0.0) * 0.32 * volume;
                *em += 1;
            }
            p.onda.push((v + p.mesa.amostra()).tanh() * 0.8);
        }
        p.vozes.retain(|(d, em)| *em < d.len());
        p.onda.as_ptr() as usize
    })
}

/// Sem som ligado, os efeitos não podem se acumular.
#[unsafe(no_mangle)]
pub extern "C" fn calar() {
    com(|p| p.j.sons.clear());
}

/// Situação do trem em JSON; `texto_tamanho` diz quantos bytes ler.
#[unsafe(no_mangle)]
pub extern "C" fn estado() -> usize {
    com(|p| {
        let m = &p.j.mundo;
        p.texto = serde_json::json!({
            "pos": m.pos, "proxima": m.proxima(), "parado": m.parado.is_some(), "falta": m.falta_s(), "km": m.km,
            "pausado": p.j.pausado, "tunel": p.j.cena.no_tunel(),
        })
        .to_string();
        p.texto.as_ptr() as usize
    })
}

/// Todas as ferrovias do jogo, na ordem de `mudar`.
#[unsafe(no_mangle)]
pub extern "C" fn linhas() -> usize {
    com(|p| {
        let v: Vec<_> = (todas().iter())
            .map(|l| {
                serde_json::json!({
                    "nome": l.nome, "anos": l.id == PARANA, "regiao": l.regiao as usize, "rota": l.rota, "nota": l.nota,
                    "km": l.km(), "paradas": l.n(), "atual": l.id == p.j.mundo.linha,
                })
            })
            .collect();
        p.texto = serde_json::Value::from(v).to_string();
        p.texto.as_ptr() as usize
    })
}

/// Leva o trem a um dos anos da linha: 0 é 1885 e 3 é hoje. Quem está na página vê na hora, sem túnel.
#[unsafe(no_mangle)]
pub extern "C" fn ano(k: u32) {
    com(|p| {
        let e = Epoca::TODAS.get(k as usize).copied().unwrap_or_default();
        let m = &mut p.j.mundo;
        (m.epoca, m.ano_fixo, m.outro_ano) = (e, Some(e), None);
        p.j.cena.assentar(&p.j.mundo);
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn mudar(k: u32) {
    com(|p| {
        if let Some(l) = todas().get(k as usize) {
            p.j.mundo.mudar_de_linha(l.id);
            p.j.cena.assentar(&p.j.mundo);
        }
    });
}

/// O mapa da região da linha `k`, com ela acesa.
#[unsafe(no_mangle)]
pub extern "C" fn mapa(k: u32, w: i32, h: i32) -> usize {
    com(|p| {
        let Some(l) = todas().get(k as usize) else { return 0 };
        let mut c = Canvas::new(w, h);
        let m = &p.j.mundo;
        let trem = (l.id == m.linha).then(|| (m.aqui().lon, m.aqui().lat));
        atlas::mapa(&mut c, w, h, l.regiao, l.id, trem, p.j.cena.tempo);
        p.pinta(c.px.into_iter().map(|c| (c, 255)))
    })
}

/// As estações da linha atual e o que há em cada uma, para a página não repetir à mão o que já está no jogo.
#[unsafe(no_mangle)]
pub extern "C" fn linha() -> usize {
    com(|p| {
        let ano = p.j.mundo.ano();
        let v: Vec<_> = (p.j.mundo.l().estacoes.iter())
            .map(|e| {
                let q = &e.parada;
                let antigo = epoca::morador(e, ano).map(|a| a.0);
                let morador = antigo.map_or(q.morador, |a| a.nome);
                let falas = antigo.map_or(&q.falas[..], |a| &a.falas[..]);
                serde_json::json!({
                    "nome": e.nome, "km": e.km, "morador": morador, "falas": falas,
                    "lembranca": q.lembranca, "conta": q.conta,
                })
            })
            .collect();
        p.texto = serde_json::Value::from(v).to_string();
        p.texto.as_ptr() as usize
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn texto_tamanho() -> usize {
    com(|p| p.texto.len())
}
