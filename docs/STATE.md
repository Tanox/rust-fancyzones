# 接力状态

给接手的执行者看：上轮停在哪、基线数字是多少、哪些坑已经踩过。逐轮历史只保留最近一轮，其余见 `CHANGELOG.md`、`docs\TASKS.md` 与 `git log`。

## 上轮停在哪

**第 39 轮（2026-12-27）**：文档精简、冗余清理与重复代码合并（v2.0.48 → v2.0.49）。要点：

- 文档：`PROMPT.md` 中独有的验收命令与交接流程并入 `AGENTS.md` 后删除；`docs\roadmap.md` 仅保留未完成路线与「明确不做」；`docs\STATE.md` 压缩历轮流水；修正 README 过时内容（更新验签已上线、面板悬浮提示已实现、二进制体积、文档索引）与 `docs\architecture.md` 体积口径；新增 `docs\SIGNING-KEY-ROTATION.md`（密钥生成/Secret/轮换/泄露应急）。
- 文件：清空 `dist\`（旧 standalone 包均可重建，发布前需重跑 `build.ps1`）；`cargo clean` 清理 `target\`（约 7.3 GB）；`.tmp\signing\` 仅保留待转存的私钥 `update-signing-key.pem`。
- 代码去重：子控件创建统一到 `platform::child_window`（`ui_widgets` 与 `update_progress_ui` 共用）；WinHTTP 宽字符串改用 `platform::wide`；颜色解析统一走 `fzcore::settings::parse_color`；路径归一化/比较统一到 `platform\windows_shell`（`canonical_clean` / `strip_verbatim` / `same_path`，`helper_args` 复用）；`applied.rs` 与 `layout_assignments::assign` 写盘统一走 `store::write_verified`，`backup_path` 统一导出；删除未使用函数 `fzcore::monitor::work_contains`、`fzcore::window_info::window_class`。
- 修复 `update\drill_tests.rs` 本地 HTTP 镜像只读一次请求导致并发测试偶发 404 的问题（循环读取到请求头结束）；`cargo test` 连续 3 次 76 passed。
- 验证：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（76 passed）；`build.ps1 -NoZip -NoRestart` 产出 v2.0.49 `app\`；`scripts\smoke-p2.ps1` 8/8 通过。
- **发布前置**：先在 GitHub 配置 Secret `UPDATE_SIGNING_KEY`（PEM 私钥），再打 `v2.0.49` tag（`v2.0.47` / `v2.0.48` 不发布）触发 CI 自动签名发布，然后重跑 `build.ps1` 生成 `dist\FancyZonesTray-v2.0.49-windows-x64-standalone.zip` 上传，并运行 `scripts\sign-release.ps1 -Version 2.0.49` 重签含 standalone 的 `SHA256SUMS.txt` 与 `.sig`。

**上一里程碑**：第 38 轮完成 T-18 更新信任链签名验签（RSA-2048 密钥对、CryptoAPI 验签、`SHA256SUMS.txt.sig`、`scripts\sign-release.ps1`）与 T-25 回归探针 `scripts\smoke-p2.ps1`，并在 v2.0.48 将本地 HTTP 四场景验签演练固化为 `src\update\drill_tests.rs`。

## 里程碑摘要

| 版本 | 摘要 |
|---|---|
| v1.0.x | 从 PowerToys 源码单独构建本体；C#/WinForms 托盘外壳；许可合规（纯 MIT + `THIRD-PARTY-NOTICES.md`） |
| v2.0.x | 外壳重写为 Rust + 原生 Win32（`windows 0.62` + `serde_json`，无 .NET）；布局套用与热加载；四语言；补齐设置项 |
| v2.0.8–v2.0.28 | 多平台分层（`platform\` / `backend\` / `cross_platform.rs`）与 macOS 原生实现；CI 构建发布；编辑器 self-contained；应用内更新（`src\update\`） |
| v2.0.33–v2.0.39 | Rust 本体 `FancyZonesCore.exe`（`src\fzcore\`）；多标签页设置面板；源码模块拆分（共享 lib，全仓库 ≤200 行） |
| v2.0.40–v2.0.46 | P0/P1/P2 加固（模态重入守卫、键盘钩子异步化、热加载内容指纹、滑块子类化、`--set` 43 键白名单、curl 协议限制、更新包 TOCTOU、`WM_DISPLAYCHANGE`）；面板悬浮提示；`v2.0.46` 为最新 GitHub Release |
| v2.0.47–v2.0.49 | T-18 更新验签与验签演练固化；文档/文件/代码精简（本文件即 v2.0.49 口径），待配置 Secret 后发布 |

## 当前状态

- 版本：`Cargo.toml` / `Cargo.lock` = `2.0.49`（`app.manifest` = `2.0.49.0`）；本轮提交推送后 `origin/main` 指向本轮提交。
- 远端：最新 tag / GitHub Release 仍为 `v2.0.46`（Release id `499642544`，CI 运行 `52123067003` 全绿；资产含 standalone 与 `SHA256SUMS.txt`）。`v2.0.42`、`v2.0.43`、`v2.0.45` 失败标签均已删除；`v2.0.47` / `v2.0.48` 未发布。
- 已知缺失：macOS 归档因 GitHub hosted runner 容量不足长期排队（`check-macos` / `build-macos` 已设为非阻塞）；`UPDATE_SIGNING_KEY` 待发布者配置到 GitHub。
- 任务盘点：`docs\TASKS.md` 未完成区为空；受阻项为 T-10（macOS 等 CI runner）、T-1（仅剩换分辨率/接口后复测与高亮目视确认）、T-11（Linux 待桌面环境）；T-18 已完成。

## 基线数字（下一轮开工前对照）

| 项 | 值 |
|---|---|
| 构建 | v2.0.49 已跑 `build.ps1 -NoZip -NoRestart`：`app\` 214.8 MB / 646 个文件（含自包含编辑器与 `FancyZonesCore.exe`、LICENSE、THIRD-PARTY-NOTICES.md）；`dist\` 已清空，发布前需重跑 `build.ps1` 生成 `FancyZonesTray-v2.0.49-windows-x64-standalone.zip` |
| 外壳二进制 | `app\FancyZonesTray.exe` 492,544 字节（约 481 KB，v2.0.49 产物；含自动更新、更新验签、悬浮提示、CLI 键白名单），单文件，不需要 .NET 运行时 |
| 本体二进制 | `app\FancyZonesCore.exe` 355,840 字节（Rust 本体，v2.0.49 产物） |
| 源码规模 | `src\` 146 个 `.rs` / 15,819 行；**无文件超过 200 行**（最大 `update\mod.rs` 200 行）；共享 lib `lib.rs` + 入口 `entry.rs`/`main.rs`/`bin\fancyzones_core.rs`；共享核心 + `platform\`、`backend\`、`cross_platform.rs`、`zone_geometry\`、`layout_assignments\`、`update\`；Windows 专属 `fzcore\`/`tray*`/`ui*`/`update_ui*`/`update_progress*`/`monitors.rs`/`layout_apply.rs`/`hotkey_probe.rs`/`i18n\`/`icon.rs`/`shortcut.rs`/`w32*`；macOS 专属 `macos\` |
| 面板结构 | 4 个标签页（常规 / 布局 / 外观 / 高级），9 个分组框按页归属：常规=拖动与吸附+窗口行为；布局=布局切换+布局；外观=外观+布局名标签；高级=编辑器热键+排除的应用+其它 |
| 配置文件 | `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\settings.json` |
| 配置键数 | 43（写回保持 43 不变，少于 43 说明写坏了） |
| 面板控件 | 25 个开关 + 6 个颜色取色器 + 5 个整数输入 + 滑块/排除应用/热键录制/布局列表/目标显示器下拉/检查更新按钮 |
| 自定义布局 | 6 个：4K竖屏 / 上方显示器 / 主显示器 / U2312HM-竖屏 / U2720Q-2 / U2790PQU竖屏 |
| 编辑器热键 | `Win + Shift + \``（`fancyzones_editor_hotkey`，win+shift+code 192） |
| 高亮不透明度 | 15 |
| 运行中进程 | `FancyZonesTray`、`FancyZonesCore`（均来自 `app\`） |
| 单元测试 | `cargo test --offline --locked`：单一库测试目标 76 passed（含 base64、验签开关、真实 RSA 验签、四场景验签演练 `update::drill_tests::prepare_verifies_signature_before_checksum`）；二进制目标 0 个 |
| 隔离冒烟 | `scripts\smoke-p2.ps1` 8/8 通过（v2.0.49 产物） |
| 显示器 | 三块，主屏 3840×2160；窗体 `CenterScreen` 可能落副屏，截图要按窗口 rect 裁 |

## 已知坑

### 构建与发布

- **源码结构与子模块**：全部模块只在 `src\lib.rs` 声明一次，两个二进制是薄入口（`main.rs` → `run_tray()`，`bin\fancyzones_core.rs` → `fzcore::app::run(&args)`），不要在 `src\` 新增超过 200 行的源码文件。
- **`#[path]` 子模块的路径与可见性**：通过 `#[path = "sub.rs"] mod sub;` 声明的子模块，其 `super::` 指向声明文件的模块而非所在目录（`fzcore\*.rs` 拆出模块内 `use super::xxx` 会报 E0432，需用 `crate::fzcore::xxx` 绝对路径）；跨子模块调用需 `pub(super)`；`#[path]` 外置测试访问私有符号用 `use super::子模块::{...}`。
- 测试外置文件（`cli_tests.rs`、`json_util_tests.rs`、`store_tests.rs`、`fzcore\*_tests.rs`、`update\*_tests.rs`）由所属模块尾部 `#[cfg(test)] #[path = "..."] mod tests;` 挂载，新增测试继续放对应 `*_tests.rs`。
- **构建前有托盘在跑就必挂**：`build.ps1` 已自动处理；若 `cargo build` 报 `target\release\.fingerprint\...\invoked.timestamp 拒绝访问`，确认无 `fancyzones|cargo|rustc` 残留进程后重试即可。
- **`build.ps1` 必须带 UTF-8 BOM**：Windows PowerShell 5.1 读无 BOM 的 UTF-8 会把中文按 GBK 解析报语法错；`scripts\package.ps1`、`scripts\sign-release.ps1`、`scripts\smoke-p2.ps1` 同需 BOM。
- **PS 5.1 `Get-ChildItem -LiteralPath ... -Include` 会失效并匹配所有文件**：清理 `*.pdb` 必须用 `-Filter '*.pdb'`（曾因此清空 `app\` 只剩 2 个文件）。
- **纯文档改动也按仓库惯例 bump patch 版本**（`Cargo.toml` / `Cargo.lock` + `app.manifest` + CHANGELOG 小节）；发布后的纯文档补记提交不 bump，避免与已发布 tag 版本错位。
- **打 tag 必须显式指定提交并先核对版本一致**：并行会话可能在构建期间提交升版（v2.0.43 标签曾落错提交致 CI 版本校验失败）；用 `git tag -a vX.Y.Z <commit>`，推送前用 `git rev-parse vX.Y.Z^{commit}` 与 `Cargo.toml` 核对。
- **GitHub 上传 Release 资产用 `uploads.github.com`**：`POST https://uploads.github.com/repos/<owner>/<repo>/releases/<id>/assets?name=<文件名>`（`api.github.com` 上传返回 404）；替换同名资产需先 `DELETE /releases/assets/<id>`；返回的 `digest` 可用于核对本地哈希。
- **更新签名验签坑**：① `windows 0.62` 需启用已有 crate 的 `Win32_Security_Cryptography` feature；② DER SubjectPublicKeyInfo 不能直接强转 `CERT_PUBLIC_KEY_INFO`（会 ACCESS_VIOLATION），须 `CryptDecodeObjectEx(X509_PUBLIC_KEY_INFO)` 解码后再 `CryptImportPublicKeyInfo`；③ OpenSSL `dgst -sign` 的 RSA 签名字节序与 CryptoAPI `CryptVerifySignatureW` 相反，验签前须反转；④ 本机补齐 `-standalone.zip` 后必须运行 `scripts\sign-release.ps1` 重签并替换 `SHA256SUMS.txt` 与 `.sig`，否则客户端验签失败。

### CLI 与配置写入

- **CLI 输出在 PowerShell 里抓不到**：外壳是 GUI 子系统进程（`windows_subsystem = "windows"`），`$x = exe --get`、`exe --get > file` 都会得到空串/0 字节。脚本化取值用 `cmd /c "exe --get > file"` 或 `Start-Process -Wait -RedirectStandardOutput`（两个重定向必须指向不同文件）；读子进程 UTF-8 输出用 `Get-Content -Encoding UTF8`。
- **CLI 恒返回 0**：判断成败只能看输出内容。
- **Windows CLI 分流**：`--set` / `--get` / `--sethotkey` / `--layouts` / `--check-update` 由托盘 `FancyZonesTray.exe` 的 `cli::run` 处理；`--version` / `--dump-zones` / `--zone-at` 由本体 `FancyZonesCore.exe` 的 `diag::run` 处理；给 `FancyZonesCore.exe` 传 `--set` 会落回常驻消息循环不退出。
- **写 `settings.json` 必须走 `store::Store`**：它负责 `.bak`、校验写盘、保留未知键（`properties.<id>.value` 包装）；主文件损坏自动从 `.bak` 恢复并写回，双损坏时 `load_error` 记录原因且 `save` 拒绝覆盖。
- **写 `applied-layouts.json` 必须复制覆盖而不是 `rename`**（不触发本体 FileWatcher 热加载）；统一走 `store::write_verified` / `replace_verified`；`type`/`zone-count`/`sensitivity-radius` 与布局不一致时本体静默回落默认布局，写后回读校验不可省。
- **进程名匹配要兼容 `.exe`**：`PROCESSENTRY32W.szExeFile` 含扩展名，按名查/杀统一走 `platform::exe_name_matches`。
- **测试要用 `FANCYZONES_CONFIG_DIR`**：指到 `.tmp\config-test\` 副本，测完清理；动自启前备份 `FancyZones.lnk`，测完还原（同机只能有一个托盘，互斥量 `Local\FancyZonesTray_SingleInstance`）。

### 面板与多语言

- **面板 Win32 坑**：分组框会盖住后建复选框（要 `SetWindowPos HWND_BOTTOM`）；滚动容器不能 `WS_CLIPCHILDREN`，否则残影；`WM_CTLCOLORSTATIC` 必须 `OPAQUE`，否则表头叠字；`WS_EX_COMPOSITED` 会毁 `SysListView32` 渲染；多行 Edit 只认 `\r\n`。
- **控件都挂在 `FZScroll` 下，通知必须由 `scroll_proc` 转发给主窗体**：`WM_COMMAND` / `WM_NOTIFY` / `WM_HSCROLL` / `WM_DIRTY` 需 `SendMessageW(parent, …)` 转交 `form_proc`，否则取色器、套用按钮、列表双击/灰显、编辑框脏标记与滑块标签同步全部失效。
- **控件 ID 区间**：取色按钮 `ID_COLOR_BASE=160+下标`、整数框 `ID_INT_BASE=170+下标`、开关 `ID_TOGGLE_BASE=200+下标`；新增同类控件沿用并在 `form_proc` 的 `WM_COMMAND` 加分支。
- **界面文案一律走 `i18n::t` / `i18n::tf`**（`src\i18n\`）：可见文案必须在 `zh_cn/zh_tw/en/ja.rs` 四表同时补键，键集一致性测试会拦截缺漏；`FANCYZONES_LANG=zh-CN|zh-TW|en-US|ja-JP` 可覆盖，切换后需重启托盘。
- **Windows LANGID 不是两个字节**：`MAKELANGID(p, s) = (s << 10) | p`；按高低字节拆会把 zh-TW 误判成简中。
- **热键冲突预检对「当前配置相同」放行**：`check_change` 先比较 `current`，相同直接通过。
- **Win 键不在键盘消息修饰位里**：要用 `GetAsyncKeyState` 查 `VK_LWIN/VK_RWIN`。
- **面板连续编辑保存后整数框回写会触发 EN_CHANGE**：`Form::save` 先写 colors/ints 再 `store.save()` 成功时统一清 `dirty`，顺序不要调换。
- **真实 `settings.json` 已含完整 43 键**（其中 `fancyzones_zoneColor=#F5FCFF` 不是默认值）：面板从 `Store` 读现值再写回，验收断言键数仍 43、操作项按预期变化、其余不变。

### 应用内更新

- Windows 只认完整独立版资产 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`；旧无版本号 `fancyzones-standalone.zip` 与 CI 外壳小归档都不会被选中。
- 发布构建仅允许 HTTPS 更新地址；本地 `FANCYZONES_UPDATE_URL=http://...` 端到端测试需同时设置 `FANCYZONES_UPDATE_ALLOW_INSECURE=1`（debug 构建自动放行 HTTP）。Windows 生产强制验签 `SHA256SUMS.txt`（CryptoAPI + 内嵌公钥，见 `update\signature.rs`），验签失败或缺少 `.sig` 一律中止更新；仅 `FANCYZONES_UPDATE_ALLOW_INSECURE=1` 可跳过验签供测试。
- 更新包受 1.5 GB 体积上限、20,000 条目上限与解压后总大小限制；`tar -tf` 查路径、`tar -tvf` 拒绝符号链接/硬链接/设备，解压后再次遍历拒绝符号链接；下载大小需与 Release 声明一致。
- WinHTTP 需显式允许 302 重定向，且传给 WinHTTP 的宽字符串必须以 NUL 结尾（统一用 `platform::wide`）；`WinHttpAddRequestHeaders` 的切片不能带结尾 NUL。
- `update::feed` 的单测不能硬编码 Windows 资产名，应按 `expected_asset_name()` 断言当前平台选择结果。
- 更新助手 `--apply-update` 在 `main` 的单实例互斥量之前分流；助手等待旧 pid 退出、结束本体/编辑器后备份替换 `app` 目录并拉起新托盘；失败回滚。新托盘启动 4 秒后清理临时更新目录。
- 本地端到端可用 `FANCYZONES_UPDATE_URL` 指向 `.tmp` 下的模拟 HTTP 源（需提供 `SHA256SUMS.txt` 及已签名的 `SHA256SUMS.txt.sig`，或 debug 构建临时设 `FANCYZONES_UPDATE_ALLOW_INSECURE=1` 跳过验签）。

### 平台与工具环境

- **macOS 源码本机只能用 feature 模拟做类型级检查**：`.tmp\maccheck` 把 `cfg(windows)` / `cfg(target_os="macos")` 替换成 `cfg(feature=...)` 后会因 `link(kind="framework")` / `objc` 在 Windows 宿主链接失败（E0455 / LNK1181），需在临时副本里剥离链接属性；该检查**不等于 macOS 真机链接/运行**。
- **macOS 原生模块全部 `#[cfg(target_os = "macos")]` 门控**：Windows 本机编译不会触碰 `src\macos\`，改这些文件后必须重跑模拟检查或依赖 `macos-latest` CI；`Cargo.toml` 禁止为此引入新依赖。
- **`E:\Github\PowerToys\build-fancyzones.ps1` 的坑**：`FancyZonesEditorCommon.csproj` 路径为 `src\modules\fancyzones\FancyZonesEditorCommon\`，脚本须 BOM；PowerShell 工具直接调用 `MSBuild.exe` 会被判为 LOLBin 拦截，需通过脚本调用；`dotnet msbuild` 无法替代（vcxproj 报 MSB4278）。
- **自包含编辑器验收不需要卸载 .NET 运行时**：把 `PATH` 收窄为 `C:\Windows\System32;C:\Windows` 并清除 `DOTNET_ROOT`/`DOTNET_ROOT_X86` 即可模拟裸机。
- **Rust 本体已知实现细节**：`FancyZonesCore.exe` 日志写配置目录 `Logs\FancyZonesCore.log`；单实例互斥量 `Local\FancyZonesCore_InstanceMutex`；`windows 0.62` 的 `IsWindow` 参数是 `Option<HWND>`；`HHOOK`/`HWND` 非 `Send`，静态表存 `isize` 原始值；`RECT` 无 `width/height`，用 `fzcore::rect::RectExt`；`WINEVENT_OUTOFCONTEXT`/`WINEVENT_SKIPOWNPROCESS` 在 `UI::WindowsAndMessaging`；`editor-parameters.json` 的 `monitor-serial-number` 从 `applied-layouts.json` 设备记录补齐。
- **工具沙箱限制**：PowerShell 工具里 `Add-Type`、`New-Object -ComObject WScript.Shell` 可能被拦截；从 Bash 工具调用 `powershell`/`pwsh` 会被策略直接拦截（含 `build.ps1`）；Git Bash 调 `cmd /c` 会被路径转换破坏，须写 `cmd //c`。
- **端到端测面板用 `.tmp` 配置副本 + 单独结束新拉起的本体**：`FANCYZONES_CONFIG_DIR=.tmp\...` 启动 `app\FancyZonesTray.exe --settings` 会拉起 `app\FancyZonesCore.exe`（继承配置目录环境变量）；先记进程快照，测完结束新增 PID。面板控件查找：顶层类 `FancyZonesSettingsWnd`、热键框类 `FZHotkey`、保存按钮 `Button` + `GetDlgCtrlID==100`；冲突提示是面板进程的 `#32770` 窗口。
- **本机网络**：直连 GitHub 常超时，推拉需代理 `http://192.168.10.100:20172`（`git -c http.proxy=... -c https.proxy=...` 临时传入，不改 git config）；cargo 一律加 `--offline`，禁止引入新 crate。

## 下一步

- **T-18 发布前置（代码已完成，v2.0.49 待发布）**：把 `.tmp\signing\update-signing-key.pem` 移到安全位置并配置 GitHub Secret `UPDATE_SIGNING_KEY`，再打 `v2.0.49` tag；CI 发布后重跑 `build.ps1` 生成 `dist\FancyZonesTray-v2.0.49-windows-x64-standalone.zip` 上传，并运行 `scripts\sign-release.ps1 -Version 2.0.49` 重签 `SHA256SUMS.txt` 与 `.sig`。
- **T-13 / T-1 人工真机验收（自动化部分已完成）**：隔离配置探针已验证拖拽覆盖层显隐、窗口透明/还原、松手吸附、`Win+Right` 键盘吸附、同分区 `Win+PageDown` 切换、`restoreSize`、运行中套用布局热加载与 `--restore-applied` 回滚；剩覆盖层高亮随光标切换的目视确认与换分辨率/显示接口后复测。
- **T-10（macOS 原生界面与吸附后端）**：代码已完成，等待 `macos-latest` CI 获得 runner（含辅助功能授权、拖窗吸附、`objc_msgSend` 结构体 ABI 确认）。
- **T-11（Linux 原生界面与吸附后端）**：待提供 Linux 桌面环境（X11/Wayland）与工具链后再启动。

## 待用户决策

- 是否在配置 `UPDATE_SIGNING_KEY` Secret 后通知打 `v2.0.49` tag 发布。
- 私钥 `.tmp\signing\update-signing-key.pem` 的长期保存位置（`.tmp\` 会话结束即清，须移出并配置 GitHub Secret）。
- 旧运行目录 `E:\Github\powertoys-fancyzones\app\`：已确认保留不动；旧 `legacy\csharp\` 已删除（v2.0.12）。
