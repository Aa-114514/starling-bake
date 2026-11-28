// native_block_entity（API 15）：微雕方块有自己的方块实体。
fn rustall_tiles_entity(block: &str, entity: &mut Option<(String, horizon_world::nbt::Compound)>) {
    if block == "rustall_tiles:tiles" {
        *entity = Some(("rustall_tiles:tiles".to_string(), horizon_world::nbt::Compound::default()));
    }
}
