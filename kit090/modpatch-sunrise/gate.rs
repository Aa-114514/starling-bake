// has_world_render_hooks 的 RETURN 注入：让它恒真，世界几何驱动器才会被创建。
fn rustall_carve_gate(has: bool) -> bool {
    let _ = has;
    true
}
