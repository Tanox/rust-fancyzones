//! `--layout-hotkey` 参数解析与布局解析单测。

use super::*;

fn view(uuid: &str, name: &str) -> LayoutView {
    LayoutView {
        uuid: uuid.to_string(),
        name: name.to_string(),
        geometry: String::new(),
        applied_count: 0,
        applied_to: String::new(),
        zone_count: 1,
        show_spacing: true,
        spacing: 0,
        sensitivity_radius: 20,
        apply_type: "custom".to_string(),
    }
}

#[test]
fn parse_key_accepts_digits_and_removal_words() {
    assert_eq!(parse_key("0"), Ok(Some(0)));
    assert_eq!(parse_key(" 9 "), Ok(Some(9)));
    assert_eq!(parse_key("none"), Ok(None));
    assert_eq!(parse_key("OFF"), Ok(None));
    assert!(parse_key("10").is_err());
    assert!(parse_key("-1").is_err());
    assert!(parse_key("abc").is_err());
}

#[test]
fn resolve_prefers_uuid_then_name_case_insensitive() {
    let views = vec![
        view("{AAAA}", "Work"),
        view("{BBBB}", "Game"),
        view("{CCCC}", "Work"),
    ];
    assert_eq!(
        resolve(&views, "{bbbb}").map(|v| v.uuid.as_str()),
        Some("{BBBB}")
    );
    assert_eq!(
        resolve(&views, "game").map(|v| v.uuid.as_str()),
        Some("{BBBB}")
    );
    // 重名时取第一个
    assert_eq!(
        resolve(&views, "work").map(|v| v.uuid.as_str()),
        Some("{AAAA}")
    );
    assert!(resolve(&views, "missing").is_none());
}

#[test]
fn collect_tokens_reads_inline_and_plain_forms() {
    let args: Vec<String> = ["--layout-hotkey=Work", "1", "--set", "x=1"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(collect_tokens(&args, 0), vec!["Work", "1"]);
    let args: Vec<String> = ["--layout-hotkey", "Work", "2", "--get"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(collect_tokens(&args, 0), vec!["Work", "2"]);
}
