//! 本体用的显示器几何信息：保留 `HMONITOR`、设备身份（monitor/instance/number）、
//! 显示器矩形、工作区矩形（`rcWork`）与 DPI。

use std::mem::size_of;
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

use crate::ids::NULL_GUID;
use crate::monitors::Monitor;
use crate::platform::{from_wide, wide};

#[derive(Clone, Debug)]
pub struct MonitorGeom {
    pub handle: isize,
    pub monitor: Monitor,
    pub monitor_rect: RECT,
    pub work: RECT,
    pub dpi: u32,
}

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
            virtual_desktop: NULL_GUID.to_string(),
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
            monitor_rect: info.monitorInfo.rcMonitor,
            work: info.monitorInfo.rcWork,
            dpi: if dx == 0 { 96 } else { dx },
        })
    }
}

pub fn all() -> Vec<MonitorGeom> {
    let mut handles: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(&mut handles as *mut _ as isize),
        );
    }
    handles.into_iter().filter_map(describe).collect()
}

/// 窗口所在显示器（`MONITOR_DEFAULTTONEAREST`）。
pub fn of_window(hwnd: HWND) -> Option<MonitorGeom> {
    unsafe { describe(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)) }
}

/// 屏幕坐标点所在显示器。
pub fn of_point(pt: POINT) -> Option<MonitorGeom> {
    unsafe { describe(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST)) }
}

/// 按 `HMONITOR` 句柄查（键盘吸附等场景）。
pub fn by_handle(handle: isize) -> Option<MonitorGeom> {
    let hmon = HMONITOR(handle as *mut std::ffi::c_void);
    describe(hmon)
}

impl MonitorGeom {
    pub fn work_contains(&self, pt: POINT) -> bool {
        pt.x >= self.work.left
            && pt.x < self.work.right
            && pt.y >= self.work.top
            && pt.y < self.work.bottom
    }
}
