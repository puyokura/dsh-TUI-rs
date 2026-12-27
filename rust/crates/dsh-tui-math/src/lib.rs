mod tables;

use unicode_width::UnicodeWidthStr;

const NEGATIVE_SPACE: char = '\u{0}';
const NAMED_OPERATOR_START: char = '\u{f0004}';
const NAMED_OPERATOR_END: char = '\u{f0005}';
const LAYOUT_MARKER_START: char = '\u{f0000}';
const LAYOUT_MARKER_END: char = '\u{f0001}';
const PROTECTED_SPACE: char = '\u{f0002}';

#[derive(Clone, Debug)]
enum LayoutNode {
    Fraction { numerator: String, denominator: String },
    Operator { operator: String, lower: Option<String>, upper: Option<String> },
    Script { lower: Option<String>, upper: Option<String> },
    Matrix { lines: Vec<String>, baseline: usize },
}

#[derive(Clone, Debug)]
struct Layout {
    lines: Vec<String>,
    width: usize,
    baseline: usize,
}

fn visible_width(value: &str) -> usize {
    UnicodeWidthStr::width(value)
}

fn chars_to_string(chars: &[char]) -> String {
    chars.iter().collect()
}

fn format_unicode_script(value: &str, kind: &str) -> Option<String> {
    let normalized = normalize_script_value(value);
    let table = if kind == "sub" { tables::SUBSCRIPTS } else { tables::SUPERSCRIPTS };
    let mut result = String::new();
    for character in normalized.chars() {
        let replacement = tables::map_lookup(table, &character.to_string())?;
        result.push_str(replacement);
    }
    Some(result)
}

fn normalize_script_value(value: &str) -> String {
    let trimmed = value.trim();
    let mut out = String::new();
    let mut chars = trimmed.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '=' || character == '+' || character == '-' {
            while out.ends_with(' ') || out.ends_with('\t') || out.ends_with('\n') {
                out.pop();
            }
            out.push(character);
            while let Some(&next) = chars.peek() {
                if next.is_whitespace() {
                    chars.next();
                } else {
                    break;
                }
            }
        } else {
            out.push(character);
        }
    }
    out
}

fn format_script(value: &str, kind: &str) -> String {
    let normalized = normalize_script_value(value);
    if let Some(unicode) = format_unicode_script(&normalized, kind) {
        return unicode;
    }
    let prefix = if kind == "sub" { "_" } else { "^" };
    let count = normalized.chars().count();
    let alpha_only = !normalized.is_empty() && normalized.chars().all(|c| c.is_ascii_alphabetic());
    if count == 1 || (kind == "sub" && alpha_only) {
        format!("{prefix}{normalized}")
    } else {
        format!("{prefix}({normalized})")
    }
}

fn is_simple_math_value(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|c| c.is_alphanumeric() || c == '.')
}

fn format_fraction(numerator: &str, denominator: &str) -> String {
    let numerator = numerator.trim();
    let denominator = denominator.trim();
    let simple_numerator = is_simple_math_value(numerator);
    let simple_denominator = (!denominator.is_empty()
        && denominator.chars().all(|c| c.is_ascii_digit() || c == '.'))
        || denominator.chars().count() == 1;
    format!(
        "{}/{}",
        if simple_numerator { numerator.to_string() } else { format!("({numerator})") },
        if simple_denominator { denominator.to_string() } else { format!("({denominator})") }
    )
}

fn format_root(value: &str, symbol: &str) -> String {
    let value = value.trim();
    if is_simple_math_value(value) {
        format!("{symbol}{value}")
    } else {
        format!("{symbol}({value})")
    }
}

fn push_space_lookbehind_start(chars: &mut Vec<char>) {
    let mut out = Vec::with_capacity(chars.len());
    for (i, &ch) in chars.iter().enumerate() {
        if ch == NAMED_OPERATOR_START && i > 0 {
            let prev = chars[i - 1];
            if prev.is_alphanumeric() || matches!(prev, ')' | ']' | '}' | LAYOUT_MARKER_END) {
                out.push(' ');
                continue;
            }
        }
        out.push(ch);
    }
    *chars = out;
}

fn replace_end_lookahead(chars: &mut Vec<char>) {
    let mut out = Vec::with_capacity(chars.len());
    for (i, &ch) in chars.iter().enumerate() {
        if ch == NAMED_OPERATOR_END && i + 1 < chars.len() {
            let next = chars[i + 1];
            if next.is_alphanumeric() || next == '√' || next == LAYOUT_MARKER_START {
                out.push(' ');
                continue;
            }
        }
        out.push(ch);
    }
    *chars = out;
}

fn normalize_output(value: &str) -> String {
    let mut chars: Vec<char> = value.chars().collect();
    push_space_lookbehind_start(&mut chars);
    chars.retain(|&c| c != NAMED_OPERATOR_START);
    replace_end_lookahead(&mut chars);
    chars.retain(|&c| c != NAMED_OPERATOR_END);
    let text: String = chars.into_iter().collect();
    let mut lines: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let mut collapsed = String::new();
        let mut in_space = false;
        for ch in raw.chars() {
            if ch == ' ' || ch == '\t' {
                if !in_space {
                    collapsed.push(' ');
                    in_space = true;
                }
            } else {
                in_space = false;
                collapsed.push(ch);
            }
        }
        lines.push(collapsed.trim().to_string());
    }
    let count = lines.len();
    let filtered: Vec<String> = lines
        .into_iter()
        .enumerate()
        .filter(|(index, line)| !line.is_empty() || (*index > 0 && *index < count - 1))
        .map(|(_, line)| line)
        .collect();
    filtered.join("\n").trim().to_string()
}

struct LatexParser<'a> {
    source: Vec<char>,
    position: usize,
    supported: bool,
    display: bool,
    stack_fractions: bool,
    script_depth: usize,
    layout_nodes: &'a mut Vec<LayoutNode>,
}

impl<'a> LatexParser<'a> {
    fn new(source: &str, layout_nodes: &'a mut Vec<LayoutNode>, display: bool) -> Self {
        Self {
            source: source.chars().collect(),
            position: 0,
            supported: true,
            display,
            stack_fractions: true,
            script_depth: 0,
            layout_nodes,
        }
    }

    fn render(&mut self) -> Option<String> {
        let rendered = self.parse_sequence(None);
        if !self.supported || self.position != self.source.len() {
            return None;
        }
        Some(normalize_output(&rendered))
    }

    fn parse_sequence(&mut self, end_character: Option<char>) -> String {
        let mut result = String::new();
        while self.position < self.source.len() {
            let character = self.source[self.position];
            if let Some(end) = end_character {
                if character == end {
                    self.position += 1;
                    return result;
                }
            }
            if character == '}' {
                self.supported = false;
                return result;
            }
            if character == '{' {
                self.position += 1;
                result.push_str(&self.parse_sequence(Some('}')));
                continue;
            }
            if character == '\\' {
                let command = self.parse_command();
                if command == NEGATIVE_SPACE.to_string() {
                    result = result.trim_end().to_string();
                    if result.ends_with(NAMED_OPERATOR_END) {
                        result.pop();
                    }
                } else {
                    result.push_str(&command);
                }
                continue;
            }
            if character == '^' || character == '_' {
                self.position += 1;
                result = result.trim_end().to_string();
                let script = self.parse_scripts(character);
                if result.ends_with(NAMED_OPERATOR_END) {
                    result.pop();
                    result.push_str(&script);
                    result.push(NAMED_OPERATOR_END);
                } else {
                    result.push_str(&script);
                }
                continue;
            }
            if character.is_whitespace() {
                let whitespace = self.parse_whitespace();
                result.push_str(&whitespace);
                continue;
            }
            if character == '=' || character == '<' || character == '>' {
                result = format!("{} {} ", result.trim_end(), character);
                self.position += 1;
                continue;
            }
            if character == '&' {
                self.position += 1;
                continue;
            }
            if character == '~' {
                self.position += 1;
                result.push(' ');
                continue;
            }
            if character == '.' {
                if let Some(node_index) = trailing_layout_marker(&result) {
                    if node_index < self.layout_nodes.len() {
                        if let LayoutNode::Matrix { lines, .. } = &mut self.layout_nodes[node_index] {
                            if let Some(last) = lines.last_mut() {
                                last.push('.');
                            } else {
                                lines.push(".".to_string());
                            }
                            self.position += 1;
                            continue;
                        }
                    }
                }
            }
            result.push(character);
            self.position += 1;
        }
        if end_character.is_some() {
            self.supported = false;
        }
        result
    }

    fn parse_scripts(&mut self, initial_marker: char) -> String {
        let mut sub: Option<String> = None;
        let mut sup: Option<String> = None;
        let mut order: Vec<char> = Vec::new();
        self.script_depth += 1;
        let first = self.parse_required_argument(false);
        self.script_depth -= 1;
        if initial_marker == '_' {
            sub = Some(first);
            order.push('s');
        } else {
            sup = Some(first);
            order.push('p');
        }
        let mut next_position = self.position;
        while next_position < self.source.len() && self.source[next_position].is_whitespace() {
            next_position += 1;
        }
        if next_position < self.source.len() {
            let next_marker = self.source[next_position];
            if (next_marker == '^' || next_marker == '_') && next_marker != initial_marker {
                self.position = next_position + 1;
                self.script_depth += 1;
                let second = self.parse_required_argument(false);
                self.script_depth -= 1;
                if next_marker == '_' {
                    sub = Some(second);
                    order.push('s');
                } else {
                    sup = Some(second);
                    order.push('p');
                }
            }
        }
        let sub_unicode = sub.as_ref().and_then(|value| format_unicode_script(value, "sub"));
        let sup_unicode = sup.as_ref().and_then(|value| format_unicode_script(value, "sup"));
        let can_use_layout = ![sub.as_ref(), sup.as_ref()].iter().any(|value| {
            if let Some(value) = value {
                let count = value.chars().count();
                value.contains('/')
                    || (!value.contains(LAYOUT_MARKER_START)
                        && count > 1
                        && !value.chars().any(|c| c == 'A' || c == 'Z' || c == '*' || c == '∗'))
            } else {
                false
            }
        });
        let needs_layout = self.display
            && can_use_layout
            && (self.script_depth > 0
                || (sub.is_some() && sub_unicode.is_none())
                || (sup.is_some() && sup_unicode.is_none()));
        if !needs_layout {
            let mut out = String::new();
            for kind in order {
                if kind == 's' {
                    out.push_str(&sub_unicode.clone().unwrap_or_else(|| format_script(sub.as_deref().unwrap_or(""), "sub")));
                } else {
                    out.push_str(&sup_unicode.clone().unwrap_or_else(|| format_script(sup.as_deref().unwrap_or(""), "sup")));
                }
            }
            return out;
        }
        let lower = sub.map(|value| normalize_output(&value));
        let upper = sup.map(|value| normalize_output(&value));
        let index = self.layout_nodes.len();
        self.layout_nodes.push(LayoutNode::Script { lower, upper });
        layout_marker(index)
    }

    fn parse_whitespace(&mut self) -> String {
        while self.position < self.source.len() && self.source[self.position].is_whitespace() {
            self.position += 1;
        }
        " ".to_string()
    }

    fn parse_command(&mut self) -> String {
        self.position += 1;
        if self.position >= self.source.len() {
            self.supported = false;
            return String::new();
        }
        let first = self.source[self.position];
        let mut command = String::new();
        if first == '\n' || first == '\r' {
            self.position += 1;
            if first == '\r' && self.position < self.source.len() && self.source[self.position] == '\n' {
                self.position += 1;
            }
            return " ".to_string();
        }
        if first.is_ascii_alphabetic() {
            let start = self.position;
            while self.position < self.source.len() && self.source[self.position].is_ascii_alphabetic() {
                self.position += 1;
            }
            command = chars_to_string(&self.source[start..self.position]);
        } else {
            command.push(first);
            self.position += 1;
        }
        if command == "\\" {
            return "\n".to_string();
        }
        if tables::set_contains(tables::SPACING_COMMANDS, &command) {
            return " ".to_string();
        }
        if tables::set_contains(tables::NEGATIVE_SPACING_COMMANDS, &command) {
            return NEGATIVE_SPACE.to_string();
        }
        if tables::set_contains(tables::FONT_SWITCH_COMMANDS, &command) {
            while self.position < self.source.len() && self.source[self.position].is_whitespace() {
                self.position += 1;
            }
            return String::new();
        }
        if tables::set_contains(tables::IGNORED_COMMANDS, &command) {
            return String::new();
        }
        if matches!(command.as_str(), "{" | "}" | "$" | "%" | "#" | "_" | "&") {
            return command;
        }
        if command == "|" {
            return "‖".to_string();
        }
        if command == "not" {
            let value = self.parse_required_argument(false).trim().to_string();
            if let Some(negated) = tables::map_lookup(tables::NEGATED_SYMBOLS, &value) {
                return format!(" {negated} ");
            }
            let characters: Vec<char> = value.chars().collect();
            if characters.is_empty() {
                self.supported = false;
                return String::new();
            }
            let rest: String = characters[1..].iter().collect();
            return format!(" {}\u{338}{rest} ", characters[0]);
        }
        if tables::set_contains(tables::LIMIT_OPERATORS, &command) {
            return self.parse_operator(&command, "bracket", true, true);
        }
        if let Some(symbol) = tables::map_lookup(tables::SYMBOLS, &command) {
            if tables::set_contains(tables::DISPLAY_LIMIT_SYMBOLS, &command) {
                return self.parse_operator(symbol, "script", true, false);
            }
            if command == "cdot" || command == "times" || tables::set_contains(tables::RELATION_COMMANDS, &command) {
                return format!(" {symbol} ");
            }
            return symbol.to_string();
        }
        if tables::set_contains(tables::NAMED_OPERATORS, &command) {
            return format!("{NAMED_OPERATOR_START}{command}{NAMED_OPERATOR_END}");
        }
        if tables::set_contains(tables::SIZE_COMMANDS, &command) {
            return String::new();
        }
        if command == "left" || command == "middle" || command == "right" {
            if self.position < self.source.len() && self.source[self.position] == '.' {
                self.position += 1;
            }
            return String::new();
        }
        if command == "frac" || command == "dfrac" || command == "tfrac" {
            let should_stack = self.display && self.stack_fractions && command != "tfrac";
            let numerator = self.parse_required_argument(!should_stack);
            let denominator = self.parse_required_argument(!should_stack);
            if should_stack {
                let index = self.layout_nodes.len();
                self.layout_nodes.push(LayoutNode::Fraction {
                    numerator: normalize_output(&numerator),
                    denominator: normalize_output(&denominator),
                });
                return layout_marker(index);
            }
            return format_fraction(&numerator, &denominator);
        }
        if command == "sqrt" {
            let degree = self.parse_optional_argument().map(|value| value.trim().to_string());
            let value = self.parse_required_argument(true);
            match degree.as_deref() {
                None | Some("2") => return format_root(&value, "√"),
                Some("3") => return format_root(&value, "∛"),
                Some("4") => return format_root(&value, "∜"),
                Some(degree) => return format!("{}{}", format_script(degree, "sup"), format_root(&value, "√")),
            }
        }
        if command == "boxed" || command == "fbox" {
            return format!("[{}]", self.parse_required_argument(true).trim());
        }
        if command == "binom" || command == "dbinom" || command == "tbinom" {
            let first = self.parse_required_argument(true);
            let second = self.parse_required_argument(true);
            return format!("({first} choose {second})");
        }
        if let Some(accent) = tables::map_lookup(tables::ACCENTS, &command) {
            let value = self.parse_required_argument(true);
            if value.chars().count() == 1 {
                return format!("{value}{accent}");
            }
            return format!("{command}({value})");
        }
        if command == "mathbb" {
            let value = self.parse_required_argument(true);
            let mut out = String::new();
            for character in value.chars() {
                let key = character.to_string();
                out.push_str(tables::map_lookup(tables::BLACKBOARD, &key).unwrap_or(&key));
            }
            return out;
        }
        if command == "operatorname" {
            let starred = self.position < self.source.len() && self.source[self.position] == '*';
            if starred {
                self.position += 1;
            }
            let operator = normalize_output(&self.parse_required_argument(true)).trim().to_string();
            return self.parse_operator(&operator, "bracket", starred, true);
        }
        if command == "mod" || command == "bmod" {
            return " mod ".to_string();
        }
        if command == "pmod" || command == "pod" {
            let value = self.parse_required_argument(true).trim().to_string();
            return if command == "pmod" { format!(" (mod {value})") } else { format!(" ({value})") };
        }
        if command == "overset" || command == "stackrel" {
            let upper = self.parse_required_argument(true);
            let value = self.parse_required_argument(true).trim().to_string();
            return format!("{value}{}", format_script(&upper, "sup"));
        }
        if command == "underset" {
            let lower = self.parse_required_argument(true);
            let value = self.parse_required_argument(true).trim().to_string();
            return format!("{value}{}", format_script(&lower, "sub"));
        }
        if tables::set_contains(tables::PLAIN_WRAPPERS, &command) {
            let value = self.parse_required_argument(true);
            return if command.starts_with("text") || command == "mbox" { value } else { value.trim().to_string() };
        }
        if command == "begin" {
            return self.parse_environment();
        }
        if command == "end" {
            self.supported = false;
            return String::new();
        }
        self.supported = false;
        format!("\\{command}")
    }

    fn parse_operator(&mut self, operator: &str, inline_lower_style: &str, display_limits: bool, spaced: bool) -> String {
        let mut use_display_limits = display_limits;
        let mut modifier_position = self.position;
        while modifier_position < self.source.len() && matches!(self.source[modifier_position], ' ' | '\t') {
            modifier_position += 1;
        }
        let rest: String = self.source[modifier_position..].iter().collect();
        let modifier = if rest.starts_with("\\limits") && !rest[7..].chars().next().map_or(false, |c| c.is_ascii_alphabetic()) {
            Some(("limits", "\\limits".chars().count()))
        } else if rest.starts_with("\\nolimits") && !rest[9..].chars().next().map_or(false, |c| c.is_ascii_alphabetic()) {
            Some(("nolimits", "\\nolimits".chars().count()))
        } else {
            None
        };
        if let Some((name, length)) = modifier {
            use_display_limits = name == "limits";
            self.position = modifier_position + length;
        }
        let mut lower: Option<String> = None;
        let mut upper: Option<String> = None;
        loop {
            let mut script_position = self.position;
            while script_position < self.source.len() && matches!(self.source[script_position], ' ' | '\t') {
                script_position += 1;
            }
            if script_position >= self.source.len() {
                break;
            }
            let kind = self.source[script_position];
            if kind != '_' && kind != '^' {
                break;
            }
            self.position = script_position + 1;
            let value = normalize_output(&self.parse_required_argument(false)).replace(' ', "");
            if kind == '_' {
                if lower.is_some() {
                    self.supported = false;
                }
                lower = Some(value);
            } else {
                if upper.is_some() {
                    self.supported = false;
                }
                upper = Some(value);
            }
        }
        if self.display && use_display_limits && (lower.is_some() || upper.is_some()) {
            let index = self.layout_nodes.len();
            self.layout_nodes.push(LayoutNode::Operator {
                operator: operator.to_string(),
                lower,
                upper,
            });
            return layout_marker(index);
        }
        let mut rendered = operator.to_string();
        if let Some(lower) = lower {
            if inline_lower_style == "bracket" {
                rendered.push_str(&format!("[{lower}]"));
            } else {
                rendered.push_str(&format_script(&lower, "sub"));
            }
        }
        if let Some(upper) = upper {
            rendered.push_str(&format_script(&upper, "sup"));
        }
        if spaced { format!(" {rendered} ") } else { rendered }
    }

    fn parse_required_argument(&mut self, stack_fractions: bool) -> String {
        let previous = self.stack_fractions;
        self.stack_fractions = previous && stack_fractions;
        let value = self.parse_required_argument_value();
        self.stack_fractions = previous;
        value
    }

    fn parse_required_argument_value(&mut self) -> String {
        while self.position < self.source.len() && self.source[self.position].is_whitespace() {
            self.position += 1;
        }
        if self.position >= self.source.len() {
            self.supported = false;
            return String::new();
        }
        let character = self.source[self.position];
        if character == '{' {
            self.position += 1;
            return self.parse_sequence(Some('}'));
        }
        if character == '\\' {
            return self.parse_command();
        }
        self.position += 1;
        character.to_string()
    }

    fn parse_optional_argument(&mut self) -> Option<String> {
        while self.position < self.source.len() && matches!(self.source[self.position], ' ' | '\t') {
            self.position += 1;
        }
        if self.position >= self.source.len() || self.source[self.position] != '[' {
            return None;
        }
        let mut end = None;
        for index in self.position + 1..self.source.len() {
            if self.source[index] == ']' {
                end = Some(index);
                break;
            }
        }
        let end = match end {
            Some(end) => end,
            None => {
                self.supported = false;
                return None;
            }
        };
        let value = chars_to_string(&self.source[self.position + 1..end]);
        self.position = end + 1;
        Some(self.render_nested(&value, true))
    }

    fn read_raw_group(&mut self) -> Option<String> {
        while self.position < self.source.len() && matches!(self.source[self.position], ' ' | '\t') {
            self.position += 1;
        }
        if self.position >= self.source.len() || self.source[self.position] != '{' {
            self.supported = false;
            return None;
        }
        self.position += 1;
        let start = self.position;
        let mut depth = 1usize;
        while self.position < self.source.len() {
            let character = self.source[self.position];
            if character == '\\' {
                self.position = (self.position + 2).min(self.source.len());
                continue;
            }
            if character == '{' {
                depth += 1;
            }
            if character == '}' {
                depth -= 1;
            }
            if depth == 0 {
                let value = chars_to_string(&self.source[start..self.position]);
                self.position += 1;
                return Some(value);
            }
            self.position += 1;
        }
        self.supported = false;
        None
    }

    fn split_environment_rows(&self, body: &str) -> Vec<String> {
        let chars: Vec<char> = body.chars().collect();
        let mut rows = Vec::new();
        let mut current = String::new();
        let mut i = 0usize;
        while i < chars.len() {
            if chars[i] == '\\' && i + 1 < chars.len() && chars[i + 1] == '\\' {
                rows.push(current);
                current = String::new();
                i += 2;
                if i < chars.len() && chars[i] == '[' {
                    let mut j = i + 1;
                    let mut valid = true;
                    while j < chars.len() {
                        if chars[j] == ']' {
                            break;
                        }
                        if chars[j] == '\n' {
                            valid = false;
                            break;
                        }
                        j += 1;
                    }
                    if valid && j < chars.len() && chars[j] == ']' {
                        i = j + 1;
                    }
                }
                continue;
            }
            current.push(chars[i]);
            i += 1;
        }
        rows.push(current);
        rows
    }

    fn parse_environment(&mut self) -> String {
        let environment = match self.read_raw_group() {
            Some(value) if !value.is_empty() => value,
            _ => return String::new(),
        };
        let end_marker = format!("\\end{{{environment}}}");
        let end_chars: Vec<char> = end_marker.chars().collect();
        let mut end = None;
        if end_chars.len() <= self.source.len().saturating_sub(self.position) {
            for start in self.position..=self.source.len() - end_chars.len() {
                if self.source[start..start + end_chars.len()] == end_chars[..] {
                    end = Some(start);
                    break;
                }
            }
        }
        let end = match end {
            Some(end) => end,
            None => {
                self.supported = false;
                return String::new();
            }
        };
        let body = chars_to_string(&self.source[self.position..end]);
        self.position = end + end_chars.len();

        if matches!(environment.as_str(), "equation" | "equation*" | "displaymath") {
            return self.render_nested(&body, true).trim().to_string();
        }
        if matches!(
            environment.as_str(),
            "aligned" | "align" | "align*" | "alignedat" | "alignat" | "alignat*" | "gather" | "gathered" | "multline" | "multline*" | "split"
        ) {
            let aligned_at = matches!(environment.as_str(), "alignedat" | "alignat" | "alignat*");
            let aligned_body = if aligned_at { strip_leading_group(&body) } else { body.clone() };
            let mut rendered_rows = Vec::new();
            for row in self.split_environment_rows(&aligned_body) {
                let cells: Vec<&str> = row.split('&').collect();
                let source = if aligned_at {
                    let mut grouped: Vec<String> = Vec::new();
                    let mut index = 0usize;
                    while index < cells.len() {
                        let end = (index + 2).min(cells.len());
                        grouped.push(cells[index..end].concat());
                        index += 2;
                    }
                    grouped.join(" ")
                } else {
                    cells.concat()
                };
                let value = self.render_nested(&source, true);
                let trimmed = value.trim().to_string();
                if !trimmed.is_empty() {
                    rendered_rows.push(trimmed);
                }
            }
            return rendered_rows.join("\n");
        }
        if environment == "cases" || environment == "cases*" {
            return self.render_cases(&body);
        }
        if matches!(
            environment.as_str(),
            "array" | "matrix" | "smallmatrix" | "pmatrix" | "bmatrix" | "Bmatrix" | "vmatrix" | "Vmatrix"
        ) {
            let matrix_body = if environment == "array" { strip_leading_group(&body) } else { body.clone() };
            return self.render_matrix(&environment, &matrix_body);
        }
        self.supported = false;
        body
    }

    fn render_cases(&mut self, body: &str) -> String {
        let mut rows: Vec<Vec<String>> = Vec::new();
        for row in self.split_environment_rows(body) {
            let cells: Vec<String> = row
                .split('&')
                .map(|cell| self.render_nested(cell, false).trim().to_string())
                .collect();
            if cells.iter().any(|cell| !cell.is_empty()) {
                rows.push(cells);
            }
        }
        let stripped = |value: &str| -> String {
            let mut text = value.trim_end().to_string();
            if text.ends_with(',') {
                text.pop();
                while text.ends_with(' ') || text.ends_with('\t') {
                    text.pop();
                }
            }
            text
        };
        let value_width = rows
            .iter()
            .map(|row| visible_width(&stripped(row.first().map(String::as_str).unwrap_or(""))))
            .max()
            .unwrap_or(0);
        let mut contents: Vec<String> = Vec::new();
        for row in &rows {
            let value = stripped(row.first().map(String::as_str).unwrap_or(""));
            let condition = row.get(1).map(String::as_str).unwrap_or("");
            if condition.is_empty() {
                contents.push(value);
            } else {
                let condition_prefix = if starts_with_condition_keyword(condition) { " " } else { " if " };
                let padding = value_width.saturating_sub(visible_width(&value));
                contents.push(format!("{}{}{}{}", value, PROTECTED_SPACE.to_string().repeat(padding), condition_prefix, condition));
            }
        }
        if contents.len() <= 1 {
            return match contents.first() {
                Some(content) => format!("⎧ {content}"),
                None => String::new(),
            };
        }
        let middle = contents.len() / 2;
        let mut visual_rows: Vec<Option<String>> = contents.into_iter().map(Some).collect();
        if visual_rows.len() % 2 == 0 {
            visual_rows.insert(middle, None);
        }
        let lines: Vec<String> = visual_rows
            .iter()
            .enumerate()
            .map(|(index, content)| {
                let delimiter = if index == 0 {
                    "⎧"
                } else if index == visual_rows.len() - 1 {
                    "⎩"
                } else {
                    "⎨"
                };
                match content {
                    Some(content) => format!("{delimiter} {content}"),
                    None => delimiter.to_string(),
                }
            })
            .collect();
        let index = self.layout_nodes.len();
        self.layout_nodes.push(LayoutNode::Matrix { lines, baseline: middle });
        layout_marker(index)
    }

    fn render_matrix(&mut self, environment: &str, body: &str) -> String {
        let mut matrix: Vec<Vec<String>> = Vec::new();
        for row in self.split_environment_rows(body) {
            let cells: Vec<String> = row
                .split('&')
                .map(|cell| self.render_nested(cell, false).trim().to_string())
                .collect();
            if cells.iter().any(|cell| !cell.is_empty()) {
                matrix.push(cells);
            }
        }
        let column_count = matrix.iter().map(Vec::len).max().unwrap_or(0);
        let mut column_widths = vec![0usize; column_count];
        for column in 0..column_count {
            column_widths[column] = matrix
                .iter()
                .map(|row| visible_width(row.get(column).map(String::as_str).unwrap_or("")))
                .max()
                .unwrap_or(0);
        }
        let rows: Vec<String> = matrix
            .iter()
            .map(|row| {
                (0..column_count)
                    .map(|column| {
                        let cell = row.get(column).map(String::as_str).unwrap_or("");
                        let padding = column_widths[column].saturating_sub(visible_width(cell));
                        format!("{}{}", cell, PROTECTED_SPACE.to_string().repeat(padding))
                    })
                    .collect::<Vec<_>>()
                    .join(" │ ")
            })
            .collect();
        let lines: Vec<String> = if matches!(environment, "array" | "matrix" | "smallmatrix") {
            rows
        } else {
            let delimiters: Option<[&str; 6]> = match environment {
                "pmatrix" => Some(["⎛", "⎞", "⎜", "⎟", "⎝", "⎠"]),
                "bmatrix" => Some(["⎡", "⎤", "⎢", "⎥", "⎣", "⎦"]),
                "Bmatrix" => Some(["⎧", "⎫", "⎨", "⎬", "⎩", "⎭"]),
                "vmatrix" => Some(["│", "│", "│", "│", "│", "│"]),
                "Vmatrix" => Some(["║", "║", "║", "║", "║", "║"]),
                _ => None,
            };
            let delimiter = match delimiters {
                Some(delimiter) => delimiter,
                None => {
                    self.supported = false;
                    return rows.join("\n");
                }
            };
            rows.iter()
                .enumerate()
                .map(|(index, row)| {
                    let left = if index == 0 {
                        delimiter[0]
                    } else if index == rows.len() - 1 {
                        delimiter[4]
                    } else {
                        delimiter[2]
                    };
                    let right = if index == 0 {
                        delimiter[1]
                    } else if index == rows.len() - 1 {
                        delimiter[5]
                    } else {
                        delimiter[3]
                    };
                    format!("{left} {row} {right}")
                })
                .collect()
        };
        if lines.len() <= 1 {
            return lines.first().cloned().unwrap_or_default();
        }
        let index = self.layout_nodes.len();
        self.layout_nodes.push(LayoutNode::Matrix { lines, baseline: 0 });
        layout_marker(index)
    }

    fn render_nested(&mut self, source: &str, stack_fractions: bool) -> String {
        let display = self.display && stack_fractions;
        let rendered = {
            let mut nested = LatexParser::new(source, &mut *self.layout_nodes, display);
            nested.render()
        };
        match rendered {
            Some(rendered) => rendered,
            None => {
                self.supported = false;
                source.to_string()
            }
        }
    }
}

fn layout_marker(index: usize) -> String {
    format!("{LAYOUT_MARKER_START}{index}{LAYOUT_MARKER_END}")
}

fn trailing_layout_marker(value: &str) -> Option<usize> {
    let chars: Vec<char> = value.chars().collect();
    if chars.last() != Some(&LAYOUT_MARKER_END) {
        return None;
    }
    let mut index = chars.len() - 1;
    while index > 0 && chars[index - 1].is_ascii_digit() {
        index -= 1;
    }
    if index == 0 || chars[index - 1] != LAYOUT_MARKER_START || index == chars.len() - 1 {
        return None;
    }
    let digits: String = chars[index..chars.len() - 1].iter().collect();
    digits.parse::<usize>().ok()
}

fn strip_leading_group(body: &str) -> String {
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0usize;
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    if i < chars.len() && chars[i] == '{' {
        let mut j = i + 1;
        while j < chars.len() && chars[j] != '}' {
            j += 1;
        }
        if j < chars.len() {
            return chars[j + 1..].iter().collect();
        }
    }
    body.to_string()
}

fn starts_with_condition_keyword(condition: &str) -> bool {
    let lower = condition.to_ascii_lowercase();
    for keyword in ["if", "when", "for", "otherwise"] {
        if lower.starts_with(keyword) {
            let next = lower[keyword.len()..].chars().next();
            if next.map_or(true, |c| !(c.is_ascii_alphanumeric() || c == '_')) {
                return true;
            }
        }
    }
    false
}

fn pad_layout_line(line: &str, width: usize, centered: bool) -> String {
    let padding = width.saturating_sub(visible_width(line));
    let left = if centered { padding / 2 } else { 0 };
    format!("{}{}{}", " ".repeat(left), line, " ".repeat(padding - left))
}

fn join_layouts(layouts: &[Layout]) -> Layout {
    if layouts.is_empty() {
        return Layout { lines: vec![String::new()], width: 0, baseline: 0 };
    }
    let baseline = layouts.iter().map(|layout| layout.baseline).max().unwrap_or(0);
    let below = layouts
        .iter()
        .map(|layout| layout.lines.len().saturating_sub(layout.baseline + 1))
        .max()
        .unwrap_or(0);
    let mut lines = Vec::new();
    for row in 0..=baseline + below {
        let mut line = String::new();
        for layout in layouts {
            let source_row = row as isize - baseline as isize + layout.baseline as isize;
            if source_row >= 0 && (source_row as usize) < layout.lines.len() {
                line.push_str(&pad_layout_line(&layout.lines[source_row as usize], layout.width, false));
            } else {
                line.push_str(&" ".repeat(layout.width));
            }
        }
        lines.push(line.trim_end().to_string());
    }
    Layout {
        lines,
        width: layouts.iter().map(|layout| layout.width).sum(),
        baseline,
    }
}

fn parse_marker_matches(chars: &[char]) -> Vec<(usize, usize, usize)> {
    let mut matches = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == LAYOUT_MARKER_START {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && j < chars.len() && chars[j] == LAYOUT_MARKER_END {
                let digits: String = chars[i + 1..j].iter().collect();
                if let Ok(index) = digits.parse::<usize>() {
                    matches.push((i, j + 1, index));
                    i = j + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    matches
}

fn render_layout(source: &str, nodes: &[LayoutNode]) -> Layout {
    let mut rendered_lines: Vec<String> = Vec::new();
    let mut first_baseline = 0usize;
    for source_line in source.split('\n') {
        let chars: Vec<char> = source_line.chars().collect();
        let mut layouts: Vec<Layout> = Vec::new();
        let mut position = 0usize;
        let mut previous_node: Option<&LayoutNode> = None;
        for (index, match_end, node_index) in parse_marker_matches(&chars) {
            let node = match nodes.get(node_index) {
                Some(node) => node,
                None => continue,
            };
            if index > position {
                let sliced = chars_to_string(&chars[position..index]);
                let trimmed = if previous_node.is_some() { sliced.trim_start() } else { sliced.as_str() }.trim_end();
                let preserve_leading = matches!(previous_node, Some(LayoutNode::Matrix { .. })) && sliced.chars().next().map_or(false, |c| c.is_whitespace());
                let preserve_trailing = matches!(node, LayoutNode::Matrix { .. }) && sliced.chars().last().map_or(false, |c| c.is_whitespace());
                let text = if !trimmed.is_empty() {
                    format!(
                        "{}{}{}",
                        if preserve_leading { " " } else { "" },
                        trimmed,
                        if preserve_trailing { " " } else { "" }
                    )
                } else if preserve_leading || preserve_trailing {
                    " ".to_string()
                } else {
                    String::new()
                };
                layouts.push(Layout { width: visible_width(&text), lines: vec![text], baseline: 0 });
            }
            match node {
                LayoutNode::Fraction { numerator, denominator } => {
                    let numerator_layout = render_layout(numerator, nodes);
                    let denominator_layout = render_layout(denominator, nodes);
                    let content_width = numerator_layout.width.max(denominator_layout.width).max(1);
                    let width = content_width + 2;
                    let mut lines: Vec<String> = Vec::new();
                    for line in &numerator_layout.lines {
                        lines.push(pad_layout_line(line, width, true));
                    }
                    lines.push(format!(" {} ", "─".repeat(content_width)));
                    for line in &denominator_layout.lines {
                        lines.push(pad_layout_line(line, width, true));
                    }
                    layouts.push(Layout {
                        lines,
                        width,
                        baseline: numerator_layout.lines.len(),
                    });
                }
                LayoutNode::Operator { operator, lower, upper } => {
                    let content_width = visible_width(operator)
                        .max(lower.as_ref().map(|value| visible_width(value)).unwrap_or(0))
                        .max(upper.as_ref().map(|value| visible_width(value)).unwrap_or(0));
                    let mut lines: Vec<String> = Vec::new();
                    if let Some(upper) = upper {
                        lines.push(format!("{} ", pad_layout_line(upper, content_width, true)));
                    }
                    lines.push(format!("{} ", pad_layout_line(operator, content_width, true)));
                    if let Some(lower) = lower {
                        lines.push(format!("{} ", pad_layout_line(lower, content_width, true)));
                    }
                    layouts.push(Layout {
                        lines,
                        width: content_width + 1,
                        baseline: if upper.is_some() { 1 } else { 0 },
                    });
                }
                LayoutNode::Script { lower, upper } => {
                    let upper_layout = upper.as_ref().map(|value| render_layout(value, nodes));
                    let lower_layout = lower.as_ref().map(|value| render_layout(value, nodes));
                    let width = upper_layout.as_ref().map(|l| l.width).unwrap_or(0)
                        .max(lower_layout.as_ref().map(|l| l.width).unwrap_or(0));
                    let mut lines: Vec<String> = Vec::new();
                    if let Some(upper) = &upper_layout {
                        for line in &upper.lines {
                            lines.push(pad_layout_line(line, width, false));
                        }
                    }
                    lines.push(" ".repeat(width));
                    if let Some(lower) = &lower_layout {
                        for line in &lower.lines {
                            lines.push(pad_layout_line(line, width, false));
                        }
                    }
                    layouts.push(Layout {
                        lines,
                        width,
                        baseline: upper_layout.as_ref().map(|l| l.lines.len()).unwrap_or(0),
                    });
                }
                LayoutNode::Matrix { lines, baseline } => {
                    let width = lines.iter().map(|line| visible_width(line)).max().unwrap_or(0);
                    layouts.push(Layout {
                        lines: lines.iter().map(|line| pad_layout_line(line, width, false)).collect(),
                        width,
                        baseline: *baseline,
                    });
                }
            }
            position = match_end;
            previous_node = Some(node);
        }
        if position < chars.len() {
            let sliced = chars_to_string(&chars[position..]);
            let trimmed = if previous_node.is_some() { sliced.trim_start() } else { sliced.as_str() };
            let text = if matches!(previous_node, Some(LayoutNode::Matrix { .. }))
                && sliced.chars().next().map_or(false, |c| c.is_whitespace())
            {
                format!(" {trimmed}")
            } else {
                trimmed.to_string()
            };
            layouts.push(Layout { width: visible_width(&text), lines: vec![text], baseline: 0 });
        }
        let line_layout = join_layouts(&layouts);
        if rendered_lines.is_empty() {
            first_baseline = line_layout.baseline;
        }
        rendered_lines.extend(line_layout.lines);
    }
    Layout {
        width: rendered_lines.iter().map(|line| visible_width(line)).max().unwrap_or(0),
        lines: rendered_lines,
        baseline: first_baseline,
    }
}

fn render_latex_inner(source: &str, display: bool) -> Option<String> {
    let mut layout_nodes: Vec<LayoutNode> = Vec::new();
    let rendered = {
        let mut parser = LatexParser::new(source, &mut layout_nodes, display);
        parser.render()?
    };
    if layout_nodes.is_empty() {
        return Some(rendered.replace(PROTECTED_SPACE, " "));
    }
    let lines = render_layout(&rendered, &layout_nodes).lines;
    let indentation = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().count() - line.trim_start().chars().count())
        .min()
        .unwrap_or(0);
    let joined = lines
        .iter()
        .map(|line| {
            let chars: Vec<char> = line.chars().collect();
            let start = indentation.min(chars.len());
            chars[start..].iter().collect::<String>().trim_end().to_string()
        })
        .collect::<Vec<_>>()
        .join("\n");
    Some(joined.trim_end().replace(PROTECTED_SPACE, " "))
}

struct SyncVec(std::cell::UnsafeCell<Vec<u8>>);
unsafe impl Sync for SyncVec {}
static RESULT: SyncVec = SyncVec(std::cell::UnsafeCell::new(Vec::new()));

#[no_mangle]
pub extern "C" fn alloc(size: usize) -> *mut u8 {
    let mut buffer = Vec::with_capacity(size);
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

#[no_mangle]
pub extern "C" fn dealloc(ptr: *mut u8, size: usize) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let _ = Vec::from_raw_parts(ptr, 0, size);
    }
}

#[no_mangle]
pub extern "C" fn render_latex(ptr: *const u8, len: usize, display: u8) -> i32 {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let source = match std::str::from_utf8(bytes) {
        Ok(source) => source,
        Err(_) => return -1,
    };
    match render_latex_inner(source, display != 0) {
        Some(rendered) => unsafe {
            let result = &mut *RESULT.0.get();
            *result = rendered.into_bytes();
            result.len() as i32
        },
        None => -1,
    }
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}
