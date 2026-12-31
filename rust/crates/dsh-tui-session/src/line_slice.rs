use memchr::memchr_iter;

use crate::kernels::unit_at;

fn push_u32(out: &mut Vec<u8>, value: usize) -> Result<(), ()> {
    let value = u32::try_from(value).map_err(|_| ())?;
    out.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

/// Slice 1-based inclusive line range out of `text`. `drop_trailing_empty`
/// mirrors the IDE selection contract that removes the phantom last line
/// produced by a trailing newline. Returns
/// `[found:u8, line_count:u32, end_line:u32, body_len:u32, body:utf8]`;
/// `line_count` is exact when scanning reached EOF and 0 when the scan
/// stopped after the selected end line.
pub fn slice_lines(
    text: &str,
    start_line: usize,
    end_line: usize,
    drop_trailing_empty: bool,
) -> Result<Vec<u8>, ()> {
    if start_line < 1 || end_line < start_line {
        return Err(());
    }
    let bytes = text.as_bytes();
    let ends_nl = bytes.last() == Some(&b'\n');
    let pop_trailing = drop_trailing_empty && ends_nl && !text.is_empty();
    let mut line = 1usize;
    let mut start_byte = if start_line == 1 { Some(0) } else { None };
    let mut end_byte: Option<usize> = None;
    for position in memchr_iter(b'\n', bytes) {
        if line == end_line {
            end_byte = Some(position);
            break;
        }
        line += 1;
        let next_start = position + 1;
        if start_byte.is_none() && line == start_line {
            start_byte = Some(next_start);
        }
    }
    let mut found = true;
    let mut line_count = 0usize;
    let mut clamped_end = end_line;
    let body_start;
    let body_end;
    if let Some(end) = end_byte {
        body_start = start_byte.ok_or(())?;
        body_end = end;
    } else {
        let raw_count = line;
        let effective = raw_count.saturating_sub(usize::from(pop_trailing));
        line_count = effective;
        if start_line > effective {
            found = false;
            clamped_end = 0;
            body_start = 0;
            body_end = 0;
        } else {
            body_start = start_byte.ok_or(())?;
            clamped_end = end_line.min(effective);
            let clamp_to_popped = pop_trailing && end_line > effective;
            body_end = if clamp_to_popped {
                bytes.len().saturating_sub(1)
            } else {
                bytes.len()
            };
        }
    }
    let body = &text[body_start..body_end];
    let mut out = Vec::with_capacity(13 + body.len());
    out.push(u8::from(found));
    push_u32(&mut out, line_count)?;
    push_u32(&mut out, clamped_end)?;
    push_u32(&mut out, body.len())?;
    out.extend_from_slice(body.as_bytes());
    Ok(out)
}

/// UTF-16LE companion of [`slice_lines`]: scan code units for newlines and
/// return the selected range as length-prefixed UTF-16LE bytes. Avoids a
/// UTF-8 conversion and the line array a JS `split` would allocate.
pub fn slice_lines_utf16(
    bytes: &[u8],
    start_line: usize,
    end_line: usize,
    drop_trailing_empty: bool,
) -> Result<Vec<u8>, ()> {
    if bytes.len() % 2 != 0 || start_line < 1 || end_line < start_line {
        return Err(());
    }
    let units = bytes.len() / 2;
    let ends_nl = units > 0 && unit_at(bytes, units - 1) == 0x000a;
    let pop_trailing = drop_trailing_empty && ends_nl;
    let mut line = 1usize;
    let mut start_unit = if start_line == 1 { Some(0) } else { None };
    let mut end_unit: Option<usize> = None;
    for position in memchr_iter(0x000a, bytes) {
        if position % 2 != 0 || bytes[position + 1] != 0 {
            continue;
        }
        let index = position / 2;
        if line == end_line {
            end_unit = Some(index);
            break;
        }
        line += 1;
        let next_start = index + 1;
        if start_unit.is_none() && line == start_line {
            start_unit = Some(next_start);
        }
    }
    let mut found = true;
    let mut line_count = 0usize;
    let mut clamped_end = end_line;
    let body_start;
    let body_end;
    if let Some(end) = end_unit {
        body_start = start_unit.ok_or(())?;
        body_end = end;
    } else {
        let raw_count = line;
        let effective = raw_count.saturating_sub(usize::from(pop_trailing));
        line_count = effective;
        if start_line > effective {
            found = false;
            clamped_end = 0;
            body_start = 0;
            body_end = 0;
        } else {
            body_start = start_unit.ok_or(())?;
            clamped_end = end_line.min(effective);
            let clamp_to_popped = pop_trailing && end_line > effective;
            body_end = if clamp_to_popped {
                units.saturating_sub(1)
            } else {
                units
            };
        }
    }
    let body = &bytes[body_start * 2..body_end * 2];
    let mut out = Vec::with_capacity(13 + body.len());
    out.push(u8::from(found));
    push_u32(&mut out, line_count)?;
    push_u32(&mut out, clamped_end)?;
    push_u32(&mut out, body.len())?;
    out.extend_from_slice(body);
    Ok(out)
}
