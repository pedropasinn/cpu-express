//! Small, optional presentation controls. No configuration or simulation ownership.

/// A visual environment; it has no effect on CPU sampling or the train's speed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Biome {
    #[default]
    GreenValley,
    Forest,
    Coast,
    HighDesert,
}

/// Low removes decorative passes, while retaining travel, light and all wheels.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RenderQuality {
    #[default]
    Full,
    Low,
}

/// Weather is opt-in: a deterministic, bounded number of crisp rain strokes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Weather {
    #[default]
    Clear,
    Cloudy,
    Fog,
    Rain,
    Thunderstorm,
    Snow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SceneOptions {
    pub day_cycle: bool,
    pub clouds: bool,
    pub weather: Weather,
    pub details: bool,
}

impl Default for SceneOptions {
    fn default() -> Self {
        Self {
            day_cycle: true,
            clouds: true,
            weather: Weather::Clear,
            details: true,
        }
    }
}

pub const DAY_CYCLE_SECONDS: f64 = 600.0;

pub(super) fn finite_nonnegative(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}
