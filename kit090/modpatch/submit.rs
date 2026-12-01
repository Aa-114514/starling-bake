// native_block_entity_submit：方块实体自绘。
//
// 2.1.0 实测：几何体确实产生了（用户确认有面剔除），但看不见。
// 原因：quad() 里 layer 固定为 0 = 方块图集，而 horizon/white 是 GUI 图集的
// sprite，坐标不通用，采样落到错误位置（透明区）。
//
// 这一版改用方块图集里的真实 sprite：block/stone。
// 单位仍是 texel：16 = 一整块。
fn rustall_carve_submit(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mod_api::ModBlockEntity,
    draw: &mut crate::game::BlockEntityDraw,
) {
    let _ = (pos, state, entity);

    // 六个面都用方块图集里的石头。
    let stone = || Some(crate::game::native_block_entity_draw::CubeFace::new("block/stone"));

    if block == "rustall_carve:tiles_probe" {
        // 整块立方体：能看见就说明自绘通路完全打通。
        let faces = [stone(), stone(), stone(), stone(), stone(), stone()];
        let _ = game.native_draw_cube(
            draw,
            [0.0, 0.0, 0.0],
            [16.0, 16.0, 16.0],
            faces,
            0xFFFFFF,
        );
        return;
    }

    if block == "rustall_carve:tiles" {
        // 1/16 小方块（左下前角）。
        let f1 = [stone(), stone(), stone(), stone(), stone(), stone()];
        let _ = game.native_draw_cube(
            draw,
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            f1,
            0xFF0000,
        );
        // 8/16 半块（右上后角），两档尺寸一眼分得出。
        let f2 = [stone(), stone(), stone(), stone(), stone(), stone()];
        let _ = game.native_draw_cube(
            draw,
            [8.0, 8.0, 8.0],
            [16.0, 16.0, 16.0],
            f2,
            0x00FF00,
        );
    }
}
