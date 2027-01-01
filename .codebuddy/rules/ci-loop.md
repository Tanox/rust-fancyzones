---
description: CI 自动修复循环规则：检测到 git push 成功、用户要求运行/继续 CI 修复循环、或需要修复 CI 失败时读取并执行。
alwaysApply: false
enabled: true
---

# CI 自动修复循环

把「推送后等 CI → 读失败日志 → 修复 → 本地门禁 → 重新推送」跑成可追溯的会话内循环。形态是「CodeBuddy 会话 + 本地 Node 脚本」，不依赖云端 workflow；脚本与文档见 `scripts/ci-loop.mjs`、`docs/ci-loop.md`。

## 触发条件

- PostToolUse 钩子（`.codebuddy/hooks/post-push.mjs`）提示「检测到 git push 成功」；
- 用户明确要求「运行 / 继续 CI 修复循环」；
- 需要修复 GitHub Actions 或 Vercel 的失败（用户给出失败链接或轮次报告）。

## 每轮步骤

1. **读取上轮状态**：`.tmp/ci-loop/state.json` 与最近一份 `.tmp/ci-loop/round-N.md`（存在才读），确认「循环第几轮 / 已触发什么停止条件」；`stopReason` 为 `no-progress`、`max-rounds`、`budget`、`vercel-undecided` 且提交未变时**不得**再开新一轮（脚本会以退出码 5 拒绝）。
2. **取当前判定**：`node scripts/ci-loop.mjs --sha HEAD --wait`（只看单次快照用 `--once`，需要机器可读加 `--json`）。退出码：`0` 全绿 · `1` 失败需修复 · `2` 等待超时未决 · `3` Vercel 未决 · `4` 提交未推送/用法或内部错误 · `5` 已触发停止条件。
3. **分析失败日志**：只看报告里 `failedJobs` 的作业与 `errors` 摘要；完整日志在 `.tmp/ci-loop/round-N/<作业名>.log`（截尾 400 行）。先在报告与日志里定位根因，再改代码；不要凭猜测改无关文件。
4. **修复**：最小改动，遵守 `AGENTS.md` 硬约束（单文件 ≤200 行、不改 git 配置、不碰 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\` 真实配置、不回滚他人提交、不提交任何 token）。
5. **本地门禁**（缺一不可，全部零 warning）：
   - `cargo fmt --all -- --check`
   - `cargo clippy --offline --locked --all-targets -- -D warnings`
   - `cargo test --offline --locked`
   - `powershell -File scripts\check-repo-gates.ps1`
   - `powershell -File scripts\check-test-parity.ps1`（PS 5.1 直接跑失败时复制到 `.tmp` 加 UTF-8 BOM 再跑，用完删）
   - 版本三处一致：`Cargo.toml`、`Cargo.lock`、`app.manifest`，`CHANGELOG.md` 顶部小节。
   - 本机 cargo 报缺导入库时先 `. .\.tmp\msvc-lib\env.ps1`。
6. **提交并推送**（仅修正提交）：`git add <改动文件>` → `git commit -m "fix: <简述> [ci-fix rN]"`（N 为本轮循环轮次）→ `git push`。只提交本轮修复相关文件，不 `--force`、不 `--amend` 他人提交、不改 `git config`。
7. **等待下一轮结果**：`node scripts/ci-loop.mjs --sha HEAD --wait`（新提交后钩子也会提示）。
8. **写对话摘要**（每轮都要，放在回复正文）：

   | 字段 | 内容 |
   |---|---|
   | 轮次 | 循环第 N/5 轮（round-N） |
   | HEAD SHA | 本轮检查的提交（短哈希） |
   | 失败作业 | 必选作业名 + 结论（如 `Check (windows-latest)：failure`） |
   | 根因 | 一句话说明，附关键错误行 |
   | 修改文件 | 本轮改动的文件清单 |
   | 提交 | 新提交哈希与标题（无改动写「无」） |
   | 下轮结果 | 下轮判定（全绿 / 失败 / 未决 / 触发停止） |

## 停止条件

- **成功**：8 项必选作业全绿，且 Vercel 为 `READY`（`success`）或 `unmonitored`（缺 token）；tag 运行还要 `Release` 成功。
- **轮次上限**：循环满 5 轮仍失败。
- **无进展**：同一失败签名（失败必选作业名排序集合）连续 2 轮相同。
- **时间预算**：本轮循环总耗时超过 60 分钟。
- **Vercel 未决**：Vercel 10 分钟内未达终态、查无匹配部署或查询失败（退出码 3）→ 记未决并停止，不盲改代码。
- 触发任一非成功停止条件后，脚本退出码为 `5`（或 `3`），**禁止自动再开新一轮**；需要人工确认，或推送新提交，或用户明确要求 `--reset`。

## 日志与状态

- 状态：`.tmp/ci-loop/state.json`；每轮报告：`.tmp/ci-loop/round-N.json` / `round-N.md`；失败日志：`.tmp/ci-loop/round-N/<作业名>.log`；推送记录：`.tmp/ci-loop/pending-push.json`。
- Vercel token：`.tmp/vercel-token.txt`（缺失则标 `unmonitored`）；可选 GitHub token：`.tmp/github-token.txt`。两者均不入库、不得写入提交或回复内容。

## 红线

- 不输出、不提交任何 token；不改 `git config`；不 `push --force` 覆盖他人提交。
- 不触碰 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\`；不修改 PowerToys 上游源码。
- 触发停止条件后不得自行 `--reset` 继续循环，除非用户明确同意。
- 只改 CI 判定失败相关的代码；不为绕过门禁而放宽测试、门禁脚本或 CI 作业。
