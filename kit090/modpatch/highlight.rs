// native_block_highlight: refresh the two-point ghost every frame the crosshair rests on a
// micro-tile block with a micro-tile tool in hand. Never cancels the default outline.
fn rustall_carve_highlight(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    state: horizon_world::registry::BlockStateId,
) {
    use crate::game::rustall_carve_runtime as rt;

    let ours = game
        .pack
        .assets
        .registry
        .state(state)
        .is_some_and(|block| block.name == "rustall_carve:tiles");
    if !ours {
        return;
    }
    let Some(add) = game.rustall_carve_tool_held() else {
        rt::set_preview(None);
        return;
    };
    let Some(hit) = game.pick() else {
        rt::set_preview(None);
        return;
    };
    if hit.pos != pos {
        rt::set_preview(None);
        return;
    }
    let drag = rt::drag_box(game.native_setting(rt::ID, rt::SHAPE_SETTING).as_deref());
    let player = game.rustall_carve_player_id();
    rt::set_preview(Some(rt::Preview {
        pos,
        hover: game.rustall_carve_cell_at(hit, add),
        first: rt::first(player).map(|selection| selection.cell),
        add,
        drag,
    }));
}
