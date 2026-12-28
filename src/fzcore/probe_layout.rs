//! 探针②：换分辨率/显示接口后的布局重算验证。
//! 用合成工作区模拟分辨率变化，核对分区矩形按新几何重算、吸附目标矩形随之改变，
//! 并核对显示变化与分区集变化分别受哪个设置开关控制。

use windows::Win32::Foundation::RECT;

use crate::fzcore::app::app_runtime::ReapplyReason;
use crate::fzcore::settings::Settings;
use crate::fzcore::window;
use crate::fzcore::zones;

use super::{probe_layout, synthetic_monitor, ProbeResult};

/// 两块合成工作区：1920×1080 与 2560×1440（模拟换分辨率）。
const SMALL: RECT = RECT {
    left: 0,
    top: 0,
    right: 1920,
    bottom: 1080,
};
const LARGE: RECT = RECT {
    left: 0,
    top: 0,
    right: 2560,
    bottom: 1440,
};

/// 分区矩形按新几何重算：分区数不变、相对比例保持、绝对像素随分辨率变化。
fn zones_recomputed_for_new_geometry() -> ProbeResult {
    let layout = probe_layout(0, false);
    let before = zones::zones_for(&synthetic_monitor(SMALL), &layout);
    let after = zones::zones_for(&synthetic_monitor(LARGE), &layout);
    let mut detail = String::new();
    let mut ok = before.len() == after.len() && !before.is_empty();
    if !ok {
        detail.push_str(&format!("分区数变化：{} → {}；", before.len(), after.len()));
    }
    for (old, new) in before.iter().zip(after.iter()) {
        let old_w = old.rect.right - old.rect.left;
        let new_w = new.rect.right - new.rect.left;
        if old_w <= 0 || new_w <= 0 {
            ok = false;
            detail.push_str(&format!("分区{} 宽度非法; ", old.id));
            continue;
        }
        // 相对比例应保持（允许 1px 舍入误差），绝对像素应随分辨率放大
        let ratio_old = old_w as f64 / SMALL.right as f64;
        let ratio_new = new_w as f64 / LARGE.right as f64;
        if (ratio_old - ratio_new).abs() > 0.01 {
            ok = false;
            detail.push_str(&format!("分区{} 相对比例漂移; ", old.id));
        }
        if new_w <= old_w {
            ok = false;
            detail.push_str(&format!("分区{} 宽度未随分辨率放大; ", old.id));
        }
    }
    ProbeResult {
        name: "分区几何按新分辨率重算",
        ok,
        detail: if detail.is_empty() {
            format!(
                "{} 个分区按 {}×{} → {}×{} 重算",
                after.len(),
                SMALL.right,
                SMALL.bottom,
                LARGE.right,
                LARGE.bottom
            )
        } else {
            detail
        },
    }
}

/// 吸附目标矩形随几何变化：同一分区在新分辨率下吸附目标随之改变。
fn snap_target_follows_geometry() -> ProbeResult {
    let layout = probe_layout(0, false);
    let before = zones::zones_for(&synthetic_monitor(SMALL), &layout);
    let after = zones::zones_for(&synthetic_monitor(LARGE), &layout);
    let Some(old_target) = window::union_rect(&before, &[0]) else {
        return ProbeResult {
            name: "吸附目标矩形随几何重算",
            ok: false,
            detail: "无法计算吸附目标矩形".to_string(),
        };
    };
    let Some(new_target) = window::union_rect(&after, &[0]) else {
        return ProbeResult {
            name: "吸附目标矩形随几何重算",
            ok: false,
            detail: "无法计算吸附目标矩形".to_string(),
        };
    };
    let ok = new_target.right - new_target.left > old_target.right - old_target.left
        && new_target.bottom - new_target.top > old_target.bottom - old_target.top;
    ProbeResult {
        name: "吸附目标矩形随几何重算",
        ok,
        detail: format!(
            "分区0 目标 {}×{} → {}×{}",
            old_target.right - old_target.left,
            old_target.bottom - old_target.top,
            new_target.right - new_target.left,
            new_target.bottom - new_target.top
        ),
    }
}

/// 两类重排原因分别受哪个开关控制（显示变化 ≠ 分区集变化）。
fn reapply_switches_are_separated() -> ProbeResult {
    let mut settings = Settings::default();
    let mut detail = String::new();
    let mut ok = true;

    // 默认：显示变化移动窗口（true），分区集变化不移动（false）
    if !crate::fzcore::app::app_runtime::allows_move(ReapplyReason::DisplayChanged, &settings) {
        ok = false;
        detail.push_str("默认设置下显示变化未触发重排; ");
    }
    if crate::fzcore::app::app_runtime::allows_move(ReapplyReason::ZoneSetChanged, &settings) {
        ok = false;
        detail.push_str("默认设置下分区集变化触发了重排; ");
    }

    // 反转两个开关后，判定应各自跟随
    settings.display_or_work_area_change_move_windows = false;
    settings.zone_set_change_move_windows = true;
    if crate::fzcore::app::app_runtime::allows_move(ReapplyReason::DisplayChanged, &settings) {
        ok = false;
        detail.push_str("关闭显示变化开关后仍触发重排; ");
    }
    if !crate::fzcore::app::app_runtime::allows_move(ReapplyReason::ZoneSetChanged, &settings) {
        ok = false;
        detail.push_str("开启分区集变化开关后未触发重排; ");
    }

    ProbeResult {
        name: "重排开关按原因分别生效",
        ok,
        detail: if detail.is_empty() {
            "显示变化与分区集变化分别受各自开关控制".to_string()
        } else {
            detail
        },
    }
}

/// 探针②的全部检查项。
pub(super) fn checks() -> Vec<ProbeResult> {
    vec![
        zones_recomputed_for_new_geometry(),
        snap_target_follows_geometry(),
        reapply_switches_are_separated(),
    ]
}
