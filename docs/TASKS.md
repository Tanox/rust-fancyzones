# 任务清单

唯一任务清单。只做这里面的项；新想法先落进本文件再执行。
状态区只保留 **未完成 / 受阻 / 明确不做**；已完成任务统一归档在 `docs/tasks-done.md`（按时间倒序，新完成条目追加在顶部）。

## 未完成

### T-88 后续批次：设置面板与布局编辑器界面对齐上游（T-88d 待排期）

- **范围**：比对上游 FancyZones 设置 UI 的界面改进已做两批（T-88a 布尔开关自绘 + 行内说明、T-88b 两个枚举改下拉，随 v2.0.117；T-88c 布局编辑器卡片化，随 v2.0.122），完整条目见 `docs/tasks-done.md`）。本段只保留未做的后续批次。
- **T-88d 面板信息架构**：分组折叠 v2.0.177 已落地（12 个分组框改自绘 + 点标题条收起/展开）；整数输入校验 v2.0.178 已落地（失焦即纠正，保存共用同一判定）；暗色主题 v2.0.179 已落地（`ui_theme` 统一调色板 + 三支缓存画刷，自绘面与窗口底色/文本配色统一，浅色外观不变），三者详见 `docs/tasks-done.md`；**剩余待排期**：其余校验与提示（颜色/热键文案对齐上游）、原生控件（按钮/下拉/列表/页签）随系统暗色化（需 uxtheme 未公开入口，取舍待定）。
- **T-88f 首次引导与设置搜索**（审查报告 P1 项）：**已完成**——首次引导 v2.0.172（`fancyzones_firstRunSeen` 写回后不再打扰，`RUST_FANCYZONES_NO_FIRST_RUN` 可抑制）；搜索入口 v2.0.175（底栏搜索框按分组过滤 + 自动跳页，见 `docs/tasks-done.md`）。
- **T-88g 排除应用改列表 + 备份恢复搬家**（审查报告 P2 项）：**已完成**——排除应用 v2.0.173（列表 + 文件选择框 + 删除所选，存盘仍是 `\r` 分隔串）；「备份与恢复」v2.0.176 独立成页（标签页 5 → 6）。

### T-92 后续待排期（全量修复未覆盖的结构与 P2 项，审查基线 v2.0.129）

状态**待排期**；本轮已落地的安全/健壮性、性能、去重、门禁与文档修复见 `docs\tasks-done.md`。

- **fzcore→外壳依赖倒置（v2.0.164 已完成）**：消息号 v2.0.143 迁到 `src\wm_app_ids.rs`；DPI 换算（`dpi_scale`/`scaled`）、`Monitor`、`MonitorGeom` 于 v2.0.164 迁到中性模块 `src\monitor_model.rs`，原路径 `pub use` 桥保留，调用点零改动。
- **`unsafe` 注释补齐（分批）**：全仓库 461 处 `unsafe`，`src\platform\` 20 处已于 v2.0.144 补齐 `// SAFETY:`；仍待补：`fzcore\` 41 处（第二至八批已补 113 处：寻找鼠标指针闭环 20、`system_theme` 3、`probe_window_win` 4、`layout_label_win` 4、第四批 17、第五批 17、第六批 16、第七批 17、第八批 12）、`macos\` 63（本机不编译，暂缓）、**`src` 根与 `src\update\` 已全部补完（第十九批 24 处，缺口归零）**；第九至十九批各补 16/16/17/17/17/16/32/33/35/24 处，`fzcore\` 113 处、`src\platform\` 20 处更早已完成。仅剩 `macos\` 63 处（本机不编译，暂缓）。每批只写「谁保证有效 / 容量 / 所有权 / 释放路径」，不复述代码。
- **结构收拢：已完成（v2.0.165–v2.0.171）**。① `Form` 46 字段 → **8 字段**（`hwnd`/`metrics`/`data`/`pane`/`rows`/`collections`/`inputs`/`controls`），子结构都在 `src\ui_form_state.rs`：`Pane`（滚动与页签）、`Metrics`（DPI 与字体）、`Controls`（动作型控件）、`Inputs`（输入类控件）、`Collections`（10 个 `Vec`）、`Rows`（分组与摆放）、`Data`（配置内存态与脏标记）；顺带拆出 `ui_form_excluded.rs`、`ui_form_restyle.rs`、`ui_tooltip_tips.rs`。② `src` 平铺目录收拢：63 个 `editor_*.rs` → `src\editor\`、45 个 `ui_*.rs` → `src\ui\`（根目录 180 → 72 个 `.rs`），模块根 `editor.rs`/`ui.rs` 不动，107 处 `#[path]` 改为子目录前缀 + `lib.rs` 的 `editor_templates` 补显式路径。
- **MSRV 守卫（v2.0.163 已完成）**：`build.yml` 新增 `msrv` 作业（读 `Cargo.toml` 的 `rust-version` → 该工具链 `cargo check --locked --all-targets`），已进 `release.needs` 与必选作业表。


## 受阻

### T-52（已关闭）macOS 归档已真实发布

- **结论**：根因是 ttach-macos 的 gh release upload 缺 --repo（作业不 checkout，gh 无 git 上下文），不是 runner 供给。v2.0.136 已发布 6 个归档（含 -macos-arm64.zip / -macos-x64.zip）与重签的 SHA256SUMS.txt，归档条目数经 CI 断言等于归档数。详见 docs\tasks-done.md。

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
