fn rustall_carve_use(
    game: &mut crate::game::Game<'_>,
) -> core::ops::ControlFlow<Result<Option<Hand>>> {
    match game.rustall_carve_use() {
        Some(hand) => core::ops::ControlFlow::Break(Ok(hand)),
        None => core::ops::ControlFlow::Continue(()),
    }
}
