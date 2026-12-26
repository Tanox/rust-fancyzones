use super::*;

fn temp_root(tag: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir()
        .join("FancyZonesTrayUpdate")
        .join(format!("helper-{tag}-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(root.join("new")).unwrap();
    std::fs::create_dir_all(root.join("app")).unwrap();
    std::fs::write(root.join("new").join("FancyZonesTray.exe"), b"tray").unwrap();
    std::fs::write(root.join("new").join("FancyZonesCore.exe"), b"core").unwrap();
    std::fs::write(root.join("app").join("FancyZonesCore.exe"), b"core").unwrap();
    root
}

fn args_for(root: &Path) -> Vec<String> {
    vec![
        "FancyZonesTray.exe".into(),
        "1234".into(),
        root.join("app").to_string_lossy().into_owned(),
        root.join("new").to_string_lossy().into_owned(),
        root.to_string_lossy().into_owned(),
    ]
}

#[test]
fn helper_args_are_validated() {
    let root = temp_root("args");
    let args = args_for(&root);
    let parsed = parse_helper_args(&args).unwrap();
    assert_eq!(parsed.old_pid, 1234);
    assert_eq!(parsed.new_dir, root.join("new"));

    assert!(parse_helper_args(&args[..4]).is_err());
    let mut bad_pid = args.clone();
    bad_pid[1] = "0".into();
    assert!(parse_helper_args(&bad_pid).is_err());
    let mut bad_pid_text = args.clone();
    bad_pid_text[1] = "abc".into();
    assert!(parse_helper_args(&bad_pid_text).is_err());

    let mut missing_new = args.clone();
    missing_new[3] = root.join("missing").to_string_lossy().into_owned();
    assert!(parse_helper_args(&missing_new).is_err());

    let mut outside = args.clone();
    outside[4] = std::env::temp_dir().to_string_lossy().into_owned();
    assert!(parse_helper_args(&outside).is_err());

    let _ = std::fs::remove_dir_all(&root);
}
