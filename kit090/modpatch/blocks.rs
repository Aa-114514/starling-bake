// native_blocks（0.9.0 API 145）：注册微雕方块本体。
//
// BlockShapes 是 #[non_exhaustive]，不能写结构体字面量（E0639），
// 所以先 Default::default() 再改公开字段。
fn rustall_tiles_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;
    let mut shapes = mod_api::BlockShapes::default();
    shapes.properties = Vec::new();
    shapes.values = Default::default();
    shapes.default = Some(vec![[0.0, 0.0, 0.0, 16.0, 16.0, 16.0]]);

    let mut block = mod_api::Block::new("rustall_tiles:tiles", "minecraft:structure_void");
    block.item = true;
    block.collision_shapes = Some(shapes);
    blocks.push(block);
}
