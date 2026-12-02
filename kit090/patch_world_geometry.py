#!/usr/bin/env python3
"""把 RUSTALL 微雕的世界几何探针打进 Sunrise 源码（在 src/ 目录下运行前调用）。

Sunrise 的 native_custom_geometry / native_hooks 在 horizon-mixins 眼里是
"unresolved cfg"，注入走不通（E_UNSUPPORTED_CFG / E_TARGET_NOT_FOUND），
所以直接改源码：

  1. has_world_render_hooks -> true        （打开世界几何驱动器）
  2. native_submit_custom_geometry 里插一段 quads 提交
  3. 新增 game/rustall_carve_draw_quads.rs 并在 game.rs 注册

用法：python3 kit090/patch_world_geometry.py <src目录>
"""
import pathlib
import re
import sys

GATE_OLD = re.compile(
    r"\n    pub\(super\) fn has_world_render_hooks\(&self\) -> bool \{[^}]*\}"
)
GATE_NEW = "\n    pub(super) fn has_world_render_hooks(&self) -> bool { true }"

FIRE = "        self.fire_submit_custom_geometry(view, draw);"

FIRE_NEW = """        self.fire_submit_custom_geometry(view, draw);
        {
            use mod_api::WorldDrawContext;
            use crate::game::rustall_carve_draw_quads;
            let mut ctx = crate::game::host::draw::GameWorldDrawContext::new(self, draw);
            rustall_carve_draw_quads(self, view, &mut ctx);
        }"""

HELPER = r"""use super::Game;

/// 相机前方画两个测试方块：1/16 红、8/16 绿。
pub(crate) fn rustall_carve_draw_quads(
    game: &Game<'_>,
    view: &mod_api::WorldRenderView<'_>,
    ctx: &mut dyn mod_api::WorldDrawContext,
) {
    use mod_api::{WorldDepth, WorldQuad};

    let _ = game;
    let c = view.camera_position();
    let f = view.camera_forward();
    let bx = c[0] + f[0] * 3.0;
    let by = c[1] + f[1] * 3.0;
    let bz = c[2] + f[2] * 3.0;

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

    let _ = ctx.quads(&cube(bx, by, bz, 1.0 / 16.0, 0xFFFF_0000));
    let _ = ctx.quads(&cube(bx + 1.0, by, bz, 0.5, 0xFF00_FF00));
}
"""


def main() -> None:
    src = pathlib.Path(sys.argv[1]).resolve()
    if not (src / "crates/sunrise-client/src/game.rs").is_file():
        sys.exit("not a Sunrise checkout: %s" % src)

    # 1) 闸门
    gate = src / "crates/sunrise-client/src/game/modding/native_custom_geometry.rs"
    text = gate.read_text(encoding="utf-8")
    patched, count = GATE_OLD.subn(GATE_NEW, text, count=1)
    if count != 1:
        sys.exit("has_world_render_hooks not found (%d)" % count)
    gate.write_text(patched, encoding="utf-8")
    print("gate: has_world_render_hooks -> true")

    # 2) 绘制调用
    sub = src / "crates/sunrise-client/src/game/native_hooks/submit_custom_geometry.rs"
    body = sub.read_text(encoding="utf-8")
    if body.count(FIRE) != 1:
        sys.exit("fire call count %d" % body.count(FIRE))
    sub.write_text(body.replace(FIRE, FIRE_NEW), encoding="utf-8")
    print("draw: quads call inserted")

    # 3) 辅助模块
    helper = src / "crates/sunrise-client/src/game/rustall_carve_draw_quads.rs"
    helper.write_text(HELPER, encoding="utf-8")

    game_rs = src / "crates/sunrise-client/src/game.rs"
    text = game_rs.read_text(encoding="utf-8")
    line = "mod rustall_carve_draw_quads;"
    if line not in text:
        anchor = "mod native_criteria;"
        if anchor not in text:
            sys.exit("anchor %r missing" % anchor)
        text = text.replace(anchor, anchor + "\n" + line, 1)
        game_rs.write_text(text, encoding="utf-8")
    print("registered: mod rustall_carve_draw_quads;")


if __name__ == "__main__":
    main()
