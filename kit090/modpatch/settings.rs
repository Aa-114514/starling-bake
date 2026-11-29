fn rustall_tiles_page(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    buttons: &mut Vec<String>,
) {
    use crate::game::rustall_tiles_runtime as rt;
    if mod_id != rt::ID { return; }
    let grid = rt::grid(game.native_setting(rt::ID, rt::GRID_SETTING).as_deref());
    let shape = if rt::drag_box(game.native_setting(rt::ID, rt::SHAPE_SETTING).as_deref()) {
        "拖拽盒（左键第一点，右键第二点）"
    } else {
        "单像素"
    };
    buttons.push(format!("形状：{shape}"));
    buttons.push(format!("网格：{grid}×{grid}×{grid}"));
    buttons.push("凿子添加；小锤删除；中键拾取材质（下一阶段）".into());
}
