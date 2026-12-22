//! Arte original do CPU Express, portada do renderer da versão Windows (`src/rendering`).
//!
//! Vagões, locomotivas, paisagens, construções, estações e passageiros são os mesmos
//! desenhos e paletas autorais. Aqui eles ganharam céu pontilhado, astros que seguem o
//! relógio, altura variável e composição de qualquer comprimento.
#![allow(dead_code)]

mod engine_details;
mod engine_specialists;
mod engines;
mod landmarks;
mod landscape_life;
mod palette;
mod passengers;
mod rolling_stock;
mod scenery;
mod segment_scenery;
mod settlements;
mod sprites;
mod station_architecture;
mod stations;
mod stock_details;
mod stock_specialists;
mod theme;

pub use engines::EngineStyle;
use landscape_life::SceneryLifeOptions;
pub use palette::Palette;
use passengers::PassengerOptions;
pub use rolling_stock::CoachStyle;
use segment_scenery::SegmentScenery;
use settlements::SettlementContext;
use sprites::Canvas;
pub use station_architecture::StationStyle;
use stations::StationService;
pub use theme::{Biome, Weather};
use theme::{RenderQuality, SceneOptions};

/// Linhas da arte original; o trilho fica na linha `RAIL`.
pub const ROWS: i32 = 70;
pub const RAIL: i32 = 57;

/// Cor opaca `0xRRGGBB`, com a mesma interface usada pelos desenhos portados.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Color32(pub u32);

impl Color32 {
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self((r as u32) << 16 | (g as u32) << 8 | b as u32)
    }
    pub const fn r(self) -> u8 {
        (self.0 >> 16) as u8
    }
    pub const fn g(self) -> u8 {
        (self.0 >> 8) as u8
    }
    pub const fn b(self) -> u8 {
        self.0 as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneryTag {
    Plain,
    Farmland,
    Forest,
    Mountain,
    River,
    Bridge,
    Viaduct,
    Tunnel,
    Urban,
    Port,
    Coast,
    Plateau,
    Town,
    City,
    Industrial,
    Suburb,
    Village,
}

/// Um trecho de paisagem da viagem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Land {
    pub biome: Biome,
    pub tags: &'static [SceneryTag],
    pub weather: Weather,
    pub seed: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub distance: f64,
    pub seconds: f64,
    pub hour: f32,
}

impl Moment {
    /// Relógio real para o ciclo de luz autoral de 600 passos.
    fn light(self) -> f64 {
        let keys = [
            (0.0, 500.0),
            (4.6, 540.0),
            (6.2, 600.0),
            (9.0, 730.0),
            (12.0, 780.0),
            (16.2, 800.0),
            (18.1, 948.0),
            (19.6, 1050.0),
            (24.0, 1100.0),
        ];
        let h = f64::from(self.hour).clamp(0.0, 24.0);
        for w in keys.windows(2) {
            if h <= w[1].0 {
                let t = (h - w[0].0) / (w[1].0 - w[0].0);
                return (w[0].1 + (w[1].1 - w[0].1) * t).rem_euclid(600.0);
            }
        }
        500.0
    }
    pub fn dusk(self) -> f32 {
        palette::dusk_amount(self.light(), true)
    }
    pub fn lamps(self) -> bool {
        self.dusk() >= 0.35
    }
}

pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    palette::mix(a, b, t)
}

fn view(width: i32, land: &Land, m: Moment) -> scenery::View {
    scenery::View {
        width,
        hour: m.hour,
        settlement: SettlementContext {
            seed: land.seed,
            density: 0.8,
        },
        scenery_life: SceneryLifeOptions::default(),
        wind_speed_kmh: None,
        precipitation_mm: None,
        distance: m.distance,
        seconds: m.seconds,
        light_seconds: m.light(),
        options: SceneOptions {
            weather: land.weather,
            ..SceneOptions::default()
        },
        quality: RenderQuality::Full,
    }
}

/// Superfície da arte: `ROWS` linhas mais o céu extra acima.
pub struct Stage {
    pub w: i32,
    pub pad: i32,
    pub px: Vec<Color32>,
    other: Vec<Color32>,
}

impl Stage {
    pub fn new(w: i32, pad: i32) -> Self {
        Self {
            w,
            pad,
            px: vec![Color32::default(); (w * (ROWS + pad)) as usize],
            other: Vec::new(),
        }
    }

    pub fn fit(&mut self, w: i32, pad: i32) {
        if (self.w, self.pad) != (w, pad) {
            *self = Self::new(w, pad);
        }
    }

    pub fn palette(land: &Land, m: Moment) -> Palette {
        Palette::at_time(land.biome, m.light(), true)
    }

    /// Paisagem completa; `next` e `t` fazem a travessia suave entre dois trechos.
    pub fn landscape(&mut self, now: &Land, next: &Land, t: f32, m: Moment) {
        let paint = |px: &mut [Color32], land: &Land, w: i32| {
            scenery::background(
                px,
                land.biome,
                view(w, land, m),
                SegmentScenery::from_tags(land.tags),
            );
        };
        paint(&mut self.px, if t >= 1.0 { next } else { now }, self.w);
        if t > 0.0 && t < 1.0 {
            self.other.resize(self.px.len(), Color32::default());
            paint(&mut self.other, next, self.w);
            for (a, b) in self.px.iter_mut().zip(&self.other) {
                *a = palette::mix(*a, *b, t);
            }
        }
    }

    pub fn rain(&mut self, land: &Land, m: Moment) {
        let v = view(self.w, land, m);
        scenery::weather(&mut Canvas::new(&mut self.px, self.w), v);
    }

    /// Estação com passageiros embarcando; `x` é a borda esquerda do prédio.
    #[allow(clippy::too_many_arguments)]
    pub fn station(
        &mut self,
        x: i32,
        style: Option<StationStyle>,
        index: usize,
        progress: f32,
        departing: bool,
        land: &Land,
        m: Moment,
    ) {
        let v = view(self.w, land, m);
        let cast = passengers::PlatformCast {
            seed: land.seed,
            arrival: index as u64,
            options: PassengerOptions::default(),
            weather: land.weather,
        };
        stations::draw_station_content(
            &mut Canvas::new(&mut self.px, self.w),
            x,
            (index % 4, style, Some(cast)),
            StationService {
                progress,
                boarding: 3,
                alighting: 2,
            },
            land.biome,
            v,
            departing,
        );
    }

    pub fn coach(&mut self, x: i32, style: CoachStyle, variant: usize, phase: f64, lit: bool) {
        let mut c = Canvas::new(&mut self.px, self.w);
        rolling_stock::draw_coach(&mut c, x, phase, style, variant, lit, true);
    }

    /// Locomotiva olhando para a direita; `x` é o engate traseiro.
    pub fn engine(&mut self, x: i32, style: EngineStyle, phase: f64, lit: bool) {
        let mut c = Canvas::new(&mut self.px, self.w);
        c.origin = x - 180;
        if style == EngineStyle::Steam {
            rolling_stock::steam(&mut c, phase, lit);
        } else {
            engines::draw_modern(&mut c, phase, style, lit);
        }
    }
}

/// Cor que nenhum desenho usa: marca o que ficou vazio num retrato.
const VOID: Color32 = Color32(0xff00_0000);

/// Veículo do acervo recortado do fundo, para fichas e cartões. `put` recebe pixels
/// relativos à borda esquerda do veículo e ao trilho.
pub fn portrait(
    vehicle: Result<(CoachStyle, usize), EngineStyle>,
    mut put: impl FnMut(i32, i32, Color32),
) {
    let mut s = Stage::new(76, 0);
    s.px.fill(VOID);
    match vehicle {
        Ok((style, variant)) => s.coach(6, style, variant, 0.0, false),
        Err(style) => s.engine(6, style, 0.0, false),
    }
    for (i, p) in s.px.iter().enumerate() {
        if p.0 <= 0xff_ffff {
            put(i as i32 % 76 - 6, i as i32 / 76 - RAIL, *p);
        }
    }
}
