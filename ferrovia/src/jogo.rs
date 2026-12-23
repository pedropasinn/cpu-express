//! O jogo completo sem janela: recebe tempo e teclas, devolve pixels e avisos.
use crate::ambiente::Ambiente;
use crate::atlas;
use crate::camadas::Fino;
use crate::cena::{Cena, Comando, Vista};
use crate::diario;
use crate::disco::{self, Disco};
use crate::epoca::Epoca;
use crate::historias::{PESSOAS, Quem};
use crate::linha::{PARANA, Regiao};
use crate::mundo::{Dia, Evento, Mundo, Postal, Projeto};
use crate::sistema;
use crate::trem::{FICHAS, Tipo};
use crate::ui::{self, Alvo, maiuscula};
use cpu_express::canvas::Canvas;
use cpu_express::game::{Ask, Key, Sound};
use cpu_express::machine::Machine;
use cpu_express::theme::Theme;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

pub const PAINEL_W: i32 = 480;
pub const PAINEL_H: i32 = 270;
const DT: f32 = 1.0 / 60.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aba {
    Viagem,
    Trem,
    Mapa,
    Pessoas,
    Bilhete,
    Ramais,
}

impl Aba {
    pub const TODAS: [Self; 6] = [Self::Viagem, Self::Trem, Self::Mapa, Self::Pessoas, Self::Bilhete, Self::Ramais];
    pub fn nome(self) -> &'static str {
        ["Viagem", "Trem", "Mapa", "Pessoas", "Diário", "Ramais"][self as usize]
    }
}

/// O que o diário mostra; Enter passa à seguinte.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    Dia,
    Postal,
    Numeros,
    Passaporte,
}

impl Face {
    pub const TODAS: [Self; 4] = [Self::Dia, Self::Postal, Self::Numeros, Self::Passaporte];
    pub fn seguinte(self) -> Self {
        Self::TODAS[(self as usize + 1) % 4]
    }
    pub fn nome(self) -> &'static str {
        ["diário", "postal", "números", "passaporte"][self as usize]
    }
}

pub struct Jogo {
    pub mundo: Mundo,
    pub cena: Cena,
    pub tema: Theme,
    pub aba: Aba,
    /// Linha e coluna escolhidas na aba atual.
    pub cursor: (usize, usize),
    pub pausado: bool,
    /// Quem mostra o painel cola a cena por cima, em pixels da tela.
    pub cena_a_parte: bool,
    pub painel: bool,
    pub sons: Vec<Sound>,
    /// Histórias que terminaram e ainda não foram lidas.
    pub cartas: Vec<(Quem, usize)>,
    pub zonas: Vec<(i32, i32, i32, i32, Alvo)>,
    pub semana: u32,
    /// Página do álbum, contada de trás para a frente; 0 é hoje.
    folha: usize,
    pub face: Face,
    /// Notas do dia que já tinham sido lidas quando o diário se abriu.
    pub marca: usize,
    /// Imagem do dia que está aberta no álbum.
    vista: Option<(String, Option<Canvas>)>,
    olhada: f32,
    historia_em: Option<usize>,
    /// O morador da parada está falando.
    pub conversa: bool,
    /// Região aberta no atlas das linhas, dentro da aba do mapa.
    pub atlas: Option<usize>,
    /// Primeira linha à vista na lista do atlas.
    pub rolo: usize,
    disco: Option<Disco>,
    maquina: Machine,
    acumulado: f32,
    segundo: f32,
    relogio: f32,
    gravado: f32,
    leitor: Option<(Sender<String>, Receiver<Projeto>)>,
    releitura: f32,
    horas: Option<Receiver<Option<(String, f32)>>>,
    escrita: Option<std::thread::JoinHandle<()>>,
}

impl Jogo {
    /// Sem `dir`, nada toca o disco nem o sistema (testes e imagens).
    pub fn novo(dir: Option<&Path>, seed: u64) -> Self {
        let mut disco = dir.map(Disco::novo);
        let mundo = disco.as_mut().and_then(Disco::ler).unwrap_or_else(|| Mundo::novo(seed));
        let mut cena = Cena::default();
        cena.assentar(&mundo);
        let mut j = Self {
            mundo,
            cena,
            tema: Theme::default(),
            aba: Aba::Viagem,
            cursor: (0, 0),
            pausado: false,
            cena_a_parte: false,
            painel: false,
            sons: Vec::new(),
            cartas: Vec::new(),
            zonas: Vec::new(),
            semana: 0,
            folha: 0,
            face: Face::Dia,
            marca: 0,
            vista: None,
            olhada: 0.0,
            historia_em: None,
            conversa: false,
            atlas: None,
            rolo: 0,
            leitor: disco.is_some().then(leitor),
            disco,
            maquina: Machine::default(),
            acumulado: 0.0,
            segundo: 9.0,
            relogio: 1e9,
            gravado: 0.0,
            releitura: 1e9,
            horas: None,
            escrita: None,
        };
        j.sistema(0.0);
        j.cena.assentar(&j.mundo);
        j
    }

    /// Grava sem segurar o quadro que está para ser desenhado.
    fn salvar_ao_lado(&mut self) {
        if self.escrita.as_ref().is_some_and(|e| !e.is_finished()) {
            // A anterior ainda está no disco: tenta de novo daqui a pouco.
            self.gravado = 59.0;
            return;
        }
        self.gravado = 0.0;
        let Some(d) = &self.disco else { return };
        match d.preparar(&self.mundo) {
            Ok(g) => {
                self.escrita = g.map(|g| {
                    std::thread::spawn(move || {
                        if let Err(e) = g() {
                            eprintln!("ferrovia: não consegui salvar: {e}");
                        }
                    })
                });
            }
            Err(e) => eprintln!("ferrovia: não consegui salvar: {e}"),
        }
    }

    pub fn salvar(&mut self) {
        self.gravado = 0.0;
        if let Some(e) = self.escrita.take() {
            let _ = e.join();
        }
        if let Some(d) = &self.disco
            && let Err(e) = d.gravar(&self.mundo)
        {
            eprintln!("ferrovia: não foi possível salvar: {e}");
        }
    }

    /// Fica com a vista mais bonita do dia, sem perguntar.
    fn guardar_vista(&mut self) {
        let (nota, legenda) = self.cena.beleza(&self.mundo);
        if self.mundo.dia.data.is_empty() || nota <= self.mundo.dia.postal.as_ref().map_or(0, |p| p.nota) {
            return;
        }
        let c = self.foto();
        self.mundo.dia.postal = Some(Postal { nota, hora: self.cena.hora, legenda });
        let data = self.mundo.dia.data.clone();
        if let Some(arq) = self.disco.as_ref().map(|d| d.postal(&data)) {
            let mut copia = Canvas::new(c.w, c.h);
            copia.px.clone_from(&c.px);
            std::thread::spawn(move || {
                // Troca de uma vez: quem abrir o álbum nunca lê meia imagem.
                let tmp = arq.with_extension("tmp");
                if let Err(e) = disco::png(&tmp, &copia, 1).and_then(|()| Ok(std::fs::rename(&tmp, &arq)?)) {
                    eprintln!("ferrovia: não guardei o postal: {e}");
                }
            });
        }
        self.vista = Some((data, Some(c)));
    }

    /// O trem na paisagem, sem letreiro nenhum.
    pub fn foto(&self) -> Canvas {
        let mut c = Canvas::new(PAINEL_W, 104);
        let v = Vista { w: PAINEL_W, h: 104, trilho: 91, painel: true, foco: None, esc: 1, placar: None };
        self.cena.desenhar(&mut c, &v, &self.mundo);
        c
    }

    /// A vista da página aberta do álbum.
    pub fn vista(&mut self) -> Option<&Canvas> {
        let data = self.pagina().data.clone();
        if self.vista.as_ref().is_none_or(|v| v.0 != data) {
            let c = self.disco.as_ref().and_then(|d| disco::ler_png(&d.postal(&data)));
            self.vista = Some((data, c));
        }
        self.vista.as_ref().and_then(|v| v.1.as_ref())
    }

    /// Volume e clima do som; `None` pede silêncio.
    pub fn ouvir(&self) -> Option<Ambiente> {
        let volume = match (self.mundo.mudo, self.painel, self.mundo.som_faixa) {
            (true, ..) | (_, false, false) => return None,
            (_, true, _) => 0.8,
            _ => 0.45,
        };
        Some(self.cena.ambiente(&self.mundo, if self.pausado { 0.0 } else { volume }))
    }

    pub fn pagina(&self) -> &Dia {
        let a = &self.mundo.album;
        match self.folha.min(a.len()) {
            0 => &self.mundo.dia,
            k => &a[a.len() - k],
        }
    }

    /// A página com o trem e a locomotiva daquele dia; hoje, os de agora.
    pub fn pagina_cheia(&self) -> Dia {
        let mut d = self.pagina().clone();
        if d.formacao.is_empty() {
            d.formacao = self.mundo.trem.iter().map(|c| c.tipo).collect();
        }
        d.maquina = d.maquina.or(Some(self.mundo.maquina));
        d
    }

    fn acerta(&mut self, agora: Option<(String, f32)>) {
        if let Some((data, hora)) = agora {
            self.mundo.hoje(&data);
            self.cena.hora = hora;
        }
    }

    fn sistema(&mut self, dt: f32) {
        if self.disco.is_none() {
            return;
        }
        self.segundo += dt;
        self.relogio += dt;
        self.releitura += dt;
        if self.relogio > 30.0 {
            self.relogio = 0.0;
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || tx.send(sistema::agora()));
            // Ao abrir, espera a hora certa; depois, ela chega quando chegar.
            if self.gravado == 0.0 && self.semana == 0 {
                self.acerta(rx.recv().ok().flatten());
            } else {
                self.horas = Some(rx);
            }
            self.semana = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| (d.as_secs() / 604_800) as u32);
        }
        if let Some(h) = self.horas.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.horas = None;
            self.acerta(h);
        }
        if self.segundo >= 1.0 {
            self.segundo = 0.0;
            self.maquina.sample();
            self.cena.cpu = self.maquina.cpu;
            if let Some(m) = sistema::memoria() {
                if m > 0.90 && self.cena.memoria <= 0.90 {
                    self.cena.avisar(format!("memória em {:.0}%: tempestade na linha", m * 100.0), false);
                }
                self.cena.memoria = m;
            }
            self.mundo.amostra(self.cena.cpu, self.cena.hora);
        }
        if self.releitura > 60.0 {
            self.releitura = 0.0;
            if let Some((tx, _)) = &self.leitor {
                for p in &self.mundo.projetos {
                    let _ = tx.send(p.caminho.clone());
                }
            }
        }
        while let Some(p) = self.leitor.as_ref().and_then(|l| l.1.try_recv().ok()) {
            self.mundo.projeto(p);
        }
    }

    pub fn avancar(&mut self, dt: f32) {
        // Suspender o computador não acumula viagem.
        let dt = dt.min(0.25);
        self.sistema(dt);
        if self.pausado {
            return;
        }
        self.acumulado += dt;
        while self.acumulado >= DT {
            self.acumulado -= DT;
            let segura = self.painel && matches!(self.aba, Aba::Viagem | Aba::Trem);
            self.mundo.passo(DT, self.cena.cpu, segura);
            self.cena.passo(DT, &self.mundo);
        }
        // Parado não há para onde se adiantar
        self.cena.adiante = self.acumulado;
        self.gravado += dt;
        self.mundo.hora = self.cena.hora;
        for v in std::mem::take(&mut self.cena.vistos) {
            self.mundo.anotar(v.texto().into());
            self.mundo.dia.vistos.push(v);
        }
        self.olhada += dt;
        if self.olhada > 4.0 {
            self.olhada = 0.0;
            self.guardar_vista();
        }
        let ev = std::mem::take(&mut self.mundo.eventos);
        let importante = !ev.is_empty();
        self.historia_em =
            ev.iter().find_map(|e| if let Evento::Historia { carro, .. } = e { Some(*carro) } else { None });
        for e in ev {
            self.reagir(e);
        }
        if importante || self.gravado > 60.0 {
            self.salvar_ao_lado();
        }
    }

    fn reagir(&mut self, e: Evento) {
        match e {
            Evento::Seguiu | Evento::Voltou => {
                self.conversa = false;
                self.cena.apitar(&self.mundo);
                self.cena.sair_da_linha(&self.mundo);
                self.sons.push(Sound::Whistle);
                if self.aba == Aba::Viagem {
                    self.cursor = (0, 0);
                }
            }
            Evento::Ano(e) => {
                self.cena.baldear(&self.mundo);
                self.cena.avisar(format!("{}: {}", maiuscula(e.nome()), self.mundo.l().nome), true);
            }
            Evento::Baldeou => {
                self.cena.baldear(&self.mundo);
                let l = self.mundo.l();
                let ano = self.mundo.ano();
                let onde = if ano == Epoca::Hoje { l.regiao.nome().into() } else { maiuscula(ano.nome()) };
                self.cena.avisar(format!("{onde}: {}", l.nome), true);
            }
            Evento::Chegou => {
                self.cena.receber(&self.mundo);
                self.conversa = false;
                self.mundo.conversas = self.mundo.conversas.wrapping_add(1);
                self.sons.push(Sound::Select);
                if self.aba == Aba::Viagem {
                    self.apontar();
                }
            }
            Evento::Partiu => {
                self.conversa = false;
                self.cena.apitar(&self.mundo);
                self.sons.push(Sound::Whistle);
                if self.aba == Aba::Viagem {
                    self.cursor = (0, 0);
                }
            }
            Evento::Carregou { carro, especie } => self.cena.movimento(especie, carro, true, &self.mundo),
            Evento::Entrega { carro, moedas, especie } => {
                if self.historia_em != Some(carro) {
                    self.cena.movimento(especie, carro, false, &self.mundo);
                }
                self.cena.moedas(carro, moedas);
                self.sons.push(Sound::Coin);
            }
            Evento::Embarcou { quem, carro } => {
                self.cena.caminha(quem, carro, true, &self.mundo);
                self.sons.push(Sound::Perfect);
            }
            Evento::Ficou(q) => {
                let s = match self.mundo.falta(q) {
                    Some(t) => format!("{} ficou: falta {}", q.pessoa().nome, t.ficha().nome.to_lowercase()),
                    None => format!("{} ficou: vagões ocupados", q.pessoa().nome),
                };
                self.cena.avisar(s, false);
            }
            Evento::Historia { quem, capitulo, carro } => {
                self.cena.caminha(quem, carro, false, &self.mundo);
                self.cartas.push((quem, capitulo));
                let g = quem.pessoa();
                self.mundo.anotar(format!("{} chegou a {}.", g.nome, self.mundo.aqui().nome));
                self.sons.push(Sound::Perfect);
            }
            Evento::Presente(m) => {
                self.cena.avisar(format!("Nova locomotiva: {}", m.nome()), true);
                self.mundo.anotar(format!("Nova locomotiva: {}.", m.nome()));
                self.sons.push(Sound::Win);
            }
            Evento::Cresceu { estacao, nivel } => {
                let vira = ["parada", "vila", "cidade", "cidade grande"][usize::from(nivel.min(3))];
                let s = format!("{} agora é {vira}", self.mundo.estacao(estacao).nome);
                if nivel > 1 {
                    self.mundo.anotar(format!("{s}."));
                }
                self.cena.avisar(s, true);
                self.sons.push(Sound::Win);
            }
            Evento::Trilho { projeto, commits } => {
                self.cena.avisar(format!("{projeto}: +{commits} km de trilho"), true);
                self.sons.push(Sound::Shield);
            }
        }
    }

    // ---- desenho ----------------------------------------------------------

    pub fn apitar(&mut self) {
        self.cena.apitar(&self.mundo);
        self.sons.push(Sound::Whistle);
    }

    /// Parte da estação sem esperar o relógio.
    pub fn partir_ja(&mut self) {
        self.mundo.partir();
    }

    fn vista_faixa(&self, w: i32, h: i32, esc: i32) -> Vista {
        let chama = if let Some((q, _)) = self.cartas.first() {
            Some(format!("{} chegou", q.pessoa().nome))
        } else if self.mundo.parado.is_some() {
            let q = self.mundo.ofertas.iter().filter_map(|l| l.quem).find(|q| !self.mundo.reservado(*q));
            q.map(|q| format!("{} quer embarcar", q.pessoa().nome))
                .or_else(|| self.mundo.segue().map(|l| format!("a seguir: {}", l.nome)))
        } else {
            // Só quando está perto: a faixa não vira quadro de horários.
            let perto = self.mundo.reservas.iter().find(|q| self.mundo.passa_em(**q).is_some_and(|s| s < 90.0));
            perto.map(|q| format!("{} embarca adiante", q.pessoa().nome))
        };
        Vista { w, h, trilho: h - 7, painel: false, foco: None, esc, placar: Some((self.pausado, chama)) }
    }

    pub fn desenhar_faixa(&self, c: &mut Canvas) {
        self.cena.desenhar(c, &self.vista_faixa(c.w, c.h, 1), &self.mundo);
    }

    /// A faixa com colunas em pixels da tela.
    pub fn faixa_fina(&self, w: i32, h: i32, esc: i32) -> Fino {
        self.cena.compor(&self.vista_faixa(w, h, esc), &self.mundo)
    }

    /// A janela do painel que mostra o trem, se ela estiver à vista.
    pub fn janela_fina(&self, esc: i32) -> Option<Fino> {
        (matches!(self.aba, Aba::Viagem | Aba::Trem) && self.cartas.is_empty())
            .then(|| self.cena.compor(&ui::vista(self, esc), &self.mundo))
    }

    pub fn desenhar_painel(&mut self, c: &mut Canvas) {
        if let Some(r) = self.atlas {
            let n = atlas::da_regiao(Regiao::TODAS[r]).len();
            let c = self.cursor.1.min(n.saturating_sub(1));
            self.rolo = self.rolo.clamp((c + 1).saturating_sub(ui::LISTA), c).min(n.saturating_sub(ui::LISTA));
        }
        ui::desenhar(self, c);
    }

    // ---- entrada ----------------------------------------------------------

    pub fn abrir(&mut self, on: bool) {
        self.painel = on;
        if on {
            self.aba = Aba::Viagem;
            self.apontar();
            self.folha = 0;
            let novas = self.novidades();
            if novas > 0 {
                let s =
                    if novas == 1 { "1 novidade no diário".into() } else { format!("{novas} novidades no diário") };
                self.cena.avisar(s, true);
            }
        }
    }

    pub fn ir_para(&mut self, a: Aba) {
        self.ir(a);
    }

    fn ir(&mut self, a: Aba) {
        self.aba = a;
        if a == Aba::Bilhete {
            self.face = Face::Dia;
            self.marca = self.mundo.lidas;
            self.mundo.lidas = self.mundo.dia.notas.len();
        }
        self.atlas = None;
        self.folha = 0;
        self.cursor = match a {
            Aba::Trem => (0, self.mundo.trem.len() - 1),
            Aba::Mapa => (0, self.mundo.pos),
            _ => (0, 0),
        };
        if a == Aba::Viagem {
            self.apontar();
        }
        self.sons.push(Sound::Move);
    }

    /// Notas de hoje que ainda não foram lidas.
    pub fn novidades(&self) -> usize {
        self.mundo.dia.notas.len().saturating_sub(self.mundo.lidas)
    }

    /// Começa em quem já pode embarcar.
    fn apontar(&mut self) {
        let m = &self.mundo;
        let k = if m.parado.is_some() { m.ofertas.iter().position(|l| m.lugar(l).is_some()) } else { None };
        self.cursor = (0, k.unwrap_or(0));
    }

    pub fn tecla(&mut self, k: Key) -> Ask {
        if !self.cartas.is_empty() {
            if matches!(k, Key::Enter | Key::Esc | Key::Char(' ')) {
                self.cartas.remove(0);
                self.sons.push(Sound::Select);
            }
            return Ask::Nothing;
        }
        match k {
            Key::Esc if self.atlas.is_some() => self.ir(Aba::Mapa),
            Key::Esc | Key::Char('q') => return Ask::ClosePanel,
            Key::Char('p') => self.pausado = !self.pausado,
            Key::Char('m') => self.mundo.mudo = !self.mundo.mudo,
            Key::Char('n') => self.mundo.som_faixa = !self.mundo.som_faixa,
            Key::Char('a') => self.apitar(),
            Key::Char(d @ '1'..='6') => self.ir(Aba::TODAS[d as usize - '1' as usize]),
            Key::Tab => self.ir(Aba::TODAS[(self.aba as usize + 1) % 6]),
            _ => self.na_aba(k),
        }
        Ask::Nothing
    }

    fn na_aba(&mut self, k: Key) {
        let (esq, dir) = (matches!(k, Key::Left | Key::Char('h')), matches!(k, Key::Right | Key::Char('l')));
        let (cima, baixo) = (matches!(k, Key::Up | Key::Char('k')), matches!(k, Key::Down | Key::Char('j')));
        match self.aba {
            Aba::Viagem => {
                let n = if self.mundo.parado.is_some() {
                    self.mundo.ofertas.len() + ui::FIXOS
                } else {
                    self.mundo.trem.len()
                };
                if cima || baixo || esq || dir {
                    self.conversa = false;
                    // Na plataforma tudo está lado a lado; a bordo, em lista.
                    self.coluna(baixo || dir, n);
                } else if k == Key::Enter {
                    self.confirmar();
                } else if k == Key::Char(' ') {
                    self.mundo.partir();
                    self.pausado = false;
                }
            }
            Aba::Trem => {
                let n = if self.cursor.0 == 0 { self.mundo.trem.len() } else { FICHAS.len() + 1 };
                match k {
                    Key::Char('H' | 'L') if self.cursor.0 == 0 => {
                        let frente = k == Key::Char('L');
                        let i = self.cursor.1.min(n - 1);
                        let ok = self.mundo.mover(i, frente);
                        if ok {
                            self.cursor.1 = if frente { i + 1 } else { i - 1 };
                        }
                        self.som(ok, Sound::Shield);
                    }
                    Key::Char('t') => {
                        self.mundo.maquina = ui::maquina_seguinte(&self.mundo);
                        self.som(self.mundo.maquinas.len() > 1, Sound::Whistle);
                    }
                    Key::Enter => self.confirmar(),
                    _ if esq || dir => self.coluna(dir, n),
                    _ if cima && self.cursor.0 == 1 => self.cursor = (0, self.cursor.1.min(self.mundo.trem.len() - 1)),
                    _ if baixo && self.cursor.0 == 0 => self.cursor.0 = 1,
                    _ => {}
                }
            }
            Aba::Mapa => match self.atlas {
                Some(r) if cima || baixo => self.coluna(baixo, atlas::da_regiao(Regiao::TODAS[r]).len()),
                Some(r) if esq || dir => {
                    let mut r = r;
                    for _ in 0..3 {
                        r = (r + if dir { 1 } else { 2 }) % 3;
                        if !atlas::da_regiao(Regiao::TODAS[r]).is_empty() {
                            break;
                        }
                    }
                    self.regiao(r);
                }
                Some(r) if k == Key::Char('r') => {
                    let v = atlas::da_regiao(Regiao::TODAS[r]);
                    let id = v.get(self.cursor.1).map_or("", |l| l.id);
                    let ok = self.mundo.pedir_linha(id);
                    self.som(ok, Sound::Select);
                    self.salvar();
                }
                _ if k == Key::Char('v') => {
                    self.mundo.alternar_viagem();
                    self.sons.push(Sound::Select);
                    self.salvar();
                }
                _ if k == Key::Char('e') && self.mundo.linha == PARANA => {
                    let n = self.mundo.ano_fixo.map_or(0, |e| e as usize + 1);
                    self.fixar_ano(Epoca::TODAS.get(n).copied());
                }
                _ if k == Key::Enter => self.confirmar(),
                None if esq || dir => self.coluna(dir, self.mundo.n()),
                _ => {}
            },
            Aba::Pessoas if cima || baixo => self.coluna(baixo, 5),
            Aba::Pessoas if k == Key::Enter => self.confirmar(),
            Aba::Bilhete => {
                if self.face == Face::Passaporte && (esq || dir || cima || baixo) {
                    let n = diario::todas().len();
                    if cima || baixo {
                        // Uma fileira do passaporte tem 17 casas
                        let c = self.cursor.1;
                        self.cursor.1 = if baixo { (c + 17).min(n - 1) } else { c.saturating_sub(17) };
                    } else {
                        self.coluna(dir, n);
                    }
                } else if esq || dir {
                    self.folha =
                        if esq { (self.folha + 1).min(self.mundo.album.len()) } else { self.folha.saturating_sub(1) };
                    self.cursor.1 = 0;
                } else if (cima || baixo) && self.face == Face::Dia {
                    let n = diario::folhas(self.pagina());
                    self.coluna(baixo, n);
                } else if k == Key::Enter {
                    self.face = self.face.seguinte();
                    self.cursor.1 = match self.face {
                        Face::Passaporte => diario::todas().iter().position(|l| l.id == self.mundo.linha).unwrap_or(0),
                        _ => 0,
                    };
                } else if k == Key::Char('s') {
                    self.imagem();
                }
            }
            _ => {}
        }
    }

    fn fixar_ano(&mut self, e: Option<Epoca>) {
        self.mundo.fixar_ano(e);
        self.sons.push(Sound::Select);
        self.salvar();
    }

    /// Abre o atlas numa região, já na linha em que o trem está.
    fn regiao(&mut self, r: usize) {
        self.atlas = Some(r);
        let v = atlas::da_regiao(Regiao::TODAS[r]);
        self.cursor = (0, v.iter().position(|l| l.id == self.mundo.linha).unwrap_or(0));
        self.sons.push(Sound::Move);
    }

    fn coluna(&mut self, mais: bool, n: usize) {
        let c = self.cursor.1.min(n.saturating_sub(1));
        self.cursor.1 = if mais { (c + 1).min(n.saturating_sub(1)) } else { c.saturating_sub(1) };
        self.sons.push(Sound::Move);
    }

    fn som(&mut self, ok: bool, s: Sound) {
        self.sons.push(if ok { s } else { Sound::Deny });
    }

    fn confirmar(&mut self) {
        let (linha, col) = self.cursor;
        match self.aba {
            Aba::Viagem if self.mundo.parado.is_some() => {
                let n = self.mundo.ofertas.len();
                match col.min(n + ui::FIXOS - 1) {
                    k if k < n => {
                        // Quem tem nome vai pela reserva: o condutor ajeita o trem, agora ou na próxima volta.
                        let ok = match self.mundo.ofertas[k].quem {
                            Some(q) => self.mundo.reservar(q),
                            None => self.mundo.embarcar(k),
                        };
                        if ok && self.mundo.ofertas.len() < n {
                            self.apontar();
                        }
                        self.som(ok, Sound::Select);
                    }
                    k if k == n => {
                        if self.conversa {
                            self.mundo.conversas = self.mundo.conversas.wrapping_add(1);
                        }
                        self.conversa = true;
                        self.sons.push(Sound::Move);
                    }
                    k if k == n + 1 => {
                        let ok = self.mundo.lembrar();
                        self.som(ok, Sound::Perfect);
                    }
                    _ => {
                        self.mundo.partir();
                        self.pausado = false;
                    }
                }
            }
            Aba::Pessoas => {
                let ok = self.mundo.reservar(PESSOAS[col.min(4)].quem);
                self.som(ok, Sound::Select);
            }
            Aba::Mapa => match self.atlas {
                None => self.regiao(self.mundo.l().regiao as usize),
                Some(r) => {
                    let id = atlas::da_regiao(Regiao::TODAS[r]).get(col).map_or("", |l| l.id);
                    let mudou = self.mundo.mudar_de_linha(id);
                    if mudou {
                        self.cena.assentar(&self.mundo);
                        self.cena.receber(&self.mundo);
                        let ano = self.mundo.ano();
                        let s = self.mundo.l().nome.to_string();
                        let s = if ano == Epoca::Hoje { s } else { format!("{}: {s}", maiuscula(ano.nome())) };
                        self.cena.avisar(s, true);
                        self.pausado = false;
                    }
                    self.ir(if mudou { Aba::Viagem } else { Aba::Mapa });
                    self.som(true, Sound::Whistle);
                }
            },
            Aba::Trem if linha == 0 => {
                let ok = self.mundo.guardar(col.min(self.mundo.trem.len() - 1));
                self.som(ok, Sound::Select);
            }
            Aba::Trem => {
                let ok = match FICHAS.get(col).map(|f| f.tipo) {
                    Some(t) if self.mundo.patio.contains(&t) => self.mundo.engatar(t),
                    Some(t) => self.mundo.comprar(t),
                    None => self.mundo.ampliar(),
                };
                self.som(ok, Sound::Coin);
            }
            _ => {}
        }
        self.salvar();
    }

    /// Roda do mouse: anda na lista do atlas.
    pub fn roda(&mut self, baixo: bool) {
        if self.aba == Aba::Mapa && self.atlas.is_some() {
            self.tecla(if baixo { Key::Down } else { Key::Up });
        }
    }

    pub fn clique(&mut self, x: i32, y: i32) -> Ask {
        let alvo =
            self.zonas.iter().rev().find(|z| x >= z.0 && y >= z.1 && x < z.0 + z.2 && y < z.1 + z.3).map(|z| z.4);
        match alvo {
            Some(Alvo::Tecla(k)) => return self.tecla(k),
            Some(Alvo::Aba(a)) => self.ir(a),
            Some(Alvo::Regiao(r)) => self.regiao(r),
            Some(Alvo::Ano(e)) => self.fixar_ano(e),
            Some(Alvo::Vagao(i)) => {
                self.ir(Aba::Trem);
                self.cursor = (0, i.min(self.mundo.trem.len() - 1));
            }
            Some(Alvo::Item(l, c)) => {
                // Na plataforma, um clique já basta para conversar.
                if self.cursor != (l, c) {
                    self.conversa = false;
                }
                if self.cursor == (l, c)
                    || self.aba == Aba::Viagem && c == self.mundo.ofertas.len() && self.mundo.parado.is_some()
                {
                    self.cursor = (l, c);
                    self.confirmar_clique();
                } else {
                    self.cursor = (l, c);
                    self.sons.push(Sound::Move);
                }
            }
            None => {}
        }
        Ask::Nothing
    }

    /// No trem, o segundo clique não guarda o vagão: seria fácil demais errar.
    fn confirmar_clique(&mut self) {
        let no_perfil = self.aba == Aba::Mapa && self.atlas.is_none();
        if !(self.aba == Aba::Trem && self.cursor.0 == 0 || no_perfil) {
            self.confirmar();
        }
    }

    // ---- computador -------------------------------------------------------

    pub fn comando_inicio(&mut self, id: u64, nome: String) {
        self.cena.comandos.push(Comando { id, nome, desde: std::time::Instant::now() });
    }

    /// `codigo` ausente: o processo sumiu sem contar como terminou.
    pub fn comando_fim(&mut self, id: u64, codigo: Option<i32>) {
        let Some(k) = self.cena.comandos.iter().position(|c| c.id == id) else { return };
        let c = self.cena.comandos.remove(k);
        let Some(codigo) = codigo else { return };
        let n = self.mundo.comando(c.desde.elapsed().as_secs_f32(), codigo == 0);
        if codigo != 0 {
            self.cena.avisar(format!("{} voltou para o pátio (código {codigo})", c.nome), false);
            self.sons.push(Sound::Lose);
        } else if n > 0 {
            self.cena.avisar(format!("{} entregue: +{n}◆", c.nome), true);
            self.sons.push(Sound::Win);
        } else {
            self.cena.avisar(format!("{} entregue", c.nome), true);
        }
        self.salvar();
    }

    pub fn projeto(&mut self, por: bool, caminho: String) -> String {
        let ps = &mut self.mundo.projetos;
        let tinha = ps.iter().position(|p| p.caminho == caminho);
        match (por, tinha) {
            (true, None) => {
                let nome =
                    Path::new(&caminho).file_name().map_or(caminho.clone(), |n| n.to_string_lossy().into_owned());
                ps.push(Projeto { caminho, nome: nome.clone(), ..Projeto::default() });
                self.releitura = 1e9;
                self.salvar();
                format!("{nome} agora é um ramal")
            }
            (true, Some(_)) => "esse projeto já é um ramal".into(),
            (false, Some(k)) => {
                let p = ps.remove(k);
                self.salvar();
                format!("ramal {} removido", p.nome)
            }
            (false, None) => "esse projeto não era um ramal".into(),
        }
    }

    fn imagem(&mut self) {
        let mut c = Canvas::new(ui::BILHETE.0, ui::BILHETE.1);
        ui::face(self, &mut c, 0, 0);
        let nome = ["diario", "postal", "bilhete", "passaporte"][self.face as usize];
        let arq: PathBuf = disco::pasta_imagens().join(format!("{nome}-{}.png", self.pagina().data));
        match disco::png(&arq, &c, 4) {
            Ok(()) => {
                self.sons.push(Sound::Perfect);
                let _ = std::process::Command::new("notify-send")
                    .args(["CPU Express", &format!("Imagem salva em {}", arq.display())])
                    .spawn()
                    .map(|mut f| std::thread::spawn(move || f.wait()));
            }
            Err(e) => {
                eprintln!("ferrovia: {}: {e}", arq.display());
                self.sons.push(Sound::Deny);
            }
        }
    }

    pub fn status(&self) -> String {
        let m = &self.mundo;
        let (texto, classe) =
            if !self.cartas.is_empty() || m.ofertas.iter().filter_map(|l| l.quem).any(|q| !m.reservado(q)) {
                ("󰔬 !", "waiting")
            } else {
                ("󰔬", if self.pausado { "paused" } else { "moving" })
            };
        let dica = if m.parado.is_some() {
            format!("CPU Express: em {}", m.aqui().nome)
        } else {
            format!("CPU Express: rumo a {}", m.rumo())
        };
        serde_json::json!({ "text": texto, "tooltip": dica, "class": classe }).to_string()
    }

    /// Há um vagão deste tipo em algum lugar?
    pub fn tem(&self, t: Tipo) -> bool {
        self.mundo.patio.contains(&t) || self.mundo.trem.iter().any(|c| c.tipo == t)
    }
}

/// O git roda fora do laço do jogo, para um repositório grande não travar o trem.
fn leitor() -> (Sender<String>, Receiver<Projeto>) {
    let (tx, pedidos) = channel::<String>();
    let (volta, rx) = channel();
    std::thread::spawn(move || {
        for caminho in pedidos {
            if let Some(p) = sistema::ler_projeto(&caminho)
                && volta.send(p).is_err()
            {
                break;
            }
        }
    });
    (tx, rx)
}
