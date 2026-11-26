# 把 RUSTALL微雕 编进 Starling APK

这个仓库只干一件事：用 GitHub Actions 跑官方的 `packaging/android/native_build.sh`，
把 `mods/rustall_tiles` 这个原生模组（mixin bundle）**编进游戏**，产出一个装上就能玩的 APK。

## 为什么不是「装个模组文件」

原生模组不是插件，它改的是游戏自己的函数，产物是**整个 `libhorizon_android.so`**。
官方文档原话：手机上不可能编（Rust + NDK 几个 G、要编几小时），所以 Starling 平时是「构建服务器编好、手机换库」。
这个仓库把「构建」搬到 GitHub 的 4 核机器上，**一次编进 APK**，于是：

- 不需要构建服务器
- 不需要在游戏里点「编译」
- 装上直接玩

## 用法

1. 新建一个仓库（public 或 private 都行），把本目录内容推上去
2. 进 Actions → `build-apk-with-mod` → Run workflow（push 到 main 也会自动跑）
3. 等 20–40 分钟，Artifacts 里下 `starling-rustall-tiles-arm64`
4. 里面是 `libhorizon_android.so` + `starling-*-arm64-v8a.apk`（debug key 已签名）
5. 卸掉旧 Starling，装这个 APK

## 仓库内容

```
starling-src.zip                     完整的 CN 改版源码（含 packaging/android/native_build.sh）
mods/rustall_tiles/                  原生模组 bundle
  ├── horizon-native.json
  └── mixins/rustall_tiles/
      ├── horizon-mixin.toml         注入点声明
      └── list.rs                    当前只登记「选项 > 模组」里的一行
.github/workflows/build-apk-with-mod.yml
```

## 这一版能编出什么、不能编出什么

**能**：APK 里带上这个模组，进游戏能在「选项 > 模组」看到一行 **RUSTALL微雕 1.0.0**。
**不能**：凿刻、4096 格微方块、自定义渲染——这些是 deep tier，代码还没写；
`list.rs` 目前只做「登记一行」，作用是把整条构建链路验证通。

## 可能会遇到的报错

| 现象 | 原因 | 处理 |
|---|---|---|
| `horizon-mixins` 装不上 | `horizon-rust/horizon-mixins` 拉不到 | 换镜像或改用预编译的 mixins CLI |
| 编译报 `no field xxx` / `no method` | 源码版本和模组写法对不上 | 按报错改 `list.rs` 或 `horizon-mixin.toml` |
| `native manifest and mixin identity/revision differ` | 两处 revision 不一致 | 让 `horizon-native.json` 与 `horizon-mixin.toml` 的 revision 相同 |
| APK 装不上 | 签名或 ABI 不符 | 确认 ABI=arm64-v8a、debug key 已生成 |
