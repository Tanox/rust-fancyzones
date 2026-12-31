//! FNV-1a 64 位哈希：备份校验和与配置热加载指纹共用，保证算法口径一致。

/// 计算字节序列的 FNV-1a 64 位哈希（偏移基准 0xcbf29ce484222325，素数 0x100000001b3）。
// 消费者为备份校验（见 `backup_format`）与 Windows 的 `fzcore::watch`，非 Windows 释放构建下无调用方。
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::fnv1a64;

    #[test]
    fn basis_and_known_vectors() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
    }
}
