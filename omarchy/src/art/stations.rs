//! Original station architecture and active-time platform animation.

use super::{
    palette::{Palette, dusk_amount},
    scenery::View,
    sprites::Canvas,
    theme::RenderQuality,
};

/// Presentation of one real station service, supplied by the domain owner.
/// Counts only control bounded visual representatives (at most three each),
/// never a passenger balance. Keep this value through departure and advance
/// progress only with active simulation time. Explicit zeros draw no passengers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StationService {
    pub progress: f32,
    pub boarding: u32,
    pub alighting: u32,
}

impl StationService {
    pub(super) fn normalized(self) -> Self {
        Self {
            progress: if self.progress.is_finite() {
                self.progress.clamp(0.0, 1.0)
            } else {
                0.0
            },
            ..self
        }
    }
}

const MIRANTE: usize = 4;
const CONCHAS: usize = 5;

pub(super) fn draw_station_content(
    canvas: &mut Canvas<'_>,
    x: i32,
    (station, style, cast): (
        usize,
        Option<super::StationStyle>,
        Option<super::passengers::PlatformCast>,
    ),
    service: StationService,
    biome: super::Biome,
    view: View,
    departing: bool,
) {
    use super::Biome;
    let p = Palette::at_time(biome, view.light_seconds, view.options.day_cycle);
    let ink = p.ink;
    let cream = p.wall;
    let roof = p.roof;
    let detailed = view.options.details && view.quality == RenderQuality::Full;
    if let Some(style) = style {
        super::station_architecture::draw(
            canvas,
            x,
            style,
            &p,
            dusk_amount(view.light_seconds, view.options.day_cycle) >= 0.35,
            detailed,
        );
    } else {
        // Platform remains on the established rail row; roof silhouettes vary by place.
        canvas.rect(x - 7, 54, 79, 3, ink);
        canvas.rect(x - 7, 54, 79, 1, p.trim);
        canvas.rect(x, 32, 48, 22, ink);
        canvas.rect(x + 1, 33, 46, 20, cream);
        canvas.rect(x + 39, 33, 8, 20, p.trim);
        canvas.rect(x + 1, 50, 46, 3, p.roof);
        match biome {
            Biome::HighDesert => {
                // Adobe parapet and a raised bell gable.
                canvas.rect(x - 2, 29, 52, 4, roof);
                canvas.rect(x - 1, 29, 50, 1, p.trim);
                canvas.rect(x + 16, 24, 16, 6, cream);
                canvas.rect(x + 15, 24, 18, 2, roof);
                canvas.rect(x + 22, 26, 4, 4, ink);
                canvas.pixel(x + 23, 28, p.sun);
            }
            _ => {
                let peak = if biome == Biome::Forest { 20 } else { 23 };
                canvas.polygon(
                    &[(x - 4, 33), (x + 10, peak), (x + 36, peak), (x + 52, 33)],
                    ink,
                );
                canvas.polygon(
                    &[
                        (x - 2, 32),
                        (x + 10, peak + 1),
                        (x + 36, peak + 1),
                        (x + 49, 32),
                    ],
                    roof,
                );
                canvas.line((x + 10, peak + 1), (x + 36, peak + 1), p.trim);
                if detailed {
                    canvas.line((x + 5, 28), (x + 42, 28), p.trim);
                    canvas.rect(x + 38, peak - 2, 4, 7, ink);
                    canvas.rect(x + 38, peak - 2, 3, 5, roof);
                }
            }
        }
        // Recessed windows and doorway share a consistent light direction.
        let glass = if dusk_amount(view.light_seconds, view.options.day_cycle) >= 0.35 {
            p.sun
        } else {
            p.water_light
        };
        for dx in [4, 32] {
            canvas.rect(x + dx, 37, 10, 10, ink);
            canvas.rect(x + dx + 1, 38, 8, 7, glass);
            canvas.rect(x + dx + 5, 38, 1, 7, p.trim);
            canvas.rect(x + dx, 42, 10, 1, p.trim);
            canvas.rect(x + dx - 1, 47, 12, 1, p.trim);
        }
        canvas.rect(x + 19, 39, 9, 15, ink);
        canvas.rect(x + 20, 40, 7, 12, roof);
        canvas.rect(x + 21, 41, 5, 5, glass);
        canvas.pixel(x + 25, 49, p.trim);
        canvas.rect(x + 17, 53, 13, 1, cream);
        // Canopy, braces and sign stay readable at native scale.
        canvas.rect(x - 4, 35, 56, 2, ink);
        canvas.rect(x - 4, 35, 56, 1, roof);
        for dx in [-2, 49] {
            canvas.rect(x + dx, 37, 1, 17, ink);
            canvas.line(
                (x + dx, 41),
                (x + dx + if dx < 0 { 4 } else { -4 }, 37),
                ink,
            );
        }
        canvas.rect(x + 16, 32, 15, 4, ink);
        canvas.rect(x + 18, 33, 11, 1, p.trim);
        if detailed {
            // A tiny station ordinal plaque, no illegible fake text.
            if station < MIRANTE {
                for dx in 0..=station % 4 {
                    canvas.pixel(x + 20 + dx as i32 * 2, 34, cream);
                }
            } else if station == MIRANTE {
                canvas.line((x + 20, 34), (x + 23, 32), cream);
                canvas.line((x + 23, 32), (x + 26, 34), cream);
            } else {
                canvas.rect(x + 21, 34, 5, 1, cream);
                for dx in [21, 23, 25] {
                    canvas.pixel(x + dx, 32, cream);
                }
            }
            match biome {
                Biome::Forest => {
                    // Timber truss, a hanging lantern and stacked cut logs.
                    canvas.line((x + 11, 23), (x + 23, 31), p.trim);
                    canvas.line((x + 35, 23), (x + 23, 31), p.trim);
                    canvas.rect(x + 22, 24, 2, 7, ink);
                    canvas.rect(x + 7, 37, 1, 3, ink);
                    canvas.rect(x + 6, 40, 3, 3, p.sun);
                    for dx in [2, 16, 30, 44] {
                        canvas.rect(x + dx, 37, 1, 16, roof);
                    }
                    canvas.rect(x + 53, 50, 12, 3, roof);
                    for dx in [55, 59, 63] {
                        canvas.pixel(x + dx, 51, p.trim);
                    }
                    for (dx, y) in [(56, 49), (60, 49), (58, 46)] {
                        canvas.circle(x + dx, y, 2, ink);
                        canvas.circle(x + dx, y, 1, p.trim);
                    }
                }
                Biome::Coast => {
                    // White harbor cupola and alternating canvas awning panels.
                    canvas.rect(x + 18, 19, 11, 10, ink);
                    canvas.rect(x + 19, 20, 9, 8, cream);
                    canvas.rect(x + 21, 21, 5, 4, p.water);
                    canvas.rect(x + 17, 18, 13, 2, roof);
                    for dx in (0..48).step_by(6) {
                        canvas.rect(x + dx, 35, 3, 2, cream);
                    }
                    canvas.rect(x + 54, 37, 1, 17, ink);
                    let flutter = ((view.seconds * 2.0).floor() as u64 % 2) as i32;
                    canvas.polygon(
                        &[(x + 55, 37), (x + 64, 39 + flutter), (x + 55, 42)],
                        p.wall,
                    );
                    canvas.rect(x + 53, 51, 8, 3, roof);
                    canvas.rect(x + 55, 50, 4, 1, p.trim);
                }
                Biome::HighDesert => {
                    // Stepped stone coping, bell rope and sparse masonry joints.
                    canvas.rect(x + 18, 22, 12, 2, roof);
                    canvas.rect(x + 23, 27, 2, 3, p.trim);
                    canvas.rect(x + 24, 30, 1, 2, ink);
                    for (dx, y) in [(2, 34), (35, 34), (2, 51), (31, 51)] {
                        canvas.rect(x + dx, y, 5, 1, p.trim);
                    }
                    canvas.rect(x + 53, 48, 6, 6, roof);
                    canvas.rect(x + 54, 47, 4, 1, p.trim);
                    canvas.rect(x + 56, 43, 1, 5, p.foliage);
                    canvas.rect(x + 54, 44, 4, 1, p.foliage);
                }
                Biome::GreenValley => {
                    // A little clock dormer makes the village station recognizable.
                    canvas.rect(x + 18, 22, 12, 10, ink);
                    canvas.rect(x + 19, 23, 10, 8, cream);
                    canvas.circle(x + 24, 27, 3, roof);
                    canvas.circle(x + 24, 27, 2, p.trim);
                    canvas.line((x + 24, 25), (x + 24, 27), ink);
                    canvas.pixel(x + 25, 27, ink);
                    for dx in [4, 33] {
                        canvas.rect(x + dx, 48, 9, 2, roof);
                        canvas.rect(x + dx + 1, 47, 7, 1, p.foliage);
                        canvas.pixel(x + dx + 2, 47, p.sun);
                    }
                    canvas.rect(x + 54, 48, 11, 2, roof);
                    for dx in [55, 63] {
                        canvas.rect(x + dx, 50, 1, 4, ink);
                    }
                }
            }
        }
        if station >= MIRANTE {
            draw_landmark(canvas, x, station, &p);
        }
    }
    if detailed {
        // Platform edge joints remain present across all phases.
        for dx in (0..70).step_by(8) {
            canvas.pixel(x + dx, 55, p.trim);
        }
    }
    if let Some(cast) = cast {
        let crowd_style = style.or(Some(match biome {
            Biome::GreenValley => super::StationStyle::Plateau,
            Biome::Forest => super::StationStyle::TimberHalt,
            Biome::HighDesert => super::StationStyle::MountainStone,
            Biome::Coast => super::StationStyle::PortTerminal,
        }));
        super::passengers::platform(
            canvas,
            x,
            cast,
            service,
            crowd_style,
            &p,
            (view.seconds, detailed, departing),
        );
        return;
    }
    if detailed {
        // Original illustrative porter for callers without real service data.
        canvas.rect(x + 66, 46, 2, 2, cream);
        canvas.rect(x + 65, 48, 4, 4, p.water);
        canvas.rect(x + 66, 52, 1, 2, ink);
        canvas.rect(x + 68, 52, 1, 2, ink);
        let wave = departing && ((view.seconds * 3.0).floor() as u64).is_multiple_of(2);
        canvas.line((x + 69, 49), (x + 71, if wave { 46 } else { 50 }), p.trim);
        canvas.pixel(x + 71, if wave { 45 } else { 49 }, p.foliage);
    }
    let progress = f64::from(service.progress);
    let eased = progress * progress * (3.0 - 2.0 * progress);
    for (boarding, count) in [(true, service.boarding), (false, service.alighting)] {
        for index in 0..count.min(3) {
            let start = if boarding { 12 + index as i32 * 6 } else { -28 };
            let end = if boarding { -28 } else { 32 + index as i32 * 6 };
            let px = x + (f64::from(start) + f64::from(end - start) * eased).round() as i32;
            // Boarders end behind the train; retain that occlusion on departure
            // instead of showing the same passenger again as the platform moves.
            if boarding && progress >= 1.0 || !boarding && progress <= 0.0 {
                continue;
            }
            canvas.rect(px, 46, 2, 2, cream);
            canvas.rect(px - 1, 48, 4, 4, if boarding { roof } else { p.water });
            let walking = progress > 0.0 && progress < 1.0;
            let stride = i32::from(
                walking && !((view.seconds * 4.0).rem_euclid(2.0) as u32 + index).is_multiple_of(2),
            );
            canvas.rect(px - stride, 52, 1, 2, ink);
            canvas.rect(px + 2 + stride, 52, 1, 2, ink);
            canvas.pixel(px + 3, 51, p.trim);
        }
    }
}

fn draw_landmark(canvas: &mut Canvas<'_>, x: i32, station: usize, p: &Palette) {
    if station == MIRANTE {
        // Tall stone lookout, open viewing balcony and a small brass telescope.
        // Everything remains inside the platform's existing horizontal bounds.
        canvas.rect(x + 53, 30, 14, 24, p.ink);
        canvas.rect(x + 54, 31, 12, 22, p.wall);
        for y in [34, 40, 46, 52] {
            canvas.rect(x + 54, y, 12, 1, p.trim);
        }
        canvas.rect(x + 57, 39, 6, 14, p.roof);
        canvas.rect(x + 58, 40, 4, 12, p.ink);
        canvas.rect(x + 51, 29, 18, 2, p.roof);
        canvas.rect(x + 51, 24, 18, 1, p.ink);
        for dx in [51, 55, 63, 68] {
            canvas.rect(x + dx, 24, 1, 5, p.ink);
        }
        canvas.line((x + 60, 28), (x + 60, 21), p.ink);
        canvas.line((x + 56, 22), (x + 64, 18), p.trim);
        canvas.line((x + 57, 23), (x + 65, 19), p.roof);
        canvas.line((x + 59, 27), (x + 57, 29), p.ink);
        canvas.line((x + 61, 27), (x + 63, 29), p.ink);
    } else {
        // Dockside derrick, suspended hook, quay bollards and shell mosaic.
        canvas.rect(x + 60, 26, 3, 28, p.roof);
        canvas.rect(x + 61, 27, 1, 26, p.trim);
        canvas.line((x + 61, 26), (x + 45, 22), p.ink);
        canvas.line((x + 61, 31), (x + 45, 22), p.roof);
        canvas.line((x + 46, 23), (x + 46, 29), p.ink);
        canvas.rect(x + 45, 29, 3, 1, p.trim);
        for dx in [54, 67] {
            canvas.rect(x + dx, 51, 3, 3, p.ink);
            canvas.rect(x + dx - 1, 50, 5, 1, p.trim);
        }
        canvas.rect(x + 19, 20, 9, 8, p.water);
        for (dx, y) in [(20, 22), (22, 21), (24, 21), (26, 22)] {
            canvas.line((x + dx, y), (x + 23, 26), p.trim);
        }
    }
}
