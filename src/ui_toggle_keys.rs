//! 自绘开关的创建顺序单一事实源：创建、回显与行内说明共用同一张表。

use crate::ui::{
    tooltip, APPEARANCE, DRAG, ID_AUTOSTART_TOGGLE, ID_TOGGLE_BASE, LABEL_TOGGLE, MISC_TOGGLES,
    SWITCH, WINDOW_BEHAVIOR,
};

/// 按 `Form::build` 创建顺序返回全部开关的设置键与默认值。
pub(in crate::ui) fn toggle_entries() -> Vec<(&'static str, bool)> {
    let mut entries = Vec::new();
    for group in [
        &DRAG[..],
        &WINDOW_BEHAVIOR[..],
        &SWITCH[..],
        &APPEARANCE[..],
    ] {
        entries.extend_from_slice(group);
    }
    entries.push(LABEL_TOGGLE);
    entries.extend_from_slice(&MISC_TOGGLES);
    entries
}

/// 第 `index` 个创建的开关对应哪个设置键（与 `toggle_entries()` 同序）。
pub(in crate::ui) fn toggle_setting(index: usize) -> Option<&'static str> {
    toggle_entries().get(index).map(|(key, _)| *key)
}

/// 按设置键反查开关默认值，供恢复后回显使用。
pub(in crate::ui) fn toggle_default(key: &str) -> bool {
    toggle_entries()
        .iter()
        .find(|(id, _)| *id == key)
        .map(|(_, default)| *default)
        .unwrap_or(false)
}

/// 控件 ID → 行内说明词条键（标题取控件文字）；未登记时返回 `None`，只画标题。
pub(in crate::ui) fn desc_key(ctrl_id: i32) -> Option<&'static str> {
    let id = usize::try_from(ctrl_id).ok()?;
    if id == ID_AUTOSTART_TOGGLE {
        return Some("tip_autostart");
    }
    tooltip::tip_key(toggle_setting(id.checked_sub(ID_TOGGLE_BASE)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creation_order_matches_setting_lookup() {
        let entries = toggle_entries();
        assert_eq!(entries.len(), 29);
        for (index, (key, default)) in entries.iter().enumerate() {
            assert_eq!(toggle_setting(index), Some(*key));
            assert_eq!(toggle_default(key), *default);
        }
        assert_eq!(toggle_setting(entries.len()), None);
        assert_eq!(desc_key(ID_AUTOSTART_TOGGLE as i32), Some("tip_autostart"));
    }

    /// `--get` 的布尔默认值必须与设置面板开关默认值一致（缺键时两处不能显示不同值）。
    #[test]
    fn cli_bool_defaults_match_toggle_defaults() {
        for key in crate::cli::GET_KEYS {
            let is_flag = !(key.ends_with("hotkey")
                || key.ends_with("opacity")
                || key.ends_with("Color")
                || key.ends_with("excluded_apps"));
            if is_flag {
                assert_eq!(
                    crate::cli::bool_default(key),
                    toggle_default(key),
                    "bool 默认值不一致：{key}"
                );
            }
        }
    }

    /// 开关与两个枚举下拉的文案键在简中词条表里都有翻译（界面不出现裸键名）。
    #[test]
    fn settings_labels_exist_in_chinese_table() {
        let mut keys: Vec<&'static str> = toggle_entries().iter().map(|(key, _)| *key).collect();
        for setting in [
            "fancyzones_overlappingZonesAlgorithm",
            "fancyzones_layoutNameLabelPlacement",
        ] {
            let opts = crate::ui::combo::options_for(setting).unwrap_or(&[]);
            assert!(!opts.is_empty(), "下拉缺选项：{setting}");
            keys.extend(opts.iter().map(|(key, _)| *key));
        }
        for key in keys {
            let text = crate::i18n::lookup(crate::i18n::Lang::ZhCn, key);
            assert!(!text.is_empty() && text != key, "缺少简中词条：{key}");
        }
    }
}
