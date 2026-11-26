//! native_hooks::Game::native_mods：在「选项 > 模组」列出 RUSTALL微雕。
//!
//! 这一版的目的是证明链路可用，所以只登记一行；微雕的凿刻与渲染要另加注入点。

const ID: &str = "rustall_tiles";
const VERSION: &str = "1.0.0";

#[allow(non_snake_case)]
pub fn rustall_tiles_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    mods.push(crate::game::native_hooks::NativeMod {
        id: ID.into(),
        title: format!("RUSTALL微雕 {VERSION}"),
        description: "把原版方块凿成最多 4096 个小方块的微雕建筑系统，附带 200 种可上色的基础方块。".into(),
        keys: Vec::new(),
    });
}
