use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use serde_json::{Map, Value};
use yoga_layout::{
    Align, BoxSizing, Dimension, Direction, Display, Edge, FlexDirection, Gutter, Justify, Layout,
    Length, MeasureMode, NodeId, Overflow, PhysicalEdge, PositionType, Size, Tree, Wrap,
};

struct State {
    tree: Tree,
    handles: Vec<Option<NodeId>>,
    handle_by_index: Vec<Option<u32>>,
    id_to_handle: HashMap<NodeId, u32>,
}

impl State {
    fn new() -> Self {
        Self {
            tree: Tree::new(),
            handles: Vec::new(),
            handle_by_index: Vec::new(),
            id_to_handle: HashMap::new(),
        }
    }

    fn node(&self, handle: u32) -> Option<NodeId> {
        self.handles.get(handle as usize).copied().flatten()
    }

    fn register(&mut self, node: NodeId) -> u32 {
        let handle = self.handles.len() as u32;
        self.handles.push(Some(node));
        let index = node.index();
        if self.handle_by_index.len() <= index {
            self.handle_by_index.resize(index + 1, None);
        }
        self.handle_by_index[index] = Some(handle);
        self.id_to_handle.insert(node, handle);
        LIVE_NODES.set(LIVE_NODES.get() + 1);
        handle
    }

}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::new());
    static MEASURE_CALLS: Cell<u64> = const { Cell::new(0) };
    static LIVE_NODES: Cell<u64> = const { Cell::new(0) };
}

struct SyncVec(std::cell::UnsafeCell<Vec<u8>>);
unsafe impl Sync for SyncVec {}
static RESULT: SyncVec = SyncVec(std::cell::UnsafeCell::new(Vec::new()));

fn finish_bytes(bytes: Vec<u8>) -> i32 {
    let result = unsafe { &mut *RESULT.0.get() };
    *result = bytes;
    result.len() as i32
}

fn length(unit: i32, value: f64) -> Length {
    match unit {
        1 => Length::points(value),
        2 => Length::percent(value),
        3 => Length::Auto,
        _ => Length::Undefined,
    }
}

fn edge(value: i32) -> Edge {
    match value {
        0 => Edge::Left,
        1 => Edge::Top,
        2 => Edge::Right,
        3 => Edge::Bottom,
        4 => Edge::Start,
        5 => Edge::End,
        6 => Edge::Horizontal,
        7 => Edge::Vertical,
        _ => Edge::All,
    }
}

fn direction(value: i32) -> Direction {
    match value {
        1 => Direction::Ltr,
        2 => Direction::Rtl,
        _ => Direction::Inherit,
    }
}

fn flex_direction(value: i32) -> FlexDirection {
    match value {
        1 => FlexDirection::ColumnReverse,
        2 => FlexDirection::Row,
        3 => FlexDirection::RowReverse,
        _ => FlexDirection::Column,
    }
}

fn justify(value: i32) -> Justify {
    match value {
        1 => Justify::Center,
        2 => Justify::FlexEnd,
        3 => Justify::SpaceBetween,
        4 => Justify::SpaceAround,
        5 => Justify::SpaceEvenly,
        _ => Justify::FlexStart,
    }
}

fn align(value: i32) -> Align {
    match value {
        1 => Align::FlexStart,
        2 => Align::Center,
        3 => Align::FlexEnd,
        4 => Align::Stretch,
        5 => Align::Baseline,
        6 => Align::SpaceBetween,
        7 => Align::SpaceAround,
        8 => Align::SpaceEvenly,
        _ => Align::Auto,
    }
}

fn position_type(value: i32) -> PositionType {
    match value {
        0 => PositionType::Static,
        2 => PositionType::Absolute,
        _ => PositionType::Relative,
    }
}

fn wrap(value: i32) -> Wrap {
    match value {
        1 => Wrap::Wrap,
        2 => Wrap::WrapReverse,
        _ => Wrap::NoWrap,
    }
}

fn overflow(value: i32) -> Overflow {
    match value {
        1 => Overflow::Hidden,
        2 => Overflow::Scroll,
        _ => Overflow::Visible,
    }
}

fn display(value: i32) -> Display {
    match value {
        1 => Display::None,
        2 => Display::Contents,
        _ => Display::Flex,
    }
}

fn box_sizing(value: i32) -> BoxSizing {
    match value {
        1 => BoxSizing::ContentBox,
        _ => BoxSizing::BorderBox,
    }
}

fn number_or_null(value: f64) -> Value {
    if value.is_finite() {
        Value::Number(serde_json::Number::from_f64(value as f64).unwrap_or_else(|| 0.into()))
    } else {
        Value::Null
    }
}

fn edge_array(layout: &Layout, get: impl Fn(&Layout, PhysicalEdge) -> f64) -> Value {
    Value::Array(vec![
        number_or_null(get(layout, PhysicalEdge::Left)),
        number_or_null(get(layout, PhysicalEdge::Top)),
        number_or_null(get(layout, PhysicalEdge::Right)),
        number_or_null(get(layout, PhysicalEdge::Bottom)),
    ])
}

fn collect_layouts(
    tree: &Tree,
    id: NodeId,
    handle_by_index: &[Option<u32>],
    output: &mut Vec<Value>,
) {
    if let Some(handle) = handle_by_index.get(id.index()).copied().flatten() {
        let layout = tree.layout(id);
        let mut item = Map::new();
        item.insert("id".to_string(), Value::Number((handle as u64).into()));
        item.insert("left".to_string(), number_or_null(layout.left()));
        item.insert("top".to_string(), number_or_null(layout.top()));
        item.insert("width".to_string(), number_or_null(layout.width()));
        item.insert("height".to_string(), number_or_null(layout.height()));
        item.insert(
            "measuredWidth".to_string(),
            if tree.is_measured(id) {
                number_or_null(layout.measured(Dimension::Width))
            } else {
                Value::Null
            },
        );
        item.insert(
            "border".to_string(),
            edge_array(layout, |layout, edge| layout.border(edge)),
        );
        item.insert(
            "padding".to_string(),
            edge_array(layout, |layout, edge| layout.padding(edge)),
        );
        item.insert(
            "margin".to_string(),
            edge_array(layout, |layout, edge| layout.margin(edge)),
        );
        output.push(Value::Object(item));
    }
    for child in tree.children(id) {
        collect_layouts(tree, *child, handle_by_index, output);
    }
}

#[link(wasm_import_module = "env")]
extern "C" {
    fn js_measure(
        node: u32,
        width: f64,
        width_mode: u32,
        height: f64,
        height_mode: u32,
        out_ptr: *mut f64,
    );
}

#[no_mangle]
pub extern "C" fn alloc(size: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(size);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[no_mangle]
pub extern "C" fn dealloc(ptr: *mut u8, size: usize) {
    unsafe {
        drop(Vec::from_raw_parts(ptr, 0, size));
    }
}

#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    unsafe { (*RESULT.0.get()).as_ptr() }
}

#[no_mangle]
pub extern "C" fn node_create() -> i32 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let node = state.tree.new_node();
        state.register(node) as i32
    })
}

#[no_mangle]
pub extern "C" fn node_free_recursive(handle: u32) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let Some(node) = state.node(handle) else { return };
        let mut ids = Vec::new();
        fn collect(tree: &Tree, id: NodeId, ids: &mut Vec<NodeId>) {
            ids.push(id);
            for child in tree.children(id) {
                collect(tree, *child, ids);
            }
        }
        collect(&state.tree, node, &mut ids);
        if let Some(parent) = state.tree.parent(node) {
            state.tree.remove_child(parent, node);
        }
        for id in ids {
            if let Some(handle) = state.id_to_handle.remove(&id) {
                state.handles[handle as usize] = None;
                if id.index() < state.handle_by_index.len() {
                    state.handle_by_index[id.index()] = None;
                }
                LIVE_NODES.set(LIVE_NODES.get().saturating_sub(1));
            }
        }
        state.tree.free_recursive(node);
    })
}

#[no_mangle]
pub extern "C" fn node_insert_child(parent: u32, child: u32, index: usize) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let (Some(parent_node), Some(child_node)) = (state.node(parent), state.node(child)) else {
            return;
        };
        state.tree.insert_child(parent_node, child_node, index);
    })
}

#[no_mangle]
pub extern "C" fn node_remove_child(parent: u32, child: u32) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let (Some(parent_node), Some(child_node)) = (state.node(parent), state.node(child)) else {
            return;
        };
        state.tree.remove_child(parent_node, child_node);
    })
}

#[no_mangle]
pub extern "C" fn node_mark_dirty(handle: u32) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if let Some(node) = state.node(handle) {
            state.tree.mark_dirty(node);
        }
    })
}

#[no_mangle]
pub extern "C" fn node_is_dirty(handle: u32) -> i32 {
    STATE.with(|state| {
        let state = state.borrow();
        state
            .node(handle)
            .map(|node| state.tree.is_dirty(node) as i32)
            .unwrap_or(0)
    })
}

#[no_mangle]
pub extern "C" fn node_set_measured(handle: u32, measured: i32) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if let Some(node) = state.node(handle) {
            state.tree.set_measured(node, measured != 0);
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_reference_baseline(handle: u32, value: i32) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if let Some(node) = state.node(handle) {
            state.tree.set_reference_baseline(node, value != 0);
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_always_forms_containing_block(handle: u32, value: i32) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if let Some(node) = state.node(handle) {
            state.tree.set_always_forms_containing_block(node, value != 0);
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_style_enum(handle: u32, property: i32, value: i32) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let Some(node) = state.node(handle) else { return };
        match property {
            0 => state.tree.set_direction(node, direction(value)),
            1 => state.tree.set_flex_direction(node, flex_direction(value)),
            2 => state.tree.set_justify_content(node, justify(value)),
            3 => state.tree.set_align_content(node, align(value)),
            4 => state.tree.set_align_items(node, align(value)),
            5 => state.tree.set_align_self(node, align(value)),
            6 => state.tree.set_position_type(node, position_type(value)),
            7 => state.tree.set_flex_wrap(node, wrap(value)),
            8 => state.tree.set_overflow(node, overflow(value)),
            9 => state.tree.set_display(node, display(value)),
            10 => state.tree.set_box_sizing(node, box_sizing(value)),
            _ => {}
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_dimension(handle: u32, which: i32, unit: i32, value: f64) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let Some(node) = state.node(handle) else { return };
        let length = length(unit, value);
        match which {
            0 => state.tree.set_dimension(node, Dimension::Width, length),
            1 => state.tree.set_dimension(node, Dimension::Height, length),
            2 => state.tree.set_min_dimension(node, Dimension::Width, length),
            3 => state.tree.set_min_dimension(node, Dimension::Height, length),
            4 => state.tree.set_max_dimension(node, Dimension::Width, length),
            5 => state.tree.set_max_dimension(node, Dimension::Height, length),
            _ => {}
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_flex_basis(handle: u32, unit: i32, value: f64) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if let Some(node) = state.node(handle) {
            state.tree.set_flex_basis(node, length(unit, value));
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_flex_grow(handle: u32, has: i32, value: f64) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if let Some(node) = state.node(handle) {
            state.tree.set_flex_grow(node, (has != 0).then_some(value));
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_flex_shrink(handle: u32, has: i32, value: f64) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if let Some(node) = state.node(handle) {
            state.tree.set_flex_shrink(node, (has != 0).then_some(value));
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_flex(handle: u32, has: i32, value: f64) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if let Some(node) = state.node(handle) {
            state.tree.set_flex(node, (has != 0).then_some(value));
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_edge_length(
    handle: u32,
    property: i32,
    edge_value: i32,
    unit: i32,
    value: f64,
) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let Some(node) = state.node(handle) else { return };
        let edge = edge(edge_value);
        let length = length(unit, value);
        match property {
            0 => state.tree.set_margin(node, edge, length),
            1 => state.tree.set_padding(node, edge, length),
            2 => state.tree.set_position(node, edge, length),
            _ => {}
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_border(handle: u32, edge_value: i32, value: f64) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if let Some(node) = state.node(handle) {
            state.tree.set_border(node, edge(edge_value), value);
        }
    })
}

#[no_mangle]
pub extern "C" fn node_set_gap(handle: u32, gutter_value: i32, unit: i32, value: f64) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let Some(node) = state.node(handle) else { return };
        let gutter = match gutter_value {
            0 => Gutter::Column,
            1 => Gutter::Row,
            _ => Gutter::All,
        };
        state.tree.set_gap(node, gutter, length(unit, value));
    })
}

#[no_mangle]
pub extern "C" fn node_set_aspect_ratio(handle: u32, has: i32, value: f64) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if let Some(node) = state.node(handle) {
            state.tree.set_aspect_ratio(node, (has != 0).then_some(value));
        }
    })
}

#[no_mangle]
pub extern "C" fn node_copy_style(from: u32, to: u32) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let (Some(from_node), Some(to_node)) = (state.node(from), state.node(to)) else {
            return;
        };
        state.tree.copy_style(from_node, to_node);
    })
}

#[no_mangle]
pub extern "C" fn node_calculate_layout(
    root: u32,
    width: f64,
    height: f64,
    direction_value: i32,
) -> i32 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let Some(root_node) = state.node(root) else {
            return -1;
        };
        let handle_by_index = state.handle_by_index.clone();
        MEASURE_CALLS.set(0);
        let mut measure = |node: NodeId,
                           available_width: f64,
                           width_mode: MeasureMode,
                           available_height: f64,
                           height_mode: MeasureMode|
         -> Size {
            let mut out = [0f64; 2];
            let handle = handle_by_index
                .get(node.index())
                .copied()
                .flatten()
                .unwrap_or(u32::MAX);
            MEASURE_CALLS.set(MEASURE_CALLS.get() + 1);
            unsafe {
                js_measure(
                    handle,
                    available_width,
                    width_mode as u32,
                    available_height,
                    height_mode as u32,
                    out.as_mut_ptr(),
                );
            }
            Size {
                width: out[0],
                height: out[1],
            }
        };
        state.tree.calculate_layout(
            root_node,
            width,
            height,
            direction(direction_value),
            &mut measure,
        );
        let mut layouts = Vec::new();
        collect_layouts(
            &state.tree,
            root_node,
            &handle_by_index,
            &mut layouts,
        );
        finish_bytes(
            serde_json::to_vec(&Value::Array(layouts)).unwrap_or_else(|_| b"[]".to_vec()),
        )
    })
}

#[no_mangle]
pub extern "C" fn get_counters() -> i32 {
    let mut map = Map::new();
    map.insert("visited".to_string(), Value::Number(0.into()));
    map.insert(
        "measured".to_string(),
        Value::Number(MEASURE_CALLS.get().into()),
    );
    map.insert("cacheHits".to_string(), Value::Number(0.into()));
    map.insert(
        "live".to_string(),
        Value::Number(LIVE_NODES.get().into()),
    );
    finish_bytes(serde_json::to_vec(&Value::Object(map)).unwrap_or_else(|_| b"{}".to_vec()))
}
