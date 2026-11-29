// native_block_entity（0.9.0 API 15）：微雕方块拥有自己的方块实体。
fn rustall_tiles_entity(
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mut Option<horizon_core::nbt::Compound>,
) {
    let _ = state;
    if block != "rustall_tiles:tiles" {
        return;
    }
    use horizon_core::nbt::Tag;
    use crate::game::rustall_tiles as rt;

    // 新放置的微雕方块默认是一整块石头；工具随后按 LT 的选择区域添加/删除格子。
    let grid = rt::Grid::full();
    let mut nbt = horizon_core::nbt::Compound::default();
    nbt.insert("version".into(), Tag::Int(1));
    nbt.insert("resolution".into(), Tag::Int(rt::N));
    nbt.insert("revision".into(), Tag::Long(0));
    nbt.insert("material".into(), Tag::String("minecraft:stone".into()));
    nbt.insert("cells".into(), Tag::ByteArray(grid.to_bytes()));
    *entity = Some(nbt);
}
