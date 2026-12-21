//! Logo "TVL" dessine en code (aucun fichier image) :
//! fenetre, zone de notification et icone des .exe (build.rs).

fn segment_distance(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (abx, aby) = (b.0 - a.0, b.1 - a.1);
    let (apx, apy) = (px - a.0, py - a.1);
    let len2 = abx * abx + aby * aby;
    let t = if len2 == 0.0 {
        0.0
    } else {
        ((apx * abx + apy * aby) / len2).clamp(0.0, 1.0)
    };
    let (cx, cy) = (a.0 + abx * t, a.1 + aby * t);
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

fn rounded_box_distance(px: f32, py: f32, half: f32, radius: f32) -> f32 {
    let (qx, qy) = (px.abs() - (half - radius), py.abs() - (half - radius));
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - radius
}

/// Lettres T, V, L en traits (coordonnees 0..1).
const STROKES: [((f32, f32), (f32, f32)); 6] = [
    ((0.17, 0.34), (0.36, 0.34)),
    ((0.265, 0.34), (0.265, 0.67)),
    ((0.405, 0.34), (0.50, 0.67)),
    ((0.50, 0.67), (0.595, 0.34)),
    ((0.64, 0.34), (0.64, 0.67)),
    ((0.64, 0.67), (0.83, 0.67)),
];

/// Image RGBA (haut en bas) carree de `size` pixels.
pub fn rgba(size: u32) -> Vec<u8> {
    let s = size as f32;
    let mut out = vec![0u8; (size * size * 4) as usize];
    let aa = 1.2 / s;
    for y in 0..size {
        for x in 0..size {
            let (u, v) = ((x as f32 + 0.5) / s, (y as f32 + 0.5) / s);
            let d = rounded_box_distance(u - 0.5, v - 0.5, 0.5, 0.23);
            let mask = (0.5 - d / aa).clamp(0.0, 1.0);
            if mask <= 0.0 {
                continue;
            }
            let t = ((u + v) / 2.0).clamp(0.0, 1.0);
            let top = (168.0, 85.0, 247.0);
            let bottom = (99.0, 52.0, 214.0);
            let mut color = (
                top.0 + (bottom.0 - top.0) * t,
                top.1 + (bottom.1 - top.1) * t,
                top.2 + (bottom.2 - top.2) * t,
            );
            let mut letter = 0.0f32;
            for (a, b) in STROKES {
                let dist = segment_distance(u, v, a, b) - 0.048;
                letter = letter.max((0.5 - dist / aa).clamp(0.0, 1.0));
            }
            color.0 += (255.0 - color.0) * letter;
            color.1 += (255.0 - color.1) * letter;
            color.2 += (255.0 - color.2) * letter;
            let i = ((y * size + x) * 4) as usize;
            out[i] = color.0 as u8;
            out[i + 1] = color.1 as u8;
            out[i + 2] = color.2 as u8;
            out[i + 3] = (mask * 255.0) as u8;
        }
    }
    out
}

/// Fichier .ico (images BMP 32 bits) pour les ressources Windows.
pub fn ico(sizes: &[u32]) -> Vec<u8> {
    let mut images: Vec<Vec<u8>> = Vec::new();
    for &size in sizes {
        let pixels = rgba(size);
        let mut dib = Vec::new();
        dib.extend_from_slice(&40u32.to_le_bytes());
        dib.extend_from_slice(&(size as i32).to_le_bytes());
        dib.extend_from_slice(&((size * 2) as i32).to_le_bytes());
        dib.extend_from_slice(&1u16.to_le_bytes());
        dib.extend_from_slice(&32u16.to_le_bytes());
        dib.extend_from_slice(&[0u8; 24]);
        for y in (0..size).rev() {
            for x in 0..size {
                let i = ((y * size + x) * 4) as usize;
                dib.extend_from_slice(&[pixels[i + 2], pixels[i + 1], pixels[i], pixels[i + 3]]);
            }
        }
        let mask_row = ((size + 31) / 32 * 4) as usize;
        dib.extend(std::iter::repeat(0u8).take(mask_row * size as usize));
        images.push(dib);
    }

    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len();
    for (size, image) in sizes.iter().zip(&images) {
        let dim = if *size >= 256 { 0 } else { *size as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(image.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += image.len();
    }
    for image in images {
        out.extend_from_slice(&image);
    }
    out
}
