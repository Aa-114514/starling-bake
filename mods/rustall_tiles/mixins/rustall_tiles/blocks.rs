// native_blocks（API 145）：在代码里声明微雕方块本体。
// 约束：helper 只能有恰好一个私有函数。
fn rustall_tiles_blocks(blocks: &mut Vec<horizon_mods::content::Block>) {
    blocks.push(horizon_mods::content::Block {
        id: "rustall_tiles:tiles".into(),
        template: "minecraft:stone".into(),
        item: true,
        ..Default::default()
    });
}
