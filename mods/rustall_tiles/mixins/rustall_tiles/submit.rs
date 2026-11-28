// native_block_entity_submit（API 71）：两路对照，一次构建就能分辨卡在哪。
//
// A 路（格 0,0,0）：translate 到格位再 scale 1/16，用 native_draw_block 画
//    minecraft:stone 的模型。不依赖 sprite 名字符串，验证「钩子被调用 + 姿态栈正确」。
// B 路（格 8,0,8）：native_draw_cube 精确盒子，验证 sprite 名是否命中图集。
//
// 两者都内缩 999/1000，避免与方块自身表面共面导致 z-fighting。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    block: &str,
    draw: &mut crate::game::native_block_entity_draw::BlockEntityDraw,
) {
    if block != "rustall_tiles:tiles" {
        return;
    }
    use crate::game::native_block_entity_draw::CubeFace;

    const S: f32 = 1.0 / 16.0;
    const INSET: f32 = 0.999;

    // A 路：完整方块模型缩到 1/16，放在 (0,0,0) 格
    draw.push();
    draw.translate([0.0, 0.0, 0.0]);
    draw.scale([S * INSET, S * INSET, S * INSET]);
    let _ = game.native_draw_block(draw, "minecraft:stone", &[]);
    draw.pop();

    // B 路：精确盒子，放在 (8,0,8) 格，六面都给
    let face = Some(CubeFace { sprite: "minecraft:block/stone", uv: None });
    let _ = game.native_draw_cube(
        draw,
        [8.0, 0.0, 8.0],
        [8.9, 0.9, 8.9],
        [face, face, face, face, face, face],
        0xFFFFFF,
    );
}
