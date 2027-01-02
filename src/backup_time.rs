//! 备份时间戳：由 `SystemTime` + Windows `GetLocalTime` 推导本地 RFC3339（含 `+HH:MM` 偏移）。

// 备份/恢复 UI 仅 Windows 消费；非 Windows 下本模块只被单元测试引用。
#![cfg_attr(not(windows), allow(dead_code))]

use std::time::{SystemTime, UNIX_EPOCH};

/// 本地 RFC3339 时间戳，例如 `2026-12-30T15:23:45+08:00`。
pub fn local_rfc3339() -> String {
    let utc_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (year, month, day, hour, minute, second) = local_parts(utc_secs);
    let local_secs = days_from_civil(year, month, day) * 86_400
        + i64::from(hour) * 3600
        + i64::from(minute) * 60
        + i64::from(second);
    let offset = (local_secs - utc_secs + 30) / 60;
    let sign = if offset < 0 { '-' } else { '+' };
    let abs = offset.abs();
    format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}{sign}{:02}:{:02}",
        abs / 60,
        abs % 60
    )
}

/// 文件名用的本地时间戳 `YYYYMMDD-HHMMSS`。
pub fn local_stamp() -> String {
    let stamp = local_rfc3339();
    let date = stamp.get(0..10).unwrap_or("1970-01-01").replace('-', "");
    let time = stamp.get(11..19).unwrap_or("00:00:00").replace(':', "");
    format!("{date}-{time}")
}

#[cfg(windows)]
fn local_parts(_utc_secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    // SAFETY: 无入参，返回值按值拷贝（`SYSTEMTIME` 结构体），不涉及指针或所有权。
    let st = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    (
        i64::from(st.wYear),
        u32::from(st.wMonth),
        u32::from(st.wDay),
        u32::from(st.wHour),
        u32::from(st.wMinute),
        u32::from(st.wSecond),
    )
}

#[cfg(not(windows))]
fn local_parts(utc_secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = utc_secs.div_euclid(86_400);
    let rem = utc_secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        yoe + era * 400 + i64::from(m <= 2),
        m as u32,
        d as u32,
        (rem / 3600) as u32,
        ((rem % 3600) / 60) as u32,
        (rem % 60) as u32,
    )
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = i64::from((153 * mp + 2) / 5) + i64::from(day) - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}
