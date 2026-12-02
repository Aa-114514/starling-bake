// native_submit_custom_geometry 的 HEAD 注入：
// 每帧由 GameWorldStageDriver::on_custom_geometry 调用，参数正是 view + draw。
//
// 坐标类型：camera_position() 是 f64，camera_forward() 是 f32，需转换。
fn rustall_carve_draw(
    game: &crate::game::Game<'_>,
    view: &mod_api::WorldRenderView<'_>,
    draw: &mut crate::world_geometry::WorldGeometry,
) {
    use mod_api::{WorldDepth, WorldDrawContext, WorldQuad};

    fn cube(x: f64, y: f64, z: f64, s: f64, color: u32) -> [WorldQuad; 6] {
        let (x0, y0, z0) = (x, y, z);
        let (x1, y1, z1) = (x + s, y + s, z + s);
        [
            WorldQuad::new([[x0, y1, z0], [x0, y0, z0], [x1, y0, z0], [x1, y1, z0]], color, WorldDepth::Tested),
            WorldQuad::new([[x1, y1, z1], [x1, y0, z1], [x0, y0, z1], [x0, y1, z1]], color, WorldDepth::Tested),
            WorldQuad::new([[x0, y1, z1], [x0, y0, z1], [x0, y0, z0], [x0, y1, z0]], color, WorldDepth::Tested),
            WorldQuad::new([[x1, y1, z0], [x1, y0, z0], [x1, y0, z1], [x1, y1, z1]], color, WorldDepth::Tested),
            WorldQuad::new([[x0, y1, z1], [x0, y1, z0], [x1, y1, z0], [x1, y1, z1]], color, WorldDepth::Tested),
            WorldQuad::new([[x0, y0, z0], [x0, y0, z1], [x1, y0, z1], [x1, y0, z0]], color, WorldDepth::Tested),
        ]
    }

    let mut ctx = crate::game::host::draw::GameWorldDrawContext::new(game, draw);
    let c = view.camera_position();
    let f = view.camera_forward();
    let bx = c[0] + f[0] as f64 * 3.0;
    let by = c[1] + f[1] as f64 * 3.0;
    let bz = c[2] + f[2] as f64 * 3.0;

    let _ = ctx.quads(&cube(bx, by, bz, 1.0 / 16.0, 0xFFFF_0000));
    let _ = ctx.quads(&cube(bx + 1.0, by, bz, 0.5, 0xFF00_FF00));
}
