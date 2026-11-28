#!/usr/bin/env python3
"""把中文补丁并进 zh_cn.json（CI 用）。

规则（照本地 merge-zh.js）：
  - 补丁里的键必须存在于 en_us.json（拼错就报错退出）
  - 覆盖 zh_cn.json 里同名的值
  - 原有键的顺序不变

额外一步：zh_cn.controls.json 是「控制中心硬编码英文」的键表，
它的键在原版 en_us.json 里当然没有。所以先把这些键按英文原文写进
en_us.json，再参与正常合并 —— 这样两条语言文件始终对齐。
"""
import json, pathlib, re, sys

src = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "src")
lang = src / "crates/horizon-client/assets/horizon/lang"
zh_path = lang / "zh_cn.json"
en_path = lang / "en_us.json"
here = pathlib.Path(__file__).parent

def read(p):
    return json.loads(p.read_text(encoding="utf-8-sig"))

def slug(s):
    return re.sub(r"[^a-z0-9]+", "_", s.lower()).strip("_")

zh = read(zh_path)
en = read(en_path)

# 1) 控制中心的键：英文原文进 en_us，中文进 zh
controls = read(here / "zh_cn.controls.json")
for original, chinese in controls.items():
    key = "starling.hub." + slug(original)
    en.setdefault(key, original)
    zh[key] = chinese

before = list(zh.keys())

# 2) 其余三个补丁照常合并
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

en_path.write_text(json.dumps(en, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
zh_path.write_text(json.dumps(zh, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
missing = [k for k in en if k not in zh]
print(f"en {len(en)} 键 / zh {len(after)} 键；en_us 里仍缺 {len(missing)}")
