// native_block_entity_submit：从方块实体 NBT 读取真实微格并绘制贪心合并盒。
//
// 单位：native_draw_cube 的 from/to 是 texel（16 分之一格），格坐标直接用。
//
// 本轮加「绘制通路探针」：
//   在方块底部 y=0..3 画一条红色薄板（用 horizon/white，atlas 里必定存在的 key）。
//   看到红板 = 绘制通路正常，问题只在 sprite key；
//   连红板都没有 = native_draw_cube 整个不产出几何。
fn rustall_carve_submit(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mod_api::ModBlockEntity,
    draw: &mut crate::game::BlockEntityDraw,
) {
    use crate::game::native_block_entity_draw::CubeFace;
    use crate::game::rustall_carve as rt;
    use horizon_core::nbt::{JavaString, Tag};

    let _ = (pos, state);
    if block != "rustall_carve:tiles" && entity.id() != "rustall_carve:tiles" {
        return;
    }

    game.native_draw_set_light(draw, (15u32 << 4) | ((15u32 << 4) << 8));

    // 探针 A：整块石头模型（走 pack 的烘焙模型表，不查 atlas.sprites）。
    let _ = game.native_draw_block(draw, "minecraft:stone", &[]);

    // 探针 B：底部红色薄板。horizon/white 是 HudAtlas 硬编码插入的 key，必定存在。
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
        let _ = game.native_draw_cube(draw, [0.0, 0.0, 0.0], [16.0, 3.0, 16.0], faces, 0xFF0000);
    }

    let cells_key = JavaString::from("cells");
    let grid = match entity.nbt.get(&cells_key) {
        Some(Tag::ByteArray(bytes)) => rt::Grid::from_bytes(bytes).unwrap_or_else(rt::Grid::full),
        _ => rt::Grid::full(),
    };

    const SPRITE: &str = "block/stone";
    for b in rt::decompose(&grid) {
        let mut faces: [Option<CubeFace<'_>>; 6] = [None, None, None, None, None, None];
        for (dir, face) in faces.iter_mut().enumerate() {
            if rt::exposed(&grid, &b, dir) {
                *face = Some(CubeFace::new(SPRITE));
            }
        }
        if faces.iter().all(Option::is_none) {
            continue;
        }
        let f = |v: i32| v as f32;
        let _ = game.native_draw_cube(
            draw,
            [f(b.x0), f(b.y0), f(b.z0)],
            [f(b.x1), f(b.y1), f(b.z1)],
            faces,
            0xFFFFFF,
        );
    }
}
