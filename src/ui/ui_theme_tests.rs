//! `ui_theme` 的单测：暗色调色板的 `COLORREF` 合法性与对比度底线。

use super::*;

/// 调色板颜色必须是合法 `COLORREF`：高位（保留字节）为 0，否则 GDI 按未定义处理。
#[test]
fn dark_palette_colors_are_valid_colorref() {
    let all = [
        DARK_PANEL,
        DARK_GROUP,
        DARK_SHEET,
        DARK_FIELD,
        DARK_EDGE,
        DARK_DIVIDER,
        DARK_TEXT,
        DARK_MUTED,
        DARK_ACCENT,
        DARK_ON_ACCENT,
        DARK_HANDLE,
    ];
    for color in all {
        assert_eq!(color >> 24, 0, "COLORREF 高字节必须为 0：{color:#010X}");
    }
}

/// 对比度底线：正文要明显亮于底色，次要文字不能与底色同色。
#[test]
fn dark_palette_keeps_text_readable() {
    let (text, panel) = (DARK_TEXT & 0xFF, DARK_PANEL & 0xFF);
    assert!(text > panel + 0x40, "正文应明显亮于面板底色");
    assert_ne!(DARK_MUTED, DARK_PANEL);
}
