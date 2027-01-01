//! 非 Windows 验签所需的最小大端整数运算（u32 limbs，小端序存储，零外部依赖）。

/// 大端字节序列转小端 u32 limbs。
pub(super) fn from_be(bytes: &[u8]) -> Vec<u32> {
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

/// 固定长度大端输出（高位补零，供 PKCS#1 填充块逐字节比对）。
pub(super) fn to_be_fixed(limbs: &[u32], len: usize) -> Vec<u8> {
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

fn trim(limbs: &mut Vec<u32>) {
    while limbs.last() == Some(&0) {
        limbs.pop();
    }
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
    for (i, slot) in a.iter_mut().enumerate() {
        let y = i64::from(b.get(i).copied().unwrap_or(0));
        let mut diff = i64::from(*slot) - y - borrow;
        if diff < 0 {
            diff += 1 << 32;
            borrow = 1;
        } else {
            borrow = 0;
        }
        *slot = diff as u32;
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
        let mut carry: u32 = (a[i / 32] >> (i % 32)) & 1u32;
        for word in &mut r {
            let next: u32 = (*word >> 31) & 1u32;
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

/// 模幂运算：`base^exponent mod modulus`（平方-乘，指数为大端字节序列）。
/// 平方-乘的「乘后平方」形式必须从**最低位**开始取指数的二进制位，
/// 否则每一位的权重会错位（曾导致非 Windows 验签恒失败，v2.0.134 修正）。
pub(super) fn pow_mod(base: &[u32], exponent: &[u8], modulus: &[u32]) -> Vec<u32> {
    let mut result = vec![1u32];
    let mut b = rem_mod(base, modulus);
    for byte in exponent.iter().rev() {
        for shift in 0..8 {
            if (byte >> shift) & 1 != 0 {
                result = rem_mod(&mul(&result, &b), modulus);
            }
            b = rem_mod(&mul(&b, &b), modulus);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn le(bytes: &[u8]) -> Vec<u32> {
        from_be(bytes)
    }

    #[test]
    fn pow_mod_matches_known_vectors() {
        // 2^13 mod 1000 = 192；指数位序写反会得到 136
        assert_eq!(
            to_be_fixed(&pow_mod(&le(&[0x02]), &[0x0d], &le(&[0x03, 0xE8])), 2),
            vec![0x00, 0xC0]
        );
        // 2^65537 mod 1000 = 472
        assert_eq!(
            to_be_fixed(
                &pow_mod(&le(&[0x02]), &[0x01, 0x00, 0x01], &le(&[0x03, 0xE8])),
                2
            ),
            vec![0x01, 0xD8]
        );
        // 模数为 1 时恒为 0
        assert_eq!(
            pow_mod(&le(&[0x07]), &[0x03], &le(&[0x01])),
            Vec::<u32>::new()
        );
    }

    #[test]
    fn fixed_width_round_trip() {
        assert_eq!(from_be(&[0x01, 0x00]), vec![0x00_01_00]);
        assert_eq!(to_be_fixed(&le(&[0x01, 0x00]), 4), vec![0, 0, 1, 0]);
    }
}
