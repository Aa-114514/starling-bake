// native_mods（0.9.0）：在「选项 > 模组」里登记 RUSTALL微雕 这一行。
fn rustall_carve_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    mods.push(crate::game::native_hooks::NativeMod {
        id: "rustall_carve".into(),
        title: "RUSTALL微雕 1.7.0".to_string(),
        description: "把原版方块凿成最多 4096 个小方块的微雕建筑系统。凿子左键起点、右键落料，小锤反之。".into(),
        keys: Vec::new(),
    });
}
