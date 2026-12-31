//! 主窗口与卡片控件的同步：重建卡项、卡片命令分派、模板新建、双击套用。
//! 写盘只经既有写层（`data::*` 写 `custom-layouts.json`，`applied::apply_layout` 写 `applied-layouts.json`）。

use crate::applied;
use crate::editor_templates as templates;
use crate::i18n;
use crate::layout_parse;

use super::cards::{self, CardItem};
use super::cards_api;
use super::data;
use super::params;
use super::thumbs;
use super::ui::Editor;

/// 模板卡数量（`items` 里模板段与前缀长度）。
pub(super) fn template_count() -> usize {
    templates::TEMPLATES.len()
}

fn badge_of(
    layout: &data::EditorLayout,
    defaults: &(Option<String>, Option<String>),
) -> Option<&'static str> {
    let hit = |uuid: &Option<String>| {
        uuid.as_deref()
            .is_some_and(|u| u.eq_ignore_ascii_case(&layout.uuid))
    };
    if hit(&defaults.0) {
        Some("editor_default_tag_h")
    } else if hit(&defaults.1) {
        Some("editor_default_tag_v")
    } else {
        None
    }
}

impl Editor {
    /// 从配置重新读入布局并重建卡片；`keep` 为希望保持选中的布局下标。
    pub(super) fn reload_layouts(&mut self, keep: Option<usize>) {
        match data::load_layouts() {
            Ok(list) => self.layouts = list,
            Err(err) => {
                self.layouts.clear();
                self.selected = None;
                self.clear_fields();
                cards_api::set_items(self.cards, Vec::new(), template_count());
                self.set_status(&i18n::tf("editor_save_failed", &[&err]));
                self.redraw_preview();
                return;
            }
        }
        let defaults = data::default_uuids();
        let mut items = Vec::with_capacity(template_count() + self.layouts.len());
        for index in 0..template_count() {
            items.push(CardItem {
                title: i18n::t(templates::get(index).label_key).to_string(),
                badge: None,
                zones: thumbs::template_zones(index),
            });
        }
        for layout in &self.layouts {
            items.push(CardItem {
                title: layout.name.clone(),
                badge: badge_of(layout, &defaults),
                zones: thumbs::zones_of(layout, &self.target),
            });
        }
        cards_api::set_items(self.cards, items, template_count());
        if self.layouts.is_empty() {
            self.selected = None;
            self.clear_fields();
            self.set_status(i18n::t("editor_no_layouts"));
            self.redraw_preview();
            return;
        }
        let index = keep.unwrap_or(0).min(self.layouts.len() - 1);
        self.select_index(index);
    }

    /// 卡片控件的 `WM_COMMAND` 通知分派（`code` 为通知码）。
    pub(super) fn on_cards_command(&mut self, code: u32) {
        match code {
            cards::NOTIFY_SELECT => {
                if let Some(index) = cards_api::selected(self.cards) {
                    self.on_card_selected(index);
                }
            }
            cards::NOTIFY_ACTIVATE => self.on_card_activate(),
            cards::NOTIFY_DELETE => self.delete_layout(),
            _ => {}
        }
    }

    /// 卡片选中：只接受自定义卡（模板卡不改变编辑对象）。
    fn on_card_selected(&mut self, absolute: usize) {
        if absolute >= template_count() {
            self.select_index(absolute - template_count());
        }
    }

    /// 激活光标卡：模板卡（下标 < 模板数）新建，自定义卡套用到目标显示器。
    fn on_card_activate(&mut self) {
        let Some(index) = cards_api::cursor(self.cards) else {
            return;
        };
        if index < template_count() {
            self.add_layout_from_template(index);
            return;
        }
        self.on_card_selected(index);
        self.apply_selected();
    }

    /// 按模板下标新建布局：重载后选中新卡（默认名按当前语言 + 序号避开重名）。
    pub(super) fn add_layout_from_template(&mut self, template: usize) {
        let name = self.next_default_name();
        match data::add_layout_from(template, &name) {
            Ok(layout) => {
                self.reload_layouts(None);
                self.select_uuid(&layout.uuid);
                self.set_status(i18n::t("editor_added"));
            }
            Err(err) => self.set_status(&i18n::tf("editor_add_failed", &[&err])),
        }
    }

    /// 把当前选中布局套用到目标显示器：布局视图从配置重读，保证与设置面板写出的结构一致。
    fn apply_selected(&mut self) {
        let Some(index) = self.selected else {
            return;
        };
        let Some(layout) = self.layouts.get(index).cloned() else {
            return;
        };
        let Some(monitor) = params::find_monitor(&self.target) else {
            self.set_status(i18n::t("editor_no_monitor"));
            return;
        };
        let views = layout_parse::custom_views(&[]);
        let Some(view) = views
            .iter()
            .find(|v| v.uuid.eq_ignore_ascii_case(&layout.uuid))
        else {
            self.set_status(&i18n::tf("editor_apply_failed", &[&layout.name]));
            return;
        };
        match applied::apply_layout(view, &monitor) {
            Ok(_) => self.set_status(&i18n::tf("editor_applied_to", &[&monitor.label()])),
            Err(err) => self.set_status(&i18n::tf("editor_apply_failed", &[&err])),
        }
    }
}
