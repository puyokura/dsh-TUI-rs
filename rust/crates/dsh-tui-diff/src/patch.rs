use serde_json::{Map, Value};

use crate::myers::{diff_lines, Change};

#[derive(Clone)]
struct Entry {
    value: String,
    added: bool,
    removed: bool,
    lines: Vec<String>,
}

struct Hunk {
    old_start: i64,
    old_lines: i64,
    new_start: i64,
    new_lines: i64,
    lines: Vec<String>,
}

pub struct StructuredPatch {
    old_file_name: String,
    new_file_name: String,
    old_header: Option<String>,
    new_header: Option<String>,
    hunks: Vec<Hunk>,
}

fn split_lines(text: &str) -> Vec<String> {
    let has_trailing = text.ends_with('\n');
    let mut result: Vec<String> = text
        .split('\n')
        .map(|line| format!("{line}\n"))
        .collect();
    if has_trailing {
        result.pop();
    } else if let Some(last) = result.pop() {
        result.push(last.strip_suffix('\n').unwrap_or(&last).to_string());
    }
    result
}

fn context_lines(lines: &[String]) -> Vec<String> {
    lines.iter().map(|line| format!(" {line}")).collect()
}

pub fn structured_patch(
    old_file_name: &str,
    new_file_name: &str,
    old_str: &str,
    new_str: &str,
    old_header: Option<String>,
    new_header: Option<String>,
    context: usize,
    max_edit_length: Option<usize>,
    timeout_ms: Option<f64>,
) -> Option<StructuredPatch> {
    let changes = diff_lines(old_str, new_str, max_edit_length, timeout_ms)?;
    let mut entries: Vec<Entry> = changes
        .into_iter()
        .map(|change: Change| Entry {
            value: change.value,
            added: change.added,
            removed: change.removed,
            lines: Vec::new(),
        })
        .collect();
    entries.push(Entry {
        value: String::new(),
        added: false,
        removed: false,
        lines: Vec::new(),
    });
    for entry in &mut entries {
        if entry.lines.is_empty() {
            entry.lines = if entry.value.is_empty() {
                Vec::new()
            } else {
                split_lines(&entry.value)
            };
        }
    }

    let mut hunks: Vec<Hunk> = Vec::new();
    let mut old_range_start: i64 = 0;
    let mut new_range_start: i64 = 0;
    let mut current_range: Vec<String> = Vec::new();
    let mut old_line: i64 = 1;
    let mut new_line: i64 = 1;

    for index in 0..entries.len() {
        let current = &entries[index];
        if current.added || current.removed {
            if old_range_start == 0 {
                old_range_start = old_line;
                new_range_start = new_line;
                if index > 0 {
                    let previous = &entries[index - 1];
                    current_range = if context > 0 {
                        let start = previous.lines.len().saturating_sub(context);
                        context_lines(&previous.lines[start..])
                    } else {
                        Vec::new()
                    };
                    old_range_start -= current_range.len() as i64;
                    new_range_start -= current_range.len() as i64;
                }
            }
            for line in &current.lines {
                current_range.push(format!(
                    "{}{}",
                    if current.added { '+' } else { '-' },
                    line
                ));
            }
            if current.added {
                new_line += current.lines.len() as i64;
            } else {
                old_line += current.lines.len() as i64;
            }
        } else if old_range_start != 0 {
            if current.lines.len() <= context * 2 && index < entries.len() - 2 {
                current_range.extend(context_lines(&current.lines));
            } else {
                let context_size = current.lines.len().min(context);
                current_range.extend(context_lines(&current.lines[..context_size]));
                hunks.push(Hunk {
                    old_start: old_range_start,
                    old_lines: old_line - old_range_start + context_size as i64,
                    new_start: new_range_start,
                    new_lines: new_line - new_range_start + context_size as i64,
                    lines: std::mem::take(&mut current_range),
                });
                old_range_start = 0;
                new_range_start = 0;
            }
            old_line += current.lines.len() as i64;
            new_line += current.lines.len() as i64;
        } else {
            old_line += current.lines.len() as i64;
            new_line += current.lines.len() as i64;
        }
    }

    for hunk in &mut hunks {
        let mut index = 0usize;
        while index < hunk.lines.len() {
            if let Some(stripped) = hunk.lines[index].strip_suffix('\n') {
                hunk.lines[index] = stripped.to_string();
                index += 1;
            } else {
                hunk.lines
                    .insert(index + 1, "\\ No newline at end of file".to_string());
                index += 2;
            }
        }
    }

    Some(StructuredPatch {
        old_file_name: old_file_name.to_string(),
        new_file_name: new_file_name.to_string(),
        old_header,
        new_header,
        hunks,
    })
}

pub fn structured_patch_json(patch: &StructuredPatch) -> Value {
    let mut object = Map::new();
    object.insert(
        "oldFileName".to_string(),
        Value::String(patch.old_file_name.clone()),
    );
    object.insert(
        "newFileName".to_string(),
        Value::String(patch.new_file_name.clone()),
    );
    if let Some(header) = &patch.old_header {
        object.insert("oldHeader".to_string(), Value::String(header.clone()));
    }
    if let Some(header) = &patch.new_header {
        object.insert("newHeader".to_string(), Value::String(header.clone()));
    }
    let hunks: Vec<Value> = patch
        .hunks
        .iter()
        .map(|hunk| {
            let mut item = Map::new();
            item.insert("oldStart".to_string(), Value::Number(hunk.old_start.into()));
            item.insert("oldLines".to_string(), Value::Number(hunk.old_lines.into()));
            item.insert("newStart".to_string(), Value::Number(hunk.new_start.into()));
            item.insert("newLines".to_string(), Value::Number(hunk.new_lines.into()));
            item.insert(
                "lines".to_string(),
                Value::Array(
                    hunk.lines
                        .iter()
                        .map(|line| Value::String(line.clone()))
                        .collect(),
                ),
            );
            Value::Object(item)
        })
        .collect();
    object.insert("hunks".to_string(), Value::Array(hunks));
    Value::Object(object)
}

struct ParsedHunk {
    old_start: i64,
    old_lines: i64,
    new_start: i64,
    new_lines: i64,
    lines: Vec<String>,
}

struct ParsedDiff {
    index: Option<String>,
    old_file_name: Option<String>,
    old_header: Option<String>,
    new_file_name: Option<String>,
    new_header: Option<String>,
    hunks: Vec<ParsedHunk>,
}

fn parse_header_prefix(line: &str) -> Option<usize> {
    if line.starts_with("Index:") {
        let rest = &line[6..];
        let trimmed = rest.trim_start_matches([' ', '\t']);
        if trimmed.len() != rest.len() {
            return Some(line.len() - trimmed.len());
        }
        return None;
    }
    if line.starts_with("diff ") {
        let bytes = line.as_bytes();
        let mut index = 4usize;
        let mut count = 0usize;
        loop {
            if !line[index..].starts_with(" -r ") {
                break;
            }
            index += 4;
            let start = index;
            while index < bytes.len()
                && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
            {
                index += 1;
            }
            if index == start {
                break;
            }
            count += 1;
        }
        if count == 0 {
            return None;
        }
        let start = index;
        while index < bytes.len() && (bytes[index] == b' ' || bytes[index] == b'\t') {
            index += 1;
        }
        if index > start {
            return Some(index);
        }
    }
    None
}

fn parse_file_header(line: &str) -> Option<(bool, String, String)> {
    let is_old = if line.starts_with("--- ") {
        true
    } else if line.starts_with("+++ ") {
        false
    } else {
        return None;
    };
    let rest = line[3..].trim();
    let mut parts = rest.splitn(2, '\t');
    let file_part = parts.next().unwrap_or("");
    let header_part = parts.next().unwrap_or("").trim().to_string();
    let mut file_name = file_part.replace("\\\\", "\\");
    if file_name.starts_with('"') && file_name.ends_with('"') && file_name.len() >= 2 {
        file_name = file_name[1..file_name.len() - 1].to_string();
    }
    Some((is_old, file_name, header_part))
}

fn parse_hunk_header(line: &str) -> Option<(i64, Option<i64>, i64, Option<i64>)> {
    let start = line.find("@@ -")?;
    let rest = &line[start + 4..];
    let bytes = rest.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
    }
    if index == 0 {
        return None;
    }
    let old_start: i64 = rest[..index].parse().ok()?;
    let mut old_lines = None;
    if index < bytes.len() && bytes[index] == b',' {
        index += 1;
        let start = index;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
        if index == start {
            return None;
        }
        old_lines = Some(rest[start..index].parse().ok()?);
    }
    if !rest[index..].starts_with(" +") {
        return None;
    }
    index += 2;
    let start = index;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
    }
    if index == start {
        return None;
    }
    let new_start: i64 = rest[start..index].parse().ok()?;
    let mut new_lines = None;
    if index < bytes.len() && bytes[index] == b',' {
        index += 1;
        let start = index;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
        if index == start {
            return None;
        }
        new_lines = Some(rest[start..index].parse().ok()?);
    }
    if !rest[index..].starts_with(" @@") {
        return None;
    }
    Some((old_start, old_lines, new_start, new_lines))
}

fn is_file_header_line(line: &str) -> bool {
    line.starts_with("--- ") || line.starts_with("+++ ") || line.starts_with("@@ ")
}

fn is_new_file_boundary(line: &str) -> bool {
    line.starts_with("Index: ")
        || line.starts_with("diff ")
        || line.starts_with("--- ")
        || line.starts_with("+++ ")
        || line == "==================================================================="
}

pub fn parse_patch(uni_diff: &str) -> Result<Vec<Value>, ()> {
    let lines: Vec<&str> = uni_diff.split('\n').collect();
    let mut index = 0usize;
    let mut list: Vec<Value> = Vec::new();

    while index < lines.len() {
        let mut parsed = ParsedDiff {
            index: None,
            old_file_name: None,
            old_header: None,
            new_file_name: None,
            new_header: None,
            hunks: Vec::new(),
        };
        while index < lines.len() {
            let line = lines[index];
            if is_file_header_line(line) {
                break;
            }
            if let Some(prefix_length) = parse_header_prefix(line) {
                parsed.index = Some(line[prefix_length..].trim().to_string());
            }
            index += 1;
        }
        for _ in 0..2 {
            if index < lines.len() {
                if let Some((is_old, file_name, header)) = parse_file_header(lines[index]) {
                    if is_old {
                        parsed.old_file_name = Some(file_name);
                        parsed.old_header = Some(header);
                    } else {
                        parsed.new_file_name = Some(file_name);
                        parsed.new_header = Some(header);
                    }
                    index += 1;
                }
            }
        }
        while index < lines.len() {
            let line = lines[index];
            if is_new_file_boundary(line) {
                break;
            }
            if line.starts_with("@@") {
                let header_index = index;
                let header_line = lines[index];
                index += 1;
                let Some((mut old_start, old_lines_opt, mut new_start, new_lines_opt)) =
                    parse_hunk_header(header_line)
                else {
                    return Err(());
                };
                let mut old_lines = old_lines_opt.unwrap_or(1);
                let mut new_lines = new_lines_opt.unwrap_or(1);
                if old_lines == 0 {
                    old_start += 1;
                }
                if new_lines == 0 {
                    new_start += 1;
                }
                let mut add_count = 0i64;
                let mut remove_count = 0i64;
                let mut hunk_lines: Vec<String> = Vec::new();
                while index < lines.len()
                    && (remove_count < old_lines
                        || add_count < new_lines
                        || lines[index].starts_with('\\'))
                {
                    let line = lines[index];
                    let operation = if line.is_empty() && index != lines.len() - 1 {
                        ' '
                    } else if let Some(first) = line.chars().next() {
                        first
                    } else {
                        return Err(());
                    };
                    if operation == '+'
                        || operation == '-'
                        || operation == ' '
                        || operation == '\\'
                    {
                        hunk_lines.push(line.to_string());
                        if operation == '+' {
                            add_count += 1;
                        } else if operation == '-' {
                            remove_count += 1;
                        } else if operation == ' ' {
                            add_count += 1;
                            remove_count += 1;
                        }
                    } else {
                        return Err(());
                    }
                    index += 1;
                }
                let _ = header_index;
                if add_count == 0 && new_lines == 1 {
                    new_lines = 0;
                }
                if remove_count == 0 && old_lines == 1 {
                    old_lines = 0;
                }
                if add_count != new_lines || remove_count != old_lines {
                    return Err(());
                }
                parsed.hunks.push(ParsedHunk {
                    old_start,
                    old_lines,
                    new_start,
                    new_lines,
                    lines: hunk_lines,
                });
            } else if !line.is_empty() {
                return Err(());
            } else {
                index += 1;
            }
        }
        let mut object = Map::new();
        if let Some(value) = parsed.index {
            object.insert("index".to_string(), Value::String(value));
        }
        if let Some(value) = parsed.old_file_name {
            object.insert("oldFileName".to_string(), Value::String(value));
        }
        if let Some(value) = parsed.old_header {
            object.insert("oldHeader".to_string(), Value::String(value));
        }
        if let Some(value) = parsed.new_file_name {
            object.insert("newFileName".to_string(), Value::String(value));
        }
        if let Some(value) = parsed.new_header {
            object.insert("newHeader".to_string(), Value::String(value));
        }
        let hunks: Vec<Value> = parsed
            .hunks
            .into_iter()
            .map(|hunk| {
                let mut item = Map::new();
                item.insert("oldStart".to_string(), Value::Number(hunk.old_start.into()));
                item.insert("oldLines".to_string(), Value::Number(hunk.old_lines.into()));
                item.insert("newStart".to_string(), Value::Number(hunk.new_start.into()));
                item.insert("newLines".to_string(), Value::Number(hunk.new_lines.into()));
                item.insert(
                    "lines".to_string(),
                    Value::Array(
                        hunk.lines
                            .into_iter()
                            .map(Value::String)
                            .collect(),
                    ),
                );
                Value::Object(item)
            })
            .collect();
        object.insert("hunks".to_string(), Value::Array(hunks));
        list.push(Value::Object(object));
    }
    Ok(list)
}
