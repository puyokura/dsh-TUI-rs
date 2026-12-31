use std::collections::HashMap;

use crate::kernels::find_ascii_unit;

fn unit_at(bytes: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([bytes[index * 2], bytes[index * 2 + 1]])
}

fn push_u32(out: &mut Vec<u8>, value: usize) -> Result<(), ()> {
    let value = u32::try_from(value).map_err(|_| ())?;
    out.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

fn has_forbidden_units(bytes: &[u8]) -> bool {
    for index in 0..bytes.len() / 2 {
        if matches!(unit_at(bytes, index), 0x0d | 0x2028 | 0x2029) {
            return true;
        }
    }
    false
}

pub fn parse(bytes: &[u8]) -> Result<Vec<u8>, ()> {
    let units = bytes.len() / 2;
    if has_forbidden_units(bytes) {
        return Err(());
    }
    let mut files: Vec<(usize, usize, Vec<(u32, usize, usize)>)> = Vec::new();
    let mut positions: HashMap<&[u8], usize> = HashMap::new();
    let mut line_start = 0usize;
    loop {
        let newline = find_ascii_unit(bytes, line_start, units, 0x0a);
        let line_end = newline.unwrap_or(units);
        let mut search = line_start;
        while search < line_end {
            let Some(colon) = find_ascii_unit(bytes, search, line_end, b':' as u16) else {
                break;
            };
            if colon > line_start {
                let digits_start = colon + 1;
                let mut cursor = digits_start;
                let mut number: u64 = 0;
                let mut overflow = false;
                while cursor < line_end && matches!(unit_at(bytes, cursor), 0x30..=0x39) {
                    let digit = (unit_at(bytes, cursor) - 0x30) as u64;
                    if number > (u32::MAX as u64 - digit) / 10 {
                        overflow = true;
                    } else if !overflow {
                        number = number * 10 + digit;
                    }
                    cursor += 1;
                }
                if cursor > digits_start && cursor < line_end && unit_at(bytes, cursor) == b':' as u16 {
                    if overflow {
                        return Err(());
                    }
                    let path_key = &bytes[line_start * 2..colon * 2];
                    let file_index = match positions.get(path_key) {
                        Some(position) => *position,
                        None => {
                            let position = files.len();
                            positions.insert(path_key, position);
                            files.push((line_start, colon, Vec::new()));
                            position
                        }
                    };
                    files[file_index].2.push((number as u32, cursor + 1, line_end));
                    break;
                }
            }
            search = colon + 1;
        }
        match newline {
            Some(position) => line_start = position + 1,
            None => break,
        }
    }
    let mut out = Vec::with_capacity(4 + files.len() * 12);
    push_u32(&mut out, files.len())?;
    for (path_start, path_end, matches) in files {
        push_u32(&mut out, path_start)?;
        push_u32(&mut out, path_end)?;
        push_u32(&mut out, matches.len())?;
        for (line_number, line_start, line_end) in matches {
            out.extend_from_slice(&line_number.to_le_bytes());
            push_u32(&mut out, line_start)?;
            push_u32(&mut out, line_end)?;
        }
    }
    Ok(out)
}
