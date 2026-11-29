// native_block_entity_submit：从方块实体 NBT 读取真实微格并绘制贪心合并盒。
//
// ★ 单位：native_draw_cube 的两个角是「16 分之一格」（texel），跟方块模型元素一样。
//   传 [16,16,16] 才是 1 个方块；传 [1,1,1] 只有 1/16 方块。
//   之前写 v/16 把整个方块缩成了 1 格，看起来就像「角落里一小块」。
fn rustall_tiles_submit(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mod_api::ModBlockEntity,
    draw: &mut crate::game::BlockEntityDraw,
) {
    use crate::game::native_block_entity_draw::CubeFace;
    use crate::game::rustall_tiles as rt;
    use horizon_core::nbt::Tag;

    let _ = (pos, state);
    let named = block == "rustall_tiles:tiles" || entity.id() == "rustall_tiles:tiles";

    game.native_draw_set_light(draw, (15u32 << 4) | ((15u32 << 4) << 8));

    if !named {
        return;
    }

    let cells_key = horizon_core::nbt::JavaString::from("cells");
    let material_key = horizon_core::nbt::JavaString::from("material");
    let (grid, initialised) = match entity.nbt.get(&cells_key) {
        Some(Tag::ByteArray(bytes)) => match rt::Grid::from_bytes(bytes) {
            Some(grid) => (grid, true),
            None => (rt::Grid::full(), false),
        },
        _ => (rt::Grid::full(), false),
    };

    // 探针：submit 被调用但 NBT 没初始化时，在方块中心画一个红色小方块。
    // 看到红块 = 实体渲染通了、只是 NBT 没写进去；什么都看不到 = submit 压根没被调用。
    if !initialised {
        const RED: &str = "horizon/white";
        let faces: [Option<CubeFace<'_>>; 6] = [
            Some(CubeFace::new(RED)),
            Some(CubeFace::new(RED)),
            Some(CubeFace::new(RED)),
            Some(CubeFace::new(RED)),
            Some(CubeFace::new(RED)),
            Some(CubeFace::new(RED)),
        ];
        let _ = game.native_draw_cube(draw, [6.0, 6.0, 6.0], [10.0, 10.0, 10.0], faces, 0xFF0000);
        return;
    }

    // 材质：NBT 里存的是 "minecraft:stone" 这类方块 id；atlas key 是 "block/stone"。
    let sprite: &str = match entity.nbt.get(&material_key) {
        Some(Tag::String(_)) => "block/stone",
        _ => "block/stone",
    };

    for b in rt::decompose(&grid) {
        let mut faces: [Option<CubeFace<'_>>; 6] = [None, None, None, None, None, None];
        for (dir, face) in faces.iter_mut().enumerate() {
            if rt::exposed(&grid, &b, dir) {
                *face = Some(CubeFace::new(sprite));
            }
        }
        if faces.iter().all(Option::is_none) {
            continue;
        }
        // 格坐标直接就是 texel，不再除以 N。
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
