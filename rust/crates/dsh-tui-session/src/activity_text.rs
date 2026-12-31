use memchr::memchr;
use unicode_segmentation::UnicodeSegmentation;

use crate::is_js_whitespace;

fn is_zero_width(cp: u32) -> bool {
    matches!(
        cp,
        0x0300..=0x036f
            | 0x1ab0..=0x1aff
            | 0x1dc0..=0x1dff
            | 0x200b..=0x200d
            | 0x20d0..=0x20ff
            | 0xfe00..=0xfe0f
            | 0xfe20..=0xfe2f
            | 0xfeff
            | 0xe0100..=0xe01ef
    )
}

fn is_wide(cp: u32) -> bool {
    matches!(
        cp,
        0x1100..=0x115f
            | 0x231a..=0x231b
            | 0x23e9..=0x23f3
            | 0x23f8..=0x23fa
            | 0x25fd..=0x25fe
            | 0x2600..=0x26ff
            | 0x2700..=0x27bf
            | 0x2e80..=0xa4cf
            | 0xac00..=0xd7a3
            | 0xf900..=0xfaff
            | 0xfe30..=0xfe4f
            | 0xff00..=0xff60
            | 0xffe0..=0xffe6
            | 0x1f000..=0x1faff
            | 0x20000..=0x3fffd
    ) && cp != 0x2713
        && cp != 0x2717
}

fn grapheme_width(grapheme: &str) -> usize {
    let Some(first) = grapheme.chars().next() else { return 0 };
    let first_cp = first as u32;
    if grapheme.contains('\u{200d}') {
        return 2;
    }
    if grapheme.contains('\u{fe0f}') {
        return 2;
    }
    if grapheme.contains('\u{fe0e}') {
        return if first_cp >= 0x2e80 && is_wide(first_cp) { 2 } else { 1 };
    }
    if is_zero_width(first_cp) {
        return 0;
    }
    if is_wide(first_cp) { 2 } else { 1 }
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

fn match_osc_units(units: &[u16], start: usize) -> Option<usize> {
    if units.get(start) != Some(&0x1b) || units.get(start + 1) != Some(&0x5d) {
        return None;
    }
    // status.js OSC regex: `/ESC][^BEL]*(?:BEL|ESC\\)/` is greedy over the
    // body, so a later BEL wins; without BEL the last ESC\\ wins.
    let body = &units[start + 2..];
    if let Some(position) = body.iter().position(|unit| *unit == 0x07) {
        return Some(start + 2 + position + 1);
    }
    let mut search_end = body.len();
    while let Some(position) = body[..search_end].iter().rposition(|unit| *unit == 0x1b) {
        if body.get(position + 1) == Some(&0x5c) {
            return Some(start + 2 + position + 2);
        }
        search_end = position;
    }
    None
}

fn match_csi_units(units: &[u16], start: usize) -> Option<usize> {
    if units.get(start) != Some(&0x1b) || units.get(start + 1) != Some(&0x5b) {
        return None;
    }
    let mut index = start + 2;
    while index < units.len() && (0x30..=0x3f).contains(&units[index]) {
        index += 1;
    }
    while index < units.len() && (0x20..=0x2f).contains(&units[index]) {
        index += 1;
    }
    if index < units.len() && (0x40..=0x7e).contains(&units[index]) {
        Some(index + 1)
    } else {
        None
    }
}

fn read_units(bytes: &[u8]) -> Vec<u16> {
    let count = bytes.len() / 2;
    let read = |index: usize| u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]]);
    let mut units = Vec::with_capacity(count);
    for index in 0..count {
        units.push(read(index));
    }
    units
}

fn sanitize_fragment_units(units: &mut Vec<u16>) {
    // First pass: OSC sequences (status.js applies its OSC regex before CSI).
    let mut write = 0usize;
    let mut index = 0usize;
    while index < units.len() {
        if let Some(end) = match_osc_units(&units, index) {
            index = end;
            continue;
        }
        units[write] = units[index];
        write += 1;
        index += 1;
    }
    units.truncate(write);
    // Second pass: CSI sequences, controls and whitespace collapse in place.
    write = 0;
    index = 0;
    let mut pending_space = false;
    while index < units.len() {
        if let Some(end) = match_csi_units(&units, index) {
            index = end;
            continue;
        }
        let unit = units[index];
        index += 1;
        if unit <= 0x1f || (0x7f..=0x9f).contains(&unit) || is_js_whitespace_unit(unit) {
            pending_space = true;
            continue;
        }
        if pending_space && write > 0 {
            units[write] = 0x20;
            write += 1;
        }
        pending_space = false;
        units[write] = unit;
        write += 1;
    }
    units.truncate(write);
}

pub fn sanitize_fragment_utf16(bytes: &[u8]) -> Vec<u16> {
    if memchr(0x1b, bytes).is_none() {
        let count = bytes.len() / 2;
        let mut out: Vec<u16> = Vec::with_capacity(count);
        let mut pending_space = false;
        for index in 0..count {
            let offset = index * 2;
            let unit = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
            if unit <= 0x1f || (0x7f..=0x9f).contains(&unit) || is_js_whitespace_unit(unit) {
                pending_space = true;
                continue;
            }
            if pending_space && !out.is_empty() {
                out.push(0x20);
            }
            pending_space = false;
            out.push(unit);
        }
        return out;
    }
    let mut units = read_units(bytes);
    sanitize_fragment_units(&mut units);
    units
}

/// True when `sanitize_fragment_utf16` returns the input unchanged.
pub fn fragment_is_clean_utf16(bytes: &[u8]) -> bool {
    if bytes.len() % 2 != 0 || memchr(0x1b, bytes).is_some() {
        return false;
    }
    let count = bytes.len() / 2;
    if count == 0 {
        return true;
    }
    let unit_at = |index: usize| -> u16 {
        let offset = index * 2;
        u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
    };
    if unit_at(0) == 0x20 || unit_at(count - 1) == 0x20 {
        return false;
    }
    let mut previous_space = false;
    for index in 0..count {
        let unit = unit_at(index);
        if unit == 0x20 {
            if previous_space {
                return false;
            }
            previous_space = true;
            continue;
        }
        if unit <= 0x1f || (0x7f..=0x9f).contains(&unit) || is_js_whitespace_unit(unit) {
            return false;
        }
        previous_space = false;
    }
    true
}

pub fn shorten(value: &str, limit: f64) -> Result<String, ()> {
    if !limit.is_finite() {
        return Err(());
    }
    if limit <= 0.0 {
        return Ok(String::new());
    }
    let deferred_virama = value.len() > 4096 && limit <= 4096.0;
    if !deferred_virama && value.contains('\u{094d}') {
        return Err(());
    }
    let budget = (limit - 1.0).max(0.0);
    let mut total_width = 0usize;
    let mut used = 0usize;
    let mut out = String::new();
    let mut stopped = false;
    let mut clipped = false;
    for segment in value.graphemes(true) {
        if deferred_virama && segment.contains('\u{094d}') {
            return Err(());
        }
        let width = grapheme_width(segment);
        if !stopped {
            if (used + width) as f64 > budget {
                stopped = true;
            } else {
                out.push_str(segment);
                used += width;
            }
        }
        total_width += width;
        if total_width as f64 > limit {
            clipped = true;
            break;
        }
    }
    if !clipped {
        return Ok(value.to_string());
    }
    out.push('…');
    Ok(out)
}

fn match_csi_units_at(bytes: &[u8], start: usize, count: usize) -> Option<usize> {
    let unit_at = |index: usize| -> u16 {
        let offset = index * 2;
        u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
    };
    if start + 1 >= count || unit_at(start) != 0x1b || unit_at(start + 1) != 0x5b {
        return None;
    }
    let mut index = start + 2;
    while index < count && (0x30..=0x3f).contains(&unit_at(index)) {
        index += 1;
    }
    while index < count && (0x20..=0x2f).contains(&unit_at(index)) {
        index += 1;
    }
    if index < count && (0x40..=0x7e).contains(&unit_at(index)) {
        Some(index + 1)
    } else {
        None
    }
}

pub fn sanitize_shorten_utf16(bytes: &[u8], limit: f64) -> Result<Vec<u16>, ()> {
    if bytes.len() % 2 != 0 || !limit.is_finite() {
        return Err(());
    }
    if limit <= 0.0 {
        return Ok(Vec::new());
    }
    // OSC matching can start inside text that otherwise looks like an
    // incomplete CSI; let the full two-pass sanitizer handle any ESC].
    let mut scan = 0usize;
    while let Some(relative) = memchr(0x1b, &bytes[scan..]) {
        let position = scan + relative;
        if position % 2 == 0
            && position + 3 < bytes.len()
            && bytes[position + 1] == 0
            && bytes[position + 2] == 0x5d
            && bytes[position + 3] == 0
        {
            return Err(());
        }
        scan = position + 1;
    }
    let count = bytes.len() / 2;
    let unit_at = |index: usize| -> u16 {
        let offset = index * 2;
        u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
    };
    let mut out: Vec<u16> = Vec::new();
    let mut pending_space = false;
    let mut next_check = 64usize;
    let mut index = 0usize;
    while index < count {
        let unit = unit_at(index);
        if unit == 0x1b {
            if let Some(end) = match_csi_units_at(bytes, index, count) {
                index = end;
                continue;
            }
        }
        index += 1;
        if unit <= 0x1f || (0x7f..=0x9f).contains(&unit) || is_js_whitespace_unit(unit) {
            pending_space = true;
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(0x20);
        }
        pending_space = false;
        out.push(unit);
        if out.len() >= next_check {
            if !matches!(out.last(), Some(0xd800..=0xdbff)) {
                if let Ok(text) = String::from_utf16(&out) {
                    let mut width = 0usize;
                    for segment in text.graphemes(true) {
                        width += grapheme_width(segment);
                    }
                    if width as f64 > limit + 8.0 {
                        let shortened = shorten(&text, limit)?;
                        return Ok(shortened.encode_utf16().collect());
                    }
                }
            }
            next_check = out.len().saturating_mul(2).max(out.len().saturating_add(64));
        }
    }
    let text = String::from_utf16(&out).map_err(|_| ())?;
    Ok(shorten(&text, limit)?.encode_utf16().collect())
}

pub fn cut_to_width(text: &str, max: f64) -> Result<String, ()> {
    if !max.is_finite() {
        return Err(());
    }
    if text.contains('\u{094d}') {
        return Err(());
    }
    if text.bytes().all(|byte| (0x20..=0x7e).contains(&byte)) {
        let mut cut = text.len();
        for (index, _) in text.char_indices() {
            if (index + 1) as f64 > max {
                cut = index;
                break;
            }
        }
        if cut == text.len() {
            return Ok(text.to_string());
        }
        let head = &text[..cut];
        let soft = head.rfind([' ', '\t', '，', '、', ';', '；', ',']);
        return Ok(match soft {
            Some(index) if index > 0 => head[..index].to_string(),
            _ => head.to_string(),
        });
    }
    let mut width = 0usize;
    let mut cut: Option<usize> = None;
    for (byte_index, segment) in text.grapheme_indices(true) {
        let segment_width = grapheme_width(segment);
        if (width + segment_width) as f64 > max {
            cut = Some(byte_index);
            break;
        }
        width += segment_width;
    }
    let Some(cut_byte) = cut else { return Ok(text.to_string()) };
    let head = &text[..cut_byte];
    let mut soft_byte = 0usize;
    let mut soft_unit = 0usize;
    let mut units = 0usize;
    for (byte_index, ch) in head.char_indices() {
        if matches!(ch, ' ' | '\t' | '，' | '、' | ';' | '；' | ',') {
            soft_byte = byte_index;
            soft_unit = units;
        }
        units += ch.len_utf16();
    }
    Ok(if soft_unit > 0 { head[..soft_byte].to_string() } else { head.to_string() })
}

pub fn estimate_tokens(text: &str) -> f64 {
    let mut compact_units = 0usize;
    let mut cjk = 0usize;
    for ch in text.chars() {
        if is_js_whitespace(ch) {
            continue;
        }
        compact_units += ch.len_utf16();
        let cp = ch as u32;
        if (0x3400..=0x9fff).contains(&cp) {
            cjk += 1;
        }
    }
    if compact_units == 0 {
        return 0.0;
    }
    (cjk as f64 * 1.5 + (compact_units - cjk) as f64 / 4.0).ceil().max(1.0)
}

const NARRATION_MAX_COLUMNS: f64 = 80.0;

fn unit_at(bytes: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]])
}

fn code_point_at(units: &[u16], index: usize) -> (u32, usize) {
    let unit = units[index];
    if (0xd800..=0xdbff).contains(&unit) && index + 1 < units.len() {
        let low = units[index + 1];
        if (0xdc00..=0xdfff).contains(&low) {
            let high = (unit - 0xd800) as u32;
            return (0x10000 + (high << 10) + (low - 0xdc00) as u32, 2);
        }
    }
    (unit as u32, 1)
}

fn previous_code_point(units: &[u16], index: usize) -> Option<u32> {
    if index == 0 {
        return None;
    }
    let last = units[index - 1];
    if (0xdc00..=0xdfff).contains(&last) && index >= 2 {
        let first = units[index - 2];
        if (0xd800..=0xdbff).contains(&first) {
            let high = (first - 0xd800) as u32;
            return Some(0x10000 + (high << 10) + (last - 0xdc00) as u32);
        }
    }
    Some(last as u32)
}

fn is_han(cp: u32) -> bool {
    matches!(
        cp,
        0x2E80..=0x2E99
            | 0x2E9B..=0x2EF3
            | 0x2F00..=0x2FD5
            | 0x3005
            | 0x3007
            | 0x3021..=0x3029
            | 0x3038..=0x303B
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xF900..=0xFA6D
            | 0xFA70..=0xFAD9
            | 0x16FE2..=0x16FE3
            | 0x16FF0..=0x16FF6
            | 0x20000..=0x2A6DF
            | 0x2A700..=0x2B81D
            | 0x2B820..=0x2CEAD
            | 0x2CEB0..=0x2EBE0
            | 0x2EBF0..=0x2EE5D
            | 0x2F800..=0x2FA1D
            | 0x30000..=0x3134A
            | 0x31350..=0x33479
    )
}

fn is_ascii_word(unit: u16) -> bool {
    (b'0' as u16..=b'9' as u16).contains(&unit)
        || (b'A' as u16..=b'Z' as u16).contains(&unit)
        || (b'a' as u16..=b'z' as u16).contains(&unit)
        || unit == b'_' as u16
}

fn starts_with_ascii(units: &[u16], index: usize, text: &str) -> bool {
    let bytes = text.as_bytes();
    if index + bytes.len() > units.len() {
        return false;
    }
    bytes.iter().enumerate().all(|(offset, byte)| units[index + offset] == *byte as u16)
}

fn has_boundary_after(units: &[u16], index: usize) -> bool {
    index >= units.len() || !is_ascii_word(units[index])
}

fn word_after_whitespace(units: &[u16], word: &str, require_boundary: bool) -> bool {
    let mut index = 0usize;
    while index < units.len() && is_js_whitespace_unit(units[index]) {
        index += 1;
    }
    if index == 0 || !starts_with_ascii(units, index, word) {
        return false;
    }
    !require_boundary || has_boundary_after(units, index + word.len())
}

fn starter_suffix(units: &[u16], index: usize) -> bool {
    if starts_with_ascii(units, index, "'s") {
        return true;
    }
    if index < units.len() && units[index] == b',' as u16 {
        return true;
    }
    if index >= units.len() || !is_js_whitespace_unit(units[index]) {
        return false;
    }
    let mut next = index;
    while next < units.len() && is_js_whitespace_unit(units[next]) {
        next += 1;
    }
    next > index && next < units.len() && (b'a' as u16..=b'z' as u16).contains(&units[next])
}

fn whitespace_then_lowercase(units: &[u16], index: usize) -> bool {
    if index >= units.len() || !is_js_whitespace_unit(units[index]) {
        return false;
    }
    let mut next = index;
    while next < units.len() && is_js_whitespace_unit(units[next]) {
        next += 1;
    }
    next > index && next < units.len() && (b'a' as u16..=b'z' as u16).contains(&units[next])
}

fn english_prose_after_han(units: &[u16], index: usize) -> bool {
    if starts_with_ascii(units, index, "Let") {
        let after = index + 3;
        if starts_with_ascii(units, after, "'s") && has_boundary_after(units, after + 2) {
            return true;
        }
        if word_after_whitespace(&units[after..], "me", true) {
            return true;
        }
    }
    if starts_with_ascii(units, index, "I") {
        let after = index + 1;
        for suffix in ["'ll", "'m", "'ve", "'d"] {
            if starts_with_ascii(units, after, suffix) {
                return true;
            }
        }
        for word in [
            "will", "need", "should", "can", "have", "am", "was", "just", "want", "see", "think", "found",
        ] {
            if word_after_whitespace(&units[after..], word, true) {
                return true;
            }
        }
    }
    for starter in [
        "Now", "First", "Next", "Here", "Okay", "Ok", "Sure", "Wait", "Actually", "Note", "Sorry", "Great", "Good",
        "Alright", "Well",
    ] {
        if starts_with_ascii(units, index, starter) && starter_suffix(units, index + starter.len()) {
            return true;
        }
    }
    for determiner in ["The", "This", "That", "These", "We", "You", "It", "There", "To"] {
        if starts_with_ascii(units, index, determiner) {
            let after = index + determiner.len();
            if starts_with_ascii(units, after, "'s")
                || starts_with_ascii(units, after, "'ll")
                || starts_with_ascii(units, after, "'re")
                || whitespace_then_lowercase(units, after)
            {
                return true;
            }
        }
    }
    false
}

fn has_suffix_with_boundary(units: &[u16], index: usize, suffix: &str) -> bool {
    let length = suffix.len();
    if index < length || !starts_with_ascii(units, index - length, suffix) {
        return false;
    }
    index == length || !is_ascii_word(units[index - length - 1])
}

fn sentence_boundary(units: &[u16]) -> Option<usize> {
    let mut index = 0usize;
    while index < units.len() {
        let (cp, width) = code_point_at(units, index);
        if matches!(cp, 0x3002 | 0xff0e | 0x21 | 0x3f | 0xff01 | 0xff1f | 0x3b | 0xff1b) {
            return Some(index);
        }
        if cp == 0x2e {
            let next = index + 1;
            let followed = next >= units.len()
                || is_js_whitespace_unit(units[next])
                || ((b'A' as u16..=b'Z' as u16).contains(&units[next])
                    && next + 1 < units.len()
                    && (b'a' as u16..=b'z' as u16).contains(&units[next + 1]))
                || (starts_with_ascii(units, next, "**"))
                || (next < units.len() && units[next] == b'`' as u16)
                || (next < units.len()
                    && units[next] == b'I' as u16
                    && (next + 1 >= units.len()
                        || units[next + 1] == b'\'' as u16
                        || is_js_whitespace_unit(units[next + 1])));
            if followed {
                return Some(index);
            }
            let previous = previous_code_point(units, index);
            let previous_blocks = matches!(previous, Some(cp) if cp == 0x2e || (0x30..=0x39).contains(&cp));
            let suffix_blocks = ["rc", "alpha", "beta", "dev", "pre", "next", "canary", "v"]
                .iter()
                .any(|suffix| has_suffix_with_boundary(units, index, suffix));
            if !previous_blocks && !suffix_blocks {
                let mut digits = 0usize;
                let mut cursor = next;
                while cursor < units.len() && (b'0' as u16..=b'9' as u16).contains(&units[cursor]) {
                    digits += 1;
                    cursor += 1;
                }
                let trailing_fraction = digits == 1
                    && cursor + 1 < units.len()
                    && units[cursor] == b'.' as u16
                    && (b'a' as u16..=b'z' as u16).contains(&units[cursor + 1]);
                if digits > 0 && !trailing_fraction {
                    return Some(index);
                }
            }
        }
        index += width;
    }
    None
}

fn cjk_prose_leak(units: &[u16], limit: usize) -> Option<usize> {
    let mut index = 0usize;
    let mut previous: Option<u32> = None;
    while index < limit {
        let (cp, width) = code_point_at(units, index);
        if previous.is_some_and(is_han)
            && (b'A' as u32..=b'Z' as u32).contains(&cp)
            && english_prose_after_han(units, index)
        {
            return Some(index);
        }
        previous = Some(cp);
        index += width;
    }
    None
}

fn narration_punctuation(unit: u16) -> bool {
    matches!(
        unit,
        0x3002 | 0xff0e | 0x002e | 0x0021 | 0xff01 | 0x002c | 0xff0c | 0x3001 | 0x003b | 0xff1b
    )
}

/// Extract the latest `⏵` narration line from a streaming buffer: scan
/// backwards for a line-start marker, sanitize the line, cut it at a sentence
/// or CJK→English prose boundary, then fit it to 80 display columns.
pub fn extract_narration_utf16(bytes: &[u8]) -> Result<Vec<u16>, ()> {
    let count = bytes.len() / 2;
    let mut search_end = count;
    let marker = loop {
        if search_end == 0 {
            break None;
        }
        let mut found = None;
        let mut cursor = search_end;
        while cursor > 0 {
            cursor -= 1;
            if unit_at(bytes, cursor) == 0x23f5 {
                found = Some(cursor);
                break;
            }
        }
        let Some(index) = found else { break None };
        if index == 0 || unit_at(bytes, index - 1) == 0x0a {
            break Some(index);
        }
        search_end = index;
    };
    let Some(marker) = marker else { return Ok(Vec::new()) };
    let mut start = marker + 1;
    while start < count && matches!(unit_at(bytes, start), 0x20 | 0x09) {
        start += 1;
    }
    let mut end = start;
    while end < count {
        let unit = unit_at(bytes, end);
        if unit == 0x0a || unit == 0x23f5 {
            break;
        }
        end += 1;
    }
    let mut units = Vec::with_capacity(end - start);
    let mut printable_clean = true;
    let mut previous_space = false;
    for index in start..end {
        let unit = unit_at(bytes, index);
        units.push(unit);
        if !(0x20..=0x7e).contains(&unit) {
            printable_clean = false;
        } else if unit == 0x20 {
            if units.len() == 1 || previous_space {
                printable_clean = false;
            }
            previous_space = true;
        } else {
            previous_space = false;
        }
    }
    if previous_space {
        printable_clean = false;
    }
    if !printable_clean {
        sanitize_fragment_units(&mut units);
    }
    if units.is_empty() {
        return Ok(units);
    }
    let sentence_end = sentence_boundary(&units);
    let all_ascii = units.iter().all(|unit| *unit < 0x80);
    let cjk_end = if all_ascii {
        None
    } else {
        cjk_prose_leak(&units, sentence_end.unwrap_or(units.len()))
    };
    let cut_index = match (sentence_end, cjk_end) {
        (Some(sentence), None) => sentence + 1,
        (_, Some(cjk)) => cjk,
        (None, None) => units.len(),
    };
    let sentence_units = if cut_index < units.len() { &units[..cut_index] } else { &units[..] };
    let sentence = String::from_utf16(sentence_units).map_err(|_| ())?;
    let fitted = cut_to_width(&sentence, NARRATION_MAX_COLUMNS)?;
    let mut out: Vec<u16> = fitted.encode_utf16().collect();
    while out.last().is_some_and(|unit| narration_punctuation(*unit)) {
        out.pop();
    }
    let leading = out.iter().position(|unit| !is_js_whitespace_unit(*unit));
    let Some(leading) = leading else { return Ok(Vec::new()) };
    let trailing = out.iter().rposition(|unit| !is_js_whitespace_unit(*unit)).unwrap() + 1;
    Ok(out[leading..trailing].to_vec())
}
