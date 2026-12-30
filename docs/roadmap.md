# 路线图

> 维护者：Sut（[sutchan](https://github.com/sutchan)） · 更新日期：2026-12-30 · 适用版本：2.0.120

已完成事项的完整记录见 `docs\tasks-done.md` 与 `CHANGELOG.md`，当前任务清单见 `docs\TASKS.md`（只保留未完成 / 受阻 / 明确不做）；本文件只保留未完成路线与明确边界。

## 待做

### 1. macOS 原生界面与完整窗口吸附后端（代码完成，待真机验收）

原生 AppKit 菜单栏托盘 + 设置面板、Accessibility/Quartz 吸附后端与 `macos-layouts.json` 绑定已实现（`src\macos\`、`src\backend\macos.rs`）；本机无 macOS 工具链，仅经特性模拟 clippy 与单元测试。剩余 macOS 真机/CI 验收（`macos-latest` runner 长期排队，CI 作业已设为非阻塞），含辅助功能授权、`objc_msgSend` 结构体 ABI 与拖窗吸附。

### 2. Linux 原生界面与完整窗口吸附后端

共享配置核心与 CLI 已可用（无托盘、面板与吸附，`--monitors` / `--apply-layout` 返回未实现提示）。原生 UI（X11/Wayland 分别处理）与吸附后端（X11 用 EWMH/Xlib，Wayland 视合成器协议）待提供 Linux 桌面环境与工具链后启动；配置目录 `$XDG_CONFIG_HOME/fancyzones` 或 `~/.config/fancyzones/`。

## 明确不做

- **不再把布局编辑交给 PowerToys 的 C# WPF 编辑器**：布局增删改由本仓库 Rust 原生编辑器（`src\editor*.rs`，以 `rust-fancyzones.exe --editor` 启动）接管，窗口内已支持改名/改间距与新建/删除布局（v2.0.74）；v2.0.78 起编辑器与托盘、本体合并为同一枚 exe。旧 `PowerToys.FancyZonesEditor.exe` 与 .NET 运行时已于 v2.0.73 从运行目录、更新校验与打包流程移除。
- **不修改 PowerToys 业务源码**：仅允许 `build-fancyzones.ps1` 与编辑器发布参数等构建侧改动。
- **不附带安装程序**：解压即用，卸载即删除目录并清掉启动文件夹快捷方式。
