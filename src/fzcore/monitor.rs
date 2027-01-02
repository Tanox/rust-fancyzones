//! 本体用的显示器几何信息：保留 `HMONITOR`、设备身份（monitor/instance/number）、
//! 显示器矩形、工作区矩形（`rcWork`）与 DPI。

use std::collections::HashMap;
use std::mem::size_of;
use std::sync::{Mutex, OnceLock};
use windows::core::{BOOL, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW,
    MonitorFromPoint, MonitorFromWindow, DEVMODEW, DISPLAY_DEVICEW, DISPLAY_DEVICE_ACTIVE,
    DISPLAY_DEVICE_MIRRORING_DRIVER, ENUM_CURRENT_SETTINGS, HDC, HMONITOR, MONITORINFOEXW,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    EDD_GET_DEVICE_INTERFACE_NAME, MONITORINFOF_PRIMARY,
};

use crate::monitors::Monitor;
use crate::platform::{from_wide, wide};

#[derive(Clone, Debug)]
pub struct MonitorGeom {
    pub handle: isize,
    pub monitor: Monitor,
    pub work: RECT,
    pub dpi: u32,
}

/// # Safety
///
/// 只由 `EnumDisplayMonitors` 按 `extern "system"` 约定回调；`data` 是本栈帧里 `handles` 的地址，
/// 回调期间该 `Vec` 一直存活、且回调不会重入。
unsafe extern "system" fn collect(
    hmon: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let list = &mut *(data.0 as *mut Vec<HMONITOR>);
    list.push(hmon);
    BOOL(1)
}

fn describe(hmon: HMONITOR) -> Option<MonitorGeom> {
    // SAFETY: 三个结构体都在本栈帧——`MONITORINFOEXW::cbSize` 按真实大小填好，`DEVMODEW` 先
    // `zeroed` 再填 `dmSize`，`GetDpiForMonitor` 只写两个 `u32`；设备名宽串 `device_w` 活到
    // 枚举结束，`hmon` 由调用方给出的有效显示器句柄。
    unsafe {
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if !GetMonitorInfoW(hmon, &mut info.monitorInfo).as_bool() {
            return None;
        }
        let device = from_wide(&info.szDevice);
        let device_w = wide(&device);
        let mut monitor = Monitor {
            monitor: device.clone(),
            instance: String::new(),
            number: crate::monitors::digits_number(&device),
            serial: String::new(),
            virtual_desktop: super::desktop::current(),
            device_name: device.clone(),
            width: info.monitorInfo.rcMonitor.right - info.monitorInfo.rcMonitor.left,
            height: info.monitorInfo.rcMonitor.bottom - info.monitorInfo.rcMonitor.top,
            primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
        };
        let mut index = 0u32;
        loop {
            let mut dd = DISPLAY_DEVICEW {
                cb: size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            if !EnumDisplayDevicesW(
                PCWSTR(device_w.as_ptr()),
                index,
                &mut dd,
                EDD_GET_DEVICE_INTERFACE_NAME,
            )
            .as_bool()
            {
                break;
            }
            let flags = dd.StateFlags.0;
            if flags & DISPLAY_DEVICE_ACTIVE.0 != 0
                && flags & DISPLAY_DEVICE_MIRRORING_DRIVER.0 == 0
            {
                if let Some((name, instance)) =
                    crate::monitors::split_device_id(&from_wide(&dd.DeviceID))
                {
                    monitor.monitor = name;
                    monitor.instance = instance;
                }
                monitor.device_name = from_wide(&dd.DeviceName);
                monitor.number =
                    crate::monitors::monitor_number(&monitor.device_name).unwrap_or(monitor.number);
                break;
            }
            index += 1;
        }
        let mut dm: DEVMODEW = std::mem::zeroed();
        dm.dmSize = size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(PCWSTR(device_w.as_ptr()), ENUM_CURRENT_SETTINGS, &mut dm).as_bool()
        {
            monitor.width = dm.dmPelsWidth as i32;
            monitor.height = dm.dmPelsHeight as i32;
        }
        let mut dx = 96u32;
        let mut dy = 96u32;
        let _ = GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        Some(MonitorGeom {
            handle: hmon.0 as isize,
            monitor,
            work: info.monitorInfo.rcWork,
            dpi: if dx == 0 { 96 } else { dx },
        })
    }
}

/// `HMONITOR` → 显示器几何缓存：拖拽期间同一显示器不再反复做设备枚举与 DPI 查询。
static CACHE: OnceLock<Mutex<HashMap<isize, MonitorGeom>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<isize, MonitorGeom>> {
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cached(hmon: HMONITOR) -> Option<MonitorGeom> {
    let key = hmon.0 as isize;
    if let Some(found) = cache()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&key)
        .cloned()
    {
        return Some(found);
    }
    let geom = describe(hmon)?;
    cache()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(key, geom.clone());
    Some(geom)
}

/// 显示拓扑变化时清空缓存（`WM_DISPLAYCHANGE`）。
pub fn invalidate_cache() {
    if let Some(cell) = CACHE.get() {
        cell.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

pub fn all() -> Vec<MonitorGeom> {
    let mut handles: Vec<HMONITOR> = Vec::new();
    // SAFETY: 只把 `&mut handles` 的地址交给 `collect`，回调在 `EnumDisplayMonitors` 返回前
    // 同步执行完，`handles` 全程有效。
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(&mut handles as *mut _ as isize),
        );
    }
    handles.into_iter().filter_map(cached).collect()
}

/// 窗口所在显示器（`MONITOR_DEFAULTTONEAREST`）。
pub fn of_window(hwnd: HWND) -> Option<MonitorGeom> {
    // SAFETY: `MONITOR_DEFAULTTONEAREST` 保证必然返回一个显示器；`hwnd` 失效时落到最近的
    // 那块，返回的 `HMONITOR` 只当缓存键使用、不释放。
    unsafe { cached(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)) }
}

/// 屏幕坐标点所在显示器。
pub fn of_point(pt: POINT) -> Option<MonitorGeom> {
    // SAFETY: 同 `of_window`：`MONITOR_DEFAULTTONEAREST` 不会返回空句柄，结果只作缓存键。
    unsafe { cached(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST)) }
}

/// 按 `HMONITOR` 句柄查（键盘吸附等场景）。
pub fn by_handle(handle: isize) -> Option<MonitorGeom> {
    let hmon = HMONITOR(handle as *mut std::ffi::c_void);
    cached(hmon)
}
