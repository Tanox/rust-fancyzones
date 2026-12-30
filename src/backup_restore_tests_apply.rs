//! 写层修复边界测试：导出覆盖与回滚、恢复失败回滚、TOCTOU 中止、限额与损坏配置拒绝。

use super::apply::failure_message;
use super::tests::{export_from, seed, temp_dir};
use super::*;
use crate::backup_export;
use crate::store;

#[test]
fn export_overwrite_keeps_bak_and_restores_on_failure() {
    let dir = temp_dir("export-overwrite");
    seed(&dir, 10);
    let dest = dir
        .join("backups")
        .join("fancyzones-backup-v1-20260101-000000.json");
    backup_export::export_to(&dir, &dest, "2.0.118").unwrap();
    fs::write(&dest, "{\"old\":true}").unwrap();
    let second = backup_export::export_to(&dir, &dest, "2.0.119").unwrap();
    assert!(fs::read_to_string(&second).unwrap().contains("2.0.119"));
    assert_eq!(
        fs::read_to_string(store::backup_path(&dest)).unwrap(),
        "{\"old\":true}"
    );
    let before_fail = fs::read_to_string(&dest).unwrap();
    // 注入不可写的临时路径，让 replace_verified 失败，验证从 .bak 还原
    let tmp = dir.join("blocked.tmp");
    fs::create_dir_all(&tmp).unwrap();
    store::force_next_tmp(Some(tmp));
    assert!(backup_export::export_to(&dir, &dest, "2.0.120").is_err());
    store::force_next_tmp(None);
    assert_eq!(fs::read_to_string(&dest).unwrap(), before_fail);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn restore_failure_rolls_back_and_keeps_restore_bak() {
    let src = temp_dir("rb-src");
    let dst = temp_dir("rb-dst");
    seed(&src, 10);
    seed(&dst, 20);
    let file = export_from(&src, "2.0.114");
    let plan = validate_and_plan(&file, &dst).unwrap();
    // 让 custom-layouts.json 的日常 .bak 成为目录，使写层失败并触发回滚
    fs::create_dir_all(store::backup_path(&dst.join("custom-layouts.json"))).unwrap();
    let summary = apply_plan(&plan, &dst, true);
    assert_eq!(summary.failed, 1);
    let err = summary.error.unwrap();
    assert!(err.contains("已保留恢复前备份"), "{err}");
    assert!(err.contains("custom-layouts.json.restore.bak"), "{err}");
    let target = dst.join("custom-layouts.json");
    let cur = fs::read_to_string(&target).unwrap();
    assert!(cur.contains("20"), "失败后应回滚为确认时内容：{cur}");
    assert_eq!(
        cur,
        fs::read_to_string(format!("{}.restore.bak", target.display())).unwrap()
    );
    let _ = fs::remove_dir_all(src);
    let _ = fs::remove_dir_all(dst);
}

#[test]
fn add_branch_failure_message_omits_restore_bak() {
    let target = PathBuf::from("config/new.json");
    let bak = PathBuf::from("config/new.json.restore.bak");
    let msg = failure_message(&target, "磁盘已满", &bak, false);
    assert!(msg.contains("磁盘已满"));
    assert!(!msg.contains("已保留恢复前备份"));
}

#[test]
fn toctou_abort_writes_nothing() {
    let src = temp_dir("toctou-src");
    let dst = temp_dir("toctou-dst");
    seed(&src, 10);
    seed(&dst, 20);
    let file = export_from(&src, "2.0.114");
    let plan = validate_and_plan(&file, &dst).unwrap();
    fs::write(dst.join("settings.json"), "{\"changed\":true}").unwrap();
    let summary = apply_plan(&plan, &dst, true);
    assert_eq!((summary.applied, summary.failed), (0, 1));
    assert_eq!(summary.error.as_deref(), Some(TOCTOU_ERROR));
    assert!(!dst.join("settings.json.restore.bak").exists());
    assert_eq!(
        fs::read_to_string(dst.join("settings.json")).unwrap(),
        "{\"changed\":true}"
    );
    assert!(fs::read_to_string(dst.join("custom-layouts.json"))
        .unwrap()
        .contains("20"));
    let _ = fs::remove_dir_all(src);
    let _ = fs::remove_dir_all(dst);
}

#[test]
fn apply_plan_rolls_back_all_applied_files_in_reverse() {
    let src = temp_dir("rb-all-src");
    let dst = temp_dir("rb-all-dst");
    seed(&src, 10);
    seed(&dst, 20);
    let file = export_from(&src, "2.0.114");
    let plan = validate_and_plan(&file, &dst).unwrap();
    // 第 3 个目标（default-layouts.json）设为只读，写入阶段失败：前 2 个已写文件必须被回滚
    let locked = dst.join("default-layouts.json");
    let mut perms = fs::metadata(&locked).unwrap().permissions();
    perms.set_readonly(true);
    fs::set_permissions(&locked, perms).unwrap();
    let summary = apply_plan(&plan, &dst, true);
    let mut perms = fs::metadata(&locked).unwrap().permissions();
    perms.set_readonly(false);
    fs::set_permissions(&locked, perms).unwrap();
    assert_eq!((summary.applied, summary.failed), (2, 1));
    let error = summary.error.unwrap();
    assert!(error.contains("已回滚"), "{error}");
    // 前 2 个已写文件回到确认时内容（20）
    for name in ["settings.json", "custom-layouts.json"] {
        let text = fs::read_to_string(dst.join(name)).unwrap();
        assert!(text.contains("20"), "{name} 未回滚：{text}");
    }
    // 第 3 个文件写入失败后仍是确认时内容
    assert!(fs::read_to_string(&locked).unwrap().contains("20"));
    let _ = fs::remove_dir_all(src);
    let _ = fs::remove_dir_all(dst);
}

#[test]
fn oversized_backup_is_rejected() {
    let dir = temp_dir("oversize");
    let big = dir.join("huge.json");
    let file = fs::File::create(&big).unwrap();
    file.set_len(MAX_BACKUP_BYTES + 1).unwrap();
    drop(file);
    let err = validate_and_plan(&big, &dir).unwrap_err();
    assert!(err.contains("32 MB"), "{err}");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn corrupt_current_settings_is_rejected() {
    let src = temp_dir("corrupt-src");
    let dst = temp_dir("corrupt-dst");
    seed(&src, 10);
    seed(&dst, 20);
    fs::write(dst.join("settings.json"), "{not json").unwrap();
    let file = export_from(&src, "2.0.114");
    let err = validate_and_plan(&file, &dst).unwrap_err();
    assert!(err.contains("settings.json.bak"), "{err}");
    assert!(err.contains("已拒绝合并"), "{err}");
    let _ = fs::remove_dir_all(src);
    let _ = fs::remove_dir_all(dst);
}
