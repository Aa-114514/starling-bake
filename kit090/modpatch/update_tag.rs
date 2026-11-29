// native_block_entity_update_tag: a client's copy of the block entity gets the cells the
// server holds, so a joined player draws the same sculpture. The server also sends the tag
// whenever the block changes, which is what an edit on the authority produces.
fn rustall_tiles_update_tag(
    pos: [i32; 3],
    entity: &mod_api::ModBlockEntity,
    tag: &mut Option<horizon_core::nbt::Compound>,
) {
    let _ = (pos, entity);
    let cells_key = horizon_core::nbt::JavaString::from("cells");
    let revision_key = horizon_core::nbt::JavaString::from("revision");
    let mut out = horizon_core::nbt::Compound::default();
    if let Some(cells) = entity.nbt.get(&cells_key) {
        out.insert(cells_key, cells.clone());
    }
    match entity.nbt.get(&revision_key) {
        Some(revision) => {
            out.insert(revision_key, revision.clone());
        }
        None => {
            out.insert(revision_key, horizon_core::nbt::Tag::Long(1));
        }
    }
    *tag = Some(out);
}
