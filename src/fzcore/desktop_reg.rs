//! 虚拟桌面注册表辅助：二进制值读取与 GUID 字节转换（从 `desktop.rs` 拆出）。

use windows::core::{GUID, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY_CURRENT_USER, KEY_READ, REG_BINARY,
    REG_VALUE_TYPE,
};

use crate::platform;

/// 注册表二进制值体积上限：虚拟桌面相关值只有 GUID 列表（每项 16 字节），
/// 超过上限视为异常值，不按它分配内存（防止损坏/恶意值把进程拖垮）。
const MAX_VALUE_BYTES: usize = 4096;

/// 二进制值大小是否在允许范围内（抽成纯函数便于单测）。
fn size_within_limit(size: u32) -> bool {
    (size as usize) <= MAX_VALUE_BYTES
}

/// 注册表 `REG_BINARY` 值原始字节（键或值不存在时返回 `None`）。
pub(super) fn read_binary(key_path: &str, name: &str) -> Option<Vec<u8>> {
    // SAFETY: 键路径与值名两段宽串都是本栈帧的局部量，活到 `RegOpenKeyExW` / `RegQueryValueExW`
    // 返回；打开的键句柄在同一块里 `RegCloseKey` 收尾，输出缓冲按查询到的长度重新分配。
    unsafe {
        let (path, value) = (platform::wide(key_path), platform::wide(name));
        let mut key = Default::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            Some(0),
            KEY_READ,
            &mut key,
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let mut size = 0u32;
        let sized = RegQueryValueExW(
            key,
            PCWSTR(value.as_ptr()),
            None,
            None,
            None,
            Some(&mut size),
        );
        // 仅首次查询成功且 size>0 时才分配缓冲，避免无意义的大内存分配
        if sized != ERROR_SUCCESS || size == 0 || !size_within_limit(size) {
            let _ = RegCloseKey(key);
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        let mut kind = REG_VALUE_TYPE::default();
        let read = RegQueryValueExW(
            key,
            PCWSTR(value.as_ptr()),
            None,
            Some(&mut kind),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        );
        let _ = RegCloseKey(key);
        if read != ERROR_SUCCESS || kind != REG_BINARY || size == 0 {
            return None;
        }
        buf.truncate(size as usize);
        Some(buf)
    }
}

/// 注册表按小端 GUID 布局存的 16 字节。
pub(super) fn guid_from_bytes(bytes: &[u8]) -> Option<GUID> {
    let head: [u8; 16] = bytes.get(..16)?.try_into().ok()?;
    let d1 = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
    let d2 = u16::from_le_bytes([head[4], head[5]]);
    let d3 = u16::from_le_bytes([head[6], head[7]]);
    let d4: [u8; 8] = head[8..16].try_into().ok()?;
    Some(GUID::from_values(d1, d2, d3, d4))
}

/// 与 `NULL_GUID` 一致的 `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}` 大写格式。
pub(super) fn guid_to_string(g: GUID) -> String {
    let d = g.data4;
    format!(
        "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        g.data1, g.data2, g.data3, d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]
    )
}

pub(super) fn guids_from_bytes(bytes: &[u8]) -> Vec<GUID> {
    let (chunks, _) = bytes.as_chunks::<16>();
    chunks
        .iter()
        .filter_map(|chunk| guid_from_bytes(chunk))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_values_are_rejected() {
        assert!(size_within_limit(0));
        assert!(size_within_limit(16));
        assert!(size_within_limit(MAX_VALUE_BYTES as u32));
        assert!(!size_within_limit(MAX_VALUE_BYTES as u32 + 1));
        assert!(!size_within_limit(u32::MAX));
    }
}
