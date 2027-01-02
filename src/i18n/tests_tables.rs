//! 词条表结构性测试：10 语言键集一致、无重复无空值，以及语言切换相关新键。

use std::collections::HashSet;

use super::tables;
use super::*;

/// 10 语言键集的固定容量（251 旧键 + 3 个语言切换键 + 2 个远端版本提示键 + 1 个首次引导键 + 3 个排除应用列表键），防止悄悄删键凑行数。
const EXPECTED_KEYS: usize = 262;

/// 展开某语言的全部分片为有序键值列表。
fn entries(lang: Lang) -> Vec<(&'static str, &'static str)> {
    tables::parts(lang)
        .iter()
        .flat_map(|part| part.iter().copied())
        .collect()
}

#[test]
fn all_languages_have_identical_complete_keys() {
    let expected = entries(Lang::ZhCn);
    assert_eq!(expected.len(), EXPECTED_KEYS);
    let expected_keys: HashSet<&str> = expected.iter().map(|(key, _)| *key).collect();
    assert_eq!(expected_keys.len(), EXPECTED_KEYS, "简中表存在重复键");
    for lang in Lang::ALL {
        let pairs = entries(lang);
        assert_eq!(pairs.len(), EXPECTED_KEYS, "{lang:?} 词条数不一致");
        let mut keys: HashSet<&str> = HashSet::new();
        for (key, value) in &pairs {
            assert!(!value.is_empty(), "{lang:?} 的 {key} 为空");
            assert!(expected_keys.contains(key), "{lang:?} 出现多余词条 {key}");
            assert!(keys.insert(*key), "{lang:?} 存在重复键 {key}");
        }
        assert_eq!(keys.len(), EXPECTED_KEYS, "{lang:?} 缺键");
    }
}

#[test]
fn new_language_keys_present_in_all_languages() {
    for lang in Lang::ALL {
        for key in [
            "tray_menu_language",
            "group_language",
            "lang_system",
            "first_run_hint",
        ] {
            let value = lookup(lang, key);
            assert!(!value.is_empty(), "{lang:?} 缺少 {key}");
            assert_ne!(value, key, "{lang:?} 缺少 {key}");
        }
    }
}

/// 占位探针：关键界面词条必须区别于简中与英文（抓「复制占位没翻」）。
/// T1 覆盖已有真实文案的繁中/日文；T3 完成 6 张新表后把断言扩到全部 10 语言。
#[test]
fn translated_languages_have_own_text() {
    let probe = [
        "btn_save",
        "tray_menu_exit",
        "tray_menu_language",
        "lang_system",
    ];
    for lang in [Lang::ZhTw, Lang::Ja] {
        for key in probe {
            let value = lookup(lang, key);
            assert_ne!(
                value,
                lookup(Lang::ZhCn, key),
                "{lang:?} 的 {key} 与简中相同"
            );
            assert_ne!(value, lookup(Lang::En, key), "{lang:?} 的 {key} 与英文相同");
        }
    }
}
