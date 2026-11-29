// native_block_entity（0.9.0 API 15）：探针方块拥有自己的方块实体。
fn rustall_tiles_entity(
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mut Option<horizon_core::nbt::Compound>,
) {
    let _ = state;
    if block.starts_with("rustall_tiles:p") {
        *entity = Some(horizon_core::nbt::Compound::default());
    }
}
