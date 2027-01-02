//! WinEvent 回调与本体窗口过程之间的合并队列。
//!
//! `WINEVENT_OUTOFCONTEXT` 的回调在安装钩子的线程上以「异步投递」的形式执行，但它仍然是
//! **由窗口消息循环分派**的一次同步调用：回调里做重活（枚举窗口、建覆盖层、移动窗口）会卡住
//! 整个消息循环，还会与正在分派的消息形成重入。因此回调只做「记一笔」，主窗口过程收到
//! `WM_APP_WIN_EVENT` 后一次性取走全部记录再处理。
//!
//! 合并规则：
//! - `LocationChange` / `Foreground`：只有最新一条有意义，同窗口同种类直接覆盖；
//! - 其余事件按先来先处理，队列满（[`MAX_PENDING`]）时先丢最老的 `LocationChange`，
//!   仍满再丢最老的一条，避免事件风暴把内存吃满。

use std::sync::Mutex;

/// 队列上限：正常一帧内的事件远小于此值，超过说明事件风暴已在发生。
pub(crate) const MAX_PENDING: usize = 64;

/// 已排队的 WinEvent 种类（不含 `idobject` / `idchild` 过滤，过滤在回调侧完成）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EventKind {
    MoveSizeStart,
    MoveSizeEnd,
    LocationChange,
    Destroy,
    Foreground,
    Create,
}

impl EventKind {
    /// 只有最新一条有意义、可被同类覆盖的事件。
    fn coalescible(self) -> bool {
        matches!(self, EventKind::LocationChange | EventKind::Foreground)
    }
}

static QUEUE: Mutex<Vec<(EventKind, isize)>> = Mutex::new(Vec::new());

/// 入队一条事件；返回 `true` 表示队列由空变非空（调用方需要投递唤醒消息）。
pub(crate) fn push(kind: EventKind, hwnd: isize) -> bool {
    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    let was_empty = queue.is_empty();
    if kind.coalescible() {
        // 同类同窗口已在队列里：只刷新为最新一条（位置/前台只关心最新值）
        if let Some(slot) = queue.iter_mut().find(|(k, h)| *k == kind && *h == hwnd) {
            *slot = (kind, hwnd);
            return was_empty;
        }
    }
    if queue.len() >= MAX_PENDING {
        drop_oldest(&mut queue, EventKind::LocationChange);
        if queue.len() >= MAX_PENDING {
            queue.remove(0);
        }
    }
    queue.push((kind, hwnd));
    was_empty
}

/// 先丢最老的一条指定种类事件（事件风暴里它的信息价值最低）。
fn drop_oldest(queue: &mut Vec<(EventKind, isize)>, kind: EventKind) {
    if let Some(pos) = queue.iter().position(|(k, _)| *k == kind) {
        queue.remove(pos);
    }
}

/// 取走当前排队的全部事件（按入队顺序）。
pub(crate) fn drain() -> Vec<(EventKind, isize)> {
    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    std::mem::take(&mut *queue)
}

/// 清空队列（进程退出或钩子重装时调用）。
pub(crate) fn clear() {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

#[cfg(test)]
#[path = "win_event_queue_tests.rs"]
mod tests;
