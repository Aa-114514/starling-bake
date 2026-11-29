// native_blocks（0.9.0 API 145）：注册一组探针方块。
//
// 一次构建把所有可疑组合都编进去，进游戏逐个 /give 就能知道哪种声明有效，
// 不用一回合只试一种。
//
// 判定目标：pointer 盯着有轮廓但画不出东西 —— 说明 submit 没被调用。
// 三种可能：
//   A. render_shape 没生效（还是 Model）
//   B. template 用了结构空位，本体无模型
//   C. 方块实体类型没绑上，钩子不被派发
fn rustall_tiles_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;

    // P1：现方案 —— structure_void + EntityblockAnimated
    let mut p1 = mod_api::Block::new("rustall_tiles:p1", "minecraft:structure_void");
    p1.item = true;
    p1.properties.render_shape = Some(mod_api::RenderShape::EntityblockAnimated);
    blocks.push(p1);

    // P2：换玻璃（有模型），看是不是模板的问题
    let mut p2 = mod_api::Block::new("rustall_tiles:p2", "minecraft:glass");
    p2.item = true;
    p2.properties.render_shape = Some(mod_api::RenderShape::EntityblockAnimated);
    blocks.push(p2);

    // P3：换成真正意义上的「隐形但有模型」：barrier 在 Horizon 里通常渲染成无
    let mut p3 = mod_api::Block::new("rustall_tiles:p3", "minecraft:barrier");
    p3.item = true;
    p3.properties.render_shape = Some(mod_api::RenderShape::EntityblockAnimated);
    blocks.push(p3);

    // P4：不设 render_shape（默认 Model），验证「不调 submit」这个假设
    let mut p4 = mod_api::Block::new("rustall_tiles:p4", "minecraft:stone");
    p4.item = true;
    blocks.push(p4);

    // P5：Invisible 显式声明，看是否走另一条路
    let mut p5 = mod_api::Block::new("rustall_tiles:p5", "minecraft:structure_void");
    p5.item = true;
    p5.properties.render_shape = Some(mod_api::RenderShape::Invisible);
    blocks.push(p5);
}
