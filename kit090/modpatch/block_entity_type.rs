// block_entity_declarations 的 RETURN 注入。
//
// 引擎在装配内容时调用 crate::game::api_values::block_entity_declarations()，
// 结果进 BlockEntityTypes；type_for(方块) 查的就是它。
// 之前几版没生效，是因为 target 写错了模块路径（不是 modding::api_values）。
//
// 这里直接返回我们的类型，把 rustall_carve 的两个方块挂上去。
fn rustall_carve_entity_types()
-> Vec<horizon_mod_package::content::BlockEntityType> {
    vec![horizon_mod_package::content::BlockEntityType {
        id: "rustall_carve:tiles".to_string(),
        blocks: vec![
            "rustall_carve:tiles".to_string(),
            "rustall_carve:tiles_probe".to_string(),
        ],
    }]
}
