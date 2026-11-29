// native_blocks（0.9.0 API 145）：注册微雕方块。
//
// 三个要点：
//   1. template = structure_void：本体没有模型，不画多余的东西
//   2. properties.render_shape = ENTITYBLOCK_ANIMATED：走方块实体渲染通道，
//      native_block_entity_submit 才会被调用
//   3. properties.shape：满格盒子（sixteenths），给方块轮廓、碰撞与支撑。
//      这是 content.rs:94 那条「Starling: the block's own shape」，
//      也就是台阶/顶层雪那套形状机制的通用版。
fn rustall_tiles_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;
    let mut block = mod_api::Block::new("rustall_tiles:tiles", "minecraft:structure_void");
    block.item = true;
    block.properties.render_shape = Some(mod_api::RenderShape::EntityblockAnimated);
    block.properties.shape = Some(vec![[0.0, 0.0, 0.0, 16.0, 16.0, 16.0]]);
    blocks.push(block);
}
