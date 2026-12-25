//! macOS 设置面板逻辑：从 settings.json 刷新控件、保存写回、套用布局到所选显示器。

use crate::backend::{self, LayoutSpec, WindowBackend};
use crate::layouts;
use crate::store::Store;
use crate::zone_geometry;

use super::controls::{
    checkbox_on, field_text, popup_add, popup_index, popup_select, set_checkbox, set_field_text,
};
use super::ffi::Id;
use super::msg::{msg_void0, msg_void1_id};
use super::objc::nsstring;
use super::state::{lock_state, UiState};

/// 从 settings.json 重新读取开关、数值与布局/显示器列表，刷新面板控件。
pub fn refresh_from_store(st: &mut UiState) {
    let store = Store::load();
    unsafe {
        for (key, ptr) in &st.toggles {
            set_checkbox(*ptr as Id, store.get_bool(key, false));
        }
        if let Some(ptr) = st.opacity_field {
            let value = store.get_int("fancyzones_highlight_opacity", 50);
            set_field_text(ptr as Id, &value.to_string());
        }
        if let Some(ptr) = st.color_field {
            let color = store.get_string("fancyzones_zoneHighlightColor", "");
            set_field_text(ptr as Id, &color);
        }
        if let Some(ptr) = st.excluded_field {
            let excluded = store
                .get_string("fancyzones_excluded_apps", "")
                .replace('\r', "|");
            set_field_text(ptr as Id, &excluded);
        }
    }

    st.layouts = layouts::list_views();
    if let Some(ptr) = st.layout_popup {
        let popup = ptr as Id;
        unsafe {
            msg_void0(popup, "removeAllItems");
            if st.layouts.is_empty() {
                popup_add(popup, "（没有自定义布局，可在本体内创建）");
            } else {
                for view in &st.layouts {
                    let title = format!(
                        "{}  ·  {}  ·  {} 分区",
                        view.name, view.geometry, view.zone_count
                    );
                    popup_add(popup, &title);
                }
                popup_select(popup, 0);
            }
        }
    }

    st.displays = backend::platform_backend().displays().unwrap_or_default();
    if let Some(ptr) = st.display_popup {
        let popup = ptr as Id;
        unsafe {
            msg_void0(popup, "removeAllItems");
            if st.displays.is_empty() {
                popup_add(popup, "（没有检测到显示器）");
            } else {
                for display in &st.displays {
                    let title = format!(
                        "{}  {}×{}  {}",
                        display.name, display.width, display.height, display.id
                    );
                    popup_add(popup, &title);
                }
                popup_select(popup, 0);
            }
        }
    }
}

pub fn set_status(st: &UiState, text: &str) {
    if let Some(ptr) = st.status_label {
        unsafe {
            msg_void1_id(ptr as Id, "setStringValue:", nsstring(text));
        }
    }
}

/// 读取面板控件并写回 settings.json（走共享 `Store`：`.bak` 备份 + 临时文件覆盖）。
pub fn save_controls() {
    let st = lock_state();
    let mut store = Store::load();
    unsafe {
        for (key, ptr) in &st.toggles {
            store.set_bool(key, checkbox_on(*ptr as Id));
        }
        if let Some(ptr) = st.opacity_field {
            let field = ptr as Id;
            let raw = field_text(field);
            let current = store.get_int("fancyzones_highlight_opacity", 50);
            let value = raw.trim().parse::<i32>().unwrap_or(current).clamp(0, 100);
            store.set_int("fancyzones_highlight_opacity", value);
            set_field_text(field, &value.to_string());
        }
        if let Some(ptr) = st.color_field {
            let raw = field_text(ptr as Id).trim().to_string();
            if !raw.is_empty() {
                store.set_string("fancyzones_zoneHighlightColor", &raw);
            }
        }
        if let Some(ptr) = st.excluded_field {
            let raw = field_text(ptr as Id);
            let normalized = raw.replace('|', "\r");
            store.set_string("fancyzones_excluded_apps", &normalized);
        }
        match store.save() {
            Ok(()) => set_status(&st, "已保存到 settings.json"),
            Err(err) => set_status(&st, &format!("保存失败：{err}")),
        }
    }
}

/// 把下拉框选中的布局绑定到选中的显示器（写入 macos-layouts.json）。
pub fn apply_selected_layout() {
    let st = lock_state();
    let (Some(layout_ptr), Some(display_ptr)) = (st.layout_popup, st.display_popup) else {
        return;
    };
    let (layout_index, display_index) = unsafe {
        (
            popup_index(layout_ptr as Id),
            popup_index(display_ptr as Id),
        )
    };
    if layout_index < 0 || layout_index as usize >= st.layouts.len() {
        set_status(&st, "请选择一个可用布局");
        return;
    }
    if display_index < 0 || display_index as usize >= st.displays.len() {
        set_status(&st, "没有可用显示器（需先授予辅助功能权限）");
        return;
    }
    let view = st.layouts[layout_index as usize].clone();
    let display = st.displays[display_index as usize].clone();
    let zones = zone_geometry::zones_for_view(&view);
    if zones.is_empty() {
        set_status(&st, "该布局没有可用的分区数据");
        return;
    }
    let spec = LayoutSpec {
        uuid: view.uuid.clone(),
        name: view.name.clone(),
        zones,
    };
    match backend::platform_backend().apply_layout(&display.id, &spec) {
        Ok(()) => {
            let message = format!(
                "已把「{}」（{} 个分区）绑定到 {}，拖动窗口松手即可吸附",
                view.name,
                spec.zones.len(),
                display.name
            );
            set_status(&st, &message);
        }
        Err(err) => set_status(&st, &format!("套用失败：{err}")),
    }
}
