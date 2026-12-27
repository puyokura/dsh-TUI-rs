//! WebAssembly entry point for the Rust backend modules.

use std::collections::HashMap;
use std::io::{Read, Write};

const BAYER: [[u32; 2]; 2] = [[0, 2], [3, 1]];

struct HistBin {
    count: u32,
    sr: u64,
    sg: u64,
    sb: u64,
}

impl HistBin {
    fn new() -> Self {
        Self { count: 0, sr: 0, sg: 0, sb: 0 }
    }
    fn avg(&self) -> [u8; 3] {
        if self.count == 0 {
            return [0, 0, 0];
        }
        let c = self.count as u64;
        [
            ((self.sr * 2 + c) / (2 * c)) as u8,
            ((self.sg * 2 + c) / (2 * c)) as u8,
            ((self.sb * 2 + c) / (2 * c)) as u8,
        ]
    }
}

struct Prepared {
    width: usize,
    height: usize,
    palette: Vec<[u8; 3]>,
    indices: Vec<u8>,
    alpha_bits: Vec<u8>,
}

fn paint_coverage(alpha: u8, x: usize, y: usize, line_art: bool) -> bool {
    if line_art || alpha >= 160 || alpha < 64 {
        return alpha >= 64;
    }
    let bayer = BAYER[y & 1][x & 1] as f64;
    let threshold = (0.25 + bayer * 0.125) * 255.0;
    (alpha as f64) > threshold
}

fn median_cut_palette(bins: &[HistBin], occupied: &[u32], max_colors: usize) -> Vec<[u8; 3]> {
    let mut boxes: Vec<Vec<u32>> = if occupied.is_empty() {
        Vec::new()
    } else {
        vec![occupied.to_vec()]
    };
    let mut palette_boxes: Vec<Vec<u32>> = Vec::new();
    while !boxes.is_empty() {
        let mut best = 0usize;
        let mut best_score = 0u64;
        let mut best_channel = 0usize;
        for (bi, b) in boxes.iter().enumerate() {
            if b.len() <= 1 {
                continue;
            }
            let mut min = [u32::MAX; 3];
            let mut max = [0u32; 3];
            let mut count = 0u64;
            for &idx in b {
                let bin = &bins[idx as usize];
                count += bin.count as u64;
                let av = bin.avg();
                for ch in 0..3 {
                    let v = av[ch] as u32;
                    if v < min[ch] { min[ch] = v; }
                    if v > max[ch] { max[ch] = v; }
                }
            }
            let mut range = 0u32;
            let mut ch = 0usize;
            for c in 0..3 {
                let r = max[c] - min[c];
                if r > range { range = r; ch = c; }
            }
            let score = (range as u64).saturating_mul(count.max(1));
            if score > best_score {
                best_score = score;
                best = bi;
                best_channel = ch;
            }
        }
        if best_score == 0 {
            palette_boxes.extend(boxes.drain(..));
            break;
        }
        if boxes.len() >= max_colors {
            palette_boxes.extend(boxes.drain(..));
            break;
        }
        let mut selected = boxes.swap_remove(best);
        selected.sort_unstable_by_key(|&idx| {
            let av = bins[idx as usize].avg();
            (av[best_channel], idx)
        });
        let total: u64 = selected.iter().map(|&idx| bins[idx as usize].count as u64).sum();
        let mut acc = 0u64;
        let mut split = 0usize;
        for (i, &idx) in selected.iter().enumerate() {
            acc += bins[idx as usize].count as u64;
            if acc * 2 >= total {
                split = i + 1;
                break;
            }
        }
        if split == 0 { split = 1; }
        if split >= selected.len() { split = selected.len() - 1; }
        let right = selected.split_off(split);
        boxes.push(selected);
        boxes.push(right);
        if boxes.len() >= max_colors {
            palette_boxes.extend(boxes.drain(..));
            break;
        }
    }
    if palette_boxes.is_empty() && !occupied.is_empty() {
        palette_boxes.push(occupied.to_vec());
    }
    let mut palette: Vec<[u8; 3]> = palette_boxes
        .iter()
        .map(|b| {
            let mut sr = 0u64;
            let mut sg = 0u64;
            let mut sb = 0u64;
            let mut count = 0u64;
            for &idx in b {
                let bin = &bins[idx as usize];
                sr += bin.sr;
                sg += bin.sg;
                sb += bin.sb;
                count += bin.count as u64;
            }
            if count == 0 {
                [0, 0, 0]
            } else {
                [
                    ((sr * 2 + count) / (2 * count)).min(255) as u8,
                    ((sg * 2 + count) / (2 * count)).min(255) as u8,
                    ((sb * 2 + count) / (2 * count)).min(255) as u8,
                ]
            }
        })
        .collect();
    if palette.is_empty() {
        palette.push([0, 0, 0]);
    }
    palette.truncate(max_colors.max(1));
    palette
}

fn nearest_palette(palette: &[[u8; 3]], rgb: [u8; 3]) -> u8 {
    let mut best = 0usize;
    let mut best_d = u32::MAX;
    let (r, g, b) = (rgb[0] as i32, rgb[1] as i32, rgb[2] as i32);
    for (i, p) in palette.iter().enumerate() {
        let dr = r - p[0] as i32;
        let dg = g - p[1] as i32;
        let db = b - p[2] as i32;
        let d = (dr * dr + dg * dg + db * db) as u32;
        if d < best_d {
            best_d = d;
            best = i;
            if d == 0 { break; }
        }
    }
    best as u8
}

fn set_bit(bits: &mut [u8], index: usize) {
    bits[index >> 3] |= 1 << (index & 7);
}

fn get_bit(bits: &[u8], index: usize) -> bool {
    (bits[index >> 3] >> (index & 7)) & 1 != 0
}

fn quantize(
    mut data: Vec<u8>,
    width: usize,
    height: usize,
    transparent: bool,
    line_art: bool,
) -> Prepared {
    let pixels = width * height;
    let mut alpha_bits = vec![0u8; (pixels + 7) / 8];

    // 1) Apply the transparency mask and record opaque pixels.
    for y in 0..height {
        for x in 0..width {
            let p = y * width + x;
            let i = p * 4;
            let opaque = if transparent {
                let alpha = data[i + 3];
                let paint = paint_coverage(alpha, x, y, line_art);
                if !paint {
                    data[i] = 0;
                    data[i + 1] = 0;
                    data[i + 2] = 0;
                }
                paint
            } else {
                true
            };
            if opaque {
                set_bit(&mut alpha_bits, p);
            }
            data[i + 3] = if opaque { 255 } else { 0 };
        }
    }

    // 2) Exact palette when the opaque image has at most 256 distinct colors.
    let mut exact: Vec<u32> = Vec::new();
    let mut exact_map: HashMap<u32, u8> = HashMap::new();
    let mut exact_ok = true;
    'exact: for p in 0..pixels {
        let i = p * 4;
        if data[i + 3] == 0 {
            continue;
        }
        let key = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8) | (data[i + 2] as u32);
        if exact_map.contains_key(&key) {
            continue;
        }
        if exact.len() >= 256 {
            exact_ok = false;
            break 'exact;
        }
        let idx = exact.len() as u8;
        exact.push(key);
        exact_map.insert(key, idx);
    }
    if exact_ok {
        let mut palette: Vec<[u8; 3]> = exact
            .iter()
            .map(|&k| [((k >> 16) & 255) as u8, ((k >> 8) & 255) as u8, (k & 255) as u8])
            .collect();
        if palette.is_empty() {
            palette.push([0, 0, 0]);
        }
        let mut indices = vec![0u8; pixels];
        for p in 0..pixels {
            let i = p * 4;
            if data[i + 3] == 0 {
                indices[p] = 0;
                continue;
            }
            let key = ((data[i] as u32) << 16) | ((data[i + 1] as u32) << 8) | (data[i + 2] as u32);
            indices[p] = exact_map.get(&key).copied().unwrap_or(0);
        }
        return Prepared { width, height, palette, indices, alpha_bits };
    }

    // 3) 5-bit RGB histogram + median-cut palette (max 256 colors).
    let mut bins: Vec<HistBin> = (0..32768).map(|_| HistBin::new()).collect();
    for p in 0..pixels {
        let i = p * 4;
        if data[i + 3] == 0 {
            continue;
        }
        let r = data[i] as usize;
        let g = data[i + 1] as usize;
        let b = data[i + 2] as usize;
        let bin_idx = ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3);
        let bin = &mut bins[bin_idx];
        bin.count += 1;
        bin.sr += r as u64;
        bin.sg += g as u64;
        bin.sb += b as u64;
    }
    let occupied: Vec<u32> = (0..32768).filter(|&i| bins[i].count > 0).map(|i| i as u32).collect();
    let palette = median_cut_palette(&bins, &occupied, 256);
    let mut lut = vec![0u8; 32768];
    for &idx in &occupied {
        lut[idx as usize] = nearest_palette(&palette, bins[idx as usize].avg());
    }
    let mut indices = vec![0u8; pixels];
    for p in 0..pixels {
        let i = p * 4;
        if data[i + 3] == 0 {
            indices[p] = 0;
            continue;
        }
        let r = data[i] as usize;
        let g = data[i + 1] as usize;
        let b = data[i + 2] as usize;
        let bin_idx = ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3);
        indices[p] = lut[bin_idx];
    }
    Prepared { width, height, palette, indices, alpha_bits }
}

fn push_run(out: &mut String, pattern: u8, run: usize) {
    if run == 0 {
        return;
    }
    let ch = char::from_u32(63 + pattern as u32).unwrap_or('?');
    if run > 3 {
        out.push('!');
        out.push_str(&run.to_string());
        out.push(ch);
    } else {
        for _ in 0..run {
            out.push(ch);
        }
    }
}

fn encode_sixel(prepared: &Prepared, left: usize, top: usize, crop_width: usize, crop_height: usize) -> Result<Vec<u8>, String> {
    let width = prepared.width;
    let height = prepared.height;
    if width == 0 || height == 0 || crop_width == 0 || crop_height == 0
        || left + crop_width > width || top + crop_height > height
    {
        return Err("invalid crop".into());
    }
    if prepared.palette.is_empty() || prepared.palette.len() > 256 {
        return Err("invalid palette".into());
    }
    if prepared.indices.len() != width * height {
        return Err("invalid indices".into());
    }
    if prepared.alpha_bits.len() != (width * height + 7) / 8 {
        return Err("invalid alpha mask".into());
    }
    let palette_count = prepared.palette.len();
    let mut out = String::new();
    out.push_str("\x1bP0;1;q");
    out.push_str(&format!("\"1;1;{crop_width};{crop_height}"));
    for (i, [r, g, b]) in prepared.palette.iter().enumerate() {
        let rp = ((*r as f64) / 255.0 * 100.0).round() as i32;
        let gp = ((*g as f64) / 255.0 * 100.0).round() as i32;
        let bp = ((*b as f64) / 255.0 * 100.0).round() as i32;
        out.push_str(&format!("#{i};2;{rp};{gp};{bp}"));
    }
    let mut first_band = true;
    let mut band_top = 0usize;
    while band_top < crop_height {
        let band_height = (crop_height - band_top).min(6);
        let mut patterns = vec![0u8; crop_width * palette_count];
        let mut seen = vec![false; palette_count];
        let mut order: Vec<usize> = Vec::new();
        let mut last = vec![0usize; palette_count];
        for x in 0..crop_width {
            for row in 0..band_height {
                let p = (top + band_top + row) * width + (left + x);
                if !get_bit(&prepared.alpha_bits, p) {
                    continue;
                }
                let ci = prepared.indices[p] as usize;
                if ci >= palette_count {
                    return Err("index out of range".into());
                }
                if !seen[ci] {
                    seen[ci] = true;
                    order.push(ci);
                }
                patterns[x * palette_count + ci] |= 1 << row;
                last[ci] = x; // updated in x order, final value is rightmost column
            }
        }
        if !first_band {
            out.push_str("-\n");
        }
        first_band = false;
        for ci in order {
            out.push_str(&format!("#{ci}"));
            let end = last[ci];
            let mut run_pattern = 0u8;
            let mut run_len = 0usize;
            for x in 0..=end {
                let pat = patterns[x * palette_count + ci];
                if run_len > 0 && pat == run_pattern {
                    run_len += 1;
                } else {
                    if run_len > 0 {
                        push_run(&mut out, run_pattern, run_len);
                    }
                    run_pattern = pat;
                    run_len = 1;
                }
            }
            push_run(&mut out, run_pattern, run_len);
            out.push('$');
        }
        band_top += 6;
    }
    out.push_str("\x1b\\");
    Ok(out.into_bytes())
}

fn le_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let slice = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}
fn le_u16(bytes: &[u8], at: usize) -> Option<u16> {
    let slice = bytes.get(at..at + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn encode_from_stdin() {
    let mut input = Vec::new();
    if std::io::stdin().read_to_end(&mut input).is_err() {
        eprintln!("dsh-tui-image: failed to read stdin");
        std::process::exit(1);
    }
    if input.len() < 22 || &input[0..4] != b"DSQE" {
        eprintln!("dsh-tui-image: invalid encode request");
        std::process::exit(1);
    }
    let width = le_u32(&input, 4).unwrap_or(0) as usize;
    let height = le_u32(&input, 8).unwrap_or(0) as usize;
    let left = le_u32(&input, 12).unwrap_or(0) as usize;
    let top = le_u32(&input, 16).unwrap_or(0) as usize;
    let crop_width = le_u32(&input, 20).unwrap_or(0) as usize;
    // The crop height and palette count follow at offset 24; header is 26 bytes.
    let _ = crop_width;
    if input.len() < 26 {
        eprintln!("dsh-tui-image: invalid encode request");
        std::process::exit(1);
    }
    let crop_height = le_u32(&input, 24).unwrap_or(0) as usize;
    let palette_count = le_u16(&input, 28).unwrap_or(0) as usize;
    // Header layout: magic(4) + w(4) + h(4) + left(4) + top(4) + cw(4) + ch(4) + palette_count(2) = 30 bytes.
    let _ = (crop_width, crop_height, palette_count);
    let header = 30usize;
    let palette_bytes = palette_count * 3;
    let indices_bytes = width * height;
    let alpha_bytes = (indices_bytes + 7) / 8;
    if palette_count == 0 || palette_count > 256 || input.len() != header + palette_bytes + indices_bytes + alpha_bytes {
        eprintln!("dsh-tui-image: invalid encode request size");
        std::process::exit(1);
    }
    let mut palette = Vec::with_capacity(palette_count);
    for i in 0..palette_count {
        let at = header + i * 3;
        palette.push([input[at], input[at + 1], input[at + 2]]);
    }
    let indices = input[header + palette_bytes..header + palette_bytes + indices_bytes].to_vec();
    let alpha_bits = input[header + palette_bytes + indices_bytes..].to_vec();
    let prepared = Prepared { width, height, palette, indices, alpha_bits };
    match encode_sixel(&prepared, left, top, crop_width, crop_height) {
        Ok(bytes) => {
            if std::io::stdout().write_all(&bytes).is_err() {
                std::process::exit(1);
            }
        }
        Err(error) => {
            eprintln!("dsh-tui-image: {error}");
            std::process::exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("encode") => {
            encode_from_stdin();
            return;
        }
        Some("quantize") => {}
        _ => {
            eprintln!("usage: dsh-tui-image quantize --width N --height N [--transparent] [--lineart] | dsh-tui-image encode");
            std::process::exit(2);
        }
    }
    let mut width = 0usize;
    let mut height = 0usize;
    let mut transparent = false;
    let mut line_art = false;
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--width" if i + 1 < args.len() => {
                width = args[i + 1].parse().unwrap_or(0);
                i += 2;
            }
            "--height" if i + 1 < args.len() => {
                height = args[i + 1].parse().unwrap_or(0);
                i += 2;
            }
            "--transparent" => { transparent = true; i += 1; }
            "--lineart" => { line_art = true; i += 1; }
            other => {
                eprintln!("dsh-tui-image: unknown argument `{other}`");
                std::process::exit(2);
            }
        }
    }
    if width == 0 || height == 0 || width.saturating_mul(height) > 16_777_216 {
        eprintln!("dsh-tui-image: invalid geometry");
        std::process::exit(2);
    }
    let expected = width * height * 4;
    let mut data = Vec::with_capacity(expected);
    if std::io::stdin().read_to_end(&mut data).is_err() || data.len() != expected {
        eprintln!("dsh-tui-image: stdin must contain exactly {expected} RGBA bytes");
        std::process::exit(2);
    }
    let prepared = quantize(data, width, height, transparent, line_art);
    let mut out = Vec::with_capacity(14 + prepared.palette.len() * 3 + prepared.indices.len() + prepared.alpha_bits.len());
    out.extend_from_slice(b"DSQ2");
    out.extend_from_slice(&(prepared.width as u32).to_le_bytes());
    out.extend_from_slice(&(prepared.height as u32).to_le_bytes());
    out.extend_from_slice(&(prepared.palette.len() as u16).to_le_bytes());
    for c in &prepared.palette {
        out.extend_from_slice(c);
    }
    out.extend_from_slice(&prepared.indices);
    out.extend_from_slice(&prepared.alpha_bits);
    if std::io::stdout().write_all(&out).is_err() {
        std::process::exit(1);
    }
}
