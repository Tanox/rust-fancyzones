//! 卡片网格整帧绘制：段标题、卡底、缩略图分区、名称与徽标、边框与焦点框、空状态（分区几何来自 CardItem.zones）。

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;

use crate::i18n;
use crate::w32;

use super::cards::{CardGridState, CardItem};
use super::cards_geom as geom;
use super::preview;
use super::thumbs;

pub(super) fn draw_frame(state: &CardGridState, hdc: HDC) {
    fill(hdc, state.view, sys(COLOR_BTNFACE));
    let s = state.scale;
    let cols = state.cols.max(1);
    section_head(hdc, state, geom::templates_head_top(s), "editor_templates");
    section_head(
        hdc,
        state,
        geom::customs_head_top(state.template_count, cols, s),
        "editor_layouts",
    );
    for (index, rc) in state.rects().iter().enumerate() {
        let screen = shifted(*rc, state.scroll);
        if screen.bottom < state.view.top || screen.top > state.view.bottom {
            continue;
        }
        if let Some(item) = state.items.get(index) {
            card(hdc, state, item, screen, index);
        }
    }
    if state.custom_count() == 0 {
        let top = geom::customs_top(state.template_count, cols, s) - state.scroll;
        let rc = RECT {
            left: geom::px(geom::PAD + 8.0, s),
            top,
            right: state.view.right - geom::px(geom::SB_W, s),
            bottom: top + geom::px(geom::EMPTY_H, s),
        };
        text(
            hdc,
            rc,
            i18n::t("editor_no_layouts"),
            state.font,
            sys(COLOR_GRAYTEXT),
            w32::DT_LEFT | w32::DT_VCENTER | w32::DT_SINGLELINE | w32::DT_END_ELLIPSIS,
        );
    }
}

fn shifted(rc: RECT, scroll: i32) -> RECT {
    RECT {
        left: rc.left,
        top: rc.top - scroll,
        right: rc.right,
        bottom: rc.bottom - scroll,
    }
}

fn section_head(hdc: HDC, state: &CardGridState, head_top: i32, key: &'static str) {
    let s = state.scale;
    let top = head_top - state.scroll;
    let rc = RECT {
        left: geom::px(geom::PAD, s),
        top,
        right: state.view.right - geom::px(geom::SB_W, s),
        bottom: top + geom::px(geom::SEC_HEAD, s),
    };
    text(
        hdc,
        rc,
        i18n::t(key),
        state.font_bold,
        sys(COLOR_WINDOWTEXT),
        w32::DT_LEFT | w32::DT_VCENTER | w32::DT_SINGLELINE,
    );
    let line = RECT {
        left: rc.left,
        top: rc.bottom - 1,
        right: rc.right,
        bottom: rc.bottom,
    };
    fill(hdc, line, sys(COLOR_3DLIGHT));
}

fn card(hdc: HDC, state: &CardGridState, item: &CardItem, rc: RECT, index: usize) {
    let s = state.scale;
    let pad = geom::px(geom::CARD_PAD_X, s);
    let name_top = rc.top + geom::px(geom::NAME_TOP, s);
    let name_h = geom::px(geom::NAME_H, s);
    fill(hdc, rc, sys(COLOR_WINDOW));

    let thumb = RECT {
        left: rc.left + pad,
        top: name_top + name_h + geom::px(geom::NAME_GAP, s),
        right: rc.right - pad,
        bottom: rc.bottom - pad,
    };
    if thumb.right > thumb.left && thumb.bottom > thumb.top {
        fill(hdc, thumb, preview::BG_COLOR);
        for zone in thumbs::fit(&item.zones, thumb) {
            fill(hdc, zone, state.style.zone_color);
            edge(hdc, zone, state.style.border_color, 1);
        }
    }

    let band = RECT {
        left: rc.left + pad,
        top: name_top,
        right: rc.right - pad,
        bottom: name_top + name_h,
    };
    let mut name_band = band;
    if let Some(key) = item.badge {
        text(
            hdc,
            band,
            i18n::t(key),
            state.font,
            sys(COLOR_GRAYTEXT),
            DT_RIGHT | w32::DT_VCENTER | w32::DT_SINGLELINE,
        );
        name_band.right = (name_band.right - geom::px(56.0, s)).max(name_band.left + 1);
    }
    text(
        hdc,
        name_band,
        &item.title,
        state.font_bold,
        sys(COLOR_WINDOWTEXT),
        w32::DT_LEFT | w32::DT_VCENTER | w32::DT_SINGLELINE | w32::DT_END_ELLIPSIS,
    );

    if state.selected == Some(index) {
        edge(hdc, rc, sys(COLOR_HIGHLIGHT), 2);
    } else if state.hover == Some(index) {
        edge(hdc, rc, sys(COLOR_GRAYTEXT), 1);
    } else {
        edge(hdc, rc, sys(COLOR_3DLIGHT), 1);
    }
    if state.focused && state.cursor == Some(index) {
        let inner = RECT {
            left: rc.left + 2,
            top: rc.top + 2,
            right: rc.right - 2,
            bottom: rc.bottom - 2,
        };
        unsafe {
            // SAFETY: `hdc` 是当前可写的绘制 DC，`inner` 只读借用；只画焦点框。
            let _ = DrawFocusRect(hdc, &inner);
        }
    }
}

const DT_RIGHT: u32 = 0x0000_0002;

fn sys(index: SYS_COLOR_INDEX) -> COLORREF {
    COLORREF(unsafe { GetSysColor(index) }) // SAFETY: 无入参的纯查询，失败返回 0。
}

fn fill(hdc: HDC, rect: RECT, color: COLORREF) {
    unsafe {
        // SAFETY: `fill_solid` 内部只建刷-填-删，`hdc` 由调用方保证有效。
        crate::draw_util::fill_solid(hdc, &rect, color);
    }
}

/// 描边 `width` 圈（逐圈内缩 1px，避免建笔）。
fn edge(hdc: HDC, rect: RECT, color: COLORREF, width: i32) {
    for i in 0..width.max(0) {
        let rc = RECT {
            left: rect.left + i,
            top: rect.top + i,
            right: rect.right - i,
            bottom: rect.bottom - i,
        };
        if rc.right <= rc.left || rc.bottom <= rc.top {
            break;
        }
        unsafe {
            // SAFETY: `frame_solid` 内部只建刷-描边-删，`hdc` 与 `rc` 都由本函数保证。
            crate::draw_util::frame_solid(hdc, &rc, color);
        }
    }
}

fn text(hdc: HDC, rect: RECT, content: &str, font: HFONT, color: COLORREF, format: u32) {
    let mut buf: Vec<u16> = content.encode_utf16().collect();
    let mut rc = rect;
    unsafe {
        // SAFETY: `font` 是本控件的缓存字体，只选入-选回不释放；结尾把旧对象放回去。
        let old = SelectObject(hdc, font.into());
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, color);
        DrawTextW(hdc, &mut buf, &mut rc, w32::draw_text_format(format));
        SelectObject(hdc, old);
    }
}
