// native_blocks 的 HEAD 注入：注册 6 个探针方块。
//
// ⚠ helper 必须「恰好一个私有 fn」：结构体、常量全部内联进函数体。
//
//   template     决定碰撞、状态，以及渲染时能取到的模型
//   render_shape  Invisible 表示自己不画外观，交给 draw.rs 缩放着画
//   item = true  自动生成方块物品，进创造栏

fn rustall_carve_blocks(
    blocks: &mut mod_api::__private::DeclarationStage<'_, mod_api::Block>,
) {
    use mod_api::RenderShape;

    // (id, template, render_shape)
    let table: [(&str, &str, Option<RenderShape>); 6] = [
        ("carve_1_16",       "minecraft:stone",          Some(RenderShape::Invisible)),
        ("carve_8_16",       "minecraft:stone",          Some(RenderShape::Invisible)),
        ("carve_flag_solid", "minecraft:stone",          Some(RenderShape::Invisible)),
        ("carve_flag_model", "minecraft:stone",          Some(RenderShape::Model)),
        ("carve_flag_void",  "minecraft:structure_void", None),
        ("carve_plank",      "minecraft:oak_planks",     Some(RenderShape::Invisible)),
    ];

    for (id, template, shape) in table {
        let mut decl = mod_api::Block::new(id, template);
        decl.item = true;
        decl.render_shape = shape;
        let _ = blocks.register(decl);
    }
}
