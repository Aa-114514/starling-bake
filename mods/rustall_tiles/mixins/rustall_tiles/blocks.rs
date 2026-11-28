// native_blocks（API 145）：注册微雕方块。
// 模板用 minecraft:barrier —— 原版里「隐形但实心」的方块：
// 自身不画任何模型，碰撞却完整。微雕的几何全部由我们自己画。
fn rustall_tiles_blocks(blocks: &mut Vec<horizon_mods::content::Block>) {
    blocks.push(horizon_mods::content::Block {
        id: "rustall_tiles:tiles".into(),
        template: "minecraft:barrier".into(),
        item: true,
        ..Default::default()
    });
}
