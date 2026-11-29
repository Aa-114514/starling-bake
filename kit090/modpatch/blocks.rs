// native_blocks（0.9.0 API 145）：注册微雕方块。
//
// template = structure_void：本体没有模型，不画多余的东西。
// properties.render_shape = ENTITYBLOCK_ANIMATED：走方块实体渲染通道，
//   native_block_entity_submit 才会被调用。
//
// 注意：properties.shape 只在内容文件（JSON）里有，mod_api::BlockProperties
// 没有这个字段（E0609）；碰撞后面走 data/rustall_carve/.../block.json 那条路。
fn rustall_carve_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;
    let mut block = mod_api::Block::new("rustall_carve:tiles", "minecraft:structure_void");
    block.item = true;
    block.properties.render_shape = Some(mod_api::RenderShape::EntityblockAnimated);
    blocks.push(block);
}
