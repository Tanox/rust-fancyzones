//! 多语言词条表的单元测试（与 mod.rs 分开以控制单文件行数）。

use super::*;

#[test]
fn detects_langid_primary_and_sublanguage() {
    assert_eq!(Lang::from_langid(0x0804), Lang::ZhCn);
    assert_eq!(Lang::from_langid(0x1004), Lang::ZhCn); // zh-SG
    assert_eq!(Lang::from_langid(0x0404), Lang::ZhTw);
    assert_eq!(Lang::from_langid(0x0C04), Lang::ZhTw); // zh-HK
    assert_eq!(Lang::from_langid(0x1404), Lang::ZhTw); // zh-MO
    assert_eq!(Lang::from_langid(0x0409), Lang::En);
    assert_eq!(Lang::from_langid(0x0411), Lang::Ja);
    assert_eq!(Lang::from_langid(0x0000), Lang::ZhCn);
}

#[test]
fn parses_language_codes() {
    assert_eq!(Lang::from_code("zh-CN"), Some(Lang::ZhCn));
    assert_eq!(Lang::from_code("zh_Hant"), Some(Lang::ZhTw));
    assert_eq!(Lang::from_code("en"), Some(Lang::En));
    assert_eq!(Lang::from_code(" ja-JP "), Some(Lang::Ja));
    assert_eq!(Lang::from_code("ko-KR"), None);
}

#[test]
fn falls_back_to_simplified_chinese() {
    assert_eq!(
        lookup_in("tray_menu_exit", &[]),
        lookup(Lang::ZhCn, "tray_menu_exit")
    );
    assert_eq!(lookup(Lang::ZhCn, "__not_a_key__"), "__not_a_key__");
}

#[test]
fn formats_placeholders_safely() {
    assert_eq!(
        format_template("已套用「{0}」到 {1} #{2}（{3}）", &["主显示器", "HPN", "3"]),
        "已套用「主显示器」到 HPN #3（{3}）"
    );
    assert_eq!(format_template("50% {unknown}", &["x"]), "50% {unknown}");
    assert_eq!(format_template("no placeholder", &[]), "no placeholder");
}

#[test]
fn all_languages_have_identical_complete_keys() {
    let expected = zh_cn::PAIRS;
    assert!(!expected.is_empty());
    for (lang, pairs) in [
        (Lang::ZhCn, zh_cn::PAIRS),
        (Lang::ZhTw, zh_tw::PAIRS),
        (Lang::En, en::PAIRS),
        (Lang::Ja, ja::PAIRS),
    ] {
        let keys: Vec<&str> = pairs.iter().map(|(k, _)| *k).collect();
        assert_eq!(keys.len(), expected.len(), "{lang:?} 词条数不一致");
        for (key, value) in pairs {
            assert!(!value.is_empty(), "{lang:?} 的 {key} 为空");
            assert!(
                expected.iter().any(|(k, _)| k == key),
                "{lang:?} 出现多余词条 {key}"
            );
        }
        let unique: std::collections::HashSet<&str> = keys.iter().copied().collect();
        assert_eq!(unique.len(), keys.len(), "{lang:?} 存在重复键");
    }
}

#[test]
fn elevated_warning_keys_present_in_all_languages() {
    for lang in [Lang::ZhCn, Lang::ZhTw, Lang::En, Lang::Ja] {
        for key in [
            "enable_warnings_elevated_apps",
            "tip_elevated_warnings",
            "elevated_warn_dismiss",
        ] {
            assert!(!lookup(lang, key).is_empty(), "{lang:?} 缺少 {key}");
            assert_ne!(lookup(lang, key), key, "{lang:?} 缺少 {key}");
        }
    }
    assert_eq!(lookup(Lang::ZhCn, "elevated_warn_dismiss"), "不再提示");
}

#[test]
fn editor_cards_keys_present_in_all_languages() {
    for lang in [Lang::ZhCn, Lang::ZhTw, Lang::En, Lang::Ja] {
        for key in [
            "editor_templates",
            "editor_cards_hint",
            "editor_applied_to",
            "editor_apply_failed",
            "editor_no_monitor",
        ] {
            assert!(!lookup(lang, key).is_empty(), "{lang:?} 缺少 {key}");
            assert_ne!(lookup(lang, key), key, "{lang:?} 缺少 {key}");
        }
    }
    assert_eq!(lookup(Lang::ZhCn, "editor_templates"), "布局模板");
}

#[test]
fn find_my_mouse_keys_present_in_all_languages() {
    for lang in [Lang::ZhCn, Lang::ZhTw, Lang::En, Lang::Ja] {
        for key in [
            "find_my_mouse",
            "tip_find_my_mouse",
            "find_my_mouse_zoom",
            "find_my_mouse_duration",
            "find_my_mouse_glow",
            "tip_find_my_mouse_glow",
        ] {
            assert!(!lookup(lang, key).is_empty(), "{lang:?} 缺少 {key}");
            assert_ne!(lookup(lang, key), key, "{lang:?} 缺少 {key}");
        }
    }
    // 繁体用台湾用语
    assert_eq!(lookup(Lang::ZhTw, "find_my_mouse"), "搖晃滑鼠時放大指標");
    assert_eq!(lookup(Lang::ZhCn, "find_my_mouse_zoom"), "放大倍数（%）");
    assert_eq!(lookup(Lang::ZhCn, "find_my_mouse_duration"), "动画时长（ms）");
}
