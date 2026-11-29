fn rustall_tiles_items(
    context: &mod_api::RegistrationContext,
    items: &mut Vec<mod_api::Item>,
) {
    let _ = context;
    items.push(mod_api::Item::new("rustall_tiles:chisel", "minecraft:iron_pickaxe"));
    items.push(mod_api::Item::new("rustall_tiles:hammer", "minecraft:iron_axe"));
}
