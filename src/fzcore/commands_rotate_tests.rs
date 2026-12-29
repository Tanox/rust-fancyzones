//! 旋转模式纯函数单测（显示器拓扑排序、比例映射、索引环绕）。

use windows::Win32::Foundation::RECT;

use super::*;
use crate::monitors::Monitor;

fn monitor(handle: isize, work: RECT) -> MonitorGeom {
    MonitorGeom {
        handle,
        monitor: Monitor {
            monitor: format!("M{handle}"),
            instance: String::new(),
            number: handle as i32,
            serial: String::new(),
            virtual_desktop: String::new(),
            device_name: format!("M{handle}"),
            width: work.right - work.left,
            height: work.bottom - work.top,
            primary: handle == 1,
        },
        work,
        dpi: 96,
    }
}

#[test]
fn order_monitors_prefers_top_left_and_row_order() {
    let rect = |l, t, r, b| RECT {
        left: l,
        top: t,
        right: r,
        bottom: b,
    };
    // 主屏 (0,0)-(1920,1080)、右侧副屏、下方副屏
    let right = monitor(2, rect(1920, 0, 3840, 1080));
    let main = monitor(1, rect(0, 0, 1920, 1080));
    let below = monitor(3, rect(0, 1080, 1920, 2160));
    let order = order_monitors(vec![below, right, main]);
    let handles: Vec<isize> = order.iter().map(|m| m.handle).collect();
    assert_eq!(handles, vec![1, 2, 3]);
}

#[test]
fn map_rect_scales_proportionally_between_work_areas() {
    let src = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    let dst = RECT {
        left: 1920,
        top: 0,
        right: 3840,
        bottom: 1080,
    };
    let half = RECT {
        left: 0,
        top: 0,
        right: 960,
        bottom: 540,
    };
    let mapped = map_rect(&half, &src, &dst);
    assert_eq!(
        mapped,
        RECT {
            left: 1920,
            top: 0,
            right: 2880,
            bottom: 540
        }
    );
    // 分辨率不同（含四舍五入）与负坐标原点
    let small = RECT {
        left: 0,
        top: 0,
        right: 1600,
        bottom: 900,
    };
    let window = RECT {
        left: 800,
        top: 450,
        right: 1600,
        bottom: 900,
    };
    let dst2 = RECT {
        left: -1280,
        top: 0,
        right: 0,
        bottom: 720,
    };
    let out = map_rect(&window, &small, &dst2);
    assert_eq!(
        out,
        RECT {
            left: -640,
            top: 360,
            right: 0,
            bottom: 720
        }
    );
}

#[test]
fn rotated_index_wraps_around() {
    assert_eq!(rotated_index(0, 3, false), 1);
    assert_eq!(rotated_index(2, 3, false), 0);
    assert_eq!(rotated_index(0, 3, true), 2);
    assert_eq!(rotated_index(1, 3, true), 0);
}
