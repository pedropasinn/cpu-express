//! O ano que se vê pela janela. O lugar é o mesmo; mudam o trem, as casas, as roupas e a luz.
use crate::figura::Figura;
use crate::linha::{Estacao, PARANA, achar};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
pub enum Epoca {
    /// O primeiro ano da linha.
    Abertura,
    Trinta,
    Sessenta,
    #[default]
    Hoje,
}

impl Epoca {
    pub const TODAS: [Self; 4] = [Self::Abertura, Self::Trinta, Self::Sessenta, Self::Hoje];

    pub fn nome(self) -> &'static str {
        ["1885", "anos 1930", "anos 1960", "hoje"][self as usize]
    }
    /// Cabe num carimbo.
    pub fn curto(self) -> &'static str {
        ["1885", "1930", "1960", "hoje"][self as usize]
    }

    /// Antes da luz elétrica e do automóvel.
    pub fn lamparina(self) -> bool {
        self == Self::Abertura
    }
}

/// Quem recebe o trem numa parada, num ano que não é hoje.
pub struct Morador {
    pub nome: &'static str,
    pub falas: [&'static str; 2],
}

/// Três por parada, da abertura aos anos 1960.
fn moradores() -> &'static [[Morador; 3]] {
    static M: OnceLock<Vec<[Morador; 3]>> = OnceLock::new();
    M.get_or_init(|| {
        let mut v: Vec<Vec<Morador>> = Vec::new();
        for l in include_str!("../dados/parana-anos.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            if l.starts_with('*') {
                v.push(Vec::new());
                continue;
            }
            let c: Vec<&str> = l.split('|').map(str::trim).collect();
            let [_, nome, a, b] = c[..] else { panic!("parana-anos: {l}") };
            v.last_mut().unwrap_or_else(|| panic!("parana-anos: falta a parada")).push(Morador { nome, falas: [a, b] });
        }
        let v = v.into_iter().map(|p| p.try_into().unwrap_or_else(|_| panic!("parana-anos: três anos por parada")));
        v.collect()
    })
}

/// O morador daquele ano, com a sua roupa. `None` hoje: aí vale o da própria parada.
pub fn morador(e: &Estacao, ano: Epoca) -> Option<(&'static Morador, Figura)> {
    if ano == Epoca::Hoje {
        return None;
    }
    let i = achar(PARANA)?.estacoes.iter().position(|q| q.nome == e.nome)?;
    let quem = moradores().get(i)?.get(ano as usize)?;
    let mulher = |f: &Figura| f.feminina();
    // O nome diz quem é; o resto sai do acaso, sempre igual.
    let s = e.semente() * 4 + ano as i64;
    let nome = quem.nome.split([',', ' ']).find(|n| !matches!(*n, "Dona" | "Tia" | "Sinhá" | "Seu" | "Nhô" | "Mestre"));
    let ela = nome.is_some_and(|n| n.ends_with('a') || matches!(n, "Zilá"));
    let f = (0..60).map(|k| Figura::qualquer(s + k * 7)).find(|f| mulher(f) == ela && !f.traje.mais.crianca);
    Some((quem, f.unwrap_or(e.parada.quem).na_epoca(ano)))
}
