> 维护者：Sut（sutchan） · 更新日期：2026-12-31 · 适用版本：2.0.131

# 开发规范

面向参与开发与审阅的贡献者。AI 代理/维护者在动手前必须先读根目录 [`AGENTS.md`](../AGENTS.md)（硬约束与踩坑清单）；参与流程与行为准则见 [`.github/CONTRIBUTING.md`](../.github/CONTRIBUTING.md)；测试细节见 [`testing.md`](testing.md)。

## 1. 目录结构

| 路径 | 内容 | 是否入库 |
|---|---|---|
| `src\` | 全部 Rust 源码（单文件 ≤200 行），按职责前缀分组：`fzcore\`（本体）、`editor*.rs`、`tray*.rs`、`ui*.rs`、`store*.rs`、`backup_*.rs`、`layout_*.rs`、`update\`、`zone_geometry\`、`layout_assignments\`、`i18n\`、`platform\`、`backend\`、`macos\`、`hotkey*.rs`、`keycode.rs`、`cli*.rs`、`monitors.rs`、`shortcut.rs` 等 | 是 |
| `build.rs`、`build\` | 离线生成 Windows 资源（图标、版本信息、清单）的构建脚本，不引入额外 crate | 是 |
| `assets\`、`app.manifest` | 应用图标与清单模板 | 是 |
| `scripts\` | 构建辅助与验证脚本：`prepare-msvc-libs.ps1`、`package.ps1`、`package.sh`、`probe-t33.ps1`、`probe-t39.ps1`、`smoke-p2.ps1`、`sign-release.ps1`、`signing-key.ps1`、`check-repo-gates.ps1`、`check-test-parity.ps1`；CI 自动修复循环：`ci-loop.mjs` + `ci-loop-*.mjs` 辅助模块（纯 Node、无新依赖，见 [`ci-loop.md`](ci-loop.md)） | 是 |
| `.codebuddy\` | CodeBuddy 钩子与规则：`settings.json`（PostToolUse 注册 `hooks\post-push.mjs`，检测 `git push` 成功并提示启动 CI 修复循环）、`rules\ci-loop.md`（循环规则） | 是 |
| `app\`、`dist\`、`target\` | 构建与打包产物（`app\` 只放 `rust-fancyzones.exe`、`LICENSE`、`THIRD-PARTY-NOTICES.md`） | 否 |
| `index.html`、`landing\`、`vercel.json`、`.vercelignore` | 纯静态落地页与部署配置（无构建步骤，规范见 [`landing-page.md`](landing-page.md)） | 是 |
| `docs\` | 全部文档（索引见 [`README.md`](../README.md) 文档索引） | 是 |
| `.github\` | CI 工作流、PR/Issue 模板、贡献/安全/支持/行为准则 | 是 |
| `.tmp\` | 会话级临时文件（脚本、日志、隔离配置副本），已忽略，用完即删，规范见 [`temp-files.md`](temp-files.md) | 否 |

工具链：Rust `1.88+`（edition 2021，`stable-x86_64-pc-windows-msvc` + Visual Studio 链接器）、PowerShell 5.1 或 7（`.ps1` 脚本需 UTF-8 BOM）。依赖固定为 `windows 0.62` 与 `serde_json 1`，本地 cargo 命令一律加 `--offline --locked`；CI 使用 `--locked`。

## 2. 代码风格

- **格式**：`cargo fmt --all -- --check` 必须通过；不手工调整 rustfmt 输出。
- **lint**：`cargo clippy --offline --locked --all-targets -- -D warnings` 零 warning；跨平台条件编译导致的未用代码只能在必要处局部 `allow(dead_code)` 并写明原因。
- **文件上限**：源代码单文件超过 **200 行**必须按职责拆分（测试可独立为 `*_tests.rs` / `*_tests_*.rs` 外置子模块），不改变对外行为与导出契约。
- **命名**：含多个单词的 Rust 文件名用 snake_case 前缀分组（`editor_data_cells.rs`、`ui_form_build.rs`、`find_mouse_geom.rs`）；结构体与枚举 PascalCase；常量 SCREAMING_SNAKE_CASE；纯函数模块与平台实现分离，不把 Win32 依赖泄漏进跨平台共享模块（用 `#[cfg(windows)]` 门控）。
- **注释**：模块顶部写 `//!` 说明职责；关键逻辑加中文注释；Win32 模块命名空间易错点直接写在代码旁（如 `InvalidateRect` 在 `Graphics::Gdi`）。
- **写盘**：`settings.json` 只走 `Store`，`applied-layouts.json` 只走 `applied.rs`/`applied_io.rs`；任何写盘走 `.bak` + 临时文件 + 校验后覆盖，`applied-layouts.json` 必须 `fs::copy` 同路径覆盖以触发本体热加载。
- **不引入新依赖**：新增 crate 需先经维护者同意，并同步 `THIRD-PARTY-NOTICES.md` 与 `LICENSE` 分发流程。
- **i18n**：界面文案统一走 `i18n\` 词条表（简中/繁中/英文/日文键集一致，缺失回退简中）；落地页四语言字典 `landing\i18n\*.js` 键集一致。语言优先级为简中 → 繁中 → 英文 → 日文。
- **落地页**：遵守 CSP（无内联脚本与内联样式），资源只放 `landing\`，配色只用 `landing\base.css` 的设计令牌。
- **不修改 PowerToys 上游源码**；本项目只在外壳/本体/编辑器内实现行为。

## 3. 分支与提交约定

- 主分支 `main` 始终可构建；新功能从 `main` 切 `feature/<简述>`，缺陷修 `fix/<简述>`，发布准备 `release/<版本>`，紧急修复 `hotfix/<简述>`；合并后删除分支。
- 提交信息格式 `<type>: <简述>`，中文、祈使句、无句号，`<type>` 取 `feat` / `fix` / `docs` / `style` / `refactor` / `test` / `chore` / `perf` / `ci` / `revert`；一条提交只做一件事，正文可列要点。
- 示例：

```
feat: 面板布局列表增加双击进编辑器
fix: 滚动后表头残留旧文字
docs: 补充开发规范与测试说明
```

- 不提交 `app\`、`dist\`、`target\`、`.tmp\` 与本地配置；不跳过 hooks，不改写他人提交历史；`git push` 与打 tag 由维护者确认后执行。

## 4. 版本与变更记录

- 版本单一来源是 `Cargo.toml` 的 `version`；改动版本后同步 `Cargo.lock`、`app.manifest`（四段版本 `x.y.z.0`）、`README.md`「当前版本」与 `CHANGELOG.md`。
- 每次改动按最小版本号 +1（patch）；破坏性变更升 minor/major；发布后的纯文档补记提交例外。版本号不写进落地页正文（徽章指向 Releases）。
- `CHANGELOG.md` 遵循 Keep a Changelog，新版本小节置于顶部，含「新增 / 修复 / 文档 / 验证」等小节；发布流程见 [`release-process.md`](release-process.md)。

## 5. 文档同步责任

| 改动类型 | 需要同步更新 |
|---|---|
| 新增 / 变更 / 删除设置键 | `docs/settings-reference.md`、`src/settings_keys.rs`、面板控件、`README.md` 键数说明、`docs/module-reference.md`（接口变化时） |
| 命令行参数或输出变化 | `docs/usage.md`、`docs/module-reference.md`、`README.md` |
| 公开模块 / 接口 / 数据文件变化 | `docs/module-reference.md`、`docs/architecture.md` |
| 新功能 / 行为变化 | `README.md`、`docs/usage.md`、`CHANGELOG.md`、必要时 `docs/troubleshooting.md` |
| 构建 / 脚本 / CI 变化 | `README.md`「从源码构建」、`docs/development.md`、`docs/testing.md`、`docs/release-process.md` |
| 落地页文案或资源 | `index.html`、`landing/i18n/` 四语言字典、`docs/landing-page.md` |
| 任务状态 | `docs/TASKS.md`（未完成/受阻/明确不做）与 `docs/tasks-done.md`（已完成归档） |
| 每轮开发结束 | `docs/STATE.md` 最近进展、基线与已知坑（历史压进里程碑摘要） |

文档头部统一标注 `维护者`、`更新日期` 与 `适用版本`；新增或大改文档时同步更新日期，并在 `README.md` 文档索引登记。

## 6. 构建与提交前门禁

```powershell
cargo fmt --all -- --check
cargo clippy --offline --locked --all-targets -- -D warnings
cargo test --offline --locked
.\build.ps1 -NoZip -NoRestart        # 动产物或 Win32 代码时
```

- 本机缺 Windows SDK 导入库（`link.exe not found` / `LNK1181: kernel32.lib`）时先跑 `.\scripts\prepare-msvc-libs.ps1`，`build.ps1` 会自动 dot-source `.tmp\msvc-lib\env.ps1`；手工跑 cargo 前先 `. .\.tmp\msvc-lib\env.ps1`。
- 构建前结束运行中的托盘 / 本体 / 编辑器（三者是同一枚 exe，会锁文件），`build.ps1` 会自动清理 `app\` 与 `target\release\` 的旧进程。
- 需真机冒烟时：`scripts\probe-t33.ps1`（本体只读探针）、`scripts\probe-t39.ps1`（编辑器探针，隔离配置）、`scripts\smoke-p2.ps1`；均不得触碰真实配置目录。
- 提交前确认工作区无调试残留与 `.tmp\` 产物，`CHANGELOG.md` 与任务/状态文档已更新。
- CI 失败后的自动修复循环见 [`ci-loop.md`](ci-loop.md)：推送后 `node scripts\ci-loop.mjs --sha HEAD --wait` 给出判定与退出码（0 全绿 / 1 修复 / 2 未决 / 3 Vercel 未决 / 4 未推送 / 5 已触发停止），轮次上限 5、同签名连续 2 轮、总耗时 60 分钟即停；钩子与规则在 `.codebuddy\`。

## 7. 维护责任

- **维护者**：Sut（[`sutchan`](https://github.com/sutchan)），负责最终审阅、合并 PR、版本发布、签名密钥保管与安全私密上报处理（见 [`.github/SECURITY.md`](../.github/SECURITY.md)）。
- 外部贡献者通过 Issue / PR 参与：一条 PR 只做一件事，描述写清动机、改动与验证方式（附命令输出或截图）；行为准则见 [`.github/CODE_OF_CONDUCT.md`](../.github/CODE_OF_CONDUCT.md)。
- 文档与代码冲突时以代码与 `AGENTS.md` 为准，并应在同一 PR 内修正文档。
