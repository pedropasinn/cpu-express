//! A linha Curitiba–Paranaguá: quilômetros e trechos de `data/lines/curitiba-paranagua.json`.
//! Serviços, cargas e personagens são ficção do jogo.
use cpu_express::art::{Biome, SceneryTag as T, StationStyle};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zona {
    Planalto,
    Serra,
    Litoral,
}

pub struct Estacao {
    pub nome: &'static str,
    pub km: f32,
    pub zona: Zona,
    pub estilo: StationStyle,
}

const fn e(nome: &'static str, km: f32, zona: Zona, estilo: StationStyle) -> Estacao {
    Estacao { nome, km, zona, estilo }
}

use StationStyle::{MountainStone, Plateau, PortTerminal, ServicePost, TimberHalt, UrbanTerminal};
use Zona::{Litoral, Planalto, Serra};

/// Descendo a serra: de Curitiba ao porto.
pub static ESTACOES: [Estacao; 14] = [
    e("Curitiba", 0.0, Planalto, UrbanTerminal),
    e("Pinhais", 7.2, Planalto, UrbanTerminal),
    e("Piraquara", 22.0, Planalto, Plateau),
    e("Roça Nova", 28.8, Serra, TimberHalt),
    e("Banhado", 34.9, Serra, ServicePost),
    e("Véu de Noiva", 42.5, Serra, MountainStone),
    e("Cadeado", 45.4, Serra, MountainStone),
    e("Marumbi", 49.5, Serra, MountainStone),
    e("Engenheiro Lange", 53.4, Serra, TimberHalt),
    e("Porto de Cima", 58.7, Litoral, TimberHalt),
    e("Morretes", 68.6, Litoral, Plateau),
    e("Saquarema", 85.5, Litoral, ServicePost),
    e("Alexandra", 93.3, Litoral, ServicePost),
    e("Paranaguá", 109.3, Litoral, PortTerminal),
];

pub const N: usize = ESTACOES.len();

/// Paisagem do trecho entre `i` e `i + 1`.
static TRECHOS: [(Biome, &[T]); N - 1] = [
    (Biome::GreenValley, &[T::Urban, T::City]),
    (Biome::GreenValley, &[T::Suburb, T::Farmland]),
    (Biome::GreenValley, &[T::Farmland, T::Plain]),
    (Biome::Forest, &[T::Forest, T::Mountain]),
    (Biome::Forest, &[T::Bridge, T::River, T::Mountain]),
    (Biome::Forest, &[T::Viaduct, T::Mountain]),
    (Biome::Forest, &[T::Mountain, T::Forest]),
    (Biome::Forest, &[T::Viaduct, T::Forest]),
    (Biome::Forest, &[T::Forest, T::River]),
    (Biome::Forest, &[T::River, T::Village]),
    (Biome::Coast, &[T::Plain, T::River]),
    (Biome::Coast, &[T::Forest, T::Coast]),
    (Biome::Coast, &[T::Port, T::Coast]),
];

/// Arredores de uma estação conforme ela cresce: parada, vila, cidade.
pub fn trecho(i: usize, nivel: u8) -> (Biome, &'static [T]) {
    let (bioma, tags) = TRECHOS[i.min(N - 2)];
    let tags = match (bioma, nivel) {
        (_, 0) => tags,
        (Biome::Forest, 1) => &[T::Village, T::Forest, T::Mountain],
        (Biome::Coast, 1) => &[T::Village, T::Coast],
        (_, 1) => &[T::Village, T::Farmland],
        (Biome::Coast, 2) => &[T::Town, T::Port],
        (_, 2) => &[T::Town, T::Farmland],
        (Biome::Coast, _) => &[T::City, T::Port],
        _ => &[T::City, T::Town],
    };
    (bioma, tags)
}

pub fn km_entre(a: usize, b: usize) -> f32 {
    (ESTACOES[a].km - ESTACOES[b].km).abs()
}
