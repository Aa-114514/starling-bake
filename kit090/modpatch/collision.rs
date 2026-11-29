fn rustall_tiles_collision(
    game: &crate::game::Game<'_>,
    world: &horizon_client::world::World,
    p: [i32; 3],
) -> core::ops::ControlFlow<VoxelShape> {
    use crate::game::rustall_tiles as rt;
    use horizon_client::containers::BlockEntity;
    use horizon_core::geometry::{Aabb, ShapeOp, Vec3};
    use horizon_core::nbt::Tag;

    let state = world.block(p[0], p[1], p[2]);
    let Some(block) = game.pack.assets.registry.state(state) else {
        return core::ops::ControlFlow::Continue(());
    };
    if block.name != "rustall_tiles:tiles" {
        return core::ops::ControlFlow::Continue(());
    }
    let key = (p[0], p[1], p[2]);
    let Some(BlockEntity::Mod(entity)) = world.block_entities.get(&key) else {
        return core::ops::ControlFlow::Break(VoxelShape::empty());
    };
    let cells_key = horizon_core::nbt::JavaString::from("cells");
    let grid = match entity.nbt.get(&cells_key) {
        Some(Tag::ByteArray(bytes)) => rt::Grid::from_bytes(bytes).unwrap_or_else(rt::Grid::full),
        _ => rt::Grid::full(),
    };
    let f = |v: i32| v as f64 / f64::from(rt::N);
    let mut shape = VoxelShape::empty();
    for b in rt::decompose(&grid) {
        let Ok(part) = VoxelShape::from_box(Aabb::new(
            Vec3::new(f(b.x0), f(b.y0), f(b.z0)),
            Vec3::new(f(b.x1), f(b.y1), f(b.z1)),
        )) else {
            continue;
        };
        let Ok(joined) = shape.join_unoptimized(&part, ShapeOp::OR) else {
            continue;
        };
        shape = joined;
    }
    core::ops::ControlFlow::Break(shape.optimized().unwrap_or(shape))
}
