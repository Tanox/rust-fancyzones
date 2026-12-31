//! `TargetMonitor` → `Monitor` 匹配单测（纯函数，不碰 HWND、不读盘）。

use super::{match_monitor, TargetMonitor};
use crate::monitors::Monitor;

fn monitor(name: &str, number: i32) -> Monitor {
    Monitor {
        monitor: name.to_string(),
        instance: name.to_string(),
        number,
        serial: String::new(),
        virtual_desktop: String::new(),
        device_name: name.to_string(),
        width: 1920,
        height: 1080,
        primary: number == 1,
    }
}

fn target(name: &str, number: i32) -> TargetMonitor {
    TargetMonitor {
        label: format!("{name} #{number}"),
        name: name.to_string(),
        number,
        work_w: 1920,
        work_h: 1040,
    }
}

#[test]
fn matches_by_name_and_number_first() {
    let list = [monitor(r"\\.\DISPLAY1", 1), monitor(r"\\.\DISPLAY2", 2)];
    let hit = match_monitor(&target(r"\\.\DISPLAY2", 2), &list).expect("应命中第二台");
    assert_eq!(hit.number, 2);
}

#[test]
fn falls_back_to_name_when_number_changed() {
    // 显示器重排后序号变了，仍应按设备名找回同一台
    let list = [monitor(r"\\.\DISPLAY1", 3)];
    let hit = match_monitor(&target(r"\\.\DISPLAY1", 1), &list).expect("应退化为按设备名命中");
    assert_eq!(hit.monitor, r"\\.\DISPLAY1");
}

#[test]
fn unknown_target_matches_nothing() {
    let list = [monitor(r"\\.\DISPLAY1", 1)];
    assert!(match_monitor(&TargetMonitor::default(), &list).is_none());
    assert!(match_monitor(&target("?", 0), &list).is_none());
    assert!(match_monitor(&target(r"\\.\DISPLAY9", 9), &list).is_none());
}
