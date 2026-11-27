// native_block_entity_submit（API 71）：在方块顶面画一个 1/16 的小立方体。
// 用 native_draw_cube 精确画盒子（texel 单位，16/方块），不再缩放整块模型，
// 避免与原方块表面重叠导致的 z-fighting（黑色闪烁面）。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    block: &str,
    draw: &mut crate::game::native_block_entity_draw::BlockEntityDraw,
) {
    if block != "rustall_tiles:tiles" {
        return;
    }
    let face = Some(crate::game::native_block_entity_draw::CubeFace {
        sprite: "minecraft:block/stone",
        uv: None,
    });
    let _ = game.native_draw_cube(
        draw,
        [7.0, 15.0, 7.0],
        [8.0, 16.0, 8.0],
        [None, face, face, face, face, face],
        0xFFFFFF,
    );
}
