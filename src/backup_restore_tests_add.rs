//! 新增文件回滚与预检跳过计数：用最小 `RestorePlan` 精确构造「先 Add 后失败」的写入序列。

use std::collections::BTreeMap;

use crate::backup_format::{BackupEntry, BackupFile};

use super::tests::temp_dir;
use super::*;

fn entry(content: &str) -> BackupEntry {
    BackupEntry {
        checksum: String::new(),
        content: content.to_string(),
    }
}

/// 构造一条差异：`confirmed` 为 `None` 即新增（Add），否则为覆盖（Overwrite）。
fn diff(name: &str, planned: Option<&str>, confirmed: Option<&str>) -> FileDiff {
    FileDiff {
        name: name.into(),
        kind: if confirmed.is_none() {
            DiffKind::Add
        } else {
            DiffKind::Overwrite
        },
        detail: String::new(),
        confirmed_content: confirmed.map(str::to_string),
        planned_text: planned.map(str::to_string),
    }
}

fn plan(diffs: Vec<FileDiff>, backed: &[&str]) -> RestorePlan {
    let mut entries = BTreeMap::new();
    for name in backed {
        entries.insert((*name).to_string(), entry("{}"));
    }
    RestorePlan {
        path: PathBuf::from("backup.json"),
        backup: BackupFile {
            format: crate::backup_format::FORMAT.to_string(),
            format_version: crate::backup_format::FORMAT_VERSION,
            app_version: "2.0.113".to_string(),
            created_at: String::new(),
            source: crate::backup_format::SOURCE.to_string(),
            entries,
        },
        diffs,
        add_count: 0,
        overwrite_count: 0,
        skip_count: 0,
    }
}

#[test]
fn newly_added_file_is_deleted_when_later_entry_fails() {
    let dir = temp_dir("add-rollback");
    // 第 1 个是新增文件（确认时不存在）→ 写入成功且没有 `.restore.bak`；
    // 第 2 个 settings.json 文本无法解析 → 写盘前就失败，必须把第 1 个新增文件删掉
    let diffs = vec![
        diff("custom-layouts.json", Some("{\"x\":1}"), None),
        diff("settings.json", Some("{not json"), None),
    ];
    let plan = plan(diffs, &["custom-layouts.json", "settings.json"]);
    let summary = apply_plan(&plan, &dir, true);
    // `applied` 的语义是「失败前已成功写入的文件数」（即使随后被回滚），与
    // `apply_plan_rolls_back_all_applied_files_in_reverse` 的 (2, 1) 同口径
    assert_eq!((summary.applied, summary.failed), (1, 1));
    let err = summary.error.unwrap();
    assert!(err.contains("合并后的 settings.json 无法解析"), "{err}");
    assert!(err.contains("已删除新增文件"), "{err}");
    assert!(
        !dir.join("custom-layouts.json").exists(),
        "失败回滚必须删除本次新增的文件"
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn preflight_failure_counts_every_other_file_as_skipped() {
    let dir = temp_dir("preflight-skip");
    // 第 1 项确认时内容与磁盘不一致 → 预检中止，0 写入：失败 1 项，其余 2 项全部跳过
    let diffs = vec![
        diff("settings.json", Some("{\"a\":1}"), Some("{\"stale\":true}")),
        diff("custom-layouts.json", Some("{\"x\":1}"), None),
        diff("default-layouts.json", Some("{\"y\":1}"), None),
    ];
    let plan = plan(
        diffs,
        &[
            "settings.json",
            "custom-layouts.json",
            "default-layouts.json",
        ],
    );
    let summary = apply_plan(&plan, &dir, true);
    assert_eq!(
        (summary.applied, summary.failed, summary.skipped),
        (0, 1, 2)
    );
    assert_eq!(summary.error.as_deref(), Some(TOCTOU_ERROR));
    assert!(!dir.join("custom-layouts.json").exists());
    let _ = fs::remove_dir_all(dir);
}
