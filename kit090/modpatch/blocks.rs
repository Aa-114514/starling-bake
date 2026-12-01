// native_blocks（0.9.0, API 145）：探针方块第二轮。
//
// 1.8.0 实测结论：
//   p1~p4 看得见，但是「完整石头方块」——说明 shapes 只写碰撞表，不影响模型。
//        模型完全来自 template。
//   p5/p6 (structure_void 模板) 完全看不见——structure_void 本来就没有模型。
//   p7 (glass 模板) 看得见完整玻璃——同上。
//
// 所以想做出「半砖 / 1/8 方块」的外观，必须挑「模板本身就有那个形状」的方块，
// 再用 default_state 定住它的状态属性。
fn rustall_carve_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;

    let mut mk = |id: &str, template: &str,
                  state: &[(&str, &str)],
                  shape: Option<Vec<[f64; 6]>>| {
        let mut b = mod_api::Block::new(id, template);
        b.item = true;
        for (k, v) in state {
            b.default_state.insert((*k).to_string(), (*v).to_string());
        }
        if let Some(boxes) = shape {
            b.shapes = Some(mod_api::BlockShapes {
                properties: Vec::new(),
                values: std::collections::BTreeMap::new(),
                default: Some(boxes.clone()),
            });
            b.collision_shapes = Some(mod_api::BlockShapes {
                properties: Vec::new(),
                values: std::collections::BTreeMap::new(),
                default: Some(boxes),
            });
        }
        blocks.push(b);
    };

    // 模板自带形状，看外观能不能真的变。
    // snow：layers 1..8，1 层 = 1/8 高。
    mk("rustall_carve:s1_snow1", "minecraft:snow", &[("layers", "1")], None);
    mk("rustall_carve:s2_snow4", "minecraft:snow", &[("layers", "4")], None);
    // 木半砖：type=bottom 是下半砖。
    mk("rustall_carve:s3_slab", "minecraft:oak_slab", &[("type", "bottom")], None);
    // 台阶：也是半砖外观，但材质不同，方便区分。
    mk("rustall_carve:s4_stone_slab", "minecraft:stone_slab", &[("type", "bottom")], None);
    // 玻璃板：宽度只有 2/16 的竖板。
    mk("rustall_carve:s5_pane", "minecraft:glass_pane", &[], None);
    // 地毯：1/16 高。
    mk("rustall_carve:s6_carpet", "minecraft:white_carpet", &[], None);
    // 对照：整块石头（1.8.0 里 p1 的效果）。
    mk("rustall_carve:s7_stone", "minecraft:stone", &[], None);
    // 微雕本体：先用石头模板保证可见，之后再换成自绘。
    mk("rustall_carve:tiles", "minecraft:stone", &[], None);
}
