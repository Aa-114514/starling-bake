fn rustall_tiles_block_entity_type(
    mut declarations: Vec<horizon_mod_package::content::BlockEntityType>,
) -> Vec<horizon_mod_package::content::BlockEntityType> {
    if !declarations.iter().any(|kind| kind.id == "rustall_tiles:tiles") {
        declarations.push(horizon_mod_package::content::BlockEntityType {
            id: "rustall_tiles:tiles".into(),
            blocks: vec!["rustall_tiles:tiles".into()],
        });
    }
    declarations
}
