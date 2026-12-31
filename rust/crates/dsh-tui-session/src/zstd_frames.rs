use std::collections::HashSet;

use memchr::memchr;

const ZSTD_MAGIC: u32 = 0xfd2fb528;

fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let slice = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn checked_advance(at: usize, amount: usize, len: usize) -> Option<usize> {
    let next = at.checked_add(amount)?;
    (next <= len).then_some(next)
}

fn frame_end(bytes: &[u8], start: usize) -> Option<usize> {
    let len = bytes.len();
    if read_u32(bytes, start)? != ZSTD_MAGIC || start.checked_add(5)? > len {
        return None;
    }
    let mut at = start + 5;
    let descriptor = bytes[start + 4];
    let content_size_flag = descriptor >> 6;
    let single_segment = (descriptor >> 5) & 1;
    let has_checksum = (descriptor >> 2) & 1;
    let dictionary_id_flag = descriptor & 3;
    if single_segment == 0 {
        at = checked_advance(at, 1, len)?;
    }
    at = checked_advance(
        at,
        match dictionary_id_flag {
            0 => 0,
            1 => 1,
            2 => 2,
            _ => 4,
        },
        len,
    )?;
    at = checked_advance(
        at,
        if content_size_flag == 0 {
            usize::from(single_segment)
        } else {
            match content_size_flag {
                1 => 2,
                2 => 4,
                _ => 8,
            }
        },
        len,
    )?;
    loop {
        if at.checked_add(3)? > len {
            return None;
        }
        let header = u32::from(bytes[at])
            | (u32::from(bytes[at + 1]) << 8)
            | (u32::from(bytes[at + 2]) << 16);
        at += 3;
        let is_last = header & 1;
        let block_type = (header >> 1) & 3;
        let block_size = (header >> 3) as usize;
        if block_type == 3 {
            return None;
        }
        at = checked_advance(at, if block_type == 1 { 1 } else { block_size }, len)?;
        if is_last == 1 {
            break;
        }
    }
    if has_checksum == 1 {
        at = checked_advance(at, 4, len)?;
    }
    Some(at)
}

fn chain_lands(
    bytes: &[u8],
    start: usize,
    failed: &mut HashSet<usize>,
) -> bool {
    if failed.contains(&start) {
        return false;
    }
    let len = bytes.len();
    let mut path: Vec<usize> = Vec::new();
    let mut position = start;
    let result = loop {
        if failed.contains(&position) {
            break false;
        }
        path.push(position);
        let Some(end) = frame_end(bytes, position) else {
            break false;
        };
        if end == len {
            break true;
        }
        position = end;
    };
    if !result {
        for visited in path {
            failed.insert(visited);
        }
    }
    result
}

fn push_u32(out: &mut Vec<u8>, value: usize) -> Result<(), ()> {
    let value = u32::try_from(value).map_err(|_| ())?;
    out.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

/// Structural frame re-synchronization from the last byte of `bytes`, with
/// memoized failure results so each frame chain is walked at most once.
pub fn resync(bytes: &[u8]) -> Result<Vec<u8>, ()> {
    let len = bytes.len();
    if len > u32::MAX as usize {
        return Err(());
    }
    let mut failed: HashSet<usize> = HashSet::new();
    let mut search = 0usize;
    let mut found: Option<usize> = None;
    while search + 4 <= len {
        let Some(relative) = memchr(0x28, &bytes[search..len]) else {
            break;
        };
        let position = search + relative;
        if position + 4 <= len
            && bytes[position + 1] == 0xb5
            && bytes[position + 2] == 0x2f
            && bytes[position + 3] == 0xfd
            && chain_lands(bytes, position, &mut failed)
        {
            found = Some(position);
            break;
        }
        search = position + 1;
    }
    let Some(start) = found else {
        let mut out = Vec::with_capacity(4);
        push_u32(&mut out, 0)?;
        return Ok(out);
    };
    let mut frames: Vec<(usize, usize)> = Vec::new();
    let mut position = start;
    loop {
        let Some(end) = frame_end(bytes, position) else {
            return Err(());
        };
        frames.push((position, end));
        if end == len {
            break;
        }
        position = end;
    }
    let mut out = Vec::with_capacity(4 + frames.len() * 8);
    push_u32(&mut out, frames.len())?;
    for (start, end) in frames {
        push_u32(&mut out, start)?;
        push_u32(&mut out, end)?;
    }
    Ok(out)
}
