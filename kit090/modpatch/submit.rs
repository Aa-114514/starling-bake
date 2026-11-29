// native_block_entity_submit：从方块实体 NBT 读取真实微格并绘制贪心合并盒。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mod_api::ModBlockEntity,
    draw: &mut crate::game::BlockEntityDraw,
) {
    let _ = (pos, state);
    if block != "rustall_tiles:tiles" || entity.id() != "rustall_tiles:tiles" {
        return;
    }
    use crate::game::native_block_entity_draw::CubeFace;
    use crate::game::rustall_tiles as rt;
    use horizon_core::nbt::Tag;

    let grid = match entity.nbt.get("cells") {
        Some(Tag::ByteArray(bytes)) => rt::Grid::from_bytes(bytes).unwrap_or_else(rt::demo_grid),
        _ => rt::demo_grid(),
    };
    let sprite = match entity.nbt.get("material") {
        Some(Tag::String(material)) => material.strip_prefix("minecraft:").unwrap_or(material),
        _ => "stone",
    };
    // HudAtlas 的原版 key 是 block/stone 形式；当前第一版只允许整块单材质。
    let sprite = if sprite.contains('/') { sprite } else { "block/stone" };

    game.native_draw_set_light(draw, (15u32 << 4) | ((15u32 << 4) << 8));
    for b in rt::decompose(&grid) {
        let mut faces: [Option<CubeFace<'_>>; 6] = [None, None, None, None, None, None];
        for (dir, face) in faces.iter_mut().enumerate() {
            if rt::exposed(&grid, &b, dir) {
                *face = Some(CubeFace::new(sprite));
            }
        }
        if faces.iter().all(Option::is_none) {
            continue;
        }
        let f = |v: i32| v as f32 / rt::N as f32;
        let _ = game.native_draw_cube(
            draw,
            [f(b.x0), f(b.y0), f(b.z0)],
            [f(b.x1), f(b.y1), f(b.z1)],
            faces,
            0xFFFFFF,
        );
    }
}
