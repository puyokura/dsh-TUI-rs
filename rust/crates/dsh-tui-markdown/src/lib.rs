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

const TAGS: [&str; 4] = ["commit_analysis", "context", "function_analysis", "pr_analysis"];

fn strip_prompt_xml_tags_inner(content: &str) -> String {
    if !content.contains('<') {
        return trim_js(content).to_string();
    }
    let bytes = content.as_bytes();
    let mut out = String::with_capacity(content.len());
    let mut pos = 0usize;
    while pos < bytes.len() {
        if bytes[pos] != b'<' {
            let next = content[pos..].find('<').map(|index| pos + index).unwrap_or(bytes.len());
            out.push_str(&content[pos..next]);
            pos = next;
            continue;
        }
        let mut matched = None;
        for tag in TAGS {
            let open = format!("<{tag}>");
            if bytes[pos..].starts_with(open.as_bytes()) {
                matched = Some((tag, pos + open.len()));
                break;
            }
        }
        let Some((tag, after_open)) = matched else {
            out.push('<');
            pos += 1;
            continue;
        };
        let close = format!("</{tag}>");
        if let Some(relative) = content[after_open..].find(&close) {
            let mut end = after_open + relative + close.len();
            if bytes.get(end) == Some(&b'\n') {
                end += 1;
            }
            pos = end;
        } else {
            out.push('<');
            pos += 1;
        }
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
