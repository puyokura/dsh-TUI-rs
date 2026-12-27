use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Change {
    pub count: usize,
    pub added: bool,
    pub removed: bool,
    pub value: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Line,
    Word,
}

#[derive(Clone)]
struct Component {
    count: usize,
    added: bool,
    removed: bool,
    previous: Option<usize>,
}

#[derive(Clone)]
struct Path {
    old_pos: i64,
    last: Option<usize>,
}

fn is_js_space(ch: char) -> bool {
    matches!(
        ch,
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
    value.trim_matches(is_js_space)
}

fn leading_ws(value: &str) -> &str {
    let mut end = 0usize;
    for (index, ch) in value.char_indices() {
        if is_js_space(ch) {
            end = index + ch.len_utf8();
        } else {
            break;
        }
    }
    &value[..end]
}

fn trailing_ws(value: &str) -> &str {
    let mut start = value.len();
    for (index, ch) in value.char_indices().rev() {
        if is_js_space(ch) {
            start = index;
        } else {
            break;
        }
    }
    &value[start..]
}

fn leading_and_trailing_ws(value: &str) -> (&str, &str) {
    (leading_ws(value), trailing_ws(value))
}

fn longest_common_prefix(left: &str, right: &str) -> String {
    let mut result = String::new();
    for (a, b) in left.chars().zip(right.chars()) {
        if a == b {
            result.push(a);
        } else {
            break;
        }
    }
    result
}

fn longest_common_suffix(left: &str, right: &str) -> String {
    if left.is_empty() || right.is_empty() {
        return String::new();
    }
    let left_chars: Vec<char> = left.chars().collect();
    let right_chars: Vec<char> = right.chars().collect();
    let mut matched = Vec::new();
    for (a, b) in left_chars.iter().rev().zip(right_chars.iter().rev()) {
        if a == b {
            matched.push(*a);
        } else {
            break;
        }
    }
    matched.into_iter().rev().collect()
}

fn replace_prefix(value: &str, old_prefix: &str, new_prefix: &str) -> String {
    if !value.starts_with(old_prefix) {
        return value.to_string();
    }
    format!("{}{}", new_prefix, &value[old_prefix.len()..])
}

fn replace_suffix(value: &str, old_suffix: &str, new_suffix: &str) -> String {
    if old_suffix.is_empty() {
        return format!("{}{}", value, new_suffix);
    }
    if !value.ends_with(old_suffix) {
        return value.to_string();
    }
    format!(
        "{}{}",
        &value[..value.len() - old_suffix.len()],
        new_suffix
    )
}

fn remove_prefix(value: &str, prefix: &str) -> String {
    replace_prefix(value, prefix, "")
}

fn remove_suffix(value: &str, suffix: &str) -> String {
    replace_suffix(value, suffix, "")
}

fn maximum_overlap(left: &str, right: &str) -> String {
    let left_chars: Vec<char> = left.chars().collect();
    let right_chars: Vec<char> = right.chars().collect();
    let max_len = left_chars.len().min(right_chars.len());
    for length in (1..=max_len).rev() {
        if left_chars[left_chars.len() - length..] == right_chars[..length] {
            return right_chars[..length].iter().collect();
        }
    }
    String::new()
}

fn line_tokens(value: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let bytes = value.as_bytes();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\n' {
            parts.push(value[start..index].to_string());
            parts.push("\n".to_string());
            index += 1;
            start = index;
        } else if bytes[index] == b'\r'
            && index + 1 < bytes.len()
            && bytes[index + 1] == b'\n'
        {
            parts.push(value[start..index].to_string());
            parts.push("\r\n".to_string());
            index += 2;
            start = index;
        } else {
            index += 1;
        }
    }
    if start < bytes.len() {
        parts.push(value[start..].to_string());
    }
    let mut tokens: Vec<String> = Vec::new();
    for (part_index, part) in parts.into_iter().enumerate() {
        if part_index % 2 == 1 {
            if let Some(last) = tokens.last_mut() {
                last.push_str(&part);
                continue;
            }
        }
        tokens.push(part);
    }
    tokens.into_iter().filter(|token| !token.is_empty()).collect()
}

fn is_word_char(ch: char) -> bool {
    let cp = ch as u32;
    (0x30..=0x39).contains(&cp)
        || (0x41..=0x5a).contains(&cp)
        || (0x61..=0x7a).contains(&cp)
        || cp == 0x5f
        || cp == 0xad
        || (0xc0..=0xd6).contains(&cp)
        || (0xd8..=0xf6).contains(&cp)
        || (0xf8..=0x2c6).contains(&cp)
        || (0x2c8..=0x2d7).contains(&cp)
        || (0x2de..=0x2ff).contains(&cp)
        || (0x1e00..=0x1eff).contains(&cp)
}

fn word_tokens(value: &str) -> Vec<String> {
    let chars: Vec<char> = value.chars().collect();
    let mut parts: Vec<String> = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        if is_word_char(chars[index]) {
            let start = index;
            while index < chars.len() && is_word_char(chars[index]) {
                index += 1;
            }
            parts.push(chars[start..index].iter().collect());
        } else if is_js_space(chars[index]) {
            let start = index;
            while index < chars.len() && is_js_space(chars[index]) {
                index += 1;
            }
            parts.push(chars[start..index].iter().collect());
        } else {
            parts.push(chars[index].to_string());
            index += 1;
        }
    }
    let mut tokens: Vec<String> = Vec::new();
    let mut previous: Option<String> = None;
    for part in parts {
        let part_is_space = part.chars().any(is_js_space);
        if part_is_space {
            if previous.is_none() {
                tokens.push(part.clone());
            } else if let Some(last) = tokens.pop() {
                tokens.push(format!("{}{}", last, part));
            } else {
                tokens.push(part.clone());
            }
        } else if previous
            .as_ref()
            .is_some_and(|value| value.chars().any(is_js_space))
        {
            let previous_value = previous.clone().unwrap();
            if tokens.last() == Some(&previous_value) {
                let last = tokens.pop().unwrap();
                tokens.push(format!("{}{}", last, part));
            } else {
                tokens.push(format!("{}{}", previous_value, part));
            }
        } else {
            tokens.push(part.clone());
        }
        previous = Some(part);
    }
    tokens.into_iter().filter(|token| !token.is_empty()).collect()
}

fn join_tokens(tokens: &[String], mode: Mode) -> String {
    match mode {
        Mode::Line => tokens.concat(),
        Mode::Word => {
            let mut result = String::new();
            for (index, token) in tokens.iter().enumerate() {
                if index == 0 {
                    result.push_str(token);
                } else {
                    result.push_str(token.trim_start_matches(is_js_space));
                }
            }
            result
        }
    }
}

fn equals_tokens(left: &str, right: &str, mode: Mode) -> bool {
    match mode {
        Mode::Line => left == right,
        Mode::Word => trim_js(left) == trim_js(right),
    }
}

fn post_process_word(changes: &mut [Change]) {
    let mut last_keep: Option<usize> = None;
    let mut insertion: Option<usize> = None;
    let mut deletion: Option<usize> = None;
    for index in 0..changes.len() {
        if changes[index].added {
            insertion = Some(index);
        } else if changes[index].removed {
            deletion = Some(index);
        } else {
            if insertion.is_some() || deletion.is_some() {
                dedupe_whitespace(changes, last_keep, deletion, insertion, Some(index));
            }
            last_keep = Some(index);
            insertion = None;
            deletion = None;
        }
    }
    if insertion.is_some() || deletion.is_some() {
        dedupe_whitespace(changes, last_keep, deletion, insertion, None);
    }
}

fn dedupe_whitespace(
    changes: &mut [Change],
    start_keep: Option<usize>,
    deletion: Option<usize>,
    insertion: Option<usize>,
    end_keep: Option<usize>,
) {
    if let (Some(deletion_index), Some(insertion_index)) = (deletion, insertion) {
        let (old_ws_prefix, old_ws_suffix) = {
            let (prefix, suffix) = leading_and_trailing_ws(&changes[deletion_index].value);
            (prefix.to_string(), suffix.to_string())
        };
        let (new_ws_prefix, new_ws_suffix) = {
            let (prefix, suffix) = leading_and_trailing_ws(&changes[insertion_index].value);
            (prefix.to_string(), suffix.to_string())
        };
        if let Some(start_index) = start_keep {
            let common_ws_prefix = longest_common_prefix(&old_ws_prefix, &new_ws_prefix);
            changes[start_index].value = replace_suffix(
                &changes[start_index].value,
                &new_ws_prefix,
                &common_ws_prefix,
            );
            changes[deletion_index].value =
                remove_prefix(&changes[deletion_index].value, &common_ws_prefix);
            changes[insertion_index].value =
                remove_prefix(&changes[insertion_index].value, &common_ws_prefix);
        }
        if let Some(end_index) = end_keep {
            let common_ws_suffix = longest_common_suffix(&old_ws_suffix, &new_ws_suffix);
            changes[end_index].value = replace_prefix(
                &changes[end_index].value,
                &new_ws_suffix,
                &common_ws_suffix,
            );
            changes[deletion_index].value =
                remove_suffix(&changes[deletion_index].value, &common_ws_suffix);
            changes[insertion_index].value =
                remove_suffix(&changes[insertion_index].value, &common_ws_suffix);
        }
        return;
    }
    if let Some(insertion_index) = insertion {
        if start_keep.is_some() {
            let ws = leading_ws(&changes[insertion_index].value).to_string();
            changes[insertion_index].value = changes[insertion_index].value[ws.len()..].to_string();
        }
        if let Some(end_index) = end_keep {
            let ws = leading_ws(&changes[end_index].value).to_string();
            changes[end_index].value = changes[end_index].value[ws.len()..].to_string();
        }
        return;
    }
    let Some(deletion_index) = deletion else {
        return;
    };
    if let (Some(start_index), Some(end_index)) = (start_keep, end_keep) {
        let new_ws_full = leading_ws(&changes[end_index].value).to_string();
        let (del_ws_start, del_ws_end) = {
            let (prefix, suffix) = leading_and_trailing_ws(&changes[deletion_index].value);
            (prefix.to_string(), suffix.to_string())
        };
        let new_ws_start = longest_common_prefix(&new_ws_full, &del_ws_start);
        changes[deletion_index].value =
            remove_prefix(&changes[deletion_index].value, &new_ws_start);
        let remaining_new_ws = remove_prefix(&new_ws_full, &new_ws_start);
        let new_ws_end = longest_common_suffix(&remaining_new_ws, &del_ws_end);
        changes[deletion_index].value =
            remove_suffix(&changes[deletion_index].value, &new_ws_end);
        changes[end_index].value =
            replace_prefix(&changes[end_index].value, &new_ws_full, &new_ws_end);
        let start_suffix = &new_ws_full[..new_ws_full.len() - new_ws_end.len()];
        changes[start_index].value = replace_suffix(
            &changes[start_index].value,
            &new_ws_full,
            start_suffix,
        );
    } else if let Some(end_index) = end_keep {
        let end_keep_ws_prefix = leading_ws(&changes[end_index].value).to_string();
        let deletion_ws_suffix = trailing_ws(&changes[deletion_index].value).to_string();
        let overlap = maximum_overlap(&deletion_ws_suffix, &end_keep_ws_prefix);
        changes[deletion_index].value =
            remove_suffix(&changes[deletion_index].value, &overlap);
    } else if let Some(start_index) = start_keep {
        let start_keep_ws_suffix = trailing_ws(&changes[start_index].value).to_string();
        let deletion_ws_prefix = leading_ws(&changes[deletion_index].value).to_string();
        let overlap = maximum_overlap(&start_keep_ws_suffix, &deletion_ws_prefix);
        changes[deletion_index].value =
            remove_prefix(&changes[deletion_index].value, &overlap);
    }
}

fn add_to_path(
    components: &mut Vec<Component>,
    path: &Path,
    added: bool,
    removed: bool,
    old_pos_inc: i64,
) -> Path {
    if let Some(last_index) = path.last {
        let last = &components[last_index];
        if last.added == added && last.removed == removed {
            let previous = last.previous;
            let count = last.count + 1;
            components.push(Component {
                count,
                added,
                removed,
                previous,
            });
            return Path {
                old_pos: path.old_pos + old_pos_inc,
                last: Some(components.len() - 1),
            };
        }
    }
    components.push(Component {
        count: 1,
        added,
        removed,
        previous: path.last,
    });
    Path {
        old_pos: path.old_pos + old_pos_inc,
        last: Some(components.len() - 1),
    }
}

fn extract_common(
    components: &mut Vec<Component>,
    path: &mut Path,
    diagonal: i64,
    old_tokens: &[String],
    new_tokens: &[String],
    mode: Mode,
    old_len: i64,
    new_len: i64,
) -> i64 {
    let mut old_pos = path.old_pos;
    let mut new_pos = old_pos - diagonal;
    let mut common = 0usize;
    while new_pos + 1 >= 0
        && new_pos + 1 < new_len
        && old_pos + 1 >= 0
        && old_pos + 1 < old_len
        && equals_tokens(
            &old_tokens[(old_pos + 1) as usize],
            &new_tokens[(new_pos + 1) as usize],
            mode,
        )
    {
        new_pos += 1;
        old_pos += 1;
        common += 1;
    }
    if common > 0 {
        components.push(Component {
            count: common,
            added: false,
            removed: false,
            previous: path.last,
        });
        path.last = Some(components.len() - 1);
    }
    path.old_pos = old_pos;
    new_pos
}

fn build_values(
    components: &[Component],
    last: Option<usize>,
    old_tokens: &[String],
    new_tokens: &[String],
    mode: Mode,
) -> Vec<Change> {
    let mut chain = Vec::new();
    let mut current = last;
    while let Some(index) = current {
        chain.push(index);
        current = components[index].previous;
    }
    chain.reverse();
    let mut changes = Vec::with_capacity(chain.len());
    let mut new_pos = 0usize;
    let mut old_pos = 0usize;
    for index in chain {
        let component = &components[index];
        if !component.removed {
            let value = join_tokens(
                &new_tokens[new_pos..new_pos + component.count],
                mode,
            );
            new_pos += component.count;
            if !component.added {
                old_pos += component.count;
            }
            changes.push(Change {
                count: component.count,
                added: component.added,
                removed: component.removed,
                value,
            });
        } else {
            let value = join_tokens(
                &old_tokens[old_pos..old_pos + component.count],
                mode,
            );
            old_pos += component.count;
            changes.push(Change {
                count: component.count,
                added: component.added,
                removed: component.removed,
                value,
            });
        }
    }
    changes
}

pub fn diff(
    old_value: &str,
    new_value: &str,
    mode: Mode,
    max_edit_length: Option<usize>,
    timeout_ms: Option<f64>,
) -> Option<Vec<Change>> {
    let old_tokens = match mode {
        Mode::Line => line_tokens(old_value),
        Mode::Word => word_tokens(old_value),
    };
    let new_tokens = match mode {
        Mode::Line => line_tokens(new_value),
        Mode::Word => word_tokens(new_value),
    };
    let mut components: Vec<Component> = Vec::new();
    let mut best_path: HashMap<i64, Path> = HashMap::new();
    let old_len = old_tokens.len() as i64;
    let new_len = new_tokens.len() as i64;

    let mut initial = Path {
        old_pos: -1,
        last: None,
    };
    let initial_new_pos = extract_common(
        &mut components,
        &mut initial,
        0,
        &old_tokens,
        &new_tokens,
        mode,
        old_len,
        new_len,
    );
    if initial.old_pos + 1 >= old_len && initial_new_pos + 1 >= new_len {
        let mut changes = build_values(&components, initial.last, &old_tokens, &new_tokens, mode);
        if mode == Mode::Word {
            post_process_word(&mut changes);
        }
        return Some(changes);
    }
    best_path.insert(0, initial);

    let max_edit = match max_edit_length {
        Some(limit) => (old_len + new_len).min(limit as i64),
        None => old_len + new_len,
    };
    let deadline = timeout_ms
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(|value| Instant::now() + Duration::from_secs_f64(value / 1000.0));
    let mut edit_length: i64 = 1;
    let mut min_diagonal = i64::MIN / 4;
    let mut max_diagonal = i64::MAX / 4;

    while edit_length <= max_edit
        && deadline.map_or(true, |limit| Instant::now() <= limit)
    {
        let start = min_diagonal.max(-edit_length);
        let end = max_diagonal.min(edit_length);
        let mut diagonal = start;
        while diagonal <= end {
            let remove_path = best_path.get(&(diagonal - 1)).cloned();
            if remove_path.is_some() {
                best_path.remove(&(diagonal - 1));
            }
            let add_path = best_path.get(&(diagonal + 1)).cloned();
            let mut can_add = false;
            if let Some(path) = &add_path {
                let add_new_pos = path.old_pos - diagonal;
                can_add = add_new_pos >= 0 && add_new_pos < new_len;
            }
            let can_remove = remove_path
                .as_ref()
                .is_some_and(|path| path.old_pos + 1 < old_len);
            if !can_add && !can_remove {
                best_path.remove(&diagonal);
                diagonal += 2;
                continue;
            }
            let mut base = if !can_remove
                || (can_add
                    && remove_path.as_ref().unwrap().old_pos
                        < add_path.as_ref().unwrap().old_pos)
            {
                add_to_path(
                    &mut components,
                    add_path.as_ref().unwrap(),
                    true,
                    false,
                    0,
                )
            } else {
                add_to_path(
                    &mut components,
                    remove_path.as_ref().unwrap(),
                    false,
                    true,
                    1,
                )
            };
            let new_pos = extract_common(
                &mut components,
                &mut base,
                diagonal,
                &old_tokens,
                &new_tokens,
                mode,
                old_len,
                new_len,
            );
            if base.old_pos + 1 >= old_len && new_pos + 1 >= new_len {
                let mut changes =
                    build_values(&components, base.last, &old_tokens, &new_tokens, mode);
                if mode == Mode::Word {
                    post_process_word(&mut changes);
                }
                return Some(changes);
            }
            let base_old_pos = base.old_pos;
            best_path.insert(diagonal, base);
            if base_old_pos + 1 >= old_len {
                max_diagonal = max_diagonal.min(diagonal - 1);
            }
            if new_pos + 1 >= new_len {
                min_diagonal = min_diagonal.max(diagonal + 1);
            }
            diagonal += 2;
        }
        edit_length += 1;
    }
    None
}

pub fn diff_lines(
    old_value: &str,
    new_value: &str,
    max_edit_length: Option<usize>,
    timeout_ms: Option<f64>,
) -> Option<Vec<Change>> {
    diff(old_value, new_value, Mode::Line, max_edit_length, timeout_ms)
}

pub fn diff_words(
    old_value: &str,
    new_value: &str,
    max_edit_length: Option<usize>,
    timeout_ms: Option<f64>,
) -> Option<Vec<Change>> {
    diff(old_value, new_value, Mode::Word, max_edit_length, timeout_ms)
}
