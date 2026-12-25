# 接力状态

给接手的执行者看：上轮停在哪、基线数字是多少、哪些坑已经踩过。

## 上轮停在哪

**第 2 轮（2026-12-25）**：许可合规修复（T-6）。核对结论与动作：

- 上游 PowerToys 是 MIT（`Copyright (c) Microsoft Corporation. All rights reserved.`），另有 136 KB 的 `NOTICE.md`，其中 `spdlog`（第 1140 行）、`ModernWpf`（第 2631 行）与本项目产物相关。
- 修复前：`app\` 37 个文件、zip 37 个条目里，许可文件 0 个 —— 二进制分发不合规。
- 修复后：`LICENSE` 版权人改 Sutchan，且保持**纯 MIT 正文**（最初在正文后追加说明段，被 GitHub 识别成 `NOASSERTION / Other`，已把说明移进 `THIRD-PARTY-NOTICES.md`，现在识别为 MIT）；新增 `THIRD-PARTY-NOTICES.md`（8 组组件，版本取自 NuGet 缓存 `.nuspec`，含 Microsoft MIT 全文与许可结构说明）；README 顶部加非官方声明、文末加「许可」段；`build.ps1` 打包前拷两个许可文件进 `app\`。产物 37 → 39 文件。
- 仓库已改为 public，`v1.0.1` Release 资产替换为带许可的新包（旧资产已删）；`AGENTS.md` 里的本机用户目录路径换成 `[Environment]::GetFolderPath('Startup')` 说明。

**第 1 轮（2026-12-25）**：建好 `docs/TASKS.md` 与本文；修掉两个让基线不通过的缺陷。

1. `.\build.ps1 -NoZip` 原本直接失败，报 `Unable to access file during bundling` / `It is forbidden to change Manifest state after it was written`。根因是 `app\FancyZonesTray.exe` 正在运行、锁住了文件，`PublishSingleFile` 覆盖不了。已在 `build.ps1` 加「结束 app\ 里起的托盘 → 构建 → 重新拉起」，并加 `-NoRestart` 开关。
2. `app\FancyZonesTray.exe --layouts` 在 PowerShell 里时而输出、时而空。根因是 GUI 子系统进程（WinExe）不等退出就被取输出；同时 `AttachConsole(-1)` 在 stdout 被重定向时会绕开管道。已改 `Program.cs`：只在「没有控制台且输出未被重定向」时才 `AttachConsole`。验收命令统一改用 `cmd /c` 重定向取值。

本轮没有碰任何业务功能，T-1 之后的项一个没动。

## 基线数字（下一轮开工前对照）

| 项 | 值 |
|---|---|
| 构建 | `.\build.ps1 -NoZip` 成功，`app\` 34.6 MB / 39 个文件（含 LICENSE、THIRD-PARTY-NOTICES.md） |
| 配置文件 | `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\settings.json` |
| 配置键数 | 43（少于 43 说明写坏了） |
| 自定义布局 | 6 个：4K竖屏 / 上方显示器 / 主显示器 / U2312HM-竖屏 / U2720Q-2 / U2790PQU竖屏 |
| 编辑器热键 | `Win + Shift + \``（`fancyzones_editor_hotkey`，win+shift+code 192） |
| 高亮不透明度 | 15 |
| 运行中进程 | `FancyZonesTray`（来自 `app\`）、`PowerToys.FancyZones` |
| 显示器 | 三块，主屏 3840×2160；窗体 `CenterScreen` 可能落副屏，截图要按窗口 rect 裁 |

## 已知坑

- **构建前有托盘在跑就必挂**：`build.ps1` 已自动处理，但如果手工跑 `dotnet publish -o app`，先自己关掉。
- **CLI 输出不要用 `$x = exe ...` 或 `>`**：WinExe 抓不到，用 `cmd /c "... > file"` 或 `Start-Process -Wait -RedirectStandardOutput`。
- **CLI 恒返回 0**：`Main` 是 `void`，判断成败只能看输出内容。
- **写 `settings.json` 必须走 `SettingsStore`**：它负责 `.bak`、临时文件替换、保留未知键（本体要求 `properties.<id>.value` 包装）。
- **`applied-layouts.json` 写错不报错**：本体静默回落默认布局，改前先备份（T-1 会碰）。
- **面板布局坑**：`AutoSize` 套 `AutoSize` 会压成几像素；`Dock=Top` 反向堆叠且会反转 Tab 顺序；多行 TextBox 只认 `\r\n`。
- **Win 键不在 `KeyEventArgs.Modifiers` 里**：要用 `GetAsyncKeyState` 查 `VK_LWIN/VK_RWIN`。
- **本机环境限制**：读 GCM 里的 GitHub 凭据会弹授权窗（错过就超时失败）；直连 GitHub Releases 下大文件超时；装 VS 组件要走 UAC。

## 下一步

**T-1 布局切换**，路线已定为 **A：用 `EnumDisplayDevices` + `EnumDisplaySettings` 自己拼 `device.monitor-instance`**，与本体生成的键完全一致。第一步不要写代码，先只读分析：备份 `applied-layouts.json` 与 `custom-layouts.json`，确认现有条目的主键形态、`applied-layout` 里的 `type`/`zone-count`/`sensitivity-radius` 取值，再动手。

## 待用户决策

- 无。仓库已公开，T-1 路线已定；发布动作仍需每次单独确认。
