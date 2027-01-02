//! 新建布局的网格模板生成（默认 2×2）与 GUID 生成（不引入额外随机数依赖）。

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::editor_templates::{cell_map, equal_percent, get};

use super::grid::GridInfo;
use super::EditorLayout;

const DEFAULT_SPACING: i32 = 16;
const DEFAULT_SENSITIVITY: i32 = 20;

static SEQ: AtomicU64 = AtomicU64::new(0);

/// 按模板下标生成一个不与 `existing` 冲突的网格布局（UUID 为 v4 形式、大写带花括号）。
pub(super) fn layout_from_template(
    template: usize,
    name: &str,
    existing: &[String],
) -> (EditorLayout, Value) {
    let tpl = get(template);
    let uuid = unique_uuid(existing);
    let trimmed = name.trim();
    let rows_percent = equal_percent(tpl.rows);
    let cols_percent = equal_percent(tpl.cols);
    let map = cell_map(tpl.rows, tpl.cols);
    let node = json!({
        "uuid": uuid,
        "name": trimmed,
        "type": "grid",
        "info": {
            "rows": tpl.rows,
            "columns": tpl.cols,
            "rows-percentage": &rows_percent,
            "columns-percentage": &cols_percent,
            "cell-child-map": &map,
            "show-spacing": true,
            "spacing": DEFAULT_SPACING,
            "sensitivity-radius": DEFAULT_SENSITIVITY,
        }
    });
    let grid = GridInfo {
        rows: tpl.rows,
        cols: tpl.cols,
        row_percent: rows_percent,
        col_percent: cols_percent,
        cell_map: map,
    };
    let layout = EditorLayout {
        uuid: uuid.clone(),
        name: trimmed.to_string(),
        kind: "grid".to_string(),
        spacing: DEFAULT_SPACING,
        show_spacing: true,
        sensitivity_radius: DEFAULT_SENSITIVITY,
        grid: Some(grid),
        canvas: None,
    };
    (layout, node)
}

fn unique_uuid(existing: &[String]) -> String {
    let bound = existing.len() + 1;
    let mut uuid = new_uuid();
    let mut tries = 0;
    while existing.iter().any(|u| u.eq_ignore_ascii_case(&uuid)) && tries < bound {
        uuid = new_uuid();
        tries += 1;
    }
    uuid
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 基于纳秒时间、进程号与自增计数混合出 RFC 4122 v4 形式的 GUID（大写、带花括号）。
fn new_uuid() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let seed =
        nanos ^ (u64::from(std::process::id()) << 32) ^ seq.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let hi = splitmix64(seed);
    let lo = splitmix64(hi ^ seq);
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&hi.to_be_bytes());
    bytes[8..].copy_from_slice(&lo.to_be_bytes());
    bytes[6] = (bytes[6] & 0x0F) | 0x40; // 版本 4
    bytes[8] = (bytes[8] & 0x3F) | 0x80; // RFC 4122 变体
    let hex: String = bytes.iter().map(|b| format!("{b:02X}")).collect();
    format!(
        "{{{}-{}-{}-{}-{}}}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}
