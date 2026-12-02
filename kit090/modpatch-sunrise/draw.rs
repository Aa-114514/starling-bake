// submit_debug_geometry 的 HEAD 注入。
//
// 拿到 &mut WorldGeometry，包一层 GameWorldDrawContext，
// 就能用 WorldDrawContext::quads 提交任意世界坐标四边形。
// quads 用白色图集 texel + 0xAARRGGBB，不需要方块贴图，也不走方块实体。
fn rustall_carve_draw(
    game: &crate::game::Game<'_>,
    view: &mod_api::WorldRenderView<'_>,
    draw: &mut crate::world_geometry::WorldGeometry,
) {
    use mod_api::{WorldDepth, WorldDrawContext, WorldQuad};

    let mut ctx = crate::game::host::draw::GameWorldDrawContext::new(game, draw);
    let c = view.camera_position();
    let f = view.camera_forward();

    // 相机前方 3 格。
    let bx = c[0] + f[0] * 3.0;
    let by = c[1] + f[1] * 3.0;
    let bz = c[2] + f[2] * 3.0;

    // 1/16 小方块：边长 1.0/16.0。
    let s = 1.0 / 16.0;
    let (x0, y0, z0) = (bx, by, bz);
    let (x1, y1, z1) = (bx + s, by + s, bz + s);

    let red = 0xFFFF_0000u32;
    let quads = [
        WorldQuad::new([[x0, y1, z0], [x0, y0, z0], [x1, y0, z0], [x1, y1, z0]], red, WorldDepth::Tested),
        WorldQuad::new([[x1, y1, z1], [x1, y0, z1], [x0, y0, z1], [x0, y1, z1]], red, WorldDepth::Tested),
        WorldQuad::new([[x0, y1, z1], [x0, y0, z1], [x0, y0, z0], [x0, y1, z0]], red, WorldDepth::Tested),
        WorldQuad::new([[x1, y1, z0], [x1, y0, z0], [x1, y0, z1], [x1, y1, z1]], red, WorldDepth::Tested),
        WorldQuad::new([[x0, y1, z1], [x0, y1, z0], [x1, y1, z0], [x1, y1, z1]], red, WorldDepth::Tested),
        WorldQuad::new([[x0, y0, z0], [x0, y0, z1], [x1, y0, z1], [x1, y0, z0]], red, WorldDepth::Tested),
    ];
    let _ = ctx.quads(&quads);

    // 再画一个 8/16 的半块，位置偏右 1 格，方便对比尺寸。
    let h = 0.5;
    let (ax0, ay0, az0) = (bx + 1.0, by, bz);
    let (ax1, ay1, az1) = (ax0 + h, ay0 + h, az0 + h);
    let green = 0xFF00_FF00u32;
    let quads2 = [
        WorldQuad::new([[ax0, ay1, az0], [ax0, ay0, az0], [ax1, ay0, az0], [ax1, ay1, az0]], green, WorldDepth::Tested),
        WorldQuad::new([[ax1, ay1, az1], [ax1, ay0, az1], [ax0, ay0, az1], [ax0, ay1, az1]], green, WorldDepth::Tested),
        WorldQuad::new([[ax0, ay1, az1], [ax0, ay0, az1], [ax0, ay0, az0], [ax0, ay1, az0]], green, WorldDepth::Tested),
        WorldQuad::new([[ax1, ay1, az0], [ax1, ay0, az0], [ax1, ay0, az1], [ax1, ay1, az1]], green, WorldDepth::Tested),
        WorldQuad::new([[ax0, ay1, az1], [ax0, ay1, az0], [ax1, ay1, az0], [ax1, ay1, az1]], green, WorldDepth::Tested),
        WorldQuad::new([[ax0, ay0, az0], [ax0, ay0, az1], [ax1, ay0, az1], [ax1, ay0, az0]], green, WorldDepth::Tested),
    ];
    let _ = ctx.quads(&quads2);
}
