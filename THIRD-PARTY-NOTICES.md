# 第三方组件与许可声明

本文件随 `app\` 运行目录和发版包（Windows 完整独立版归档，自 v2.0.37 起文件名为 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`）一同分发。
`app\` 里的可执行文件不全是本仓库编译的：FancyZones 本体与编辑器由 Microsoft PowerToys 源码构建，界面依赖若干第三方库。下列条款要求随二进制副本一并提供版权与许可声明，故此文件必须保留在包内。

## 仓库许可结构

- **本仓库原创部分**（`src\`（Rust，含 `fzcore\` 本体）、`build.ps1`、`docs\`）：MIT，`Copyright (c) 2026 Sutchan`，全文见 [`LICENSE`](LICENSE)。该文件保持标准 MIT 正文，不加附注，以便 GitHub 正确识别许可类型 —— 说明性内容都放在本文件。
- **`app\` 与 zip 里的布局编辑器及第三方库**：Microsoft PowerToys 的编辑器组件与 .NET/第三方库（见下表），MIT 等；`FancyZonesCore.exe` 为本仓库原创 Rust 代码编译产物，不再包含 Microsoft 的 C++ 本体。PowerToys 的 MIT 许可全文见下。
- **第三方库**：外壳与本体只静态链接两个 crate（见下）；`app\` 里的 .NET 组件与随编辑器自包含分发的 .NET 11 运行时随编辑器二进制分发，清单见下。

版本号取自本机 NuGet 缓存里对应包的 `.nuspec`（`%USERPROFILE%\.nuget\packages\<包名>\<版本>\`）与 `Cargo.lock`，不是估计值。

## 外壳链接的 Rust crate

| crate | 版本 | 许可 | 来源 |
|---|---|---|---|
| `windows` | 0.62.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-core` / `windows-link` / `windows-result` / `windows-strings` | 随 `windows` 解析 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `serde` / `serde_json` | 1.0.230 / 1.0.157 | MIT OR Apache-2.0 | https://github.com/serde-rs/json |

这些 crate 以静态链接方式编入 `FancyZonesTray.exe` 与 `FancyZonesCore.exe`，不产生额外分发文件；`cargo build --release` 加 `strip`，产物里不含源码。

## 清单

| 组件 | 产物中的文件 | 版本 | 许可 | 来源 |
|---|---|---|---|---|
| Microsoft PowerToys（FancyZones 布局编辑器） | `PowerToys.FancyZonesEditor.exe/.dll`、`PowerToys.FancyZonesEditorCommon.dll`、`PowerToys.Common.UI.dll`、`PowerToys.ManagedCommon.dll`、`PowerToys.ManagedTelemetry.dll`、`PowerToys.Interop.dll`、`PowerToys.GPOWrapper*.dll`，以及 zh-CN / en-US / zh-TW / ja-JP 资源目录 | 构建自本机源码树 | MIT（Microsoft） | https://github.com/microsoft/PowerToys |
| Microsoft .NET Runtime 11.0.0 + Windows Desktop Runtime 11.0.0（随布局编辑器以 self-contained 方式自带） | `coreclr.dll`、`hostfxr.dll`、`hostpolicy.dll`、`System.*.dll`、`Microsoft.*.dll`、`Presentation*.dll`、`WindowsBase.dll`、`D3DCompiler_47_cor3.dll`、`amd64\` 目录及各语言资源目录 | 11.0.0 | MIT（Microsoft）；`D3DCompiler_47_cor3.dll` 为随 Windows Desktop 运行时分发的 DirectX 可再分发组件 | https://github.com/dotnet/runtime |
| ModernWpfUI | `ModernWpf.dll`、`ModernWpf.Controls.dll` 及各语言 `*.resources.dll` | 0.9.4 | MIT | https://github.com/Kinnara/ModernWpf |
| System.IO.Abstractions（TestableIO） | `System.IO.Abstractions.dll`、`TestableIO.System.IO.Abstractions.dll`、`TestableIO.System.IO.Abstractions.Wrappers.dll`、`Testably.Abstractions.FileSystem.Interface.dll` | 23.1.1 / 11.1.0 | MIT | https://github.com/TestableIO/System.IO.Abstractions |
| Microsoft.Diagnostics.Tracing.TraceEvent | `Microsoft.Diagnostics.Tracing.TraceEvent.dll`、`Microsoft.Diagnostics.FastSerialization.dll`、`Microsoft.Diagnostics.NETCore.Client.dll`、`Dia2Lib.dll`、`TraceReloggerLib.dll` | 4.0.2 / 0.2.661903 | MIT | https://github.com/microsoft/perfview |
| Microsoft.Extensions.* | `Microsoft.Extensions.DependencyInjection.dll`、`Microsoft.Extensions.Logging.dll` | 11.0.1 | MIT | https://github.com/dotnet/runtime |
| CsWinRT（WinRT 运行时） | `WinRT.Runtime.dll` | 2.3.1 | MIT（Microsoft） | https://github.com/microsoft/CsWinRT |
| System.Management | `System.Management.dll` | 11.0.1 | MIT | https://github.com/dotnet/runtime |
| Windows SDK 投影 | `Microsoft.Windows.SDK.NET.dll`、`Microsoft.Windows.SDK.NET.xml` | 10.0.26100.87 | Microsoft Windows SDK 许可（`https://aka.ms/WinSDKLicenseURL`），该投影程序集随应用分发 | https://aka.ms/WinSDKProjectURL |

`Microsoft.Windows.SDK.NET.dll` 按 Windows SDK 的许可条款分发，官方允许随应用一起再分发，上游 PowerToys 同样分发这个文件；`D3DCompiler_47_cor3.dll` 随 .NET Windows Desktop 运行时一并分发，按 Microsoft 可再分发条款使用。

## Microsoft PowerToys 的 MIT 许可全文

```
The MIT License

Copyright (c) Microsoft Corporation. All rights reserved.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```

PowerToys 仓库另有 `NOTICE.md`（约 136 KB），列出其整体产品用到的第三方材料，其中与 FancyZones 相关的段落包括 `spdlog` 与 `ModernWpf`：
https://github.com/microsoft/PowerToys/blob/main/NOTICE.md

## 商标

PowerToys、FancyZones、Microsoft 是 Microsoft Corporation 的商标。本项目为第三方独立项目，与 Microsoft 无关联，也未获其认可或背书；名称的使用仅为说明这些二进制来自 PowerToys 源码。

## 本仓库原创部分

`src\` 下的 Rust 外壳与本体源码（含 `fzcore\`）、`build.ps1`、`docs\` 由本项目作者编写，按 MIT 许可发布，见 `LICENSE`。
