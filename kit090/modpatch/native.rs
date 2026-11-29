// RUSTALL microtiles support module.
use super::{Game, GuestUse};
use horizon_client::containers::BlockEntity;
use horizon_client::first_person::Hand;
use horizon_core::nbt::Tag;
use super::rustall_carve as grid;
use super::rustall_carve_runtime as rt;

impl Game<'_> {
    pub(super) fn rustall_carve_player_id(&self) -> u128 {
        self.lan_acting_uuid.unwrap_or_default()
    }

    /// Some(true) for the chisel, Some(false) for the hammer, None otherwise.
    pub(super) fn rustall_carve_tool_held(&self) -> Option<bool> {
        let held = self.inventory.get(self.selected).and_then(Option::as_ref)?;
        match &*held.item {
            rt::CHISEL => Some(true),
            rt::HAMMER => Some(false),
            _ => None,
        }
    }

    pub(super) fn rustall_carve_cell_at(&self, hit: super::Hit, add: bool) -> grid::Cell {
        let sign = if add { -1.0 } else { 1.0 };
        let local: [f64; 3] = core::array::from_fn(|i| {
            hit.point[i] - f64::from(hit.pos[i]) + sign * f64::from(hit.face[i]) * 1.0e-6
        });
        let raw = grid::Cell::new(
            (local[0] * f64::from(grid::N)).floor() as i32,
            (local[1] * f64::from(grid::N)).floor() as i32,
            (local[2] * f64::from(grid::N)).floor() as i32,
        );
        raw.snapped(rt::grid(self.native_setting(rt::ID, rt::GRID_SETTING).as_deref()))
    }

    pub(super) fn rustall_carve_first(&mut self, canceled: &mut bool) {
        if self.remote.is_some()
            || self.player.is_none()
            || self.spectator()
            || !self.native_on(rt::ID)
        {
            return;
        }
        let Some(add) = self.rustall_carve_tool_held() else { return; };
        let Some(hit) = self.pick() else { return; };
        let state = self.world.block(hit.pos[0], hit.pos[1], hit.pos[2]);
        let Some(block) = self.pack.assets.registry.state(state) else { return; };
        if block.name != "rustall_carve:tiles" { return; }
        let player = self.rustall_carve_player_id();
        rt::set_first(player, rt::Selection {
            pos: hit.pos,
            cell: self.rustall_carve_cell_at(hit, add),
            add,
        });
        *canceled = true;
        self.swing_arm();
    }

    pub(super) fn rustall_carve_use(&mut self) -> Option<Option<Hand>> {
        if self.remote.is_some()
            || self.player.is_none()
            || self.spectator()
            || !self.native_on(rt::ID)
        {
            return None;
        }
        match self.guest_use {
            Some(GuestUse::OnBlock(Hand::Main)) => {}
            None if !self.entity_targeted() => {}
            _ => return None,
        }
        let add = self.rustall_carve_tool_held()?;
        let hit = self.pick()?;
        let state = self.world.block(hit.pos[0], hit.pos[1], hit.pos[2]);
        let block = self.pack.assets.registry.state(state)?;
        if block.name != "rustall_carve:tiles" { return None; }
        let player = self.rustall_carve_player_id();
        let first = rt::take_first(player)?;
        if first.pos != hit.pos || first.add != add {
            rt::set_first(player, first);
            return Some(Some(Hand::Main));
        }
        let second = self.rustall_carve_cell_at(hit, add);
        let first_cell = if rt::drag_box(self.native_setting(rt::ID, rt::SHAPE_SETTING).as_deref()) {
            first.cell
        } else {
            second
        };
        let key = (hit.pos[0], hit.pos[1], hit.pos[2]);
        let Some(BlockEntity::Mod(entity)) = self.world.block_entities.get_mut(&key) else {
            return Some(Some(Hand::Main));
        };
        if entity.id() != "rustall_carve:tiles" {
            return Some(Some(Hand::Main));
        }
        let cells_key = horizon_core::nbt::JavaString::from("cells");
        let revision_key = horizon_core::nbt::JavaString::from("revision");
        let mut cells = match entity.nbt.get(&cells_key) {
            Some(Tag::ByteArray(bytes)) => grid::Grid::from_bytes(bytes).unwrap_or_else(grid::Grid::full),
            _ => grid::Grid::full(),
        };
        let changed = cells.edit_box(first_cell, second, add);
        if changed > 0 {
            entity.nbt.insert("cells".into(), Tag::ByteArray(cells.to_bytes()));
            let revision = match entity.nbt.get(&revision_key) {
                Some(Tag::Long(v)) => *v,
                _ => 0,
            };
            entity.nbt.insert("revision".into(), Tag::Long(revision + 1));
            self.mark_block_entity_updated(key);
        }
        self.swing_arm();
        Some(Some(Hand::Main))
    }
}
