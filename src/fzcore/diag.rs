//! 诊断命令行：`--version` / `--dump-zones` / `--zone-at x,y`。
//! 读取当前配置输出显示器、匹配布局、分区像素矩形与命中结果，供验收核对。
//! 自动化探针 `--probe` 由 `app::run` 直接分流到 `probe` 模块。

use windows::Win32::Foundation::POINT;

use crate::platform;

use super::applied::find_for_monitor;
use super::monitor;
use super::rect::RectExt;
use super::state;
use super::zones;

fn dump_zones() {
    let monitors = monitor::all();
    platform::out(&format!("显示器数: {}\n", monitors.len()));
    state::with(|s| {
        for m in &monitors {
            let layout = find_for_monitor(&s.applied, m);
            let list = zones::zones_for(m, &layout);
            platform::out(&format!(
                "MONITOR {} #{} instance={} work=[{},{},{},{}] {}x{} dpi={} primary={}\n",
                m.monitor.monitor,
                m.monitor.number,
                m.monitor.instance,
                m.work.left,
                m.work.top,
                m.work.right,
                m.work.bottom,
                m.work.width(),
                m.work.height(),
                m.dpi,
                m.monitor.primary
            ));
            platform::out(&format!(
                "  LAYOUT uuid={} type={} zones={} spacing={} show-spacing={} sensitivity={}\n",
                layout.uuid,
                layout.layout_type,
                layout.zone_count,
                layout.spacing,
                layout.show_spacing,
                layout.sensitivity_radius
            ));
            for zone in &list {
                let r = zone.rect;
                platform::out(&format!(
                    "  ZONE {} [{}] [{},{},{},{}] {}x{}\n",
                    zone.id + 1,
                    zone.id,
                    r.left,
                    r.top,
                    r.right,
                    r.bottom,
                    r.right - r.left,
                    r.bottom - r.top
                ));
            }
        }
    });
}

fn zone_at_point(text: &str) -> bool {
    let Some((x, y)) = text.split_once(',') else {
        platform::out("用法: --zone-at x,y\n");
        return true;
    };
    let (Ok(x), Ok(y)) = (x.trim().parse::<i32>(), y.trim().parse::<i32>()) else {
        platform::out("坐标不是整数\n");
        return true;
    };
    let pt = POINT { x, y };
    let Some(m) = monitor::of_point(pt) else {
        platform::out("没有找到显示器\n");
        return true;
    };
    let result = state::with(|s| {
        let layout = find_for_monitor(&s.applied, &m);
        let list = zones::zones_for(&m, &layout);
        let algorithm = s.settings.overlapping_algorithm;
        zones::zone_at(&list, pt, layout.sensitivity_radius, algorithm)
            .map(|id| list.iter().find(|z| z.id == id).map(|z| (z.id, z.rect)))
    });
    platform::out(&format!(
        "MONITOR {} #{} {}\n",
        m.monitor.monitor, m.monitor.number, m.monitor.instance
    ));
    match result.flatten() {
        Some((id, r)) => platform::out(&format!(
            "ZONE {} [{}] [{},{},{},{}]\n",
            id + 1,
            id,
            r.left,
            r.top,
            r.right,
            r.bottom
        )),
        None => platform::out("ZONE none\n"),
    }
    true
}

/// 处理诊断参数；返回 `true` 表示已处理、应直接退出。
pub fn run(args: &[String]) -> bool {
    if args.iter().any(|a| a == "--version") {
        platform::out(&format!(
            "rust-fancyzones-core {}\n",
            env!("CARGO_PKG_VERSION")
        ));
        return true;
    }
    if args.iter().any(|a| a == "--dump-zones") {
        dump_zones();
        return true;
    }
    if let Some(pos) = args.iter().position(|a| a == "--zone-at") {
        let value = args.get(pos + 1).map(|s| s.as_str()).unwrap_or("");
        return zone_at_point(value);
    }
    false
}
