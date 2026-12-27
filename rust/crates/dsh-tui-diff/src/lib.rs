mod myers;
mod patch;

use serde_json::{Map, Value};

struct SyncVec(std::cell::UnsafeCell<Vec<u8>>);
unsafe impl Sync for SyncVec {}
static RESULT: SyncVec = SyncVec(std::cell::UnsafeCell::new(Vec::new()));

fn finish_bytes(bytes: Vec<u8>) -> i32 {
    let result = unsafe { &mut *RESULT.0.get() };
    *result = bytes;
    result.len() as i32
}

fn read_input(ptr: *const u8, len: usize) -> Option<String> {
    if len == 0 {
        return Some(String::new());
    }
    if ptr.is_null() {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes).ok().map(str::to_string)
}

fn changes_json(changes: &[myers::Change]) -> Value {
    Value::Array(
        changes
            .iter()
            .map(|change| {
                let mut item = Map::new();
                item.insert("count".to_string(), Value::Number((change.count as u64).into()));
                item.insert("added".to_string(), Value::Bool(change.added));
                item.insert("removed".to_string(), Value::Bool(change.removed));
                item.insert("value".to_string(), Value::String(change.value.clone()));
                Value::Object(item)
            })
            .collect(),
    )
}

fn option_usize(value: Option<&Value>) -> Option<usize> {
    value.and_then(Value::as_u64).map(|v| v as usize)
}

fn option_timeout(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64)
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
pub extern "C" fn diff_lines(ptr: *const u8, len: usize) -> i32 {
    let Some(text) = read_input(ptr, len) else {
        return -1;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return -1;
    };
    let old = value.get("old").and_then(Value::as_str).unwrap_or("");
    let new = value.get("new").and_then(Value::as_str).unwrap_or("");
    let max_edit = option_usize(value.get("maxEditLength"));
    let timeout = option_timeout(value.get("timeout"));
    let mut result = Map::new();
    match myers::diff_lines(old, new, max_edit, timeout) {
        Some(changes) => {
            result.insert("changes".to_string(), changes_json(&changes));
        }
        None => {
            result.insert("aborted".to_string(), Value::Bool(true));
        }
    }
    finish_bytes(serde_json::to_vec(&Value::Object(result)).unwrap_or_else(|_| b"{}".to_vec()))
}

#[no_mangle]
pub extern "C" fn diff_words(ptr: *const u8, len: usize) -> i32 {
    let Some(text) = read_input(ptr, len) else {
        return -1;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return -1;
    };
    let old = value.get("old").and_then(Value::as_str).unwrap_or("");
    let new = value.get("new").and_then(Value::as_str).unwrap_or("");
    let max_edit = option_usize(value.get("maxEditLength"));
    let timeout = option_timeout(value.get("timeout"));
    let mut result = Map::new();
    match myers::diff_words(old, new, max_edit, timeout) {
        Some(changes) => {
            result.insert("changes".to_string(), changes_json(&changes));
        }
        None => {
            result.insert("aborted".to_string(), Value::Bool(true));
        }
    }
    finish_bytes(serde_json::to_vec(&Value::Object(result)).unwrap_or_else(|_| b"{}".to_vec()))
}

#[no_mangle]
pub extern "C" fn structured_patch(ptr: *const u8, len: usize) -> i32 {
    let Some(text) = read_input(ptr, len) else {
        return -1;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return -1;
    };
    let old_file_name = value.get("oldFileName").and_then(Value::as_str).unwrap_or("");
    let new_file_name = value.get("newFileName").and_then(Value::as_str).unwrap_or("");
    let old_str = value.get("oldStr").and_then(Value::as_str).unwrap_or("");
    let new_str = value.get("newStr").and_then(Value::as_str).unwrap_or("");
    let old_header = value
        .get("oldHeader")
        .and_then(Value::as_str)
        .map(str::to_string);
    let new_header = value
        .get("newHeader")
        .and_then(Value::as_str)
        .map(str::to_string);
    let context = value
        .get("context")
        .and_then(Value::as_i64)
        .map(|v| v.max(0) as usize)
        .unwrap_or(4);
    let max_edit = option_usize(value.get("maxEditLength"));
    let timeout = option_timeout(value.get("timeout"));
    let mut result = Map::new();
    match patch::structured_patch(
        old_file_name,
        new_file_name,
        old_str,
        new_str,
        old_header,
        new_header,
        context,
        max_edit,
        timeout,
    ) {
        Some(patch) => {
            result.insert("patch".to_string(), patch::structured_patch_json(&patch));
        }
        None => {
            result.insert("aborted".to_string(), Value::Bool(true));
        }
    }
    finish_bytes(serde_json::to_vec(&Value::Object(result)).unwrap_or_else(|_| b"{}".to_vec()))
}

#[no_mangle]
pub extern "C" fn parse_patch(ptr: *const u8, len: usize) -> i32 {
    let Some(text) = read_input(ptr, len) else {
        return -1;
    };
    match patch::parse_patch(&text) {
        Ok(list) => finish_bytes(serde_json::to_vec(&Value::Array(list)).unwrap_or_else(|_| b"[]".to_vec())),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}
