// native_blocks（0.9.0 API 145）：注册微雕方块本体。
//
// 关键：render_shape 在 BlockProperties 里，不在 Block 上，且必须是
// EntityblockAnimated —— 只有走「方块实体渲染」通道时，
// native_block_entity_submit 才会被调用；不设时默认 Model，
// 而 structure_void 没有模型，于是什么都不画。
fn rustall_tiles_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;
    let mut block = mod_api::Block::new("rustall_tiles:tiles", "minecraft:structure_void");
    block.item = true;
    block.properties.render_shape = Some(mod_api::RenderShape::EntityblockAnimated);
    blocks.push(block);
}
