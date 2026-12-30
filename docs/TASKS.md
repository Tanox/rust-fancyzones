# 任务清单

唯一任务清单。只做这里面的项；新想法先落进本文件再执行。
状态区：**未完成 / 受阻**。受阻项必须写明缺什么、谁来解；历史条目见 `docs/tasks-done.md`。

## 未完成

### T-88 比对上游 FancyZones 设置 UI 改进本地界面（进行中）

- **需求**：用户提供三张上游 PowerToys FancyZones 设置 UI 截图（布局编辑器卡片式窗口；设置页「FancyZones 总开关 / 编辑器 / 区域行为 / 区域外观 / 布局名称指示器」；「窗口行为 / 布局 / 排除的应用」），要求比对上游设置 UI，改进本地设置面板与布局编辑器界面存在的问题。
- **预期产出**：上游 UI 差异分析与改进方案；本地原生 Win32 + GDI 自绘约束下的界面改进（信息架构、卡片/开关/预览样式、折叠分组、编辑器卡片网格与缩略图等，具体以方案为准）；四语言 `src/i18n/` 同步；纯逻辑单测与布局/命中测试；文档与版本同步；最终统一门禁。
- **硬约束**：单源码文件 ≤200 行；cargo 一律 `--offline --locked`，不新增 crate；不改上游源码；不覆盖并行会话未提交改动；临时文件仅 `.tmp/`。

### T-86 提权窗口警告开关与气泡「不再提示」按钮（✅ 已完成，2026-12-30，v2.0.114）

- **状态**：已完成（完整条目见下方「已完成」区顶部；本轮登记在未完成区并标记完成）。
- **摘要**：`settings.json` 支持 `enable_warnings_elevated_apps`（默认 true）；本体 `fzcore\elevation.rs::warn_once` 按该设置门控（关闭不弹不记）；托盘警告气泡提供「不再提示」按钮经 `store::Store` 持久化；设置面板「高级 → 其它」新增开关；四语言同步；新增 6 个纯逻辑单测。
- **验收**：`cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **242 passed / 0 failed / 1 ignored**；`src` 无超 200 行文件。

（受阻项见下。）

## 已完成

按时间倒序；本轮新完成条目放最上，历史归档见 `docs/tasks-done.md`。

- **T-87 与上游 PowerToys FancyZones 逐模块比对及稳定性/鲁棒性优化**（2026-12-30，v2.0.116）：以 `E:/Github/PowerToys/src/modules/FancyZones/FancyZonesLib` 为上游基准完成逐模块比对（拖拽吸附、键盘吸附、覆盖层、窗口属性与圆角、配置读写与热加载、编辑器语义、依赖与配置键），唯一台账 `docs\upstream-parity-audit.md`（728 行，登记 67 条：实质差异 29 = 本轮修复 9 + 遗留 20，另不适用 13、已核对无差异 25）。本轮落地 9 条「修复」项，只改 10 个既有源文件（不新增源文件 / 依赖 / i18n 键）：① `fzcore\window_move.rs` 新增 `PlacementPlan` + 纯函数 `plan_placement(show_cmd, visible, snap)`（`:59-79`）与 `place_window`（`:80-129`）、`move_window_to_zone`（`:136`），`snap_to_zones` 改走吸附语义（最大化窗口解除最大化后不重新最大化，对齐上游 `SizeWindowToRect` 的 `snapZone`），`move_window_to` 保留迁移语义（`commands_rotate` / `new_window` 调用点未动）；② `fzcore\window_state.rs` 拖拽透明化改存 `LayeredSaved{exstyle, cr_key, alpha, dw_flags, has_attrs}`（`:66-73`、`:84-140`），`SetWindowLongPtrW` 用 `SetLastError`+`GetLastError`、`SetLayeredWindowAttributes` 判 `Result`，失败只写日志不 panic，`forget_window`（`:149`）追加 `window_corner::forget`；③ `fzcore\window_corner.rs` 取消圆角前用 `DwmGetWindowAttribute` 保存原偏好，新增 `restore`（`:66`）/`forget`（`:77`），`apply(false)` 走还原而非写死 `DWMWCP_DEFAULT`；④ `fzcore\drag_snap.rs` 新增 `can_start`（`:70`）与 `cursor_is_size`（`:50`，`GetCursorInfo` + 四个 `IDC_SIZE*`，抽 `is_size_cursor_handle` `:64`）；⑤ `fzcore\drag.rs` 入口过滤收敛为 `can_start`（`:64`），两个「未吸附 / 离开分区」分支在 `window_props::clear` 后补 `window_corner::restore`（`:161`、`:171`，对齐上游 `WorkArea::Unsnap`）；⑥ `fzcore\overlay.rs` 新增 `prune()`（`:180`，`IsWindow` + `monitor::all()` 判活后销毁并移出注册表与绘制负载），`fzcore\app_runtime.rs` 的 `WM_DISPLAYCHANGE` 分支调用（`:144`）；⑦ `fzcore\settings_load.rs` 新增 `in_range_or`（`:22`），`overlapping_algorithm` / `layout_name_label_placement` / `highlight_opacity` 越界改为回落默认值而非夹取（`:188-194`，对齐上游 `Settings.cpp`）；⑧ `fzcore\default_layouts.rs` 解析失败不写缓存（拆 `load_with` `:86`）以便下次重试；⑨ `fzcore\watch_event.rs` 监视线程退出前 `FindCloseChangeNotification`（`:58`）。`src\fzcore\settings_tests.rs` 随越界语义更新 3 处断言（opacity 150→50、placement 12→1、algorithm 输入 -3→9 仍为 0）并加 `in_range_or` 单测。新增 5 项纯逻辑单测（`plan_placement` 语义 1、圆角常量与保存/还原 1、尺寸光标判定 1、默认布局失败不重缓存 1、`in_range_or` 1；`window_corner` 原 1 项扩为 2 项）。验证：`cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **250 passed / 0 failed / 1 ignored**（HEAD 245 项，净增 5）；`src` 288 个 `.rs` / 32,864 行全部 ≤200 行（贴边 200：`window_move.rs`、`settings_load.rs`、`desktop.rs`、`settings_keys.rs`、`i18n\{en,ja,zh_cn,zh_tw}.rs`）。未做（留待统一门禁 / 后续）：`build.ps1 -NoRestart`、`scripts\probe-t39.ps1` / `probe-t33.ps1` 与 T-86 回归；真实窗口拖拽与高 DPI 人工可视验收；PROC-01（托盘拉起编辑器不写 `editor-parameters.json`）、ROB-01/ROB-02 与其余 17 条「遗留」项维持登记，本轮不扩大范围。

- **T-86 提权窗口警告开关与气泡「不再提示」按钮**（2026-12-30，v2.0.114）：`settings_keys.rs` 新增 `ENABLE_WARNINGS_ELEVATED_APPS` 并把 `enable_warnings_elevated_apps` 加入白名单（`SETTINGS_KEYS` 43→44、`BOOL_KEYS` 26→27）；`store.rs` 新增纯变更 `Store::disable_elevated_warnings`（`#[cfg_attr(not(windows), allow(dead_code))]`）；`fzcore\elevation.rs` 新增 `warnings_enabled_in`（键缺失默认 true）与 `should_warn`（关闭时既不弹气泡也不消耗 `WARNED`），`warn_once` 先读设置再投递托盘；新 `src\tray_warning.rs` + `src\tray_warning_paint.rs`（原生置顶工具窗口气泡：标题 + 自动换行正文 + 「不再提示」按钮，点击后经 `Store::load` + `disable_elevated_warnings` + `save` 持久化，任务栏右下角锚定、15 秒自动收起、重复请求替换旧气泡），`tray.rs::balloon_warning` 改调 `tray_warning::show`（`tray_wnd.rs` 的 `WM_ELEVATION_WARNING` 分支不变）；设置面板 `ui.rs` 的 `MISC_TOGGLE` 扩为 `MISC_TOGGLES`（`use_cursorpos_editor_startupscreen` + `enable_warnings_elevated_apps`），`Placement` 结构体移到 `ui_widgets.rs` 以保持 `ui.rs` ≤200 行，`ui_form_build.rs` 按 `MISC_TOGGLES` 循环建开关（沿用 `ID_TOGGLE_BASE` 区间与 `WM_COMMAND` 分发），`ui_metrics.rs`「其它」分组 `rows_height(2)`→`rows_height(3)`、`ui_form_appearance.rs` 重叠算法行 y 48→76，`ui_tooltip.rs` `TIPS` 26→27；四语言新增 `enable_warnings_elevated_apps` / `tip_elevated_warnings` / `elevated_warn_dismiss`（合并到既有长行，四语言文件均 200 行且键集一致）；新增 6 个纯逻辑单测（`settings_keys` 1、`elevation` 2、`store_tests` 2、`i18n` 1）。验证：`cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **242 passed / 0 failed / 1 ignored**、`src` 无超 200 行文件。未做：未在真实提权窗口上端到端点击「不再提示」验证气泡定位与 DPI 缩放；未跑 `build.ps1` 与探针脚本。注：工作区存在并行会话的备份功能改动，未回退或覆盖。

## 受阻

### T-52 macOS 归档未发布（v2.0.79 及以前所有 Release 均无 macOS 资产）

- **阻塞原因**：GitHub hosted macOS runner 供给不稳定。同账号 2026-12-29 08:00 与 10:19 各拿到过一次（`Check (macos-latest)` 跑通，证明 macOS 上 fmt / clippy / test 全过），10:26 之后连续排队 30 分钟以上拿不到，`runner_name` 恒为空并最终 `cancelled`。仓库是 public，不涉算力额度，属平台侧调度。本机 PAT 无 `actions:write`（`rerun-failed-jobs` 403），无法脚本化重跑。
- **已排除的自身缺陷**：`scripts\package.sh` 里 `$archive` / `$bin` / `$target` 紧跟全角括号，CI 的 `set -u` + C locale 下报 `unbound variable`，会让任何 macOS 打包必失败——v2.0.79 已改为 `${var}`。这是「macOS 从未产出过归档」的真实内因之一，已修。
- **已就位的自动补齐**：`build-macos` 串行化（`needs: [version, check-macos]` + `always()` + `max-parallel: 1`）；新增 `Attach macOS assets`（`needs: [version, build-macos, release]`、`if: needs.build-macos.result == 'success'`），macOS 构建成功后拉回已发布资产合并、重算并重签全量 `SHA256SUMS.txt`、`gh release upload --clobber`。
- **触发方式**：网页 Actions → 对应运行 → Re-run failed jobs，或 push 任意提交/tag 触发新运行；哪次分到 runner，资产就自动进 Release，无需人工补传。
- **备选方案**（待用户择机拍板）：改用付费 macOS 大机型（`macos-15-large` 等，命中率高但计费）、自托管 Mac runner。
- **验收**：GitHub Release 上出现 `rust-fancyzones-v<版本>-macos-x64.zip` 与 `-macos-arm64.zip`，且 `SHA256SUMS.txt` 含这两条、签名可验。

### T-10 多平台：macOS 原生界面与完整窗口吸附后端

- **阻塞原因**：本机无 macOS 工具链与真机，无法本地编译链接与验收；需 macOS 真机验收（含辅助功能授权）或 `macos-latest` CI 获得 runner。
- **路线决议**（2026-12-27）：保持 macOS CI 非阻塞，等待 hosted runner 可用时自动编译验收；本轮不新增代码。
- **现状**（v2.0.10 共享核心，v2.0.11 源码完成，v2.0.22 链接修复）：`src\macos\` 用 AppKit 菜单栏托盘 + 设置面板，自建 Accessibility + Quartz 吸附后端；`zone_geometry\`、`layout_assignments\`（`macos-layouts.json`）与 `backend\macos.rs` 已接入。仅经 Windows feature 模拟 clippy 与单测验证，真机链接/运行、`objc_msgSend` 结构体 ABI 未验证。macOS CI 作业自 v2.0.16 起多次因 hosted runner 容量不足排队被取消；v2.0.25 起改为非阻塞作业，不影响 Windows/Linux 发布（最新成功发布 `v2.0.28`，macOS 归档仍缺）。
- **验收**：macOS 真机（授予辅助功能权限）上能打开原生面板读写配置，套用布局到指定显示器后拖窗能吸附。

### T-1 布局切换：面板里选布局，套到指定显示器（实现完成，待人工真机复测）

- **阻塞原因**：剩余为人工真机操作，需用户在本机手工确认。
- **已完成**（v2.0.3 代码，v2.0.4 真机配置验证，v2.0.6 截图与表头修复）：面板「目标显示器」+「套用到所选显示器」、`--monitors` / `--apply-layout` / `--restore-applied`；真实配置套用与回滚、本体 FileWatcher 热重载（PID 未重启，日志出现 `Initialize layout`）、`monitor-number` 回退匹配均已验证；三张面板截图更新，修复布局列表表头缺 `\0` 结尾导致文字串行。
- **剩余验收**：自动化探针（v2.0.44，隔离配置）已验证运行中套用布局热加载、拖拽吸附、键盘吸附、同分区切换、`restoreSize` 与回滚；覆盖层高亮像素级校验与换分辨率/显示接口后的布局重算、已吸附窗口重排已由 `rust-fancyzones.exe --core --probe`（v2.0.67，T-33，`scripts\probe-t33.ps1` 13/13）自动覆盖；剩人工真机确认面板实际操作流程（选布局并套到指定显示器）。

### T-11 多平台：Linux 原生界面与完整窗口吸附后端

- **阻塞原因**：缺 Linux 桌面环境（X11 与 Wayland 至少各一种）与对应工具链，本机无法编译运行与验收。
- **路线决议**（2026-12-27）：待提供 X11/Wayland 桌面环境后再启动，本轮不新增代码。
- **方向**：桌面原生托盘与设置面板（X11/Wayland 分别处理），自建 X11/EWMH（Wayland 按合成器协议）吸附后端；配置目录 `$XDG_CONFIG_HOME/fancyzones` 或 `~/.config/fancyzones/`。共享核心与 CLI 已可用（v2.0.10）。
- **验收**：Linux 桌面（X11 与 Wayland 至少各一种）上能打开原生面板读写配置，套用布局到指定显示器后拖窗能吸附。

## 明确不做

- 不接管 PowerToys 的 C# WPF 布局编辑器：布局编辑改由本仓库 Rust 原生编辑器（`rust-fancyzones.exe --editor`）接管，旧编辑器与 .NET 运行时已于 v2.0.73 移除（同 `docs\roadmap.md`）
- 不修改 PowerToys 业务源码（仅 `global.json` SDK 版本适配、`build-fancyzones.ps1` 构建脚本与编辑器发布参数，见 T-7/T-3）
- 不附带安装程序：解压即用
