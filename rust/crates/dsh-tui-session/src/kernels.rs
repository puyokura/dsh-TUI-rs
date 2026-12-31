use memchr::{memchr, memchr_iter, memrchr};

use crate::{is_js_whitespace, trim_end_js, trim_js};

pub(crate) fn find_ascii_unit(
    bytes: &[u8],
    start: usize,
    end: usize,
    target: u16,
) -> Option<usize> {
    if target > 0x7f || start >= end {
        return None;
    }
    let probe_end = end.min(start + 16);
    for index in start..probe_end {
        if unit_at(bytes, index) == target {
            return Some(index);
        }
    }
    if probe_end == end {
        return None;
    }
    let low = target as u8;
    let limit = end * 2;
    let mut offset = probe_end * 2;
    while offset + 1 < limit {
        let relative = memchr(low, &bytes[offset..limit])?;
        let position = offset + relative;
        if position % 2 == 0 && bytes[position + 1] == 0 {
            return Some(position / 2);
        }
        offset = position + 1;
    }
    None
}

pub(crate) fn rfind_ascii_unit(
    bytes: &[u8],
    start: usize,
    end: usize,
    target: u16,
) -> Option<usize> {
    if target > 0x7f || start >= end {
        return None;
    }
    let probe_start = end.saturating_sub(16).max(start);
    for index in (probe_start..end).rev() {
        if unit_at(bytes, index) == target {
            return Some(index);
        }
    }
    if probe_start == start {
        return None;
    }
    let low = target as u8;
    let base = start * 2;
    let mut limit = probe_start * 2;
    while limit > base {
        let relative = memrchr(low, &bytes[base..limit])?;
        let position = base + relative;
        if position % 2 == 0 && bytes[position + 1] == 0 {
            return Some(position / 2);
        }
        if position == base {
            return None;
        }
        limit = position;
    }
    None
}

fn activity_tail_lines(text: &str, max_lines: usize, rewrite_cr: bool) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut kept: Vec<&str> = Vec::new();
    let mut end = text.len();
    loop {
        let newline = if end == 0 { None } else { memrchr(b'\n', &bytes[..end]) };
        let start = newline.map_or(0, |position| position + 1);
        let mut line_end = end;
        if end < text.len() && line_end > start && bytes[line_end - 1] == b'\r' {
            line_end -= 1;
        }
        let mut line = &text[start..line_end];
        if rewrite_cr {
            let cut = memrchr(b'\r', line.as_bytes()).map_or(0, |position| position + 1);
            line = &line[cut..];
        }
        let trimmed = trim_end_js(line);
        if !trimmed.is_empty() {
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

/// Event text for `task.output`: split on `\r?\n`, trim trailing whitespace,
/// drop empty rows, and retain only the last `max_lines` rows.
pub fn activity_output_lines(text: &str, max_lines: usize) -> Vec<String> {
    activity_tail_lines(text, max_lines, false)
}

/// Output-file tail for a background job: split on `\r?\n`, let a carriage
/// return rewrite its physical line (keep the last form), trim trailing
/// whitespace, drop empty rows, and retain only the last `max_lines` rows.
pub fn activity_file_tail_lines(text: &str, max_lines: usize) -> Vec<String> {
    activity_tail_lines(text, max_lines, true)
}

fn activity_tail_lines_utf16(
    bytes: &[u8],
    max_lines: usize,
    rewrite_cr: bool,
) -> Result<Vec<Vec<u8>>, ()> {
    if bytes.len() % 2 != 0 {
        return Err(());
    }
    let units = bytes.len() / 2;
    let mut kept: Vec<(usize, usize)> = Vec::new();
    let mut end = units;
    loop {
        let start = rfind_ascii_unit(bytes, 0, end, 0x000a).map_or(0, |position| position + 1);
        let mut line_end = end;
        if end < units && line_end > start && unit_at(bytes, line_end - 1) == 0x000d {
            line_end -= 1;
        }
        let mut line_start = start;
        if rewrite_cr {
            if let Some(position) = rfind_ascii_unit(bytes, start, line_end, 0x000d) {
                line_start = position + 1;
            }
        }
        while line_end > line_start && is_js_whitespace_unit(unit_at(bytes, line_end - 1)) {
            line_end -= 1;
        }
        if line_end > line_start {
            if max_lines > 0 && kept.len() == max_lines {
                break;
            }
            kept.push((line_start, line_end));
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

pub fn activity_output_lines_utf16(bytes: &[u8], max_lines: usize) -> Result<Vec<Vec<u8>>, ()> {
    activity_tail_lines_utf16(bytes, max_lines, false)
}

pub fn activity_file_tail_lines_utf16(
    bytes: &[u8],
    max_lines: usize,
) -> Result<Vec<Vec<u8>>, ()> {
    activity_tail_lines_utf16(bytes, max_lines, true)
}

fn cap_line_js(line: &str, max_chars: usize) -> String {
    if line.is_ascii() {
        if line.len() <= max_chars {
            return line.to_string();
        }
        let mut out = String::with_capacity(max_chars + 3);
        out.push_str(&line[..max_chars]);
        out.push('…');
        return out;
    }
    let mut consumed = 0usize;
    for (index, ch) in line.char_indices() {
        let step = ch.len_utf16();
        if consumed + step > max_chars {
            let mut out = String::with_capacity(index + 3);
            out.push_str(&line[..index]);
            out.push('…');
            return out;
        }
        consumed += step;
        if consumed == max_chars {
            let end = index + ch.len_utf8();
            if end == line.len() {
                return line.to_string();
            }
            let mut out = String::with_capacity(end + 3);
            out.push_str(&line[..end]);
            out.push('…');
            return out;
        }
    }
    line.to_string()
}

pub struct StreamSplit {
    pub has_newline: bool,
    pub first: String,
    pub total_middle: usize,
    pub middle: Vec<String>,
    pub rest: String,
}

/// Streaming append split: keep the first segment (capped), the last
/// `max_lines` middle segments (capped, empty rows preserved), and the
/// trailing partial segment. Counts every middle segment so the caller can
/// preserve a custom clock's read order.
pub fn activity_stream_split(text: &str, max_lines: usize, max_chars: usize) -> StreamSplit {
    let bytes = text.as_bytes();
    let Some(first_newline) = memchr(b'\n', bytes) else {
        return StreamSplit {
            has_newline: false,
            first: cap_line_js(text, max_chars),
            total_middle: 0,
            middle: Vec::new(),
            rest: String::new(),
        };
    };
    let last_newline = memrchr(b'\n', bytes).unwrap();
    let newline_count = memchr_iter(b'\n', bytes).count();
    let total_middle = newline_count - 1;
    let keep = total_middle.min(max_lines);
    let middle_start = first_newline + 1;
    let mut middle: Vec<&str> = Vec::with_capacity(keep);
    if keep > 0 {
        let mut end = last_newline;
        for _ in 0..keep {
            let previous = memrchr(b'\n', &bytes[middle_start..end]);
            let start = previous.map_or(middle_start, |position| middle_start + position + 1);
            middle.push(&text[start..end]);
            match previous {
                Some(position) => end = middle_start + position,
                None => break,
            }
        }
        middle.reverse();
    }
    StreamSplit {
        has_newline: true,
        first: cap_line_js(&text[..first_newline], max_chars),
        total_middle,
        middle: middle
            .into_iter()
            .map(|line| cap_line_js(line, max_chars))
            .collect(),
        rest: cap_line_js(&text[last_newline + 1..], max_chars),
    }
}

pub struct StreamSplitUtf16 {
    pub has_newline: bool,
    pub first: Vec<u8>,
    pub total_middle: usize,
    pub middle: Vec<Vec<u8>>,
    pub rest: Vec<u8>,
}

pub fn activity_stream_split_utf16(
    bytes: &[u8],
    max_lines: usize,
    max_chars: usize,
) -> Result<StreamSplitUtf16, ()> {
    if bytes.len() % 2 != 0 {
        return Err(());
    }
    let units = bytes.len() / 2;
    let mut first_newline: Option<usize> = None;
    let mut last_newline: Option<usize> = None;
    let mut newline_count = 0usize;
    for position in memchr_iter(0x000a, bytes) {
        if position % 2 != 0 || bytes[position + 1] != 0 {
            continue;
        }
        let index = position / 2;
        if first_newline.is_none() {
            first_newline = Some(index);
        }
        last_newline = Some(index);
        newline_count += 1;
    }
    let Some(first) = first_newline else {
        return Ok(StreamSplitUtf16 {
            has_newline: false,
            first: cap_line_utf16(bytes, 0, units, max_chars),
            total_middle: 0,
            middle: Vec::new(),
            rest: Vec::new(),
        });
    };
    let last = last_newline.unwrap();
    let total_middle = newline_count - 1;
    let keep = total_middle.min(max_lines);
    let middle_start = first + 1;
    let mut middle: Vec<(usize, usize)> = Vec::with_capacity(keep);
    if keep > 0 {
        let mut end = last;
        for _ in 0..keep {
            let start = rfind_ascii_unit(bytes, middle_start, end, 0x000a)
                .map_or(middle_start, |position| position + 1);
            middle.push((start, end));
            if start == middle_start {
                break;
            }
            end = start - 1;
        }
        middle.reverse();
    }
    Ok(StreamSplitUtf16 {
        has_newline: true,
        first: cap_line_utf16(bytes, 0, first, max_chars),
        total_middle,
        middle: middle
            .into_iter()
            .map(|(start, end)| cap_line_utf16(bytes, start, end, max_chars))
            .collect(),
        rest: cap_line_utf16(bytes, last + 1, units, max_chars),
    })
}

/// Settled subagent text: keep the last `max_events` newline segments, drop
/// JS-whitespace rows, and cap each kept row to `max_chars` UTF-16 units with
/// an ellipsis (never splitting a surrogate pair).
pub fn activity_commit_lines(text: &str, max_events: usize, max_chars: usize) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut segments: Vec<&str> = Vec::new();
    let mut end = text.len();
    loop {
        let newline = if end == 0 { None } else { memrchr(b'\n', &bytes[..end]) };
        let start = newline.map_or(0, |position| position + 1);
        segments.push(&text[start..end]);
        if max_events > 0 && segments.len() == max_events {
            break;
        }
        match newline {
            Some(position) => end = position,
            None => break,
        }
    }
    segments.reverse();
    let mut out = Vec::new();
    for line in segments {
        if trim_js(line).is_empty() {
            continue;
        }
        out.push(cap_line_js(line, max_chars));
    }
    out
}

fn cap_line_utf16(bytes: &[u8], start: usize, end: usize, max_chars: usize) -> Vec<u8> {
    let length = end - start;
    if length <= max_chars {
        return bytes[start * 2..end * 2].to_vec();
    }
    let mut keep = max_chars;
    if keep > 0 && keep < length {
        let previous = unit_at(bytes, start + keep - 1);
        let next = unit_at(bytes, start + keep);
        if (0xd800..=0xdbff).contains(&previous) && (0xdc00..=0xdfff).contains(&next) {
            keep -= 1;
        }
    }
    let mut out = Vec::with_capacity((keep + 1) * 2);
    out.extend_from_slice(&bytes[start * 2..(start + keep) * 2]);
    out.extend_from_slice(&0x2026u16.to_le_bytes());
    out
}

pub fn activity_commit_lines_utf16(
    bytes: &[u8],
    max_events: usize,
    max_chars: usize,
) -> Result<Vec<Vec<u8>>, ()> {
    if bytes.len() % 2 != 0 {
        return Err(());
    }
    let units = bytes.len() / 2;
    let mut segments: Vec<(usize, usize)> = Vec::new();
    let mut end = units;
    loop {
        let start = rfind_ascii_unit(bytes, 0, end, 0x000a).map_or(0, |position| position + 1);
        segments.push((start, end));
        if max_events > 0 && segments.len() == max_events {
            break;
        }
        if start == 0 {
            break;
        }
        end = start - 1;
    }
    segments.reverse();
    let mut out = Vec::new();
    for (start, end) in segments {
        let mut all_whitespace = true;
        for index in start..end {
            if !is_js_whitespace_unit(unit_at(bytes, index)) {
                all_whitespace = false;
                break;
            }
        }
        if all_whitespace {
            continue;
        }
        out.push(cap_line_utf16(bytes, start, end, max_chars));
    }
    Ok(out)
}

/// Last `max_lines` `\n`-delimited segments of `text`, preserving empty
/// segments and all line contents exactly (no trim or cap).
pub fn tail_split_lines(text: &str, max_lines: usize) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut kept: Vec<&str> = Vec::new();
    let mut end = text.len();
    loop {
        let newline = if end == 0 { None } else { memrchr(b'\n', &bytes[..end]) };
        let start = newline.map_or(0, |position| position + 1);
        kept.push(&text[start..end]);
        if max_lines > 0 && kept.len() == max_lines {
            break;
        }
        match newline {
            Some(position) => end = position,
            None => break,
        }
    }
    kept.reverse();
    kept.into_iter().map(str::to_string).collect()
}

/// UTF-16LE companion of [`tail_split_lines`]: scan code units backward for
/// the last `max_lines` newline-delimited segments without UTF-8 conversion.
pub fn tail_split_lines_utf16(bytes: &[u8], max_lines: usize) -> Result<Vec<(usize, usize)>, ()> {
    if bytes.len() % 2 != 0 {
        return Err(());
    }
    let count = bytes.len() / 2;
    let mut kept = Vec::new();
    let mut end = count;
    loop {
        let start = rfind_ascii_unit(bytes, 0, end, 0x000a).map_or(0, |position| position + 1);
        kept.push((start * 2, end * 2));
        if max_lines > 0 && kept.len() == max_lines {
            break;
        }
        if start == 0 {
            break;
        }
        end = start - 1;
    }
    kept.reverse();
    Ok(kept)
}

pub(crate) fn is_js_whitespace_unit(unit: u16) -> bool {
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

fn collapsed_utf16(bytes: &[u8], limit: Option<f64>) -> Vec<u16> {
    let units = bytes.len() / 2;
    let read = |index: usize| u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]]);
    let mut out = Vec::with_capacity(units.min(256));
    let mut count = 0usize;
    let mut pending_space = false;
    let mut index = 0usize;
    while index < units {
        let unit = read(index);
        if is_js_whitespace_unit(unit) {
            pending_space = true;
            index += 1;
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(0x20);
            count += 1;
            if limit.is_some_and(|limit| count as f64 > limit) {
                return out;
            }
        }
        pending_space = false;
        if (0xd800..=0xdbff).contains(&unit) && index + 1 < units {
            let next = read(index + 1);
            if (0xdc00..=0xdfff).contains(&next) {
                out.push(unit);
                out.push(next);
                count += 2;
                index += 2;
                if limit.is_some_and(|limit| count as f64 > limit) {
                    return out;
                }
                continue;
            }
        }
        out.push(unit);
        count += 1;
        index += 1;
        if limit.is_some_and(|limit| count as f64 > limit) {
            return out;
        }
    }
    out
}

/// Prefix of the collapsed/trimmed whitespace preview, stopping as soon as
/// the accumulated UTF-16 length exceeds `limit` units. Input and output are
/// UTF-16LE code units so CJK text skips UTF-8 encode/decode.
pub fn preview_flat_prefix_utf16(bytes: &[u8], limit: f64) -> Vec<u16> {
    let limit = if limit.is_finite() && limit >= 0.0 { Some(limit) } else { None };
    collapsed_utf16(bytes, limit)
}

/// Collapsed/trimmed preview already clipped to `limit` UTF-16 units, with
/// an ellipsis when the cleaned text was longer. Mirrors `copyPreview`.
pub fn preview_flat_capped_utf16(bytes: &[u8], limit: f64) -> Result<Vec<u16>, ()> {
    if !limit.is_finite() || limit < 0.0 {
        return Err(());
    }
    let mut out = collapsed_utf16(bytes, Some(limit));
    if (out.len() as f64) > limit {
        out.truncate(limit.trunc() as usize);
        out.push(0x2026);
    }
    Ok(out)
}

fn preview_indented_finish(trimmed: &str, limit: f64) -> Result<Vec<u8>, ()> {
    if trimmed.is_empty() {
        return Ok("\u{a0}".as_bytes().to_vec());
    }
    let units = if trimmed.is_ascii() {
        trimmed.len()
    } else {
        trimmed.encode_utf16().count()
    };
    if (units as f64) <= limit {
        return Ok(trimmed.as_bytes().to_vec());
    }
    let max_units = limit as usize;
    let mut end_byte = 0usize;
    let mut count = 0usize;
    for (index, ch) in trimmed.char_indices() {
        let step = ch.len_utf16();
        if count + step > max_units {
            if step == 2 && count < max_units {
                return Err(());
            }
            break;
        }
        count += step;
        end_byte = index + ch.len_utf8();
    }
    let mut out = Vec::with_capacity(end_byte + 3);
    out.extend_from_slice(&trimmed.as_bytes()[..end_byte]);
    out.extend_from_slice("…".as_bytes());
    Ok(out)
}

/// One indented report row over UTF-8: collapse CR/LF runs to a space, trim
/// trailing JS whitespace, keep leading indentation and cap to `limit`
/// UTF-16 code units with an ellipsis. An empty row becomes NBSP.
pub fn preview_indented_utf8(text: &str, limit: f64) -> Result<Vec<u8>, ()> {
    if !limit.is_finite() || limit < 0.0 {
        return Err(());
    }
    let bytes = text.as_bytes();
    if bytes.iter().any(|byte| *byte == b'\r' || *byte == b'\n') {
        let mut collapsed = String::with_capacity(text.len());
        let mut index = 0usize;
        let mut chunk_start = 0usize;
        while index < bytes.len() {
            if bytes[index] == b'\r' || bytes[index] == b'\n' {
                collapsed.push_str(&text[chunk_start..index]);
                while index < bytes.len() && (bytes[index] == b'\r' || bytes[index] == b'\n') {
                    index += 1;
                }
                collapsed.push(' ');
                chunk_start = index;
            } else {
                index += 1;
            }
        }
        collapsed.push_str(&text[chunk_start..]);
        let trimmed = collapsed.trim_end_matches(is_js_whitespace);
        preview_indented_finish(trimmed, limit)
    } else {
        let trimmed = text.trim_end_matches(is_js_whitespace);
        preview_indented_finish(trimmed, limit)
    }
}

/// UTF-16LE companion of [`preview_indented_utf8`]: avoids UTF-8 encoding and
/// decoding for large non-ASCII report rows while preserving the same
/// CR/LF collapse, trailing JS-whitespace trim, surrogate-safe cap, and NBSP
/// for an empty row.
pub fn preview_indented_utf16(bytes: &[u8], limit: f64) -> Result<Vec<u8>, ()> {
    if !limit.is_finite() || limit < 0.0 || bytes.len() % 2 != 0 {
        return Err(());
    }
    let count = bytes.len() / 2;
    let mut end = count;
    while end > 0 && is_js_whitespace_unit(unit_at(bytes, end - 1)) {
        end -= 1;
    }
    if end == 0 {
        return Ok(vec![0xa0, 0x00]);
    }
    let trimmed_bytes = &bytes[..end * 2];
    if memchr(b'\n', trimmed_bytes).is_none() && memchr(b'\r', trimmed_bytes).is_none() {
        if (end as f64) <= limit {
            return Ok(trimmed_bytes.to_vec());
        }
        let max_units = limit as usize;
        if max_units > 0 && max_units < end {
            let previous = unit_at(bytes, max_units - 1);
            let next = unit_at(bytes, max_units);
            if (0xd800..=0xdbff).contains(&previous) && (0xdc00..=0xdfff).contains(&next) {
                return Err(());
            }
        }
        let keep = max_units.min(end);
        let mut out = Vec::with_capacity((keep + 1) * 2);
        out.extend_from_slice(&trimmed_bytes[..keep * 2]);
        out.extend_from_slice(&0x2026u16.to_le_bytes());
        return Ok(out);
    }
    let mut units: Vec<u16> = Vec::with_capacity(end);
    let mut index = 0usize;
    while index < end {
        let unit = unit_at(bytes, index);
        if unit == 0x0a || unit == 0x0d {
            index += 1;
            while index < end {
                let next = unit_at(bytes, index);
                if next == 0x0a || next == 0x0d {
                    index += 1;
                } else {
                    break;
                }
            }
            units.push(0x20);
        } else {
            units.push(unit);
            index += 1;
        }
    }
    if (units.len() as f64) <= limit {
        let mut out = Vec::with_capacity(units.len() * 2);
        for unit in units {
            out.extend_from_slice(&unit.to_le_bytes());
        }
        return Ok(out);
    }
    let max_units = limit as usize;
    if max_units > 0 && max_units < units.len() {
        let previous = units[max_units - 1];
        let next = units[max_units];
        if (0xd800..=0xdbff).contains(&previous) && (0xdc00..=0xdfff).contains(&next) {
            return Err(());
        }
    }
    let keep = max_units.min(units.len());
    let mut out = Vec::with_capacity((keep + 1) * 2);
    for unit in &units[..keep] {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out.extend_from_slice(&0x2026u16.to_le_bytes());
    Ok(out)
}

fn is_dense_script(code_point: u32) -> bool {
    matches!(
        code_point,
        0x1100..=0x11ff
            | 0x2e80..=0x303f
            | 0x3040..=0x33ff
            | 0x3400..=0x4dbf
            | 0x4e00..=0x9fff
            | 0xa000..=0xa4cf
            | 0xa960..=0xa97f
            | 0xac00..=0xd7af
            | 0xd7b0..=0xd7ff
            | 0xf900..=0xfaff
            | 0xfe30..=0xfe4f
            | 0xfe50..=0xfe6f
            | 0xff00..=0xff60
            | 0xff61..=0xffdc
            | 0xffe0..=0xffe6
            | 0x1f200..=0x1f2ff
            | 0x20000..=0x3fffd
    )
}

pub(crate) fn unit_at(bytes: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]])
}

/// Script-weighted token estimate for model-visible text, scanned as UTF-16
/// code units so CJK text needs no UTF-8 encode/decode round trip.
pub fn estimate_tokens_fraction_utf16(bytes: &[u8]) -> f64 {
    let units = bytes.len() / 2;
    if units == 0 {
        return 0.0;
    }
    let mut ascii = 0usize;
    let mut dense = 0usize;
    let mut other = 0usize;
    let mut index = 0usize;
    while index < units {
        let unit = unit_at(bytes, index);
        if unit < 0x80 {
            ascii += 1;
            index += 1;
            continue;
        }
        if (0x3041..=0x30fc).contains(&unit) || (0x4e00..=0x9fff).contains(&unit) {
            dense += 1;
            index += 1;
            continue;
        }
        let code_point = if (0xd800..=0xdbff).contains(&unit) && index + 1 < units {
            let next = unit_at(bytes, index + 1);
            if (0xdc00..=0xdfff).contains(&next) {
                index += 2;
                ((unit as u32 - 0xd800) << 10) + (next as u32 - 0xdc00) + 0x10000
            } else {
                index += 1;
                unit as u32
            }
        } else {
            index += 1;
            unit as u32
        };
        if is_dense_script(code_point) {
            dense += 1;
        } else {
            other += 1;
        }
    }
    ascii as f64 / 4.0 + dense as f64 / 1.4 + other as f64 / 2.0
}

fn parse_semver(text: &str) -> Option<(u64, u64, u64, Vec<String>)> {
    let (without_build, _build) = match text.split_once('+') {
        Some((left, right)) => (left, right),
        None => (text, ""),
    };
    let (core, prerelease) = match without_build.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (without_build, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    let pre = match prerelease {
        None => Vec::new(),
        Some(text) => {
            if text.is_empty() {
                return None;
            }
            let identifiers: Vec<String> = text.split('.').map(str::to_string).collect();
            if identifiers.iter().any(|id| id.is_empty()) {
                return None;
            }
            identifiers
        }
    };
    Some((major, minor, patch, pre))
}

fn compare_prerelease(left: &[String], right: &[String]) -> i32 {
    if left.is_empty() && right.is_empty() {
        return 0;
    }
    if left.is_empty() {
        return 1;
    }
    if right.is_empty() {
        return -1;
    }
    for index in 0..left.len().min(right.len()) {
        let a = &left[index];
        let b = &right[index];
        let a_numeric = a.chars().all(|ch| ch.is_ascii_digit());
        let b_numeric = b.chars().all(|ch| ch.is_ascii_digit());
        if a_numeric && b_numeric {
            if a.len() != b.len() {
                return if a.len() < b.len() { -1 } else { 1 };
            }
            if a != b {
                return if a < b { -1 } else { 1 };
            }
        } else if a_numeric != b_numeric {
            return if a_numeric { -1 } else { 1 };
        } else if a != b {
            return if a < b { -1 } else { 1 };
        }
    }
    if left.len() == right.len() {
        0
    } else if left.len() < right.len() {
        -1
    } else {
        1
    }
}

/// Compare two semver strings; returns 2 when either is not a plain semver.
pub fn semver_compare(left: &str, right: &str) -> i32 {
    let Some((a_major, a_minor, a_patch, a_pre)) = parse_semver(left) else { return 2 };
    let Some((b_major, b_minor, b_patch, b_pre)) = parse_semver(right) else { return 2 };
    if a_major != b_major {
        return if a_major > b_major { 1 } else { -1 };
    }
    if a_minor != b_minor {
        return if a_minor > b_minor { 1 } else { -1 };
    }
    if a_patch != b_patch {
        return if a_patch > b_patch { 1 } else { -1 };
    }
    compare_prerelease(&a_pre, &b_pre)
}
