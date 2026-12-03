// native_blocks 的 HEAD 注入：注册 6 个探针方块。
//
// 全部约束都来自实测报错：
//   * helper 只能一个私有 fn
//   * 参数名/类型与 binding 逐字一致
//   * render_shape 在 BlockProperties 上：decl.properties.render_shape
//   * DeclarationStage = dyn FnMut(&mut DeclarationSink<'_, D>) -> bool
//     （owned_namespaces.rs:182），所以调用形如 blocks(&mut |sink| {...})

fn rustall_carve_blocks(
    blocks: &mut mod_api::__private::DeclarationStage<'_, mod_api::Block>,
) {
    use mod_api::RenderShape;

    let table: [(&str, &str, Option<RenderShape>); 6] = [
        ("carve_1_16",       "minecraft:stone",          Some(RenderShape::Invisible)),
        ("carve_8_16",       "minecraft:stone",          Some(RenderShape::Invisible)),
        ("carve_flag_solid", "minecraft:stone",          Some(RenderShape::Invisible)),
        ("carve_flag_model", "minecraft:stone",          Some(RenderShape::Model)),
        ("carve_flag_void",  "minecraft:structure_void", None),
        ("carve_plank",      "minecraft:oak_planks",     Some(RenderShape::Invisible)),
    ];

    let mut decls: Vec<mod_api::Block> = Vec::new();
    for (id, template, shape) in table {
        let mut decl = mod_api::Block::new(id, template);
        decl.item = true;
        decl.properties.render_shape = shape;
        decls.push(decl);
    }

    blocks(&mut |sink| {
        for d in decls {
            let _ = sink(d);
        }
        true
    });
}
