//! 首次引导的判定与写回：不起窗口，只验证「缺省弹 / 看过不弹 / 写回后不弹」。

use crate::store::Store;

use super::{should_show, SEEN_KEY};

/// 空配置（没有该键）视为首次。
#[test]
fn missing_key_counts_as_first_run() {
    let store = Store::from_text(r#"{"properties":{}}"#).expect("空配置应可解析");
    assert!(should_show(&store));
}

/// 标记为 true 后不再弹。
#[test]
fn seen_flag_disables_hint() {
    let store = Store::from_text(&format!(
        r#"{{"properties":{{"{SEEN_KEY}":{{"value":true}}}}}}"#
    ))
    .expect("带标记的配置应可解析");
    assert!(!should_show(&store));
}

/// 标记写成字符串 "true"（旧配置手改）也算看过，不再弹。
#[test]
fn string_true_is_respected() {
    let store = Store::from_text(&format!(
        r#"{{"properties":{{"{SEEN_KEY}":{{"value":"true"}}}}}}"#
    ))
    .expect("字符串形式应可解析");
    assert!(!should_show(&store));
}

/// 标记值不合法（数字）时回落到「未看过」，宁可多弹一次也不吞掉引导。
#[test]
fn invalid_value_falls_back_to_first_run() {
    let store = Store::from_text(&format!(
        r#"{{"properties":{{"{SEEN_KEY}":{{"value":1}}}}}}"#
    ))
    .expect("数字形式应可解析");
    assert!(should_show(&store));
}

/// 用户其它设置不受影响：写标记只加一个键。
#[test]
fn other_keys_are_preserved() {
    let mut store =
        Store::from_text(r#"{"properties":{"fancyzones_shiftDrag":{"value":true}}}"#).unwrap();
    store.set_bool(SEEN_KEY, true);
    assert!(!should_show(&store));
    assert!(store.get_bool("fancyzones_shiftDrag", false));
}
