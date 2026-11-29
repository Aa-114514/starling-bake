fn rustall_tiles_outline(
    game: &crate::game::Game<'_>,
    world: &horizon_client::world::World,
    pos: [i32; 3],
) -> core::ops::ControlFlow<Vec<[f64; 6]>> {
    use crate::game::rustall_tiles as rt;
    use horizon_client::containers::BlockEntity;
    use horizon_core::nbt::Tag;

    let state = world.block(pos[0], pos[1], pos[2]);
    let Some(block) = game.pack.assets.registry.state(state) else {
        return core::ops::ControlFlow::Continue(());
    };
    if block.name != "rustall_tiles:tiles" {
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
    let boxes = rt::decompose(&grid)
        .into_iter()
        .map(|b| {
            [
                f64::from(pos[0]) + f(b.x0),
                f64::from(pos[1]) + f(b.y0),
                f64::from(pos[2]) + f(b.z0),
                f64::from(pos[0]) + f(b.x1),
                f64::from(pos[1]) + f(b.y1),
                f64::from(pos[2]) + f(b.z1),
            ]
        })
        .collect();
    core::ops::ControlFlow::Break(boxes)
}
