//! 枚举当前显示器，按 PowerToys 的规则拼出 `device.monitor-instance` 等身份字段。
//!
//! 对应 PowerToys `FancyZonesLib/MonitorUtils.cpp` 的 `Display::GetDisplays`：
//! `EnumDisplayMonitors` 拿到 `\\.\DISPLAYn`，再 `EnumDisplayDevices(..., EDD_GET_DEVICE_INTERFACE_NAME)`
//! 找到活动且非镜像的设备，从 `\\?\DISPLAY#<monitor>#<instance>#{guid}` 拆出 monitor 与 instance。
//! 分辨率用 `EnumDisplaySettings` 取当前模式，只用于界面展示与匹配。

use std::mem::size_of;
use windows::core::{BOOL, PCWSTR};
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW, DEVMODEW,
    DISPLAY_DEVICEW, DISPLAY_DEVICE_ACTIVE, DISPLAY_DEVICE_MIRRORING_DRIVER, ENUM_CURRENT_SETTINGS,
    HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EDD_GET_DEVICE_INTERFACE_NAME, MONITORINFOF_PRIMARY,
};

use crate::platform::{from_wide, wide};

#[derive(Clone, Debug)]
pub struct Monitor {
    pub monitor: String,
    pub instance: String,
    pub number: i32,
    pub serial: String,
    pub virtual_desktop: String,
    pub device_name: String,
    pub width: i32,
    pub height: i32,
    pub primary: bool,
}

impl Monitor {
    /// 界面与命令行展示用：`XMI27A1 #1 3840×2160`。
    pub fn label(&self) -> String {
        let mut text = format!(
            "{} #{}  {}×{}",
            self.monitor, self.number, self.width, self.height
        );
        if self.primary {
            text.push_str("（主）");
        }
        text
    }

    pub fn identity(&self) -> String {
        if self.instance.is_empty() {
            self.monitor.clone()
        } else {
            format!("{}#{}", self.monitor, self.instance)
        }
    }
}

/// # Safety
///
/// `EnumDisplayMonitors` 回调：只由系统在枚举过程中调用；`data` 是调用方传入的
/// `&mut Vec<HMONITOR>` 指针，本函数只 push、不接管所有权。
unsafe extern "system" fn collect_monitor(
    hmon: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let list = &mut *(data.0 as *mut Vec<HMONITOR>);
    list.push(hmon);
    BOOL(1)
}

pub fn monitors() -> Vec<Monitor> {
    let mut handles: Vec<HMONITOR> = Vec::new();
    // SAFETY: 回调 `collect_monitor` 通过 `&mut handles` 的裸指针写回，枚举期间该 Vec
    // 一直活在本栈帧、不被移动。
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect_monitor),
            LPARAM(&mut handles as *mut _ as isize),
        );
    }

    let mut result = Vec::new();
    for hmon in handles {
        // SAFETY: `info` 是本栈帧的 `MONITORINFOEXW`，`cbSize` 已填；`hmon` 来自上面
        // 同一次枚举，失效时调用返回 false 走 `continue`。
        unsafe {
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if !GetMonitorInfoW(hmon, &mut info.monitorInfo).as_bool() {
                continue;
            }
            let device = from_wide(&info.szDevice);
            let device_w = wide(&device);

            let mut monitor = Monitor {
                monitor: device.clone(),
                instance: String::new(),
                number: digits_number(&device),
                serial: String::new(),
                virtual_desktop: crate::fzcore::desktop::current(),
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
                    let raw = from_wide(&dd.DeviceID);
                    if let Some((name, instance)) = split_device_id(&raw) {
                        monitor.monitor = name;
                        monitor.instance = instance;
                    }
                    monitor.device_name = from_wide(&dd.DeviceName);
                    monitor.number = monitor_number(&monitor.device_name).unwrap_or(monitor.number);
                    break;
                }
                index += 1;
            }

            let mut dm: DEVMODEW = std::mem::zeroed();
            dm.dmSize = size_of::<DEVMODEW>() as u16;
            if EnumDisplaySettingsW(PCWSTR(device_w.as_ptr()), ENUM_CURRENT_SETTINGS, &mut dm)
                .as_bool()
            {
                monitor.width = dm.dmPelsWidth as i32;
                monitor.height = dm.dmPelsHeight as i32;
            }

            result.push(monitor);
        }
    }
    result
}

/// `\\?\DISPLAY#GSM1388#4&125707d6&0&UID8388688#{guid}` -> (monitor, instance)。
pub(crate) fn split_device_id(raw: &str) -> Option<(String, String)> {
    let mut parts = raw.split('#');
    let _prefix = parts.next()?;
    let name = parts.next()?;
    let instance = parts.next()?;
    if name.is_empty() || instance.is_empty() {
        return None;
    }
    Some((name.to_string(), instance.to_string()))
}

/// `\\.\DISPLAY1\Monitor0` -> 1（取最后一段之前的数字，与本体 remove_non_digits 一致）。
pub(crate) fn monitor_number(device_name: &str) -> Option<i32> {
    let prefix = device_name
        .rsplit_once('\\')
        .map(|(head, _)| head)
        .unwrap_or(device_name);
    let digits: String = prefix.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.parse::<i32>().ok()
}

pub(crate) fn digits_number(text: &str) -> i32 {
    let digits: String = text.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.parse::<i32>().unwrap_or(0)
}
