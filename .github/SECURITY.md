# 安全策略

## 支持的版本

本项目处于活跃开发阶段，仅支持默认分支（`main`）的最新提交。发布到 [Releases](https://github.com/Tanox/rust-fancyzones/releases) 的版本会尽力提供后续修复，但不做长期维护承诺。

## 报告漏洞

如果你发现了安全漏洞，请**不要公开提交 Issue**，而是直接联系维护者：

1. 到仓库主页找到维护者的联系方式（个人主页邮箱等），说明漏洞详情。
2. 报告里请包含：受影响版本、复现步骤、潜在影响范围。
3. 维护者会在确认后尽快响应，并在修复发布前与你保持沟通。

请给予合理的时间处理后再公开细节。

## 本项目特别注意

本项目是 PowerToys FancyZones 的**非官方独立版**（Rust 重写的托盘与本体）：

- 外壳与 Rust 本体（`rust-fancyzones.exe` / `rust-rust-fancyzones-core.exe`）会读写 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\` 下的配置文件，并创建开机自启快捷方式；这些都是预期行为，不属于漏洞。
- 布局编辑器及 .NET 运行时来自 Microsoft PowerToys，其问题请报告给 [microsoft/PowerToys](https://github.com/microsoft/PowerToys)；本仓库不修改上游源码。
- 本项目与 Microsoft 无关联，也未获其认可或背书。

## 期望

- 请勿在漏洞被修复前利用其攻击他人。
- 请勿用漏洞扫描、DoS 等方式干扰项目正常运行。
- 负责任地披露，我们会尽量在第一时间确认并修复。
