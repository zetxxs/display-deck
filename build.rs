// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::Path;

fn main() {
    let icon_path = Path::new("assets/display-deck.ico");
    if let Some(parent) = icon_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if !icon_path.exists() {
        let ico_bytes = build_multi_size_ico(&[32, 64]);
        fs::write(icon_path, ico_bytes).expect("Failed to write assets/display-deck.ico");
    }

    println!("cargo:rerun-if-changed=assets/display-deck.ico");
    println!("cargo:rerun-if-changed=build.rs");

    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/display-deck.ico");
    res.set("ProductName", "DisplayDeck");
    res.set("FileDescription", "Gestor moderno de perfiles de monitores");
    res.set("LegalCopyright", "GPL-3.0-or-later");
    res.compile().expect("Failed to compile Windows resources");
}

fn build_multi_size_ico(sizes: &[u32]) -> Vec<u8> {
    let count = sizes.len() as u16;
    let mut out = Vec::new();

    // ICONDIR header (6 bytes)
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());

    let mut images: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());
    for &sz in sizes {
        images.push((sz, build_bmp_dib_for_ico(sz)));
    }

    let mut offset = 6u32 + (sizes.len() as u32) * 16u32;
    for (sz, dib) in &images {
        let dim = if *sz >= 256 { 0u8 } else { *sz as u8 };
        out.push(dim); // bWidth
        out.push(dim); // bHeight
        out.push(0);   // bColorCount
        out.push(0);   // bReserved
        out.extend_from_slice(&1u16.to_le_bytes());  // wPlanes
        out.extend_from_slice(&32u16.to_le_bytes()); // wBitCount
        out.extend_from_slice(&(dib.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += dib.len() as u32;
    }

    for (_, dib) in images {
        out.extend_from_slice(&dib);
    }
    out
}

fn build_bmp_dib_for_ico(size: u32) -> Vec<u8> {
    let w = size;
    let h = size;
    let mut dib = Vec::new();

    // BITMAPINFOHEADER (40 bytes), height is 2*h (XOR + AND masks)
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&(w as i32).to_le_bytes());
    dib.extend_from_slice(&((h * 2) as i32).to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&32u16.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    dib.extend_from_slice(&(w * h * 4).to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());

    let scale = size as f32 / 32.0;

    // Bottom-up BGRA pixels
    for y_inv in 0..h {
        let y = (h - 1 - y_inv) as f32 / scale;
        for x_px in 0..w {
            let x = x_px as f32 / scale;

            let in_bg = rounded_rect_sdf(x + 0.5, y + 0.5, 1.0, 1.0, 30.0, 30.0, 6.0) <= 0.0;
            if !in_bg {
                dib.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            let border = rounded_rect_sdf(x + 0.5, y + 0.5, 1.0, 1.0, 30.0, 30.0, 6.0) > -1.2;
            let mut r = if border { 44u8 } else { 23u8 };
            let mut g = if border { 44u8 } else { 23u8 };
            let mut b = if border { 50u8 } else { 26u8 };

            // Rear monitor (Signal Orange #E86A33)
            let m2 = rounded_rect_sdf(x + 0.5, y + 0.5, 13.0, 6.0, 27.0, 18.0, 2.0) <= 0.0;
            let m2_inner = rounded_rect_sdf(x + 0.5, y + 0.5, 14.8, 7.8, 25.2, 16.2, 1.0) <= 0.0;
            if m2 {
                if m2_inner {
                    r = 30;
                    g = 30;
                    b = 34;
                } else {
                    r = 232;
                    g = 106;
                    b = 51;
                }
            }

            // Front monitor (Warm bone #ECEAE4)
            let m1 = rounded_rect_sdf(x + 0.5, y + 0.5, 5.0, 11.0, 21.0, 24.0, 2.0) <= 0.0;
            let m1_inner = rounded_rect_sdf(x + 0.5, y + 0.5, 6.8, 12.8, 19.2, 22.2, 1.0) <= 0.0;
            if m1 {
                if m1_inner {
                    r = 20;
                    g = 20;
                    b = 22;
                } else {
                    r = 236;
                    g = 234;
                    b = 228;
                }
            }

            if (10.0..=16.5).contains(&x) && (24.0..=26.5).contains(&y) {
                r = 155;
                g = 153;
                b = 146;
            }

            // BGRA order
            dib.extend_from_slice(&[b, g, r, 255]);
        }
    }

    // AND mask (1 bit per pixel, padded to 32-bit row boundary)
    let and_row_bytes = w.div_ceil(32) * 4;
    dib.resize(dib.len() + (and_row_bytes * h) as usize, 0);
    dib
}

fn rounded_rect_sdf(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32, radius: f32) -> f32 {
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let hx = (x1 - x0) * 0.5 - radius;
    let hy = (y1 - y0) * 0.5 - radius;
    let dx = (px - cx).abs() - hx;
    let dy = (py - cy).abs() - hy;
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    let inside = dx.max(dy).min(0.0);
    outside + inside - radius
}
