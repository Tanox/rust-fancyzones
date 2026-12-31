//! Win32 小工具：宽字符串、控制台输出、消息框、字体、进程、Shell 启动。

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, Ordering};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Console::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// 创建 10×10 的可见子控件（设置面板与进度窗口共用）。
pub fn child_window(
    parent: HWND,
    class: PCWSTR,
    text: &str,
    style_bits: u32,
    ex: u32,
    id: usize,
    inst: HINSTANCE,
) -> HWND {
    let text_w = wide(text);
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(ex),
            class,
            PCWSTR(text_w.as_ptr()),
            crate::w32::style(
                style_bits
                    | crate::w32::WS_CHILD
                    | crate::w32::WS_VISIBLE
                    | crate::w32::WS_CLIPSIBLINGS,
            ),
            0,
            0,
            10,
            10,
            Some(parent),
            Some(HMENU(id as *mut c_void)),
            Some(inst),
            None,
        )
        .unwrap_or_default()
    }
}

pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// 窗口当前文字（空句柄或长度为 0 时返回空串）。
pub fn window_text(hwnd: HWND) -> String {
    if hwnd.0.is_null() {
        return String::new();
    }
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = GetWindowTextW(hwnd, &mut buf);
        from_wide(&buf[..copied.max(0) as usize])
    }
}

/// 设置控件文字：文本与当前相同就跳过 `SetWindowTextW`，避免无谓重绘与闪烁。
/// 面板原地换文案、恢复后回显、编辑器状态提示共用这一份实现。
pub fn set_text(hwnd: HWND, text: &str) {
    if hwnd.0.is_null() || window_text(hwnd) == text {
        return;
    }
    let text_w = wide(text);
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(text_w.as_ptr()));
    }
}

/// 配置目录。`RUST_FANCYZONES_CONFIG_DIR` 只用于开发/验收时指向临时副本，
/// 免得测试写坏真实配置。
pub fn config_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("RUST_FANCYZONES_CONFIG_DIR") {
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

/// 测试用：改写 `RUST_FANCYZONES_CONFIG_DIR` 的用例串行执行，避免互相指向对方的临时目录。
#[cfg(test)]
pub(crate) static CONFIG_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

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

#[path = "windows_shell.rs"]
mod windows_shell;
pub use windows_shell::*;

#[path = "win_role_process.rs"]
mod win_role_process;
pub use win_role_process::*;
