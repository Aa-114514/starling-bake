// native_block_entity_submit（0.9.0 API 71）—— 诊断版。
//
// 现在的现象：方块有轮廓、但什么都不画。两种可能：
//   A. submit 根本没被调用
//   B. submit 被调用了，但 sprite 查找失败 / 绘制无效
//
// 所以这里放两个「一定能分辨」的探针：
//   探针 1：native_draw_block("minecraft:stone")
//           它走 pack 的模型表，不查 atlas.sprites —— 只要 submit 被调用，
//           就一定会出现一个石头立方体。
//   探针 2：CubeFace::new("horizon/white")
//           horizon/white 是 atlas 里一定存在的 key（hud.rs:1159 硬编码插入）。
//           如果画出一个白方块，说明 sprite 查找本身没问题，
//           那 "block/stone" 这种 key 就是错的。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mod_api::ModBlockEntity,
    draw: &mut crate::game::BlockEntityDraw,
) {
    let _ = (pos, state, entity);
    if block != "rustall_tiles:tiles" {
        return;
    }
    use crate::game::native_block_entity_draw::CubeFace;
    use crate::game::rustall_tiles as rt;

    game.native_draw_set_light(draw, (15u32 << 4) | ((15u32 << 4) << 8));

    // ── 探针 1：用方块模型画石头（不经过 atlas.sprites）──
    // 放在方块下半部，尺寸靠模型自身。
    let _ = game.native_draw_block(draw, "minecraft:stone", &[]);

    // ── 探针 2：用一定存在的 atlas key 画一个白色小方块 ──
    {
        const WHITE: &str = "horizon/white";
        let faces: [Option<CubeFace<'_>>; 6] = [
            Some(CubeFace::new(WHITE)),
            Some(CubeFace::new(WHITE)),
            Some(CubeFace::new(WHITE)),
            Some(CubeFace::new(WHITE)),
            Some(CubeFace::new(WHITE)),
            Some(CubeFace::new(WHITE)),
        ];
        let _ = game.native_draw_cube(draw, [0.10, 0.10, 0.10], [0.40, 0.40, 0.40], faces, 0xFFFFFF);
    }

    // ── 探针 3：原来那套盒分解，用候选 key 逐个试 ──
    const CANDIDATES: [&str; 4] = ["block/stone", "stone", "minecraft:block/stone", "horizon/white"];
    let grid = rt::demo_grid();
    for (i, key) in CANDIDATES.iter().enumerate() {
        // 每个候选画一个小方块，沿 x 排开
        let x0 = 0.55 + i as f32 * 0.10;
        if x0 + 0.08 > 1.0 {
            continue;
        }
        let mut faces: [Option<CubeFace<'_>>; 6] = [None, None, None, None, None, None];
        for slot in faces.iter_mut() {
            *slot = Some(CubeFace::new(key));
        }
        let _ = game.native_draw_cube(
            draw,
            [x0, 0.55, 0.10],
            [x0 + 0.08, 0.63, 0.18],
            faces,
            0xFFFFFF,
        );
    }
    let _ = grid;
}
