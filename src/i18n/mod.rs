//! 托盘与设置面板多语言：10 语言词条 + 应用内运行时切换，词条缺失回退简中。
//!
//! 探测优先级：`RUST_FANCYZONES_LANG`（强制覆盖）→ `language.json` 已保存偏好
//! → `GetUserDefaultUILanguage()` → 简中；运行时状态与偏好文件见 `runtime` / `pref`。

mod de_a;
mod de_b;
mod detect;
mod en_a;
mod en_b;
mod es_a;
mod es_b;
mod fr_a;
mod fr_b;
mod ja_a;
mod ja_b;
mod ko_a;
mod ko_b;
mod lang;
mod lookup;
mod pref;
mod pt_a;
mod pt_b;
mod ru_a;
mod ru_b;
mod runtime;
mod tables;
mod zh_cn_a;
mod zh_cn_b;
mod zh_tw_a;
mod zh_tw_b;

// 门面重导出：托盘/面板入口与测试统一走这里；`set`/`lookup`/`format_template`/`lang`
// 目前只有测试与内部诊断使用，故单独豁免未使用告警。
pub use lang::Lang;
#[allow(unused_imports)]
pub use lookup::{format_template, lookup};
pub use lookup::{t, tf};
pub use runtime::{apply, choice, Choice};
#[allow(unused_imports)]
pub use runtime::{lang, set};

#[cfg(test)]
mod pref_tests;
#[cfg(test)]
mod runtime_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_remote;
#[cfg(test)]
mod tests_tables;
