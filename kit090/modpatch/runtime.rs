//! LT-style selection state shared by the authoritative game thread.
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub const ID: &str = "rustall_tiles";
pub const VERSION: &str = "1.1.0";
pub const CHISEL: &str = "rustall_tiles:chisel";
pub const HAMMER: &str = "rustall_tiles:hammer";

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
