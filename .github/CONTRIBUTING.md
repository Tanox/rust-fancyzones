# 参与贡献

> 维护者：Sut（[`sutchan`](https://github.com/sutchan)） · 更新日期：2026-12-30 · 适用版本：2.0.120

感谢你愿意花时间改进本项目。这里说明怎么把改动顺畅地合进来。完整的目录结构、代码风格、分支与提交规范见 [`docs/development.md`](../docs/development.md)，测试范围与运行方式见 [`docs/testing.md`](../docs/testing.md)，模块/接口说明见 [`docs/module-reference.md`](../docs/module-reference.md)。

## 本项目是什么

PowerToys FancyZones 的**独立版**：托盘宿主 + 设置面板 + FancyZones 本体 + 原生布局编辑器全部用 Rust + 原生 Win32 写成，不依赖 .NET。更多背景见 [`README.md`](../README.md) 与 [`docs/architecture.md`](../docs/architecture.md)。

## 基本规则

- **只改本项目**：不要改 PowerToys 源码（`E:\Github\PowerToys`）。Rust 外壳、本体与编辑器的源码都在 `src\`（本体在 `src\fzcore\`，编辑器在 `src\editor*.rs`，角色分发在 `src\role.rs`）。
- **不引入新依赖**：本机直连 GitHub Releases 会超时，cargo 一律 `--offline`，只用 registry 缓存里已有的 crate（目前是 `windows 0.62` 与 `serde_json`）。
- **保持零 warning**：改动提交前至少跑 `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`，以及 `cargo check --offline` 与 `cargo build --release --offline`，全部零 error、零 warning。
- **写配置只走专门的写入层**：`settings.json` 走 `store::Store`，`applied-layouts.json` 走 `applied.rs`/`applied_io.rs`；它们负责 `.bak` 备份、临时文件替换、保留未知键、写后校验。绕过它们直接写文件会破坏 JSON 结构。
- 动手改界面或热键前，先读 [`AGENTS.md`](../AGENTS.md) 的「硬约束」，里面是本仓库积累的 Win32 布局坑。
- **同步版本与文档**：任何代码改动按最小版本号 +1，同步 `Cargo.toml`、`Cargo.lock`、`app.manifest`、`README.md` 与 `CHANGELOG.md`；涉及设置键、命令行、模块接口时同步 `docs/` 对应文档（对照 [`docs/development.md`](../docs/development.md)「文档同步责任」）。

## 环境

- Rust `1.88+`（`stable-x86_64-pc-windows-msvc`，链接器随 Visual Studio 安装）
- PowerShell 5.1 或 7（`build.ps1` 等脚本需 UTF-8 BOM 保存）

## 构建与冒烟

```powershell
cargo check --offline            # 静态检查
cargo build --release --offline  # 产物 target\release\rust-fancyzones.exe

.\build.ps1 -NoZip -NoRestart    # 组装 app\（推荐构建入口）
```

冒烟 CLI：

```powershell
# 外壳是 GUI 子系统进程，PowerShell 直接抓不到 stdout，必须走 cmd /c
cmd /c "app\rust-fancyzones.exe --get > .tmp\fz-get.txt"
```

## 测试注意事项

- **不要写真实配置**：设 `$env:RUST_FANCYZONES_CONFIG_DIR` 指向 `.tmp\` 下的配置副本（规范见 `docs\temp-files.md`），测完清理。
- **动开机自启前先备份** `rust-fancyzones.lnk`，测完还原。
- 本机只有一个托盘互斥量（`Local\rust-fancyzones_SingleInstance`），测新托盘前先结束旧托盘。
- 界面改动要截图验收；本机多显示器，截图按窗口 rect 裁，不要截全屏（会超模型图片上限）。

## 提 Pull Request

1. 先开一个 Issue 说明要解决的问题（或挑一个已有的），避免做无用功。
2. 分支出新改动；一条 PR 只做一件事。
3. 描述里写清楚：动机、改了什么、怎么验证的（附 CLI 输出或截图）。
4. 保持提交历史干净，用一句话说明每个 commit 做了什么。

## 提交信息约定

沿用仓库现有风格，中文、祈使句、`<类型>: <简述>`，类型取 `feat` / `fix` / `docs` / `style` / `refactor` / `test` / `chore` / `perf` / `ci` / `revert`，例如：

```
feat: 面板布局列表增加双击进编辑器
fix: 滚动后表头残留旧文字
docs: README 补构建步骤
```

## 代码风格

- `cargo fmt` 统一格式；命名与现有模块保持一致（`store.rs` 的键常量、`ui.rs` 的 `build_group` 分组写法、`cli.rs` 的 `--xxx` 长参数）。
- 源代码单文件不超过 200 行，超过即按职责拆分；`clippy -D warnings` 零警告。
- 不重复实现本体能力（如布局编辑、热键注册），外壳只做托盘、面板、配置读写。
- 完整规范（目录结构、i18n、文档同步责任、版本纪律）见 [`docs/development.md`](../docs/development.md)。

## 需要帮助

直接开 Issue 提问即可；贡献相关的交流都放在 Issue / PR 评论区。
