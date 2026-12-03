// native_blocks 的 HEAD 注入：注册 6 个探针方块。
//
// 和 native_submit_custom_geometry 同一套注入机制，不需要 mod_api::Mod trait，
// 也不需要 install_parts。
//
// 每个方块：
//   template 决定碰撞与状态、以及渲染时能取到哪个模型
//   render_shape = Invisible：自己不画外观，交给 draw.rs 缩放着画
//   item = true：自动生成方块物品，进创造栏

fn rustall_carve_blocks(
    blocks: &mut mod_api::__private::DeclarationStage<'_, mod_api::Block>,
) {
    use mod_api::RenderShape;

    struct P(&'static str, &'static str, Option<RenderShape>);

    let table = [
        P("carve_1_16",       "minecraft:stone",         Some(RenderShape::Invisible)),
        P("carve_8_16",       "minecraft:stone",         Some(RenderShape::Invisible)),
        P("carve_flag_solid", "minecraft:stone",         Some(RenderShape::Invisible)),
        P("carve_flag_model", "minecraft:stone",         Some(RenderShape::Model)),
        P("carve_flag_void",  "minecraft:structure_void", None),
        P("carve_plank",      "minecraft:oak_planks",    Some(RenderShape::Invisible)),
    ];

    for (id, template, shape) in table {
        let mut decl = mod_api::Block::new(id, template);
        decl.item = true;
        decl.render_shape = shape;
        let _ = blocks.register(decl);
    }
}
