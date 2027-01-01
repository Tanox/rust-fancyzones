#!/usr/bin/env node
// 循环状态机：硬停止锁、循环重置、时间预算与轮次上限守卫。
// 返回 { ok: true, state, nextCycleRound } 表示可继续；ok: false 时带提前退出的 exitCode 与 payload。
import { freshState, isHardStop, saveState, statePath } from './ci-loop-state.mjs';
import { EXIT } from './ci-loop-verdict.mjs';

function stopped(root, sha, stopReason, message) {
  return {
    ok: false,
    exitCode: EXIT.STOPPED,
    payload: {
      ok: false,
      verdict: 'stopped',
      exitCode: EXIT.STOPPED,
      sha,
      stopReason,
      message,
      stateFile: statePath(root),
    },
  };
}

function markStop(root, state, sha, stopReason) {
  state.stopReason = stopReason;
  state.stopSha = sha;
  state.lastSha = sha;
  saveState(root, state);
}

export function prepareCycle({ root, state, sha, reset }) {
  // 1) 硬停止只锁同一提交：禁止对同一提交自动再开新一轮
  if (!reset && state.stopReason && isHardStop(state.stopReason) && state.stopSha === sha) {
    return stopped(
      root,
      sha,
      state.stopReason,
      `提交 ${sha.slice(0, 12)} 已触发停止条件 ${state.stopReason}，禁止自动再开新一轮；修复并推送新提交，或确认后加 --reset。`,
    );
  }
  // 2) 该提交上一轮已全绿：直接复用结论，不重复消耗轮次
  if (!reset && state.stopReason === 'green' && state.lastSha === sha) {
    return {
      ok: false,
      exitCode: EXIT.GREEN,
      payload: {
        ok: true,
        verdict: 'green',
        exitCode: EXIT.GREEN,
        sha,
        cached: true,
        stopReason: 'green',
        message: `提交 ${sha.slice(0, 12)} 上一轮已判定全绿，无需重复检查。`,
      },
    };
  }
  // 3) 新提交（或上轮全绿后的再次运行）开启新循环：轮次、预算、历史全部归零
  if (state.lastSha !== sha || state.stopReason === 'green') {
    state = freshState();
  }
  // 4) 时间预算：本轮循环累计耗时超过预算则停止
  const elapsedMs = Date.now() - Date.parse(state.startedAt);
  if (state.cycleRound > 0 && elapsedMs > state.budgetMinutes * 60000) {
    markStop(root, state, sha, 'budget');
    return stopped(
      root,
      sha,
      'budget',
      `本轮循环已耗时 ${Math.round(elapsedMs / 60000)} 分钟，超过 ${state.budgetMinutes} 分钟预算，停止循环。`,
    );
  }
  // 5) 轮次上限：已用完 maxRounds 轮不再开新一轮
  const nextCycleRound = state.cycleRound + 1;
  if (nextCycleRound > state.maxRounds) {
    markStop(root, state, sha, 'max-rounds');
    return stopped(root, sha, 'max-rounds', `已用完 ${state.maxRounds} 轮修复机会，停止循环；请人工确认。`);
  }
  return { ok: true, state, nextCycleRound };
}
