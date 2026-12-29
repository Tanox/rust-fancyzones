use super::archive::{
    safe_entry, validate_extracted, validate_listing, validate_types, verify_unchanged,
    MAX_ARCHIVE_ENTRIES,
};

#[test]
fn rejects_unsafe_archive_entries() {
    assert!(safe_entry("rust-fancyzones.exe"));
    assert!(safe_entry("zh-CN/ModernWpf.dll"));
    assert!(safe_entry("zh-CN\\ModernWpf.dll"));
    assert!(!safe_entry("../evil.exe"));
    assert!(!safe_entry("a/../../evil.exe"));
    assert!(!safe_entry("/etc/passwd"));
    assert!(!safe_entry("\\windows\\system32\\evil.dll"));
    assert!(!safe_entry("C:/evil.exe"));
    assert!(!safe_entry(""));
}

#[test]
fn validates_listing_and_types() {
    assert!(validate_listing(b"rust-fancyzones.exe\nzh-CN/ModernWpf.dll\n").is_ok());
    assert!(validate_listing(b"../evil.exe\n").is_err());
    assert!(validate_listing(b"").is_err());
    let too_many = (0..=MAX_ARCHIVE_ENTRIES)
        .map(|i| format!("f{i}.txt"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(validate_listing(too_many.as_bytes()).is_err());
    assert!(validate_types(b"-rw-r--r--  0 u g 1 Jan 1 00:00 a.exe").is_ok());
    assert!(validate_types(b"drwxr-xr-x  0 u g 0 Jan 1 00:00 dir").is_ok());
    assert!(validate_types(b"lrwxrwxrwx  0 u g 7 Jan 1 00:00 link -> target").is_err());
    assert!(validate_types(b"hrw-r--r--  0 u g 1 Jan 1 00:00 hard").is_err());
}

#[test]
fn rejects_symlink_in_extracted_tree() {
    let dir = std::env::temp_dir().join(format!(
        "fz-extract-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("sub").join("ok.txt"), b"hello").unwrap();
    assert!(validate_extracted(&dir).is_ok());
    #[cfg(windows)]
    let link_result =
        std::os::windows::fs::symlink_file(dir.join("sub").join("ok.txt"), dir.join("link.txt"));
    #[cfg(unix)]
    let link_result =
        std::os::unix::fs::symlink(dir.join("sub").join("ok.txt"), dir.join("link.txt"));
    if link_result.is_ok() {
        assert!(validate_extracted(&dir).is_err());
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(windows)]
#[test]
fn payload_requires_editor_to_protect_installed_runtime() {
    let dir = std::path::Path::new(".tmp").join(format!(
        "payload-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["rust-fancyzones.exe", "rust-rust-fancyzones-core.exe"] {
        std::fs::write(dir.join(name), b"stub").unwrap();
    }
    // 仅含托盘与本体的归档不得通过校验，否则会整体替换掉本机编辑器
    let err = super::archive::validate_payload(&dir).unwrap_err();
    assert!(err.contains("rust-rust-fancyzones-editor.exe"), "{err}");
    std::fs::write(dir.join("rust-rust-fancyzones-editor.exe"), b"stub").unwrap();
    assert!(super::archive::validate_payload(&dir).is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn verify_unchanged_detects_modified_archive() {
    let dir = std::env::temp_dir().join(format!(
        "fz-verify-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("a.bin");
    std::fs::write(&file, b"hello").unwrap();
    let hash = super::sha256::file_hex(&file).unwrap();
    assert!(verify_unchanged(&file, &hash).is_ok());
    assert!(verify_unchanged(&file, &hash.to_uppercase()).is_ok());
    std::fs::write(&file, b"tampered").unwrap();
    assert!(verify_unchanged(&file, &hash).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(windows)]
#[path = "drill_tests.rs"]
mod drill_tests;
