use crate::kernels::{find_ascii_unit, is_js_whitespace_unit, unit_at};
use crate::is_js_whitespace;

const REPORT_MARKER: &str = "The report follows:";
const AGENT_ID: &str = "agentId: ";
const NARRATION_ARROW: u16 = 0x23f5;
const NARRATION_MAX_UNITS: usize = 120;

pub enum NarrationPrefix {
    None,
    Text(Vec<u16>),
    Fallback,
}

/// Extract the leading `⏵` narration from a bounded first-line prefix.
/// Returns `Fallback` when the prefix ended before enough visible units were
/// seen, so the caller can inspect the rest of the line.
pub fn narration_prefix_utf16(
    bytes: &[u8],
    full_line: bool,
) -> Result<NarrationPrefix, ()> {
    if bytes.len() % 2 != 0 {
        return Err(());
    }
    let units = bytes.len() / 2;
    let mut start = 0usize;
    while start < units && is_js_whitespace_unit(unit_at(bytes, start)) {
        start += 1;
    }
    if start == units {
        return Ok(if full_line {
            NarrationPrefix::None
        } else {
            NarrationPrefix::Fallback
        });
    }
    if unit_at(bytes, start) != NARRATION_ARROW {
        return Ok(NarrationPrefix::None);
    }
    let mut flat: Vec<u16> = Vec::with_capacity(NARRATION_MAX_UNITS + 1);
    let mut index = start;
    while index < units {
        let unit = unit_at(bytes, index);
        index += 1;
        if unit <= 0x001f || unit == 0x007f {
            continue;
        }
        flat.push(unit);
        if flat.len() > NARRATION_MAX_UNITS {
            let previous = flat[NARRATION_MAX_UNITS - 1];
            let next = flat[NARRATION_MAX_UNITS];
            if (0xd800..=0xdbff).contains(&previous) && (0xdc00..=0xdfff).contains(&next) {
                return Ok(NarrationPrefix::Fallback);
            }
            flat.truncate(NARRATION_MAX_UNITS);
            flat.push(0x2026);
            return Ok(NarrationPrefix::Text(flat));
        }
    }
    if full_line {
        Ok(NarrationPrefix::Text(flat))
    } else {
        Ok(NarrationPrefix::Fallback)
    }
}

fn field_number(usage: &str, needle: &str) -> Option<f64> {
    let bytes = usage.as_bytes();
    let mut search = 0usize;
    while let Some(relative) = usage[search..].find(needle) {
        let colon_end = search + relative + needle.len();
        let mut cursor = colon_end;
        while cursor < usage.len() {
            let ch = usage[cursor..].chars().next()?;
            if !is_js_whitespace(ch) {
                break;
            }
            cursor += ch.len_utf8();
        }
        let digits_start = cursor;
        while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
            cursor += 1;
        }
        if cursor > digits_start {
            let value = usage[digits_start..cursor].parse::<f64>().ok()?;
            return if value.is_finite() { Some(value) } else { None };
        }
        search = colon_end;
    }
    None
}

fn usage_of(text: &str) -> (Option<f64>, Option<f64>, Option<f64>) {
    let Some(open) = text.find("<usage>") else {
        return (None, None, None);
    };
    let content_start = open + "<usage>".len();
    let Some(close) = text[content_start..].find("</usage>") else {
        return (None, None, None);
    };
    let usage = &text[content_start..content_start + close];
    let total = field_number(usage, "subagent_tokens:")
        .or_else(|| field_number(usage, "total_tokens:"));
    let tool_uses = field_number(usage, "tool_uses:");
    let duration_ms = field_number(usage, "duration_ms:");
    (total, tool_uses, duration_ms)
}

fn report_ranges(body: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut cursor = 0usize;
    while let Some(relative) = body[cursor..].find("<usage>") {
        let start = cursor + relative;
        let content_start = start + "<usage>".len();
        let Some(close_relative) = body[content_start..].find("</usage>") else { break };
        let end = content_start + close_relative + "</usage>".len();
        ranges.push((start, end));
        cursor = end;
    }
    ranges
}

fn append_trimmed(
    out: &mut Vec<u8>,
    started: &mut bool,
    last_non_whitespace: &mut usize,
    text: &str,
) {
    if text.is_empty() {
        return;
    }
    let piece = if *started {
        text
    } else {
        let trimmed = text.trim_start_matches(is_js_whitespace);
        if trimmed.is_empty() {
            return;
        }
        *started = true;
        trimmed
    };
    let end_trimmed = piece.trim_end_matches(is_js_whitespace);
    out.extend_from_slice(piece.as_bytes());
    if !end_trimmed.is_empty() {
        *last_non_whitespace = out.len() - (piece.len() - end_trimmed.len());
    }
}

fn write_report(text: &str, out: &mut Vec<u8>) {
    let prefix = out.len();
    let body = match text.find(REPORT_MARKER) {
        Some(marker) => &text[marker + REPORT_MARKER.len()..],
        None => text,
    };
    let body = match body.find(AGENT_ID) {
        Some(position) => {
            let start = if position > 0 && body.as_bytes()[position - 1] == b'\n' {
                position - 1
            } else {
                position
            };
            &body[..start]
        }
        None => body,
    };
    let ranges = report_ranges(body);
    let mut started = false;
    let mut last_non_whitespace = prefix;
    let mut line_start = true;
    let mut pending_space = false;
    let mut segment_start = 0usize;
    let mut range_index = 0usize;
    while segment_start <= body.len() {
        let segment_end = if range_index < ranges.len() {
            ranges[range_index].0
        } else {
            body.len()
        };
        let segment = &body[segment_start..segment_end];
        let bytes = segment.as_bytes();
        let mut position = 0usize;
        while position < bytes.len() {
            if line_start {
                if pending_space {
                    let byte = bytes[position];
                    if byte == b' ' {
                        pending_space = false;
                        line_start = false;
                        position += 1;
                        continue;
                    }
                    pending_space = false;
                    line_start = false;
                    append_trimmed(out, &mut started, &mut last_non_whitespace, " ");
                    if byte == b'\n' {
                        append_trimmed(out, &mut started, &mut last_non_whitespace, "\n");
                        position += 1;
                        line_start = true;
                        continue;
                    }
                } else if bytes[position] == b' ' {
                    pending_space = true;
                    position += 1;
                    continue;
                } else if bytes[position] == b'\n' {
                    append_trimmed(out, &mut started, &mut last_non_whitespace, "\n");
                    position += 1;
                    continue;
                } else {
                    line_start = false;
                }
            }
            if let Some(relative) = segment[position..].find('\n') {
                let line_end = position + relative;
                append_trimmed(
                    out,
                    &mut started,
                    &mut last_non_whitespace,
                    &segment[position..line_end],
                );
                append_trimmed(out, &mut started, &mut last_non_whitespace, "\n");
                position = line_end + 1;
                line_start = true;
                pending_space = false;
            } else {
                append_trimmed(
                    out,
                    &mut started,
                    &mut last_non_whitespace,
                    &segment[position..],
                );
                position = bytes.len();
            }
        }
        if range_index >= ranges.len() {
            break;
        }
        segment_start = ranges[range_index].1;
        range_index += 1;
    }
    out.truncate(last_non_whitespace);
}

pub fn parse_hand_back(text: &str) -> Vec<u8> {
    let (total, tool_uses, duration_ms) = usage_of(text);
    let mut out = Vec::with_capacity(28 + text.len());
    out.resize(28, 0);
    write_report(text, &mut out);
    let values = [total, tool_uses, duration_ms];
    for (index, value) in values.iter().enumerate() {
        out[index * 8..index * 8 + 8].copy_from_slice(&value.unwrap_or(f64::NAN).to_le_bytes());
    }
    let summary_length = out.len() - 28;
    out[24..28].copy_from_slice(&(summary_length as u32).to_le_bytes());
    out
}

fn find_ascii_pattern_units(
    bytes: &[u8],
    start: usize,
    end: usize,
    pattern: &str,
) -> Option<usize> {
    let pattern = pattern.as_bytes();
    if pattern.is_empty() || end.saturating_sub(start) < pattern.len() {
        return None;
    }
    let last_start = end - pattern.len();
    let mut cursor = start;
    while cursor <= last_start {
        let position = find_ascii_unit(bytes, cursor, last_start + 1, pattern[0] as u16)?;
        if pattern[1..]
            .iter()
            .enumerate()
            .all(|(offset, byte)| unit_at(bytes, position + offset + 1) == *byte as u16)
        {
            return Some(position);
        }
        cursor = position + 1;
    }
    None
}

fn field_number_utf16(
    bytes: &[u8],
    start: usize,
    end: usize,
    needle: &str,
) -> Option<f64> {
    let mut search = start;
    while let Some(relative) = find_ascii_pattern_units(bytes, search, end, needle) {
        let colon_end = relative + needle.len();
        let mut cursor = colon_end;
        while cursor < end && is_js_whitespace_unit(unit_at(bytes, cursor)) {
            cursor += 1;
        }
        let digits_start = cursor;
        let mut digits = Vec::new();
        while cursor < end && matches!(unit_at(bytes, cursor), 0x30..=0x39) {
            digits.push(unit_at(bytes, cursor) as u8);
            cursor += 1;
        }
        if cursor > digits_start {
            let text = std::str::from_utf8(&digits).ok()?;
            let value = text.parse::<f64>().ok()?;
            return if value.is_finite() { Some(value) } else { None };
        }
        search = colon_end;
    }
    None
}

fn usage_of_utf16(bytes: &[u8], units: usize) -> (Option<f64>, Option<f64>, Option<f64>) {
    let Some(open) = find_ascii_pattern_units(bytes, 0, units, "<usage>") else {
        return (None, None, None);
    };
    let content_start = open + "<usage>".len();
    let Some(close) = find_ascii_pattern_units(bytes, content_start, units, "</usage>") else {
        return (None, None, None);
    };
    let total = field_number_utf16(bytes, content_start, close, "subagent_tokens:")
        .or_else(|| field_number_utf16(bytes, content_start, close, "total_tokens:"));
    let tool_uses = field_number_utf16(bytes, content_start, close, "tool_uses:");
    let duration_ms = field_number_utf16(bytes, content_start, close, "duration_ms:");
    (total, tool_uses, duration_ms)
}

fn report_ranges_utf16(
    bytes: &[u8],
    start: usize,
    end: usize,
) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut cursor = start;
    while let Some(open) = find_ascii_pattern_units(bytes, cursor, end, "<usage>") {
        let content_start = open + "<usage>".len();
        let Some(close) = find_ascii_pattern_units(bytes, content_start, end, "</usage>") else {
            break;
        };
        let range_end = close + "</usage>".len();
        ranges.push((open, range_end));
        cursor = range_end;
    }
    ranges
}

fn append_trimmed_utf16(
    bytes: &[u8],
    start: usize,
    end: usize,
    out: &mut Vec<u8>,
    started: &mut bool,
    last_non_whitespace: &mut usize,
) {
    if end <= start {
        return;
    }
    let mut start = start;
    if !*started {
        while start < end && is_js_whitespace_unit(unit_at(bytes, start)) {
            start += 1;
        }
        if start == end {
            return;
        }
        *started = true;
    }
    let mut trimmed_end = end;
    while trimmed_end > start && is_js_whitespace_unit(unit_at(bytes, trimmed_end - 1)) {
        trimmed_end -= 1;
    }
    out.extend_from_slice(&bytes[start * 2..end * 2]);
    if trimmed_end > start {
        *last_non_whitespace = out.len() - (end - trimmed_end) * 2;
    }
}

fn append_separator_utf16(
    unit: u16,
    out: &mut Vec<u8>,
    started: bool,
) {
    if started {
        out.extend_from_slice(&unit.to_le_bytes());
    }
}

fn write_report_utf16(bytes: &[u8], out: &mut Vec<u8>) {
    let units = bytes.len() / 2;
    let prefix = out.len();
    let body_start = match find_ascii_pattern_units(bytes, 0, units, REPORT_MARKER) {
        Some(marker) => marker + REPORT_MARKER.len(),
        None => 0,
    };
    let mut body_end = units;
    if let Some(position) = find_ascii_pattern_units(bytes, body_start, units, AGENT_ID) {
        body_end = if position > body_start && unit_at(bytes, position - 1) == 0x000a {
            position - 1
        } else {
            position
        };
    }
    let ranges = report_ranges_utf16(bytes, body_start, body_end);
    let mut started = false;
    let mut last_non_whitespace = prefix;
    let mut line_start = true;
    let mut pending_space = false;
    let mut segment_start = body_start;
    let mut range_index = 0usize;
    while segment_start <= body_end {
        let segment_end = if range_index < ranges.len() {
            ranges[range_index].0
        } else {
            body_end
        };
        let mut position = segment_start;
        while position < segment_end {
            if line_start {
                if pending_space {
                    if unit_at(bytes, position) == 0x0020 {
                        pending_space = false;
                        line_start = false;
                        position += 1;
                        continue;
                    }
                    pending_space = false;
                    line_start = false;
                    append_separator_utf16(0x0020, out, started);
                    if unit_at(bytes, position) == 0x000a {
                        append_separator_utf16(0x000a, out, started);
                        position += 1;
                        line_start = true;
                        continue;
                    }
                } else if unit_at(bytes, position) == 0x0020 {
                    pending_space = true;
                    position += 1;
                    continue;
                } else if unit_at(bytes, position) == 0x000a {
                    append_separator_utf16(0x000a, out, started);
                    position += 1;
                    continue;
                } else {
                    line_start = false;
                }
            }
            match find_ascii_unit(bytes, position, segment_end, 0x000a) {
                Some(line_end) => {
                    append_trimmed_utf16(
                        bytes,
                        position,
                        line_end,
                        out,
                        &mut started,
                        &mut last_non_whitespace,
                    );
                    append_separator_utf16(0x000a, out, started);
                    position = line_end + 1;
                    line_start = true;
                    pending_space = false;
                }
                None => {
                    append_trimmed_utf16(
                        bytes,
                        position,
                        segment_end,
                        out,
                        &mut started,
                        &mut last_non_whitespace,
                    );
                    position = segment_end;
                }
            }
        }
        if range_index >= ranges.len() {
            break;
        }
        segment_start = ranges[range_index].1;
        range_index += 1;
    }
    out.truncate(last_non_whitespace);
}

pub fn parse_hand_back_utf16(bytes: &[u8]) -> Result<Vec<u8>, ()> {
    if bytes.len() % 2 != 0 {
        return Err(());
    }
    let units = bytes.len() / 2;
    let (total, tool_uses, duration_ms) = usage_of_utf16(bytes, units);
    let mut out = Vec::with_capacity(28 + bytes.len());
    out.resize(28, 0);
    write_report_utf16(bytes, &mut out);
    let values = [total, tool_uses, duration_ms];
    for (index, value) in values.iter().enumerate() {
        out[index * 8..index * 8 + 8].copy_from_slice(&value.unwrap_or(f64::NAN).to_le_bytes());
    }
    let summary_length = out.len() - 28;
    out[24..28].copy_from_slice(&(summary_length as u32).to_le_bytes());
    Ok(out)
}
