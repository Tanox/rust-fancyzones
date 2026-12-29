//! 应用分区历史（app-zone-history.json）纯函数测试。

use windows::Win32::Foundation::RECT;

use super::*;
use crate::monitors::Monitor;

fn monitor(name: &str, instance: &str, number: i32) -> MonitorGeom {
    MonitorGeom {
        handle: number as isize,
        monitor: Monitor {
            monitor: name.into(),
            instance: instance.into(),
            number,
            serial: String::new(),
            virtual_desktop: String::new(),
            device_name: name.into(),
            width: 1920,
            height: 1080,
            primary: number == 1,
        },
        work: RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        },
        dpi: 96,
    }
}

#[test]
fn upsert_and_lookup_roundtrip() {
    let mut root = json!({ "app-zone-history": [], "other": 1 });
    let a = monitor("A", "inst-1", 1);
    upsert_in(&mut root, "C:\\Apps\\Note.exe", &a, "{uuid-1}", &[1, 2]);
    assert_eq!(
        lookup_in(&root, "c:\\apps\\note.exe", &a, "{UUID-1}"),
        Some(vec![1, 2])
    );

    // 同工作区换布局：覆盖旧记录，旧布局不再命中
    upsert_in(&mut root, "C:\\Apps\\Note.exe", &a, "{uuid-2}", &[0]);
    assert_eq!(lookup_in(&root, "C:\\Apps\\Note.exe", &a, "{uuid-1}"), None);
    assert_eq!(
        lookup_in(&root, "C:\\Apps\\Note.exe", &a, "{uuid-2}"),
        Some(vec![0])
    );

    // 其它显示器按设备身份区分
    let b = monitor("B", "inst-2", 2);
    assert_eq!(lookup_in(&root, "C:\\Apps\\Note.exe", &b, "{uuid-2}"), None);
    upsert_in(&mut root, "C:\\Apps\\Two.exe", &b, "{uuid-2}", &[3]);
    assert_eq!(
        lookup_in(&root, "C:\\Apps\\Two.exe", &b, "{uuid-2}"),
        Some(vec![3])
    );

    // 保留根节点其它字段与多个应用条目
    assert_eq!(root["other"], json!(1));
    assert_eq!(root["app-zone-history"].as_array().unwrap().len(), 2);
    // 未知应用无记录
    assert_eq!(
        lookup_in(&root, "C:\\Apps\\Other.exe", &a, "{uuid-2}"),
        None
    );
}
