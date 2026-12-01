// native_blocks（0.9.0, API 145）：一排探针方块，每个用不同的注册手法，
// 名字直接写明用了什么方法，方便在创造栏里逐个试、反推哪种能出画面。
//
// 关键点：mod_api::Block 有 shapes / collision_shapes 字段，单位是「方块」（1.0 = 一整块），
// 由原版地形渲染器画，不需要方块实体、不需要 native_block_entity_submit。
// 之前 1.x 一直用 ENTITYBLOCK_ANIMATED + submit 这条路，实体没创建就全白。
fn rustall_carve_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;

    // 造一个带盒子的方块。boxes 用方块单位。
    let shaped = |id: &str, template: &str, boxes: Vec<[f64; 6]>| {
        let mut b = mod_api::Block::new(id, template);
        b.item = true;
        b.shapes = Some(mod_api::BlockShapes {
            properties: Vec::new(),
            values: std::collections::BTreeMap::new(),
            default: Some(boxes),
        });
        b
    };

    // 1) 纯石头模板 + 无 shapes：最小对照组，应该正常可见。
    {
        let mut b = mod_api::Block::new("rustall_carve:p1_stone", "minecraft:stone");
        b.item = true;
        blocks.push(b);
    }
    // 2) 石头模板 + 自定义 shapes（半砖，下半）。
    blocks.push(shaped("rustall_carve:p2_slab", "minecraft:stone",
        vec![[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]));
    // 3) 竖半砖（左半）。
    blocks.push(shaped("rustall_carve:p3_vslab", "minecraft:stone",
        vec![[0.0, 0.0, 0.0, 0.5, 1.0, 1.0]]));
    // 4) 1/8 方块（角落）。
    blocks.push(shaped("rustall_carve:p4_eighth", "minecraft:stone",
        vec![[0.0, 0.0, 0.0, 0.5, 0.5, 0.5]]));
    // 5) structure_void 模板 + shapes：验证「空模板 + 代码盒子」能不能画。
    blocks.push(shaped("rustall_carve:p5_void_shaped", "minecraft:structure_void",
        vec![[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]));
    // 6) structure_void + ENTITYBLOCK_ANIMATED（旧路线，对照组）。
    {
        let mut b = mod_api::Block::new("rustall_carve:p6_void_anim", "minecraft:structure_void");
        b.item = true;
        b.properties.render_shape = Some(mod_api::RenderShape::EntityblockAnimated);
        blocks.push(b);
    }
    // 7) glass 模板 + 全块 shapes：验证透明模板 + 代码盒子。
    blocks.push(shaped("rustall_carve:p7_glass_full", "minecraft:glass",
        vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]));
    // 8) 真正的微雕方块：structure_void + 全块 shapes（先保证可见，微格后续再说）。
    {
        let mut b = mod_api::Block::new("rustall_carve:tiles", "minecraft:structure_void");
        b.item = true;
        b.shapes = Some(mod_api::BlockShapes {
            properties: Vec::new(),
            values: std::collections::BTreeMap::new(),
            default: Some(vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]),
        });
        b.collision_shapes = Some(mod_api::BlockShapes {
            properties: Vec::new(),
            values: std::collections::BTreeMap::new(),
            default: Some(vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]),
        });
        blocks.push(b);
    }
}
