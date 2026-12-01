// native_block_entity（GameLevel）：新放置方块实体的初始 NBT。
//
// 关键：这个钩子必须把 entity 设成 Some(Compound)，否则实体不创建，
// native_block_entity_submit 永远不会被调用——2.0.0~2.3.0 全空的根因就是漏了它。
// 1.4.0 有这一条，所以那时能看到东西。
fn rustall_carve_entity(
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mut Option<horizon_core::nbt::Compound>,
) {
    let _ = state;
    if block != "rustall_carve:tiles" && block != "rustall_carve:tiles_probe" {
        return;
    }
    let mut nbt = horizon_core::nbt::Compound::default();
    // 4096 格全开 = 一整块，占 512 字节。
    nbt.insert(
        "cells".into(),
        horizon_core::nbt::Tag::ByteArray(vec![0xFFu8; 512]),
    );
    nbt.insert("revision".into(), horizon_core::nbt::Tag::Long(0));
    *entity = Some(nbt);
}
