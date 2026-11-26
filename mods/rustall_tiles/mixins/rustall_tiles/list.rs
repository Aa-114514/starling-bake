// native_hooks::Game::native_mods（钩点）：在「选项 > 模组」里登记 RUSTALL微雕 这一行。
// 约束：helper 文件里只能有「恰好一个私有函数」，所以不要放 const / use / 多个 fn。
fn rustall_tiles_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    mods.push(crate::game::native_hooks::NativeMod {
        id: "rustall_tiles".into(),
        title: "RUSTALL微雕 1.0.0".to_string(),
        description: "把原版方块凿成最多 4096 个小方块的微雕建筑系统。".into(),
        keys: Vec::new(),
    });
}
