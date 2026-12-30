# 上游一致性比对台账 · 系统设计 · 任务分解（T-87 / v2.0.115）

> **文档定位**：T-87 唯一产出文档。本轮**只写本文件**，不改任何 `.rs`、配置、版本文件，也不修改上游 `E:/Github/PowerToys` 源码。
> **上游基准**：`E:/Github/PowerToys/src/modules/FancyZones/FancyZonesLib`（C++/WinRT + WIL + Direct2D，约 70 个 `.cpp/.h` 源文件）。
> **本地基准**：`E:/Github/rust-fancyzones` @ `2.0.115`（纯 Rust + 原生 Win32，`windows 0.62.2`；工作区另有并行会话未提交改动：`CHANGELOG.md`/`Cargo.lock`/`Cargo.toml`/`README.md`/`app.manifest`/`docs/STATE.md`/`docs/TASKS.md`/`docs/architecture.md`/`src/tray_wnd.rs`，本轮不触碰）。
> **证据口径**：每条登记必带「上游 路径:行号 或 函数名」+「本地 路径:行号 或 函数名」。**禁止凭记忆推断上游行为**；未逐行核对的模块在 §1.10 明示为「索引级核对」。
> **严重度**：`S1` 崩溃/数据损坏 · `S2` 功能或安全高危 · `S3` 低危。**分类**：功能性 / 安全性 / 性能 / 兼容性。**处置**：`修复`（本轮）/ `遗留` / `不适用`（含理由）/ `已核对`（无差异）。
> **本轮范围**：优先稳定性与异常兜底代码修改，不追求 100% 功能对齐，不做法线级 C# WPF 编辑器与 CLI 全量比对；T-86（v2.0.114 提权警告开关与「不再提示」按钮）回归并入最终门禁。

---

## 0. 结论摘要

| 口径 | 数量 |
| --- | --- |
| 登记条目总数 | **67**（§1） |
| 实质差异（`修复` + `遗留`） | **29** |
| ├ S1 / S2 / S3 | **0 / 3 / 26** |
| `修复`（本轮 10 个源文件） | **9**（S2 2、S3 7） |
| `遗留`（登记 + 建议） | **20**（S2 1、S3 19） |
| `不适用`（本地增强或无需处置，附理由） | **13** |
| `已核对` 无差异 | **25** |

**分类 × 处置矩阵**（实质差异 29 条 + 说明项）

| 分类 | 修复 | 遗留 | 不适用 | 已核对 | 合计 |
| --- | --- | --- | --- | --- | --- |
| 功能性 | 3 | 5 | 4 | 20 | 32 |
| 兼容性 | 6 | 11 | 6 | 3 | 26 |
| 安全性 | 0 | 0 | 3 | 2 | 5 |
| 性能 | 0 | 4 | 0 | 0 | 4 |
| 合计 | **9** | **20** | **13** | **25** | **67** |

**结论要点**

1. **无 S1（崩溃 / 数据损坏）**。本地写盘层（`store::write_verified`：`.bak` 备份 → `.tmp` 回读等值 → `fs::copy` 同路径覆盖 → 回读校验 → 失败从 `.bak` 还原；`Store.load_error` 时 `save_to` 拒绝覆盖）**严于**上游（`json::to_file` 直写），异常兜底整体优于上游，不需要因比对而下调。
2. **两条 S2 在本轮修复**：
   - `DRG-01`：吸附路径对最大化窗口**重新最大化**（`src/fzcore/window_move.rs:88-107`），上游 `SizeWindowToRect` 默认 `snapZone = true` 会解除最大化（`WindowUtils.cpp:213-268`，`WorkArea.cpp:150`）。表现为 Win+←/→ 作用于最大化窗口时"看起来没反应"。
   - `DRG-02`：拖拽透明化只保存/还原 `GWL_EXSTYLE`（`src/fzcore/window_state.rs:61-85`），上游保存并还原 `crKey / alpha / dwFlags`（`WindowDrag.cpp:198-236`）。对本身已是分层窗口的应用会永久丢失其 alpha。
3. **第三条 S2 遗留**：`PROC-01` 托盘「布局编辑器」直接拉起 `--editor` 而不写 `editor-parameters.json`（上游 `FancyZones::ToggleEditor` 由本体 `EditorParameters::Save` 先写参数再 `ShellExecuteEx`，`EditorParameters.cpp`）。修复需要新增托盘→本体的消息通道，超出本轮 10 文件预算，登记遗留并给出下轮设计。
4. **本轮修复集合（9 条）**：`CFG-01`、`CFG-02`、`CFG-03`、`DRG-01`、`DRG-02`、`DRG-03`、`DRG-04`、`OVL-01`、`WIN-01`，展开为 **3 个任务 / 10 个源文件**（§7）。
5. **依赖面零新增 crate**：上游 `packages.config` 仅 2 个构建期 NuGet 包（CppWinRT / WIL），运行库无一一对应物，已以「不适用 + 理由」登记（§4）。
6. **落地结果（v2.0.116）**：上列 9 条 `修复` 已全部落地（10 个既有源文件，见 §10 改动索引）；`PROC-01` 与其余 19 条 `遗留` 维持登记。门禁：`cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` 250 passed / 0 failed / 1 ignored；`build.ps1` / 探针 / T-86 回归留给统一门禁。

---

## 1. 逐模块实证比对台账

> 阅读方式：`ID` 可被 §7 任务与 §10 改动索引引用。`上游证据` / `本地证据` 给到「文件:行号」或「文件:函数名」，函数名用于跨文件引用。`处置` 为 `修复` 的条目在本轮任务中落地，其余为登记。

### 1.1 配置读写与热加载（`settings` / `store` / `watch`）

| ID | 主题 | 分类 | 严重度 | 处置 | 上游证据 | 本地证据 | 影响与建议 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CFG-01 | 整数设置越界语义：`highlight_opacity` 上游**不校验**直接采纳；`layoutNameLabelPlacement` 与 `overlappingZonesAlgorithm` 上游**越界忽略**（保留原值/默认） | 兼容性 | S3 | 修复 | `Settings.cpp:181-186`（opacity 无范围检查）、`Settings.cpp:193-205`（placement `0 <= v < EnumElements`）、`Settings.cpp:323-333`（algorithm 同模式）、`Settings.cpp:226-231 / 235-241 / 246-251`（fontSize/padding/duration 均 `std::clamp`） | `src/fzcore/settings_load.rs:132-134`（opacity `.clamp(0,100)`）、`:143-148`（placement `.clamp(0,6)`）、`:70-74`（algorithm `.clamp(0,3)`）；font/padding/duration 见 `:160-177` 与上游一致 | 越界值在本地被"夹取"成边界值（如 placement=8 → 6），上游保留默认（1=顶部居中）。**建议**：placement / algorithm 改为「越界忽略（取默认值）」，opacity 改为「越界保留默认」——数值合法性收敛，且不再把用户错误配置悄悄变成另一个合法值 |
| CFG-02 | `default-layouts.json` 解析失败时缓存"空默认"直到下一次 `invalidate()` | 功能性 | S3 | 修复 | 上游 `FancyZonesData/DefaultLayouts.cpp`（仅索引级，见 §1.10）；对照 `FancyZonesData/CustomLayouts.cpp:20-70` 的 `LoadData` 失败即清空/抛错语义 | `src/fzcore/default_layouts.rs:81-88`：`read_array_checked(...).unwrap_or_default()` 后 `guard = Some(...)` 永久缓存；`invalidate()` 在 `src/fzcore/state.rs::reload_applied` 首行无条件调用 | 半截写入被读到 → 本轮默认布局整体丢失，直到文件内容再次变化触发 watcher。**建议**：解析失败分支**不写缓存**、直接返回空列表，使下一次 `reload_applied` 或查询可自动重试 |
| CFG-03 | 目录变更通知句柄从不关闭 | 兼容性 | S3 | 修复 | `FileWatcher.cpp:1-62`（`wil::unique_hfile`/RAII 关闭） | `src/fzcore/watch_event.rs:31`（`FindFirstChangeNotificationW`）、`:39-55`（线程 `loop`/`break`，**无** `FindCloseChangeNotification`） | 线程 `break` 后泄漏 1 个句柄（进程存活期内不回收）。**建议**：`loop` 结束后调用 `FindCloseChangeNotification(handle)` |
| CFG-04 | `settings.json` 解析失败：上游弹 `MessageBox` 提示并回退默认值；本地保留旧值且不弹窗 | 功能性 | S3 | 不适用 | `Settings.cpp:66`（`FileWatcher` → `LoadSettings()`）、`Settings.cpp:106-120` 附近 `LoadSettings` 的 `catch (hresult_error)` 提示分支 | `src/fzcore/settings_load.rs:try_load_from`（`load_error` 返回 `None`）、`src/fzcore/state.rs::reload_settings`（仅 `Some` 才替换） | 本地更稳（不打断用户、不清空生效配置）。**不适用**：保留本地行为 |
| CFG-05 | 主文件与 `.bak` 均不可解析时 `save` 拒绝覆盖 | 安全性 | S3 | 不适用 | 上游无等价保护（`FancyZonesData` 直接 `json::to_file`） | `src/store.rs`（`Store { load_error }`、`save_to` 有 `load_error` 则 `Err`）、`src/store_read.rs`、`src/store_io.rs:write_verified` | 本地增强，防"写坏配置"。**不适用**：保留 |
| CFG-06 | 写盘协议：`.bak` 备份 + `.tmp` 回读等值 + `fs::copy` 覆盖 + 回读校验 + 失败还原（禁用 `rename`） | 安全性 | S3 | 不适用 | 上游 `json::to_file`（直写）；`FileWatcher.cpp` 依赖同路径覆盖通知 | `src/store_io.rs:write_verified` / `replace_verified`；`src/applied.rs::apply_layout` + `verify`；`src/fzcore/app_history.rs::remember_for` | 本地增强。**不适用**：保留（`fs::copy` 覆盖是触发上游/本体 FileWatcher 的必要条件） |
| CFG-07 | 设置变更生效方式：上游 `NotifyObservers(SettingId)` 增量处理（`spanZonesAcrossMonitors` 变更时还会 `AbortMoveSize()` 并 `PostMessage(WM_PRIV_INIT)` 重建工作区）；本地整包替换 `Settings` 快照 | 兼容性 | S3 | 不适用 | `Settings.cpp:100-357`（逐项 `NotifyObservers`）、`FancyZones.cpp` `SettingsUpdate` 的 `SpanZonesAcrossMonitors` 分支（含 "dangling WorkArea*" 注释）、`FancyZones.cpp::RefreshLayouts` | `src/fzcore/state.rs::reload_settings`；`src/fzcore/app_runtime.rs::poll_watcher` → `reapply_snapped(ZoneSetChanged)`；进行中的拖拽持 `DragSession` 快照（`src/fzcore/drag.rs:74-100`） | 上游在拖拽中切换 span 设置会重建 `WorkArea*`（其注释自述有悬挂指针风险）；本地改为快照后无该风险。**不适用**：本地结构更安全，保留 |
| CFG-08 | 热加载时效：本地 `Timer` 400ms 轮询 5 个配置文件的指纹（长度 + FNV-1a 64），另有 `FindFirstChangeNotificationW` 事件加速 | 性能 | S3 | 遗留 | `FileWatcher.cpp:20-62`（基于 `ReadDirectoryChangesW` 系列的事件通知） | `src/fzcore/watch.rs`（`WATCHED: [&str; 5]`、`stamp()`、`scan`/`poll`）、`src/fzcore/app_runtime.rs:109-115`（`TIMER_WATCH` 分支）、`watch_event.rs:start_events` | 设置生效最坏延迟 ≈400ms（事件通道正常时更快）。**遗留**：可接受；记录为已知时延上限 |
| CFG-09 | 上游 `Settings.h` 有 `zoneSetChange_flashZones` 字段但 `LoadSettings` 未消费 | 兼容性 | S3 | 不适用 | `Settings.h:44`（字段）、`Settings.cpp`（无对应 `SetBoolFlag`，仅 `trace.cpp:319` 转储） | 本地无该字段（`src/settings_keys.rs:7-52` 44 键不含） | 上游"死字段"，无行为差异。**不适用**：本地无需引入 |

### 1.2 拖拽吸附（`drag*` / `window*`）

| ID | 主题 | 分类 | 严重度 | 处置 | 上游证据 | 本地证据 | 影响与建议 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| DRG-01 | 吸附后对**最大化窗口重新最大化** | 功能性 | **S2** | 修复 | `WindowUtils.cpp:213-268`（`SizeWindowToRect`：`maximizeLater` 仅在 `!snapZone` 且原为 `SW_SHOWMAXIMIZED` 时置位；`snapZone` 默认 `true`，见 `WindowUtils.h:34`）、`WorkArea.cpp:148-150`（`SizeWindowToRect(window, adjustedRect)` 走默认 `snapZone=true`）、`FancyZones.cpp:1534`（仅换屏迁移用 `false`） | `src/fzcore/window_move.rs:57-109`（`move_window_to`：`:93-107` 在 `maximized && visible` 时无条件 `SetWindowPlacement(SW_SHOWMAXIMIZED)`）、`snap_to_zones` 于 `:129-134` 调用它 | 键盘吸附（`commands.rs:snap_to_zones` → `window::snap_to_zones`）与重应用（`app_reapply.rs:54`）对最大化窗口**结果仍是最大化**，用户感知"Win+← 无效"。**建议**：新增"吸附语义"挪窗入口（不重新最大化），`snap_to_zones` 改用它；`move_window_to` 保留旧语义给 `commands_rotate.rs:158`（跨屏旋转，上游 `snapZone=false` 语义）与 `new_window.rs:79` |
| DRG-02 | 拖拽透明化未保存/还原窗口原有分层属性（`crKey` / `alpha` / `dwFlags`） | 兼容性 | **S2** | 修复 | `WindowDrag.cpp:198-220`（`SetWindowTransparency`：`GetLayeredWindowAttributes` 保存 `crKey/alpha/dwFlags` → 失败记日志并置 `transparencySet=false`）、`WindowDrag.cpp:222-236`（`ResetWindowTransparency`：按保存值 `SetLayeredWindowAttributes` 还原，失败记日志） | `src/fzcore/window_state.rs:61-85`：`:69-72` 仅记录 `GetWindowLongPtrW(GWL_EXSTYLE)` 并 `SetLayeredWindowAttributes(COLORREF(0), 128, LWA_ALPHA)`；`:75-79` 只还原 exstyle | 原本已分层（如自绘半透明/圆角命名的 `WS_EX_LAYERED` 应用）的窗口在拖拽结束后**永久丢失**原 alpha/colorkey（本地写入 128 后不再还原）。**建议**：map 值由 `isize` 改为结构体，保存 exstyle + `crKey/alpha/dwFlags` + `has_attrs`；还原时按 `has_attrs` 决定是否回写；`GetLayeredWindowAttributes` 失败时仍保留条目（`has_attrs=false`），既对齐上游 `transparencySet` 语义，也让既有单测（假 HWND，所有 API 失败）继续通过 |
| DRG-03 | `SetWindowLongPtrW` / `SetLayeredWindowAttributes` 返回值未检查、无日志 | 兼容性 | S3 | 修复 | `WindowDrag.cpp:204-212`（两处 `Logger::error`） | `src/fzcore/window_state.rs:71-72`（`SetWindowLongPtrW(...)` 结果丢弃、`let _ = SetLayeredWindowAttributes(...)`） | 失败时静默：条目已入 map 但窗口未实际透明化，还原时也无从判断。**建议**：与 DRG-02 同处补返回值判断 + `log(...)`（复用 `app_log` 现有接口，不新增 i18n 文案键） |
| DRG-04 | 缺少"缩放手柄拖动"过滤（上游 `IsCursorTypeIndicatingSizeEvent`） | 功能性 | S3 | 修复 | `WindowDrag.cpp:34-38`（`Create()` 在 `IsCursorTypeIndicatingSizeEvent()` 为真时返回 `nullptr`）、`WindowUtils.cpp:481-499`（`GetCursorInfo` + `LoadCursor(IDC_SIZENS/IDC_SIZEWE/IDC_SIZENESW/IDC_SIZENWSE)`） | `src/fzcore/drag.rs:62-71`（`on_movesize_start` 只判 `window::is_overlay`、`is_processable`、`drag_snap::blocked_by_elevation`） | 用户拖边框缩放窗口（`EVENT_SYSTEM_MOVESIZESTART` 同样触发）时会建立拖拽会话、显示覆盖层；若按住 Shift 还会在松手时把缩放动作误判为吸附。**建议**：把入口的三个过滤合并进 `drag_snap::can_start(hwnd, &settings)` 并追加"当前光标为尺寸光标"判定；顺带削减 `drag.rs` 行数（现 199 行） |
| DRG-05 | 拖拽透明 alpha 取值 `128` vs 上游 `(255*50)/100 = 127` | 兼容性 | S3 | 遗留 | `WindowDrag.cpp:213-218` 附近（50% 计算式） | `src/fzcore/window_state.rs:72`（`128`） | 1/255 视觉不可辨。**遗留**：不修 |
| DRG-06 | 最小化窗口放置前缺少 5×100ms 重试等待（上游 Issue #1685） | 兼容性 | S3 | 遗留 | `WindowUtils.cpp:217-222`（`for (int i = 0; i < 5 && showCmd == SW_SHOWMINIMIZED; ++i) sleep 100ms`） | `src/fzcore/window_move.rs:63-92`（读取一次 `GetWindowPlacement` 后直接设 `SW_RESTORE`） | 极小窗（窗口正从最小化动画恢复）下可能被系统拒绝放置。**遗留**：代价是多线程阻塞等待，收益低 |
| DRG-07 | 拖拽期间 `LOCATIONCHANGE` 每帧克隆 `zones`/`highlighted`/`settings` 并重算系统主题色 | 性能 | S3 | 遗留 | `ZonesOverlay.cpp:190-265 / 600-720`（渲染线程 + mutex，主题色在对象生命周期内缓存） | `src/fzcore/drag_move.rs::update`（`Some((monitor, session.zones.clone(), session.highlighted.clone(), session.settings.clone()))`）、`src/fzcore/overlay_render.rs::zone_style`（每次绘制取系统主题）、`overlay_paint.rs::paint` | 高刷新率拖拽下有可测的分配与 GDI 重算开销，无正确性问题。**遗留**：后续可缓存 `theme` 与复用 buffer |
| DRG-08 | 拖拽中配置/布局变化：上游重建 `WorkArea`（自述有悬挂指针风险）；本地会话持快照 | 兼容性 | S3 | 不适用 | `FancyZones.cpp` `SettingsUpdate` 的 `SpanZonesAcrossMonitors` 分支注释（`FancyZones.cpp` 工作区重建段） | `src/fzcore/drag.rs:74-100`（`DragSession { zones, sensitivity, settings, ... }`）、`src/fzcore/state.rs` 快照 `HookSnapshot` | 本地无悬挂风险。**不适用**：保留 |
| DRG-09 | 最大化窗口在拖拽吸附模式结束时放弃吸附 | 功能性 | — | 已核对 | `WindowDrag.cpp::MoveSizeEnd`（`IsZoomed` 分支） | `src/fzcore/drag.rs:142-148`（`IsZoomed(hwnd)` 视为 `aborted`） | 一致 |
| DRG-10 | 吸附模式判定 `snapMode = shift ^ secondary`、中键多选切换 | 功能性 | — | 已核对 | `DraggingState.cpp::UpdateDraggingState`、`DraggingState.cpp::OnMiddleMouseDown` | `src/fzcore/drag_snap.rs::snapping_state`、`src/fzcore/drag_mouse.rs::toggle_mouse_state` | 一致 |
| DRG-11 | 滚轮切换布局：`WHEEL_DELTA(120)` 累积、反向清零、`wheel_switches()` 关闭时丢余量 | 功能性 | — | 已核对 | `MouseButtonsHook.cpp`（`WHEEL_DELTA` 累积逻辑） | `src/fzcore/drag_mouse.rs::wheel_step` / `mouse_proc`、`src/fzcore/drag_wheel.rs` | 一致 |
| DRG-12 | Chromium 标签页合并回导致拖拽被识别为标签拖出 | 功能性 | — | 已核对 | `WindowDrag.cpp` 标签合并回检测段 | `src/fzcore/drag_tabs.rs::merged_back` / `merged_back_state`（含单测） | 一致 |
| DRG-13 | 进入吸附模式时不重置 `initial_highlight`、不显式 `Unsnap` | 功能性 | — | 已核对 | `WindowMouseSnap.cpp::SwitchSnappingMode(true)`（`m_highlightedZones.Reset()` + `workArea->Unsnap(window)`） | `src/fzcore/drag.rs:102-112`（`enter_snapping`）、`:74-75`（`had_saved`/`initial_highlight` 初值）、`:158-171`（结束分支 `remove_for` + `window_props::clear` + `restore_window_size`） | 效果等效（末次清理覆盖进入时的状态） |

### 1.3 键盘吸附（`keyboard*` / `commands*`）

| ID | 主题 | 分类 | 严重度 | 处置 | 上游证据 | 本地证据 | 影响与建议 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| KBD-01 | 触发条件：修饰键为「win 且无 ctrl/shift」或「win+ctrl+alt」，配合 `↑↓←→`；`↑↓` 还需 `moveWindowsBasedOnPosition`；且要求前台窗口可处理、工作区/布局存在、`zones > 0` | 功能性 | — | 已核对 | `FancyZones.cpp:733-737`（修饰键 + 方向键）、`FancyZones.cpp:1653-1697`（`ShouldProcessSnapHotkey`：`overrideSnapHotkeys` → `IsProcessableManually(GetForegroundWindow())` → `GetWorkArea(WorkAreaKeyFromWindow)` → `layout->Zones().size() > 0` → `↑↓` 判 `moveWindowsBasedOnPosition`） | `src/fzcore/keyboard_match.rs::is_snap_chord`（修饰键与方向键条件、`move_based_on_position`）、`src/fzcore/commands_keyboard.rs::snap_by_keyboard`（`GetForegroundWindow` + `is_processable` + `viewport::for_window`）、`commands_keyboard.rs::snap_by_index`（`zones` 空 → `index_target` 返回 `None` → `false`） | 一致 |
| KBD-02 | 输入通道：`WH_KEYBOARD_LL` 全局钩子 + 吞键（返回 `1`） vs 上游 raw input（`KeyboardInput.cpp`）+ `util.cpp::SwallowKey` | 兼容性 | S3 | 不适用 | `KeyboardInput.cpp:1-...`（raw input 注册与 `WM_INPUT` 处理）、`util.h:224` / `util.cpp` 的 `SwallowKey` | `src/fzcore/keyboard.rs`（`kb_proc`、`:install`、`WM_APP_KB_KEY` 异步投递）、`keyboard_state.rs`（256 位图 + 自动重复 + `seed_modifiers`） | 机制不同、外部行为一致（钩子回调只投递消息，不在回调里做窗口操作）。**不适用**：为本地既定架构（上游需 `RegisterRawInputDevices` 与窗口焦点前提） |
| KBD-03 | 方向选位：椭圆等距线距离、`eccentricity=2.0`、候选中心 `+0.001*(i+1)`、`tan > 10` 过滤、非有限值过滤 | 功能性 | — | 已核对 | `util.cpp:164-267`（`ChooseNextZoneByPosition`） | `src/fzcore/commands_geom.rs:38-70`（`choose_next_zone`） | 一致（常数与偏移逐项相同） |
| KBD-04 | 显示器排序：拓扑（`blocking[i][j] = rectI.top < rectJ.bottom && rectI.left < rectJ.right && i != j`）+ 候选按 `(top,left)` 字典序 | 功能性 | — | 已核对 | `util.cpp:44-110`（`OrderMonitors`） | `src/fzcore/commands_geom.rs::order_monitors` / `ordered_monitors` | 一致 |
| KBD-05 | 跨屏循环前位移 `PrepareRectForCycling(deltaX/Y)` | 功能性 | — | 已核对 | `util.h:187-212` | `src/fzcore/commands_geom.rs::prepare_rect_for_cycling` | 一致 |
| KBD-06 | 按序号跨屏循环：偏移量按显示器数取模；切换显示器时旧吸附记录被清除 | 功能性 | — | 已核对 | `WindowKeyboardSnap.cpp::SnapHotkeyBasedOnZoneNumber`（`OrderMonitors` 遍历 + 对其它 `prevWorkArea->Unsnap(window)`）、`WindowKeyboardSnap.cpp::MoveByDirectionAndIndex` | `src/fzcore/commands_keyboard.rs::snap_by_index`（`offset = if LEFT { len - step } else { step }`、`ordered_monitors()`）、`src/fzcore/commands.rs::snap_to_zones`（`window_props::assign` 覆盖旧记录） | 效果一致（`assign` 覆盖等价于上游先 `Unsnap` 再 `Snap`） |
| KBD-07 | 按键状态：256 键位图、自动重复检测、安装时 `GetAsyncKeyState` 播种修饰键 | 功能性 | — | 已核对 | `KeyState.h:1-...`（`KeyState` 位集与 `enable`/`reset`）、`KeyboardInput.cpp`（`GetAsyncKeyState` 播种） | `src/fzcore/keyboard_state.rs`（位图、`press`/`release`、`seed_modifiers`、`modifiers()` 覆盖左右修饰键 0x5B/5C、0x11/A2/A3、0x12/A4/A5、0x10/A0/A1） | 一致 |
| KBD-08 | 跨屏旋转（`RotateWindowsAcrossMonitors`）：映射矩形、先清吸附记录 | 功能性 | — | 已核对 | `FancyZones.cpp:1500-1540`（`RotateWindowsAcrossMonitors`、`:1534` 用 `snapZone=false`） | `src/fzcore/commands_rotate.rs:140-160`（`window_props::clear` → `move_window_to(mapped)`） | 一致（本轮不动该路径，见 DRG-01 建议） |

### 1.4 覆盖层与标签（`overlay*` / `layout_label*`）

| ID | 主题 | 分类 | 严重度 | 处置 | 上游证据 | 本地证据 | 影响与建议 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OVL-01 | 显示器热插拔/分辨率变更后不清理失效覆盖层窗口与注册表条目 | 兼容性 | S3 | 修复 | `WorkAreaConfiguration.cpp:1-67`（显示器集合变化即重建 `WorkArea`）、`ZonesOverlay.cpp` 析构（`m_renderThread.joinable()` 守卫后销毁渲染目标） | `src/fzcore/overlay.rs:79`（`CreateWindowExW`）、`:173`（`destroy_all` 仅退出调用）、`src/fzcore/app_runtime.rs:139-146`（`WM_DISPLAYCHANGE` 仅 `monitor::invalidate_cache()` + `drag::reset()` + `reapply_snapped`） | 失效显示器的覆盖层窗口句柄留在 `REGISTRY`/`PAYLOADS`，直到进程退出；显示器重排后 `show_for` 可能复用已失效句柄。**建议**：新增 `overlay::prune()`（对注册表逐项判活：`IsWindow` 且其显示器仍在 `monitor::all()` 中，否则销毁并移除），在 `WM_DISPLAYCHANGE` 分支调用（行数受限时见 §7 T02 备注） |
| OVL-02 | `CreateSolidBrush` 返回值未判 `NULL` 即 `SelectObject`/`DeleteObject` | 兼容性 | S3 | 遗留 | `ZonesOverlay.cpp` / `Colors.cpp` 用 D2D 画刷，无 GDI 句柄 | `src/fzcore/overlay_paint.rs::paint`（`CreateSolidBrush(KEY_COLOR)`）、`overlay_render.rs::paint_zones`（每 zone 两次 `CreateSolidBrush` + 字体） | GDI 句柄耗尽时静默画出无色；无泄漏（`DeleteObject` 配对）。**遗留**：`DeleteObject` 对 `NULL` 无害，风险低 |
| OVL-03 | 无 Direct2D 动画（淡入淡出、`GetAnimationsEnabled`、`RenderResult::Failed` 隐藏） | 功能性 | S3 | 遗留 | `ZonesOverlay.cpp:190-265`（动画 alpha 与动画开关）、`:830-860`（渲染失败处理） | `src/fzcore/overlay.rs::present`（`SetWindowPos(SWP_SHOWWINDOW)` + `InvalidateRect`）、`overlay_render.rs` | 视觉瞬时出现、无淡入。**遗留**：明确不在"100% 功能对齐"范围内 |
| OVL-04 | 高对比度主题优先于系统主题/用户配色 | 功能性 | S3 | 不适用 | `Colors.cpp::GetZoneColors`（仅 `systemTheme` 分支与用户配色） | `src/fzcore/overlay_render.rs::zone_style`（高对比度 > 系统主题 > 用户配色） | 本地增强（无障碍）。**不适用**：保留 |
| OVL-05 | `layout_label_paint::measure` 未判 `GetDC` 返回 `NULL` | 兼容性 | S3 | 遗留 | —（上游标签由 `ZonesOverlay` 一并绘制，无独立 `GetDC`） | `src/fzcore/layout_label_paint.rs::measure`（`GetDC(Some(hwnd))` → `SelectObject` → `DrawTextW(DT_CALCRECT)` → `ReleaseDC`，无 `NULL` 检查） | `GetDC` 失败时以 `NULL` 作为 DC 调 GDI（返回 0，不崩溃），度量结果退化为 0 尺寸。**遗留**：属"无效参数静默失败"，非句柄泄漏 |
| OVL-06 | GDI 画刷/字体创建与释放配对完整 | 安全性 | — | 已核对 | —（上游为 D2D 资源） | `src/fzcore/overlay_paint.rs`、`overlay_render.rs`、`overlay_preview.rs`（`SelectObject` 还原 + `DeleteObject`）、`layout_label_paint.rs::paint`（`BeginPaint`/`EndPaint` 成对，字体 `SelectObject` 还原后删除） | 无泄漏 |

### 1.5 编辑器语义与写回（`editor*` / `layout_*` / `fzcore/editor.rs`）

| ID | 主题 | 分类 | 严重度 | 处置 | 上游证据 | 本地证据 | 影响与建议 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| EDT-01 | `editor-parameters.json` 目标显示器选择：`use_cursorpos_editor_startupscreen = false` 时上游取**前景窗口**所在显示器；本地取**主**显示器 | 功能性 | S3 | 遗留 | `EditorParameters.cpp:157-173`（`!spanZonesAcrossMonitors` 分支：`MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY)`） | `src/fzcore/editor.rs:save_parameters`（`primary.or(cursor_monitor)` 选择逻辑） | 多屏且关闭"光标处打开"时，编辑器可能落在主屏而非用户正在操作的屏。**遗留**（S3）：建议下轮改为「`GetForegroundWindow()` → `monitor::of_window` → 失败回退 `primary`」 |
| EDT-02 | `editor-parameters.json` 写入用 `.tmp` + `fs::copy`，无 `.bak` / 回读校验 | 兼容性 | S3 | 遗留 | `EditorParameters.cpp::Save`（`json::to_file`） | `src/fzcore/editor.rs:save_parameters`（`.tmp` + `fs::copy`） | 该文件是**一次性参数文件**（不可解析时编辑器回退 `1920×1080`，见 `src/editor_params.rs`），非持久配置。**遗留**：不引入 `write_verified`（会额外产生 `.bak` 噪声） |
| EDT-03 | 编辑器保存两步写（`custom-layouts.json` → `layout-hotkeys.json`）无回滚，可能部分成功 | 兼容性 | S3 | 遗留 | `CustomLayouts.cpp:200-235` / `LayoutHotkeys.cpp`（上游由设置进程分别保存） | `src/editor_commands_save.rs::save`（先 `data::save_edit` 再 `layout_hotkeys::set`，后者失败仅报错） | 仅磁盘写失败时触发，留下"布局已改名、热键未生效"。**遗留**：建议下轮改为先写热键（失败则整体放弃）或失败回滚 |
| EDT-04 | 删除布局的四文件链路（`custom-layouts` → `applied-layouts` → `default-layouts` → `layout-hotkeys`）部分失败留不一致 | 兼容性 | S3 | 遗留 | `CustomLayouts.cpp` / `AppliedLayouts.cpp:258-280` / `DefaultLayouts.cpp` / `LayoutHotkeys.cpp` 的各自保存流程 | `src/editor_data_ops.rs::delete_layout_in`（`write_json` → `prune_applied` → `defaults_io::clear_referencing` → `layout_hotkeys::prune_in`） | 同 EDT-03。**遗留**：热加载与下次保存可自愈（`prune_in`/`prune_applied` 幂等） |
| EDT-05 | 本体不跟踪编辑器进程退出（上游起线程 `WaitForMultipleObjects`，退出后 `PostMessage(WM_PRIV_EDITOR)` 刷新，再次热键则 `TerminateProcess(2)`） | 功能性 | S3 | 遗留 | `FancyZones.cpp::ToggleEditor`（`ShellExecuteEx` + 等待线程 + `PostMessage(WM_PRIV_EDITOR)`） | `src/fzcore/editor.rs::toggle`（`platform::pids_by_class` 非空 → `kill_class_in_dir`；否则 `save_parameters` → `launch_editor`） | 本地编辑器保存即写盘，本体靠 `watch` 热加载刷新，效果等效；差异是"编辑器崩溃/被杀"时本体的感知（本地无感知但也不需要）。**遗留**：简化实现，保留 |
| EDT-06 | 网格/画布写回参数校验（`ref_w/ref_h > 0`、`zones` 非空、`w/h > 0`、`type` 必须匹配） | 安全性 | — | 已核对 | `LayoutConfigurator.cpp:1-175`（解析为主，无显式写回校验） | `src/editor_data_canvas.rs::save_canvas_in`、`src/editor_data_ops.rs::save_edit_in`、`src/zone_geometry/*` | 本地更严，不写坏布局 |

### 1.6 工作区 / 显示器 / 虚拟桌面（`monitor` / `viewport` / `desktop` / `default_layouts`）

| ID | 主题 | 分类 | 严重度 | 处置 | 上游证据 | 本地证据 | 影响与建议 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| MON-01 | `Monitor.serial` 恒为空串（上游经 WMI 取显示器序列号） | 兼容性 | S3 | 遗留 | `MonitorUtils.cpp:1-413`（含序列号获取） | `src/fzcore/monitor.rs::describe`（`serial: String::new()`）、`src/fzcore/applied.rs::serial_for` | `applied-layouts.json` / `app-zone-history.json` 的 `serial-number` 恒为空；设备匹配靠 `monitor` + `monitor-instance` + `monitor-number`（`src/applied_entry.rs::device_matches`、`app_history.rs::device_matches`）。**遗留**：读 WMI 成本高且无缓存，收益低 |
| MON-02 | `GetDpiForMonitor` / `EnumDisplaySettingsW` 失败兜底 | 兼容性 | — | 已核对 | `MonitorUtils.cpp`（`GetDpiForMonitor` 调用与 `MONITORINFOEX` 回退） | `src/fzcore/monitor.rs::describe`（`dx == 0 → 96`；`EnumDisplaySettingsW` 失败保留 `MONITORINFO` 值） | 一致 |
| MON-03 | 虚拟桌面 COM 调用失败时的判定：上游 `m_vdManager` 为空 → 视为"不在当前桌面"（**排除**）；本地放行（`true`） | 功能性 | S3 | 不适用 | `VirtualDesktop.cpp:172-181`（`IsWindowOnCurrentDesktop`：`m_vdManager` 空 → 返回默认 `false`）、`VirtualDesktop.cpp:193-204`（`GetWindowsFromCurrentDesktop` 要求 `S_OK`） | `src/fzcore/desktop.rs::is_window_on_current`（`CoCreateInstance` 失败 → `true`） | 上游在 COM 不可用时功能整体失效，本地仍工作。**不适用**：本地更宽松，保留 |
| MON-04 | 虚拟桌面切换检测靠 400ms 定时轮询（读注册表 + `poll`） | 性能 | S3 | 遗留 | `FancyZones.cpp::SyncVirtualDesktops` + 桌面切换事件驱动 | `src/fzcore/app_runtime.rs:109-115`（`TIMER_WATCH` → `desktop::poll()`）、`src/fzcore/desktop.rs::poll` | 切换桌面后 `app_history` 同步最多延迟一个 tick。**遗留**：可接受 |
| MON-05 | 跨屏（span）合成工作区：伪显示器句柄 `-1`、设备 `FancyZones`/`MultiMonitorDevice`、工作区取各显示器并集 | 功能性 | — | 已核对 | `WorkArea.cpp:270-375`、`WorkAreaConfiguration.cpp:1-67`、`FancyZonesDataTypes.cpp:1-160`（DeviceId 序列化） | `src/fzcore/viewport.rs`（`enabled()`、`union_rects`、`combined()`、`by_handle(SPAN_HANDLE = -1)`、`for_point`/`for_window`/`all`） | 一致 |
| MON-06 | 显示器标识：`DeviceID` 拆 `monitor`/`instance`、`DeviceName` 映射 `monitor-number`、ACTIVE 且非 MIRRORING 过滤、`dmPelsWidth/Height` | 功能性 | — | 已核对 | `MonitorUtils.cpp`（`EnumDisplayDevices`/`EnumDisplaySettings` 用法）、`FancyZonesDataTypes.cpp`（`MonitorId` 序列化） | `src/fzcore/monitor.rs::describe` / `split_device_id` | 一致 |

### 1.7 窗口判定与属性（`window_info` / `window_props` / `window_corner` / `window.rs`）

| ID | 主题 | 分类 | 严重度 | 处置 | 上游证据 | 本地证据 | 影响与建议 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| WIN-01 | 圆角偏好：本地 `apply(hwnd, false)` 直接写 `DWMWCP_DEFAULT`，且解除吸附时不还原窗口**原有**偏好 | 兼容性 | S3 | 修复 | `WindowUtils.cpp:403-435`（`DisableRoundCorners`：用 `SetPropW(PropertyCornerPreference)` 保存原值后设 `DWMWCP_DONOTROUND`；默认 `disableRoundCorners = false`，见 `Settings.h:61`）、`WindowUtils.cpp:437-459`（`ResetRoundCornersPreference`：读回属性写回并 `RemovePropW`）、调用点 `LayoutAssignedWindows.cpp:18-20`（仅 `disableRoundCorners` 为真时禁用）、`WindowMouseSnap.cpp:134` 与 `WindowDrag.cpp:133`（解除吸附时还原） | `src/fzcore/window_corner.rs:24-34`（`apply(hwnd, disable)`：`disable ? DWMWCP_DONOTROUND : DWMWCP_DEFAULT`）；调用点 `src/fzcore/commands.rs:52`、`app_reapply.rs:56`、`drag.rs:156` | 设置关闭时每次吸附都会把应用自己选择的圆角偏好刷成 `DEFAULT`；设置开启时解除吸附后窗口圆角永不恢复。**建议**：`window_corner` 加保存表：`apply(true)` = 首次保存原值（`DwmGetWindowAttribute(DWMWA_WINDOW_CORNER_PREFERENCE)`）+ 设 `DONOTROUND`；`apply(false)` = 有保存值则写回并移除，无保存值**不动**；新增 `restore(hwnd)`/`forget(hwnd_raw)`；并在 `drag.rs` 两个"未吸附/离开分区"分支补 `restore`，在 `window_state::forget_window` 里联动 `forget` |
| WIN-02 | `is_processable` 过滤序列：null/不可见/最小化/工具窗口/非顶层 → popup 过滤 → 子窗口（owner 可见）→ 排除类 → 桌面/Shell → 系统应用路径 → `ExcludedApps` → 当前虚拟桌面 | 功能性 | — | 已核对 | `FancyZonesWindowProcessing.cpp:1-92`（`DefineWindowType` 顺序）、`FancyZones.cpp` 的 `IsProcessable`/`IsProcessableManually` | `src/fzcore/window_info.rs::is_processable`（顺序一致；额外检查 `IsWindow` 与 `is_cloaked`；`EXCLUDED_CLASSES` 多 `rust-fancyzones-zones-overlay` / `MultitaskingViewFrame` / `ForegroundStaging` 三项；`DEFAULT_EXCLUDED_APPS` 三项与上游一致） | 一致（多出的排除项为本仓库自研窗口类名，属必要扩展） |
| WIN-03 | 窗口属性存储：`SetPropW(..., "FancyZones_zones", HANDLE(u64 位掩码))` | 功能性 | — | 已核对 | `FancyZonesWindowProperties.cpp:27-35`（`memcpy` 到 `HANDLE rawData`，同为 64 位） | `src/fzcore/window_props.rs::assign`（`SetPropW` 存 `u64` 位掩码）/ `assignment` / `clear` | 一致 |
| WIN-04 | `ExcludedApps` 匹配：多行文本按 `\r`/`\n` 切分、trim、忽略大小写，匹配 exe 名/路径/标题 | 功能性 | — | 已核对 | `Settings.cpp`（`excludedApps` 解析）、`FancyZonesWindowProcessing.cpp`（`IsExcludedByApp`/`IsExcludedByDefault`） | `src/fzcore/settings_load.rs`（按 `\r`/`\n` 分割）、`src/fzcore/settings_excluded.rs`、`window_info.rs::is_excluded` / `is_excluded_by_title` | 一致 |
| WIN-05 | 挪窗矩形修正：`DWMWA_EXTENDED_FRAME_BOUNDS` 边框补偿；`WS_SIZEBOX == 0` 时保持原尺寸 | 功能性 | — | 已核对 | `WindowUtils.cpp:364-400`（`AdjustRectForSizeWindowToRect`） | `src/fzcore/window_move.rs:38-55`（`adjust_rect_for_window`） | 一致（上游额外有 `MapWindowRect` 供"工作区坐标"调用方使用，本地分区矩形本身即屏幕坐标，无需转换） |
| WIN-06 | `restore_window_size` / `restore_window_rect` 走"保留最大化"挪窗语义（上游 `RestoreWindowSize` 用默认 `snapZone=true`，会解除最大化） | 兼容性 | S3 | 遗留 | `WindowUtils.cpp:308-330`（`RestoreWindowSize` → `SizeWindowToRect(window, rect)` 默认 `snapZone=true`） | `src/fzcore/window_state.rs:30-58`（`restore_window_size`/`restore_window_rect` → `move_window_to`） | 本轮 `DRG-01` 只改吸附路径，保留 `move_window_to` 旧语义给 `commands_rotate.rs:158` 与 `new_window.rs:79`，故此处仍保留最大化。**遗留**：下轮再评估（需与"换屏迁移保留最大化"分离策略） |
| WIN-07 | `fancyzones_allowPopupWindowSnap`：上游 `WindowDrag.cpp:24` 引用 `allowSnapPopupWindows` 但 `Settings.h` 无该字段/无对应设置项 | 功能性 | S3 | 不适用 | `WindowDrag.cpp:24`（引用）、`Settings.h:38-90`（无对应字段） | `src/settings_keys.rs:10`（44 键之一）、`src/fzcore/settings_load.rs`、`src/fzcore/window_info.rs::is_processable`（popup 过滤使用该设置） | 本地扩展设置（上游为未落地的内部字段）。**不适用**：保留，已在 `docs/settings-reference.md` 登记 |

### 1.8 进程角色与启动（`role` / `entry` / `tray*` / `fzcore/editor.rs`）

| ID | 主题 | 分类 | 严重度 | 处置 | 上游证据 | 本地证据 | 影响与建议 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PROC-01 | 托盘菜单「布局编辑器」直接 `--editor` 拉起，**不写** `editor-parameters.json` | 功能性 | **S2** | 遗留 | `FancyZones.cpp::ToggleEditor`（先 `EditorParameters::Save` 再 `ShellExecuteEx`；失败记日志 return） | `src/tray_actions.rs::open_editor`（起本体 → `sleep` 至 800ms → `shell_open_args(exe, "--editor")`）；`save_parameters` 仅在 `src/fzcore/editor.rs:108`（热键 `toggle`）调用 | 编辑器读不到新参数时回退 `1920×1080` 单屏（`src/editor_params.rs`），多屏用户会看到错误的显示器集合/尺寸。**遗留**：下轮实现「托盘 → 本体 `PostMessage(WM_APP+?)` → 本体 `save_parameters()` → 回消息 → 托盘再拉起」，或本体启动时先写一次参数。本轮不做的原因：需新增跨角色消息协议（改 `app_runtime.rs` + `tray_wnd.rs`，而 `tray_wnd.rs` 有并行会话未提交改动） |
| PROC-02 | `launch_editor` / `save_parameters` 失败仅 `eprintln!`，无 UI 反馈 | 功能性 | S3 | 遗留 | `FancyZones.cpp::ToggleEditor`（`Logger::error`） | `src/fzcore/editor.rs:104-115`（`eprintln!`） | GUI 子系统下 `eprintln!` 不可见。**遗留**：可复用托盘气球（`tray_warning` 通道）提示 |
| PROC-03 | `watch_parent(pid)` 在 `OpenProcess` 失败时线程静默结束（不再监视父进程存亡） | 兼容性 | S3 | 遗留 | —（上游由 PowerToys runner 管理生命周期） | `src/fzcore/app_runtime.rs:34-48`（`if let Ok(handle) = OpenProcess(...)`） | 极端情况下本体在托盘退出后残留。**遗留**：可接受（互斥量已保证单实例） |
| PROC-04 | 单 exe 三角色：`--core` / `--editor` / 无参数=托盘；单实例互斥量；拉起子角色指定工作目录 | 功能性 | — | 已核对 | 上游为三个独立进程（PowerToys.exe 模块 + FancyZones.exe + 编辑器） | `src/role.rs::split`、`src/entry.rs::windows_entry`、`src/fzcore/app.rs`（`CreateMutexW`、`Local\rust-fancyzones-core_InstanceMutex`）、`src/tray_actions.rs::start_fz`（`shell_open_args(exe, "--core", Some(dir))`） | 一致（架构差异已在本仓库 `AGENTS.md` 硬约束 8 固化） |
| PROC-05 | 编辑器生命周期：本地 `FindWindowW`+`kill_class_in_dir`（再次热键即终止） vs 上游等待线程 + `TerminateProcess(handle, 2)` | 功能性 | — | 已核对 | `FancyZones.cpp::ToggleEditor`（`WaitForMultipleObjects` + `TerminateProcess(processHandle, 2)`） | `src/fzcore/editor.rs::toggle`、`src/platform/win_role_process.rs::pids_by_class` / `kill_class_in_dir` | 等效（且本地按"同目录"校验，避免误杀同名窗口） |
| PROC-06 | `update/version.rs` 的 `expect("Cargo.toml 版本号必须为 x.y.z")` | 安全性 | — | 不适用 | —（上游版本号由构建系统注入） | `src/update/version.rs:44`（`Version::parse(env!("CARGO_PKG_VERSION")).expect(...)`） | 编译期常量，解析失败即构建期问题。**不适用**：非运行时崩溃风险（本轮 `unwrap/expect` 审计唯一非测试项） |
| PROC-07 | 托盘开启编辑器前的 `sleep` 至 800ms 缓解"参数未就绪" | 兼容性 | S3 | 遗留 | —（上游无此竞态，参数由本体同步写出） | `src/tray_actions.rs::open_editor`（`last_start < 800ms` 时补齐等待） | 与 PROC-01 同源，属临时缓解。**遗留**：随 PROC-01 一并消除 |

### 1.9 依赖与构建（`packages.config` vs `Cargo.toml` / `Cargo.lock`）

| ID | 主题 | 分类 | 严重度 | 处置 | 上游证据 | 本地证据 | 影响与建议 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| DEP-01 | 上游 2 个 NuGet 包（`Microsoft.Windows.CppWinRT 2.0.250303.1`、`Microsoft.Windows.ImplementationLibrary 1.0.260126.7`）无本地一一对应 | 兼容性 | — | 不适用 | `packages.config:1-6` | `Cargo.toml`（仅 `windows 0.62.2` + `serde_json 1.0.157`） | CppWinRT 是 WinRT 语言投影生成器、WIL 是 C++ 智能句柄/宏库；本地完全放弃 COM/WinRT 投影（改用 `windows` crate 的 Win32 绑定与手写 RAII），`wil::unique_*` 的语义由 `Mutex`/显式 `CloseHandle` 配对承担。**不适用**：无对应物的合理理由，禁止为对齐而新增 crate（硬约束：`--offline --locked`，本机缓存仅这两个 crate） |
| DEP-02 | `windows 0.62.2` 与上游 Win32 SDK / WIL 头文件的 API 映射 | 兼容性 | — | 已核对 | `FancyZonesLib.vcxproj`（`Import`/`ClCompile` 清单）、`pch.h` | `Cargo.lock`（`windows 0.62.2` + `windows-core`/`windows-collections`/`windows-future`/`windows-implement`/`windows-interface`/`windows-link`/`windows-numerics`/`windows-result`/`windows-strings`/`windows-threading`） | API 逐一映射已在实际编码中验证（如 `windows` 0.62 的函数散布在各模块的坑已在 `AGENTS.md` 硬约束 11 记录） |
| DEP-03 | `serde_json 1.0.157`（`preserve_order` → `indexmap`/`equivalent`/`hashbrown`/`foldhash`）替代上游 `JsonHelpers.cpp`（767 行） | 兼容性 | — | 已核对 | `JsonHelpers.cpp:1-767`（WIL/JSON 手写解析与 `json::to_file`） | `src/json_util.rs`、`src/store_read.rs`、`src/store_io.rs` | 功能覆盖等价（读取宽容/严格双通道由本地自建），写盘语义更严（CFG-06） |
| DEP-04 | 上游构建产物依赖（TraceLogging `trace.cpp`、PDB、WinRT 清单/打包） | 兼容性 | — | 不适用 | `FancyZonesLib.vcxproj`、`trace.cpp`、`trace.h` | 本仓库无（改为 `app_log` + 控制台诊断 `diag`） | **不适用**：不追求发布形态一致 |
| DEP-05 | 本地发布 profile：`panic = "abort"`、`opt-level = "z"`、`lto = true`（上游为 VC++ `/O2`） | 性能 | S3 | 遗留 | `FancyZonesLib.vcxproj`（Release 优化设置） | `Cargo.toml` `[profile.release]` | 体积优先的取舍；`panic = "abort"` 与 `app::run` 的 `set_hook` 兜底配套。**遗留**：若后续实测热路径（拖拽每帧）吃紧，再评估 `opt-level = "s"` |

### 1.10 索引级核对（未逐行，明确声明）

以下上游文件仅做**索引级**核对（读函数名/调用关系/常量，未逐行比对），不构成"已核对无差异"结论；本地对应实现已在 §1.1–§1.9 的台账中按实际引用给出：

- `FancyZones.h/.cpp` 除已引用的 `733-737`、`1500-1540`、`1534`、`1637-1697` 之外的其余段（含 `UpdateWorkAreas`/`OnDisplayChange`/`MoveToAppLastZone`）
- `WindowUtils.cpp` 除 `213-268`、`308-330`、`364-400`、`403-459`、`461-499` 之外的函数
- `MonitorUtils.cpp`（413 行）全量
- `VirtualDesktop.cpp`（205 行）除 `172-204` 之外段落
- `WorkArea.cpp` 除 `148-150`、`270-375` 之外段落、`WorkAreaConfiguration.cpp`
- `FancyZonesDataTypes.cpp`（160 行）、`FancyZonesData/DefaultLayouts.cpp`（190 行）、`FancyZonesData/LayoutHotkeys.cpp`（122 行）、`FancyZonesData/LayoutAssignedWindows.cpp`（172 行）、`FancyZonesData/LastUsedVirtualDesktop.cpp`（77 行）、`FancyZonesData.cpp`
- `JsonHelpers.cpp`（767 行）、`LayoutTemplates.cpp`、`LayoutConfigurator.cpp` 除 `1-175` 之外段落、`util.cpp` 除 `44-267` 之外段落
- `ZoneIndexSetBitmask.h`、`ZoneIndexBitmask`、`OnThreadExecutor`、`GuidUtils.h`、`ModuleConstants.h`、`FancyZonesWinHookEventIDs.cpp`

---

## 2. 错误处理与异常兜底专项审计

### 2.1 非测试代码 `unwrap()/expect()` 全量清单

| 位置 | 表达式 | 是否可达 panic | 结论 |
| --- | --- | --- | --- |
| `src/fzcore/app_history.rs:99` | `root.as_object_mut().expect("root is object")` | 否：`load_root` 已用 `.filter(|v| v.is_object())` 保证 | **建议消项**（非本轮必改，成本低；列入遗留清单 ROB-01） |
| `src/fzcore/app_history.rs:111` | `list.last_mut().expect("just pushed")` | 否：紧邻 `list.push(...)` | 同上 |
| `src/update/version.rs:44` | `Version::parse(env!("CARGO_PKG_VERSION")).expect(...)` | 否：编译期常量 | 无需处置（PROC-06） |
| `#[cfg(test)]` 或测试文件内 | `default_layouts.rs:141/147/161`、`elevation.rs:144-152`、`keycode.rs:96-98`、`layout_assignments/tests.rs`、`platform/win_process.rs:68-69`、`update/{archive_layout,base64,http_win_net,signature,drill_server}.rs` | 仅测试 | 无需处置 |

**结论**：核心运行路径**无**可达 panic 点；`Settings`/`Store`/`applied`/`watch` 全部走 `Option`/`Result` + 记录保留旧值。全局锁一律 `lock().unwrap_or_else(|e| e.into_inner())`（毒锁恢复），已抽查 `state.rs`、`window_state.rs`、`default_layouts.rs`、`drag.rs`、`drag_mouse.rs`、`overlay.rs`。

### 2.2 关键路径①：配置读写（`store` / `store_io` / `applied` / `app_history`）

- 写入协议 `store_io::write_verified`：`.bak` 备份 → `replace_verified`（写 `.tmp` → 回读等值 → `fs::copy` 覆盖 → 回读等值，失败清理 `.tmp`）→ 失败从 `.bak` 读回再 `replace_verified`。**无 `rename`**（保证触发 FileWatcher）。
- `Store::save_to` 在 `load_error.is_some()` 时直接 `Err`（CFG-05），不会写坏主文件。
- `applied::apply_layout`：`load_or_restore`（损坏 → `.bak` 恢复；无 `.bak` → 报错不覆盖）→ 写 → `verify` 回读校验 → 失败还原或删除新建文件。
- 观察项：`default_layouts::load` 解析失败缓存空（CFG-02，本轮修复）；`app_history::remember_for` 对 `write_verified` 结果 `let _ =`（静默丢弃），不阻断吸附主流程 —— 属**有意的降级**（历史记录失败不影响吸附），**不修**并在此登记。

### 2.3 关键路径②：拖拽 / 窗口句柄（`drag*` / `window*` / `elevation`）

- 句柄配对：`elevation::is_window_elevated`（`OpenProcess` + `OpenProcessToken` 成对关闭）、`windows_shell::process_image_path` / `kill_pid_in_dir`（`OpenProcess`→`QueryFullProcessImageNameW`→`CloseHandle`，`TerminateProcess`+`WaitForSingleObject(3000)`）、`window_info::process_path`（`CloseHandle`）、`watch_parent`（`CloseHandle`）。
- Hook 生命周期：`kb_proc`/`mouse_proc` 只在 `code >= 0 && lparam != 0` 时处理；`SetWindowsHookExW` 失败不写 slot；`disable` 才 `UnhookWindowsHookEx`；退出时 `panic_free_hooks` 卸载 WinEvent 钩子 + `drag::reset` + `overlay::destroy_all` + `layout_label::hide`。
- 观察项：`window_state::set_drag_transparency` 未判返回值（DRG-03，本轮修）；未保存分层属性（DRG-02，本轮修）；圆角偏好覆盖应用设置（WIN-01，本轮修）；`window_rect` 忽略 `GetWindowRect` 失败（返回零矩形 → `union_rect` 取 min/max 会被零矩形污染：**若目标分区全为负坐标**… 见下）。
  - **补充判断**：`window_rect` 失败返回 `RECT::default()`（全 0）。调用点：`adjust_rect_for_window`（`win` 用于算 margin 与不可缩放尺寸）、`new_window::move_to_monitor`、`commands_rotate::map_rect` 前有 `rect.right <= rect.left` 过滤（`commands_rotate.rs:145-148`，已挡）。`adjust_rect_for_window` 的 `frame.left - win.left` 在 `win` 全 0 时会得到错误的 margin（`frame` 为真实值）。影响面：极小（`GetWindowRect` 对有效 HWND 几乎不失败）。**登记为遗留 ROB-02**（`window_rect` 失败时返回 `None` 更严谨，需改 5 处调用签名，超出本轮预算）。

### 2.4 关键路径③：覆盖层绘制（`overlay*` / `layout_label*`）

- `WM_PAINT` 路径：`BeginPaint` → `CreateSolidBrush` → `FillRect` → `DeleteObject` → `EndPaint`（`layout_label_paint::paint` 完整配对）；`overlay_render::paint_zones` 每 zone 两次画刷 + `SelectObject(font)` 后 `DeleteObject`，`SelectObject(old)` 还原。
- `overlay_preview` 的 `SelectObject(outer)`→`SelectObject(inner)`→`SelectObject(old)` + `DeleteObject(outer/inner)` 顺序正确（inner 替换后在 DC 外删除）。
- 观察项：`CreateSolidBrush` 未判 `NULL`（OVL-02，遗留）；`layout_label_paint::measure` 的 `GetDC` 未判 `NULL`（OVL-05，遗留）；`platform::font` 直接返回 `CreateFontIndirectW`（可能 `NULL`），`SelectObject(hdc, NULL)` 失败但无崩溃，`DeleteObject(NULL)` 无害（已核对 `src/platform/windows.rs:141-153`）。
- 生命周期：显示器失效的覆盖层窗口不清理（OVL-01，本轮修）；`overlay::window_for` 在 `CreateWindowExW` 失败时返回 `None`（不写注册表）——已核对。

### 2.5 关键路径④：编辑器写回（`editor*` / `layout_*` / `fzcore/editor.rs`）

- 校验齐备：`save_edit_in`（name 非空、spacing 范围、目标存在、grid `info` 为对象）、`save_canvas_in`（`ref_w/ref_h > 0`、`zones` 非空、`w/h > 0`、`type` 必须 `canvas`）、`add_layout_from_in`（`custom-layouts` 非数组直接报错、缺失时按 `init_missing` 建根）、`delete_layout_in`（uuid 非空、找不到报错）。
- 写盘全部经 `store::write_verified`（`editor_data_ops::write_json`）。
- 观察项：两步写无回滚（EDT-03，遗留）、四文件链部分失败（EDT-04，遗留）、`save_parameters` 无备份（EDT-02，遗留）、`toggle` 失败只 `eprintln!`（PROC-02，遗留）。
- `editor_commands_save::read_text`：`GetWindowTextLengthW` + 缓冲 + `from_utf16_lossy(&buf[..copied.max(0) as usize])` —— `GetWindowTextW` 最多写 `len` 个字符，切片不越界（已核对）。

### 2.6 watch 热加载失败恢复矩阵

| 场景 | 上游 | 本地 | 结论 |
| --- | --- | --- | --- |
| `settings.json` 半截/非法 | `LoadSettings` 抛 `hresult_error` → 弹窗 + 回退默认 | `try_load_from` → `None` → 保留旧值（CFG-04） | 本地更稳 |
| `applied-layouts.json` 非法 | 解析失败当轮数据异常 | `try_load_applied` → `None` → 保留旧值；`state::reload_applied` 各自独立 `Option` 更新 | 本地更稳 |
| `layout-hotkeys.json` 非法 | 同上 | `try_load_layout_hotkeys` → `None` → 保留旧值（注意：编辑器/CLI 展示用的宽容版 `layout_hotkeys::load_in` 会返回空，但不影响本体状态） | 本地更稳 |
| `default-layouts.json` 非法 | 索引级（§1.10） | 缓存空默认直到下次 `invalidate()`（CFG-02，本轮修） | 修复后自愈 |
| 文件写完整后 | 需再次写触发 | watcher 指纹（len + FNV-1a）变化即再次 `poll` | 一致 |

### 2.7 角色进程启动失败矩阵

| 场景 | 本地行为 | 结论 |
| --- | --- | --- |
| 托盘拉起本体失败（`ShellExecuteW` 返回 `<= 32`） | `balloon(tray_start_failed...)` 提示 | 可接受（`tray_actions::start_fz`） |
| 托盘拉起编辑器失败 | 气球提示 | 可接受（`tray_actions::open_editor`） |
| 本体热键拉起编辑器失败 | 仅 `eprintln!`（PROC-02，遗留） | 待改进 |
| 本体 `save_parameters` 失败 | `eprintln!` 后 return，不启动编辑器 | 可接受（不启动比启动错参好） |
| `watch_parent` 的 `OpenProcess` 失败 | 线程静默结束（PROC-03，遗留） | 风险低 |
| `CreateMutexW`/`RegisterClassW`/`CreateWindowExW` 失败 | 分别返回 1/1/1（`app::run` 已核对） | 可接受（CLI 侧以输出与退出码可诊断） |
| `GetMessageW` 返回 `-1` | 记日志后 `break`，正常收尾清钩子并返回 0 | 可接受 |

---

## 3. 配置项核对：44 键 / 27 布尔

**口径**：`SETTINGS_KEYS: [&str; 44]`（`src/settings_keys.rs:7-52`）；本地布尔 27 项 = 上游 `Settings.h` 26 个 `bool` 字段中**有效 25 项**（`zoneSetChange_flashZones` 在 `Settings.cpp` 无 `SetBoolFlag`，为上游死字段）+ `enable_warnings_elevated_apps`（上游在 `NotificationUtil.cpp` / `general_settings.cpp`，不在 FancyZonesLib）+ `fancyzones_allowPopupWindowSnap`（上游 `WindowDrag.cpp:24` 引用的未落地字段，本地扩展）。**上游 25 个有效布尔键全部在本地 44 键内，无缺失**。

### 3.1 布尔键（27）

| 键名 | 上游字段 / 证据 | 上游默认 | 本地默认 | 本地消费点 | 结论 |
| --- | --- | --- | --- | --- | --- |
| `fancyzones_shiftDrag` | `Settings.h:39` | true | true | `drag_snap::snapping_state` | 一致 |
| `fancyzones_mouseSwitch` | `Settings.h:40` | false | false | `drag_mouse::toggle_mouse_state` | 一致 |
| `fancyzones_mouseMiddleClickSpanningMultipleZones` | `Settings.h:41` | false | false | `drag_mouse` / `drag.rs:103-106` | 一致 |
| `fancyzones_mouseWheelLayoutSwitch` | `Settings.h:42` | false | false | `drag_mouse` / `drag_wheel` | 一致 |
| `fancyzones_displayOrWorkAreaChange_moveWindows` | `Settings.h:43` | true | true | `app_runtime`（`WM_DISPLAYCHANGE` → `reapply_snapped`） | 一致 |
| `fancyzones_zoneSetChange_moveWindows` | `Settings.h:45` | false | false | `app_runtime::poll_watcher` → `reapply_snapped(ZoneSetChanged)` | 一致 |
| `fancyzones_overrideSnapHotkeys` | `Settings.h:46` | false | false | `keyboard_match::is_snap_chord` / `on_key_message` | 一致 |
| `fancyzones_moveWindowAcrossMonitors` | `Settings.h:47` | false | false | `commands_keyboard::snap_by_position` | 一致 |
| `fancyzones_moveWindowsBasedOnPosition` | `Settings.h:48` | false | false | `keyboard_match::is_snap_chord` / `commands_keyboard` | 一致 |
| `fancyzones_appLastZone_moveWindows` | `Settings.h:49` | false | false | `new_window`（`snap_to_app_history`） | 一致 |
| `fancyzones_openWindowOnActiveMonitor` | `Settings.h:50` | false | false | `new_window` | 一致 |
| `fancyzones_restoreSize` | `Settings.h:51` | false | false | `drag_snap::flags` → `restore_window_size` | 一致 |
| `fancyzones_quickLayoutSwitch` | `Settings.h:52` | true | true | `keyboard_match::is_quick_layout` → `apply_layout_hotkey` | 一致 |
| `fancyzones_flashZonesOnQuickSwitch` | `Settings.h:53` | true | true | `flash`（`TIMER_FLASH`） | 一致 |
| `use_cursorpos_editor_startupscreen` | `Settings.h:54` | true | true | `editor::save_parameters`（见 EDT-01 偏差） | 键一致，行为有 S3 偏差 |
| `fancyzones_show_on_all_monitors` | `Settings.h:55` | false | false | `drag_snap::show_overlays_data` | 一致 |
| `fancyzones_span_zones_across_monitors` | `Settings.h:56` | false | false | `viewport` | 一致 |
| `fancyzones_makeDraggedWindowTransparent` | `Settings.h:57` | true | true | `drag_snap::enter_snapping` → `set_drag_transparency` | 一致 |
| `fancyzones_systemTheme` | `Settings.h:58` | true | true | `overlay_render::zone_style` | 一致 |
| `fancyzones_showZoneNumber` | `Settings.h:59` | true | true | `overlay_render` | 一致 |
| `fancyzones_allowChildWindowSnap` | `Settings.h:60` | false | false | `window_info::is_processable` | 一致 |
| `fancyzones_disableRoundCornersOnSnap` | `Settings.h:61`、`Settings.cpp:38` | false | false | `window_corner::apply`（见 WIN-01 偏差） | 键一致，行为有 S3 偏差 |
| `fancyzones_layoutNameLabelEnabled` | `Settings.h:67` | true | true | `layout_label` | 一致 |
| `fancyzones_windowSwitching` | `Settings.h:76` | true | true | `keyboard_match` → `cycle_windows` | 一致 |
| `fancyzones_monitorRotation` | `Settings.h:79` | false | false | `keyboard_match` → `rotation_preview` | 一致 |
| `enable_warnings_elevated_apps` | 上游 `common/notifications/NotificationUtil.cpp`、`runner/general_settings.cpp`（**不在 FancyZonesLib**） | true（上游默认） | true | `elevation::warn_once` + 托盘气泡 | 本地对齐到本仓库同一键名（例外①） |
| `fancyzones_allowPopupWindowSnap` | 上游 **无**该字段（`WindowDrag.cpp:24` 引用 `allowSnapPopupWindows`） | — | false | `window_info::is_processable` | 本地扩展（例外②）；上游无对应实现 |

### 3.2 整数键（6）

| 键名 | 上游处理 | 本地处理 | 结论 |
| --- | --- | --- | --- |
| `fancyzones_highlight_opacity` | 无校验（`Settings.cpp:181-186`） | `.clamp(0,100)`（`settings_load.rs:132-134`） | **CFG-01（本轮改）** |
| `fancyzones_layoutNameLabelPlacement` | 越界忽略（`Settings.cpp:193-205`） | `.clamp(0,6)`（`settings_load.rs:143-148`） | **CFG-01（本轮改）** |
| `fancyzones_overlappingZonesAlgorithm` | 越界忽略（`Settings.cpp:323-333`） | `.clamp(0,3)`（`settings_load.rs:70-74`） | **CFG-01（本轮改）** |
| `fancyzones_layoutNameLabelFontSize` | `clamp(8,128)`（`Settings.cpp:226-231`） | `.clamp(8,128)` | 一致 |
| `fancyzones_layoutNameLabelPadding` | `clamp(0,64)`（`Settings.cpp:235-241`） | `.clamp(0,64)` | 一致 |
| `fancyzones_layoutNameLabelDuration` | `clamp(300,10000)`（`Settings.cpp:246-251`） | `.clamp(300,10_000)` | 一致 |

### 3.3 颜色键（6）

`fancyzones_zoneColor #AACDFF`、`fancyzones_zoneBorderColor #FFFFFF`、`fancyzones_zoneHighlightColor #008CFF`、`fancyzones_zoneNumberColor #000000`、`fancyzones_layoutNameLabelTextColor #FFFFFF`、`fancyzones_layoutNameLabelBackgroundColor #262626` —— 默认值与上游 `Settings.h:62-72` 逐项一致；本地解析 `parse_color` 非法值回退默认（`src/fzcore/settings.rs:6-16`），上游不做校验（存字符串、绘制时解析）。

### 3.4 热键键（4）

| 键名 | 上游默认（`Settings.h:74-83`） | 本地默认（`settings.rs:106-124`） | 结论 |
| --- | --- | --- | --- |
| `fancyzones_editor_hotkey` | win+shift+`VK_OEM_3`(0xC0) | win+shift+0xC0 | 一致 |
| `fancyzones_nextTab_hotkey` | win+`VK_NEXT`(0x22) | win+0x22 | 一致 |
| `fancyzones_prevTab_hotkey` | win+`VK_PRIOR`(0x21) | win+0x21 | 一致 |
| `fancyzones_monitorRotation_hotkey` | alt+`'X'`(0x58) | alt+0x58 | 一致 |

本地额外语义：`hotkey_or`（`code == 0` 回落默认）、`store_read::get_hotkey` 缺字段按 0 补齐。

### 3.5 字符串键（1）

`fancyzones_excluded_apps`：上游 `Settings.h:84`（`excludedApps` 多行文本）默认空串；本地默认空 `Vec`，按 `\r`/`\n` 分割、trim、小写化（`settings_load` / `settings_excluded.rs`）。一致。

**计数自检**：27 + 6 + 6 + 4 + 1 = **44** ✓

---

## 4. 依赖版本对照

| 上游（`packages.config` / `FancyZonesLib.vcxproj`） | 版本 | 本地（`Cargo.toml` / `Cargo.lock`） | 版本 | 结论 |
| --- | --- | --- | --- | --- |
| `Microsoft.Windows.CppWinRT` | 2.0.250303.1 | — | — | 不适用（DEP-01）：WinRT 投影生成器，本地不使用 COM/WinRT 投影 |
| `Microsoft.Windows.ImplementationLibrary`（WIL） | 1.0.260126.7 | — | — | 不适用（DEP-01）：C++ 智能句柄/宏库，语义由 `windows` crate + 手工 `CloseHandle` 配对承担 |
| Win32 SDK（`Windows.h` / `dwmapi.lib` / `gdi32.lib` / `shell32.lib` 等） | 系统 SDK | `windows` | 0.62.2 | 已核对（DEP-02）：Win32 绑定替代，API 逐一映射 |
| `JsonHelpers.cpp`（自研 JSON） | 767 行源码 | `serde_json` | 1.0.157（`preserve_order` → `indexmap`/`equivalent`/`hashbrown`/`foldhash`；另含 `itoa`/`memchr`/`zmij`/`serde`/`serde_core`/`serde_derive`/`proc-macro2`/`quote`/`syn`/`unicode-ident`） | 已核对（DEP-03） |
| TraceLogging（`trace.cpp/h`） | 源内 | — | — | 不适用（DEP-04）：本地 `app_log` |
| — | — | `windows-core` 0.62.2、`windows-collections` 0.3.2、`windows-future` 0.3.2、`windows-implement` 0.60.2、`windows-interface` 0.59.3、`windows-link` 0.2.1、`windows-numerics` 0.3.1、`windows-result` 0.4.1、`windows-strings` 0.5.1、`windows-threading` 0.2.1 | 同版本 | `windows 0.62.2` 的传递依赖，无额外风险 |
| 构建期：MSVC `/O2` | — | `[profile.release] panic="abort"`、`opt-level="z"`、`lto=true` | — | DEP-05（遗留，体积优先） |

**约束**：本轮及后续**不新增任何 crate**（本机 registry 缓存只有 `windows 0.62` 与 `serde_json`，`cargo` 一律 `--offline --locked`）。

---

## 5. 系统设计（本轮修复）

### 5.1 实现方式与技术选型

- **不改技术栈**：继续纯 Rust + 原生 Win32（`windows 0.62.2`），不引入任何 GUI/动画框架。
- **本轮为"缺陷修复型改动"**：不新增模块、不新增公开 crate 接口，只在既有模块内补齐「属性保存/还原」「放置语义分离」「入口过滤」「生命周期清理」「配置越界语义」五类兜底，并保持既有单测（`window_move_tests.rs`、`window_corner.rs` 内联测试）不失效。
- **架构模式**：沿用现状——`window.rs` 作为窗口能力的门面（`snap_to_zones` / `move_window_to` / `set_drag_transparency` / `forget_window` 重导出），子模块 `window_move.rs`（几何/放置）、`window_state.rs`（状态表）、`window_corner.rs`（DWM 圆角偏好）分层；`drag.rs` 编排拖拽会话，`drag_snap.rs` 承载纯判定与覆盖层数据；`overlay.rs` 维护每显示器的覆盖层窗口注册表。
- **拆分硬约束**：单源文件 ≤200 行。本清单内最紧的三个文件：`drag.rs`（199）、`settings_load.rs`（192）、`overlay.rs`（183）。对应做法：`drag.rs` **净减少**（过滤逻辑下沉到 `drag_snap::can_start`，见 §7 T02）；`settings_load.rs` 用「替换式改写」不增行；`overlay.rs` 的 `prune` 控制在 ~15 行内（放不下时把判活谓词放到 `app_runtime.rs` 调用点，或把 `prune` 的循环体拆到 `overlay_render.rs` 的相邻位置，**不得新增源文件**——10 文件预算已满）。
- **可测试性**：所有新增逻辑尽量抽成**不触碰 Win32 的纯函数**（`plan_placement`、`in_range_or`、`cursor_is_size` 的判定表、`prune` 的判活谓词），由同文件 `#[cfg(test)] mod tests` 覆盖（`smoke` 级 HWND 调用继续由现有 `window_move_tests.rs` 承担，**不改该测试文件**）。

### 5.2 文件清单（本轮改动，共 10 个源文件）

| 路径 | 角色 | 改动要点 |
| --- | --- | --- |
| `src/fzcore/window_move.rs` | 窗口放置 | 新增 `move_window_to_zone`（吸附语义：不重新最大化）+ 纯函数 `plan_placement`；`snap_to_zones` 改调新入口（DRG-01） |
| `src/fzcore/window_state.rs` | 窗口状态表 | 透明化保存 `LayeredSaved { exstyle, cr_key, alpha, dw_flags, has_attrs }` 并可还原；检查 `SetWindowLongPtrW`/`SetLayeredWindowAttributes` 返回值并记录（DRG-02、DRG-03）；`forget_window` 联动 `window_corner::forget`（WIN-01） |
| `src/fzcore/window_corner.rs` | DWM 圆角偏好 | `apply(true)` 保存原值 + 设 `DONOTROUND`；`apply(false)` 有保存值则还原否则不动；新增 `restore`/`forget`（WIN-01） |
| `src/fzcore/drag.rs` | 拖拽编排 | 入口过滤改为 `drag_snap::can_start`（DRG-04）；两个"未吸附/离开分区"分支补 `window_corner::restore`（WIN-01） |
| `src/fzcore/drag_snap.rs` | 拖拽判定 | 新增 `can_start(hwnd, &settings)`（合并 overlay/processable/elevation/尺寸光标）与 `cursor_is_size()`（DRG-04） |
| `src/fzcore/overlay.rs` | 覆盖层注册表 | 新增 `prune()`：清理失效显示器/失效句柄的覆盖层窗口与注册表条目（OVL-01） |
| `src/fzcore/app_runtime.rs` | 主消息循环 | `WM_DISPLAYCHANGE` 分支追加 `overlay::prune()`（OVL-01） |
| `src/fzcore/settings_load.rs` | 设置解析 | 新增 `in_range_or`；`placement` / `algorithm` 越界取默认，`opacity` 越界取默认（CFG-01） |
| `src/fzcore/default_layouts.rs` | 默认布局缓存 | 解析失败不写缓存（可重试）（CFG-02） |
| `src/fzcore/watch_event.rs` | 目录事件源 | 线程退出前 `FindCloseChangeNotification`（CFG-03） |

### 5.3 数据结构与接口

```mermaid
classDiagram
    class WindowFacade["window.rs (门面/重导出)"] {
        +snap_to_zones(hwnd, zones, ids) Option~RECT~
        +move_window_to(hwnd, target)
        +set_drag_transparency(hwnd, enable)
        +forget_window(hwnd_raw)
        +restore_window_size(hwnd)
    }
    class WindowMove["window_move.rs"] {
        +window_rect(hwnd) RECT
        +adjust_rect_for_window(hwnd, target) RECT
        +move_window_to(hwnd, target)
        +move_window_to_zone(hwnd, target)
        +plan_placement(show_cmd, visible, snap) PlacementPlan
        +snap_to_zones(hwnd, zones, ids) Option~RECT~
        +union_rect(zones, ids) Option~RECT~
    }
    class PlacementPlan {
        <<struct>>
        +use_placement: bool
        +de_maximize: bool
        +re_maximize: bool
        +hide: bool
    }
    class WindowState["window_state.rs"] {
        +save_window_size(hwnd)
        +has_saved_size(hwnd) bool
        +restore_window_size(hwnd)
        +restore_window_rect(hwnd)
        +set_drag_transparency(hwnd, enable)
        +forget_window(hwnd_raw)
        -layered() Mutex~HashMap~
    }
    class LayeredSaved {
        <<struct>>
        +exstyle: isize
        +cr_key: u32
        +alpha: u8
        +dw_flags: u32
        +has_attrs: bool
    }
    class WindowCorner["window_corner.rs"] {
        +apply(hwnd, disable: bool)
        +restore(hwnd)
        +forget(hwnd_raw: isize)
        -saved() Mutex~HashMap~
    }
    class Drag["drag.rs (拖拽编排)"] {
        +on_movesize_start(hwnd_raw)
        +on_movesize_end(hwnd_raw)
        +on_destroy(hwnd_raw)
        +is_active() bool
        +reset()
    }
    class DragSnap["drag_snap.rs"] {
        +can_start(hwnd, settings) bool
        +cursor_is_size() bool
        +blocked_by_elevation(hwnd) bool
        +snapping_state(shift_drag, shift, secondary) bool
        +enter_snapping(session, hwnd, monitor)
        +zones_for(monitor) (Vec~PixelZone~, i32)
    }
    class DragSession {
        <<struct in drag.rs>>
        +hwnd: isize
        +settings: Settings
        +monitor: isize
        +zones: Vec~PixelZone~
        +snapping: bool
        +highlighted: Vec~usize~
        +had_saved: bool
        +initial_highlight: Vec~usize~
    }
    class Overlay["overlay.rs"] {
        +show_for(monitor, zones, highlighted, settings)
        +hide_for(monitor)
        +hide_all()
        +prune()
        +destroy_all()
    }
    class SettingsLoad["settings_load.rs"] {
        +try_load_from() Option~Settings~
        +in_range_or(value, min, max, fallback) i32
    }
    class DefaultLayouts["default_layouts.rs"] {
        +load() Vec~DefaultLayout~
        +invalidate()
        -cache() Mutex
    }
    class WatchEvent["watch_event.rs"] {
        +start_events(host)
        -thread_loop(handle, host)
    }

    WindowFacade ..> WindowMove
    WindowFacade ..> WindowState
    WindowMove ..> PlacementPlan
    WindowState ..> LayeredSaved
    WindowState ..> WindowCorner : forget_window 联动
    Drag ..> DragSnap : can_start / enter_snapping
    Drag ..> DragSession
    Drag ..> Overlay : show_for / hide_all
    Drag ..> WindowCorner : apply / restore
    DragSnap ..> WindowState : set_drag_transparency
    Overlay ..> Monitor["monitor.rs"]
    SettingsLoad ..> Store["store.rs"]
    DefaultLayouts ..> JsonUtil["json_util::read_array_checked"]
```

**接口契约（新增/变更，供工程师直接实现）**

1. `window_move::plan_placement(show_cmd: u32, visible: bool, snap: bool) -> PlacementPlan`
   - `snap == true`（吸附语义，对应上游 `snapZone = true`）：`de_maximize = (show_cmd == SW_SHOWMAXIMIZED)`、`re_maximize = false`、`use_placement = true`、`hide = !visible`。
   - `snap == false`（迁移语义）：`de_maximize = (show_cmd == SW_SHOWMAXIMIZED)`、`re_maximize = (show_cmd == SW_SHOWMAXIMIZED) && visible`、其余同上。
2. `window_move::move_window_to_zone(hwnd, target)`：使用 `snap = true` 的 `plan_placement`；`move_window_to(hwnd, target)`：使用 `snap = false`（保持现状语义）。
3. `window_state::set_drag_transparency(hwnd, enable)`
   - `enable == true`：map 已有该 hwnd → 直接返回；否则 `exstyle = GetWindowLongPtrW(GWL_EXSTYLE)`；调用 `GetLayeredWindowAttributes` 取 `(cr_key, alpha, dw_flags)`（失败 → `has_attrs = false` 并 `log`）；**先**把条目写入 map（`has_attrs` 决定还原内容，保证既有单测对假 HWND 仍能查到条目）；再 `SetWindowLongPtrW(exstyle | WS_EX_LAYERED)`（失败 `log`）与 `SetLayeredWindowAttributes(hwnd, 0, 128, LWA_ALPHA)`（失败 `log` 并仅跳过）。
   - `enable == false`：取走条目；`has_attrs` 为真时先 `SetLayeredWindowAttributes(hwnd, cr_key, alpha, dw_flags)`（失败 `log`）；`SetWindowLongPtrW(GWL_EXSTYLE, exstyle)`（失败 `log`）。
4. `window_corner::{apply, restore, forget}`（`apply(hwnd, true)` 幂等保存；`apply(hwnd, false)` 等价 `restore`）。
5. `drag_snap::can_start(hwnd, settings) -> bool` = `!window::is_overlay(hwnd) && window::is_processable(hwnd, settings) && !blocked_by_elevation(hwnd) && !cursor_is_size()`。
6. `overlay::prune()`：遍历注册表条目，条件 `!IsWindow(hwnd) || !monitor::all().iter().any(|m| m.handle == monitor_handle)` → `DestroyWindow` + 移除注册表/载荷条目；返回清理个数（可仅记日志）。

### 5.4 调用流程

**流程 A：键盘吸附（DRG-01 修复后）**

```mermaid
sequenceDiagram
    participant Hook as keyboard.rs (WH_KEYBOARD_LL)
    participant Loop as app_runtime.rs (消息循环)
    participant KB as commands_keyboard.rs
    participant CMD as commands.rs
    participant WM as window_move.rs
    participant WS as window_state.rs
    participant WC as window_corner.rs
    participant PROP as window_props.rs
    participant HIST as app_history.rs

    Hook->>Loop: PostMessage(WM_APP_KB_KEY, vk)
    Loop->>KB: on_key_message(vk, mods)
    KB->>KB: is_snap_chord() 命中 → snap_by_keyboard(vk)
    KB->>KB: GetForegroundWindow → is_processable → viewport::for_window
    KB->>CMD: snap_to_zones(hwnd, monitor, zones, &[id])
    CMD->>WS: save_window_size(hwnd)
    CMD->>WM: snap_to_zones(hwnd, zones, ids)
    WM->>WM: union_rect → adjust_rect_for_window
    WM->>WM: plan_placement(show_cmd, visible, snap=true)
    WM->>WM: move_window_to_zone(hwnd, adjusted)  // 不重新最大化
    CMD->>WC: apply(hwnd, settings.disable_round_corners)
    Note over WC: true→保存原偏好+DONOTROUND；false→有保存值才还原
    CMD->>PROP: assign(hwnd, monitor, ids)
    CMD->>HIST: remember_for(hwnd, monitor, ids)
```

**流程 B：拖拽结束（DRG-02/03/04 + WIN-01 修复后）**

```mermaid
sequenceDiagram
    participant Ev as WinEvent 回调
    participant Drag as drag.rs
    participant Snap as drag_snap.rs
    participant WS as window_state.rs
    participant WC as window_corner.rs
    participant OV as overlay.rs

    Ev->>Drag: on_movesize_start(hwnd)
    Drag->>Snap: can_start(hwnd, &settings)
    Snap-->>Drag: overlay?/processable?/elevation?/尺寸光标? 任一真 → false
    Drag->>Drag: 建 DragSession（zones/settings 快照）
    Drag->>Snap: enter_snapping() → set_drag_transparency(true)
    Snap->>WS: 保存 exstyle+crKey+alpha+dwFlags → 设 LAYERED/alpha=128（失败记日志）
    Snap->>OV: show_overlays_data()
    Ev->>Drag: on_movesize_end(hwnd)
    alt 命中分区且非最大化
        Drag->>WS: save_window_size(hwnd)
        Drag->>Drag: snap_to_zones → move_window_to_zone
        Drag->>WC: apply(hwnd, disable_round_corners)
    else 落在分区外
        Drag->>WC: restore(hwnd)
        Drag->>WS: restore_window_size(hwnd)（restoreSize && had_saved）
    end
    Drag->>WS: set_drag_transparency(false) → 还原 crKey/alpha/dwFlags + exstyle
    Drag->>OV: hide_all()
```

**流程 C：配置热加载与显示器变更**

```mermaid
sequenceDiagram
    participant Th as watch_event.rs 线程
    participant Loop as app_runtime.rs
    participant W as watch.rs Watcher
    participant S as state.rs
    participant DL as default_layouts.rs
    participant OV as overlay.rs

    Th->>Loop: PostMessage(WM_APP_CONFIG_CHANGED)
    Loop->>W: poll()（指纹变化才为真）
    W->>S: reload_settings()（try_load_from None → 保留旧值）
    W->>S: reload_applied() → default_layouts::invalidate()
    S->>DL: load() 解析失败 → 不写缓存（修复后）
    Loop->>Loop: WM_DISPLAYCHANGE
    Loop->>Loop: monitor::invalidate_cache() / drag::reset()
    Loop->>OV: prune()  // 清理失效显示器覆盖层
    Loop->>S: reapply_snapped(DisplayChanged)
```

### 5.5 不明确项与假设

1. **`PROC-01`（托盘起编辑器不写参数，S2）是否必须本轮修**：修复需要新增跨角色消息协议（`tray_actions.rs` → 本体窗口），且 `src/tray_wnd.rs` 有并行会话未提交改动。本设计**假设**主理人接受本轮登记遗留 + 下轮实现；若要求本轮修，则需把预算从 T03 挪出 1 个文件并引入消息常量（会触及 `app_runtime.rs` 的 `WM_APP` 号段）。请主理人拍板。
2. **`fancyzones_allowPopupWindowSnap` 是否保留**：上游无此设置（`WindowDrag.cpp:24` 引用了未定义字段），本地作为 44 键之一已进 `docs/settings-reference.md`。**假设**保留（用户可见、已有文档），不改。
3. **`default_layouts.json` 的上游失败语义**：`FancyZonesData/DefaultLayouts.cpp` 仅索引级核对（§1.10），故 `CFG-02` 按"本地自洽 + 可自愈"设目标，不声称与上游逐行一致。
4. **`Monitor.serial`**：上游 WMI 取序列号的具体失败/缓存策略未逐行核对（`MonitorUtils.cpp` 索引级）；本地按"空串 + 不影响匹配"处理（`MON-01` 遗留）。
5. **`DRG-01` 的边界**：`commands_rotate.rs`（跨屏旋转）与 `new_window.rs::move_to_monitor` 继续使用"保留最大化"语义（对齐上游 `snapZone=false`）；`restore_window_size` 仍走旧语义（记录的 `WIN-06`）。若主理人认为"还原尺寸应解除最大化"，则需额外修改 `window_state.rs:37/56` 两处调用（同文件内，不增加文件数）。

---

## 6. 所需外部包

本轮**不新增任何依赖**（零包变更）。当前基线：

```
- windows@0.62.2: Win32 API 绑定（GDI / DWM / Input / Controls / SystemServices 等）
- serde_json@1.0.157: 配置文件解析（开 preserve_order，保留未知键顺序）
```

> 约束：`cargo` 一律 `--offline --locked`；本机 registry 缓存仅有上述两 crate，禁止为"对齐上游"新增包（见 DEP-01）。

---

## 7. 任务列表（按依赖排序，共 3 个任务 / 10 个源文件）

> **任务数 3（≤5）**；每任务 ≥3 个文件；**不新增源文件**（测试用文件内 `#[cfg(test)] mod tests`，不修改 `window_move_tests.rs`）。
> 说明：本项目为既有仓库维护，无"项目基础设施"新建任务；**T01** 承担基础性语义修正（`window_corner` 新 API 被 T02 依赖）。

### T01 窗口放置语义与外观还原（S2 主体）

- **源文件**：`src/fzcore/window_move.rs`、`src/fzcore/window_state.rs`、`src/fzcore/window_corner.rs`
- **依赖**：无
- **优先级**：P0
- **条目**：DRG-01、DRG-02、DRG-03、WIN-01（API 部分）
- **要做的事**
  1. `window_move.rs`：新增 `PlacementPlan` + `plan_placement(show_cmd, visible, snap)`（纯函数）与 `move_window_to_zone`；`snap_to_zones` 改调 `move_window_to_zone`；`move_window_to` 保持现语义（`snap = false`）。**不得改 `commands_rotate.rs` / `new_window.rs` 调用点。** 在文件末尾加 `#[cfg(test)] mod tests`，断言 `plan_placement` 四种组合（最大化/普通 × 吸附/迁移）的 `de_maximize`/`re_maximize` 取值。
  2. `window_state.rs`：`LayeredSaved` 结构 + `layered()` 取代 `transparency_map()` 的 `isize` 值（**保留 `#[cfg(test)] pub(super) use` 兼容导出**，`window_move.rs:139` 的 `#[cfg(test)] use window_state::transparency_map;` 与 `window_move_tests.rs` 的 `map.contains_key(&raw)` 必须继续编译通过）；`enable` 分支按 §5.3 契约写入条目（先写 map 再调 API，保证假 HWND 测试通过）；`has_attrs` 为真才回写 layered 属性；所有 `Set*` 失败调用现有 `log(...)`/`app_log` 记录（**不新增 i18n 键**，日志中文直接用字面量，与同文件既有 `log` 用法一致）。`forget_window` 追加 `super::window_corner::forget(hwnd_raw)`。
  3. `window_corner.rs`：`apply(hwnd, disable)` 改为保存/还原语义 + 新增 `restore(hwnd)` / `forget(hwnd_raw)`；`DwmGetWindowAttribute`/`DwmSetWindowAttribute` 失败均静默（老系统不支持）；更新文件末尾内联单测（保留既有 `preference_follows_setting` 断言，追加"无保存值时 `apply(false)` 不改动"的判断用例——用 `saved()` map 长度断言即可）。
- **验收**：`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警；`cargo test --offline --locked` 全绿（基线 242 passed / 0 failed / 1 ignored）；三文件行数均 ≤200（估：`window_move.rs` ≈165、`window_state.rs` ≈135、`window_corner.rs` ≈85）。

### T02 拖拽入口过滤、覆盖层清理与圆角还原调用

- **源文件**：`src/fzcore/drag.rs`、`src/fzcore/drag_snap.rs`、`src/fzcore/overlay.rs`、`src/fzcore/app_runtime.rs`
- **依赖**：T01（使用 `window_corner::restore` 与 T01 定稿的 `window_state` 行为）
- **优先级**：P0
- **条目**：DRG-04、WIN-01（调用点）、OVL-01
- **要做的事**
  1. `drag_snap.rs`：新增 `can_start(hwnd, settings) -> bool`（`is_overlay` / `is_processable` / `blocked_by_elevation` / `cursor_is_size` 四项取反合并）与 `cursor_is_size()`（`GetCursorInfo` + `LoadCursor(Some(None), IDC_SIZENS/IDC_SIZEWE/IDC_SIZENESW/IDC_SIZENWSE)` 比较 `hCursor`；`GetCursorInfo` 失败返回 `false`）。合并后可把 `drag.rs` 的 4 行过滤替换为 1 行，实现**净减行**。加内联单测：`cursor_is_size` 无法单测时，抽 `fn is_size_cursor_handle(hcursor: isize, ids: [isize; 4]) -> bool` 纯函数并测。
  2. `drag.rs`：`on_movesize_start` 改调 `drag_snap::can_start`；`on_movesize_end` 两个"未吸附/离开分区"分支（`:158-170` 附近，`else if !maximized` 与 `else`）各补 `window_corner::restore(hwnd)`（**放在 `window_props::clear(hwnd)` 之后、`restore_window_size` 之前**，顺序对齐上游 `Unsnap`）。行数必须 ≤200（当前 199，净变化应为 −2 或更少）。
  3. `overlay.rs`：新增 `prune()`（判活：`IsWindow(hwnd)` 且 `monitor::all()` 仍含该显示器句柄；失效则 `DestroyWindow` + 移除 `REGISTRY`/`PAYLOADS` 条目；`prune` 控制在 ~15 行内，若该文件将超 200 行，把"逐项判活"的循环语句压缩为复用既有 `hide_all`/`destroy_all` 的取表方式，或把判活谓词 `fn still_alive(hwnd_raw, monitor_handle) -> bool` 内联成一行闭包；**不得新建文件**）。
  4. `app_runtime.rs`：`WM_DISPLAYCHANGE` 分支（`:139-146`）在 `monitor::invalidate_cache()` 之后追加 `overlay::prune();`（+1 行，总行数 178 → 179）。可加一行 `log("覆盖层清理")` 但需保证 ≤200。
- **验收**：同上门禁；`drag.rs` 行数复核 ≤200（`wc -l`）；手工冒烟：`app\rust-fancyzones.exe --core --probe` 仍 `PROBE PASS`（探针会写/读隔离配置）。

### T03 配置读取与热加载兜底

- **源文件**：`src/fzcore/settings_load.rs`、`src/fzcore/default_layouts.rs`、`src/fzcore/watch_event.rs`
- **依赖**：无（与 T01/T02 无文件重叠，可并行）
- **优先级**：P1
- **条目**：CFG-01、CFG-02、CFG-03
- **要做的事**
  1. `settings_load.rs`：新增 `fn in_range_or(value: i32, min: i32, max: i32, fallback: i32) -> i32`（越界返回 `fallback`）；`layout_name_label_placement`（`:143-148`）与 `overlapping_algorithm`（`:70-74`）改用 `in_range_or(v, 0, 6|3, 默认值)`；`highlight_opacity`（`:132-134`）改 `in_range_or(v, 0, 100, 默认值)`。**写法要替换式**（拆行以免行数增长，当前 192 行）：允许先定义局部 `let d = Settings::default();` 复用默认值，或把三处改写为等行数的链式调用。加内联单测：`in_range_or(101,0,100,50) == 50`、`in_range_or(-1,0,6,1) == 1`、`in_range_or(3,0,6,1) == 3`。
  2. `default_layouts.rs`：`load()`（`:79-100` 附近）在 `read_array_checked(...)` 返回 `None` 时**不写缓存**，直接返回空列表（`Vec::new()`/`Defaults::default()` 同型返回）；成功路径维持既有缓存写法。加内联单测：连续两次 `load()` 在"坏文件 → 好文件"下第二次能读到内容（用 `RUST_FANCYZONES_CONFIG_DIR` 指向 `.tmp/config-test` 的临时目录，测后清理；遵循 `AGENTS.md` 硬约束 12）。
  3. `watch_event.rs`：`loop` 之后调用 `let _ = FindCloseChangeNotification(handle);`（`handle` 已被移入闭包，注意在 `break` 后仍可用；若借用检查阻碍，改为 `loop { ... if err { break } }` 之后在闭包内 `unsafe { let _ = FindCloseChangeNotification(handle); }`）。保持 `FindNextChangeNotification` 失败分支与 `WaitForSingleObject` 非 0 分支都能走到关闭语句（可提取 `fn close(handle: HANDLE)`）。
- **验收**：同上门禁；三文件行数 ≤200（估：`settings_load.rs` ≈192 不变、`default_layouts.rs` ≈170、`watch_event.rs` ≈82）。

### 任务总览表

| ID | 名称 | 源文件 | 文件数 | 依赖 | 优先级 | 条目 |
| --- | --- | --- | --- | --- | --- | --- |
| T01 | 窗口放置语义与外观还原 | `window_move.rs`、`window_state.rs`、`window_corner.rs` | 3 | — | P0 | DRG-01/02/03、WIN-01 |
| T02 | 拖拽入口过滤、覆盖层清理与圆角还原调用 | `drag.rs`、`drag_snap.rs`、`overlay.rs`、`app_runtime.rs` | 4 | T01 | P0 | DRG-04、WIN-01（调用点）、OVL-01 |
| T03 | 配置读取与热加载兜底 | `settings_load.rs`、`default_layouts.rs`、`watch_event.rs` | 3 | — | P1 | CFG-01/02/03 |
| — | 合计 | — | **10** | — | — | 9 条修复 |

---

## 8. 共享知识（跨文件约定，工程师必读）

1. **写盘只走既有写盘层**：`settings.json` / `custom-layouts.json` / `default-layouts.json` / `layout-hotkeys.json` / `app-zone-history.json` / `applied-layouts.json` 一律经 `store::write_verified`（`.bak` → `.tmp` 回读 → `fs::copy` 覆盖 → 回读 → 失败还原），`applied-layouts.json` 另有 `applied::apply_layout` + `verify`。**禁止 `rename`**（不触发 FileWatcher）、禁止裸 `fs::write`。
2. **单文件 ≤200 行硬约束**（`code-split-200`）：现状最紧的几个文件是 `desktop.rs` 200、`settings_keys.rs` 200、`src/i18n/{en,ja,zh_cn,zh_tw}.rs` 各 200、`drag.rs` 199、`editor_ui_controls.rs` 199、`editor_preview.rs` 199、`settings_load.rs` 192、`overlay.rs` 183、`app_runtime.rs` 178。**本轮的 10 个文件里 `drag.rs`、`settings_load.rs`、`overlay.rs` 必须在改动后复核行数**，超限即拆到相邻既有文件（**不得新增第 11 个源文件**）。
3. **不新增依赖**：`cargo` 一律 `--offline --locked`；禁止 `cargo add`、禁止改 `Cargo.lock` 依赖集合（本轮只有版本号同步，见第 7 条）。
4. **i18n 四语言键集必须一致**：`src/i18n/{en,ja,zh_cn,zh_tw}.rs` 键集相同且**本轮不新增键**——新增日志用中文/英文非本地化字面量（与服务端日志同级），不要动 i18n 文件（四个文件都已 200 行满）。
5. **Windows-only 公开函数**：若新增 `pub fn` 且仅 Windows 编译，需加 `#[cfg_attr(not(windows), allow(dead_code))]`（与既有文件一致）。
6. **锁与错误处理**：全局锁一律 `lock().unwrap_or_else(|e| e.into_inner())`；非测试代码**禁止新增** `unwrap()`/`expect()`，一律 `Option`/`Result` + 记录并降级；Win32 句柄/对象创建后必须判 `NULL`/`HRESULT` 并配对释放（`CloseHandle`/`DeleteObject`/`ReleaseDC`/`FindCloseChangeNotification`）。
7. **版本与收尾**：本轮（文档）已把版本推到 `2.0.115`（`Cargo.toml`/`Cargo.lock`/`app.manifest`/`README.md`/`CHANGELOG.md`，由并行会话/主理人维护，**不要回退**）。工程师落码后按 `git-workflow` **最小版本号 +1 → `2.0.116`**，同步 `Cargo.toml`、`Cargo.lock`（`cargo update -p rust-fancyzones --offline` 或手改版本字段）、`app.manifest`、`README.md`、`README.en.md`、`CHANGELOG.md` 顶部小节；**只改被改动文件里出现的版本注释**，不做全仓刷写。
8. **门禁**：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（基线 242 passed / 0 failed / 1 ignored）；改产物后跑 `.\build.ps1 -NoRestart`。
9. **测试不得写真实配置**：`$env:RUST_FANCYZONES_CONFIG_DIR` 指向 `.tmp\config-test\` 的副本，测后清理；临时文件只放 `.tmp/`（用完即删），不得写到仓库根。
10. **并行会话保护**：`CHANGELOG.md`、`Cargo.lock`、`Cargo.toml`、`README.md`、`app.manifest`、`docs/STATE.md`、`docs/TASKS.md`、`docs/architecture.md`、`src/tray_wnd.rs` 有未提交改动，**不得覆盖或回退**；`.tmp/qa-*.txt` 可能是并行会话产物，不要清理。
11. **T-86 回归**：`elevation::warn_once`（`enable_warnings_elevated_apps` 开关 + 「不再提示」按钮）在最终门禁里需回归（`docs/TASKS.md` 已记录其交付为 242 passed）。

---

## 9. 任务依赖图

```mermaid
graph TD
    T01["T01 窗口放置语义与外观还原 (3 文件, P0)"] --> T02["T02 拖拽入口过滤·覆盖层清理·圆角还原 (4 文件, P0)"]
    T01 --> T03["T03 配置读取与热加载兜底 (3 文件, P1)"]
    T02 --> GATE["门禁: fmt + clippy -D warnings + test + build.ps1 -NoRestart"]
    T03 --> GATE
    GATE --> VER["版本 2.0.115 -> 2.0.116 + CHANGELOG"]
    VER --> DONE["回填 §10 改动索引 + 更新 docs/TASKS.md / docs/STATE.md"]
```

> `T03` 与 `T01`/`T02` 无文件重叠，可并行；为简化依赖图把 `T03` 画在 `T01` 之后（仅表示推荐顺序，非强依赖）。

---

## 10. 改进措施与代码改动索引（**工程师回填**）

> 规则：每完成一条，填「实际改动文件:行/函数」「测试名」「复核方式」。行号以提交时的 `wc -l`/`grep -n` 实证为准。

| ID | 处置（本轮/遗留） | 实际改动（文件:函数/行） | 新增/更新单测 | 复核（命令/输出摘要） | 状态 |
| --- | --- | --- | --- | --- | --- |
| DRG-01 | 本轮 / T01 | `src/fzcore/window_move.rs`：新增 `PlacementPlan`（`:59-66`）与纯函数 `plan_placement(show_cmd, visible, snap)`（`:68-79`）、`place_window`（`:80-129`）；`move_window_to`（`:131`）= 迁移语义，新增 `move_window_to_zone`（`:136`）= 吸附语义，`snap_to_zones`（`:158-165`）改调后者 → 最大化窗口吸附后解除最大化、不再重新最大化（`commands_rotate.rs` / `new_window.rs` 调用点未改） | `window_move::placement_tests::placement_plan_split_snap_and_migrate_semantics`（新增） | `cargo fmt --all -- --check` 通过；`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警；`cargo test --offline --locked` **250 passed / 0 failed / 1 ignored** | 已完成 |
| DRG-02 | 本轮 / T01 | `src/fzcore/window_state.rs`：新增 `LayeredSaved{exstyle, cr_key, alpha, dw_flags, has_attrs}`（`:66-73`）；`set_drag_transparency`（`:84-140`）进入时 `GetLayeredWindowAttributes` 保存原分层属性、退出时 `has_attrs` 为真才按快照 `SetLayeredWindowAttributes` 回写（原本已分层窗口不再丢 alpha）；`transparency_map` 值类型改 `LayeredSaved`（`:144`） | 既有 `window_move_tests::forget_window_clears_restore_and_transparency_entries` 照旧通过（`contains_key` 断言不变） | 同上（250 passed）；`wc -l src/fzcore/window_state.rs` = 159 | 已完成 |
| DRG-03 | 本轮 / T01 | `src/fzcore/window_state.rs`：新增 `write_exstyle`（`:75-81`，`SetLastError(NO_ERROR)` + 返回值 + `GetLastError` 判失败），`SetLayeredWindowAttributes` 判 `Result`，读取失败 / 设置失败 / 还原失败均走 `log(...)`（`:92-94`、`:117-119`、`:132-135`），不 panic | 无新增（既有假 HWND 测试现在走失败路径也不会 panic） | 同上 | 已完成 |
| WIN-01 | 本轮 / T01+T02 | `src/fzcore/window_corner.rs`：保存窗口原圆角偏好（`SAVED` map，`current` `:25-38` / `write` `:41-48`），`apply`（`:51-64`）改为 `disable=true` 首次保存原值后设 `DWMWCP_DONOTROUND`（幂等）、`false` 走还原，新增 `restore`（`:66-75`）与 `forget`（`:77-83`）；`src/fzcore/window_state.rs:149-159`（`forget_window`）联动 `window_corner::forget`；`src/fzcore/drag.rs:161`、`:171` 两个「未吸附 / 离开分区」分支在 `window_props::clear` 后补 `window_corner::restore`（还原依据：上游 `WindowDrag.cpp:133` 与 `WindowMouseSnap.cpp:134` 在拖拽结束时 `ResetRoundCornersPreference`，`LayoutAssignedWindows.cpp:20` 在取消吸附时 `DisableRoundCorners`；`WorkArea::Unsnap` 本身不含圆角处理） | `window_corner::tests::corner_preference_values_match_dwm_constants`、`restore_without_saved_value_leaves_window_untouched`（新增，替换原 `preference_follows_setting`） | 同上；`wc -l src/fzcore/window_corner.rs` = 116 | 已完成 |
| DRG-04 | 本轮 / T02 | `src/fzcore/drag_snap.rs`：新增 `can_start(hwnd, settings)`（`:70-75`，覆盖层 / 不可处理 / 提权 / 尺寸光标四项取反合并）与 `cursor_is_size()`（`:50-61`，`GetCursorInfo` + `LoadCursorW(IDC_SIZENS/IDC_SIZEWE/IDC_SIZENESW/IDC_SIZENWSE)` 比对 `hCursor`，读取失败按非尺寸光标，对齐 `IsCursorTypeIndicatingSizeEvent`），抽纯函数 `is_size_cursor_handle`（`:64-66`）；`src/fzcore/drag.rs:62-67` 入口过滤收敛为一行 `drag_snap::can_start` | `drag_snap::tests::size_cursor_matches_the_four_handles`（新增） | 同上；`wc -l src/fzcore/drag.rs` = 199 | 已完成 |
| OVL-01 | 本轮 / T02 | `src/fzcore/overlay.rs`：新增 `prune()`（`:180-196`）——`super::monitor::all()` 与 `IsWindow` 判活，失效项 `DestroyWindow` 并移出 `REGISTRY` / `PAYLOADS`；`src/fzcore/app_runtime.rs` 的 `WM_DISPLAYCHANGE` 分支在 `monitor::invalidate_cache()` + `drag::reset()` 后调用 `overlay::prune()`（`:144`）；为守住 200 行，`hide_for` / `hide_all` / `destroy_all` / `prune` 的单语句循环写成 `let _ = unsafe { ... };` 并把取表改成语句式锁（等价压缩，行为不变） | 无新增（`--probe` 覆盖层检查留给统一门禁） | 同上；`wc -l src/fzcore/overlay.rs` = 196、`src/fzcore/app_runtime.rs` = 180 | 已完成 |
| CFG-01 | 本轮 / T03 | `src/fzcore/settings_load.rs`：新增 `in_range_or(value, min, max, fallback)`（`:22-25`，`.then_some().unwrap_or()` 实现）；`overlapping_algorithm`（`:74-77` 读原值 + `:189-190` 归一）、`highlight_opacity`（`:136` + `:191`）、`layout_name_label_placement`（`:143-146` + `:192-194`）越界一律**回落默认值**（不再夹取到边界；placement / algorithm 对齐 `Settings.cpp:193-205` 与 `:323-333` 的「越界忽略」，opacity 上游 `Settings.cpp:181-186` 不校验、本地按 0–100 越界回落默认，属**有意收紧**） | `settings_tests::out_of_range_values_fall_back_to_default`（新增）；`reads_values_and_ignores_out_of_range_ints`（原 `reads_values_and_clamps`，opacity 150→50、algorithm 输入 -3→9 断言仍 0）；`reads_layout_name_label_style_keys`（placement 12→1） | 同上；`wc -l src/fzcore/settings_load.rs` = 200 | 已完成 |
| CFG-02 | 本轮 / T03 | `src/fzcore/default_layouts.rs`：`load()`（`:82-84`）拆为 `load()` + `load_with(read)`（`:86-97`）；读取返回 `None`（半截写入 / 坏 JSON）时直接返回空默认且**不写缓存**，成功路径维持既有缓存写法，下一次查询或配置重载可自动重试 | `default_layouts::tests::parse_failure_is_not_cached_so_next_query_retries`（新增：坏文件 → 好文件 → 命中缓存三段） | 同上；`wc -l src/fzcore/default_layouts.rs` = 192 | 已完成 |
| CFG-03 | 本轮 / T03 | `src/fzcore/watch_event.rs`：监视线程 `loop` 结束后 `let _ = FindCloseChangeNotification(handle);`（`:58`），两条 `break` 路径（`WaitForSingleObject` 非 0 / `FindNextChangeNotification` 失败）都会走到；补 `FindCloseChangeNotification` 导入（`:10`） | 无新增（句柄释放无法在单测覆盖） | 同上；`wc -l src/fzcore/watch_event.rs` = 81 | 已完成 |
| CFG-08 | 遗留 | — | — | 登记即可 | 已登记 |
| DRG-05 | 遗留 | — | — | 登记即可 | 已登记 |
| DRG-06 | 遗留 | — | — | 登记即可 | 已登记 |
| DRG-07 | 遗留 | — | — | 登记即可 | 已登记 |
| OVL-02 | 遗留 | — | — | 登记即可 | 已登记 |
| OVL-03 | 遗留 | — | — | 登记即可 | 已登记 |
| OVL-05 | 遗留 | — | — | 登记即可 | 已登记 |
| EDT-01 | 遗留 | — | — | 登记即可 | 已登记 |
| EDT-02 | 遗留 | — | — | 登记即可 | 已登记 |
| EDT-03 | 遗留 | — | — | 登记即可 | 已登记 |
| EDT-04 | 遗留 | — | — | 登记即可 | 已登记 |
| EDT-05 | 遗留 | — | — | 登记即可 | 已登记 |
| MON-01 | 遗留 | — | — | 登记即可 | 已登记 |
| MON-04 | 遗留 | — | — | 登记即可 | 已登记 |
| WIN-06 | 遗留 | — | — | 登记即可 | 已登记 |
| PROC-01 | 遗留（S2，待主理人拍板是否提前） | — | — | 需先定跨角色消息协议 | 已登记 |
| PROC-02 | 遗留 | — | — | 登记即可 | 已登记 |
| PROC-03 | 遗留 | — | — | 登记即可 | 已登记 |
| PROC-07 | 遗留 | — | — | 随 PROC-01 消除 | 已登记 |
| DEP-05 | 遗留 | — | — | 登记即可 | 已登记 |
| ROB-01 | 遗留（`app_history.rs:99/111` 两个 `expect` 改 `let Some`） | — | — | 本轮不改（裁决：保持遗留） | 遗留 |
| ROB-02 | 遗留（`window_move::window_rect` 失败返回 `None`，需改 5 处调用签名） | — | — | 本轮不改（裁决：保持遗留） | 遗留 |

**回填说明（工程师，v2.0.116）**：本地基线为 `2.0.115`，本节所填改动全部落在 `2.0.116`（代码提交 `cced9c4`，版本与文档随后同步）。9 条「本轮」项全部完成，只动 10 个既有源文件（`window_move.rs`、`window_state.rs`、`window_corner.rs`、`drag.rs`、`drag_snap.rs`、`overlay.rs`、`app_runtime.rs`、`settings_load.rs`、`default_layouts.rs`、`watch_event.rs`），未新增源文件 / crate / i18n 键；另更新 `src/fzcore/settings_tests.rs` 3 处断言（该测试原断言旧「夹取」口径，随 CFG-01 必须更新）并加 1 项单测。行数压缩说明：`settings_load.rs`（192→200）与 `window_move.rs`（147→200）经「读原值 + 末尾归一化」「文档行精简」等替换式改写到上限内；`overlay.rs`（183→196）以等价的 `let _ = unsafe { ... };` 与语句式锁压缩。遗留项（含 PROC-01、ROB-01/ROB-02）按裁决维持登记，本轮不扩大范围。

**交付自查清单（工程师填写）**

- [x] 10 个源文件的 `wc -l` 全部 ≤200：`window_move.rs 200`、`window_state.rs 159`、`window_corner.rs 116`、`drag.rs 199`、`drag_snap.rs 188`、`overlay.rs 196`、`app_runtime.rs 180`、`settings_load.rs 200`、`default_layouts.rs 192`、`watch_event.rs 81`（`src` 全域 288 个 `.rs` 最大 200）
- [x] `cargo fmt --all -- --check` 通过（无输出）
- [x] `cargo clippy --offline --locked --all-targets -- -D warnings` 零告警（`Finished dev profile`）
- [x] `cargo test --offline --locked` 全绿：**250 passed / 0 failed / 1 ignored**（HEAD 245 项，净增 5 项）
- [ ] `.\build.ps1 -NoRestart` 成功且 `app\rust-fancyzones.exe --core --probe` 输出 `PROBE PASS`（**未执行**：按分工留给统一门禁 / QA）
- [ ] T-86 回归（提权警告气球 + 「不再提示」）（**未执行**：留给统一门禁 / QA；本轮未改 `elevation` / `tray_warning` 相关代码）
- [x] 版本 `2.0.116` 五处同步（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md` / `CHANGELOG.md` 顶部小节）+ `docs/STATE.md` 第 100 轮 + `docs/TASKS.md` T-87 迁入已完成区
- [x] `.tmp/` 本轮临时文件已清理（fmt 探针目录已删），未触碰并行会话改动
- [x] 本表全部「本轮」条目已回填

---

### 附：方法说明（如何复核本台账）

- 上游证据复核：`grep -n "<函数名>" E:/Github/PowerToys/src/modules/FancyZones/FancyZonesLib/*.cpp` 后 `sed -n 'A,Bp'` 取行段。
- 本地证据复核：`grep -n "<函数名>" src/fzcore/*.rs` 后 `sed -n 'A,Bp'`。
- 44 键复核：`grep -n "SETTINGS_KEYS" -A48 src/settings_keys.rs` 与 `grep -n "SetBoolFlag\|get_int_value\|get_string_value" <上游> FancyZonesLib/Settings.cpp`。
- 计数复核：本文件 §1 每行 `| 分类 | 严重度 | 处置 |` 可用脚本统计（分类∈{功能性,安全性,性能,兼容性}；处置∈{修复,遗留,不适用,已核对}）。
