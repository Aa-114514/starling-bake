// native_items（0.9.0）：凿子/小锤，外加一个必定成功的对照物品。
fn rustall_carve_items(
    context: &mod_api::RegistrationContext,
    items: &mut Vec<mod_api::Item>,
) {
    let _ = context;
    // 对照组：模板用 stick（必定在物品表里）。
    items.push(mod_api::Item::new("rustall_carve:p0_stick", "minecraft:stick"));
    items.push(mod_api::Item::new("rustall_carve:chisel", "minecraft:iron_pickaxe"));
    items.push(mod_api::Item::new("rustall_carve:hammer", "minecraft:iron_axe"));
}
