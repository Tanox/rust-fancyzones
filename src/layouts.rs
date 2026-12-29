//! 布局视图：界面/命令行共用的布局列表（纯配置解析，跨平台共享）。

use crate::layout_parse;

#[derive(Clone)]
#[cfg_attr(not(windows), allow(dead_code))]
pub struct LayoutView {
    pub uuid: String,
    pub name: String,
    pub geometry: String,
    pub applied_count: usize,
    pub applied_to: String,
    pub zone_count: i32,
    pub show_spacing: bool,
    pub spacing: i32,
    pub sensitivity_radius: i32,
    /// 写进 `applied-layout.type` 的值：自定义布局一律 `custom`。
    pub apply_type: String,
}

/// 全部自定义布局的 uuid（与 `custom-layouts.json` 编辑器顺序一致）。
#[cfg_attr(not(windows), allow(dead_code))]
pub fn custom_layout_ids() -> Vec<String> {
    layout_parse::custom_views(&[])
        .into_iter()
        .map(|view| view.uuid)
        .collect()
}

pub fn list_views() -> Vec<LayoutView> {
    let applied = layout_parse::applied_labels();
    let mut result = layout_parse::custom_views(&applied);
    if result.is_empty() {
        result = layout_parse::default_views(&applied);
    }
    result.sort_by(|a, b| {
        b.applied_count
            .cmp(&a.applied_count)
            .then_with(|| a.name.cmp(&b.name))
    });
    result
}
