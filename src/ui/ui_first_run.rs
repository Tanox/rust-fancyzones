//! 首次打开设置面板的一句话引导：只弹一次，看完写回标记，之后不再打扰。
//!
//! 标记是面板自己的状态（不是上游 FancyZones 设置项），因此不放 `settings_keys`
//! 的 `--set` 白名单，也不进设置页的表单控件。

use windows::Win32::UI::WindowsAndMessaging::MB_ICONINFORMATION;

use crate::i18n;
use crate::store::Store;

use super::Form;

/// `settings.json` 里记录「已看过首次引导」的属性名。
pub(super) const SEEN_KEY: &str = "fancyzones_firstRunSeen";

/// 诊断/自动化打开面板时不弹引导：`RUST_FANCYZONES_NO_FIRST_RUN` 取任意值即抑制。
const SUPPRESS_ENV: &str = "RUST_FANCYZONES_NO_FIRST_RUN";

impl Form {
    /// 首次打开时弹一次引导；写完标记之后再开面板就静默。
    pub(super) fn maybe_show_first_run(&mut self) {
        if !should_show(&self.data.store) || suppressed() {
            return;
        }
        // 提示语自带「保存后生效」等动作说明，一屏即可读完；标题复用应用名。
        self.notice(i18n::t("first_run_hint"), MB_ICONINFORMATION);
        mark_seen(&mut self.data.store);
    }
}

/// 没写过标记即视为首次；键缺失或不是布尔值时按「未看过」处理。
pub(super) fn should_show(store: &Store) -> bool {
    !store.get_bool(SEEN_KEY, false)
}

/// 写标记并落盘。`save` 在配置本身读坏时会拒绝覆盖，此时静默返回——
/// 下次打开再弹一次提示比覆盖用户配置安全。
fn mark_seen(store: &mut Store) {
    store.set_bool(SEEN_KEY, true);
    let _ = store.save();
}

/// 环境变量抑制开关（探针与截图脚本用）。
fn suppressed() -> bool {
    std::env::var_os(SUPPRESS_ENV).is_some()
}

#[cfg(test)]
#[path = "ui_first_run_tests.rs"]
mod tests;
