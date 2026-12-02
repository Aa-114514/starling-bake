#!/usr/bin/env python3
"""去掉 Sunrise 里让 horizon-mixins 无法索引 game 子树的那个 cfg_attr。

crates/sunrise-client/src/lib.rs:
    #[cfg_attr(
        sunrise_parity_fixtures,
        allow(dead_code, unused_imports, unused_macros)
    )]
    pub mod game;

horizon-mixins 的 index::cfg_status() 遇到 cfg_attr 一律返回 Unknown，
于是 inherited_cfg = true 传给整棵子树，game.rs 及其下所有模块在索引里
都是 "unresolved cfg"，[[injection]] 和 [[module]] 全被拒。

这个属性只在 sunrise_parity_fixtures 这个灰度测试 feature 开启时才生效，
普通构建里什么都不做，删掉完全安全。

用法：python3 kit090/patch_world_geometry.py <src目录>
"""
import pathlib
import re
import sys

CFG_ATTR_GAME = re.compile(
    r"#\[cfg_attr\([^\]]*?\)\]\s*\n\s*pub mod game;"
)


def main() -> None:
    src = pathlib.Path(sys.argv[1]).resolve()
    lib = src / "crates/sunrise-client/src/lib.rs"
    if not lib.is_file():
        sys.exit("not a Sunrise checkout: %s" % src)
    text = lib.read_text(encoding="utf-8")
    patched, count = CFG_ATTR_GAME.subn("pub mod game;", text, count=1)
    if count != 1:
        sys.exit("pub mod game; with cfg_attr not found (%d)" % count)
    lib.write_text(patched, encoding="utf-8")
    print("lib.rs: pub mod game; 的 cfg_attr 已去掉")


if __name__ == "__main__":
    main()
