# 接力状态

给接手的执行者看：上轮停在哪、基线数字是多少、哪些坑已经踩过。

## 上轮停在哪

**第 21 轮（2026-12-26）**：同步文档中的当前体积口径（v2.0.30，纯文档）。按用户选择更新：托盘 `FancyZonesTray.exe` 451,584 字节（约 441 KB，含自动更新功能）、`app\` 215.5 MB / 646 文件、`dist\fancyzones-standalone.zip` 87,918,421 字节；更新 README 开头/已知限制、`docs\architecture.md` 开头、`docs\roadmap.md` 第 1 项与当前现状、`docs\STATE.md` 基线表（历史轮次记录不改）。

**第 20 轮（2026-12-26）**：修复非 Windows 平台更新测试并重新发布（v2.0.28）。要点：

- tag `v2.0.27`（`5e643dd`）CI：`Version`、`Check (windows-latest)`、Windows 双架构、Linux 双架构全部成功，`Check (ubuntu-latest)`（job `160495819213`）在 `cargo test` 阶段失败——`update::feed::tests::parses_release_and_selects_asset` 硬编码断言选中 `fancyzones-standalone.zip`，Linux 上按平台期望 `FancyZonesTray-v9.9.9-linux-x64.tar.gz`；`Release` skipped、无 v2.0.27 Release；macOS 作业仍排队（非阻塞设计生效：未拖住 Release 判定，但 Linux 测试失败阻断了）。
- 修复：`src\update\feed.rs` 测试 fixture 补齐 macOS/Linux/Windows 资产，改为断言 `select_asset(&release).name == expected_asset_name(&release.version)`。
- 版本 2.0.27 → 2.0.28；本机 `cargo fmt --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（32 passed）通过；提交 `384ccd2` 已推送并打 tag `v2.0.28`。
- **发布成功**：tag 工作流 run `51911221166` 中 `Version`、`Check (windows-latest)`、`Check (ubuntu-latest)`、4 个 Windows/Linux 构建与 `Release` 全部 success（macOS 3 个作业仍 queued，非阻塞设计生效）；GitHub Release `v2.0.28`（id `498129013`）产出 4 个平台归档 + workflow 生成的 `SHA256SUMS.txt`（426 字节）。本地 `build.ps1 -NoRestart` 重建 `app\` 215.5 MB / 646 文件（`FancyZonesTray.exe` 451,584 字节）、`dist\fancyzones-standalone.zip` 87,918,421 字节（sha256 `c85985b1…`），已上传为 Release 资产并将该行追加进 `SHA256SUMS.txt`（重传后 518 字节）。版本 2.0.28 → 2.0.29（纯文档）。

**第 19 轮（2026-12-26）**：应用内更新功能收尾、加固与文档同步（v2.0.27，含并行提交 `93ef0c2` 的后续修复）。要点：

- 代码加固（在 `93ef0c2` 之上）：`src\update\http_win.rs` 的宽字符串补 NUL 终止符，并显式设置 `WINHTTP_OPTION_REDIRECT_POLICY_DEFAULT` 跟随 302 重定向（GitHub 资产直链会跳转对象存储）；`src\update\mod.rs` 的 SHA256 校验改为强制，发布缺少 `SHA256SUMS.txt` 与 `digest` 时直接中止更新；`cleanup_temp_later` 加 `#[cfg_attr(not(windows), allow(dead_code))]` 修复 Linux `clippy -D warnings` 失败（tag `v2.0.26` 的 CI：Windows 双架构、Linux 双架构、Check (windows-latest)、Version 均成功，但 `Check (ubuntu-latest)` job `160494790050` 因该 dead_code 失败，`Release` skipped、无 v2.0.26 Release）。
- 验证：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（32 passed）、`cargo build --offline --locked` 在 v2.0.27 下全部通过。`.tmp\update-test` 本地 HTTP 模拟源（含 302 重定向）端到端：`--check-update` 发现 9.9.9 / 已最新 / 404 报错；`--update` 走 302 下载→校验→解压→载荷校验后在非独立版目录按预期报错并清理临时目录；错误校验值、缺失校验值、含 `../evil.txt` 的恶意 zip 均被拒绝且未写出目标外文件；测试服务器已停、临时目录已删。
- 文档：CHANGELOG 新增 `[2.0.27]`（`[2.0.26]` 保留已推送 tag 的历史记录）；README 增补目录项、托盘「检查更新…」、更新机制说明、`--check-update`/`--update` 示例与已知限制；`docs\architecture.md` 增补 `update\` / `update_ui.rs` / `update_progress.rs` 模块行与更新链路；`docs\roadmap.md`、`docs\TASKS.md` 增完成项；`docs\STATE.md` 本轮记录。
- 版本：tag `v2.0.26`（`b1867a8`）的 CI 因 Linux dead_code 失败未产出 Release；本轮在 `b1867a8` 之上将版本 bump 到 2.0.27，提交、推送并打 tag `v2.0.27` 重新走发布（Release 不被 macOS 阻塞），成功后重建并上传 `dist\fancyzones-standalone.zip`。

**第 18 轮（2026-12-26）**：按用户选择放宽 CI 的 macOS 阻塞并重新走发布（v2.0.25）。要点：

- `.github\workflows\build.yml`：`check` 矩阵缩为 `windows-latest` / `ubuntu-latest`；新增独立 `check-macos`（单作业，`continue-on-error: true`，含 `--version` 冒烟）；`build` 矩阵只留 Windows x64/ARM64 + Linux x64/ARM64；新增独立 `build-macos`（matrix 含 `aarch64-apple-darwin` / `x86_64-apple-darwin`，`continue-on-error: true`，同样上传 `FancyZonesTray-<target>` artifact）；`release` 的 `needs` 仍为 `[version, check, build]`，不被 macOS 作业阻塞。
- 验证：`py -3` + PyYAML 解析通过——jobs 为 `version/check/check-macos/build/build-macos/release`，`check` OS 为 windows/ubuntu，`build` 目标为 Windows/Linux 4 个，`build-macos` 目标为 macOS 2 个且 `continue-on-error: true`，`release needs` 为 `version/check/build`。
- 版本 2.0.24 → 2.0.25；文档同步 README「跨平台工作流」、`docs\architecture.md` CI 段、CHANGELOG、TASKS、STATE。提交 `1558c26`（v2.0.25）时发现并行会话已提交 `93ef0c2`（feat(update) 自动检查更新与在线安装，提交信息标 v2.0.25 但未写 CHANGELOG、未改 Cargo 版本）；本轮补记 CHANGELOG 并 bump 至 2.0.26（纯文档），tag 用 `v2.0.26`。
- 下一步：提交并推送 `v2.0.26`、打 tag `v2.0.26`、运行 `build.ps1 -NoRestart` 重建含自动更新的独立包、观察 CI（Windows/Linux 成功且 Release 产出；macOS 若被取消不应再阻塞 Release），成功后上传 `dist\fancyzones-standalone.zip` 到 Release `v2.0.26`。

**第 17 轮（2026-12-26）**：重跑 tag `v2.0.22` 工作流失败/取消作业（v2.0.24，纯文档）。要点：

- 按用户选择对 run `51904112490` 调用 `rerun-failed-jobs`（HTTP 201，attempt 2）：`Version`、`Check (ubuntu-latest)`、`Check (windows-latest)`、Windows 双架构、Linux 双架构继续成功；3 个 macOS 作业（`Check (macos-latest)` job `160487371818`、`Build (x86_64-apple-darwin)` job `160487371935`、`Build (aarch64-apple-darwin)` job `160487372037`）自 06:18:54Z 排队 15 分钟后于 06:33:56Z 再次 `cancelled`（hosted runner 容量不足，`runner_name` 空），`Release`（job `160492388427`）再次 `skipped`，未生成 v2.0.22 Release。
- 结论：macOS 链接修复仍未获 CI 验证；v2.0.22 Release 与 `dist\fancyzones-standalone.zip`（87,848,125 字节）上传待用户重新决策。版本 2.0.23 → 2.0.24（纯文档）。

**第 16 轮（2026-12-26）**：记录 tag `v2.0.22` CI 结果并收尾（v2.0.23，纯文档）。要点：

- 提交 `0093cb1`（v2.0.22）已推送 `origin/main`，tag `v2.0.22` 已推。tag 工作流 run `51904112490`：`Version`、`Check (ubuntu-latest)`、`Check (windows-latest)`、`Build (x86_64-pc-windows-msvc)`、`Build (aarch64-pc-windows-msvc)`、`Build (x86_64-unknown-linux-gnu)`、`Build (aarch64-unknown-linux-gnu)` 全部成功（Linux ARM64 补 `libc6-dev-arm64-cross` 的修复经 CI 验证）；`Build (aarch64-apple-darwin)`、`Build (x86_64-apple-darwin)`、`Check (macos-latest)` 自 05:39Z 排队约 20 分钟后于 05:59Z 被 `cancelled`（`runner_name` 空，注解「The job was not acquired by Runner of type hosted even after multiple attempts / Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times」）；`Release` 作业 `skipped`、无 v2.0.22 Release；macOS 链接修复仍待真机或 runner。
- push main 触发的 run `51904112678` 同样：Windows/Linux 与 Check 成功，3 个 macOS job 被 `cancelled`；该 run 的 `Release` skipped（分支非 tag）。
- 本地 `build.ps1 -NoRestart`：`app\` 215.4 MB / 646 文件、`dist\fancyzones-standalone.zip` 87,848,125 字节（83.8 MB）。
- 版本 2.0.22 → 2.0.23（纯文档）。

**第 15 轮（2026-12-26）**：修复 v2.0.21 首次跨平台 CI 暴露的两处构建缺陷（v2.0.22）。要点：

- v2.0.21 已推送 `origin/main`（`7039dbe`）并打 tag `v2.0.21`；tag 工作流 run `51902537645` 结果：`Version`、`Check (windows-latest)`、`Check (ubuntu-latest)`、`Build (x86_64-pc-windows-msvc)`、`Build (aarch64-pc-windows-msvc)`、`Build (x86_64-unknown-linux-gnu)` 成功；`Build (aarch64-apple-darwin)` 失败（链接 `Undefined symbols for architecture arm64: _kAXParentAttribute/_kAXPositionAttribute/_kAXRoleAttribute/_kAXSizeAttribute`）；`Build (aarch64-unknown-linux-gnu)` 失败（`cannot find Scrt1.o / crti.o`）；macOS 其它 job 当时排队；因 build 失败 `release` 作业未运行、未产生 Release。
- macOS 修复：`src\macos\ffi.rs` 删除 4 个 `extern static kAX*Attribute`，新增 `CFStringCreateWithCString` 声明与 `ax_attribute(name)`；`src\macos\ax.rs` 新增 `attr_role/attr_parent/attr_position/attr_size`（`OnceLock` 缓存），替换全部常量引用。本机 Windows 上无法链接 macOS，改用 `.tmp\maccheck`（复制 crate，把 `main.rs` 的 `#[cfg(target_os = "macos")] mod macos;` 改成 `#[cfg(all())] mod macos;` 后 `cargo check --offline`）确认 macOS 模块类型检查通过（仅 dead_code 警告），临时目录已删。
- Linux ARM64 修复：`.github\workflows\build.yml` 的 ARM64 交叉依赖补 `libc6-dev-arm64-cross`。
- 版本 2.0.21 → 2.0.22；Windows 本地重新 `build.ps1 -NoRestart`：`app\` 215.4 MB / 646 文件，`dist\fancyzones-standalone.zip` 87,848,125 字节（83.8 MB；zip 头时间戳随重建略有差异，前次为 87,848,117）。

**第 14 轮（2026-12-26）**：T-3 编辑器 self-contained 发布（v2.0.20，用户授权修改 `E:\Github\PowerToys` 源码树）。要点：

- `E:\Github\PowerToys\build-fancyzones.ps1`：`[3/4]` C# 组件列表补 `ManagedTelemetry.csproj` 并把 `csCommon` 改为 `/p:SelfContained=true /p:RuntimeIdentifier=win-x64`（引用项目的输出才会落到 `win-x64\` 子目录，供发布命中）；修正 `FancyZonesEditorCommon.csproj` 路径为 `src\modules\fancyzones\FancyZonesEditorCommon\`；`[4/4]` 编辑器发布改为 self-contained；文件补 UTF-8 BOM（PowerShell 5.1 解析中文必需）。脚本本身为 PowerToys 树内的未跟踪辅助文件，不进本仓库。
- 产物：编辑器 `PowerToys.FancyZonesEditor.runtimeconfig.json` 由 `frameworks`（框架依赖）变为 `includedFrameworks`（Microsoft.NETCore.App 11.0.0 + Microsoft.WindowsDesktop.App 11.0.0），发布目录 643 文件 / 215.1 MB；合并进 `app\`（+ `FancyZonesTray.exe` + 2 个许可文件）= **646 文件 / 215.4 MB**；`dist\fancyzones-standalone.zip` 87,848,117 字节（83.8 MB）；`E:\Github\PowerToys\FancyZones-Standalone` 已同步覆盖（645 文件 / 215.2 MB）。
- 许可：`THIRD-PARTY-NOTICES.md` 增 `Microsoft .NET Runtime 11.0.0 + Windows Desktop Runtime 11.0.0（self-contained）` 行与 `D3DCompiler_47_cor3.dll` 说明（已在并行提交 `c19eeb7` 中）。
- 验收（剥离 dotnet 环境：`PATH=C:\Windows\System32;C:\Windows`、清除 `DOTNET_ROOT`）：直接启动自包含编辑器，进程存活/响应，`FancyZones\Editor\Logs\0.0.1.0\Log_2026-12-26.log` 记录解析参数、`Overlay.ShowLayout`、读取模板与自定义布局、无异常（首行 `Could not open process 0` 是独立启动无父进程 PID 的正常提示）；启动 `app\PowerToys.FancyZones.exe` 后用原生 Rust 探针 `.tmp\hotkey_send.exe`（`keybd_event` 发送 Win+Shift+反引号）触发热键，成功拉起 `app\PowerToys.FancyZonesEditor.exe`（PID 30644，响应正常）；结束进程后真实 `settings.json` SHA-256 仍 `47C48BF7…`、43 键未变，无残留进程。
- 门禁：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（22 passed）、`build.ps1 -NoRestart`（215.4 MB / 646 文件、zip 83.8 MB）通过。版本 2.0.19 → 2.0.20；文档同步 README / architecture / roadmap / TASKS（T-3 移入已完成）/ STATE；`app\`、`dist\` 为忽略的构建产物。
- 并行会话提交 `c19eeb7`（ci: 三平台构建与发布工作流，v2.0.19）与本轮 T-3 文档/产物同处一个工作区，T-3 改动在其上叠加、未覆盖其内容。
- 任务盘点：`docs\TASKS.md` 未完成区为空；剩余 T-10（macOS 真机验收 / CI 重跑）、T-1（人工真机复测）、T-11（Linux 桌面环境）受阻。

**第 13 轮（2026-12-26）**：完善 Windows / macOS / Linux 应用构建工作流（v2.0.19）。要点：

- `.github/workflows/build.yml` 重写为四作业：`version`（从 `Cargo.toml` 读版本、校验 `Cargo.lock` 一致、tag `v<版本>` 一致）、`check`（三平台 fmt/clippy `--locked` / test / debug build，非 Windows 加 `--version` 冒烟）、`build`（6 目标 release：Windows x64/ARM64、macOS x64/ARM64、Linux x64/ARM64，Linux ARM64 装 `gcc-aarch64-linux-gnu` 交叉链接）、`release`（仅 `v*` tag：下载产物、`sha256sum` 生成 `SHA256SUMS.txt`、`softprops/action-gh-release@v2` 发布；job 级 `contents: write`，顶层默认 `contents: read`）。
- 归档命名统一 `FancyZonesTray-v<版本>-<windows|macos|linux>-<x64|arm64>.zip|tar.gz`，内容为外壳二进制 + `LICENSE` + `THIRD-PARTY-NOTICES.md`；新增 `scripts/package.ps1`（BOM，Windows 把产物改名 `FancyZonesTray.exe`）与 `scripts/package.sh`（macOS zip / Linux tar.gz），缺省版本读取 `Cargo.toml`，中转 `.tmp/package/`，输出 `dist/`。Windows 完整独立版（含 `app/` 运行时）仍走本机 `build.ps1` 与 `fancyzones-standalone.zip`。
- 验证：workflow YAML 解析通过（4 作业、6 目标矩阵、包脚本命令引用已核对）；Windows 本机 `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（22 passed）、`cargo build --release --offline --locked --target x86_64-pc-windows-msvc` 通过；`scripts/package.ps1 -Target x86_64-pc-windows-msvc` 产出 `dist/FancyZonesTray-v2.0.19-windows-x64.zip`（3 文件，`FancyZonesTray.exe` 300,032 字节，`LICENSE`，`THIRD-PARTY-NOTICES.md`）；`scripts/package.sh` 用临时占位文件模拟 `x86_64-unknown-linux-gnu` 验证自动读版本与 tar.gz 条目（3 文件）后已清理临时目录、占位目录与测试归档。三平台 CI（含 macos-latest 排队与 Linux ARM64 交叉链接）待推送后实跑验证。
- 文档：README「构建」增补跨平台工作流/归档表/本地打包命令，`docs/architecture.md` CI 段同步，CHANGELOG `[2.0.19]`，TASKS 增 T-12（已完成），版本 `Cargo.toml`/`Cargo.lock` 2.0.18 → 2.0.19。未提交、未推送、未打 tag。

**第 12 轮（2026-12-26）**：收尾整体检查与状态同步（v2.0.17，纯文档，无代码变更）。要点：

- 仓库状态：工作区干净，`main` = `origin/main` = `f37a085`，tag `v2.0.16`（已推送到 `origin`），v2.0.16 GitHub Release（id `497472566`）资产 `fancyzones-standalone.zip`（9,915,729 字节、39 文件、内嵌 `FancyZonesTray.exe` 300,032 字节）。
- 整体基线复跑全绿：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（22 passed）、`build.ps1 -NoZip -NoRestart`（34.8 MB / 39 文件）、CLI 冒烟 `--get`（8 项）/`--layouts`（6 条）/`--monitors`（3 条）/`--path` 正常；真实 `settings.json` SHA-256 `47C48BF7…`、43 键未变，无残留 `FancyZonesTray` / `PowerToys.FancyZones` 进程。
- CI（push `f37a085` 触发 run `51809616533`）：`Build (x86_64-pc-windows-msvc)`、`Build (aarch64-pc-windows-msvc)`、`Check (windows-latest)`、`Check (ubuntu-latest)` 全 success；`Check (macos-latest)` 为 **cancelled**——job `160171319341` 的 `runner_name` 为空、0 个步骤执行，注解为「The job was not acquired by Runner of type hosted even after multiple attempts / Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times」，即 GitHub hosted runner 容量不足排队 15 分钟未分配，非代码失败。macOS 编译链接自最近一次成功 CI（`dfefb61` 2026-12-25 08:20）后尚未获 CI 验证，需重跑 CI 或 macOS 真机验收。
- 口径修正：外壳二进制实为 300,032 字节（约 293 KB，与 Release 包内一致），README / architecture / roadmap / TASKS / STATE 中旧的 285 KB / 291,840 字节已改；`docs/STATE.md` 中「本地 main 领先 origin/main、暂不推送」已过时，按实际推送与发布结果改写。
- 任务盘点：`docs/TASKS.md`「未完成」区为空；剩余 T-10（macOS 真机验收 / CI 重跑）、T-1（人工真机复测）、T-3（授权改 PowerToys 源码树）、T-11（Linux 桌面环境）均仍受阻。

**第 11 轮（2026-12-25）**：T-5 补齐剩余设置项（v2.0.16）。按用户选定「先做本机可完成项」推进，接在 T-4 多语言之后。要点：

- `src\ui.rs`：新增 `ColorField`/`IntField` 与 `add_color_row`/`add_int_row`/`choose_color`/`pick_color_at`；`Form` 增 `colors`/`ints` 集合，保存时逐一 `set_string`/`set_int`（整数 `parse().clamp(min,max)` 后回写编辑框）。`defs` 扩为 8 组（drag / window / switch / appearance 300 / layout / excluded / label_name `42+7*30` / misc `42+2*30`）；`WINDOW_BEHAVIOR` 加 `fancyzones_moveWindowsBasedOnPosition`（9 项）、`SWITCH` 加 `fancyzones_monitorRotation`（5 项）、`LABEL_TOGGLE`/`MISC_TOGGLE` 各 1 个开关；外观组新增 3 个取色器（`fancyzones_zoneColor` `#AACDFF`、`fancyzones_zoneBorderColor` `#FFFFFF`、`fancyzones_zoneNumberColor` `#000000`）；布局名标签组含 `layoutNameLabelEnabled` 开关、位置 0–6 / 字号 8–128 / 内边距 0–64 / 时长 300–10000 整数输入、文字色 `#FFFFFF` / 背景色 `#262626` 取色器；其它组含 `use_cursorpos_editor_startupscreen` 开关与 `fancyzones_overlappingZonesAlgorithm` 0–3 整数。控件 id 区间 `ID_COLOR_BASE=160`、`ID_INT_BASE=170`、`ID_TOGGLE_BASE=200`；`w32.rs` 加 `ES_NUMBER`/`ES_AUTOHSCROLL`；四语言词条各追加 18 键（共 88 键）。
- 关键修复：`scroll_proc` 原只处理滚动/颜色消息，挂在 `FZScroll` 下的按钮、编辑框、列表的 `WM_COMMAND`/`WM_NOTIFY`/`WM_HSCROLL`/`WM_DIRTY` 全被吞掉（取色按钮、套用布局按钮、列表双击/灰显、dirty 标记与滑块标签同步均失效）；现统一 `SendMessageW(parent, msg, …)` 转交 `form_proc`。
- 验证：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（22 passed）、`build.ps1 -NoZip -NoRestart`（34.8 MB / 39 文件，`app\FancyZonesTray.exe` 291,840 字节 ≈ 285 KB）通过。端到端 `.tmp` 配置副本 + 原生探针（`FANCYZONES_CONFIG_DIR=.tmp\t5-config`、`FANCYZONES_LANG=zh-CN`、启动 `app\FancyZonesTray.exe --settings`）：面板 77 个控件、17 项新增标签全部读到；翻转开关 215/220/223/224（位置判定/旋转热键/标签启用/光标屏）全部 1↔0；整数 170=4、171=48、172 输入 99 收敛 64、173 输入 100 收敛 300、174=2；点取色按钮 160 弹出标题「颜色」的对话框并取消；保存弹出「已写入 settings.json，FancyZones 会立即重载，无需重启。」并关闭。保存后副本保持 43 键，仅 9 项预期值变化（5 个整数 + 4 个开关），颜色字段沿用真实值（`fancyzones_zoneColor=#F5FCFF`），`.bak` 生成；真实 `settings.json` SHA-256 全程 `47C48BF7…` 未变；探针拉起的托盘与 `PowerToys.FancyZones` 已清理。CLI（副本）`--get`（8 项）、`--layouts`（6 条）、`--monitors`（3 条）、`--path`、`--set`（`fancyzones_layoutNameLabelPlacement=6`、`fancyzones_zoneBorderColor=#112233`）通过，写后仍 43 键。
- 模块数：`src\` 仍 55 个 `.rs`（无新增模块；临时探针在 `.tmp` 已清理）。
- 截图：`docs\settings-bottom.png` 已重截为 T-5 后的面板底部（排除应用、布局名标签组、其它组与底部按钮），README「界面」已引用。
- 文档：`docs\settings-reference.md` 14 个 ⬜ → ✅；TASKS 将 T-5 移入已完成、剩余 T-10/T-1/T-3/T-11 移入受阻并写明缺什么；README/architecture/roadmap/AGENTS/PROMPT 同步 25 开关 / 6 取色器 / 5 整数 / 285 KB 与滚动容器转发坑。

**第 10 轮（2026-12-25）**：T-4 托盘与设置面板多语言（v2.0.15）。按用户选择「先做本机可完成项」推进。要点：

- 新增 `src\i18n\`：`mod.rs` 定义 `Lang { ZhCn, ZhTw, En, Ja }`，`from_langid` 按 LANGID 低 10 位主语言 + 高 6 位子语言（`MAKELANGID` 布局）识别（0x04 中文：台风/港/澳=繁中，其余=简中；0x09 英文；0x11 日文；未知默认简中），`detect()` 优先 `FANCYZONES_LANG`（zh-CN/zh-TW/en-US/ja-JP 及别名）再用 `GetUserDefaultUILanguage`，`OnceLock` 启动时定一次；`lookup`/`t` 缺失回退简中，`tf`/`format_template` 替换 `{0}`… 占位符。四语言词条表 `zh_cn.rs`/`zh_tw.rs`/`en.rs`/`ja.rs`（各 70 个键，开关按设置键名、其余用 `tray_*`/`group_*`/`btn_*` 等键）；测试拆到 `tests.rs`（LANGID/代码解析、回退、占位符、四语言键集/去重/非空）。
- `src\ui.rs`：`DRAG`/`WINDOW_BEHAVIOR`/`SWITCH`/`APPEARANCE` 改为 `[(&str, bool)]`，文案经 `i18n::t(设置键)`；分组名、表头、标签、按钮、标题、所有弹窗与「已套用…」提示走 `i18n::t`/`tf`；`src\tray.rs` 菜单六项/分隔线、气球提示、退出询问走词条；`src\hotkey_probe.rs` 冲突提示与 `src\applied.rs` 套用成功消息改为 `tf`。`Cargo.toml` 的 `windows` 依赖补 `Win32_Globalization` feature（无新 crate），`main.rs` 加 `#[cfg(windows)] mod i18n;`。
- 验证：Windows 本机 `cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（22 passed）、`build.ps1 -NoZip -NoRestart`（34.8 MB / 39 文件）通过。端到端：`.tmp` 配置副本 + `.tmp\langprobe.rs`（`EnumWindows` 找 `FancyZonesSettingsWnd`、`EnumChildWindows` 收集控件文本，环境变量 `FANCYZONES_CONFIG_DIR` + `FANCYZONES_LANG` 启动 `app\FancyZonesTray.exe --settings`）→ 四语言均读到 38 条文案：zh-CN「FancyZones 设置」/「保存并生效」、zh-TW「FancyZones 設定」/「儲存並生效」、en-US「FancyZones Settings」/「Apply to selected monitor」、ja-JP「FancyZones 設定」/「Shift を押しながらスナップ」。真实 `settings.json` SHA-256 保持 `47C48BF7…`；探针期间托盘按正常逻辑拉起的 `PowerToys.FancyZones` 已全部结束。`.tmp` 探针与配置副本已清理。
- 模块数：`src\` 55 个 `.rs`（新增 `i18n\` 6 个文件）。

**第 9 轮（2026-12-25）**：T-2 编辑器热键冲突预检（v2.0.13）。T-10 阶段 2 剩余 macOS 真机验收受外部环境阻塞、T-1 只剩人工真机复测，按用户选择推进第一条可本地实现的 T-2。要点：

- 新增 `src\hotkey_probe.rs`（`cfg(windows)`）：`available()` 用 `RegisterHotKey(None, PROBE_ID=0x7A31, 修饰键, vk)` 试注册后立即 `UnregisterHotKey`；`check_change(current, next)` 对 `code==0` 或 `next == current`（本体自己持有当前热键）直接放行，不同且试注册失败则返回「编辑器热键 {描述} 已被系统或其他程序占用，设置未保存。请换一个组合键后再保存。」。
- `src\hotkey.rs` 的 `Hotkey` 加 `PartialEq, Eq`；`src\ui.rs` 的 `Form::save` 在 `set_hotkey` 与 `store.save()` 之前调用 `check_change`，失败弹 `MB_OK | MB_ICONWARNING` 并 `return`，本次不写 `settings.json`（旧热键保持不动）；`main.rs` 加 `#[cfg(windows)] mod hotkey_probe;`。版本升至 2.0.13，无新依赖。
- 验证：Windows 本机 `cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（13 passed，新增 3 个热键预检测试）与 `build.ps1 -NoZip -NoRestart` 通过。端到端：`.tmp\e2e` 原生 `rustc` 探针持 F9 占用 → `FANCYZONES_CONFIG_DIR=.tmp\e2e-config` 启动 `app\FancyZonesTray.exe --settings` → 找到面板 `FZHotkey` 控件模拟录制 F9 → 点保存（ID 100）→ 捕获 `#32770` 提示框文字「…编辑器热键 F9 已被系统或其他程序占用，设置未保存。请换一个组合键后再保存。」；保存前后测试副本 `settings.json` SHA-256 一致（`47C48BF7…`）、热键仍 `Win + Shift + \``，真实配置 SHA-256 全程 `47C48BF7…` 未变；测试进程已清理。`.tmp` 探针与配置副本已删除。
- 观察即修复（v2.0.14）：`platform\windows.rs` 的 `pids_by_name("PowerToys.FancyZones")` 原与 `PROCESSENTRY32W.szExeFile`（含 `.exe`）直接比较，永远匹配不到；新增 `src\platform\win_process.rs` 的 `exe_name_matches`（兼容带/不带 `.exe`、大小写不敏感、空名不匹配）并让 `pids_by_name` 改用它（`kill_by_name` 共用），补 4 个单元测试（含当前进程真实快照命中）。验证：fmt/clippy/`cargo test --offline`（17 passed）/`build.ps1 -NoZip -NoRestart` 通过，CLI 冒烟与真实配置 43 键未变。
- 模块数：`src\` 49 个 `.rs`（新增 `hotkey_probe.rs`、`platform\win_process.rs`）。

**第 8 轮（2026-12-25）**：T-10 阶段 2（macOS 原生界面 + 完整窗口吸附后端，v2.0.11）。按用户选定「直接写 T-10 macOS 原生代码」完成全部源码；要点：

- 新增 `src\macos\`（14 个 `.rs`，统一由 `src\macos\mod.rs` 导出，`main.rs` 用 `#[cfg(target_os = "macos")] mod macos;`）：`ffi.rs` 为 objc/AppKit/CoreFoundation/CoreGraphics/ApplicationServices 的 `extern "C"` 声明与 `CGPoint/CGSize/CGRect`（链接属性 `cfg_attr(target_os = "macos", link(..., kind = "framework"))`）；`msg.rs` 为 `objc_msgSend` 强类型包装（不返回结构体，规避 x86_64 `objc_msgSend_stret`）；`objc.rs` 类/选择器/NSString、动态类 `FancyZonesMacDelegate` 方法注册；`displays.rs`（`CGGetActiveDisplayList`/`CGDisplayBounds`/`CGDisplayIsMain`）、`ax.rs`（`AXIsProcessTrusted`、`AXUIElementCopyElementAtPosition` 沿 parent 找 `AXWindow`、读/写 `AXPosition`/`AXSize`）、`snap.rs`（`CGEventTapCreate` 监听左键抬起，命中分区后吸附，容差 2.0）、`state.rs`/`controls.rs`/`window.rs`/`panel.rs`/`app.rs`（AppKit 菜单栏托盘 + 设置面板，面板读写走共享 `store`/`layouts`/`backend`；无辅助功能权限时打开系统设置链接并提示）。
- 新增 `src\zone_geometry\`（`mod/parse/defaults/tests.rs`）：自定义 grid（`cell-child-map` 合并 + 百分比）与 canvas（`ref-width/height` 缩放）和内置 `rows/columns/grid/priority-grid/focus` 解析成归一化分区；`zone_at` 优先包含光标的最小面积分区，否则最近中心；`zone_pixel_rect` 换算像素。
- 新增 `src\layout_assignments\`（`mod/tests.rs`）：`macos-layouts.json`（数组 `applied-layouts`，条目含 `display-id/display-name/layout-uuid/layout-name/zones`），写入走 `.bak` + `.tmp` + `fs::copy` + 回读校验，失败从备份恢复。
- `backend\macos.rs` 改为真实实现：`platform()` 返回 macOS 描述、`displays()` 走 CoreGraphics 映射 `display-{id}` 与 `主显示器（W×H）`/`显示器 N（W×H）`、`apply_layout` 校验并写 `layout_assignments`；`cli_layout.rs` 的 `--apply-layout` 增加 macOS 分支走 `backend`；`cross_platform.rs` macOS 无参数/`--settings` 启动原生面板；Linux 保留占位提示。
- 模块拆分（控制单文件行数）：`zone_geometry.rs` → `zone_geometry\` 目录、`layout_assignments.rs` → `layout_assignments\` 目录；`Cargo.toml`/`Cargo.lock` 版本 2.0.11，无新依赖。
- 验证：Windows 本机 `cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`、`build.ps1 -NoZip`（34.7 MB / 39 文件）通过；`--get`（hotkey=Win + Shift + `、opacity=15）、`--layouts` 6 条、`--monitors` 3 条、`--path`、真实配置 43 键均正常。macOS 源码本机在 `.tmp\maccheck` 临时 crate 用 feature 模拟（`cfg(windows)`→`winsim`、`cfg(target_os="macos")`→`macsim`，并剥离 `link(kind="framework")` 与 `objc` 链接属性后）跑 `cargo clippy --offline --all-targets -- -D warnings` 与 `cargo test --offline`（10 passed）通过；临时 crate 用完已清理。
- 未做/风险：本机无 macOS 工具链与真机，**未在 macOS 上链接、运行或做辅助功能授权/拖窗吸附真机验收**；`objc_msgSend` 传 `CGRect` 参数在 x86_64 的 ABI 细节、AppKit/AX/Quartz 实际行为均需 macOS 环境或推送触发 `macos-latest` CI 验证。
- 模块数：`src\` 47 个 `.rs`（新增 `macos\` 14、`zone_geometry\` 4、`layout_assignments\` 2；删除 2 个旧单文件）。
- 本轮收尾按用户选择：旧运行目录 `E:\Github\powertoys-fancyzones\app\` 保留不动；本地提交暂不推送 origin/main；确认删除 `legacy\csharp\`（9 个旧 C# 文件）并同步文档引用，版本升至 v2.0.12（纯清理，不改代码逻辑）。

**第 7 轮（2026-12-25）**：按用户选定优先 T-10，用户进一步选择「先做跨平台共享核心」（本机只有 Windows 工具链，macOS 原生 AppKit/AX 后端无法本地编译运行）。要点（v2.0.10）：

- 共享核心跨平台化：`store::config_dir()` 委托 `platform::config_dir()`（Windows 平台实现原样搬入 `platform\windows.rs`，保留 `FANCYZONES_CONFIG_DIR` 优先与 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones`）；`layouts.rs` 拆为纯列表（`LayoutView` + `list_views`），Windows 专用显示器匹配/`--apply-layout` 移到新 `layout_apply.rs`；`NULL_GUID` 从 `monitors.rs` 抽到新 `ids.rs`；`applied_io.rs`、`cli.rs`、`cli_layout.rs`、`store/hotkey/keycode/json_util/layout_parse` 全平台编译。
- `cli_layout.rs` 按 `cfg(windows)` 分支：Windows 走 `layout_apply`；非 Windows 的 `--monitors` 调 `backend::platform_backend().displays()`，`--apply-layout` 返回未实现提示，`--restore-applied` 走共享 `applied_io::restore_backup`。
- `cross_platform.rs` 接入共享 CLI：macOS/Linux 支持 `--get / --set / --sethotkey / --layouts / --path / --restore-applied`，`--version`/`--help`/无参数保留状态说明；`main.rs` 将共享模块改为无条件 `mod`，仅 `applied / icon / layout_apply / monitors / shortcut / tray / ui / w32 / w32_types` 在 `cfg(windows)` 下。
- 非 Windows 告警处理：`LayoutView` 与 `applied_io::load_or_restore` 加 `#[cfg_attr(not(windows), allow(dead_code))]`（字段/函数仅 Windows 侧使用），避免 macOS/Linux 上 `clippy -D warnings` 失败。
- 验证：Windows 本机 `cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`、`build.ps1 -NoZip -NoRestart`（34.7 MB / 39 文件）通过；临时配置副本验 `--get`/`--layouts`(6)/`--monitors`(3)/`--set`，真实配置 opacity 保持 15。非 Windows：在 `.tmp\nonwin` 临时 crate 中用实际源码（含 `platform\linux.rs`/`platform\macos.rs`、`backend\*.rs`、共享核心、`cross_platform.rs`）以 `RUSTFLAGS=-D warnings cargo build --offline` 分别编译通过，并运行 Linux/macOS 共享命令：`--get`（8 项）、`--layouts`（6 条）、`--path`、`--set`、`--sethotkey`、`--restore-applied` 正常；`--monitors`/`--apply-layout` 返回未实现提示；临时工程与配置副本已清理。
- 未做：原生 AppKit/Cocoa 托盘与设置面板、Accessibility/Quartz 窗口枚举与吸附后端（需 macOS 工具链/真机，本机无法编译验证）。
- 模块数：`src\` 29 个 `.rs`（新增 `ids.rs`、`layout_apply.rs`）。

**第 6 轮（2026-12-25）**：多平台第一阶段（T-9，v2.0.8）。用户明确选定方向：**分阶段推进**（本轮文档+平台分层骨架）、**macOS/Linux 需完整窗口布局/吸附后端**、**各平台原生 UI 分开实现**（不采用统一跨平台 GUI 框架）。要点：

- 新增 `src\platform\`：`mod.rs` 按 `cfg(windows)` / `target_os = "macos"` / `target_os = "linux"` 导出；`windows.rs` 为原 `platform.rs` 内容（`git mv`）；`macos.rs` / `linux.rs` 骨架提供 `setup_console` / `out` / `config_dir`（配置目录分别为 `~/Library/Application Support/FancyZones` 与 `$XDG_CONFIG_HOME/fancyzones` / `~/.config/fancyzones`，均优先 `FANCYZONES_CONFIG_DIR`）。
- 新增 `src\backend\`：`WindowBackend` trait（`platform()` / `displays()` / `apply_layout()`）、`DisplayInfo` / `ZoneRect` / `LayoutSpec` 与 windows/macos/linux 三平台实现骨架；Windows 复用 `monitors::monitors()`，macOS/Linux 返回「尚未实现」。
- 新增 `src\cross_platform.rs`：非 Windows 入口（`--version` / `--help` / `--monitors` 占位，打印配置目录与骨架状态）；`main.rs` 入口 `#![cfg_attr(windows, windows_subsystem = "windows")]`，全部 Win32 模块用 `#[cfg(windows)]` 门控，Windows 逻辑移入 `windows_entry`，行为不变。
- `Cargo.toml`：`windows` crate 移到 `[target.'cfg(windows)'.dependencies]`；`build.rs` 仅在 `CARGO_CFG_TARGET_OS=windows` 时输出 `/MANIFEST*` 链接参数；`Cargo.lock` 版本升 2.0.8。
- CI `.github\workflows\build.yml`：`check` 任务扩为矩阵 `windows-latest` / `macos-latest` / `ubuntu-latest`，各跑 fmt、clippy `-D warnings`、test、`cargo build --locked`；Windows release 双架构构建保留。
- 文档：README 增「多平台支持」表与限制；`docs\architecture.md` 增「多平台分层架构」；`docs\roadmap.md` 增 macOS/Linux 待做项；TASKS 增 T-9（已完成）与 T-10/T-11（待做）。
- 验证：Windows 本机 `cargo fmt --all --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`、`cargo check --offline` 全过；本机未装 macOS/Linux 目标工具链，非 Windows 分支只做了 rustfmt 解析检查，实际编译由 CI 验证。
- 模块数：`src\` 共 27 个 `.rs`（含 platform 4 + backend 4 + cross_platform）。

**第 5 轮（2026-12-25）**：文档全量同步（v2.0.5，纯文档改动按规则同样 bump）。要点：

- `AGENTS.md` / `PROMPT.md` 的模块清单从 9 个补到 19 个；「写配置只走 `store::SettingsStore`」改为「写配置只走专门的写入层」：`settings.json` → `store.rs`，`applied-layouts.json` → `applied.rs`/`applied_io.rs`，并写明覆盖必须用 `fs::copy`（`rename` 不触发本体热加载）。
- `docs/architecture.md` 模块表补齐 19 个模块及各自职责（显示器枚举、布局解析、applied 写入链路）。
- 外壳二进制体积 240 KB → 265 KB（T-1 新模块后的实测值），README / architecture / roadmap / TASKS / STATE 五处同步。
- `THIRD-PARTY-NOTICES.md` 的 serde 行从「随 `Cargo.lock`」改为精确版本（serde 1.0.230 / serde_json 1.0.157）。
- `.github\CONTRIBUTING.md` 同步「写配置只走专门的写入层」规则。
- 三张面板截图（14:01 产，早于 T-1 新控件）重截为真实面板（图上可见「目标显示器」+「套用到所选显示器」），此前记录的「PowerShell 安全策略拦截 `Add-Type`」已不复现。
- 截图过程发现布局列表表头列名缺 UTF-16 `\0` 结尾、读越界使文字串行（旧文字混进「布局 / 结构 / 用于显示器」），已修复并重建（v2.0.6）。

**第 4 轮（2026-12-25）**：T-1 布局切换实现（v2.0.3）。要点：

- 新增模块：`monitors.rs`（`EnumDisplayDevices`/`EnumDisplaySettings` 拼 `monitor`/`monitor-instance`/`monitor-number`/序列号，与本体 `DeviceId::operator==` 一致：instance 不同时退回比较 `monitor-number`）、`layout_parse.rs`（自定义/内置布局解析，`zone-count` 取 `cell-child-map` 最大值 +1）、`layouts.rs`（列表视图 + 显示器解析）、`applied.rs`（写 `applied-layouts.json`：先 `.bak`，写 `.tmp` 后 `copy` 覆盖以触发本体 FileWatcher，写后回读校验失败自动回滚）、`applied_io.rs`、`hotkey.rs`、`keycode.rs`、`json_util.rs`、`cli_layout.rs`、`w32_types.rs`。
- 面板第 4 组（布局）高度 210→294，列表下方加「目标显示器」`LISTBOX` 与「套用到所选显示器」按钮。
- CLI 新增 `--monitors` / `--apply-layout <布局名或uuid> <显示器序号或实例>` / `--restore-applied`。
- `%TEMP%` 配置副本实测：3 块显示器 instance 与真实配置一致；`--apply-layout 主显示器 2` 写入 `uuid={F248EE92-…}`、`type=custom`、`spacing=16`、`zone-count=12`、`sensitivity-radius=50`，条目数仍 11，`.bak` 与改前同 hash；人为写坏当前文件后能自动从 `.bak` 恢复再写入；模拟旧条目 instance 变更后按 `monitor-number` 命中并替换（`hits=1`）；`--restore-applied` 成功。
- 未做（需用户授权写真实配置 / 操作 GUI 后部分完成，见第 4 轮补充）：真实 `applied-layouts.json` 应用与本体不重启生效验证、面板新控件截图、真机换分辨率/接口复测。
- **真机验收补充（用户授权后）**：真实配置 `--apply-layout 上方显示器 3` → HPN374C #3 写入 `uuid={58BA497B-…}`/`custom`/`zone-count=24`/`spacing=0`/`r=50`，条目数 11，`.bak` 与改前同 hash；本体 PID 86252 未重启，日志立即出现 `Initialize layout on …`（14:55:56）与恢复后（14:57:04），热重载确认；随后 `--restore-applied` 恢复，hash 与原档一致。新托盘已从本仓库 `app\` 拉起（PID 5852）。面板截图因 PowerShell 安全策略拦截 `Add-Type`/反射加载未完成。
- `build.ps1` 修正：加 UTF-8 BOM（PS 5.1 解析中文必需）；`-Include '*.pdb'` 在 `-LiteralPath` 下会匹配全部文件导致 `app\` 被清空，改为 `-Filter '*.pdb'`。`cargo clippy --offline --all-targets -- -D warnings`、`cargo fmt --check`、`cargo test --offline` 全过。

**第 3 轮（2026-12-25）**：外壳整体重构为 Rust（T-7）。要点：

- `src\` 现在是 9 个 `.rs` 模块（`main/tray/ui/store/cli/icon/shortcut/platform/w32`），依赖只有 `windows 0.62` + `serde_json`；release profile 用 `opt-level="z"` + lto + strip，产物约 240 KB，不再需要 .NET 运行时。
- 旧 C# 源码 `git mv` 到 `legacy\csharp\FancyZonesTray\`（9 个 rename，未删），不参与构建。
- `build.ps1` 改成 `cargo build --release --offline` + 复制成 `app\FancyZonesTray.exe`；停机/重启、`-RuntimeSource`（会跳过源目录里的同名 exe，不反向覆盖）、许可文件拷贝、`-NoZip`/`-NoRestart` 均保留。
- 实测对齐：CLI 六个命令输出与 C# 版逐字一致（含 `True/False`、`|` 连接的排除应用、`--set` 只认紧跟其后的一个参数这个语义）；托盘六项菜单 + 勾状态；21 个开关、热键录制落盘、排除应用 `\r` 分隔；写回 43 键顺序不变、`.bak` 与原文同 hash。
- 面板三个渲染坑已解决并写进 `AGENTS.md`：分组框 z 序压住复选框（`SetWindowPos HWND_BOTTOM`）、滚动残影（容器不能 `WS_CLIPCHILDREN`，改成逐窗口 invalidation）、表头叠字（`WM_CTLCOLORSTATIC` 用 `OPAQUE`）。`WS_EX_COMPOSITED` 已试过并否决（毁 ListView 渲染）。
- 差异：C# 版的 tooltip 未移植（面板文案已自带说明）。

**第 2 轮（2026-12-25）**：许可合规修复（T-6）。核对结论与动作：

- 上游 PowerToys 是 MIT（`Copyright (c) Microsoft Corporation. All rights reserved.`），另有 136 KB 的 `NOTICE.md`，其中 `spdlog`（第 1140 行）、`ModernWpf`（第 2631 行）与本项目产物相关。
- 修复前：`app\` 37 个文件、zip 37 个条目里，许可文件 0 个 —— 二进制分发不合规。
- 修复后：`LICENSE` 版权人改 Sutchan，且保持**纯 MIT 正文**（最初在正文后追加说明段，被 GitHub 识别成 `NOASSERTION / Other`，已把说明移进 `THIRD-PARTY-NOTICES.md`，现在识别为 MIT）；新增 `THIRD-PARTY-NOTICES.md`（8 组组件，版本取自 NuGet 缓存 `.nuspec`，含 Microsoft MIT 全文与许可结构说明）；README 顶部加非官方声明、文末加「许可」段；`build.ps1` 打包前拷两个许可文件进 `app\`。产物 37 → 39 文件。
- 仓库已改为 public，`v1.0.1` Release 资产替换为带许可的新包（旧资产已删）；`AGENTS.md` 里的本机用户目录路径换成 `[Environment]::GetFolderPath('Startup')` 说明。

**第 1 轮（2026-12-25）**：建好 `docs/TASKS.md` 与本文；修掉两个让基线不通过的缺陷。

1. `.\build.ps1 -NoZip` 原本直接失败，报 `Unable to access file during bundling` / `It is forbidden to change Manifest state after it was written`。根因是 `app\FancyZonesTray.exe` 正在运行、锁住了文件，`PublishSingleFile` 覆盖不了。已在 `build.ps1` 加「结束 app\ 里起的托盘 → 构建 → 重新拉起」，并加 `-NoRestart` 开关。
2. `app\FancyZonesTray.exe --layouts` 在 PowerShell 里时而输出、时而空。根因是 GUI 子系统进程（WinExe）不等退出就被取输出；同时 `AttachConsole(-1)` 在 stdout 被重定向时会绕开管道。已改 `Program.cs`：只在「没有控制台且输出未被重定向」时才 `AttachConsole`。验收命令统一改用 `cmd /c` 重定向取值。

本轮没有碰任何业务功能，T-1 之后的项一个没动。

## 基线数字（下一轮开工前对照）

| 项 | 值 |
|---|---|
| 构建 | `.\build.ps1 -NoZip -NoRestart` 成功，`app\` 215.5 MB / 646 个文件（自 v2.0.20 起编辑器自带 .NET 运行时，含 LICENSE、THIRD-PARTY-NOTICES.md）；`build.ps1 -NoRestart` 打 `dist\fancyzones-standalone.zip` 约 87,918,421 字节（83.8 MB，v2.0.28 重建实测；随重建时间戳略有差异） |
| 外壳二进制 | `app\FancyZonesTray.exe` 约 441 KB（451,584 字节，含自动更新功能），单文件，不需要 .NET 运行时 |
| 源码位置 | `src\` 55 个 `.rs` 模块（共享核心 + `platform\`、`backend\`、`cross_platform.rs`、`layout_apply.rs`、`ids.rs`、`macos\`、`zone_geometry\`、`layout_assignments\`、Windows 专用 `hotkey_probe.rs` / `platform\win_process.rs` / `i18n\`）；旧 C# 实现已删除 |
| 配置文件 | `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\settings.json` |
| 配置键数 | 43（已包含 T-5 的 14 个键；写回保持 43 不变，少于 43 说明写坏了） |
| 面板开关数 | 25（7 拖拽 + 9 窗口行为 + 5 布局切换 + 2 外观 + 1 标签启用 + 1 光标屏；另有 6 个颜色取色器、5 个整数输入） |
| 自定义布局 | 6 个：4K竖屏 / 上方显示器 / 主显示器 / U2312HM-竖屏 / U2720Q-2 / U2790PQU竖屏 |
| 编辑器热键 | `Win + Shift + \``（`fancyzones_editor_hotkey`，win+shift+code 192） |
| 高亮不透明度 | 15 |
| 运行中进程 | `FancyZonesTray`（来自 `app\`）、`PowerToys.FancyZones` |
| 显示器 | 三块，主屏 3840×2160；窗体 `CenterScreen` 可能落副屏，截图要按窗口 rect 裁 |

## 已知坑

- **构建前有托盘在跑就必挂**：`build.ps1` 已自动处理；手工 `Copy-Item target\release\... app\` 前先自己关掉。
- **CLI 输出不要用 `$x = exe ...` 或 `>`**：GUI 子系统进程（`windows_subsystem = "windows"`）抓不到，用 `cmd /c "... > file"` 或 `Start-Process -Wait -RedirectStandardOutput`。
- **CLI 恒返回 0**：判断成败只能看输出内容。
- **写 `settings.json` 必须走 `store::SettingsStore`**：它负责 `.bak`、临时文件替换、保留未知键（本体要求 `properties.<id>.value` 包装）。
- **`applied-layouts.json` 写错不报错**：本体静默回落默认布局，改前先备份（T-1 会碰）。
- **面板 Win32 坑**：分组框会盖住后建复选框（要 `SetWindowPos HWND_BOTTOM`）；滚动容器不能 `WS_CLIPCHILDREN`，否则残影；`WM_CTLCOLORSTATIC` 必须 `OPAQUE`，否则表头叠字；`WS_EX_COMPOSITED` 会毁 `SysListView32` 渲染；多行 Edit 只认 `\r\n`。
- **Win 键不在键盘消息修饰位里**：要用 `GetAsyncKeyState` 查 `VK_LWIN/VK_RWIN`。
- **测试要用 `FANCYZONES_CONFIG_DIR`**：指到 `.tmp\config-test\` 副本，测完清理；动自启前备份 `FancyZones.lnk`，测完还原并重新拉起旧目录托盘。
- **本机环境限制**：读 GCM 里的 GitHub 凭据会弹授权窗（错过就超时失败）；直连 GitHub Releases 下大文件超时；装 VS 组件要走 UAC。
- **`build.ps1` 必须带 UTF-8 BOM**：Windows PowerShell 5.1 读无 BOM 的 UTF-8 会把中文按 GBK 解析报语法错。
- **PS 5.1 `Get-ChildItem -LiteralPath ... -Include` 会失效并匹配所有文件**：清理 `*.pdb` 必须用 `-Filter '*.pdb'`（曾因此清空 `app\` 只剩 2 个文件）。
- **本会话 Bash 工具里 `cmd /c` / `powershell.exe` 被安全策略拦截**：用 PowerShell 工具 + `Start-Process -Wait -RedirectStandardOutput`，或 `powershell.exe -NoProfile -ExecutionPolicy Bypass -File`（在 PowerShell 工具内）。
- **写 `applied-layouts.json` 必须用 `fs::copy` 覆盖而不是 `rename`**：rename 不触发本体 FileWatcher 重载。
- **`applied-layout` 的 `type`/`zone-count`/`sensitivity-radius` 不与布局一致时本体静默回落默认布局**：写后回读校验不可省。
- **Windows 上 `--version` / `--help` 不在 CLI 里**（仅 `cross_platform.rs` 非 Windows 入口处理）：给 `app\FancyZonesTray.exe` 传 `--version` 会落回启动托盘并常驻，`Start-Process -Wait` 会挂住；验收冒烟用 `--get` / `--layouts` / `--monitors` / `--path`，挂起的托盘进程要及时结束。
- **PowerShell `Start-Process` 的 `-RedirectStandardOutput` 与 `-RedirectStandardError` 不能指向同一文件**（报「RedirectStandardOutput 和 RedirectStandardError 相同」）：必须分别指向两个不同路径。
- **macOS 源码本机只能用 feature 模拟做类型级检查**：`.tmp\maccheck` 把 `cfg(windows)`/`cfg(target_os="macos")` 替换成 `cfg(feature=...)` 后会因 `link(kind="framework")` / `objc` 在 Windows 宿主链接失败（E0455 / LNK1181），需在临时副本里剥离这些链接属性；该检查**不等于 macOS 真机链接/运行**（`objc_msgSend` 传/返结构体 ABI、AppKit/AX 权限与吸附行为、`CGEventTap` 监听均未真机验证）。
- **macOS 原生模块全部 `#[cfg(target_os = "macos")]` 门控**：Windows 本机编译不会触碰 `src\macos\`，改这些文件后必须重跑 `.tmp\maccheck` 模拟或依赖 `macos-latest` CI；`Cargo.toml` 禁止为此引入新依赖。
- **热键冲突预检要对“当前配置相同”放行**：面板里再按一次现有热键时，试注册会因本体自己持有而失败；`check_change` 先比较 `current`，相同直接通过。
- **本轮沙箱拦截**：PowerShell 工具里 `Add-Type` 报「compiles and loads .NET code at runtime」、`New-Object -ComObject WScript.Shell` 报「COM object instantiation」；需要 Win32/COM 验收时改用 `.tmp` 下 `rustc` 编译的原生 Rust 探针（`#[link(name = "user32")] extern "system"`），查快捷方式目标改为读 `.lnk` 原始字节。
- **端到端测面板用 `.tmp` 配置副本 + 单独结束新拉起的本体**：`FANCYZONES_CONFIG_DIR=.tmp\e2e-config` 启动 `app\FancyZonesTray.exe --settings` 会按正常逻辑 `start_fz` 拉起真实 `PowerToys.FancyZones`；先记进程快照，测完结束新增 PID 与托盘进程。面板控件查找：顶层类 `FancyZonesSettingsWnd`、热键框类 `FZHotkey`、保存按钮 `Button` + `GetDlgCtrlID==100`；录制可按 `WM_LBUTTONDOWN` + `WM_KEYDOWN` 到热键框，保存按 `BM_CLICK`，冲突提示是面板进程的 `#32770` 窗口。
- **进程名匹配要兼容 `.exe`**：`PROCESSENTRY32W.szExeFile` 含扩展名，调用方常传不带 `.exe` 的名字；v2.0.14 起统一走 `platform::exe_name_matches`（`src\platform\win_process.rs`），新增按名查/杀进程必须复用它，勿再直接 `eq_ignore_ascii_case`。
- **Windows LANGID 不是两个字节**：`MAKELANGID(p, s) = (s << 10) | p`，主语言在低 10 位、子语言在高 6 位（如 zh-TW=0x0404 sub=1、zh-HK=0x0C04 sub=3、zh-MO=0x1404 sub=5、zh-SG=0x1004 sub=4）；按高/低字节拆会把 zh-TW 误判成简中（v2.0.15 测试抓到并已修正）。
- **界面文案一律走 `i18n::t` / `i18n::tf`**（`src\i18n\`）：新增可见文案必须在四种语言词条表（`zh_cn/zh_tw/en/ja.rs`）同时补键，键集一致性测试会拦截缺漏；验收可用 `FANCYZONES_LANG=zh-CN|zh-TW|en-US|ja-JP` 覆盖，切换语言后需重启托盘生效。
- **控件都挂在 `FZScroll` 下，通知必须由 `scroll_proc` 转发给主窗体**：Win32 的 `WM_COMMAND`/`WM_NOTIFY`/`WM_HSCROLL` 发给直接父窗口，原 `scroll_proc` 未转发导致取色器/套用按钮/列表双击/灰显、编辑框 dirty、滑块标签同步全部失效；v2.0.16 起 `scroll_proc` 用 `SendMessageW(parent, msg, …)` 转交 `form_proc`。新增容器内按钮/编辑框/列表控件时勿再绕过。
- **真实 `settings.json` 已含 T-5 的 14 个键**（是本体/历史写下的完整 43 键，其中 `fancyzones_zoneColor=#F5FCFF` 不是默认 `#AACDFF`）：面板必须从 `Store` 读取现值再写回，不能拿默认值覆盖；验收不能按「新增 14 键 → 57 键」断言，正确断言是键数仍 43、操作项按预期变化、其余键不变。
- **面板连续编辑保存后整数框回写会触发 EN_CHANGE**：`Form::save` 先写 colors/ints（并 `SetWindowTextW` 回写 clamp 值，会同步把 `dirty` 置真），再 `store.save()` 成功时统一清 `dirty`；顺序不要调换，否则保存成功后仍提示未保存。
- **编辑器自包含发布要整条依赖链都用 `SelfContained=true` + `RuntimeIdentifier=win-x64`**：只给 `FancyZonesEditor.csproj` 传这两个属性时，`BuildProjectReferences=false` 会去 `bin\x64\Release\net11.0-windows10.0.26100.0\win-x64\` 找 `ManagedCommon` / `Common.UI` / `GPOWrapperProjection` / `ManagedTelemetry` / `FancyZonesEditorCommon` 的 dll 而报 CS0006；`src\common\ManagedTelemetry\Telemetry\ManagedTelemetry.csproj` 必须一起构建。`runtimeconfig.json` 从 `frameworks` 变成 `includedFrameworks` 即自包含成功标志。
- **`E:\Github\PowerToys\build-fancyzones.ps1` 的坑**：原 `FancyZonesEditorCommon.csproj` 路径写成 `editor\FancyZonesEditorCommon\`（实际在 `src\modules\fancyzones\FancyZonesEditorCommon\`）且脚本无 BOM（PS 5.1 报语法错）；v2.0.20 已修。PowerShell 工具直接调用 `MSBuild.exe` 被判为 LOLBin 拦截，需通过脚本调用（`& 'E:\Github\PowerToys\build-fancyzones.ps1' -Out ...`）；`dotnet msbuild` 无法替代（导入 `Microsoft.Cpp.Default.props` 的 vcxproj 报 MSB4278）。
- **自包含编辑器验收不需要卸载 .NET 运行时**：把 `PATH` 收窄为 `C:\Windows\System32;C:\Windows` 并清除 `DOTNET_ROOT`/`DOTNET_ROOT_X86` 即可模拟裸机（`Get-Command dotnet` 为空），直接运行 `app\PowerToys.FancyZonesEditor.exe` 或启动 `app\PowerToys.FancyZones.exe` 后发 `Win+Shift+反引号`（`keybd_event`，VK_LWIN=0x5B / VK_LSHIFT=0xA0 / VK_OEM_3=0xC0）验证热键拉起编辑器。

## 下一步

本机可完成项已全部完成：T-4 多语言（v2.0.15）、T-5 剩余设置项（v2.0.16）、T-12 构建工作流（v2.0.19）、T-3 编辑器 self-contained（v2.0.20）、跨平台构建缺陷修复（v2.0.22）、CI 放宽 macOS 阻塞（v2.0.25）、应用内更新与加固（v2.0.26–v2.0.28）之后，`docs\TASKS.md` 的「未完成」区为空；剩余任务都在「受阻」区——T-10 阶段 2 待 **macOS 真机验收**（macOS 链接修复仍未获 CI 验证，hosted runner 持续容量不足，非阻塞作业设计使 Windows/Linux 发布不再受影响）、T-1 剩人工真机复测（拖窗吸附、换分辨率/接口后重套）、T-11 需 Linux 桌面环境（X11/Wayland）。远端：`origin/main` = `384ccd2`（v2.0.28），tag `v2.0.28` 的 GitHub Release（id `498129013`）已发布并含 `fancyzones-standalone.zip`；本地 v2.0.29 为纯文档收尾。

## 待用户决策

- 旧运行目录 `E:\Github\powertoys-fancyzones\app\`：已确认保留不动。
- 旧 `legacy\csharp\`：已按用户确认删除（v2.0.12）。
- v2.0.28 发布已完成：`tag v2.0.22` / `v2.0.26` / `v2.0.27` 因 macOS runner 或 Linux 测试失败未产出 Release，最终以 `v2.0.28` 发布（Windows/Linux 4 归档 + `SHA256SUMS.txt` + `fancyzones-standalone.zip` 87,918,421 字节）；macOS 归档仍缺（runner 容量问题）。
- macOS CI：hosted runner 持续容量不足且已改为非阻塞作业，是否继续等待 runner / 改 macOS 真机验收待用户决定。
- 剩余受阻项如何推进：T-10 需 macOS 真机（含辅助功能授权）或 CI 获得 runner；T-1 需用户本机手工复测拖窗吸附与换分辨率/接口；T-11 需 Linux 桌面环境。
