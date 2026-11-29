// RUSTALL microtiles support module.
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub const ID: &str = "rustall_carve";
pub const VERSION: &str = "1.6.0";
pub const CHISEL: &str = "rustall_carve:chisel";
pub const HAMMER: &str = "rustall_carve:hammer";
pub const GRID_SETTING: &str = "grid";
pub const SHAPE_SETTING: &str = "shape";

#[derive(Clone, Copy, Debug)]
pub struct Selection {
    pub pos: [i32; 3],
    pub cell: super::rustall_carve::Cell,
    pub add: bool,
}

/// What the crosshair points at right now, refreshed every frame by the block highlight hook.
#[derive(Clone, Copy, Debug)]
pub struct Preview {
    pub pos: [i32; 3],
    pub hover: super::rustall_carve::Cell,
    pub first: Option<super::rustall_carve::Cell>,
    pub add: bool,
    pub drag: bool,
}

static SELECTIONS: LazyLock<Mutex<HashMap<u128, Selection>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static PREVIEW: LazyLock<Mutex<Option<Preview>>> = LazyLock::new(|| Mutex::new(None));

pub fn set_first(player: u128, selection: Selection) {
    SELECTIONS.lock().unwrap().insert(player, selection);
}

pub fn take_first(player: u128) -> Option<Selection> {
    SELECTIONS.lock().unwrap().remove(&player)
}

pub fn first(player: u128) -> Option<Selection> {
    SELECTIONS.lock().unwrap().get(&player).copied()
}

pub fn cancel(player: u128) {
    SELECTIONS.lock().unwrap().remove(&player);
}

pub fn set_preview(preview: Option<Preview>) {
    *PREVIEW.lock().unwrap() = preview;
}

pub fn preview() -> Option<Preview> {
    *PREVIEW.lock().unwrap()
}

pub fn grid(setting: Option<&str>) -> i32 {
    setting
        .and_then(|v| v.parse().ok())
        .filter(|v| matches!(v, 1 | 2 | 4 | 8 | 16))
        .unwrap_or(16)
}

pub fn next_grid(now: i32) -> i32 {
    match now {
        1 => 2,
        2 => 4,
        4 => 8,
        8 => 16,
        _ => 1,
    }
}

pub fn drag_box(setting: Option<&str>) -> bool {
    !matches!(setting, Some("pixel"))
}
