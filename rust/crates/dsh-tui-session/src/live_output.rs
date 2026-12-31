use memchr::{memchr, memchr_iter, memrchr};

fn boundary_at_or_after_unit(text: &str, target: usize) -> usize {
    let mut units = 0usize;
    for (index, ch) in text.char_indices() {
        if units >= target {
            return index;
        }
        units += ch.len_utf16();
        if units >= target {
            return index + ch.len_utf8();
        }
    }
    text.len()
}

/// Append `chunk` to the retained live-output tail. `bytes` is the UTF-8
/// concatenation of the old tail text followed by the chunk, split at
/// `tail_len`; the first `tail_breaks` line breaks belong to the old tail.
/// Returns `[breaks:u32, text_len:u32, dropped:f64, text:utf8]`.
pub fn append(
    bytes: &[u8],
    tail_len: usize,
    tail_breaks: usize,
    tail_dropped: f64,
    max_lines: usize,
    max_chars: usize,
) -> Result<Vec<u8>, ()> {
    if tail_len > bytes.len() || max_lines == 0 || max_chars == 0 {
        return Err(());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| ())?;
    let chunk_breaks = memchr_iter(b'\n', &bytes[tail_len..]).count();
    let total_breaks = tail_breaks
        .checked_add(chunk_breaks)
        .ok_or(())?;
    let ends_nl = bytes.last() == Some(&b'\n');
    let lines = if bytes.is_empty() {
        0usize
    } else {
        total_breaks + usize::from(!ends_nl)
    };
    let mut dropped = tail_dropped;
    let mut breaks = total_breaks;
    let mut start = 0usize;
    if lines > max_lines {
        let excess = lines - max_lines;
        dropped += excess as f64;
        breaks = total_breaks.checked_sub(excess).ok_or(())?;
        let keep_newlines = if ends_nl { max_lines } else { max_lines - 1 };
        let target = keep_newlines + 1;
        let mut search_end = bytes.len();
        let mut remaining = target;
        let mut found = false;
        while remaining > 0 {
            let Some(position) = memrchr(b'\n', &bytes[..search_end]) else {
                break;
            };
            remaining -= 1;
            if remaining == 0 {
                start = position + 1;
                found = true;
                break;
            }
            search_end = position;
        }
        if !found {
            return Err(());
        }
    }
    let mut line_text = &text[start..];
    let units = if line_text.is_ascii() {
        line_text.len()
    } else {
        line_text.chars().map(|ch| ch.len_utf16()).sum()
    };
    if units > max_chars {
        let from = units - max_chars;
        let search_byte = boundary_at_or_after_unit(line_text, from.saturating_sub(1));
        let newline = memchr(b'\n', &line_text.as_bytes()[search_byte..])
            .map(|relative| search_byte + relative);
        let start_byte = match newline {
            Some(position) if position + 1 < line_text.len() => position + 1,
            _ => boundary_at_or_after_unit(line_text, from),
        };
        let removed = memchr_iter(b'\n', &line_text.as_bytes()[..start_byte]).count();
        breaks = breaks.checked_sub(removed).ok_or(())?;
        dropped += removed as f64;
        line_text = &line_text[start_byte..];
    }
    if line_text.len() > u32::MAX as usize {
        return Err(());
    }
    let mut out = Vec::with_capacity(16 + line_text.len());
    out.extend_from_slice(&(breaks as u32).to_le_bytes());
    out.extend_from_slice(&(line_text.len() as u32).to_le_bytes());
    out.extend_from_slice(&dropped.to_le_bytes());
    out.extend_from_slice(line_text.as_bytes());
    Ok(out)
}
