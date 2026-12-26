# 任务清单

唯一任务清单。只做这里面的项；新想法先落进本文件再执行。
状态三区：**未完成 / 已完成 / 受阻**。受阻项必须写明缺什么、谁来解。

## 未完成

### T-13 FancyZones 主程序（本体）Rust 完全重构并放入发行包

目标：用 Rust 重写 C++ 的 `PowerToys.FancyZones.exe` 本体，作为独立二进制 `FancyZonesCore.exe` 进入 `app\` 与 `fancyzones-standalone.zip`；沿用现有配置文件格式（`settings.json` / `applied-layouts.json` / `custom-layouts.json` / `default-layouts.json` / `editor-parameters.json` / `layout-hotkeys.json`），托盘改为拉起/结束/重启新本体，发行包不再包含 C++ 本体。按最小功能模块拆分：

- [ ] **T-13.1 本体二进制骨架与生命周期**：新增 `fancyzones-core` 二进制目标（`src/bin/fancyzones_core.rs` + `src/fzcore/`），单实例互斥量 `Local\FancyZonesCore_InstanceMutex`，可选父进程 PID 参数监控（父进程退出即退出），隐藏消息窗口与消息循环；诊断命令行 `--version` / `--dump-zones` / `--zone-at x,y`（读取配置输出显示器、匹配布局、分区像素矩形与命中分区）。验收：`cargo build` 生成 `fancyzones-core.exe`，诊断命令对真实配置副本输出正确。
- [ ] **T-13.2 设置模型**：`fzcore::settings` 通过 `store::Store` 读取本体所需设置项与默认值（`shiftDrag` / `overrideSnapHotkeys` / `moveWindowAcrossMonitors` / `showZonesOnAllMonitors` / `spanZonesAcrossMonitors` / `makeDraggedWindowTransparent` / `restoreSize` / `showZoneNumber` / 四种颜色 / `highlight_opacity` / `editor_hotkey` / `excluded_apps` / `windowSwitching` / `nextTab/prevTab` / `appLastZone_moveWindows` / `zoneSetChange_moveWindows` / `displayOrWorkAreaChange_moveWindows` / `layoutNameLabel*` 等），十六进制颜色解析，排除应用按 `\r` 拆分并忽略大小写。验收：单测覆盖默认值、颜色解析、排除列表。
- [ ] **T-13.3 显示器与工作区**：`fzcore::monitor` 枚举 `HMONITOR`、设备身份（`monitor`/`monitor-instance`/`monitor-number`）、显示器矩形与工作区矩形（`rcWork`）、DPI，扩展 `monitors.rs` 复用设备解析。验收：诊断输出与 `--monitors` 一致、工作区坐标正确。
- [ ] **T-13.4 布局解析与分区像素几何**：`fzcore::layout` 按设备匹配 `applied-layouts.json`（`DeviceId` 规则，未匹配回落默认 `priority-grid` 3 区），解析 custom grid/canvas 与内置 rows/columns/grid/priority-grid/focus（补齐 priority-grid 1–11 预定义形状），按 `show-spacing`/`spacing` 应用本体同款间距（外缘 `spacing`、相邻 `spacing/2`）输出屏幕像素分区；实现分区命中（默认最小面积 + 最近中心）。验收：单测与 C++ 公式对齐。
- [ ] **T-13.5 配置热加载**：`fzcore::watch` 轮询 `settings.json`/`applied-layouts.json`/`custom-layouts.json`/`default-layouts.json`/`layout-hotkeys.json` 的修改时间与长度，变化时重载并刷新缓存。验收：运行中修改配置副本后诊断/日志体现新值。
- [ ] **T-13.6 分区高亮覆盖层**：`fzcore::overlay` 创建置顶、点击穿透、不抢焦点的分层窗口（每显示器一个，按工作区定位），GDI 双缓冲绘制分区底色/边框/高亮分区/编号，透明度与颜色取设置。验收：真实桌面拖拽时覆盖层可见并随光标切换高亮（人工确认）。
- [ ] **T-13.7 拖拽吸附**：`fzcore::drag` 用 `SetWinEventHook` 监听 `EVENT_SYSTEM_MOVESIZESTART`/`EVENT_OBJECT_LOCATIONCHANGE`/`EVENT_SYSTEM_MOVESIZEEND`；窗口可处理判定（可见、顶层、非工具窗、排除应用、当前桌面等）；按 `shiftDrag` 决定 Shift 触发或始终吸附；拖动中显示覆盖层并高亮分区（支持 `showZonesOnAllMonitors`）；结束时按 DWM 边框修正后吸附到分区，处理最大化中止、`makeDraggedWindowTransparent`、`restoreSize`。验收：单测（命中/吸附矩形计算）+ 真实桌面拖窗吸附（人工确认）。
- [ ] **T-13.8 键盘钩子与热键**：`fzcore::keyboard` 低层键盘钩子（`WH_KEYBOARD_LL`）处理编辑器热键（与设置实时同步）、`overrideSnapHotkeys` 下的 `Win+方向键` 键盘吸附（含 `moveWindowAcrossMonitors` 跨屏选择）、`layout-hotkeys.json` 布局热键、`windowSwitching` 同分区窗口切换；命中时吞掉按键避免与系统贴靠冲突。验收：单测（热键匹配、方向选择）+ 真实桌面编辑器热键可拉起编辑器、开启 overrideSnapHotkeys 后 Win+方向键吸附。
- [ ] **T-13.9 编辑器拉起与参数文件**：`fzcore::editor` 生成 `editor-parameters.json`（`process-id`、`span-zones-across-monitors`、`monitors` 数组含设备身份/DPI/工作区与显示器坐标、`is-selected` 按 `use_cursorpos_editor_startupscreen`），以程序目录为工作目录 `ShellExecute` 拉起 `PowerToys.FancyZonesEditor.exe`；编辑器已在运行时先结束旧实例再拉起。验收：真实运行按编辑器热键成功拉起编辑器且参数文件被编辑器读取。
- [ ] **T-13.10 发行包集成**：`src/tray.rs` 改为拉起/结束/重启 `FancyZonesCore.exe`；`src/update/install_win.rs` 与 `src/update/mod.rs` 的独立版校验改认 `FancyZonesCore.exe`；`build.ps1` 构建并复制 `FancyZonesCore.exe` 到 `app\`、移除旧 `app\PowerToys.FancyZones.exe`、构建前同时结束 `FancyZonesCore` 进程、`-RuntimeSource` 只补编辑器运行时。验收：`build.ps1 -NoRestart` 产物中 `app\` 含 `FancyZonesCore.exe` 且无 `PowerToys.FancyZones.exe`，托盘能拉起新本体。
- [ ] **T-13.11 文档与许可同步**：更新 `README.md`、`docs/architecture.md`、`docs/roadmap.md`、`AGENTS.md`、`PROMPT.md`、`THIRD-PARTY-NOTICES.md`、`docs/STATE.md`、`CHANGELOG.md`，版本 bump 与 `Cargo.toml`/`Cargo.lock` 一致。
- [ ] **T-13.12 验证与收尾**：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（含新增本体测试）、`.tmp` 配置副本诊断/热加载/热键/吸附端到端验证、真实配置哈希未被测试改动、`build.ps1 -NoRestart` 产物与 zip 清单核对；完成后移入已完成区并更新 STATE。

## 已完成

按时间倒序；详细验证记录见 `CHANGELOG.md` 与 `docs\STATE.md`。

- **应用内检查更新与在线安装**（2026-12-26，v2.0.26–v2.0.28）：`src\update\` 共享核心（版本比较、GitHub Release 解析与平台资产选择、强制 SHA256 校验、WinHTTP/curl 下载、安全解压、`--check-update` / `--update` / `--apply-update`、Windows 更新助手目录替换与回滚、macOS/Linux 原子替换可执行文件）、Windows 更新确认与进度窗口、托盘「检查更新…」、启动 3 秒后静默检查（气泡）与设置面板「检查更新」按钮、四语言词条。Windows 只认完整独立版 `fancyzones-standalone.zip`；校验值缺失即中止。验证：`cargo fmt --check`、`clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（32 passed）、本地 HTTP 模拟源端到端（302 重定向、校验失败/缺失、恶意路径拒绝、临时目录清理）；`v2.0.28` Release 已发布。
- **CI 放宽 macOS 阻塞**（2026-12-26，v2.0.25）：`.github\workflows\build.yml` 把 macOS 拆为独立 `check-macos` / `build-macos` 作业并设 `continue-on-error: true`，`release` 仅依赖 `version / check / build`；v2.0.28 CI 中 Windows/Linux 检查、4 个构建与 `Release` 全部成功。
- **修复首次跨平台 CI 暴露的构建缺陷**（2026-12-26，v2.0.22）：`src\macos\ffi.rs` / `ax.rs` 改用 `CFStringCreateWithCString` 运行时构造属性名 + `OnceLock` 缓存（修 macOS arm64 链接未定义符号）；CI 补 `libc6-dev-arm64-cross`（修 Linux ARM64 交叉链接）。Linux ARM64 已经 CI 验证；macOS 待 CI 获得 runner 或真机验收。
- **T-3 编辑器 self-contained 发布**（2026-12-26，v2.0.20）：`E:\Github\PowerToys\build-fancyzones.ps1` 改为 `SelfContained=true` + `RuntimeIdentifier=win-x64`，编辑器自带 .NET 11 运行时；`app\` 646 文件 / 215.5 MB。剥离 dotnet 环境的裸机验证热键可拉起编辑器。
- **T-12 完善三平台构建工作流**（2026-12-26，v2.0.19）：`.github\workflows\build.yml` 重写为 `version → check / build / release` 四作业（Windows/Linux 四目标 + 非阻塞 macOS 双目标），`v*` tag 自动生成 `SHA256SUMS.txt` 并发布 GitHub Release；新增本地打包脚本 `scripts\package.ps1` / `scripts\package.sh`。
- **T-5 补齐剩余设置项**（2026-12-25，v2.0.16）：接入 `docs\settings-reference.md` 中 14 个未接入项（2 开关、5 取色器、5 整数输入等），面板达 25 开关 / 6 取色器 / 5 整数输入；修复 `scroll_proc` 未转发子控件通知导致的取色、套用、列表与脏标记失效。
- **T-4 托盘与设置面板多语言**（2026-12-25，v2.0.15）：新增 `src\i18n\`（简中/繁中/英文/日文，LANGID 检测、`FANCYZONES_LANG` 覆盖、缺失回退简中，四语言键集一致性测试）。
- **修复进程名匹配缺陷**（2026-12-25，v2.0.14）：`exe_name_matches` 兼容带/不带 `.exe` 与大小写，进程查找与结束共用。
- **T-2 编辑器热键冲突预检**（2026-12-25，v2.0.13）：新增 `src\hotkey_probe.rs`，面板保存前试注册检测占用并拒绝保存；命令行 `--sethotkey` 尚未接入（见 `docs\roadmap.md` 待做 3 遗留）。
- **T-9 跨平台第一阶段**（2026-12-25，v2.0.8）：新增 `platform\` / `backend\` / `cross_platform.rs` 平台分层与共享 CLI，Windows 行为不变。
- **T-8 临时文件管理规范**（2026-12-25）：统一 `.tmp\` 入口与 `docs\temp-files.md`，`build.ps1 -CleanTmp`，`.gitignore` 忽略。
- **T-7 外壳 Rust 重写**（2026-12-25）：C#/WinForms 外壳改为 Rust + 原生 Win32，零新依赖、免 .NET 运行时；旧 C# 代码已按用户确认删除。
- **T-6 许可合规修复**（2026-12-25）：`LICENSE` 纯 MIT + `THIRD-PARTY-NOTICES.md` 随包分发；仓库转公开，v1.0.1 资产已替换。
- **T-0 接力基础设施**（2026-12-25）：建立 `docs\TASKS.md` / `docs\STATE.md`；修构建锁文件与 CLI 输出抓取问题。
- **基础能力**：从 PowerToys 源码单独构建 FancyZones 本体（静态 CRT + LTCG，1.11 MB）；托盘宿主（图标/编辑器/重启/配置目录/开机自启/退出）；设置面板（开关/高亮色/不透明度/排除应用）；设置热加载；`--get` / `--set` / `--sethotkey` / `--layouts` / `--path`；自启快捷方式自动重建；只读布局列表；布局套用与回滚（`--monitors` / `--apply-layout` / `--restore-applied`）；滚轮误改与焦点滚到底部修复。

## 受阻

### T-10 多平台：macOS 原生界面与完整窗口吸附后端

- **阻塞原因**：本机无 macOS 工具链与真机，无法本地编译链接与验收；需 macOS 真机验收（含辅助功能授权）或 `macos-latest` CI 获得 runner。
- **现状**（v2.0.10 共享核心，v2.0.11 源码完成，v2.0.22 链接修复）：`src\macos\` 用 AppKit 菜单栏托盘 + 设置面板，自建 Accessibility + Quartz 吸附后端；`zone_geometry\`、`layout_assignments\`（`macos-layouts.json`）与 `backend\macos.rs` 已接入。仅经 Windows feature 模拟 clippy 与单测验证，真机链接/运行、`objc_msgSend` 结构体 ABI 未验证。macOS CI 作业自 v2.0.16 起多次因 hosted runner 容量不足排队被取消；v2.0.25 起改为非阻塞作业，不影响 Windows/Linux 发布（最新成功发布 `v2.0.28`，macOS 归档仍缺）。
- **验收**：macOS 真机（授予辅助功能权限）上能打开原生面板读写配置，套用布局到指定显示器后拖窗能吸附。

### T-1 布局切换：面板里选布局，套到指定显示器（实现完成，待人工真机复测）

- **阻塞原因**：剩余为人工真机操作，需用户在本机手工确认。
- **已完成**（v2.0.3 代码，v2.0.4 真机配置验证，v2.0.6 截图与表头修复）：面板「目标显示器」+「套用到所选显示器」、`--monitors` / `--apply-layout` / `--restore-applied`；真实配置套用与回滚、本体 FileWatcher 热重载（PID 未重启，日志出现 `Initialize layout`）、`monitor-number` 回退匹配均已验证；三张面板截图更新，修复布局列表表头缺 `\0` 结尾导致文字串行。
- **剩余验收**：真机拖窗吸附；换分辨率/显示接口后再套一次（目前仅模拟 instance 变更验证）。

### T-11 多平台：Linux 原生界面与完整窗口吸附后端

- **阻塞原因**：缺 Linux 桌面环境（X11 与 Wayland 至少各一种）与对应工具链，本机无法编译运行与验收。
- **方向**：桌面原生托盘与设置面板（X11/Wayland 分别处理），自建 X11/EWMH（Wayland 按合成器协议）吸附后端；配置目录 `$XDG_CONFIG_HOME/fancyzones` 或 `~/.config/fancyzones/`。共享核心与 CLI 已可用（v2.0.10）。
- **验收**：Linux 桌面（X11 与 Wayland 至少各一种）上能打开原生面板读写配置，套用布局到指定显示器后拖窗能吸附。

## 明确不做

- 不接管布局编辑：增删改仍交给官方编辑器（同 `docs\roadmap.md`）
- 不修改 PowerToys 业务源码（仅 `global.json` SDK 版本适配、`build-fancyzones.ps1` 构建脚本与编辑器发布参数，见 T-7/T-3）
- 不附带安装程序：解压即用
