> 维护者：Sut（sutchan） · 更新日期：2026-12-31 · 适用版本：2.0.130

# 测试说明

本文件说明仓库的测试层级、覆盖范围、运行方式与隔离要求。开发流程与门禁见 [`development.md`](development.md)，故障排查见 [`troubleshooting.md`](troubleshooting.md)。

## 1. 测试层级

| 层级 | 载体 | 验证内容 | 是否接触真实配置 |
|---|---|---|---|
| 单元测试 | `cargo test --offline --locked`（内联 `#[cfg(test)]` 与平铺外置 `*_tests.rs` / `*_tests_*.rs` 子模块） | 纯逻辑、解析、校验、写层、几何与状态机 | 否（使用临时目录 / 内存数据） |
| CLI 与安全冒烟 | `scripts\smoke-p2.ps1` | `--set` 白名单、类型校验、CLI 写入不触碰真实配置 | 否（隔离目录 `.tmp\config-test-p2\`） |
| 本体诊断探针 | `app\rust-fancyzones.exe --core --probe`、`scripts\probe-t33.ps1` | 覆盖层像素级校验、非零工作区原点换算、分辨率变化重算、已吸附窗口重摆、几何与分区命中 | 否（只读，探针脚本用隔离副本 `.tmp\config-test-t33\`） |
| 编辑器诊断探针 | `scripts\probe-t39.ps1` | 读取布局 → 预览 → 保存写回 → 本体热加载 → 新增/删除 → 网格单元格 / 画布分区 / 默认布局写回 | **会写配置**，必须隔离（`.tmp\config-test-t39\`） |
| 构建与产物检查 | `.\build.ps1 -NoZip -NoRestart`、CI 资源校验 | 发布构建、`app\` 白名单 3 文件、exe 资源（图标 / 版本 / 清单） | 否（构建脚本会结束运行中的进程） |
| 仓库门禁 | `scripts\check-repo-gates.ps1`、`scripts\check-test-parity.ps1` | G1 单文件 ≤200 行、G2 i18n 10 语言 × 2 分片共 20 文件各 ≤200 行、G3 mod 树无孤儿 `.rs`、G4 每个 `#[path]` 目标存在、G5 `app.manifest` / `Cargo.lock` 版本一致、G6 `scripts\*.ps1` 带 UTF-8 BOM、G7 `README.md` 当前版本与 `Cargo.toml` 一致、G8 落地页 `index.html` 引用的 `landing/` 资源存在且四语言词条键集一致、G9 本机装了 `x86_64-unknown-linux-gnu` / `x86_64-apple-darwin` 时这两个目标都能 `cargo check`；每个 `#[test]` 都必须出现在 `cargo test --list` 里（抓「写了测试但没编译」的假绿） | 否（只读源码与用例列表） |
| 手工验收 | 人工操作 | 面板视觉与交互、编辑器和托盘真机体验、多 DPI / 多显示器、托盘与开机自启 | 真机需谨慎备份 |

## 2. 测试范围（按领域）

| 领域 | 主要测试文件 / 模块 | 覆盖要点 |
|---|---|---|
| 设置与写层 | `store_tests.rs`、`store_io_tests.rs`、`settings_keys_tests.rs`、`json_util_tests.rs` | `.bak` 恢复、保留未知键与顺序、写后校验、白名单与范围校验、容错 JSON 读取 |
| 布局与几何 | `layout_hotkeys_tests.rs`、`cli_layout_hotkey_tests.rs`、`src\zone_geometry\tests.rs`、`parse_tests.rs` | 45 键一致性与热键条目占用、分区解析（grid/canvas/rows/columns/priority-grid/focus）、命中与像素换算 |
| 命令行 | `cli_tests.rs`、`cli_layout_hotkey_tests.rs` | 参数解析、输出文本、拒绝非法键值 |
| 备份与恢复 | `backup_format_tests.rs`、`backup_restore_tests*.rs` | 规范化 JSON 与 FNV-1a 校验和、格式解析、恢复计划、TOCTOU 防护、合并与回滚、隔离目录端到端 |
| 更新 | `src\update\feed_tests.rs`、`tests.rs`、`install_win_tests.rs`、`install_win_overwrite_tests.rs`、`http_win_tests.rs`、`drill_tests.rs` | 版本比较、Release 解析与资产选择、SHA-256 与 RSA 验签、归档布局归一化、更新助手参数校验、原地覆盖安装（备份/回滚/旧文件保留/空包拒绝）、本地演练服务器 |
| 编辑器 | `editor_data_*_tests.rs`、`editor_grid_tests.rs`、`editor_grid_resize_tests.rs`、`editor_canvas_tests.rs`、`editor_canvas_snap_tests.rs`、`editor_preview_tests.rs`、`editor_backbuffer_tests.rs`、`editor_cards_geom_tests.rs`、`editor_thumbs_tests.rs` | `custom-layouts.json` 读写、网格合并/拆分/比例、画布拖动/缩放/磁吸、预览缩放、双缓冲、卡片网格几何与缩略图缩放 |
| 托盘与面板 | `ui_toggle_tests.rs`、内联单测（`ui_metrics` 尺寸约束与页签分组覆盖） | 面板布局高度约束、自绘开关、保存与套用布局（事件分发走 `ui_form_events.rs` 运行时路径，无独立单测） |
| 本体（Windows） | `src\fzcore\*_tests.rs`：`zones_tests`、`viewport_tests`、`commands_*_tests`、`drag_wheel_tests`、`window_move_tests`、`window_props_tests`、`app_reapply_tests`、`app_history_tests`、`watch_tests`、`overlay_render_tests`、`settings_tests`、`desktop_tests`、`keyboard_tests` | 分区算法、坐标换算、键盘吸附与旋转、拖拽滚轮切换、窗口移动与属性、热加载、历史记录、桌面与设置 |
| 寻找鼠标指针 | `find_mouse_detect_tests.rs`、`find_mouse_anim_tests.rs`、`find_mouse_geom_tests.rs`、`find_mouse_scale_tests.rs`、`find_mouse_scale_edge_tests.rs`、`find_mouse_cursor_ids_tests.rs`、`find_mouse_icon_tests.rs`、`find_mouse_paint_tests.rs`、`find_mouse_hook_tests.rs`、`find_mouse_tests.rs` | 晃动判定状态机、动画时间轴、窗口几何与光晕（含倍率 1.0–5.0 × DPI 96–240 的重采样滤波支撑余量）、CPU 双三次重采样（`scale=1` 恒等、热点亚像素对齐、斜边抗锯齿、alpha 能量守恒、预乘合法性、边界裁剪与非法参数）、光标槽位编解码/隐藏判定/形状切换、源图取像素与旧式光标透明度修正、整体不透明度、坐标打包与消息/计时器号互斥（测试不真实调用 `SetSystemCursor`/`SPI_SETCURSORS`） |
| macOS | `macos-layouts.json` 读写与格式单测、跨平台编译检查 | 布局绑定存取与校验；原生行为待真机验收 |

## 3. 运行方式

### 3.1 本机准备

```powershell
# 缺 Windows SDK 导入库时先生成应急库（.tmp\msvc-lib\），build.ps1 会自动接入
.\scripts\prepare-msvc-libs.ps1
# 手工跑 cargo 前先加载环境
. .\.tmp\msvc-lib\env.ps1
```

本地依赖只用缓存，cargo 一律加 `--offline --locked`。

### 3.2 单元测试

```powershell
cargo test --offline --locked                              # 全部测试
cargo test --offline --locked store                        # 按名称过滤
cargo test --offline --locked -- --list                    # 列出全部用例
```

同时建议跑格式与 lint，与 CI 对齐：

```powershell
cargo fmt --all -- --check
cargo clippy --offline --locked --all-targets -- -D warnings
```

### 3.3 构建与探针

```powershell
.\build.ps1 -NoZip -NoRestart            # 构建 app\rust-fancyzones.exe（先结束运行中的实例）
.\scripts\smoke-p2.ps1                    # CLI 白名单与隔离写入
.\scripts\probe-t33.ps1                   # 本体只读探针（隔离副本）
.\scripts\probe-t39.ps1                   # 编辑器探针（隔离目录，会写配置）
.\scripts\check-repo-gates.ps1             # 仓库门禁 G1–G9：200 行 / i18n / mod 树 / #[path] / 版本 / 脚本 BOM / README 版本 / 落地页 / 跨平台编译
.\scripts\check-test-parity.ps1            # 测试对账：每个 #[test] 都必须被编译（需先能 cargo test）
```

也可以手工调用诊断（注意 GUI 子系统进程抓输出要经 `cmd /c` 重定向）：

```powershell
app\rust-fancyzones.exe --core --version
app\rust-fancyzones.exe --core --dump-zones
app\rust-fancyzones.exe --core --zone-at 100,100
cmd /c "app\rust-fancyzones.exe --core --probe > .tmp\probe.out 2>&1"
```

探针输出 `PROBE PASS/FAIL` 与汇总行；`--core --probe` 有失败项时退出码为 1。编辑器 `--probe` 会改名、改间距并写 `.bak`，只能在隔离目录运行。

### 3.4 真机手工验收

- 面板：5 个标签页内容、控件缩放（100% / 125% / 150% / 200% DPI）、保存并生效、热键录制冲突提示、备份与恢复流程。
- 托盘：右键菜单、双击进面板、开机自启开关与快捷方式重建、更新检查。
- 吸附：拖拽吸附与悬停切换、键盘吸附、快速套用布局、布局名标签、旋转模式、寻找鼠标指针。
- 截图只截窗口 rect，不截全屏；截图证据写入 `docs\` 而非 `.tmp\` 长期保留。

## 4. 隔离与安全要求（必须遵守）

- **不得写真实配置**：任何测试或探针前把 `RUST_FANCYZONES_CONFIG_DIR` 指向 `.tmp\` 下的副本（如 `.tmp\config-test`），测完清理。真实配置目录为 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\`。
- **动开机自启前**先备份 `rust-fancyzones.lnk`，测完还原；同一用户只会有一个托盘与一个本体（互斥量 `Local\rust-fancyzones_SingleInstance`、`Local\rust-fancyzones-core_InstanceMutex`）。
- **临时文件只放 `.tmp\`**（见 [`temp-files.md`](temp-files.md)），会话结束删除；不要把临时脚本、输出或截图散落在仓库根目录。
- **可重复与无时序抖动**：测试不依赖真实网络、不依赖跨秒时间戳；涉及文件系统的测试用独立临时目录并避免并行冲突。

## 5. CI 对应关系

`.github\workflows\build.yml` 的作业：

| 作业 | 运行环境 | 内容 |
|---|---|---|
| `version` | ubuntu-latest | 从 `Cargo.toml` 读版本，校验 `Cargo.lock` 与 tag 一致 |
| `check` | windows-latest、ubuntu-latest | fmt、clippy `-D warnings`、test、debug build；Windows 额外跑 G1–G8 仓库门禁、测试对账、`probe-t33` / `probe-t39`（隔离配置）与 exe 资源/版本校验 |
| `audit` | ubuntu-latest | RustSec 依赖审计 |
| `check-macos` | macos-latest | 非阻塞的 fmt / clippy / test / debug build |
| `build` | Windows / Linux × x64 / arm64 | `needs: [version, check]`——门禁没过不构建；release 二进制 `--version` 自检、打包归档、Windows 归档 3 文件断言 |
| `build-macos` | macos-latest | 非阻塞的 macOS 归档构建 |
| `release` | ubuntu-latest | 打 `v*` tag 时校验资产、生成 `SHA256SUMS.txt` 并断言覆盖全部归档、签名并发布 |
| `attach-macos` | ubuntu-latest | macOS 归档产出后补挂到对应 Release |

本地提交前最低要求：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全部零 error 零 warning；动 exe 产物时追加 `.\build.ps1 -NoZip -NoRestart` 与两个探针脚本。**发布构建只在 CI 做**：本地 `build.ps1` 产出的 `-local.zip` 不是发布资产。
