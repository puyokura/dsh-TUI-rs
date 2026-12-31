mod activity_text;
mod claude;
mod diagnostics;
mod grep;
mod jobs;
mod kernels;
mod line_slice;
mod live_output;
mod mentions;
mod overlap;
mod sanitize;
mod zstd_frames;

struct SyncVec(std::cell::UnsafeCell<Vec<u8>>);
unsafe impl Sync for SyncVec {}
static RESULT: SyncVec = SyncVec(std::cell::UnsafeCell::new(Vec::new()));

pub(crate) fn is_js_whitespace(c: char) -> bool {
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

pub(crate) fn is_ascii_js_whitespace(byte: u8) -> bool {
    matches!(byte, 0x09..=0x0d | 0x20)
}

pub(crate) fn trim_end_js(value: &str) -> &str {
    let bytes = value.as_bytes();
    let mut end = bytes.len();
    while end > 0 {
        let byte = bytes[end - 1];
        if byte < 0x80 {
            if !is_ascii_js_whitespace(byte) {
                break;
            }
            end -= 1;
        } else {
            let ch = value[..end].chars().next_back().unwrap();
            if !is_js_whitespace(ch) {
                break;
            }
            end -= ch.len_utf8();
        }
    }
    &value[..end]
}

fn finish_bytes(bytes: Vec<u8>) -> i32 {
    let mut bytes = bytes;
    let result = unsafe { &mut *RESULT.0.get() };
    *result = std::mem::take(&mut bytes);
    result.len() as i32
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

fn read_bytes<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }
}

/// Read a caller-owned UTF-8 string without rescanning the whole payload.
/// The TS bridge validates `isWellFormed()` before encoding; debug builds keep
/// the contract check without paying for it in the release WASM hot path.
fn read_str_utf8<'a>(ptr: *const u8, len: usize) -> &'a str {
    let bytes = read_bytes(ptr, len);
    debug_assert!(std::str::from_utf8(bytes).is_ok());
    unsafe { std::str::from_utf8_unchecked(bytes) }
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
pub extern "C" fn activity_output_tail_lines(ptr: *const u8, len: usize, max_lines: i32) -> i32 {
    let text = read_str_utf8(ptr, len);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    finish_bytes(encode_lines(kernels::activity_output_lines(text, max_lines)))
}

#[no_mangle]
pub extern "C" fn activity_file_tail_lines(ptr: *const u8, len: usize, max_lines: i32) -> i32 {
    let text = read_str_utf8(ptr, len);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    finish_bytes(encode_lines(kernels::activity_file_tail_lines(text, max_lines)))
}

#[no_mangle]
pub extern "C" fn activity_output_tail_lines_utf16(
    ptr: *const u8,
    units: usize,
    max_lines: i32,
) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    match kernels::activity_output_lines_utf16(bytes, max_lines) {
        Ok(lines) => finish_bytes(encode_utf16_lines(lines)),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn activity_file_tail_lines_utf16(
    ptr: *const u8,
    units: usize,
    max_lines: i32,
) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    match kernels::activity_file_tail_lines_utf16(bytes, max_lines) {
        Ok(lines) => finish_bytes(encode_utf16_lines(lines)),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn activity_commit_lines(
    ptr: *const u8,
    len: usize,
    max_events: i32,
    max_chars: i32,
) -> i32 {
    let text = read_str_utf8(ptr, len);
    let max_events = if max_events > 0 { max_events as usize } else { 0 };
    let max_chars = if max_chars > 0 { max_chars as usize } else { 0 };
    finish_bytes(encode_lines(kernels::activity_commit_lines(
        text,
        max_events,
        max_chars,
    )))
}

#[no_mangle]
pub extern "C" fn activity_commit_lines_utf16(
    ptr: *const u8,
    units: usize,
    max_events: i32,
    max_chars: i32,
) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    let max_events = if max_events > 0 { max_events as usize } else { 0 };
    let max_chars = if max_chars > 0 { max_chars as usize } else { 0 };
    match kernels::activity_commit_lines_utf16(bytes, max_events, max_chars) {
        Ok(lines) => finish_bytes(encode_utf16_lines(lines)),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn activity_stream_split(
    ptr: *const u8,
    len: usize,
    max_lines: i32,
    max_chars: i32,
) -> i32 {
    let text = read_str_utf8(ptr, len);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    let max_chars = if max_chars > 0 { max_chars as usize } else { 0 };
    let split = kernels::activity_stream_split(text, max_lines, max_chars);
    let mut out =
        Vec::with_capacity(1 + 4 + split.first.len() + 4 + 4 + split.rest.len() + split.middle.len() * 4);
    out.push(u8::from(split.has_newline));
    push_u32_le(&mut out, split.first.len());
    out.extend_from_slice(split.first.as_bytes());
    push_u32_le(&mut out, split.total_middle);
    out.extend_from_slice(&(split.middle.len() as u32).to_le_bytes());
    for line in split.middle {
        push_u32_le(&mut out, line.len());
        out.extend_from_slice(line.as_bytes());
    }
    push_u32_le(&mut out, split.rest.len());
    out.extend_from_slice(split.rest.as_bytes());
    finish_bytes(out)
}

#[no_mangle]
pub extern "C" fn activity_stream_split_utf16(
    ptr: *const u8,
    units: usize,
    max_lines: i32,
    max_chars: i32,
) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    let max_chars = if max_chars > 0 { max_chars as usize } else { 0 };
    let Ok(split) = kernels::activity_stream_split_utf16(bytes, max_lines, max_chars) else {
        return -1;
    };
    let mut out = Vec::with_capacity(
        1 + 4
            + split.first.len()
            + 4
            + 4
            + split.rest.len()
            + split.middle.iter().map(|line| 4 + line.len()).sum::<usize>(),
    );
    out.push(u8::from(split.has_newline));
    push_u32_le(&mut out, split.first.len());
    out.extend_from_slice(&split.first);
    push_u32_le(&mut out, split.total_middle);
    push_u32_le(&mut out, split.middle.len());
    for line in split.middle {
        push_u32_le(&mut out, line.len());
        out.extend_from_slice(&line);
    }
    push_u32_le(&mut out, split.rest.len());
    out.extend_from_slice(&split.rest);
    finish_bytes(out)
}

#[no_mangle]
pub extern "C" fn preview_flat_prefix_utf16(ptr: *const u8, units: usize, limit: f64) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    let result = kernels::preview_flat_prefix_utf16(bytes, limit);
    let mut out = Vec::with_capacity(result.len() * 2);
    for unit in result {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    finish_bytes(out)
}

#[no_mangle]
pub extern "C" fn preview_flat_capped_utf16(ptr: *const u8, units: usize, limit: f64) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    match kernels::preview_flat_capped_utf16(bytes, limit) {
        Ok(result) => {
            let mut out = Vec::with_capacity(result.len() * 2);
            for unit in result {
                out.extend_from_slice(&unit.to_le_bytes());
            }
            finish_bytes(out)
        }
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn preview_indented_utf8(ptr: *const u8, len: usize, limit: f64) -> i32 {
    let text = read_str_utf8(ptr, len);
    match kernels::preview_indented_utf8(text, limit) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn preview_indented_utf16(ptr: *const u8, units: usize, limit: f64) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    match kernels::preview_indented_utf16(bytes, limit) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn estimate_tokens_fraction(ptr: *const u8, units: usize) -> f64 {
    let bytes = read_bytes(ptr, units * 2);
    kernels::estimate_tokens_fraction_utf16(bytes)
}

#[no_mangle]
pub extern "C" fn semver_compare(
    left_ptr: *const u8,
    left_len: usize,
    right_ptr: *const u8,
    right_len: usize,
) -> i32 {
    let Ok(left) = read_input(left_ptr, left_len) else { return 2 };
    let Ok(right) = read_input(right_ptr, right_len) else { return 2 };
    kernels::semver_compare(&left, &right)
}

fn finish_text(text: String) -> i32 {
    finish_bytes(text.into_bytes())
}

#[no_mangle]
pub extern "C" fn activity_sanitize_fragment_utf16(ptr: *const u8, units: usize) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    if activity_text::fragment_is_clean_utf16(bytes) {
        return -2;
    }
    let result = activity_text::sanitize_fragment_utf16(bytes);
    let mut out = Vec::with_capacity(result.len() * 2);
    for unit in result {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    finish_bytes(out)
}

#[no_mangle]
pub extern "C" fn activity_sanitize_fragment_shorten_utf16(
    ptr: *const u8,
    units: usize,
    limit: f64,
) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    match activity_text::sanitize_shorten_utf16(bytes, limit) {
        Ok(result) => {
            let mut out = Vec::with_capacity(result.len() * 2);
            for unit in result {
                out.extend_from_slice(&unit.to_le_bytes());
            }
            finish_bytes(out)
        }
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn activity_extract_narration_utf16(ptr: *const u8, units: usize) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    match activity_text::extract_narration_utf16(bytes) {
        Ok(result) => {
            let mut out = Vec::with_capacity(result.len() * 2);
            for unit in result {
                out.extend_from_slice(&unit.to_le_bytes());
            }
            finish_bytes(out)
        }
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn activity_shorten(ptr: *const u8, len: usize, limit: f64) -> i32 {
    let value = read_str_utf8(ptr, len);
    match activity_text::shorten(value, limit) {
        Ok(text) => finish_text(text),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn claude_parse_hand_back(ptr: *const u8, len: usize) -> i32 {
    let text = read_str_utf8(ptr, len);
    finish_bytes(claude::parse_hand_back(text))
}

#[no_mangle]
pub extern "C" fn claude_parse_hand_back_utf16(ptr: *const u8, units: usize) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    match claude::parse_hand_back_utf16(bytes) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn claude_narration_prefix_utf16(
    ptr: *const u8,
    units: usize,
    full_line: i32,
) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    match claude::narration_prefix_utf16(bytes, full_line != 0) {
        Ok(claude::NarrationPrefix::None) => {
            let mut out = Vec::with_capacity(5);
            out.push(0u8);
            push_u32_le(&mut out, 0);
            finish_bytes(out)
        }
        Ok(claude::NarrationPrefix::Fallback) => {
            let mut out = Vec::with_capacity(5);
            out.push(2u8);
            push_u32_le(&mut out, 0);
            finish_bytes(out)
        }
        Ok(claude::NarrationPrefix::Text(text)) => {
            let mut out = Vec::with_capacity(5 + text.len() * 2);
            out.push(1u8);
            push_u32_le(&mut out, text.len() * 2);
            for unit in text {
                out.extend_from_slice(&unit.to_le_bytes());
            }
            finish_bytes(out)
        }
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn parse_grep_matches(ptr: *const u8, units: usize) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    match grep::parse(bytes) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn extract_mentions_utf16(ptr: *const u8, units: usize) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    match mentions::parse(bytes) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn append_live_output(
    ptr: *const u8,
    len: usize,
    tail_len: usize,
    tail_breaks: i32,
    tail_dropped: f64,
    max_lines: i32,
    max_chars: i32,
) -> i32 {
    if tail_breaks < 0 || !tail_dropped.is_finite() || tail_dropped < 0.0 {
        return -1;
    }
    let bytes = read_bytes(ptr, len);
    match live_output::append(
        bytes,
        tail_len,
        tail_breaks as usize,
        tail_dropped,
        if max_lines > 0 { max_lines as usize } else { 0 },
        if max_chars > 0 { max_chars as usize } else { 0 },
    ) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn slice_lines_utf8(
    ptr: *const u8,
    len: usize,
    start_line: u32,
    end_line: u32,
    drop_trailing_empty: i32,
) -> i32 {
    let text = read_str_utf8(ptr, len);
    if start_line == 0 || end_line < start_line {
        return -1;
    }
    match line_slice::slice_lines(
        text,
        start_line as usize,
        end_line as usize,
        drop_trailing_empty != 0,
    ) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn slice_lines_utf16(
    ptr: *const u8,
    units: usize,
    start_line: u32,
    end_line: u32,
    drop_trailing_empty: i32,
) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    if start_line == 0 || end_line < start_line {
        return -1;
    }
    match line_slice::slice_lines_utf16(
        bytes,
        start_line as usize,
        end_line as usize,
        drop_trailing_empty != 0,
    ) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn tail_split_lines_utf8(ptr: *const u8, len: usize, max_lines: i32) -> i32 {
    let text = read_str_utf8(ptr, len);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    finish_bytes(encode_lines(kernels::tail_split_lines(text, max_lines)))
}

#[no_mangle]
pub extern "C" fn tail_split_lines_utf16(ptr: *const u8, units: usize, max_lines: i32) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    let Ok(ranges) = kernels::tail_split_lines_utf16(bytes, max_lines) else {
        return -1;
    };
    let mut out = Vec::with_capacity(
        4 + ranges
            .iter()
            .map(|(start, end)| 4 + end - start)
            .sum::<usize>(),
    );
    push_u32_le(&mut out, ranges.len());
    for (start, end) in ranges {
        push_u32_le(&mut out, end - start);
        out.extend_from_slice(&bytes[start..end]);
    }
    finish_bytes(out)
}

#[no_mangle]
pub extern "C" fn zstd_resync_frames(ptr: *const u8, len: usize) -> i32 {
    let bytes = read_bytes(ptr, len);
    match zstd_frames::resync(bytes) {
        Ok(out) => finish_bytes(out),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn diagnostics_clean_line(
    ptr: *const u8,
    len: usize,
    options_ptr: *const u8,
    options_len: usize,
) -> i32 {
    let line = read_bytes(ptr, len);
    let options = read_bytes(options_ptr, options_len);
    match diagnostics::clean(line, options) {
        Ok(text) => finish_bytes(text.into_bytes()),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn activity_cut_to_width(ptr: *const u8, len: usize, max: f64) -> i32 {
    let value = read_str_utf8(ptr, len);
    match activity_text::cut_to_width(value, max) {
        Ok(text) => finish_text(text),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn activity_estimate_tokens(ptr: *const u8, len: usize) -> f64 {
    let value = read_str_utf8(ptr, len);
    activity_text::estimate_tokens(value)
}

#[no_mangle]
pub extern "C" fn text_overlap_suffix_prefix16(
    base_ptr: *const u8,
    base_units: usize,
    delta_ptr: *const u8,
    delta_units: usize,
) -> i32 {
    let base_bytes = read_bytes(base_ptr, base_units * 2);
    let delta_bytes = read_bytes(delta_ptr, delta_units * 2);
    let base: Vec<u16> = base_bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
    let delta: Vec<u16> = delta_bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
    overlap::suffix_prefix(&base, &delta) as i32
}

#[no_mangle]
pub extern "C" fn sanitize_clean_render(ptr: *const u8, len: usize, max_cells: f64) -> i32 {
    let value = read_str_utf8(ptr, len);
    match sanitize::clean_render(value, max_cells) {
        Ok(text) => finish_text(text),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn sanitize_clean_render_summary(ptr: *const u8, len: usize, max_cells: f64) -> i32 {
    let value = read_str_utf8(ptr, len);
    match sanitize::clean_render_parts(value, max_cells) {
        Ok((text, truncated)) => {
            let mut out = Vec::with_capacity(5 + text.len());
            out.push(u8::from(truncated));
            push_u32_le(&mut out, text.len());
            out.extend_from_slice(text.as_bytes());
            finish_bytes(out)
        }
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn sanitize_clean_block(ptr: *const u8, len: usize, max_cells: f64) -> i32 {
    let value = read_str_utf8(ptr, len);
    match sanitize::clean_block(value, max_cells) {
        Ok(lines) => finish_bytes(encode_lines(lines)),
        Err(()) => -1,
    }
}

fn encode_lines(lines: Vec<String>) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + lines.iter().map(|line| 4 + line.len()).sum::<usize>());
    out.extend_from_slice(&(lines.len() as u32).to_le_bytes());
    for line in lines {
        out.extend_from_slice(&(line.len() as u32).to_le_bytes());
        out.extend_from_slice(line.as_bytes());
    }
    out
}

fn encode_utf16_lines(lines: Vec<Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + lines.iter().map(|line| 4 + line.len()).sum::<usize>());
    out.extend_from_slice(&(lines.len() as u32).to_le_bytes());
    for line in lines {
        out.extend_from_slice(&(line.len() as u32).to_le_bytes());
        out.extend_from_slice(&line);
    }
    out
}

#[no_mangle]
pub extern "C" fn jobs_output_tail_lines(ptr: *const u8, len: usize, max_lines: i32) -> i32 {
    let text = read_str_utf8(ptr, len);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    finish_bytes(encode_lines(jobs::output_tail_lines(text, max_lines)))
}

#[no_mangle]
pub extern "C" fn jobs_output_tail_lines_utf16(
    ptr: *const u8,
    units: usize,
    max_lines: i32,
) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    match jobs::output_tail_lines_utf16(bytes, max_lines) {
        Ok(lines) => finish_bytes(encode_utf16_lines(lines)),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn jobs_kernel_output(ptr: *const u8, len: usize, max_lines: i32) -> i32 {
    let text = read_str_utf8(ptr, len);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    let (lines, first_kept_is_first, partial) = jobs::kernel_output_lines(text, max_lines);
    let table = encode_lines(lines);
    let mut out = Vec::with_capacity(table.len() + 5 + partial.len());
    out.extend_from_slice(&table);
    out.push(u8::from(first_kept_is_first));
    out.extend_from_slice(&(partial.len() as u32).to_le_bytes());
    out.extend_from_slice(partial.as_bytes());
    finish_bytes(out)
}

#[no_mangle]
pub extern "C" fn jobs_kernel_output_utf16(
    ptr: *const u8,
    units: usize,
    max_lines: i32,
) -> i32 {
    let bytes = read_bytes(ptr, units * 2);
    let max_lines = if max_lines > 0 { max_lines as usize } else { 0 };
    match jobs::kernel_output_lines_utf16(bytes, max_lines) {
        Ok((lines, first_kept_is_first, partial)) => {
            let mut out = encode_utf16_lines(lines);
            out.push(u8::from(first_kept_is_first));
            push_u32_le(&mut out, partial.len());
            out.extend_from_slice(&partial);
            finish_bytes(out)
        }
        Err(()) => -1,
    }
}

fn encode_command_report(lines: Vec<String>, truncated: bool) -> Vec<u8> {
    let table = encode_lines(lines);
    let mut out = Vec::with_capacity(1 + table.len());
    out.push(u8::from(truncated));
    out.extend_from_slice(&table);
    out
}

fn read_ranges(ptr: *const u8, len: usize) -> Result<Vec<(usize, usize)>, ()> {
    let bytes = read_bytes(ptr, len);
    if bytes.len() < 4 {
        return Err(());
    }
    let count = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
    if count > (bytes.len() - 4) / 8 {
        return Err(());
    }
    let mut ranges = Vec::with_capacity(count);
    let mut offset = 4usize;
    for _ in 0..count {
        let start = u32::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ]) as usize;
        let end = u32::from_le_bytes([
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ]) as usize;
        offset += 8;
        ranges.push((start, end));
    }
    if offset != bytes.len() {
        return Err(());
    }
    Ok(ranges)
}

fn push_u32_le(out: &mut Vec<u8>, value: usize) {
    out.extend_from_slice(&(value as u32).to_le_bytes());
}

fn encode_highlighted_snippet(text: String, highlights: Vec<(usize, usize)>) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + text.len() + highlights.len() * 8);
    push_u32_le(&mut out, text.len());
    out.extend_from_slice(text.as_bytes());
    push_u32_le(&mut out, highlights.len());
    for (start, end) in highlights {
        push_u32_le(&mut out, start);
        push_u32_le(&mut out, end);
    }
    out
}

fn encode_clipped_snippet(segments: Vec<(String, bool)>, width: f64) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + segments.iter().map(|(text, _)| 5 + text.len()).sum::<usize>());
    out.extend_from_slice(&width.to_le_bytes());
    push_u32_le(&mut out, segments.len());
    for (text, highlighted) in segments {
        out.push(u8::from(highlighted));
        push_u32_le(&mut out, text.len());
        out.extend_from_slice(text.as_bytes());
    }
    out
}

#[no_mangle]
pub extern "C" fn sanitize_cap_cells(ptr: *const u8, len: usize, max_cells: f64) -> i32 {
    let value = read_str_utf8(ptr, len);
    match sanitize::cap_cells(value, max_cells) {
        Ok(text) => finish_text(text),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn sanitize_command_report(ptr: *const u8, len: usize, prefix_truncated: i32) -> i32 {
    let value = read_str_utf8(ptr, len);
    match sanitize::command_report(value, prefix_truncated != 0) {
        Ok((lines, truncated)) => finish_bytes(encode_command_report(lines, truncated)),
        Err(()) => -1,
    }
}


#[no_mangle]
pub extern "C" fn sanitize_highlighted_snippet(
    raw_ptr: *const u8,
    raw_len: usize,
    ranges_ptr: *const u8,
    ranges_len: usize,
) -> i32 {
    let raw = read_str_utf8(raw_ptr, raw_len);
    let Ok(ranges) = read_ranges(ranges_ptr, ranges_len) else { return -1 };
    match sanitize::highlighted_snippet(raw, &ranges) {
        Ok((text, highlights)) => finish_bytes(encode_highlighted_snippet(text, highlights)),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn sanitize_clip_highlighted_snippet(
    raw_ptr: *const u8,
    raw_len: usize,
    ranges_ptr: *const u8,
    ranges_len: usize,
    max_cells: f64,
) -> i32 {
    let raw = read_str_utf8(raw_ptr, raw_len);
    let Ok(ranges) = read_ranges(ranges_ptr, ranges_len) else { return -1 };
    match sanitize::clip_highlighted_snippet(raw, &ranges, max_cells) {
        Ok((segments, width)) => finish_bytes(encode_clipped_snippet(segments, width)),
        Err(()) => -1,
    }
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}
