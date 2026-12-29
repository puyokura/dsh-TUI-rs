use serde_json::{json, Map, Value};
use unicode_segmentation::UnicodeSegmentation;

use crate::text::{apply_sgr, color_json, style_from_json, style_json, Color, TextStyle};

const ESC: u8 = 0x1b;
const BEL: u8 = 0x07;

struct ParserState {
    style: TextStyle,
    in_link: bool,
    link_url: Option<String>,
}

enum SequenceKind {
    Csi,
    Osc,
    Esc,
    Ss3,
    Unknown,
}

enum CsiResult {
    Sgr(String),
    Action(Value),
}

fn identify_sequence(sequence: &str) -> SequenceKind {
    let bytes = sequence.as_bytes();
    if bytes.len() < 2 || bytes[0] != ESC {
        return SequenceKind::Unknown;
    }
    match bytes[1] {
        b'[' => SequenceKind::Csi,
        b']' => SequenceKind::Osc,
        b'O' => SequenceKind::Ss3,
        _ => SequenceKind::Esc,
    }
}

fn is_emoji(code_point: u32) -> bool {
    (0x2600..=0x26ff).contains(&code_point)
        || (0x2700..=0x27bf).contains(&code_point)
        || (0x1f300..=0x1f9ff).contains(&code_point)
        || (0x1fa00..=0x1faff).contains(&code_point)
        || (0x1f1e0..=0x1f1ff).contains(&code_point)
}

fn is_east_asian_wide(code_point: u32) -> bool {
    (0x1100..=0x115f).contains(&code_point)
        || (0x2e80..=0x9fff).contains(&code_point)
        || (0xac00..=0xd7a3).contains(&code_point)
        || (0xf900..=0xfaff).contains(&code_point)
        || (0xfe10..=0xfe1f).contains(&code_point)
        || (0xfe30..=0xfe6f).contains(&code_point)
        || (0xff00..=0xff60).contains(&code_point)
        || (0xffe0..=0xffe6).contains(&code_point)
        || (0x20000..=0x2fffd).contains(&code_point)
        || (0x30000..=0x3fffd).contains(&code_point)
}

fn grapheme_width(grapheme: &str) -> i32 {
    if grapheme.chars().nth(1).is_some() {
        return 2;
    }
    let Some(code_point) = grapheme.chars().next().map(|ch| ch as u32) else {
        return 1;
    };
    if is_emoji(code_point) || is_east_asian_wide(code_point) {
        2
    } else {
        1
    }
}

fn flush_text(text: &str, style: &TextStyle, actions: &mut Vec<Value>) {
    if text.is_empty() {
        return;
    }
    let graphemes: Vec<Value> = text
        .graphemes(true)
        .map(|grapheme| {
            json!({
                "value": grapheme,
                "width": grapheme_width(grapheme),
            })
        })
        .collect();
    if graphemes.is_empty() {
        return;
    }
    actions.push(json!({
        "type": "text",
        "graphemes": graphemes,
        "style": style_json(style),
    }));
}

fn process_text(text: &str, state: &ParserState, actions: &mut Vec<Value>) {
    let mut current = String::new();
    for ch in text.chars() {
        if ch as u32 == BEL as u32 {
            flush_text(&current, &state.style, actions);
            current.clear();
            actions.push(json!({"type": "bell"}));
        } else {
            current.push(ch);
        }
    }
    flush_text(&current, &state.style, actions);
}

const MAX_SAFE_INTEGER: i128 = 9_007_199_254_740_991;

fn is_js_whitespace(ch: char) -> bool {
    (ch.is_whitespace() && ch != '\u{0085}') || ch == '\u{feff}'
}

fn is_negative_zero(input: &str) -> bool {
    let trimmed = input.trim_start_matches(is_js_whitespace);
    let Some(rest) = trimmed.strip_prefix('-') else {
        return false;
    };
    let mut digits = rest.chars().take_while(|ch| ch.is_ascii_digit()).peekable();
    if digits.peek().is_none() {
        return false;
    }
    digits.all(|ch| ch == '0')
}

fn parse_int_prefix(input: &str) -> Result<i64, ()> {
    let trimmed = input.trim_start_matches(is_js_whitespace);
    let mut chars = trimmed.chars().peekable();
    let mut sign = 1i64;
    match chars.peek().copied() {
        Some('-') => {
            sign = -1;
            chars.next();
        }
        Some('+') => {
            chars.next();
        }
        _ => {}
    }
    let mut digits = String::new();
    while let Some(ch) = chars.peek().copied() {
        if !ch.is_ascii_digit() {
            break;
        }
        digits.push(ch);
        chars.next();
    }
    if digits.is_empty() {
        Err(())
    } else {
        let significant = digits.trim_start_matches('0');
        if significant.is_empty() {
            return Ok(0);
        }
        let value = significant.parse::<i128>().map_err(|_| ())?;
        if value > MAX_SAFE_INTEGER {
            return Err(());
        }
        Ok((value as i64) * sign)
    }
}

fn parse_csi_params(param_str: &str) -> Result<Vec<i64>, ()> {
    if param_str.is_empty() {
        return Ok(Vec::new());
    }
    param_str
        .split(|ch| ch == ';' || ch == ':')
        .map(|part| {
            if part.is_empty() {
                Ok(0)
            } else if is_negative_zero(part) {
                Err(())
            } else {
                parse_int_prefix(part)
            }
        })
        .collect()
}

fn sgr_params_safe(param_str: &str) -> bool {
    for part in param_str.split(|ch| ch == ';' || ch == ':') {
        let digits: String = part.chars().filter(char::is_ascii_digit).collect();
        let significant = digits.trim_start_matches('0');
        if significant.is_empty() {
            continue;
        }
        if significant.len() > 16 {
            return false;
        }
        let Ok(value) = significant.parse::<u64>() else {
            return false;
        };
        if i128::from(value) > MAX_SAFE_INTEGER {
            return false;
        }
    }
    true
}

fn cursor_move(direction: &str, count: i64) -> Value {
    json!({"type": "cursor", "action": {"type": "move", "direction": direction, "count": count}})
}

fn parse_csi(raw_sequence: &str) -> Result<Option<CsiResult>, ()> {
    let inner = &raw_sequence[2..];
    if inner.is_empty() {
        return Ok(None);
    }
    if !inner.is_ascii() {
        return Err(());
    }
    let bytes = inner.as_bytes();
    let Some(&final_byte) = bytes.last() else {
        return Ok(None);
    };
    let before_final = &inner[..inner.len() - 1];
    let mut private_mode: Option<u8> = None;
    let mut param_str = before_final;
    if let Some(&first) = before_final.as_bytes().first() {
        if matches!(first, b'?' | b'>' | b'=') {
            private_mode = Some(first);
            param_str = &before_final[1..];
        }
    }
    let mut intermediate = "";
    let mut intermediate_start = param_str.len();
    while intermediate_start > 0 {
        let byte = param_str.as_bytes()[intermediate_start - 1];
        if byte.is_ascii_digit() || byte == b';' || byte == b':' {
            break;
        }
        intermediate_start -= 1;
    }
    if intermediate_start < param_str.len() {
        intermediate = &param_str[intermediate_start..];
        param_str = &param_str[..intermediate_start];
    }
    let params = parse_csi_params(param_str)?;
    let p0 = params.first().copied().unwrap_or(1);
    let p1 = params.get(1).copied().unwrap_or(1);

    if final_byte == b'm' && private_mode.is_none() {
        if !sgr_params_safe(param_str) {
            return Err(());
        }
        return Ok(Some(CsiResult::Sgr(param_str.to_string())));
    }

    if final_byte == b'A' {
        return Ok(Some(CsiResult::Action(cursor_move("up", p0))));
    }
    if final_byte == b'B' {
        return Ok(Some(CsiResult::Action(cursor_move("down", p0))));
    }
    if final_byte == b'C' {
        return Ok(Some(CsiResult::Action(cursor_move("forward", p0))));
    }
    if final_byte == b'D' {
        return Ok(Some(CsiResult::Action(cursor_move("back", p0))));
    }
    if final_byte == b'E' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "cursor",
            "action": {"type": "nextLine", "count": p0},
        }))));
    }
    if final_byte == b'F' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "cursor",
            "action": {"type": "prevLine", "count": p0},
        }))));
    }
    if final_byte == b'G' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "cursor",
            "action": {"type": "column", "col": p0},
        }))));
    }
    if final_byte == b'H' || final_byte == b'f' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "cursor",
            "action": {"type": "position", "row": p0, "col": p1},
        }))));
    }
    if final_byte == b'd' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "cursor",
            "action": {"type": "row", "row": p0},
        }))));
    }

    if final_byte == b'J' {
        let region = match params.first().copied().unwrap_or(0) {
            0 => "toEnd",
            1 => "toStart",
            2 => "all",
            3 => "scrollback",
            _ => "toEnd",
        };
        return Ok(Some(CsiResult::Action(json!({
            "type": "erase",
            "action": {"type": "display", "region": region},
        }))));
    }
    if final_byte == b'K' {
        let region = match params.first().copied().unwrap_or(0) {
            0 => "toEnd",
            1 => "toStart",
            2 => "all",
            _ => "toEnd",
        };
        return Ok(Some(CsiResult::Action(json!({
            "type": "erase",
            "action": {"type": "line", "region": region},
        }))));
    }
    if final_byte == b'X' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "erase",
            "action": {"type": "chars", "count": p0},
        }))));
    }

    if final_byte == b'S' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "scroll",
            "action": {"type": "up", "count": p0},
        }))));
    }
    if final_byte == b'T' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "scroll",
            "action": {"type": "down", "count": p0},
        }))));
    }
    if final_byte == b'r' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "scroll",
            "action": {"type": "setRegion", "top": p0, "bottom": p1},
        }))));
    }

    if final_byte == b's' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "cursor",
            "action": {"type": "save"},
        }))));
    }
    if final_byte == b'u' {
        return Ok(Some(CsiResult::Action(json!({
            "type": "cursor",
            "action": {"type": "restore"},
        }))));
    }

    if final_byte == b'q' && intermediate == " " {
        let (style, blinking) = match p0 {
            0 | 1 => ("block", true),
            2 => ("block", false),
            3 => ("underline", true),
            4 => ("underline", false),
            5 => ("bar", true),
            6 => ("bar", false),
            _ => ("block", true),
        };
        return Ok(Some(CsiResult::Action(json!({
            "type": "cursor",
            "action": {"type": "style", "style": style, "blinking": blinking},
        }))));
    }

    if private_mode == Some(b'?') && (final_byte == b'h' || final_byte == b'l') {
        let enabled = final_byte == b'h';
        if p0 == 25 {
            return Ok(Some(CsiResult::Action(json!({
                "type": "cursor",
                "action": {"type": if enabled { "show" } else { "hide" }},
            }))));
        }
        if p0 == 47 || p0 == 1049 {
            return Ok(Some(CsiResult::Action(json!({
                "type": "mode",
                "action": {"type": "alternateScreen", "enabled": enabled},
            }))));
        }
        if p0 == 2004 {
            return Ok(Some(CsiResult::Action(json!({
                "type": "mode",
                "action": {"type": "bracketedPaste", "enabled": enabled},
            }))));
        }
        if p0 == 1000 || p0 == 1002 || p0 == 1003 {
            let mode = if !enabled {
                "off"
            } else if p0 == 1000 {
                "normal"
            } else if p0 == 1002 {
                "button"
            } else {
                "any"
            };
            return Ok(Some(CsiResult::Action(json!({
                "type": "mode",
                "action": {"type": "mouseTracking", "mode": mode},
            }))));
        }
        if p0 == 1004 {
            return Ok(Some(CsiResult::Action(json!({
                "type": "mode",
                "action": {"type": "focusEvents", "enabled": enabled},
            }))));
        }
    }

    Ok(Some(CsiResult::Action(json!({
        "type": "unknown",
        "sequence": raw_sequence,
    }))))
}

fn parse_esc(chars: &str) -> Option<Value> {
    let first = chars.chars().next()?;
    match first {
        'c' => Some(json!({"type": "reset"})),
        '7' => Some(json!({"type": "cursor", "action": {"type": "save"}})),
        '8' => Some(json!({"type": "cursor", "action": {"type": "restore"}})),
        'D' => Some(json!({
            "type": "cursor",
            "action": {"type": "move", "direction": "down", "count": 1},
        })),
        'M' => Some(json!({
            "type": "cursor",
            "action": {"type": "move", "direction": "up", "count": 1},
        })),
        'E' => Some(json!({
            "type": "cursor",
            "action": {"type": "nextLine", "count": 1},
        })),
        'H' => None,
        '(' | ')' if chars.chars().count() >= 2 => None,
        _ => Some(json!({
            "type": "unknown",
            "sequence": format!("\x1b{}", chars),
        })),
    }
}

fn parse_osc_color(spec: &str) -> Option<Color> {
    if let Some(hex) = spec.strip_prefix('#') {
        if hex.len() == 6 && hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
            let red = i64::from_str_radix(&hex[0..2], 16).ok()?;
            let green = i64::from_str_radix(&hex[2..4], 16).ok()?;
            let blue = i64::from_str_radix(&hex[4..6], 16).ok()?;
            return Some(Color::Rgb(red, green, blue));
        }
    }
    if spec.len() >= 4
        && spec.is_char_boundary(4)
        && spec.as_bytes()[..4].eq_ignore_ascii_case(b"rgb:")
    {
        let rest = &spec[4..];
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() == 3
            && parts.iter().all(|part| {
                (1..=4).contains(&part.len()) && part.chars().all(|ch| ch.is_ascii_hexdigit())
            })
        {
            let scale = |part: &str| -> Option<i64> {
                let value = i64::from_str_radix(part, 16).ok()?;
                let denominator = 16i64.pow(part.len() as u32) - 1;
                Some(((value as f64 / denominator as f64) * 255.0).round() as i64)
            };
            return Some(Color::Rgb(
                scale(parts[0])?,
                scale(parts[1])?,
                scale(parts[2])?,
            ));
        }
    }
    None
}

fn split_tab_status_pairs(data: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut key = String::new();
    let mut value = String::new();
    let mut in_value = false;
    let mut escaped = false;
    for ch in data.chars() {
        if escaped {
            if in_value {
                value.push(ch);
            } else {
                key.push(ch);
            }
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == ';' {
            pairs.push((std::mem::take(&mut key), std::mem::take(&mut value)));
            in_value = false;
        } else if ch == '=' && !in_value {
            in_value = true;
        } else if in_value {
            value.push(ch);
        } else {
            key.push(ch);
        }
    }
    if !key.is_empty() || in_value {
        pairs.push((key, value));
    }
    pairs
}

fn parse_tab_status(data: &str) -> Value {
    let mut action = Map::new();
    for (key, value) in split_tab_status_pairs(data) {
        match key.as_str() {
            "indicator" => {
                action.insert(
                    "indicator".to_string(),
                    if value.is_empty() {
                        Value::Null
                    } else {
                        match parse_osc_color(&value) {
                            Some(color) => color_json(&color),
                            None => Value::Null,
                        }
                    },
                );
            }
            "status" => {
                action.insert(
                    "status".to_string(),
                    if value.is_empty() {
                        Value::Null
                    } else {
                        Value::String(value)
                    },
                );
            }
            "status-color" => {
                action.insert(
                    "statusColor".to_string(),
                    if value.is_empty() {
                        Value::Null
                    } else {
                        match parse_osc_color(&value) {
                            Some(color) => color_json(&color),
                            None => Value::Null,
                        }
                    },
                );
            }
            _ => {}
        }
    }
    Value::Object(action)
}

fn parse_hyperlink(data: &str) -> Value {
    let mut parts = data.split(';');
    let params_str = parts.next().unwrap_or("");
    let url = parts.collect::<Vec<_>>().join(";");
    if url.is_empty() {
        return json!({"type": "link", "action": {"type": "end"}});
    }
    let mut params = Map::new();
    for pair in params_str.split(':') {
        if let Some((key, value)) = pair.split_once('=') {
            if key == "__proto__" {
                continue;
            }
            params.insert(key.to_string(), Value::String(value.to_string()));
        }
    }
    let mut action = Map::new();
    action.insert("type".to_string(), Value::String("start".to_string()));
    action.insert("url".to_string(), Value::String(url));
    if !params.is_empty() {
        action.insert("params".to_string(), Value::Object(params));
    }
    json!({"type": "link", "action": Value::Object(action)})
}

fn parse_osc(content: &str) -> Option<Value> {
    let (command_str, data) = match content.find(';') {
        Some(index) => (&content[..index], &content[index + 1..]),
        None => (content, ""),
    };
    let Ok(command) = parse_int_prefix(command_str) else {
        return Some(json!({
            "type": "unknown",
            "sequence": format!("\x1b]{}", content),
        }));
    };
    match command {
        0 => Some(json!({"type": "title", "action": {"type": "both", "title": data}})),
        1 => Some(json!({"type": "title", "action": {"type": "iconName", "name": data}})),
        2 => Some(json!({"type": "title", "action": {"type": "windowTitle", "title": data}})),
        8 => Some(parse_hyperlink(data)),
        21337 => Some(json!({"type": "tabStatus", "action": parse_tab_status(data)})),
        _ => Some(json!({
            "type": "unknown",
            "sequence": format!("\x1b]{}", content),
        })),
    }
}

fn process_sequence(
    sequence: &str,
    state: &mut ParserState,
    actions: &mut Vec<Value>,
) -> Result<(), ()> {
    match identify_sequence(sequence) {
        SequenceKind::Csi => match parse_csi(sequence)? {
            Some(CsiResult::Sgr(params)) => {
                state.style = apply_sgr(&params, &state.style);
            }
            Some(CsiResult::Action(action)) => actions.push(action),
            None => {}
        },
        SequenceKind::Osc => {
            let mut content = &sequence[2..];
            if content.ends_with('\x07') {
                content = &content[..content.len() - 1];
            } else if content.ends_with("\x1b\\") {
                content = &content[..content.len() - 2];
            }
            if let Some(action) = parse_osc(content) {
                if action.get("type").and_then(Value::as_str) == Some("link") {
                    if let Some(inner) = action.get("action") {
                        match inner.get("type").and_then(Value::as_str) {
                            Some("start") => {
                                state.in_link = true;
                                state.link_url =
                                    inner.get("url").and_then(Value::as_str).map(str::to_string);
                            }
                            Some("end") => {
                                state.in_link = false;
                                state.link_url = None;
                            }
                            _ => {}
                        }
                    }
                }
                actions.push(action);
            }
        }
        SequenceKind::Esc => {
            if let Some(action) = parse_esc(&sequence[1..]) {
                actions.push(action);
            }
        }
        SequenceKind::Ss3 | SequenceKind::Unknown => {
            actions.push(json!({"type": "unknown", "sequence": sequence}));
        }
    }
    Ok(())
}

pub fn parse_tokens_json(value: &Value) -> Option<Value> {
    let tokens = value.get("tokens")?.as_array()?;
    let state_value = value.get("state");
    let style = state_value
        .and_then(|state| state.get("style"))
        .map(style_from_json)
        .unwrap_or_default();
    let mut state = ParserState {
        style,
        in_link: state_value
            .and_then(|state| state.get("inLink"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        link_url: state_value
            .and_then(|state| state.get("linkUrl"))
            .and_then(Value::as_str)
            .map(str::to_string),
    };
    let mut actions = Vec::new();
    for token in tokens {
        let token_type = token.get("type")?.as_str()?;
        let token_value = token.get("value")?.as_str()?;
        match token_type {
            "text" => process_text(token_value, &state, &mut actions),
            "sequence" => process_sequence(token_value, &mut state, &mut actions).ok()?,
            _ => return None,
        }
    }
    let mut out_state = Map::new();
    out_state.insert("style".to_string(), style_json(&state.style));
    out_state.insert("inLink".to_string(), Value::Bool(state.in_link));
    out_state.insert(
        "linkUrl".to_string(),
        match state.link_url {
            Some(url) => Value::String(url),
            None => Value::Null,
        },
    );
    Some(json!({
        "actions": actions,
        "state": Value::Object(out_state),
    }))
}
