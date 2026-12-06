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


# --- 探针方块注册 -----------------------------------------------------
# Answered 是 #[non_exhaustive]，helper（外部 crate）无法构造。
# 正解在 game/modding/mods/mod.rs 的 native_declared()：那里已经有
#   declared.stage(listen, validate, publish)
# 的范例，listen 会提供包好的 Answered。把我们的方块塞进同一个 stage 即可。
DECL_OLD = """        declared.refusals = mod_api::__private::take_declaration_refusals(&context);"""
DECL_NEW = """        // RUSTALL 微雕：6 个探针方块。
        // 模板给碰撞与状态；render_shape=Invisible 表示外观交给世界几何层缩放着画。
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
            for (id, template, shape) in table {
                let mut decl = mod_api::Block::new(id, template);
                decl.item = true;
                decl.properties.render_shape = shape;
                if let Ok(engine) = decl.try_into_engine(&()).and_then(|b| b.validate_local()) {
                    declared
                        .batches
                        .entry(\"rustall_carve\")
                        .or_default()
                        .blocks
                        .push(engine);
                }
            }
        }
        declared.refusals = mod_api::__private::take_declaration_refusals(&context);"""



# --- 模组方块的 model-state schema -------------------------------------
# catalog.rs 的 StateModels::load 从 model-states.json 查 schema，
# 查不到就直接 Err("missing block model state schema")，整局启动失败。
# 那张表只有原版方块；我们 rustall_carve:* 的条目要按模板补进去。
CAT_OLD = """    let blocks: Vec<&str> = facts\n        .keys()"""
CAT_NEW = """        // RUSTALL 微雕：模组方块已在 registry 里（default_state 命中），
        // 但 model-states.json 只有原版名字，查不到就整局启动失败。
        // 这里按模板给模组方块抄一份 schema 塞进 facts。
        let mut facts = facts;
        for (probe, template) in [
            (\"carve_1_16\", \"minecraft:stone\"),
            (\"carve_8_16\", \"minecraft:stone\"),
            (\"carve_flag_solid\", \"minecraft:stone\"),
            (\"carve_flag_model\", \"minecraft:stone\"),
            (\"carve_plank\", \"minecraft:oak_planks\"),
            (\"carve_flag_void\", \"minecraft:structure_void\"),
        ] {
            let key = format!(\"rustall_carve:{probe}\");
            if facts.contains_key(&key) { continue; }
            if let Some(base) = facts.get(template).cloned() {
                log::error!(\"[RUSTALL] injecting schema for {key} from {template}\");
                facts.insert(key, base);
            } else {
                log::error!(\"[RUSTALL] template {template} missing for {key}\");
            }
        }
    let blocks: Vec<&str> = facts\n        .keys()"""


# --- 诊断日志：让游戏自己说出 blocks 与缺失的 schema ---------------------
# 手机上没有 root 拿不到日志文件时，靠这些 [RUSTALL] 行定位问题。
DIAG_OLD = """        definitions: Option<&BlockStateModelTable>,
    ) -> Result<Self> {
        let mut choices = Vec::new();"""
DIAG_NEW = """        definitions: Option<&BlockStateModelTable>,
    ) -> Result<Self> {
        log::error!(\"[RUSTALL] blocks={:?}\", blocks);
        log::error!(\"[RUSTALL] facts={} registry={} names={:?}\", facts.len(), registry.len(),
            blocks.iter().copied().filter(|b| !facts.contains_key(*b)).collect::<Vec<_>>());
        let mut choices = Vec::new();"""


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

    # 3) 在 native_declared() 里注册探针方块
    decl_rs = src / "crates/sunrise-client/src/game/modding/mods/mod.rs"
    text = decl_rs.read_text(encoding="utf-8")
    if DECL_OLD not in text:
        sys.exit("mods/mod.rs: declared.refusals 锚点未找到")
    if "carve_1_16" not in text:
        decl_rs.write_text(text.replace(DECL_OLD, DECL_NEW, 1), encoding="utf-8")
        print("mods/mod.rs: 注册 6 个探针方块")
    else:
        print("mods/mod.rs: 探针方块已存在")

    # 4) 给模组方块补 model-state schema（在 models.rs 入口，blocks 生成之前）
    md = src / "crates/sunrise-client-render/src/models.rs"
    text = md.read_text(encoding="utf-8")
    if CAT_OLD not in text:
        sys.exit("models.rs: blocks 生成点未找到")
    if "rustall_carve:" not in text:
        md.write_text(text.replace(CAT_OLD, CAT_NEW, 1), encoding="utf-8")
        print("models.rs: 模组方块 schema 已补")
    else:
        print("models.rs: schema 补丁已存在")

if __name__ == "__main__":
    main()
