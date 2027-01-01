use std::{fs, path::Path};

fn main() {
    // Generate a crisp 256x256 branded Windows icon without checked-in binaries.
    const W: usize = 256;
    const H: usize = 256;
    let mut pixels = vec![0u8; W * H * 4];

    for y in 0..H {
        for x in 0..W {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dx = (px - 128.0).abs() - 92.0;
            let dy = (py - 128.0).abs() - 92.0;
            let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt()
                + dx.max(dy).min(0.0);
            let mut color = if outside <= 34.0 {
                let t = (x as f32 + y as f32) / 510.0;
                [42.0 + 34.0 * t, 82.0 + 38.0 * t, 151.0 + 45.0 * t]
            } else {
                [15.0, 22.0, 40.0]
            };

            let rx = px - 128.0;
            let ry = 128.0 - py;
            let radius = (rx * rx + ry * ry).sqrt();
            let open_right = rx > 0.0 && rx.abs() > ry.abs() * 0.82;
            if (48.0..=79.0).contains(&radius) && !open_right {
                color = [226.0, 237.0, 255.0];
            }
            let i = ((H - 1 - y) * W + x) * 4;
            pixels[i] = color[2] as u8;
            pixels[i + 1] = color[1] as u8;
            pixels[i + 2] = color[0] as u8;
            pixels[i + 3] = 255;
        }
    }

    let mut ico = Vec::with_capacity(22 + 40 + pixels.len() + W * H / 8);
    ico.extend_from_slice(&[0, 0, 1, 0, 1, 0]);
    ico.extend_from_slice(&[W as u8, H as u8, 0, 0]);
    ico.extend_from_slice(&[1, 0, 32, 0]);
    let image_size = (40 + pixels.len() + W * H / 8) as u32;
    ico.extend_from_slice(&image_size.to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(&40u32.to_le_bytes());
    ico.extend_from_slice(&(W as i32).to_le_bytes());
    ico.extend_from_slice(&((H * 2) as i32).to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    ico.extend_from_slice(&(pixels.len() as u32).to_le_bytes());
    ico.extend_from_slice(&[0u8; 16]);
    ico.extend_from_slice(&pixels);
    ico.extend(std::iter::repeat(0u8).take(W * H / 8));

    let icon_dir = Path::new("icons");
    fs::create_dir_all(icon_dir).expect("create icon directory");
    fs::write(icon_dir.join("icon.ico"), ico).expect("write Cyrus Windows icon");
    tauri_build::build()
}
