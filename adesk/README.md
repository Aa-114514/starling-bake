# MT Harness（bin.mt.plugin.adesk）

在 MT 管理器里跑的一个 AI 助手插件：OpenAI 兼容接口 + MT 自带 MCP + 本地工具。

## 文件

| 文件 | 说明 |
|---|---|
| `adesk/bin.mt.plugin.adesk.mtp` | 插件本体，装到 MT 管理器即可 |
| `adesk/rhino-dex.jar` | 可选：内置 JS 引擎。**只有 MT 未暴露 Rhino 时才需要** |

## 安装

1. 下载 `bin.mt.plugin.adesk.mtp`
2. 用 MT 管理器打开它并安装
3. 打开插件设置 → 接口配置，填一个 OpenAI 兼容的地址 / Key / 模型名
4. 设置里点「开始」进聊天界面

## 内置 JS 引擎（可选）

插件优先复用 MT 自己带的 Rhino；部分环境拿不到，就手动导入：

1. 下载 `rhino-dex.jar`，放到手机 `/sdcard/MT2/rhino-dex.jar`
2. 设置 → 高级功能 → 内置 JS 引擎 → 点「导入引擎」
3. 回到该页应显示「可用（来源：私有 jar）」

注意：这必须是**含 `classes.dex` 的包**。Maven 上的 `rhino-1.7.14.jar` 是普通 jar，
`DexClassLoader` 读不了，直接用会报 `ClassNotFoundException`。

## 想自己编译

**MT 管理器本身不能编译 Java → dex**，它只有 smali ↔ dex 的反编译/回编译能力。要出 `.mtp` 需要：

- JDK 17
- Android SDK（compileSdk 36）
- Gradle 8.13
- MT 插件 v3 的 Gradle 插件

```
gradle packageReleaseMtp
```

产物在 `adesk/build/outputs/mt-plugin/bin.mt.plugin.adesk.mtp`。

## 版本

当前 `v11.16 / 216`。
