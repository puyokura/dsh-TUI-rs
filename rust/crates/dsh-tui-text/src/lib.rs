mod tables;
mod emoji_tables;

use tables::WIDE_RANGES;
use emoji_tables::{EMOJI_CODEPOINT_RANGES, FLAG_PAIRS};
use unicode_segmentation::UnicodeSegmentation;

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

const EMOJI_PRESENTATION_RANGES: &[(u32, u32)] = &[
    (0x231a, 0x231b),
    (0x23e9, 0x23ec),
    (0x23f0, 0x23f0),
    (0x23f3, 0x23f3),
    (0x25fd, 0x25fe),
    (0x2614, 0x2615),
    (0x2648, 0x2653),
    (0x267f, 0x267f),
    (0x2693, 0x2693),
    (0x26a1, 0x26a1),
    (0x26aa, 0x26ab),
    (0x26bd, 0x26be),
    (0x26c4, 0x26c5),
    (0x26ce, 0x26ce),
    (0x26d4, 0x26d4),
    (0x26ea, 0x26ea),
    (0x26f2, 0x26f3),
    (0x26f5, 0x26f5),
    (0x26fa, 0x26fa),
    (0x26fd, 0x26fd),
    (0x2705, 0x2705),
    (0x270a, 0x270b),
    (0x2728, 0x2728),
    (0x274c, 0x274c),
    (0x274e, 0x274e),
    (0x2753, 0x2755),
    (0x2757, 0x2757),
    (0x2795, 0x2797),
    (0x27b0, 0x27b0),
    (0x27bf, 0x27bf),
    (0x2b1b, 0x2b1c),
    (0x2b50, 0x2b50),
    (0x2b55, 0x2b55),
    (0x1f004, 0x1f004),
    (0x1f0cf, 0x1f0cf),
    (0x1f18e, 0x1f18e),
    (0x1f191, 0x1f19a),
    (0x1f1e6, 0x1f1ff),
    (0x1f201, 0x1f201),
    (0x1f21a, 0x1f21a),
    (0x1f22f, 0x1f22f),
    (0x1f232, 0x1f236),
    (0x1f238, 0x1f23a),
    (0x1f250, 0x1f251),
    (0x1f300, 0x1f320),
    (0x1f32d, 0x1f335),
    (0x1f337, 0x1f37c),
    (0x1f37e, 0x1f393),
    (0x1f3a0, 0x1f3ca),
    (0x1f3cf, 0x1f3d3),
    (0x1f3e0, 0x1f3f0),
    (0x1f3f4, 0x1f3f4),
    (0x1f3f8, 0x1f43e),
    (0x1f440, 0x1f440),
    (0x1f442, 0x1f4fc),
    (0x1f4ff, 0x1f53d),
    (0x1f54b, 0x1f54e),
    (0x1f550, 0x1f567),
    (0x1f57a, 0x1f57a),
    (0x1f595, 0x1f596),
    (0x1f5a4, 0x1f5a4),
    (0x1f5fb, 0x1f64f),
    (0x1f680, 0x1f6c5),
    (0x1f6cc, 0x1f6cc),
    (0x1f6d0, 0x1f6d2),
    (0x1f6d5, 0x1f6d8),
    (0x1f6dc, 0x1f6df),
    (0x1f6eb, 0x1f6ec),
    (0x1f6f4, 0x1f6fc),
    (0x1f7e0, 0x1f7eb),
    (0x1f7f0, 0x1f7f0),
    (0x1f90c, 0x1f93a),
    (0x1f93c, 0x1f945),
    (0x1f947, 0x1f9ff),
    (0x1fa70, 0x1fa7c),
    (0x1fa80, 0x1fa8a),
    (0x1fa8e, 0x1fac6),
    (0x1fac8, 0x1fac8),
    (0x1facd, 0x1fadc),
    (0x1fadf, 0x1faea),
    (0x1faef, 0x1faf8),
];

fn has_emoji_presentation(code_point: u32) -> bool {
    let mut low = 0usize;
    let mut high = EMOJI_PRESENTATION_RANGES.len();
    while low < high {
        let mid = (low + high) / 2;
        let (start, end) = EMOJI_PRESENTATION_RANGES[mid];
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

fn is_regional_indicator(code_point: u32) -> bool {
    (0x1f1e6..=0x1f1ff).contains(&code_point)
}

fn is_emoji_codepoint(code_point: u32) -> bool {
    let mut low = 0usize;
    let mut high = EMOJI_CODEPOINT_RANGES.len();
    while low < high {
        let mid = (low + high) / 2;
        let (start, end) = EMOJI_CODEPOINT_RANGES[mid];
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

fn is_flag_pair(first: u32, second: u32) -> bool {
    let mut low = 0usize;
    let mut high = FLAG_PAIRS.len();
    while low < high {
        let mid = (low + high) / 2;
        let (left, right) = FLAG_PAIRS[mid];
        if (first, second) < (left, right) {
            high = mid;
        } else if (first, second) > (left, right) {
            low = mid + 1;
        } else {
            return true;
        }
    }
    false
}

fn is_keycap_base(code_point: u32) -> bool {
    (0x30..=0x39).contains(&code_point) || code_point == 0x23 || code_point == 0x2a
}

fn grapheme_is_emoji(grapheme: &str) -> bool {
    let mut chars = grapheme.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    let first_cp = first as u32;
    if is_regional_indicator(first_cp) {
        let mut rest = grapheme.chars();
        let _ = rest.next();
        let second = rest.next();
        let third = rest.next();
        return second
            .map(|ch| is_flag_pair(first_cp, ch as u32))
            .unwrap_or(false)
            && third.is_none();
    }
    if is_keycap_base(first_cp) {
        let rest = &grapheme[first.len_utf8()..];
        if rest.starts_with("\u{20e3}") || rest.starts_with("\u{fe0f}\u{20e3}") {
            return true;
        }
    }
    is_emoji_codepoint(first_cp)
}

fn emoji_width(grapheme: &str) -> u32 {
    let chars: Vec<char> = grapheme.chars().collect();
    let Some(first) = chars.first() else {
        return 0;
    };
    let first_cp = *first as u32;
    let is_single = chars.len() == 1;
    if is_regional_indicator(first_cp) {
        return if is_single { 1 } else { 2 };
    }
    if chars.len() == 2 {
        let second = chars[1] as u32;
        if second == 0xfe0f && is_keycap_base(first_cp) {
            return 1;
        }
    }
    if is_single && first_cp != 0xfe0f && !has_emoji_presentation(first_cp) {
        return 1;
    }
    2
}

fn first_visible_width(grapheme: &str) -> u32 {
    for ch in grapheme.chars() {
        let cp = ch as u32;
        if !is_zero_width(cp) {
            return east_asian_width(cp);
        }
    }
    0
}

/// Width of one already-segmented grapheme cluster. Callers that already
/// hold a grapheme (for example inner clip loops) avoid re-running Unicode
/// segmentation for every character.
pub fn grapheme_width(grapheme: &str) -> u32 {
    if grapheme.len() == 1 {
        let byte = grapheme.as_bytes()[0];
        if (0x20..0x7f).contains(&byte) {
            return 1;
        }
    }
    if grapheme_is_emoji(grapheme) {
        emoji_width(grapheme)
    } else {
        first_visible_width(grapheme)
    }
}

pub fn string_width_plain(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    if text.bytes().all(|byte| (0x20..0x7f).contains(&byte)) {
        return text.len();
    }
    let mut width = 0usize;
    for grapheme in text.graphemes(true) {
        width += grapheme_width(grapheme) as usize;
    }
    width
}

pub fn truncate_to_width_str(text: &str, max_width: usize) -> &str {
    if text.is_empty() {
        return "";
    }
    let mut width = 0usize;
    let mut end = 0usize;
    for (index, ch) in text.char_indices() {
        let cp = ch as u32;
        let char_width = if (0x20..0x7f).contains(&cp) {
            1
        } else if (0x4e00..=0x9fff).contains(&cp) {
            2
        } else {
            let mut buffer = [0u8; 4];
            let encoded = ch.encode_utf8(&mut buffer);
            if is_segmentation_trigger(cp) {
                string_width_plain(encoded)
            } else {
                code_point_simple_width_value(cp) as usize
            }
        };
        if width + char_width > max_width {
            break;
        }
        width += char_width;
        end = index + ch.len_utf8();
    }
    &text[..end]
}

pub fn is_segmentation_trigger(cp: u32) -> bool {
    (0x1f300..=0x1faff).contains(&cp)
        || (0x2600..=0x27bf).contains(&cp)
        || (0x1f1e6..=0x1f1ff).contains(&cp)
        || (0xfe00..=0xfe0f).contains(&cp)
        || cp == 0x200d
}

/// Width of a standalone scalar whose JS `stringWidth(character)` and Rust
/// width agree without Intl.Segmenter. Multi-codepoint grapheme clusters
/// still fall back to the JS segmentation path.
pub fn safe_grapheme_width(grapheme: &str) -> Option<usize> {
    let mut chars = grapheme.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        let mut rest = grapheme.chars();
        let first = rest.next()?;
        let first_cp = first as u32;
        if is_keycap_base(first_cp) {
            let mut has_keycap = false;
            for next in rest.clone() {
                let cp = next as u32;
                if cp == 0x20e3 {
                    has_keycap = true;
                } else if !(0xfe00..=0xfe0f).contains(&cp) {
                    return None;
                }
            }
            if has_keycap {
                return Some(grapheme_width(grapheme) as usize);
            }
        }
        if has_emoji_presentation(first_cp) {
            let mut allowed = true;
            for next in rest.clone() {
                let cp = next as u32;
                let ok = cp == 0x200d
                    || cp == 0x20e3
                    || (0xfe00..=0xfe0f).contains(&cp)
                    || (0x1f3fb..=0x1f3ff).contains(&cp)
                    || (0xe0020..=0xe007f).contains(&cp)
                    || is_regional_indicator(cp)
                    || is_emoji_codepoint(cp);
                if !ok {
                    allowed = false;
                    break;
                }
            }
            if allowed {
                return Some(grapheme_width(grapheme) as usize);
            }
        }
        let safe_combining = |cp: u32| {
            (0x0300..=0x036f).contains(&cp)
                || (0x1ab0..=0x1aff).contains(&cp)
                || (0x1dc0..=0x1dff).contains(&cp)
                || (0x20d0..=0x20ff).contains(&cp)
                || (0xfe00..=0xfe0f).contains(&cp)
                || (0xfe20..=0xfe2f).contains(&cp)
                || (0xe0100..=0xe01ef).contains(&cp)
        };
        return rest.all(|next| safe_combining(next as u32)).then(|| grapheme_width(grapheme) as usize);
    }
    let cp = ch as u32;
    if matches!(cp, 0x3030 | 0x303d | 0x3297 | 0x3299 | 0x1f202 | 0x1f237) {
        return None;
    }
    Some(grapheme_width(grapheme) as usize)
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

pub fn string_width_simple_utf16(bytes: &[u8], units: usize, start: usize) -> i64 {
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
    width
}

pub fn truncate_to_width_simple_utf16(bytes: &[u8], units: usize, max_width: i32) -> i32 {
    if units == 0 || max_width < 0 {
        return 0;
    }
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

pub fn simple_char_width(cp: u32) -> Option<u32> {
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

pub fn truncate_plain_utf16(
    bytes: &[u8],
    units: usize,
    columns: i32,
    position: i32,
) -> Option<Vec<u8>> {
    if !(0..=2).contains(&position) {
        return None;
    }
    let mut chars: Vec<(u32, u32)> = Vec::with_capacity(units);
    let mut total_width: i64 = 0;
    let mut index = 0usize;
    while index < units {
        let unit = bytes[index * 2] as u32 | ((bytes[index * 2 + 1] as u32) << 8);
        if (0xd800..=0xdfff).contains(&unit) {
            return None;
        }
        let Some(width) = simple_char_width(unit) else { return None };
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
    Some(result_bytes)
}

pub fn code_point_simple_width_value(cp: u32) -> i32 {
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
