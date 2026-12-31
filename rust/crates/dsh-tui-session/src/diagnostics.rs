use memchr::{memchr, memchr2, memchr3};

const ESC: u8 = 0x1b;

fn is_ascii_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn is_label_class(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

fn is_js_space(byte: u8) -> bool {
    matches!(byte, 0x09..=0x0d | 0x20)
}

fn is_removed_control(byte: u8) -> bool {
    byte <= 0x08 || (0x0b..=0x1f).contains(&byte) || byte == 0x7f
}

fn starts_with_ci(input: &[u8], start: usize, word: &[u8]) -> bool {
    let Some(end) = start.checked_add(word.len()) else {
        return false;
    };
    let Some(slice) = input.get(start..end) else {
        return false;
    };
    slice
        .iter()
        .zip(word)
        .all(|(left, right)| left.to_ascii_lowercase() == *right)
}

fn starts_with_exact(input: &[u8], start: usize, word: &[u8]) -> bool {
    input.get(start..start.saturating_add(word.len())) == Some(word)
}

fn ansi_end(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes.get(start) != Some(&ESC) {
        return None;
    }
    let second = *bytes.get(start + 1)?;

    if second == b']' {
        let mut index = start + 2;
        while index < bytes.len() {
            match bytes[index] {
                0x07 => return Some(index + 1),
                ESC => {
                    if bytes.get(index + 1) == Some(&b'\\') {
                        return Some(index + 2);
                    }
                    break;
                }
                _ => index += 1,
            }
        }
    }
    if second == b'[' {
        let mut index = start + 2;
        while index < bytes.len() && (0x30..=0x3f).contains(&bytes[index]) {
            index += 1;
        }
        while index < bytes.len() && (0x20..=0x2f).contains(&bytes[index]) {
            index += 1;
        }
        if index < bytes.len() && (0x40..=0x7e).contains(&bytes[index]) {
            return Some(index + 1);
        }
    }
    if matches!(second, b'P' | b'X' | b'^' | b'_') {
        let mut index = start + 2;
        while index + 1 < bytes.len() {
            if bytes[index] == ESC && bytes[index + 1] == b'\\' {
                return Some(index + 2);
            }
            index += 1;
        }
    }
    if (0x40..=0x5a).contains(&second) || (0x5c..=0x5f).contains(&second) {
        return Some(start + 2);
    }
    None
}

fn strip_ansi_controls_trim(line: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(line.len());
    let mut index = 0;
    while index < line.len() {
        if line[index] == ESC {
            if let Some(end) = ansi_end(line, index) {
                index = end;
                continue;
            }
        }
        let byte = line[index];
        if !is_removed_control(byte) {
            out.push(byte);
        }
        index += 1;
    }
    let mut start = 0usize;
    while start < out.len() && is_js_space(out[start]) {
        start += 1;
    }
    let mut end = out.len();
    while end > start && is_js_space(out[end - 1]) {
        end -= 1;
    }
    if start > 0 {
        out.drain(0..start);
        end -= start;
    }
    if end < out.len() {
        out.truncate(end);
    }
    out
}

fn replace_bearer(input: &[u8]) -> Option<Vec<u8>> {
    let mut out: Option<Vec<u8>> = None;
    let mut last = 0usize;
    let mut search = 0usize;
    while search < input.len() {
        let Some(relative) = memchr2(b'b', b'B', &input[search..]) else {
            break;
        };
        let candidate = search + relative;
        let boundary = candidate == 0 || !is_ascii_word(input[candidate - 1]);
        let mut matched = None;
        if boundary && starts_with_ci(input, candidate, b"bearer") {
            let mut after = candidate + 6;
            let whitespace_start = after;
            while after < input.len() && is_js_space(input[after]) {
                after += 1;
            }
            if after > whitespace_start {
                let token_start = after;
                while after < input.len()
                    && (input[after].is_ascii_alphanumeric()
                        || matches!(
                            input[after],
                            b'.' | b'_' | b'~' | b'+' | b'/' | b'=' | b'-'
                        ))
                {
                    after += 1;
                }
                if after - token_start >= 6 {
                    matched = Some((token_start, after));
                }
            }
        }
        if let Some((token_start, end)) = matched {
            let output = out.get_or_insert_with(|| Vec::with_capacity(input.len()));
            output.extend_from_slice(&input[last..token_start]);
            output.extend_from_slice(b"[redacted]");
            last = end;
            search = end;
            continue;
        }
        search = candidate + 1;
    }
    let mut output = out?;
    output.extend_from_slice(&input[last..]);
    Some(output)
}

fn known_match(input: &[u8], start: usize) -> Option<usize> {
    if starts_with_exact(input, start, b"sk-") {
        let run_start = start + 3;
        let mut end = run_start;
        while end < input.len() && is_label_class(input[end]) {
            end += 1;
        }
        let mut last_word = end;
        while last_word > run_start && !is_ascii_word(input[last_word - 1]) {
            last_word -= 1;
        }
        if last_word > run_start && last_word - run_start >= 12 {
            return Some(last_word);
        }
    }
    if starts_with_exact(input, start, b"AIza") {
        let run_start = start + 4;
        let mut end = run_start;
        while end < input.len() && is_label_class(input[end]) {
            end += 1;
        }
        let mut last_word = end;
        while last_word > run_start && !is_ascii_word(input[last_word - 1]) {
            last_word -= 1;
        }
        if last_word > run_start && last_word - run_start >= 20 {
            return Some(last_word);
        }
    }
    if starts_with_exact(input, start, b"ya29.") {
        let run_start = start + 5;
        let mut end = run_start;
        while end < input.len() && is_label_class(input[end]) {
            end += 1;
        }
        let mut last_word = end;
        while last_word > run_start && !is_ascii_word(input[last_word - 1]) {
            last_word -= 1;
        }
        if last_word > run_start && last_word - run_start >= 16 {
            return Some(last_word);
        }
    }
    if input.get(start) == Some(&b'g')
        && input.get(start + 1) == Some(&b'h')
        && matches!(
            input.get(start + 2),
            Some(b'p' | b'o' | b'u' | b's' | b'r')
        )
        && input.get(start + 3) == Some(&b'_')
    {
        let run_start = start + 4;
        let mut end = run_start;
        while end < input.len() && input[end].is_ascii_alphanumeric() {
            end += 1;
        }
        if end - run_start >= 20 && (end == input.len() || !is_ascii_word(input[end])) {
            return Some(end);
        }
    }
    if starts_with_exact(input, start, b"github_pat_") {
        let run_start = start + 11;
        let mut end = run_start;
        while end < input.len() && is_ascii_word(input[end]) {
            end += 1;
        }
        if end - run_start >= 20 && (end == input.len() || !is_ascii_word(input[end])) {
            return Some(end);
        }
    }
    None
}

fn replace_known(input: &[u8]) -> Option<Vec<u8>> {
    if memchr3(b's', b'A', b'y', input).is_none() && memchr(b'g', input).is_none() {
        return None;
    }
    let mut out: Option<Vec<u8>> = None;
    let mut last = 0usize;
    let mut index = 0usize;
    while index < input.len() {
        if matches!(input[index], b's' | b'A' | b'y' | b'g')
            && (index == 0 || !is_ascii_word(input[index - 1]))
        {
            if let Some(end) = known_match(input, index) {
                let output = out.get_or_insert_with(|| Vec::with_capacity(input.len()));
                output.extend_from_slice(&input[last..index]);
                output.extend_from_slice(b"[redacted]");
                last = end;
                index = end;
                continue;
            }
        }
        index += 1;
    }
    let mut output = out?;
    output.extend_from_slice(&input[last..]);
    Some(output)
}

fn is_value_excluded(byte: u8) -> bool {
    is_js_space(byte) || matches!(byte, b'"' | b'\'' | b',' | b';' | b'}' | b']')
}

fn match_suffix(input: &[u8], mut position: usize) -> Option<(usize, usize)> {
    while position < input.len() && is_js_space(input[position]) {
        position += 1;
    }
    match input.get(position) {
        Some(b':' | b'=') => position += 1,
        _ => return None,
    }
    while position < input.len() && is_js_space(input[position]) {
        position += 1;
    }
    if matches!(input.get(position), Some(b'"' | b'\'')) {
        position += 1;
    }
    let value_start = position;
    if position >= input.len() || is_value_excluded(input[position]) {
        return None;
    }
    while position < input.len() && !is_value_excluded(input[position]) {
        position += 1;
    }
    Some((value_start, position))
}

fn match_sep_word(input: &[u8], position: usize, left: &[u8], right: &[u8]) -> Option<usize> {
    if !starts_with_ci(input, position, left) {
        return None;
    }
    let mut at = position + left.len();
    if matches!(input.get(at), Some(b'_' | b'-')) {
        at += 1;
    }
    if starts_with_ci(input, at, right) {
        Some(at + right.len())
    } else {
        None
    }
}

fn try_terms(input: &[u8], position: usize, branch_b: bool) -> Option<(usize, usize)> {
    if branch_b {
        if starts_with_ci(input, position, b"token") {
            if let Some(found) = match_suffix(input, position + 5) {
                return Some(found);
            }
        }
        if starts_with_ci(input, position, b"x-api-key") {
            if let Some(found) = match_suffix(input, position + 9) {
                return Some(found);
            }
        }
        return None;
    }
    let pairs: [(&[u8], &[u8]); 8] = [
        (b"api", b"key"),
        (b"access", b"token"),
        (b"refresh", b"token"),
        (b"id", b"token"),
        (b"auth", b"token"),
        (b"client", b"secret"),
        (b"secret", b"key"),
        (b"private", b"key"),
    ];
    for (left, right) in pairs {
        if let Some(end) = match_sep_word(input, position, left, right) {
            if let Some(found) = match_suffix(input, end) {
                return Some(found);
            }
        }
    }
    for literal in [b"password".as_slice(), b"passwd".as_slice(), b"secret".as_slice()] {
        if starts_with_ci(input, position, literal) {
            if let Some(found) = match_suffix(input, position + literal.len()) {
                return Some(found);
            }
        }
    }
    None
}

fn branch_b_start_allowed(input: &[u8], start: usize) -> bool {
    if start == 0 {
        return true;
    }
    let previous = input[start - 1];
    is_js_space(previous)
        || matches!(previous, b'{' | b',' | b'(' | b'[' | b'"' | b'\'')
}

fn labeled_match_at(input: &[u8], start: usize) -> Option<(usize, usize)> {
    if start > 0 && is_label_class(input[start - 1]) {
        return None;
    }
    let mut run = 0usize;
    while start + run < input.len() && is_label_class(input[start + run]) {
        run += 1;
    }
    let max_prefix = run.min(64);
    for consumed in (0..=max_prefix).rev() {
        if !matches!(input.get(start + consumed), Some(b'_' | b'-')) {
            continue;
        }
        if let Some(found) = try_terms(input, start + consumed + 1, false) {
            return Some(found);
        }
    }
    if let Some(found) = try_terms(input, start, false) {
        return Some(found);
    }
    if branch_b_start_allowed(input, start) {
        if let Some(found) = try_terms(input, start, true) {
            return Some(found);
        }
    }
    None
}

fn replace_labeled(input: &[u8]) -> Option<Vec<u8>> {
    if memchr2(b':', b'=', input).is_none() {
        return None;
    }
    let mut out: Option<Vec<u8>> = None;
    let mut last = 0usize;
    let mut index = 0usize;
    while index < input.len() {
        if let Some((value_start, match_end)) = labeled_match_at(input, index) {
            let output = out.get_or_insert_with(|| Vec::with_capacity(input.len()));
            output.extend_from_slice(&input[last..value_start]);
            output.extend_from_slice(b"[redacted]");
            last = match_end;
            index = match_end;
            continue;
        }
        index += 1;
    }
    let mut output = out?;
    output.extend_from_slice(&input[last..]);
    Some(output)
}

fn needle_matches(input: &[u8], needle: &[u8], case_insensitive: bool) -> bool {
    if !case_insensitive {
        return input == needle;
    }
    input
        .iter()
        .zip(needle)
        .all(|(left, right)| left.to_ascii_lowercase() == right.to_ascii_lowercase())
}

fn is_home_boundary(byte: u8) -> bool {
    is_js_space(byte)
        || matches!(
            byte,
            b'\\' | b'/' | b':' | b'"' | b'\'' | b',' | b';' | b')' | b']' | b'}'
        )
}

fn replace_home_variant(
    input: &[u8],
    needle: &[u8],
    case_insensitive: bool,
) -> Option<Vec<u8>> {
    if needle.is_empty() || needle.len() > input.len() {
        return None;
    }
    let limit = input.len() - needle.len() + 1;
    let first = needle[0];
    let folded_first = case_insensitive && first.is_ascii_alphabetic();
    let mut out: Option<Vec<u8>> = None;
    let mut last = 0usize;
    let mut search = 0usize;
    while search < limit {
        let relative = if folded_first {
            memchr2(
                first.to_ascii_lowercase(),
                first.to_ascii_uppercase(),
                &input[search..limit],
            )
        } else {
            memchr(first, &input[search..limit])
        };
        let Some(relative) = relative else {
            break;
        };
        let index = search + relative;
        if needle_matches(&input[index..index + needle.len()], needle, case_insensitive) {
            let end = index + needle.len();
            if end == input.len() || is_home_boundary(input[end]) {
                let output = out.get_or_insert_with(|| Vec::with_capacity(input.len()));
                output.extend_from_slice(&input[last..index]);
                output.push(b'~');
                last = end;
                search = end;
                continue;
            }
        }
        search = index + 1;
    }
    let mut output = out?;
    output.extend_from_slice(&input[last..]);
    Some(output)
}

fn replace_home(input: &[u8], home: &str, case_insensitive: bool) -> Option<Vec<u8>> {
    let mut trimmed = home.as_bytes().to_vec();
    while matches!(trimmed.last(), Some(b'\\' | b'/')) {
        trimmed.pop();
    }
    if trimmed.is_empty()
        || (trimmed.len() == 2 && trimmed[0].is_ascii_alphabetic() && trimmed[1] == b':')
    {
        return None;
    }
    let forward: Vec<u8> = trimmed
        .iter()
        .map(|byte| if *byte == b'\\' { b'/' } else { *byte })
        .collect();
    let backward: Vec<u8> = trimmed
        .iter()
        .map(|byte| if *byte == b'/' { b'\\' } else { *byte })
        .collect();
    let mut variants: Vec<Vec<u8>> = Vec::with_capacity(3);
    for variant in [trimmed, forward, backward] {
        if !variants.contains(&variant) {
            variants.push(variant);
        }
    }
    let mut current: Option<Vec<u8>> = None;
    for variant in variants {
        let source = current.as_deref().unwrap_or(input);
        if let Some(next) = replace_home_variant(source, &variant, case_insensitive) {
            current = Some(next);
        }
    }
    current
}

fn read_u32(bytes: &[u8], offset: &mut usize) -> Option<u32> {
    let slice = bytes.get(*offset..offset.checked_add(4)?)?;
    *offset += 4;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn take_bytes<'a>(bytes: &'a [u8], offset: &mut usize, len: usize) -> Option<&'a [u8]> {
    let end = offset.checked_add(len)?;
    let slice = bytes.get(*offset..end)?;
    *offset = end;
    Some(slice)
}

fn parse_options(options: &[u8]) -> Option<(bool, &str, Vec<&str>)> {
    if options.is_empty() {
        return None;
    }
    let flags = options[0];
    if flags & !1 != 0 {
        return None;
    }
    let mut offset = 1usize;
    let home_len = read_u32(options, &mut offset)? as usize;
    let home_bytes = take_bytes(options, &mut offset, home_len)?;
    let home = std::str::from_utf8(home_bytes).ok()?;
    let secret_count = read_u32(options, &mut offset)? as usize;
    if secret_count > (options.len() - offset) / 4 {
        return None;
    }
    let mut secrets = Vec::with_capacity(secret_count);
    for _ in 0..secret_count {
        let length = read_u32(options, &mut offset)? as usize;
        let bytes = take_bytes(options, &mut offset, length)?;
        secrets.push(std::str::from_utf8(bytes).ok()?);
    }
    if offset != options.len() {
        return None;
    }
    Some((flags & 1 != 0, home, secrets))
}

pub fn clean(line: &[u8], options: &[u8]) -> Result<String, ()> {
    if !line.is_ascii() {
        return Err(());
    }
    let (home_case_insensitive, home, secrets) = parse_options(options).ok_or(())?;
    let cleaned = strip_ansi_controls_trim(line);
    if cleaned.is_empty() {
        return Ok(String::new());
    }
    let mut text = String::from_utf8(cleaned).map_err(|_| ())?;
    for secret in secrets {
        if !secret.is_empty() && text.contains(secret) {
            text = text.replace(secret, "[redacted]");
        }
    }
    let mut bytes = text.into_bytes();
    if let Some(next) = replace_bearer(&bytes) {
        bytes = next;
    }
    if let Some(next) = replace_known(&bytes) {
        bytes = next;
    }
    if let Some(next) = replace_labeled(&bytes) {
        bytes = next;
    }
    if let Some(next) = replace_home(&bytes, home, home_case_insensitive) {
        bytes = next;
    }
    String::from_utf8(bytes).map_err(|_| ())
}
