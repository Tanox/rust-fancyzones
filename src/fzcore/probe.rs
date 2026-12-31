//! 自动化探针：覆盖层高亮像素级校验、换分辨率后的布局重算与已吸附窗口重摆。
//! 由 `rust-fancyzones.exe --core --probe` 触发，`scripts\probe-t33.ps1` 断言其输出。

#[path = "probe_client.rs"]
mod client;
#[path = "probe_find_mouse.rs"]
mod find_mouse;
#[path = "probe_layout.rs"]
mod layout;
#[path = "probe_overlay.rs"]
mod overlay;
#[path = "probe_window.rs"]
mod window_check;

use windows::Win32::Foundation::RECT;

use super::probe_canvas as canvas;
use crate::fzcore::applied::AppliedLayout;
use crate::fzcore::monitor::MonitorGeom;
use crate::fzcore::settings::Settings;
use crate::monitors::Monitor;
use crate::platform;

/// 单项探针结果。
pub(crate) struct ProbeResult {
    pub(crate) name: &'static str,
    pub(crate) ok: bool,
    pub(crate) detail: String,
}

/// 探针用的合成显示器：几何固定，结果可复现，不受真实屏幕影响。
pub(super) fn synthetic_monitor(work: RECT) -> MonitorGeom {
    MonitorGeom {
        handle: 0,
        monitor: Monitor {
            monitor: "PROBE".to_string(),
            instance: String::new(),
            number: 0,
            serial: String::new(),
            virtual_desktop: String::new(),
            device_name: "PROBE".to_string(),
            width: work.right - work.left,
            height: work.bottom - work.top,
            primary: true,
        },
        work,
        dpi: 96,
    }
}

/// 探针用的合成布局：三列等分、不重叠，便于逐分区核对像素。
pub(super) fn probe_layout(spacing: i32, show_spacing: bool) -> AppliedLayout {
    AppliedLayout {
        uuid: "{00000000-0000-0000-0000-000000000000}".to_string(),
        layout_type: "columns".to_string(),
        show_spacing,
        spacing,
        zone_count: 3,
        sensitivity_radius: 20,
    }
}

/// 探针用样式：与真实覆盖层走同一条 `zone_style` 换算路径。
pub(super) fn probe_style(settings: &Settings) -> super::overlay_render::ZoneStyle {
    let mut style = super::overlay_render::zone_style(settings, 96);
    // 关掉编号：数字字形会覆盖分区中心，干扰底色采样
    style.show_number = false;
    style
}

/// 运行全部探针并输出逐项结果；返回失败项数。
pub(crate) fn run() -> usize {
    let mut results = Vec::new();
    results.extend(overlay::checks());
    results.push(client::check());
    results.extend(layout::checks());
    if let Some(result) = window_check::check() {
        results.push(result);
    }
    results.extend(find_mouse::checks());
    let skipped = results
        .iter()
        .filter(|item| item.detail.starts_with("SKIP "))
        .count();
    let failed = results
        .iter()
        .filter(|item| !item.detail.starts_with("SKIP ") && !item.ok)
        .count();
    for item in &results {
        if item.detail.starts_with("SKIP ") {
            platform::out(&format!(
                "PROBE SKIP {}: {}\n",
                item.name,
                &item.detail["SKIP ".len()..]
            ));
            continue;
        }
        platform::out(&format!(
            "PROBE {} {}: {}\n",
            if item.ok { "PASS" } else { "FAIL" },
            item.name,
            item.detail
        ));
    }
    platform::out(&format!(
        "PROBE SUMMARY: {} passed, {} failed, {} skipped\n",
        results.len() - failed - skipped,
        failed,
        skipped
    ));
    failed
}
