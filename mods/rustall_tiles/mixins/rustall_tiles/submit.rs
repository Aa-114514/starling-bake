// native_block_entity_submit（API 71）：按贪心盒分解绘制微雕方块。
// 每个盒子画一次 native_draw_cube，内部面（整面贴着另一占用格）不画，
// 所以不会有重叠面、不会 z-fighting。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    block: &str,
    draw: &mut crate::game::native_block_entity_draw::BlockEntityDraw,
) {
    if block != "rustall_tiles:tiles" {
        return;
    }
    use crate::game::native_block_entity_draw::CubeFace;
    use crate::game::rustall_tiles as rt;

    const SPRITE: &str = "minecraft:block/stone";
    let grid = rt::demo_grid();
    for b in rt::decompose(&grid) {
        let mut faces: [Option<CubeFace<'_>>; 6] = [None; 6];
        for (dir, slot) in faces.iter_mut().enumerate() {
            if rt::exposed(&grid, &b, dir) {
                *slot = Some(CubeFace { sprite: SPRITE, uv: None });
            }
        }
        let _ = game.native_draw_cube(
            draw,
            [b.x0 as f32, b.y0 as f32, b.z0 as f32],
            [b.x1 as f32, b.y1 as f32, b.z1 as f32],
            faces,
            0xFFFFFF,
        );
    }
}
