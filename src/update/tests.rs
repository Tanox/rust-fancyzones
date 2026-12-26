use super::archive::{
    safe_entry, validate_extracted, validate_listing, validate_types, MAX_ARCHIVE_ENTRIES,
};

#[test]
fn rejects_unsafe_archive_entries() {
    assert!(safe_entry("FancyZonesTray.exe"));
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
    assert!(validate_listing(b"FancyZonesTray.exe\nzh-CN/ModernWpf.dll\n").is_ok());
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
