//! 编辑器热键的键码模型与文本描述（录制、写配置、命令行共用）。

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Hotkey {
    pub win: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub code: i32,
}

impl Hotkey {
    pub fn describe(&self) -> String {
        if self.code == 0 {
            return "未设置".to_string();
        }
        let mut parts = Vec::new();
        if self.win {
            parts.push("Win".to_string());
        }
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        parts.push(key_name(self.code));
        parts.join(" + ")
    }
}

pub fn key_name(code: i32) -> String {
    match code {
        0xC0 => "`".into(),
        0x20 => "Space".into(),
        0x21 => "PageUp".into(),
        0x22 => "PageDown".into(),
        0x23 => "End".into(),
        0x24 => "Home".into(),
        0x25 => "Left".into(),
        0x26 => "Up".into(),
        0x27 => "Right".into(),
        0x28 => "Down".into(),
        0x2D => "Insert".into(),
        0x2E => "Delete".into(),
        0x70..=0x87 => format!("F{}", code - 0x6F),
        0x30..=0x39 | 0x41..=0x5A => (code as u8 as char).to_string(),
        _ => format!("VK{code:02X}"),
    }
}
