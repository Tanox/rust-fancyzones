#!/usr/bin/env node
// CI 循环状态文件（.tmp/ci-loop/state.json）读写与字段归一。
// round = 累计轮次（用于 round-N 文件命名）；cycleRound = 当前循环内轮次（受 maxRounds 限制）。
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export const BUDGET_MINUTES = 60;
export const MAX_ROUNDS = 5;
// 非成功停止原因：同一提交禁止再开新一轮（脚本退出码 5）；green 不属于硬停止
export const HARD_STOPS = Object.freeze(['no-progress', 'max-rounds', 'budget', 'vercel-undecided']);

export function stateDir(root) {
  return join(root, '.tmp', 'ci-loop');
}

export function statePath(root) {
  return join(stateDir(root), 'state.json');
}

export function freshState() {
  const now = new Date().toISOString();
  return {
    round: 0,
    cycleRound: 0,
    startedAt: now,
    budgetMinutes: BUDGET_MINUTES,
    maxRounds: MAX_ROUNDS,
    history: [],
    stopReason: null,
    stopSha: null,
    lastSha: null,
    lastVerdict: null,
    updatedAt: now,
  };
}

export function isHardStop(reason) {
  return HARD_STOPS.includes(reason);
}

/** 把磁盘上的旧状态补齐默认字段，避免字段缺失/类型漂移。 */
export function normalizeState(raw) {
  const base = freshState();
  if (!raw || typeof raw !== 'object') return base;
  const state = { ...base, ...raw };
  state.budgetMinutes = Number.isFinite(state.budgetMinutes) && state.budgetMinutes > 0
    ? state.budgetMinutes : BUDGET_MINUTES;
  state.maxRounds = Number.isFinite(state.maxRounds) && state.maxRounds > 0 ? state.maxRounds : MAX_ROUNDS;
  state.round = Number.isFinite(state.round) && state.round >= 0 ? state.round : 0;
  state.cycleRound = Number.isFinite(state.cycleRound) && state.cycleRound >= 0 ? state.cycleRound : 0;
  if (!Array.isArray(state.history)) state.history = [];
  if (typeof state.startedAt !== 'string' || Number.isNaN(Date.parse(state.startedAt))) {
    state.startedAt = base.startedAt;
  }
  if (state.stopReason !== null && typeof state.stopReason !== 'string') state.stopReason = null;
  for (const key of ['stopSha', 'lastSha', 'lastVerdict']) {
    if (typeof state[key] !== 'string' && state[key] !== null) state[key] = null;
  }
  return state;
}

export function loadState(root) {
  const file = statePath(root);
  if (!existsSync(file)) return freshState();
  try {
    return normalizeState(JSON.parse(readFileSync(file, 'utf8')));
  } catch {
    // 状态文件损坏时按全新循环处理（不阻塞）
    return freshState();
  }
}

export function saveState(root, state) {
  mkdirSync(stateDir(root), { recursive: true });
  state.updatedAt = new Date().toISOString();
  writeFileSync(statePath(root), `${JSON.stringify(state, null, 2)}\n`, 'utf8');
  return statePath(root);
}
