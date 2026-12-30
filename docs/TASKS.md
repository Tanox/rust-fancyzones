# 任务清单

唯一任务清单。只做这里面的项；新想法先落进本文件再执行。
状态区只保留 **未完成 / 受阻 / 明确不做**；已完成任务统一归档在 `docs/tasks-done.md`（按时间倒序，新完成条目追加在顶部）。

## 未完成

### T-90 全面审查高优先级修复（H1–H5，进行中，2026-12-30 用户选定）

- **范围**：依据三路只读全面审查（架构 / 代码实现 / 测试与鲁棒性，HEAD `314ba38`、v2.0.120）的高优先级 5 项，要求保持原有功能不变、不引入额外技术栈；中/低优先级项视工作量在 CHANGELOG 逐条登记，不在本轮顺手重构。
- **H1 未挂载卡片模块（门禁假绿）**：`src/editor_cards_geom.rs`（178 行，含 8 项单测 `editor_cards_geom_tests.rs`）与 `src/editor_thumbs.rs`（64 行，`use super::templates` 错、`#[path = "editor_thumbs_tests.rs"]` 文件不存在）未接入 `src/editor.rs`；修复模块挂载与引用、补 `editor_thumbs_tests.rs`（或按实际能力取舍）、修 `docs/testing.md:27` 失实声明，并加「mod 树覆盖 / `#[test]` 文本数 == 编译用例数」类门禁检查。
- **H2 CI 门禁缺口**：`.github/workflows/build.yml` 的 `check` 缺 `probe-t39.ps1`/`probe-t33.ps1`、200 行硬顶、i18n 四语言 200 行/键集、`app.manifest` 版本与 `Cargo.toml` 一致校验；`probe-t33.ps1` 的 `\d+ passed` 未锁数量且 5 个隔离副本只校验 1 个哈希；CI 仅查 `PROBE PASS` 存在。补齐上述断言与步骤（不改现有功能）。
- **H3 PROC-01 编辑器参数协议**：托盘 `open_editor`（`src/tray_actions.rs:48-65`）拉起编辑器前不写 `editor-parameters.json`，编辑器回退 1920×1080（多屏错误）；本体启动写一次或托盘→本体消息协议。
- **H4 写盘并发原子性**：`store_io::write_verified` 的 `.bak` 拷贝在 `WriteLock` 外（`src/store_io.rs:106-112` vs `:68`）、`backup_export::export_to` 同理、`backup_restore_apply::apply_plan` 预检与逐文件写不在同一把锁且多文件失败只回滚当前文件、`fzcore/editor.rs:91-97` 固定 `.tmp` 名且无锁；统一纳入 `WriteLock` 作用域 + 恢复失败逆序回滚 + 参数文件走统一写层。
- **H5 句柄/监听线程生命周期**：`fzcore/watch_event.rs` 的 `start_events` 无单实例守卫、`stop_events` 不 join、退出后可能投递旧 `HWND`；`find_mouse_hook.rs` 先存 `TARGET` 再装钩；14 处 `AtomicIsize` HWND 散落。抽 `AtomicHwnd` 类封装、CAS 单实例、join 或先停线程再销毁窗口。
- **状态**：三路只读审查已完成（高 5 / 中 12 / 低 15）；本条目执行 H1–H5，架构设计 → 工程师实施 → QA 统一门禁 → 版本与文档收尾。

### T-88 后续批次：设置面板与布局编辑器界面对齐上游（T-88c 进行中 / T-88d 待排期）

- **范围**：比对上游 FancyZones 设置 UI 的界面改进本轮只做了第一批（T-88a 布尔开关自绘 + 行内说明、T-88b 两个枚举改下拉，已随 v2.0.117 落地并通过统一门禁，完整条目见 `docs/tasks-done.md`），本段只保留未做的后续批次。
- **T-88c 布局编辑器卡片化（进行中，2026-12-31 用户选定，走标准 SOP：架构师设计 → 工程师实施 → QA 统一门禁）**：编辑器布局列表改卡片 / 缩略图网格（对齐上游卡片式窗口与布局预览缩略图；模板卡片语义已定为「以模板新建自定义布局」），含卡片选中态、缩略图按分区实时缩略、键盘上下选择与双击套用、`WM_DPICHANGED` 补全；受原生 Win32 + GDI 自绘与单源码文件 ≤200 行约束；缩略图基于现有 `editor_preview::preview_zones` 的分区几何，当前选中列表项与「默认布局」按钮功能保留。
- **T-88d 面板信息架构**：设置面板剩余信息架构差异（分组折叠与页签重排、其余校验与提示对齐上游设置页、暗色主题），需与已落地现状（「备份与恢复」已移到「关于」页、27 个自绘开关 + 2 个下拉）合并评估后再动手；状态**待排期**。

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
