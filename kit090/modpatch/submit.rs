// native_block_entity_submit：方块实体自绘。
//
// 诊断版：对 minecraft:stone 也画，这样放一个普通石头就能验证 submit 是否被调用。
// 单位是 texel，16 = 一整块。
fn rustall_carve_submit(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mod_api::ModBlockEntity,
    draw: &mut crate::game::BlockEntityDraw,
) {
    let _ = (pos, state, entity);

    let white = || Some(crate::game::native_block_entity_draw::CubeFace::new("block/stone"));

    // 原版石头：叠一个整块立方体。石头自己也会渲染，两者会重叠，
    // 但只要看到额外的一层（或颜色变深），就证明 submit 被调用。
    if block == "minecraft:stone" {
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

    if block == "rustall_carve:tiles_probe" {
        let _ = game.native_draw_block(draw, "minecraft:stone", &[]);
        return;
    }

    if block == "rustall_carve:tiles" {
        // 1/16 小方块
        game.native_draw_push(draw);
        game.native_draw_scale(draw, [1.0 / 16.0, 1.0 / 16.0, 1.0 / 16.0]);
        let _ = game.native_draw_block(draw, "minecraft:stone", &[]);
        game.native_draw_pop(draw);
        // 8/16 半块
        game.native_draw_push(draw);
        game.native_draw_translate(draw, [0.5, 0.5, 0.5]);
        game.native_draw_scale(draw, [0.5, 0.5, 0.5]);
        let _ = game.native_draw_block(draw, "minecraft:stone", &[]);
        game.native_draw_pop(draw);
    }
}
