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
            let mut ctx = crate::game::host::draw::GameWorldDrawContext::new(self, draw);
            crate::game::rustall_carve::draw_probe(view, &mut ctx);
        }"""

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

if __name__ == "__main__":
    main()
