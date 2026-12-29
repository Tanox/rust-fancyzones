# 获取帮助

在提问之前，先花一分钟检查下面这些地方，很多问题已经有答案了：

## 先自查

- [`README.md`](../README.md)：功能、命令行用法、已知限制、构建步骤。
- [`docs/settings-reference.md`](../docs/settings-reference.md)：全部设置项的键名、含义、类型与默认值。
- [`docs/architecture.md`](../docs/architecture.md)：进程结构、设置热加载链路、为什么必须指定工作目录。
- 已关闭的 [Issues](https://github.com/sutchan/rust-fancyzones/issues?q=is%3Aissue+is%3Aclosed)：你的问题可能已经解决过。

## 报告问题

遇到 Bug、崩溃、行为不符合预期，请通过 **Issue** 提交，并尽量提供：

1. 操作系统版本与 Rust 版本（`rustc --version`）
2. 复现步骤
3. 实际行为与期望行为
4. 相关 CLI 输出（注意：外壳是 GUI 子系统进程，PowerShell 直接抓不到 stdout，要用 `cmd /c "app\rust-fancyzones.exe --get > file"` 取输出）
5. 出问题时的截图（如有）

用「Bug 报告」模板提交，能帮我们更快定位。

## 功能建议

想提需求或改进建议，用「功能建议」模板开 Issue，说明使用场景和期望的行为。

## 其他渠道

本仓库没有独立的聊天群或论坛，所有支持都在 [Issues](https://github.com/sutchan/rust-fancyzones/issues) 里进行。

---

<<<<<<< HEAD
**注意**：本项目是 PowerToys FancyZones 的**非官方独立版**，与 Microsoft 无关联。托盘、设置面板、本体（吸附、热键、覆盖层）与布局编辑器（自 v2.0.73 起为本仓库 Rust 原生实现，旧 WPF 编辑器与 .NET 运行时已移除）的问题，请在本仓库 [Issues](https://github.com/sutchan/rust-fancyzones/issues) 反馈；只有上游 PowerToys 本身的问题才去 [microsoft/PowerToys](https://github.com/microsoft/PowerToys)。macOS 归档暂缺的原因见 `docs\TASKS.md` 的 T-52，不是遗漏。
=======
**注意**：本项目是 PowerToys FancyZones 的**非官方独立版**，与 Microsoft 无关联。托盘、设置面板、本体（吸附、热键、覆盖层）与布局编辑器（自 v2.0.73 起为本仓库 Rust 原生实现，旧 WPF 编辑器与 .NET 运行时已移除）的问题，请在本仓库 [Issues](https://github.com/Tanox/rust-fancyzones/issues) 反馈；只有上游 PowerToys 本身的问题才去 [microsoft/PowerToys](https://github.com/microsoft/PowerToys)。macOS 归档暂缺的原因见 `docs\TASKS.md` 的 T-52，不是遗漏。
>>>>>>> 75ad69686b3a1a60b649baa0e65d5486aed0b83c
