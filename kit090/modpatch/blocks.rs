// native_blocks（0.9.0 API 145）：注册微雕方块本体。
fn rustall_tiles_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;
    let mut block = mod_api::Block::new("rustall_tiles:tiles", "minecraft:structure_void");
    block.item = true;
    block.collision_shapes = Some(mod_api::BlockShapes {
        property: String::new(),
        properties: Vec::new(),
        values: Default::default(),
        default: Some(vec![[0.0, 0.0, 0.0, 16.0, 16.0, 16.0]]),
    });
    blocks.push(block);
}
