//! 布局名标签样式键的解析（从 `settings_load` 拆出以守单文件 200 行）：
//! 位置越界按上游「忽略取默认」，颜色非法回退默认色，字号/边距/时长按面板范围夹取。

use crate::store::Store;

use super::super::{parse_color, Settings};
use super::in_range_or;

/// 从 `settings.json` 读取布局名标签的位置、颜色、字号、边距与时长，写入 `cfg`。
pub(super) fn apply(cfg: &mut Settings, s: &Store) {
    let d = Settings::default();
    let color = |key: &str, fallback: (u8, u8, u8)| parse_color(&s.get_string(key, ""), fallback);
    let placement = s.get_int(
        "fancyzones_layoutNameLabelPlacement",
        d.layout_name_label_placement,
    );
    cfg.layout_name_label_enabled = s.get_bool(
        "fancyzones_layoutNameLabelEnabled",
        d.layout_name_label_enabled,
    );
    cfg.layout_name_label_placement = in_range_or(placement, 0, 6, d.layout_name_label_placement);
    cfg.layout_name_label_text_color = color(
        "fancyzones_layoutNameLabelTextColor",
        d.layout_name_label_text_color,
    );
    cfg.layout_name_label_background_color = color(
        "fancyzones_layoutNameLabelBackgroundColor",
        d.layout_name_label_background_color,
    );
    cfg.layout_name_label_font_size = s
        .get_int(
            "fancyzones_layoutNameLabelFontSize",
            d.layout_name_label_font_size,
        )
        .clamp(8, 128);
    cfg.layout_name_label_padding = s
        .get_int(
            "fancyzones_layoutNameLabelPadding",
            d.layout_name_label_padding,
        )
        .clamp(0, 64);
    cfg.layout_name_label_duration = s
        .get_int(
            "fancyzones_layoutNameLabelDuration",
            d.layout_name_label_duration,
        )
        .clamp(300, 10_000);
}
