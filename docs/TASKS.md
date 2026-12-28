# 任务清单

唯一任务清单。只做这里面的项；新想法先落进本文件再执行。
状态三区：**未完成 / 已完成 / 受阻**。受阻项必须写明缺什么、谁来解。

## 未完成

- **T-32 实现本体未消费的 11 个设置键**（2026-12-28，v2.0.58，严重）：主程序面板上有 5 个开关被禁用并标注「未实现」，另有 6 个布局名标签样式键虽有 CLI 白名单与面板控件、但本体同样不消费——逐键核实 `src/` 内除 `settings_load.rs`（读取）与 `i18n`（文案）外无任何消费分支。分四批实施：① **布局名标签 7 项**（`fancyzones_layoutNameLabelEnabled` + `Placement`/`TextColor`/`BackgroundColor`/`FontSize`/`Padding`/`Duration`）：新增独立分层标签窗口，布局切换后按位置九宫格显示布局名，到时自动隐藏；② **切换时闪现分区**（`fancyzones_flashZonesOnQuickSwitch`）：布局切换后短暂闪现新分区后自动隐藏；③ **吸附后取消圆角**（`fancyzones_disableRoundCornersOnSnap`）：吸附后经 DWM 窗口角偏好取消圆角；④ **新窗口策略 2 项**（`fancyzones_appLastZone_moveWindows` 新窗口回到上次分区、`fancyzones_openWindowOnActiveMonitor` 新窗口开在活动显示器）：新增前台窗口事件钩子。每批都要补单元测试，并移除面板「未实现」标记、同步 `docs\settings-reference.md`。位置枚举按九宫格 0–8 实现（0=左上、1=顶部居中、8=右下），面板与 CLI 的取值范围同步由 0–6 扩到 0–8（实现后同步更正参考文档）。

（T-13/T-1 的隔离配置桌面自动化探针已通过拖拽吸附、覆盖层/透明、键盘吸附、同分区切换、restoreSize 与布局套用热加载/回滚验证（见 `CHANGELOG.md` v2.0.44），仅剩覆盖层高亮目视确认与换分辨率/显示接口后复测待用户在真机确认，受阻项见下。）

## 已完成

按时间倒序；详细验证记录见 `CHANGELOG.md` 与 `docs\STATE.md`。

- **T-31 本机签名私钥加密保管与导出工具**（2026-12-28，v2.0.57）：发布前置要求私钥长期保存，但原方案只有 `.tmp\signing\update-signing-key.pem`（会话结束即清）与 GitHub Secret 两处，缺少安全的本机长期保管。新增 `scripts\signing-key.ps1`：用 Windows DPAPI（当前用户作用域）把私钥加密到 `%USERPROFILE%\.secrets\update-signing-key.dpapi`（ACL 收紧为当前用户与 `SYSTEM`），提供 `-Save` / `-Export` / `-ToClipboard` / `-ShowStore` 四个操作——`-ToClipboard` 让配置 GitHub Secret 时明文只进剪贴板、不落盘。实测：原私钥已加密转入保管文件并删除 `.tmp\signing\` 明文副本，删除后仍可解密导出且内容规范化后逐字节一致；`docs\SIGNING-KEY-ROTATION.md` 第 3 节补 Secret 取值方式并新增 3.1 节、第 6 节存储清单改为不落 `.tmp\`，`docs\release-process.md` 的发布前置与本机重签步骤同步。验证：`cargo build --release --offline --locked -j 1` 通过、`app\` 组装为 v2.0.57（496,640 / 369,664 字节）、`scripts\smoke-p2.ps1` 8/8 通过（含产物内嵌版本一致性校验）。
- **T-30 修复 Linux 平台编译失败导致 CI Linux 门禁失败并阻塞 tag 发布**（2026-12-28，v2.0.56，严重）：GitHub Actions 连续 5 次 `Check (ubuntu-latest)` 失败（Clippy 步骤），两个 Linux 目标 `Build` 随之失败；`release` 作业的 `needs` 含 `check` / `build`，因此打 `v*` tag 触发发布时会被 Linux 编译失败直接阻塞（push 到 `main` 的运行中 `Release` 显示 `skipped` 属正常，该作业带 `if: startsWith(github.ref, 'refs/tags/v')` 仅 tag 触发——这是本轮核实历史 tag 运行后对先前表述的纠正；历史上 v2.0.46 / v2.0.44 的 Release 实际 `success`）。根因是共享模块按「全平台编译」组织而消费者实际只有 Windows 与 macOS，非 Windows 目标下整模块退化为死代码；用 `cargo clippy --target x86_64-unknown-linux-gnu --all-targets -- -D warnings` 本地复现出 3 类共 27 个错误。① **编译错误**：`src\update\http_unix.rs` 两处调用 `super::insecure_http_allowed()`，该函数**根本不存在**——策略函数实际是 `policy::http_allowed(url)`（按 URL 判回环主机，非无参全局布尔）；Windows 走 WinHTTP 不经过该代码故只在 Linux/macOS 暴露。在 `src\update\http.rs` 增加 `http_allowed_for(url)` 转发统一策略，Unix 侧改用它，口径与 `validate_url` 一致。② **未用导入**：非 Windows 下 `src\cli.rs` 的 `Hotkey`（唯一使用者 `check_editor_hotkey` 是 `#[cfg(windows)]`）、`src\store.rs` 再导出的 `value_to_int`（唯一跨模块使用者 `src\layout_apply.rs` 是 Windows 专属模块）。③ **模块声明**：`zone_geometry`（只有 Windows 本体与 macOS 后端使用）、`update\base64` 与 `update\signature_key`（只服务 Windows CryptoAPI 验签）改为按平台声明，而非逐个 `allow(dead_code)` 掩盖。④ 保持非 Windows 原有信任语义不变（无验签实现，仍依赖清单 SHA256 并允许回退 `asset.digest`），本次只消除死代码。验证：Windows fmt / clippy `-D warnings` / test（87 passed），且 `x86_64-unknown-linux-gnu` / `x86_64-apple-darwin` / `aarch64-unknown-linux-gnu` 三个目标 clippy `-D warnings` 全部零警告（此前都会让 CI 失败）；CI 实证：修复前运行 `#52244377407` 的 `Check (ubuntu-latest)` 与两个 Linux Build 均 `failure`，修复后运行 `#52250766830` 三项全部 `success`（`Check (macos-latest)` 亦首次 `success`）；156 个 `.rs` / 16,851 行全部 ≤200 行。

- **T-29 补齐 v2.0.53 的 CHANGELOG 小节与 STATE 基线同步**（2026-12-28，v2.0.54）：v2.0.53 提交（`2bba2a6`）bump 了 `Cargo.toml`/`Cargo.lock`/`app.manifest` 至 2.0.53 并新增 `docs\release-process.md`、`docs\troubleshooting.md`，但**未在 `CHANGELOG.md` 增加 `[2.0.53]` 小节**，违反项目铁律与 `docs\release-process.md` 第 1 节第 3 步；`docs\STATE.md` 的版本声明也仍停在 2.0.52、基线数字（源码 16,823 行）比实际少 2 行。修复：补写 `[2.0.53]` 小节（两份新增文档要点、子模块计数 19→20 校正、CI `release` 依赖补 `audit`、`install_win_tests` 临时目录清理修复）与 `[2.0.54]` 小节；STATE 版本改 2.0.54、基线数字按实测校正（源码 16,825 行 / `app\` 217 MB / 646 文件 / 二进制 496,640 + 369,664 字节）、补齐四个新拆分子模块名、发布前置版本引用同步至 2.0.54。验证：fmt / clippy `-D warnings` / test（87 passed）/ `cargo build --release --offline --locked -j 1`（默认并行度触发 os error 1455 页面文件不足）/ `build.ps1` 组装 `app\` / `scripts\smoke-p2.ps1` 8/8 通过；CHANGELOG 小节版本序列与三处版本号一致性复核通过。

- **T-28 全项目审查 P3 低危项修复**（2026-12-28，v2.0.52）：① Windows 解压仅调用 `%SystemRoot%\System32\tar.exe`，缺失直接报错不再回退 PATH；② `fzcore` 仅 `app` 公开、其余模块 `pub(crate)`，清理暴露的未使用项（`MonitorGeom.monitor_rect`、`RectExt::center`，`refresh_hook_snapshot` 限 `cfg(test)`），`app::log` 取消重导出；③ `zone_geometry` 注释更正、`allow(dead_code)` 收窄到 `zone_at`/`zone_pixel_rect`；④ `form_proc` 的 `WM_COMMAND`/`WM_NOTIFY` 拆入 `ui_form_events.rs`，`Form::layout` 拆为 `layout_bars`/`layout_groups`；⑤ `ui_scroll` 滚轮按光标位置识别布局列表/多行编辑/显示器列表并转发给子控件；⑥ CI `release` 依赖加入 `audit`。验证：fmt / clippy `-D warnings` / test（87 passed）/ `build.ps1 -NoZip -NoRestart`（496,640 / 369,664 字节）/ `scripts\smoke-p2.ps1` 8/8 通过；156 个 `.rs` / 16,823 行全部 ≤200 行。

- **T-27 全项目审查 P2 中危项修复**（2026-12-28，v2.0.51）：① 键盘钩子新增无锁 VK 位图（`fzcore\keyboard_state.rs`）过滤自动重复、统一修饰键掩码，快速布局与小键盘数字键对齐 0–9 口径；② `cycle_windows` 按 Z 序环形切换同分区窗口；③ `move_window_to` 改 `SetWindowPos` 不激活/不改 Z 序，最大化窗口先同步定位再最大化；④ 拖拽落在分区外恢复尺寸并清除 `snapped`，`on_destroy` 按会话清理；⑤ 网格非矩形合并退化为逐格、百分比按实际总和归一化、退化分区跳过不拖垮布局；⑥ `layout_assignments` 严格解析 + `.bak` 恢复 + 双损坏拒写 + 写后校验回滚（拆出 `format.rs`）；⑦ `value_to_int` 统一消除 `as i32` 截断；⑧ CLI `--set` 类型范围校验、`--sethotkey` 严格解析、未知参数提示；⑨ 更新助手回滚与退出码、`wait_pid_exit` 句柄等待、24h 临时目录清理、解压元数据错误直接失败、`kill_in_dir` 统一（移除 `kill_by_name`）、删除 `update/cli.rs` 重复分支；⑩ 托盘 `pump_messages` + `WM_DESTROY` 清理（`NIM_DELETE`/`DestroyIcon`/`Box<Tray>`），`GetMessageW` -1 退出；⑪ 拆出 `fzcore\window_state.rs`，`docs\settings-reference.md` 标注 11 个未实现键。验证：fmt / clippy `-D warnings` / release 零 warning / test（87 passed）/ `build.ps1 -NoZip -NoRestart` / `scripts\smoke-p2.ps1` 8/8 通过；155 个 `.rs` / 16,785 行全部 ≤200 行。推送 GitHub 仍被网络阻断，发布前置未执行。

- **T-26 全项目审查与 P0+P1 修复**（2026-12-28，v2.0.50）：审查识别 P0 严重 2 项（私钥 ACL 过宽、生产验签可回退未签名 `asset.digest`）、P1 高危 7 项、P2 中危 10 项（保留待后续）。本轮修复全部 P0+P1：① 新增 `src\update\policy.rs` 统一信任策略（发布构建恒强制 HTTPS + 验签，明文 HTTP 仅调试构建回环；严格回环主机校验），`feed::expected_digest` 禁止未签名摘要回退，WinHTTP 回环走 `NO_PROXY`，`scripts\sign-release.ps1` 去 `-Token`、版本校验、临时私钥 ACL 收紧（`.tmp\signing\` 与 `update-signing-key.pem` 同步收紧）；② 拖拽 `is_active` 改无锁 `AtomicBool`、释放锁后绘制、`show_for` 去同步 `UpdateWindow`；③ `state::HookSnapshot` 无锁快照 + 钩子 `lparam` 保护；④ `overlay::ensure_class` 可重试；⑤ `monitor` / `zones` 缓存及失效入口、`WM_DISPLAYCHANGE` 消费开关、5 个未实现开关禁用并标注「未实现」；⑥ `watch_parent` 关闭句柄；⑦ `update\drill_server.rs` 重写为 RAII 阻塞式镜像修复偶发 404；⑧ 文档/Issue 模板/架构与设置参考同步。拆分 `keyboard_match.rs`、`update\types.rs`，全部源码 ≤200 行（150 个 `.rs` / 16,213 行）。验证：fmt / clippy `-D warnings` / release 构建零 warning / test（连续 3 次 79 passed）/ `build.ps1 -NoZip -NoRestart` / `scripts\smoke-p2.ps1` 8/8 通过。

- **T-18 更新信任链签名验签**（2026-12-27，v2.0.47）：发布侧以 RSA-2048 / SHA-256 对 `SHA256SUMS.txt` 生成分离签名 `SHA256SUMS.txt.sig`（base64），CI `release` 作业用 `secrets.UPDATE_SIGNING_KEY` + openssl 签名；Windows 更新端新增 `src\update\signature.rs`（CryptoAPI `CryptDecodeObjectEx` → `CryptImportPublicKeyInfo` → `CryptVerifySignatureW`，RSA 公钥 DER 嵌入 `signature_key.rs`，base64 解码拆至 `base64.rs`），`verify_and_extract` 先验签再按 SHA256 校验更新包，生产强制验签、仅 `FANCYZONES_UPDATE_ALLOW_INSECURE=1` 允许本地测试跳过；新增 `scripts\sign-release.ps1` 在本机上传 standalone 后重算并替换 `SHA256SUMS.txt` 与 `.sig`；新增 `scripts\smoke-p2.ps1` 隔离配置回归探针。验证：fmt / clippy `-D warnings` / test（75 passed，新增 3 项含真实 RSA 验签正例与篡改拒绝）、`build.ps1 -NoRestart`、隔离冒烟 8/8 通过。私钥由发布者配置到 GitHub Secret，不入库。v2.0.48 将本地 HTTP 镜像四场景演练固化为集成测试（新增 `src\update\drill_tests.rs` / `drill_fixtures.rs`，`cargo test` 76 passed）。

- **T-25 P2 安全加固批次**（2026-12-27，v2.0.45–v2.0.46）：① `--set` 43 键白名单（新增 `src\settings_keys.rs`，拒绝未知键与热键对象键）；② `icon.rs` 单色掩码改传全零缓冲区；③ Unix curl 增加 `--proto` / `--proto-redir` 与 HTTPS 约束一致（`http::curl_protocol_args` 单测覆盖）；④ 更新包校验/解压期间锁归档（Windows `FILE_SHARE_READ`）并在解压后复核 SHA256（`archive::verify_unchanged`），Unix 工作目录 0700；⑤ 更新助手参数 canonicalize + `new_dir`/`workdir` 名绑定旧 PID + 工作目录必须为临时根直接子目录（拆出 `src\update\helper_args.rs`），进程结束改用 `kill_in_dir` 按目录匹配不再全局强杀；⑥ 本体处理 `WM_DISPLAYCHANGE`：日志 + `drag::reset` + `reapply_snapped`。v2.0.46 修复 Windows Runner 临时目录重解析点导致的 `helper_args_are_validated` 断言不稳（测试期望路径同样 canonicalize）。验证：本地 fmt / clippy `-D warnings` / test（72 passed，新增 6）；`src\` 141 个 `.rs` / 15,367 行无超 200 行文件；Linux 分支由 CI 复核。

- **T-24 修复非 Windows 平台 Clippy 阻断发布**（2026-12-26，v2.0.43）：`src\update\mod.rs` 中被 Linux CI 判为未使用导入的 `cleanup_temp_later` 改为 `#[cfg(windows)] pub use`（仅 Windows `tray.rs` 启动时调用）；解决 tag `v2.0.42` 触发 CI 时 `Check (ubuntu-latest)` Clippy 失败导致 `Release` 作业被跳过的问题。验证：本地 fmt / clippy `-D warnings` / test（66 passed）；Linux CI 复核通过（`v2.0.44` 运行 `52077961098` 的 `Check (ubuntu-latest)` 成功、`Release` 成功，已随 v2.0.44 发布）。

- **T-23 面板悬浮提示**（2026-12-26，v2.0.42，roadmap 待做 7）：新增 `src\ui_tooltip.rs`，用原生 `tooltips_class32` + `TTF_IDISHWND | TTF_SUBCLASS` 为 25 个开关各挂一条悬浮说明，`TOOLINFO.hwnd` 指向控件父窗口、`TTM_SETMAXTIPWIDTH` 折行；新增四语言 25 条 `tip_*` 词条（`#[rustfmt::skip]` 防折行超 200 行），单测校验开关与词条一一对应；`WM_DESTROY` 销毁提示窗口。验证：fmt / clippy `-D warnings` / test（66 passed）；`.tmp` 隔离配置 UI 探针 `TTM_GETTOOLCOUNT`=25、悬停首个开关提示框可见 382×39。

- **T-22 P1 可靠性修复批次**（2026-12-26，v2.0.41）：修复审查识别的六项 P1 缺陷——① 热加载指纹改内容哈希（长度 + FNV-1a），解析失败跳过本轮保留旧状态（`Settings::try_load` / `read_array_checked` / `try_load_entries`），`replace_verified` 统一 `settings.json` 与 `applied-layouts.json` 校验覆盖与备份恢复；② `drag::on_destroy` 无条件清理 `state.snapped` / `RESTORE_SIZES` / `TRANSPARENCY`（`window_move::forget_window`）；③ 滑块子类化写对槽位（旧过程存 `GWLP_USERDATA`、`track_proc` 写 `GWLP_WNDPROC`），滚轮转发容器不再误改不透明度；④ `ui_form_save::save` 先冲突预检后写内存并返回 `bool`，`WM_CLOSE` 失败时保留窗口；⑤ 标签页 `layout` 钳制 `scroll_y` 并回写 `tab_scroll`，`WM_DPICHANGED` 按 DPI 换算；拆出 `ui_form_layout_paint.rs`，全仓库源码 ≤200 行；⑥ `WM_VSCROLL` 仅 `lparam == 0` 处理容器自身滚动条。验证：fmt / clippy `-D warnings` / test（65 passed，新增 10）；`.tmp` 隔离配置 UI 探针 7/7 通过。

- **T-21 修复 `src/bin` 源码目录被 `.gitignore` 误忽略**（2026-12-26，v2.0.39，严重缺陷）：`.gitignore` 的 `bin/` 模式（无前导斜杠）匹配任意层级目录，导致 `src\bin\fancyzones_core.rs` 从未进入任何提交——全新克隆后 `cargo build` 直接失败（`can't find bin 'fancyzones-core'`），`origin/main` 同样缺失该文件。修复：`bin/` 改为 `/bin/`、`obj/` 改为 `/obj/` 并补注释说明，源码文件补入库；已用 `git check-ignore` 与 `git status --ignored` 复核全仓库仅此一处误忽略。验证：全新 worktree（`git worktree add` 到空目录）克隆检出后 `cargo build --offline --locked` 成功。

- **T-20 设置窗口改为多标签页（Tab）结构**（2026-12-26，v2.0.39）：新增原生 `SysTabControl32` 页签控件（`src\ui_tabs.rs`），按设置类别把 9 个分组拆为 4 页——常规（拖动与吸附 / 窗口行为）、布局（布局切换 / 布局）、外观（外观 / 布局名标签）、高级（编辑器热键 / 排除的应用 / 其它）；切换时只显示当前页分组框与其控件、隐藏其余，滚动范围按当前页内容高度重算，每页独立记忆滚动位置；窗口默认尺寸 600×560、最小尺寸 480×320（均按 DPI 缩放），较矮分辨率由滚动兜底；新增四语言词条 `tab_general` / `tab_layouts` / `tab_appearance` / `tab_advanced` / `group_hotkey`。控件 ID 与既有设置项读写语义不变。验证：fmt / clippy `-D warnings` / test（49 passed）；`.tmp` 隔离配置端到端——页签控件已插入 4 项（`TCM_GETITEMCOUNT`=4），键盘导航逐页切换后可见分组与 `PAGES` 映射完全一致（4/4 OK），各页滚动范围按页重算（nMax 562 / 506 / 532 / 384），页 0 滚动至 nPos=112 切走再切回仍为 112、页 1 独立滚动到 56 互不污染，四页截图渲染正常。

- **T-19 源码模块拆分与双二进制共享模块收敛**（2026-12-26，v2.0.38，审查 M5/M9）：新增 `[lib] fancyzones_tray`（`src\lib.rs`）统一声明全部模块，`main.rs` / `bin\fancyzones_core.rs` 改为薄入口（原 `main.rs` 入口逻辑迁入 `src\entry.rs`），移除 `fancyzones-core` 的 `#[path]` 重复模块声明；`ui.rs` 1927 行拆为 16 个文件（表单构建/外观/热键字段/布局与排除面板、行控件助手、取色/保存/套用、热键与色块子类、滚动容器、窗口过程、打开与通知分发），`tray.rs` 465 行拆为 `tray_menu`/`tray_actions`/`tray_wnd`，`fzcore` 拆出 `window_info`/`window_move`/`drag_snap`/`app_runtime`/`overlay_paint`，`platform\windows_shell`、`update_apply`、`update_progress_ui`，其余超 200 行文件按读写/纯函数拆分并外置 `*_tests.rs`；行为、控件 ID 与四语言词条不变。验证：fmt / clippy `-D warnings` / test（单一库目标 49 passed，测试函数 49 个）/ `cargo build --release --offline --locked`（托盘 464,896 / 本体 340,480 字节）；`src\` 130 个 `.rs` / 13,857 行，无文件超 200 行。

- **T-15 更新与写入可靠性加固**（2026-12-26，v2.0.37）：`Store::load` 主文件损坏时从 `.bak` 自动恢复、双损坏记录 `load_error` 且 `save` 拒绝覆盖；`settings.json` 与 `applied-layouts.json` 写入增加备份、临时文件回读校验与失败还原；`store::get_int` / `json_util::number` / 热键 `code` 用 `i32::try_from` 与范围判断防截断；更新包下载大小核对、WinHTTP/curl 体积上限（1.5 GB / 16 MB）、`tar -tvf` 条目类型检查 + 解压后遍历拒绝符号链接并限制条目数/总字节、工作目录时间戳与清理跳过自身、`--apply-update` 助手参数校验。验证见 v2.0.37 CHANGELOG（fmt/clippy/test 69 passed）。
- **T-16 错误处理与日志可观测性**（2026-12-26，v2.0.37）：`update_ui` 改用毒锁恢复；`FancyZonesCore.log` 1 MiB 轮转 `.old` 并安装 panic 钩子；新增 store/update/助手参数/HTTP 约束 12 个测试。验证见 v2.0.37 CHANGELOG。
- **T-17 发布与依赖治理**（2026-12-26，v2.0.37）：Windows 完整独立版资产改名 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`（`feed`/`build.ps1`/文档同步）；发布构建强制 HTTPS 更新地址（本地测试 `FANCYZONES_UPDATE_ALLOW_INSECURE=1`）；`rust-version = "1.88"`；新增 `.github\dependabot.yml`；Actions 固定 commit SHA 并新增 RustSec `audit` 作业。验证见 v2.0.37 CHANGELOG。
- **T-14 命令行 `--sethotkey` 接入热键冲突预检**（2026-12-26，v2.0.34，T-2 遗留）：`src\cli.rs` 的 `--sethotkey` 在写入 `settings.json` 前调用 `hotkey_probe::check_change` 试注册（与当前配置相同放行），被占用时输出 `hotkey_conflict` 提示且不保存（`#[cfg(windows)]`）；`cli.rs` 新增 2 个单元测试。验证：fmt / clippy `-D warnings` / test（23+34=57 passed）；`.tmp` 配置副本端到端——外部进程占用 `Win+Ctrl+Alt+Shift+F9` 时被拒绝且 `settings.json` 哈希未变，同当前组合 `Win+Shift+反引号` 与空闲组合 `Win+Ctrl+Alt+F10` 正常保存。
- **T-13 FancyZones 主程序（本体）Rust 完全重构并纳入发行包**（2026-12-26，v2.0.33）：新增 `fancyzones-core` 第二二进制（`src\bin\fancyzones_core.rs` + `src\fzcore\` 18 个 `.rs` 文件，产物 `FancyZonesCore.exe`），实现单实例/父进程监控/消息循环、设置模型、显示器与工作区、分区像素几何（含 priority-grid 1–11 预定义与 spacing）、400ms 配置热加载、GDI 覆盖层、拖拽吸附、低层键盘钩子与热键、`editor-parameters.json` 与编辑器拉起、诊断 `--version`/`--dump-zones`/`--zone-at`；托盘/更新/`build.ps1` 切换到 `FancyZonesCore.exe` 并移除发行包内 `PowerToys.FancyZones.exe`；文档与许可同步。验证：fmt / clippy `-D warnings` / test（23+32 passed）、`.tmp` 隔离副本诊断/单实例/热加载/托盘拉起/模拟编辑器热键、真实配置哈希未变、`app\` 214.7 MB / 646 文件与 zip 清单核对通过；拖拽覆盖层与键盘吸附的人工桌面交互待用户确认。

- **应用内检查更新与在线安装**（2026-12-26，v2.0.26–v2.0.28）：`src\update\` 共享核心（版本比较、GitHub Release 解析与平台资产选择、强制 SHA256 校验、WinHTTP/curl 下载、安全解压、`--check-update` / `--update` / `--apply-update`、Windows 更新助手目录替换与回滚、macOS/Linux 原子替换可执行文件）、Windows 更新确认与进度窗口、托盘「检查更新…」、启动 3 秒后静默检查（气泡）与设置面板「检查更新」按钮、四语言词条。Windows 只认完整独立版 `fancyzones-standalone.zip`；校验值缺失即中止。验证：`cargo fmt --check`、`clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（32 passed）、本地 HTTP 模拟源端到端（302 重定向、校验失败/缺失、恶意路径拒绝、临时目录清理）；`v2.0.28` Release 已发布。
- **CI 放宽 macOS 阻塞**（2026-12-26，v2.0.25）：`.github\workflows\build.yml` 把 macOS 拆为独立 `check-macos` / `build-macos` 作业并设 `continue-on-error: true`，`release` 仅依赖 `version / check / build`；v2.0.28 CI 中 Windows/Linux 检查、4 个构建与 `Release` 全部成功。
- **修复首次跨平台 CI 暴露的构建缺陷**（2026-12-26，v2.0.22）：`src\macos\ffi.rs` / `ax.rs` 改用 `CFStringCreateWithCString` 运行时构造属性名 + `OnceLock` 缓存（修 macOS arm64 链接未定义符号）；CI 补 `libc6-dev-arm64-cross`（修 Linux ARM64 交叉链接）。Linux ARM64 已经 CI 验证；macOS 待 CI 获得 runner 或真机验收。
- **T-3 编辑器 self-contained 发布**（2026-12-26，v2.0.20）：`E:\Github\PowerToys\build-fancyzones.ps1` 改为 `SelfContained=true` + `RuntimeIdentifier=win-x64`，编辑器自带 .NET 11 运行时；`app\` 646 文件 / 215.5 MB。剥离 dotnet 环境的裸机验证热键可拉起编辑器。
- **T-12 完善三平台构建工作流**（2026-12-26，v2.0.19）：`.github\workflows\build.yml` 重写为 `version → check / build / release` 四作业（Windows/Linux 四目标 + 非阻塞 macOS 双目标），`v*` tag 自动生成 `SHA256SUMS.txt` 并发布 GitHub Release；新增本地打包脚本 `scripts\package.ps1` / `scripts\package.sh`。
- **T-5 补齐剩余设置项**（2026-12-25，v2.0.16）：接入 `docs\settings-reference.md` 中 14 个未接入项（2 开关、5 取色器、5 整数输入等），面板达 25 开关 / 6 取色器 / 5 整数输入；修复 `scroll_proc` 未转发子控件通知导致的取色、套用、列表与脏标记失效。
- **T-4 托盘与设置面板多语言**（2026-12-25，v2.0.15）：新增 `src\i18n\`（简中/繁中/英文/日文，LANGID 检测、`FANCYZONES_LANG` 覆盖、缺失回退简中，四语言键集一致性测试）。
- **修复进程名匹配缺陷**（2026-12-25，v2.0.14）：`exe_name_matches` 兼容带/不带 `.exe` 与大小写，进程查找与结束共用。
- **T-2 编辑器热键冲突预检**（2026-12-25，v2.0.13）：新增 `src\hotkey_probe.rs`，面板保存前试注册检测占用并拒绝保存；命令行 `--sethotkey` 已于 v2.0.34 补齐（T-14）。
- **T-9 跨平台第一阶段**（2026-12-25，v2.0.8）：新增 `platform\` / `backend\` / `cross_platform.rs` 平台分层与共享 CLI，Windows 行为不变。
- **T-8 临时文件管理规范**（2026-12-25）：统一 `.tmp\` 入口与 `docs\temp-files.md`，`build.ps1 -CleanTmp`，`.gitignore` 忽略。
- **T-7 外壳 Rust 重写**（2026-12-25）：C#/WinForms 外壳改为 Rust + 原生 Win32，零新依赖、免 .NET 运行时；旧 C# 代码已按用户确认删除。
- **T-6 许可合规修复**（2026-12-25）：`LICENSE` 纯 MIT + `THIRD-PARTY-NOTICES.md` 随包分发；仓库转公开，v1.0.1 资产已替换。
- **T-0 接力基础设施**（2026-12-25）：建立 `docs\TASKS.md` / `docs\STATE.md`；修构建锁文件与 CLI 输出抓取问题。
- **基础能力**：从 PowerToys 源码单独构建 FancyZones 本体（静态 CRT + LTCG，1.11 MB）；托盘宿主（图标/编辑器/重启/配置目录/开机自启/退出）；设置面板（开关/高亮色/不透明度/排除应用）；设置热加载；`--get` / `--set` / `--sethotkey` / `--layouts` / `--path`；自启快捷方式自动重建；只读布局列表；布局套用与回滚（`--monitors` / `--apply-layout` / `--restore-applied`）；滚轮误改与焦点滚到底部修复。

## 受阻

### T-10 多平台：macOS 原生界面与完整窗口吸附后端

- **阻塞原因**：本机无 macOS 工具链与真机，无法本地编译链接与验收；需 macOS 真机验收（含辅助功能授权）或 `macos-latest` CI 获得 runner。
- **路线决议**（2026-12-27）：保持 macOS CI 非阻塞，等待 hosted runner 可用时自动编译验收；本轮不新增代码。
- **现状**（v2.0.10 共享核心，v2.0.11 源码完成，v2.0.22 链接修复）：`src\macos\` 用 AppKit 菜单栏托盘 + 设置面板，自建 Accessibility + Quartz 吸附后端；`zone_geometry\`、`layout_assignments\`（`macos-layouts.json`）与 `backend\macos.rs` 已接入。仅经 Windows feature 模拟 clippy 与单测验证，真机链接/运行、`objc_msgSend` 结构体 ABI 未验证。macOS CI 作业自 v2.0.16 起多次因 hosted runner 容量不足排队被取消；v2.0.25 起改为非阻塞作业，不影响 Windows/Linux 发布（最新成功发布 `v2.0.28`，macOS 归档仍缺）。
- **验收**：macOS 真机（授予辅助功能权限）上能打开原生面板读写配置，套用布局到指定显示器后拖窗能吸附。

### T-1 布局切换：面板里选布局，套到指定显示器（实现完成，待人工真机复测）

- **阻塞原因**：剩余为人工真机操作，需用户在本机手工确认。
- **已完成**（v2.0.3 代码，v2.0.4 真机配置验证，v2.0.6 截图与表头修复）：面板「目标显示器」+「套用到所选显示器」、`--monitors` / `--apply-layout` / `--restore-applied`；真实配置套用与回滚、本体 FileWatcher 热重载（PID 未重启，日志出现 `Initialize layout`）、`monitor-number` 回退匹配均已验证；三张面板截图更新，修复布局列表表头缺 `\0` 结尾导致文字串行。
- **剩余验收**：自动化探针（v2.0.44，隔离配置）已验证运行中套用布局热加载、拖拽吸附、键盘吸附、同分区切换、`restoreSize` 与回滚；剩人工真机确认覆盖层分区高亮目视效果，以及换分辨率/显示接口后再套一次。

### T-11 多平台：Linux 原生界面与完整窗口吸附后端

- **阻塞原因**：缺 Linux 桌面环境（X11 与 Wayland 至少各一种）与对应工具链，本机无法编译运行与验收。
- **路线决议**（2026-12-27）：待提供 X11/Wayland 桌面环境后再启动，本轮不新增代码。
- **方向**：桌面原生托盘与设置面板（X11/Wayland 分别处理），自建 X11/EWMH（Wayland 按合成器协议）吸附后端；配置目录 `$XDG_CONFIG_HOME/fancyzones` 或 `~/.config/fancyzones/`。共享核心与 CLI 已可用（v2.0.10）。
- **验收**：Linux 桌面（X11 与 Wayland 至少各一种）上能打开原生面板读写配置，套用布局到指定显示器后拖窗能吸附。

## 明确不做

- 不接管布局编辑：增删改仍交给官方编辑器（同 `docs\roadmap.md`）
- 不修改 PowerToys 业务源码（仅 `global.json` SDK 版本适配、`build-fancyzones.ps1` 构建脚本与编辑器发布参数，见 T-7/T-3）
- 不附带安装程序：解压即用
