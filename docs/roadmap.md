# 路线图

## 已完成

- [x] 从 PowerToys 源码单独构建 FancyZones 本体（静态 CRT + LTCG，1.11 MB）
- [x] 外壳用 **Rust + 原生 Win32** 完整重写（旧 C#/WinForms 版已按用户确认删除）：单文件约 441 KB（含自动更新功能；最初 293 KB），不再需要 .NET 运行时
- [x] 托盘宿主：图标、编辑器入口、重启、配置目录、开机自启、退出
- [x] 启动时锁定工作目录，修掉热键找不到编辑器的隐患
- [x] 设置面板：25 个开关 + 6 个颜色取色器 + 5 个整数输入 + 高亮不透明度 + 排除应用
- [x] 设置热加载（依赖本体自带的 FileWatcher，无需重启）
- [x] 命令行 `--get / --set / --sethotkey / --layouts / --settings / --path`
- [x] 自启快捷方式在程序搬目录后自动重建
- [x] 布局列表（只读）：列出自定义布局、结构、占用显示器，双击进编辑器
- [x] 编辑器热键录制：点一下按组合键，写进 `fancyzones_editor_hotkey` 对象，本体立即重注册（已实测 Win+Alt+` 切换后立刻生效，再切回原键同样生效）
- [x] 布局切换：面板里选布局套到指定显示器，写入 `applied-layouts.json`（`EnumDisplayDevices` 拼 `monitor-instance`，兼容同 `monitor-number` 的旧条目；写前备份 `.bak`、写后回读校验）
- [x] 滚轮误改滑块、焦点自动滚到底部的两个交互问题
- [x] 多平台第一阶段（v2.0.8）：建立 `platform\` 平台抽象层（Windows/macOS/Linux cfg 分流）、`backend\` 窗口布局后端接口 `WindowBackend` 与三平台骨架入口 `cross_platform.rs`；Windows 行为不变；`Cargo.toml` 把 `windows` 依赖改为 `cfg(windows)` 目标依赖，`build.rs` 仅 Windows 写清单链接参数；CI 增加 `windows-latest` / `macos-latest` / `ubuntu-latest` 检查矩阵；README / architecture / roadmap / TASKS / STATE 同步「多平台支持」章节
- [x] 多平台第二阶段（v2.0.10，T-10 阶段 1）：共享配置核心跨平台化——`store::config_dir` 委托 `platform::config_dir`（Windows 行为不变），`layouts` 拆出纯列表与 Windows 专用 `layout_apply`，`NULL_GUID` 抽到 `ids.rs`；`store/hotkey/keycode/json_util/layout_parse/layouts/applied_io/cli/cli_layout` 全平台编译，macOS/Linux 命令行支持 `--get / --set / --sethotkey / --layouts / --path / --restore-applied`；`cross_platform.rs` 接入共享 CLI；`#[cfg_attr(not(windows), allow(dead_code))]` 消除非 Windows clippy 告警
- [x] 编辑器热键冲突预检（v2.0.13，T-2）：新增 `hotkey_probe.rs`，面板保存前用 `RegisterHotKey` + `UnregisterHotKey` 试注册，占用时提示且不写入 `settings.json`（与当前配置相同放行）
- [x] 多语言（v2.0.15，T-4）：新增 `src\i18n\`，托盘菜单、面板与弹窗按系统 UI 语言在简中（默认）/繁中/英文/日文间切换（词条缺失回退简中），`FANCYZONES_LANG` 可覆盖；四语言键集一致性有单元测试守卫
- [x] 补齐剩余设置项（v2.0.16，T-5）：`settings-reference.md` 中 14 个未接入项全部进面板——按窗口位置判定与显示器旋转热键开关、5 个新增取色器、5 个整数输入（按范围 clamp），保存写回 `settings.json` 并保持键数/未知键；修复滚动容器吞掉子控件通知导致取色/套用/列表/编辑通知不生效的问题
- [x] 完善多平台构建工作流（v2.0.19）：GitHub Actions `version`/`check`/`build`/`release` 四作业，三平台检查 + 六目标 release 归档（Windows/macOS/Linux × x64/ARM64，`FancyZonesTray-v<版本>-<os>-<arch>.zip|tar.gz`）+ `v*` tag 自动生成 `SHA256SUMS.txt` 发布 Release；本地复用 `scripts\package.ps1` / `scripts\package.sh`
- [x] 编辑器 self-contained 发布（v2.0.20，T-3）：PowerToys 源码树 `build-fancyzones.ps1` 的 C# 组件与编辑发布改用 `SelfContained=true` + `win-x64`，布局编辑器自带 .NET 11.0.0 运行时（`includedFrameworks`）；`app\` 运行目录 39 文件/34.8 MB → 646 文件/215.4 MB，裸机与剥离 PATH 的干净环境可直接用热键拉起编辑器
- [x] 应用内检查更新与在线安装（v2.0.26；v2.0.37 资产名改为版本化）：启动后延迟静默检查（新版仅气泡）、托盘菜单与设置面板手动检查入口；确认后应用内下载完整独立版 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`、强制校验 SHA256、安全解压、Windows 更新助手备份替换目录并重启托盘（失败回滚）；macOS/Linux 提供 `--check-update` / `--update` CLI 原子替换自身二进制
- [x] FancyZones 主程序（本体）Rust 完全重构并纳入发行包（v2.0.33，T-13）：第二二进制 `FancyZonesCore.exe`（`src\bin\fancyzones_core.rs` + `src\fzcore\`）实现单实例/消息循环、设置模型与热加载、显示器工作区、分区像素几何与命中、GDI 覆盖层、拖拽吸附、键盘钩子与热键（编辑器/布局/切换/`Win+方向键`）、编辑器参数文件与拉起、诊断 `--version`/`--dump-zones`/`--zone-at`；托盘/更新/`build.ps1` 改用新本体并移除 C++ 本体，发行包 `app\` 含 `FancyZonesCore.exe` 且不再含 `PowerToys.FancyZones.exe`
- [ ] 多平台第二阶段（v2.0.11，T-10 阶段 2，macOS 原生界面与吸附后端）：代码已完成——`src\macos\`（AppKit 菜单栏托盘 + 设置面板、Accessibility/Quartz 吸附后端，直接 FFI 零新依赖）、`zone_geometry\`（布局分区解析/命中/像素换算）、`layout_assignments\`（`macos-layouts.json` 绑定写入）、`backend\macos.rs`、`--monitors`/`--apply-layout` macOS 分支；Windows 门禁通过，macOS 源码仅经本机 feature 模拟 clippy + 10 个单元测试。**剩余真机验收**（见下方待做 1）：macOS 编译链接、辅助功能授权、面板读写与拖窗吸附

## 待做

### 1. 多平台：macOS 原生界面与完整窗口吸附后端（代码完成，待真机验收）

按用户选定的方向：macOS 使用**原生 UI**（AppKit/Cocoa 托盘 + 设置面板），并自建**完整窗口布局/吸附后端**（Accessibility API + Quartz/CoreGraphics 枚举窗口与显示器、移动/缩放窗口、监听拖拽），不依赖 FancyZones 本体。复用 Windows 侧的配置格式（`settings.json` / `custom-layouts.json` / `applied-layouts.json`），配置目录 `~/Library/Application Support/FancyZones/`。v2.0.11 已实现全部源码（绑定存独立 `macos-layouts.json`），本机无 macOS 工具链与真机，剩余 **macOS 真机验收**（含 `objc_msgSend` 传 `CGRect` 的 x86_64 ABI 确认、框架链接、辅助功能授权）。

验收：在 macOS 上能通过原生托盘打开设置面板、读写配置，并把布局套用到指定显示器后拖窗能吸附。

### 2. 多平台：Linux 原生界面与完整窗口吸附后端

按用户选定的方向：Linux 使用**原生 UI**（桌面托盘 + 设置面板，X11/Wayland 分别处理），并自建**完整窗口布局/吸附后端**（X11 用 EWMH/Xlib，Wayland 视合成器协议），配置目录 `$XDG_CONFIG_HOME/fancyzones` 或 `~/.config/fancyzones/`。需要 Linux 桌面环境验证（X11 与 Wayland 至少各一种）。

验收：在 Linux 桌面上能通过原生托盘打开设置面板、读写配置，并把布局套用到指定显示器后拖窗能吸附。

### 3. 热键冲突检测（已完成，v2.0.13，v2.0.34 补齐命令行，见 `docs\TASKS.md` 已完成区 T-2 / T-14）

面板保存前与命令行 `--sethotkey` 均已接入 `RegisterHotKey` + `UnregisterHotKey` 试注册预检（与当前配置相同放行）。

### 4. 编辑器 self-contained 发布（已完成，v2.0.20，见 `docs\TASKS.md` 已完成区 T-3）

已改为自带 .NET 11 运行时（`SelfContained=true` + `win-x64`），运行目录 215.5 MB（当前实测），裸机无需另装运行时。

### 5. 多语言（已完成，v2.0.15，见 `docs\TASKS.md` 已完成区 T-4）

托盘与面板文案已抽成 `src\i18n\` 词条表，按 `GetUserDefaultUILanguage` 在简中/繁中/英文/日文间切换，`FANCYZONES_LANG` 可覆盖。

### 6. 剩余设置项（已完成，v2.0.16，见 `docs\TASKS.md` 已完成区 T-5）

`settings-reference.md` 里的全部设置项已接入面板：新增 2 个开关、5 个取色器、5 个整数输入（标签位置/字号/内边距/时长、重叠判定算法）以及对应四语言词条。

### 7. 面板悬浮提示（已完成，v2.0.42，见 `docs\TASKS.md` 已完成区 T-23）

用原生 `tooltips_class32`（`TTF_IDISHWND | TTF_SUBCLASS`）给 25 个开关各挂一条四语言悬浮说明（`src\ui_tooltip.rs`）。

## 明确不做

- **不接管布局编辑**：布局的增删改仍交给官方编辑器，重写一遍 canvas/grid 的编辑逻辑没有意义。
- **不修改 PowerToys 源码**：唯一改动是把 `global.json` 的 SDK 版本降到本机已装的 11.0.100（原件备份为 `global.json.orig-backup`），业务代码零改动。
- **不附带安装程序**：解压即用，卸载就是删目录（外加清掉 startup 里的快捷方式）。
