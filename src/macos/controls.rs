//! AppKit 控件工厂与读写小工具（NSButton / NSTextField / NSPopUpButton）。

use super::ffi::{Id, CGRect};
use super::msg::{
    msg0_i64, msg0_id, msg1_id, msg1_rect_id, msg2_rect_bool_id, msg3_id, msg_void1_bool,
    msg_void1_id, msg_void1_i64, msg_void1_rect,
};
use super::objc::{cls, nsstring, nsstring_to_utf8, selector};

pub unsafe fn make_label(text: &str, rect: CGRect) -> Id {
    let label = msg1_id(cls("NSTextField") as Id, "labelWithString:", nsstring(text));
    msg_void1_rect(label, "setFrame:", rect);
    label
}

pub unsafe fn make_status_label(rect: CGRect) -> Id {
    let field = msg0_id(cls("NSTextField") as Id, "alloc");
    let field = msg1_rect_id(field, "initWithFrame:", rect);
    msg_void1_bool(field, "setEditable:", false);
    msg_void1_bool(field, "setSelectable:", false);
    msg_void1_bool(field, "setBezeled:", false);
    msg_void1_bool(field, "setDrawsBackground:", false);
    msg_void1_i64(field, "setMaximumNumberOfLines:", 3);
    msg_void1_id(field, "setStringValue:", nsstring("就绪"));
    field
}

pub unsafe fn make_checkbox(title: &str, rect: CGRect, target: Id, action: &str) -> Id {
    let button = msg3_id(
        cls("NSButton") as Id,
        "checkboxWithTitle:target:action:",
        nsstring(title),
        target,
        selector(action) as Id,
    );
    msg_void1_rect(button, "setFrame:", rect);
    button
}

pub unsafe fn make_button(title: &str, rect: CGRect, target: Id, action: &str) -> Id {
    let button = msg3_id(
        cls("NSButton") as Id,
        "buttonWithTitle:target:action:",
        nsstring(title),
        target,
        selector(action) as Id,
    );
    msg_void1_rect(button, "setFrame:", rect);
    button
}

pub unsafe fn make_field(rect: CGRect) -> Id {
    let field = msg0_id(cls("NSTextField") as Id, "alloc");
    let field = msg1_rect_id(field, "initWithFrame:", rect);
    msg_void1_bool(field, "setEditable:", true);
    msg_void1_bool(field, "setBezeled:", true);
    msg_void1_bool(field, "setDrawsBackground:", true);
    field
}

pub unsafe fn make_popup(rect: CGRect) -> Id {
    let popup = msg0_id(cls("NSPopUpButton") as Id, "alloc");
    msg2_rect_bool_id(popup, "initWithFrame:pullsDown:", rect, false)
}

pub unsafe fn set_checkbox(button: Id, on: bool) {
    msg_void1_i64(button, "setState:", if on { 1 } else { 0 });
}

pub unsafe fn checkbox_on(button: Id) -> bool {
    msg0_i64(button, "state") != 0
}

pub unsafe fn set_field_text(field: Id, text: &str) {
    msg_void1_id(field, "setStringValue:", nsstring(text));
}

pub unsafe fn field_text(field: Id) -> String {
    nsstring_to_utf8(msg0_id(field, "stringValue"))
}

pub unsafe fn popup_add(popup: Id, title: &str) {
    msg_void1_id(popup, "addItemWithTitle:", nsstring(title));
}

pub unsafe fn popup_select(popup: Id, index: i64) {
    msg_void1_i64(popup, "selectItemAtIndex:", index);
}

pub unsafe fn popup_index(popup: Id) -> i64 {
    msg0_i64(popup, "indexOfSelectedItem")
}
