#!/usr/bin/env python3
"""把控制中心里硬编码的英文字面量换成 lang::get("starling.hub.*")。

只处理 android_control_ui.rs 里形如
    ui.text(Face::..., 大小, x, y, 颜色, "English text")
的最后那个字符串参数，以及 draw_toggle_row 的标题参数。
替换是「改写最后一个字符串字面量」而不是全文 sed，避免误伤路径/图标名。
"""
import json, pathlib, re, sys

root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "src")
ui_path = root / "crates/horizon-client/src/android_control_ui.rs"
here = pathlib.Path(__file__).parent
mapping = json.loads((here / "zh_cn.controls.json").read_text(encoding="utf-8"))

def slug(s: str) -> str:
    return re.sub(r"[^a-z0-9]+", "_", s.lower()).strip("_")

keys = {en: "starling.hub." + slug(en) for en in mapping}

src = ui_path.read_text(encoding="utf-8")
before = src

# ui.text( ... , "English" )   — 最后一个参数是字符串字面量
def sub_text(m):
    en = m.group(2)
    if en not in keys:
        return m.group(0)
    return m.group(1) + '&crate::lang::get("' + keys[en] + '")' + m.group(3)

pattern = re.compile(r'(ui\.text\(\s*(?:[^()"]|"[^"]*")*?,\s*)"((?:[^"\\]|\\.){2,90})"(\s*,?\s*\))', re.S)
src, n_text = pattern.subn(sub_text, src)

# draw_toggle_row( ..., "Title", "Sub", ...) — 前两个字符串是标题与说明
def sub_toggle(m):
    head, title, mid, sub, tail = m.group(1), m.group(2), m.group(3), m.group(4), m.group(5)
    t = keys.get(title)
    s = keys.get(sub)
    if not t and not s:
        return m.group(0)
    tpart = '&crate::lang::get("' + t + '")' if t else '"' + title + '"'
    spart = '&crate::lang::get("' + s + '")' if s else '"' + sub + '"'
    return head + tpart + mid + spart + tail

tp = re.compile(r'(draw_toggle_row\(\s*[^,]+,\s*[^,]+,\s*)"((?:[^"\\]|\\.){2,90})"(\s*,\s*)"((?:[^"\\]|\\.){0,140})"(\s*,)', re.S)
src, n_toggle = tp.subn(sub_toggle, src)

ui_path.write_text(src, encoding="utf-8")
print(f"android_control_ui.rs: ui.text 替换 {n_text} 处，toggle 替换 {n_toggle} 处")
print(f"文件 {len(before)} -> {len(src)} 字符")
