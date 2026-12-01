// block_entity_declarations 的 RETURN 注入。
//
// 决定性诊断：把 minecraft:stone 也挂到我们的实体类型上。
// 原版石头本来就能正常渲染，如果 submit 真的被调用，
// 每个石头方块上都会叠一层我们画的东西——一眼可见。
// 这样就不必再猜「实体有没有创建」。
fn rustall_carve_entity_types(
    declarations: Vec<horizon_mod_package::content::BlockEntityType>,
) -> Vec<horizon_mod_package::content::BlockEntityType> {
    let mut out = declarations;
    out.push(horizon_mod_package::content::BlockEntityType {
        id: "rustall_carve:tiles".to_string(),
        blocks: vec![
            "rustall_carve:tiles".to_string(),
            "rustall_carve:tiles_probe".to_string(),
            // 诊断探针：原版石头
            "minecraft:stone".to_string(),
        ],
    });
    out
}
