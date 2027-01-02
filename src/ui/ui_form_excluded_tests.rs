//! 排除应用存盘格式的纯函数测试：解析容错与序列化往返。

use super::{join_apps, parse_apps};

fn names(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_string()).collect()
}

/// `\r` 分隔的旧格式按序拆开。
#[test]
fn parses_cr_separated() {
    assert_eq!(
        parse_apps("chrome.exe\rCode.exe"),
        names(&["chrome.exe", "Code.exe"])
    );
}

/// `\n` 与混用分隔符同样认（手工编辑过的配置常见）。
#[test]
fn parses_lf_and_mixed() {
    assert_eq!(
        parse_apps("chrome.exe\nCode.exe\r\nnotepad.exe\r"),
        names(&["chrome.exe", "Code.exe", "notepad.exe"])
    );
}

/// 空值与纯空白不产生条目，行首行尾空白被去掉。
#[test]
fn drops_blank_and_trims() {
    assert!(parse_apps("").is_empty());
    assert!(parse_apps("\r\n\r\n").is_empty());
    assert_eq!(parse_apps("  chrome.exe  "), names(&["chrome.exe"]));
}

/// 序列化用 `\r`（与上游写法一致），解析回来得到同一份列表。
#[test]
fn roundtrips_through_join() {
    let original = names(&["chrome.exe", "Code.exe"]);
    let raw = join_apps(&original);
    assert_eq!(raw, "chrome.exe\rCode.exe");
    assert_eq!(parse_apps(&raw), original);
}

/// 空列表序列化成空串，不会留下一个空行。
#[test]
fn empty_list_serializes_empty() {
    assert_eq!(join_apps(&[]), "");
    assert!(parse_apps(&join_apps(&[])).is_empty());
}
