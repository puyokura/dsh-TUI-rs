use serde_json::{Map, Value};

use crate::wrap::{for_each_segment, Segment};

const NAMED_COLORS: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "brightBlack",
    "brightRed",
    "brightGreen",
    "brightYellow",
    "brightBlue",
    "brightMagenta",
    "brightCyan",
    "brightWhite",
];

const UNDERLINE_STYLES: [&str; 6] = ["none", "single", "double", "curly", "dotted", "dashed"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Color {
    Default,
    Named(usize),
    Indexed(i64),
    Rgb(i64, i64, i64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TextStyle {
    bold: bool,
    dim: bool,
    italic: bool,
    underline: &'static str,
    blink: bool,
    inverse: bool,
    hidden: bool,
    strikethrough: bool,
    overline: bool,
    fg: Color,
    bg: Color,
    underline_color: Color,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            bold: false,
            dim: false,
            italic: false,
            underline: "none",
            blink: false,
            inverse: false,
            hidden: false,
            strikethrough: false,
            overline: false,
            fg: Color::Default,
            bg: Color::Default,
            underline_color: Color::Default,
        }
    }
}

#[derive(Clone)]
struct Param {
    value: Option<i64>,
    subparams: Vec<i64>,
    colon: bool,
}

struct Run {
    text: String,
    style: TextStyle,
    url: Option<String>,
}

fn parse_params(input: &str) -> Vec<Param> {
    if input.is_empty() {
        return vec![Param {
            value: Some(0),
            subparams: Vec::new(),
            colon: false,
        }];
    }
    let bytes = input.as_bytes();
    let mut result = Vec::new();
    let mut value: Option<i64> = None;
    let mut subparams = Vec::new();
    let mut colon = false;
    let mut number = String::new();
    let mut in_sub = false;
    for index in 0..=bytes.len() {
        let byte = bytes.get(index).copied();
        if byte == Some(b';') || byte.is_none() {
            let parsed = if number.is_empty() {
                None
            } else {
                number.parse::<i64>().ok()
            };
            if in_sub {
                if let Some(value) = parsed {
                    subparams.push(value);
                }
            } else {
                value = parsed;
            }
            result.push(Param {
                value,
                subparams: std::mem::take(&mut subparams),
                colon,
            });
            value = None;
            colon = false;
            number.clear();
            in_sub = false;
        } else if byte == Some(b':') {
            let parsed = if number.is_empty() {
                None
            } else {
                number.parse::<i64>().ok()
            };
            if !in_sub {
                value = parsed;
                colon = true;
                in_sub = true;
            } else if let Some(value) = parsed {
                subparams.push(value);
            }
            number.clear();
        } else if let Some(byte) = byte {
            if byte.is_ascii_digit() {
                number.push(byte as char);
            }
        }
    }
    result
}

fn parse_extended_color(params: &[Param], index: usize) -> Option<Color> {
    let param = params.get(index)?;
    if param.colon && !param.subparams.is_empty() {
        if param.subparams[0] == 5 && param.subparams.len() >= 2 {
            return Some(Color::Indexed(param.subparams[1]));
        }
        if param.subparams[0] == 2 && param.subparams.len() >= 4 {
            let offset = if param.subparams.len() >= 5 { 1 } else { 0 };
            return Some(Color::Rgb(
                param.subparams[1 + offset],
                param.subparams[2 + offset],
                param.subparams[3 + offset],
            ));
        }
    }
    let next = params.get(index + 1)?;
    if next.value == Some(5) && params.get(index + 2).and_then(|p| p.value).is_some() {
        return Some(Color::Indexed(params[index + 2].value.unwrap()));
    }
    if next.value == Some(2) {
        let red = params.get(index + 2).and_then(|p| p.value);
        let green = params.get(index + 3).and_then(|p| p.value);
        let blue = params.get(index + 4).and_then(|p| p.value);
        if let (Some(red), Some(green), Some(blue)) = (red, green, blue) {
            return Some(Color::Rgb(red, green, blue));
        }
    }
    None
}

pub(crate) fn apply_sgr(param_string: &str, style: &TextStyle) -> TextStyle {
    let params = parse_params(param_string);
    let mut result = style.clone();
    let mut index = 0usize;
    while index < params.len() {
        let param = &params[index];
        let code = param.value.unwrap_or(0);
        match code {
            0 => result = TextStyle::default(),
            1 => result.bold = true,
            2 => result.dim = true,
            3 => result.italic = true,
            4 => {
                result.underline = if param.colon {
                    param
                        .subparams
                        .first()
                        .and_then(|value| usize::try_from(*value).ok())
                        .and_then(|index| UNDERLINE_STYLES.get(index).copied())
                        .unwrap_or("single")
                } else {
                    "single"
                };
            }
            5 | 6 => result.blink = true,
            7 => result.inverse = true,
            8 => result.hidden = true,
            9 => result.strikethrough = true,
            21 => result.underline = "double",
            22 => {
                result.bold = false;
                result.dim = false;
            }
            23 => result.italic = false,
            24 => result.underline = "none",
            25 => result.blink = false,
            27 => result.inverse = false,
            28 => result.hidden = false,
            29 => result.strikethrough = false,
            53 => result.overline = true,
            55 => result.overline = false,
            30..=37 => result.fg = Color::Named((code - 30) as usize),
            39 => result.fg = Color::Default,
            40..=47 => result.bg = Color::Named((code - 40) as usize),
            49 => result.bg = Color::Default,
            90..=97 => result.fg = Color::Named((code - 90 + 8) as usize),
            100..=107 => result.bg = Color::Named((code - 100 + 8) as usize),
            38 | 48 | 58 => {
                if let Some(color) = parse_extended_color(&params, index) {
                    if code == 38 {
                        result.fg = color.clone();
                    } else if code == 48 {
                        result.bg = color.clone();
                    } else {
                        result.underline_color = color.clone();
                    }
                    index += if param.colon {
                        1
                    } else if matches!(color, Color::Indexed(_)) {
                        3
                    } else {
                        5
                    };
                    continue;
                }
            }
            59 => result.underline_color = Color::Default,
            _ => {}
        }
        index += 1;
    }
    result
}

pub(crate) fn color_json(color: &Color) -> Value {
    let mut map = Map::new();
    match color {
        Color::Default => {
            map.insert("type".to_string(), Value::String("default".to_string()));
        }
        Color::Named(index) => {
            map.insert("type".to_string(), Value::String("named".to_string()));
            map.insert(
                "name".to_string(),
                Value::String(NAMED_COLORS[*index].to_string()),
            );
        }
        Color::Indexed(index) => {
            map.insert("type".to_string(), Value::String("indexed".to_string()));
            map.insert("index".to_string(), Value::Number((*index).into()));
        }
        Color::Rgb(red, green, blue) => {
            map.insert("type".to_string(), Value::String("rgb".to_string()));
            map.insert("r".to_string(), Value::Number((*red).into()));
            map.insert("g".to_string(), Value::Number((*green).into()));
            map.insert("b".to_string(), Value::Number((*blue).into()));
        }
    }
    Value::Object(map)
}

pub(crate) fn style_json(style: &TextStyle) -> Value {
    let mut map = Map::new();
    map.insert("bold".to_string(), Value::Bool(style.bold));
    map.insert("dim".to_string(), Value::Bool(style.dim));
    map.insert("italic".to_string(), Value::Bool(style.italic));
    map.insert(
        "underline".to_string(),
        Value::String(style.underline.to_string()),
    );
    map.insert("blink".to_string(), Value::Bool(style.blink));
    map.insert("inverse".to_string(), Value::Bool(style.inverse));
    map.insert("hidden".to_string(), Value::Bool(style.hidden));
    map.insert(
        "strikethrough".to_string(),
        Value::Bool(style.strikethrough),
    );
    map.insert("overline".to_string(), Value::Bool(style.overline));
    map.insert("fg".to_string(), color_json(&style.fg));
    map.insert("bg".to_string(), color_json(&style.bg));
    map.insert(
        "underlineColor".to_string(),
        color_json(&style.underline_color),
    );
    Value::Object(map)
}

fn color_from_json(value: Option<&Value>) -> Color {
    let Some(map) = value.and_then(Value::as_object) else {
        return Color::Default;
    };
    match map.get("type").and_then(Value::as_str) {
        Some("named") => map
            .get("name")
            .and_then(Value::as_str)
            .and_then(|name| NAMED_COLORS.iter().position(|candidate| *candidate == name))
            .map(Color::Named)
            .unwrap_or(Color::Default),
        Some("indexed") => map
            .get("index")
            .and_then(Value::as_i64)
            .map(Color::Indexed)
            .unwrap_or(Color::Default),
        Some("rgb") => match (
            map.get("r").and_then(Value::as_i64),
            map.get("g").and_then(Value::as_i64),
            map.get("b").and_then(Value::as_i64),
        ) {
            (Some(red), Some(green), Some(blue)) => Color::Rgb(red, green, blue),
            _ => Color::Default,
        },
        _ => Color::Default,
    }
}

pub(crate) fn style_from_json(value: &Value) -> TextStyle {
    let Some(map) = value.as_object() else {
        return TextStyle::default();
    };
    let bool_field = |name: &str| map.get(name).and_then(Value::as_bool).unwrap_or(false);
    let underline = match map.get("underline").and_then(Value::as_str) {
        Some("single") => "single",
        Some("double") => "double",
        Some("curly") => "curly",
        Some("dotted") => "dotted",
        Some("dashed") => "dashed",
        _ => "none",
    };
    TextStyle {
        bold: bool_field("bold"),
        dim: bool_field("dim"),
        italic: bool_field("italic"),
        underline,
        blink: bool_field("blink"),
        inverse: bool_field("inverse"),
        hidden: bool_field("hidden"),
        strikethrough: bool_field("strikethrough"),
        overline: bool_field("overline"),
        fg: color_from_json(map.get("fg")),
        bg: color_from_json(map.get("bg")),
        underline_color: color_from_json(map.get("underlineColor")),
    }
}

fn push_run(runs: &mut Vec<Run>, text: &str, style: &TextStyle, url: &Option<String>) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = runs.last_mut() {
        if last.style == *style && last.url == *url {
            last.text.push_str(text);
            return;
        }
    }
    runs.push(Run {
        text: text.to_string(),
        style: style.clone(),
        url: url.clone(),
    });
}

fn parse_ansi_text_inner(text: &str) -> Vec<Run> {
    let mut style = TextStyle::default();
    let mut link_url: Option<String> = None;
    let mut runs = Vec::new();
    for_each_segment(text, |segment| match segment {
        Segment::Plain(plain) => {
            let cleaned: String = plain.chars().filter(|ch| *ch != '\x07').collect();
            push_run(&mut runs, &cleaned, &style, &link_url);
        }
        Segment::Escape(escape) => {
            if escape.starts_with("\x1b[")
                && escape.ends_with('m')
                && escape[2..escape.len() - 1]
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || byte == b';' || byte == b':')
            {
                style = apply_sgr(&escape[2..escape.len() - 1], &style);
            } else if let Some(rest) = escape.strip_prefix("\x1b]8;") {
                let body = if let Some(value) = rest.strip_suffix('\x07') {
                    value
                } else if let Some(value) = rest.strip_suffix("\x1b\\") {
                    value
                } else {
                    rest
                };
                if let Some((_, uri)) = body.split_once(';') {
                    if uri.is_empty() {
                        link_url = None;
                    } else {
                        link_url = Some(uri.to_string());
                    }
                }
            }
        }
    });
    runs
}

pub fn parse_ansi_text_json(text: &str) -> Vec<u8> {
    let runs = parse_ansi_text_inner(text);
    let mut out_runs = Vec::with_capacity(runs.len());
    for run in runs {
        let mut item = Map::new();
        item.insert("text".to_string(), Value::String(run.text));
        item.insert("style".to_string(), style_json(&run.style));
        item.insert(
            "url".to_string(),
            match run.url {
                Some(url) => Value::String(url),
                None => Value::Null,
            },
        );
        out_runs.push(Value::Object(item));
    }
    let mut root = Map::new();
    root.insert("runs".to_string(), Value::Array(out_runs));
    serde_json::to_vec(&Value::Object(root)).unwrap_or_else(|_| b"{\"runs\":[]}".to_vec())
}
