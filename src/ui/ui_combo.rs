//! 设置面板枚举下拉：重叠判定算法（4 项）与布局名标签位置（7 项）的选项表、取值换算与填充。

use crate::w32;
use windows::Win32::Foundation::*;

use crate::i18n;
use crate::platform as p;

use super::Form;

/// 重叠判定算法：对齐上游 `OverlappingZonesAlgorithm`（Smallest 0 … ClosestCenter 3）。
pub(crate) const OVERLAP_OPTIONS: [(&str, i32); 4] = [
    ("opt_overlap_smallest", 0),
    ("opt_overlap_largest", 1),
    ("opt_overlap_positional", 2),
    ("opt_overlap_closest_center", 3),
];

/// 标签位置：对齐上游 `LayoutNameLabelPlacement`（TopLeft 0、TopCenter 1 … BottomRight 6）。
pub(crate) const PLACEMENT_OPTIONS: [(&str, i32); 7] = [
    ("opt_place_top_left", 0),
    ("opt_place_top_center", 1),
    ("opt_place_top_right", 2),
    ("opt_place_center", 3),
    ("opt_place_bottom_left", 4),
    ("opt_place_bottom_center", 5),
    ("opt_place_bottom_right", 6),
];

/// 两个枚举设置的默认值（与加载路径 `settings_load::in_range_or` 的上游默认一致）。
const OVERLAP_DEFAULT: i32 = 0;
const PLACEMENT_DEFAULT: i32 = 1;

/// 设置键 → 选项表；非枚举设置返回 `None`。
pub(crate) fn options_for(setting_key: &str) -> Option<&'static [(&'static str, i32)]> {
    match setting_key {
        "fancyzones_overlappingZonesAlgorithm" => Some(&OVERLAP_OPTIONS),
        "fancyzones_layoutNameLabelPlacement" => Some(&PLACEMENT_OPTIONS),
        _ => None,
    }
}

/// 设置键 → 默认值（越界或缺省时回落的值）；未知键显式返回 `None`。
pub(crate) fn default_for(setting_key: &str) -> Option<i32> {
    match setting_key {
        "fancyzones_overlappingZonesAlgorithm" => Some(OVERLAP_DEFAULT),
        "fancyzones_layoutNameLabelPlacement" => Some(PLACEMENT_DEFAULT),
        _ => None,
    }
}

/// 保存值 → 下拉下标：找不到该值时回落默认项下标（与加载路径的越界回落一致）。
pub(crate) fn index_of(opts: &[(&'static str, i32)], value: i32, default: i32) -> usize {
    let fallback = opts.iter().position(|(_, v)| *v == default).unwrap_or(0);
    opts.iter()
        .position(|(_, v)| *v == value)
        .unwrap_or(fallback)
}

/// 下拉下标 → 保存值：下标越界或该处无选项时回落默认值。
pub(crate) fn value_of(opts: &[(&'static str, i32)], index: usize, default: i32) -> i32 {
    opts.get(index).map(|(_, value)| *value).unwrap_or(default)
}

/// 用当前语言文案填满下拉并选中 `index`（越界由调用方先归一化）。
pub(crate) fn fill(combo: HWND, opts: &[(&'static str, i32)], index: usize) {
    w32::send(combo, w32::CB_RESETCONTENT, 0, 0);
    for (key, _) in opts {
        let text = p::wide(i18n::t(key));
        w32::send(combo, w32::CB_ADDSTRING, 0, text.as_ptr() as isize);
    }
    w32::send(combo, w32::CB_SETCURSEL, index, 0);
}

/// 读当前选中的保存值：未选中（`CB_ERR`）或下标越界时回落默认值。
pub(crate) fn get(combo: HWND, opts: &[(&'static str, i32)], default: i32) -> i32 {
    let index = w32::send(combo, w32::CB_GETCURSEL, 0, 0);
    if index < 0 {
        return default;
    }
    value_of(opts, index as usize, default)
}

impl Form {
    /// 保存枚举下拉：读选中项写回 Store，并把越界选值归位到默认项（回显与落盘一致）。
    pub(super) fn save_combos(&mut self) {
        for (id, combo) in &self.collections.combos {
            let opts = options_for(id).unwrap_or(&[]);
            let default = default_for(id).unwrap_or(OVERLAP_DEFAULT);
            let value = get(*combo, opts, default);
            self.data.store.set_int(id, value);
            let index = index_of(opts, value, default);
            w32::send(*combo, w32::CB_SETCURSEL, index, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_tables_follow_upstream_enum_order() {
        assert_eq!(OVERLAP_OPTIONS.len(), 4);
        assert_eq!(PLACEMENT_OPTIONS.len(), 7);
        let overlap: Vec<i32> = OVERLAP_OPTIONS.iter().map(|(_, v)| *v).collect();
        assert_eq!(overlap, vec![0, 1, 2, 3]);
        let place: Vec<i32> = PLACEMENT_OPTIONS.iter().map(|(_, v)| *v).collect();
        assert_eq!(place, vec![0, 1, 2, 3, 4, 5, 6]);
        // 上游 Center 是 3（TopLeft 0、TopCenter 1、TopRight 2、Center 3…BottomRight 6）
        assert_eq!(PLACEMENT_OPTIONS[3].0, "opt_place_center");
        assert_eq!(PLACEMENT_OPTIONS[6].0, "opt_place_bottom_right");
        assert_eq!(OVERLAP_OPTIONS[0].0, "opt_overlap_smallest");
    }

    #[test]
    fn index_and_value_round_trip_for_every_option() {
        for opts in [&OVERLAP_OPTIONS[..], &PLACEMENT_OPTIONS[..]] {
            for (index, (_, value)) in opts.iter().enumerate() {
                let default = value_of(opts, index, 0);
                assert_eq!(index_of(opts, *value, default), index);
                assert_eq!(value_of(opts, index_of(opts, *value, default), 0), *value);
            }
        }
    }

    #[test]
    fn out_of_range_values_fall_back_to_default_option() {
        assert_eq!(index_of(&OVERLAP_OPTIONS, -1, OVERLAP_DEFAULT), 0);
        assert_eq!(index_of(&OVERLAP_OPTIONS, 99, OVERLAP_DEFAULT), 0);
        assert_eq!(index_of(&PLACEMENT_OPTIONS, -1, PLACEMENT_DEFAULT), 1);
        assert_eq!(index_of(&PLACEMENT_OPTIONS, 7, PLACEMENT_DEFAULT), 1);
        assert_eq!(
            value_of(&OVERLAP_OPTIONS, 9, OVERLAP_DEFAULT),
            OVERLAP_DEFAULT
        );
        assert_eq!(value_of(&PLACEMENT_OPTIONS, 99, PLACEMENT_DEFAULT), 1);
        assert_eq!(value_of(&[], 0, PLACEMENT_DEFAULT), PLACEMENT_DEFAULT);
    }

    #[test]
    fn options_for_only_knows_the_two_enum_settings() {
        assert!(options_for("fancyzones_overlappingZonesAlgorithm").is_some());
        assert!(options_for("fancyzones_layoutNameLabelPlacement").is_some());
        assert!(options_for("fancyzones_layoutNameLabelFontSize").is_none());
        assert!(options_for("").is_none());
        assert_eq!(default_for("fancyzones_overlappingZonesAlgorithm"), Some(0));
        assert_eq!(default_for("fancyzones_layoutNameLabelPlacement"), Some(1));
        assert_eq!(default_for(""), None);
    }
}
