# 任务清单

唯一任务清单。只做这里面的项；新想法先落进本文件再执行。
状态区：**未完成 / 受阻**。受阻项必须写明缺什么、谁来解；历史条目见 `docs/tasks-done.md`。

## 未完成

### T-87 与上游 PowerToys FancyZones 逐模块比对及稳定性/鲁棒性优化（进行中）

- **范围**：以 `E:/Github/PowerToys/src/modules/FancyZones` 的 FancyZonesLib 为上游基准，逐模块比对核心逻辑（拖拽吸附、键盘吸附、覆盖层、配置读写与热加载、编辑器语义），并核对依赖版本、配置项（44 键 / 27 布尔）、错误处理与异常兜底路径；不改 PowerToys 源码。
- **分类评估**：按功能性差异、安全性差异、性能差异、兼容性差异逐条登记，标注严重度、影响与证据（文件/行号/上游对应实现）。
- **预期产出**：`docs/upstream-parity-audit.md` 完整比对与改进记录；针对高稳定性风险与异常兜底差异的代码修改与单测；四语言 i18n 与文档同步；最终统一门禁（fmt / clippy / test / `build.ps1` / `probe-t39.ps1` / `probe-t33.ps1`）同时覆盖 T-86 回归验证。
- **硬约束**：单源码文件 ≤200 行；cargo 一律 `--offline --locked`；配置写盘走 `store::Store` / `write_verified`；临时文件仅 `.tmp/`；不覆盖并行会话未提交改动。

### T-86 提权窗口警告开关与气泡「不再提示」按钮（✅ 已完成，2026-12-30，v2.0.114）

- **状态**：已完成（完整条目见下方「已完成」区顶部；本轮登记在未完成区并标记完成）。
- **摘要**：`settings.json` 支持 `enable_warnings_elevated_apps`（默认 true）；本体 `fzcore\elevation.rs::warn_once` 按该设置门控（关闭不弹不记）；托盘警告气泡提供「不再提示」按钮经 `store::Store` 持久化；设置面板「高级 → 其它」新增开关；四语言同步；新增 6 个纯逻辑单测。
- **验收**：`cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **242 passed / 0 failed / 1 ignored**；`src` 无超 200 行文件。

（受阻项见下。）

## 已完成

按时间倒序；本轮新完成条目放最上，历史归档见 `docs/tasks-done.md`。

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
