use serde_json::{Map, Value};

const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

struct ChunkRow {
    tag: String,
    seq0: i64,
    time0: i64,
    turn: Value,
    step: Value,
    index: Value,
    dt: Vec<i64>,
    id: Option<String>,
    name: Option<String>,
    members: Vec<String>,
}

fn safe_integer(value: &Value) -> Option<i64> {
    if let Some(integer) = value.as_i64() {
        return (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER)
            .contains(&integer)
            .then_some(integer);
    }
    let float = value.as_f64()?;
    if float.is_finite() && float.fract() == 0.0 && float.abs() <= MAX_SAFE_INTEGER as f64 {
        Some(float as i64)
    } else {
        None
    }
}

fn exact_keys(map: &Map<String, Value>, keys: &[&str]) -> bool {
    map.len() == keys.len() && keys.iter().all(|key| map.contains_key(*key))
}

fn validate_run_data(
    data: &Map<String, Value>,
    payload_key: &str,
) -> Result<(Vec<String>, Vec<i64>), ()> {
    for key in ["turn", "step", "index"] {
        if !data.get(key).is_some_and(Value::is_number) {
            return Err(());
        }
    }
    let payload = data
        .get(payload_key)
        .and_then(Value::as_array)
        .ok_or(())?;
    if payload.is_empty() || !payload.iter().all(Value::is_string) {
        return Err(());
    }
    let members: Vec<String> = payload
        .iter()
        .map(|item| item.as_str().unwrap().to_string())
        .collect();
    let gaps_array = data.get("dt").and_then(Value::as_array).ok_or(())?;
    let mut gaps = Vec::with_capacity(gaps_array.len());
    for gap in gaps_array {
        gaps.push(safe_integer(gap).ok_or(())?);
    }
    if gaps.len() != members.len() - 1 {
        return Err(());
    }
    Ok((members, gaps))
}

fn validate_chunk_row(value: &Map<String, Value>, tag: &str) -> Result<ChunkRow, ()> {
    if !exact_keys(value, &["type", "seq0", "time0", "data"]) {
        return Err(());
    }
    let seq0 = safe_integer(value.get("seq0").ok_or(())?).ok_or(())?;
    if seq0 < 0 {
        return Err(());
    }
    let time0 = safe_integer(value.get("time0").ok_or(())?).ok_or(())?;
    let data = value.get("data").and_then(Value::as_object).ok_or(())?;
    let (members, gaps, id, name) = if tag == "tool-call-chunks" {
        let with_name = exact_keys(
            data,
            &["turn", "step", "index", "id", "name", "dt", "args"],
        );
        let without_name = exact_keys(data, &["turn", "step", "index", "id", "dt", "args"]);
        if !with_name && !without_name {
            return Err(());
        }
        let id = data
            .get("id")
            .and_then(Value::as_str)
            .ok_or(())?
            .to_string();
        let name = if with_name {
            Some(
                data.get("name")
                    .and_then(Value::as_str)
                    .ok_or(())?
                    .to_string(),
            )
        } else {
            None
        };
        let (members, gaps) = validate_run_data(data, "args")?;
        (members, gaps, Some(id), name)
    } else {
        if !exact_keys(data, &["turn", "step", "index", "dt", "texts"]) {
            return Err(());
        }
        let (members, gaps) = validate_run_data(data, "texts")?;
        (members, gaps, None, None)
    };
    let last_seq = seq0
        .checked_add(members.len() as i64 - 1)
        .ok_or(())?;
    if !(-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&last_seq) {
        return Err(());
    }
    let mut time = time0;
    for gap in &gaps {
        time = time.checked_add(*gap).ok_or(())?;
        if !(-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&time) {
            return Err(());
        }
    }
    Ok(ChunkRow {
        tag: tag.to_string(),
        seq0,
        time0,
        turn: data.get("turn").unwrap().clone(),
        step: data.get("step").unwrap().clone(),
        index: data.get("index").unwrap().clone(),
        dt: gaps,
        id,
        name,
        members,
    })
}

fn expand_chunk_row(row: &ChunkRow) -> Vec<Value> {
    let mut events = Vec::with_capacity(row.members.len());
    let mut time = row.time0;
    for (index, member) in row.members.iter().enumerate() {
        if index > 0 {
            time += row.dt[index - 1];
        }
        let mut chunk = Map::new();
        match row.tag.as_str() {
            "text-chunks" => {
                chunk.insert("type".to_string(), Value::String("text-delta".to_string()));
                chunk.insert("index".to_string(), row.index.clone());
                chunk.insert("text".to_string(), Value::String(member.clone()));
            }
            "reasoning-chunks" => {
                chunk.insert(
                    "type".to_string(),
                    Value::String("reasoning-delta".to_string()),
                );
                chunk.insert("index".to_string(), row.index.clone());
                chunk.insert("text".to_string(), Value::String(member.clone()));
            }
            _ => {
                chunk.insert(
                    "type".to_string(),
                    Value::String("tool-call-delta".to_string()),
                );
                chunk.insert("index".to_string(), row.index.clone());
                chunk.insert(
                    "id".to_string(),
                    Value::String(row.id.clone().unwrap_or_default()),
                );
                if let Some(name) = &row.name {
                    chunk.insert("name".to_string(), Value::String(name.clone()));
                }
                chunk.insert(
                    "argumentsDelta".to_string(),
                    Value::String(member.clone()),
                );
            }
        }
        let mut data = Map::new();
        data.insert("turn".to_string(), row.turn.clone());
        data.insert("step".to_string(), row.step.clone());
        data.insert("chunk".to_string(), Value::Object(chunk));
        let mut event = Map::new();
        event.insert(
            "type".to_string(),
            Value::String("assistant/chunk".to_string()),
        );
        event.insert(
            "seq".to_string(),
            Value::Number((row.seq0 + index as i64).into()),
        );
        event.insert("time".to_string(), Value::Number(time.into()));
        event.insert("data".to_string(), Value::Object(data));
        events.push(Value::Object(event));
    }
    events
}

fn packed_tag(value: &Value) -> Option<&str> {
    let object = value.as_object()?;
    let tag = object.get("type")?.as_str()?;
    matches!(
        tag,
        "text-chunks" | "reasoning-chunks" | "tool-call-chunks"
    )
    .then_some(tag)
}

pub fn decode_record(value: &Value) -> Result<Vec<Value>, ()> {
    if let Some(tag) = packed_tag(value) {
        let row = validate_chunk_row(value.as_object().unwrap(), tag)?;
        return Ok(expand_chunk_row(&row));
    }
    Ok(vec![value.clone()])
}

pub fn member_count(value: &Value) -> Result<usize, ()> {
    if let Some(tag) = packed_tag(value) {
        let row = validate_chunk_row(value.as_object().unwrap(), tag)?;
        return Ok(row.members.len());
    }
    Ok(1)
}

/// Filter decoded events in order, advancing the scan budget and collecting
/// indices that survive the ignorable and inherited-prefix checks.
///
/// The result is binary: f64 scanned, u32 keep count, u8 complete, then the
/// kept indices as u32 little-endian values.
pub fn filter_events(
    bytes: &[u8],
    count: usize,
    mut scanned: f64,
    mut collected: f64,
    max_events: f64,
    max_scanned: f64,
    skip_below_seq: f64,
) -> Result<Vec<u8>, ()> {
    let seq_bytes = count.checked_mul(8).ok_or(())?;
    let flags_offset = seq_bytes;
    let total = seq_bytes.checked_add(count).ok_or(())?;
    if bytes.len() < total {
        return Err(());
    }
    let mut keep: Vec<u32> = Vec::new();
    let mut complete = true;
    for index in 0..count {
        let start = index * 8;
        let seq = f64::from_le_bytes(
            bytes
                .get(start..start + 8)
                .ok_or(())?
                .try_into()
                .map_err(|_| ())?,
        );
        let flags = *bytes.get(flags_offset + index).ok_or(())?;
        scanned += 1.0;
        if scanned > max_scanned {
            complete = false;
            break;
        }
        if flags & 4 == 0 || flags & 1 != 0 {
            continue;
        }
        if seq < skip_below_seq && flags & 2 == 0 {
            continue;
        }
        if collected >= max_events {
            complete = false;
            break;
        }
        keep.push(index as u32);
        collected += 1.0;
    }
    let mut output = Vec::with_capacity(13 + keep.len() * 4);
    output.extend_from_slice(&scanned.to_le_bytes());
    output.extend_from_slice(&(keep.len() as u32).to_le_bytes());
    output.push(u8::from(complete));
    for index in keep {
        output.extend_from_slice(&index.to_le_bytes());
    }
    Ok(output)
}
