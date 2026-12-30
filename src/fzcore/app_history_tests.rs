//! 应用分区历史（app-zone-history.json）纯函数测试。

use windows::Win32::Foundation::RECT;

use super::sync::sync_in;
use super::*;
use crate::monitors::Monitor;

const VD_A: &str = "{11111111-1111-1111-1111-111111111111}";
const VD_B: &str = "{22222222-2222-2222-2222-222222222222}";
const VD_X: &str = "{33333333-3333-3333-3333-333333333333}";

fn monitor(name: &str, instance: &str, number: i32) -> MonitorGeom {
    MonitorGeom {
        handle: number as isize,
        monitor: Monitor {
            monitor: name.into(),
            instance: instance.into(),
            number,
            serial: String::new(),
            virtual_desktop: NULL_GUID.to_string(),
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

fn up(root: &mut Value, app: &str, m: &MonitorGeom, layout: &str, zones: &[usize], vd: &str) {
    upsert_in(root, app, m, layout, zones, vd);
}

fn lk(root: &Value, app: &str, m: &MonitorGeom, layout: &str, vd: &str) -> Option<Vec<usize>> {
    lookup_in(root, app, m, layout, vd)
}

#[test]
fn upsert_and_lookup_roundtrip() {
    let mut root = json!({ "app-zone-history": [], "other": 1 });
    let a = monitor("A", "inst-1", 1);
    let note = "C:\\Apps\\Note.exe";
    up(&mut root, note, &a, "{uuid-1}", &[1, 2], VD_A);
    assert_eq!(
        lk(&root, "c:\\apps\\note.exe", &a, "{UUID-1}", VD_A),
        Some(vec![1, 2])
    );

    // 同工作区换布局：覆盖旧记录，旧布局不再命中
    up(&mut root, note, &a, "{uuid-2}", &[0], VD_A);
    assert_eq!(lk(&root, note, &a, "{uuid-1}", VD_A), None);
    assert_eq!(lk(&root, note, &a, "{uuid-2}", VD_A), Some(vec![0]));

    // 其它显示器按设备身份区分
    let b = monitor("B", "inst-2", 2);
    assert_eq!(lk(&root, note, &b, "{uuid-2}", VD_A), None);
    up(&mut root, "C:\\Apps\\Two.exe", &b, "{uuid-2}", &[3], VD_A);
    assert_eq!(
        lk(&root, "C:\\Apps\\Two.exe", &b, "{uuid-2}", VD_A),
        Some(vec![3])
    );

    // 保留根节点其它字段与多个应用条目
    assert_eq!(root["other"], json!(1));
    assert_eq!(root["app-zone-history"].as_array().unwrap().len(), 2);
    // 未知应用无记录
    assert_eq!(lk(&root, "C:\\Apps\\Other.exe", &a, "{uuid-2}", VD_A), None);
    // AUMID 后缀作为应用键的一部分区分历史
    let aumid_app = "C:\\Apps\\Note.exe?Some.App";
    assert_eq!(lk(&root, aumid_app, &a, "{uuid-2}", VD_A), None);
    up(&mut root, aumid_app, &a, "{uuid-2}", &[5], VD_A);
    assert_eq!(lk(&root, aumid_app, &a, "{uuid-2}", VD_A), Some(vec![5]));
    assert_eq!(lk(&root, note, &a, "{uuid-2}", VD_A), Some(vec![0]));
}

#[test]
fn lookup_only_matches_same_virtual_desktop() {
    let mut root = json!({ "app-zone-history": [] });
    let a = monitor("A", "inst-1", 1);
    let note = "C:\\Apps\\Note.exe";
    up(&mut root, note, &a, "{uuid-1}", &[1], VD_A);
    // 另一个虚拟桌面查询不到 A 桌面的记录
    assert_eq!(lk(&root, note, &a, "{uuid-1}", VD_B), None);
    // 但在 B 桌面写入会新增一条独立设备记录，不覆盖 A 桌面
    up(&mut root, note, &a, "{uuid-1}", &[2], VD_B);
    assert_eq!(lk(&root, note, &a, "{uuid-1}", VD_A), Some(vec![1]));
    assert_eq!(lk(&root, note, &a, "{uuid-1}", VD_B), Some(vec![2]));
    let history = root["app-zone-history"][0]["history"].as_array().unwrap();
    assert_eq!(history.len(), 2);
}

#[test]
fn legacy_null_desktop_matches_any_and_upgrades_on_write() {
    let mut root = json!({ "app-zone-history": [] });
    let a = monitor("A", "inst-1", 1);
    let note = "C:\\Apps\\Note.exe";
    up(&mut root, note, &a, "{uuid-1}", &[4], NULL_GUID);
    assert_eq!(lk(&root, note, &a, "{uuid-1}", VD_B), Some(vec![4]));
    up(&mut root, note, &a, "{uuid-1}", &[6], VD_B);
    let history = root["app-zone-history"][0]["history"].as_array().unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["device"]["virtual-desktop"], json!(VD_B));
    assert_eq!(lk(&root, note, &a, "{uuid-1}", VD_B), Some(vec![6]));
}

#[test]
fn sync_relabels_last_used_desktop_and_prunes_expired() {
    let mut root = json!({ "app-zone-history": [] });
    let a = monitor("A", "inst-1", 1);
    up(&mut root, "C:\\Apps\\One.exe", &a, "{uuid-1}", &[1], VD_A);
    up(&mut root, "C:\\Apps\\Gone.exe", &a, "{uuid-1}", &[2], VD_X);
    up(
        &mut root,
        "C:\\Apps\\Legacy.exe",
        &a,
        "{uuid-1}",
        &[3],
        NULL_GUID,
    );

    // 当前桌面 B 无历史：把上次使用桌面 A 的条目改记为 B，清理已不存在的桌面 X
    let active = vec![VD_B.to_string()];
    assert!(sync_in(&mut root, VD_B, VD_A, &active));
    let one = "C:\\Apps\\One.exe";
    assert_eq!(lk(&root, one, &a, "{uuid-1}", VD_B), Some(vec![1]));
    assert_eq!(lk(&root, one, &a, "{uuid-1}", VD_A), None);
    assert_eq!(lk(&root, "C:\\Apps\\Gone.exe", &a, "{uuid-1}", VD_B), None);
    let legacy = lk(&root, "C:\\Apps\\Legacy.exe", &a, "{uuid-1}", VD_B);
    assert_eq!(legacy, Some(vec![3]));
    assert_eq!(root["app-zone-history"].as_array().unwrap().len(), 2);
    // 再同步一次已无改动
    assert!(!sync_in(&mut root, VD_B, VD_B, &active));
}

#[test]
fn sync_keeps_existing_current_desktop_history() {
    let mut root = json!({ "app-zone-history": [] });
    let a = monitor("A", "inst-1", 1);
    up(&mut root, "C:\\Apps\\One.exe", &a, "{uuid-1}", &[1], VD_A);
    up(&mut root, "C:\\Apps\\Two.exe", &a, "{uuid-1}", &[2], VD_B);
    // 当前桌面 B 已有历史：不把 A 的条目搬过来；A 仍在活动桌面列表里则保留
    let active = vec![VD_A.to_string(), VD_B.to_string()];
    assert!(!sync_in(&mut root, VD_B, VD_A, &active));
    let one = "C:\\Apps\\One.exe";
    assert_eq!(lk(&root, one, &a, "{uuid-1}", VD_A), Some(vec![1]));
    assert_eq!(lk(&root, one, &a, "{uuid-1}", VD_B), None);
}

#[test]
fn upsert_non_object_root_is_recoverable() {
    let mut root = json!([1, 2, 3]);
    let a = monitor("A", "inst-1", 1);
    upsert_in(&mut root, "C://Apps//One.exe", &a, "{uuid-1}", &[1], VD_A);
    assert_eq!(root, json!([1, 2, 3]));
}
