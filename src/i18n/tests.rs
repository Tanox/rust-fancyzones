//! 语言枚举、LANGID/代码解析与查表行为的单元测试（数据驱动遍历 `Lang::ALL`）。

use super::lookup::lookup_in;
use super::*;

#[test]
fn detects_langid_primary_and_sublanguage() {
    assert_eq!(Lang::from_langid(0x0000), Lang::ZhCn);
    assert_eq!(Lang::from_langid(0x0804), Lang::ZhCn);
    assert_eq!(Lang::from_langid(0x1004), Lang::ZhCn); // zh-SG
    assert_eq!(Lang::from_langid(0x0404), Lang::ZhTw);
    assert_eq!(Lang::from_langid(0x0C04), Lang::ZhTw); // zh-HK
    assert_eq!(Lang::from_langid(0x1404), Lang::ZhTw); // zh-MO
    assert_eq!(Lang::from_langid(0x0409), Lang::En);
    assert_eq!(Lang::from_langid(0x0411), Lang::Ja);
    assert_eq!(Lang::from_langid(0x0412), Lang::Ko);
    assert_eq!(Lang::from_langid(0x0407), Lang::De);
    assert_eq!(Lang::from_langid(0x040C), Lang::Fr);
    assert_eq!(Lang::from_langid(0x0C0A), Lang::Es);
    assert_eq!(Lang::from_langid(0x040A), Lang::Es);
    assert_eq!(Lang::from_langid(0x0419), Lang::Ru);
    assert_eq!(Lang::from_langid(0x0416), Lang::Pt); // pt-BR
    assert_eq!(Lang::from_langid(0x0816), Lang::Pt); // pt-PT
    for unsupported in [0x041E, 0x042A, 0x0427] {
        assert_eq!(Lang::from_langid(unsupported), Lang::ZhCn); // th / vi / lt
    }
}

#[test]
fn parses_language_codes() {
    for lang in Lang::ALL {
        assert_eq!(Lang::from_code(lang.code()), Some(lang), "{}", lang.code());
    }
    let cases = [
        ("zh-CN", Lang::ZhCn),
        ("zh", Lang::ZhCn),
        ("zh-Hans", Lang::ZhCn),
        ("zh-SG", Lang::ZhCn),
        ("zh-TW", Lang::ZhTw),
        ("zh_Hant", Lang::ZhTw),
        ("zh-Hant-TW", Lang::ZhTw),
        ("zh-HK", Lang::ZhTw),
        ("zh-MO", Lang::ZhTw),
        (" en ", Lang::En),
        ("en-US", Lang::En),
        ("en-GB", Lang::En),
        (" ja-JP ", Lang::Ja),
        ("ko-KR", Lang::Ko),
        ("de-DE", Lang::De),
        ("de-AT", Lang::De),
        ("de-CH", Lang::De),
        ("fr-FR", Lang::Fr),
        ("fr-CA", Lang::Fr),
        ("es-ES", Lang::Es),
        ("es-MX", Lang::Es),
        ("ru-RU", Lang::Ru),
        ("pt-BR", Lang::Pt),
        ("pt-PT", Lang::Pt),
    ];
    for (code, expected) in cases {
        assert_eq!(Lang::from_code(code), Some(expected), "{code}");
    }
    for unknown in [
        "", "  ", "lt", "lt-LT", "th", "th-TH", "vi", "vi-VN", "xx-YY",
    ] {
        assert_eq!(Lang::from_code(unknown), None, "{unknown}");
    }
}

#[test]
fn all_languages_have_stable_indices_and_names() {
    assert_eq!(Lang::ALL.len(), 10);
    for (index, lang) in Lang::ALL.iter().enumerate() {
        assert_eq!(lang.as_u8() as usize, index, "{lang:?}");
        assert_eq!(Lang::from_u8(lang.as_u8()), *lang, "{lang:?}");
        assert!(!lang.code().is_empty(), "{lang:?}");
        assert!(!lang.autonym().is_empty(), "{lang:?}");
    }
    for index in 0..Lang::ALL.len() {
        assert_eq!(Lang::from_u8(index as u8), Lang::ALL[index]);
    }
    assert_eq!(Lang::from_u8(0xFF), Lang::ZhCn);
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
fn elevated_warning_keys_present_in_all_languages() {
    for lang in Lang::ALL {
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
    for lang in Lang::ALL {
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
    for lang in Lang::ALL {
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
    assert_eq!(
        lookup(Lang::ZhCn, "find_my_mouse_duration"),
        "静止判定（ms）"
    );
}

#[test]
fn update_remote_older_key_present_in_all_languages() {
    for lang in Lang::ALL {
        let text = lookup(lang, "update_remote_older");
        assert!(
            !text.is_empty() && text != "update_remote_older",
            "{lang:?} 缺少键"
        );
        assert!(text.contains("{0}"), "{lang:?} 缺少 {{0}} 占位符");
    }
    assert_eq!(
        lookup(Lang::ZhCn, "update_remote_older"),
        "远端最新发布 {0} 低于当前版本，尚未发布新版"
    );
    assert_eq!(
        lookup(Lang::ZhTw, "update_remote_older"),
        "遠端最新發布 {0} 低於目前版本，尚未發布新版"
    );
    assert_eq!(
        lookup(Lang::Ja, "update_remote_older"),
        "リモートの最新リリース {0} は現在のバージョンより古く、新しいリリースはまだ公開されていません。"
    );
}

#[test]
fn update_remote_newer_key_present_in_all_languages() {
    for lang in Lang::ALL {
        let text = lookup(lang, "update_remote_newer");
        assert!(
            !text.is_empty() && text != "update_remote_newer",
            "{lang:?} 缺少键"
        );
        assert!(text.contains("{0}"), "{lang:?} 缺少 {{0}} 占位符");
    }
    assert_eq!(
        lookup(Lang::ZhCn, "update_remote_newer"),
        "（远端最新稳定版 {0}）"
    );
    assert_eq!(
        lookup(Lang::ZhTw, "update_remote_newer"),
        "（遠端最新穩定版 {0}）"
    );
    assert_eq!(
        lookup(Lang::Ja, "update_remote_newer"),
        "（リモートの最新安定版 {0}）"
    );
}
