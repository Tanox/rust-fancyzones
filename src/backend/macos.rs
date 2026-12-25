//! macOS 窗口后端：CoreGraphics（Quartz）枚举显示器并读取工作区坐标；
//! Accessibility（AXUIElement）用于读取/调整窗口位置与大小（见 `macos::ax` / `macos::snap`）。
//! 布局绑定（显示器 → 布局分区）持久化到配置目录 `macos-layouts.json`，供拖窗吸附使用。

use super::{DisplayInfo, LayoutSpec, WindowBackend};
use crate::layouts::{self, LayoutView};
use crate::zone_geometry;

pub struct MacBackend;

impl MacBackend {
    pub fn new() -> Self {
        Self
    }

    /// `--apply-layout <布局名/序号/uuid> <显示器序号或 id>`：
    /// 解析布局分区并把「显示器 → 布局」绑定写入 `macos-layouts.json`。
    pub fn apply_selection(&self, layout_sel: &str, display_sel: &str) -> Result<String, String> {
        let view = resolve_layout(layout_sel)?;
        let zones = zone_geometry::zones_for_view(&view);
        if zones.is_empty() {
            return Err(format!("布局「{}」没有可用的分区数据", view.name));
        }
        let display = resolve_display(self, display_sel)?;
        let count = zones.len();
        let spec = LayoutSpec {
            uuid: view.uuid.clone(),
            name: view.name.clone(),
            zones,
        };
        self.apply_layout(&display.id, &spec)?;
        Ok(format!(
            "已为显示器「{}」（{}）套用布局「{}」（{} 个分区）；拖动窗口到该显示器松手即可吸附。",
            display.name, display.id, view.name, count
        ))
    }
}

impl WindowBackend for MacBackend {
    fn platform(&self) -> &'static str {
        "macos（AppKit + Accessibility/Quartz）"
    }

    fn displays(&self) -> Result<Vec<DisplayInfo>, String> {
        let raw = crate::macos::displays::active();
        if raw.is_empty() {
            return Err("未检测到可用显示器（CoreGraphics 返回空列表）".into());
        }
        Ok(raw
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let width = item.bounds.size.width.round() as i32;
                let height = item.bounds.size.height.round() as i32;
                let label = if item.primary {
                    "主显示器".to_string()
                } else {
                    format!("显示器 {}", index + 1)
                };
                DisplayInfo {
                    id: crate::macos::displays::display_id(item.id),
                    name: format!("{label}（{width}×{height}）"),
                    x: item.bounds.origin.x.round() as i32,
                    y: item.bounds.origin.y.round() as i32,
                    width,
                    height,
                    primary: item.primary,
                }
            })
            .collect())
    }

    fn apply_layout(&self, display_id: &str, layout: &LayoutSpec) -> Result<(), String> {
        if !display_id.starts_with("display-") {
            return Err(format!("无法识别的显示器 id：{display_id}"));
        }
        if layout.zones.is_empty() {
            return Err("布局没有分区，无法绑定".into());
        }
        let display_name = self
            .displays()
            .ok()
            .and_then(|list| list.into_iter().find(|item| item.id == display_id))
            .map(|item| item.name)
            .unwrap_or_else(|| display_id.to_string());
        let assignment = crate::layout_assignments::Assignment {
            display_id: display_id.to_string(),
            display_name,
            layout_uuid: layout.uuid.clone(),
            layout_name: layout.name.clone(),
            zones: layout.zones.clone(),
        };
        crate::layout_assignments::assign(&assignment)
    }
}

fn resolve_display(backend: &MacBackend, token: &str) -> Result<DisplayInfo, String> {
    let list = backend.displays()?;
    let token = token.trim();
    if let Ok(index) = token.parse::<usize>() {
        if index >= 1 && index <= list.len() {
            return Ok(list[index - 1].clone());
        }
        return Err(format!(
            "显示器序号 {index} 超出范围（可用 1–{}）",
            list.len()
        ));
    }
    if let Some(found) = list
        .iter()
        .find(|item| item.id == token || item.name.contains(token))
    {
        return Ok(found.clone());
    }
    Err(format!(
        "找不到显示器：{token}（可用：{}）",
        list.iter()
            .map(|item| format!("{} / {}", item.id, item.name))
            .collect::<Vec<_>>()
            .join("，")
    ))
}

fn resolve_layout(token: &str) -> Result<LayoutView, String> {
    let list = layouts::list_views();
    if list.is_empty() {
        return Err("没有可用的自定义布局".into());
    }
    let token = token.trim();
    if let Ok(index) = token.parse::<usize>() {
        if index >= 1 && index <= list.len() {
            return Ok(list[index - 1].clone());
        }
        return Err(format!(
            "布局序号 {index} 超出范围（可用 1–{}）",
            list.len()
        ));
    }
    if let Some(found) = list
        .iter()
        .find(|view| view.uuid.eq_ignore_ascii_case(token))
    {
        return Ok(found.clone());
    }
    if let Some(found) = list.iter().find(|view| view.name == token) {
        return Ok(found.clone());
    }
    if let Some(found) = list.iter().find(|view| view.name.contains(token)) {
        return Ok(found.clone());
    }
    Err(format!(
        "找不到布局：{token}（可用：{}）",
        list.iter()
            .map(|view| view.name.clone())
            .collect::<Vec<_>>()
            .join("，")
    ))
}
