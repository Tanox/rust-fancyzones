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
    // SAFETY: class 由调用方传入的 NUL 结尾宽串，text_w 在本栈帧持有；父窗口与实例句柄由调用方保证有效。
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

/// 配置目录。`RUST_FANCYZONES_CONFIG_DIR` 只用于开发/验收时指向临时副本，
/// 免得测试写坏真实配置；只接受绝对路径，相对路径会让产物写到工作目录下的意外位置。
pub fn config_dir() -> PathBuf {
    if let Some(dir) = super::env_config_dir() {
        return dir;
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
    // SAFETY: 全是查询型调用（GetStdHandle / GetFileType / GetConsoleWindow），不持有需要释放的资源；
    // 只有确实没有控制台时才 AttachConsole，并把得到的 CONOUT$ 句柄存进 OUT_HANDLE 由进程生命周期持有。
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
    // SAFETY: handle 来自 OUT_HANDLE（setup_console 存下的标准输出/控制台句柄，进程生命周期有效）；
    // 缓冲区是 text 的字节切片，只在本次调用期间借用。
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
    // SAFETY: 两个宽串都在本栈帧持有且以 NUL 结尾；owner 为调用方传入的窗口或 None（允许）。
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
    // SAFETY: lf 是栈上的 LOGFONTW，字段（含 NUL 结尾的 lfFaceName）都已在本函数里填好，只在调用期间借用。
    unsafe { CreateFontIndirectW(&lf) }
}

pub fn set_font(hwnd: HWND, font: HFONT) {
    // SAFETY: hwnd 由调用方持有；WM_SETFONT 只读字体句柄，句柄释放仍由创建方负责，这里不接管所有权。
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
    // SAFETY: 只查询型调用；句柄无效或窗口未创建时 API 返回 0，下面回退到 96。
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

#[path = "windows_text.rs"]
mod windows_text;
pub use windows_text::*;
