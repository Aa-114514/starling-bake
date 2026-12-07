// native_submit_custom_geometry 的 HEAD 注入 —— 用真实方块模型渲染微缩方块。
//
// 约束（实测报错）：
//   * helper 只能有一个顶层私有 fn —— const/static/嵌套 fn 全部放进函数体
//   * 参数名必须与 mixin toml 的 bindings 逐字一致：game / view / draw
//   * draw 的类型是 &mut WorldGeometry，WorldDrawContext 在函数体内构造
//
// 4.5.0 的教训：原先用 static PLACED 记录已放置探针，但没有任何代码往里写，
// 于是 list.is_empty() 恒真、整个函数入口即返回，方块永远画不出来。
// 4.6.0 改为「以玩家为中心扫描真实世界里的探针方块」，不再依赖外部登记。

fn rustall_carve_draw(
    game: &crate::game::Game<'_>,
    view: &mod_api::WorldRenderView<'_>,
    draw: &mut crate::world_geometry::WorldGeometry,
) {
    // RenderAssets 提供 block_state_model；少了它 game.block_state_model 会报 E0599。
    use mod_api::{LightCoords, ModelInstance, Overlay, RenderAssets, WorldDrawContext};
    let _ = view;

    // 每个探针的缩放与兜底色，下标与 game.rustall_probe_ids() 逐位对应。
    // 缩放 0.0 表示该探针不参与几何绘制（交给方块自身模型）。
    const SCALES: [f64; 6] = [0.0625, 0.5, 0.0625, 0.0, 0.0, 0.0625];
    const COLORS: [u32; 6] = [
        0xFFFF_0000,
        0xFF00_FF00,
        0xFF00_00FF,
        0xFFFF_FF00,
        0xFFFF_00FF,
        0xFFFF_FFFF,
    ];

    // 水平/垂直扫描半径（方块）。够覆盖肉眼可见的探针，又不至于每帧扫全区块。
    const RX: i32 = 12;
    const RY: i32 = 8;
    // 缓存的扫描原点、距上次扫描的帧数、扫描结果。
    // 玩家每走 2 格才重扫，避免走动时每帧 1 万多次世界读取把帧率拖垮。
    static CACHE: std::sync::Mutex<([i32; 3], u32, Vec<([i32; 3], usize)>)> =
        std::sync::Mutex::new(([i32::MIN, 0, 0], u32::MAX, Vec::new()));
    // 上一次上报的绘制数量，只在变化时打日志，避免每帧刷屏。
    static REPORTED: std::sync::Mutex<usize> = std::sync::Mutex::new(usize::MAX);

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

    let Some(player) = game.rustall_player_pos() else {
        return;
    };
    let probes = game.rustall_probe_ids();
    if probes.iter().all(|p| p.is_none()) {
        return;
    }

    // 决定是否重扫：玩家走出 2 格，或每 20 帧兜底一次（方块可能被放置/破坏）。
    let should_scan = match CACHE.lock() {
        Ok(g) => {
            let moved = (g.0[0] - player[0]).abs() >= 2
                || (g.0[1] - player[1]).abs() >= 2
                || (g.0[2] - player[2]).abs() >= 2;
            g.1 == u32::MAX || moved || g.1 >= 20
        }
        Err(_) => return,
    };
    if should_scan {
        let mut found: Vec<([i32; 3], usize)> = Vec::new();
        for dy in -RY..=RY {
            for dx in -RX..=RX {
                for dz in -RX..=RX {
                    let pos = [player[0] + dx, player[1] + dy, player[2] + dz];
                    let Some(id) = game.rustall_block_at(pos) else {
                        continue;
                    };
                    if let Some(idx) = probes.iter().position(|p| *p == Some(id)) {
                        if SCALES[idx] > 0.0 {
                            found.push((pos, idx));
                        }
                    }
                }
            }
        }
        match CACHE.lock() {
            Ok(mut g) => {
                *g = (player, 0, found);
            }
            Err(_) => return,
        }
    } else if let Ok(mut g) = CACHE.lock() {
        g.1 = g.1.saturating_add(1);
    }

    let list = match CACHE.lock() {
        Ok(g) => g.2.clone(),
        Err(_) => return,
    };
    if list.is_empty() {
        return;
    }

    // 数量变化时打一行日志，便于用启动/游戏日志确认渲染真的跑起来了。
    if let Ok(mut last) = REPORTED.lock() {
        if *last != list.len() {
            *last = list.len();
            log::error!("[RUSTALL] drawing {} probe block(s)", list.len());
        }
    }

    let mut ctx = crate::game::host::draw::GameWorldDrawContext::new(game, draw);

    for (pos, idx) in list {
        let scale = SCALES[idx];
        let color = COLORS[idx];
        if scale <= 0.0 {
            continue;
        }

        let off = (1.0 - scale) * 0.5;
        let origin = [pos[0] as f64 + off, pos[1] as f64 + off, pos[2] as f64 + off];

        // 优先用方块真实模型缩放绘制；失败再退回纯色立方体，保证肉眼可见。
        let mut drew = false;
        if let Some(state) = game.rustall_state_at(pos) {
            if let Ok(model) = game.block_state_model(state) {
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
        if !drew {
            let _ = ctx.quads(&cube(origin, scale, color));
        }
    }
}
