//! CoreGraphics 显示器枚举：返回 CGDirectDisplayID、全局坐标矩形与主屏标记。

use super::ffi::{self, CGDirectDisplayID, CGRect};

#[derive(Clone, Copy, Debug)]
pub struct RawDisplay {
    pub id: CGDirectDisplayID,
    pub bounds: CGRect,
    pub primary: bool,
}

/// 枚举当前活跃显示器（`CGGetActiveDisplayList` + `CGDisplayBounds`，坐标为全局显示点）。
pub fn active() -> Vec<RawDisplay> {
    unsafe {
        let mut count: u32 = 0;
        if ffi::CGGetActiveDisplayList(0, std::ptr::null_mut(), &mut count) != 0 || count == 0 {
            return Vec::new();
        }
        let mut ids = vec![0u32; count as usize];
        if ffi::CGGetActiveDisplayList(count, ids.as_mut_ptr(), &mut count) != 0 {
            return Vec::new();
        }
        ids.truncate(count as usize);
        ids.into_iter()
            .map(|id| RawDisplay {
                id,
                bounds: ffi::CGDisplayBounds(id),
                primary: ffi::CGDisplayIsMain(id) != 0,
            })
            .collect()
    }
}

/// 显示器对外标识（与 `backend::macos` 的 `DisplayInfo.id` 一致）。
pub fn display_id(raw: CGDirectDisplayID) -> String {
    format!("display-{raw}")
}

/// 判断一个全局坐标点落在哪块显示器内。
pub fn find_at(list: &[RawDisplay], x: f64, y: f64) -> Option<RawDisplay> {
    list.iter()
        .copied()
        .find(|display| {
            let bounds = display.bounds;
            x >= bounds.origin.x
                && x < bounds.origin.x + bounds.size.width
                && y >= bounds.origin.y
                && y < bounds.origin.y + bounds.size.height
        })
}
