use unicode_segmentation::UnicodeSegmentation;

use dsh_tui_text::grapheme_width;

use crate::is_js_whitespace;

fn match_escape(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes.get(start) != Some(&0x1b) {
        return None;
    }
    match bytes.get(start + 1) {
        Some(b']') => {
            let mut index = start + 2;
            while index < bytes.len() {
                match bytes[index] {
                    0x07 => return Some(index + 1),
                    0x1b => {
                        if bytes.get(index + 1) == Some(&b'\\') {
                            return Some(index + 2);
                        }
                        return None;
                    }
                    _ => index += 1,
                }
            }
            None
        }
        Some(b'[') => {
            let mut index = start + 2;
            while index < bytes.len() && (0x30..=0x3f).contains(&bytes[index]) {
                index += 1;
            }
            while index < bytes.len() && (0x20..=0x2f).contains(&bytes[index]) {
                index += 1;
            }
            if index < bytes.len() && (0x40..=0x7e).contains(&bytes[index]) {
                Some(index + 1)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn is_control(ch: char) -> bool {
    let cp = ch as u32;
    cp <= 0x1f || (0x7f..=0x9f).contains(&cp)
}

fn needs_js_width_cp(cp: u32) -> bool {
    matches!(cp, 0x094d | 0x3030 | 0x303d | 0x3297 | 0x3299)
}

fn needs_js_width(ch: char) -> bool {
    needs_js_width_cp(ch as u32)
}

fn is_bidi_or_invisible(ch: char) -> bool {
    matches!(
        ch as u32,
        0x00AD
            | 0x061C
            | 0x180E
            | 0x200B
            | 0x200E
            | 0x200F
            | 0x202A..=0x202E
            | 0x2060..=0x2064
            | 0x2066..=0x206F
            | 0xFEFF
            | 0xE0000..=0xE007F
    )
}

fn fast_cp_width(cp: u32) -> Option<usize> {
    match cp {
        0x20..=0x7e => Some(1),
        0x3000..=0x3029
        | 0x3030..=0x303e
        | 0x3041..=0x3096
        | 0x30a1..=0x30fc
        | 0x3400..=0x4dbf
        | 0x4e00..=0x9fff
        | 0xac00..=0xd7a3
        | 0xff01..=0xff5e => Some(2),
        _ => None,
    }
}

fn fast_char_width(ch: char) -> Option<usize> {
    fast_cp_width(ch as u32)
}

fn width(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    if text.bytes().all(|byte| (0x20..0x7f).contains(&byte)) {
        return text.len();
    }
    let mut total = 0usize;
    for ch in text.chars() {
        let Some(cells) = fast_char_width(ch) else {
            return dsh_tui_text::string_width_plain(text);
        };
        total += cells;
    }
    total
}

fn clip_with_budget(value: &str, max_cells: f64, ellipsis: bool) -> String {
    let budget = if ellipsis { max_cells - 1.0 } else { max_cells };
    let mut out = String::new();
    let mut base_width = 0.0f64;
    'outer: for grapheme in value.graphemes(true) {
        let grapheme_cells = grapheme_width(grapheme) as f64;
        let mut chars = grapheme.chars();
        chars.next();
        if chars.next().is_none() {
            let candidate = base_width + grapheme_cells;
            if candidate > budget {
                break;
            }
            out.push_str(grapheme);
            base_width = candidate;
            continue;
        }
        let mut cluster = String::new();
        for ch in grapheme.chars() {
            cluster.push(ch);
            let candidate = base_width + width(&cluster) as f64;
            if candidate > budget {
                break 'outer;
            }
            out.push(ch);
        }
        base_width += grapheme_cells;
    }
    if ellipsis {
        out.push('…');
    }
    out
}

/// Render-path sanitization: strip complete ANSI OSC/CSI sequences, replace
/// C0/C1 controls with spaces, collapse JS whitespace, trim, and clip by
/// display cells. Returns Err when the string would need the JS Intl path.
///
/// The boolean reports whether the cleaned flat text exceeded `max_cells`
/// (and was therefore clipped). Once the emitted prefix is known to be wider
/// than the budget, the remaining input cannot affect the clipped result.
pub fn clean_render_parts(value: &str, max_cells: f64) -> Result<(String, bool), ()> {
    let bytes = value.as_bytes();
    let mut out = String::with_capacity(value.len().min(4096));
    let mut index = 0usize;
    let mut started = false;
    let mut pending_space = false;
    let mut fast_width = Some(0usize);
    let mut next_width_check = 64usize;
    let mut truncated = false;
    while index < bytes.len() {
        if bytes[index] == 0x1b {
            if let Some(end) = match_escape(bytes, index) {
                index = end;
                continue;
            }
        }
        let ch = value[index..].chars().next().unwrap();
        index += ch.len_utf8();
        if is_control(ch) || is_js_whitespace(ch) {
            pending_space = started;
            continue;
        }
        if pending_space && started {
            out.push(' ');
        }
        pending_space = false;
        started = true;
        out.push(ch);
        if let Some(total) = fast_width {
            fast_width = fast_char_width(ch).map(|cells| total + cells);
        }
        if let Some(total) = fast_width {
            if total as f64 > max_cells {
                truncated = true;
                break;
            }
        } else if out.len() >= next_width_check {
            if width(&out) as f64 > max_cells {
                truncated = true;
                break;
            }
            next_width_check = out.len().saturating_mul(2).max(out.len().saturating_add(64));
        }
    }
    if out.chars().any(needs_js_width) {
        return Err(());
    }
    if truncated {
        return Ok((clip_with_budget(&out, max_cells, true), true));
    }
    let flat_width = width(&out) as f64;
    if flat_width <= max_cells {
        return Ok((out, false));
    }
    Ok((clip_with_budget(&out, max_cells, true), true))
}

pub fn clean_render(value: &str, max_cells: f64) -> Result<String, ()> {
    Ok(clean_render_parts(value, max_cells)?.0)
}

/// Clean one multi-line explicit block: each `\r?\n` row goes through the
/// same single-line render contract, and empty rows are dropped. Returns Err
/// when a row needs the TS Intl/virama path.
pub fn clean_block(value: &str, max_cells: f64) -> Result<Vec<String>, ()> {
    if max_cells.is_nan() {
        return Err(());
    }
    let mut lines = Vec::new();
    for row in split_lines(value) {
        let cleaned = clean_render(row, max_cells)?;
        if !cleaned.is_empty() {
            lines.push(cleaned);
        }
    }
    Ok(lines)
}

pub fn cap_cells(value: &str, max_cells: f64) -> Result<String, ()> {
    if value.is_ascii() {
        let bytes = value.as_bytes();
        if bytes.iter().any(|byte| *byte < 0x20 || *byte == 0x7f) {
            return Err(());
        }
        let length = bytes.len();
        if length as f64 <= max_cells {
            return Ok(value.to_string());
        }
        let keep = if max_cells.is_nan() || (max_cells.is_infinite() && max_cells > 0.0) {
            length
        } else if max_cells <= 0.0 {
            0
        } else {
            (max_cells.floor() as usize).min(length)
        };
        return Ok(value[..keep].to_string());
    }
    let bytes = value.as_bytes();
    let mut index = 0usize;
    let mut total = 0usize;
    let mut kept = 0usize;
    let mut exceeded = false;
    let mut all_fast = true;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte < 0x80 {
            if !(0x20..=0x7e).contains(&byte) {
                return Err(());
            }
            if !exceeded {
                if (total as f64 + 1.0) > max_cells {
                    exceeded = true;
                } else {
                    kept = index + 1;
                }
            }
            total += 1;
            index += 1;
            continue;
        }
        if (0xe0..=0xef).contains(&byte) && index + 2 < bytes.len() {
            let cp = (((byte & 0x0f) as u32) << 12)
                | (((bytes[index + 1] & 0x3f) as u32) << 6)
                | ((bytes[index + 2] & 0x3f) as u32);
            if let Some(cells) = fast_cp_width(cp) {
                if !needs_js_width_cp(cp) {
                    if !exceeded {
                        if (total as f64 + cells as f64) > max_cells {
                            exceeded = true;
                        } else {
                            kept = index + 3;
                        }
                    }
                    total += cells;
                    index += 3;
                    continue;
                }
            }
        }
        all_fast = false;
        break;
    }
    if all_fast {
        if total as f64 <= max_cells {
            return Ok(value.to_string());
        }
        if max_cells.is_nan() {
            return Ok(value.to_string());
        }
        return Ok(value[..kept].to_string());
    }
    if value.chars().any(|ch| is_control(ch) || needs_js_width(ch)) {
        return Err(());
    }
    if width(value) as f64 <= max_cells {
        return Ok(value.to_string());
    }
    Ok(clip_with_budget(value, max_cells, false))
}

fn split_lines(value: &str) -> Vec<&str> {
    let bytes = value.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    while let Some(relative) = value[start..].find('\n') {
        let newline = start + relative;
        let mut end = newline;
        if end > start && bytes[end - 1] == b'\r' {
            end -= 1;
        }
        lines.push(&value[start..end]);
        start = newline + 1;
    }
    lines.push(&value[start..]);
    lines
}

/// Search-snippet sanitization with highlight offsets remapped onto the
/// single-line output. `ranges` is a JSON array of raw `[startUnit, endUnit]`
/// pairs already clamped by the caller; invalid pairs are dropped here.
fn highlighted_snippet_parts(
    raw: &str,
    ranges: &[(usize, usize)],
) -> Result<(String, Vec<(usize, usize)>), ()> {
    let bytes = raw.as_bytes();
    let mut skip_ranges: Vec<(usize, usize)> = Vec::new();
    let mut unit_pos = 0usize;
    let mut byte_index = 0usize;
    while byte_index < bytes.len() {
        let ch = raw[byte_index..].chars().next().unwrap();
        if ch == '\u{1b}' {
            if let Some(end) = match_escape(bytes, byte_index) {
                let end_unit = unit_pos + raw[byte_index..end].encode_utf16().count();
                skip_ranges.push((unit_pos, end_unit));
                unit_pos = end_unit;
                byte_index = end;
                continue;
            }
        }
        if is_bidi_or_invisible(ch) {
            let end_unit = unit_pos + ch.len_utf16();
            skip_ranges.push((unit_pos, end_unit));
            unit_pos = end_unit;
            byte_index += ch.len_utf8();
            continue;
        }
        unit_pos += ch.len_utf16();
        byte_index += ch.len_utf8();
    }
    let source_units = unit_pos;
    let mut boundary = vec![0usize; source_units + 1];
    let mut out = String::new();
    let mut out_units = 0usize;
    let mut skip_at = 0usize;
    let mut at_unit = 0usize;
    byte_index = 0;
    while byte_index < bytes.len() {
        while skip_at < skip_ranges.len() && skip_ranges[skip_at].1 <= at_unit {
            skip_at += 1;
        }
        if skip_at < skip_ranges.len() && skip_ranges[skip_at].0 == at_unit {
            let (start, end) = skip_ranges[skip_at];
            for boundary_at in start..=end {
                boundary[boundary_at] = out_units;
            }
            let mut consumed = at_unit;
            while byte_index < bytes.len() && consumed < end {
                let ch = raw[byte_index..].chars().next().unwrap();
                consumed += ch.len_utf16();
                byte_index += ch.len_utf8();
            }
            at_unit = end;
            skip_at += 1;
            continue;
        }
        let ch = raw[byte_index..].chars().next().unwrap();
        byte_index += ch.len_utf8();
        let step = ch.len_utf16();
        boundary[at_unit] = out_units;
        if is_js_whitespace(ch) || is_control(ch) {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
                out_units += 1;
            }
        } else {
            out.push(ch);
            out_units += step;
        }
        for offset in 1..=step {
            boundary[at_unit + offset] = out_units;
        }
        at_unit += step;
    }
    if out.ends_with(' ') {
        out.pop();
        out_units -= 1;
    }
    let trimmed_units = out_units;
    let mapped = |offset: usize| -> usize {
        if offset >= trimmed_units {
            trimmed_units
        } else {
            offset
        }
    };
    let mut mapped_ranges: Vec<(usize, usize)> = Vec::new();
    let mut points: Vec<usize> = Vec::new();
    for &(start_unit, end_unit) in ranges {
        if start_unit > source_units || end_unit > source_units || end_unit <= start_unit {
            continue;
        }
        let mapped_start = mapped(boundary[start_unit]);
        let mapped_end = mapped(boundary[end_unit]);
        if mapped_end <= mapped_start {
            continue;
        }
        mapped_ranges.push((mapped_start, mapped_end));
        points.push(mapped_start);
        points.push(mapped_end);
    }
    let mut ranges_out: Vec<(usize, usize)> = Vec::new();
    if !mapped_ranges.is_empty() {
        if out.is_ascii() {
            for (mapped_start, mapped_end) in mapped_ranges {
                if out.as_bytes()[mapped_start..mapped_end]
                    .iter()
                    .any(|byte| *byte != b' ')
                {
                    ranges_out.push((mapped_start, mapped_end));
                }
            }
        } else {
            points.sort_unstable();
            points.dedup();
            let mut offsets = vec![0usize; points.len()];
            let mut point_index = 0usize;
            let mut units = 0usize;
            for (byte_index, ch) in out.char_indices() {
                while point_index < points.len() && points[point_index] == units {
                    offsets[point_index] = byte_index;
                    point_index += 1;
                }
                units += ch.len_utf16();
            }
            while point_index < points.len() && points[point_index] == units {
                offsets[point_index] = out.len();
                point_index += 1;
            }
            for (mapped_start, mapped_end) in mapped_ranges {
                let start_byte = offsets[points.binary_search(&mapped_start).map_err(|_| ())?];
                let end_byte = offsets[points.binary_search(&mapped_end).map_err(|_| ())?];
                if out.as_bytes()[start_byte..end_byte]
                    .iter()
                    .any(|byte| *byte != b' ')
                {
                    ranges_out.push((mapped_start, mapped_end));
                }
            }
        }
    }
    ranges_out.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for range in ranges_out {
        if let Some(last) = merged.last_mut() {
            if range.0 <= last.1 {
                if range.1 > last.1 {
                    last.1 = range.1;
                }
                continue;
            }
        }
        merged.push(range);
    }
    Ok((out, merged))
}

pub fn highlighted_snippet(
    raw: &str,
    ranges: &[(usize, usize)],
) -> Result<(String, Vec<(usize, usize)>), ()> {
    highlighted_snippet_parts(raw, ranges)
}

struct SnippetSpan {
    start: u32,
    end: u32,
    start_unit: u32,
    cell_start: u32,
    cell_end: u32,
}

fn join_snippet_segments(
    text: &str,
    spans: &[SnippetSpan],
    highlighted: &[bool],
    from: usize,
    to: usize,
) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for index in from..to {
        let span = &spans[index];
        let flag = highlighted[index];
        match out.last_mut() {
            Some((last, last_flag)) if *last_flag == flag => {
                last.push_str(&text[span.start as usize..span.end as usize]);
            }
            _ => out.push((text[span.start as usize..span.end as usize].to_string(), flag)),
        }
    }
    out
}

fn snippet_leading_clip(
    text: &str,
    spans: &[SnippetSpan],
    highlighted: &[bool],
    budget: f64,
) -> (Vec<(String, bool)>, f64) {
    let mut used = 0usize;
    let mut end = 0usize;
    while end < spans.len() {
        let width = (spans[end].cell_end - spans[end].cell_start) as usize;
        if used as f64 + width as f64 > budget - 1.0 {
            break;
        }
        used += width;
        end += 1;
    }
    if end == 0 {
        return (vec![("…".to_string(), false)], 1.0f64.min(budget));
    }
    let mut segments = join_snippet_segments(text, spans, highlighted, 0, end);
    if end < spans.len() {
        segments.push(("…".to_string(), false));
    }
    (
        segments,
        used as f64 + if end < spans.len() { 1.0 } else { 0.0 },
    )
}

/// Clip a sanitized search snippet around its first highlight in one pass.
/// Returns Err for graphemes whose segmentation/width needs the JS Intl
/// implementation, so the caller can transparently use the TS fallback.
pub fn clip_highlighted_snippet(
    raw: &str,
    ranges: &[(usize, usize)],
    max_cells: f64,
) -> Result<(Vec<(String, bool)>, f64), ()> {
    if max_cells.is_nan() {
        return Err(());
    }
    let (text, highlights) = highlighted_snippet_parts(raw, ranges)?;
    if text.is_empty() {
        return Ok((Vec::new(), 0.0));
    }
    if text.len() > (u32::MAX / 2) as usize {
        return Err(());
    }
    let mut spans: Vec<SnippetSpan> = Vec::new();
    let mut highlighted: Vec<bool> = Vec::new();
    let mut highlight_index = 0usize;
    let mut unit_offset = 0usize;
    let mut byte_offset = 0usize;
    let mut cells = 0usize;
    for grapheme in text.graphemes(true) {
        let width = dsh_tui_text::safe_grapheme_width(grapheme).ok_or(())?;
        let units = grapheme.encode_utf16().count();
        let unit_end = unit_offset + units;
        while highlight_index < highlights.len() && highlights[highlight_index].1 <= unit_offset {
            highlight_index += 1;
        }
        let flag = highlight_index < highlights.len()
            && highlights[highlight_index].0 < unit_end;
        spans.push(SnippetSpan {
            start: byte_offset as u32,
            end: (byte_offset + grapheme.len()) as u32,
            start_unit: unit_offset as u32,
            cell_start: cells as u32,
            cell_end: (cells + width) as u32,
        });
        highlighted.push(flag);
        byte_offset += grapheme.len();
        unit_offset = unit_end;
        cells += width;
    }
    if spans.is_empty() {
        return Ok((Vec::new(), 0.0));
    }
    let total_cells = cells;
    let budget = if max_cells < 0.0 {
        f64::INFINITY
    } else {
        max_cells
    };
    if total_cells as f64 <= budget {
        return Ok((
            join_snippet_segments(&text, &spans, &highlighted, 0, spans.len()),
            total_cells as f64,
        ));
    }
    let first_highlight = highlights.first().and_then(|(_, highlight_end)| {
        let first = highlighted.iter().position(|flag| *flag)?;
        let mut last = first;
        while last + 1 < spans.len()
            && (spans[last + 1].start_unit as usize) < *highlight_end
        {
            last += 1;
        }
        Some((
            spans[first].cell_start as usize,
            spans[last].cell_end as usize,
        ))
    });
    let Some((highlight_start_cell, highlight_end_cell)) = first_highlight else {
        return Ok(snippet_leading_clip(&text, &spans, &highlighted, budget));
    };
    let center = (highlight_start_cell + highlight_end_cell) as f64 / 2.0;
    let tiny_fallback = || -> (Vec<(String, bool)>, f64) {
        let anchor = highlighted
            .iter()
            .position(|flag| *flag)
            .unwrap_or(0);
        let span = &spans[anchor];
        let width = (span.cell_end - span.cell_start) as f64;
        if width <= budget {
            return (
                join_snippet_segments(&text, &spans, &highlighted, anchor, anchor + 1),
                width,
            );
        }
        (vec![("…".to_string(), false)], 1.0f64.min(budget))
    };
    let window_cells = (budget - 2.0).max(1.0);
    let target_start = (center - window_cells / 2.0)
        .floor()
        .max(0.0)
        .min((total_cells as f64 - window_cells).max(0.0));
    let target_end = target_start + window_cells;
    let mut start = 0usize;
    while start < spans.len() && spans[start].cell_end as f64 <= target_start {
        start += 1;
    }
    let mut end = start;
    while end < spans.len() && (spans[end].cell_start as f64) < target_end {
        end += 1;
    }
    if start >= end {
        start = spans
            .iter()
            .position(|span| span.cell_end as f64 > target_start)
            .unwrap_or(0)
            .max(0);
        end = (start + 1).min(spans.len());
    }
    loop {
        let lead = start > 0;
        let trail = end < spans.len();
        let available = budget - if lead { 1.0 } else { 0.0 } - if trail { 1.0 } else { 0.0 };
        if available < 1.0 {
            return Ok(tiny_fallback());
        }
        let width = (spans[end - 1].cell_end - spans[start].cell_start) as usize;
        if width as f64 <= available {
            break;
        }
        if end - start <= 1 {
            return Ok(tiny_fallback());
        }
        let first = &spans[start];
        let last = &spans[end - 1];
        if (last.cell_end as f64 - center).abs() >= (center - first.cell_start as f64).abs() {
            end -= 1;
        } else {
            start += 1;
        }
    }
    loop {
        let lead = start > 0;
        let trail = end < spans.len();
        let available = budget - if lead { 1.0 } else { 0.0 } - if trail { 1.0 } else { 0.0 };
        let width = (spans[end - 1].cell_end - spans[start].cell_start) as usize as f64;
        let spare = available - width;
        let before = start > 0;
        let after = end < spans.len();
        let can_before = before
            && ((spans[start - 1].cell_end - spans[start - 1].cell_start) as f64) <= spare;
        let can_after = after
            && ((spans[end].cell_end - spans[end].cell_start) as f64) <= spare;
        if !can_before && !can_after {
            break;
        }
        let before_distance = if before {
            (center - spans[start - 1].cell_start as f64).abs()
        } else {
            f64::NEG_INFINITY
        };
        let after_distance = if after {
            (spans[end].cell_end as f64 - center).abs()
        } else {
            f64::NEG_INFINITY
        };
        if can_before && (!can_after || before_distance >= after_distance) {
            start -= 1;
        } else {
            end += 1;
        }
    }
    let lead = start > 0;
    let trail = end < spans.len();
    let mut segments = join_snippet_segments(&text, &spans, &highlighted, start, end);
    if lead {
        segments.insert(0, ("…".to_string(), false));
    }
    if trail {
        segments.push(("…".to_string(), false));
    }
    let width = ((spans[end - 1].cell_end - spans[start].cell_start) as usize
        + usize::from(lead)
        + usize::from(trail)) as f64;
    Ok((segments, width))
}

const COMMAND_MAX_CODE_UNITS: usize = 65_536;
const COMMAND_MAX_LINES: usize = 200;
const COMMAND_MAX_CELLS: f64 = 4000.0;

fn safe_command_char_width(ch: char) -> Option<usize> {
    match ch as u32 {
        0x20..=0x7e => Some(1),
        0xa1..=0xac
        | 0xae..=0x2ff
        | 0x1e00..=0x1eff
        | 0x2010..=0x2027
        | 0x2030..=0x205e
        | 0x2190..=0x21ff
        | 0x2500..=0x257f
        | 0x2800..=0x28ff => Some(1),
        0x3000..=0x3029
        | 0x3031..=0x303c
        | 0x303e..=0x303e
        | 0x3041..=0x3096
        | 0x30a1..=0x30fc
        | 0x3400..=0x4dbf
        | 0x4e00..=0x9fff
        | 0xac00..=0xd7a3
        | 0xff01..=0xff5e => Some(2),
        _ => None,
    }
}

fn flatten_paste_row(row: &str) -> String {
    let bytes = row.as_bytes();
    if bytes
        .iter()
        .all(|byte| *byte >= 0x20 && *byte != 0x7f && *byte != 0xc2)
    {
        return row.to_string();
    }
    let mut out = String::with_capacity(row.len());
    let mut index = 0usize;
    let mut chunk_start = 0usize;
    while index < bytes.len() {
        if bytes[index] == 0x1b {
            if let Some(end) = match_escape(bytes, index) {
                if chunk_start < index {
                    out.push_str(&row[chunk_start..index]);
                }
                index = end;
                chunk_start = index;
                continue;
            }
            if chunk_start < index {
                out.push_str(&row[chunk_start..index]);
            }
            out.push(' ');
            index += 1;
            chunk_start = index;
            continue;
        }
        let byte = bytes[index];
        if byte < 0x20 || byte == 0x7f {
            if chunk_start < index {
                out.push_str(&row[chunk_start..index]);
            }
            out.push(' ');
            index += 1;
            chunk_start = index;
            continue;
        }
        if byte == 0xc2 && index + 1 < bytes.len() && (0x80..=0x9f).contains(&bytes[index + 1]) {
            if chunk_start < index {
                out.push_str(&row[chunk_start..index]);
            }
            out.push(' ');
            index += 2;
            chunk_start = index;
            continue;
        }
        index += if byte < 0x80 {
            1
        } else if byte < 0xe0 {
            2
        } else if byte < 0xf0 {
            3
        } else {
            4
        };
    }
    if chunk_start < bytes.len() {
        out.push_str(&row[chunk_start..]);
    }
    out
}

/// Bounded command report for `!`/`/usage`: drop one trailing line terminator,
/// cap at 65,536 UTF-16 code units, flatten ANSI/control input per row, keep
/// the first 200 rows, and clip rows wider than 4,000 cells.
pub fn command_report(value: &str, prefix_truncated: bool) -> Result<(Vec<String>, bool), ()> {
    let mut truncated = prefix_truncated;
    let bounded = if prefix_truncated {
        value
    } else {
        let raw = if value.ends_with("\r\n") {
            &value[..value.len() - 2]
        } else if value.ends_with('\n') || value.ends_with('\r') {
            &value[..value.len() - 1]
        } else {
            value
        };
        if raw.is_empty() {
            return Ok((Vec::new(), false));
        }
        let mut units = 0usize;
        let mut cut = raw.len();
        for (byte_index, ch) in raw.char_indices() {
            let next = units + ch.len_utf16();
            if next > COMMAND_MAX_CODE_UNITS {
                cut = byte_index;
                truncated = true;
                break;
            }
            units = next;
        }
        &raw[..cut]
    };
    let mut lines: Vec<String> = Vec::new();
    let mut start = 0usize;
    let mut row_count = 0usize;
    loop {
        let newline = bounded[start..].find('\n').map(|offset| start + offset);
        let line_end = match newline {
            Some(index) if index > start && bounded.as_bytes()[index - 1] == b'\r' => index - 1,
            Some(index) => index,
            None => bounded.len(),
        };
        row_count += 1;
        if row_count > COMMAND_MAX_LINES {
            truncated = true;
            break;
        }
        let plain = flatten_paste_row(&bounded[start..line_end]);
        if plain.is_ascii() {
            if plain.len() as f64 <= COMMAND_MAX_CELLS {
                lines.push(plain);
            } else {
                truncated = true;
                let mut clipped = String::with_capacity(4001);
                clipped.push_str(&plain[..(COMMAND_MAX_CELLS as usize - 1)]);
                clipped.push('…');
                lines.push(clipped);
            }
            match newline {
                Some(index) => start = index + 1,
                None => break,
            }
            continue;
        }
        let mut width = 0usize;
        for ch in plain.chars() {
            let Some(cells) = safe_command_char_width(ch) else {
                return Err(());
            };
            width += cells;
        }
        if width as f64 <= COMMAND_MAX_CELLS {
            lines.push(plain);
        } else {
            truncated = true;
            let mut clipped = String::new();
            let mut cells = 0usize;
            for ch in plain.chars() {
                let char_width = safe_command_char_width(ch).unwrap();
                if (cells + char_width) as f64 > COMMAND_MAX_CELLS - 1.0 {
                    break;
                }
                clipped.push(ch);
                cells += char_width;
            }
            clipped.push('…');
            lines.push(clipped);
        }
        match newline {
            Some(index) => start = index + 1,
            None => break,
        }
    }
    Ok((lines, truncated))
}
