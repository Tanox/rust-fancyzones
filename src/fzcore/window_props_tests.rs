//! 窗口分区属性位掩码加解密测试。

use super::*;

#[test]
fn encode_and_decode_roundtrip_across_boundary() {
    let zones = [0usize, 1, 63, 64, 100];
    let (part1, part2) = encode(&zones);
    assert_eq!(part1, 1 | 1 << 1 | 1 << 63);
    assert_eq!(part2, 1 | 1 << (100 - 64));
    assert_eq!(decode(part1, part2), zones);
}

#[test]
fn encode_ignores_out_of_range_and_empty_is_zero() {
    let (part1, part2) = encode(&[128, 200]);
    assert_eq!((part1, part2), (0, 0));
    assert!(decode(0, 0).is_empty());
    assert_eq!(decode(0, 1u64 << 63), vec![127]);
    assert_eq!(decode(1u64 << 63, 0), vec![63]);
}
