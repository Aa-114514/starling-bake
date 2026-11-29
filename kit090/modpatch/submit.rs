// native_block_entity_submit（0.9.0 API 71）：把盒分解的结果画出来。
//
// 对 p1..p5 五个探针方块都生效，方便一次构建比出哪种声明有效。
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

    game.native_draw_set_light(draw, (15u32 << 4) | ((15u32 << 4) << 8));

    const SPRITE: &str = "minecraft:block/stone";
    const INSET: f32 = 0.999;

    let grid = rt::demo_grid();
    for b in rt::decompose(&grid) {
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
