//! 非 Windows 平台 RSA-2048 / SHA-256 PKCS#1 v1.5 验签（零新依赖，与 Windows CryptoAPI 同公钥）。

use super::{rsa_math, sha256_pure};

/// SHA-256 的 DER DigestInfo 前缀（含 32 字节摘要长度 0x20）。
const DIGEST_INFO: &[u8] = &[
    0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01, 0x05,
    0x00, 0x04, 0x20,
];

fn der_tlv(data: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let tag = *data.first()?;
    let first = *data.get(1)? as usize;
    let (len, head) = if first & 0x80 == 0 {
        (first, 2)
    } else {
        let count = first & 0x7f;
        if !(1..=4).contains(&count) {
            return None;
        }
        let mut len = 0usize;
        for &b in data.get(2..2 + count)? {
            len = (len << 8) | usize::from(b);
        }
        (len, 2 + count)
    };
    Some((tag, data.get(head..head + len)?, data.get(head + len..)?))
}

/// 从 SubjectPublicKeyInfo DER 中提取 RSA 模数与指数。
fn parse_spki(der: &[u8]) -> Option<(&[u8], &[u8])> {
    let (0x30, outer, _) = der_tlv(der)? else {
        return None;
    };
    let (0x30, _, rest) = der_tlv(outer)? else {
        return None;
    };
    let (0x03, bits, _) = der_tlv(rest)? else {
        return None;
    };
    let (0x30, key, _) = der_tlv(bits.strip_prefix(&[0])?)? else {
        return None;
    };
    let (0x02, n_raw, rest) = der_tlv(key)? else {
        return None;
    };
    let (0x02, e, _) = der_tlv(rest)? else {
        return None;
    };
    Some((n_raw.strip_prefix(&[0]).unwrap_or(n_raw), e))
}

/// 用 DER 公钥验证 PKCS#1 v1.5 SHA-256 分离签名；失败一律中止更新。
pub(super) fn verify_pkcs1_sha256(
    content: &[u8],
    signature: &[u8],
    pubkey_der: &[u8],
) -> Result<(), String> {
    let (n_bytes, e_bytes) =
        parse_spki(pubkey_der).ok_or_else(|| "无法解析更新签名公钥 DER".to_string())?;
    let k = n_bytes.len();
    if signature.len() != k {
        return Err(format!(
            "签名长度不符：期望 {k} 字节，实际 {}",
            signature.len()
        ));
    }
    let n = rsa_math::from_be(n_bytes);
    let em = rsa_math::to_be_fixed(
        &rsa_math::pow_mod(&rsa_math::from_be(signature), e_bytes, &n),
        k,
    );
    let digest = sha256_pure::digest(content);
    let mut expected = Vec::with_capacity(k);
    expected.push(0x00);
    expected.push(0x01);
    expected.extend(std::iter::repeat_n(
        0xFF,
        k - 3 - DIGEST_INFO.len() - digest.len(),
    ));
    expected.push(0x00);
    expected.extend_from_slice(DIGEST_INFO);
    expected.extend_from_slice(&digest);
    if em == expected {
        Ok(())
    } else {
        Err("更新校验文件签名验证失败，已中止更新".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::signature::SIG_B64;

    fn decode(b64: &str) -> Vec<u8> {
        crate::update::base64::decode_base64(b64).unwrap()
    }

    /// 纯 Rust 路径在 Windows 测试构建里也要跑：v2.0.134 前它只在非 Windows 编译，
    /// 指数位序写反的缺陷一路没被发现，导致 macOS/Linux 客户端永远验签失败。
    #[test]
    fn verifies_real_rsa_signature_and_rejects_tampering() {
        let content = b"SHA256SUMS test vector\n";
        let sig = decode(SIG_B64);
        verify_pkcs1_sha256(content, &sig, crate::update::signature_key::PUBLIC_KEY_DER).unwrap();
        assert!(verify_pkcs1_sha256(
            b"SHA256SUMS tampered\n",
            &sig,
            crate::update::signature_key::PUBLIC_KEY_DER
        )
        .is_err());
        let mut flipped = sig.clone();
        flipped[0] ^= 1;
        assert!(verify_pkcs1_sha256(
            content,
            &flipped,
            crate::update::signature_key::PUBLIC_KEY_DER
        )
        .is_err());
        assert!(verify_pkcs1_sha256(
            content,
            &sig[..255],
            crate::update::signature_key::PUBLIC_KEY_DER
        )
        .is_err());
    }
}
