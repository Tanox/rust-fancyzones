//! 显示器旋转预览的纯计算：窗口轮廓收缩、最小尺寸判定、内容编号轮转与编号强调色。

use windows::Win32::Foundation::RECT;

use super::commands::rotated_index;

/// 轮廓相对窗口矩形的缩放比例（对齐上游 `ShrinkRect(rect, 0.82f)`）。
pub(super) const OUTLINE_SCALE: f32 = 0.82;
/// 轮廓最小可见边长（对齐上游 `DrawMonitorRotationPreview` 的 18px 阈值）。
const MIN_OUTLINE_SIZE: i32 = 18;
/// 上游 `MonitorAccentColor` 的六色循环（RGB）。
const ACCENTS: [(u8, u8, u8); 6] = [
    (97, 194, 255),
    (115, 232, 148),
    (255, 179, 71),
    (219, 143, 255),
    (87, 237, 224),
    (255, 122, 140),
];

/// 以矩形中心为基准收缩（上游 `ShrinkRect`：各边内缩 `(1 - scale) / 2`）。
pub(super) fn shrink_rect(rect: RECT, scale: f32) -> RECT {
    let width = (rect.right - rect.left) as f32;
    let height = (rect.bottom - rect.top) as f32;
    let dx = (width * (1.0 - scale) / 2.0).round() as i32;
    let dy = (height * (1.0 - scale) / 2.0).round() as i32;
    RECT {
        left: rect.left + dx,
        top: rect.top + dy,
        right: rect.right - dx,
        bottom: rect.bottom - dy,
    }
}

/// 收缩后的轮廓是否达到最小可绘制尺寸。
pub(super) fn is_drawable(rect: &RECT) -> bool {
    rect.right - rect.left >= MIN_OUTLINE_SIZE && rect.bottom - rect.top >= MIN_OUTLINE_SIZE
}

/// 提交轮转后内容编号的落点：`rotated[target] = numbers[source]`
/// （对齐上游 `RotateMonitorRotationContentNumbers`）。
pub(super) fn rotate_numbers(numbers: &[usize], reverse: bool) -> Vec<usize> {
    let count = numbers.len();
    let mut rotated = vec![0; count];
    for (source, number) in numbers.iter().enumerate() {
        rotated[rotated_index(source, count, reverse)] = *number;
    }
    rotated
}

/// 显示器编号对应的强调色（0 号按 1 处理，六色循环）。
pub(super) fn accent_color(number: usize) -> (u8, u8, u8) {
    ACCENTS[(number.max(1) - 1) % ACCENTS.len()]
}

/// 编号徽标半径（像素）：`min(宽, 高) * 0.14`，限制在 82–170 DIP（按 DPI 缩放）。
pub(super) fn badge_radius(width: i32, height: i32, dpi: u32) -> i32 {
    let scale = crate::draw_util::dpi_scale(dpi.max(1));
    let smaller = width.min(height).max(0) as f32;
    (smaller * 0.14).clamp(82.0 * scale, 170.0 * scale) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn shrink_rect_keeps_center_and_rejects_tiny_rects() {
        let shrunk = shrink_rect(rect(100, 100, 200, 200), OUTLINE_SCALE);
        assert_eq!(shrunk, rect(109, 109, 191, 191));
        assert!(is_drawable(&shrunk));
        let tiny = shrink_rect(rect(0, 0, 20, 20), OUTLINE_SCALE);
        assert!(!is_drawable(&tiny));
    }

    #[test]
    fn rotate_numbers_moves_numbers_forward_and_backward() {
        assert_eq!(rotate_numbers(&[1, 2, 3], false), vec![3, 1, 2]);
        assert_eq!(rotate_numbers(&[1, 2, 3], true), vec![2, 3, 1]);
        assert_eq!(rotate_numbers(&[], false), Vec::<usize>::new());
    }

    #[test]
    fn accent_color_cycles_six_colors_and_clamps_zero() {
        assert_eq!(accent_color(1), ACCENTS[0]);
        assert_eq!(accent_color(6), ACCENTS[5]);
        assert_eq!(accent_color(7), ACCENTS[0]);
        assert_eq!(accent_color(0), ACCENTS[0]);
    }

    #[test]
    fn badge_radius_clamps_and_scales_with_dpi() {
        assert_eq!(badge_radius(1920, 1080, 96), 151);
        assert_eq!(badge_radius(800, 600, 96), 84);
        assert_eq!(badge_radius(320, 200, 96), 82);
        assert_eq!(badge_radius(4000, 3000, 96), 170);
        assert_eq!(badge_radius(1920, 1080, 144), 151);
        assert_eq!(badge_radius(400, 300, 144), 123);
        assert_eq!(badge_radius(8000, 6000, 144), 255);
    }
}
