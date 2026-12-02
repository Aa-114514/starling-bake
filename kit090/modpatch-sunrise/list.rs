// native_mods：在「选项 > 模组」里登记 RUSTALL微雕 一行。
fn rustall_carve_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    mods.push(crate::game::native_hooks::NativeMod {
        id: "rustall_carve".into(),
        title: "RUSTALL微雕 3.5.0".to_string(),
        description: "微雕方块（世界几何通路验证版）".into(),
        keys: Vec::new(),
    });
}
