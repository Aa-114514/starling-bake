// native_blocks（API 145）：注册微雕方块本体。
//
// 模板用 minecraft:structure_void —— 原版里真正「没有模型」的方块，
// 它自己什么都不画，所以可见内容只有我们 decompose 出来的盒子。
// 代价是它也没有碰撞，所以用 collision_shapes 补一个完整的 1 格立方体：
// 站得住、挖得掉，但看不见它本身。
fn rustall_tiles_blocks(blocks: &mut Vec<horizon_mods::content::Block>) {
    blocks.push(horizon_mods::content::Block {
        id: "rustall_tiles:tiles".into(),
        template: "minecraft:structure_void".into(),
        item: true,
        collision_shapes: Some(horizon_mods::content::BlockShapes {
            property: String::new(),
            properties: Vec::new(),
            values: Default::default(),
            default: Some(vec![[0.0, 0.0, 0.0, 16.0, 16.0, 16.0]]),
        }),
        ..Default::default()
    });
}
