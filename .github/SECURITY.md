# 安全策略

## 支持的版本

本项目处于活跃开发阶段，仅支持默认分支（`main`）的最新提交。发布到 [Releases](https://github.com/sutchan/rust-fancyzones/releases) 的版本会尽力提供后续修复，但不做长期维护承诺。

## 报告漏洞

如果你发现了安全漏洞，请**不要公开提交 Issue**，改用 GitHub 的私有漏洞报告：

<<<<<<< HEAD
1. 打开 <https://github.com/sutchan/rust-fancyzones/security/advisories/new> 提交（只有维护者可见）；若无法访问该页面，再通过仓库维护者的 GitHub 主页联系方式私下告知。
=======
1. 打开 <https://github.com/Tanox/rust-fancyzones/security/advisories/new> 提交（只有维护者可见）；若无法访问该页面，再通过仓库维护者的 GitHub 主页联系方式私下告知。
>>>>>>> 75ad69686b3a1a60b649baa0e65d5486aed0b83c
2. 报告里请包含：受影响版本、复现步骤、潜在影响范围。
3. 维护者会在确认后尽快响应，并在修复发布前与你保持沟通。

请给予合理的时间处理后再公开细节。

## 本项目特别注意

本项目是 PowerToys FancyZones 的**非官方独立版**（Rust 重写的托盘与本体）：

- 外壳、本体与布局编辑器（同一枚 `rust-fancyzones.exe` 的 `--core` / `--editor` 角色，自 v2.0.73 起由本仓库 Rust 原生实现，旧 WPF 编辑器与 .NET 运行时已移除）会读写 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\` 下的配置文件，并创建开机自启快捷方式；这些都是预期行为，不属于漏洞。
- 本项目仅依赖 `serde_json` 与官方 `windows` crate（清单见 `THIRD-PARTY-NOTICES.md`）；上游 PowerToys 源码不在本仓库修改，其上游问题请报告给 [microsoft/PowerToys](https://github.com/microsoft/PowerToys)。
- 自动更新的完整性由内嵌 RSA-2048 公钥校验 `SHA256SUMS.txt.sig` 保证；证书/签名相关问题属重点范围。
- 本项目与 Microsoft 无关联，也未获其认可或背书。

## 期望

- 请勿在漏洞被修复前利用其攻击他人。
- 请勿用漏洞扫描、DoS 等方式干扰项目正常运行。
- 负责任地披露，我们会尽量在第一时间确认并修复。
