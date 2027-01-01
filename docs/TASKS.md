# 任务清单

唯一任务清单。只做这里面的项；新想法先落进本文件再执行。
状态区只保留 **未完成 / 受阻 / 明确不做**；已完成任务统一归档在 `docs/tasks-done.md`（按时间倒序，新完成条目追加在顶部）。

## 未完成

### T-88 后续批次：设置面板与布局编辑器界面对齐上游（T-88d 待排期）

- **范围**：比对上游 FancyZones 设置 UI 的界面改进已做两批（T-88a 布尔开关自绘 + 行内说明、T-88b 两个枚举改下拉，随 v2.0.117；T-88c 布局编辑器卡片化，随 v2.0.122），完整条目见 `docs/tasks-done.md`）。本段只保留未做的后续批次。
- **T-88d 面板信息架构**：设置面板剩余信息架构差异（分组折叠与页签重排、其余校验与提示对齐上游设置页、暗色主题），需与已落地现状（「备份与恢复」已移到「关于」页、29 个自绘开关 + 2 个下拉）合并评估后再动手；状态**待排期**。
- **T-88f 首次引导与设置搜索**（审查报告 P1 项，待排期）：`i18n` 无「首次/引导/欢迎」词条，首次打开没有一句话说明面板能做什么；48 个设置键无搜索入口。
- **T-88g 排除应用改列表 + 备份恢复搬家**（审查报告 P2 项，待排期）：排除应用现在是多行编辑框，上游是「添加应用」列表；「备份与恢复」在关于页偏挤，考虑独立页或折叠区。

### T-92 后续待排期（全量修复未覆盖的结构与 P2 项，审查基线 v2.0.129）

状态**待排期**；本轮已落地的安全/健壮性、性能、去重、门禁与文档修复见 `docs\tasks-done.md`。

- **WinEvent 回调异步化**：`src/fzcore/app_runtime.rs:39-64` 的 `win_event_proc` 把重活搬进本体窗口过程，需设计消息合并语义，避免钩子回调线程阻塞。
- **配置轮询预筛**：`src/fzcore/watch.rs` 400ms 轮询加 `mtime + len` 预筛，减少无变更时的读盘与哈希开销。
- **寻找鼠标指针呈现优化**：`src/fzcore/find_mouse_win.rs` 每条 move 消息 `GetDC(None) + UpdateLayeredWindow` 做 DC 缓存/节流。
- **配置写层加固**：`src/store_io.rs` 临时文件改 `create_new` 防符号链接跟随 + `RUST_FANCYZONES_CONFIG_DIR` 绝对路径校验。
- **窗口类冒充防护**：`src/platform/win_role_process.rs::hwnd_by_class` 加进程路径校验，防同用户伪冒。
- **消息号登记表**：`src/fzcore/messages.rs` 扩成全窗口 WM_APP 登记表，按窗口分组做互异断言。
- **fzcore→外壳依赖倒置**：消息号 / DPI / `Monitor` 模型迁到中性模块 + `pub use` 桥。
- **`unsafe` 注释补齐**：存量约 350+ 处补 `// Safety` 与边界假设，分批推进。
- **结构收拢**：`Form` 50 字段拆分、`src` 平铺目录收拢。
- **覆盖层负载优化**：`src/fzcore/overlay_paint.rs` payload 改 `Arc`，免每帧 4 次 `clone()`。
- **网格解析合并**：`src/zone_geometry/parse_grid.rs` 与 `src/editor_grid_parse.rs` 解析实现合并（本轮已各自补 256 行列 clamp，未合并）。
- **GDI 判空收敛**：其余 19 处 `CreateSolidBrush` / `CreateFontIndirectW` 不判空处收拢为统一助手。
- **MSRV 守卫**：`Cargo.toml` `rust-version = "1.88"` 无人守护，加 MSRV CI job 或删声明。
- **文档长行**：`docs/architecture.md:73` 单行 1966 字符拆成表。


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
