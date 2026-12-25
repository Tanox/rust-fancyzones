//! Win32 小工具：宽字符串、控制台输出、消息框、字体、进程、Shell 启动。

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Console::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// 配置目录。`FANCYZONES_CONFIG_DIR` 只用于开发/验收时指向临时副本，
/// 免得测试写坏真实配置。
pub fn config_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("FANCYZONES_CONFIG_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    PathBuf::from(local)
        .join("Microsoft")
        .join("PowerToys")
        .join("FancyZones")
}

static OUT_HANDLE: AtomicIsize = AtomicIsize::new(0);

/// GUI 子系统进程没有控制台。输出被重定向（管道、`>`）时绝不能 AttachConsole——
/// 那会绕开管道直接写控制台，调用方拿到空字符串。只有既没控制台也没重定向时才挂到父控制台。
pub fn setup_console() {
    unsafe {
        let std_out = GetStdHandle(STD_OUTPUT_HANDLE).unwrap_or_default();
        if !std_out.is_invalid() {
            let kind = GetFileType(std_out);
            if kind == FILE_TYPE_PIPE || kind == FILE_TYPE_DISK {
                OUT_HANDLE.store(std_out.0 as isize, Ordering::SeqCst);
                return;
            }
        }

        if GetConsoleWindow().0.is_null() && AttachConsole(ATTACH_PARENT_PROCESS).is_ok() {
            let _ = SetConsoleOutputCP(65001);
            if let Ok(con) = CreateFileW(
                w!("CONOUT$"),
                GENERIC_WRITE.0,
                FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                None,
            ) {
                OUT_HANDLE.store(con.0 as isize, Ordering::SeqCst);
            }
        }
    }
}

/// 直写 UTF-8 字节：管道靠这个给脚本用，控制台已切成 65001。
pub fn out(text: &str) {
    let handle = OUT_HANDLE.load(Ordering::SeqCst);
    if handle == 0 {
        print!("{text}");
        return;
    }
    let mut written = 0u32;
    unsafe {
        let _ = WriteFile(
            HANDLE(handle as *mut c_void),
            Some(text.as_bytes()),
            Some(&mut written),
            None,
        );
    }
}

pub fn msg(
    owner: Option<HWND>,
    text: &str,
    title: &str,
    style: MESSAGEBOX_STYLE,
) -> MESSAGEBOX_RESULT {
    let text_w = wide(text);
    let title_w = wide(title);
    unsafe {
        MessageBoxW(
            owner,
            PCWSTR(text_w.as_ptr()),
            PCWSTR(title_w.as_ptr()),
            style,
        )
    }
}

pub fn font(face: &str, point_size: f32, dpi: u32, bold: bool) -> HFONT {
    let height = -((point_size * dpi as f32 / 72.0).round() as i32);
    let mut lf = LOGFONTW {
        lfHeight: height,
        lfWeight: if bold { 700 } else { 400 },
        lfCharSet: DEFAULT_CHARSET,
        lfQuality: CLEARTYPE_QUALITY,
        ..Default::default()
    };
    let name: Vec<u16> = face.encode_utf16().take(31).collect();
    lf.lfFaceName[..name.len()].copy_from_slice(&name);
    unsafe { CreateFontIndirectW(&lf) }
}

pub fn set_font(hwnd: HWND, font: HFONT) {
    unsafe {
        SendMessageW(
            hwnd,
            WM_SETFONT,
            Some(WPARAM(font.0 as usize)),
            Some(LPARAM(1)),
        );
    }
}

pub fn dpi_of(hwnd: HWND) -> u32 {
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        if dpi == 0 {
            96
        } else {
            dpi
        }
    }
}

pub fn pids_by_name(name: &str) -> Vec<u32> {
    let mut pids = Vec::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return pids;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            // szExeFile 带 `.exe`，调用方通常传不带扩展名的进程名
            if super::exe_name_matches(&from_wide(&entry.szExeFile), name) {
                pids.push(entry.th32ProcessID);
            }
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    pids
}

pub fn kill_by_name(name: &str) {
    for pid in pids_by_name(name) {
        unsafe {
            let access = PROCESS_ACCESS_RIGHTS(PROCESS_TERMINATE.0 | SYNCHRONIZE.0);
            if let Ok(handle) = OpenProcess(access, false, pid) {
                let _ = TerminateProcess(handle, 1);
                let _ = WaitForSingleObject(handle, 3000);
                let _ = CloseHandle(handle);
            }
        }
    }
}

pub fn shell_open(file: &str, work_dir: Option<&str>) -> bool {
    let file_w = wide(file);
    let dir_w = work_dir.map(wide);
    unsafe {
        let result = ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(file_w.as_ptr()),
            PCWSTR::null(),
            dir_w
                .as_ref()
                .map(|d| PCWSTR(d.as_ptr()))
                .unwrap_or(PCWSTR::null()),
            SW_SHOWNORMAL,
        );
        result.0 as isize > 32
    }
}

pub fn startup_dir() -> String {
    unsafe {
        match SHGetKnownFolderPath(&FOLDERID_Startup, KF_FLAG_DEFAULT, None) {
            Ok(ptr) => {
                let text = pwstr_to_string(ptr);
                CoTaskMemFree(Some(ptr.0 as *const c_void));
                text
            }
            Err(_) => String::new(),
        }
    }
}

pub fn pwstr_to_string(ptr: PWSTR) -> String {
    if ptr.0.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    unsafe {
        while *ptr.0.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(ptr.0, len))
    }
}

/// 程序自己所在目录（不依赖当前工作目录）。
pub fn exe_dir() -> String {
    let mut buf = [0u16; 1024];
    unsafe {
        let len = GetModuleFileNameW(None, &mut buf) as usize;
        if len == 0 {
            return String::new();
        }
        let path = String::from_utf16_lossy(&buf[..len]);
        match std::path::Path::new(&path).parent() {
            Some(parent) => parent.to_string_lossy().to_string(),
            None => String::new(),
        }
    }
}
