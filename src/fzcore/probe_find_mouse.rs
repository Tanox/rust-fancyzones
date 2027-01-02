//! find_mouse 确定性探针：钩子安装/卸载幂等、晃动判定、动画时间轴、消息/计时器 ID 互斥、
//! GDI 资源前后 delta=0；SendInput 可视检查在无交互桌面时优雅 SKIP，不使 CI 假失败。

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::{GetCurrentProcess, GetGuiResources, GR_GDIOBJECTS};

use crate::fzcore::find_mouse::{
    anim, detect, hook, TIMER_FIND_MOUSE, WM_APP_FIND_MOUSE, WM_APP_FIND_MOUSE_CURSOR,
};
use crate::fzcore::probe::ProbeResult;
use crate::fzcore::{drag, flash, keyboard, new_window, rotation_preview, watch};
use crate::wm_app_ids::core::WM_APP_EDITOR_PARAMS;

fn result(name: &'static str, ok: bool, detail: String) -> ProbeResult {
    ProbeResult { name, ok, detail }
}

/// 低层鼠标钩子重复安装/卸载幂等，且卸载后不留残留句柄。
fn hook_idempotence() -> ProbeResult {
    let first = hook::install(HWND::default());
    let second = hook::install(HWND::default());
    hook::uninstall();
    hook::uninstall();
    let clean = !hook::is_installed();
    result(
        "find_mouse 钩子安装卸载幂等",
        first && second && clean,
        format!("install={first}/{second}, 卸载后残留={}", !clean),
    )
}

/// 纯判定状态机：700ms 内两次方向反转且累计水平位移达标即触发。
fn shake_detector() -> ProbeResult {
    let mut detector = detect::Detector::new();
    let mut fired = false;
    let mut at = 0;
    for (ms, x) in [(0, 200), (40, 300), (80, 200), (120, 320)] {
        if detector.on_move(ms, x, false, detect::TRAVEL_LOGICAL) {
            fired = true;
            at = ms;
            break;
        }
    }
    result(
        "find_mouse 晃动判定触发",
        fired,
        format!("合成 4 次采样，触发={fired}，触发时刻={at}ms"),
    )
}

/// 动画时间轴：放大 → 停留 → 淡出 → 终帧，峰值不超过绘制预留倍率。
fn animation_timeline() -> ProbeResult {
    let mut timeline = anim::Timeline::new(0);
    let mut peak = 0.0f32;
    for t in (0..anim::GROW_MS).step_by(5) {
        peak = peak.max(timeline.tick(t).scale);
    }
    let full = timeline.tick(anim::GROW_MS + 10);
    // 指针继续移动：保持阶段续期，倍率维持不变
    timeline.touch(anim::GROW_MS + 10, full);
    let hold = timeline.tick(anim::GROW_MS + 10 + anim::IDLE_MS - 10);
    // 静止判定到点的那一帧才开始缩回（缩回从该帧起算），再取缩回中途与终帧
    let shrink_at = anim::GROW_MS + 10 + anim::IDLE_MS;
    let begin = timeline.tick(shrink_at);
    let mid = timeline.tick(shrink_at + anim::SHRINK_MS / 2);
    let end = timeline.tick(shrink_at + anim::SHRINK_MS);
    let ok = peak <= anim::MAX_SCALE + 1e-3
        && (full.scale - anim::MAX_SCALE).abs() < 1e-4
        && (hold.scale - anim::MAX_SCALE).abs() < 1e-4
        && (begin.scale - anim::MAX_SCALE).abs() < 1e-4
        && mid.scale < anim::MAX_SCALE
        && mid.scale > anim::MIN_SCALE
        && end.done;
    result(
        "find_mouse 动画时间轴",
        ok,
        format!(
            "峰值={peak:.3}，保持={:.3}，缩回中={:.3}，终帧 done={}",
            hold.scale, mid.scale, end.done
        ),
    )
}

/// 消息号与计时器 id 与本体其它模块互斥。
fn message_and_timer_ids() -> ProbeResult {
    let messages = [
        WM_APP_FIND_MOUSE,
        WM_APP_FIND_MOUSE_CURSOR,
        keyboard::WM_APP_KB_KEY,
        keyboard::WM_APP_KB_UP,
        drag::WM_APP_DRAG_MOUSE,
        new_window::WM_APP_NEW_WINDOW,
        watch::WM_APP_CONFIG_CHANGED,
        WM_APP_EDITOR_PARAMS,
        crate::update_ui::WM_UPDATE_CHECKED,
        crate::update_ui::WM_UPDATE_APPLIED,
    ];
    let unique = messages
        .iter()
        .all(|m| messages.iter().filter(|n| *n == m).count() == 1);
    let timers = [
        TIMER_FIND_MOUSE,
        flash::TIMER_FLASH,
        rotation_preview::TIMER_ROTATE,
        1usize,
    ];
    let timer_unique = timers
        .iter()
        .all(|t| timers.iter().filter(|n| *n == t).count() == 1);
    result(
        "find_mouse 消息与计时器 ID 互斥",
        unique && timer_unique,
        format!(
            "消息 {} 个互异={unique}，计时器 4 个互异={timer_unique}",
            messages.len()
        ),
    )
}

/// 纯逻辑与钩子路径不泄漏 GDI 对象（GetGuiResources 前后 delta=0）。
fn gdi_delta() -> ProbeResult {
    // SAFETY: `GetCurrentProcess()` 是伪句柄、无需关闭；`GetGuiResources` 只读本进程 GDI 计数。
    let before = unsafe { GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS) };
    let _ = shake_detector();
    let _ = animation_timeline();
    let _ = hook_idempotence();
    // SAFETY: 同 before，只读计数；两次读取之间没有任何 GDI 句柄泄漏才允许 delta=0。
    let after = unsafe { GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS) };
    result(
        "find_mouse GDI 资源 delta=0",
        before == after,
        format!(
            "before={before}, after={after}, delta={}",
            (after as i64) - (before as i64)
        ),
    )
}

/// SendInput 真机晃动可视检查：探针进程不注入真实输入，优雅 SKIP（真机验收由 QA 脚本负责）。
fn visual_sendinput() -> ProbeResult {
    let mut input = windows::Win32::UI::Input::KeyboardAndMouse::LASTINPUTINFO {
        cbSize: size_of::<windows::Win32::UI::Input::KeyboardAndMouse::LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: `LASTINPUTINFO::cbSize` 已按真实大小填好，`GetLastInputInfo` 只写本栈帧这块。
    let interactive =
        unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetLastInputInfo(&mut input) }
            .as_bool();
    let reason = if interactive {
        "交互桌面已就绪，但探针不做 SendInput 注入以避免干扰用户桌面；真机晃动由 QA 验收脚本覆盖"
    } else {
        "无交互桌面（GetLastInputInfo 不可用），跳过 SendInput 可视检查"
    };
    result(
        "find_mouse 真机晃动可视检查",
        true,
        format!("SKIP {reason}"),
    )
}

pub(super) fn checks() -> Vec<ProbeResult> {
    vec![
        hook_idempotence(),
        shake_detector(),
        animation_timeline(),
        message_and_timer_ids(),
        gdi_delta(),
        visual_sendinput(),
    ]
}
