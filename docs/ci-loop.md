> 维护者：Sut（sutchan） · 更新日期：2026-12-31 · 适用版本：2.0.131

# CI 自动修复循环

把「推送后等 CI → 读失败日志 → 修复 → 本地门禁 → 重新推送」跑成可追溯的**会话内循环**。形态是 **CodeBuddy 会话 + 本地 Node 脚本**，不使用云端自动修复 workflow；智能体侧规则见 [`.codebuddy/rules/ci-loop.md`](../.codebuddy/rules/ci-loop.md)，推送钩子见 [`.codebuddy/hooks/post-push.mjs`](../.codebuddy/hooks/post-push.mjs)（配置在 [`.codebuddy/settings.json`](../.codebuddy/settings.json)）。

## 触发条件

- 本地 `git push` 成功：PostToolUse 钩子（matcher `Bash`）检测命令含 `git ... push` 且退出码为 0，写 `.tmp/ci-loop/pending-push.json` 并在 stdout 输出 `additionalContext` 提示智能体读取规则启动循环（非 push、dry-run、push 失败一律静默，不阻塞工具调用）。
- 用户明确要求「运行 / 继续 CI 修复循环」。
- 需要修复 GitHub Actions 或 Vercel 构建失败（用户给出失败链接或轮次报告）。

## 流程

```mermaid
flowchart TD
    A[git push 成功] --> B[钩子写 pending-push.json 并提示]
    B --> C[node scripts/ci-loop.mjs --sha HEAD --wait]
    C --> D{提交已到远端?}
    D -- 否 --> E[退出码 4: 先 git push]
    D -- 是 --> F[轮询 build.yml 必选作业]
    F --> G{必选作业终态}
    G -- 任一失败 --> H[下载失败作业日志 + 提取错误行]
    H --> I[退出码 1: 智能体分析并修复]
    I --> J[本地门禁 fmt/clippy/test/repo-gates/test-parity]
    J --> K[git commit ... [ci-fix rN] + git push]
    K --> C
    G -- 超时/未出现 --> L[退出码 2: 稍后重跑]
    G -- 全部 success --> M[查 Vercel 部署状态]
    M -- READY / unmonitored --> N[退出码 0: 全绿结束]
    M -- ERROR/CANCELED --> I
    M -- 10 分钟未决或无部署/查询失败 --> O[退出码 3: 记 undecided 停止]
    H --> P{触发停止条件?}
    P -- 是 --> Q[退出码 5: 禁止再开新一轮]
```

## 脚本用法

```powershell
node scripts\ci-loop.mjs --sha HEAD --wait     # 轮询等待 CI / Vercel 到终态（循环里用这条）
node scripts\ci-loop.mjs --sha HEAD --once     # 单次快照，不等
node scripts\ci-loop.mjs --sha HEAD --once --json   # 机器可读单行 JSON（进度走 stderr）
node scripts\ci-loop.mjs --reset               # 用户明确同意后清除 state 重新开始
node scripts\ci-loop.mjs --help
```

| 参数 | 默认 | 说明 |
|---|---|---|
| `--sha <sha\|HEAD>` | `HEAD` | 要观察的提交（支持短哈希，内部 `git rev-parse <x>^{commit}` 归一为 40 位） |
| `--wait` | 关 | 进入轮询等待终态；不带则只查一次快照 |
| `--once` | 关 | 只查一次（覆盖 `--wait`） |
| `--poll-sec <秒>` | 20 | 轮询间隔 |
| `--max-wait-min <分钟>` | 45 | GitHub Actions 等待上限 |
| `--vercel-timeout-min <分钟>` | 10 | Vercel 等待上限 |
| `--timeout-sec <秒>` | — | 覆盖 GitHub 等待上限（秒） |
| `--round <n>` | state 最后一轮 + 1 | 指定 `round-N` 文件编号 |
| `--json` | 关 | 最终结果输出单行 JSON |
| `--reset` | 关 | 清除 `.tmp/ci-loop/state.json`；仅在用户明确同意后使用 |

### 退出码

| 码 | 含义 | 智能体该怎么办 |
|---|---|---|
| 0 | 必选作业全绿且 Vercel `READY` / `unmonitored`（或该提交上轮已全绿） | 循环结束 |
| 1 | 必选作业失败（或 Vercel 失败），可继续修复轮次 | 读日志 → 修复 → 门禁 → 提交推送 → 再跑脚本 |
| 2 | 等待超时仍未决（运行未出现、进行中、作业未终态） | 稍后重跑 `--wait`，不计入一轮 |
| 3 | Vercel 未决（10 分钟无终态、查无匹配部署或查询失败） | 记 `undecided` 并停止，人工确认，不盲改代码 |
| 4 | 提交未推送 / 用法错误 / 远端不可达 | 先 `git push` 或修正参数 |
| 5 | 已触发停止条件（`no-progress` / `max-rounds` / `budget`），禁止再开新一轮 | 停止并汇报，等人工确认或推送新提交 |

`--json` 结果对象主要字段：`ok`、`verdict`（`green` / `failed` / `vercel-failed` / `vercel-undecided` / `pending`）、`exitCode`、`sha`、`round`、`cycleRound`、`runId`/`runUrl`、`gh.{state,failed,pending,passed,nonBlocking}`、`failedJobs[]`（含 `logFile`/`errors`/`note`）、`vercel`、`stopReason`、`failedSignature`、`nextAction`、`logsDir`、`roundJson`、`roundMd`、`stateFile`。

## 必选作业口径（`.github/workflows/build.yml`）

必选（任一 `failure` / `cancelled` / `timed_out` / `skipped` / `action_required` / `startup_failure` 即失败；运行已结束仍查不到的必选作业在宽限 3 次轮询后按 `missing` 失败处理）：

| 作业名（workflow `name:`） | 触发条件 |
|---|---|
| `Version` | 所有运行 |
| `Check (windows-latest)` | 所有运行 |
| `Check (ubuntu-latest)` | 所有运行 |
| `Audit dependencies` | 所有运行 |
| `MSRV (rust-version from Cargo.toml)` | 所有运行 |
| `Build (x86_64-pc-windows-msvc)` | 所有运行 |
| `Build (aarch64-pc-windows-msvc)` | 所有运行 |
| `Build (x86_64-unknown-linux-gnu)` | 所有运行 |
| `Build (aarch64-unknown-linux-gnu)` | 所有运行 |
| `Release` | 仅 tag 运行（`refs/tags/v*`）额外必选 |

仅记录、不阻塞（`continue-on-error`，失败只进报告 `nonBlocking`）：`Check (macos-latest)`、`Build (aarch64-apple-darwin)`、`Build (x86_64-apple-darwin)`、`Attach macOS assets`。改 workflow 的 `name:` 时必须同步 `scripts/ci-loop-poll.mjs` 的作业名列表。

## Vercel 监控

- 放置 token 到 `.tmp/vercel-token.txt`（单行，不入库；`.tmp/` 已被忽略），脚本用 `GET https://api.vercel.com/v6/deployments?sha=<sha>&limit=5` 匹配部署。
- `readyState` 映射：`READY` → `success`；`ERROR` / `CANCELED` → `failed`（记 `vercel-failed`，退出码按失败路径处理）；`QUEUED` / `BUILDING` / `INITIALIZING` → 轮询至 10 分钟上限。
- token 缺失（`.tmp/vercel-token.txt` 不存在或格式非法）→ `unmonitored`（只警告，不阻塞 GitHub 判定）。
- 10 分钟内无终态、查无匹配部署 → `undecided`，记 `stopReason: vercel-undecided`，退出码 3。
- 查询失败（网络 / 401 / 5xx）→ `error`，视为未决（退出码 3，不写硬停止），不盲改代码。
- 可选 GitHub token 放 `.tmp/github-token.txt`（或环境变量 `GITHUB_TOKEN`）提高 API 限额；两处 token 都**不得**提交、不得打印到日志或回复。

## 停止条件

| 条件 | 判定 | 结果 |
|---|---|---|
| 成功 | 必选作业全绿 且 Vercel `READY` / `unmonitored` | 退出码 0，`stopReason: green` |
| 轮次上限 | 当前循环已用满 5 轮 | `stopReason: max-rounds`，退出码 5 |
| 无进展 | 失败签名（失败必选作业名排序集合，或 `vercel:<state>`）与上一轮相同 | `stopReason: no-progress`，退出码 5 |
| 时间预算 | 本轮循环累计耗时 > 60 分钟 | `stopReason: budget`，退出码 5 |
| Vercel 未决 | 10 分钟无终态 / 查无部署 | `stopReason: vercel-undecided`，退出码 3 |

硬停止（`no-progress` / `max-rounds` / `budget` / `vercel-undecided`）**只锁同一提交**：对同一提交再跑脚本会立即以退出码 5 拒绝；推送新提交即自动开启新循环（轮次、预算、历史归零）；或用户明确同意后加 `--reset`。等待超时（退出码 2）不消耗轮次、不写历史。

## 状态与日志位置

- `.tmp/ci-loop/state.json`：`{ round, cycleRound, startedAt, budgetMinutes, maxRounds, history[], stopReason, stopSha, lastSha, lastVerdict }`（`history` 每项 `{ round, cycleRound, sha, verdict, failedSignature, vercel, at }`）。
- `.tmp/ci-loop/round-N.json` / `round-N.md`：第 N 轮报告（判定、失败作业、错误行、非阻塞作业、下一步）。
- `.tmp/ci-loop/round-N/<安全作业名>.log`：失败作业日志，截尾 400 行。
- `.tmp/ci-loop/pending-push.json`：钩子记录的最近一次 push 成功提交 `{ sha, pushedAt }`。
- 全部在 `.tmp/` 下、已被忽略，会话结束按 `docs/temp-files.md` 清理。

## 每轮对话摘要（智能体回复必填）

| 字段 | 内容 |
|---|---|
| 轮次 | 循环第 N/5 轮（round-N） |
| HEAD SHA | 本轮检查的提交（短哈希） |
| 失败作业 | 必选作业名 + 结论 |
| 根因 | 一句话说明，附关键错误行 |
| 修改文件 | 本轮改动的文件清单 |
| 提交 | 新提交哈希与标题（`fix: ... [ci-fix rN]`；无改动写「无」） |
| 下轮结果 | 下轮判定（全绿 / 失败 / 未决 / 触发停止） |

## 红线

- 不输出、不提交任何 token；不改 `git config`；不 `push --force`、不 `--amend` 他人提交。
- 不触碰 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\`；不修改 PowerToys 上游源码。
- 触发停止条件后不得自行 `--reset` 继续循环，除非用户明确同意。
- 只改 CI 判定失败相关的代码；不为绕过门禁放宽测试、门禁脚本或 CI 作业。
- 版本纪律照旧：每次改动同步 `Cargo.toml`、`Cargo.lock`、`app.manifest`、`README.md` 当前版本与 `CHANGELOG.md` 顶部小节。
