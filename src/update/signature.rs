//! 更新校验文件签名验签：RSA-2048 / SHA-256 分离签名（Windows CryptoAPI / 其它平台纯 Rust）。
//! 签名对象为 `SHA256SUMS.txt`，验签通过后才使用其中的 SHA256 校验更新包。

pub(super) const SIGNATURE_ASSET_NAME: &str = "SHA256SUMS.txt.sig";

/// 仅调试构建且显式设置 `RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 时关闭验签；
/// 发布构建恒为 `false`，保证信任链不可被环境变量绕过。
pub(super) fn verification_disabled() -> bool {
    super::policy::insecure_test_mode()
}

/// 非 Windows 平台用纯 Rust RSA/SHA-256 验签，与 Windows CryptoAPI 共用同一公钥。
#[cfg(not(windows))]
pub(super) fn verify_signature(content: &[u8], signature_b64: &str) -> Result<(), String> {
    let sig = super::base64::decode_base64(signature_b64)?;
    super::rsa_verify::verify_pkcs1_sha256(content, &sig, super::signature_key::PUBLIC_KEY_DER)
}

/// 验证 `SHA256SUMS.txt` 正文与其 base64 分离签名；验签失败一律中止更新。
#[cfg(windows)]
pub(super) fn verify_signature(content: &[u8], signature_b64: &str) -> Result<(), String> {
    let mut sig = super::base64::decode_base64(signature_b64)?;
    if sig.len() != 256 {
        return Err(format!("签名长度不符：期望 256 字节，实际 {}", sig.len()));
    }
    // CryptoAPI 的 RSA 签名字节序与 OpenSSL 相反，反转后再交给 CryptVerifySignatureW
    sig.reverse();
    verify_signature_with_key(content, &sig, super::signature_key::PUBLIC_KEY_DER)
}

#[cfg(windows)]
struct CryptoHandles {
    prov: usize,
    key: usize,
    hash: usize,
}

#[cfg(windows)]
impl Drop for CryptoHandles {
    fn drop(&mut self) {
        use windows::Win32::Security::Cryptography::{
            CryptDestroyHash, CryptDestroyKey, CryptReleaseContext,
        };
        // SAFETY: 三个句柄都是本结构体自己从 CryptoAPI 取得、0 表示未取得；`Drop` 里
        // 各销毁一次，顺序为哈希 → 密钥 → 上下文（子句柄先于提供者）。
        unsafe {
            if self.hash != 0 {
                let _ = CryptDestroyHash(self.hash);
            }
            if self.key != 0 {
                let _ = CryptDestroyKey(self.key);
            }
            if self.prov != 0 {
                let _ = CryptReleaseContext(self.prov, 0);
            }
        }
    }
}

#[cfg(test)]
pub(super) const SIG_B64: &str = concat!(
    "nwBZwguOtS7FvQxeQ3RA7oBCU4RgLcJzHvNqkfnf6L59xGzbshNmFFt4asS6/7tes9VXvvftxcxAK9zcuvG6zRb",
    "jG0TWmiktWgRQ7b5UKnyWVxomAZOjU0QHsYpP+kUZh0GYO0POhMxhl5tgrvvpAgSd+HNZgCsf9pznRQWtwJijoc",
    "W+nRJgp792xSIgNyczR/0ulaaf2HLtBg9dLZ0jr+wn8+Zyl7EgMMYkyzGb58TOfmhZIDoiRtEA6yDGz6FEnlB6bp",
    "TkrEe4hiWIZsLzd8hEWJ3dgRBJC4YnUSOzP1+gh/jyXBUUaK0ipWSpSJYwuMrC542EAHrGjuCmqA3uaw=="
);

/// 用指定 RSA 公钥 DER（SubjectPublicKeyInfo）执行 CryptoAPI 验签。
#[cfg(windows)]
fn verify_signature_with_key(
    content: &[u8],
    signature: &[u8],
    pubkey_der: &[u8],
) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::Security::Cryptography::{
        CryptAcquireContextW, CryptCreateHash, CryptDecodeObjectEx, CryptHashData,
        CryptImportPublicKeyInfo, CryptVerifySignatureW, CALG_SHA_256, CERT_PUBLIC_KEY_INFO,
        CRYPT_VERIFYCONTEXT, PROV_RSA_AES, X509_ASN_ENCODING, X509_PUBLIC_KEY_INFO,
    };

    // SAFETY: 所有缓冲区（`hash` / `sig` / `keyinfo` 字节切片）都由调用方持有并活到本函数
    // 返回；取得的 CryptoAPI 句柄在 `CryptoHandles` 的 `Drop` 里按序释放。
    unsafe {
        let mut handles = CryptoHandles {
            prov: 0,
            key: 0,
            hash: 0,
        };
        CryptAcquireContextW(
            &mut handles.prov,
            PCWSTR::null(),
            PCWSTR::null(),
            PROV_RSA_AES,
            CRYPT_VERIFYCONTEXT,
        )
        .map_err(|e| format!("打开加密上下文失败：{e}"))?;
        // 先把 DER SubjectPublicKeyInfo 解码为 CERT_PUBLIC_KEY_INFO 结构再导入
        let mut size = 0u32;
        let _ = CryptDecodeObjectEx(
            X509_ASN_ENCODING,
            X509_PUBLIC_KEY_INFO,
            pubkey_der,
            0,
            None,
            None,
            &mut size,
        );
        if size == 0 {
            return Err("无法解析更新签名公钥 DER".into());
        }
        let mut decoded = vec![0u8; size as usize];
        CryptDecodeObjectEx(
            X509_ASN_ENCODING,
            X509_PUBLIC_KEY_INFO,
            pubkey_der,
            0,
            None,
            Some(decoded.as_mut_ptr() as *mut core::ffi::c_void),
            &mut size,
        )
        .map_err(|e| format!("解码更新签名公钥失败：{e}"))?;
        let info = decoded.as_ptr() as *const CERT_PUBLIC_KEY_INFO;
        CryptImportPublicKeyInfo(handles.prov, X509_ASN_ENCODING, info, &mut handles.key)
            .map_err(|e| format!("导入更新签名公钥失败：{e}"))?;
        CryptCreateHash(handles.prov, CALG_SHA_256, 0, 0, &mut handles.hash)
            .map_err(|e| format!("创建 SHA-256 哈希失败：{e}"))?;
        CryptHashData(handles.hash, content, 0)
            .map_err(|e| format!("计算校验文件哈希失败：{e}"))?;
        CryptVerifySignatureW(handles.hash, signature, handles.key, PCWSTR::null(), 0)
            .map_err(|_| "更新校验文件签名验证失败，已中止更新".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_build_never_disables_verification() {
        if cfg!(debug_assertions) {
            // 调试构建：开关严格跟随环境变量（与 `policy::insecure_test_mode_from_env` 同口径）
            let expect =
                std::env::var("RUST_FANCYZONES_UPDATE_ALLOW_INSECURE").as_deref() == Ok("1");
            assert_eq!(verification_disabled(), expect);
        } else {
            std::env::set_var("RUST_FANCYZONES_UPDATE_ALLOW_INSECURE", "1");
            assert!(!verification_disabled());
        }
    }

    #[test]
    fn verifies_real_rsa_signature_and_rejects_tampering() {
        let content = b"SHA256SUMS test vector\n";
        verify_signature(content, SIG_B64).unwrap();
        assert!(verify_signature(b"SHA256SUMS tampered\n", SIG_B64).is_err());
        assert!(verify_signature(content, "AAAA").is_err());
        #[cfg(windows)]
        {
            let mut sig = super::super::base64::decode_base64(SIG_B64).unwrap();
            sig.reverse();
            sig[0] ^= 1;
            assert!(verify_signature_with_key(
                content,
                &sig,
                super::super::signature_key::PUBLIC_KEY_DER
            )
            .is_err());
        }
        #[cfg(not(windows))]
        {
            let mut sig = super::super::base64::decode_base64(SIG_B64).unwrap();
            sig[0] ^= 1;
            assert!(super::super::rsa_verify::verify_pkcs1_sha256(
                content,
                &sig,
                super::super::signature_key::PUBLIC_KEY_DER
            )
            .is_err());
        }
    }
}
