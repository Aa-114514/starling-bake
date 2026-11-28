// native_blocks（0.9.0 API 145）：注册微雕方块本体。
//
// 模板用 minecraft:structure_void —— 原版里真正「没有模型」的方块，
// 它自己什么都不画，所以可见内容只有我们 decompose 出来的盒子。
// 代价是它也没有碰撞，所以用 collision_shapes 补一个完整的 1 格立方体。
fn rustall_tiles_blocks(
    _context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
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
