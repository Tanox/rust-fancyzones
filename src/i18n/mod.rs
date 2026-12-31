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
// `code`/`autonym`/偏好写入/运行时切换 API 由 T2 的托盘与面板入口调用；本阶段先豁免 dead_code。
#[allow(dead_code)]
mod lang;
mod lookup;
#[allow(dead_code)]
mod pref;
mod pt_a;
mod pt_b;
mod ru_a;
mod ru_b;
#[allow(dead_code)]
mod runtime;
mod tables;
mod zh_cn_a;
mod zh_cn_b;
mod zh_tw_a;
mod zh_tw_b;

// 门面重导出：测试与 T2 托盘/面板入口使用，T1 阶段库内调用点尚未接入。
#[allow(unused_imports)]
pub use lang::Lang;
#[allow(unused_imports)]
pub use lookup::{format_template, lookup, t, tf};
#[allow(unused_imports)]
pub use runtime::{apply, choice, lang, set, Choice};

#[cfg(test)]
mod pref_tests;
#[cfg(test)]
mod runtime_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_tables;
