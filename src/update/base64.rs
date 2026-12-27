//! 签名资产的 base64 解码（不引入额外 crate，严格校验字符集与填充）。

pub(super) fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.is_empty() || !clean.len().is_multiple_of(4) {
        return Err("签名不是合法的 base64 文本".into());
    }
    let padding = clean.iter().rev().take_while(|&&b| b == b'=').count();
    if padding > 2 || clean[..clean.len() - padding].contains(&b'=') {
        return Err("签名 base64 填充位置非法".into());
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3 - padding);
    for chunk in clean.as_chunks::<4>().0 {
        let mut vals = [0u8; 4];
        for (i, &b) in chunk.iter().enumerate() {
            vals[i] = match b {
                b'A'..=b'Z' => b - b'A',
                b'a'..=b'z' => b - b'a' + 26,
                b'0'..=b'9' => b - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                b'=' => 64,
                _ => return Err("签名包含非法 base64 字符".into()),
            };
        }
        let triple = ((vals[0] as u32) << 18)
            | ((vals[1] as u32) << 12)
            | ((vals[2] as u32) << 6)
            | (vals[3] as u32);
        out.push((triple >> 16) as u8);
        out.push((triple >> 8) as u8);
        out.push(triple as u8);
    }
    out.truncate(out.len() - padding);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_base64_with_whitespace_and_padding() {
        assert_eq!(decode_base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(decode_base64("aGVs\n bG8=\r\n").unwrap(), b"hello");
        assert_eq!(decode_base64("YWJj").unwrap(), b"abc");
        assert_eq!(decode_base64("AA==").unwrap(), vec![0]);
        assert!(decode_base64("").is_err());
        assert!(decode_base64("aGVsbG8").is_err());
        assert!(decode_base64("aGVsbG8====").is_err());
        assert!(decode_base64("aGVs=gG8=").is_err());
        assert!(decode_base64("aGVs!G8=").is_err());
    }
}
