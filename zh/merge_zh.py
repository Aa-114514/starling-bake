#!/usr/bin/env python3
"""把中文补丁并进 zh_cn.json（CI 用）。

与本地 merge-zh.js 同样的规则：
  - 补丁里的键必须已经存在于 en_us.json（拼错就报错退出）
  - 覆盖 zh_cn.json 里同名的值
  - 原有键的顺序不变，新键追加在后面
"""
import json, pathlib, sys

src = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "src")
lang = src / "crates/horizon-client/assets/horizon/lang"
zh_path = lang / "zh_cn.json"
en_path = lang / "en_us.json"
here = pathlib.Path(__file__).parent

def read(p):
    return json.loads(p.read_text(encoding="utf-8-sig"))

zh = read(zh_path)
en = read(en_path)
before = list(zh.keys())

for name in ("zh_cn.starling.json", "zh_cn.horizon.json", "zh_cn.splitscreen.json"):
    add = read(here / name)
    typo = [k for k in add if k not in en]
    if typo:
        print(f"{name}: 这些键不在 en_us.json 里：", file=sys.stderr)
        for k in typo:
            print("  " + k, file=sys.stderr)
        sys.exit(1)
    zh.update(add)

after = list(zh.keys())
kept = [k for k in after if k in before]
if kept != before:
    print("原有键的顺序被打乱了", file=sys.stderr)
    sys.exit(1)

zh_path.write_text(json.dumps(zh, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
missing = [k for k in en if k not in zh]
print(f"键：{len(before)} → {len(after)}；en_us 里仍缺 {len(missing)}")
