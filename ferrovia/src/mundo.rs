//! A viagem inteira, sem tela nem relógio próprio: recebe tempo e carga da máquina.
use crate::epoca::Epoca;
use crate::historias::{Maquina, PESSOAS, Pedido, Quem};
use crate::linha::{self, Estacao, Linha, PARANA};
use crate::momentos::Momento;
use crate::trem::{Carro, Especie, Lote, Tipo, fator, nota};
use crate::vista::{Vista, Zona};
use cpu_express::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const PARADA: f32 = 40.0;
/// Quando faltam estes segundos, o condutor começa a embarcar a carga comum.
const EMBARQUE: f32 = 22.0;
pub const VAGAS_MAX: usize = 7;
const FREIO: f32 = 26.0;
/// Entregas para virar vila, cidade e cidade grande.
pub const CRESCE: [u32; 3] = [3, 8, 16];
/// A viagem é longa: cada frete vale por ela.
const FRETE: f32 = 2.2;
/// Linhas seguidas numa região antes de o condutor mudar de ares.
const ETAPAS: u32 = 3;
/// Paradas num mesmo ano antes de o condutor procurar outro.
const NO_ANO: u32 = 5;
const PAGOS_POR_DIA: u32 = 12;

#[derive(Clone, Debug, PartialEq)]
pub enum Evento {
    Chegou,
    Partiu,
    /// Fim da linha: o trem saiu rumo a outra ferrovia.
    Seguiu,
    /// Saiu desta parada por um túnel que dá em outro ano.
    Voltou,
    /// No meio do túnel, o ano mudou.
    Ano(Epoca),
    /// No meio do túnel, a outra ferrovia começa.
    Baldeou,
    Entrega {
        carro: usize,
        moedas: u32,
        especie: Especie,
    },
    Carregou {
        carro: usize,
        especie: Especie,
    },
    Historia {
        quem: Quem,
        capitulo: usize,
        carro: usize,
    },
    /// Quem tinha reserva subiu; o condutor ajeitou o trem se foi preciso.
    Embarcou {
        quem: Quem,
        carro: usize,
    },
    /// Tinha reserva, mas não houve como: fica para a próxima passagem.
    Ficou(Quem),
    Presente(Maquina),
    Cresceu {
        estacao: usize,
        nivel: u8,
    },
    Trilho {
        projeto: String,
        commits: u32,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dia {
    pub data: String,
    pub km: f32,
    pub entregas: u32,
    pub pessoas: u32,
    pub moedas: u32,
    pub comandos: u32,
    pub falhas: u32,
    pub commits: u32,
    pub historias: Vec<(Quem, u8)>,
    /// Soma e contagem da CPU a cada quarto de hora: o relevo do bilhete.
    pub cpu: Vec<(f32, u32)>,
    pub vistos: Vec<Momento>,
    pub postal: Option<Postal>,
    /// O trem como estava quando o dia virou.
    pub formacao: Vec<Tipo>,
    pub maquina: Option<Maquina>,
    /// Paradas do dia, uma vez cada, na ordem.
    pub paradas: Vec<Passagem>,
    pub notas: Vec<Nota>,
}

/// Um carimbo do diário.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Passagem {
    pub linha: String,
    pub pos: usize,
    pub hora: f32,
    pub epoca: Epoca,
    /// Primeira vez do trem nesta estação.
    pub nova: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Nota {
    pub hora: f32,
    pub texto: String,
}

/// A melhor vista do dia. A imagem fica ao lado do save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Postal {
    pub nota: i32,
    pub hora: f32,
    pub legenda: String,
}

impl Dia {
    pub fn novo(data: &str) -> Self {
        Self { data: data.into(), cpu: vec![(0.0, 0); 96], ..Self::default() }
    }
    /// CPU média do quarto de hora, se o jogo estava aberto.
    pub fn altura(&self, q: usize) -> Option<f32> {
        self.cpu.get(q).filter(|c| c.1 > 0).map(|c| c.0 / c.1 as f32)
    }
    pub fn pico(&self) -> Option<(usize, f32)> {
        (0..96).filter_map(|q| Some((q, self.altura(q)?))).max_by(|a, b| a.1.total_cmp(&b.1))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Projeto {
    pub caminho: String,
    pub nome: String,
    pub commits: u32,
    pub versoes: u32,
    /// (semana desde 1970, commits).
    pub semanas: Vec<(u32, u32)>,
    /// Falso até a primeira leitura: histórico antigo vira mapa, não prêmio.
    pub lido: bool,
}

/// Como cada linha ficou quando o trem foi rodar em outra.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Guardada {
    pub pos: usize,
    pub desce: bool,
    pub vilas: Vec<u32>,
    pub lembrancas: Vec<u8>,
    pub carimbos: Vec<u8>,
    pub voltas: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Mundo {
    /// Linha em que o trem está.
    pub linha: String,
    pub guardadas: BTreeMap<String, Guardada>,
    pub pos: usize,
    pub desce: bool,
    /// Quilômetros já feitos no trecho atual.
    pub feito: f32,
    pub parado: Option<f32>,
    pub trem: Vec<Carro>,
    pub patio: Vec<Tipo>,
    pub vagas: usize,
    pub moedas: u32,
    pub maquina: Maquina,
    /// O ano em que o trem está, na linha que tem outros anos.
    pub epoca: Epoca,
    /// O ano que você escolheu; sem escolha, o condutor muda de vez em quando.
    pub ano_fixo: Option<Epoca>,
    /// O ano do outro lado do túnel, enquanto o trem vai para ele.
    pub outro_ano: Option<Epoca>,
    /// Paradas feitas desde a última mudança de ano.
    pub no_ano: u32,
    /// Por linha, os anos em que se parou em cada estação: um bit para cada.
    /// Vazio num save antigo: aí todo carimbo que já existe é de hoje.
    #[serde(default)]
    pub anos: BTreeMap<String, Vec<u8>>,
    pub maquinas: Vec<Maquina>,
    pub vilas: Vec<u32>,
    pub ofertas: Vec<Lote>,
    pub capitulos: Vec<u8>,
    pub km: f32,
    pub dia: Dia,
    pub album: Vec<Dia>,
    pub projetos: Vec<Projeto>,
    pub mudo: bool,
    /// Som ambiente também com o painel fechado.
    pub som_faixa: bool,
    /// Pessoas que o condutor embarca sozinho na próxima passagem.
    pub reservas: Vec<Quem>,
    /// Estações cuja lembrança já está na estante.
    pub lembrancas: Vec<u8>,
    /// Conversas já tidas, para o morador não se repetir.
    pub conversas: u32,
    pub media: f32,
    /// Ao fim da linha, o trem segue por outra em vez de voltar.
    pub seguir: bool,
    /// Linhas que você pediu, na ordem.
    pub roteiro: Vec<String>,
    /// Para onde o trem vai, enquanto deixa a linha.
    pub ligacao: Option<String>,
    /// Estação em que o trem entrou nesta linha ou virou pela última vez.
    pub origem: usize,
    /// Vezes que esta linha foi percorrida de ponta a ponta.
    pub voltas: u32,
    /// Estações desta linha em que o trem já parou. Ausente no save, começa vazio, e não com Curitiba.
    #[serde(default)]
    pub carimbos: Vec<u8>,
    /// Linhas seguidas nesta região.
    pub etapas: u32,
    /// Notas do diário de hoje que você já leu.
    pub lidas: usize,
    rng: Rng,
    #[serde(skip)]
    pub hora: f32,
    /// Largura da faixa em pixels do jogo: o túnel entre duas linhas precisa cobri-la.
    #[serde(skip)]
    pub largura: f32,
    #[serde(skip)]
    pub vel: f32,
    #[serde(skip)]
    pub eventos: Vec<Evento>,
}

impl Default for Mundo {
    fn default() -> Self {
        Self::novo(1)
    }
}

impl Mundo {
    pub fn novo(seed: u64) -> Self {
        let mut m = Self {
            linha: PARANA.into(),
            guardadas: BTreeMap::new(),
            pos: 0,
            desce: true,
            feito: 0.0,
            parado: Some(PARADA * 2.0),
            trem: [Tipo::Cargueiro, Tipo::Correio, Tipo::Passageiros].map(Carro::novo).to_vec(),
            patio: Vec::new(),
            vagas: 4,
            moedas: 60,
            maquina: Maquina::Aurora,
            epoca: Epoca::Hoje,
            ano_fixo: None,
            outro_ano: None,
            no_ano: 0,
            anos: BTreeMap::new(),
            maquinas: vec![Maquina::Aurora],
            vilas: vec![0; linha::achar(PARANA).map_or(0, Linha::n)],
            ofertas: Vec::new(),
            capitulos: vec![0; PESSOAS.len()],
            km: 0.0,
            dia: Dia::novo(""),
            album: Vec::new(),
            projetos: Vec::new(),
            mudo: false,
            som_faixa: false,
            reservas: Vec::new(),
            lembrancas: Vec::new(),
            conversas: 0,
            media: 0.15,
            seguir: true,
            roteiro: Vec::new(),
            ligacao: None,
            origem: 0,
            voltas: 0,
            carimbos: Vec::new(),
            etapas: 1,
            lidas: 0,
            rng: Rng::new(seed),
            hora: 12.0,
            largura: 1280.0,
            vel: 0.0,
            eventos: Vec::new(),
        };
        m.carimbar();
        m.anunciar();
        m
    }

    /// Saves de antes do diário: onde houve entrega, o trem parou.
    pub fn recuperar(&mut self) {
        let parou = |carimbos: &mut Vec<u8>, vilas: &[u32], lembrancas: &[u8]| {
            for i in 0..vilas.len() as u8 {
                if (vilas[usize::from(i)] > 0 || lembrancas.contains(&i)) && !carimbos.contains(&i) {
                    carimbos.push(i);
                }
            }
        };
        let inteira = |v: &[u32]| u32::from(v.first() > Some(&0) && v.last() > Some(&0));
        parou(&mut self.carimbos, &self.vilas, &self.lembrancas);
        self.voltas = self.voltas.max(inteira(&self.vilas));
        for g in self.guardadas.values_mut() {
            parou(&mut g.carimbos, &g.vilas, &g.lembrancas);
            g.voltas = g.voltas.max(inteira(&g.vilas));
        }
    }

    /// Um save editado à mão não pode derrubar o jogo.
    pub fn valido(&self) -> bool {
        let Some(n) = linha::achar(&self.linha).map(Linha::n) else { return false };
        let lote_ok = |l: &Lote| l.destino < n && l.km > 0.0 && l.base.is_finite() && l.ganho.is_finite();
        self.pos < n
            && (self.pos + 1 < n || !self.desce)
            && (self.pos > 0 || self.desce)
            && self.vilas.len() == n
            && self.capitulos.len() == PESSOAS.len()
            && !self.trem.is_empty()
            && self.vagas <= VAGAS_MAX
            && self.trem.len() <= self.vagas
            && self.dia.cpu.len() == 96
            && self.feito.is_finite()
            && self.trem.iter().filter_map(|c| c.lote.as_ref()).all(lote_ok)
            && self.ofertas.iter().all(lote_ok)
            && self.reservas.len() <= PESSOAS.len()
    }

    /// A máquina que puxa o trem neste ano: a sua, hoje; a da linha, em outros tempos.
    pub fn tracao(&self) -> Maquina {
        match self.ano() {
            Epoca::Hoje => self.maquina,
            Epoca::Sessenta => Maquina::Porto,
            Epoca::Abertura | Epoca::Trinta => Maquina::Pedreiras,
        }
    }
    /// Só a Serra do Mar tem outros anos, por enquanto.
    pub fn ano(&self) -> Epoca {
        if self.l().id == PARANA { self.epoca } else { Epoca::Hoje }
    }
    /// Anos já carimbados numa parada desta linha: um bit para cada.
    pub fn anos_em(&self, i: usize) -> u8 {
        self.anos.get(&self.linha).and_then(|v| v.get(i)).copied().unwrap_or(0)
            | u8::from(self.carimbos.contains(&(i as u8)) && !self.anos.contains_key(&self.linha)) << Epoca::Hoje as u8
    }
    /// O ano menos visto, que não o de agora. No empate, o mais antigo.
    fn ano_menos_visto(&self) -> Epoca {
        let n = linha::achar(PARANA).map_or(0, Linha::n);
        let vistos = |e: Epoca| {
            let v = self.anos.get(PARANA);
            (0..n).filter(|i| v.and_then(|v| v.get(*i)).is_some_and(|b| b >> e as u8 & 1 == 1)).count()
        };
        Epoca::TODAS.into_iter().filter(|e| *e != self.epoca).min_by_key(|e| vistos(*e)).unwrap_or_default()
    }
    fn alguem_a_bordo(&self) -> bool {
        self.trem.iter().filter_map(|c| c.lote.as_ref()).any(|l| l.quem.is_some())
    }
    /// Para que ano o próximo túnel leva, se leva. Quem tem reserva espera no presente.
    fn ano_seguinte(&mut self) -> Option<Epoca> {
        if self.linha != PARANA || self.alguem_a_bordo() {
            return None;
        }
        // O túnel precisa cobrir a tela inteira na troca e acabar antes da próxima parada.
        if self.trecho_km() * self.px_km() < self.largura * 2.0 + 500.0 {
            return None;
        }
        let quer = match self.ano_fixo {
            Some(e) => e,
            None if !self.reservas.is_empty() => Epoca::Hoje,
            // O presente é a casa: de cada visita ao passado o trem volta para cá. O túnel varia.
            None if self.no_ano >= NO_ANO && self.vista().montanha() && self.rng.chance(0.4) => {
                if self.epoca == Epoca::Hoje { self.ano_menos_visto() } else { Epoca::Hoje }
            }
            None => self.epoca,
        };
        (quer != self.epoca).then_some(quer)
    }
    /// Você escolhe o ano; `None` devolve a escolha ao condutor.
    pub fn fixar_ano(&mut self, e: Option<Epoca>) {
        self.ano_fixo = e;
    }
    /// O ano em que o trem entra na linha que tem outros anos.
    fn abrir_ano(&mut self) {
        self.outro_ano = None;
        self.no_ano = 0;
        if self.linha == PARANA {
            self.epoca = match self.ano_fixo {
                Some(e) => e,
                None if !self.reservas.is_empty() => Epoca::Hoje,
                None => self.ano_menos_visto(),
            };
        }
    }
    /// A linha em que o trem roda. Um nome desconhecido, de um save de outra versão, cai no Paraná.
    pub fn l(&self) -> &'static Linha {
        linha::achar(&self.linha).unwrap_or(&linha::linhas()[0])
    }
    pub fn n(&self) -> usize {
        self.l().n()
    }
    pub fn estacao(&self, i: usize) -> &'static Estacao {
        &self.l().estacoes[i]
    }
    /// Aqui e a próxima parada.
    pub fn aqui(&self) -> &'static Estacao {
        self.estacao(self.pos)
    }
    pub fn adiante(&self) -> &'static Estacao {
        self.estacao(self.proxima())
    }
    /// Para onde se vai: a próxima parada ou, deixando a linha, a outra ferrovia.
    pub fn rumo(&self) -> &'static str {
        self.ligacao.as_deref().and_then(linha::achar).map_or(self.adiante().nome, |l| l.nome)
    }
    pub fn vista(&self) -> Vista {
        self.l().vista(self.trecho())
    }
    /// Pixels do cenário por quilômetro desta linha.
    pub fn px_km(&self) -> f32 {
        self.l().px_km
    }

    /// Baldeação: o trem recomeça em outra linha, na estação em que a deixou.
    /// Quem estava a bordo desce e a carga é paga pelo caminho já feito.
    pub fn mudar_de_linha(&mut self, id: &str) -> bool {
        let Some(nova) = linha::achar(id).filter(|l| l.id != self.linha) else { return false };
        self.trocar(nova);
        self.abrir_ano();
        self.etapas = 1;
        self.ligacao = None;
        self.roteiro.retain(|r| r != id);
        self.parado = Some(PARADA);
        self.carimbar();
        self.anunciar();
        true
    }

    /// Guarda a linha de agora e abre a outra onde o trem a deixou.
    fn trocar(&mut self, nova: &'static Linha) {
        let id = nova.id;
        for i in 0..self.trem.len() {
            if let Some(l) = self.trem[i].lote.take() {
                self.ganhar(l.ganho.round() as u32);
            }
        }
        let velha = Guardada {
            pos: self.pos,
            desce: self.desce,
            vilas: std::mem::take(&mut self.vilas),
            lembrancas: std::mem::take(&mut self.lembrancas),
            carimbos: std::mem::take(&mut self.carimbos),
            voltas: self.voltas,
        };
        self.guardadas.insert(std::mem::replace(&mut self.linha, id.into()), velha);
        let g = self.guardadas.remove(id).filter(|g| g.pos < nova.n() && g.vilas.len() == nova.n());
        let g = g.unwrap_or_else(|| Guardada { desce: true, vilas: vec![0; nova.n()], ..Guardada::default() });
        (self.pos, self.desce) = (g.pos, if g.pos == 0 { true } else { g.desce && g.pos + 1 < nova.n() });
        (self.vilas, self.lembrancas) = (g.vilas, g.lembrancas);
        (self.carimbos, self.voltas) = (g.carimbos, g.voltas);
        self.origem = self.pos;
        self.feito = 0.0;
        self.ofertas.clear();
    }

    // ---- grande viagem ----------------------------------------------------

    fn ponta(&self) -> bool {
        self.pos == 0 || self.pos + 1 == self.n()
    }

    pub fn voltas_em(&self, id: &str) -> u32 {
        if id == self.linha { self.voltas } else { self.guardadas.get(id).map_or(0, |g| g.voltas) }
    }

    pub fn carimbos_em(&self, id: &str) -> usize {
        if id == self.linha { self.carimbos.len() } else { self.guardadas.get(id).map_or(0, |g| g.carimbos.len()) }
    }

    /// A linha que virá depois desta: a do roteiro ou, sem ele, a menos rodada e mais perto,
    /// com mudança de ares depois de algumas na mesma região.
    pub fn linha_seguinte(&self) -> Option<&'static Linha> {
        if let Some(l) = self.roteiro.iter().find_map(|id| linha::achar(id).filter(|l| l.id != self.linha)) {
            return Some(l);
        }
        if !self.reservas.is_empty() && self.linha != PARANA {
            return linha::achar(PARANA);
        }
        let aqui = self.aqui();
        linha::linhas().iter().filter(|l| l.id != self.linha).min_by_key(|l| {
            let muda = self.etapas >= ETAPAS;
            // Mudando de ares, vai para a região menos conhecida.
            let vistas = linha::linhas().iter().filter(|q| q.regiao == l.regiao && self.voltas_em(q.id) > 0).count();
            let fora = match (muda, l.regiao == self.l().regiao) {
                (false, mesma) => usize::from(!mesma),
                (true, true) => usize::MAX,
                (true, false) => vistas,
            };
            let km = aqui.longe(&l.estacoes[0]).min(aqui.longe(&l.estacoes[l.n() - 1]));
            (self.voltas_em(l.id), fora, km as i32)
        })
    }

    /// Para onde o trem vai ao sair desta parada, se a linha acaba aqui.
    /// Com alguém de nome a bordo ou com reserva, ele não abandona a linha.
    pub fn segue(&self) -> Option<&'static Linha> {
        // Quem reservou só existe hoje, na linha do Paraná: num ano fixado ou longe dali, nada a esperar.
        let espera =
            !self.reservas.is_empty() && self.linha == PARANA && self.ano_fixo.unwrap_or_default() == Epoca::Hoje;
        let livre = !espera && !self.alguem_a_bordo();
        if self.seguir && livre && self.ponta() && self.origem != self.pos { self.linha_seguinte() } else { None }
    }

    /// Mudou a decisão de seguir com o trem parado: as ofertas desta parada também mudam.
    fn rever(&mut self) {
        if self.parado.is_some() && self.ponta() && self.origem != self.pos {
            self.anunciar();
        }
    }

    pub fn alternar_viagem(&mut self) {
        self.seguir = !self.seguir;
        self.rever();
    }

    /// Põe a linha no fim do roteiro, ou a tira dele.
    pub fn pedir_linha(&mut self, id: &str) -> bool {
        if let Some(k) = self.roteiro.iter().position(|r| r == id) {
            self.roteiro.remove(k);
        } else if id != self.linha && linha::achar(id).is_some() && self.roteiro.len() < 9 {
            self.roteiro.push(id.into());
            if !self.seguir {
                self.alternar_viagem();
            }
        } else {
            return false;
        }
        true
    }

    /// Distâncias da passagem entre duas linhas, em pixels: até o meio do túnel e dali à primeira parada.
    pub fn passagem(&self) -> (f32, f32) {
        (self.largura + 120.0, self.largura + 500.0)
    }

    /// Dentro do túnel, com a faixa toda no escuro, uma linha vira a outra.
    fn baldear(&mut self) {
        let Some(nova) = self.ligacao.take().and_then(|id| linha::achar(&id)) else { return };
        let aqui = self.aqui();
        let fim = nova.n() - 1;
        let volta = aqui.longe(&nova.estacoes[fim]) < aqui.longe(&nova.estacoes[0]);
        let mesma = nova.regiao == self.l().regiao;
        self.trocar(nova);
        self.abrir_ano();
        (self.pos, self.desce) = if volta { (fim, false) } else { (0, true) };
        self.origem = self.pos;
        self.etapas = if mesma { self.etapas + 1 } else { 1 };
        self.feito = -self.passagem().1 / self.px_km();
        self.roteiro.retain(|r| r != nova.id);
        let de = self.aqui().nome;
        self.anotar(format!("Nova ferrovia: {}, a partir de {de}.", nova.nome));
        self.eventos.push(Evento::Baldeou);
    }

    pub fn anotar(&mut self, texto: String) {
        // A mesma coisa duas vezes no dia não é novidade
        if self.dia.notas.len() < 60 && !self.dia.notas.iter().any(|n| n.texto == texto) {
            self.dia.notas.push(Nota { hora: self.hora, texto });
        }
    }

    /// Lembranças já guardadas de uma linha qualquer.
    pub fn estante(&self, id: &str) -> usize {
        if id == self.linha { self.lembrancas.len() } else { self.guardadas.get(id).map_or(0, |g| g.lembrancas.len()) }
    }

    /// As cinco pessoas do caderno moram na linha do Paraná, hoje.
    pub fn em_casa(&self) -> bool {
        self.linha == PARANA && self.epoca == Epoca::Hoje
    }

    /// A próxima parada. Recém-chegado de outra linha, com `feito` negativo, é a própria ponta.
    pub fn proxima(&self) -> usize {
        if self.feito < 0.0 { self.pos } else { self.vizinha() }
    }
    fn vizinha(&self) -> usize {
        if self.desce { self.pos + 1 } else { self.pos - 1 }
    }
    pub fn trecho(&self) -> usize {
        self.pos.min(self.vizinha())
    }
    pub fn trecho_km(&self) -> f32 {
        self.l().km_entre(self.pos, self.vizinha())
    }
    pub fn serra(&self) -> bool {
        self.adiante().vista.zona() == Zona::Serra || self.aqui().vista.zona() == Zona::Serra
    }
    pub fn falta_km(&self) -> f32 {
        if self.feito < 0.0 { -self.feito } else { (self.trecho_km() - self.feito).max(0.0) }
    }
    /// Segundos até a próxima parada no ritmo de repouso.
    pub fn falta_s(&self) -> f32 {
        let (sai, entra) = self.passagem();
        let px = match self.ligacao {
            Some(_) => (sai + entra - self.feito * self.px_km()).max(0.0),
            None => self.falta_km() * self.px_km(),
        };
        px / (60.0 * self.ritmo())
    }
    /// O relevo dá o andamento: a subida pesa, o viaduto pede para olhar, o litoral solta.
    pub fn ritmo(&self) -> f32 {
        self.vista().ritmo(self.sobe())
    }
    fn sobe(&self) -> bool {
        self.l().sobe(self.pos, self.vizinha())
    }
    /// Quanto a máquina sofre, de 0 a 1.
    pub fn esforco(&self) -> f32 {
        if self.sobe() && self.vista().zona() == Zona::Serra && self.parado.is_none() { 1.0 } else { 0.0 }
    }
    pub fn nivel(&self, i: usize) -> u8 {
        CRESCE.iter().filter(|n| self.vilas[i] >= **n).count() as u8
    }

    /// Velocidade de cruzeiro. A CPU conta em relação ao seu próprio costume: um pico
    /// apressa o trem, mas deixar a máquina no máximo o dia todo não rende nada.
    pub fn cruzeiro(&self, cpu: f32) -> f32 {
        60.0 * self.ritmo() * (1.0 + 0.8 * (cpu - self.media).clamp(-0.25, 0.6))
    }

    /// `segura`: alguém está com o painel aberto decidindo o embarque.
    pub fn passo(&mut self, dt: f32, cpu: f32, segura: bool) {
        self.media += (cpu - self.media) * (dt / 600.0).min(1.0);
        if let Some(t) = self.parado {
            self.vel = 0.0;
            if segura && self.ha_embarque() {
                return;
            }
            if t - dt <= 0.0 {
                self.condutor();
                self.partir();
            } else {
                self.parado = Some(t - dt);
                if !segura && t > EMBARQUE && t - dt <= EMBARQUE {
                    self.condutor();
                }
            }
            return;
        }
        let px = if self.ligacao.is_some() { f32::MAX } else { self.falta_km() * self.px_km() };
        let alvo = self.cruzeiro(cpu).min((2.0 * FREIO * px).sqrt().max(5.0));
        self.vel += (alvo - self.vel) * (dt * if alvo < self.vel { 6.0 } else { 0.8 }).min(1.0);
        let dkm = (self.vel * dt / self.px_km()).min(px / self.px_km());
        self.feito += dkm;
        self.km += dkm;
        self.dia.km += dkm;
        let serra = self.serra();
        for i in 0..self.trem.len() {
            if self.trem[i].lote.is_some() {
                let f = fator(nota(&self.trem, i, serra).0);
                if let Some(l) = &mut self.trem[i].lote {
                    l.ganho += l.base * dkm / l.km * f;
                }
            }
        }
        if let Some(e) = self.outro_ano.filter(|_| self.feito * self.px_km() >= self.passagem().0) {
            (self.epoca, self.outro_ano, self.no_ano) = (e, None, 0);
            let texto = if e == Epoca::Hoje {
                "De volta a hoje.".into()
            } else {
                format!("Do outro lado do túnel: {}.", e.nome())
            };
            self.anotar(texto);
            self.eventos.push(Evento::Ano(e));
        }
        if self.ligacao.is_some() {
            if self.feito * self.px_km() >= self.passagem().0 {
                self.baldear();
            }
        } else if self.falta_km() * self.px_km() < 0.6 {
            self.chegar();
        }
    }

    fn chegar(&mut self) {
        self.pos = self.proxima();
        self.feito = 0.0;
        self.vel = 0.0;
        self.no_ano += 1;
        self.carimbar();
        if self.ponta() {
            self.desce = self.pos == 0;
            if self.origem.abs_diff(self.pos) + 1 == self.n() {
                self.voltas += 1;
                let l = self.l();
                self.anotar(format!("{}: {:.0} km de ponta a ponta.", l.nome, l.km()));
            }
        }
        self.parado = Some(PARADA);
        self.eventos.push(Evento::Chegou);
        for i in 0..self.trem.len() {
            if self.trem[i].lote.as_ref().is_some_and(|l| l.destino == self.pos)
                && let Some(l) = self.trem[i].lote.take()
            {
                self.entregar(i, l);
            }
        }
        self.anunciar();
        self.atender(true);
    }

    fn entregar(&mut self, carro: usize, l: Lote) {
        let moedas = (l.ganho.round() as u32).max(1);
        self.ganhar(moedas);
        self.dia.entregas += 1;
        if l.especie.gente() {
            self.dia.pessoas += l.quantos;
        }
        self.eventos.push(Evento::Entrega { carro, moedas, especie: l.especie });
        let antes = self.nivel(self.pos);
        self.vilas[self.pos] += 1;
        if self.nivel(self.pos) > antes {
            self.eventos.push(Evento::Cresceu { estacao: self.pos, nivel: antes + 1 });
        }
        if let Some(q) = l.quem {
            let k = &mut self.capitulos[q as usize];
            let cap = usize::from(*k);
            *k = (*k + 1).min(4);
            self.dia.historias.push((q, cap as u8));
            self.reservas.retain(|r| *r != q);
            self.eventos.push(Evento::Historia { quem: q, capitulo: cap, carro });
            let m = q.pessoa().presente;
            if self.capitulos[q as usize] == 4 && !self.maquinas.contains(&m) {
                self.maquinas.push(m);
                self.eventos.push(Evento::Presente(m));
            }
        }
    }

    fn ganhar(&mut self, n: u32) {
        self.moedas = self.moedas.saturating_add(n);
        self.dia.moedas = self.dia.moedas.saturating_add(n);
    }

    pub fn partir(&mut self) {
        if self.parado.is_some() {
            self.ligacao = self.segue().map(|l| l.id.into());
            if self.ponta() {
                self.origem = self.pos;
            }
            self.parado = None;
            self.ofertas.clear();
            self.outro_ano = if self.ligacao.is_none() { self.ano_seguinte() } else { None };
            self.eventos.push(match (&self.ligacao, self.outro_ano) {
                (Some(_), _) => Evento::Seguiu,
                (_, Some(_)) => Evento::Voltou,
                _ => Evento::Partiu,
            });
        }
    }

    /// Bate o carimbo desta estação no diário.
    fn carimbar(&mut self) {
        let mut nova = !self.carimbos.contains(&(self.pos as u8));
        if self.linha == PARANA {
            // Saves de antes dos outros anos: o que já tem carimbo é de hoje.
            let mut anos = self.anos.remove(PARANA).unwrap_or_default();
            if anos.len() != self.n() {
                anos = (0..self.n()).map(|i| self.anos_em(i)).collect();
            }
            let bit = 1u8 << self.epoca as u8;
            nova |= anos[self.pos] & bit == 0;
            anos[self.pos] |= bit;
            self.anos.insert(PARANA.into(), anos);
        }
        if !self.carimbos.contains(&(self.pos as u8)) {
            self.carimbos.push(self.pos as u8);
        }
        let epoca = self.ano();
        if nova || !self.dia.paradas.iter().any(|p| p.pos == self.pos && p.linha == self.linha && p.epoca == epoca) {
            let (linha, pos, hora) = (self.linha.clone(), self.pos, self.hora);
            self.dia.paradas.push(Passagem { linha, pos, hora, epoca, nova });
        }
    }

    // ---- plataforma -------------------------------------------------------

    fn a_bordo(&self, q: Quem) -> bool {
        self.trem.iter().any(|c| c.lote.as_ref().is_some_and(|l| l.quem == Some(q)))
    }

    /// Onde cada pessoa está esperando, com o capítulo da vez.
    pub fn esperando(&self) -> impl Iterator<Item = (Quem, usize)> + '_ {
        PESSOAS.iter().filter(|_| self.em_casa()).filter_map(|p| {
            let k = usize::from(self.capitulos[p.quem as usize]);
            (k < 4 && !self.a_bordo(p.quem)).then_some((p.quem, k))
        })
    }

    fn a_frente(&self, i: usize) -> bool {
        if self.desce { i > self.pos } else { i < self.pos }
    }

    fn anunciar(&mut self) {
        self.ofertas.clear();
        let pessoas: Vec<Lote> = self
            .esperando()
            .filter_map(|(q, k)| {
                let cap = &q.pessoa().capitulos[k];
                (cap.de == self.pos && self.a_frente(cap.para)).then(|| Lote {
                    especie: Especie::Gente,
                    nome: q.pessoa().nome.into(),
                    quantos: 1,
                    destino: cap.para,
                    base: (18.0 + 8.0 * k as f32) * 1.5,
                    km: self.l().km_entre(cap.de, cap.para),
                    ganho: 0.0,
                    quem: Some(q),
                })
            })
            .collect();
        self.ofertas.extend(pessoas);
        let n = 3 + usize::from(self.nivel(self.pos) >= 1) + usize::from(self.nivel(self.pos) >= 3);
        // Quem vai seguir por outra linha não leva carga desta.
        let n = if self.segue().is_some() { 0 } else { n.min(5 - self.ofertas.len().min(2)) };
        let mut usados: Vec<&str> = Vec::new();
        for k in 0..n {
            // As duas primeiras ofertas sempre servem a algum vagão deste trem.
            let especie = if k < 2 {
                let t: Vec<Tipo> = self.trem.iter().map(|c| c.tipo).filter(|t| *t != Tipo::Restaurante).collect();
                let t = self.rng.pick(&t).unwrap_or(Tipo::Passageiros);
                self.especie_para(t)
            } else {
                self.especie_da_zona()
            };
            let nomes: Vec<&'static str> =
                nomes(especie, self.ano()).into_iter().filter(|n| !usados.contains(n)).collect();
            let Some(nome) = self.rng.pick(&nomes) else { continue };
            usados.push(nome);
            let adiante: Vec<usize> = (0..self.n()).filter(|i| self.a_frente(*i)).collect();
            // Viagens curtas são mais comuns que a linha inteira.
            let mut longe = self.rng.below(adiante.len()).min(self.rng.below(adiante.len()));
            longe = (longe + 1).min(adiante.len() - 1);
            let destino = if self.desce { adiante[longe] } else { adiante[adiante.len() - 1 - longe] };
            let km = self.l().km_entre(self.pos, destino);
            // O frete paga o tempo de viagem, não a escala do mapa.
            let longe = km * self.px_km() / 1000.0;
            let (fixo, por_km, faixa) = match especie {
                Especie::Gente => (4.0, 0.22, (6, 24)),
                Especie::Turistas | Especie::Noturnos => (5.0, 0.22, (6, 16)),
                Especie::Malote => (5.0, 0.20, (2, 9)),
                Especie::Caixas => (4.0, 0.22, (8, 20)),
                Especie::Liquido => (8.0, 0.28, (6, 12)),
                Especie::Granel => (4.0, 0.22, (10, 30)),
            };
            let quantos = faixa.0 + self.rng.below((faixa.1 - faixa.0 + 1) as usize) as u32;
            self.ofertas.push(Lote {
                especie,
                nome: nome.into(),
                quantos,
                destino,
                base: (fixo + por_km * longe) * FRETE,
                km,
                ganho: 0.0,
                quem: None,
            });
        }
    }

    fn especie_para(&mut self, t: Tipo) -> Especie {
        match t {
            Tipo::Correio => Especie::Malote,
            Tipo::Cargueiro => Especie::Caixas,
            Tipo::Tanque => Especie::Liquido,
            Tipo::Gondola => Especie::Granel,
            Tipo::Panoramico if self.rng.chance(0.7) => Especie::Turistas,
            Tipo::Dormitorio if self.rng.chance(0.7) => Especie::Noturnos,
            _ => Especie::Gente,
        }
    }

    fn especie_da_zona(&mut self) -> Especie {
        use Especie::{Caixas, Gente, Granel, Liquido, Malote, Noturnos, Turistas};
        let v: &[Especie] = match self.aqui().vista.zona() {
            Zona::Planalto => &[Gente, Noturnos, Malote, Granel, Turistas, Caixas],
            Zona::Serra => &[Turistas, Turistas, Granel, Gente, Caixas],
            Zona::Litoral => &[Liquido, Caixas, Gente, Turistas, Malote, Noturnos],
        };
        self.rng.pick(v).unwrap_or(Gente)
    }

    /// Melhor vagão livre para a oferta, com a nota que ela teria ali.
    pub fn lugar(&self, l: &Lote) -> Option<(usize, i32)> {
        let serra = self.serra();
        (0..self.trem.len())
            .filter(|i| self.trem[*i].lote.is_none() && self.trem[*i].tipo.aceita(l.especie))
            .filter(|i| match l.quem {
                Some(q) => {
                    let k = usize::from(self.capitulos[q as usize]).min(3);
                    q.pessoa().capitulos[k].pedido.serve(&self.trem, *i)
                }
                None => true,
            })
            .map(|i| {
                let mut t = self.trem.clone();
                t[i].lote = Some(l.clone());
                (i, nota(&t, i, serra).0)
            })
            .max_by_key(|x| x.1)
    }

    pub fn ha_embarque(&self) -> bool {
        self.ofertas.iter().any(|l| self.lugar(l).is_some())
    }

    pub fn embarcar(&mut self, k: usize) -> bool {
        let Some((i, _)) = self.ofertas.get(k).and_then(|l| self.lugar(l)) else {
            return false;
        };
        let l = self.ofertas.remove(k);
        self.eventos.push(match l.quem {
            Some(quem) => Evento::Embarcou { quem, carro: i },
            None => Evento::Carregou { carro: i, especie: l.especie },
        });
        self.trem[i].lote = Some(l);
        true
    }

    /// Leva a lembrança desta parada, uma vez só.
    pub fn lembrar(&mut self) -> bool {
        let i = self.pos as u8;
        let nova = self.parado.is_some() && !self.lembrancas.contains(&i);
        if nova {
            self.lembrancas.push(i);
            let e = self.aqui();
            self.anotar(format!("Lembrança de {}: {}.", e.nome, e.parada.lembranca.to_lowercase()));
        }
        nova
    }

    // ---- reservas ---------------------------------------------------------

    pub fn capitulo(&self, q: Quem) -> Option<&'static crate::historias::Capitulo> {
        q.pessoa().capitulos.get(usize::from(self.capitulos[q as usize]))
    }

    pub fn reservado(&self, q: Quem) -> bool {
        self.reservas.contains(&q)
    }

    /// Marca ou desmarca. Se a pessoa está na plataforma agora, já sobe.
    pub fn reservar(&mut self, q: Quem) -> bool {
        if self.reservado(q) {
            self.reservas.retain(|r| *r != q);
            self.rever();
            return true;
        }
        if self.capitulo(q).is_none() || self.a_bordo(q) {
            return false;
        }
        self.reservas.push(q);
        // O trem precisa voltar ao presente para buscar esta pessoa.
        self.ano_fixo = self.ano_fixo.filter(|e| *e == Epoca::Hoje);
        self.rever();
        self.atender(false);
        true
    }

    /// O que o condutor precisaria fazer para levar esta pessoa com o trem de agora, vazio.
    pub fn falta(&self, q: Quem) -> Option<Tipo> {
        let cap = self.capitulo(q)?;
        let vazio: Vec<Carro> = self.trem.iter().map(|c| Carro::novo(c.tipo)).collect();
        if manobra(&vazio, &self.patio, self.vagas, cap.pedido).is_some() {
            return None;
        }
        Some(match cap.pedido {
            Pedido::Panoramico => Tipo::Panoramico,
            Pedido::Dormitorio => Tipo::Dormitorio,
            Pedido::Restaurante if !self.tem(Tipo::Restaurante) => Tipo::Restaurante,
            _ => Tipo::Passageiros,
        })
    }

    fn tem(&self, t: Tipo) -> bool {
        self.patio.contains(&t) || self.trem.iter().any(|c| c.tipo == t)
    }

    /// Segundos até o trem passar na estação da pessoa, no sentido em que ela viaja.
    pub fn passa_em(&self, q: Quem) -> Option<f32> {
        if !self.em_casa() {
            return None;
        }
        let (l, n) = (self.l(), self.n());
        let cap = self.capitulo(q)?;
        let (mut pos, mut desce) = (self.pos, self.desce);
        let mut s = 0.0;
        if self.parado.is_some() && pos == cap.de && desce == (cap.para > cap.de) {
            return Some(0.0);
        }
        if let Some(p) = self.parado {
            s += p;
        }
        for k in 0..4 * n {
            let prox = if desce { pos + 1 } else { pos - 1 };
            let km = if k == 0 { self.falta_km() } else { l.km_entre(pos, prox) };
            s += km * self.px_km() / (60.0 * l.vista(pos.min(prox)).ritmo(l.sobe(pos, prox)));
            pos = prox;
            if pos == 0 || pos == n - 1 {
                desce = pos == 0;
            }
            if pos == cap.de && desce == (cap.para > cap.de) {
                return Some(s);
            }
            s += PARADA;
        }
        None
    }

    /// Embarca quem reservou e está nesta plataforma.
    fn atender(&mut self, avisa: bool) {
        if self.parado.is_none() {
            return;
        }
        for q in self.reservas.clone() {
            let Some(k) = self.ofertas.iter().position(|l| l.quem == Some(q)) else { continue };
            let Some(cap) = self.capitulo(q) else { continue };
            match manobra(&self.trem, &self.patio, self.vagas, cap.pedido) {
                Some((trem, patio, i)) => {
                    self.trem = trem;
                    self.patio = patio;
                    self.trem[i].lote = Some(self.ofertas.remove(k));
                    self.eventos.push(Evento::Embarcou { quem: q, carro: i });
                }
                None if avisa => self.eventos.push(Evento::Ficou(q)),
                None => {}
            }
        }
    }

    /// Esta carga ainda estaria no caminho quando alguém com reserva fosse subir?
    fn atrapalha(&self, i: usize, l: &Lote) -> bool {
        let depois = |a: usize, b: usize| if self.desce { a > b } else { a < b };
        self.em_casa()
            && self.reservas.iter().any(|q| {
                let Some(cap) = self.capitulo(*q) else { return false };
                if self.a_bordo(*q)
                    || !depois(cap.de, self.pos)
                    || !depois(cap.para, cap.de)
                    || !depois(l.destino, cap.de)
                {
                    return false;
                }
                let mut t = self.trem.clone();
                for c in &mut t {
                    if c.lote.as_ref().is_some_and(|x| !depois(x.destino, cap.de)) {
                        c.lote = None;
                    }
                }
                let antes = manobra(&t, &self.patio, self.vagas, cap.pedido).is_some();
                t[i].lote = Some(l.clone());
                antes && manobra(&t, &self.patio, self.vagas, cap.pedido).is_none()
            })
    }

    /// Sem ninguém no painel, o condutor cuida da carga comum. Pessoas esperam por você.
    fn condutor(&mut self) {
        while let Some(k) = self.preferida() {
            self.embarcar(k);
        }
    }

    /// Quem o condutor vai embarcar aqui, e em que vagão: é onde essa gente espera.
    pub fn previsao(&self) -> Vec<(usize, Especie, u32)> {
        let mut m = Self { album: Vec::new(), ..self.clone() };
        let mut v = Vec::new();
        while let Some((k, i)) = m.preferida().and_then(|k| Some((k, m.lugar(&m.ofertas[k])?.0))) {
            v.push((i, m.ofertas[k].especie, m.ofertas[k].quantos));
            m.embarcar(k);
        }
        v
    }

    fn preferida(&self) -> Option<usize> {
        (0..self.ofertas.len())
            .filter(|k| self.ofertas[*k].quem.is_none())
            .filter_map(|k| {
                let (i, n) = self.lugar(&self.ofertas[k])?;
                (!self.atrapalha(i, &self.ofertas[k])).then(|| (k, self.ofertas[k].base * fator(n)))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
    }

    // ---- oficina ----------------------------------------------------------

    pub fn mover(&mut self, i: usize, frente: bool) -> bool {
        let Some(j) = (if frente { Some(i + 1) } else { i.checked_sub(1) }) else {
            return false;
        };
        if i >= self.trem.len() || j >= self.trem.len() {
            return false;
        }
        self.trem.swap(i, j);
        true
    }

    pub fn guardar(&mut self, i: usize) -> bool {
        if self.trem.len() < 2 || self.trem.get(i).is_none_or(|c| c.lote.is_some()) {
            return false;
        }
        self.patio.push(self.trem.remove(i).tipo);
        true
    }

    pub fn engatar(&mut self, t: Tipo) -> bool {
        let Some(k) = self.patio.iter().position(|p| *p == t) else { return false };
        if self.trem.len() >= self.vagas {
            return false;
        }
        self.patio.remove(k);
        self.trem.insert(0, Carro::novo(t));
        true
    }

    pub fn comprar(&mut self, t: Tipo) -> bool {
        let p = t.ficha().preco;
        if self.moedas < p {
            return false;
        }
        self.moedas -= p;
        self.patio.push(t);
        self.engatar(t);
        true
    }

    pub fn preco_vaga(&self) -> Option<u32> {
        [90, 200, 380].get(self.vagas.saturating_sub(4)).copied()
    }

    pub fn ampliar(&mut self) -> bool {
        let Some(p) = self.preco_vaga().filter(|p| *p <= self.moedas) else { return false };
        self.moedas -= p;
        self.vagas += 1;
        true
    }

    // ---- o computador -----------------------------------------------------

    /// Comando real que terminou. Só os longos rendem, com teto diário.
    pub fn comando(&mut self, segundos: f32, ok: bool) -> u32 {
        if !ok {
            self.dia.falhas += 1;
            return 0;
        }
        if segundos < 5.0 {
            return 0;
        }
        self.dia.comandos += 1;
        if self.dia.comandos > PAGOS_POR_DIA {
            return 0;
        }
        let n = 5 + (segundos / 30.0).min(15.0) as u32;
        self.ganhar(n);
        n
    }

    /// Leitura nova de um repositório.
    pub fn projeto(&mut self, novo: Projeto) {
        let Some(p) = self.projetos.iter_mut().find(|p| p.caminho == novo.caminho) else { return };
        let feitos = if p.lido { novo.commits.saturating_sub(p.commits) } else { 0 };
        let nome = novo.nome.clone();
        *p = novo;
        if feitos > 0 {
            let pagos = PAGOS_POR_DIA.saturating_sub(self.dia.commits).min(feitos);
            self.dia.commits += feitos;
            self.ganhar(pagos * 3);
            self.eventos.push(Evento::Trilho { projeto: nome, commits: feitos });
        }
    }

    pub fn amostra(&mut self, cpu: f32, hora: f32) {
        let q = ((hora * 4.0) as usize).min(95);
        self.dia.cpu[q].0 += cpu;
        self.dia.cpu[q].1 += 1;
    }

    /// Vira a página do álbum quando a data muda.
    pub fn hoje(&mut self, data: &str) {
        if self.dia.data == data {
            return;
        }
        if self.dia.data.is_empty() {
            self.dia.data = data.into();
            return;
        }
        self.dia.formacao = self.trem.iter().map(|c| c.tipo).collect();
        self.dia.maquina = Some(self.maquina);
        self.lidas = 0;
        let mut velho = std::mem::replace(&mut self.dia, Dia::novo(data));
        if velho.km > 0.5 {
            velho.paradas.truncate(60);
            self.album.push(velho);
        }
    }
}

type Manobra = (Vec<Carro>, Vec<Tipo>, usize);

/// A menor mudança que abre lugar para o pedido: primeiro nada, depois um vagão de lugar,
/// depois o pátio, depois dois vagões. Carga a bordo viaja junto com o seu vagão.
fn manobra(trem: &[Carro], patio: &[Tipo], vagas: usize, pedido: Pedido) -> Option<Manobra> {
    // Número do vagão no trem atual, ou `trem.len() + k` para o que vem do pátio.
    let de = |i: usize| trem.get(i).cloned().unwrap_or_else(|| Carro::novo(patio[i - trem.len()]));
    let serve = |o: &[usize]| {
        let t: Vec<Carro> = o
            .iter()
            .map(|i| Carro::novo(if *i < trem.len() { trem[*i].tipo } else { patio[i - trem.len()] }))
            .collect();
        (0..o.len()).rev().find(|k| trem.get(o[*k]).is_none_or(|c| c.lote.is_none()) && pedido.serve(&t, *k))
    };
    let muda = |o: &[usize]| {
        let mut v = Vec::new();
        for a in 0..o.len() {
            for b in (0..o.len()).filter(|b| *b != a) {
                let mut n = o.to_vec();
                let x = n.remove(a);
                n.insert(b, x);
                v.push(n);
            }
        }
        v
    };
    let base: Vec<usize> = (0..trem.len()).collect();
    let mut com_patio = Vec::new();
    for k in 0..patio.len() {
        if patio[..k].contains(&patio[k]) {
            continue;
        }
        if trem.len() < vagas {
            let mut n = base.clone();
            n.insert(0, trem.len() + k);
            com_patio.push(n);
        }
        for i in (0..trem.len()).filter(|i| trem[*i].lote.is_none()) {
            let mut n = base.clone();
            n[i] = trem.len() + k;
            com_patio.push(n);
        }
    }
    let um = muda(&base);
    let ordem = std::iter::once(base)
        .chain(um.iter().cloned())
        .chain(com_patio.iter().cloned())
        .chain(um.iter().flat_map(|o| muda(o)))
        .chain(com_patio.iter().flat_map(|o| muda(o)));
    for o in ordem {
        if let Some(i) = serve(&o) {
            let mut resto: Vec<Tipo> =
                (0..patio.len()).filter(|k| !o.contains(&(trem.len() + k))).map(|k| patio[k]).collect();
            resto.extend((0..trem.len()).filter(|k| !o.contains(k)).map(|k| trem[k].tipo));
            return Some((o.iter().map(|k| de(*k)).collect(), resto, i));
        }
    }
    None
}

/// O que viaja em cada ano: ninguém despacha futsal em 1885.
fn nomes(e: Especie, ano: Epoca) -> Vec<&'static str> {
    let ainda_nao = |n: &str| match n {
        "um time de futsal" | "trilheiros" | "observadores de aves" => Epoca::Sessenta,
        "uma excursão de avós"
        | "enfermeiras do plantão"
        | "bicicletas"
        | "balas de banana"
        | "fotógrafos"
        | "revistas"
        | "água mineral" => Epoca::Trinta,
        _ => Epoca::Abertura,
    };
    let so_entao: &[&str] = match (e, ano) {
        (Especie::Gente, Epoca::Abertura) => &["imigrantes", "tropeiros"],
        (Especie::Gente, Epoca::Trinta) => &["operários", "um time de futebol"],
        (Especie::Turistas, Epoca::Abertura) => &["gente da Corte"],
        (Especie::Turistas, Epoca::Trinta) => &["famílias de piquenique"],
        _ => &[],
    };
    de_sempre(e).iter().filter(|n| ainda_nao(n) <= ano).chain(so_entao).copied().collect()
}

fn de_sempre(e: Especie) -> &'static [&'static str] {
    match e {
        Especie::Gente => &[
            "feirantes",
            "estudantes",
            "um time de futsal",
            "um coral",
            "famílias",
            "ferroviários de folga",
            "uma excursão de avós",
        ],
        Especie::Turistas => &["turistas", "fotógrafos", "observadores de aves", "recém-casados", "trilheiros"],
        Especie::Noturnos => &["enfermeiras do plantão", "padeiros", "músicos da noite", "vigias"],
        Especie::Malote => &["cartas", "cartões-postais", "jornais", "um telegrama urgente", "revistas"],
        Especie::Caixas => {
            &["erva-mate", "bananas", "pinhão", "cerâmica", "livros usados", "balas de banana", "bicicletas"]
        }
        Especie::Liquido => &["leite", "querosene", "cachaça de Morretes", "água mineral"],
        Especie::Granel => &["areia", "brita", "carvão", "sal", "milho"],
    }
}
