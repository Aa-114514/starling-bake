// native_block_entity_submit（0.9.0 API 71）：把盒分解的结果画出来。
//
// ★ 关键修正：CubeFace 的 sprite 是 atlas.sprites 的 key，
//   而 atlas 的 key **不带 namespace**：真实是 "block/stone"（见
//   horizon-client-render/src/hud.rs:3538 测试里用的 atlas.sprites["block/test_row"]，
//   以及 1159 行 insert 的 "horizon/white"）。
//   之前写 "minecraft:block/stone" → 查不到 → native_draw_cube 把面跳过 →
//   看起来像「完全不渲染」，其实只是 sprite 名错了。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mod_api::ModBlockEntity,
    draw: &mut crate::game::BlockEntityDraw,
) {
    let _ = (pos, state, entity);
    if !block.starts_with("rustall_tiles:p") {
        return;
    }
    use crate::game::native_block_entity_draw::CubeFace;
    use crate::game::rustall_tiles as rt;

    // 满亮：天光 15、方块光 15（各 16 倍）
    game.native_draw_set_light(draw, (15u32 << 4) | ((15u32 << 4) << 8));

    const SPRITE: &str = "block/stone";
    const INSET: f32 = 0.999;

    let grid = rt::demo_grid();
    for b in rt::decompose(&grid) {
        // 每个方向：整面都贴着别的占用格就不画，避免重叠面与 z-fighting
        let mut faces: [Option<CubeFace<'_>>; 6] = [None, None, None, None, None, None];
        for (dir, slot) in faces.iter_mut().enumerate() {
            if rt::exposed(&grid, &b, dir) {
                *slot = Some(CubeFace::new(SPRITE));
            }
        }
        if faces.iter().all(|f| f.is_none()) {
            continue;
        }
        let f = |v: i32| v as f32 * INSET;
        let _ = game.native_draw_cube(
            draw,
            [f(b.x0), f(b.y0), f(b.z0)],
            [f(b.x1), f(b.y1), f(b.z1)],
            faces,
            0xFFFFFF,
        );
    }
}
