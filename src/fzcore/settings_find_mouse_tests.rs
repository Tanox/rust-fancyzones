//! 寻找鼠标指针设置键的读取单测（从 `settings_tests.rs` 拆出以守单文件行数）。

use super::*;
use crate::store::Store;
use serde_json::json;

fn store_with(entries: &[(&str, serde_json::Value)]) -> Store {
    let mut props = serde_json::Map::new();
    for (key, value) in entries {
        props.insert((*key).into(), json!({ "value": value }));
    }
    let root = json!({ "name": "FancyZones", "version": "1.0", "properties": props });
    Store::from_text(&root.to_string()).unwrap()
}

#[test]
fn find_my_mouse_defaults_on_and_reads_config() {
    // 默认开启（缺键时 true）
    let s = Settings::from_store(&store_with(&[]));
    assert!(s.find_my_mouse);
    // 显式关闭后读回 false，重新开启读回 true
    let off = store_with(&[("find_my_mouse", json!(false))]);
    assert!(!Settings::from_store(&off).find_my_mouse);
    let on = store_with(&[("find_my_mouse", json!(true))]);
    assert!(Settings::from_store(&on).find_my_mouse);
    // 默认值本身也必须是 true（面板开关与 i18n 的默认态以此为准）
    assert!(Settings::default().find_my_mouse);
}

#[test]
fn find_my_mouse_tuning_defaults_and_ranges() {
    let d = Settings::default();
    assert_eq!((d.find_my_mouse_zoom, d.find_my_mouse_duration), (300, 250));
    assert!(!d.find_my_mouse_glow);
    // 合法值照读
    let tuned = store_with(&[
        ("find_my_mouse_zoom", json!(300)),
        ("find_my_mouse_duration", json!(800)),
        ("find_my_mouse_glow", json!(false)),
    ]);
    let s = Settings::from_store(&tuned);
    assert_eq!((s.find_my_mouse_zoom, s.find_my_mouse_duration), (300, 800));
    assert!(
        Settings::from_store(&store_with(&[("find_my_mouse_glow", json!(true))]))
            .find_my_mouse_glow
    );
    // 越界值忽略并回落默认（与 algorithm / opacity 同一套语义）
    let wild = store_with(&[
        ("find_my_mouse_zoom", json!(9000)),
        ("find_my_mouse_duration", json!(-5)),
    ]);
    let w = Settings::from_store(&wild);
    assert_eq!((w.find_my_mouse_zoom, w.find_my_mouse_duration), (300, 250));
}
