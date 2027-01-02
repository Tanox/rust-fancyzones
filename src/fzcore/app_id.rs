//! 应用标识：进程完整路径 + 可选 `?AUMID`（对齐上游 `AppZoneHistory::GetProcessPathWithAUMID`）。
//! 同一可执行文件承载多个应用窗口（打包应用、宿主进程）时按 AUMID 区分分区历史。

use windows::core::GUID;
use windows::Win32::Foundation::{HWND, PROPERTYKEY};
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToString};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};

use crate::fzcore::window;

/// `PKEY_AppUserModel_ID`（`{9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3}`，pid 5）。
const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};

/// 按上游格式拼接 AUMID：`path?AUMID`。
fn join_aumid(path: &str, aumid: Option<&str>) -> String {
    match aumid {
        Some(id) if !id.is_empty() => format!("{path}?{id}"),
        _ => path.to_string(),
    }
}

/// 窗口所属进程路径（带 AUMID 后缀；取不到 AUMID 时与 `process_path` 相同）。
pub fn process_path_with_aumid(hwnd: HWND) -> String {
    let path = window::process_path(hwnd);
    if path.is_empty() {
        return path;
    }
    join_aumid(&path, window_aumid(hwnd).as_deref())
}

fn window_aumid(hwnd: HWND) -> Option<String> {
    super::com::ensure();
    // SAFETY: `hwnd` 由调用方传入且已确认存活；`SHGetPropertyStoreForWindow` 返回的
    // `IPropertyStore` 是 COM 接口，`GetValue` 产出的 `PROPVARIANT` 由 `PropVariantClear`
    // 释放，`PropVariantToString` 只写进本栈帧的 256 个 u16 缓冲区。
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd).ok()?;
        let mut value = store.GetValue(&PKEY_APP_USER_MODEL_ID).ok()?;
        let mut buf = [0u16; 256];
        let read = PropVariantToString(&value, &mut buf);
        let _ = PropVariantClear(&mut value);
        read.ok()?;
        let len = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        (len > 0).then(|| String::from_utf16_lossy(&buf[..len]))
    }
}

#[cfg(test)]
mod tests {
    use super::join_aumid;

    #[test]
    fn aumid_is_appended_with_question_mark() {
        assert_eq!(
            join_aumid(r"C:\A\app.exe", Some("Some.App.Id")),
            r"C:\A\app.exe?Some.App.Id"
        );
        assert_eq!(join_aumid(r"C:\A\app.exe", None), r"C:\A\app.exe");
        assert_eq!(join_aumid(r"C:\A\app.exe", Some("")), r"C:\A\app.exe");
    }
}
