fn rustall_carve_outline(
    game: &crate::game::Game<'_>,
    world: &horizon_client::world::World,
    pos: [i32; 3],
) -> core::ops::ControlFlow<Vec<[f64; 6]>> {
    use crate::game::rustall_carve as rt;
    use horizon_client::containers::BlockEntity;
    use horizon_core::nbt::Tag;

    let state = world.block(pos[0], pos[1], pos[2]);
    let Some(block) = game.pack.assets.registry.state(state) else {
        return core::ops::ControlFlow::Continue(());
    };
    if block.name != "rustall_carve:tiles" {
        return core::ops::ControlFlow::Continue(());
    }
    let key = (pos[0], pos[1], pos[2]);
    let Some(BlockEntity::Mod(entity)) = world.block_entities.get(&key) else {
        return core::ops::ControlFlow::Continue(());
    };
    let cells_key = horizon_core::nbt::JavaString::from("cells");
    let grid = match entity.nbt.get(&cells_key) {
        Some(Tag::ByteArray(bytes)) => rt::Grid::from_bytes(bytes).unwrap_or_else(rt::Grid::full),
        _ => rt::Grid::full(),
    };
    let f = |v: i32| v as f64 / f64::from(rt::N);
    let rect = |b: &rt::Box3| {
        [
            f64::from(pos[0]) + f(b.x0),
            f64::from(pos[1]) + f(b.y0),
            f64::from(pos[2]) + f(b.z0),
            f64::from(pos[0]) + f(b.x1),
            f64::from(pos[1]) + f(b.y1),
            f64::from(pos[2]) + f(b.z1),
        ]
    };
    let mut boxes: Vec<[f64; 6]> = rt::decompose(&grid).iter().map(rect).collect();
    // The ghost of the box the next right click would commit, so the shape is visible before
    // the server changes anything.
    if let Some(p) = crate::game::rustall_carve_runtime::preview().filter(|p| p.pos == pos) {
        let start = if p.drag { p.first.unwrap_or(p.hover) } else { p.hover };
        let area = rt::Area::new(start, p.hover);
        let mut ghost = rt::Grid::new();
        for cell in area.cells() {
            ghost.set(cell.x, cell.y, cell.z, true);
        }
        let changed = if p.add {
            ghost.without(&grid).count()
        } else {
            ghost.intersect(&grid).count()
        };
        if changed > 0 {
            boxes.extend(rt::decompose(&ghost).iter().map(rect));
        }
    }
    core::ops::ControlFlow::Break(boxes)
}
