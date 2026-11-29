// native_blocks（0.9.0 API 145）：注册微雕方块本体。
//
// 用 minecraft:structure_void —— 原版里真正「没有模型」的方块，自己不画任何东西，
// 所以可见内容只有 submit 钩子 decompose 出来的盒子。
//
// 注意：BlockShapes 是 #[non_exhaustive] 且没有 Default（E0639/E0599），
// 这一版先不设 collision_shapes，让链路先通；碰撞随后单独补。
fn rustall_tiles_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;
    let mut block = mod_api::Block::new("rustall_tiles:tiles", "minecraft:structure_void");
    block.item = true;
    blocks.push(block);
}
