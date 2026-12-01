// native_blocks（0.9.0）：形状探针已全部验证通过。
//
// 1.9.0 实测结论（用户截图确认）：
//   s1_snow1  = 真的 1/8 薄层
//   s2_snow4  = 真的 4/8
//   s3/s4 slab = 真半砖
//   s5_pane   = 真竖板
//   s6_carpet = 真 1/16
// => default_state 能把模板状态定住，形状完全可控。
//
// 所以微雕的可行做法：不做"一个方块里塞 4096 格"，而是
// 用不同高度的模板拼出形状；下一步再叠加可破坏/可放置的交互。
fn rustall_carve_blocks(
    context: &mod_api::RegistrationContext,
    blocks: &mut Vec<mod_api::Block>,
) {
    let _ = context;

    let mut mk = |id: &str, template: &str, state: &[(&str, &str)]| {
        let mut b = mod_api::Block::new(id, template);
        b.item = true;
        for (k, v) in state {
            b.default_state.insert((*k).to_string(), (*v).to_string());
        }
        blocks.push(b);
    };

    // 微雕可用高度档位：1/8 .. 8/8，用雪层实现。
    for layer in 1..=8u8 {
        let id = format!("rustall_carve:h{layer}");
        let value = layer.to_string();
        mk(&id, "minecraft:snow", &[("layers", value.as_str())]);
    }
    // 竖立薄板：玻璃板 + 铁栏杆，做竖向分隔。
    mk("rustall_carve:v_pane", "minecraft:glass_pane", &[]);
    mk("rustall_carve:v_bars", "minecraft:iron_bars", &[]);
    // 半砖两种。
    mk("rustall_carve:slab_bottom", "minecraft:stone_slab", &[("type", "bottom")]);
    mk("rustall_carve:slab_top", "minecraft:stone_slab", &[("type", "top")]);
    // 1/16 薄片。
    mk("rustall_carve:film", "minecraft:white_carpet", &[]);
    // 整块基准。
    mk("rustall_carve:full", "minecraft:stone", &[]);

    // 用户思路的落点：石头模板保证碰撞箱与描框，ENTITYBLOCK_ANIMATED 让
    // native_block_entity_submit 接管绘制。
    //   tiles_probe -> 画整块红（证明 submit 被调用）
    //   tiles       -> 画 1/16 小方块
    for (id, anim) in [
        ("rustall_carve:tiles_probe", true),
        ("rustall_carve:tiles", true),
    ] {
        let mut b = mod_api::Block::new(id, "minecraft:stone");
        b.item = true;
        if anim {
            b.properties.render_shape = Some(mod_api::RenderShape::EntityblockAnimated);
        }
        blocks.push(b);
    }
}
