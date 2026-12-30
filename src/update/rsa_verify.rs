//! 非 Windows 平台 RSA-2048 / SHA-256 PKCS#1 v1.5 验签（零新依赖，与 Windows CryptoAPI 同公钥）。

use super::sha256_pure;

/// SHA-256 的 DER DigestInfo 前缀（含 32 字节摘要长度 0x20）。
const DIGEST_INFO: &[u8] = &[
    0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01, 0x05,
    0x00, 0x04, 0x20,
];

/// 大端字节序列转小端 u32  limbs。
fn from_be(bytes: &[u8]) -> Vec<u32> {
    let mut limbs = vec![0u32; bytes.len().div_ceil(4)];
    let (mut pos, mut i) = (bytes.len(), 0);
    while pos > 0 {
        let start = pos.saturating_sub(4);
        let mut word = 0u32;
        for &b in &bytes[start..pos] {
            word = (word << 8) | u32::from(b);
        }
        limbs[i] = word;
        pos = start;
        i += 1;
    }
    limbs
}

fn trim(limbs: &mut Vec<u32>) {
    while limbs.last() == Some(&0) {
        limbs.pop();
    }
}

fn to_be_fixed(limbs: &[u32], len: usize) -> Vec<u8> {
    let mut out = vec![0u8; len];
    let mut pos = len;
    for &word in limbs {
        if pos == 0 {
            break;
        }
        let take = pos.min(4);
        pos -= take;
        out[pos..pos + take].copy_from_slice(&word.to_be_bytes()[4 - take..]);
    }
    out
}

fn cmp(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
    for i in (0..a.len().max(b.len())).rev() {
        let (x, y) = (
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
        );
        if x != y {
            return x.cmp(&y);
        }
    }
    std::cmp::Ordering::Equal
}

fn sub_assign(a: &mut [u32], b: &[u32]) {
    let mut borrow = 0i64;
    for i in 0..a.len() {
        let y = i64::from(b.get(i).copied().unwrap_or(0));
        let mut diff = i64::from(a[i]) - y - borrow;
        if diff < 0 {
            diff += 1 << 32;
            borrow = 1;
        } else {
            borrow = 0;
        }
        a[i] = diff as u32;
    }
}

fn mul(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = vec![0u32; a.len() + b.len() + 1];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u64;
        for (j, &y) in b.iter().enumerate() {
            let cur = u64::from(out[i + j]) + u64::from(x) * u64::from(y) + carry;
            out[i + j] = cur as u32;
            carry = cur >> 32;
        }
        let mut k = i + b.len();
        while carry > 0 {
            let cur = u64::from(out[k]) + carry;
            out[k] = cur as u32;
            carry = cur >> 32;
            k += 1;
        }
    }
    trim(&mut out);
    out
}

fn bit_len(a: &[u32]) -> usize {
    match a.iter().rposition(|&w| w != 0) {
        Some(i) => i * 32 + (32 - a[i].leading_zeros() as usize),
        None => 0,
    }
}

fn rem_mod(a: &[u32], m: &[u32]) -> Vec<u32> {
    let mut r = Vec::new();
    for i in (0..bit_len(a)).rev() {
        // r = r * 2 + bit(a, i)
        let mut carry = (a[i / 32] >> (i % 32)) & 1;
        for word in &mut r {
            let next = (*word >> 31) & 1;
            *word = (*word << 1) | carry;
            carry = next;
        }
        if carry != 0 {
            r.push(carry);
        }
        if cmp(&r, m) != std::cmp::Ordering::Less {
            sub_assign(&mut r, m);
            trim(&mut r);
        }
    }
    r
}

fn pow_mod(base: &[u32], exponent: &[u8], modulus: &[u32]) -> Vec<u32> {
    let mut result = vec![1u32];
    let mut b = rem_mod(base, modulus);
    for byte in exponent {
        for shift in (0..8).rev() {
            if (byte >> shift) & 1 != 0 {
                result = rem_mod(&mul(&result, &b), modulus);
            }
            b = rem_mod(&mul(&b, &b), modulus);
        }
    }
    result
}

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
    Some((tag, data.get(head..head + len)?, data.get(head + len)?))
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
    let n = from_be(n_bytes);
    let em = to_be_fixed(&pow_mod(&from_be(signature), e_bytes, &n), k);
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
