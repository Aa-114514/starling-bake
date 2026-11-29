// native_blocks（0.9.0 API 145）：注册微雕方块本体。
//
// 两件事必须同时成立，否则 submit 钩子不会被调用：
//   1. render_shape = EntityblockAnimated —— 走「方块实体渲染」通道
//   2. template = structure_void —— 本体没有模型，不画多余的东西
// 只设 structure_void 而不设 render_shape 时，render_shape 默认 Model，
// 而 structure_void 没有模型 → 什么都不画，submit 根本不被调用。
fn rustall_tiles_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;
    let mut block = mod_api::Block::new("rustall_tiles:tiles", "minecraft:structure_void");
    block.item = true;
    block.render_shape = Some(mod_api::RenderShape::EntityblockAnimated);
    blocks.push(block);
}
