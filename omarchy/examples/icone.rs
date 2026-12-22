//! Ícone do programa a partir da locomotiva: `cargo run --example icone -- assets/icone.png`
use cpu_express::{art, canvas::*};
fn main() {
    let mut c = Canvas::new(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            // Pôr do sol com cantos arredondados.
            let (dx, dy) = (
                (x as f32 - 31.5).abs() - 21.5,
                (y as f32 - 31.5).abs() - 21.5,
            );
            if dx.max(0.0).hypot(dy.max(0.0)) > 10.0 {
                continue;
            }
            let k = ((y as f32 + ((x + y) % 2) as f32 * 3.0) / 11.0) as usize;
            c.set(
                x,
                y,
                [0x3e6a74, 0x5f8a86, 0xa8b08c, 0xe9b872, 0xe38f5a, 0x4f6b4a][k.min(5)],
            );
        }
    }
    c.disc(44, 20, 7, 0xf7e2a4);
    c.rect(1, 48, 62, 2, 0x263738);
    for x in 0..12 {
        c.rect(2 + x * 5, 51, 3, 1, 0x8f6446);
    }
    art::portrait(Err(art::EngineStyle::Steam), |dx, dy, p| {
        c.set(3 + dx, 48 + dy, p.0)
    });
    let mut out = Vec::new();
    for y in 0..128 {
        for x in 0..128 {
            let (x, y) = (x / 2, y / 2);
            let p = c.px[(y * 64 + x) as usize];
            let (dx, dy) = (
                (x as f32 - 31.5).abs() - 21.5,
                (y as f32 - 31.5).abs() - 21.5,
            );
            let a = if dx.max(0.0).hypot(dy.max(0.0)) > 10.0 {
                0
            } else {
                255
            };
            out.extend([(p >> 16) as u8, (p >> 8) as u8, p as u8, a]);
        }
    }
    let mut e = png::Encoder::new(
        std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap(),
        128,
        128,
    );
    e.set_color(png::ColorType::Rgba);
    e.write_header().unwrap().write_image_data(&out).unwrap();
}
