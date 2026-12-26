# 任务清单

唯一任务清单。只做这里面的项；新想法先落进本文件再执行。
状态三区：**未完成 / 已完成 / 受阻**。受阻项必须写明缺什么、谁来解。

## 未完成

无。本机可完成项已全部完成（T-4 多语言 v2.0.15、T-5 剩余设置项 v2.0.16、T-12 构建工作流 v2.0.19、T-3 编辑器 self-contained v2.0.20、跨平台构建缺陷修复 v2.0.22）；其余任务见「受阻」，需要外部环境或人工确认。

## 已完成

- **应用内检查更新与在线安装**（2026-12-26，v2.0.26 功能提交 `93ef0c2`，v2.0.27 加固）：新增 `src\update\`（`version` 版本解析比较、`feed` GitHub Release 解析/平台资产选择/`SHA256SUMS.txt`、`sha256` 纯 Rust 校验、`http` 抽象——Windows WinHTTP 显式允许重定向、macOS/Linux curl、`mod` 下载/强制 SHA256/`tar -tf` 路径安全校验与解压/临时目录清理、`cli` 提供 `--check-update` / `--update` / `--apply-update`、`install_win` 更新助手目录替换与回滚、`install_unix` 原子替换可执行文件）、Windows `update_ui.rs` / `update_progress.rs`（后台检查、确认弹窗、进度窗口与取消），托盘菜单「检查更新…」、启动 3 秒后静默检查（气泡）与设置面板「检查更新」按钮，四语言各补 18 个词条。Windows 只认完整独立版 `fancyzones-standalone.zip`；校验值缺失即中止。验证：`cargo fmt --check`、`clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（32 passed）通过；`.tmp` 本地 HTTP 模拟源端到端（`FANCYZONES_UPDATE_URL`）：`--check-update` 发现新版/已最新/404 报错正常，`--update` 经 302 重定向下载→SHA256 校验→解压→校验载荷→在非独立版目录按预期报「当前目录不是 FancyZones 独立版运行目录」并清理临时目录；错误校验值、缺少校验值、含 `../evil.txt` 的恶意包均被拒绝且未写出目标之外文件。
- **CI 放宽 macOS 阻塞**（2026-12-26，v2.0.25）：`.github\workflows\build.yml` 把 macOS 拆为独立非阻塞作业 `check-macos` / `build-macos`（`continue-on-error: true`，不再进入 `check` / `build` 矩阵，也不被 `release` 依赖）；`release` 仅依赖 `version` / `check` / `build`（Windows/Linux），macOS runner 不可用时仍会发布 Windows/Linux 归档与 `SHA256SUMS.txt`。YAML 解析验证：6 作业结构正确、`check` 为 windows+ubuntu、`build` 为 Windows/Linux 4 目标、`build-macos` 为 macOS 2 目标且 `continue-on-error: true`、`release needs` 为 `version/check/build`。实测（`tag v2.0.26` 因 Linux 测试/dead_code、`v2.0.27` 因 Linux 平台测试失败而 Release skipped；修复后 `tag v2.0.28` 的 run `51911221166`）：Windows/Linux 检查、4 个构建与 `Release` 全部成功（macOS 作业仍排队但不再阻塞发布），GitHub Release `v2.0.28`（id `498129013`）已发布。
- **修复首次跨平台 CI 暴露的构建缺陷**（2026-12-26，v2.0.22）：`src\macos\ffi.rs` / `ax.rs` 去掉 `kAX*Attribute` 数据符号依赖，改用 `CFStringCreateWithCString` 运行时构造 + `OnceLock` 缓存（修 `aarch64-apple-darwin` 链接未定义符号）；`.github\workflows\build.yml` 补 `libc6-dev-arm64-cross`（修 `aarch64-unknown-linux-gnu` 缺 `Scrt1.o`/`crti.o`）。验证：本机 `cargo fmt/clippy/test（22 passed）`、cfg 模拟 `cargo check` 覆盖 macOS 模块、`build.ps1 -NoRestart`（215.4 MB / 646 文件、zip 87,848,125 字节）。提交 `0093cb1` 已推送 `origin/main`，tag `v2.0.22` 已推；tag 工作流 run `51904112490` 结果：`Version`、`Check (ubuntu-latest)`、`Check (windows-latest)`、`Build (x86_64-pc-windows-msvc)`、`Build (aarch64-pc-windows-msvc)`、`Build (x86_64-unknown-linux-gnu)`、`Build (aarch64-unknown-linux-gnu)` 成功（Linux ARM64 修复经 CI 验证）；3 个 macOS job 排队约 20 分钟后因 hosted runner 容量不足被 `cancelled`（注解「The job was not acquired by Runner of type hosted even after multiple attempts」），`Release` 作业 `skipped`、未产生 v2.0.22 Release，macOS 链接修复待 macOS 真机或 CI 获得 runner 验证。按用户选择对 run `51904112490` 重跑失败/取消作业（attempt 2）：3 个 macOS 作业（job `160487371818` / `160487371935` / `160487372037`）自 06:18Z 排队 15 分钟后于 06:33Z 再次被 `cancelled`（同样 runner 容量注解），`Release` 再次 `skipped`，Windows/Linux 作业保持成功。
- **T-3 编辑器 self-contained 发布**（2026-12-26，v2.0.20，用户授权修改 `E:\Github\PowerToys` 源码树）：`build-fancyzones.ps1` 的 `[3/4]` C# 组件改用 `SelfContained=true` + `RuntimeIdentifier=win-x64`（依赖 `ManagedTelemetry` / `ManagedCommon` / `Common.UI` / `GPOWrapperProjection` / `FancyZonesEditorCommon` 均按 `win-x64` 输出），`[4/4]` 编辑器发布改为 self-contained；修正 `FancyZonesEditorCommon.csproj` 旧路径（`src\modules\fancyzones\FancyZonesEditorCommon\`）并为脚本补 UTF-8 BOM（PowerShell 5.1 解析中文必需）。编辑器 `runtimeconfig.json` 由 `frameworks` 变为 `includedFrameworks`（Microsoft.NETCore.App 11.0.0 + Microsoft.WindowsDesktop.App 11.0.0），`app\` 39 文件 / 34.8 MB → 646 文件 / 215.4 MB，`dist\fancyzones-standalone.zip` 87,848,117 字节（83.8 MB）；`FancyZones-Standalone` 同步覆盖。`THIRD-PARTY-NOTICES.md` 增 .NET Runtime 11.0.0 行与 `D3DCompiler_47_cor3.dll` 说明。验证：剥离 dotnet 环境（`PATH=C:\Windows\System32;C:\Windows`、清除 `DOTNET_ROOT`，`Get-Command dotnet` 为空）独立启动自包含编辑器成功（进程响应，日志完成参数解析、布局遮罩、模板与自定义布局读取，无异常）；同环境下启动 `app\PowerToys.FancyZones.exe` 并用原生探针模拟 `Win+Shift+反引号`（VK_OEM_3）成功拉起 `app\PowerToys.FancyZonesEditor.exe`（PID 30644，响应正常），结束后真实 `settings.json` SHA-256 仍 `47C48BF7…`、43 键未变，无残留进程；fmt/clippy `-D warnings`/test（22 passed）/`build.ps1 -NoRestart` 通过。

- **T-12 完善 Windows / macOS / Linux 应用构建工作流**（2026-12-26，v2.0.19）：重写 `.github/workflows/build.yml` 为 `version → check / build → release` 四作业：`version` 从 `Cargo.toml` 读取版本号并校验 `Cargo.lock` 与 tag `v<版本>` 一致；`check` 三平台跑 fmt/clippy/test/debug build 并对非 Windows 做 `--version` 冒烟；`build` 六目标矩阵（Windows x64/ARM64、macOS x64/ARM64、Linux x64/ARM64，Linux ARM64 交叉链接）release 构建并打包 `FancyZonesTray-v<版本>-<os>-<arch>.zip|tar.gz` 上传 Artifacts；`release` 在 `v*` tag 时汇总产物、生成 `SHA256SUMS.txt` 并发布 GitHub Release（归档只含外壳二进制与许可文件）。新增本地打包脚本 `scripts/package.ps1` / `scripts/package.sh`。验证：YAML 结构解析通过；Windows 本机 fmt/clippy/test（22 passed）通过；`cargo build --release --locked --target x86_64-pc-windows-msvc` 后 `scripts/package.ps1` 产出 `FancyZonesTray-v2.0.19-windows-x64.zip`（3 文件：`FancyZonesTray.exe` 300,032 字节、`LICENSE`、`THIRD-PARTY-NOTICES.md`）；`scripts/package.sh` 以临时占位二进制模拟 Linux 目标校验 tar.gz 条目结构与自动版本读取后清理；三平台 CI 实际运行待推送后验证。
- **T-5 补齐剩余设置项**（2026-12-25，v2.0.16）：`docs/settings-reference.md` 中 14 个 ⬜ 项全部接入设置面板——窗口行为组加「按窗口位置而非鼠标判定」、布局切换组加「显示器旋转热键」（`WINDOW_BEHAVIOR` 9 项 / `SWITCH` 5 项，面板开关 21 → 25）；外观组新增分区底色/边框色/编号色 3 个取色器；新增「布局名标签」组（启用开关、位置 0–6 / 字号 8–128 / 内边距 0–64 / 时长 300–10000 整数输入，文字色/背景色 2 个取色器）与「其它」组（编辑器开在鼠标所在屏开关、重叠判定算法 0–3 整数输入）；`ui.rs` 新增 `ColorField`/`IntField`、`add_color_row`/`add_int_row`/`choose_color`/`pick_color_at`，保存时写回新键并对整数按范围 clamp，四语言词条各补 18 个（每语言 88 键）；`w32.rs` 补 `ES_NUMBER`/`ES_AUTOHSCROLL`，无新依赖、无新模块（`src\` 55 个 `.rs`）。同时修复 `scroll_proc` 未把子控件 `WM_COMMAND`/`WM_NOTIFY`/`WM_HSCROLL`/`WM_DIRTY` 转发给主窗体的问题（此前取色按钮、套用布局按钮、列表双击/灰显、编辑框脏标记等通知被滚动容器吞掉）。验证：Windows `cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（22 passed）、`build.ps1 -NoZip -NoRestart`（34.8 MB / 39 文件）通过；`.tmp` 配置副本端到端（原生 Rust 探针启动 `--settings`，`FANCYZONES_LANG=zh-CN`）读到 77 个控件与全部新增标签，翻转 4 个开关、写入 5 个整数（越界 99→64、100→300 按范围收敛）、点开取色对话框（标题「颜色」）取消、保存提示「已写入 settings.json，FancyZones 会立即重载，无需重启。」均正常；保存后副本保持 43 键、仅预期 9 项值变化、取色器颜色保留、`.bak` 生成；真实 `settings.json` SHA-256 始终 `47C48BF7…`；CLI `--get`/`--layouts`(6)/`--monitors`(3)/`--path`/`--set`（含新整数与颜色键）冒烟通过。发布：代码 `c6c7281` + 文档 `f37a085` 已推送 `origin/main`，tag `v2.0.16`，GitHub Release `497472566` 资产 `fancyzones-standalone.zip`（9,915,729 字节 / 39 文件，内含 `FancyZonesTray.exe` 300,032 字节）；推送触发的 CI run `51809616533` 中 Windows 双架构 release 构建与 Windows/Ubuntu Check 通过，`macos-latest` 因 GitHub hosted runner 容量不足排队 15 分钟未被分配而取消（非代码失败）。
- **T-4 托盘与设置面板多语言**（2026-12-25，v2.0.15）：新增 `src\i18n\`（`mod.rs` 语言检测/回退/占位符格式化 + `zh_cn.rs` / `zh_tw.rs` / `en.rs` / `ja.rs` 四语言词条 + `tests.rs`），按 `GetUserDefaultUILanguage` 的 LANGID（低 10 位主语言 + 高 6 位子语言）选简中（默认）/繁中/英文/日文，缺失回退简中，支持 `FANCYZONES_LANG` 覆盖；托盘菜单/气球/面板分组与开关/表头/按钮/弹窗/布局套用与热键冲突提示全部走词条表。验证：单测 22 passed（5 个 i18n 测试含四语言键集一致）、`build.ps1 -NoZip -NoRestart` 34.8 MB / 39 文件；`.tmp` 配置副本原生探针分别以 zh-CN/zh-TW/en-US/ja-JP 启动 `--settings`，四语言均读到 38 条控件文案（标题与按钮逐语言核对）；真实 `settings.json` 哈希未变。
- **修复进程名匹配缺陷**（2026-12-25，v2.0.14）：`PROCESSENTRY32W.szExeFile` 含 `.exe`，原 `pids_by_name("PowerToys.FancyZones")` 直接比较永远为空，导致「本体是否已运行」判断、重启/退出结束本体失效。新增 `src\platform\win_process.rs::exe_name_matches`（兼容带/不带 `.exe`、大小写不敏感、空名不匹配）并让 `pids_by_name`（及共用它的 `kill_by_name`）改用它；补 4 个单元测试含当前进程真实快照命中。验证：fmt/clippy/test（17 passed）/`build.ps1 -NoZip -NoRestart` 与 CLI 冒烟通过，真实配置 43 键未变。
- **T-2 编辑器热键冲突预检**（2026-12-25，v2.0.13）：新增 `src\hotkey_probe.rs`（`RegisterHotKey` + 立即 `UnregisterHotKey` 试注册；`check_change` 对与当前配置相同/空热键放行，因为本体自己持有当前热键），面板 `Form::save` 在写 `fancyzones_editor_hotkey` 与 `settings.json` 之前调用，冲突时弹窗提示并提前返回，不改旧热键与配置。验证：单测 13 passed；`.tmp` 配置副本原生 Rust 探针端到端验证——探针占 F9 → 托盘 `--settings` 打开面板 → 录制 F9 点保存 → 提示「编辑器热键 F9 已被系统或其他程序占用，设置未保存。请换一个组合键后再保存。」，保存前后副本 `settings.json` SHA-256 一致、热键仍为 `Win + Shift + \``，真实配置未变。
- **T-9 跨平台第一阶段：平台分层骨架与多平台文档**（2026-12-25）：按用户选定方向（分阶段；macOS/Linux 完整窗口布局吸附后端；各平台原生 UI 分开实现）落地——新增 `src\platform\`（`mod.rs` + `windows.rs`/`macos.rs`/`linux.rs`）、`src\backend\`（`WindowBackend` 接口与三平台骨架）、`src\cross_platform.rs` 入口骨架；`main.rs` 以 `cfg(windows)` 门控全部 Win32 模块；`Cargo.toml` 把 `windows` 改为目标依赖、`build.rs` 仅 Windows 输出清单链接参数；CI 检查矩阵扩到 windows/macos/ubuntu；README、`docs\architecture.md`、`docs\roadmap.md` 增补「多平台支持」与路线。Windows 行为未改，`cargo fmt`/`clippy -D warnings`/`test`/`check` 通过；macOS/Linux 本机无对应目标工具链，实际编译由 CI 验证。
- **T-8 临时文件管理规范**（2026-12-25）：新建 `docs/temp-files.md`（统一 `.tmp\` 入口、自动创建、`build.ps1 -CleanTmp` 清理、`.gitignore` 忽略、测试副本 `.tmp\config-test\`、原子写中转文件例外说明）；`build.ps1` 加 `-CleanTmp` 与预建逻辑；`AGENTS.md`/`PROMPT.md`/`README.md`/`docs/STATE.md` 的 `%TEMP%` 约定统一改指 `.tmp\`；根目录与 `%TEMP%` 历史残留已扫描清理（根目录零残留，`%TEMP%` 清掉 23 项 `fz*`）。

- **T-7 用 Rust 完整重构外壳**（2026-12-25）：C#/WinForms 外壳（`src\FancyZonesTray\`，9 个 .cs + csproj）整体改写为 Rust + 原生 Win32（`src\` 9 个模块），旧码 `git mv` 到 `legacy\csharp\FancyZonesTray\` 只作对照。行为逐项对齐：托盘六项菜单、21 个开关 + 高亮色 + 不透明度 + 排除应用 + 热键录制 + 只读布局列表、`--get/--set/--sethotkey/--layouts/--path/--settings`、单实例、开机自启、`.bak` + 临时文件 + 保留未知键（43 键顺序不变）。`build.ps1` 改为 `cargo build --release`，产物从 91 KB（需 .NET 11）降到约 240 KB 单文件（免运行时）。零 error 零 warning。
- **T-6 许可合规修复（A+B）**（2026-12-25）：对照上游核对后，源码层合规、二进制分发不合规（`app\` 与 zip 里 0 个许可文件，MIT 要求随副本附带声明）。已改 `LICENSE`（版权人 Sutchan，保持纯 MIT 正文以免 GitHub 误判成 Other）、新建 `THIRD-PARTY-NOTICES.md`（8 组组件的版本与条款，逐条取自 NuGet 缓存里的 `.nuspec`，附 Microsoft MIT 全文）、README 加非官方声明与「许可」段、`build.ps1` 打包前把两个许可文件拷进 `app\`。产物 37 → 39 文件，仓库转公开，`v1.0.1` 资产已换成带许可的包。
- **T-0 建立接力基础设施**（2026-12-25）：建 `docs/TASKS.md`、`docs/STATE.md`；同时修掉两个基线缺陷——构建被运行中的托盘锁文件搞挂（`build.ps1` 加停机/重启）、CLI 输出在 PowerShell 里抓不到（`Program.cs` 不再对重定向的输出调 `AttachConsole`，文档改用 `cmd /c` 取值）。
- 从 PowerToys 源码单独构建 FancyZones 本体（静态 CRT + LTCG，1.11 MB）
- 托盘宿主：图标、编辑器入口、重启、配置目录、开机自启、退出
- 启动时锁定工作目录，修掉热键找不到编辑器的隐患
- 设置面板：21 个开关 + 高亮色 + 不透明度 + 排除应用
- 设置热加载（依赖本体自带 FileWatcher，无需重启）
- 命令行 `--get / --set / --sethotkey / --layouts / --path`
- 自启快捷方式在程序搬目录后自动重建
- 布局列表（只读）：列出自定义布局、结构、占用显示器
- 编辑器热键录制（实测 Win+Alt+` 切换后立即生效，切回原键同样生效）
- 修掉滚轮误改滑块、焦点自动滚到底部两个交互问题
- 发布到 GitHub：`sutchan/powertoys-fancyzones`（私有），`v1.0.0` Release 含 `fancyzones-standalone.zip`

## 受阻

### T-10 多平台：macOS 原生界面与完整窗口吸附后端

**阻塞原因**：本机无 macOS 工具链与真机，无法本地编译链接与验收；需用户确认推送触发 `macos-latest` CI，或在 macOS 真机上验收（含辅助功能授权）。已推送 v2.0.16（`f37a085`）触发的 CI run `51809616533` 中 `Check (macos-latest)`（job `160171319341`）因 GitHub hosted runner 容量不足排队 15 分钟未被分配而 `cancelled`（`runner_name` 为空、0 步骤，注解「The job was not acquired by Runner of type hosted even after multiple attempts」），macOS 编译链接尚未获 CI 验证（最近一次成功 CI 为 `dfefb61`）；需重跑 CI（GitHub 写操作，待用户确认）或到 macOS 真机验收。后续 v2.0.18（`f012668`）推送触发的 CI run `51899624207` 中 `Check (macos-latest)`（job `160459792700`）再次因同样原因未获 runner 而取消；已按用户选择调用重跑该 job（HTTP 201），结果待观察。v2.0.22（`0093cb1`）tag 工作流 run `51904112490`：Windows 双架构、Linux 双架构、Ubuntu/Windows Check 与 Version 全 success（Linux ARM64 交叉依赖修复经 CI 验证），但 `Build (aarch64-apple-darwin)` / `Build (x86_64-apple-darwin)` / `Check (macos-latest)` 自 05:39Z 排队约 20 分钟后于 05:59Z 全部 `cancelled`（同样 runner 容量注解），`Release` skipped、无 Release；macOS arm64 AX 符号链接修复仍待 macOS CI 或真机验证。对 run `51904112490` 的 `rerun-failed-jobs`（attempt 2）同样在排队 15 分钟后被 `cancelled`、`Release` 再次 skipped。

按用户选定方向（各平台原生 UI 分开实现、macOS/Linux 需完整窗口布局/吸附后端）：macOS 用 AppKit/Cocoa 原生托盘 + 设置面板，自建 Accessibility + Quartz 吸附后端（枚举窗口/显示器、移动缩放窗口、监听拖拽），不依赖 FancyZones 本体；复用配置格式（`settings.json` / `custom-layouts.json` / `applied-layouts.json`），配置目录 `~/Library/Application Support/FancyZones/`。

进度（2026-12-25，v2.0.10，阶段 1 共享核心）：按用户选择先做跨平台共享核心——`store::config_dir` 委托 `platform::config_dir`（Windows 保持 `%LOCALAPPDATA%` 逻辑，macOS/Linux 用各自配置目录并优先 `FANCYZONES_CONFIG_DIR`）；`layouts` 拆为纯列表 `layouts.rs` + Windows 专用 `layout_apply.rs`；`NULL_GUID` 移到 `ids.rs`。共享模块 `ids/json_util/store/hotkey/keycode/layout_parse/layouts/applied_io/cli/cli_layout` 全平台编译；`cross_platform.rs` 接入共享 CLI，macOS/Linux 支持 `--get / --set / --sethotkey / --layouts / --path / --restore-applied`，`--monitors` / `--apply-layout` 暂返回未实现提示。Windows 本机门禁通过；Linux/macOS 实际源码用临时 crate（serde_json 离线）以 `-D warnings` 编译并运行共享 CLI 验证；临时工程已清理。剩余：macOS 原生 AppKit 托盘/面板与 Accessibility/Quartz 窗口后端（本机无 macOS 工具链与真机，需 macOS 环境/CI 验证）。

进度（2026-12-25，v2.0.11，阶段 2 代码完成、待 macOS 真机验收）：新增 `src\macos\`（直接 FFI 调 AppKit/CoreFoundation/CoreGraphics/ApplicationServices，零新依赖）——菜单栏托盘 `NSStatusItem` + 设置面板 `NSWindow`（开关/不透明度/颜色/排除应用/布局与显示器下拉/套用/保存/重新载入/状态栏）、`displays`（CoreGraphics 枚举）、`ax` + `snap`（Accessibility 找 `AXWindow` 并按左键抬起监听吸附到光标所在分区，未授权引导系统设置）；新增 `src\zone_geometry\`（解析自定义 grid/canvas 与内置布局为归一化分区、`zone_at` 命中与像素换算）与 `src\layout_assignments\`（`macos-layouts.json` 绑定写入，`.bak` + `.tmp` + `fs::copy` + 回读校验）；`backend\macos.rs` 接入显示器枚举与布局套用；macOS 无参数/`--settings` 启动原生面板，`--monitors`/`--apply-layout` 接入 macOS 后端（Linux 仍占位）；`zone_geometry.rs`/`layout_assignments.rs` 拆为目录模块（源码共 47 个 `.rs`，均 ≤260 行）。验证：Windows 本机 fmt/clippy/test/build 与 CLI 冒烟通过；macOS 源码在 `.tmp\maccheck` 用 feature 模拟（剥离 framework 链接属性）跑 clippy `-D warnings` 与 10 个单元测试通过，真机链接/运行与 `objc_msgSend` 结构体参数 ABI 尚未验证（本机无 macOS 工具链与真机，需 macOS 环境或推送触发 `macos-latest` CI）。真机验收通过前本项保留未完成。

验收：在 macOS 真机（授予辅助功能权限）上能打开原生面板读写配置，套用布局到指定显示器后拖窗能吸附。

### T-1 布局切换：面板里选布局，套到指定显示器（实现完成，待人工真机复测）

**阻塞原因**：剩余两项为人工真机操作（拖窗吸附、换分辨率/显示接口后重套），需用户在本机手工确认；自动化部分（真实配置套用/热重载/回滚、面板控件、表头修复）已完成。

来源：`docs/roadmap.md` 待做 1。

进度（第 4 轮）：代码与文档已完成并提交（v2.0.3）。面板新增「目标显示器」选择与「套用到所选显示器」按钮；命令行新增 `--monitors` / `--apply-layout` / `--restore-applied`；新增 `monitors` / `layout_parse` / `layouts` / `applied` / `applied_io` 等模块。已在 `%TEMP%` 配置副本上验证：`monitor-instance` 与真实配置一致、写入字段与目标布局一致、`.bak` 与改前同 hash、坏文件自动从 `.bak` 恢复、模拟 instance 变更后按 `monitor-number` 命中替换、`--restore-applied` 可回滚。

真机验收（已获用户授权，v2.0.4 记录）：
- 真实配置执行 `--apply-layout 上方显示器 3`：HPN374C #3 条目改为 `uuid={58BA497B-…}`、`type=custom`、`zone-count=24`、`spacing=0`、`sensitivity-radius=50`，条目数仍 11；`applied-layouts.json.bak` 与改前同 hash。
- 本体 PID 86252 未重启，日志在写入后立即出现 `Initialize layout on …`（14:55:56）与恢复后再次 `Initialize layout`（14:57:04），确认 FileWatcher 热重载生效。
- 随后 `--restore-applied` 恢复真实配置，hash 与改前完全一致。
- 新构建托盘 `E:\Github\rust-fancyzones\app\FancyZonesTray.exe` 已切换并运行。

剩余验收：
- 真机拖窗吸附、换分辨率/换接口后再套一次（目前只做了模拟 instance 变更）

已补验收（v2.0.6）：面板新控件截图确认完成（三张面板截图已重截，图上可见「目标显示器」列表与「套用到所选显示器」按钮）；顺带发现并修复布局列表表头列名缺 `\0` 结尾导致文字串行的 bug。

### T-11 多平台：Linux 原生界面与完整窗口吸附后端

**阻塞原因**：缺 Linux 桌面环境（X11 与 Wayland 至少各一种）与对应工具链，本机无法编译运行与验收。

按用户选定方向：Linux 用桌面原生托盘与设置面板（X11/Wayland 分别处理），自建 X11/EWMH（Wayland 按合成器协议）吸附后端；配置目录 `$XDG_CONFIG_HOME/fancyzones` 或 `~/.config/fancyzones/`。

验收：在 Linux 桌面（X11 与 Wayland 至少各一种）上能打开原生面板读写配置，套用布局到指定显示器后拖窗能吸附。

## 明确不做

- 不接管布局编辑：增删改仍交给官方编辑器（同 `roadmap.md`）
- 不修改 PowerToys 业务源码（仅 `global.json` SDK 版本适配、`build-fancyzones.ps1` 构建脚本与编辑器发布参数，见 T-7/T-3）
- 不附带安装程序：解压即用
