mod codex;
mod storage;

use serde_json::{json, Map, Value};

const PREVIEW_CHARS: usize = 400;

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

pub(crate) fn trim_js(value: &str) -> &str {
    value.trim_matches(is_js_whitespace)
}

fn text_of_content(content: Option<&Value>) -> Option<String> {
    match content? {
        Value::String(value) => {
            let trimmed = trim_js(value);
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        Value::Array(blocks) => {
            for block in blocks {
                let Value::Object(record) = block else { continue };
                if record.get("type").and_then(Value::as_str) != Some("text") {
                    continue;
                }
                if let Some(value) = record.get("text").and_then(Value::as_str) {
                    let trimmed = trim_js(value);
                    if !trimmed.is_empty() {
                        return Some(trimmed.to_string());
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn is_human_source(source: Option<&Value>) -> bool {
    match source {
        None | Some(Value::Null) => true,
        Some(Value::Object(record)) => record.get("kind").and_then(Value::as_str) == Some("user"),
        _ => false,
    }
}

fn human_prompt(line: &Value) -> Option<Option<String>> {
    let record = line.as_object()?;
    let data = record.get("data")?;
    let data = data.as_object()?;
    let line_type = record.get("type").and_then(Value::as_str);

    if line_type == Some("user/message") {
        if !is_human_source(data.get("source")) {
            return None;
        }
        return Some(text_of_content(data.get("content")));
    }
    if line_type == Some("agent/inbox/spliced") {
        let inserted = data.get("inserted")?.as_array()?;
        let mut found = false;
        for message in inserted {
            let Some(entry) = message.as_object() else { continue };
            if entry.get("role").and_then(Value::as_str) != Some("user") {
                continue;
            }
            if !is_human_source(entry.get("source")) {
                continue;
            }
            found = true;
            if let Some(text) = text_of_content(entry.get("content")) {
                return Some(Some(text));
            }
        }
        if found {
            return Some(None);
        }
    }
    None
}

fn title_of(line: &Value) -> Option<Value> {
    let record = line.as_object()?;
    if record.get("type").and_then(Value::as_str) != Some("session/title") {
        return None;
    }
    let data = record.get("data")?.as_object()?;
    let text = data.get("title").and_then(Value::as_str)?;
    let trimmed = trim_js(text);
    if trimmed.is_empty() {
        return None;
    }
    let by_provider = data
        .get("source")
        .and_then(Value::as_object)
        .and_then(|source| source.get("kind"))
        .and_then(Value::as_str)
        == Some("provider");
    Some(json!({
        "text": trimmed,
        "source": if by_provider { "auto" } else { "renamed" },
    }))
}

fn model_of(line: &Value) -> Option<String> {
    let record = line.as_object()?;
    let data = record.get("data")?.as_object()?;
    let model = match record.get("type").and_then(Value::as_str) {
        Some("request/header") => data
            .get("header")
            .and_then(Value::as_object)
            .and_then(|header| header.get("config"))
            .and_then(Value::as_object)
            .and_then(|config| config.get("model")),
        Some("request/context") => data.get("model"),
        _ => None,
    };
    match model {
        Some(Value::String(value)) if !value.is_empty() => Some(value.clone()),
        _ => None,
    }
}

fn label_of(line: &Value) -> Option<String> {
    let record = line.as_object()?;
    if record.get("type").and_then(Value::as_str) != Some("subagent/descriptor") {
        return None;
    }
    let data = record.get("data")?.as_object()?;
    let label = data.get("label").and_then(Value::as_str)?;
    let trimmed = trim_js(label);
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn time_of(line: &Value) -> Option<f64> {
    let time = line.as_object()?.get("time")?.as_f64()?;
    if time.is_finite() {
        Some(time)
    } else {
        None
    }
}

fn parse_frame(text: &str) -> Result<Vec<Value>, ()> {
    let mut lines = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let value: Value = serde_json::from_str(line).map_err(|_| ())?;
        if !value.is_object() {
            return Err(());
        }
        lines.push(value);
    }
    Ok(lines)
}

fn truncate_utf16(value: &str, max_units: usize) -> String {
    let mut units = 0usize;
    let mut out = String::new();
    for ch in value.chars() {
        let width = ch.len_utf16();
        if units + width > max_units {
            break;
        }
        out.push(ch);
        units += width;
    }
    out
}

fn first_line_type(lines: &[Value]) -> Option<&str> {
    lines
        .first()
        .and_then(Value::as_object)
        .and_then(|record| record.get("type"))
        .and_then(Value::as_str)
}

fn finish(value: Value) -> i32 {
    let bytes = serde_json::to_vec(&value).unwrap_or_else(|_| b"null".to_vec());
    finish_bytes(bytes)
}

fn finish_bytes(bytes: Vec<u8>) -> i32 {
    let mut bytes = bytes;
    let result = unsafe { &mut *RESULT.0.get() };
    *result = std::mem::take(&mut bytes);
    result.len() as i32
}

fn analyze_head_inner(text: &str) -> Result<Value, ()> {
    let lines = parse_frame(text)?;
    let mut has_human = false;
    let mut first_prompt: Option<String> = None;
    let mut first_title: Option<Value> = None;
    let mut last_title: Option<Value> = None;
    let mut label: Option<String> = None;
    let mut last_model: Option<String> = None;
    for line in &lines {
        if let Some(human) = human_prompt(line) {
            has_human = true;
            if first_prompt.is_none() {
                first_prompt = human;
            }
        }
        if first_title.is_none() {
            first_title = title_of(line);
        }
        if let Some(title) = title_of(line) {
            last_title = Some(title);
        }
        if label.is_none() {
            label = label_of(line);
        }
        if let Some(model) = model_of(line) {
            last_model = Some(model);
        }
    }
    Ok(json!({
        "hasHuman": has_human,
        "firstPrompt": first_prompt,
        "firstTitle": first_title,
        "lastTitle": last_title,
        "label": label,
        "lastModel": last_model,
        "firstLineType": first_line_type(&lines),
        "hasLines": !lines.is_empty(),
    }))
}

fn analyze_tail_inner(text: &str) -> Result<Value, ()> {
    let lines = parse_frame(text)?;
    let mut last_title: Option<Value> = None;
    let mut last_model: Option<String> = None;
    for line in &lines {
        if let Some(title) = title_of(line) {
            last_title = Some(title);
        }
        if let Some(model) = model_of(line) {
            last_model = Some(model);
        }
    }
    Ok(json!({
        "lastTitle": last_title,
        "lastModel": last_model,
    }))
}

fn analyze_suffix_inner(text: &str) -> Result<Value, ()> {
    let lines = parse_frame(text)?;
    let mut title: Option<Value> = None;
    let mut model: Option<String> = None;
    let mut label: Option<String> = None;
    let mut has_human_prompt = false;
    for line in &lines {
        if let Some(value) = title_of(line) {
            title = Some(value);
        }
        if let Some(value) = model_of(line) {
            model = Some(value);
        }
        if let Some(value) = label_of(line) {
            label = Some(value);
        }
        if human_prompt(line).is_some() {
            has_human_prompt = true;
        }
    }
    Ok(json!({
        "title": title,
        "model": model,
        "label": label,
        "hasHumanPrompt": has_human_prompt,
    }))
}

fn analyze_latest_inner(text: &str) -> Result<Value, ()> {
    let lines = parse_frame(text)?;
    let mut title: Option<Value> = None;
    let mut model: Option<String> = None;
    for line in &lines {
        if let Some(value) = title_of(line) {
            title = Some(value);
        }
        if let Some(value) = model_of(line) {
            model = Some(value);
        }
    }
    Ok(json!({
        "title": title,
        "model": model,
        "firstLineType": first_line_type(&lines),
        "hasLines": !lines.is_empty(),
    }))
}

fn analyze_first_prompt_inner(text: &str) -> Result<Value, ()> {
    let lines = parse_frame(text)?;
    let mut has_human = false;
    let mut first_prompt: Option<String> = None;
    for line in &lines {
        if let Some(human) = human_prompt(line) {
            has_human = true;
            if first_prompt.is_none() && human.is_some() {
                first_prompt = human;
            }
        }
    }
    Ok(json!({
        "hasHumanPrompt": has_human,
        "firstPrompt": first_prompt,
        "firstLineType": first_line_type(&lines),
        "hasLines": !lines.is_empty(),
    }))
}

fn preview_entries_inner(text: &str, limit: i32) -> Result<Value, ()> {
    let lines = parse_frame(text)?;
    let mut entries: Vec<Value> = Vec::new();
    for line in &lines {
        let Some(record) = line.as_object() else { continue };
        let Some(data) = record.get("data").and_then(Value::as_object) else { continue };
        let line_type = record.get("type").and_then(Value::as_str);
        let mut push = |role: &str, text: String, at: Option<f64>| {
            let mut entry = Map::new();
            entry.insert("role".to_string(), Value::String(role.to_string()));
            entry.insert("text".to_string(), Value::String(text));
            if let Some(at) = at {
                entry.insert("at".to_string(), json!(at));
            }
            entries.push(Value::Object(entry));
        };
        if line_type == Some("user/message") {
            if !is_human_source(data.get("source")) {
                continue;
            }
            if let Some(text) = text_of_content(data.get("content")) {
                push("user", truncate_utf16(&text, PREVIEW_CHARS), time_of(line));
            }
            continue;
        }
        if line_type == Some("assistant/message") {
            let Some(message) = data.get("message").and_then(Value::as_object) else { continue };
            if let Some(text) = text_of_content(message.get("content")) {
                push("assistant", truncate_utf16(&text, PREVIEW_CHARS), time_of(line));
            }
        }
    }
    if limit > 0 && entries.len() > limit as usize {
        let drop = entries.len() - limit as usize;
        entries.drain(0..drop);
    }
    Ok(json!({ "entries": entries }))
}

const ZSTD_MAGIC: u32 = 0xfd2f_b528;

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(
        slice[0] as u32
            | ((slice[1] as u32) << 8)
            | ((slice[2] as u32) << 16)
            | ((slice[3] as u32) << 24),
    )
}

fn frame_end_bytes(bytes: &[u8], start: usize) -> Option<usize> {
    let mut at = start;
    if at.checked_add(5)? > bytes.len() || read_u32_le(bytes, at)? != ZSTD_MAGIC {
        return None;
    }
    at += 4;
    let descriptor = bytes[at];
    at += 1;
    let content_size_flag = descriptor >> 6;
    let single_segment = (descriptor >> 5) & 1;
    let has_checksum = (descriptor >> 2) & 1;
    let dictionary_id_flag = descriptor & 3;
    if single_segment == 0 {
        at += 1;
    }
    at += [0usize, 1, 2, 4][dictionary_id_flag as usize];
    at += if content_size_flag == 0 {
        single_segment as usize
    } else {
        [0usize, 2, 4, 8][content_size_flag as usize]
    };
    if at > bytes.len() {
        return None;
    }
    loop {
        if at.checked_add(3)? > bytes.len() {
            return None;
        }
        let header = bytes[at] as u32
            | ((bytes[at + 1] as u32) << 8)
            | ((bytes[at + 2] as u32) << 16);
        at += 3;
        let is_last = header & 1;
        let block_type = (header >> 1) & 3;
        let block_size = (header >> 3) as usize;
        if block_type == 3 {
            return None;
        }
        at = at.checked_add(if block_type == 1 { 1 } else { block_size })?;
        if at > bytes.len() {
            return None;
        }
        if is_last == 1 {
            break;
        }
    }
    if has_checksum == 1 {
        at = at.checked_add(4)?;
    }
    if at <= bytes.len() {
        Some(at)
    } else {
        None
    }
}

fn walk_frames_bytes(bytes: &[u8], from: usize, max_frames: i32) -> Vec<(usize, usize)> {
    let mut frames = Vec::new();
    let mut at = from;
    while at < bytes.len() && (max_frames < 0 || frames.len() < max_frames as usize) {
        match frame_end_bytes(bytes, at) {
            Some(end) => {
                frames.push((at, end));
                at = end;
            }
            None => break,
        }
    }
    frames
}

fn frames_json(frames: &[(usize, usize)]) -> Value {
    Value::Array(
        frames
            .iter()
            .map(|(start, end)| json!([start, end]))
            .collect(),
    )
}

fn read_input(ptr: *const u8, len: usize) -> Result<String, ()> {
    if len == 0 {
        return Ok(String::new());
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes)
        .map(|s| s.to_string())
        .map_err(|_| ())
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
pub extern "C" fn analyze_head(ptr: *const u8, len: usize) -> i32 {
    let Ok(text) = read_input(ptr, len) else { return -1 };
    match analyze_head_inner(&text) {
        Ok(value) => finish(value),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn analyze_tail(ptr: *const u8, len: usize) -> i32 {
    let Ok(text) = read_input(ptr, len) else { return -1 };
    match analyze_tail_inner(&text) {
        Ok(value) => finish(value),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn analyze_suffix(ptr: *const u8, len: usize) -> i32 {
    let Ok(text) = read_input(ptr, len) else { return -1 };
    match analyze_suffix_inner(&text) {
        Ok(value) => finish(value),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn analyze_latest(ptr: *const u8, len: usize) -> i32 {
    let Ok(text) = read_input(ptr, len) else { return -1 };
    match analyze_latest_inner(&text) {
        Ok(value) => finish(value),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn analyze_first_prompt(ptr: *const u8, len: usize) -> i32 {
    let Ok(text) = read_input(ptr, len) else { return -1 };
    match analyze_first_prompt_inner(&text) {
        Ok(value) => finish(value),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn preview_entries(ptr: *const u8, len: usize, limit: i32) -> i32 {
    let Ok(text) = read_input(ptr, len) else { return -1 };
    match preview_entries_inner(&text, limit) {
        Ok(value) => finish(value),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn walk_frames(ptr: *const u8, len: usize, from: usize, max_frames: i32) -> i32 {
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let frames = walk_frames_bytes(bytes, from, max_frames);
    finish(frames_json(&frames))
}

#[no_mangle]
pub extern "C" fn resync_frames(ptr: *const u8, len: usize) -> i32 {
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    if bytes.len() >= 4 {
        for at in 0..=bytes.len() - 4 {
            if read_u32_le(bytes, at) == Some(ZSTD_MAGIC) {
                let frames = walk_frames_bytes(bytes, at, -1);
                if frames.last().is_some_and(|(_, end)| *end == bytes.len()) {
                    return finish(frames_json(&frames));
                }
            }
        }
    }
    finish(Value::Array(Vec::new()))
}

#[no_mangle]
pub extern "C" fn codex_preview(
    ptr: *const u8,
    len: usize,
    session_ptr: *const u8,
    session_len: usize,
) -> i32 {
    let Ok(text) = read_input(ptr, len) else { return -1 };
    let Ok(session_id) = read_input(session_ptr, session_len) else { return -1 };
    finish(codex::analyze(&text, &session_id))
}

#[no_mangle]
pub extern "C" fn decode_storage_record(ptr: *const u8, len: usize) -> i32 {
    let Ok(text) = read_input(ptr, len) else { return -1 };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return -1;
    };
    match storage::decode_record(&value) {
        Ok(events) => finish(Value::Array(events)),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn storage_record_member_count(ptr: *const u8, len: usize) -> i32 {
    let Ok(text) = read_input(ptr, len) else { return -1 };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return -1;
    };
    match storage::member_count(&value) {
        Ok(count) => finish(Value::Number((count as u64).into())),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn filter_events(
    ptr: *const u8,
    len: usize,
    count: usize,
    scanned: f64,
    collected: f64,
    max_events: f64,
    max_scanned: f64,
    skip_below_seq: f64,
) -> i32 {
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    match storage::filter_events(
        bytes,
        count,
        scanned,
        collected,
        max_events,
        max_scanned,
        skip_below_seq,
    ) {
        Ok(bytes) => finish_bytes(bytes),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}
