// native_block_entity_submit（API 71）：先画一个 1/16 的小立方体，验证逐格几何可行。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    block: &str,
    draw: &mut crate::game::native_block_entity_draw::BlockEntityDraw,
) {
    if block != "rustall_tiles:tiles" {
        return;
    }
    draw.push();
    draw.scale([0.0625, 0.0625, 0.0625]);
    let _ = game.native_draw_block(draw, "minecraft:stone", &[]);
    draw.pop();
}
