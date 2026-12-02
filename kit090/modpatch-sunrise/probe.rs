/// RUSTALL 微雕：世界几何探针。
///
/// 本文件通过 horizon-mixin.toml 的 [[module]] 挂进 crate::game::rustall_carve，
/// 由源码补丁（kit090/patch_world_geometry.py）在 native_submit_custom_geometry 里调用。
///
/// 用 [[module]] 而不用 [[injection]]：Sunrise 的 game 子模块全是 #[path] 引入，
/// horizon-mixins 一律判 E_UNSUPPORTED_CFG；模块声明不需要解析函数，能过。
pub(crate) fn draw_probe(
    view: &mod_api::WorldRenderView<'_>,
    ctx: &mut dyn mod_api::WorldDrawContext,
) {
    use mod_api::{WorldDepth, WorldQuad};

    fn cube(x: f64, y: f64, z: f64, s: f64, color: u32) -> [mod_api::WorldQuad; 6] {
        use mod_api::{WorldDepth, WorldQuad};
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

    let c = view.camera_position();
    let f = view.camera_forward();
    let bx = c[0] + f[0] * 3.0;
    let by = c[1] + f[1] * 3.0;
    let bz = c[2] + f[2] * 3.0;

    let _ = ctx.quads(&cube(bx, by, bz, 1.0 / 16.0, 0xFFFF_0000));
    let _ = ctx.quads(&cube(bx + 1.0, by, bz, 0.5, 0xFF00_FF00));
}
