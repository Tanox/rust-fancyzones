//! 远端版本提示词条的单测：10 语言齐全且含 `{0}` 占位符。

use super::*;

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
