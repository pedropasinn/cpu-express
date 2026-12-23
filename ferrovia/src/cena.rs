//! A paisagem em movimento, igual na faixa e no painel.
use crate::ambiente::Ambiente;
use crate::camadas::{Fino, Olhar, passo};
use crate::comboio::{self, Marcha};
pub use crate::comboio::{MAQUINA, PASSO};
use crate::epoca::Epoca;
use crate::estacoes::{self, Espera, PLATAFORMA};
use crate::figura::{Figura as Pessoa, Pose};
use crate::gente;
use crate::historias::Quem;
use crate::momentos::{MOMENTOS, Momento};
use crate::mundo::{Mundo, PARADA};
use crate::paisagem::{self, Lugar, Tela, onda, sol_baixo};
use crate::placas::letras;
use crate::trem::{Carro, Especie};
use crate::vista::{self, Flora};
use cpu_express::art::Weather;
use cpu_express::canvas::{Canvas, width};
use cpu_express::rng::{Rng, hash};
use cpu_express::sprites::natural;
use cpu_express::theme::{Rgb, Theme, mix};

struct Fumo {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    vida: f32,
    max: f32,
    r: f32,
    cor: Rgb,
}

struct Selo {
    x: f32,
    y: f32,
    texto: String,
    cor: Rgb,
    vida: f32,
}

/// Comando real em andamento, engatado na cauda.
pub struct Comando {
    pub id: u64,
    pub nome: String,
    pub desde: std::time::Instant,
}

#[derive(Clone, Copy, PartialEq)]
enum Figura {
    Quem(Quem),
    Gente(i64),
    Carga(Especie),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Papel {
    Sobe,
    Desce,
    /// Vai até a porta do vagão e aguarda o embarque desta espécie.
    Espera(Especie),
}

/// Alguém a pé entre a plataforma e o vagão. Posições contadas a partir da cauda do trem.
struct Andante {
    quem: Figura,
    carro: usize,
    de: f32,
    para: f32,
    t: f32,
    papel: Papel,
    /// Onde estava o mundo: depois da partida, quem ficou fica preso ao chão.
    chao: f64,
}

impl Andante {
    fn x(&self) -> f32 {
        let anda = (self.t.max(0.0) * 44.0).min((self.para - self.de).abs());
        self.de + anda * (self.para - self.de).signum()
    }
    fn chegou(&self) -> bool {
        (self.x() - self.para).abs() < 0.5
    }
}

pub struct Cena {
    pub hora: f32,
    pub cpu: f32,
    pub memoria: f32,
    pub tempo: f32,
    /// Segundos entre o último passo da simulação e o quadro que vai para a tela.
    pub adiante: f32,
    dist: f64,
    parado: f32,
    agora: Weather,
    depois: Weather,
    troca: f32,
    /// Lugares correspondentes a `agora` e `depois`, para o fundo.
    lugar: [Lugar; 2],
    fumo: Vec<Fumo>,
    folga: f32,
    selos: Vec<Selo>,
    pub aviso: Option<(String, Rgb, f32)>,
    pub comandos: Vec<Comando>,
    rng: Rng,
    cor: Theme,
    /// Trem que vem no sentido contrário: posição na tela e sorteio.
    cruza: Option<(f32, u64)>,
    proximo: f32,
    andantes: Vec<Andante>,
    /// O que está acontecendo, e há quanto tempo; negativo enquanto não começa.
    pub momento: Option<(Momento, f32)>,
    /// Raridades que acabaram de passar, para o diário.
    pub vistos: Vec<Momento>,
    /// Boca e saída, em pixels do mundo.
    tunel: Option<(f64, f64)>,
    /// As duas estações do trecho e o ponto do mundo em que cada uma está fincada.
    marcos: [(usize, f64); 2],
    sorteio: f32,
}

pub struct Vista {
    pub w: i32,
    pub h: i32,
    pub trilho: i32,
    pub painel: bool,
    /// Vagão que a câmera do painel acompanha quando o trem não cabe inteiro.
    pub foco: Option<usize>,
    /// Pixels da tela por pixel do jogo.
    pub esc: i32,
    /// Placar da faixa: pausado e quem chama.
    pub placar: Option<(bool, Option<String>)>,
}

impl Default for Cena {
    fn default() -> Self {
        Self {
            hora: 12.0,
            cpu: 0.0,
            memoria: 0.0,
            tempo: 0.0,
            adiante: 0.0,
            dist: 0.0,
            parado: 9.0,
            agora: Weather::Clear,
            depois: Weather::Clear,
            troca: 1.0,
            lugar: [Lugar {
                vista: vista::Vista::Metropole,
                epoca: Epoca::Hoje,
                semente: 0,
                flora: Flora::Sul,
                neve: false,
                plano: false,
                europa: false,
                frio: false,
                nivel: 0,
                clima: Weather::Clear,
                var: 0,
                mes: 12,
            }; 2],
            fumo: Vec::new(),
            folga: 0.0,
            selos: Vec::new(),
            aviso: None,
            comandos: Vec::new(),
            rng: Rng::new(5),
            cor: natural(),
            cruza: None,
            proximo: 25.0,
            andantes: Vec::new(),
            momento: None,
            vistos: Vec::new(),
            tunel: None,
            marcos: [(usize::MAX, 0.0); 2],
            sorteio: 7.0,
        }
    }
}

/// Terço do trecho em que o trem está. Tudo o que muda na paisagem muda junto, nessas divisas.
fn parte(m: &Mundo) -> i64 {
    (m.feito / m.trecho_km() * 3.0).clamp(0.0, 2.0) as i64
}

fn mes(m: &Mundo) -> u8 {
    m.dia.data.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(12)
}

/// O mesmo trecho muda de humor a cada dia.
fn lugar_do_dia(m: &Mundo, trecho: usize, perto: usize) -> Lugar {
    let dia = m.dia.data.bytes().fold(3i64, |a, b| a * 31 + i64::from(b));
    let mes = mes(m);
    // Viagem longa, humor que muda: três partes por trecho, nunca duas iguais seguidas.
    let parte = if m.desce { parte(m) } else { 2 - parte(m) };
    let l = m.l();
    let semente = l.semente(trecho);
    let var = ((hash(dia, 500 + semente) as i64 % 4 + parte * [1, 3][(hash(dia, 540) % 2) as usize]) % 4) as u8;
    Lugar {
        vista: l.vista(trecho),
        epoca: m.ano(),
        semente,
        flora: l.flora(trecho),
        neve: l.neva(trecho, mes),
        plano: l.plano(trecho),
        europa: l.regiao == crate::linha::Regiao::Europa,
        // O Mediterrâneo é ameno; do outro lado do Atlântico, a mesma latitude neva.
        frio: l.estacoes[trecho].lat > if l.regiao == crate::linha::Regiao::Europa { 47.0 } else { 35.5 },
        nivel: m.nivel(perto),
        clima: Weather::Clear,
        var,
        mes,
    }
}

fn espera(m: &Mundo, i: usize) -> Espera {
    let mut e = Espera {
        pessoas: m.esperando().filter(|(q, k)| q.pessoa().capitulos[*k].de == i).map(|x| x.0).collect(),
        reservas: m.reservas.clone(),
        gente: 2 + u32::from(m.nivel(i)),
        cargas: Vec::new(),
        resta: m.parado.filter(|_| i == m.pos),
        lembranca: m.lembrancas.contains(&(i as u8)),
    };
    // Um pouco de carga encostada, sempre a mesma: quem embarca sai do prédio quando o trem chega.
    let r = hash(m.estacao(i).semente(), 733);
    if r.is_multiple_of(2) {
        e.cargas.push([Especie::Caixas, Especie::Malote, Especie::Granel, Especie::Liquido][(r >> 4) as usize % 4]);
    }
    e
}

/// A porta de embarque de um vagão, contada da cauda.
fn porta(m: &Mundo, carro: usize) -> f32 {
    let dx = m.trem.get(carro).map_or(29, |c| comboio::porta_de(c.tipo));
    (carro as i32 * PASSO + dx) as f32
}

pub fn comprimento(m: &Mundo) -> i32 {
    m.trem.len() as i32 * PASSO + MAQUINA
}

/// Onde começa a cauda do trem numa janela de largura `w`.
fn camera(w: i32, comp: i32, foco: Option<usize>) -> i32 {
    if comp + 100 <= w {
        (w - comp - 92) / 2
    } else {
        // Trem maior que a janela: mostra a frente, ou o vagão escolhido.
        let frente = w - comp - 100;
        foco.map_or(frente, |i| (w / 2 - i as i32 * PASSO - PASSO / 2).clamp(frente, 6))
    }
}

impl Cena {
    /// Quanto da água rasa está à vista, de 0 a 1. Só muda quando o trecho muda.
    pub fn cheia(&self) -> f32 {
        let [de, para] = self.lugar.map(|l| f32::from(u8::from(l.vista.alagado())));
        de + (para - de) * self.troca
    }

    /// Vagões visíveis no painel: índice, posição e largura.
    pub fn vagoes(&self, w: i32, m: &Mundo) -> Vec<(usize, i32, i32)> {
        let cam = camera(w, comprimento(m), None);
        (0..m.trem.len()).map(|i| (i, cam + i as i32 * PASSO, PASSO - 4)).collect()
    }
    fn clima(&self, m: &Mundo) -> Weather {
        let i = m.trecho();
        let dia = m.dia.data.bytes().fold(7i64, |a, b| a * 31 + i64::from(b));
        // Memória no limite vira tempestade; fora isso, o tempo muda por trecho e por dia.
        if self.memoria > 0.90 || matches!(self.momento, Some((Momento::Temporal, t)) if t >= 0.0) {
            Weather::Thunderstorm
        } else {
            let r = hash(dia, m.l().semente(i) * 3 + i64::from(parte(m) == 2) + 90) % 12;
            m.vista().tempo(r, m.l().neva(i, mes(m)))
        }
    }

    fn lugar(&self, m: &Mundo) -> Lugar {
        let perto = if parte(m) == 0 { m.pos } else { m.proxima() };
        Lugar { clima: self.clima(m), ..lugar_do_dia(m, m.trecho(), perto) }
    }

    pub fn aqui(&self) -> Lugar {
        self.lugar[1]
    }

    /// Abre já na paisagem certa, sem travessia.
    pub fn assentar(&mut self, m: &Mundo) {
        self.tunel = None;
        self.baldear(m);
    }

    /// Outra linha, sem travessia: de surpresa, ou no escuro do túnel.
    pub fn baldear(&mut self, m: &Mundo) {
        self.andantes.clear();
        (self.cruza, self.momento) = (None, None);
        for q in &mut self.marcos {
            q.0 = usize::MAX;
        }
        self.depois = self.clima(m);
        self.agora = self.depois;
        self.lugar = [self.lugar(m); 2];
        self.troca = 1.0;
    }

    pub fn passo(&mut self, dt: f32, m: &Mundo) {
        self.tempo += dt;
        self.dist += f64::from(m.vel * dt);
        self.parado = if m.parado.is_some() { self.parado + dt } else { 0.0 };
        let alvo = self.clima(m);
        let lugar = self.lugar(m);
        if self.troca >= 1.0 && (alvo != self.depois || lugar != self.lugar[1]) {
            self.agora = self.depois;
            self.depois = alvo;
            self.lugar = [self.lugar[1], lugar];
            self.troca = 0.0;
        }
        self.troca = (self.troca + dt / 5.0).min(1.0);
        for a in &mut self.andantes {
            a.t += dt;
        }
        let (dist, parado) = (self.dist, m.parado.is_some());
        // Quem tem nome fica na plataforma depois de descer, para acenar; quem não embarcou, também.
        self.andantes.retain(|a| {
            let fica = a.papel != Papel::Desce || matches!(a.quem, Figura::Quem(_));
            match a.papel {
                Papel::Sobe => parado && !a.chegou(),
                _ => dist - a.chao < 1500.0 && (fica || !a.chegou()),
            }
        });
        self.marcar(m);
        if m.vel > 20.0 {
            self.sorteio -= dt;
            if self.sorteio <= 0.0 {
                self.sorteio = 45.0;
                self.sortear(m);
            }
        }
        if let Some((q, t)) = &mut self.momento {
            let antes = *t;
            *t += dt;
            if antes < 3.0 && *t >= 3.0 {
                self.vistos.push(*q);
            }
            if *t > q.dura() {
                // Depois do temporal, se ainda é dia, vem o arco.
                self.momento = (*q == Momento::Temporal && !self.noite()).then_some((Momento::ArcoIris, -3.0));
            }
        }
        if self.tunel.is_some_and(|(_, b)| b < self.dist - 200.0) {
            self.tunel = None;
        }
        self.proximo -= dt;
        if let Some((x, _)) = &mut self.cruza {
            *x -= (m.vel + 62.0) * dt;
            if *x < -1400.0 {
                self.cruza = None;
                self.proximo = self.rng.range(70.0, 160.0);
            }
        } else if self.proximo <= 0.0 && self.tunel.is_none() && self.lugar[1].vista.dupla() {
            self.cruza = Some((1500.0, self.rng.range(1.0, 60000.0) as u64));
        }
        if let Some(a) = &mut self.aviso {
            a.2 -= dt;
            if a.2 <= 0.0 {
                self.aviso = None;
            }
        }
        if let Some((cx, cy)) = m.tracao().chamine() {
            // Fumaça segue a CPU: em repouso, um fio; compilando, uma nuvem.
            // Na subida da serra a máquina bufa, com CPU ou sem.
            self.folga += dt * (2.0 + 26.0 * self.cpu + 9.0 * m.esforco()) * (0.35 + m.vel / 90.0);
            let x = (cx + m.trem.len() as i32 * PASSO) as f32;
            while self.folga >= 1.0 {
                self.folga -= 1.0;
                let (vx, vy) = (-m.vel * 0.62 + self.rng.range(-4.0, 2.0), self.rng.range(1.0, 7.0));
                let cor = mix(0xfff8e6, 0x6a6866, self.cpu * self.rng.range(0.2, 0.9));
                let vida = self.rng.range(1.8, 4.2);
                self.solta(x, cy as f32, vx, vy, vida, cor);
                if self.cpu > 0.75 && self.rng.chance(0.5) {
                    let v = self.rng.range(-16.0, 16.0);
                    self.solta(x, cy as f32, v, 26.0, 0.5, self.cor.orange);
                }
            }
        }
        for f in &mut self.fumo {
            f.vida -= dt;
            f.x += f.vx * dt;
            f.y += f.vy * dt;
            f.vx *= 1.0 - 0.25 * dt;
            f.r = (f.r + 2.1 * dt).min(6.5);
        }
        self.fumo.retain(|f| f.vida > 0.0);
        for s in &mut self.selos {
            s.vida -= dt;
            s.y += 9.0 * dt;
        }
        self.selos.retain(|s| s.vida > 0.0);
    }

    fn solta(&mut self, x: f32, y: f32, vx: f32, vy: f32, vida: f32, cor: Rgb) {
        if self.fumo.len() < 260 {
            self.fumo.push(Fumo { x, y, vx, vy, vida, max: vida, r: 1.0, cor });
        }
    }

    fn noite(&self) -> bool {
        !(5.8..19.4).contains(&self.hora)
    }

    /// Fixa as estações no chão uma vez só: somar passos miúdos as faria escorregar um pixel.
    fn marcar(&mut self, m: &Mundo) {
        let alvo = [(m.pos, -m.feito * m.px_km()), (m.proxima(), m.falta_km() * m.px_km())];
        for (marco, (i, dx)) in self.marcos.iter_mut().zip(alvo) {
            let x = self.dist + f64::from(dx);
            if marco.0 != i || (marco.1 - x).abs() > 3.0 {
                *marco = (i, x.round());
            }
        }
    }

    /// De tempos em tempos se decide o que o caminho vai mostrar.
    fn sortear(&mut self, m: &Mundo) {
        if m.ligacao.is_some() || m.feito < 0.0 {
            return;
        }
        let l = self.lugar[1];
        let falta = m.falta_km() * m.px_km();
        let longo = self.rng.range(520.0, 860.0);
        if l.vista.montanha()
            && !l.plano
            && falta > 1000.0 + longo
            && self.cruza.is_none()
            && self.tunel.is_none()
            && self.rng.chance(0.40)
        {
            self.entrar_no_tunel(longo);
        } else if self.momento.is_none() && self.rng.chance(0.015) {
            let noite = self.noite();
            let v: Vec<Momento> = MOMENTOS.into_iter().filter(|q| q.cabe(l, noite)).collect();
            self.momento = self.rng.pick(&v).map(|q| (q, -9.0));
        }
    }

    pub fn entrar_no_tunel(&mut self, longo: f32) {
        let a = self.dist + 1320.0;
        self.tunel = Some((a, a + f64::from(longo)));
        self.proximo = self.proximo.max(60.0);
    }

    /// O túnel entre duas linhas: começa logo depois da beira da tela e a cobre inteira na troca.
    pub fn sair_da_linha(&mut self, m: &Mundo) {
        let largo = f64::from(m.largura);
        let a = self.dist + largo + 90.0;
        self.tunel = Some((a, a + largo + 110.0));
        self.cruza = None;
        self.proximo = 90.0;
    }

    pub fn no_tunel(&self) -> bool {
        self.tunel.is_some_and(|(a, b)| a < self.dist + 700.0 && b > self.dist + 300.0)
    }

    /// Alguém vai da plataforma ao vagão, ou desce e volta para ela.
    pub fn caminha(&mut self, quem: Quem, carro: usize, sobe: bool, m: &Mundo) {
        let papel = if sobe { Papel::Sobe } else { Papel::Desce };
        self.anda(Figura::Quem(quem), carro, papel, 1.0, if sobe { 5 } else { 30 }, m);
    }

    fn anda(&mut self, quem: Figura, carro: usize, papel: Papel, espera: f32, lugar: i32, m: &Mundo) {
        let porta = porta(m, carro);
        let banco = (comprimento(m) + 8 + lugar) as f32;
        let (de, para) = match papel {
            Papel::Desce => (porta, banco),
            _ => (banco, porta),
        };
        self.andantes.push(Andante { quem, carro, de, para, t: -espera, papel, chao: self.dist });
    }

    /// O trem encostou: cada grupo sai do prédio e vai esperar na porta do vagão que o levará.
    pub fn receber(&mut self, m: &Mundo) {
        for (n, (carro, especie, quantos)) in m.previsao().into_iter().enumerate() {
            let k = self.rng.range(0.0, 9000.0) as i64;
            let gente = if especie.gente() { 2 + (quantos / 8).min(3) as i64 } else { 1 };
            for i in 0..gente {
                let quem = if especie.gente() { Figura::Gente(k + i) } else { Figura::Carga(especie) };
                let quando = 1.2 + n as f32 * 1.1 + i as f32 * 0.35;
                self.anda(quem, carro, Papel::Espera(especie), quando, 22 + n as i32 * 7 + i as i32 * 5, m);
                if let Some(a) = self.andantes.last_mut() {
                    // Em fila ao lado da porta, sem tapá-la
                    a.para += if especie.gente() { 6.0 + i as f32 * 7.0 } else { 4.0 };
                }
            }
        }
    }

    /// Um grupo ou uma carga comum entre a plataforma e o vagão, um atrás do outro.
    pub fn movimento(&mut self, especie: Especie, carro: usize, sobe: bool, m: &Mundo) {
        if sobe {
            // Quem já esperava na porta sobe dali mesmo.
            let fila = |a: &Andante| a.papel == Papel::Espera(especie) && a.chao == self.dist;
            let de_quem = |a: &Andante| fila(a) && a.carro == carro;
            let certo = self.andantes.iter().any(de_quem);
            let vagao = if certo { Some(carro) } else { self.andantes.iter().find(|a| fila(a)).map(|a| a.carro) };
            if let Some(v) = vagao {
                let (dist, porta, mut n) = (self.dist, porta(m, carro), 0.0);
                for a in &mut self.andantes {
                    if a.papel == Papel::Espera(especie) && a.chao == dist && a.carro == v {
                        (a.de, a.para, a.t) = (a.x(), porta, -n * 0.45);
                        (a.papel, a.carro) = (Papel::Sobe, carro);
                        n += 1.0;
                    }
                }
                return;
            }
        }
        let papel = if sobe { Papel::Sobe } else { Papel::Desce };
        if especie.gente() {
            let k = self.rng.range(0.0, 9000.0) as i64;
            for i in 0..4 {
                let quando = 0.4 + i as f32 * 0.55;
                self.anda(Figura::Gente(k + i), carro, papel, quando, 20 + i as i32 * 9, m);
            }
        } else {
            for i in 0..2 {
                self.anda(Figura::Carga(especie), carro, papel, 0.4 + i as f32 * 1.6, 66 - i * 18, m);
            }
        }
    }

    /// O maquinista puxa a corda: uma nuvem branca sai da chaminé.
    pub fn apitar(&mut self, m: &Mundo) {
        let (cx, cy) = m.tracao().chamine().unwrap_or((60, 26));
        let x = (cx + m.trem.len() as i32 * PASSO) as f32;
        for _ in 0..22 {
            let (vx, vy) = (self.rng.range(-14.0, 14.0) - m.vel * 0.4, self.rng.range(6.0, 24.0));
            let vida = self.rng.range(0.7, 1.9);
            self.solta(x, cy as f32, vx, vy, vida, 0xffffff);
        }
    }

    /// O que se ouve daqui.
    pub fn ambiente(&self, m: &Mundo, volume: f32) -> Ambiente {
        let v = self.lugar[1].vista;
        let liga = |b: bool| if b { 1.0 } else { 0.0 };
        Ambiente {
            volume,
            vel: m.vel,
            vapor: if m.tracao().a_vapor() { 1.0 } else { 0.25 },
            esforco: m.esforco(),
            chuva: match self.depois {
                Weather::Rain => 0.7,
                Weather::Thunderstorm => 1.2,
                _ => 0.0,
            },
            agua: liga(v.agua()),
            mar: liga(v.mar()),
            mata: if v.mata() { 1.0 } else { 0.5 },
            noite: liga(self.noite()),
            tunel: liga(self.no_tunel()),
            diesel: liga(m.tracao() == crate::historias::Maquina::Porto),
            madeira: liga(m.ano() < Epoca::Sessenta),
        }
    }

    /// Quanto vale guardar esta vista, e o que escrever embaixo dela.
    pub fn beleza(&self, m: &Mundo) -> (i32, String) {
        if self.troca < 1.0 || self.no_tunel() || self.memoria > 0.90 {
            return (0, String::new());
        }
        let onde = if m.parado.is_some() {
            m.aqui().nome.to_string()
        } else {
            format!("Entre {} e {}", m.estacao(m.trecho()).nome, m.estacao(m.trecho() + 1).nome)
        };
        let mut nota = 1 + self.lugar[1].vista.beleza();
        if m.parado.is_some() && !self.andantes.is_empty() {
            nota += 1;
        }
        let onde = if m.ano() == Epoca::Hoje { onde } else { format!("{onde}, {}", m.ano().nome()) };
        let mut s = format!("{onde}, {}h{:02}.", self.hora as i32, (self.hora.fract() * 60.0) as i32);
        nota += (sol_baixo(self.hora, self.lugar[1].clima) * 3.0) as i32;
        if self.cruza.is_some_and(|(x, _)| x > -700.0 && x < 700.0) {
            nota -= 3;
        }
        if let Some(q) = m.trem.iter().filter_map(|c| c.lote.as_ref()).find_map(|l| l.quem) {
            nota += 2;
            s += &format!(" {} a bordo.", q.pessoa().nome);
        }
        if let Some((q, t)) = self.momento
            && t > 5.0
            && t < q.dura() - 5.0
        {
            nota += 6;
            s += &format!(" {}", q.texto());
        }
        (nota, s)
    }

    pub fn moedas(&mut self, carro: usize, n: u32) {
        self.selos.push(Selo {
            x: carro as f32 * PASSO as f32 + 29.0,
            y: 26.0,
            texto: format!("+{n}◆"),
            cor: self.cor.yellow,
            vida: 2.2,
        });
    }

    pub fn avisar(&mut self, texto: String, bom: bool) {
        self.aviso = Some((texto, if bom { self.cor.green } else { self.cor.red }, 7.0));
    }

    pub fn desenhar(&self, c: &mut Canvas, v: &Vista, m: &Mundo) {
        let f = self.compor(v, m);
        for y in 0..v.h {
            for x in 0..v.w {
                c.set(x, y, f.px[(y * f.w + x * f.esc) as usize] & 0xff_ffff);
            }
        }
    }

    /// Nada corre pela janela: o trem está parado e nenhum outro passa.
    pub fn quieta(&self, m: &Mundo) -> bool {
        m.vel.abs() < 0.01 && self.cruza.is_none()
    }

    pub fn compor(&self, v: &Vista, m: &Mundo) -> Fino {
        let t = &self.cor;
        let terra = if self.troca < 0.5 { &self.agora } else { &self.depois };
        let k = self.troca;
        let k = k * k * (3.0 - 2.0 * k);
        // A simulação anda em passos; o quadro mostra o instante exato entre dois deles.
        let resto = f64::from(m.vel * self.adiante);
        let dist = self.dist + resto;
        let tempo = self.tempo + self.adiante;
        let olhar =
            |l: Lugar, clima: Weather| Olhar { w: v.w, h: v.h, trilho: v.trilho, l, clima, tempo, hora: self.hora };
        let destino = self.lugar[usize::from(k > 0.0)];
        let o = olhar(destino, *terra);
        o.comeca();
        let mut alvo = Fino::novo(v.w, v.h, v.esc);
        paisagem::compor(&mut alvo, &olhar(destino, destino.clima), dist);
        if k > 0.0 && k < 1.0 {
            let mut antes = Fino::novo(v.w, v.h, v.esc);
            paisagem::compor(&mut antes, &olhar(self.lugar[0], self.lugar[0].clima), dist);
            alvo.mistura(&antes, 1.0 - k);
        }
        let comp = comprimento(m);
        // A estação fica logo à frente da máquina parada.
        let cam = camera(v.w, comp, v.foco);
        let plataforma = cam + comp + 8;
        if let Some((x, s)) = self.cruza.filter(|_| self.lugar[1].vista.dupla()) {
            let x = f64::from(x - (m.vel + 62.0) * self.adiante) - f64::from((1280 - v.w).max(0) / 2);
            let andou = f64::from(tempo) * -62.0;
            o.camada(&mut alvo, 20, -x, 0.05, |t, de| {
                let mut t = t.realcada();
                comboio::cruzando(&mut t, -de as i32, v.trilho - 3, s, Marcha { dist: andou, vel: 62.0, cpu: 0.4 });
            });
        }
        for (k, (i, dx)) in
            [(m.pos, -m.feito * m.px_km()), (m.proxima(), m.falta_km() * m.px_km())].into_iter().enumerate()
        {
            // Entre duas linhas só existe a ponta: a de onde se sai ou a de onde se chega.
            if k == 1 && (m.ligacao.is_some() || m.feito < 0.0) {
                continue;
            }
            // A estação é um ponto fixo do mundo, preso ao mesmo chão que a via.
            let fixo = self.marcos.iter().find(|q| q.0 == i).map_or(self.dist + f64::from(dx), |q| q.1);
            let ponto = fixo.round() as i64 + i64::from(plataforma);
            let x = (ponto - dist as i64) as i32;
            if x < -330 || x > v.w + 80 {
                continue;
            }
            let id = 30 + k as u32 + 2 * i as u32;
            let mut e = espera(m, i);
            // Quem está a pé não está também no banco.
            e.pessoas.retain(|q| !self.andantes.iter().any(|a| a.quem == Figura::Quem(*q)));
            o.camada(&mut alvo, id, dist, 0.1, |t, de| {
                estacoes::desenhar(t, (ponto - de) as i32, v.trilho, m.estacao(i), &e)
            });
        }
        self.momento_ao_fundo(&mut alvo, &o, dist);
        let dentro =
            self.tunel.map(|(a, b)| ((a - dist) as i32, (b - dist) as i32)).filter(|(a, b)| *b > 0 && *a < v.w);
        if let Some((a, b)) = self.tunel.filter(|_| self.tunel.is_some_and(|(a, _)| a - dist < f64::from(v.w + 90))) {
            o.camada(&mut alvo, 52, dist, 5.0, |t, de| tunel(t, v.trilho, de, a as i64, b as i64));
        }
        let mut frente = self.trem(v, m, &o, dist, cam, comp, false);
        if let Some((a, b)) = dentro {
            // Lá dentro é noite, coluna por coluna, conforme a boca engole o trem.
            let noite = self.trem(v, m, &Olhar { hora: 0.0, clima: Weather::Clear, ..o }, dist, cam, comp, true);
            for y in 0..v.h {
                let (de, ate) = (a.max(0), b.min(v.w));
                if de < ate {
                    let i = (y * v.w) as usize;
                    frente[i + de as usize..i + ate as usize]
                        .copy_from_slice(&noite[i + de as usize..i + ate as usize]);
                }
            }
        }
        alvo.cobre(&frente, v.w);
        self.cais(&mut alvo, v, m, &o, dist, cam, comp);
        frente.fill(0);
        let mut t2 = Tela::nova(&mut frente, v.w, v.h, *terra, tempo, self.hora);
        {
            let c = &mut t2;
            for s in &self.selos {
                let x = cam + s.x as i32 - width(&s.texto) / 2;
                contorno(c, x, (v.trilho - s.y as i32 - 8).max(1), &s.texto, s.cor, t.ink);
            }
            for (k, e) in self.comandos.iter().take(3).enumerate() {
                let s = e.desde.elapsed().as_secs();
                let texto = format!("{} {}:{:02}", e.nome, s / 60, s % 60);
                let x = (cam - 4 - width(&texto)).max(4);
                etiqueta(c, x, v.trilho - 34 + k as i32 * 11 - 11, &texto, t.yellow, t.ink);
            }
            if *terra == Weather::Thunderstorm && hash((self.tempo * 7.0) as i64, 17).is_multiple_of(61) {
                sombra(c, 0, 0, v.w, v.h, t.white, 0.25);
            }
            if let Some((texto, cor, resta)) = &self.aviso {
                let w = width(texto) + 14;
                let y = 3 - ((0.3 - resta).max(0.0) * 60.0) as i32;
                let x = (v.w - w) / 2;
                sombra(c, x, y, w, 13, *cor, 1.0);
                sombra(c, x + 1, y + 1, w - 2, 11, t.ink, 1.0);
                letras(c, x + 7, y + 3, texto, t.white);
            }
            if let Some((pausado, chama)) = &v.placar {
                self.placar(c, v, m, *pausado, chama.as_deref());
            }
        }
        alvo.cobre(&frente, v.w);
        alvo
    }

    /// Na frente do trem: a plataforma onde ele encosta e quem anda por ela, presos ao chão.
    #[allow(clippy::too_many_arguments)]
    fn cais(&self, alvo: &mut Fino, v: &Vista, m: &Mundo, o: &Olhar, dist: f64, cam: i32, comp: i32) {
        for (k, (i, x)) in self.marcos.into_iter().enumerate() {
            if i >= m.n() || k == 1 && (m.ligacao.is_some() || m.feito < 0.0) {
                continue;
            }
            let ate = x.round() as i64 + i64::from(cam + comp + 8 + PLATAFORMA + 8);
            let de = ate - i64::from(comp + PLATAFORMA + 16 + 40);
            let tela = |q: i64| (q - dist as i64) as i32;
            if tela(ate) < 0 || tela(de) > v.w + 80 {
                continue;
            }
            o.camada(alvo, 200 + k as u32 + 2 * i as u32, dist, 0.1, |t, w| {
                estacoes::cais(&mut t.realcada(), (de - w) as i32, (ate - w) as i32, v.trilho, m.estacao(i));
            });
        }
        let molde = o.molde().realce();
        // Vão entre os trilhos do prédio e a plataforma: a travessia é uma descida suave.
        let piso = |x: f32| {
            let k = ((x - comp as f32 + 4.0) / 16.0).clamp(0.0, 1.0);
            v.trilho + 6 - (k * 9.0) as i32
        };
        for a in self.andantes.iter().filter(|a| a.t > 0.0) {
            let x = passo(f64::from(cam) + f64::from(a.x()) + a.chao - dist, v.esc);
            let y = piso(a.x());
            let andando = !a.chegou();
            alvo.peca(&molde, x - i64::from(16 * v.esc), y - 23, 48, 24, |t| match a.quem {
                Figura::Quem(q) => {
                    Pessoa::de(q).mini(t, 16, 23, if andando { Pose::Anda } else { Pose::Acena }, o.tempo)
                }
                Figura::Gente(k) => {
                    let pose = match (andando, m.parado.is_some()) {
                        (true, _) => Pose::Anda,
                        (_, true) => Pose::Parado,
                        _ => Pose::Acena,
                    };
                    Pessoa::qualquer(k).mini(t, 16, 23, pose, o.tempo + k as f32 * 0.13);
                }
                Figura::Carga(e) => {
                    gente::carrinho(t, 16, 23, e, if andando { o.tempo } else { 0.0 });
                }
            });
        }
    }

    /// O trem e tudo o que está na frente da paisagem.
    #[allow(clippy::too_many_arguments)]
    fn trem(&self, v: &Vista, m: &Mundo, o: &Olhar, dist: f64, cam: i32, comp: i32, tunel: bool) -> Vec<Rgb> {
        let marcha = Marcha { dist, vel: m.vel, cpu: self.cpu };
        let mut px = vec![0; (v.w * v.h) as usize];
        let mut t2 = Tela::nova(&mut px, v.w, v.h, o.clima, o.tempo, o.hora).em(o.l).realce();
        let aceso = t2.escuro();
        self.fumaca(&mut t2, cam, v.trilho);
        // Sombra do trem no lastro
        for x in cam..cam + comp - 3 {
            for y in 1..4 {
                t2.mistura(x, v.trilho + y, 0x1c2a28, 0.42 - y as f32 * 0.09);
            }
        }
        for k in 0..self.comandos.len().min(3) as i32 {
            comboio::servico(&mut t2, cam - (k + 1) * PASSO, v.trilho, marcha);
        }
        for (i, carro) in m.trem.iter().enumerate() {
            let x = cam + i as i32 * PASSO;
            if x < v.w && x + PASSO > 0 {
                // Enquanto a carga atravessa a plataforma, o vagão ainda está vazio.
                let vazio = Carro::novo(carro.tipo);
                let a_caminho = self.andantes.iter().any(|a| a.papel == Papel::Sobe && a.carro == i);
                comboio::vagao(&mut t2, x, v.trilho, i, if a_caminho { &vazio } else { carro }, marcha);
                if m.parado.is_some() {
                    comboio::porta_aberta(&mut t2, x, v.trilho, carro.tipo);
                }
            }
        }
        let cauda = cam - self.comandos.len().min(3) as i32 * PASSO;
        t2.r(cauda - 1, v.trilho - 12, 2, 3, 0xd8382c);
        if aceso {
            t2.cru(cauda - 1, v.trilho - 11, 0xff7060);
        }
        comboio::maquina(&mut t2, cam + m.trem.len() as i32 * PASSO, v.trilho, m.tracao(), marcha);
        let agua = t2.cor(0x7fb4bc);
        let sol = if tunel { 0.0 } else { sol_baixo(o.hora, o.clima) };
        if sol > 0.05 {
            contraluz(&mut px, v, cam, comp, sol);
        }
        let cheia = self.cheia();
        if !tunel && cheia > 0.0 {
            espelho(&mut px, v, dist as i64, agua, o.tempo, cheia);
        }
        let mut t2 = Tela::nova(&mut px, v.w, v.h, o.clima, o.tempo, o.hora).em(o.l).realce();
        if sol > 0.05 {
            // O sol atravessa as janelas e se deita no lastro
            let lado = if o.hora < 12.0 { -1 } else { 1 };
            for (i, _) in m.trem.iter().enumerate().filter(|(_, c)| !c.tipo.carga()) {
                for j in 0..6 {
                    let x = cam + i as i32 * PASSO + 6 + j * 8;
                    for y in 1..6 {
                        for k in 0..5 {
                            t2.mistura(
                                x + k + y * lado * 2,
                                v.trilho + y,
                                0xffc060,
                                0.38 * sol * (1.0 - y as f32 * 0.12),
                            );
                        }
                    }
                }
            }
        }
        if let Some((Momento::Cachorro, t)) = self.momento {
            cachorro(&mut t2, cam + comp, v.trilho + 5, t);
        }
        if !tunel && o.clima == Weather::Snow {
            paisagem::nevando(&mut t2);
        }
        if !tunel && matches!(o.clima, Weather::Rain | Weather::Thunderstorm) {
            paisagem::chuva(&mut t2, o.clima == Weather::Thunderstorm);
        }
        self.luzes(&mut t2, v, m, cam, comp, aceso, o.clima == Weather::Fog && !tunel);
        px
    }

    /// As raridades que moram na paisagem.
    fn momento_ao_fundo(&self, alvo: &mut Fino, o: &Olhar, dist: f64) {
        let Some((q, t)) = self.momento.filter(|x| x.1 > 0.0) else { return };
        let (w, chao) = (o.w, o.trilho - (2 + o.trilho / 9));
        let entra = (t / 4.0).min((q.dura() - t) / 4.0).clamp(0.0, 1.0);
        let molde = o.molde();
        let fino = f64::from(alvo.esc);
        match q {
            Momento::ArcoIris => o.camada(alvo, 50, 0.0, 0.2, |tela, _| {
                let (cx, cy) = (w * 7 / 10, chao + chao / 3);
                let raio = chao as f32 * 1.22;
                const CORES: [Rgb; 6] = [0xe8584c, 0xf09a48, 0xf4d85c, 0x6cbc6c, 0x5c94d0, 0x8c6cc0];
                let faixa = (chao as f32 / 34.0).max(1.0);
                for y in 0..chao {
                    for x in 0..w {
                        let d = raio - (((x - cx) * (x - cx)) as f32 / 2.6 + ((y - cy) * (y - cy)) as f32).sqrt();
                        if d >= 0.0 && d < faixa * 6.0 {
                            let some = 1.0 - y as f32 / chao as f32 * 0.6;
                            tela.mistura(x, y, CORES[(d / faixa) as usize], 0.42 * entra * some);
                        }
                    }
                }
            }),
            Momento::Botos => {
                for k in 0..3 {
                    let volta = (t * 0.55 - k as f32 * 0.22).rem_euclid(1.8);
                    if volta > 1.0 {
                        continue;
                    }
                    let alto = (volta * std::f32::consts::PI).sin() * (4.0 + chao as f32 * 0.06);
                    let x = f64::from(w) * 0.62 + f64::from(k * 22) + f64::from(volta) * 20.0 - f64::from(t) * 6.0;
                    alvo.peca(&molde, (x * fino) as i64, chao - 14, 16, 14, |p| {
                        let y = 11 - alto as i32;
                        let cai = if volta < 0.4 { -1 } else { i32::from(volta > 0.6) };
                        for i in 0..11i32 {
                            let arco = (i - 5) * (i - 5) / 9 + (i - 5) * cai / 3;
                            let grosso = if (2..8).contains(&i) { 3 } else { 1 };
                            if y + arco < 13 {
                                p.r(2 + i, y + arco, 1, grosso, 0x4c6474);
                                p.r(2 + i, y + arco + grosso - 1, 1, 1, 0xb8c8cc);
                            }
                        }
                        p.r(7, y - 1, 2, 2, 0x4c6474);
                        for i in 0..4 {
                            p.r(1 + i * 4, 13 - (i + (t * 6.0) as i32) % 2, 2, 1, 0xeaf6f4);
                        }
                    });
                }
            }
            Momento::Guaras => {
                for k in 0..15i32 {
                    let fila = (k + 1) / 2 * if k % 2 == 0 { 1 } else { -1 };
                    let x = f64::from(w + 60) - f64::from(t) * f64::from(w + 200) / 20.0 + f64::from(fila.abs() * 9);
                    let y = chao / 3 + fila * (chao / 24).max(1) + ((t * 1.3 + k as f32).sin() * 1.4) as i32;
                    let asa = ((t * 7.0 + k as f32 * 0.7).sin() * 2.4) as i32;
                    alvo.peca(&molde, (x * fino) as i64, y - 4, 9, 9, |p| {
                        p.r(1, 4, 7, 1, 0xe8402c);
                        p.r(0, 4, 1, 1, 0x3a2c30);
                        p.r(4, 4 - asa.max(0), 2, asa.abs() + 1, 0xf0603c);
                        p.r(5, 4 - asa.max(0), 1, 1, 0x3a2c30);
                    });
                }
            }
            Momento::Cadente => {
                for k in 0..7 {
                    let s = t - 1.0 - k as f32 * 2.0;
                    if !(0.0..0.9).contains(&s) {
                        continue;
                    }
                    let r = hash(k, 733);
                    let x = f64::from(w) * (0.15 + 0.7 * (r % 100) as f64 / 100.0) + f64::from(s) * 90.0;
                    let y = 1 + (r >> 8) as i32 % (chao / 4).max(1) + (s * chao as f32 * 0.4) as i32;
                    alvo.peca(&molde, (x * fino) as i64, y - 12, 34, 14, |p| {
                        for i in 0..30 {
                            p.mistura(30 - i, 12 - i / 3, 0xf4f8ff, (1.0 - i as f32 / 30.0) * (1.0 - s * 0.7));
                        }
                    });
                }
            }
            Momento::Vagalumes => o.camada(alvo, 51, dist * 0.8, 0.1, |tela, de| {
                for c in de.div_euclid(9)..(de + i64::from(tela.w)).div_euclid(9) + 1 {
                    let r = hash(c, 741);
                    let brilha = (t * (0.9 + (r & 7) as f32 * 0.1) + (r >> 4 & 63) as f32).sin();
                    if brilha < 0.35 {
                        continue;
                    }
                    let x = (c * 9 - de) as i32 + ((t * 0.7 + (r & 15) as f32).sin() * 3.0) as i32;
                    let y = o.trilho - 4 - (r >> 12) as i32 % (o.trilho * 2 / 5).max(6);
                    let k = (brilha - 0.35) * entra;
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        tela.mistura(x + dx, y + dy, 0xc8f060, k * 0.6);
                    }
                    tela.mistura(x, y, 0xf4ffa0, (k * 2.0).min(1.0));
                }
            }),
            Momento::Cachorro | Momento::Temporal => {}
        }
    }

    /// Cartão-postal de uma estação, para o mapa.
    pub fn postal(&self, c: &mut Canvas, w: i32, h: i32, m: &Mundo, i: usize) {
        let trecho = if m.desce { i.min(m.n() - 2) } else { i.saturating_sub(1) };
        let mut l = lugar_do_dia(m, trecho, i);
        if self.lugar[1].semente == l.semente {
            l.clima = self.lugar[1].clima;
        }
        let trilho = h - 13;
        let dist = i as f64 * 2300.0 + f64::from(self.tempo) * 5.0;
        let o = Olhar { w, h, trilho, l, clima: l.clima, tempo: self.tempo, hora: self.hora };
        let mut f = Fino::novo(w, h, 1);
        o.comeca();
        paisagem::compor(&mut f, &o, dist);
        let mut t = Tela::nova(&mut f.px, w, h, l.clima, self.tempo, self.hora).em(l);
        estacoes::desenhar(&mut t, (w - PLATAFORMA) / 2, trilho, m.estacao(i), &espera(m, i));
        for y in 0..h {
            for x in 0..w {
                c.set(x, y, f.px[(y * w + x) as usize] & 0xff_ffff);
            }
        }
    }

    /// A pluma corre por trás do trem e se desfaz sobre os vagões.
    fn fumaca(&self, t: &mut Tela, cam: i32, trilho: i32) {
        for f in &self.fumo {
            let k = (f.vida / f.max).clamp(0.0, 1.0);
            let (x, y, r) = (cam + f.x as i32, trilho - f.y as i32, f.r as i32);
            let sombra = mix(f.cor, 0x56646c, 0.35);
            for yy in -r..=r {
                for xx in -r..=r {
                    if xx * xx + yy * yy <= r * r + 1 {
                        let c = t.cor(if yy + xx / 2 > r / 3 { sombra } else { f.cor });
                        t.mistura(x + xx, y + yy, c, k * 0.42);
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn luzes(&self, c: &mut Tela, v: &Vista, m: &Mundo, cam: i32, comp: i32, aceso: bool, neblina: bool) {
        let brilho = |c: &mut Tela, cx: i32, cy: i32, r: i32, a: f32, cor: Rgb| {
            for y in -r..=r {
                for x in -r..=r {
                    let d = ((x * x + y * y) as f32).sqrt() / r as f32;
                    if d < 1.0 {
                        c.mistura(cx + x, cy + y, cor, a * (1.0 - d));
                    }
                }
            }
        };
        if m.tracao().a_vapor() {
            let brasa = 0.12 + 0.30 * self.cpu + 0.05 * (self.tempo * 9.0).sin();
            brilho(c, cam + comp - MAQUINA + 41, v.trilho - 6, 11, brasa, 0xffa040);
        }
        if !aceso && !neblina {
            return;
        }
        // Na neblina o facho ganha corpo
        let nariz = cam + comp - 5;
        let forca = if neblina { 0.46 } else { 0.30 };
        for i in 0..150i32 {
            let abre = 1 + i / 8;
            for dy in -abre..=abre {
                let borda = 1.0 - (dy.abs() as f32 / (abre + 1) as f32) * 0.6;
                c.mistura(nariz + i, v.trilho - 21 + dy + i / 9, 0xfff0b8, forca * (1.0 - i as f32 / 150.0) * borda);
            }
        }
        if !aceso {
            return;
        }
        for (i, carro) in m.trem.iter().enumerate() {
            if !carro.tipo.carga() {
                let x = cam + i as i32 * PASSO + 29;
                brilho(c, x, v.trilho - 13, 28, 0.14, 0xffdc92);
                sombra(c, x - 25, v.trilho + 1, 50, 3, 0xffdc92, 0.14);
            }
        }
    }

    /// O que a faixa conta de relance: para onde vai, o que tem no bolso e se alguém espera.
    fn placar(&self, c: &mut Tela, v: &Vista, m: &Mundo, pausado: bool, chama: Option<&str>) {
        let t = &self.cor;
        let ano = if m.ano() == Epoca::Hoje { String::new() } else { format!("{} ", m.ano().curto()) };
        let rumo = if pausado {
            "pausado".to_string()
        } else if let Some(s) = m.parado {
            format!("{ano}{} {}s", m.aqui().nome, s.ceil().min(PARADA * 2.0) as i32)
        } else {
            let s = m.falta_s().ceil() as i32;
            let falta = if s >= 60 { format!("{} min", (s + 30) / 60) } else { format!("{s}s") };
            format!("{ano}→ {} {falta}", m.rumo())
        };
        etiqueta(c, 5, 4, &rumo, t.white, t.ink);
        let bolso = format!("{}◆", m.moedas);
        etiqueta(c, v.w - 5 - width(&bolso), 4, &bolso, t.yellow, t.ink);
        if let Some(s) = chama {
            etiqueta(c, 5, 16, s, mix(t.orange, t.white, 0.35), t.ink);
        }
    }
}

fn sombra(t: &mut Tela, x: i32, y: i32, w: i32, h: i32, c: Rgb, k: f32) {
    for yy in y..y + h {
        for xx in x..x + w {
            t.mistura(xx, yy, c, k);
        }
    }
}

fn contorno(t: &mut Tela, x: i32, y: i32, s: &str, c: Rgb, ink: Rgb) {
    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        letras(t, x + dx, y + dy, s, ink);
    }
    letras(t, x, y, s, c);
}

/// Etiqueta escura translúcida: legível sobre qualquer paisagem.
fn etiqueta(t: &mut Tela, x: i32, y: i32, s: &str, c: Rgb, ink: Rgb) {
    sombra(t, x - 3, y - 2, width(s) + 5, 11, ink, 0.68);
    letras(t, x, y, s, c);
}

/// A luz rasante acende o contorno do trem.
fn contraluz(px: &mut [Rgb], v: &Vista, cam: i32, comp: i32, sol: f32) {
    for x in cam.max(0)..(cam + comp).min(v.w) {
        let mut achou = 0;
        for y in 0..v.trilho {
            let p = &mut px[(y * v.w + x) as usize];
            if *p >> 24 == 255 {
                *p = mix(*p, 0xffcf70, [0.62, 0.30, 0.14][achou] * sol) | 0xff00_0000;
                achou += 1;
                if achou == 3 {
                    break;
                }
            }
        }
    }
}

/// Água rasa entre a via e a janela: o trem passa também de cabeça para baixo.
fn espelho(px: &mut [Rgb], v: &Vista, dist: i64, agua: Rgb, tempo: f32, cheia: f32) {
    let de = v.trilho + 4;
    // A margem recua até a água sumir; nunca aparece ou some de uma vez.
    let raso = 0.46 + (1.0 - cheia) * 0.56;
    // Numa faixa baixa sobram poucas linhas: cada uma resume mais trem.
    let salto = (24 / (v.h - de).max(1)).max(2);
    for x in 0..v.w {
        let k = onda(dist + i64::from(x), 260, 777);
        if k < raso {
            continue;
        }
        let margem = ((k - raso) * 60.0) as i32;
        for y in de..v.h.min(de + 1 + margem) {
            let treme = ((y as f32 * 1.9 + tempo * 2.2).sin() * 1.6) as i32;
            let origem = v.trilho - 1 - (y - de) * salto;
            let visto = if origem >= 0 { px[(origem * v.w + (x + treme).clamp(0, v.w - 1)) as usize] } else { 0 };
            let onda =
                hash((dist + i64::from(x)).div_euclid(6), i64::from(y) + (tempo * 1.5) as i64 * 40).is_multiple_of(17);
            let mut c = if visto >> 24 == 255 { mix(agua, visto, 0.62) } else { agua };
            if onda {
                c = mix(c, 0xffffff, 0.35);
            }
            px[(y * v.w + x) as usize] = c | 0xff00_0000;
        }
    }
}

/// O morro, a boca de pedra e a galeria com lampiões.
fn tunel(t: &mut Tela, trilho: i32, de: i64, a: i64, b: i64) {
    const MORRO: i64 = 86;
    for x in 0..t.w {
        let wx = de + i64::from(x);
        let fora = (a - wx).max(wx - b);
        if fora >= MORRO {
            continue;
        }
        if fora > 0 {
            let k = 1.0 - fora as f32 / MORRO as f32;
            let alto = (k * k * (3.0 - 2.0 * k) * (trilho + 6) as f32 + onda(wx, 9, 751) * 3.0 * k) as i32;
            for y in (trilho - alto).max(0)..trilho - 1 {
                let fundo = y - (trilho - alto);
                let c = if fundo < 2 {
                    0x7fae62
                } else if hash(wx / 2, i64::from(y / 2) + 760).is_multiple_of(5) {
                    0x3c6a4c
                } else {
                    0x4c8056
                };
                t.p(x, y, c);
            }
            continue;
        }
        let boca = (wx - a).min(b - wx);
        for y in 0..trilho {
            if boca < 7 {
                let junta = y % 5 == 0 || (boca + i64::from(y / 5 % 2) * 3) % 6 == 0;
                t.p(x, y, if junta { 0x6e685e } else { 0xa79f8e });
            } else {
                let junta = y % 6 == 0 || (wx + i64::from(y / 6 % 2) * 7) % 14 == 0;
                t.cru(x, y, if junta { 0x14181d } else { 0x20262d });
            }
        }
        for y in trilho..t.h {
            t.mistura(x, y, 0x0a0e14, 0.66);
        }
        // Lampiões presos na abóbada
        let q = (wx - a).rem_euclid(120) - 60;
        if boca > 40 && q.abs() < 26 {
            let ly = (trilho - 34).max(3);
            for y in 0..trilho {
                let d = ((q * q) as f32 + ((y - ly) * (y - ly)) as f32).sqrt() / 26.0;
                if d < 1.0 {
                    t.mistura(x, y, 0xffb860, 0.42 * (1.0 - d));
                }
            }
            if q.abs() < 2 {
                for y in ly - 1..=ly + 1 {
                    t.cru(x, y, 0xffe6a0);
                }
            }
        }
    }
}

/// Alcança a máquina, corre um tempo ao lado dela e cansa.
fn cachorro(t: &mut Tela, nariz: i32, base: i32, s: f32) {
    if s < 0.0 {
        return;
    }
    let meta = (nariz - 70) as f32;
    let x = if s < 5.0 {
        let k = s / 5.0;
        -20.0 + (meta + 20.0) * k * (2.0 - k)
    } else {
        meta + ((s - 5.0) * 0.9).sin() * 16.0 - (s - 12.0).max(0.0).powi(2) * 45.0
    } as i32;
    let q = (s * 11.0) as i32 % 4;
    let pulo = i32::from(q == 1);
    let y = base - pulo;
    let c = 0xb8703c;
    t.r(x, y - 6, 8, 3, c);
    t.r(x + 2, y - 6, 3, 2, 0xf4ecdc);
    t.r(x + 8, y - 8, 4, 3, c);
    t.r(x + 12, y - 7, 1, 1, 0x263738);
    t.r(x + 8, y - 9, 1, 2, 0x6a3c20);
    t.r(x + 10, y - 8, 1, 1, 0x263738);
    t.r(x + 11, y - 5, 1, 1, 0xe87080);
    t.r(x - 2, y - 8 + q % 2, 2, 1, c);
    t.r(x - 1, y - 7, 1, 2, c);
    let (a, b) = [(0, 7), (-1, 8), (1, 6), (2, 5)][q as usize];
    for dx in [a, a + 2, b - 1, b + 1] {
        t.r(x + dx, y - 3, 1, 3 - pulo, 0x8a5028);
    }
}
