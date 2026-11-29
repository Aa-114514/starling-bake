fn rustall_carve_click(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    button: usize,
) {
    use crate::game::rustall_carve_runtime as rt;
    if mod_id != rt::ID { return; }
    match button {
        0 => {
            let drag = rt::drag_box(game.native_setting(rt::ID, rt::SHAPE_SETTING).as_deref());
            game.native_set_setting(rt::ID, rt::SHAPE_SETTING, if drag { "pixel" } else { "drag_box" });
        }
        1 => {
            let grid = rt::grid(game.native_setting(rt::ID, rt::GRID_SETTING).as_deref());
            let next = rt::next_grid(grid).to_string();
            game.native_set_setting(rt::ID, rt::GRID_SETTING, &next);
        }
        _ => {}
    }
}
