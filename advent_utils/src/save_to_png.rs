use std::path::Path;

use glam::UVec2;
use itertools::Itertools;

pub fn save_to_png(p: impl AsRef<Path>, size: UVec2, render: impl FnMut(UVec2) -> [u8; 4]) {
    let file = std::fs::File::create(p).unwrap();
    let w = &mut std::io::BufWriter::new(file);

    let mut encoder = png::Encoder::new(w, size.x, size.y); // Width is 2 pixels and height is 1.
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_gamma(png::ScaledFloat::from_scaled(45455)); // 1.0 / 2.2, scaled by 100000
    encoder.set_source_gamma(png::ScaledFloat::new(1.0 / 2.2)); // 1.0 / 2.2, unscaled, but rounded
    let source_chromaticities = png::SourceChromaticities::new(
        // Using unscaled instantiation here
        (0.31270, 0.32900),
        (0.64000, 0.33000),
        (0.30000, 0.60000),
        (0.15000, 0.06000),
    );
    encoder.set_source_chromaticities(source_chromaticities);
    let mut writer = encoder.write_header().unwrap();

    let mut res = Vec::with_capacity(size.x as usize * size.y as usize * 4);

    res.extend(
        (0..size.y)
            .cartesian_product(0..size.x)
            .map(|(y, x)| UVec2::new(x, y))
            .flat_map(render),
    );

    writer.write_image_data(&res).unwrap();
}
