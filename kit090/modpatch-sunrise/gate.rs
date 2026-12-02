// has_world_render_hooks 的 RETURN 注入。
//
// 引擎用它决定要不要创建世界几何驱动器：
//   game.rs:  .filter(|_| self.has_world_render_hooks())
// 原实现查的是 mod_api 的注册表（listened(HookId::SubmitCustomGeometry)），
// 我们走 horizon-mixins 注入，不经过注册表，所以这里直接返回 true 打开闸门。
fn rustall_carve_gate(has: bool) -> bool {
    let _ = has;
    true
}
