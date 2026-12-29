use serde_json::{Map, Value};
use unicode_segmentation::UnicodeSegmentation;
use dsh_tui_text::string_width_plain;

mod wrap;
mod input;
mod text;
mod keypress;
mod parser;

struct SyncVec(std::cell::UnsafeCell<Vec<u8>>);
unsafe impl Sync for SyncVec {}
static RESULT: SyncVec = SyncVec(std::cell::UnsafeCell::new(Vec::new()));

const RESET_OPEN: &str = "\x1b[0m";
const LINK_PREFIX: &str = "\x1b]8;";
const LINK_END_BEL: &str = "\x1b]8;;\x07";
const LINK_END_ST: &str = "\x1b]8;;\x1b\\";
const LINK_END_C1ST: &str = "\x1b]8;;\u{9c}";

#[derive(Clone, Debug, PartialEq, Eq)]
struct AnsiCode {
    code: String,
    end_code: String,
}

#[derive(Clone, Debug)]
enum Token {
    Ansi(AnsiCode),
    Control(String),
    Char(String),
}

#[derive(Clone, Debug)]
struct Run {
    styles: Vec<AnsiCode>,
    graphemes: Vec<String>,
}

fn is_link_end_code(code: &str) -> bool {
    code == LINK_END_BEL || code == LINK_END_ST || code == LINK_END_C1ST
}

fn normalize_link_end_code(end_code: &str) -> String {
    let bytes = end_code.as_bytes();
    if bytes.get(0) == Some(&0x1b) && bytes.get(1) == Some(&b']') && is_link_end_code(end_code) {
        LINK_END_BEL.to_string()
    } else {
        end_code.to_string()
    }
}

fn is_end_code(code: &str) -> bool {
    matches!(
        code,
        "\x1b[0m"
            | "\x1b[22m"
            | "\x1b[23m"
            | "\x1b[24m"
            | "\x1b[55m"
            | "\x1b[27m"
            | "\x1b[28m"
            | "\x1b[29m"
            | "\x1b[39m"
            | "\x1b[49m"
            | "\x1b[59m"
    ) || is_link_end_code(code)
}

fn get_end_code(code: &str) -> String {
    if is_end_code(code) {
        return code.to_string();
    }
    if code.starts_with(LINK_PREFIX) {
        if code.ends_with("\x1b\\") {
            return LINK_END_ST.to_string();
        }
        if code.ends_with('\u{9c}') {
            return LINK_END_C1ST.to_string();
        }
        return LINK_END_BEL.to_string();
    }
    let body = if code.starts_with("\x1b[") {
        &code[2..]
    } else if code.len() >= 2 {
        &code[2..]
    } else {
        ""
    };
    if body.starts_with("38") {
        return "\x1b[39m".to_string();
    }
    if body.starts_with("48") {
        return "\x1b[49m".to_string();
    }
    if body.starts_with("58") {
        return "\x1b[59m".to_string();
    }
    let mut digits = String::new();
    for ch in body.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else {
            break;
        }
    }
    if digits.is_empty() {
        return RESET_OPEN.to_string();
    }
    let number = digits.parse::<u32>().unwrap_or(u32::MAX);
    let close = match number {
        0 => 0,
        1 | 2 => 22,
        3 => 23,
        4 => 24,
        7 => 27,
        8 => 28,
        9 => 29,
        53 => 55,
        30..=37 | 90..=97 => 39,
        40..=47 | 100..=107 => 49,
        58 => 59,
        _ => 0,
    };
    format!("\x1b[{close}m")
}

fn is_intensity_code(code: &AnsiCode) -> bool {
    code.code == "\x1b[1m" || code.code == "\x1b[2m"
}

fn reduce_incremental(codes: &mut Vec<AnsiCode>, code: &AnsiCode) {
    if code.code == RESET_OPEN {
        codes.clear();
        return;
    }
    if is_end_code(&code.code) {
        let end_code = normalize_link_end_code(&code.code);
        codes.retain(|active| normalize_link_end_code(&active.end_code) != end_code);
        return;
    }
    if is_intensity_code(code) {
        if !codes
            .iter()
            .any(|active| active.code == code.code && active.end_code == code.end_code)
        {
            codes.push(code.clone());
        }
        return;
    }
    let end_code = normalize_link_end_code(&code.end_code);
    codes.retain(|active| normalize_link_end_code(&active.end_code) != end_code);
    codes.push(code.clone());
}

fn reduce_ansi_codes(codes: &[AnsiCode]) -> Vec<AnsiCode> {
    let mut reduced = Vec::new();
    for code in codes {
        reduce_incremental(&mut reduced, code);
    }
    reduced
}

fn undo_ansi_codes(codes: &[AnsiCode]) -> Vec<AnsiCode> {
    let mut reduced = reduce_ansi_codes(codes);
    reduced.reverse();
    reduced
        .into_iter()
        .map(|code| AnsiCode {
            code: code.end_code.clone(),
            end_code: code.end_code,
        })
        .collect()
}

fn compute_diff_ansi_codes(from: &[AnsiCode], to: &[AnsiCode]) -> Vec<AnsiCode> {
    let end_codes_in_to: std::collections::HashSet<String> =
        to.iter().map(|code| normalize_link_end_code(&code.end_code)).collect();
    let start_codes_in_to: std::collections::HashSet<&str> =
        to.iter().map(|code| code.code.as_str()).collect();
    let start_codes_in_from: std::collections::HashSet<&str> =
        from.iter().map(|code| code.code.as_str()).collect();
    let styles_to_undo: Vec<AnsiCode> = from
        .iter()
        .filter(|code| {
            if is_intensity_code(code) {
                !start_codes_in_to.contains(code.code.as_str())
            } else {
                !end_codes_in_to.contains(&normalize_link_end_code(&code.end_code))
            }
        })
        .cloned()
        .collect();
    let undoes_intensity = styles_to_undo.iter().any(is_intensity_code);
    let mut result = undo_ansi_codes(&styles_to_undo);
    for code in to {
        if !start_codes_in_from.contains(code.code.as_str())
            || (undoes_intensity && is_intensity_code(code))
        {
            result.push(code.clone());
        }
    }
    result
}

fn skip_chars(text: &str, count: usize) -> usize {
    let mut offset = 0usize;
    for _ in 0..count {
        let Some(ch) = text[offset..].chars().next() else {
            break;
        };
        offset += ch.len_utf8();
    }
    offset
}

fn find_osc_terminator_end(text: &str, start: usize) -> Option<usize> {
    let mut index = start;
    while index < text.len() {
        let ch = text[index..].chars().next()?;
        if ch == '\x07' || ch == '\u{9c}' {
            return Some(index + ch.len_utf8());
        }
        if ch == '\x1b' && text[index + 1..].starts_with('\\') {
            return Some(index + 2);
        }
        index += ch.len_utf8();
    }
    None
}

fn parse_link_code(text: &str, offset: usize) -> Option<String> {
    let slice = &text[offset..];
    if !slice.starts_with(LINK_PREFIX) {
        return None;
    }
    let params_end = slice[LINK_PREFIX.len()..].find(';')? + LINK_PREFIX.len();
    let end = find_osc_terminator_end(slice, params_end + 1)?;
    Some(slice[..end].to_string())
}

fn parse_osc_sequence(text: &str, offset: usize) -> Option<String> {
    let slice = &text[offset..];
    let start = skip_chars(slice, 2);
    let end = find_osc_terminator_end(slice, start)?;
    Some(slice[..end].to_string())
}

fn find_sgr_end(text: &str, offset: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut index = offset + 2;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'm' {
            return Some(index);
        }
        if byte == b';' || byte == b':' || byte.is_ascii_digit() {
            index += 1;
            continue;
        }
        break;
    }
    None
}

fn split_compound_sgr(code: &str) -> Vec<String> {
    if !code.contains(';') {
        return vec![code.to_string()];
    }
    let inner = if code.len() >= 3 { &code[2..code.len() - 1] } else { "" };
    let parts: Vec<&str> = inner.split(';').collect();
    let mut result = Vec::new();
    let mut index = 0usize;
    while index < parts.len() {
        let raw = parts[index];
        if raw.contains(':') {
            result.push(raw.to_string());
            index += 1;
            continue;
        }
        if raw == "38" || raw == "48" || raw == "58" {
            if index + 2 < parts.len() && parts[index + 1] == "5" {
                result.push(parts[index..index + 3].join(";"));
                index += 3;
                continue;
            }
            if index + 4 < parts.len() && parts[index + 1] == "2" {
                result.push(parts[index..index + 5].join(";"));
                index += 5;
                continue;
            }
        }
        result.push(raw.to_string());
        index += 1;
    }
    result
        .into_iter()
        .map(|part| format!("\x1b[{part}m"))
        .collect()
}

fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut code_end = 0usize;
    for (index, segment) in text.grapheme_indices(true) {
        if index < code_end {
            continue;
        }
        let first = segment.chars().next().unwrap_or('\0');
        if first == '\x1b' || first == '\u{9b}' {
            let next_index = index + segment.len();
            let next = text[next_index..].chars().next();
            let mut consumed: Option<String> = None;
            match next {
                Some(']') => {
                    if let Some(code) = parse_link_code(text, index) {
                        let end_code = get_end_code(&code);
                        tokens.push(Token::Ansi(AnsiCode {
                            code: code.clone(),
                            end_code,
                        }));
                        consumed = Some(code);
                    } else if let Some(code) = parse_osc_sequence(text, index) {
                        tokens.push(Token::Control(code.clone()));
                        consumed = Some(code);
                    }
                }
                Some('[') => {
                    if let Some(end) = find_sgr_end(text, index) {
                        let code = &text[index..end + 1];
                        for individual in split_compound_sgr(code) {
                            let end_code = get_end_code(&individual);
                            tokens.push(Token::Ansi(AnsiCode {
                                code: individual,
                                end_code,
                            }));
                        }
                        consumed = Some(code.to_string());
                    }
                }
                _ => {}
            }
            if let Some(code) = consumed {
                code_end = index + code.len();
                continue;
            }
        }
        tokens.push(Token::Char(segment.to_string()));
    }
    tokens
}

fn styles_equal(a: &[AnsiCode], b: &[AnsiCode]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b.iter())
        .all(|(left, right)| left.code == right.code)
}

fn cluster_ansi_line_inner(text: &str) -> (Vec<Run>, Vec<AnsiCode>) {
    let tokens = tokenize(text);
    let mut active: Vec<AnsiCode> = Vec::new();
    let mut runs: Vec<Run> = Vec::new();
    let mut current_styles: Option<Vec<AnsiCode>> = None;
    let mut current_chars = String::new();
    let mut trailing: Vec<AnsiCode> = Vec::new();

    let flush = |styles: &[AnsiCode], chars: &str, runs: &mut Vec<Run>| {
        if chars.is_empty() {
            return;
        }
        let graphemes: Vec<String> = chars.graphemes(true).map(str::to_string).collect();
        if graphemes.is_empty() {
            return;
        }
        runs.push(Run {
            styles: styles.to_vec(),
            graphemes,
        });
    };

    for token in tokens {
        match token {
            Token::Ansi(code) => reduce_incremental(&mut active, &code),
            Token::Control(_) => {}
            Token::Char(value) => {
                let same = current_styles
                    .as_ref()
                    .map(|styles| styles_equal(styles, &active))
                    .unwrap_or(false);
                if !same {
                    if let Some(styles) = &current_styles {
                        flush(styles, &current_chars, &mut runs);
                    }
                    current_chars.clear();
                    current_styles = Some(active.clone());
                }
                current_chars.push_str(&value);
                trailing = active.clone();
            }
        }
    }
    if let Some(styles) = &current_styles {
        flush(styles, &current_chars, &mut runs);
    }
    (runs, trailing)
}

fn code_pair_json(code: &AnsiCode) -> Value {
    Value::Array(vec![
        Value::String(code.code.clone()),
        Value::String(code.end_code.clone()),
    ])
}

fn is_end_code_pair(code: &AnsiCode) -> bool {
    code.code == code.end_code
}

fn filter_start_codes(codes: Vec<AnsiCode>) -> Vec<AnsiCode> {
    codes
        .into_iter()
        .filter(|code| !is_end_code_pair(code))
        .collect()
}

fn ansi_codes_to_string(codes: &[AnsiCode]) -> String {
    let mut seen = std::collections::HashSet::new();
    let mut result = String::new();
    for code in codes {
        if seen.insert(code.code.as_str()) {
            result.push_str(&code.code);
        }
    }
    result
}

fn slice_ansi_inner(text: &str, start: i64, end: Option<i64>) -> String {
    let tokens = tokenize(text);
    let mut active: Vec<AnsiCode> = Vec::new();
    let mut position: i64 = 0;
    let mut result = String::new();
    let mut include = false;

    for token in tokens {
        let width = match &token {
            Token::Ansi(_) | Token::Control(_) => 0,
            Token::Char(value) => string_width_plain(value) as i64,
        };
        if let Some(end) = end {
            if position >= end {
                let is_ansi = matches!(token, Token::Ansi(_));
                if is_ansi || width > 0 || !include {
                    break;
                }
            }
        }
        match token {
            Token::Ansi(code) => {
                if include {
                    result.push_str(&code.code);
                }
                active.push(code);
            }
            Token::Control(code) => {
                if !include && position >= start {
                    if start > 0 && width == 0 {
                        continue;
                    }
                    include = true;
                    active = filter_start_codes(reduce_ansi_codes(&active));
                    result = ansi_codes_to_string(&active);
                }
                if include {
                    result.push_str(&code);
                }
                position += width;
            }
            Token::Char(value) => {
                if !include && position >= start {
                    if start > 0 && width == 0 {
                        continue;
                    }
                    include = true;
                    active = filter_start_codes(reduce_ansi_codes(&active));
                    result = ansi_codes_to_string(&active);
                }
                if include {
                    result.push_str(&value);
                }
                position += width;
            }
        }
    }

    let active_start_codes = filter_start_codes(reduce_ansi_codes(&active));
    result.push_str(&ansi_codes_to_string(&undo_ansi_codes(&active_start_codes)));
    result
}

fn styles_json(styles: &[AnsiCode]) -> Value {
    Value::Array(styles.iter().map(code_pair_json).collect())
}

fn cluster_json(runs: &[Run], trailing: &[AnsiCode]) -> Value {
    let mut object = Map::new();
    object.insert(
        "runs".to_string(),
        Value::Array(
            runs.iter()
                .map(|run| {
                    let mut item = Map::new();
                    item.insert("styles".to_string(), styles_json(&run.styles));
                    item.insert(
                        "graphemes".to_string(),
                        Value::Array(
                            run.graphemes
                                .iter()
                                .map(|value| Value::String(value.clone()))
                                .collect(),
                        ),
                    );
                    Value::Object(item)
                })
                .collect(),
        ),
    );
    object.insert("trailing".to_string(), styles_json(trailing));
    Value::Object(object)
}

fn parse_code_pairs(value: Option<&Value>) -> Option<Vec<AnsiCode>> {
    let array = value?.as_array()?;
    let mut result = Vec::with_capacity(array.len());
    for item in array {
        let pair = item.as_array()?;
        if pair.len() != 2 {
            return None;
        }
        let code = pair[0].as_str()?;
        let end_code = pair[1].as_str()?;
        result.push(AnsiCode {
            code: code.to_string(),
            end_code: end_code.to_string(),
        });
    }
    Some(result)
}

fn read_bytes<'a>(ptr: *const u8, len: usize) -> Option<&'a [u8]> {
    if len == 0 {
        return Some(&[]);
    }
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { std::slice::from_raw_parts(ptr, len) })
}

fn finish_bytes(bytes: Vec<u8>) -> i32 {
    let result = unsafe { &mut *RESULT.0.get() };
    *result = bytes;
    result.len() as i32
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
pub extern "C" fn cluster_ansi_line(ptr: *const u8, len: usize) -> i32 {
    let Some(bytes) = read_bytes(ptr, len) else {
        return -1;
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let (runs, trailing) = cluster_ansi_line_inner(text);
    let value = cluster_json(&runs, &trailing);
    match serde_json::to_vec(&value) {
        Ok(encoded) => finish_bytes(encoded),
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn diff_ansi_codes(ptr: *const u8, len: usize) -> i32 {
    let Some(bytes) = read_bytes(ptr, len) else {
        return -1;
    };
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
        return -1;
    };
    let Some(from) = parse_code_pairs(value.get("from")) else {
        return -1;
    };
    let Some(to) = parse_code_pairs(value.get("to")) else {
        return -1;
    };
    let diff = compute_diff_ansi_codes(&from, &to);
    match serde_json::to_vec(&styles_json(&diff)) {
        Ok(encoded) => finish_bytes(encoded),
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn slice_ansi(
    ptr: *const u8,
    len: usize,
    start: i32,
    end: i32,
    has_end: i32,
) -> i32 {
    let Some(bytes) = read_bytes(ptr, len) else {
        return -1;
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let end = if has_end != 0 { Some(end as i64) } else { None };
    finish_bytes(slice_ansi_inner(text, start as i64, end).into_bytes())
}

#[no_mangle]
pub extern "C" fn wrap_ansi(
    ptr: *const u8,
    len: usize,
    columns: i32,
    hard: i32,
    word_wrap: i32,
    trim: i32,
) -> i32 {
    if columns <= 0 {
        return -1;
    }
    let Some(bytes) = read_bytes(ptr, len) else {
        return -1;
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let result = wrap::wrap_ansi_inner(text, columns as usize, hard != 0, word_wrap != 0, trim != 0);
    finish_bytes(result.into_bytes())
}

fn read_utf16(ptr: *const u8, units: usize) -> Vec<u16> {
    if units == 0 || ptr.is_null() {
        return Vec::new();
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, units * 2) };
    let mut result = Vec::with_capacity(units);
    for index in 0..units {
        result.push(bytes[index * 2] as u16 | ((bytes[index * 2 + 1] as u16) << 8));
    }
    result
}

#[no_mangle]
pub extern "C" fn tokenize_input(
    input_ptr: *const u8,
    input_units: usize,
    state: i32,
    flush: i32,
    x10_mouse: i32,
    split_input_controls: i32,
) -> i32 {
    let data = read_utf16(input_ptr, input_units);
    let result = input::tokenize_input_json(
        &data,
        state,
        flush != 0,
        x10_mouse != 0,
        split_input_controls != 0,
    );
    finish_bytes(result)
}

#[no_mangle]
pub extern "C" fn parse_ansi_text(ptr: *const u8, len: usize) -> i32 {
    let Some(bytes) = read_bytes(ptr, len) else {
        return -1;
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    finish_bytes(text::parse_ansi_text_json(text))
}

#[no_mangle]
pub extern "C" fn parse_ansi_tokens(ptr: *const u8, len: usize) -> i32 {
    let Some(bytes) = read_bytes(ptr, len) else {
        return -1;
    };
    let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
        return -1;
    };
    let Some(result) = parser::parse_tokens_json(&value) else {
        return -1;
    };
    match serde_json::to_vec(&result) {
        Ok(encoded) => finish_bytes(encoded),
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn parse_keypress(ptr: *const u8, len: usize, kitty_event_types: i32) -> i32 {
    let Some(bytes) = read_bytes(ptr, len) else {
        return -1;
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    finish_bytes(keypress::parse_keypress_json(text, kitty_event_types != 0))
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}
