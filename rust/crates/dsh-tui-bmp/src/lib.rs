use std::io::Write;

use flate2::write::ZlibEncoder;
use flate2::Compression;

const MAX_PIXELS: u64 = 100_000_000;
const BI_RGB: u32 = 0;
const BI_BITFIELDS: u32 = 3;
const BI_ALPHABITFIELDS: u32 = 6;
const DIB_HEADER_SIZES: [u32; 7] = [12, 40, 52, 56, 64, 108, 124];

struct SyncVec(std::cell::UnsafeCell<Vec<u8>>);
unsafe impl Sync for SyncVec {}
static RESULT: SyncVec = SyncVec(std::cell::UnsafeCell::new(Vec::new()));

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(slice[0] as u32 | ((slice[1] as u32) << 8))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(
        slice[0] as u32
            | ((slice[1] as u32) << 8)
            | ((slice[2] as u32) << 16)
            | ((slice[3] as u32) << 24),
    )
}

fn read_i32_le(bytes: &[u8], offset: usize) -> Option<i32> {
    read_u32_le(bytes, offset).map(|value| value as i32)
}

fn looks_like_bitmap_inner(bytes: &[u8]) -> bool {
    if bytes.len() >= 2 && bytes[0] == 0x42 && bytes[1] == 0x4d {
        return true;
    }
    if bytes.len() < 16 {
        return false;
    }
    let Some(header_size) = read_u32_le(bytes, 0) else { return false };
    if !DIB_HEADER_SIZES.contains(&header_size) {
        return false;
    }
    let windows_header = header_size != 12;
    let planes = if windows_header {
        read_u16_le(bytes, 12).unwrap_or(0)
    } else {
        read_u16_le(bytes, 8).unwrap_or(0)
    };
    let bpp = if windows_header {
        read_u16_le(bytes, 14).unwrap_or(0)
    } else {
        read_u16_le(bytes, 10).unwrap_or(0)
    };
    planes == 1 && matches!(bpp, 1 | 4 | 8 | 16 | 24 | 32)
}

#[derive(Clone, Copy)]
struct Channel {
    mask: u32,
    shift: u32,
    max: u32,
}

fn channel(mask: u32) -> Channel {
    if mask == 0 {
        return Channel { mask: 0, shift: 0, max: 0 };
    }
    let shift = mask.trailing_zeros();
    Channel { mask, shift, max: mask >> shift }
}

fn scale(px: u32, channel: Channel) -> u32 {
    if channel.max == 0 {
        return 0;
    }
    let value = (px & channel.mask) >> channel.shift;
    if channel.max == 255 {
        value
    } else {
        ((value as f64 * 255.0 / channel.max as f64) + 0.5).floor() as u32
    }
}

fn append_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32fast::hash(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn encode_png(width: u32, height: u32, channels: u8, filtered: &[u8]) -> Option<Vec<u8>> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(filtered).ok()?;
    let idat = encoder.finish().ok()?;

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8);
    ihdr.push(if channels == 4 { 6 } else { 2 });
    ihdr.extend_from_slice(&[0, 0, 0]);

    let mut png = Vec::with_capacity(8 + 25 + 12 + idat.len() + 12);
    png.extend_from_slice(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    append_chunk(&mut png, b"IHDR", &ihdr);
    append_chunk(&mut png, b"IDAT", &idat);
    append_chunk(&mut png, b"IEND", &[]);
    Some(png)
}

fn bmp_to_png_inner(bmp: &[u8]) -> Option<Vec<u8>> {
    let has_file_header = bmp.len() >= 14 && bmp[0] == 0x42 && bmp[1] == 0x4d;
    let dib = if has_file_header { 14usize } else { 0usize };
    if bmp.len() < dib + 40 {
        return None;
    }
    let header_size = read_u32_le(bmp, dib)?;
    if header_size < 40 || (bmp.len() as u64) < (dib as u64 + header_size as u64) {
        return None;
    }
    let header_size_usize = header_size as usize;

    let width = read_i32_le(bmp, dib + 4)?;
    let raw_height = read_i32_le(bmp, dib + 8)?;
    let bpp = read_u16_le(bmp, dib + 14)?;
    let compression = read_u32_le(bmp, dib + 16)?;
    let height = raw_height.unsigned_abs();
    if width <= 0 || height == 0 {
        return None;
    }
    let width = width as u32;
    if (width as u64) * (height as u64) > MAX_PIXELS {
        return None;
    }
    if bpp != 24 && bpp != 32 {
        return None;
    }
    if !has_file_header && read_u32_le(bmp, dib + 32)? != 0 {
        return None;
    }
    if compression != BI_RGB && compression != BI_BITFIELDS && compression != BI_ALPHABITFIELDS {
        return None;
    }
    if bpp == 24 && compression != BI_RGB {
        return None;
    }

    let mut red_mask = 0x00ff0000u32;
    let mut green_mask = 0x0000ff00u32;
    let mut blue_mask = 0x000000ffu32;
    let mut alpha_mask = 0u32;
    let mut mask_bytes = 0u64;
    if bpp == 32 && compression != BI_RGB {
        let masks_end = dib
            + 40
            + if compression == BI_ALPHABITFIELDS { 16 } else { 12 };
        if bmp.len() < masks_end {
            return None;
        }
        red_mask = read_u32_le(bmp, dib + 40)?;
        green_mask = read_u32_le(bmp, dib + 44)?;
        blue_mask = read_u32_le(bmp, dib + 48)?;
        if header_size >= 56 || compression == BI_ALPHABITFIELDS {
            alpha_mask = read_u32_le(bmp, dib + 52)?;
        }
        if header_size == 40 {
            mask_bytes = if compression == BI_ALPHABITFIELDS { 16 } else { 12 };
        }
    }
    if bpp == 32 && (red_mask == 0 || green_mask == 0 || blue_mask == 0) {
        return None;
    }

    let declared_offset = if has_file_header { read_u32_le(bmp, 10)? as u64 } else { 0 };
    let minimum_offset = dib as u64 + header_size_usize as u64 + mask_bytes;
    if has_file_header && declared_offset < minimum_offset {
        return None;
    }
    let pixel_offset = if has_file_header { declared_offset } else { minimum_offset };
    let stride = (bpp as u64 * width as u64 + 31) / 32 * 4;
    let pixel_end = pixel_offset
        .checked_add(stride.checked_mul(height as u64)?)?;
    if pixel_end > bmp.len() as u64 {
        return None;
    }
    let pixel_offset = pixel_offset as usize;
    let stride = stride as usize;

    let red = channel(red_mask);
    let green = channel(green_mask);
    let blue = channel(blue_mask);
    let alpha = channel(alpha_mask);
    let bottom_up = raw_height > 0;

    let mut use_alpha = false;
    if bpp == 32 && alpha.max != 0 {
        'scan: for y in 0..height as usize {
            let row = pixel_offset + y * stride;
            for x in 0..width as usize {
                let px = read_u32_le(bmp, row + x * 4).unwrap_or(0);
                if scale(px, alpha) != 0 {
                    use_alpha = true;
                    break 'scan;
                }
            }
        }
    }

    let channels: u8 = if use_alpha { 4 } else { 3 };
    let row_bytes = width as usize * channels as usize;
    let filtered_len = row_bytes.checked_add(1)?.checked_mul(height as usize)?;
    let mut filtered = vec![0u8; filtered_len];
    for y in 0..height as usize {
        let source_row = if bottom_up {
            height as usize - 1 - y
        } else {
            y
        };
        let src = pixel_offset + source_row * stride;
        let mut dst = y * (row_bytes + 1);
        filtered[dst] = 0;
        dst += 1;
        if bpp == 24 {
            for x in 0..width as usize {
                let p = src + x * 3;
                filtered[dst] = bmp[p + 2];
                filtered[dst + 1] = bmp[p + 1];
                filtered[dst + 2] = bmp[p];
                dst += 3;
            }
        } else {
            for x in 0..width as usize {
                let px = read_u32_le(bmp, src + x * 4)?;
                filtered[dst] = scale(px, red) as u8;
                filtered[dst + 1] = scale(px, green) as u8;
                filtered[dst + 2] = scale(px, blue) as u8;
                dst += 3;
                if use_alpha {
                    filtered[dst] = scale(px, alpha) as u8;
                    dst += 1;
                }
            }
        }
    }
    encode_png(width, height, channels, &filtered)
}

fn finish_bytes(bytes: Vec<u8>) -> i32 {
    let result = unsafe { &mut *RESULT.0.get() };
    *result = bytes;
    result.len() as i32
}

#[no_mangle]
pub extern "C" fn alloc(size: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(size);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[no_mangle]
pub extern "C" fn dealloc(ptr: *mut u8, size: usize) {
    unsafe {
        drop(Vec::from_raw_parts(ptr, 0, size));
    }
}

#[no_mangle]
pub extern "C" fn looks_like_bitmap(ptr: *const u8, len: usize) -> i32 {
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    if looks_like_bitmap_inner(bytes) { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn bmp_to_png(ptr: *const u8, len: usize) -> i32 {
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    match bmp_to_png_inner(bytes) {
        Some(png) => finish_bytes(png),
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}
