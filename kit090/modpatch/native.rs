// RUSTALL microtiles support module.
use super::{Game, GuestUse};
use horizon_client::containers::BlockEntity;
use horizon_client::first_person::Hand;
use horizon_core::nbt::Tag;
use super::rustall_tiles as grid;
use super::rustall_tiles_runtime as rt;

impl Game<'_> {
    fn rustall_tiles_player(&self) -> u128 {
