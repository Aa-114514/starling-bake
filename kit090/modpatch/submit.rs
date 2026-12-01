// native_block_entity_submit：方块实体的自绘入口。
//
// 单位是 texel：16 = 一整块。所以 [0,0,0]..[1,1,1] 就是 1/16 的小方块。
//
// 两个方块分工：
//   rustall_carve:tiles_probe -> 画整块红色，证明 submit 真的被调用
//   rustall_carve:tiles       -> 画 1/16 白色小方块（目标形态）
fn rustall_carve_submit(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mod_api::ModBlockEntity,
    draw: &mut crate::game::BlockEntityDraw,
) {
    let _ = (pos, state, entity);
    let white = || Some(crate::game::native_block_entity_draw::CubeFace::new("horizon/white"));

    if block == "rustall_carve:tiles_probe" {
        let faces = [white(), white(), white(), white(), white(), white()];
        let _ = game.native_draw_cube(
            draw,
            [0.0, 0.0, 0.0],
            [16.0, 16.0, 16.0],
            faces,
            0xFF0000,
        );
        return;
    }

    if block == "rustall_carve:tiles" {
        // 1/16 小方块，放在角落，颜色用石头灰，方便和红探针区分。
        let faces = [white(), white(), white(), white(), white(), white()];
        let _ = game.native_draw_cube(
            draw,
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            faces,
            0x808080,
        );
        // 再画一条 8/16 的柱子，确认尺寸可控。
        let faces2 = [white(), white(), white(), white(), white(), white()];
        let _ = game.native_draw_cube(
            draw,
            [8.0, 0.0, 8.0],
            [16.0, 8.0, 16.0],
            faces2,
            0x00A0FF,
        );
    }
}
