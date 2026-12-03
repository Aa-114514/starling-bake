// native_blocks 的 HEAD 注入：注册 6 个探针方块。
//
// 约束全部来自实测报错：
//   * helper 只能有一个私有 fn
//   * 参数名/类型必须与 horizon-mixin.toml 的 bindings 逐字一致
//   * render_shape 在 BlockProperties 上：decl.properties.render_shape
//   * 第二个参数是 DeclarationStage（owned_namespaces.rs:182）：
//       dyn FnMut(&mut DeclarationSink<'_, D>) -> bool
//     DeclarationSink 收 Answered<D>，mod_id 由 dispatch 填，这里只管提交 Block。
//     Answered 的字段是 pub，直接结构体字面量构造并给出本模组 id。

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

    // Answered 的字段是 pub；mod_id 显式给成本模组 id。
    blocks(&mut |sink| {
        for d in decls {
            let _ = sink(mod_api::Answered { answer: d, mod_id: "rustall_carve" });
        }
        true
    });
}
