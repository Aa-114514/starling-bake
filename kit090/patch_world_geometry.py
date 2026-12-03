#!/usr/bin/env python3
"""把 RUSTALL 微雕需要的源码补丁打进 Sunrise 副本。

horizon-mixins 拒绝注入 game 子树（cfg_attr 污染），所以除三条注入外，
还有三处必须直接改源码：

  1. lib.rs 里 pub mod game; 上方的 #[cfg_attr(...)]
     它让整棵 game 子树在 horizon-mixins 索引里成为 unresolved cfg
  2. game.rs 里 native_camera_frame 的 !mods().is_empty() 条件
     原生模组不在 .smod 列表里，否则渲染驱动永不创建
  3. 追加 rustall_state_at(pos)  读格子真实方块状态，供 draw.rs 取模型

用法：python3 kit090/patch_world_geometry.py <src目录>
"""
import pathlib
import re
import sys

CFG_ATTR_GAME = re.compile(
    r"#\[cfg_attr\([^\]]*?\)\]\s*\n\s*pub mod game;"
)
CAMERA_OLD = "(!title && !mod_api::__private::mods().is_empty()).then(|| {"
CAMERA_NEW = "(!title).then(|| {"

HELPER = '''
impl Game<'_> {
    /// RUSTALL 微雕：读 pos 的真实方块状态，供 draw.rs 取模型。
    /// 区块未加载或 y 越界返回 None。
    pub(crate) fn rustall_state_at(&self, pos: [i32; 3]) -> Option<mod_api::BlockState> {
        let [x, y, z] = pos;
        if !self.world.is_loaded_at(x, y, z) {
            return None;
        }
        let id = self.world.block(x, y, z);
        id.try_into_api().ok()
    }
}
'''



# --- 方块注册 ---------------------------------------------------------
# Answered 是 #[non_exhaustive]，外部 crate 无法构造字面量。
# 所以把注册代码直接写进 native_blocks 本体（同属 sunrise-client）。
BLOCKS_OLD = "        Self::fire_blocks(context, blocks);"
BLOCKS_NEW = """        Self::fire_blocks(context, blocks);
        {
            use mod_api::RenderShape;
            let table: [(&str, &str, Option<RenderShape>); 6] = [
                (\"carve_1_16\",       \"minecraft:stone\",          Some(RenderShape::Invisible)),
                (\"carve_8_16\",       \"minecraft:stone\",          Some(RenderShape::Invisible)),
                (\"carve_flag_solid\", \"minecraft:stone\",          Some(RenderShape::Invisible)),
                (\"carve_flag_model\", \"minecraft:stone\",          Some(RenderShape::Model)),
                (\"carve_flag_void\",  \"minecraft:structure_void\", None),
                (\"carve_plank\",      \"minecraft:oak_planks\",     Some(RenderShape::Invisible)),
            ];
            let decls: Vec<mod_api::Block> = table
                .iter()
                .map(|(id, template, shape)| {
                    let mut decl = mod_api::Block::new(*id, *template);
                    decl.item = true;
                    decl.properties.render_shape = shape.clone();
                    decl
                })
                .collect();
            blocks(&mut |sink| {
                for d in decls {
                    let _ = sink(mod_api::Answered {
                        answer: d,
                        mod_id: \"rustall_carve\",
                    });
                }
                true
            });
        }"""


def main() -> None:
    src = pathlib.Path(sys.argv[1]).resolve()
    lib = src / "crates/sunrise-client/src/lib.rs"
    if not lib.is_file():
        sys.exit("not a Sunrise checkout: %s" % src)

    text = lib.read_text(encoding="utf-8")
    patched, n = CFG_ATTR_GAME.subn("pub mod game;", text, count=1)
    if n != 1:
        sys.exit("lib.rs: cfg_attr 未找到 (%d)" % n)
    lib.write_text(patched, encoding="utf-8")
    print("lib.rs: cfg_attr 已去掉")

    game_rs = src / "crates/sunrise-client/src/game.rs"
    text = game_rs.read_text(encoding="utf-8")
    if CAMERA_OLD not in text:
        sys.exit("game.rs: native_camera_frame 闸门未找到")
    text = text.replace(CAMERA_OLD, CAMERA_NEW, 1)
    if "rustall_state_at" not in text:
        text = text + HELPER
        print("game.rs: 追加 rustall_state_at")
    game_rs.write_text(text, encoding="utf-8")
    print("game.rs: native_camera_frame 不再要求 .smod")

    # 3) 在 native_blocks 里注册探针方块
    base_rs = src / "crates/sunrise-client/src/game/native_hooks/base.rs"
    text = base_rs.read_text(encoding="utf-8")
    if BLOCKS_OLD not in text:
        sys.exit("base.rs: native_blocks 调用点未找到")
    if "carve_1_16" not in text:
        base_rs.write_text(text.replace(BLOCKS_OLD, BLOCKS_NEW, 1), encoding="utf-8")
        print("base.rs: 注册 6 个探针方块")
    else:
        print("base.rs: 探针方块已存在")


if __name__ == "__main__":
    main()
