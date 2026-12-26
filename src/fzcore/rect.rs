//! `RECT` 宽高与中心点辅助。

use windows::Win32::Foundation::{POINT, RECT};

pub trait RectExt {
    fn width(&self) -> i32;
    fn height(&self) -> i32;
    fn center(&self) -> POINT;
}

impl RectExt for RECT {
    fn width(&self) -> i32 {
        self.right - self.left
    }
    fn height(&self) -> i32 {
        self.bottom - self.top
    }
    fn center(&self) -> POINT {
        POINT {
            x: (self.left + self.right) / 2,
            y: (self.top + self.bottom) / 2,
        }
    }
}
