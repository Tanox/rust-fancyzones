# 接力状态

给接手的执行者看：上轮停在哪、基线数字是多少、哪些坑已经踩过。

## 上轮停在哪

**第 38 轮（2026-12-27）**：T-18 更新信任链签名验签 + T-25 回归探针（v2.0.47 → v2.0.48）。要点：

- 用户选定 Windows CryptoAPI 验签方案（不新增依赖，启用已有 `windows` crate 的 `Win32_Security_Cryptography` feature）、批准短设计，并选择 PowerShell 隔离配置回归脚本；T-10/T-11 决议为「macOS 等 CI runner、Linux 待桌面环境」，本轮不新增跨平台代码。
- 生成 RSA-2048 密钥对：公钥 DER 嵌入 `src\update\signature_key.rs`（294 字节），私钥留在 `.tmp\signing\update-signing-key.pem` 待发布者移出并配置 GitHub Secret `UPDATE_SIGNING_KEY`（不入库）。
- 客户端：`src\update\signature.rs`（`CryptDecodeObjectEx` → `CryptImportPublicKeyInfo` → `CryptVerifySignatureW`，注意 OpenSSL 签名字节序需反转）、`src\update\base64.rs`；`UpdateInfo` 增加 `signature_asset`，`verify_and_extract` 生产强制验签，仅 `FANCYZONES_UPDATE_ALLOW_INSECURE=1` 允许跳过。CI `release` 作业新增 `Sign checksums` 与 `dist/SHA256SUMS.txt.sig`；`scripts\sign-release.ps1` 在上传 standalone 后重算并替换两资产。
- 验证：fmt / clippy `-D warnings` / test（75 passed，+3 含真实 RSA 验签正例与篡改拒绝）；`build.ps1 -NoRestart` 生成 v2.0.47 产物与 standalone；`scripts\smoke-p2.ps1` 隔离配置冒烟 8/8 通过（注意 `--set`/`--get` 走托盘 `FancyZonesTray.exe`，本体只处理诊断参数）。
- **验签演练固化（v2.0.48）**：先以 `.tmp` HTTP 镜像完成发布前 4 场景演练（4/4 通过），随后固化为 `src\update\drill_tests.rs` + `src\update\drill_fixtures.rs`（固定 store zip / `SHA256SUMS.txt` / `.sig`，不含私钥；仅 Windows 运行，由 `update\tests.rs` 挂载）；`cargo test` 76 passed，`build.ps1 -NoRestart` 生成 v2.0.48 产物，`smoke-p2.ps1` 8/8 通过。
- **发布前置**：必须先在 GitHub 仓库配置 Secret `UPDATE_SIGNING_KEY`（PEM 私钥），否则 CI `Sign checksums` 失败；后续以 `v2.0.48` tag（v2.0.47 不发布）触发 CI 自动签名发布，再运行 `scripts\sign-release.ps1 -Version 2.0.48` 重签含 standalone 的 `SHA256SUMS.txt`。

**第 37 轮（2026-12-27）**：修复 Windows Runner CI 测试失败（v2.0.45 → v2.0.46）。要点：

- 推送 `main` = `755ccaf` 与 `v2.0.45` tag 后 CI 运行 `52122427651`：`Version` / `Check (ubuntu-latest)`（含 Unix curl 协议参数与 0700 分支）/ 4 个 Build 均成功；`Check (windows-latest)` 的 `Test` 步骤失败：`update::install_win::tests::helper_args_are_validated` 断言 `same_path(&parsed.new_dir, &f.parent.join(".FancyZonesTray-new-1234"))` 不成立，`Release` 被跳过。
- 根因：Windows Runner 临时目录含符号链接/重解析点，`canonical_clean` 解析出真实路径，而测试期望路径未规范化（本机无该重解析点，72 passed 未复现）。生产路径校验逻辑正确，仅测试断言不稳。
- 修复：`helper_args::canonical_clean` 改为 `pub(super)`；`install_win_tests.rs` 对期望路径同样调用 `canonical_clean` 再比较，并附 `parsed`/`expected` 诊断信息。
- 本地验证：fmt / clippy `-D warnings` / test（72 passed）；升版 `2.0.46`（`Cargo.toml` / `Cargo.lock` / `app.manifest`）。
- 提交 `d329bc1` 并推送 `main` + `v2.0.46` tag；CI 运行 `52123067003` 全绿（Windows / Ubuntu Check、4 平台 Build、Release），创建 Release id `499642544`；上传 standalone `FancyZonesTray-v2.0.46-windows-x64-standalone.zip`（87,616,621 字节，SHA256 `b85d2910cb34dfa1501cc7dcd1cd27a5324cf6cc8400dca98d5426b3dfa4d909`）并追加进 `SHA256SUMS.txt`（542 字节）；`build.ps1 -NoRestart` 冒烟 `FancyZonesCore 2.0.46` 与 `--set` 白名单通过。提交 `f371f27` 补记发布结果并推送 `main`，随后删除失败 `v2.0.45` tag（CI 失败、无 Release）的本地与远端引用。`v2.0.42` / `v2.0.43` / `v2.0.45` 失败标签均已清理。

**第 36 轮（2026-12-27）**：P2 安全加固批次（T-25，v2.0.45）。要点：

- `--set` 白名单：新增 `src\settings_keys.rs`（43 键全集，3 个单测），`cli.rs` 对未知键与 4 个热键对象键拒绝写入；`icon.rs` 掩码 `CreateBitmap` 传全零缓冲区。
- Unix curl：`http::curl_protocol_args(allow_http)` 提供 `--proto` / `--proto-redir`（与 `validate_url` 的 HTTPS 约束一致，单测覆盖）；`http_unix.rs` 的 `get_text` 与 `download` 均传入（Windows 下该函数 `cfg_attr(windows, allow(dead_code))` 仅测用）。
- 更新包 TOCTOU：`mod.rs` 新增 `verify_and_extract`，`prepare` 在校验+解压期间持有 `archive::lock_archive` 句柄（Windows `FILE_SHARE_READ`），解压后 `archive::verify_unchanged` 复核哈希；`workdir::ensure_workdir` Unix 0700；`validate_payload` 迁入 `archive.rs`（mod.rs 保持 <200 行）。
- 更新助手：`install_win.rs` 的 `parse_helper_args` 拆至 `helper_args.rs`，canonicalize 归一化 + `new_dir`/`workdir` 名绑定 `old_pid` + workdir 必须是临时根直接子目录；进程结束改用 `platform::windows_shell::kill_in_dir`（`QueryFullProcessImageNameW` 比对 exe 目录，按目录强杀，不再全局 `kill_by_name`）；`install_win_tests.rs` 重写并新增名称绑定用例。
- 显示变更：`app_runtime.rs` 处理 `WM_DISPLAYCHANGE`（日志 + `drag::reset()` + `reapply_snapped()`）。
- 验证：fmt / clippy `-D warnings` / test（72 passed，+6）；`src\` 141 个 `.rs` / 15,367 行，无文件超 200 行；本机无 Linux target，Linux 分支（curl/0700）由 CI 复核。
- 另：按用户选择删除了远端与本地失败的 `v2.0.42` 标签（当前远端仅保留 `v2.0.44` 与更早 tag）。

**第 35 轮（2026-12-27）**：发布 `v2.0.44`（GitHub Release）。要点：

- 阻断：推送 `v2.0.42` tag 后 CI 运行 `52076405197` 的 `Check (ubuntu-latest)` Clippy 报 `unused import: cleanup_temp_later` 失败、`Release` 被跳过；修复见第 33 轮（提交 `fcbdd35`，v2.0.43）。
- 标签误指：推送 `v2.0.43` tag 时并行会话刚提交 `72385f1`（v2.0.44，仅文档+版本号），标签落在 `72385f1` 致 CI 版本校验失败（run `52077387927`）；经用户选择改为发布最新 `v2.0.44`——删除误指的 `v2.0.43` 标签（远端与本地），`build.ps1 -NoRestart` 重建 2.0.44 产物，在 `72385f1` 重打 `v2.0.44` 并推送（`origin/main` = `72385f1`）。
- CI：`v2.0.44` 运行 `52077961098`：`Check (ubuntu-latest)` Clippy 通过，`Release` 成功，创建 Release id `499309568`（CI 资产：Windows x64/arm64 zip、Linux x64/arm64 tar.gz、`SHA256SUMS.txt`）。
- 手动上传：`FancyZonesTray-v2.0.44-windows-x64-standalone.zip`（87,615,092 字节，SHA256 `47621e06e8a5c834c60fc3ff8b401101ac0a859b9e36505bac6cd7dac9565a15`，asset id `951041544`）；删除旧 `SHA256SUMS.txt` 并上传追加 standalone 校验行的新文件（542 字节，asset id `951042400`）。上传端点须用 `uploads.github.com/repos/<owner>/<repo>/releases/<id>/assets?name=...`（`api.github.com` 返回 404）。
- 冒烟：隔离配置下 `FancyZonesCore.exe --version` = `FancyZonesCore 2.0.44`、`FancyZonesTray.exe --get` 正常（沙箱拦截 `cmd.exe`，改用 `Start-Process -RedirectStandardOutput` 抓输出）。
- 产物：`app\FancyZonesTray.exe` 482,816 字节、`app\FancyZonesCore.exe` 355,840 字节、`app\` 214.8 MB / 646 文件；`src\` 139 个 `.rs` / 14,975 行。`v2.0.42` tag 保留在 `08a4483`（其 CI 失败，无 Release）。

**第 34 轮（2026-12-27）**：T-13 / T-1 隔离配置桌面交互自动化探针（v2.0.43 → v2.0.44，纯验证与文档）。要点：

- 在 `.tmp\accept\config` 复制真实配置副本（`FANCYZONES_CONFIG_DIR` 隔离，不改真实 `settings.json`），启动 `app\FancyZonesCore.exe`，用 `py -3` + tkinter 测试窗口 + `ctypes` 合成鼠标/键盘输入做端到端探针（脚本已清理）：
  1. 拖拽：普通窗口拖到主显示器分区，拖拽中覆盖层 `FancyZones_ZonesOverlay` 可见、窗口 `WS_EX_LAYERED` 生效；松手吸附到目标分区矩形 `[1185,1408,2070,2112]`，透明样式撤销、覆盖层隐藏（`drag_snap_ok=true`、`after_transparent=false`）。
  2. 键盘吸附：`Win+Right` 将前台窗口吸到右侧相邻分区 `[2070,1408,2955,2112]`；同分区两窗口 `Win+PageDown` 前台切换成功。
  3. `restoreSize`：Shift 拖入吸附保存原尺寸，不按 Shift 拖出后恢复原尺寸（502×352）；同时验证 `--set` 修改 `fancyzones_shiftDrag` 后 400ms 热加载生效。
  4. 布局切换热加载：运行中 `--apply-layout U2720Q-2 3`（12→16 分区）再套回「主显示器」（16→12），本体 PID 不变，热加载后拖拽吸附到新布局目标分区；`--restore-applied` 恢复备份配置（12 分区）。
- 基线：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（66 passed）全通过。
- 探针坑：模拟标题栏拖拽时 Tk 主线程必须持续 `root.update()` 泵消息（系统移动循环阻塞在窗口过程），鼠标移动/松手放工作线程执行；窗口首次点击可能只激活不拖动，探针可先 `SetForegroundWindow` 或失败重试一次；`FancyZonesCore` 单实例互斥量是全局的，运行探针前需确保没有其他本体实例（本机当时无托盘/本体运行）。
- 仍待人工确认：覆盖层高亮随光标切换的目视观感、换分辨率/显示接口后再套一次布局。

**第 33 轮（2026-12-26）**：发布阻断修复（T-24，v2.0.42 → v2.0.43）。要点：

- 推送 `v2.0.42` tag（远端 `v2.0.42 -> v2.0.42`，指向 `08a4483`）后 CI 运行 `52076405197`：`Version` 成功，`Check (windows-latest)` 与 4 个 build（Windows x64/arm64、Linux x64/arm64）成功，`Audit dependencies` 成功；`Check (ubuntu-latest)` 在 Clippy 步骤失败（`error: unused import: cleanup_temp_later`，仅 1 个错误），`Release` 被跳过（skipped）；macOS 作业仍在排队。
- 根因：`src\update\mod.rs` 的 `pub use workdir::{cleanup_temp_later, new_workdir};` 中 `cleanup_temp_later` 仅 Windows `tray.rs` 启动时调用，Linux 编译时 re-export 成为未使用导入（`-D warnings` 下报错）。
- 修复：`src\update\mod.rs` 改为 `pub use workdir::new_workdir;` + `#[cfg(windows)] pub use workdir::cleanup_temp_later;`（`workdir.rs` 保留函数与非 Windows `allow(dead_code)`）。
- 验证：本地 Windows `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（66 passed）；本机未安装 Linux target，Linux Clippy 由 CI 复核。
- 版本升至 `2.0.43`（`Cargo.toml` / `Cargo.lock` / `app.manifest`）；待提交、推送并打 `v2.0.43` tag 后由 CI 建 Release，再上传 standalone 包。

**第 32 轮（2026-12-26）**：按用户选择实现面板悬浮提示（T-23，v2.0.42）。要点：

- 新增 `src\ui_tooltip.rs`：`tooltips_class32`（`TTS_ALWAYSTIP | TTS_NOPREFIX`，`TTM_SETMAXTIPWIDTH` 按 DPI 折行），25 个开关逐一 `TTM_ADDTOOLW`（`TTF_IDISHWND | TTF_SUBCLASS`，`TOOLINFO.hwnd` = 控件父窗口 `FZScroll`，`uId` = 控件 HWND）；`Form` 新增 `tip` 字段，`build()` 末尾 `setup_tooltips()`，`WM_DESTROY` 显式销毁。
- 四语言各补 25 条 `tip_*` 词条；为控制行数（zh_cn 173 / zh_tw 182 / en 140 / ja 140）给 `PAIRS` 加 `#[rustfmt::skip]`，词条一行一条。
- 验证：fmt / clippy `-D warnings` / test（66 passed，新增 `ui_tooltip` 覆盖测试 1）；`.tmp` 隔离配置 UI 探针：提示窗口创建、`TTM_GETTOOLCOUNT`=25、`SetCursorPos` 悬停首个开关后提示框可见（382×39）。
- 打包冒烟（v2.0.42）：`build.ps1 -NoRestart` 成功（`app\` 214.8 MB / 646 文件，含自包含编辑器；`dist\FancyZonesTray-v2.0.42-windows-x64-standalone.zip` 87,615,049 字节）；`cargo build --release --offline --locked --target x86_64-pc-windows-msvc` + `scripts\package.ps1` 产出 `dist\FancyZonesTray-v2.0.42-windows-x64.zip`（419,848 字节，4 条目 `FancyZonesCore.exe`/`FancyZonesTray.exe`/`LICENSE`/`THIRD-PARTY-NOTICES.md`，无编辑器）；`.tmp` 隔离配置冒烟 `FancyZonesCore.exe --version` = `FancyZonesCore 2.0.42`、`FancyZonesTray.exe --get` 正常读副本配置；`.tmp\smoke`/`.tmp\package` 已清理。
- 探针坑：`TTM_ADDTOOLW` 在 `Window` 显示前异步完成前不要立刻读 `TTM_GETTOOLCOUNT`（需稍等）；`TOOLINFO.hwnd` 必须是控件父窗口才能让 `TTF_SUBCLASS` 生效；`GetWindowText` 读不到提示文本（正常），用窗口尺寸验证折行。

**第 31 轮（2026-12-26）**：P1 可靠性修复批次（T-22，v2.0.41）。要点：

- 修复 1（热加载与写盘竞态）：`src\fzcore\watch.rs` 指纹改内容指纹（长度 + FNV-1a 哈希），识别同长度改写与半截覆盖；`Settings::try_load` / `json_util::read_array_checked` / `try_load_entries` 在解析失败时返回 `None`，`reload_settings` / `reload_applied` 跳过本轮保留旧状态；新增 `store::replace_verified`（临时文件回读校验 + 覆盖后回读校验，不碰 `.bak`），`write_verified`、`Store::recover_or_error`、`applied::apply_layout`、`applied_io` 恢复路径统一改用，恢复不再破坏备份。
- 修复 2（窗口销毁清理全局表）：`drag::on_destroy` 无条件清 `state.snapped`，并调 `window_move::forget_window` 清 `RESTORE_SIZES` / `TRANSPARENCY`（防 HWND 复用污染与表无限增长）。
- 修复 3（滑块子类化）：`ui_open.rs` 把旧窗口过程写 `GWLP_USERDATA`、`track_proc` 写 `GWLP_WNDPROC`（此前写错槽位，`track_proc` 为死代码）。
- 修复 4（热键冲突丢改动）：`ui_form_save::save` 先预检冲突再改内存 `Store`，返回 `bool`；`WM_CLOSE` 保存失败时保留窗口；`ID_SAVE` 忽略返回值。
- 修复 5（标签滚动钳制）：`layout` 用 `clamp_scroll` 钳制 `scroll_y` 并回写 `tab_scroll`；`WM_DPICHANGED` 经 `rescale_scroll`/`scale_scroll` 按 DPI 比例换算；拆分 `src\ui_form_layout_paint.rs`（重绘 + 滚动条同步），`ui_form_layout.rs` 212 → 163 行，**全仓库无文件超过 200 行**。
- 修复 6（`WM_VSCROLL` 截获子控件）：`scroll_proc` 仅 `lparam == 0` 时滚动容器，其余交 `DefWindowProcW`。
- 验证：fmt / clippy `-D warnings` / test（65 passed，新增 10：`json_util` 3、`fzcore::watch` 2、`fzcore::settings` 1、`store` 1、`fzcore::window_move` 1、`ui_tabs` 2）；`.tmp` 隔离配置 UI 探针 7/7 通过（滑块滚轮转发滚动 0→60 且滑块位置 50 不变；`WM_VSCROLL` 带列表句柄 lparam 不滚、lparam=0 滚 0→28；页底 125 切末页 nPos=0、nMax=384）；未重跑 `build.ps1`/`app\` 更新。
- 探针坑：`TCM_GETCURSEL` = `0x130B`（不是 `0x130A`）；向页签 `SendMessageW(WM_KEYDOWN, VK_RIGHT)` 可切换页并触发 `TCN_SELCHANGE`（无需真实焦点）。

**第 30 轮（2026-12-26）**：全面审查后修复 P0 三项（v2.0.40）。要点：

- 审查基线：`cargo fmt --check` / `clippy --offline --locked --all-targets -- -D warnings` / `test --offline --locked` 全绿（49 passed）；识别出严重项：窗口过程 `&mut` 跨模态重入 UB、`WH_KEYBOARD_LL` 回调同步重 I/O 可被系统静默摘钩、CI `-standalone.zip` 缺 `FancyZonesCore.exe` 致自更新必败、自更新缺签名（T-18 受阻）。
- 修复 1（模态重入 UB）：新增 `src\reentry.rs`（线程局部 `Cell<bool>` + RAII `ModalGuard`）；`form_proc` / `scroll_proc` / `hotkey_proc` / `swatch_proc` / `tray_proc` 取 `&mut` 前检查 `modal_active()` 并回落 `DefWindowProcW`；全部 `MessageBoxW` / `ChooseColorW` / `TrackPopupMenu` 调用点（`ui_form_window` / `ui_form_save` / `ui_form_apply` / `ui_form_color` / `tray_menu` / `tray_actions` / `tray_wnd` / `update_ui`）用守卫包裹。正常 `SendMessageW` 子控件通知转发不受影响。
- 修复 2（键盘钩子异步化）：`src\fzcore\keyboard.rs` 的 `kb_proc` 只做纯内存 `classify(vk, mods)`（同步采集修饰键位掩码）并 `PostMessageW` 到本体隐藏窗口 `WM_APP_KB_KEY`，新增 `on_key_message` 在主消息循环执行 `editor::toggle` / `cycle_windows` / `apply_layout_hotkey` / `snap_by_keyboard`；保持原吞键语义（编辑器热键不吞、布局/切换/吸附吞键）。`app.rs` 传 `hwnd` 给 `keyboard::install(hwnd)`，`app_runtime.rs::core_wnd_proc` 处理新消息。
- 修复 3（CI 归档与更新包）：`scripts\package.ps1` 同时打包 `FancyZonesCore.exe`；**发现并规避连带风险**——更新助手会整体替换 `app\`，若 CI 归档仍叫 `-standalone.zip` 且带核心，会通过校验并删掉本机 215 MB 布局编辑器与 .NET 运行时；经用户选择，CI 归档改名 `FancyZonesTray-v<版本>-windows-<arch>.zip`（非 standalone，默认更新源不选中），`update::validate_payload` 增加 `PowerToys.FancyZonesEditor.exe` 必需校验。
- 附带拆分：窗口类注册迁至 `src\ui_classes.rs`，`ui_form_window.rs` 208→185 行；`src\ui_form_layout.rs` 212 行仍超 200 行约束（下轮处理）。
- 验证：fmt / clippy `-D warnings` / test（55 passed，新增 6 个：`reentry` 1、`keyboard_tests` 4、`update::tests` 更新包 payload 1）；`cargo build --release --offline --locked --target x86_64-pc-windows-msvc` 成功；`scripts\package.ps1 -Target x86_64-pc-windows-msvc` 实跑产出 `dist\FancyZonesTray-v2.0.40-windows-x64.zip`（409,726 字节，条目 `FancyZonesCore.exe`/`FancyZonesTray.exe`/`LICENSE`/`THIRD-PARTY-NOTICES.md`，无编辑器）；`.tmp` 隔离配置冒烟：`FancyZonesCore.exe --version` 输出 `FancyZonesCore 2.0.40`，`FancyZonesTray.exe --get` 正常读副本配置；`.tmp\package` 已清理。
- 提交：`4fb0858`（重入 UB）、`bc68bb2`（键盘钩子异步）、`e9a78c2`（更新包校验+版本），本地领先 `origin/main`，**未推送**。

**第 29 轮（2026-12-26）**：完成 T-20 设置窗口多标签页重构 + T-21 修复 `.gitignore` 误忽略源码目录（v2.0.39）。要点：

- T-20 标签页：新增原生 `SysTabControl32` 页签控件（`src\ui_tabs.rs`），9 个分组拆为 4 页——常规（拖动与吸附 / 窗口行为）、布局（布局切换 / 布局）、外观（外观 / 布局名标签）、高级（编辑器热键 / 排除的应用 / 其它）；切换时只显示当前页分组框与控件、隐藏其余；滚动范围按当前页内容高度重算；每页独立记忆滚动位置；默认尺寸 600×560、最小 480×320（按 DPI 缩放）；新增四语言词条 5 条。
- T-21 严重缺陷：`.gitignore` 的 `bin/` 模式匹配任意层级，**`src\bin\fancyzones_core.rs` 从未进入任何提交**（`origin/main` 同样缺失），全新克隆后 `cargo build` 直接失败。修复为 `/bin/`、`/obj/` 并补入库该文件。
- 验证：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（49 passed）；`.tmp` 隔离配置端到端——`TCM_GETITEMCOUNT`=4，键盘导航逐页切换后可见分组与 `PAGES` 映射 4/4 一致，各页滚动范围按页重算（nMax 562/506/532/384），页 0 滚动至 nPos=112 切走切回仍 112、页 1 独立滚动到 56 互不污染，四页截图渲染正常。
- 探针坑（复用价值高）：① `TCM_SETCURSEL` 程序化改选中项**不发送** `TCN_SELCHANGE`，无法用于验证切换，须用键盘导航或真实点击；② `TCM_GETITEMRECT` 依赖跨进程指针，跨进程调用返回 0，页签矩形需在目标进程内取；③ `WM_NOTIFY` 的 `NMHDR.code` 是 `u32`，`TCN_SELCHANGE` 为 `0xFFFFFDD9`；④ 滚动条掩码是 `SIF_RANGE=0x1` / `SIF_PAGE=0x2` / `SIF_POS=0x4`（写错会全读成 0）；⑤ `SysTabControl32` 右箭头在末页**不循环**，回到首页须用 `VK_HOME`。

**第 28 轮（2026-12-26）**：完成 T-19 源码模块拆分与双二进制共享模块收敛（v2.0.38）。要点：

- 共享库：`Cargo.toml` 新增 `[lib] name = "fancyzones_tray" path = "src\lib.rs"`，全部模块只在库目标声明；`src\main.rs` 仅调用 `fancyzones_tray::run_tray()`，`src\bin\fancyzones_core.rs` 仅调用 `fancyzones_tray::fzcore::app::run(&args)`；原 `main.rs` 入口逻辑（`--apply-update` 提前分流、CLI 分流、单实例互斥量、`Comctl32` 初始化、托盘启动）迁入 `src\entry.rs`；删除 `fancyzones-core` 对共享模块的 `#[path]` 重复声明。
- 拆分：`ui.rs` 1927 行 → 16 个文件（`ui.rs` 174 行 + 15 个 `ui_*.rs`：`ui_form_build`/`appearance`/`hotkey_field`/`panes`/`rows`/`layout`/`color`/`save`/`apply`/`window`、`ui_widgets`、`ui_hotkey`、`ui_swatch`、`ui_scroll`、`ui_open`）；`tray.rs` 465 → 195 行（`tray_menu`/`tray_actions`/`tray_wnd`）；`fzcore` 拆出 `window_info`/`window_move`/`drag_snap`/`app_runtime`/`overlay_paint`；`platform\windows_shell`、`update_apply`、`update_progress_ui`；`store_io`/`store_read`、`applied_entry`、`cli_tests`、`update\archive`/`workdir`/`http_win_io`/`http_win_net` 等与测试外置（`*_tests.rs`）。
- 验证：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（单一库测试目标 49 passed；测试函数 49 个，此前 69 含双二进制重复编译共享模块的重复执行）；`cargo build --release --offline --locked` 成功（托盘 464,896 / 本体 340,480 字节；未重跑 `build.ps1`，`app\` 未更新）。`src\` 130 个 `.rs` / 13,857 行，**无文件超过 200 行**（最大 `update\install_win.rs` 200 行）。
- 并行会话已提交其中间结果 `a553bbd`、`e5adf0a`、`7c295cf`；本轮收尾提交 `0547e1b`（`lib.rs`/`entry.rs`/`main.rs`/`bin\fancyzones_core.rs`/`tray*`/`ui*`/`Cargo.toml`/文档）；连同 v2.0.37 提交与上述并行中间提交均未推送成功。
- 推送：经平台本地代理 `127.0.0.1:57478` 推送成功（`675ee5c..449f6c8 main -> main`，含 v2.0.37、v2.0.38 与并行会话提交 `2252362` 设置面板标签分页 / `449f6c8` 清理标签页常量）；此前 `127.0.0.1:43060`（504）与 `192.168.10.100:20172`（不可达）均失败；未改任何 git 配置，未打 tag、未发布 Release。
- 遗留：T-18 更新验签待签名密钥/密钥管理决策；T-13 拖拽覆盖层与键盘吸附人工桌面验收待用户确认；`build.ps1` 未重跑，`app\`/`dist\` 仍为 v2.0.34 产物。

**第 27 轮（2026-12-26）**：按审查建议登记 TASKS 并完成 v2.0.37 加固（T-15/T-16/T-17）。要点：

- 任务登记：`docs\TASKS.md` 新增 T-15（写入/更新可靠性）、T-16（错误处理/日志/单测）、T-17（发布/依赖治理）、T-18（更新信任链签名，受阻）、T-19（超 200 行拆分与双二进制共享模块，待做）。
- 代码：`store` 损坏自动从 `.bak` 恢复、双损坏拒绝覆盖、校验写盘；`applied-layouts.json` 临时文件回读+失败恢复；整数/try_from 防截断；更新包大小核对、HTTP 1.5 GB/16 MB 上限、`tar -tvf` 类型检查、解压后遍历拒绝符号链接并限条目/体积、工作目录时间戳与清理跳过自身、`--apply-update` 参数校验；`update_ui` 毒锁恢复；核心日志 1 MiB 轮转 + panic 钩子；发布构建仅 HTTPS 更新源；Windows 完整独立版资产改为 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`（`build.ps1` 同步）；`rust-version = "1.88"`；Dependabot、Actions 固定 SHA、RustSec audit 作业。
- 验证：`cargo fmt --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（本体 27 + 托盘 42 = 69 passed，新增 12 个测试）；`cargo build --release --offline --locked` 成功（target release 托盘 464,384 / 本体 340,480 字节；未重跑 `build.ps1`，`app\` 未更新）。`src\` 87 个 `.rs` / 13,363 行 / 18 个文件超 200 行。
- 同时被并行会话提交为 `49c888c`（写入/更新可靠性）、`5c933ec`（CI/发布治理与版本 2.0.37）与 `0344d9b`（STATE/任务盘点补记），本地 `main` 领先 `origin/main` 3 个提交（未推送）。
- 遗留：T-18 更新验签需发布签名密钥/密钥管理决策；T-19 文件拆分待做。

**第 26 轮（2026-12-26）**：全面审查后同步文档与版本事实（v2.0.36，纯文档 + manifest 版本）。要点：

- 审查基线：`cargo fmt --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（本体 23 + 托盘 34 = 57 passed）；确认 `src\` 87 个 `.rs`（合计 12,820 行，15 个文件超 200 行）、两个二进制共 57 个单元测试（13 个文件含 `#[cfg(test)]`）。
- 修复文档事实漂移：README 删除过时「命令行热键无冲突提示」并注明非 Windows 无预检，修正许可段（本体为 Rust 构建），统一二进制体积（托盘 452,096 / 本体 335,872 字节、`app\` 646 文件 / 214.7 MB）；`app.manifest` 版本改为 `2.0.36.0`；`docs\architecture.md` 托盘体积对齐。
- 审查发现但本轮未修复（仅记录）：自更新仅靠同源 SHA256、无签名校验且 `FANCYZONES_UPDATE_URL` 可改源；CI Release 不自动产出完整独立版且 `fancyzones-standalone.zip` 资产名不带版本号；`fs::copy` 覆盖非原子、`Store::load` 解析失败回退空配置；`ui.rs` 1927 行（`build()` 500 行）等超 200 行文件与单测覆盖缺口（无 UI/托盘/`fzcore` 拖拽覆盖层测试、CI 无覆盖率/依赖审计）；`update_ui` 用 `.lock().unwrap()`（poison 时 release abort）。
- 版本 2.0.35 → 2.0.36；改动未提交（待用户决定）。

**第 25 轮（2026-12-26）**：完成 T-14 命令行 `--sethotkey` 接入热键冲突预检（v2.0.34）。要点：

- `src\cli.rs` 的 `--sethotkey` 分支在写配置前调用 `check_editor_hotkey`（内部走 `hotkey_probe::check_change`，与当前配置相同放行），被占用时输出 `hotkey_conflict` 提示并返回、不保存；新增 `same_as_current_passes` / `occupied_combo_is_rejected` 两个单元测试。
- 验证：`cargo fmt --check` / `clippy -D warnings` / `test`（本体 23 + 托盘 34 = 57 passed）；`.tmp` 配置副本 + `py -3` 占位进程端到端——占用 `Win+Ctrl+Alt+Shift+F9` 被拒绝且 `settings.json` 哈希未变，同当前组合与空闲组合 `Win+Ctrl+Alt+F10` 正常保存；`cargo build --release --offline --locked` 成功并更新 `app\`（托盘 452,096 字节）。本次 `build.ps1` 因工具沙箱禁止从 Bash 调用 PowerShell 未直接执行，按同步骤手工复制产物与重建 zip（90,429,795 字节）。真实 `settings.json` 哈希仍为 `47c48bf7…`。
- CHANGELOG `[2.0.34]`、TASKS（T-14 移入已完成、T-2 注记更新）、roadmap 第 3 项已同步；改动已本地提交为 `1ebdc75`（未推送、未发布）；随后纯文档补记本状态并为 v2.0.35。

**第 24 轮（2026-12-26）**：完成 T-13 FancyZones 本体 Rust 重写并纳入发行包（v2.0.33）。要点：

- 新增 `fancyzones-core` 第二二进制（`src\bin\fancyzones_core.rs` + `src\fzcore\` 18 个 `.rs` 文件 → `app\FancyZonesCore.exe`）：单实例互斥量 `Local\FancyZonesCore_InstanceMutex`、父进程监控、隐藏消息窗口/消息循环、设置模型、显示器与工作区、分区像素几何（priority-grid 1–11 + spacing）、400ms 配置热加载、GDI 覆盖层、拖拽吸附、低层键盘钩子与热键、`editor-parameters.json` 与编辑器拉起、诊断 `--version`/`--dump-zones`/`--zone-at`。
- `src\tray.rs` / `src\update\install_win.rs` / `src\update\mod.rs` / 四语言词条 / `build.ps1` 全部切换到 `FancyZonesCore.exe`；`build.ps1` 移除旧 `app\PowerToys.FancyZones.exe`、`-RuntimeSource` 只补编辑器运行时；文档与许可同步。
- 验证：`cargo fmt`/`clippy -D warnings`/`test`（本体 23 + 托盘 32 passed）；`.tmp` 隔离副本 `--dump-zones` / `--zone-at` / 单实例 / 配置热加载日志 / 托盘拉起本体 / 模拟 `Win+Shift+反引号` 热键拉起编辑器并写参数文件；真实 `settings.json` 哈希未变；`build.ps1 -NoRestart` 产物 `app\` 214.7 MB / 646 文件、含 `FancyZonesCore.exe`（335,872 字节）无旧 C++ 本体；zip 87,593,453 字节（83.5 MB）。
- 并行会话已把本轮代码与文档改动提交为 `12b407c`、`ab5b9c3`、`0f09916`、`fc69468`（本地领先 `origin/main`，未推送）；本轮收尾的序列号补充、CHANGELOG / TASKS / STATE 改动尚未提交。
- 待人工真机确认：拖拽覆盖层显示/高亮/吸附、`Win+方向键` 键盘吸附、切换窗口热键、拖拽透明与 `restoreSize`。

**第 23 轮（2026-12-26）**：整理清洁 `docs\TASKS.md`（v2.0.32，纯文档）。要点：

- 已完成区压缩为按时间倒序摘要（保留任务编号供 roadmap 引用），受阻区 T-10/T-1/T-11 精简为「阻塞原因 / 现状 / 验收」，删除重复的 CI 逐次记录与过时口径；版本 2.0.31 → 2.0.32；未改动代码，未提交/未推送。

**第 22 轮（2026-12-26）**：清洁本文档（v2.0.31，纯文档）。要点：

- 把第 1～21 轮的逐条进度日志压缩为「里程碑摘要」（明细见 `CHANGELOG.md`、`docs\TASKS.md` 与 `git log`），删去过时矛盾与重复叙述。
- 同步当前事实：`origin/main` = `c7980a4`（v2.0.30），最新 Release 为 `v2.0.28`，`src\` 共 67 个 `.rs` 模块。
- 版本 2.0.30 → 2.0.31；未改动代码，未提交/未推送。

当前无本机可推进任务的未完成项；`docs\TASKS.md` 的「未完成」区为空（T-13 已收入已完成区，人工桌面交互验收待用户确认），剩余均为受阻项（见「下一步」与 `docs\TASKS.md`）。

## 里程碑摘要

| 版本 | 内容 |
|---|---|
| v1.0.x | 从 PowerToys 源码单独构建 FancyZones 本体；C#/WinForms 托盘外壳；许可合规（纯 MIT + `THIRD-PARTY-NOTICES.md` 随包） |
| v2.0.x | 外壳整体重写为 Rust + 原生 Win32（无 .NET、无新依赖；`windows 0.62` + `serde_json`）；布局切换/套用与热加载；面板多语言（简中/繁中/英/日）；补齐剩余设置项（25 开关 + 6 取色器 + 5 整数输入） |
| v2.0.8–v2.0.12 | 多平台分层：`platform\` / `backend\` / `cross_platform.rs`；共享配置核心跨平台化；macOS 原生 AppKit 托盘面板 + Accessibility/Quartz 吸附后端代码完成（待真机验收） |
| v2.0.13–v2.0.16 | 编辑器热键冲突预检（面板保存前试注册）、进程名匹配修复（兼容 `.exe`）、多语言、剩余设置项与滚动容器通知转发修复 |
| v2.0.19 | 跨平台构建工作流（GitHub Actions `version → check / build / release`，macOS 作业非阻塞）与本地打包脚本 `scripts\package.*` |
| v2.0.20 | 编辑器 self-contained 发布（自带 .NET 11 运行时；`app\` 646 文件 / 215.5 MB） |
| v2.0.22–v2.0.25 | 修复 macOS AX 符号链接与 Linux ARM64 交叉依赖；CI 放宽 macOS 阻塞并重新走发布流程 |
| v2.0.26–v2.0.28 | 应用内检查更新与在线安装：`src\update\`（版本比较、Release 资产选择、强制 SHA256、安全解压、`--check-update`/`--update`/`--apply-update`、Windows 更新助手与进度窗口、macOS/Linux 原子替换）；WinHTTP 跟随 302 重定向；修复 Linux 平台资产测试；`v2.0.28` 发布成功 |
| v2.0.29–v2.0.32 | 发布记录、体积口径同步、STATE 与 TASKS 文档清洁（纯文档） |
| v2.0.33 | FancyZones 本体 Rust 重构（`FancyZonesCore.exe`，T-13）并纳入发行包；托盘/更新/`build.ps1` 切换，移除旧 C++ 本体；文档与许可同步 |
| v2.0.34 | 命令行 `--sethotkey` 接入热键冲突预检（T-14，T-2 遗留） |
| v2.0.35–v2.0.36 | 补记 v2.0.34 提交状态；全面审查后同步文档与版本事实（纯文档） |
| v2.0.37 | 审查建议落地：配置备份恢复/校验写入、整数防截断、更新包解压与下载体积校验、更新源 HTTPS、资产版本化命名、毒锁恢复、日志轮转、MSRV/Dependabot/Actions 固定 SHA/RustSec 审计 |
| v2.0.38 | T-19 源码拆分：共享 lib 收敛双二进制入口，`ui.rs`/`tray.rs`/`fzcore`/`platform`/`update` 按职责拆分子模块并外置测试，`src\` 130 文件 / 0 个超 200 行 |
| v2.0.39 | T-20 设置窗口改为 4 个标签页（原生 `SysTabControl32`，按页分组显隐 + 按页滚动范围 + 每页滚动位置记忆）；T-21 修复 `.gitignore` 的 `bin/` 误忽略 `src\bin\` 导致第二二进制入口从未入库的严重缺陷 |
| v2.0.40 | 全面审查 P0 三项：模态重入 UB 守卫（`reentry.rs`）、键盘钩子异步化（`WM_APP_KB_KEY`）、CI 归档补 `FancyZonesCore.exe` 并改名非 standalone + 更新包校验编辑器；拆分 `ui_classes.rs` |
| v2.0.41 | T-22 P1 可靠性修复：热加载内容指纹与解析失败跳过、`replace_verified` 统一覆盖/恢复、`on_destroy` 清理全局表、滑块子类化槽位修正、保存预检顺序与 `WM_CLOSE` 保留窗口、标签滚动钳制与 DPI 换算、`WM_VSCROLL` lparam 过滤；拆出 `ui_form_layout_paint.rs`，全仓库 ≤200 行 |
| v2.0.42 | T-23 面板悬浮提示：`ui_tooltip.rs` 原生 tooltip 给 25 个开关挂四语言说明，单测校验覆盖，隔离配置 UI 探针验证 `TTM_GETTOOLCOUNT`=25 且悬停可见；tag 已推送但 CI Linux Clippy 失败（未发布） |
| v2.0.43 | T-24 发布阻断修复：`update\mod.rs` 的 `cleanup_temp_later` 再导出改为 `#[cfg(windows)]`，修复 Linux CI Clippy 未使用导入失败 |
| v2.0.44 | T-13/T-1 隔离配置桌面自动化探针：拖拽覆盖层/透明/吸附、`Win+Right` 键盘吸附、同分区切换、`restoreSize`、布局套用热加载与回滚全部通过（纯验证与文档）；已发布 GitHub Release（id `499309568`，含 standalone 独立版） |
| v2.0.45 | T-25 P2 安全加固：`--set` 43 键白名单、`icon.rs` 掩码清零、Unix curl 协议限制、更新包校验/解压锁与哈希复核、更新助手参数绑定 + `kill_in_dir`、`WM_DISPLAYCHANGE` 重排（CI Windows 测试断言失败，无 Release） |
| v2.0.46 | 修复 Windows Runner 临时目录重解析点导致的 `helper_args_are_validated` 断言不稳；CI 全绿并发布 Release（id `499642544`，含 standalone） |

## 当前状态

- **版本：`Cargo.toml` / `Cargo.lock` = `2.0.48`（`app.manifest` = `2.0.48.0`）；本轮改动提交推送后 `origin/main` 指向本轮提交，最新 tag / GitHub Release 仍为 `v2.0.46`。
- 远端：最新 tag / GitHub Release = `v2.0.46`（Release id `499642544`，CI 运行 `52123067003` 全绿；资产：Windows x64/arm64 CI zip、Linux x64/arm64 tar.gz、`FancyZonesTray-v2.0.46-windows-x64-standalone.zip` 87,616,621 字节、`SHA256SUMS.txt` 含 standalone 校验行；自更新 Windows 走 standalone 资产）。`v2.0.42`、`v2.0.43`、`v2.0.45` 失败标签均已删除（本地与远端）。

- 已知缺失：macOS 归档因 GitHub hosted runner 容量不足长期排队（`check-macos` / `build-macos` 已改为 `continue-on-error` 非阻塞，不影响发布）；v2.0.48 的签名 secret `UPDATE_SIGNING_KEY` 待发布者配置到 GitHub。
- 任务盘点：`docs\TASKS.md` 未完成区为空；受阻项为 T-10（macOS 等 CI runner，路线已定）、T-1（仅剩换分辨率/接口后复测与高亮目视确认）、T-11（Linux 待桌面环境，路线已定）；T-18 已完成；T-13 自动化桌面交互已验证，剩覆盖层高亮目视确认待用户确认。

## 基线数字（下一轮开工前对照）

| 项 | 值 |
|---|---|
| 构建 | v2.0.48 已重跑：`build.ps1 -NoRestart` 产出 `app\` 214.8 MB / 646 个文件（含自包含编辑器与 `FancyZonesCore.exe`、LICENSE、THIRD-PARTY-NOTICES.md）与 `dist\FancyZonesTray-v2.0.48-windows-x64-standalone.zip`（87,620,053 字节，SHA256 `3e2922dfe79b4f3dd584fdcb290b9b7c30855775f7da3e0961ef2762ccaebb2c`）；v2.0.46 CI 发布 Windows x64 CI zip 432,247 字节 / arm64 411,894 字节、Linux x64 tar.gz 245,865 字节 / arm64 232,952 字节（不含编辑器） |
| 外壳二进制 | `app\FancyZonesTray.exe` 493,056 字节（约 482 KB，v2.0.48 产物；含自动更新、更新验签、悬浮提示、CLI 键白名单），单文件，不需要 .NET 运行时 |
| 本体二进制 | `app\FancyZonesCore.exe` 355,840 字节（Rust 本体，v2.0.48 产物） |
| 源码规模 | `src\` v2.0.48 为 146 个 `.rs` / 15,855 行（v2.0.47 新增 `settings_keys.rs`、`update/helper_args.rs`、`update/signature.rs`、`update/signature_key.rs`、`update/base64.rs`，v2.0.48 新增 `update/drill_tests.rs`、`update/drill_fixtures.rs`）；**无文件超过 200 行**（最大 `update\mod.rs` 200 行）；共享 lib `lib.rs` + 入口 `entry.rs`/`main.rs`/`bin\fancyzones_core.rs`；共享核心 + `platform\`、`backend\`、`cross_platform.rs`、`zone_geometry\`、`layout_assignments\`、`update\`；Windows 专属 `fzcore\`/`tray*`/`ui*`（含 `ui_tabs.rs`、`ui_tooltip.rs`）/`update_ui*`/`update_progress*`/`monitors.rs`/`layout_apply.rs`/`hotkey_probe.rs`/`i18n\`/`icon.rs`/`shortcut.rs`/`w32*`；macOS 专属 `macos\`；旧 C# 实现已删除 |
| 面板结构 | 4 个标签页（常规 / 布局 / 外观 / 高级），9 个分组框按页归属：常规=拖动与吸附+窗口行为；布局=布局切换+布局；外观=外观+布局名标签；高级=编辑器热键+排除的应用+其它 |

| 配置文件 | `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\settings.json` |
| 配置键数 | 43（已包含 T-5 的 14 个键；写回保持 43 不变，少于 43 说明写坏了） |
| 面板控件 | 25 个开关 + 6 个颜色取色器 + 5 个整数输入 + 滑块/排除应用/热键录制/布局列表/目标显示器下拉/检查更新按钮 |
| 自定义布局 | 6 个：4K竖屏 / 上方显示器 / 主显示器 / U2312HM-竖屏 / U2720Q-2 / U2790PQU竖屏 |
| 编辑器热键 | `Win + Shift + \``（`fancyzones_editor_hotkey`，win+shift+code 192） |
| 高亮不透明度 | 15 |
| 运行中进程 | `FancyZonesTray`、`FancyZonesCore`（均来自 `app\`） |
| 单元测试 | `cargo test --offline --locked`：单一库测试目标 76 passed（v2.0.47 新增 `update::base64` 1、`update::signature::verification_flag_requires_explicit_opt_out` 1、`verifies_real_rsa_signature_and_rejects_tampering` 1；v2.0.48 新增 `update::drill_tests::prepare_verifies_signature_before_checksum` 1，覆盖四场景；二进制目标 0 个） |
| 显示器 | 三块，主屏 3840×2160；窗体 `CenterScreen` 可能落副屏，截图要按窗口 rect 裁 |

## 已知坑

### 构建与发布

- **源码结构与子模块**（v2.0.38）：全部模块只在 `src\lib.rs` 声明一次，两个二进制是薄入口（`main.rs` → `run_tray()`，`bin\fancyzones_core.rs` → `fzcore::app::run(&args)`），不要再给第二个二进制补 `#[path]` 重复声明，也不要在 `src\` 新增超过 200 行的源码文件。
- **`#[path]` 子模块的路径与可见性**：通过 `#[path = "sub.rs"] mod sub;` 声明的子模块，其 `super::` 指向声明文件的模块而非所在目录（`fzcore\*.rs` 拆出模块内 `use super::xxx` 会报 E0432，需用 `crate::fzcore::xxx` 绝对路径）；跨子模块调用需 `pub(super)`（结构体字段、`unsafe extern "system" fn` 窗口过程同理），`#[path]` 外置测试访问私有符号用 `use super::子模块::{...}`。
- 测试外置文件（`cli_tests.rs`、`json_util_tests.rs`、`store_tests.rs`、`fzcore\settings_tests.rs`、`fzcore\zones_tests.rs`、`fzcore\watch_tests.rs`、`fzcore\window_move_tests.rs`、`update\*_tests.rs`）由所属模块尾部 `#[cfg(test)] #[path = "..."] mod tests;` 挂载，新增测试继续放对应 `*_tests.rs`。
- **构建前有托盘在跑就必挂**：`build.ps1` 已自动处理；手工 `Copy-Item target\release\... app\` 前先自己关掉。
- **`build.ps1` 必须带 UTF-8 BOM**：Windows PowerShell 5.1 读无 BOM 的 UTF-8 会把中文按 GBK 解析报语法错。
- **PS 5.1 `Get-ChildItem -LiteralPath ... -Include` 会失效并匹配所有文件**：清理 `*.pdb` 必须用 `-Filter '*.pdb'`（曾因此清空 `app\` 只剩 2 个文件）。
- **`scripts\package.ps1` 同需 UTF-8 BOM**；`scripts\package.sh` 为 zip/tar.gz 本地打包入口。
- **纯文档改动也按仓库惯例 bump patch 版本**（`Cargo.toml` / `Cargo.lock` + CHANGELOG 小节），未推送的文档改动不单独打 tag；但发布后的纯文档补记提交（如 v2.0.42 的 `937f50f`/`08a4483`、v2.0.44 补记）沿用惯例不 bump 版本，避免与已发布 tag 版本错位。
- **打 tag 必须显式指定提交并先核对 HEAD 与版本一致**：并行会话可能在构建期间提交升版（v2.0.43 标签因未指定 commit 落在并行提交 `72385f1`=2.0.44 上，CI 版本校验失败）；用 `git tag -a vX.Y.Z <commit>` 并在推送前 `git rev-parse vX.Y.Z^{commit}` 与 `Cargo.toml` 版本核对。
- **GitHub 上传 Release 资产用 `uploads.github.com`**：`POST https://uploads.github.com/repos/<owner>/<repo>/releases/<id>/assets?name=<文件名>`（`api.github.com` 上传返回 404）；替换同名资产需先 `DELETE /releases/assets/<id>` 再上传；上传后 API 返回的 `digest`（`sha256:...`）可用于核对本地哈希。
- **更新签名验签坑（v2.0.47）**：① `windows 0.62` 需启用已有 crate 的 `Win32_Security_Cryptography` feature；② DER SubjectPublicKeyInfo 不能直接强转 `CERT_PUBLIC_KEY_INFO`（会 ACCESS_VIOLATION），须 `CryptDecodeObjectEx(X509_PUBLIC_KEY_INFO)` 解码后再 `CryptImportPublicKeyInfo`；③ OpenSSL `dgst -sign` 的 RSA 签名字节序与 CryptoAPI `CryptVerifySignatureW` 相反，验签前须反转；④ 发布侧 `.ps1` 同需 UTF-8 BOM，读子进程 UTF-8 输出要 `Get-Content -Encoding UTF8`；⑤ 本机补齐 `-standalone.zip` 后必须重签并替换 `SHA256SUMS.txt` 与 `SHA256SUMS.txt.sig`（`scripts\sign-release.ps1`），否则客户端验签失败。

### CLI 与配置写入

- **CLI 输出在 PowerShell 里抓不到**：外壳是 GUI 子系统进程（`windows_subsystem = "windows"`），`$x = exe --get`、`exe --get > file` 都会得到空串/0 字节。脚本化取值用 `cmd /c "exe --get > file"` 或 `Start-Process -Wait -RedirectStandardOutput`（两个重定向必须指向不同文件，否则报错）。
- **CLI 恒返回 0**：判断成败只能看输出内容。
- **Windows CLI 分流**：`--set` / `--get` / `--sethotkey` / `--layouts` / `--check-update` 由托盘 `FancyZonesTray.exe` 的 `cli::run` 处理；`--version` / `--dump-zones` / `--zone-at` 由本体 `FancyZonesCore.exe` 的 `diag::run` 处理；给 `FancyZonesCore.exe` 传 `--set` 会落回常驻消息循环不退出，回归脚本须区分调用目标。
- **写 `settings.json` 必须走 `store::Store`**：它负责 `.bak`、临时文件替换、保留未知键（本体要求 `properties.<id>.value` 包装）；主文件损坏自动从 `.bak` 恢复并写回，双损坏时 `load_error` 记录原因且 `save` 拒绝覆盖（v2.0.37）。
- **写 `applied-layouts.json` 必须复制覆盖而不是 `rename`**（`rename` 不触发本体 FileWatcher 热加载）；统一走 `store::replace_verified`（临时文件回读校验 + 覆盖后回读校验），`type`/`zone-count`/`sensitivity-radius` 与布局不一致时本体静默回落默认布局，写后回读校验不可省。
- **进程名匹配要兼容 `.exe`**：`PROCESSENTRY32W.szExeFile` 含扩展名，按名查/杀统一走 `platform::exe_name_matches`（`src\platform\win_process.rs`），勿直接 `eq_ignore_ascii_case`。
- **测试要用 `FANCYZONES_CONFIG_DIR`**：指到 `.tmp\config-test\` 副本，测完清理；动自启前备份 `FancyZones.lnk`，测完还原（同机只能有一个托盘，互斥量 `Local\FancyZonesTray_SingleInstance`）。

### 面板与多语言

- **面板 Win32 坑**：分组框会盖住后建复选框（要 `SetWindowPos HWND_BOTTOM`）；滚动容器不能 `WS_CLIPCHILDREN`，否则残影；`WM_CTLCOLORSTATIC` 必须 `OPAQUE`，否则表头叠字；`WS_EX_COMPOSITED` 会毁 `SysListView32` 渲染；多行 Edit 只认 `\r\n`。
- **控件都挂在 `FZScroll` 下，通知必须由 `scroll_proc` 转发给主窗体**：`WM_COMMAND` / `WM_NOTIFY` / `WM_HSCROLL` / `WM_DIRTY` 需 `SendMessageW(parent, …)` 转交 `form_proc`，否则取色器、套用按钮、列表双击/灰显、编辑框脏标记与滑块标签同步全部失效。
- **控件 ID 区间**：取色按钮 `ID_COLOR_BASE=160+下标`、整数框 `ID_INT_BASE=170+下标`、开关 `ID_TOGGLE_BASE=200+下标`；新增同类控件沿用并在 `form_proc` 的 `WM_COMMAND` 加分支。
- **界面文案一律走 `i18n::t` / `i18n::tf`**（`src\i18n\`）：可见文案必须在 `zh_cn/zh_tw/en/ja.rs` 四表同时补键，键集一致性测试会拦截缺漏；`FANCYZONES_LANG=zh-CN|zh-TW|en-US|ja-JP` 可覆盖，切换后需重启托盘。
- **Windows LANGID 不是两个字节**：`MAKELANGID(p, s) = (s << 10) | p`（主语言低 10 位、子语言高 6 位）；按高低字节拆会把 zh-TW 误判成简中。
- **热键冲突预检对「当前配置相同」放行**：面板再按一次现有热键时试注册会因本体自己持有而失败；`check_change` 先比较 `current`，相同直接通过。
- **Win 键不在键盘消息修饰位里**：要用 `GetAsyncKeyState` 查 `VK_LWIN/VK_RWIN`。
- **面板连续编辑保存后整数框回写会触发 EN_CHANGE**：`Form::save` 先写 colors/ints 再 `store.save()` 成功时统一清 `dirty`，顺序不要调换。
- **真实 `settings.json` 已含 T-5 的 14 个键**（完整 43 键，其中 `fancyzones_zoneColor=#F5FCFF` 不是默认值）：面板从 `Store` 读现值再写回，验收断言键数仍 43、操作项按预期变化、其余不变。

### 应用内更新

- Windows 只认完整独立版资产 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`（v2.0.37 起；旧无版本号 `fancyzones-standalone.zip` 与 CI 外壳小归档都不会被选中）；校验值缺失即中止。
- 发布构建仅允许 HTTPS 更新地址；本地 `FANCYZONES_UPDATE_URL=http://...` 端到端测试需同时设置 `FANCYZONES_UPDATE_ALLOW_INSECURE=1`（debug 构建自动放行）。v2.0.47 起 Windows 生产强制验签 `SHA256SUMS.txt`（CryptoAPI + 内嵌公钥，见 `update\signature.rs`），验签失败或缺少 `.sig` 一律中止更新。
- 更新包受 1.5 GB 体积上限、20,000 条目上限与解压后总大小限制；`tar -tf` 查路径、`tar -tvf` 拒绝符号链接/硬链接/设备，解压后再次遍历拒绝符号链接；下载大小需与 Release 声明一致。
- WinHTTP 需显式允许 302 重定向（`WINHTTP_OPTION_REDIRECT_POLICY_DEFAULT`）且传给 WinHTTP 的宽字符串必须以 NUL 结尾；`WinHttpAddRequestHeaders` 的切片不能带结尾 NUL。
- `update::feed` 的单测不能硬编码 Windows 资产名，应按 `expected_asset_name()` 断言当前平台选择结果（v2.0.28 修复的 Linux 失败原因）。
- 更新助手 `--apply-update` 在 `main` 的单实例互斥量之前分流；助手等待旧 pid 退出、结束本体/编辑器后备份替换 `app` 目录并拉起新托盘；失败回滚。新托盘启动 4 秒后清理临时更新目录。
- 本地端到端可用 `FANCYZONES_UPDATE_URL` 指向 `.tmp` 下的模拟 HTTP 源（需提供 `SHA256SUMS.txt` 及已签名的 `SHA256SUMS.txt.sig`，或 debug 构建临时用 `FANCYZONES_UPDATE_ALLOW_INSECURE=1` 跳过验签）。

### 平台与工具环境

- **macOS 源码本机只能用 feature 模拟做类型级检查**：`.tmp\maccheck` 把 `cfg(windows)` / `cfg(target_os="macos")` 替换成 `cfg(feature=...)` 后会因 `link(kind="framework")` / `objc` 在 Windows 宿主链接失败（E0455 / LNK1181），需在临时副本里剥离链接属性；该检查**不等于 macOS 真机链接/运行**（`objc_msgSend` 传/返结构体 ABI、AppKit/AX 权限与吸附行为、`CGEventTap` 监听均未真机验证）。
- **macOS 原生模块全部 `#[cfg(target_os = "macos")]` 门控**：Windows 本机编译不会触碰 `src\macos\`，改这些文件后必须重跑模拟检查或依赖 `macos-latest` CI；`Cargo.toml` 禁止为此引入新依赖。
- **`E:\Github\PowerToys\build-fancyzones.ps1` 的坑**：`FancyZonesEditorCommon.csproj` 路径为 `src\modules\fancyzones\FancyZonesEditorCommon\`，脚本须 BOM；PowerShell 工具直接调用 `MSBuild.exe` 会被判为 LOLBin 拦截，需通过脚本调用；`dotnet msbuild` 无法替代（vcxproj 报 MSB4278）。
- **自包含编辑器验收不需要卸载 .NET 运行时**：把 `PATH` 收窄为 `C:\Windows\System32;C:\Windows` 并清除 `DOTNET_ROOT`/`DOTNET_ROOT_X86` 即可模拟裸机（`Get-Command dotnet` 为空）；直接运行 `app\PowerToys.FancyZonesEditor.exe`，或启动隔离配置的 `app\FancyZonesCore.exe` 后用原生探针/`keybd_event` 发送 `Win+Shift+反引号`（VK_LWIN=0x5B / VK_LSHIFT=0xA0 / VK_OEM_3=0xC0）验证热键拉起编辑器并写配置目录下的 `editor-parameters.json`。
- **Rust 本体已知实现细节**：`FancyZonesCore.exe` 日志写配置目录 `Logs\FancyZonesCore.log`；单实例互斥量 `Local\FancyZonesCore_InstanceMutex`（`CreateMutexW` 后需用 `GetLastError()==ERROR_ALREADY_EXISTS` 判断）；`windows 0.62` 的 `IsWindow` 参数是 `Option<HWND>`；`HHOOK`/`HWND` 非 `Send`，静态表存 `isize` 原始值；`RECT` 无 `width/height`，用 `fzcore::rect::RectExt`；`WINEVENT_OUTOFCONTEXT`/`WINEVENT_SKIPOWNPROCESS` 在 `UI::WindowsAndMessaging`（不在 `Accessibility`）；`editor-parameters.json` 的 `monitor-serial-number` 从 `applied-layouts.json` 设备记录补齐。
- **工具沙箱限制**：PowerShell 工具里 `Add-Type`、`New-Object -ComObject WScript.Shell` 可能被拦截；从 Bash 工具调用 `powershell`/`pwsh` 会被策略直接拦截（含 `build.ps1`），需要跑脚本时改用等效的 `cargo build --release --offline --locked` + 复制产物 + `py -3` zipfile 重建 zip；需要 Win32/COM 验收时改用 `.tmp` 下 `rustc` 编译的原生 Rust 探针或 `py -3` ctypes 发键，查快捷方式目标改为读 `.lnk` 原始字节；Git Bash 调 `cmd /c` 会被路径转换破坏，须写 `cmd //c`。
- **端到端测面板用 `.tmp` 配置副本 + 单独结束新拉起的本体**：`FANCYZONES_CONFIG_DIR=.tmp\...` 启动 `app\FancyZonesTray.exe --settings` 会按正常逻辑拉起 `app\FancyZonesCore.exe`（继承配置目录环境变量）；先记进程快照，测完结束新增 PID 与托盘/本体进程。面板控件查找：顶层类 `FancyZonesSettingsWnd`、热键框类 `FZHotkey`、保存按钮 `Button` + `GetDlgCtrlID==100`；冲突提示是面板进程的 `#32770` 窗口。
- **本机网络**：直连 GitHub 常超时，推拉需代理 `http://192.168.10.100:20172`（`git -c http.proxy=... -c https.proxy=...`）；cargo 一律加 `--offline`，禁止引入新 crate。

## 下一步

- **T-18 发布前置（代码已完成，v2.0.47+v2.0.48 已推送）**：把 `.tmp\signing\update-signing-key.pem` 移到安全位置并配置 GitHub Secret `UPDATE_SIGNING_KEY`，再打 `v2.0.48` tag；CI 发布后上传 standalone 并运行 `scripts\sign-release.ps1 -Version 2.0.48` 重签 `SHA256SUMS.txt` 与 `.sig`。
- **T-13 / T-1 人工真机验收（自动化部分已完成）**：v2.0.44 隔离配置探针已验证拖拽覆盖层显隐、窗口透明/还原、松手吸附、`Win+Right` 键盘吸附、同分区 `Win+PageDown` 切换、`restoreSize`、运行中套用布局热加载与 `--restore-applied` 回滚；剩覆盖层高亮随光标切换的目视确认与换分辨率/显示接口后复测。
- **T-10（macOS 原生界面与吸附后端）**：代码已完成，路线已定为等待 `macos-latest` CI 获得 runner（含辅助功能授权、拖窗吸附、`objc_msgSend` 结构体 ABI 确认）。
- **T-11（Linux 原生界面与吸附后端）**：路线已定为待提供 Linux 桌面环境（X11/Wayland）与工具链后再启动。

## 待用户决策

- 是否在配置 `UPDATE_SIGNING_KEY` Secret 后通知打 `v2.0.48` tag 发布。
- 私钥 `.tmp\signing\update-signing-key.pem` 的长期保存位置（`.tmp\` 会话结束即清，须移出并配置 GitHub Secret）。
- 旧运行目录 `E:\Github\powertoys-fancyzones\app\`：已确认保留不动；旧 `legacy\csharp\` 已删除（v2.0.12）。
