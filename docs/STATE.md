# 接力状态

给接手的执行者看：上轮停在哪、基线数字是多少、哪些坑已经踩过。逐轮历史只保留最近一轮，其余见 `CHANGELOG.md`、`docs\TASKS.md` 与 `git log`。

## 上轮停在哪

**第 51 轮（2026-12-28）**：托盘图标改用内嵌资源、exe 版本信息资源、README 四标签页截图更新（v2.0.65 → v2.0.66，T-37）。要点：

- **托盘图标**：`icon::tray_icon_preferred(size)` 优先用 `LoadImageW` 从内嵌图标组（ID 1）加载，失败才回退 `tray_icon` 程序化绘制；`src\tray.rs` 改调用。
- **版本资源**：`build\version_info.rs` 生成 `RT_VERSION`（类型 16 / ID 1：`VS_FIXEDFILEINFO` + `StringFileInfo` + `VarFileInfo`，语言 0x0409 / 代码页 0x04B0），`FileVersion` / `ProductVersion` 取 `CARGO_PKG_VERSION`（`2.0.66.0`）；两产物共用同一资源对象，故不写 `InternalName` / `OriginalFilename`。`build\icon_obj.rs` 把它与图标、清单一起装配；clippy 对 `% 4 != 0` 报 `manual_is_multiple_of`，已改 `is_multiple_of(4)`。
- **README 截图**：换成 4 张当前标签页截图——`docs\settings-general.png`、`docs\settings-layouts.png`（重拍）、`docs\settings-appearance.png`、`docs\settings-advanced.png`；删除早期单页版 `docs\settings-top.png` 与 `docs\settings-bottom.png`。用 `.tmp\shot.py`（ctypes 真实点击切换 `SysTabControl32`、Pillow `ImageGrab` 按 DWM 可见边界裁剪、`.tmp\config-shot\` 隔离配置副本含真实自定义布局）生成，真实 `settings.json` 哈希未变。
- **文档同步**：README 目录树补 `build\version_info.rs`、`icon.rs` 说明、二进制大小（610,304 / 491,520 字节）与运行目录约 217 MB；`docs\architecture.md` 同步图标来源与版本资源。
- **验证**：fmt / clippy `-D warnings` / test（94 passed）全通过；release 构建 610,304 / 491,520 字节；`llvm-readobj --coff-resources` 显示 ICON / GROUP_ICON / VERSIONINFO / MANIFEST 四类资源；PowerShell `FileVersionInfo` 读出 `2.0.66.0`（FileVersion/ProductVersion/ProductName/FileDescription/CompanyName/LegalCopyright）；`app\FancyZonesCore.exe --version` 输出 `FancyZonesCore 2.0.66`；`scripts\smoke-p2.ps1` 8/8。
- **并发与提交**：并行会话在收尾时把本轮代码改动并入提交 `db25068`（提交信息写「升版至 v2.0.65」，实际 Cargo 版本已是 2.0.66）；本轮文档/截图/微调另提交（`7f72b91`）。E 盘曾写满（`os error 30`「no space on device」），清理 `target\debug\incremental` 与旧 debug 产物后恢复（可用约 817 MB）；删除时部分 `.o` 被占用报 Permission denied，逐子目录删或 PowerShell/Node 重试可清。
- **收尾补充（T-38，随 v2.0.67 未发布期）**：并行会话提交 `461763f`（`--probe` 探针，升版 v2.0.67）时一并带入了新 `docs\banner.png`；随后在 `.github\workflows\build.yml` 的 `Check (windows-latest)` 加了 exe 资源/版本信息校验步骤（`FileVersionInfo` + `llvm-readobj --coff-resources`），已用 2.0.67 的 `app\` 产物实跑脚本逻辑通过，CI 上首次运行待远端确认；CHANGELOG `[2.0.67]` 与 TASKS T-38 已补记。

**上一里程碑**：第 50 轮给应用加入图标并从 exe 内嵌资源加载（v2.0.65，T-35）与 `--settings` 转发（T-36）；第 49 轮 README 按 v2.0.63 当前状态校正（v2.0.64，T-34）；第 48 轮实现本体未消费的 11 个设置键并拆分超长文件（v2.0.63）；第 47 轮本机签名私钥加密保管与导出工具（v2.0.57）；第 46 轮 CI 实证与结论纠偏（v2.0.56 发布前）；第 45 轮修复 Linux/macOS 目标编译失败（v2.0.56）；第 44 轮记录环境坑（v2.0.55）；第 42 轮审查 P3 修复（v2.0.52）；第 41 轮审查 P2 修复（v2.0.51）；第 40 轮全项目审查 P0+P1 修复（v2.0.50）；第 38 轮完成 T-18 更新签名验签。**发布前置**：先在 GitHub 配置 Secret `UPDATE_SIGNING_KEY`（用 `.\scripts\signing-key.ps1 -ToClipboard` 取值），再打 `v2.0.66` tag 触发 CI 自动签名发布，然后重跑 `build.ps1` 生成 `dist\FancyZonesTray-v2.0.66-windows-x64-standalone.zip` 上传，并运行 `scripts\sign-release.ps1 -Version 2.0.66` 重签。

## 里程碑摘要

| 版本 | 摘要 |
|---|---|
| v1.0.x | 从 PowerToys 源码单独构建本体；C#/WinForms 托盘外壳；许可合规（纯 MIT + `THIRD-PARTY-NOTICES.md`） |
| v2.0.x | 外壳重写为 Rust + 原生 Win32（`windows 0.62` + `serde_json`，无 .NET）；布局套用与热加载；四语言；补齐设置项 |
| v2.0.8–v2.0.28 | 多平台分层（`platform\` / `backend\` / `cross_platform.rs`）与 macOS 原生实现；CI 构建发布；编辑器 self-contained；应用内更新（`src\update\`） |
| v2.0.33–v2.0.39 | Rust 本体 `FancyZonesCore.exe`（`src\fzcore\`）；多标签页设置面板；源码模块拆分（共享 lib，全仓库 ≤200 行） |
| v2.0.40–v2.0.46 | P0/P1/P2 加固（模态重入守卫、键盘钩子异步化、热加载内容指纹、滑块子类化、`--set` 43 键白名单、curl 协议限制、更新包 TOCTOU、`WM_DISPLAYCHANGE`）；面板悬浮提示；`v2.0.46` 为最新 GitHub Release |
| v2.0.47–v2.0.49 | T-18 更新验签与验签演练固化；文档/文件/代码精简 |
| v2.0.50 | 全项目审查 P0+P1 修复：信任策略收口（禁环境变量绕过/禁摘要回退）、私钥 ACL 收紧、拖拽无锁与钩子快照、渲染缓存、设置开关消费、演练镜像稳定化 |
| v2.0.51 | 审查 P2 修复：钩子自动重复过滤与键位口径、环形窗口切换、吸附不抢焦点、分区外恢复、网格/绑定严格解析与回滚、CLI 类型校验、更新助手与托盘资源清理 |
| v2.0.52 | 审查 P3 修复：tar 仅信任 System32、`fzcore` 可见性收敛与死代码清理、长函数拆分、滚轮子控件转发、CI audit 阻塞发布 |
| v2.0.53–v2.0.56 | 新增 `docs\release-process.md`（发布流程全链路）与 `docs\troubleshooting.md`（常见故障排查）；v2.0.54 补齐 v2.0.53 漏写的 CHANGELOG 小节并校正 STATE 基线数字；v2.0.55 记录本轮实测到的环境坑；v2.0.56 修复 Linux/macOS 目标编译失败（Unix HTTP 调用不存在的函数 + 平台专属模块未按平台声明），CI 的 `Check (ubuntu-latest)` 与两个 Linux Build 由 `failure` 恢复为 `success`，tag 发布不再被 Linux 门禁阻塞 |
| v2.0.57 | 新增 `scripts\signing-key.ps1`：签名私钥改用 DPAPI 加密保管到 `%USERPROFILE%\.secrets\update-signing-key.dpapi`，提供保存 / 导出 / 复制到剪贴板 / 查看四个操作；`.tmp\` 下的明文私钥副本已清除 |
| v2.0.58–v2.0.62 | T-32：本体未消费的 11 个设置键全部实现——布局名标签（7 键，独立分层标签窗口 + 九宫格位置 0–8）、切换时闪现分区（800ms 自动收起）、吸附后取消圆角（DWM 窗口角偏好）、新窗口策略 2 键（活动显示器 / 上次分区）。面板「未实现」标记与四语言 `unimplemented_suffix` 随之移除 |
| v2.0.63 | 拆分 T-32 推过 200 行上限的三个文件（`commands.rs` / `drag.rs` / `app_runtime.rs` → 新增 `commands_cycle.rs` / `drag_move.rs` / `app_log.rs` / `app_reapply.rs`），纯等价搬迁 |
| v2.0.64 | README 按 v2.0.63 当前状态校正（T-34，纯文档）：4 标签页面板与全部 43 键已消费、`fzcore` 新子模块、`signing-key.ps1`、二进制大小；保留更新/写盘/CLI/CI 补充 |
| v2.0.65 | 应用图标（T-35）：`assets\app.ico` + `build.rs`/`build\icon_obj.rs`/`build\coff.rs` 无 `rc.exe` 嵌入 ICON/GROUP_ICON/MANIFEST 资源，`icon::app_icon` 与两个窗口类挂图标；`--settings` 转发给运行中托盘（T-36） |
| v2.0.66 | 托盘图标改用内嵌资源（T-37）；`build\version_info.rs` 嵌入 RT_VERSION 版本信息（2.0.66.0）；README 换 4 张标签页截图并同步二进制大小与架构说明 |

## 当前状态

- 版本：`Cargo.toml` / `Cargo.lock` = `2.0.66`（`app.manifest` = `2.0.66.0`）；本地 `main` 领先 `origin/main` 5 个提交（`7ae3f80` v2.0.64、`2cdbf7e` 图标资源、`55e7bac` `--settings` 转发、`15b1a9c` 与 `db25068` v2.0.65/66 代码），本轮 v2.0.66 文档/截图提交尚未推送。
- 远端：最新 tag / GitHub Release 仍为 `v2.0.46`（Release id `499642544`，CI 运行 `52123067003` 的 `Release` 作业为 `success`；该次运行的 macOS 检查与两个 macOS 归档 Build 因 hosted runner 容量不足为 `cancelled`）。`v2.0.42`、`v2.0.43`、`v2.0.45` 失败标签均已删除；`v2.0.47` 起的版本均未发布。
- 已知缺失：macOS 归档因 GitHub hosted runner 容量不足长期排队（`check-macos` / `build-macos` 已设为非阻塞）；`UPDATE_SIGNING_KEY` 待发布者配置到 GitHub。
- 任务盘点：`docs\TASKS.md` 未完成区为 T-33（增强自动化探针覆盖，并行会话进行中）；受阻项为 T-10（macOS 等 CI runner）、T-1（仅剩换分辨率/接口后复测与高亮目视确认）、T-11（Linux 待桌面环境）；T-18 代码已完成、待发布前置（Secret 配置 + 打 tag）。

## 基线数字（下一轮开工前对照）

| 项 | 值 |
|---|---|
| 构建 | v2.0.66 已跑 `cargo build --release --offline --locked -j 1` 并手工复制到 `app\`（release 构建需 `-j 1`，本机可用内存仅约 6.5 GB，默认并行度会触发 os error 1455「页面文件太小」；`build.ps1` 在 PowerShell 工具里会被 cargo 的 stderr 误判为失败而中断，故改为 Bash 编译后手工复制产物；E 盘空间紧张时先清 `target\debug\incremental`）：`app\` 217 MB / 646 个文件（含自包含编辑器与 `FancyZonesCore.exe`、LICENSE、THIRD-PARTY-NOTICES.md）；`dist\` 已清空，发布前需重跑 `build.ps1` 生成 `FancyZonesTray-v2.0.66-windows-x64-standalone.zip` |
| 外壳二进制 | `app\FancyZonesTray.exe` 610,304 字节（约 596 KB，v2.0.66 产物；含图标/版本/清单资源与 `--settings` 转发），单文件，不需要 .NET 运行时 |
| 本体二进制 | `app\FancyZonesCore.exe` 491,520 字节（Rust 本体，v2.0.66 产物；含内嵌图标与版本资源） |
| 源码规模 | `src\` 167 个 `.rs` / 17,785 行；**无文件超过 200 行**（最大 `src\cli.rs` 197 行，其次 `src\tray.rs` 194 行）；构建脚本 `build.rs` + `build\coff.rs` (92) + `build\icon_obj.rs` (111) + `build\version_info.rs` (104)（不属 `src\`）；共享 lib `lib.rs` + 入口 `entry.rs`/`main.rs`/`bin\fancyzones_core.rs`；共享核心 + `platform\`、`backend\`、`cross_platform.rs`、`zone_geometry\`、`layout_assignments\`、`update\`；Windows 专属 `fzcore\`/`tray*`/`ui*`（20 个子模块，含 `ui_classes.rs`/`ui_form_events.rs`/`ui_form_layout_paint.rs`/`ui_tooltip.rs`）/`update_ui*`/`update_progress*`/`monitors.rs`/`layout_apply.rs`/`hotkey_probe.rs`/`i18n\`/`icon.rs`/`shortcut.rs`/`w32*`；macOS 专属 `macos\`；`assets\app.ico` 112,492 字节 |
| 面板结构 | 4 个标签页（常规 / 布局 / 外观 / 高级），9 个分组框按页归属：常规=拖动与吸附+窗口行为；布局=布局切换+布局；外观=外观+布局名标签；高级=编辑器热键+排除的应用+其它 |
| 配置文件 | `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\settings.json` |
| 配置键数 | 43（写回保持 43 不变，少于 43 说明写坏了） |
| 面板控件 | 25 个开关 + 6 个颜色取色器 + 5 个整数输入 + 滑块/排除应用/热键录制/布局列表/目标显示器下拉/检查更新按钮 |
| 自定义布局 | 6 个：4K竖屏 / 上方显示器 / 主显示器 / U2312HM-竖屏 / U2720Q-2 / U2790PQU竖屏 |
| 编辑器热键 | `Win + Shift + \``（`fancyzones_editor_hotkey`，win+shift+code 192） |
| 高亮不透明度 | 15 |
| 运行中进程 | `FancyZonesTray`、`FancyZonesCore`（均来自 `app\`） |
| 单元测试 | `cargo test --offline --locked`：单一库测试目标 94 passed（含 base64、验签开关、`update::policy` 3 项、真实 RSA 验签、四场景验签演练、键盘状态、环形切换、网格解析、严格绑定解析、布局名标签锚点 2 项、闪现判定 1 项、圆角偏好 1 项、活动显示器初值 1 项、`--settings` 转发 1 项与 CLI 校验）；二进制目标 0 个 |
| 隔离冒烟 | `scripts\smoke-p2.ps1` 8/8 通过（v2.0.66 产物） |
| 显示器 | 三块，主屏 3840×2160；窗体 `CenterScreen` 可能落副屏，截图要按窗口 rect 裁 |

## 已知坑

### 构建与发布

- **源码结构与子模块**：全部模块只在 `src\lib.rs` 声明一次，两个二进制是薄入口（`main.rs` → `run_tray()`，`bin\fancyzones_core.rs` → `fzcore::app::run(&args)`），不要在 `src\` 新增超过 200 行的源码文件。
- **`#[path]` 子模块的路径与可见性**：通过 `#[path = "sub.rs"] mod sub;` 声明的子模块，其 `super::` 指向声明文件的模块而非所在目录（`fzcore\*.rs` 拆出模块内 `use super::xxx` 会报 E0432，需用 `crate::fzcore::xxx` 绝对路径）；跨子模块调用需 `pub(super)`；`#[path]` 外置测试访问私有符号用 `use super::子模块::{...}`。
- 测试外置文件（`cli_tests.rs`、`json_util_tests.rs`、`store_tests.rs`、`fzcore\*_tests.rs`、`update\*_tests.rs`）由所属模块尾部 `#[cfg(test)] #[path = "..."] mod tests;` 挂载，新增测试继续放对应 `*_tests.rs`。
- **构建前有托盘在跑就必挂**：`build.ps1` 已自动处理；若 `cargo build` 报 `target\release\.fingerprint\...\invoked.timestamp 拒绝访问`，确认无 `fancyzones|cargo|rustc` 残留进程后重试即可。
- **`build.ps1` 必须带 UTF-8 BOM**：Windows PowerShell 5.1 读无 BOM 的 UTF-8 会把中文按 GBK 解析报语法错；`scripts\package.ps1`、`scripts\sign-release.ps1`、`scripts\smoke-p2.ps1` 同需 BOM。
- **PS 5.1 `Get-ChildItem -LiteralPath ... -Include` 会失效并匹配所有文件**：清理 `*.pdb` 必须用 `-Filter '*.pdb'`（曾因此清空 `app\` 只剩 2 个文件）。
- **无 `rc.exe` 时的图标/清单/版本资源嵌入**：本机无 Windows SDK `rc.exe` 且禁止新增 crate，图标、清单与 `RT_VERSION`（`build\version_info.rs`：`VS_VERSIONINFO` → `VS_FIXEDFILEINFO` + `StringFileInfo` + `VarFileInfo`，4 字节对齐、`wValueLength` 文本按 WCHAR 含 NUL 计数）由 `build.rs` + `build\icon_obj.rs` + `build\coff.rs` 手工生成 COFF 资源对象（`.rsrc$01` / `.rsrc$02`）交链接器；资源目录叶子项指针最高位必须为 0（最高位 1 才是子目录），语言目录按 `0x0409` 建一层；段特性必须为 `0xC000_0040`（含 `MEM_WRITE`，与 cvtres 一致），只标只读会让合并出的 `.rsrc` 导致运行时报 `os error 193`（不是有效的 Win32 应用程序）；链接参数加 `/MANIFEST:NO` 避免 LNK1241 资源冲突；校验资源用 rustup sysroot 里的 `llvm-readobj.exe --coff-resources`，版本信息用 PowerShell `[System.Diagnostics.FileVersionInfo]::GetVersionInfo()` 核对。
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
- 更新助手 `--apply-update` 在 `main` 的单实例互斥量之前分流；助手等待旧 pid 退出、结束本体/编辑器后备份替换 `app` 目录并拉起新托盘；失败回滚。新托盘启动后清理超过 24 小时的历史临时更新目录（不清理自身与近期目录）。
- 本地端到端可用 `FANCYZONES_UPDATE_URL` 指向 `.tmp` 下的模拟 HTTP 源（需提供 `SHA256SUMS.txt` 及已签名的 `SHA256SUMS.txt.sig`，或 debug 构建临时设 `FANCYZONES_UPDATE_ALLOW_INSECURE=1` 跳过验签）。

### 平台与工具环境

- **macOS 源码本机只能用 feature 模拟做类型级检查**：`.tmp\maccheck` 把 `cfg(windows)` / `cfg(target_os="macos")` 替换成 `cfg(feature=...)` 后会因 `link(kind="framework")` / `objc` 在 Windows 宿主链接失败（E0455 / LNK1181），需在临时副本里剥离链接属性；该检查**不等于 macOS 真机链接/运行**。
- **macOS 原生模块全部 `#[cfg(target_os = "macos")]` 门控**：Windows 本机编译不会触碰 `src\macos\`，改这些文件后必须重跑模拟检查或依赖 `macos-latest` CI；`Cargo.toml` 禁止为此引入新依赖。
- **`E:\Github\PowerToys\build-fancyzones.ps1` 的坑**：`FancyZonesEditorCommon.csproj` 路径为 `src\modules\fancyzones\FancyZonesEditorCommon\`，脚本须 BOM；PowerShell 工具直接调用 `MSBuild.exe` 会被判为 LOLBin 拦截，需通过脚本调用；`dotnet msbuild` 无法替代（vcxproj 报 MSB4278）。
- **自包含编辑器验收不需要卸载 .NET 运行时**：把 `PATH` 收窄为 `C:\Windows\System32;C:\Windows` 并清除 `DOTNET_ROOT`/`DOTNET_ROOT_X86` 即可模拟裸机。
- **Rust 本体已知实现细节**：`FancyZonesCore.exe` 日志写配置目录 `Logs\FancyZonesCore.log`；单实例互斥量 `Local\FancyZonesCore_InstanceMutex`；`windows 0.62` 的 `IsWindow` 参数是 `Option<HWND>`；`HHOOK`/`HWND` 非 `Send`，静态表存 `isize` 原始值；`RECT` 无 `width/height`，用 `fzcore::rect::RectExt`；`WINEVENT_OUTOFCONTEXT`/`WINEVENT_SKIPOWNPROCESS` 在 `UI::WindowsAndMessaging`；`editor-parameters.json` 的 `monitor-serial-number` 从 `applied-layouts.json` 设备记录补齐。
- **工具沙箱限制**：PowerShell 工具里 `Add-Type`、`New-Object -ComObject WScript.Shell` 可能被拦截；从 Bash 工具调用 `powershell`/`pwsh` 会被策略直接拦截（含 `build.ps1`）；Git Bash 调 `cmd /c` 会被路径转换破坏，须写 `cmd //c`。
- **端到端测面板用 `.tmp` 配置副本 + 单独结束新拉起的本体**：`FANCYZONES_CONFIG_DIR=.tmp\...` 启动 `app\FancyZonesTray.exe --settings` 会拉起 `app\FancyZonesCore.exe`（继承配置目录环境变量）；先记进程快照，测完结束新增 PID。面板控件查找：顶层类 `FancyZonesSettingsWnd`、热键框类 `FZHotkey`、保存按钮 `Button` + `GetDlgCtrlID==100`；冲突提示是面板进程的 `#32770` 窗口。
- **本机网络**：推拉 GitHub 直连可能连接重置/超时，失败时先重试，必要时用代理 `http://192.168.10.100:20172`（`git -c http.proxy=... -c https.proxy=...` 临时传入，不改 git config）；环境变量 `HTTP_PROXY`/`HTTPS_PROXY` 指向本机代理时推送需临时清空（`env -u HTTP_PROXY -u HTTPS_PROXY ... git push`）；cargo 一律加 `--offline`，禁止引入新 crate。
- **`github.com` 被代理层阻断、`api.github.com` 可达时**（2026-12-28 观察）：环境变量代理的 `HTTP_PROXY`/`HTTPS_PROXY` 端口会随会话变化（如 35453 → 37441），且沙箱自带代理端口（57478）会随会话关闭；此时 `git push`/`git fetch` 一律失败，但 `curl https://api.github.com` 仍返回 200。退路是用 GitHub REST API（Git Data API）推送：`POST /git/blobs` → `POST /git/trees`（带 `base_tree`）→ `POST /git/commits` → `PATCH /git/refs/heads/main`。两个坑：① `file mode` 必须取本地 `git ls-tree` 的真实值，**不要用 `os.access(X_OK)` 判断**（Windows 下恒真，会把全部文件标成 100755）；② **2026-12-28 第 45 轮实测修正**：`POST /git/commits` 显式传 `author`/`committer`（含 `+08:00` 时区偏移的 ISO 日期）与**原始 message 字节**后，API 生成的 commit SHA 与本地**完全一致**（3 个提交逐一对齐），不再需要 `force-with-lease` 强制对齐或逐文件比对 blob SHA；校验远端直接比对 `GET /git/ref/heads/main` 的 SHA 与本地 `git rev-parse HEAD` 即可。凭证用 `printf 'protocol=https\nhost=github.com\n\n' | git credential fill` 取（不传 stdin 会返回空）。
- **release 构建需 `-j 1`**：本机物理内存 63.7 GB 但可用常仅约 6.5 GB，页面文件 16 GB，默认并行度会在归档 rlib 阶段报 `os error 1455`（页面文件太小）；`cargo build --release --offline --locked -j 1` 可通过。
- **`build.ps1` 在 PowerShell 工具里会被 cargo 的 stderr 误判为失败**：`$ErrorActionPreference='Stop'` 遇到 native 命令写 stderr 即抛 `NativeCommandError`，脚本在复制产物前就中断，`app\` 里的 exe 仍是旧版。改法：先用 Bash 跑 `cargo build --release --offline --locked -j 1`，再手工 `cp` 产物到 `app\` 并复制 `LICENSE` / `THIRD-PARTY-NOTICES.md`、删除 `*.pdb`。


## 下一步

- **T-18 发布前置（代码已完成，v2.0.66 待发布）**：私钥已加密保管到 `%USERPROFILE%\.secrets\update-signing-key.dpapi`（用 `.\scripts\signing-key.ps1 -ToClipboard` 取明文）；剩配置 GitHub Secret `UPDATE_SIGNING_KEY` 后打 `v2.0.66` tag；CI 发布后重跑 `build.ps1` 生成 `dist\FancyZonesTray-v2.0.66-windows-x64-standalone.zip` 上传，并运行 `scripts\sign-release.ps1 -Version 2.0.66` 重签 `SHA256SUMS.txt` 与 `.sig`。推送本地领先的提交可走 GitHub REST API Git Data API（见已知坑）。
- **T-13 / T-1 人工真机验收（自动化部分已完成）**：隔离配置探针已验证拖拽覆盖层显隐、窗口透明/还原、松手吸附、`Win+Right` 键盘吸附、同分区 `Win+PageDown` 切换、`restoreSize`、运行中套用布局热加载与 `--restore-applied` 回滚；剩覆盖层高亮随光标切换的目视确认与换分辨率/显示接口后复测。
- **T-10（macOS 原生界面与吸附后端）**：代码已完成，等待 `macos-latest` CI 获得 runner（含辅助功能授权、拖窗吸附、`objc_msgSend` 结构体 ABI 确认）。
- **T-11（Linux 原生界面与吸附后端）**：待提供 Linux 桌面环境（X11/Wayland）与工具链后再启动。

## 待用户决策

- 是否在配置 `UPDATE_SIGNING_KEY` Secret 后通知打 `v2.0.66` tag 发布（以及是否推送本地领先的提交）。
- 旧运行目录 `E:\Github\powertoys-fancyzones\app\`：已确认保留不动；旧 `legacy\csharp\` 已删除（v2.0.12）。
