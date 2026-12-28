//! 布局名标签的位置计算：九宫格锚点（纯逻辑，便于单元测试）。

use windows::Win32::Foundation::RECT;

use crate::fzcore::rect::RectExt;

/// 九宫格锚点：0 左上、1 顶部居中、2 右上、3 左中、4 居中、5 右中、6 左下、7 底部居中、8 右下。
/// 返回标签窗口左上角在屏幕坐标中的位置；越界的取值收敛到 0–8。
pub(super) fn anchor(placement: i32, work: &RECT, width: i32, height: i32) -> (i32, i32) {
    let (col, row) = match placement.clamp(0, 8) {
        0 => (0, 0),
        1 => (1, 0),
        2 => (2, 0),
        3 => (0, 1),
        4 => (1, 1),
        5 => (2, 1),
        6 => (0, 2),
        7 => (1, 2),
        _ => (2, 2),
    };
    let x = match col {
        0 => work.left,
        1 => work.left + (work.width() - width) / 2,
        _ => work.left + work.width() - width,
    };
    let y = match row {
        0 => work.top,
        1 => work.top + (work.height() - height) / 2,
        _ => work.top + work.height() - height,
    };
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::anchor;
    use windows::Win32::Foundation::RECT;

    fn work() -> RECT {
        RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        }
    }

    #[test]
    fn anchor_covers_nine_positions() {
        assert_eq!(anchor(0, &work(), 200, 50), (0, 0));
        assert_eq!(anchor(1, &work(), 200, 50), (860, 0));
        assert_eq!(anchor(2, &work(), 200, 50), (1720, 0));
        assert_eq!(anchor(4, &work(), 200, 50), (860, 515));
        assert_eq!(anchor(8, &work(), 200, 50), (1720, 1030));
    }

    #[test]
    fn anchor_clamps_out_of_range_placement() {
        assert_eq!(anchor(-5, &work(), 200, 50), (0, 0));
        assert_eq!(anchor(99, &work(), 200, 50), (1720, 1030));
    }
}
