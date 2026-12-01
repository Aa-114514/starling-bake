// native_block_entity（GameLevel）：方块实体的初始 NBT。
//
// 必须把 entity 设成 Some(...)，否则实体不创建、submit 不会被调用。
// 诊断期把 minecraft:stone 也算进来：石头本身就有模型，
// 如果 submit 被调用，石头上会叠出我们画的东西。
fn rustall_carve_entity(
    block: &str,
    state: horizon_world::registry::BlockStateId,
    entity: &mut Option<horizon_core::nbt::Compound>,
) {
    let _ = state;
    if block != "rustall_carve:tiles"
        && block != "rustall_carve:tiles_probe"
        && block != "minecraft:stone"
    {
        return;
    }
    let mut nbt = horizon_core::nbt::Compound::default();
    nbt.insert(
        "cells".into(),
        horizon_core::nbt::Tag::ByteArray(vec![0xFFu8; 512]),
    );
    nbt.insert("revision".into(), horizon_core::nbt::Tag::Long(0));
    *entity = Some(nbt);
}
