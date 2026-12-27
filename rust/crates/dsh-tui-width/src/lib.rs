mod tables;

use tables::WIDE_RANGES;

struct SyncVec(std::cell::UnsafeCell<Vec<u8>>);
unsafe impl Sync for SyncVec {}
static RESULT: SyncVec = SyncVec(std::cell::UnsafeCell::new(Vec::new()));

const HIGH_SURROGATE_START: u32 = 0xd800;
const HIGH_SURROGATE_END: u32 = 0xdbff;
const LOW_SURROGATE_START: u32 = 0xdc00;
const LOW_SURROGATE_END: u32 = 0xdfff;

fn is_wide(code_point: u32) -> bool {
    let mut low = 0usize;
    let mut high = WIDE_RANGES.len();
    while low < high {
        let mid = (low + high) / 2;
        let (start, end) = WIDE_RANGES[mid];
        if code_point < start {
            high = mid;
        } else if code_point > end {
            low = mid + 1;
        } else {
            return true;
        }
    }
    false
}

fn east_asian_width(code_point: u32) -> u32 {
    if is_wide(code_point) {
        2
    } else {
        1
    }
}

fn is_segmentation_trigger(cp: u32) -> bool {
    (0x1f300..=0x1faff).contains(&cp)
        || (0x2600..=0x27bf).contains(&cp)
        || (0x1f1e6..=0x1f1ff).contains(&cp)
        || (0xfe00..=0xfe0f).contains(&cp)
        || cp == 0x200d
}

fn is_zero_width(code_point: u32) -> bool {
    if (0x20..0x7f).contains(&code_point) {
        return false;
    }
    if (0xa0..0x0300).contains(&code_point) {
        return code_point == 0x00ad;
    }
    if code_point <= 0x1f || (0x7f..=0x9f).contains(&code_point) {
        return true;
    }
    if (0x200b..=0x200d).contains(&code_point)
        || code_point == 0xfeff
        || (0x2060..=0x2064).contains(&code_point)
    {
        return true;
    }
    if (0xfe00..=0xfe0f).contains(&code_point) || (0xe0100..=0xe01ef).contains(&code_point) {
        return true;
    }
    if (0x0300..=0x036f).contains(&code_point)
        || (0x1ab0..=0x1aff).contains(&code_point)
        || (0x1dc0..=0x1dff).contains(&code_point)
        || (0x20d0..=0x20ff).contains(&code_point)
        || (0xfe20..=0xfe2f).contains(&code_point)
    {
        return true;
    }
    if (0x0900..=0x0d4f).contains(&code_point) {
        let offset = code_point & 0x7f;
        if offset <= 0x03 {
            return true;
        }
        if (0x3a..=0x4f).contains(&offset) {
            return true;
        }
        if (0x51..=0x57).contains(&offset) {
            return true;
        }
        if (0x62..=0x63).contains(&offset) {
            return true;
        }
    }
    if code_point == 0x0e31
        || (0x0e34..=0x0e3a).contains(&code_point)
        || (0x0e47..=0x0e4e).contains(&code_point)
        || code_point == 0x0eb1
        || (0x0eb4..=0x0ebc).contains(&code_point)
        || (0x0ec8..=0x0ecd).contains(&code_point)
    {
        return true;
    }
    if (0x0600..=0x0605).contains(&code_point)
        || code_point == 0x06dd
        || code_point == 0x070f
        || code_point == 0x08e2
    {
        return true;
    }
    if (0xd800..=0xdfff).contains(&code_point) {
        return true;
    }
    if (0xe0000..=0xe007f).contains(&code_point) {
        return true;
    }
    false
}

#[no_mangle]
pub extern "C" fn string_width_simple(ptr: *const u8, units: usize, start: usize) -> i32 {
    let bytes = if units == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, units * 2) }
    };
    let read = |index: usize| -> u32 {
        bytes[index * 2] as u32 | ((bytes[index * 2 + 1] as u32) << 8)
    };
    let mut width: i64 = 0;
    let mut index = start;
    while index < units {
        let unit = read(index);
        if (0x20..0x7f).contains(&unit) {
            width += 1;
            index += 1;
            continue;
        }
        if (0x4e00..=0x9fff).contains(&unit) {
            width += 2;
            index += 1;
            continue;
        }
        let (cp, step) = if (HIGH_SURROGATE_START..=HIGH_SURROGATE_END).contains(&unit)
            && index + 1 < units
        {
            let next = read(index + 1);
            if (LOW_SURROGATE_START..=LOW_SURROGATE_END).contains(&next) {
                (
                    ((unit - HIGH_SURROGATE_START) << 10) + (next - LOW_SURROGATE_START) + 0x10000,
                    2,
                )
            } else {
                (unit, 1)
            }
        } else {
            (unit, 1)
        };
        if is_segmentation_trigger(cp) {
            return -1;
        }
        if !is_zero_width(cp) {
            width += east_asian_width(cp) as i64;
        }
        index += step;
    }
    width as i32
}

#[no_mangle]
pub extern "C" fn truncate_to_width_simple(ptr: *const u8, units: usize, max_width: i32) -> i32 {
    if units == 0 || max_width < 0 {
        return 0;
    }
    let bytes = if units == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, units * 2) }
    };
    let read = |index: usize| -> u32 {
        bytes[index * 2] as u32 | ((bytes[index * 2 + 1] as u32) << 8)
    };
    let mut width: i64 = 0;
    let mut index = 0usize;
    while index < units {
        let unit = read(index);
        let (char_width, step) = if (0x20..0x7f).contains(&unit) {
            (1u32, 1usize)
        } else if (0x4e00..=0x9fff).contains(&unit) {
            (2u32, 1usize)
        } else {
            let (cp, step) = if (HIGH_SURROGATE_START..=HIGH_SURROGATE_END).contains(&unit)
                && index + 1 < units
            {
                let next = read(index + 1);
                if (LOW_SURROGATE_START..=LOW_SURROGATE_END).contains(&next) {
                    (
                        ((unit - HIGH_SURROGATE_START) << 10) + (next - LOW_SURROGATE_START)
                            + 0x10000,
                        2usize,
                    )
                } else {
                    (unit, 1usize)
                }
            } else {
                (unit, 1usize)
            };
            if is_segmentation_trigger(cp) {
                return -1;
            }
            let char_width = if is_zero_width(cp) { 0 } else { east_asian_width(cp) };
            (char_width, step)
        };
        if width + char_width as i64 > max_width as i64 {
            break;
        }
        width += char_width as i64;
        index += step;
    }
    index as i32
}

fn simple_char_width(cp: u32) -> Option<u32> {
    // Restrict to standalone grapheme clusters so the per-code-unit slice
    // model matches ansi-tokenize's grapheme tokens; anything else falls back
    // to the TS implementation.
    match cp {
        0x20..=0x7e => Some(1),
        0x3041..=0x3096 | 0x30a1..=0x30fa => Some(2),
        0x4e00..=0x9fff => Some(2),
        0xac00..=0xd7a3 => Some(2),
        0xff01..=0xff5e => Some(2),
        _ => None,
    }
}

#[no_mangle]
pub extern "C" fn truncate_plain(ptr: *const u8, units: usize, columns: i32, position: i32) -> i32 {
    if !(0..=2).contains(&position) {
        return -1;
    }
    let bytes = if units == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, units * 2) }
    };
    let mut chars: Vec<(u32, u32)> = Vec::with_capacity(units);
    let mut total_width: i64 = 0;
    let mut index = 0usize;
    while index < units {
        let unit = bytes[index * 2] as u32 | ((bytes[index * 2 + 1] as u32) << 8);
        if (0xd800..=0xdfff).contains(&unit) {
            return -1;
        }
        let Some(width) = simple_char_width(unit) else { return -1 };
        chars.push((unit, width));
        total_width += width as i64;
        index += 1;
    }
    let columns_i64 = columns as i64;
    let slice = |start: i64, end: i64| -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        let mut pos: i64 = 0;
        for &(ch, width) in &chars {
            if pos >= end {
                break;
            }
            if pos >= start {
                out.push((ch, width));
            }
            pos += width as i64;
        }
        out
    };
    let width_of = |list: &[(u32, u32)]| -> i64 { list.iter().map(|(_, w)| *w as i64).sum() };
    let slice_fit = |start: i64, end: i64| -> Vec<(u32, u32)> {
        let first = slice(start, end);
        if width_of(&first) > end - start {
            slice(start, end - 1)
        } else {
            first
        }
    };
    let ellipsis: u32 = 0x2026;
    let mut out: Vec<(u32, u32)> = Vec::new();
    if columns < 1 {
        out.clear();
    } else if columns == 1 {
        out.push((ellipsis, 1));
    } else if total_width <= columns_i64 {
        out = chars;
    } else if position == 1 {
        out.push((ellipsis, 1));
        out.extend(slice_fit(total_width - columns_i64 + 1, total_width));
    } else if position == 2 {
        let half = columns_i64 / 2;
        out.extend(slice_fit(0, half));
        out.push((ellipsis, 1));
        out.extend(slice_fit(total_width - (columns_i64 - half) + 1, total_width));
    } else {
        out.extend(slice_fit(0, columns_i64 - 1));
        out.push((ellipsis, 1));
    }
    let mut result_bytes: Vec<u8> = Vec::with_capacity(out.len() * 2);
    for (ch, _) in out {
        result_bytes.push((ch & 0xff) as u8);
        result_bytes.push(((ch >> 8) & 0xff) as u8);
    }
    let result = unsafe { &mut *RESULT.0.get() };
    *result = result_bytes;
    result.len() as i32
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}

#[no_mangle]
pub extern "C" fn code_point_simple_width(cp: u32) -> i32 {
    if (0x20..0x7f).contains(&cp) {
        return 1;
    }
    if (0x4e00..=0x9fff).contains(&cp) {
        return 2;
    }
    if is_zero_width(cp) {
        return 0;
    }
    east_asian_width(cp) as i32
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
