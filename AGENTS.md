# AGENTS.md

给在本仓库里干活的 AI 代理/维护者看的约定。人类读 `README.md`。

## 这是什么

PowerToys FancyZones 的**独立版**：托盘宿主 + 设置面板 + 本体全部为 **Rust + 原生 Win32**（无常驻 GUI 框架、无 .NET 依赖）。
rust-fancyzones 本体已由 Rust 重写（`src\fzcore\`）；布局编辑器自 v2.0.69 起也有本仓库的 Rust 原生实现（`src\editor\editor*.rs`），v2.0.71 完成最小闭环，v2.0.74 起支持新建/删除布局。自 v2.0.73 起旧 C# WPF 编辑器 `PowerToys.FancyZonesEditor.exe` 与 .NET 运行时已从运行目录、更新校验与打包流程中移除。**自 v2.0.78 起三个角色合并为一枚 `rust-fancyzones.exe`**：启动时按首个参数由 `src\role.rs` 分发（无参数=托盘、`--core`=本体、`--editor`=原生编辑器），程序内部拉起本体/编辑器时自带对应开关，`app\` 里只有这一个 exe。
重写前的 C#/WinForms 实现已按用户确认删除（原 `legacy\csharp\`），仓库只保留 Rust 实现。

## 命令

```powershell
.\build.ps1                                   # 本地 release 构建 + 组装 app\ + 打 dist\...-local.zip
.\build.ps1 -NoZip                            # 不打 zip
.\build.ps1 -NoRestart                        # 构建后不自动拉起托盘
```

**构建分工：发布资产只由 GitHub Actions 产出**（`.github\workflows\build.yml`）。本地 `build.ps1` 只用于开发与冒烟，它打的包固定叫 `dist\rust-fancyzones-v<版本>-windows-x64-local.zip`，与发布用的 `-standalone.zip` 刻意区分，**不得上传到 Release**；需要发布同形态的包时用 `.\scripts\package.ps1 -Target x86_64-pc-windows-msvc -Standalone`。

- 编译：`cargo build --release --locked --offline`（`build.ps1` 里就是这个命令；`--locked` 保证不改 `Cargo.lock`，与 CI 一致）。单一产物 `target\release\rust-fancyzones.exe`，`build.ps1` 复制为 `app\rust-fancyzones.exe`
- 本机若报 `linker link.exe not found` 或 `LNK1181: 无法打开输入文件“kernel32.lib”`（缺 Windows 10 SDK 的导入库），先跑 `scripts\prepare-msvc-libs.ps1` 生成应急库到 `.tmp\msvc-lib\`，`build.ps1` 会自动 dot-source 其中的 `env.ps1`；手工跑 cargo 时先 `. .\.tmp\msvc-lib\env.ps1`。`.tmp` 被清理后需重跑该脚本
- 静态检查：`cargo check --offline`；要求零 error 零 warning 再提交
- 冒烟：`cmd /c "app\rust-fancyzones.exe --get > .tmp\fz-get.txt"` 再读文件（原因见第 5 条）；本体诊断：`app\rust-fancyzones.exe --core --version` / `--core --dump-zones` / `--core --zone-at x,y` / `--core --probe`（自动化探针，输出 `PROBE PASS/FAIL` 与汇总，有失败项退出码 1，只读配置，`scripts\probe-t33.ps1` 断言）；原生编辑器诊断：`app\rust-fancyzones.exe --editor --version` / `--editor --probe`（输出同样的 `PROBE` 行，会写配置，隔离配置下由 `scripts\probe-t39.ps1` 断言）
- 编辑器只有本仓库的 Rust 原生实现（`src\editor\editor*.rs`）；旧 WPF 编辑器及其构建脚本（`E:\Github\PowerToys\build-fancyzones.ps1`）已退役，不再引入或复制旧运行时

## 目录约定

| 路径 | 说明 |
|---|---|
| `src\` | Rust 源码。入口与库：`lib.rs`（共享库 `rust_fancyzones`，统一声明并编译全部模块，三个角色复用）、`entry.rs`（唯一二进制入口：角色分发后的更新助手/CLI 分流、单实例、comctl32）、`role.rs`（`--core`/`--editor` 角色开关、窗口类名与单元测试）、`main.rs`（薄入口，调 `entry::run`）；共享核心（全平台编译）：`store.rs`（配置读写，`config_dir` 委托平台层）、`hotkey.rs`/`keycode.rs`、`json_util.rs`、`layout_parse.rs`、`layouts.rs`（纯布局列表）、`applied_io.rs`、`cli.rs`/`cli_layout.rs`、`ids.rs`、`zone_geometry\`（分区解析/命中/像素换算）、`layout_assignments\`（`macos-layouts.json` 绑定）。Windows 专属：`entry.rs::windows_entry` 按角色调 `fzcore\`（Rust 本体：生命周期/设置/显示器/几何/覆盖层/拖拽/键盘/编辑器/热加载/诊断，子模块含 `window_info`/`window_move`/`drag_snap`/`app_runtime`/`overlay_paint` 等）、`editor.rs` + 子模块 `editor_ui`（`rust-fancyzones-editor-wnd` 窗口过程与入口，窗口创建与消息循环 `editor_ui_run`）/`editor_ui_controls`（控件创建排布、预览自绘与窗口类注册）/`editor_commands`（列表选中与刷新）/`editor_commands_save`（保存写回校验）/`editor_commands_ops`（新建/删除/默认布局按钮动作、默认名与确认框）/`editor_default_menu`（默认布局弹出菜单）/`editor_data`（布局列表读取与写操作重导出）/`editor_data_ops`（`custom-layouts.json` 保存/新增/删除写盘 + `applied-layouts.json` 同步）/`editor_data_default`（`default-layouts.json` 默认布局写入/恢复/清理）/`editor_data_new`（默认 2×2 网格模板与 v4 GUID）/`editor_data_applied`（已套用条目同步与删除清理）/`editor_params`（目标显示器）/`editor_preview`（等比缩放预览）/`editor_paint`（编辑器背景与预览自绘）/`editor_grid` + `editor_grid_parse` / `editor_grid_ops` / `editor_grid_resize` / `editor_grid_divider` / `editor_grid_ui`（网格单元格合并/拆分）/`editor_canvas` + `editor_canvas_drag` / `editor_canvas_resize` / `editor_canvas_snap` / `editor_canvas_ui`（画布布局自由编辑）/`editor_data_cells` / `editor_data_percents` / `editor_data_canvas` / `editor_hotkey` / `editor_hotkey_record`/`editor_probe`（`--probe` 入口与热加载校验）/`editor_probe_checks`（探针校验子步骤）/`editor_probe_edits`（网格单元格 / 画布分区 / 默认布局写回探针）即 Rust 原生布局编辑器、`tray.rs`（+ `tray_menu`/`tray_actions`/`tray_wnd`/`tray_warning` + `tray_warning_paint`，后者为提权警告气泡与「不再提示」按钮）、`ui.rs`（+ 27 个 `ui_*.rs` 表单/控件/事件子模块，含布局度量 `ui_metrics.rs`、窗口定位 `ui_open_size.rs` 与关于页自绘卡片 `ui_about.rs` / `ui_about_paint.rs` / `ui_about_gdi.rs`）、`monitors.rs`、`layout_apply.rs`（显示器匹配与 `--apply-layout`）、`hotkey_probe.rs`（保存前热键冲突预检）、`i18n\`（简中/繁中/英文/日文词条与系统语言检测）、`applied.rs`、`icon.rs`、`shortcut.rs`、`w32.rs`/`w32_types.rs`。macOS 专属：`macos\`（`app`/`window`/`panel`/`controls`/`state` AppKit 托盘面板、`displays`/`ax`/`snap` CoreGraphics+Accessibility 吸附、`ffi`/`msg`/`objc` 直接 FFI；仅 `cfg(target_os = "macos")` 编译）。多平台：`platform\`（`mod.rs` + `windows.rs`/`windows_shell.rs`/`win_process.rs`/`macos.rs`/`linux.rs`）、`backend\`（`WindowBackend` 与三平台实现，macOS 已实现、Linux 骨架）、`cross_platform.rs`（非 Windows 入口） |
| `app\` | **构建产物**，不要手工改里面的文件，会被 `build.ps1` 覆盖 |
| `dist\` | 发版 zip |
| `src\editor\` + `src\ui\` | 自 v2.0.171 起分层：`src\editor\editor*.rs` 是原生布局编辑器（模块根仍是 `src\editor.rs`），`src\ui\ui_*.rs` 是设置面板子模块（模块根仍是 `src\ui.rs`）。两者都由模块根里的 `#[path = "editor/editor_x.rs"]` / `#[path = "ui/ui_x.rs"]` 声明；新增文件必须放对应子目录。 |
| `docs\` | 架构、设置项对照、路线图、截图 |
| `index.html` + `landing\` | 应用落地页，纯静态 HTML/CSS/JS、无构建步骤：`landing\i18n\{zh-cn,zh-tw,en,ja}.js` 四语言字典（各 124 键，键集必须一致）、`landing\i18n.js`（语言切换与截图标签页）、`landing\assets\` 为 `assets\app.ico` 与 `docs\*.png` 的副本；`index.html` 默认内嵌简体中文文案 |
| `vercel.json` + `.vercelignore` | Vercel 静态部署配置（`cleanUrls`、CSP 等安全头、`/landing/*` 缓存）与上传白名单（只含 `index.html` 与 `landing\`）；部署步骤见 `docs\landing-page.md` |
| `.codebuddy\` + `scripts\ci-loop*.mjs` | CI 自动修复循环：`hooks\post-push.mjs`（PostToolUse 钩子检测 `git push` 成功并提示）、`settings.json`（钩子注册）、`rules\ci-loop.md`（智能体规则）、脚本 `scripts\ci-loop.mjs` 与辅助模块（状态、GitHub/Vercel 查询、报告）；规范见 `docs\ci-loop.md` |

## CI 自动修复循环

推送成功后跑「等 CI → 读失败日志 → 修复 → 本地门禁 → 重推」的会话内循环：`node scripts\ci-loop.mjs --sha HEAD --wait`（`--once` 单次快照、`--json` 机器可读、`--reset` 需用户同意）。必选作业全绿（tag 另加 `Release`）且 Vercel `READY`/`unmonitored` 才算过；轮次上限 5、同失败签名连续 2 轮、总耗时 60 分钟、Vercel 10 分钟未决即停，触发停止后脚本退出码 5 拒绝再开新一轮。钩子配置在 `.codebuddy\settings.json`，智能体规则在 `.codebuddy\rules\ci-loop.md`，完整口径（参数、退出码、必选作业表、token 放置、红线）见 [`docs\ci-loop.md`](docs/ci-loop.md)。Vercel token 放 `.tmp\vercel-token.txt`、可选 GitHub token 放 `.tmp\github-token.txt`（均不入库、不得输出）。

## 硬约束

1. **不要改 PowerToys 源码**。要改行为只能在外壳层做；本体行为靠写配置文件驱动。
2. **不要联网拉依赖**。本机 GitHub Releases 超时；cargo 一律加 `--offline`，只用本机 registry 缓存里已有的 crate（目前只有 `windows 0.62` 与 `serde_json`）。
3. **写配置必须走专门的写入层**：`settings.json` 走 `store::Store`，`applied-layouts.json` 走 `applied.rs`/`applied_io.rs`。两者都负责备份（`.bak`）、临时文件替换、写后校验；`Store` 另保留未知键（`preserve_order` 的 `Map` + 只改 `properties.<id>.value`）。绕过它们直接写文件会破坏 JSON 结构。注意 `applied-layouts.json` 必须用 `fs::copy` 覆盖目标文件（`rename` 不触发本体 FileWatcher 热加载）。
4. **构建前必须没有托盘与本体在跑**：复制到 `app\rust-fancyzones.exe` 时运行中的实例会锁文件（托盘、本体、编辑器是同一枚 exe 的三个角色，锁的都是这一个文件）。`build.ps1` 会先结束 `app\` 里起的托盘、本体与编辑器，构建完再拉起；`-NoRestart` 可禁止重启。发行归档（`build.ps1` standalone zip、`scripts\package.ps1`、`scripts\package.sh`）内嵌固定顶层目录 `rust-fancyzones/`（v2.0.75–v2.0.80 为与压缩包同名的可变目录 `rust-fancyzones-v<版本>-<os>-<arch>[-standalone]/`）；更新器 `src\update\archive_layout.rs` 在校验前把唯一顶层目录归一到根（兼容旧平铺包），改归档结构须同步两处与 `.github\workflows\build.yml` 的顶层目录断言。
5. **CLI 输出在 PowerShell 里抓不到**：外壳是 GUI 子系统进程（`#![windows_subsystem = "windows"]`），`$x = exe --get`、`exe --get > file` 都会得到空串/0 字节。要脚本化取值必须走 `cmd /c "exe --get > file"` 或 `Start-Process -Wait -RedirectStandardOutput`。另外 `--` 开头的参数一律返回退出码 0，成败只能看输出内容。
6. **面板是手写 Win32 布局，别引入"看起来更省事"的捷径**：
   - Win32 新建子窗口压在同级上层，所以后建的复选框会被先建的 `BS_GROUPBOX` 盖住。`ui.rs` 的 `build()` 末尾把所有分组框 `SetWindowPos(.., HWND_BOTTOM, SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE)` 压到底解决。
   - **滚动容器不能加 `WS_CLIPCHILDREN`**：`BS_GROUPBOX` 自己不画内部底色，控件搬走后没人补那块底色，会留残影。滚动后要依次 `InvalidateRect` + `UpdateWindow` 容器、各分组框、各 placement，再 `RedrawWindow(.. RDW_INVALIDATE|RDW_ALLCHILDREN|RDW_ERASE|RDW_UPDATENOW)`。
   - **不要给顶层加 `WS_EX_COMPOSITED`**：能消残影，但会让 `SysListView32` 渲染不全（只剩一行、表头空白）。已否决。
   - `WM_CTLCOLORSTATIC` 必须 `SetBkMode(hdc, OPAQUE)` + `GetSysColorBrush(COLOR_BTNFACE)`；用 `TRANSPARENT` 会让表头与首行叠字。
   - 分组框高度与面板尺寸统一由 `ui_metrics.rs` 定义：默认窗口 660×760（`ui_open_size.rs` 按 DPI 缩放并按工作区钳制）、行距 `ROW_STEP=26`、`rows_height(n)=40+n*26`、`GROUP_HEIGHTS`（下标与 `ui_form_build` 的 `group_defs` 一一对应，共 13 项）；`ui_tabs.rs` 的 `PAGES` 按「分组行」定义，自 v2.0.128 起**每页每行只放一个分组**（单列，开关说明才能整段折行可读），同行多分组的等宽并排逻辑仍在 `ui_form_layout.rs::layout_groups`（最后一列吃余量），不要靠自动布局；改完跑 `ui_metrics` 单测（断言「布局/外观/高级/关于」内容 ≤ 可视高度 637、“常规”页有意滚动 1–2 屏、13 个分组恰各出现一次）；列表列宽合计要小于列表宽度（现为 220/140/220，容器 596）。
   - **滚动容器必须转发子控件通知**：分组框和控件都挂在 `FZScroll` 下，`WM_COMMAND` / `WM_NOTIFY` / `WM_HSCROLL` / `WM_DIRTY` 会先到 `scroll_proc`，必须 `SendMessageW(parent, …)` 转给主窗体；否则取色器、套用布局按钮、列表双击/灰显绘制、编辑框脏标记与滑块标签同步都会失效（v2.0.16 修复）。
   - 颜色取色按钮命令 id 为 `ID_COLOR_BASE + colors 下标`（160 起），整数编辑框为 `ID_INT_BASE + ints 下标`（170 起），开关为 `ID_TOGGLE_BASE + 下标`（200 起）；新增同类控件必须沿用区间并补 `form_proc` 的 `WM_COMMAND` 分支。
7. **多行编辑框只认 `\r\n`**：配置文件里存的是 `\r` 分隔，读出来必须转换，否则内容被吞成一行。
8. **启动本体/编辑器必须指定工作目录与角色开关**：`platform::shell_open` 以程序目录为工作目录拉起 `rust-fancyzones.exe --core`（`fzcore::editor::editor_path()` 同理拉起 `--editor`），否则会按相对路径找不到资源，缺开关则会退化成再起一个托盘。
9. **热键对象的 `win` 不在键盘消息的修饰位里**：录制时用 `GetAsyncKeyState(VK_LWIN/VK_RWIN)` 补查，只靠 `WM_KEYDOWN` 拿不到 Win 键。
10. **许可文件必须进产物**：MIT 要求版权与许可声明随副本附带。`build.ps1` 打包前会把 `LICENSE` 与 `THIRD-PARTY-NOTICES.md` 拷进 `app\`；加新 crate 时必须同步补进 `THIRD-PARTY-NOTICES.md`。
11. **`windows` 0.62 的函数散落在不同模块**，找错命名空间会白折腾：`InvalidateRect`/`RedrawWindow` 在 `Graphics::Gdi`；`SetScrollInfo`/`NMHDR` 在 `UI::Controls`；`SetFocus` 在 `UI::Input::KeyboardAndMouse`；`ScrollWindowEx`/`PostMessageW` 在 `WindowsAndMessaging`；`GetParent` 返回 `Result<HWND>` 要 `.unwrap_or_default()`；`SB_LINEUP.0` 是 `i32`。查签名直接 Grep `C:\Users\<user>\.cargo\registry\src\*\windows-0.62.*\src\Windows\Win32\**\mod.rs`。
12. **测试不要写真实配置**：设 `$env:RUST_FANCYZONES_CONFIG_DIR` 指向 `.tmp\config-test\` 的副本，测完清理；动开机自启前先备份 `rust-fancyzones.lnk`，测完还原并把旧目录的托盘重新拉起（同机只能有一个托盘，互斥量 `Local\rust-fancyzones_SingleInstance`）。
13. **落地页是纯静态文件，不引入构建步骤**：改文案同步 `landing\i18n\` 四语言字典（键集一致）与 `index.html` 默认简中文本；`vercel.json` 的 CSP 禁止内联脚本与内联样式，脚本只能放外部文件；`.vercelignore` 为白名单（仅 `index.html` 与 `landing\`），新增静态资源必须放进 `landing\`。

临时文件（脚本中间产物、日志、测试输出、取证文件）**只放 `.tmp/`**，用完即删，不要写到仓库根目录；完整规范见 `docs/temp-files.md`（统一入口、自动创建、`build.ps1 -CleanTmp` 清理、测试副本放 `.tmp\config-test\`）。需要长期留存的证据并入 `docs/` 或测试断言。

## 验收与交接

- 改动后至少跑：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`；动产物时再跑 `.\build.ps1 -NoRestart`。要求零 error 零 warning。
- 任何文件改动都按最小版本号 +1：同步 `Cargo.toml`、`Cargo.lock`、`app.manifest`，`CHANGELOG.md` 顶部加小节（发布后的纯文档补记提交除外）。
- 每轮结束更新 `docs\TASKS.md`（完成项移入已完成区，受阻写明缺什么）与 `docs\STATE.md`（只保留最近一轮进展，历史压进里程碑摘要）。需要用户拍板的事先弹出选项。
- 抓 CLI 输出（GUI 子系统进程，`--` 参数恒返回 0，成败看输出）：

```powershell
function FzCli {
    param([string]$ArgLine)
    $f = New-TemporaryFile
    cmd /c "app\rust-fancyzones.exe $ArgLine > `"$($f.FullName)`" 2>&1" | Out-Null
    Get-Content -LiteralPath $f.FullName -Encoding utf8
    Remove-Item -LiteralPath $f.FullName -Force
}
FzCli '--get' | Select-Object -First 1   # 应输出当前配置文件路径
```

- 需要先问用户才做：改真实配置或自启、动 PowerToys 源码、`git push`、建/改 GitHub Release。

## 相关路径

- 唯一二进制产物：`app\rust-fancyzones.exe`（`cargo build --release` → `target\release\rust-fancyzones.exe`，由 `build.ps1` 复制）；`app\` 只保留这一枚 exe 与 `LICENSE` / `THIRD-PARTY-NOTICES.md`（共 3 个文件）；旧 C++ 本体 `PowerToys.FancyZones.exe`、旧 WPF 编辑器 `PowerToys.FancyZonesEditor.exe` 与拆分期的 `rust-fancyzones-core.exe` / `rust-fancyzones-editor.exe` 均已不再产生
- 旧版运行目录（已废弃）：`$PT\FancyZones-Standalone`
- 配置目录：`%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones`
- 自启快捷方式：`[Environment]::GetFolderPath('Startup')\rust-fancyzones.lnk`（该目录可能被系统重定向，不要假定在 `%APPDATA%` 下）
