// native_block_entity_submit（API 71）：把「盒分解」结果画出来。
//
// 三个必须做对的细节（前几版的黑影/看不出形状都由它们引起）：
//   1. draw.light 默认 0 —— 不设就是纯黑。这里给满亮。
//   2. 盒子与相邻方块的表面共面 → 深度冲突 → 底部出现黑色闪面。
//      所以每个盒子都向内缩 INSET，并整体抬高 EPS。
//   3. native_draw_block 画的是整块模型（六个面全画，含底面）。
//      缩放到盒子尺寸后，底面就贴在原方块底面上，正是第 2 条说的共面。
//      抬高 EPS 后底面埋进下方方块内部，看不见，也不会争深度。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    block: &str,
    draw: &mut crate::game::native_block_entity_draw::BlockEntityDraw,
) {
    if block != "rustall_tiles:tiles" {
        return;
    }
    use crate::game::rustall_tiles as rt;

    // 满亮：天光 15、方块光 15（各 16 倍，见 BlockEntityDraw::light 的说明）
    draw.light = (15u32 << 4) | ((15u32 << 4) << 8);

    const INSET: f32 = 0.998;
    const EPS: f32 = 0.002;

    let grid = rt::demo_grid();
    for b in rt::decompose(&grid) {
        let dx = (b.x1 - b.x0) as f32 / 16.0;
        let dy = (b.y1 - b.y0) as f32 / 16.0;
        let dz = (b.z1 - b.z0) as f32 / 16.0;
        draw.push();
        draw.translate([
            b.x0 as f32 / 16.0 + EPS,
            b.y0 as f32 / 16.0 + EPS,
            b.z0 as f32 / 16.0 + EPS,
        ]);
        draw.scale([dx * INSET, dy * INSET, dz * INSET]);
        let _ = game.native_draw_block(draw, "minecraft:stone", &[]);
        draw.pop();
    }
}
