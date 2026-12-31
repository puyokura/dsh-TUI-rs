use std::collections::HashSet;

use crate::kernels::{find_ascii_unit, rfind_ascii_unit};

fn unit_at(bytes: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]])
}

fn is_js_whitespace_unit(unit: u16) -> bool {
    matches!(
        unit,
        0x09..=0x0d
            | 0x20
            | 0xa0
            | 0x1680
            | 0x2000..=0x200a
            | 0x2028
            | 0x2029
            | 0x202f
            | 0x205f
            | 0x3000
            | 0xfeff
    )
}

fn is_digit(unit: u16) -> bool {
    (0x30..=0x39).contains(&unit)
}

fn find_unit(bytes: &[u8], start: usize, end: usize, target: u16) -> Option<usize> {
    if target <= 0x7f {
        return find_ascii_unit(bytes, start, end, target);
    }
    (start..end).find(|index| unit_at(bytes, *index) == target)
}

fn last_hash_l(bytes: &[u8], start: usize, end: usize) -> Option<usize> {
    if end < start + 2 {
        return None;
    }
    let mut search_end = end;
    while search_end >= start + 2 {
        let hash = rfind_ascii_unit(bytes, start, search_end - 1, b'#' as u16)?;
        if unit_at(bytes, hash + 1) == b'L' as u16 {
            return Some(hash);
        }
        search_end = hash + 1;
    }
    None
}

fn digits_to_f64(bytes: &[u8], start: usize, end: usize) -> Option<f64> {
    let mut first = start;
    while first < end && unit_at(bytes, first) == b'0' as u16 {
        first += 1;
    }
    if first == end {
        return Some(0.0);
    }
    let length = end - first;
    if length > 309 {
        return None;
    }
    let mut buffer = [0u8; 309];
    for offset in 0..length {
        buffer[offset] = unit_at(bytes, first + offset) as u8;
    }
    let text = std::str::from_utf8(&buffer[..length]).ok()?;
    let value: f64 = text.parse().ok()?;
    (value.is_finite() && value.fract() == 0.0).then_some(value)
}

/// Parse `#L<digits>[-<digits>]` anchored at `end`, returning its start
/// offset and 1-based inclusive range.
fn parse_suffix(bytes: &[u8], start: usize, end: usize) -> Option<(usize, f64, f64)> {
    let Some(hash) = last_hash_l(bytes, start, end) else {
        return None;
    };
    let mut cursor = hash + 2;
    let first_digits = cursor;
    while cursor < end && is_digit(unit_at(bytes, cursor)) {
        cursor += 1;
    }
    if cursor == first_digits {
        return None;
    }
    let first_end = cursor;
    let mut second_start = cursor;
    let mut second_end = cursor;
    if cursor < end && unit_at(bytes, cursor) == b'-' as u16 {
        cursor += 1;
        second_start = cursor;
        while cursor < end && is_digit(unit_at(bytes, cursor)) {
            cursor += 1;
        }
        if cursor == second_start {
            return None;
        }
        second_end = cursor;
    }
    if cursor != end {
        return None;
    }
    let first = digits_to_f64(bytes, first_digits, first_end)?;
    let second = if second_end > second_start {
        digits_to_f64(bytes, second_start, second_end)?
    } else {
        first
    };
    if first < 1.0 || second < first {
        return None;
    }
    Some((hash, first, second))
}

struct Token {
    start: u32,
    end: u32,
    path_start: u32,
    path_end: u32,
    start_line: f64,
    end_line: f64,
}

pub fn parse(bytes: &[u8]) -> Result<Vec<u8>, ()> {
    if bytes.len() % 2 != 0 {
        return Err(());
    }
    let units = bytes.len() / 2;
    if units > u32::MAX as usize {
        return Err(());
    }
    let mut tokens: Vec<Token> = Vec::new();
    let mut seen: HashSet<&[u8]> = HashSet::new();
    let mut index = 0usize;
    while index < units {
        let Some(at) = find_unit(bytes, index, units, b'@' as u16) else {
            break;
        };
        index = at + 1;
        if at > 0 && !is_js_whitespace_unit(unit_at(bytes, at - 1)) {
            continue;
        }
        if at + 1 < units && unit_at(bytes, at + 1) == b'"' as u16 {
            let Some(close) = find_unit(bytes, at + 2, units, b'"' as u16) else {
                continue;
            };
            let quoted_start = at + 2;
            let quoted_len = close - quoted_start;
            let mut end = close + 1;
            let mut range: Option<(f64, f64)> = None;
            if quoted_len > 0 && close + 1 < units && unit_at(bytes, close + 1) == b'#' as u16 {
                let mut suffix_end = close + 1;
                while suffix_end < units && !is_js_whitespace_unit(unit_at(bytes, suffix_end)) {
                    suffix_end += 1;
                }
                if let Some((_, start_line, end_line)) = parse_suffix(bytes, close + 1, suffix_end) {
                    range = Some((start_line, end_line));
                    end = suffix_end;
                }
            }
            if quoted_len > 0 {
                let key = &bytes[at * 2..end * 2];
                if !seen.contains(key) {
                    seen.insert(key);
                    let (start_line, end_line) = range.unwrap_or((f64::NAN, f64::NAN));
                    tokens.push(Token {
                        start: at as u32,
                        end: end as u32,
                        path_start: quoted_start as u32,
                        path_end: close as u32,
                        start_line,
                        end_line,
                    });
                }
            }
            index = end;
            continue;
        }
        let raw_start = at + 1;
        let mut end = raw_start;
        while end < units && !is_js_whitespace_unit(unit_at(bytes, end)) {
            end += 1;
        }
        let is_dup_at = raw_start < end && unit_at(bytes, raw_start) == b'@' as u16;
        if !is_dup_at && raw_start < end {
            let key = &bytes[raw_start * 2..end * 2];
            if !seen.contains(key) {
                seen.insert(key);
                let mut path_end = end;
                let mut range: Option<(f64, f64)> = None;
                if let Some((hash, start_line, end_line)) = parse_suffix(bytes, raw_start, end) {
                    if hash > raw_start {
                        path_end = hash;
                        range = Some((start_line, end_line));
                    }
                }
                let (start_line, end_line) = range.unwrap_or((f64::NAN, f64::NAN));
                tokens.push(Token {
                    start: at as u32,
                    end: end as u32,
                    path_start: raw_start as u32,
                    path_end: path_end as u32,
                    start_line,
                    end_line,
                });
            }
        }
        index = end;
    }
    let mut out = Vec::with_capacity(4 + tokens.len() * 32);
    out.extend_from_slice(&(tokens.len() as u32).to_le_bytes());
    for token in tokens {
        out.extend_from_slice(&token.start.to_le_bytes());
        out.extend_from_slice(&token.end.to_le_bytes());
        out.extend_from_slice(&token.path_start.to_le_bytes());
        out.extend_from_slice(&token.path_end.to_le_bytes());
        out.extend_from_slice(&token.start_line.to_le_bytes());
        out.extend_from_slice(&token.end_line.to_le_bytes());
    }
    Ok(out)
}
