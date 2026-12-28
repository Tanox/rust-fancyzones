use super::*;

fn sample(display_id: &str, name: &str) -> Assignment {
    Assignment {
        display_id: display_id.to_string(),
        display_name: "主显示器（1728×1117）".to_string(),
        layout_uuid: "{F248EE92-5B97-4275-8BF9-4EFFE5096A7D}".to_string(),
        layout_name: name.to_string(),
        zones: vec![
            ZoneRect {
                left: 0.0,
                top: 0.0,
                right: 0.5,
                bottom: 1.0,
            },
            ZoneRect {
                left: 0.5,
                top: 0.0,
                right: 1.0,
                bottom: 0.5,
            },
            ZoneRect {
                left: 0.5,
                top: 0.5,
                right: 1.0,
                bottom: 1.0,
            },
        ],
    }
}

#[test]
fn roundtrip_serialize_parse() {
    let list = vec![sample("display-1", "主显示器（自定义）")];
    let json = serialize_list(&list);
    let parsed = parse_list(&json).expect("应能解析");
    assert_eq!(parsed.len(), 1);
    let entry = &parsed[0];
    assert_eq!(entry.display_id, "display-1");
    assert_eq!(entry.layout_uuid, "{F248EE92-5B97-4275-8BF9-4EFFE5096A7D}");
    assert_eq!(entry.zones.len(), 3);
    assert!((entry.zones[1].left - 0.5).abs() < 0.001);
    assert!((entry.zones[1].bottom - 0.5).abs() < 0.001);
}

#[test]
fn upsert_replaces_same_display_and_keeps_others() {
    let mut list = vec![sample("display-1", "旧布局"), sample("display-2", "保留")];
    upsert(&mut list, sample("display-1", "新布局"));
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].layout_name, "新布局");
    assert_eq!(list[1].layout_name, "保留");

    upsert(&mut list, sample("display-3", "新增"));
    assert_eq!(list.len(), 3);
    assert_eq!(list[2].display_id, "display-3");
}

#[test]
fn bad_input_is_rejected_gracefully() {
    assert!(parse_list("not json").is_none());
    assert!(parse_list("{}").is_none());
    assert!(parse_list("{\"applied-layouts\":\"x\"}").is_none());
    // 严格解析：缺字段的条目视为损坏，避免静默丢失绑定
    assert!(parse_list("{\"applied-layouts\":[{\"zones\":[]}]}").is_none());
    let parsed = parse_list("{\"applied-layouts\":[]}").unwrap();
    assert!(parsed.is_empty());
}

#[test]
fn strict_parse_rejects_partial_entry() {
    let list = vec![sample("display-1", "A"), sample("display-2", "B")];
    let json = serialize_list(&list);
    let broken = json.replacen(
        "\"display-id\": \"display-2\"",
        "\"display-id-bad\": \"x\"",
        1,
    );
    assert!(parse_list(&broken).is_none());
}
