use serde_json::{Map, Value};

struct KeyOut {
    name: Option<String>,
    fn_key: bool,
    ctrl: bool,
    meta: bool,
    shift: bool,
    option: bool,
    super_key: bool,
    sequence: String,
    raw: Option<String>,
    code: Option<String>,
    is_pasted: bool,
    is_repeat: Option<bool>,
    is_release: Option<bool>,
    mouse_col: Option<i64>,
    mouse_row: Option<i64>,
    mouse_button: Option<i64>,
}

impl KeyOut {
    fn new(sequence: &str) -> Self {
        Self {
            name: Some(String::new()),
            fn_key: false,
            ctrl: false,
            meta: false,
            shift: false,
            option: false,
            super_key: false,
            sequence: sequence.to_string(),
            raw: Some(sequence.to_string()),
            code: None,
            is_pasted: false,
            is_repeat: None,
            is_release: None,
            mouse_col: None,
            mouse_row: None,
            mouse_button: None,
        }
    }

    fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("kind".to_string(), Value::String("key".to_string()));
        if let Some(name) = &self.name {
            map.insert("name".to_string(), Value::String(name.clone()));
        }
        map.insert("fn".to_string(), Value::Bool(self.fn_key));
        map.insert("ctrl".to_string(), Value::Bool(self.ctrl));
        map.insert("meta".to_string(), Value::Bool(self.meta));
        map.insert("shift".to_string(), Value::Bool(self.shift));
        map.insert("option".to_string(), Value::Bool(self.option));
        map.insert("super".to_string(), Value::Bool(self.super_key));
        map.insert("sequence".to_string(), Value::String(self.sequence.clone()));
        if let Some(raw) = &self.raw {
            map.insert("raw".to_string(), Value::String(raw.clone()));
        }
        if let Some(code) = &self.code {
            map.insert("code".to_string(), Value::String(code.clone()));
        }
        map.insert("isPasted".to_string(), Value::Bool(self.is_pasted));
        if let Some(value) = self.is_repeat {
            map.insert("isRepeat".to_string(), Value::Bool(value));
        }
        if let Some(value) = self.is_release {
            map.insert("isRelease".to_string(), Value::Bool(value));
        }
        if let Some(value) = self.mouse_col {
            map.insert("mouseCol".to_string(), Value::Number(value.into()));
        }
        if let Some(value) = self.mouse_row {
            map.insert("mouseRow".to_string(), Value::Number(value.into()));
        }
        if let Some(value) = self.mouse_button {
            map.insert("mouseButton".to_string(), Value::Number(value.into()));
        }
        Value::Object(map)
    }
}

fn units_of(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn units_to_string(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

fn parse_int_units(units: &[u16]) -> Option<i64> {
    if units.is_empty() {
        return None;
    }
    let mut value: i64 = 0;
    for unit in units {
        if !(0x30..=0x39).contains(unit) {
            return None;
        }
        value = value.checked_mul(10)?.checked_add((unit - 0x30) as i64)?;
    }
    Some(value)
}

fn read_digits_required(units: &[u16], start: usize) -> Option<(String, usize)> {
    let mut index = start;
    while index < units.len() && (0x30..=0x39).contains(&units[index]) {
        index += 1;
    }
    if index == start {
        return None;
    }
    Some((units_to_string(&units[start..index]), index))
}

fn read_digits_optional(units: &[u16], start: usize) -> (Option<String>, usize) {
    let mut index = start;
    while index < units.len() && (0x30..=0x39).contains(&units[index]) {
        index += 1;
    }
    if index == start {
        (None, start)
    } else {
        (Some(units_to_string(&units[start..index])), index)
    }
}

fn is_ascii_letter(unit: u16) -> bool {
    (0x41..=0x5a).contains(&unit) || (0x61..=0x7a).contains(&unit)
}

fn keycode_to_name(keycode: i64) -> Option<String> {
    let name = match keycode {
        9 => "tab",
        13 => "return",
        27 => "escape",
        32 => "space",
        127 => "backspace",
        57399 => "0",
        57400 => "1",
        57401 => "2",
        57402 => "3",
        57403 => "4",
        57404 => "5",
        57405 => "6",
        57406 => "7",
        57407 => "8",
        57408 => "9",
        57409 => ".",
        57410 => "/",
        57411 => "*",
        57412 => "-",
        57413 => "+",
        57414 => "return",
        57415 => "=",
        57416 => ",",
        57417 => "left",
        57418 => "right",
        57419 => "up",
        57420 => "down",
        57421 => "pageup",
        57422 => "pagedown",
        57423 => "home",
        57424 => "end",
        57425 => "insert",
        57426 => "delete",
        _ => {
            if (32..=126).contains(&keycode) {
                return char::from_u32(keycode as u32)
                    .map(|ch| ch.to_ascii_lowercase().to_string());
            }
            return None;
        }
    };
    Some(name.to_string())
}

fn key_name_lookup(code: &str) -> Option<&'static str> {
    Some(match code {
        "OP" => "f1",
        "OQ" => "f2",
        "OR" => "f3",
        "OS" => "f4",
        "Op" => "0",
        "Oq" => "1",
        "Or" => "2",
        "Os" => "3",
        "Ot" => "4",
        "Ou" => "5",
        "Ov" => "6",
        "Ow" => "7",
        "Ox" => "8",
        "Oy" => "9",
        "Oj" => "*",
        "Ok" => "+",
        "Ol" => ",",
        "Om" => "-",
        "On" => ".",
        "Oo" => "/",
        "OM" => "return",
        "[11~" => "f1",
        "[12~" => "f2",
        "[13~" => "f3",
        "[14~" => "f4",
        "[[A" => "f1",
        "[[B" => "f2",
        "[[C" => "f3",
        "[[D" => "f4",
        "[[E" => "f5",
        "[15~" => "f5",
        "[17~" => "f6",
        "[18~" => "f7",
        "[19~" => "f8",
        "[20~" => "f9",
        "[21~" => "f10",
        "[23~" => "f11",
        "[24~" => "f12",
        "[A" => "up",
        "[B" => "down",
        "[C" => "right",
        "[D" => "left",
        "[E" => "clear",
        "[F" => "end",
        "[H" => "home",
        "OA" => "up",
        "OB" => "down",
        "OC" => "right",
        "OD" => "left",
        "OE" => "clear",
        "OF" => "end",
        "OH" => "home",
        "[1~" => "home",
        "[2~" => "insert",
        "[3~" => "delete",
        "[4~" => "end",
        "[5~" => "pageup",
        "[6~" => "pagedown",
        "[[5~" => "pageup",
        "[[6~" => "pagedown",
        "[7~" => "home",
        "[8~" => "end",
        "[a" => "up",
        "[b" => "down",
        "[c" => "right",
        "[d" => "left",
        "[e" => "clear",
        "[2$" => "insert",
        "[3$" => "delete",
        "[5$" => "pageup",
        "[6$" => "pagedown",
        "[7$" => "home",
        "[8$" => "end",
        "Oa" => "up",
        "Ob" => "down",
        "Oc" => "right",
        "Od" => "left",
        "Oe" => "clear",
        "[2^" => "insert",
        "[3^" => "delete",
        "[5^" => "pageup",
        "[6^" => "pagedown",
        "[7^" => "home",
        "[8^" => "end",
        "[Z" => "tab",
        _ => return None,
    })
}

fn is_shift_key(code: &str) -> bool {
    matches!(
        code,
        "[a" | "[b" | "[c" | "[d" | "[e" | "[2$" | "[3$" | "[5$" | "[6$" | "[7$" | "[8$" | "[Z"
    )
}

fn is_ctrl_key(code: &str) -> bool {
    matches!(
        code,
        "Oa" | "Ob" | "Oc" | "Od" | "Oe" | "[2^" | "[3^" | "[5^" | "[6^" | "[7^" | "[8^"
    )
}

fn decode_modifier(modifier: i64) -> (bool, bool, bool, bool) {
    let value = modifier - 1;
    (
        value & 1 != 0,
        value & 2 != 0,
        value & 4 != 0,
        value & 8 != 0,
    )
}

fn parse_csi_u(units: &[u16]) -> Option<(i64, i64, Option<i64>)> {
    if units.len() < 4 || units[0] != 0x1b || units[1] != 0x5b || *units.last()? != 0x75 {
        return None;
    }
    let inner = &units[2..units.len() - 1];
    let (codepoint_text, mut index) = read_digits_required(inner, 0)?;
    let codepoint = parse_int_units(&codepoint_text.encode_utf16().collect::<Vec<_>>())?;
    if index < inner.len() && inner[index] == 0x3a {
        index += 1;
        while index < inner.len()
            && ((0x30..=0x39).contains(&inner[index]) || inner[index] == 0x3a)
        {
            index += 1;
        }
    }
    let mut modifier = 1i64;
    let mut event_type = None;
    if index < inner.len() && inner[index] == 0x3b {
        index += 1;
        let start = index;
        while index < inner.len() && (0x30..=0x39).contains(&inner[index]) {
            index += 1;
        }
        let group2 = &inner[start..index];
        if !group2.is_empty() {
            let parsed = parse_int_units(group2)?;
            if parsed != 0 {
                modifier = parsed;
            }
        }
        if index < inner.len() && inner[index] == 0x3a {
            index += 1;
            let (event_text, next) = read_digits_required(inner, index)?;
            event_type = Some(parse_int_units(&event_text.encode_utf16().collect::<Vec<_>>())?);
            index = next;
        }
        if index < inner.len() && inner[index] == 0x3b {
            index += 1;
            while index < inner.len()
                && ((0x30..=0x39).contains(&inner[index]) || inner[index] == 0x3a)
            {
                index += 1;
            }
        }
    }
    if index != inner.len() {
        return None;
    }
    Some((codepoint, modifier, event_type))
}

fn parse_modify_other_keys(units: &[u16]) -> Option<(i64, i64)> {
    let prefix: [u16; 5] = [0x1b, 0x5b, 0x32, 0x37, 0x3b];
    if units.len() < prefix.len() || units[..5] != prefix {
        return None;
    }
    let (modifier_text, index) = read_digits_required(units, 5)?;
    if units.get(index) != Some(&0x3b) {
        return None;
    }
    let (keycode_text, index) = read_digits_required(units, index + 1)?;
    if units.get(index) != Some(&0x7e) {
        return None;
    }
    Some((
        parse_int_units(&modifier_text.encode_utf16().collect::<Vec<_>>())?,
        parse_int_units(&keycode_text.encode_utf16().collect::<Vec<_>>())?,
    ))
}

fn parse_sgr_mouse(units: &[u16]) -> Option<(i64, i64, i64, char)> {
    if units.len() < 9 || units[0] != 0x1b || units[1] != 0x5b || units[2] != 0x3c {
        return None;
    }
    let (button_text, index) = read_digits_required(units, 3)?;
    if units.get(index) != Some(&0x3b) {
        return None;
    }
    let (col_text, index) = read_digits_required(units, index + 1)?;
    if units.get(index) != Some(&0x3b) {
        return None;
    }
    let (row_text, index) = read_digits_required(units, index + 1)?;
    let final_unit = *units.get(index)?;
    if index + 1 != units.len() || (final_unit != 0x4d && final_unit != 0x6d) {
        return None;
    }
    Some((
        parse_int_units(&button_text.encode_utf16().collect::<Vec<_>>())?,
        parse_int_units(&col_text.encode_utf16().collect::<Vec<_>>())?,
        parse_int_units(&row_text.encode_utf16().collect::<Vec<_>>())?,
        final_unit as u8 as char,
    ))
}

struct FnParts {
    prefix: String,
    p2: Option<String>,
    p3: Option<String>,
    p4: Option<String>,
    p5: Option<String>,
    p6: Option<String>,
    p7: Option<String>,
    p8: Option<String>,
    double_escape: bool,
}

fn try_fn_first(units: &[u16], start: usize) -> Option<(Option<String>, Option<String>, Option<String>, String, usize)> {
    let (p2, mut index) = read_digits_required(units, start)?;
    let mut p3 = None;
    let mut p4 = None;
    if units.get(index) == Some(&0x3b) {
        let (digits, next) = read_digits_required(units, index + 1)?;
        p3 = Some(digits);
        index = next;
        if units.get(index) == Some(&0x3a) {
            let (event, next) = read_digits_required(units, index + 1)?;
            p4 = Some(event);
            index = next;
        }
    }
    let final_unit = *units.get(index)?;
    if final_unit != 0x7e && final_unit != 0x5e && final_unit != 0x24 {
        return None;
    }
    Some((
        Some(p2),
        p3,
        p4,
        char::from_u32(final_unit as u32)?.to_string(),
        index + 1,
    ))
}

fn try_fn_second(units: &[u16], start: usize) -> Option<(Option<String>, Option<String>, String)> {
    let mut index = start;
    if units.len() >= index + 2 && units[index] == 0x31 && units[index + 1] == 0x3b {
        index += 2;
    }
    let (p6, next) = read_digits_optional(units, index);
    index = next;
    let mut p7 = None;
    if units.get(index) == Some(&0x3a) {
        let (event, next) = read_digits_required(units, index + 1)?;
        p7 = Some(event);
        index = next;
    }
    let final_unit = *units.get(index)?;
    if !is_ascii_letter(final_unit) {
        return None;
    }
    Some((
        p6,
        p7,
        char::from_u32(final_unit as u32)?.to_string(),
    ))
}

fn parse_fn_key(units: &[u16]) -> Option<FnParts> {
    if units.first() != Some(&0x1b) {
        return None;
    }
    let mut index = 0usize;
    while index < units.len() && units[index] == 0x1b {
        index += 1;
    }
    let double_escape = index >= 2;
    let prefix;
    if index + 1 < units.len() && units[index] == 0x5b && units[index + 1] == 0x5b {
        prefix = "[[";
        index += 2;
    } else if units.get(index) == Some(&0x5b) {
        prefix = "[";
        index += 1;
    } else if units.get(index) == Some(&0x4f) {
        prefix = "O";
        index += 1;
    } else if units.get(index) == Some(&0x4e) {
        prefix = "N";
        index += 1;
    } else {
        return None;
    }
    if let Some((p2, p3, p4, p5, _end)) = try_fn_first(units, index) {
        return Some(FnParts {
            prefix: prefix.to_string(),
            p2,
            p3,
            p4,
            p5: Some(p5),
            p6: None,
            p7: None,
            p8: None,
            double_escape,
        });
    }
    if let Some((p6, p7, p8)) = try_fn_second(units, index) {
        return Some(FnParts {
            prefix: prefix.to_string(),
            p2: None,
            p3: None,
            p4: None,
            p5: None,
            p6,
            p7,
            p8: Some(p8),
            double_escape,
        });
    }
    None
}

fn is_complete_csi(units: &[u16]) -> bool {
    if units.len() < 3 || units[0] != 0x1b || units[1] != 0x5b {
        return false;
    }
    let mut index = 2usize;
    while index < units.len() && (0x30..=0x3f).contains(&units[index]) {
        index += 1;
    }
    while index < units.len() && (0x20..=0x2f).contains(&units[index]) {
        index += 1;
    }
    index + 1 == units.len() && (0x40..=0x7e).contains(&units[index])
}

fn create_nav_key(sequence: &str, name: &str, ctrl: bool, kitty_event_types: bool) -> Value {
    let mut key = KeyOut::new(sequence);
    key.name = Some(name.to_string());
    key.ctrl = ctrl;
    if kitty_event_types {
        key.is_repeat = Some(false);
    }
    key.to_json()
}

fn create_wheel_key(
    sequence: &str,
    name: &str,
    col: i64,
    row: i64,
    button: i64,
) -> Value {
    let mut key = KeyOut::new(sequence);
    key.name = Some(name.to_string());
    key.ctrl = button & 0x10 != 0;
    key.meta = button & 0x08 != 0;
    key.shift = button & 0x04 != 0;
    key.mouse_col = Some(col);
    key.mouse_row = Some(row);
    key.mouse_button = Some(button);
    key.to_json()
}

fn parse_keypress_value(input: &str, kitty_event_types: bool) -> Value {
    let units = units_of(input);
    let mut key = KeyOut::new(input);

    if let Some((codepoint, modifier, event_type)) = parse_csi_u(&units) {
        let (shift, meta, ctrl, super_key) = decode_modifier(modifier);
        let name = keycode_to_name(codepoint);
        key.name = name.clone();
        key.ctrl = ctrl;
        key.meta = meta;
        key.shift = shift;
        key.super_key = super_key;
        match event_type {
            Some(1) => key.is_repeat = Some(false),
            Some(2) => key.is_repeat = Some(true),
            Some(3) => key.is_release = Some(true),
            _ => {
                if kitty_event_types && name.is_some() {
                    key.is_repeat = Some(false);
                }
            }
        }
        return key.to_json();
    }

    if let Some((modifier, keycode)) = parse_modify_other_keys(&units) {
        let (shift, meta, ctrl, super_key) = decode_modifier(modifier);
        key.name = keycode_to_name(keycode);
        key.ctrl = ctrl;
        key.meta = meta;
        key.shift = shift;
        key.super_key = super_key;
        return key.to_json();
    }

    if let Some((button, col, row, _final)) = parse_sgr_mouse(&units) {
        let direction = button & 0x43;
        let name = match direction {
            0x40 => Some("wheelup"),
            0x41 => Some("wheeldown"),
            0x42 => Some("wheelleft"),
            0x43 => Some("wheelright"),
            _ => None,
        };
        if let Some(name) = name {
            return create_wheel_key(input, name, col - 1, row - 1, button);
        }
        return create_nav_key(input, "mouse", false, false);
    }

    if units.len() == 6
        && units[0] == 0x1b
        && units[1] == 0x5b
        && units[2] == 0x4d
    {
        let button = units[3] as i64 - 32;
        let col = units[4] as i64 - 32 - 1;
        let row = units[5] as i64 - 32 - 1;
        let direction = button & 0x43;
        let name = match direction {
            0x40 => Some("wheelup"),
            0x41 => Some("wheeldown"),
            0x42 => Some("wheelleft"),
            0x43 => Some("wheelright"),
            _ => None,
        };
        if let Some(name) = name {
            return create_wheel_key(input, name, col, row, button);
        }
        return create_nav_key(input, "mouse", false, false);
    }

    if input == "\r" {
        key.raw = None;
        key.name = Some("return".to_string());
    } else if input == "\x1b\r" || input == "\x1b\n" {
        key.raw = None;
        key.name = Some("return".to_string());
        key.meta = true;
    } else if input == "\n" {
        key.name = Some("enter".to_string());
    } else if input == "\t" {
        key.name = Some("tab".to_string());
    } else if input == "\x08" || input == "\x1b\x08" {
        key.name = Some("backspace".to_string());
        key.meta = input.starts_with('\x1b');
    } else if input == "\x7f" || input == "\x1b\x7f" {
        key.name = Some("backspace".to_string());
        key.meta = input.starts_with('\x1b');
    } else if input == "\x1b" || input == "\x1b\x1b" {
        key.name = Some("escape".to_string());
        key.meta = units.len() == 2;
    } else if input == " " || input == "\x1b " {
        key.name = Some("space".to_string());
        key.meta = units.len() == 2;
    } else if input == "\x1f" {
        key.name = Some("_".to_string());
        key.ctrl = true;
    } else if units.len() == 1 && units[0] <= 0x1a {
        let name = char::from_u32(units[0] as u32 + 0x61 - 1).unwrap_or('\0');
        key.name = Some(name.to_string());
        key.ctrl = true;
    } else if units.len() == 1 && (0x30..=0x39).contains(&units[0]) {
        key.name = Some("number".to_string());
    } else if units.len() == 1 && (0x61..=0x7a).contains(&units[0]) {
        key.name = Some(input.to_string());
    } else if units.len() == 1 && (0x41..=0x5a).contains(&units[0]) {
        key.name = Some(input.to_ascii_lowercase());
        key.shift = true;
    } else if units.len() == 2
        && units[0] == 0x1b
        && ((0x41..=0x5a).contains(&units[1])
            || (0x61..=0x7a).contains(&units[1])
            || (0x30..=0x39).contains(&units[1]))
    {
        key.meta = true;
        key.shift = (0x41..=0x5a).contains(&units[1]);
    } else if let Some(parts) = parse_fn_key(&units) {
        key.option = parts.double_escape;
        let code = format!(
            "{}{}{}{}",
            parts.prefix,
            parts.p2.unwrap_or_default(),
            parts.p5.unwrap_or_default(),
            parts.p8.unwrap_or_default()
        );
        let modifier_raw = parts.p3.or(parts.p6).unwrap_or_else(|| "1".to_string());
        let modifier_value = parse_int_units(&modifier_raw.encode_utf16().collect::<Vec<_>>()).unwrap_or(1);
        let modifier = modifier_value - 1;
        key.ctrl = modifier & 4 != 0;
        key.meta = modifier & 2 != 0;
        key.super_key = modifier & 8 != 0;
        key.shift = modifier & 1 != 0;
        key.code = Some(code.clone());
        let name = key_name_lookup(&code);
        key.name = name.map(str::to_string);
        key.shift = is_shift_key(&code) || key.shift;
        key.ctrl = is_ctrl_key(&code) || key.ctrl;
        let event_raw = parts.p4.or(parts.p7);
        let event_type = event_raw.and_then(|value| parse_int_units(&value.encode_utf16().collect::<Vec<_>>()));
        match event_type {
            Some(1) => key.is_repeat = Some(false),
            Some(2) => key.is_repeat = Some(true),
            Some(3) => key.is_release = Some(true),
            _ => {
                if kitty_event_types && key.name.is_some() {
                    key.is_repeat = Some(false);
                }
            }
        }
    }

    if key.raw.as_deref() == Some("\x1bb") {
        key.meta = true;
        key.name = Some("left".to_string());
    } else if key.raw.as_deref() == Some("\x1bf") {
        key.meta = true;
        key.name = Some("right".to_string());
    }

    match input {
        "\x1b[1~" => return create_nav_key(input, "home", false, kitty_event_types),
        "\x1b[4~" => return create_nav_key(input, "end", false, kitty_event_types),
        "\x1b[5~" => return create_nav_key(input, "pageup", false, kitty_event_types),
        "\x1b[6~" => return create_nav_key(input, "pagedown", false, kitty_event_types),
        "\x1b[1;5D" => return create_nav_key(input, "left", true, kitty_event_types),
        "\x1b[1;5C" => return create_nav_key(input, "right", true, kitty_event_types),
        _ => {}
    }

    let name_missing = key.name.as_deref().map_or(true, |name| name.is_empty());
    if name_missing && key.code.is_none() && is_complete_csi(&units) {
        key.code = Some(input[1..].to_string());
    }

    key.to_json()
}

pub fn parse_keypress_json(input: &str, kitty_event_types: bool) -> Vec<u8> {
    let value = parse_keypress_value(input, kitty_event_types);
    serde_json::to_vec(&value).unwrap_or_else(|_| b"{}".to_vec())
}
