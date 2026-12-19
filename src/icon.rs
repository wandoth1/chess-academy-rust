//! The app icon, drawn in code. Also used by `build.rs` for the executable.

/// An amber crown on a walnut board, as `size` × `size` RGBA pixels.
pub fn crown_rgba(size: usize) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 / (size - 1) as f32) * 2.0 - 1.0;
            let ny = (y as f32 / (size - 1) as f32) * 2.0 - 1.0;
            let in_badge = nx.abs() < 0.9 && ny.abs() < 0.9;
            let in_base = ny > 0.36 && ny < 0.56 && nx.abs() < 0.6;
            let in_body = (0.1..=0.28).contains(&ny) && nx.abs() < 0.6;
            // A triangle with a ball on its tip.
            let spike = |center: f32, width: f32, tip: f32| {
                let dx = (nx - center).abs();
                let in_triangle = (tip..0.1).contains(&ny)
                    && dx < width * (ny - tip) / (0.1 - tip)
                    && nx.abs() < 0.6;
                in_triangle || dx.hypot(ny - tip) < 0.1
            };
            let in_spikes =
                spike(-0.5, 0.2, -0.36) || spike(0.0, 0.3, -0.52) || spike(0.5, 0.2, -0.36);

            rgba.extend(if !in_badge {
                [0, 0, 0, 0]
            } else if in_base || in_body || in_spikes {
                [238, 188, 76, 255]
            } else if (x * 4 / size + y * 4 / size).is_multiple_of(2) {
                [68, 47, 31, 255]
            } else {
                [48, 34, 24, 255]
            });
        }
    }
    rgba
}
