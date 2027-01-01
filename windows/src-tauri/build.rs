use std::{fs, path::Path};

fn main() {
    // Keep the icon source-generated so the repository remains text-only.
    // 1x1, 32-bit BGRA ICO; replace with branded artwork before public release.
    let icon_dir = Path::new("icons");
    fs::create_dir_all(icon_dir).expect("create icon directory");
    let mut ico = Vec::with_capacity(70);
    ico.extend_from_slice(&[0, 0, 1, 0, 1, 0]); // ICONDIR
    ico.extend_from_slice(&[1, 1, 0, 0]);       // 1x1 image
    ico.extend_from_slice(&[1, 0, 32, 0]);      // planes, bit depth
    ico.extend_from_slice(&48u32.to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(&40u32.to_le_bytes()); // BITMAPINFOHEADER
    ico.extend_from_slice(&1i32.to_le_bytes());
    ico.extend_from_slice(&2i32.to_le_bytes());  // XOR + AND mask height
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    ico.extend_from_slice(&4u32.to_le_bytes());
    ico.extend_from_slice(&[0u8; 16]);
    ico.extend_from_slice(&[0xE1, 0x7E, 0x9C, 0xFF]); // BGRA pixel
    ico.extend_from_slice(&[0u8; 4]); // AND mask
    fs::write(icon_dir.join("icon.ico"), ico).expect("write Windows icon");
    tauri_build::build()
}