//! As ferrovias. Cada uma vem de um arquivo em `dados/`: estações, relevo, moradores e placas.
//! Quilômetros, altitudes e coordenadas são reais; moradores, objetos e serviços são ficção.
use crate::estacoes::Predio;
use crate::figura::{Figura, Traje};
use crate::placas::{Forma, Placa};
use crate::vista::{Flora, Vista};
use cpu_express::theme::Rgb;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Regiao {
    Brasil,
    Europa,
    Eua,
}

impl Regiao {
    pub const TODAS: [Self; 3] = [Self::Brasil, Self::Europa, Self::Eua];
    pub fn nome(self) -> &'static str {
        ["Brasil", "Europa", "Estados Unidos"][self as usize]
    }
}

/// O que cada parada tem de seu: quem mora ali, o que se leva de lembrança e a cor da banca.
pub struct Parada {
    pub morador: &'static str,
    /// Roupa, pele e cabelo do morador.
    pub quem: Figura,
    pub falas: [&'static str; 3],
    pub lembranca: &'static str,
    pub conta: &'static str,
    /// Toldo e mercadoria da banca.
    pub banca: (Rgb, Rgb),
    /// Parede da estação vista da plataforma.
    pub parede: Rgb,
}

pub struct Estacao {
    pub nome: &'static str,
    /// Nome que cabe debaixo de um grupo na plataforma.
    pub curto: &'static str,
    pub km: f32,
    pub alt: f32,
    pub lat: f32,
    pub lon: f32,
    /// Paisagem daqui até a próxima.
    pub vista: Vista,
    pub predio: (Predio, Rgb, Rgb),
    pub placa: Placa,
    pub parada: Parada,
}

impl Estacao {
    /// Número próprio, para sortear quem espera e o bicho da casa.
    /// Quilômetros em linha reta até outra estação.
    pub fn longe(&self, o: &Self) -> f32 {
        let (a, b) = (self.lat.to_radians(), o.lat.to_radians());
        let (da, dl) = ((b - a) / 2.0, (o.lon - self.lon).to_radians() / 2.0);
        let h = da.sin().powi(2) + a.cos() * b.cos() * dl.sin().powi(2);
        12742.0 * h.sqrt().min(1.0).asin()
    }
    pub fn semente(&self) -> i64 {
        self.nome.bytes().fold(5i64, |a, b| (a * 33 + i64::from(b)) % 99_991)
    }
}

pub struct Linha {
    pub id: &'static str,
    pub nome: &'static str,
    pub regiao: Regiao,
    pub rota: &'static str,
    pub nota: &'static str,
    pub estacoes: Vec<Estacao>,
    /// Pixels do cenário por quilômetro. Cada linha se percorre em cerca de meia hora:
    /// a de 100 km e a de 4.000 rendem viagens do mesmo tamanho.
    pub px_km: f32,
}

/// Pixels de cenário entre duas paradas, em média.
const VAO: f32 = 8400.0;

impl Linha {
    pub fn n(&self) -> usize {
        self.estacoes.len()
    }
    pub fn km(&self) -> f32 {
        self.estacoes[self.n() - 1].km
    }
    pub fn km_entre(&self, a: usize, b: usize) -> f32 {
        (self.estacoes[a].km - self.estacoes[b].km).abs()
    }
    pub fn vista(&self, trecho: usize) -> Vista {
        self.estacoes[trecho].vista
    }
    /// Se quem vai de `a` para `b` está subindo.
    pub fn sobe(&self, a: usize, b: usize) -> bool {
        self.estacoes[b].alt > self.estacoes[a].alt
    }
    /// Semente do trecho: vistas iguais em lugares diferentes não se repetem.
    pub fn semente(&self, trecho: usize) -> i64 {
        if self.id == PARANA {
            return self.vista(trecho) as i64;
        }
        self.id.bytes().fold(7i64, |a, b| (a * 31 + i64::from(b)) % 9973) + 100 + trecho as i64
    }
    pub fn flora(&self, trecho: usize) -> Flora {
        let e = &self.estacoes[trecho];
        match self.regiao {
            Regiao::Brasil if e.lat < -23.6 => Flora::Sul,
            Regiao::Brasil => Flora::Tropical,
            _ => Flora::Temperada,
        }
    }
    /// Rio e várzea em terra baixa: sem serra no fundo quando as paradas em volta estão na mesma altura.
    pub fn plano(&self, trecho: usize) -> bool {
        let volta = &self.estacoes[trecho.saturating_sub(1)..(trecho + 3).min(self.n())];
        let (min, max) = volta.iter().fold((f32::MAX, f32::MIN), |(a, b), e| (a.min(e.alt), b.max(e.alt)));
        self.id != PARANA
            && max - min < 120.0
            && matches!(self.vista(trecho), Vista::Rio | Vista::Represa | Vista::Varzea)
    }
    /// Neve no chão neste mês?
    pub fn neva(&self, trecho: usize, mes: u8) -> bool {
        let (a, b) = (&self.estacoes[trecho], &self.estacoes[(trecho + 1).min(self.n() - 1)]);
        let (alt, lat) = ((a.alt + b.alt) / 2.0, (a.lat + b.lat) / 2.0);
        self.regiao != Regiao::Brasil
            && matches!(mes, 12 | 1..=3)
            && !matches!(
                self.vista(trecho),
                Vista::Mediterraneo | Vista::Pacifico | Vista::Pantano | Vista::Vinhedo | Vista::Deserto
            )
            && lat + alt / 150.0 > if self.regiao == Regiao::Eua { 44.5 } else { 51.5 }
    }
}

pub const PARANA: &str = "parana";

const DADOS: &[&str] = &[
    include_str!("../dados/parana.txt"),
    include_str!("../dados/brasil-1.txt"),
    include_str!("../dados/brasil-2.txt"),
    include_str!("../dados/europa.txt"),
    include_str!("../dados/europa-2.txt"),
    include_str!("../dados/europa-3.txt"),
    include_str!("../dados/eua.txt"),
    include_str!("../dados/eua-2.txt"),
    include_str!("../dados/eua-3.txt"),
];

pub fn linhas() -> &'static [Linha] {
    static LINHAS: OnceLock<Vec<Linha>> = OnceLock::new();
    LINHAS.get_or_init(|| {
        let mut v = Vec::new();
        for d in DADOS {
            if let Err(e) = ler(d, &mut v) {
                panic!("dados das linhas: {e}");
            }
        }
        v
    })
}

pub fn achar(id: &str) -> Option<&'static Linha> {
    linhas().iter().find(|l| l.id == id)
}

fn cor(s: &str) -> Option<Rgb> {
    (s.len() == 6).then(|| u32::from_str_radix(s, 16).ok()).flatten()
}

fn cores<const K: usize>(s: &str) -> Option<[Rgb; K]> {
    let v: Option<Vec<Rgb>> = s.split_whitespace().map(cor).collect();
    v?.try_into().ok()
}

/// Lê um arquivo de linhas. O formato está em `dados/FORMATO.md`.
fn ler(texto: &'static str, saida: &mut Vec<Linha>) -> Result<(), String> {
    let mut ls = texto
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim_end()))
        .filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
        .peekable();
    while let Some((i, l)) = ls.next() {
        let ruim = || format!("linha {i}: {l}");
        let (cabeca, resto) = l.split_once(' ').ok_or_else(ruim)?;
        if cabeca == "@linha" {
            let [id, nome, regiao] = campos(resto).ok_or_else(ruim)?;
            let regiao = match regiao {
                "brasil" => Regiao::Brasil,
                "europa" => Regiao::Europa,
                "eua" => Regiao::Eua,
                _ => return Err(ruim()),
            };
            saida.push(Linha { id, nome, regiao, rota: "", nota: "", estacoes: Vec::new(), px_km: 1.0 });
            continue;
        }
        let linha = saida.last_mut().ok_or_else(ruim)?;
        match cabeca {
            "rota" => linha.rota = resto,
            "nota" => linha.nota = resto,
            "*" => {
                let [nome, curto, km, alt, lat, lon, vista] = campos(resto).ok_or_else(ruim)?;
                let num = |s: &str| s.parse::<f32>().map_err(|_| ruim());
                let mut pega = |chave: &str| -> Result<&'static str, String> {
                    let (i, l) = ls.next().ok_or_else(|| format!("{nome}: falta {chave}"))?;
                    if chave.is_empty() {
                        return Ok(l);
                    }
                    l.strip_prefix(chave)
                        .and_then(|r| r.strip_prefix(' '))
                        .ok_or_else(|| format!("linha {i}: esperava {chave} em {nome}"))
                };
                let (tipo, tintas) = pega("predio")?.split_once(' ').ok_or_else(ruim)?;
                let [parede, telha] = cores(tintas).ok_or_else(ruim)?;
                let predio = (Predio::de_nome(tipo).ok_or_else(ruim)?, parede, telha);
                let (forma, tintas) = pega("placa")?.split_once(' ').ok_or_else(ruim)?;
                let tintas: Vec<Rgb> = tintas.split_whitespace().filter_map(cor).collect();
                let [fundo, borda, letra, ..] = tintas[..] else { return Err(ruim()) };
                let mut emblema = [""; 9];
                for e in &mut emblema {
                    *e = Some(pega("")?).filter(|x| x.len() == 9).ok_or_else(ruim)?;
                }
                let forma = Forma::de_nome(forma).ok_or_else(ruim)?;
                let fitas = (forma == Forma::Bandeira).then(|| tintas.get(3..6)?.try_into().ok()).flatten();
                let placa = Placa {
                    forma,
                    fundo,
                    borda,
                    letra,
                    sulco: tintas.get(3).copied().filter(|_| forma != Forma::Bandeira),
                    fitas,
                    emblema,
                };
                let [morador, tintas] = campos(pega("morador")?).ok_or_else(ruim)?;
                let [roupa, pele, cabelo] = cores(tintas).ok_or_else(ruim)?;
                let traje = Traje::ler(pega("traje")?).ok_or_else(ruim)?;
                let falas = [pega("fala")?, pega("fala")?, pega("fala")?];
                let [lembranca, conta] = campos(pega("lembranca")?).ok_or_else(ruim)?;
                let [toldo, mercadoria] = cores(pega("banca")?).ok_or_else(ruim)?;
                let mut parede_interna = parede;
                if let Some((_, l)) = ls.next_if(|x| x.1.starts_with("parede ")) {
                    parede_interna = cor(&l[7..]).ok_or_else(ruim)?;
                }
                linha.estacoes.push(Estacao {
                    nome,
                    curto,
                    km: num(km)?,
                    alt: num(alt)?,
                    lat: num(lat)?,
                    lon: num(lon)?,
                    vista: Vista::de_nome(vista).ok_or_else(ruim)?,
                    predio,
                    placa,
                    parada: Parada {
                        morador,
                        quem: Figura { traje, roupa, pele, cabelo },
                        falas,
                        lembranca,
                        conta,
                        banca: (toldo, mercadoria),
                        parede: parede_interna,
                    },
                });
                linha.px_km =
                    if linha.id == PARANA { 1000.0 } else { VAO * (linha.n() - 1) as f32 / linha.km().max(1.0) };
            }
            _ => return Err(ruim()),
        }
    }
    Ok(())
}

fn campos<const K: usize>(s: &'static str) -> Option<[&'static str; K]> {
    s.split('|').map(str::trim).collect::<Vec<_>>().try_into().ok()
}
