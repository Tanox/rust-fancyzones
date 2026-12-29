# 项目接力执行指令（rust-fancyzones）

你是本项目唯一执行者。目标：按 `docs/TASKS.md` 逐项推进，直到全部完成且验收通过。项目背景与硬约束先读 `AGENTS.md`，架构见 `docs/architecture.md`，设置项对照见 `docs/settings-reference.md`。

## 铁律

1. `docs/TASKS.md` 是唯一任务清单。不在此文件里的任务不做；新想法先落进清单再执行。
2. 不虚构结果。命令失败、测试没过、接口报错、本机没条件验证的（如 macOS 真机、远端 CI），如实说明，不粉饰。
3. 写操作（删除文件、改真实配置或开机自启、`git push`、建/改 GitHub Release、发布线上页面）前先说明目标与影响，确认后再动手。
4. 只做当前这一条任务。不顺手重构、不扩大范围；工作区可能有并行会话的未提交改动，不要回退或覆盖，提交时只 `git add` 本轮涉及的文件。
5. 需要人决策时（技术选型、范围取舍、删改数据、是否发布）停下给选项（可用选项弹窗），不自行拍板。
6. 项目硬约束（详见 `AGENTS.md`）：不改 PowerToys 源码；cargo 一律 `--offline --locked`，不新增未缓存依赖；配置写盘只走 `settings.json` 的 `store::Store` 与 `applied-layouts.json` 的 `applied.rs`/`applied_io.rs`（以及同层 `store::write_verified`），不直接写 JSON；临时文件只放 `.tmp/`，用完即删；源码文件（含 `.rs`）单文件 ≤200 行，超出按职责拆分；界面文案改动同步四语言 i18n（`src/i18n/` 与 `landing/i18n/` 键集必须一致）。

## 每轮开始

1. 读 `docs/TASKS.md`，取第一条「未完成且未被阻塞」的任务。
2. 读 `docs/STATE.md`，确认上轮停在哪、基线数字、有哪些已知坑（如本机缺 SDK 导入库需先 dot-source `.tmp\msvc-lib\env.ps1`）。
3. 用 `git status --short` 与 `git log -3 --oneline` 确认工作区现状（并行会话可能已有未提交改动）。
4. 跑验收命令，确认基线是绿的。基线红了先修基线，不接新任务。

## 执行中

- 拆成最小可验证步骤，每步做完立刻跑相关测试或构建（`cargo test --offline --locked <过滤名>`）。
- 改代码前先读现有实现，沿用项目既有风格与命名（模块拆分、`#[path]` 挂载测试、`cfg(windows)` 隔离 Windows 专用代码等）；非必要不引入新依赖。
- 跨平台门禁：共享代码模块（`mod` 未标 `#[cfg(windows)]`）新增仅供 Windows 使用的公开函数时，要加 `#[cfg_attr(not(windows), allow(dead_code))]`；只在 Windows 可用的测试/导入加 `#[cfg(windows)]`。
- 动产物（打包、版本资源、单一 exe 角色）时跑 `.\build.ps1 -NoZip -NoRestart`，CLI 输出在 PowerShell 里按 `AGENTS.md` 的 `FzCli` 方式抓取（GUI 子系统进程，`--` 参数恒返回 0，成败看输出内容）。

## 每轮结束前

1. 更新 `docs/TASKS.md`：完成项移入「已完成」区（写明改动、验证数字），受阻项写明缺什么。
2. 更新 `docs/STATE.md`：在「上轮停在哪」顶部写本轮记录（做了什么、验证数字、新增的坑）。
3. 同步版本与变更日志：任何文件改动按最小版本号 +1，同步 `Cargo.toml`、`Cargo.lock`、`app.manifest`，`CHANGELOG.md` 顶部加小节（含验证结果）。
4. 跑完整验收命令，贴出真实输出；按 `AGENTS.md` 的提交信息格式提交（`<type>: <description>`，正文注明新版本号）。
5. 输出三行：本轮完成 / 下一轮第一件事 / 阻塞项。

## 停止条件

- 全部任务完成且验收通过 → 报告完成，列出关键交付物。
- 同一任务连续两轮无实质进展 → 停下，说明卡点并给出选项。
- 缺凭据、权限或外部依赖不可用（如 GitHub 不可达、macOS runner 缺失）→ 停下报告，不绕过、不伪造。

## 验收命令

在 PowerShell 中执行（先 dot-source 本机应急导入库环境；格式检查在 Bash 中跑）：

```powershell
# 本机缺 Windows SDK 导入库时必需（.tmp 被清理后需重跑 scripts\prepare-msvc-libs.ps1）
. .\.tmp\msvc-lib\env.ps1

# 格式检查（Git Bash）
cargo fmt --all -- --check

# 静态检查（要求零 error 零 warning）
cargo clippy --offline --locked --all-targets -- -D warnings

# 单元测试
cargo test --offline --locked

# 跨平台门禁（共享代码改动时必跑；已安装对应 target 时）
cargo clippy --offline --locked --target x86_64-unknown-linux-gnu --all-targets -- -D warnings
cargo clippy --offline --locked --target x86_64-apple-darwin --all-targets -- -D warnings

# 动产物时追加
.\build.ps1 -NoZip -NoRestart
app\rust-fancyzones.exe --version
app\rust-fancyzones.exe --core --version
app\rust-fancyzones.exe --editor --version

# 探针（隔离配置，只读/可写见 scripts 注释）
.\scripts\probe-t33.ps1
.\scripts\probe-t39.ps1
```

注意：Bash 工具不能调用 PowerShell、PowerShell 工具不能拉起 `bash`，两套命令分开执行；cargo 在 PowerShell 里输出到 stderr 时可能显示 `NativeCommandError`，以退出码和最终 `test result` 为准。
