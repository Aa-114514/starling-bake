// native_submit_custom_geometry 的 HEAD 注入 —— 用真实方块模型渲染微缩方块。
//
// 约束（实测报错）：
//   * helper 只能有一个顶层私有 fn —— const/static/嵌套 fn 全部放进函数体
//   * 参数名必须与 mixin toml 的 bindings 逐字一致：game / view / draw
//   * RenderAssets 提供 block_state_model，少了它 E0599
//
// 4.5.0：static PLACED 从未被写入，list 恒空，整个函数入口即返回（死代码）。
// 4.6.0：改成扫描真实世界，但一旦渲染线程里 panic，进程会直接崩。
// 4.6.1：整个函数体包 catch_unwind。崩不掉，而且第一次调用会留一行日志，
//        用它可以判定「钩子有没有跑」——这是当前最需要区分的事实。

fn rustall_carve_draw(
    game: &crate::game::Game<'_>,
    view: &mod_api::WorldRenderView<'_>,
    draw: &mut crate::world_geometry::WorldGeometry,
) {
    // 一旦这里 panic，渲染线程会带崩整个进程（现象就是「进游戏立刻闪退」）。
    // 所以无论如何都要吞掉：失败就当这一帧没画。
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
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

        const RX: i32 = 12;
        const RY: i32 = 8;
        // 缓存的扫描原点、距上次扫描的帧数、扫描结果。
        static CACHE: std::sync::Mutex<([i32; 3], u32, Vec<([i32; 3], usize)>)> =
            std::sync::Mutex::new(([i32::MIN, 0, 0], u32::MAX, Vec::new()));
        // 只在第一次进入时打一行，用来证明钩子真的被调用了。
        static ENTERED: std::sync::Once = std::sync::Once::new();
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

        ENTERED.call_once(|| {
            // 这一行是「钩子到底有没有跑」的唯一证据。
            log::error!("[RUSTALL] draw hook entered");
        });

        let Some(player) = game.rustall_player_pos() else {
            return;
        };
        let probes = game.rustall_probe_ids();
        // 探针解析到几个，只在变化时打一行。4.5.0 从没走到这里，所以这行是新信息。
        static RESOLVED: std::sync::Mutex<usize> = std::sync::Mutex::new(usize::MAX);
        let resolved = probes.iter().filter(|p| p.is_some()).count();
        if let Ok(mut last) = RESOLVED.lock() {
            if *last != resolved {
                *last = resolved;
                log::error!("[RUSTALL] probes resolved {resolved}/6");
            }
        }
        if resolved == 0 {
            return;
        }

        // 重扫条件：玩家走出 2 格，或每 20 帧兜底一次（方块可能被放置/破坏）。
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

            // 优先用方块真实模型缩放绘制；失败退回纯色立方体，保证肉眼可见。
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
    }));

    if outcome.is_err() {
        // 吞掉 panic，并且在第一次发生时留个记号，方便用日志确认。
        use std::sync::atomic::{AtomicBool, Ordering};
        static WARNED: AtomicBool = AtomicBool::new(false);
        if !WARNED.swap(true, Ordering::Relaxed) {
            log::error!("[RUSTALL] draw hook panicked; suppressed to keep the game alive");
        }
    }
}
