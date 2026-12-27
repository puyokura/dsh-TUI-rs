use serde_json::{json, Map, Value};

use crate::trim_js;

const PASSIVE_ROWS: &[&str] = &[
    "session_meta",
    "turn_context",
    "token_usage_record",
    "world_state",
    "retained_context",
    "security_risk_score",
    "dynamic_tools_updated",
    "inter_agent_communication",
    "inter_agent_communication_metadata",
];

const PASSIVE_EVENTS: &[&str] = &[
    "token_count",
    "session_configured",
    "thread_settings_applied",
    "thread_goal_updated",
    "thread_queue_changed",
    "warning",
    "deprecation_notice",
    "stream_error",
    "model_reroute",
    "model_verification",
    "turn_moderation_metadata",
    "safety_buffering",
    "agent_reasoning_section_break",
    "agent_message_content_delta",
    "plan_delta",
    "reasoning_content_delta",
    "reasoning_raw_content_delta",
    "exec_command_output_delta",
    "terminal_interaction",
    "exec_approval_request",
    "request_permissions",
    "request_user_input",
    "elicitation_request",
    "elicitation_abandoned",
    "patch_apply_updated",
    "turn_diff",
    "plan_update",
    "shutdown_complete",
    "mcp_startup_update",
    "mcp_startup_complete",
    "environment_connected",
    "environment_disconnected",
    "hook_started",
    "hook_completed",
    "raw_response_item",
    "raw_response_completed",
];

const IDLESS: &[&str] = &["UserMessage", "AgentMessage", "Reasoning", "ContextCompaction"];

fn rec<'a>(value: Option<&'a Value>) -> Option<&'a Map<String, Value>> {
    value.and_then(Value::as_object)
}

fn str_value(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str)
}

fn text_value(value: Option<&Value>) -> Option<&str> {
    str_value(value).filter(|value| !value.is_empty())
}

fn num_value(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64).filter(|value| value.is_finite())
}

fn arr_value(value: Option<&Value>) -> &[Value] {
    value.and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

fn status_of(value: Option<&Value>) -> Option<&'static str> {
    match str_value(value) {
        Some("in_progress") => Some("inProgress"),
        Some("completed") => Some("completed"),
        Some("failed") => Some("failed"),
        Some("declined") => Some("declined"),
        _ => None,
    }
}

fn parse_jsonl(text: &str) -> Option<Vec<Value>> {
    let mut records = Vec::new();
    let mut bad_lines = 0usize;
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if trim_js(line).is_empty() {
            continue;
        }
        match serde_json::from_str::<Value>(line) {
            Ok(value) => {
                if value.is_object() {
                    records.push(value);
                }
            }
            Err(_) => bad_lines += 1,
        }
    }
    if bad_lines > 0 {
        return None;
    }
    Some(records)
}

fn percent_decode_path(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0usize;
    let hex = |b: u8| -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    };
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return None;
            }
            let hi = hex(bytes[index + 1])?;
            let lo = hex(bytes[index + 2])?;
            let decoded = (hi << 4) | lo;
            if decoded == b'/' || decoded == b'\\' {
                return None;
            }
            out.push(decoded);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn file_url_to_path(input: &str) -> Option<String> {
    let rest = input.strip_prefix("file:")?;
    let (host, path) = if let Some(after) = rest.strip_prefix("//") {
        let slash = after.find('/')?;
        (&after[..slash], &after[slash..])
    } else if rest.starts_with('/') {
        ("", rest)
    } else {
        return None;
    };
    if !host.is_empty() && !host.eq_ignore_ascii_case("localhost") {
        return None;
    }
    let end = path.find(['?', '#']).unwrap_or(path.len());
    percent_decode_path(&path[..end])
}

fn inputs(raw: Option<&Value>) -> Option<Vec<Value>> {
    let raw = raw?.as_array()?;
    let mut out = Vec::with_capacity(raw.len());
    for entry in raw {
        let value = entry.as_object()?;
        match value.get("type").and_then(Value::as_str) {
            Some("text") => {
                if str_value(value.get("text")).is_none() {
                    return None;
                }
                out.push(Value::Object(value.clone()));
            }
            Some("image") | Some("audio") => {
                let mut copy = value.clone();
                if let Some(file_id) = value.get("file_id") {
                    if !file_id.is_null() || value.contains_key("file_id") {
                        copy.insert("fileId".to_string(), file_id.clone());
                    }
                }
                out.push(Value::Object(copy));
            }
            Some("local_image") => {
                let mut copy = value.clone();
                copy.insert("type".to_string(), Value::String("localImage".to_string()));
                out.push(Value::Object(copy));
            }
            Some("local_audio") => {
                let mut copy = value.clone();
                copy.insert("type".to_string(), Value::String("localAudio".to_string()));
                out.push(Value::Object(copy));
            }
            Some("skill") | Some("mention") => out.push(Value::Object(value.clone())),
            _ => return None,
        }
    }
    Some(out)
}

fn command_item(raw: &Map<String, Value>, id: &str, status: &str) -> Option<Value> {
    let command = raw.get("command")?.as_array()?;
    if !command.iter().all(Value::is_string) {
        return None;
    }
    let cwd = str_value(raw.get("cwd"))?;
    let path = file_url_to_path(cwd)?;
    let source = match raw.get("source") {
        None => "agent",
        Some(Value::String(value)) if value == "agent" => "agent",
        Some(Value::String(value)) if value == "user_shell" => "userShell",
        Some(Value::String(value)) if value == "unified_exec_startup" => "unifiedExecStartup",
        Some(Value::String(value)) if value == "unified_exec_interaction" => "unifiedExecInteraction",
        _ => return None,
    };
    let command_text = command
        .iter()
        .filter_map(Value::as_str)
        .map(|part| {
            let simple = !part.is_empty()
                && part.chars().all(|c| {
                    c.is_ascii_alphanumeric()
                        || matches!(c, '_' | '.' | '/' | ':' | '@' | '%' | '+' | '=' | ',' | '-')
                });
            if simple {
                part.to_string()
            } else {
                format!("'{}'", part.replace('\'', "'\\''"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let duration = rec(raw.get("duration"));
    let seconds = num_value(duration.and_then(|d| d.get("secs")));
    let nanos = num_value(duration.and_then(|d| d.get("nanos")));
    let duration_ms = match (seconds, nanos) {
        (Some(seconds), Some(nanos)) => Some(seconds * 1000.0 + (nanos / 1_000_000.0).floor()),
        _ => None,
    };

    let mut item = Map::new();
    item.insert("type".to_string(), json!("commandExecution"));
    item.insert("id".to_string(), json!(id));
    item.insert("command".to_string(), json!(command_text));
    item.insert("cwd".to_string(), json!(path));
    item.insert("source".to_string(), json!(source));
    item.insert("status".to_string(), json!(status));
    item.insert("commandActions".to_string(), json!([]));
    if let Some(output) = text_value(raw.get("aggregated_output")) {
        item.insert("aggregatedOutput".to_string(), json!(output));
    }
    if let Some(exit_code) = num_value(raw.get("exit_code")) {
        item.insert("exitCode".to_string(), json!(exit_code));
    }
    if let Some(duration_ms) = duration_ms {
        item.insert("durationMs".to_string(), json!(duration_ms));
    }
    Some(Value::Object(item))
}

fn canonical_item(raw: &Map<String, Value>) -> Option<Value> {
    let id = text_value(raw.get("id"))?;
    match raw.get("type").and_then(Value::as_str) {
        Some("UserMessage") => {
            let content = inputs(raw.get("content"))?;
            let mut item = Map::new();
            item.insert("type".to_string(), json!("userMessage"));
            item.insert("id".to_string(), json!(id));
            if let Some(client_id) = str_value(raw.get("client_id")) {
                item.insert("clientId".to_string(), json!(client_id));
            }
            item.insert("content".to_string(), Value::Array(content));
            Some(Value::Object(item))
        }
        Some("AgentMessage") => {
            let raw_content = raw.get("content")?.as_array()?;
            let mut text = String::new();
            for part in raw_content {
                let part = rec(Some(part))?;
                if part.get("type").and_then(Value::as_str) != Some("Text") {
                    return None;
                }
                text.push_str(str_value(part.get("text"))?);
            }
            let mut item = Map::new();
            item.insert("type".to_string(), json!("agentMessage"));
            item.insert("id".to_string(), json!(id));
            item.insert("text".to_string(), json!(text));
            if let Some(phase) = raw.get("phase") {
                item.insert("phase".to_string(), phase.clone());
            }
            Some(Value::Object(item))
        }
        Some("Reasoning") => {
            let summary = raw.get("summary_text")?.as_array()?;
            if !summary.iter().all(Value::is_string) {
                return None;
            }
            let content = match raw.get("raw_content") {
                None => Vec::new(),
                Some(value) => {
                    let array = value.as_array()?;
                    if !array.iter().all(Value::is_string) {
                        return None;
                    }
                    array.clone()
                }
            };
            let mut item = Map::new();
            item.insert("type".to_string(), json!("reasoning"));
            item.insert("id".to_string(), json!(id));
            item.insert("summary".to_string(), Value::Array(summary.clone()));
            item.insert("content".to_string(), Value::Array(content));
            Some(Value::Object(item))
        }
        Some("Plan") => {
            let text = text_value(raw.get("text"))?;
            let mut item = Map::new();
            item.insert("type".to_string(), json!("plan"));
            item.insert("id".to_string(), json!(id));
            item.insert("text".to_string(), json!(text));
            Some(Value::Object(item))
        }
        Some("ContextCompaction") => {
            let mut item = Map::new();
            item.insert("type".to_string(), json!("contextCompaction"));
            item.insert("id".to_string(), json!(id));
            Some(Value::Object(item))
        }
        Some("FunctionCallOutput") => {
            let mut item = Map::new();
            item.insert("type".to_string(), json!("functionCallOutput"));
            item.insert("id".to_string(), json!(id));
            if let Some(value) = raw.get("name") {
                item.insert("name".to_string(), value.clone());
            }
            if let Some(value) = raw.get("namespace") {
                item.insert("namespace".to_string(), value.clone());
            }
            if let Some(value) = raw.get("output") {
                item.insert("output".to_string(), value.clone());
            }
            Some(Value::Object(item))
        }
        Some("CommandExecution") => {
            let status = status_of(raw.get("status"))?;
            command_item(raw, id, status)
        }
        _ => None,
    }
}

struct Turn {
    id: String,
    status: String,
    items: Vec<Value>,
    explicit: bool,
    compacted: bool,
    started_at: Option<f64>,
    completed_at: Option<f64>,
    error: Option<Value>,
}

impl Turn {
    fn to_value(&self) -> Value {
        let mut map = Map::new();
        map.insert("id".to_string(), json!(self.id));
        map.insert("status".to_string(), json!(self.status));
        if let Some(started_at) = self.started_at {
            map.insert("startedAt".to_string(), json!(started_at));
        }
        map.insert("items".to_string(), Value::Array(self.items.clone()));
        map.insert("explicit".to_string(), json!(self.explicit));
        map.insert("compacted".to_string(), json!(self.compacted));
        if let Some(completed_at) = self.completed_at {
            map.insert("completedAt".to_string(), json!(completed_at));
        }
        if let Some(error) = &self.error {
            map.insert("error".to_string(), error.clone());
        }
        Value::Object(map)
    }
}

enum TurnRef {
    Current,
    Finished(usize),
}

struct Builder {
    turns: Vec<Turn>,
    current: Option<Turn>,
    counter: u64,
    ordinal: u64,
}

impl Builder {
    fn new() -> Self {
        Self { turns: Vec::new(), current: None, counter: 1, ordinal: 0 }
    }

    fn finish(&mut self) {
        if let Some(current) = self.current.take() {
            if !current.items.is_empty() || current.explicit || current.compacted {
                self.turns.push(current);
            }
        }
    }

    fn ensure(&mut self) -> &mut Turn {
        if self.current.is_none() {
            self.current = Some(Turn {
                id: format!("rollout-{}", self.ordinal),
                status: "completed".to_string(),
                items: Vec::new(),
                explicit: false,
                compacted: false,
                started_at: None,
                completed_at: None,
                error: None,
            });
        }
        self.current.as_mut().unwrap()
    }

    fn next_item_id(&mut self) -> String {
        let id = format!("item-{}", self.counter);
        self.counter += 1;
        id
    }

    fn find(&mut self, id: Option<&str>) -> TurnRef {
        match id {
            None => {
                self.ensure();
                TurnRef::Current
            }
            Some(id) => {
                if self.current.as_ref().is_some_and(|turn| turn.id == id) {
                    TurnRef::Current
                } else if let Some(index) = self.turns.iter().position(|turn| turn.id == id) {
                    TurnRef::Finished(index)
                } else {
                    TurnRef::Finished(usize::MAX)
                }
            }
        }
    }

    fn upsert(&mut self, item: Value, turn_id: Option<&str>) {
        let target = self.find(turn_id);
        let turn = match target {
            TurnRef::Current => self.current.as_mut().unwrap(),
            TurnRef::Finished(index) if index != usize::MAX => &mut self.turns[index],
            TurnRef::Finished(_) => return,
        };
        let item_id = item.get("id").and_then(Value::as_str).map(str::to_string);
        let position = item_id.as_ref().and_then(|id| {
            turn.items
                .iter()
                .position(|old| old.get("id").and_then(Value::as_str) == Some(id.as_str()))
        });
        match position {
            Some(index) => turn.items[index] = item,
            None => turn.items.push(item),
        }
    }

    fn update_terminal(
        &mut self,
        target: TurnRef,
        event_type: &str,
        payload: &Map<String, Value>,
    ) {
        let is_current = matches!(target, TurnRef::Current);
        let turn = match target {
            TurnRef::Current => self.current.as_mut().unwrap(),
            TurnRef::Finished(index) => &mut self.turns[index],
        };
        turn.status = if event_type == "turn_aborted" {
            "interrupted".to_string()
        } else if payload.get("error").is_some_and(|value| !value.is_null()) {
            "failed".to_string()
        } else if turn.status == "inProgress" || turn.status == "completed" {
            "completed".to_string()
        } else {
            turn.status.clone()
        };
        turn.error = payload.get("error").cloned();
        turn.completed_at = num_value(payload.get("completed_at"));
        if is_current {
            self.finish();
        }
    }
}

fn is_object_field_str(item: &Value, key: &str, expected: &str) -> bool {
    item.get(key).and_then(Value::as_str) == Some(expected)
}

fn parse_turns(records: &[Value], mode: &str) -> Option<Vec<Turn>> {
    let legacy = mode == "legacy";
    let mut builder = Builder::new();
    for row in records {
        let row = row.as_object()?;
        let payload = rec(row.get("payload"))?;
        let row_type = str_value(row.get("type"));
        if row_type == Some("compacted") {
            builder.ensure().compacted = true;
        } else if row_type == Some("response_item") {
            if payload.get("type").and_then(Value::as_str) == Some("message")
                && payload.get("role").and_then(Value::as_str) == Some("user")
            {
                for part in arr_value(payload.get("content")) {
                    if rec(Some(part))
                        .and_then(|p| str_value(p.get("text")))
                        .is_some_and(|text| text.contains("hook_prompt"))
                    {
                        return None;
                    }
                }
            }
        } else if row_type == Some("event_msg") {
            let event_type = str_value(payload.get("type"));
            match event_type {
                Some("task_started") | Some("turn_started") => {
                    let id = text_value(payload.get("turn_id"))?;
                    builder.finish();
                    builder.current = Some(Turn {
                        id: id.to_string(),
                        status: "inProgress".to_string(),
                        items: Vec::new(),
                        explicit: true,
                        compacted: false,
                        started_at: num_value(payload.get("started_at")),
                        completed_at: None,
                        error: None,
                    });
                }
                Some(kind @ ("task_complete" | "turn_complete" | "turn_aborted")) => {
                    let id = text_value(payload.get("turn_id"));
                    let matched = id.map(|id| builder.find(Some(id)));
                    let target = match matched {
                        Some(TurnRef::Finished(index)) if index != usize::MAX => {
                            Some(TurnRef::Finished(index))
                        }
                        Some(TurnRef::Current) => Some(TurnRef::Current),
                        _ => {
                            let current_allowed = kind != "turn_aborted"
                                || id.is_none()
                                || builder
                                    .current
                                    .as_ref()
                                    .is_some_and(|turn| !turn.explicit);
                            if current_allowed && builder.current.is_some() {
                                Some(TurnRef::Current)
                            } else {
                                None
                            }
                        }
                    };
                    if let Some(target) = target {
                        builder.update_terminal(target, kind, payload);
                    }
                }
                Some("thread_rolled_back") => {
                    let count = num_value(payload.get("num_turns"))?;
                    if count < 0.0
                        || count.fract() != 0.0
                        || count.abs() > 9_007_199_254_740_991.0
                    {
                        return None;
                    }
                    let count = count as usize;
                    builder.finish();
                    let keep = builder.turns.len().saturating_sub(count);
                    builder.turns.truncate(keep);
                    builder.counter =
                        1 + builder.turns.iter().map(|turn| turn.items.len() as u64).sum::<u64>();
                }
                Some(
                    kind @ ("user_message" | "agent_message" | "agent_reasoning"
                    | "agent_reasoning_raw_content" | "context_compacted"),
                ) => {
                    if legacy {
                        match kind {
                            "user_message" => {
                                let message = str_value(payload.get("message"))?;
                                if !arr_value(payload.get("image_order")).is_empty()
                                    || !arr_value(payload.get("file_ids")).is_empty()
                                    || !arr_value(payload.get("audio")).is_empty()
                                {
                                    return None;
                                }
                                if builder
                                    .current
                                    .as_ref()
                                    .is_some_and(|turn| !turn.explicit && !(turn.compacted && turn.items.is_empty()))
                                {
                                    builder.finish();
                                }
                                let mut content = Vec::new();
                                if !trim_js(message).is_empty() {
                                    let mut block = Map::new();
                                    block.insert("type".to_string(), json!("text"));
                                    block.insert("text".to_string(), json!(message));
                                    block.insert(
                                        "text_elements".to_string(),
                                        Value::Array(arr_value(payload.get("text_elements")).to_vec()),
                                    );
                                    content.push(Value::Object(block));
                                }
                                for url in arr_value(payload.get("images")) {
                                    content.push(json!({ "type": "image", "url": url }));
                                }
                                for path in arr_value(payload.get("local_images")) {
                                    content.push(json!({ "type": "localImage", "path": path }));
                                }
                                let item_id = builder.next_item_id();
                                let mut item = Map::new();
                                item.insert("type".to_string(), json!("userMessage"));
                                item.insert("id".to_string(), json!(item_id));
                                if let Some(client_id) = str_value(payload.get("client_id")) {
                                    item.insert("clientId".to_string(), json!(client_id));
                                }
                                item.insert("content".to_string(), Value::Array(content));
                                builder.ensure().items.push(Value::Object(item));
                            }
                            "agent_message" => {
                                let message = str_value(payload.get("message"))?;
                                if !message.is_empty() {
                                    let generated_id = builder.next_item_id();
                                    let id = text_value(
                                        rec(payload.get("moderation")).and_then(|m| m.get("item_id")),
                                    )
                                    .unwrap_or(&generated_id)
                                    .to_string();
                                    let mut item = Map::new();
                                    item.insert("type".to_string(), json!("agentMessage"));
                                    item.insert("id".to_string(), json!(id));
                                    item.insert("text".to_string(), json!(message));
                                    if let Some(phase) = payload.get("phase") {
                                        item.insert("phase".to_string(), phase.clone());
                                    }
                                    builder.ensure().items.push(Value::Object(item));
                                }
                            }
                            "context_compacted" => {
                                let item_id = builder.next_item_id();
                                builder.ensure().items.push(json!({
                                    "type": "contextCompaction",
                                    "id": item_id,
                                }));
                            }
                            _ => {
                                let value = str_value(payload.get("text"))?;
                                if !value.is_empty() {
                                    let field = if kind == "agent_reasoning" {
                                        "summary"
                                    } else {
                                        "content"
                                    };
                                    let is_reasoning = builder
                                        .ensure()
                                        .items
                                        .last()
                                        .is_some_and(|last| is_object_field_str(last, "type", "reasoning"));
                                    if is_reasoning {
                                        let turn = builder.ensure();
                                        let last = turn.items.last_mut().unwrap();
                                        let map = last.as_object_mut().unwrap();
                                        let mut values = map
                                            .get(field)
                                            .and_then(Value::as_array)
                                            .cloned()
                                            .unwrap_or_default();
                                        values.push(json!(value));
                                        map.insert(field.to_string(), Value::Array(values));
                                    } else {
                                        let item_id = builder.next_item_id();
                                        let mut item = Map::new();
                                        item.insert("type".to_string(), json!("reasoning"));
                                        item.insert("id".to_string(), json!(item_id));
                                        item.insert("summary".to_string(), json!([]));
                                        item.insert("content".to_string(), json!([]));
                                        item.insert(field.to_string(), json!([value]));
                                        turn_push(&mut builder, Value::Object(item));
                                    }
                                }
                            }
                        }
                    }
                }
                Some("exec_command_begin") | Some("exec_command_end") => {
                    let id = text_value(payload.get("call_id"))?;
                    let status = if event_type == Some("exec_command_begin") {
                        Some("inProgress")
                    } else {
                        status_of(payload.get("status"))
                    }?;
                    let item = command_item(payload, id, status)?;
                    let turn_id = text_value(payload.get("turn_id"));
                    builder.upsert(item, turn_id);
                }
                Some(kind @ ("item_started" | "item_completed")) => {
                    let raw = rec(payload.get("item"))?;
                    let turn_id = text_value(payload.get("turn_id"))?;
                    let item_kind = str_value(raw.get("type"));
                    let skip = IDLESS.contains(&item_kind.unwrap_or(""))
                        && (legacy || kind == "item_started");
                    if !skip {
                        let item = canonical_item(raw)?;
                        let empty_text = matches!(
                            item.get("type").and_then(Value::as_str),
                            Some("agentMessage") | Some("plan")
                        ) && item.get("text").and_then(Value::as_str) == Some("");
                        if !empty_text {
                            builder.upsert(item, Some(turn_id));
                        }
                    }
                }
                other => {
                    if other.is_none() || !PASSIVE_EVENTS.contains(&other.unwrap()) {
                        return None;
                    }
                }
            }
        } else if !row_type.is_some_and(|kind| PASSIVE_ROWS.contains(&kind)) {
            return None;
        }
        builder.ordinal += 1;
    }
    if builder.current.as_ref().is_some_and(|turn| !turn.explicit) {
        return None;
    }
    builder.finish();
    if builder
        .turns
        .iter()
        .enumerate()
        .any(|(index, turn)| turn.status == "inProgress" && index + 1 < builder.turns.len())
    {
        return None;
    }
    for turn in &builder.turns {
        if turn.status != "inProgress"
            && turn
                .items
                .iter()
                .any(|item| is_object_field_str(item, "status", "inProgress"))
        {
            return None;
        }
    }
    Some(builder.turns)
}

fn turn_push(builder: &mut Builder, item: Value) {
    builder.ensure().items.push(item);
}

pub fn analyze(text: &str, session_id: &str) -> Value {
    let Some(records) = parse_jsonl(text) else {
        return Value::Null;
    };
    let Some(first) = records.first().and_then(Value::as_object) else {
        return Value::Null;
    };
    if first.get("type").and_then(Value::as_str) != Some("session_meta") {
        return Value::Null;
    }
    let Some(meta) = rec(first.get("payload")) else {
        return Value::Null;
    };
    if meta.get("id").and_then(Value::as_str) != Some(session_id) {
        return Value::Null;
    }
    for key in ["history_base", "forked_from_id", "subagent_history_start_ordinal"] {
        if meta.get(key).is_some_and(|value| !value.is_null()) {
            return Value::Null;
        }
    }
    let mode = match meta.get("history_mode") {
        None | Some(Value::Null) => "legacy",
        Some(Value::String(value)) => value.as_str(),
        _ => return Value::Null,
    };
    if mode != "legacy" && mode != "paginated" {
        return Value::Null;
    }
    if str_value(meta.get("cwd")).is_none() {
        return Value::Null;
    }
    let Some(turns) = parse_turns(&records, mode) else {
        return Value::Null;
    };
    json!({
        "cwd": meta.get("cwd").and_then(Value::as_str),
        "turns": turns.iter().map(Turn::to_value).collect::<Vec<_>>(),
    })
}
