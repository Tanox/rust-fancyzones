# 第三方组件与许可声明

本文件随 `app\` 运行目录和发版包（Windows 完整独立版归档，自 v2.0.78 起文件名为 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`，v2.0.37–v2.0.77 为 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`）一同分发。

自 v2.0.73 起，`app\` 中只包含本仓库用 Rust 编译出的三枚可执行文件（`rust-fancyzones.exe`、`rust-fancyzones-core.exe`、`rust-fancyzones-editor.exe`）与 `LICENSE`、本文件；此前随包分发的 Microsoft PowerToys C# WPF 布局编辑器及其 .NET 运行时已移除，不再属于分发内容。

## 仓库许可结构

- **本仓库原创部分**（`src\`（Rust，含 `fzcore\`、`editor*.rs`）、`build.ps1`、`docs\`）：MIT，`Copyright (c) 2026 Sutchan`，全文见 [`LICENSE`](LICENSE)。该文件保持标准 MIT 正文，不加附注，以便 GitHub 正确识别许可类型 —— 说明性内容都放在本文件。
- **第三方库**：三个二进制只静态链接两个 crate（见下），不额外分发第三方 DLL 或运行时。

## 静态链接的 Rust crate

| crate | 版本 | 许可 | 来源 |
|---|---|---|---|
| `windows` | 0.62.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-core` / `windows-link` / `windows-result` / `windows-strings` | 随 `windows` 解析 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `serde` / `serde_json` | 1.0.230 / 1.0.157 | MIT OR Apache-2.0 | https://github.com/serde-rs/json |

这些 crate 以静态链接方式编入 `rust-fancyzones.exe`、`rust-fancyzones-core.exe` 与 `rust-fancyzones-editor.exe`，不产生额外分发文件；`cargo build --release` 加 `strip`，产物里不含源码。

版本号取自 `Cargo.lock` 与本机 NuGet/crate 元数据，不是估计值。

## 历史版本说明

v2.0.72 及更早版本的 `app\` 与 standalone 归档曾附带由 microsoft/PowerToys 源码构建的 `PowerToys.FancyZonesEditor.exe`（C# WPF，MIT，Copyright (c) Microsoft Corporation）及随其自包含分发的 .NET 11 运行时与若干第三方库（ModernWpfUI、System.IO.Abstractions、TraceEvent、Microsoft.Extensions.*、CsWinRT、System.Management、Windows SDK 投影等）。自 v2.0.73 起原生编辑器 `rust-fancyzones-editor.exe` 完全替代该组件，上述文件不再随包分发；历史 Release 资产中的相应许可声明仍以其随附版本为准。

PowerToys 仓库的第三方材料清单见 https://github.com/microsoft/PowerToys/blob/main/NOTICE.md 。

## 商标

PowerToys、FancyZones、Microsoft 是 Microsoft Corporation 的商标。本项目为第三方独立项目，与 Microsoft 无关联，也未获其认可或背书；名称的使用仅为说明本项目的来源与兼容目标。

## 本仓库原创部分

`src\` 下的 Rust 外壳、本体与编辑器源码（含 `fzcore\`、`editor*.rs`）、`build.ps1`、`docs\` 由本项目作者编写，按 MIT 许可发布，见 `LICENSE`。
