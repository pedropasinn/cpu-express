fn save(path: &str, c: &Canvas, k: i32) {
    let mut out = Vec::new();
    for y in 0..c.h * k { for x in 0..c.w * k { let p = c.px[((y / k) * c.w + x / k) as usize]; out.extend([(p >> 16) as u8, (p >> 8) as u8, p as u8]); } }
    let mut e = png::Encoder::new(std::fs::File::create(path).unwrap(), (c.w * k) as u32, (c.h * k) as u32);
    e.set_color(png::ColorType::Rgb);
    e.write_header().unwrap().write_image_data(&out).unwrap();
}
