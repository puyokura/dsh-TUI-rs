use serde_json::Value;

struct SyncVec(std::cell::UnsafeCell<Vec<u8>>);
unsafe impl Sync for SyncVec {}
static RESULT: SyncVec = SyncVec(std::cell::UnsafeCell::new(Vec::new()));

fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{9}'..='\u{d}'
            | '\u{20}'
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

fn trim_js(value: &str) -> &str {
    value.trim_matches(is_js_whitespace)
}

const TAGS: [(&str, &str); 4] = [
    ("<commit_analysis>", "</commit_analysis>"),
    ("<context>", "</context>"),
    ("<function_analysis>", "</function_analysis>"),
    ("<pr_analysis>", "</pr_analysis>"),
];

fn strip_prompt_xml_tags_inner(content: &str) -> String {
    if !content.contains('<') {
        return trim_js(content).to_string();
    }
    let bytes = content.as_bytes();
    let mut out = String::with_capacity(content.len());
    let mut pos = 0usize;
    let mut missing_close = [false; 4];
    while pos < bytes.len() {
        if bytes[pos] != b'<' {
            let next = memchr::memchr(b'<', &bytes[pos..])
                .map(|index| pos + index)
                .unwrap_or(bytes.len());
            out.push_str(&content[pos..next]);
            pos = next;
            continue;
        }
        let mut matched = None;
        let mut candidate: Option<usize> = None;
        if pos + 1 < bytes.len() {
            match bytes[pos + 1] {
                b'c' => {
                    if bytes[pos..].starts_with(b"<commit_analysis>") {
                        candidate = Some(0);
                    } else if bytes[pos..].starts_with(b"<context>") {
                        candidate = Some(1);
                    }
                }
                b'f' if bytes[pos..].starts_with(b"<function_analysis>") => candidate = Some(2),
                b'p' if bytes[pos..].starts_with(b"<pr_analysis>") => candidate = Some(3),
                _ => {}
            }
        }
        if let Some(index) = candidate {
            let (open, close) = TAGS[index];
            if !missing_close[index] {
                    let after_open = pos + open.len();
                    if let Some(relative) = content[after_open..].find(close) {
                        matched = Some(after_open + relative + close.len());
                    } else {
                        missing_close[index] = true;
                    }
            }
        }
        let Some(mut end) = matched else {
            out.push('<');
            pos += 1;
            continue;
        };
        if bytes.get(end) == Some(&b'\n') {
            end += 1;
        }
        pos = end;
    }
    trim_js(&out).to_string()
}

fn ansi16(code: u32) -> Option<&'static str> {
    Some(match code {
        30 => "rgb(0,0,0)",
        31 => "rgb(128,0,0)",
        32 => "rgb(0,128,0)",
        33 => "rgb(128,128,0)",
        34 => "rgb(0,0,128)",
        35 => "rgb(128,0,128)",
        36 => "rgb(0,128,128)",
        37 => "rgb(192,192,192)",
        90 => "rgb(128,128,128)",
        91 => "rgb(255,0,0)",
        92 => "rgb(0,255,0)",
        93 => "rgb(255,255,0)",
        94 => "rgb(0,0,255)",
        95 => "rgb(255,0,255)",
        96 => "rgb(0,255,255)",
        97 => "rgb(255,255,255)",
        _ => return None,
    })
}

fn find_sgr(text: &str, from: usize) -> Option<(usize, usize, &str)> {
    let bytes = text.as_bytes();
    let mut index = from;
    while index + 2 < bytes.len() {
        if bytes[index] != 0x1b {
            index += 1;
            continue;
        }
        if bytes[index + 1] != b'[' {
            index += 1;
            continue;
        }
        let mut end = index + 2;
        while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b';') {
            end += 1;
        }
        if end > index + 2 && end < bytes.len() && bytes[end] == b'm' {
            return Some((index, end + 1, &text[index + 2..end]));
        }
        index += 1;
    }
    None
}

fn parse_codes(value: &str) -> Vec<u32> {
    value
        .split(';')
        .map(|part| {
            let trimmed = part.trim_start_matches('0');
            if trimmed.is_empty() {
                0
            } else {
                trimmed.parse::<u32>().unwrap_or(u32::MAX)
            }
        })
        .collect()
}

struct Run {
    text: String,
    color: Option<String>,
}

fn parse_ansi_runs_inner(text: &str) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut color: Option<String> = None;
    let mut pos = 0usize;
    while pos < text.len() {
        let found = find_sgr(text, pos);
        let (chunk_end, match_info) = match found {
            Some((start, end, codes)) => (start, Some((end, codes))),
            None => (text.len(), None),
        };
        if chunk_end > pos {
            runs.push(Run { text: text[pos..chunk_end].to_string(), color: color.clone() });
        }
        let Some((end, codes_text)) = match_info else { break };
        let codes = parse_codes(codes_text);
        if codes.contains(&0) || codes.contains(&39) {
            color = None;
        } else if codes.len() >= 5 && codes[0] == 38 && codes[1] == 2 {
            color = Some(format!("rgb({},{},{})", codes[2], codes[3], codes[4]));
        } else if codes.len() >= 3 && codes[0] == 38 && codes[1] == 5 {
            color = Some(format!("ansi256({})", codes[2]));
        } else if codes.len() == 1 {
            if let Some(value) = ansi16(codes[0]) {
                color = Some(value.to_string());
            }
        }
        pos = end;
    }
    runs
}

fn runs_json(runs: &[Run]) -> Value {
    Value::Array(
        runs.iter()
            .map(|run| {
                let mut map = serde_json::Map::new();
                map.insert("text".to_string(), Value::String(run.text.clone()));
                if let Some(color) = &run.color {
                    map.insert("color".to_string(), Value::String(color.clone()));
                }
                Value::Object(map)
            })
            .collect(),
    )
}

fn lines_json(runs: &[Run]) -> Value {
    let mut lines: Vec<Vec<Value>> = vec![Vec::new()];
    for run in runs {
        let parts: Vec<&str> = run.text.split('\n').collect();
        for (index, part) in parts.iter().enumerate() {
            if index > 0 {
                lines.push(Vec::new());
            }
            if !part.is_empty() {
                let mut map = serde_json::Map::new();
                map.insert("text".to_string(), Value::String((*part).to_string()));
                if let Some(color) = &run.color {
                    map.insert("color".to_string(), Value::String(color.clone()));
                }
                lines.last_mut().unwrap().push(Value::Object(map));
            }
        }
    }
    Value::Array(lines.into_iter().map(Value::Array).collect())
}


fn unit_at(bytes: &[u8], index: usize) -> u16 {
    let offset = index * 2;
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

const COLOR_ANSI16: u32 = 0x4000_0000;
const COLOR_ANSI256: u32 = 0x8000_0000;
const COLOR_RGB: u32 = 0xc000_0000;

fn ansi16_code(code: u32) -> Option<u32> {
    Some(match code {
        30..=37 | 90..=97 => code,
        _ => return None,
    })
}

struct CodeSummary {
    len: usize,
    first: [u32; 5],
    reset: bool,
}

fn parse_codes_units(bytes: &[u8], start: usize, end: usize) -> CodeSummary {
    let mut summary = CodeSummary { len: 0, first: [0; 5], reset: false };
    let mut part_start = start;
    let mut index = start;
    loop {
        if index == end || unit_at(bytes, index) == 0x003b {
            let mut digits = part_start;
            while digits < index && unit_at(bytes, digits) == 0x0030 {
                digits += 1;
            }
            let value = if digits == index {
                0
            } else {
                let mut acc = 0u32;
                while digits < index {
                    let unit = unit_at(bytes, digits) as u32;
                    acc = acc.saturating_mul(10).saturating_add(unit - 0x0030);
                    digits += 1;
                }
                acc
            };
            if summary.len < 5 {
                summary.first[summary.len] = value;
            }
            summary.len += 1;
            if value == 0 || value == 39 {
                summary.reset = true;
            }
            part_start = index + 1;
        }
        if index == end {
            break;
        }
        index += 1;
    }
    summary
}

fn color_from_summary(codes: &CodeSummary, previous: u32) -> Result<u32, ()> {
    if codes.reset {
        return Ok(0);
    }
    if codes.len >= 5 && codes.first[0] == 38 && codes.first[1] == 2 {
        let red = codes.first[2];
        let green = codes.first[3];
        let blue = codes.first[4];
        if red > 255 || green > 255 || blue > 255 {
            return Err(());
        }
        return Ok(COLOR_RGB | (red << 16) | (green << 8) | blue);
    }
    if codes.len >= 3 && codes.first[0] == 38 && codes.first[1] == 5 {
        let value = codes.first[2];
        if value > 255 {
            return Err(());
        }
        return Ok(COLOR_ANSI256 | value);
    }
    if codes.len == 1 {
        if let Some(code) = ansi16_code(codes.first[0]) {
            return Ok(COLOR_ANSI16 | code);
        }
    }
    Ok(previous)
}

fn find_sgr_units(bytes: &[u8], from: usize, count: usize) -> Option<(usize, usize, usize, usize)> {
    let mut index = from;
    while index + 2 < count {
        if unit_at(bytes, index) != 0x001b {
            index += 1;
            continue;
        }
        if unit_at(bytes, index + 1) != 0x005b {
            index += 1;
            continue;
        }
        let mut end = index + 2;
        while end < count {
            let unit = unit_at(bytes, end);
            if (0x0030..=0x0039).contains(&unit) || unit == 0x003b {
                end += 1;
            } else {
                break;
            }
        }
        if end > index + 2 && end < count && unit_at(bytes, end) == 0x006d {
            return Some((index, end + 1, index + 2, end));
        }
        index += 1;
    }
    None
}

struct Span {
    start: u32,
    end: u32,
    color: u32,
}

fn emit_chunk_lines(
    spans: &mut Vec<Span>,
    line_counts: &mut Vec<u32>,
    bytes: &[u8],
    start: usize,
    end: usize,
    color: u32,
) {
    let mut part = start;
    while part < end {
        let mut newline = None;
        let mut cursor = part;
        while cursor < end {
            if unit_at(bytes, cursor) == 0x000a {
                newline = Some(cursor);
                break;
            }
            cursor += 1;
        }
        let stop = newline.unwrap_or(end);
        if stop > part {
            spans.push(Span { start: part as u32, end: stop as u32, color });
            *line_counts.last_mut().unwrap() += 1;
        }
        let Some(at) = newline else { break };
        line_counts.push(0);
        part = at + 1;
    }
}

fn parse_ansi_units(bytes: &[u8], split_lines: bool) -> Result<Vec<u8>, ()> {
    if bytes.len() % 2 != 0 {
        return Err(());
    }
    let count = bytes.len() / 2;
    let mut spans: Vec<Span> = Vec::new();
    let mut line_counts: Vec<u32> = vec![0];
    let mut color = 0u32;
    let mut pos = 0usize;
    while pos < count {
        let found = find_sgr_units(bytes, pos, count);
        let chunk_end = found.map_or(count, |(start, _, _, _)| start);
        if chunk_end > pos {
            if split_lines {
                emit_chunk_lines(&mut spans, &mut line_counts, bytes, pos, chunk_end, color);
            } else {
                spans.push(Span { start: pos as u32, end: chunk_end as u32, color });
            }
        }
        let Some((_, next, codes_start, codes_end)) = found else { break };
        let codes = parse_codes_units(bytes, codes_start, codes_end);
        color = color_from_summary(&codes, color)?;
        pos = next;
    }
    let mut out = Vec::with_capacity(if split_lines {
        8 + line_counts.len() * 4 + spans.len() * 12
    } else {
        4 + spans.len() * 12
    });
    if split_lines {
        out.extend_from_slice(&(line_counts.len() as u32).to_le_bytes());
        out.extend_from_slice(&(spans.len() as u32).to_le_bytes());
        for value in line_counts {
            out.extend_from_slice(&value.to_le_bytes());
        }
    } else {
        out.extend_from_slice(&(spans.len() as u32).to_le_bytes());
    }
    for span in spans {
        out.extend_from_slice(&span.start.to_le_bytes());
        out.extend_from_slice(&span.end.to_le_bytes());
        out.extend_from_slice(&span.color.to_le_bytes());
    }
    Ok(out)
}

#[no_mangle]
pub extern "C" fn parse_ansi_runs_spans_utf16(ptr: *const u8, units: usize) -> i32 {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, units * 2) };
    match parse_ansi_units(bytes, false) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn parse_ansi_lines_spans_utf16(ptr: *const u8, units: usize) -> i32 {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, units * 2) };
    match parse_ansi_units(bytes, true) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

fn finish_bytes(bytes: Vec<u8>) -> i32 {
    let result = unsafe { &mut *RESULT.0.get() };
    *result = bytes;
    result.len() as i32
}

fn read_input(ptr: *const u8, len: usize) -> Option<String> {
    if len == 0 {
        return Some(String::new());
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes).ok().map(str::to_string)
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
pub extern "C" fn strip_prompt_xml_tags(ptr: *const u8, len: usize) -> i32 {
    let Some(text) = read_input(ptr, len) else { return -1 };
    finish_bytes(strip_prompt_xml_tags_inner(&text).into_bytes())
}

#[no_mangle]
pub extern "C" fn parse_ansi_runs(ptr: *const u8, len: usize) -> i32 {
    let Some(text) = read_input(ptr, len) else { return -1 };
    let runs = parse_ansi_runs_inner(&text);
    finish_bytes(serde_json::to_vec(&runs_json(&runs)).unwrap_or_else(|_| b"[]".to_vec()))
}

#[no_mangle]
pub extern "C" fn parse_ansi_lines(ptr: *const u8, len: usize) -> i32 {
    let Some(text) = read_input(ptr, len) else { return -1 };
    let runs = parse_ansi_runs_inner(&text);
    finish_bytes(serde_json::to_vec(&lines_json(&runs)).unwrap_or_else(|_| b"[[]]".to_vec()))
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}
