use memchr::memrchr;

use crate::kernels::{is_js_whitespace_unit, rfind_ascii_unit, unit_at};
use crate::{is_ascii_js_whitespace, is_js_whitespace, trim_end_js};

fn is_status_suffix(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut start = 0usize;
    while start < bytes.len() {
        let byte = bytes[start];
        if byte < 0x80 {
            if !is_ascii_js_whitespace(byte) {
                break;
            }
            start += 1;
        } else {
            let ch = line[start..].chars().next().unwrap();
            if !is_js_whitespace(ch) {
                break;
            }
            start += ch.len_utf8();
        }
    }
    let Some(after) = line[start..].strip_prefix("[status:") else {
        return false;
    };
    let Some(&first) = after.as_bytes().first() else {
        return false;
    };
    is_ascii_js_whitespace(first)
        || (!first.is_ascii() && is_js_whitespace(after.chars().next().unwrap()))
}

/// `job_output` tool-result tail: split on `\r?\n`, trim JS trailing
/// whitespace, drop empty rows and the `[status: …]` suffix, and keep only
/// the last `max_lines` rows.
pub fn output_tail_lines(text: &str, max_lines: usize) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut kept: Vec<&str> = Vec::new();
    let mut end = text.len();
    loop {
        let newline = if end == 0 { None } else { memrchr(b'\n', &bytes[..end]) };
        let start = newline.map_or(0, |position| position + 1);
        let trimmed = trim_end_js(&text[start..end]);
        if !trimmed.is_empty() && !is_status_suffix(trimmed) {
            if max_lines > 0 && kept.len() == max_lines {
                break;
            }
            kept.push(trimmed);
        }
        match newline {
            Some(position) => end = position,
            None => break,
        }
    }
    kept.reverse();
    kept.into_iter().map(str::to_string).collect()
}

/// Kernel-ring chunk: combine the parked partial with the new chunk and
/// return the complete trimmed non-empty lines (last `max_lines`), whether
/// the first kept line is the chunk's first complete line, and the next
/// parked partial after a lone `\r` leaves only its newest rewrite.
pub fn kernel_output_lines(text: &str, max_lines: usize) -> (Vec<String>, bool, String) {
    let bytes = text.as_bytes();
    let last_newline = memrchr(b'\n', bytes);
    let partial = if text.ends_with('\n') {
        String::new()
    } else {
        let start = last_newline.map_or(0, |position| position + 1);
        let piece = &text[start..];
        let cut = memrchr(b'\r', piece.as_bytes()).map_or(0, |position| position + 1);
        piece[cut..].to_string()
    };
    let mut kept: Vec<&str> = Vec::new();
    let mut capped = false;
    let mut end = if text.ends_with('\n') {
        text.len()
    } else {
        last_newline.unwrap_or(0)
    };
    while end > 0 {
        let newline = memrchr(b'\n', &bytes[..end]);
        let start = newline.map_or(0, |position| position + 1);
        let trimmed = trim_end_js(&text[start..end]);
        if !trimmed.is_empty() {
            if max_lines > 0 && kept.len() == max_lines {
                capped = true;
                break;
            }
            kept.push(trimmed);
        }
        match newline {
            Some(position) => end = position,
            None => break,
        }
    }
    kept.reverse();
    (
        kept.into_iter().map(str::to_string).collect(),
        !capped,
        partial,
    )
}

fn is_status_suffix_utf16(bytes: &[u8], start: usize, end: usize) -> bool {
    let mut index = start;
    while index < end && is_js_whitespace_unit(unit_at(bytes, index)) {
        index += 1;
    }
    const PREFIX: &[u8] = b"[status:";
    if end - index <= PREFIX.len() {
        return false;
    }
    for (offset, expected) in PREFIX.iter().enumerate() {
        if unit_at(bytes, index + offset) != u16::from(*expected) {
            return false;
        }
    }
    let next = index + PREFIX.len();
    is_js_whitespace_unit(unit_at(bytes, next))
}

fn trim_end_units(bytes: &[u8], start: usize, mut end: usize) -> usize {
    while end > start && is_js_whitespace_unit(unit_at(bytes, end - 1)) {
        end -= 1;
    }
    end
}

pub fn output_tail_lines_utf16(bytes: &[u8], max_lines: usize) -> Result<Vec<Vec<u8>>, ()> {
    if bytes.len() % 2 != 0 {
        return Err(());
    }
    let units = bytes.len() / 2;
    let mut kept: Vec<(usize, usize)> = Vec::new();
    let mut end = units;
    loop {
        let start = rfind_ascii_unit(bytes, 0, end, 0x000a).map_or(0, |position| position + 1);
        let trimmed_end = trim_end_units(bytes, start, end);
        if trimmed_end > start && !is_status_suffix_utf16(bytes, start, trimmed_end) {
            if max_lines > 0 && kept.len() == max_lines {
                break;
            }
            kept.push((start, trimmed_end));
        }
        if start == 0 {
            break;
        }
        end = start - 1;
    }
    kept.reverse();
    Ok(kept
        .into_iter()
        .map(|(start, end)| bytes[start * 2..end * 2].to_vec())
        .collect())
}

pub fn kernel_output_lines_utf16(
    bytes: &[u8],
    max_lines: usize,
) -> Result<(Vec<Vec<u8>>, bool, Vec<u8>), ()> {
    if bytes.len() % 2 != 0 {
        return Err(());
    }
    let units = bytes.len() / 2;
    let ends_nl = units > 0 && unit_at(bytes, units - 1) == 0x000a;
    let last_newline = rfind_ascii_unit(bytes, 0, units, 0x000a);
    let partial = if ends_nl {
        Vec::new()
    } else {
        let start = last_newline.map_or(0, |position| position + 1);
        let cut = rfind_ascii_unit(bytes, start, units, 0x000d)
            .map_or(start, |position| position + 1);
        bytes[cut * 2..units * 2].to_vec()
    };
    let mut kept: Vec<(usize, usize)> = Vec::new();
    let mut capped = false;
    let mut end = if ends_nl { units } else { last_newline.unwrap_or(0) };
    while end > 0 {
        let start = rfind_ascii_unit(bytes, 0, end, 0x000a).map_or(0, |position| position + 1);
        let trimmed_end = trim_end_units(bytes, start, end);
        if trimmed_end > start {
            if max_lines > 0 && kept.len() == max_lines {
                capped = true;
                break;
            }
            kept.push((start, trimmed_end));
        }
        if start == 0 {
            break;
        }
        end = start - 1;
    }
    kept.reverse();
    Ok((
        kept.into_iter()
            .map(|(start, end)| bytes[start * 2..end * 2].to_vec())
            .collect(),
        !capped,
        partial,
    ))
}
