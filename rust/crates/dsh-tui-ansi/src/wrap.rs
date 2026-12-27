use dsh_tui_text::string_width_plain;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

const TAB_SIZE: usize = 8;

#[derive(Clone, Debug)]
pub struct WrapOptions {
    pub hard: bool,
    pub word_wrap: bool,
    pub trim: bool,
}

pub(crate) enum AnsiMatch {
    Sgr(String),
    Link { parameters: String, uri: String },
    Other,
}

pub(crate) struct MatchInfo {
    end: usize,
    kind: AnsiMatch,
}

pub(crate) enum Segment<'a> {
    Plain(&'a str),
    Escape(&'a str),
}

struct WrapToken {
    value: String,
    width: usize,
}

struct Word {
    value: String,
    plain_text: String,
    separator: &'static str,
    width: usize,
}

struct SgrToken {
    code: i32,
    open: String,
    has_arguments: bool,
}

#[derive(Clone)]
struct ActiveStyle {
    family: String,
    open: String,
    close: i32,
}

fn match_csi(text: &str, after: usize, _start: usize) -> Option<MatchInfo> {
    let bytes = text.as_bytes();
    let mut index = after;
    let params_start = index;
    while index < bytes.len() && (0x30..=0x3f).contains(&bytes[index]) {
        index += 1;
    }
    let params_end = index;
    while index < bytes.len() && (0x20..=0x2f).contains(&bytes[index]) {
        index += 1;
    }
    let intermediates_end = index;
    if index >= bytes.len() || !(0x40..=0x7e).contains(&bytes[index]) {
        return None;
    }
    let final_byte = bytes[index];
    let end = index + 1;
    let kind = if final_byte == b'm'
        && intermediates_end == params_end
        && bytes[params_start..params_end]
            .iter()
            .all(|byte| byte.is_ascii_digit() || *byte == b';' || *byte == b':')
    {
        AnsiMatch::Sgr(text[params_start..params_end].to_string())
    } else {
        AnsiMatch::Other
    };
    Some(MatchInfo { end, kind })
}

fn match_osc(text: &str, after: usize, _start: usize) -> Option<MatchInfo> {
    let mut index = after;
    while index < text.len() {
        let ch = text[index..].chars().next()?;
        if ch == '\x07' {
            return osc_match(text, after, index, index + 1);
        }
        if ch == '\x1b' && text[index + 1..].starts_with('\\') {
            return osc_match(text, after, index, index + 2);
        }
        if ch <= '\u{1f}' || ('\u{7f}'..='\u{9f}').contains(&ch) {
            return None;
        }
        index += ch.len_utf8();
    }
    None
}

fn osc_match(text: &str, payload_start: usize, payload_end: usize, end: usize) -> Option<MatchInfo> {
    let payload = &text[payload_start..payload_end];
    if let Some(rest) = payload.strip_prefix("8;") {
        if let Some(semicolon) = rest.find(';') {
            let parameters = rest[..semicolon].to_string();
            let uri = rest[semicolon + 1..].to_string();
            return Some(MatchInfo {
                end,
                kind: AnsiMatch::Link { parameters, uri },
            });
        }
    }
    Some(MatchInfo {
        end,
        kind: AnsiMatch::Other,
    })
}

fn match_ansi_at(text: &str, index: usize) -> Option<MatchInfo> {
    let ch = text[index..].chars().next()?;
    if ch == '\x1b' {
        let next = text[index + 1..].bytes().next()?;
        if next == b'[' {
            return match_csi(text, index + 2, index);
        }
        if next == b']' {
            return match_osc(text, index + 2, index);
        }
        return None;
    }
    if ch == '\u{9b}' {
        return match_csi(text, index + ch.len_utf8(), index);
    }
    None
}

pub(crate) fn for_each_segment<'a>(text: &'a str, mut callback: impl FnMut(Segment<'a>)) {
    let mut plain_start = 0usize;
    let mut index = 0usize;
    while index < text.len() {
        let mut introducer = None;
        for (offset, ch) in text[index..].char_indices() {
            if ch == '\x1b' || ch == '\u{9b}' {
                introducer = Some(index + offset);
                break;
            }
        }
        let Some(position) = introducer else {
            break;
        };
        if let Some(matched) = match_ansi_at(text, position) {
            if position > plain_start {
                callback(Segment::Plain(&text[plain_start..position]));
            }
            callback(Segment::Escape(&text[position..matched.end]));
            index = matched.end;
            plain_start = index;
        } else {
            let ch = text[position..].chars().next().unwrap();
            index = position + ch.len_utf8();
        }
    }
    if plain_start < text.len() {
        callback(Segment::Plain(&text[plain_start..]));
    }
}

fn get_width(text: &str) -> usize {
    let mut plain = String::new();
    for_each_segment(text, |segment| {
        if let Segment::Plain(value) = segment {
            plain.push_str(value);
        }
    });
    string_width_plain(&plain)
}

fn get_tokens(text: &str) -> Vec<WrapToken> {
    let mut tokens = Vec::new();
    for_each_segment(text, |segment| match segment {
        Segment::Plain(plain) => {
            if plain.bytes().all(|byte| (0x20..=0x7e).contains(&byte)) {
                for ch in plain.chars() {
                    tokens.push(WrapToken {
                        value: ch.to_string(),
                        width: 1,
                    });
                }
            } else {
                for grapheme in plain.graphemes(true) {
                    tokens.push(WrapToken {
                        value: grapheme.to_string(),
                        width: string_width_plain(grapheme),
                    });
                }
            }
        }
        Segment::Escape(escape) => tokens.push(WrapToken {
            value: escape.to_string(),
            width: 0,
        }),
    });
    tokens
}

fn is_wide_char(ch: char) -> bool {
    let cp = ch as u32;
    (0x2e80..=0x2eff).contains(&cp)
        || (0x2f00..=0x2fdf).contains(&cp)
        || (0x3000..=0x303f).contains(&cp)
        || (0x3040..=0x30ff).contains(&cp)
        || (0x31f0..=0x31ff).contains(&cp)
        || (0x32d0..=0x32fe).contains(&cp)
        || (0x3300..=0x3357).contains(&cp)
        || (0x3400..=0x4dbf).contains(&cp)
        || (0x4e00..=0x9fff).contains(&cp)
        || (0xa960..=0xa97f).contains(&cp)
        || (0xac00..=0xd7af).contains(&cp)
        || (0xd7b0..=0xd7ff).contains(&cp)
        || (0xf900..=0xfaff).contains(&cp)
        || (0xff01..=0xff60).contains(&cp)
        || (0xff66..=0xff9d).contains(&cp)
        || (0x1100..=0x11ff).contains(&cp)
        || (0x3130..=0x318f).contains(&cp)
        || (0x20000..=0x2a6df).contains(&cp)
        || (0x2a700..=0x2b73f).contains(&cp)
        || (0x2b740..=0x2b81f).contains(&cp)
        || (0x2b820..=0x2ceaf).contains(&cp)
        || (0x2ceb0..=0x2ebef).contains(&cp)
        || (0x30000..=0x323af).contains(&cp)
}

fn grapheme_is_wide(grapheme: &str) -> bool {
    grapheme.chars().any(is_wide_char)
}

fn is_no_row_start(ch: char) -> bool {
    matches!(
        ch,
        '.' | ','
            | ';'
            | ':'
            | '!'
            | '?'
            | ')'
            | ']'
            | '}'
            | '、'
            | '。'
            | '，'
            | '．'
            | '；'
            | '：'
            | '！'
            | '？'
            | '）'
            | '〕'
            | '］'
            | '｝'
            | '〉'
            | '》'
            | '」'
            | '』'
            | '】'
            | '〙'
            | '〗'
            | '〟'
            | '’'
            | '”'
            | '｠'
            | '»'
            | '･'
    )
}

fn is_no_row_end(ch: char) -> bool {
    matches!(
        ch,
        '(' | '['
            | '{'
            | '（'
            | '〔'
            | '［'
            | '｛'
            | '〈'
            | '《'
            | '「'
            | '『'
            | '【'
            | '〘'
            | '〖'
            | '〝'
            | '‘'
            | '“'
            | '｟'
            | '«'
    )
}

fn grapheme_no_row_start(grapheme: &str) -> bool {
    grapheme.chars().any(is_no_row_start)
}

fn grapheme_no_row_end(grapheme: &str) -> bool {
    grapheme.chars().any(is_no_row_end)
}

fn start_word(words: &mut Vec<Word>, separator: &'static str) {
    words.push(Word {
        value: String::new(),
        plain_text: String::new(),
        separator,
        width: 0,
    });
}

fn split_words(string: &str) -> Vec<Word> {
    let mut words = vec![Word {
        value: String::new(),
        plain_text: String::new(),
        separator: "",
        width: 0,
    }];
    let has_wide = string.chars().any(is_wide_char);
    let mut last_cluster = String::new();

    for_each_segment(string, |segment| match segment {
        Segment::Plain(plain) => {
            let parts: Vec<&str> = plain.split(' ').collect();
            if has_wide {
                for (part_index, part) in parts.iter().enumerate() {
                    if part_index > 0 {
                        start_word(&mut words, " ");
                    }
                    for grapheme in part.graphemes(true) {
                        let starts_row = !grapheme_no_row_start(grapheme)
                            && (grapheme_is_wide(grapheme)
                                || (!last_cluster.is_empty() && grapheme_is_wide(&last_cluster)));
                        let current_plain_empty = words.last().map_or(true, |word| word.plain_text.is_empty());
                        if !current_plain_empty
                            && starts_row
                            && !grapheme_no_row_end(&last_cluster)
                        {
                            start_word(&mut words, "");
                        }
                        let current = words.last_mut().unwrap();
                        current.value.push_str(grapheme);
                        current.plain_text.push_str(grapheme);
                        last_cluster = grapheme.to_string();
                    }
                }
                return;
            }
            let current = words.last_mut().unwrap();
            current.value.push_str(parts[0]);
            current.plain_text.push_str(parts[0]);
            for part in parts.iter().skip(1) {
                start_word(&mut words, " ");
                let current = words.last_mut().unwrap();
                current.value.push_str(part);
                current.plain_text.push_str(part);
            }
        }
        Segment::Escape(escape) => {
            words.last_mut().unwrap().value.push_str(escape);
        }
    });

    for word in &mut words {
        word.width = string_width_plain(&word.plain_text);
    }
    words
}

fn parse_js_int(value: &str) -> Option<i32> {
    let trimmed = value.trim_start();
    let mut chars = trimmed.chars().peekable();
    let mut sign = 1i64;
    if let Some(&ch) = chars.peek() {
        if ch == '+' {
            chars.next();
        } else if ch == '-' {
            sign = -1;
            chars.next();
        }
    }
    let mut digits = String::new();
    while let Some(&ch) = chars.peek() {
        if ch.is_ascii_digit() {
            digits.push(ch);
            chars.next();
        } else {
            break;
        }
    }
    if digits.is_empty() {
        return None;
    }
    digits.parse::<i64>().ok().map(|value| (sign * value) as i32)
}

fn get_colon_color_token(parameter: &str) -> Option<SgrToken> {
    let parts: Vec<&str> = parameter.split(':').collect();
    let code = parse_js_int(parts.first()?)?;
    let mode = parse_js_int(parts.get(1).copied().unwrap_or(""))?;
    if ![38, 48, 58].contains(&code) {
        return None;
    }
    if mode == 5
        && parts.len() == 3
        && !parts[2].is_empty()
        && parts[2].chars().all(|ch| ch.is_ascii_digit())
    {
        return Some(SgrToken {
            code,
            open: parameter.to_string(),
            has_arguments: true,
        });
    }
    if mode != 2 {
        return None;
    }
    let (components, color_space): (&[&str], Option<&str>) = if parts.len() == 6 {
        (&parts[3..], Some(parts[2]))
    } else {
        (&parts[2..], None)
    };
    let valid_components = components.len() == 3
        && components
            .iter()
            .all(|component| !component.is_empty() && component.chars().all(|ch| ch.is_ascii_digit()));
    let valid_color_space = color_space.map_or(true, |value| value.chars().all(|ch| ch.is_ascii_digit()));
    if valid_components && valid_color_space {
        return Some(SgrToken {
            code,
            open: parameter.to_string(),
            has_arguments: true,
        });
    }
    None
}

fn get_sgr_tokens(sgr_parameters: &str) -> Vec<SgrToken> {
    let parameters: Vec<&str> = sgr_parameters.split(';').collect();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < parameters.len() {
        let parameter = parameters[index];
        if parameter.contains(':') {
            if let Some(token) = get_colon_color_token(parameter) {
                tokens.push(token);
            }
            index += 1;
            continue;
        }
        let code = if parameter.is_empty() {
            0
        } else {
            match parse_js_int(parameter) {
                Some(value) => value,
                None => {
                    index += 1;
                    continue;
                }
            }
        };
        if code == 38 || code == 48 || code == 58 {
            if index + 1 >= parameters.len() {
                break;
            }
            let mode = parse_js_int(parameters[index + 1]);
            let color_index = parameters.get(index + 2).and_then(|value| parse_js_int(value));
            if mode == Some(5) && color_index.is_some() {
                tokens.push(SgrToken {
                    code,
                    open: format!("{};5;{}", code, color_index.unwrap()),
                    has_arguments: true,
                });
                index += 3;
                continue;
            }
            let red = parameters.get(index + 2).and_then(|value| parse_js_int(value));
            let green = parameters.get(index + 3).and_then(|value| parse_js_int(value));
            let blue = parameters.get(index + 4).and_then(|value| parse_js_int(value));
            if mode == Some(2) && red.is_some() && green.is_some() && blue.is_some() {
                tokens.push(SgrToken {
                    code,
                    open: format!("{};2;{};{};{}", code, red.unwrap(), green.unwrap(), blue.unwrap()),
                    has_arguments: true,
                });
                index += 5;
                continue;
            }
            break;
        }
        tokens.push(SgrToken {
            code,
            open: code.to_string(),
            has_arguments: false,
        });
        index += 1;
    }
    tokens
}

fn is_modifier_close_code(code: i32) -> bool {
    matches!(code, 22 | 23 | 24 | 55 | 27 | 28 | 29 | 39 | 49 | 59)
}

fn remove_active_style(active: &mut Vec<ActiveStyle>, family: &str) {
    if let Some(index) = active.iter().position(|style| style.family == family) {
        active.remove(index);
    }
}

fn upsert_active_style(active: &mut Vec<ActiveStyle>, next: ActiveStyle) {
    remove_active_style(active, &next.family);
    active.push(next);
}

fn remove_modifier_styles_by_close(active: &mut Vec<ActiveStyle>, close: i32) {
    let mut index = active.len();
    while index > 0 {
        index -= 1;
        let style = &active[index];
        if style.family.starts_with("modifier-") && style.close == close {
            active.remove(index);
        }
    }
}

fn apply_sgr_reset_code(code: i32, active: &mut Vec<ActiveStyle>) -> bool {
    if code == 0 {
        active.clear();
        return true;
    }
    if code == 39 {
        remove_active_style(active, "foreground");
        return true;
    }
    if code == 49 {
        remove_active_style(active, "background");
        return true;
    }
    if code == 59 {
        remove_active_style(active, "underlineColor");
        return true;
    }
    if is_modifier_close_code(code) {
        remove_modifier_styles_by_close(active, code);
        return true;
    }
    false
}

fn apply_sgr_token(token: &SgrToken, active: &mut Vec<ActiveStyle>) {
    if apply_sgr_reset_code(token.code, active) {
        return;
    }
    let color_style = if (30..=37).contains(&token.code)
        || (90..=97).contains(&token.code)
        || (token.code == 38 && token.has_arguments)
    {
        Some(("foreground", 39))
    } else if (40..=47).contains(&token.code)
        || (100..=107).contains(&token.code)
        || (token.code == 48 && token.has_arguments)
    {
        Some(("background", 49))
    } else if token.code == 58 && token.has_arguments {
        Some(("underlineColor", 59))
    } else {
        None
    };
    if let Some((family, close)) = color_style {
        upsert_active_style(
            active,
            ActiveStyle {
                family: family.to_string(),
                open: token.open.clone(),
                close,
            },
        );
        return;
    }
    let close = match token.code {
        1 | 2 => Some(22),
        3 => Some(23),
        4 => Some(24),
        53 => Some(55),
        7 => Some(27),
        8 => Some(28),
        9 => Some(29),
        _ => None,
    };
    if let Some(close) = close {
        upsert_active_style(
            active,
            ActiveStyle {
                family: format!("modifier-{}", token.code),
                open: token.open.clone(),
                close,
            },
        );
    }
}

fn apply_sgr_parameters(parameters: &str, active: &mut Vec<ActiveStyle>) {
    for token in get_sgr_tokens(parameters) {
        apply_sgr_token(&token, active);
    }
}

fn apply_sgr_resets(parameters: &str, active: &mut Vec<ActiveStyle>) {
    for token in get_sgr_tokens(parameters) {
        apply_sgr_reset_code(token.code, active);
    }
}

fn apply_leading_sgr_resets(string: &str, start_index: usize, active: &mut Vec<ActiveStyle>) {
    let mut index = start_index;
    while index < string.len() {
        let Some(matched) = match_ansi_at(string, index) else {
            break;
        };
        if let AnsiMatch::Sgr(parameters) = matched.kind {
            apply_sgr_resets(&parameters, active);
        }
        index = matched.end;
    }
}

fn wrap_ansi_code(code: &str) -> String {
    format!("\x1b[{}m", code)
}

fn wrap_ansi_hyperlink(url: &str, parameters: &str) -> String {
    format!("\x1b]8;{};{}\x07", parameters, url)
}

fn get_closing_sgr(active: &[ActiveStyle]) -> String {
    active
        .iter()
        .rev()
        .map(|style| wrap_ansi_code(&style.close.to_string()))
        .collect()
}

fn get_opening_sgr(active: &[ActiveStyle]) -> String {
    active
        .iter()
        .map(|style| wrap_ansi_code(&style.open))
        .collect()
}

fn string_visible_trim_spaces_right(string: &str) -> String {
    if !string.contains(' ') {
        return string.to_string();
    }
    let mut segments: Vec<(String, bool)> = Vec::new();
    for_each_segment(string, |segment| match segment {
        Segment::Plain(plain) => segments.push((plain.to_string(), false)),
        Segment::Escape(escape) => segments.push((escape.to_string(), true)),
    });
    let mut index = segments.len();
    while index > 0 {
        index -= 1;
        if segments[index].1 {
            continue;
        }
        while segments[index].0.ends_with(' ') {
            segments[index].0.pop();
        }
        if get_width(&segments[index].0) > 0 {
            break;
        }
    }
    segments.into_iter().map(|(value, _)| value).collect()
}

fn expand_tabs(line: &str) -> String {
    if !line.contains('\t') {
        return line.to_string();
    }
    let mut visible = 0usize;
    let mut expanded = String::new();
    let mut plain_since_tab = String::new();
    for_each_segment(line, |segment| match segment {
        Segment::Plain(plain) => {
            let parts: Vec<&str> = plain.split('\t').collect();
            for (index, part) in parts.iter().enumerate() {
                expanded.push_str(part);
                plain_since_tab.push_str(part);
                if index < parts.len() - 1 {
                    visible += get_width(&plain_since_tab);
                    plain_since_tab.clear();
                    let spaces = TAB_SIZE - (visible % TAB_SIZE);
                    expanded.push_str(&" ".repeat(spaces));
                    visible += spaces;
                }
            }
        }
        Segment::Escape(escape) => expanded.push_str(escape),
    });
    expanded
}

fn restore_styles_across_rows(pre_string: &str) -> String {
    let mut return_value = String::new();
    let mut active_hyperlink: Option<(String, String)> = None;
    let mut active_styles: Vec<ActiveStyle> = Vec::new();
    let mut index = 0usize;
    let mut copied_index = 0usize;
    while index < pre_string.len() {
        let mut boundary = None;
        for (offset, ch) in pre_string[index..].char_indices() {
            if ch == '\n' || ch == '\x1b' || ch == '\u{9b}' {
                boundary = Some(index + offset);
                break;
            }
        }
        let Some(position) = boundary else {
            break;
        };
        index = position;
        let ch = pre_string[index..].chars().next().unwrap();
        if ch != '\n' {
            let Some(matched) = match_ansi_at(pre_string, index) else {
                index += ch.len_utf8();
                continue;
            };
            match matched.kind {
                AnsiMatch::Sgr(parameters) => {
                    apply_sgr_parameters(&parameters, &mut active_styles);
                }
                AnsiMatch::Link { parameters, uri } => {
                    if uri.is_empty() {
                        active_hyperlink = None;
                    } else {
                        active_hyperlink = Some((parameters, uri));
                    }
                }
                AnsiMatch::Other => {}
            }
            index = matched.end;
            continue;
        }
        return_value.push_str(&pre_string[copied_index..index]);
        if index > copied_index {
            if active_hyperlink.is_some() {
                return_value.push_str(&wrap_ansi_hyperlink("", ""));
            }
            return_value.push_str(&get_closing_sgr(&active_styles));
        }
        return_value.push('\n');
        index += 1;
        copied_index = index;
        if index < pre_string.len() && !pre_string[index..].starts_with('\n') {
            let mut opening_styles = active_styles.clone();
            apply_leading_sgr_resets(pre_string, index, &mut opening_styles);
            return_value.push_str(&get_opening_sgr(&opening_styles));
            if let Some((parameters, uri)) = &active_hyperlink {
                return_value.push_str(&wrap_ansi_hyperlink(uri, parameters));
            }
        }
    }
    return_value.push_str(&pre_string[copied_index..]);
    return_value
}

fn wrap_word(rows: &mut Vec<String>, word: &str, columns: usize, row_width: usize) -> usize {
    let tokens = get_tokens(word);
    let mut visible = row_width;
    for (index, token) in tokens.iter().enumerate() {
        if token.width > 0 && visible > 0 && visible + token.width > columns {
            rows.push(String::new());
            visible = 0;
        }
        rows.last_mut().unwrap().push_str(&token.value);
        visible += token.width;
        if visible == columns && index < tokens.len() - 1 {
            rows.push(String::new());
            visible = 0;
        }
    }
    if visible == 0 && rows.last().map_or(false, |row| !row.is_empty()) && rows.len() > 1 {
        let last = rows.pop().unwrap();
        rows.last_mut().unwrap().push_str(&last);
    }
    get_width(rows.last().map(String::as_str).unwrap_or(""))
}

fn exec(string: &str, columns: usize, options: &WrapOptions) -> String {
    if options.trim && string.trim().is_empty() {
        return String::new();
    }
    let words = split_words(string);
    let mut rows: Vec<String> = vec![String::new()];
    let mut row_length = 0usize;
    let mut trimmed_row_index: Option<usize> = None;
    let mut is_first_word = true;

    for word in &words {
        let row_index = rows.len() - 1;
        if options.trim && trimmed_row_index != Some(row_index) {
            let trimmed_row = rows[row_index].trim_start().to_string();
            if trimmed_row.len() != rows[row_index].len() {
                rows[row_index] = trimmed_row;
                row_length = get_width(&rows[row_index]);
            }
            if !rows[row_index].is_empty() {
                trimmed_row_index = Some(row_index);
            }
        }
        if is_first_word {
            is_first_word = false;
        } else {
            if row_length >= columns && (!options.word_wrap || !options.trim) {
                rows.push(String::new());
                row_length = 0;
            }
            if row_length > 0 || !options.trim {
                rows.last_mut().unwrap().push_str(word.separator);
                row_length += word.separator.len();
            }
        }

        if options.hard && options.word_wrap && word.width > columns {
            let remaining_columns = columns as isize - row_length as isize;
            let numerator = word.width as isize - remaining_columns - 1;
            let breaks_starting_this_line = 1 + numerator.div_euclid(columns as isize);
            let breaks_starting_next_line = (word.width as isize - 1) / columns as isize;
            if breaks_starting_next_line < breaks_starting_this_line {
                rows.push(String::new());
                row_length = 0;
            }
            row_length = wrap_word(&mut rows, &word.value, columns, row_length);
            continue;
        }

        if row_length + word.width > columns && row_length > 0 && word.width > 0 {
            if !options.word_wrap && row_length < columns {
                row_length = wrap_word(&mut rows, &word.value, columns, row_length);
                continue;
            }
            rows.push(String::new());
            row_length = 0;
        }

        if row_length + word.width > columns && !options.word_wrap {
            row_length = wrap_word(&mut rows, &word.value, columns, row_length);
            continue;
        }

        rows.last_mut().unwrap().push_str(&word.value);
        row_length += word.width;
    }

    if options.trim {
        rows = rows
            .into_iter()
            .map(|row| string_visible_trim_spaces_right(&row))
            .collect();
    }
    restore_styles_across_rows(&rows.join("\n"))
}

fn normalize_text(string: &str) -> String {
    let mut normalized = String::new();
    for_each_segment(string, |segment| match segment {
        Segment::Plain(plain) => normalized.push_str(&plain.nfc().collect::<String>()),
        Segment::Escape(escape) => normalized.push_str(escape),
    });
    normalized
}

pub fn wrap_ansi_inner(
    input: &str,
    columns: usize,
    hard: bool,
    word_wrap: bool,
    trim: bool,
) -> String {
    let options = WrapOptions {
        hard,
        word_wrap,
        trim,
    };
    let normalized = normalize_text(input);
    let replaced = normalized.replace("\r\n", "\n");
    let mut lines = Vec::new();
    for line in replaced.split('\n') {
        lines.push(exec(&expand_tabs(line), columns, &options));
    }
    lines.join("\n")
}
