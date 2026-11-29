fn rustall_carve_items(
    context: &mod_api::RegistrationContext,
    items: &mut Vec<mod_api::Item>,
) {
    let _ = context;
    items.push(mod_api::Item::new("rustall_carve:chisel", "minecraft:iron_pickaxe"));
    items.push(mod_api::Item::new("rustall_carve:hammer", "minecraft:iron_axe"));
}
