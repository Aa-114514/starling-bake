#!/usr/bin/env python3
"""把简体中文补全进 Sunrise 的 Starling 界面语言表。

Preview 里 crates/sunrise-client/assets/sunrise/lang/zh_cn.json 已有 59 KB
（Minecraft 原生文本翻译完整），缺的是 Starling 自有界面：
  crates/starling-platform/assets/lang/zh_cn.json  —— en_us 320 键，仅 1 条已译
  crates/sunrise-discord/assets/lang/zh_cn.json    —— 少量
  crates/sunrise-reconnect/assets/lang/zh_cn.json  —— 少量

做法：用 kit090/zh_extra.json（手译）+ kit090/zh_cn_from_upstream.json
（取自 wenrongxx/starling-zh-cn，MIT）合并成完整 zh_cn.json，
只保留 en_us 里真实存在的键，其余键原样保留。

用法：python3 kit090/apply_zh_cn.py <src目录>
"""
import json
import pathlib
import sys

# 需要补全的 (语言目录, 是否只补缺)
TARGETS = [
    "crates/starling-platform/assets/lang",
    "crates/sunrise-discord/assets/lang",
    "crates/sunrise-reconnect/assets/lang",
]


def load(path: pathlib.Path) -> dict:
    if not path.is_file():
        return {}
    try:
        return json.loads(path.read_text(encoding="utf-8-sig"))
    except Exception as exc:  # noqa: BLE001
        print("  ! skip %s (%s)" % (path, exc))
        return {}


def main() -> None:
    src = pathlib.Path(sys.argv[1]).resolve()
    roots = [pathlib.Path(p) for p in sys.argv[2:]]

    merged: dict[str, str] = {}
    used = []
    for root in roots:
        data = load(root)
        if data:
            merged.update({k: v for k, v in data.items() if isinstance(v, str)})
            used.append("%s (%d)" % (root.name, len(data)))
    if not merged:
        sys.exit("no translation source given")

    total_added = 0
    for rel in TARGETS:
        d = src / rel
        en = load(d / "en_us.json")
        if not en:
            print("  ! %s has no en_us.json" % rel)
            continue
        zh = load(d / "zh_cn.json")
        before = len(zh)
        # 只补 en_us 里有的键；已译的不覆盖
        for key, value in merged.items():
            if key in en and key not in zh:
                zh[key] = value
        zh = {k: zh[k] for k in en if k in zh}  # 只留 en_us 的键，保持顺序
        (d / "zh_cn.json").write_text(
            json.dumps(zh, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )
        added = len(zh) - before
        total_added += added
        print("  %-52s %3d -> %3d  (+%d / en_us %d)" % (rel, before, len(zh), added, len(en)))

    print("sources: " + ", ".join(used))
    print("zh_cn: +%d entries" % total_added)


if __name__ == "__main__":
    main()
