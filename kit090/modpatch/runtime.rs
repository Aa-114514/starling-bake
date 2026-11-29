// RUSTALL microtiles support module.
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub const ID: &str = "rustall_tiles";
pub const VERSION: &str = "1.1.0";
pub const CHISEL: &str = "rustall_tiles:chisel";
pub const HAMMER: &str = "rustall_tiles:hammer";
pub const GRID_SETTING: &str = "grid";
pub const SHAPE_SETTING: &str = "shape";

#[derive(Clone, Copy, Debug)]
pub struct Selection {
    pub pos: [i32; 3],
    pub cell: super::rustall_tiles::Cell,
    pub add: bool,
}

static SELECTIONS: LazyLock<Mutex<HashMap<u128, Selection>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn set_first(player: u128, selection: Selection) {
    SELECTIONS.lock().unwrap().insert(player, selection);
}

pub fn take_first(player: u128) -> Option<Selection> {
    SELECTIONS.lock().unwrap().remove(&player)
}

pub fn cancel(player: u128) {
    SELECTIONS.lock().unwrap().remove(&player);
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
