#!/usr/bin/env node
// 判定逻辑：把 GitHub 必选作业状态与 Vercel 状态映射为 verdict / 停止原因 / 退出码 / 下一步，并组装结果对象。
// 纯逻辑（无网络/磁盘 I/O，仅拼状态文件路径），便于单测与复用。
import { statePath } from './ci-loop-state.mjs';

export const EXIT = Object.freeze({
  GREEN: 0,
  FAILED: 1,
  PENDING: 2,
  VERCEL_UNDECIDED: 3,
  UNPUSHED: 4,
  STOPPED: 5,
});
export const FAILED_VERDICTS = new Set(['failed', 'vercel-failed']);

/** 由 GitHub 与 Vercel 状态得出 verdict 与失败签名（失败作业名排序集合 / vercel 状态）。 */
export function resolveVerdict(gh, vercel) {
  if (gh.state === 'failed') {
    const names = (gh.evaluation?.failed ?? []).map((job) => job.name).sort();
    return { verdict: 'failed', signature: names.join('|') };
  }
  if (gh.state !== 'green') return { verdict: 'pending', signature: null };
  if (vercel.state === 'success' || vercel.state === 'unmonitored') {
    return { verdict: 'green', signature: null };
  }
  if (vercel.state === 'failed') {
    return { verdict: 'vercel-failed', signature: `vercel:${vercel.deployment?.readyState ?? 'failed'}` };
  }
  return { verdict: 'vercel-undecided', signature: null };
}

/** 失败时的停止条件优先级：无进展（同签名连续 2 轮）> 轮次上限 > 时间预算。 */
export function pickStopReason(state, signature, nextCycleRound) {
  const last = state.history.length > 0 ? state.history[state.history.length - 1] : null;
  if (last && FAILED_VERDICTS.has(last.verdict) && last.failedSignature === signature) return 'no-progress';
  if (nextCycleRound >= state.maxRounds) return 'max-rounds';
  if (Date.now() - Date.parse(state.startedAt) > state.budgetMinutes * 60000) return 'budget';
  return null;
}

/** 由 verdict 决定退出码与是否写入 stopReason。 */
export function decideExit(verdict, vercel, stopReasonInput, state, signature, nextCycleRound) {
  if (FAILED_VERDICTS.has(verdict)) {
    const reason = pickStopReason(state, signature, nextCycleRound);
    return { exitCode: reason ? EXIT.STOPPED : EXIT.FAILED, stopReason: reason };
  }
  if (verdict === 'vercel-undecided') {
    return {
      exitCode: EXIT.VERCEL_UNDECIDED,
      stopReason: vercel.state === 'undecided' ? 'vercel-undecided' : null,
    };
  }
  if (verdict === 'green') return { exitCode: EXIT.GREEN, stopReason: 'green' };
  return { exitCode: EXIT.PENDING, stopReason: stopReasonInput ?? null };
}

function nextActionText({ verdict, stopReason, nextCycleRound, sha, gh, vercel }) {
  if (verdict === 'green') return '必选作业全绿，循环结束。';
  if (FAILED_VERDICTS.has(verdict)) {
    return stopReason
      ? '已触发停止条件，禁止自动再开新一轮；请人工确认后再继续。'
      : `修复失败项后提交（提交信息带 [ci-fix r${nextCycleRound}]），推送并重跑 node scripts/ci-loop.mjs --sha HEAD --wait。`;
  }
  if (verdict === 'vercel-undecided') {
    return `Vercel 部署未达终态（${vercel.detail}），停止自动循环，请人工确认部署状态。`;
  }
  return `CI 尚未到终态（${gh.note ?? '等待中'}）；稍后重跑 node scripts/ci-loop.mjs --sha ${sha.slice(0, 12)} --wait。`;
}

/** 组装结果对象（round-N.json、--json 输出与摘要共用）。 */
export function buildResult(ctx) {
  const { root, sha, roundNo, nextCycleRound, state, gh, vercel, failedJobs, logsDir, verdict, exitCode, stopReason, signature } = ctx;
  return {
    ok: exitCode === EXIT.GREEN,
    verdict,
    exitCode,
    sha,
    shortSha: sha.slice(0, 12),
    round: roundNo,
    cycleRound: nextCycleRound,
    maxRounds: state.maxRounds,
    runId: gh.run?.id ?? null,
    runNumber: gh.run?.run_number ?? null,
    runUrl: gh.run?.html_url ?? null,
    ref: gh.run?.ref ?? null,
    gh: {
      state: gh.state,
      note: gh.note ?? null,
      error: gh.error ?? null,
      required: gh.evaluation?.required ?? [],
      failed: gh.evaluation?.failed ?? [],
      pending: gh.evaluation?.pending ?? [],
      passed: gh.evaluation?.passed ?? [],
      nonBlocking: gh.evaluation?.nonBlocking ?? [],
    },
    failedJobs,
    logsDir,
    vercel,
    stopReason,
    failedSignature: signature,
    nextAction: nextActionText({ verdict, stopReason, nextCycleRound, sha, gh, vercel }),
    stateFile: statePath(root),
  };
}
