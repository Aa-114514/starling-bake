// listened 的 RETURN 注入。
//
// has_world_render_hooks() 查的是 mod_api::__private::listened(HookId::SubmitCustomGeometry)，
// 而 listened 读的是 mod-host 注册表；我们走注入，不经过注册表。
// 直接让它返回 true，世界几何驱动器才会被创建。
//
// 副作用：其它 hook 也视为"有订阅者"，只是多走一次空派发，不会 panic。
fn rustall_carve_gate(hook: mod_api::HookId, listened: bool) -> bool {
    let _ = (hook, listened);
    true
}
