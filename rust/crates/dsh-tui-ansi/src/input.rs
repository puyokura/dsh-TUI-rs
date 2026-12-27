const C0_BEL: u32 = 0x07;
const C0_BS: u32 = 0x08;
const C0_LF: u32 = 0x0a;
const C0_CR: u32 = 0x0d;
const C0_ESC: u32 = 0x1b;
const C0_DEL: u32 = 0x7f;
const ESC_TYPE_CSI: u32 = 0x5b;
const ESC_TYPE_OSC: u32 = 0x5d;
const ESC_TYPE_DCS: u32 = 0x50;
const ESC_TYPE_APC: u32 = 0x5f;
const ESC_TYPE_ST: u32 = 0x5c;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TState {
    Ground,
    Escape,
    EscapeIntermediate,
    Csi,
    Ss3,
    Osc,
    Dcs,
    Apc,
}

impl TState {
    fn to_i32(self) -> i32 {
        match self {
            TState::Ground => 0,
            TState::Escape => 1,
            TState::EscapeIntermediate => 2,
            TState::Csi => 3,
            TState::Ss3 => 4,
            TState::Osc => 5,
            TState::Dcs => 6,
            TState::Apc => 7,
        }
    }

    fn from_i32(value: i32) -> TState {
        match value {
            1 => TState::Escape,
            2 => TState::EscapeIntermediate,
            3 => TState::Csi,
            4 => TState::Ss3,
            5 => TState::Osc,
            6 => TState::Dcs,
            7 => TState::Apc,
            _ => TState::Ground,
        }
    }
}

struct InputToken {
    sequence: bool,
    start: usize,
    end: usize,
}

fn is_c0(code: u32) -> bool {
    code < 0x20 || code == C0_DEL
}

fn is_esc_final(code: u32) -> bool {
    (0x30..=0x7e).contains(&code)
}

fn is_csi_param(code: u32) -> bool {
    (0x30..=0x3f).contains(&code)
}

fn is_csi_intermediate(code: u32) -> bool {
    (0x20..=0x2f).contains(&code)
}

fn is_csi_final(code: u32) -> bool {
    (0x40..=0x7e).contains(&code)
}

fn push_token(tokens: &mut Vec<InputToken>, sequence: bool, start: usize, end: usize) {
    if end <= start {
        return;
    }
    tokens.push(InputToken {
        sequence,
        start,
        end,
    });
}

fn flush_text(tokens: &mut Vec<InputToken>, index: usize, text_start: &mut usize) {
    if index > *text_start {
        push_token(tokens, false, *text_start, index);
    }
    *text_start = index;
}

fn emit_sequence(
    tokens: &mut Vec<InputToken>,
    seq_start: usize,
    end: usize,
    state: &mut TState,
    text_start: &mut usize,
) {
    push_token(tokens, true, seq_start, end);
    *state = TState::Ground;
    *text_start = end;
}

fn tokenize_units(
    data: &[u16],
    initial_state: i32,
    flush: bool,
    x10_mouse: bool,
    split_input_controls: bool,
) -> (Vec<InputToken>, i32, usize) {
    let mut tokens = Vec::new();
    let mut state = TState::from_i32(initial_state);
    let mut index = 0usize;
    let mut text_start = 0usize;
    let mut seq_start = 0usize;
    let buffer_start;

    while index < data.len() {
        let code = data[index] as u32;
        match state {
            TState::Ground => {
                if code == C0_ESC {
                    flush_text(&mut tokens, index, &mut text_start);
                    seq_start = index;
                    state = TState::Escape;
                    index += 1;
                } else if split_input_controls && is_c0(code) && code != C0_CR && code != C0_LF {
                    flush_text(&mut tokens, index, &mut text_start);
                    index += 1;
                    emit_sequence(
                        &mut tokens,
                        index - 1,
                        index,
                        &mut state,
                        &mut text_start,
                    );
                } else {
                    index += 1;
                }
            }
            TState::Escape => {
                if code == ESC_TYPE_CSI {
                    state = TState::Csi;
                    index += 1;
                } else if code == ESC_TYPE_OSC {
                    state = TState::Osc;
                    index += 1;
                } else if code == ESC_TYPE_DCS {
                    state = TState::Dcs;
                    index += 1;
                } else if code == ESC_TYPE_APC {
                    state = TState::Apc;
                    index += 1;
                } else if code == 0x4f {
                    state = TState::Ss3;
                    index += 1;
                } else if is_csi_intermediate(code) {
                    state = TState::EscapeIntermediate;
                    index += 1;
                } else if is_esc_final(code) {
                    index += 1;
                    emit_sequence(&mut tokens, seq_start, index, &mut state, &mut text_start);
                } else if code == C0_CR || code == C0_LF || code == C0_BS || code == C0_DEL {
                    index += 1;
                    emit_sequence(&mut tokens, seq_start, index, &mut state, &mut text_start);
                } else if code == C0_ESC {
                    emit_sequence(&mut tokens, seq_start, index, &mut state, &mut text_start);
                    seq_start = index;
                    state = TState::Escape;
                    index += 1;
                } else {
                    state = TState::Ground;
                    text_start = seq_start;
                }
            }
            TState::EscapeIntermediate => {
                if is_csi_intermediate(code) {
                    index += 1;
                } else if is_esc_final(code) {
                    index += 1;
                    emit_sequence(&mut tokens, seq_start, index, &mut state, &mut text_start);
                } else {
                    state = TState::Ground;
                    text_start = seq_start;
                }
            }
            TState::Csi => {
                if x10_mouse
                    && code == 0x4d
                    && index - seq_start == 2
                    && (index + 1 >= data.len() || data[index + 1] >= 0x20)
                    && (index + 2 >= data.len() || data[index + 2] >= 0x20)
                    && (index + 3 >= data.len() || data[index + 3] >= 0x20)
                {
                    if index + 4 <= data.len() {
                        index += 4;
                        emit_sequence(
                            &mut tokens,
                            seq_start,
                            index,
                            &mut state,
                            &mut text_start,
                        );
                    } else {
                        index = data.len();
                    }
                } else if is_csi_final(code) {
                    index += 1;
                    emit_sequence(&mut tokens, seq_start, index, &mut state, &mut text_start);
                } else if is_csi_param(code) || is_csi_intermediate(code) {
                    index += 1;
                } else {
                    state = TState::Ground;
                    text_start = seq_start;
                }
            }
            TState::Ss3 => {
                if (0x40..=0x7e).contains(&code) {
                    index += 1;
                    emit_sequence(&mut tokens, seq_start, index, &mut state, &mut text_start);
                } else {
                    state = TState::Ground;
                    text_start = seq_start;
                }
            }
            TState::Osc | TState::Dcs | TState::Apc => {
                if code == C0_BEL {
                    index += 1;
                    emit_sequence(&mut tokens, seq_start, index, &mut state, &mut text_start);
                } else if code == C0_ESC
                    && index + 1 < data.len()
                    && data[index + 1] as u32 == ESC_TYPE_ST
                {
                    index += 2;
                    emit_sequence(&mut tokens, seq_start, index, &mut state, &mut text_start);
                } else {
                    index += 1;
                }
            }
        }
    }

    if state == TState::Ground {
        flush_text(&mut tokens, index, &mut text_start);
        buffer_start = data.len();
    } else if flush {
        push_token(&mut tokens, true, seq_start, data.len());
        state = TState::Ground;
        buffer_start = data.len();
    } else {
        buffer_start = seq_start;
    }

    (tokens, state.to_i32(), buffer_start)
}

pub fn tokenize_input_json(
    data: &[u16],
    state: i32,
    flush: bool,
    x10_mouse: bool,
    split_input_controls: bool,
) -> Vec<u8> {
    let (tokens, next_state, buffer_start) =
        tokenize_units(data, state, flush, x10_mouse, split_input_controls);
    let mut out = Vec::new();
    out.extend_from_slice(b"{\"tokens\":[");
    for (index, token) in tokens.iter().enumerate() {
        if index > 0 {
            out.push(b',');
        }
        out.extend_from_slice(
            format!(
                "[{},{},{}]",
                if token.sequence { 1 } else { 0 },
                token.start,
                token.end
            )
            .as_bytes(),
        );
    }
    out.extend_from_slice(
        format!("],\"state\":{},\"bufferStart\":{}}}", next_state, buffer_start).as_bytes(),
    );
    out
}
