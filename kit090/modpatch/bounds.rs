// native_block_entity_render_bounding_box: the sculpture can reach the block's edge; a block of
// margin keeps every face drawn while the player walks around it.
fn rustall_carve_bounds(
    block: &str,
    bounds: &mut [f32; 6],
) {
    if block != "rustall_carve:tiles" {
        return;
    }
    bounds[0] = -1.0;
    bounds[1] = -1.0;
    bounds[2] = -1.0;
    bounds[3] = 2.0;
    bounds[4] = 2.0;
    bounds[5] = 2.0;
}
