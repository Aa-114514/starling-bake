#!/usr/bin/env python3
"""把 RUSTALL 微雕需要的源码补丁打进 Sunrise 副本。

4.5.0 的教训：DIAG_OLD/DIAG_NEW 定义了却从没被 main() 调用，日志里没有
[RUSTALL] blocks= 那行，等于没有诊断。本版每步都必须真正落盘并自检。

用法：python3 kit090/patch_world_geometry.py <src目录>
"""
import pathlib
import re
import sys

CFG_ATTR_GAME = re.compile(r"#\[cfg_attr\([^\]]*?\)\]\s*\n\s*pub mod game;")
CAMERA_OLD = "(!title && !mod_api::__private::mods().is_empty()).then(|| {"
CAMERA_NEW = "(!title).then(|| {"

HELPER = r'''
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

    /// RUSTALL 微雕：pos 处方块的 registry 序号，未加载返回 None。
    pub(crate) fn rustall_block_at(&self, pos: [i32; 3]) -> Option<u32> {
        let [x, y, z] = pos;
        if !self.world.is_loaded_at(x, y, z) {
            return None;
        }
        Some(self.world.block(x, y, z).0)
    }

    /// RUSTALL 微雕：6 个探针方块的状态序号，顺序与 draw.rs 的 PROBES 逐位对应。
    /// 解析不到的位保持 None，绝不让下标错位。
    pub(crate) fn rustall_probe_ids(&self) -> [Option<u32>; 6] {
        const NAMES: [&str; 6] = [
            "rustall_carve:carve_1_16",
            "rustall_carve:carve_8_16",
            "rustall_carve:carve_flag_solid",
            "rustall_carve:carve_flag_model",
            "rustall_carve:carve_flag_void",
            "rustall_carve:carve_plank",
        ];
        let registry = self.pack.assets.registry;
        let mut out = [None; 6];
        for (i, name) in NAMES.iter().enumerate() {
            out[i] = registry.default_state(name).map(|s| s.0);
        }
        out
    }

    /// RUSTALL 微雕：玩家所在方块坐标，用于圈定扫描范围。
    pub(crate) fn rustall_player_pos(&self) -> Option<[i32; 3]> {
        self.player.as_ref().map(|p| {
            [
                p.position.x.floor() as i32,
                p.position.y.floor() as i32,
                p.position.z.floor() as i32,
            ]
        })
    }
}
'''

DECL_OLD = "        declared.refusals = mod_api::__private::take_declaration_refusals(&context);"
DECL_NEW = r'''        // RUSTALL 微雕：6 个探针方块。
        {
            use mod_api::RenderShape;
            // 必须带命名空间。裸名方块在 registry 里就是裸名，catalog 会把它
            // 当成 minecraft: 命名空间去 assets/minecraft/blockstates/ 找模型，
            // 而 load_conditions 按 mod id 写进了 assets/rustall_carve/，两边
            // 对不上，方块就永远没有模型（4.6.2 日志里的 6 行 not loaded）。
            let table: [(&str, &str, Option<RenderShape>); 6] = [
                ("rustall_carve:carve_1_16",       "minecraft:stone",          Some(RenderShape::Invisible)),
                ("rustall_carve:carve_8_16",       "minecraft:stone",          Some(RenderShape::Invisible)),
                ("rustall_carve:carve_flag_solid", "minecraft:stone",          Some(RenderShape::Invisible)),
                ("rustall_carve:carve_flag_model", "minecraft:stone",          Some(RenderShape::Model)),
                ("rustall_carve:carve_flag_void",  "minecraft:structure_void", None),
                ("rustall_carve:carve_plank",      "minecraft:oak_planks",     Some(RenderShape::Invisible)),
            ];
            for (id, template, shape) in table {
                let mut decl = mod_api::Block::new(id, template);
                decl.item = true;
                decl.properties.render_shape = shape;
                if let Ok(engine) = decl.try_into_engine(&()).and_then(|b| b.validate_local()) {
                    declared
                        .batches
                        .entry("rustall_carve")
                        .or_default()
                        .blocks
                        .push(engine);
                }
            }
        }
        declared.refusals = mod_api::__private::take_declaration_refusals(&context);'''

CAT_OLD = """    let blocks: Vec<&str> = facts\n        .keys()"""
CAT_NEW = r'''        let mut facts = facts;
        // 方块的 registry 名是裸名（日志 blocks_sample 里就是 carve_1_16），
        // catalog 会拼成 minecraft:carve_1_16 去查，所以两种写法都灌一份。
        for (probe, template) in [
            ("carve_1_16", "minecraft:stone"),
            ("carve_8_16", "minecraft:stone"),
            ("carve_flag_solid", "minecraft:stone"),
            ("carve_flag_model", "minecraft:stone"),
            ("carve_plank", "minecraft:oak_planks"),
            ("carve_flag_void", "minecraft:structure_void"),
        ] {
            let Some(base) = facts.get(template).cloned() else {
                log::error!("[RUSTALL] template {template} missing for {probe}");
                continue;
            };
            for key in [probe.to_string(), format!("rustall_carve:{probe}")] {
                if facts.contains_key(&key) { continue; }
                log::error!("[RUSTALL] injecting schema for {key} from {template}");
                facts.insert(key, base.clone());
            }
        }
    let blocks: Vec<&str> = facts
        .keys()'''

DIAG_OLD = """        definitions: Option<&BlockStateModelTable>,
    ) -> Result<Self> {
        let mut choices = Vec::new();"""
DIAG_NEW = r'''        definitions: Option<&BlockStateModelTable>,
    ) -> Result<Self> {
        {
            let missing: Vec<String> = blocks
                .iter()
                .copied()
                .filter(|b| {
                    let (ns, path) = b.split_once(':').unwrap_or(("minecraft", b));
                    !facts.contains_key(&format!("{ns}:{path}"))
                })
                .map(str::to_owned)
                .collect();
            log::error!(
                "[RUSTALL] blocks={} facts={} registry={} missing={:?}",
                blocks.len(),
                facts.len(),
                registry.len(),
                missing
            );
            log::error!("[RUSTALL] blocks_sample={:?}", &blocks[..blocks.len().min(10)]);
        }
        let mut choices = Vec::new();'''

FACT_OLD = '            let facts = facts.get(&name).ok_or("missing block model state schema")?;'
FACT_NEW = r'''            let synthesized: Value;
            let facts = match facts.get(&name).or_else(|| {
                let bare = name.split_once(':').map_or(name.as_str(), |(_, p)| p);
                facts.get(bare)
            }) {
                Some(found) => found,
                None => {
                    let ids: Vec<BlockStateId> = by_name
                        .get(name.as_str())
                        .map(Vec::as_slice)
                        .unwrap_or_default()
                        .to_vec();
                    let mut values: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
                    let mut rows = Vec::with_capacity(ids.len());
                    for &id in &ids {
                        let Some(state) = registry.state(id) else { continue };
                        let mut row = serde_json::Map::new();
                        for (key, value) in state.properties.iter() {
                            values.entry(key.clone()).or_default().insert(value.clone());
                            row.insert(key.clone(), Value::String(value.clone()));
                        }
                        rows.push(Value::Object(row));
                    }
                    let mut schema = serde_json::Map::new();
                    for (key, set) in values {
                        let listed: Vec<String> = set.into_iter().collect();
                        schema.insert(key, serde_json::json!({ "named": listed }));
                    }
                    log::error!(
                        "[RUSTALL] synthesized schema for {name}: {} states {} props",
                        rows.len(),
                        schema.len()
                    );
                    synthesized = serde_json::json!({"schema": schema, "states": rows});
                    &synthesized
                }
            };'''

PANIC_HOOK = r'''        // RUSTALL 微雕：把 panic 原文和文件行号写进日志。
        // 4.6.1 只挂了 catch_unwind，但崩溃发生在加载界面，钩子根本没跑；
        // 没有这条，屏幕上只会看到一个没有原因的闪退。
        {
            use std::sync::Once;
            static RUSTALL_HOOK: Once = Once::new();
            RUSTALL_HOOK.call_once(|| {
                let previous = std::panic::take_hook();
                std::panic::set_hook(Box::new(move |info| {
                    let location = info
                        .location()
                        .map(|l| format!("{}:{}", l.file(), l.line()))
                        .unwrap_or_default();
                    let message = info
                        .payload()
                        .downcast_ref::<&str>()
                        .map(|s| (*s).to_string())
                        .or_else(|| info.payload().downcast_ref::<String>().cloned())
                        .unwrap_or_default();
                    log::error!("[RUSTALL] panicked at {location}: {message}");
                    previous(info);
                }));
            });
        }
        declared.refusals = mod_api::__private::take_declaration_refusals(&context);'''

# --- 4.6.2 命名空间对齐 -------------------------------------------------
# 日志证据：6 个方块全部报
#   Sunrise: blockstate definition assets/minecraft/blockstates/carve_1_16.json not loaded
# 说明 catalog 把裸名当 minecraft: 命名空间去取文件；而 load_conditions 按
# mod id 写到了 assets/rustall_carve/blockstates/。两边对不上 -> 方块全没模型。
LC_OLD = '''            let own = format!("assets/{ns}/blockstates/{path}.json");
            if m.content.files.contains(&own) {
                continue;
            }
            let template = block.template.trim_start_matches("minecraft:");
            let vanilla = base.join(format!("assets/minecraft/blockstates/{template}.json"));
            overlay.write(&own, &fs::read(&vanilla)?)?;'''

LC_NEW = '''            let own = format!("assets/{ns}/blockstates/{path}.json");
            if m.content.files.contains(&own) {
                continue;
            }
            let template = block.template.trim_start_matches("minecraft:");
            let vanilla = base.join(format!("assets/minecraft/blockstates/{template}.json"));
            let bytes = fs::read(&vanilla)?;
            overlay.write(&own, &bytes)?;
            // RUSTALL 微雕：模型是按 registry 名去 assets/<ns>/blockstates/<名字>.json
            // 取的。声明用裸名时 ns 落成 minecraft（日志里就是
            // assets/minecraft/blockstates/carve_1_16.json not loaded），而这里
            // 默认按 mod id 写进了 assets/rustall_carve/ —— 对不上，方块就没有
            // 模型。裸名方块额外补一份到 minecraft 命名空间。
            if !block.id.contains(':') && ns != "minecraft" {
                overlay.write(&format!("assets/minecraft/blockstates/{path}.json"), &bytes)?;
            }'''

BYNAME_OLD = '''            let native_order: Vec<_> = by_name
                .get(name.as_str())'''

BYNAME_NEW = '''            let native_order: Vec<_> = by_name
                .get(name.as_str())
                .or_else(|| by_name.get(path))'''

DECL_OLD2 = "        declared.refusals = mod_api::__private::take_declaration_refusals(&context);"


def patch_log(path, anchor, lines, before=False):
    """Insert Rust lines next to an anchor unique in the file.

    before=True 插到锚点之前。锚点是闭包或函数的尾表达式时（例如
    Ok((render, item_renderer, item_defaults))），插到它后面会把返回值
    变成 ()，编译不过 —— 这个坑是本地 cargo check 抓出来的。
    """
    if not path.is_file():
        sys.exit("log patch: 文件不存在 (%s)" % path)
    text = path.read_text(encoding="utf-8")
    marker = lines[0].strip()
    if marker in text:
        print("%s: 日志已打过（跳过）" % path.name)
        return
    if text.count(anchor) != 1:
        sys.exit("%s: 日志锚点出现 %d 次，必须唯一" % (path.name, text.count(anchor)))
    joined = "\n".join(lines)
    block = (joined + "\n" + anchor) if before else (anchor + "\n" + joined)
    path.write_text(text.replace(anchor, block, 1), encoding="utf-8")
    print("%s: 日志已插入" % path.name)


def patch_file(path, old, new, label, marker):
    if not path.is_file():
        sys.exit("%s: 文件不存在 (%s)" % (label, path))
    text = path.read_text(encoding="utf-8")
    if marker in text:
        print("%s: 已打过（跳过）" % label)
        return
    if old not in text:
        sys.exit("%s: 锚点未找到" % label)
    if text.count(old) != 1:
        sys.exit("%s: 锚点出现 %d 次，必须唯一" % (label, text.count(old)))
    path.write_text(text.replace(old, new, 1), encoding="utf-8")
    print("%s: 已打补丁" % label)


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
    print("lib.rs: cfg_attr removed")

    game_rs = src / "crates/sunrise-client/src/game.rs"
    text = game_rs.read_text(encoding="utf-8")
    if CAMERA_OLD in text:
        text = text.replace(CAMERA_OLD, CAMERA_NEW, 1)
        print("game.rs: camera gate patched")
    elif CAMERA_NEW in text:
        print("game.rs: camera gate already patched")
    else:
        sys.exit("game.rs: camera gate anchor missing")
    if "rustall_state_at" not in text:
        text = text + HELPER
        print("game.rs: rustall_state_at appended")
    game_rs.write_text(text, encoding="utf-8")

    patch_file(
        src / "crates/sunrise-client/src/game/modding/mods/mod.rs",
        DECL_OLD, DECL_NEW, "mods/mod.rs", "rustall_carve:carve_1_16",
    )
    patch_file(
        src / "crates/sunrise-client-render/src/models.rs",
        CAT_OLD, CAT_NEW, "models.rs", "[RUSTALL] injecting schema",
    )
    patch_file(
        src / "crates/sunrise-client/src/mod_content/load_conditions.rs",
        LC_OLD, LC_NEW, "load_conditions.rs 命名空间对齐", "RUSTALL 微雕：模型是按 registry 名",
    )
    catalog = src / "crates/sunrise-client-render/src/models/catalog.rs"
    patch_file(catalog, BYNAME_OLD, BYNAME_NEW, "catalog.rs 裸名回退", "by_name.get(path)")
    patch_file(
        src / "crates/sunrise-client/src/game/modding/mods/mod.rs",
        DECL_OLD2, PANIC_HOOK, "mods/mod.rs panic hook", "static RUSTALL_HOOK",
    )
    patch_log(
        src / "crates/sunrise-client/src/game/runtime/resource_load.rs",
        "    let library = render.model_library.clone();",
        ['    log::error!("[RUSTALL] stage: item renderer starting");'],
    )
    patch_log(
        src / "crates/sunrise-client/src/game/runtime/resource_load.rs",
        "                Ok((render, item_renderer, item_defaults))",
        ['                log::error!("[RUSTALL] stage: item renderer ready");'],
        before=True,
    )
    patch_log(
        src / "crates/sunrise-client-render/src/assets.rs",
        "        let generation = GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;",
        ['        log::error!("[RUSTALL] stage: sprites finished");'],
    )
    patch_log(
        src / "crates/sunrise-client/src/item_render.rs",
        "        let prototypes = Arc::clone(item_data.prototypes()?);",
        ['        log::error!("[RUSTALL] stage: item prototypes");'],
    )
    patch_log(
        src / "crates/sunrise-client/src/game/runtime/resource_load.rs",
        '    log::info!("load core tables: {:.2}s", started.elapsed().as_secs_f32());',
        ['    log::error!("[RUSTALL] stage: core tables done");'],
    )
    patch_log(
        src / "crates/sunrise-client/src/game/runtime/resource_load.rs",
        '    let tables = Arc::new(startup::time("pack.mesh_tables", || {',
        ['    log::error!("[RUSTALL] stage: mesh tables next");'],
        before=True,
    )
    patch_log(
        src / "crates/sunrise-client/src/game/runtime/resource_load.rs",
        "    let mut pack = PackResources::assemble(",
        ['    log::error!("[RUSTALL] stage: pack assemble next");'],
        before=True,
    )
    patch_log(
        src / "crates/sunrise-client/src/game/runtime/resource_load.rs",
        '    log::info!("load pack tables: {:.2}s", started.elapsed().as_secs_f32());',
        ['    log::error!("[RUSTALL] stage: pack tables done");'],
    )
    patch_file(catalog, DIAG_OLD, DIAG_NEW, "catalog.rs diag", "[RUSTALL] blocks=")
    patch_file(catalog, FACT_OLD, FACT_NEW, "catalog.rs fallback", "[RUSTALL] synthesized schema")

    checks = [
        (src / "crates/sunrise-client/src/game/modding/mods/mod.rs", "carve_flag_void"),
        (src / "crates/sunrise-client-render/src/models.rs", "[RUSTALL] injecting schema"),
        (catalog, "[RUSTALL] blocks="),
        (catalog, "[RUSTALL] synthesized schema"),
        (src / "crates/sunrise-client/src/game.rs", "rustall_state_at"),
        (src / "crates/sunrise-client/src/mod_content/load_conditions.rs", "assets/minecraft/blockstates/{path}.json"),
        (src / "crates/sunrise-client-render/src/models/catalog.rs", "by_name.get(path)"),
        (src / "crates/sunrise-client/src/game/modding/mods/mod.rs", "static RUSTALL_HOOK"),
        (src / "crates/sunrise-client/src/game/runtime/resource_load.rs", "[RUSTALL] stage: item renderer ready"),
        (src / "crates/sunrise-client-render/src/assets.rs", "[RUSTALL] stage: sprites finished"),
        (src / "crates/sunrise-client/src/item_render.rs", "[RUSTALL] stage: item prototypes"),
    ]
    for path, marker in checks:
        if marker not in path.read_text(encoding="utf-8"):
            sys.exit("selfcheck failed: %s lacks %r" % (path.name, marker))
    print("selfcheck: 11/11 OK")


if __name__ == "__main__":
    main()