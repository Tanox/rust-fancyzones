//! 设置面板外观分区：高亮颜色、不透明度、热键外其余外观行与布局名标签等数值项。

use windows::core::w;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::i18n;
use crate::platform as p;
use crate::w32;

use super::swatch::SwatchState;
use super::widgets::{child, parse_color};
use super::{Form, Placement, ID_COLOR, ID_SWATCH, ID_TRACK, WS_TABSTOP_BIT};

impl Form {
    pub(super) fn build_appearance(&mut self, inst: HINSTANCE) {
        let scroll = self.pane.scroll;

        let color_label = child(
            scroll,
            w!("STATIC"),
            i18n::t("label_highlight_color"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(color_label, self.metrics.font);
        self.collections
            .push_label("label_highlight_color", color_label);
        self.rows.placements.push(Placement {
            hwnd: color_label,
            group: 3,
            x: 14,
            y: 134,
            w: 170,
            h: 20,
            stretch: false,
        });

        let swatch = child(scroll, w!("FZSwatch"), "", 0, 0, ID_SWATCH, inst);
        let swatch_state = Box::new(SwatchState {
            color: parse_color(&self.data.color),
        });
        // SAFETY: 刚 `Box::new` 的状态用 `into_raw` 交给色块窗口，`FZSwatch` 的
        // `WM_DESTROY` 里 `Box::from_raw` 回收一次。
        unsafe { SetWindowLongPtrW(swatch, GWLP_USERDATA, Box::into_raw(swatch_state) as isize) };
        self.inputs.swatch = swatch;
        self.rows.placements.push(Placement {
            hwnd: swatch,
            group: 3,
            x: 190,
            y: 132,
            w: 30,
            h: 24,
            stretch: false,
        });

        let color_button = child(
            scroll,
            w!("BUTTON"),
            i18n::t("btn_color"),
            w32::BS_PUSHBUTTON | WS_TABSTOP_BIT,
            0,
            ID_COLOR,
            inst,
        );
        p::set_font(color_button, self.metrics.font);
        self.collections.labels.push(("btn_color", color_button));
        self.rows.placements.push(Placement {
            hwnd: color_button,
            group: 3,
            x: 226,
            y: 131,
            w: 96,
            h: 26,
            stretch: false,
        });

        let opacity_label = child(
            scroll,
            w!("STATIC"),
            i18n::t("label_opacity"),
            w32::SS_LEFT,
            0,
            0,
            inst,
        );
        p::set_font(opacity_label, self.metrics.font);
        self.collections.push_label("label_opacity", opacity_label);
        self.rows.placements.push(Placement {
            hwnd: opacity_label,
            group: 3,
            x: 14,
            y: 168,
            w: 170,
            h: 20,
            stretch: false,
        });

        let track = child(
            scroll,
            w!("msctls_trackbar32"),
            "",
            w32::TBS_AUTOTICKS | w32::TBS_HORZ | WS_TABSTOP_BIT,
            0,
            ID_TRACK,
            inst,
        );
        w32::send(track, w32::TBM_SETRANGE, 1, (100i32 << 16) as isize);
        w32::send(track, w32::TBM_SETTICFREQ, 10, 0);
        let opacity = self
            .data
            .store
            .get_int("fancyzones_highlight_opacity", 50)
            .clamp(0, 100);
        w32::send(track, w32::TBM_SETPOS, 1, opacity as isize);
        self.inputs.track = track;
        self.rows.placements.push(Placement {
            hwnd: track,
            group: 3,
            x: 190,
            y: 162,
            w: 250,
            h: 30,
            stretch: false,
        });

        let track_value = child(scroll, w!("STATIC"), "50%", w32::SS_LEFT, 0, 0, inst);
        p::set_font(track_value, self.metrics.font);
        self.inputs.track_value = track_value;
        self.rows.placements.push(Placement {
            hwnd: track_value,
            group: 3,
            x: 450,
            y: 168,
            w: 50,
            h: 20,
            stretch: false,
        });
    }

    pub(super) fn build_extra_rows(&mut self) {
        // 补齐外观颜色、布局名标签与其它设置（T-5 剩余项）；行距与单列后的分组高度对齐
        self.add_color_row(3, 200, "fancyzones_zoneColor", "#AACDFF");
        self.add_color_row(3, 228, "fancyzones_zoneBorderColor", "#FFFFFF");
        self.add_color_row(3, 256, "fancyzones_zoneNumberColor", "#000000");

        self.add_combo_row(6, 78, "fancyzones_layoutNameLabelPlacement");
        self.add_color_row(6, 106, "fancyzones_layoutNameLabelTextColor", "#FFFFFF");
        self.add_color_row(
            6,
            134,
            "fancyzones_layoutNameLabelBackgroundColor",
            "#262626",
        );
        self.add_int_row(6, 162, "fancyzones_layoutNameLabelFontSize", 36, 8, 128);
        self.add_int_row(6, 190, "fancyzones_layoutNameLabelPadding", 12, 0, 64);
        self.add_int_row(
            6,
            218,
            "fancyzones_layoutNameLabelDuration",
            1500,
            300,
            10000,
        );

        // 4 个开关占位到 y=20..232，枚举行与两个数值行随之下移（否则会与开关重叠）
        self.add_combo_row(7, 240, "fancyzones_overlappingZonesAlgorithm");
        // 寻找鼠标的两个数值项并排一行：放大倍数（%）与静止判定（ms）
        self.add_int_row_at(7, 14, 268, "find_my_mouse_zoom", 300, (150, 500));
        self.add_int_row_at(7, 300, 268, "find_my_mouse_duration", 250, (100, 800));
    }
}
