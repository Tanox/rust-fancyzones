// 生成 RT_VERSION（VS_VERSION_INFO）资源，供资源管理器属性页显示版本与产品信息。
// 布局参照 Windows 文档：VS_VERSIONINFO → VS_FIXEDFILEINFO + StringFileInfo + VarFileInfo。

const VS_FFI_SIGNATURE: u32 = 0xFEEF_04BD;
const VS_FFI_STRUCVERSION: u32 = 0x0001_0000;
const VS_FFI_FILEFLAGSMASK: u32 = 0x0000_003F;
const VOS_NT_WINDOWS32: u32 = 0x0004_0004;
const VFT_APP: u32 = 0x0000_0001;
/// 语言 0x0409（英语-美国）+ 代码页 0x04B0（Unicode）
const LANG_CODEPAGE: u32 = 0x0409_04B0;

/// 按 `a.b.c` 语义版本生成完整的 VS_VERSIONINFO 资源数据。
pub fn build(version: &str) -> Vec<u8> {
    let mut parts = version
        .split('.')
        .map(|s| s.parse::<u32>().unwrap_or(0))
        .chain(std::iter::repeat(0));
    let (major, minor, patch, build) = (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    );
    let full = format!("{major}.{minor}.{patch}.{build}");

    let mut fixed = Vec::with_capacity(52);
    let words: [u32; 13] = [
        VS_FFI_SIGNATURE,
        VS_FFI_STRUCVERSION,
        (major << 16) | minor,
        (patch << 16) | build,
        (major << 16) | minor,
        (patch << 16) | build,
        VS_FFI_FILEFLAGSMASK,
        0,
        VOS_NT_WINDOWS32,
        VFT_APP,
        0,
        0,
        0,
    ];
    for w in words {
        fixed.extend_from_slice(&w.to_le_bytes());
    }

    let strings = [
        ("CompanyName", "FancyZones Standalone"),
        ("FileDescription", "FancyZones Standalone"),
        ("FileVersion", full.as_str()),
        ("InternalName", "FancyZonesTray"),
        ("LegalCopyright", "MIT License"),
        ("OriginalFilename", "FancyZonesTray.exe"),
        ("ProductName", "FancyZones Standalone"),
        ("ProductVersion", full.as_str()),
    ];
    let mut entries = Vec::new();
    for (key, value) in strings {
        let value_utf16 = utf16(value);
        entries.extend(block(value_utf16.len() as u16, 1, key, &value_utf16, &[]));
    }
    let table = block(0, 1, &format!("{LANG_CODEPAGE:08x}"), &[], &entries);
    let string_info = block(0, 1, "StringFileInfo", &[], &table);
    let translation = block(4, 0, "Translation", &LANG_CODEPAGE.to_le_bytes(), &[]);
    let var_info = block(0, 1, "VarFileInfo", &[], &translation);

    let mut children = string_info;
    children.extend_from_slice(&var_info);
    block(52, 0, "VS_VERSION_INFO", &fixed, &children)
}

/// UTF-16LE 字节（含结尾 NUL）。
fn utf16(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity((text.len() + 1) * 2);
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

/// 一个版本资源块：头（wLength/wValueLength/wType + 以 NUL 结尾的 key）、value、children，均 4 字节对齐。
fn block(value_len: u16, kind: u16, key: &str, value: &[u8], children: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&value_len.to_le_bytes());
    out.extend_from_slice(&kind.to_le_bytes());
    for unit in key.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out.extend_from_slice(&0u16.to_le_bytes());
    pad4(&mut out);
    out.extend_from_slice(value);
    pad4(&mut out);
    out.extend_from_slice(children);
    pad4(&mut out);
    let len = out.len() as u16;
    out[0..2].copy_from_slice(&len.to_le_bytes());
    out
}

fn pad4(buf: &mut Vec<u8>) {
    while buf.len() % 4 != 0 {
        buf.push(0);
    }
}
