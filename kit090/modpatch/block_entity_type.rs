// block_entity_declarations 的 RETURN 注入。
//
// RETURN 钩子必须接收原返回值：bindings 里 $value 绑到 declarations。
// 1.4.0 就是这么写的，这次漏了参数所以报 E_INVALID_BINDING。
//
// 把我们的实体类型并进原列表，type_for(方块) 才有值，
// 放置时才会创建方块实体，native_block_entity_submit 才会被调用。
fn rustall_carve_entity_types(
    declarations: Vec<horizon_mod_package::content::BlockEntityType>,
) -> Vec<horizon_mod_package::content::BlockEntityType> {
    let mut out = declarations;
    out.push(horizon_mod_package::content::BlockEntityType {
        id: "rustall_carve:tiles".to_string(),
        blocks: vec![
            "rustall_carve:tiles".to_string(),
            "rustall_carve:tiles_probe".to_string(),
        ],
    });
    out
}
