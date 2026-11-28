// native_block_entity_submit（API 71）：把「盒分解」结果画出来。
//
// 关键两点（上一版的黑块就是这两个原因）：
//   1. draw.light 默认是 0，引擎据此算出的亮度也是 0 —— 画出来是纯黑。
//      这里显式给满亮：16×15 天光在低 8 位、16×15 方块光在高 8 位。
//   2. 不依赖 sprite 名字符串：每个盒子用「平移到盒子原点 + 按盒子尺寸缩放
//      + native_draw_block 画整块模型」来画。这样任意轴对齐盒子都能画，
//      不会因为 sprite 名写错而整片消失。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    block: &str,
    draw: &mut crate::game::native_block_entity_draw::BlockEntityDraw,
) {
    if block != "rustall_tiles:tiles" {
        return;
    }
    use crate::game::rustall_tiles as rt;

    // 满亮：天光 15、方块光 15（各 16 倍）
    draw.light = (15u32 << 4) | ((15u32 << 4) << 8);

    // 缩放系数：引擎的方块坐标以「块」为单位，模型以 16 texel 为一块，
    // 所以缩放比 = 盒子边长(格) / 16，并乘 0.999 防止共面闪烁。
    const INSET: f32 = 0.999;
    let grid = rt::demo_grid();

    for b in rt::decompose(&grid) {
        let dx = (b.x1 - b.x0) as f32 / 16.0;
        let dy = (b.y1 - b.y0) as f32 / 16.0;
        let dz = (b.z1 - b.z0) as f32 / 16.0;
        draw.push();
        draw.translate([
            b.x0 as f32 / 16.0,
            b.y0 as f32 / 16.0,
            b.z0 as f32 / 16.0,
        ]);
        draw.scale([dx * INSET, dy * INSET, dz * INSET]);
        let _ = game.native_draw_block(draw, "minecraft:stone", &[]);
        draw.pop();
    }
}
