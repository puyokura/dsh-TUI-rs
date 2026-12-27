use dsh_tui_text::{
    code_point_simple_width_value, string_width_plain, string_width_simple_utf16,
    truncate_plain_utf16, truncate_to_width_simple_utf16, truncate_to_width_str,
};

struct SyncVec(std::cell::UnsafeCell<Vec<u8>>);
unsafe impl Sync for SyncVec {}
static RESULT: SyncVec = SyncVec(std::cell::UnsafeCell::new(Vec::new()));

fn finish_bytes(bytes: Vec<u8>) -> i32 {
    let result = unsafe { &mut *RESULT.0.get() };
    *result = bytes;
    result.len() as i32
}

fn bytes_from_utf16<'a>(ptr: *const u8, units: usize) -> &'a [u8] {
    if units == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, units * 2) }
    }
}

#[no_mangle]
pub extern "C" fn string_width_simple(ptr: *const u8, units: usize, start: usize) -> i32 {
    let bytes = bytes_from_utf16(ptr, units);
    string_width_simple_utf16(bytes, units, start) as i32
}

#[no_mangle]
pub extern "C" fn truncate_to_width_simple(ptr: *const u8, units: usize, max_width: i32) -> i32 {
    let bytes = bytes_from_utf16(ptr, units);
    truncate_to_width_simple_utf16(bytes, units, max_width)
}

#[no_mangle]
pub extern "C" fn truncate_plain(ptr: *const u8, units: usize, columns: i32, position: i32) -> i32 {
    let bytes = bytes_from_utf16(ptr, units);
    match truncate_plain_utf16(bytes, units, columns, position) {
        Some(result) => finish_bytes(result),
        None => -1,
    }
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}

#[no_mangle]
pub extern "C" fn string_width_full(ptr: *const u8, len: usize) -> i32 {
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    string_width_plain(text) as i32
}

#[no_mangle]
pub extern "C" fn truncate_to_width_full(ptr: *const u8, len: usize, max_width: i32) -> i32 {
    if max_width < 0 {
        return 0;
    }
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let prefix = truncate_to_width_str(text, max_width as usize);
    prefix.encode_utf16().count() as i32
}

#[no_mangle]
pub extern "C" fn code_point_simple_width(cp: u32) -> i32 {
    code_point_simple_width_value(cp)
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
