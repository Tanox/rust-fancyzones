//! `wm_app_ids.rs` 的单测：各窗口分组内部消息号两两互异，且都落在 `WM_APP` 起点之后。

use super::*;

/// 单个窗口分组：窗口名 + 该窗口登记的 (号, 常量名)。
type Group = (&'static str, Vec<(u32, &'static str)>);

fn groups() -> Vec<Group> {
    vec![
        (
            "本体主窗口",
            vec![
                (core::WM_APP_KB_KEY, "WM_APP_KB_KEY"),
                (core::WM_APP_DRAG_MOUSE, "WM_APP_DRAG_MOUSE"),
                (core::WM_APP_NEW_WINDOW, "WM_APP_NEW_WINDOW"),
                (core::WM_APP_CONFIG_CHANGED, "WM_APP_CONFIG_CHANGED"),
                (core::WM_APP_KB_UP, "WM_APP_KB_UP"),
                (core::WM_APP_FIND_MOUSE, "WM_APP_FIND_MOUSE"),
                (core::WM_APP_EDITOR_PARAMS, "WM_APP_EDITOR_PARAMS"),
                (core::WM_APP_FIND_MOUSE_CURSOR, "WM_APP_FIND_MOUSE_CURSOR"),
                (core::WM_APP_WIN_EVENT, "WM_APP_WIN_EVENT"),
            ],
        ),
        (
            "托盘隐藏消息窗口",
            vec![
                (tray::WM_TRAY, "WM_TRAY"),
                (tray::WM_OPEN_SETTINGS, "WM_OPEN_SETTINGS"),
                (tray::WM_UPDATE_CHECKED, "WM_UPDATE_CHECKED"),
                (tray::WM_UPDATE_APPLIED, "WM_UPDATE_APPLIED"),
                (tray::WM_ELEVATION_WARNING, "WM_ELEVATION_WARNING"),
            ],
        ),
        (
            "设置面板窗口",
            vec![
                (panel::WM_DIRTY, "WM_DIRTY"),
                (panel::WM_RETRANSLATE, "WM_RETRANSLATE"),
            ],
        ),
    ]
}

#[test]
fn each_window_group_has_distinct_ids() {
    for (window, items) in groups() {
        for (i, (id, name)) in items.iter().enumerate() {
            for (other, other_name) in &items[i + 1..] {
                assert_ne!(id, other, "{window} 的消息号冲突：{name} 与 {other_name}");
            }
        }
    }
}

#[test]
fn ids_stay_inside_app_range() {
    // WM_APP 起 0x3FFF 个号属于应用保留区（Windows 文档：WM_APP 0x8000 … 0xBFFF）。
    let limit = WM_APP + 0x3FFF;
    for (window, items) in &groups() {
        for (id, name) in items {
            assert!(*id > WM_APP, "{window} 的 {name} 未落在 WM_APP 之后");
            assert!(*id <= limit, "{window} 的 {name} 越出 WM_APP 保留区");
        }
    }
}

#[test]
fn core_group_matches_messages_registry() {
    // 本体主窗口的号段由 `fzcore\messages.rs` 定义，这里只做「两边数目一致」的哨兵：
    // 那边新增消息却没登记进本表时，这条断言不会失败，但 `messages.rs` 的互异断言仍生效；
    // 本表漏挂会让下面的号段检查缺项，故直接核 8 个。
    let (_, items) = &groups()[0];
    assert_eq!(items.len(), 9, "本体主窗口应登记 9 个消息号");
    let mut sorted: Vec<u32> = items.iter().map(|(id, _)| *id).collect();
    sorted.sort_unstable();
    assert_eq!(sorted.first().copied(), Some(WM_APP + 3));
    assert_eq!(sorted.last().copied(), Some(WM_APP + 11));
}
