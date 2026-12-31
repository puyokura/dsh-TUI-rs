use dsh_tui_text::{
    code_point_simple_width_value, string_width_plain, string_width_simple_utf16,
    truncate_plain_utf16, truncate_to_width_simple_utf16, truncate_to_width_str,
};

struct SyncVec(std::cell::UnsafeCell<Vec<u8>>);
unsafe impl Sync for SyncVec {}
static RESULT: SyncVec = SyncVec(std::cell::UnsafeCell::new(Vec::new()));

fn finish_bytes(bytes: Vec<u8>) -> i32 {
    let result = unsafe { &mut *RESULT.0.get() };
    *result = bytes;
    result.len() as i32
}

fn bytes_from_utf16<'a>(ptr: *const u8, units: usize) -> &'a [u8] {
    if units == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, units * 2) }
    }
}

fn unit_at(bytes: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]])
}

fn safe_unit_width(unit: u16) -> Option<u32> {
    // Standalone BMP characters whose JS stringWidth(character) is exactly
    // 1 or 2 and which never join a neighbouring code point into a grapheme.
    if (0x20..=0x7e).contains(&unit) {
        return Some(1);
    }
    if (0x3000..=0x3029).contains(&unit)
        || (0x3030..=0x303e).contains(&unit)
        || (0x3041..=0x3096).contains(&unit)
        || (0x30a1..=0x30fc).contains(&unit)
        || (0x3400..=0x4dbf).contains(&unit)
        || (0x4e00..=0x9fff).contains(&unit)
        || (0xac00..=0xd7a3).contains(&unit)
        || (0xff01..=0xff5e).contains(&unit)
    {
        return Some(2);
    }
    None
}

fn push_ellipsis(out: &mut Vec<u8>) {
    out.extend_from_slice(&0x2026u16.to_le_bytes());
}

fn finish_safe_truncate(ptr: *const u8, units: usize, max_width: f64, kind: i32) -> i32 {
    if !max_width.is_finite() || max_width <= 0.0 {
        return -1;
    }
    let bytes = bytes_from_utf16(ptr, units);
    let budget = max_width - 1.0;
    if kind == 1 {
        let mut total = 0u64;
        let mut width = 0u64;
        let mut start = units;
        let mut open = true;
        for index in (0..units).rev() {
            let Some(cells) = safe_unit_width(unit_at(bytes, index)) else { return -1 };
            let cells = cells as u64;
            total += cells;
            if open {
                if width as f64 + cells as f64 <= budget {
                    width += cells;
                    start = index;
                } else {
                    open = false;
                }
            }
        }
        if total as f64 <= max_width {
            return -2;
        }
        let mut out = Vec::with_capacity((units - start) * 2 + 2);
        push_ellipsis(&mut out);
        out.extend_from_slice(&bytes[start * 2..]);
        return finish_bytes(out);
    }
    if kind == 2 {
        let tail_budget = ((max_width - 1.0) / 2.0).floor();
        let head_budget = max_width - 1.0 - tail_budget;
        let mut total = 0u64;
        let mut head_width = 0u64;
        let mut head_end = 0usize;
        let mut head_open = true;
        for index in 0..units {
            let Some(cells) = safe_unit_width(unit_at(bytes, index)) else { return -1 };
            let cells = cells as u64;
            total += cells;
            if head_open {
                if head_width as f64 + cells as f64 <= head_budget {
                    head_width += cells;
                    head_end = index + 1;
                } else {
                    head_open = false;
                }
            }
        }
        if total as f64 <= max_width {
            return -2;
        }
        if max_width == 1.0 {
            let mut out = Vec::with_capacity(2);
            push_ellipsis(&mut out);
            return finish_bytes(out);
        }
        let mut tail_width = 0u64;
        let mut tail_start = units;
        let mut tail_open = true;
        for index in (0..units).rev() {
            let cells = safe_unit_width(unit_at(bytes, index)).unwrap() as u64;
            if tail_open {
                if tail_width as f64 + cells as f64 <= tail_budget {
                    tail_width += cells;
                    tail_start = index;
                } else {
                    tail_open = false;
                }
            }
        }
        let mut out = Vec::with_capacity(head_end * 2 + (units - tail_start) * 2 + 2);
        out.extend_from_slice(&bytes[..head_end * 2]);
        push_ellipsis(&mut out);
        out.extend_from_slice(&bytes[tail_start * 2..]);
        return finish_bytes(out);
    }
    let mut total = 0u64;
    let mut width = 0u64;
    let mut end = 0usize;
    let mut open = true;
    for index in 0..units {
        let Some(cells) = safe_unit_width(unit_at(bytes, index)) else { return -1 };
        let cells = cells as u64;
        total += cells;
        if open {
            if width as f64 + cells as f64 <= budget {
                width += cells;
                end = index + 1;
            } else {
                open = false;
            }
        }
    }
    if total as f64 <= max_width {
        return -2;
    }
    let mut out = Vec::with_capacity(end * 2 + 2);
    out.extend_from_slice(&bytes[..end * 2]);
    push_ellipsis(&mut out);
    finish_bytes(out)
}

fn push_wire_line(out: &mut Vec<u8>, line: &[u16]) {
    out.extend_from_slice(&(line.len() as u32).to_le_bytes());
    for unit in line {
        out.extend_from_slice(&unit.to_le_bytes());
    }
}

fn wire_line_width(line: &[u16]) -> u64 {
    line.iter()
        .map(|unit| safe_unit_width(*unit).unwrap_or(0) as u64)
        .sum()
}

#[no_mangle]
pub extern "C" fn string_width_simple(ptr: *const u8, units: usize, start: usize) -> i32 {
    let bytes = bytes_from_utf16(ptr, units);
    string_width_simple_utf16(bytes, units, start) as i32
}

#[no_mangle]
pub extern "C" fn truncate_to_width_simple(ptr: *const u8, units: usize, max_width: i32) -> i32 {
    let bytes = bytes_from_utf16(ptr, units);
    truncate_to_width_simple_utf16(bytes, units, max_width)
}

#[no_mangle]
pub extern "C" fn truncate_plain(ptr: *const u8, units: usize, columns: i32, position: i32) -> i32 {
    let bytes = bytes_from_utf16(ptr, units);
    match truncate_plain_utf16(bytes, units, columns, position) {
        Some(result) => finish_bytes(result),
        None => -1,
    }
}

#[no_mangle]
pub extern "C" fn truncate_end_safe_utf16(ptr: *const u8, units: usize, max_width: f64) -> i32 {
    finish_safe_truncate(ptr, units, max_width, 0)
}

#[no_mangle]
pub extern "C" fn truncate_start_safe_utf16(ptr: *const u8, units: usize, max_width: f64) -> i32 {
    finish_safe_truncate(ptr, units, max_width, 1)
}

#[no_mangle]
pub extern "C" fn truncate_middle_safe_utf16(ptr: *const u8, units: usize, max_width: f64) -> i32 {
    finish_safe_truncate(ptr, units, max_width, 2)
}

#[no_mangle]
pub extern "C" fn wrap_width_safe_utf16(ptr: *const u8, units: usize, width: f64) -> i32 {
    if !width.is_finite() || width <= 0.0 {
        return -1;
    }
    let bytes = bytes_from_utf16(ptr, units);
    let mut out = Vec::new();
    let mut line: Vec<u16> = Vec::new();
    let mut used = 0u64;
    let mut last_space: Option<usize> = None;
    for index in 0..units {
        let unit = unit_at(bytes, index);
        if unit == 0x0a {
            push_wire_line(&mut out, &line);
            line.clear();
            used = 0;
            last_space = None;
            continue;
        }
        let Some(cells) = safe_unit_width(unit) else { return -1 };
        let cells = cells as u64;
        if used as f64 + cells as f64 > width {
            if let Some(break_at) = last_space {
                if break_at as f64 > width / 2.0 {
                    push_wire_line(&mut out, &line[..break_at]);
                    line.drain(..=break_at);
                    used = wire_line_width(&line);
                    last_space = line.iter().rposition(|value| *value == 0x20);
                } else {
                    push_wire_line(&mut out, &line);
                    line.clear();
                    used = 0;
                    last_space = None;
                }
            } else {
                push_wire_line(&mut out, &line);
                line.clear();
                used = 0;
                last_space = None;
            }
        }
        line.push(unit);
        if unit == 0x20 {
            last_space = Some(line.len() - 1);
        }
        used += cells;
    }
    push_wire_line(&mut out, &line);
    finish_bytes(out)
}

#[no_mangle]
pub extern "C" fn wrap_path_width_safe_utf16(ptr: *const u8, units: usize, width: f64) -> i32 {
    if !width.is_finite() || width <= 0.0 {
        return -1;
    }
    let bytes = bytes_from_utf16(ptr, units);
    let mut out = Vec::new();
    let mut line: Vec<u16> = Vec::new();
    let mut used = 0u64;
    for index in 0..units {
        let unit = unit_at(bytes, index);
        let Some(cells) = safe_unit_width(unit) else { return -1 };
        let cells = cells as u64;
        if used as f64 + cells as f64 > width && !line.is_empty() {
            push_wire_line(&mut out, &line);
            line.clear();
            used = 0;
        }
        line.push(unit);
        used += cells;
    }
    if !line.is_empty() {
        push_wire_line(&mut out, &line);
    }
    finish_bytes(out)
}

#[no_mangle]
pub extern "C" fn truncate_relative_safe_utf16(ptr: *const u8, units: usize, max_cells: f64) -> i32 {
    if !max_cells.is_finite() || max_cells <= 0.0 {
        return -1;
    }
    let bytes = bytes_from_utf16(ptr, units);
    let mut total = 0u64;
    for index in 0..units {
        let Some(cells) = safe_unit_width(unit_at(bytes, index)) else { return -1 };
        total += cells as u64;
    }
    if total as f64 <= max_cells {
        return -2;
    }
    let slash = b'/' as u16;
    let mut tail_width = 0u64;
    let mut kept: Vec<(usize, usize)> = Vec::new();
    let mut cursor = units;
    while cursor > 0 {
        while cursor > 0 && unit_at(bytes, cursor - 1) == slash {
            cursor -= 1;
        }
        if cursor == 0 {
            break;
        }
        let mut start = cursor;
        while start > 0 && unit_at(bytes, start - 1) != slash {
            start -= 1;
        }
        let mut segment_width = 0u64;
        for index in start..cursor {
            segment_width += safe_unit_width(unit_at(bytes, index)).unwrap_or(0) as u64;
        }
        let candidate = segment_width + if kept.is_empty() { 0 } else { 1 + tail_width };
        if 2.0 + candidate as f64 > max_cells {
            break;
        }
        tail_width = candidate;
        kept.push((start, cursor));
        cursor = start;
    }
    if !kept.is_empty() {
        kept.reverse();
        let mut out = Vec::new();
        push_ellipsis(&mut out);
        out.extend_from_slice(&slash.to_le_bytes());
        for (index, (start, end)) in kept.iter().enumerate() {
            if index > 0 {
                out.extend_from_slice(&slash.to_le_bytes());
            }
            out.extend_from_slice(&bytes[start * 2..end * 2]);
        }
        return finish_bytes(out);
    }
    let budget = max_cells - 1.0;
    let mut width = 0u64;
    let mut start = units;
    let mut open = true;
    for index in (0..units).rev() {
        let cells = safe_unit_width(unit_at(bytes, index)).unwrap_or(0) as u64;
        if open {
            if width as f64 + cells as f64 <= budget {
                width += cells;
                start = index;
            } else {
                open = false;
            }
        }
    }
    let mut out = Vec::with_capacity((units - start) * 2 + 2);
    push_ellipsis(&mut out);
    out.extend_from_slice(&bytes[start * 2..]);
    finish_bytes(out)
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}

#[no_mangle]
pub extern "C" fn string_width_full(ptr: *const u8, len: usize) -> i32 {
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    string_width_plain(text) as i32
}

#[no_mangle]
pub extern "C" fn truncate_to_width_full(ptr: *const u8, len: usize, max_width: i32) -> i32 {
    if max_width < 0 {
        return 0;
    }
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let prefix = truncate_to_width_str(text, max_width as usize);
    prefix.encode_utf16().count() as i32
}

#[no_mangle]
pub extern "C" fn code_point_simple_width(cp: u32) -> i32 {
    code_point_simple_width_value(cp)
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
