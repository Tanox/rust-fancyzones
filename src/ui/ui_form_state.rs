//! 设置面板窗体的字段分组：把「滚动容器 + 页签」这一组彼此强相关的状态从 `Form`
//! 的平坦字段表里拆出来。方法仍各自 `impl Form`，只是取值路径变成 `self.pane.*`。

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::HFONT;

use crate::draw_util::{dpi_scale, FONT_FACE};
use crate::platform::font;

/// 滚动容器与页签状态：内容高度、可视高度、当前页号与每页的滚动位置；
/// 另含搜索框句柄与已归一化的查询串（搜索时按分组过滤当前页，见 `ui_search`）。
pub(super) struct Pane {
    pub(super) scroll: HWND,
    pub(super) tab: HWND,
    pub(super) tab_index: usize,
    pub(super) tab_scroll: Vec<i32>,
    pub(super) scroll_y: i32,
    pub(super) content_h: i32,
    pub(super) view_h: i32,
    pub(super) search: HWND,
    pub(super) query: Option<String>,
}

impl Pane {
    /// `pages` 是页签数量，用来给每页滚动位置开槽；页号与滚动位置都由调用方随后设置。
    pub(super) fn new(scroll: HWND, pages: usize) -> Self {
        Self {
            scroll,
            tab: HWND::default(),
            tab_index: 0,
            tab_scroll: vec![0; pages],
            scroll_y: 0,
            content_h: 0,
            view_h: 0,
            search: HWND::default(),
            query: None,
        }
    }
}

/// 字体与度量：DPI、按 96 基准算出的缩放系数，以及控件字体。
/// 三者在建控件、排版、自绘里总是一起用，单独散放容易被漏同步（改 DPI 却漏换字体）。
pub(super) struct Metrics {
    pub(super) dpi: u32,
    pub(super) scale: f32,
    pub(super) font: HFONT,
}

impl Metrics {
    /// 字体按面板固定字号 9pt 建，随 `dpi` 缩放；句柄由窗体在销毁时统一释放。
    pub(super) fn new(dpi: u32) -> Self {
        Self {
            dpi,
            scale: dpi_scale(dpi),
            font: font(FONT_FACE, 9.0, dpi, false),
        }
    }
}

/// 底栏与页内「动作型」控件句柄：保存/关闭/打开配置/检查更新、开机自启复选框、
/// 备份导出/恢复/打开目录三枚按钮。它们的共同点是由窗体统一放置、统一改字体、统一灰显。
pub(super) struct Controls {
    pub(super) btn_save: HWND,
    pub(super) btn_close: HWND,
    pub(super) btn_open: HWND,
    pub(super) btn_update: HWND,
    pub(super) autostart_box: HWND,
    pub(super) btn_export_backup: HWND,
    pub(super) btn_restore_backup: HWND,
    pub(super) btn_open_backup_dir: HWND,
    pub(super) btn_apply: HWND,
    pub(super) btn_add_excluded: HWND,
    pub(super) btn_del_excluded: HWND,
    pub(super) tip: HWND,
}

impl Controls {
    /// 句柄都由 `build()` 随后创建并回填，这里只给出空句柄占位。
    pub(super) fn empty() -> Self {
        Self {
            btn_save: HWND::default(),
            btn_close: HWND::default(),
            btn_open: HWND::default(),
            btn_update: HWND::default(),
            autostart_box: HWND::default(),
            btn_export_backup: HWND::default(),
            btn_restore_backup: HWND::default(),
            btn_open_backup_dir: HWND::default(),
            btn_apply: HWND::default(),
            btn_add_excluded: HWND::default(),
            btn_del_excluded: HWND::default(),
            tip: HWND::default(),
        }
    }
}

/// 输入类控件句柄：不透明度滑块与其数值框、颜色预览块、
/// 布局列表与显示器下拉、排除应用列表，以及关于页的备份列表与「界面语言」下拉。
pub(super) struct Inputs {
    pub(super) track: HWND,
    pub(super) track_value: HWND,
    pub(super) swatch: HWND,
    pub(super) list: HWND,
    pub(super) monitor_list: HWND,
    pub(super) lang_combo: HWND,
    pub(super) backup_list: HWND,
    pub(super) excluded: HWND,
}

impl Inputs {
    /// 句柄由 `build()` 随后创建并回填，这里只给空占位。
    pub(super) fn empty() -> Self {
        Self {
            track: HWND::default(),
            track_value: HWND::default(),
            swatch: HWND::default(),
            list: HWND::default(),
            monitor_list: HWND::default(),
            lang_combo: HWND::default(),
            backup_list: HWND::default(),
            excluded: HWND::default(),
        }
    }
}

/// 控件集合与数据集合：29 个自绘开关、2 个枚举下拉、热键行、颜色行、整数行，
/// 以及重译用的文案登记表、布局列表的灰显标记、布局/显示器/备份三份数据。
/// 这一组都是 `Vec`，共同点是「建控件时 push、保存或重译时遍历」。
pub(super) struct Collections {
    pub(super) toggles: Vec<(&'static str, HWND)>,
    pub(super) combos: Vec<(&'static str, HWND)>,
    pub(super) hotkeys: Vec<(&'static str, HWND)>,
    pub(super) colors: Vec<crate::ui::widgets::ColorField>,
    pub(super) ints: Vec<crate::ui::widgets::IntField>,
    pub(super) labels: Vec<(&'static str, HWND)>,
    pub(super) gray: Vec<bool>,
    pub(super) layout_list: Vec<crate::layouts::LayoutView>,
    pub(super) monitors: Vec<crate::monitors::Monitor>,
    pub(super) backup_infos: Vec<crate::backup_export::BackupInfo>,
}

impl Collections {
    /// 全部从空集合起步，由 `build()` / `refresh_layout_rows()` 等内容来源逐个填。
    pub(super) fn empty() -> Self {
        Self {
            toggles: Vec::new(),
            combos: Vec::new(),
            hotkeys: Vec::new(),
            colors: Vec::new(),
            ints: Vec::new(),
            labels: Vec::new(),
            gray: Vec::new(),
            layout_list: Vec::new(),
            monitors: Vec::new(),
            backup_infos: Vec::new(),
        }
    }

    /// 登记一条「词条键 + 控件句柄」，重译时按登记表原地换字。
    pub(super) fn push_label(&mut self, key: &'static str, hwnd: HWND) {
        self.labels.push((key, hwnd));
    }
}

/// 分组与摆放：分组框句柄、分组定义（标题键 + 行数），以及每个子控件的默认位置。
/// 布局、滚动与重译三条路径都按这张表走，三者必须一一对应，所以放一起。
pub(super) struct Rows {
    pub(super) groups: Vec<HWND>,
    pub(super) group_defs: Vec<(&'static str, i32)>,
    pub(super) placements: Vec<crate::ui::widgets::Placement>,
}

impl Rows {
    pub(super) fn empty() -> Self {
        Self {
            groups: Vec::new(),
            group_defs: Vec::new(),
            placements: Vec::new(),
        }
    }
}

/// 配置与脏标记：`Store` 持有内存态配置，`dirty` 记录是否有未保存改动，
/// `color` 是「区域高亮颜色」的当前值（`colors` 表里还有按行拆的副本）。
pub(super) struct Data {
    pub(super) store: crate::store::Store,
    pub(super) dirty: bool,
    pub(super) color: String,
}

impl Data {
    pub(super) fn new(store: crate::store::Store, color: String) -> Self {
        Self {
            store,
            dirty: false,
            color,
        }
    }
}
