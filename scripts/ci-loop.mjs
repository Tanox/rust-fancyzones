#!/usr/bin/env node
// CI 修复循环主入口：查询 GitHub Actions 必选作业与 Vercel 部署状态，给出判定、退出码与每轮报告。
// 用法见 docs/ci-loop.md，规则见 .codebuddy/rules/ci-loop.md。
// 红线：不输出 token、不改 git 配置、不触碰真实配置目录、不推送任何内容。

import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { parseArgs, usage } from './ci-loop-args.mjs';
import { githubToken, downloadFailedLogs, isShaPushed } from './ci-loop-gh.mjs';
import { pollBuildRun } from './ci-loop-poll.mjs';
import { pollVercel, vercelToken } from './ci-loop-vercel.mjs';
import { freshState, loadState, saveState, statePath } from './ci-loop-state.mjs';
import { renderHumanSummary, writeRoundFiles } from './ci-loop-report.mjs';
import { prepareCycle } from './ci-loop-cycle.mjs';
import { EXIT, buildResult, decideExit, resolveVerdict } from './ci-loop-verdict.mjs';

function resolveRoot() {
  return resolve(process.env.CODEBUDDY_PROJECT_DIR || process.cwd());
}

/** 把 --sha 解析为 40 位提交哈希（支持 HEAD / 短哈希）；失败返回 null。 */
function resolveSha(root, raw) {
  try {
    const out = execFileSync('git', ['rev-parse', `${raw}^{commit}`], {
      cwd: root,
      encoding: 'utf8',
      timeout: 8000,
      windowsHide: true,
      stdio: ['ignore', 'pipe', 'ignore'],
    }).trim();
    return /^[0-9a-f]{40}$/i.test(out) ? out.toLowerCase() : null;
  } catch {
    return null;
  }
}

/** 输出最终结果：--json 时单行 JSON，普通模式给人读文本（含提前退出场景）。 */
function emit(opts, payload, human, stream = process.stdout) {
  if (opts.json) stream.write(`${JSON.stringify(payload)}\n`);
  else if (human) stream.write(`${human}\n`);
}

async function main() {
  let opts;
  try {
    opts = parseArgs(process.argv.slice(2));
  } catch (err) {
    process.stderr.write(`[ci-loop] ${err.message}\n${usage()}\n`);
    return EXIT.UNPUSHED;
  }
  if (opts.help) {
    process.stdout.write(`${usage()}\n`);
    return EXIT.GREEN;
  }

  const root = resolveRoot();
  const sha = resolveSha(root, opts.sha);
  if (!sha) {
    const payload = { ok: false, verdict: 'usage-error', exitCode: EXIT.UNPUSHED, sha: opts.sha };
    payload.message = `无法解析提交 ${opts.sha}（请检查参数或先提交代码）`;
    emit(opts, payload, `[ci-loop] ${payload.message}`);
    return EXIT.UNPUSHED;
  }
  const progress = (text) => {
    const stream = opts.json ? process.stderr : process.stdout;
    stream.write(`[ci-loop] ${text}\n`);
  };

  // 1) 提交未到远端则不会有任何 CI 运行
  const push = isShaPushed(root, sha, githubToken(root));
  if (push.error) {
    const payload = { ok: false, verdict: 'remote-error', exitCode: EXIT.UNPUSHED, sha, message: `无法确认提交是否已推送（网络不可用）：${push.error}` };
    emit(opts, payload, `[ci-loop] ${payload.message}`);
    return EXIT.UNPUSHED;
  }
  if (!push.pushed) {
    const payload = { ok: false, verdict: 'unpushed', exitCode: EXIT.UNPUSHED, sha, message: `提交 ${sha} 尚未推送到远端，CI 无法触发；请先 git push 再运行本脚本。` };
    emit(opts, payload, `[ci-loop] ${payload.message}`);
    return EXIT.UNPUSHED;
  }

  // 2) 状态机：硬停止锁 / 全绿缓存 / 新循环 / 预算与轮次上限
  const prep = prepareCycle({ root, state: opts.reset ? freshState() : loadState(root), sha, reset: opts.reset });
  if (!prep.ok) {
    emit(opts, prep.payload, `[ci-loop] ${prep.payload.message}`);
    return prep.exitCode;
  }
  const state = prep.state;
  const nextCycleRound = prep.nextCycleRound;
  const roundNo = opts.round ?? state.round + 1;

  // 3) GitHub Actions：轮询（或单次快照）必选作业终态
  const ghToken = githubToken(root);
  const waitMs = opts.timeoutSec != null ? opts.timeoutSec * 1000 : opts.maxWaitMin * 60000;
  progress(`第 ${nextCycleRound}/${state.maxRounds} 轮（round-${roundNo}），提交 ${sha.slice(0, 12)}：查询 GitHub Actions${opts.wait ? '（轮询等待）' : '（单次快照）'}…`);
  const gh = await pollBuildRun({ sha, token: ghToken, wait: opts.wait, timeoutMs: waitMs, pollMs: opts.pollSec * 1000, progress });
  if (gh.run) progress(`CI 运行 #${gh.run.run_number ?? gh.run.id}：${gh.state}${gh.note ? `（${gh.note}）` : ''}`);
  else progress(`GitHub Actions：${gh.state}${gh.note ? `（${gh.note}）` : ''}`);

  // 4) Vercel：只在 GitHub 全绿时等待；失败时只看一次快照
  const vToken = vercelToken(root);
  const vercel = await pollVercel({
    sha, token: vToken, wait: opts.wait && gh.state === 'green',
    timeoutMs: opts.vercelTimeoutMin * 60000, pollMs: opts.pollSec * 1000, progress,
  });
  progress(`Vercel：${vercel.state}（${vercel.detail}）`);

  // 5) 失败作业下载日志并提取错误行
  let failedJobs = [];
  let logsDir = null;
  if (gh.state === 'failed') {
    const dl = downloadFailedLogs(root, roundNo, gh.evaluation.failed, ghToken);
    failedJobs = dl.entries;
    logsDir = dl.dir;
    progress(`已下载 ${failedJobs.filter((job) => job.logFile).length}/${failedJobs.length} 份失败日志到 ${dl.dir}`);
  }

  // 6) 判定与退出码
  const { verdict, signature } = resolveVerdict(gh, vercel);
  const { exitCode, stopReason } = decideExit(verdict, vercel, null, state, signature, nextCycleRound);

  // 7) 更新状态（pending 超时不算一轮：不消耗轮次、不写历史）
  if (verdict !== 'pending') {
    state.round = roundNo;
    state.cycleRound = nextCycleRound;
    state.history.push({
      round: roundNo, cycleRound: nextCycleRound, sha, verdict,
      failedSignature: signature, vercel: vercel.state, at: new Date().toISOString(),
    });
    if (state.history.length > 50) state.history = state.history.slice(-50);
  }
  state.lastSha = sha;
  state.lastVerdict = verdict;
  state.stopReason = stopReason;
  state.stopSha = stopReason ? sha : null;

  const result = buildResult({
    root, sha, roundNo, nextCycleRound, state, gh, vercel, failedJobs, logsDir,
    verdict, exitCode, stopReason, signature,
  });
  const files = writeRoundFiles(root, roundNo, result);
  result.roundJson = files.jsonPath;
  result.roundMd = files.mdPath;
  result.stateFile = statePath(root);
  saveState(root, state);

  emit(opts, result, renderHumanSummary(result));
  return exitCode;
}

main()
  .then((code) => {
    process.exitCode = code;
  })
  .catch((err) => {
    process.stderr.write(`[ci-loop] 未预期错误：${err?.stack ?? err}\n`);
    process.exitCode = EXIT.UNPUSHED;
  });
