// native_block_entity_submit（0.9.0 API 71）：把盒分解的结果画出来。
//
// CubeFace 是 #[non_exhaustive]，只能走 CubeFace::new(sprite) 构造（E0639）。
// 只画「外露的面」：相邻盒子贴合的那一面两边都不画，
// 所以不会有重叠面、不会有 z-fighting 的黑色闪面。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mod_api::ModBlockEntity,
    draw: &mut crate::game::BlockEntityDraw,
) {
    let _ = (pos, state, entity);
    if block != "rustall_tiles:tiles" {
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
