//! 虚拟桌面 GUID 字节解析与格式化测试。

use super::*;

#[test]
fn guid_formats_like_null_guid() {
    assert_eq!(guid_to_string(GUID::zeroed()), NULL_GUID);
}

#[test]
fn guid_from_registry_bytes_is_little_endian() {
    let bytes = [
        0x04, 0x03, 0x02, 0x01, 0x06, 0x05, 0x08, 0x07, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
        0x10,
    ];
    let g = guid_from_bytes(&bytes).expect("16 bytes parse");
    assert_eq!(guid_to_string(g), "{01020304-0506-0708-090A-0B0C0D0E0F10}");
    assert!(guid_from_bytes(&bytes[..15]).is_none());
}

#[test]
fn desktop_list_parses_guid_chunks() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&[
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ]);
    bytes.extend_from_slice(&[
        0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ]);
    bytes.extend_from_slice(&[0xff, 0xee]);
    let ids: Vec<String> = guids_from_bytes(&bytes)
        .into_iter()
        .map(guid_to_string)
        .collect();
    assert_eq!(
        ids,
        vec![
            "{00000001-0000-0000-0000-000000000000}".to_string(),
            "{00000002-0000-0000-0000-000000000000}".to_string(),
        ]
    );
}

#[test]
fn current_is_cached_and_cache_can_be_reset() {
    reset_cache();
    let first = current();
    // TTL 内两次调用走同一份缓存
    assert_eq!(current(), first);
    // 清缓存后重新读注册表，结果仍应一致（桌面未切换）
    reset_cache();
    assert_eq!(current(), first);
}
