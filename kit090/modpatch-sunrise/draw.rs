// native_submit_custom_geometry 的 HEAD 注入 —— 用真实方块模型渲染微缩方块。
//
// 结构照 LittleTiles：
//   * 方块本身 RenderShape::Invisible（见 blocks.rs），不画自己的外观
//   * 这里读那一格真实的 BlockState，block_state_model() 取它的模型，
//     用 ModelInstance 的 3x4 仿射缩到 scale（1/16、8/16…）
//   * 取不到模型就退回 WorldQuad 同尺寸立方体，保证仍可见
//
// 已核实：RenderAssets::block_state_model (host/services.rs:511)
//         ModelInstance::new (model_instance.rs)
//         Game::level_block_state -> BlockStateId -> try_into_api()

use mod_api::{LightCoords, ModelInstance, Overlay, RenderAssets};

/// (id, 缩放, 颜色) 与 blocks.rs 的 table 顺序一致
const PROBES: &[(&str, f64, u32)] = &[
    ("carve_1_16",       0.0625, 0xFFFF_0000),
    ("carve_8_16",       0.5,    0xFF00_FF00),
    ("carve_flag_solid", 0.0625, 0xFF00_00FF),
    ("carve_flag_model", 0.0,    0xFFFF_FF00),
    ("carve_flag_void",  0.0,    0xFFFF_00FF),
    ("carve_plank",      0.0625, 0xFFFF_FFFF),
];

/// 已放置的探针 (坐标, PROBES 下标)。下一阶段换 NBT。
pub(crate) static PLACED: std::sync::Mutex<Vec<([i32; 3], usize)>> =
    std::sync::Mutex::new(Vec::new());

fn scale_matrix(s: f64) -> [f32; 12] {
    let s = s as f32;
    [s, 0.0, 0.0, 0.0, 0.0, s, 0.0, 0.0, 0.0, 0.0, s, 0.0]
}

fn cube(px: [f64; 3], s: f64, color: u32) -> [mod_api::WorldQuad; 6] {
    use mod_api::{WorldDepth, WorldQuad};
    let (x0, y0, z0) = (px[0], px[1], px[2]);
    let (x1, y1, z1) = (x0 + s, y0 + s, z0 + s);
    [
        WorldQuad::new([[x0,y1,z0],[x0,y0,z0],[x1,y0,z0],[x1,y1,z0]], color, WorldDepth::Tested),
        WorldQuad::new([[x1,y1,z1],[x1,y0,z1],[x0,y0,z1],[x0,y1,z1]], color, WorldDepth::Tested),
        WorldQuad::new([[x0,y1,z1],[x0,y0,z1],[x0,y0,z0],[x0,y1,z0]], color, WorldDepth::Tested),
        WorldQuad::new([[x1,y1,z0],[x1,y0,z0],[x1,y0,z1],[x1,y1,z1]], color, WorldDepth::Tested),
        WorldQuad::new([[x0,y1,z1],[x0,y1,z0],[x1,y1,z0],[x1,y1,z1]], color, WorldDepth::Tested),
        WorldQuad::new([[x0,y0,z0],[x0,y0,z1],[x1,y0,z1],[x1,y0,z0]], color, WorldDepth::Tested),
    ]
}

pub(crate) fn draw_probe(
    game: &crate::game::Game<'_>,
    _view: &mod_api::WorldRenderView<'_>,
    ctx: &mut dyn mod_api::WorldDrawContext,
) {
    let list = match PLACED.lock() {
        Ok(g) => g.clone(),
        Err(_) => return,
    };
    if list.is_empty() {
        return;
    }

    for (pos, idx) in list {
        let Some(&(_, scale, color)) = PROBES.get(idx) else { continue };
        if scale <= 0.0 { continue; }

        let off = (1.0 - scale) * 0.5;
        let origin = [pos[0] as f64 + off, pos[1] as f64 + off, pos[2] as f64 + off];

        let mut drew = false;
        if let Some(state) = game.rustall_state_at(pos) {
            if let Ok(api_state) = state.try_into_api() {
                if let Ok(model) = game.block_state_model(api_state) {
                    let inst = ModelInstance::new(
                        origin,
                        scale_matrix(scale),
                        0xFFFF_FFFF,
                        LightCoords::FULL_BRIGHT,
                        Overlay::NONE,
                    );
                    drew = ctx.draw_model_instances(model, &[inst]).is_ok();
                }
            }
        }
        if !drew {
            let _ = ctx.quads(&cube(origin, scale, color));
        }
    }
}
