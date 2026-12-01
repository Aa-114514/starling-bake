// native_block_entity_submit：方块实体自绘。
//
// 2.2.0 实测：block/stone 采到了真实纹理，tint 也生效（绿块、棕块出现），
// 但 native_draw_cube 出来的面半透明、尺寸不好控。
//
// 这一版换更可靠的路：用 native_draw_block 画「完整方块模型」，
// 再用 native_draw_scale 把它缩到 1/16。模型自带正确的 UV、光照、面剔除，
// 不依赖 atlas sprite 查找。
fn rustall_carve_submit(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mod_api::ModBlockEntity,
    draw: &mut crate::game::BlockEntityDraw,
) {
    let _ = (pos, state, entity);

    if block == "rustall_carve:tiles_probe" {
        // 不缩放：整块石头模型。能看见就说明 native_draw_block 这条路可用。
        let _ = game.native_draw_block(draw, "minecraft:stone", &[]);
        return;
    }

    if block == "rustall_carve:tiles" {
        // 1/16 小方块，放在左下前角。
        game.native_draw_push(draw);
        game.native_draw_scale(draw, [1.0 / 16.0, 1.0 / 16.0, 1.0 / 16.0]);
        let _ = game.native_draw_block(draw, "minecraft:stone", &[]);
        game.native_draw_pop(draw);

        // 8/16 半块，放在右上后角：translate 到 0.5，再缩到一半。
        game.native_draw_push(draw);
        game.native_draw_translate(draw, [0.5, 0.5, 0.5]);
        game.native_draw_scale(draw, [0.5, 0.5, 0.5]);
        let _ = game.native_draw_block(draw, "minecraft:stone", &[]);
        game.native_draw_pop(draw);
    }
}
