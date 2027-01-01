#!/usr/bin/env node
// Vercel 部署状态查询与轮询：按提交 sha 匹配最近一次部署，映射 readyState 到 success/failed/pending。
// token 缺失 → unmonitored（只警告不阻塞）；查询失败 → error（未决，不盲改）；超时/查无部署 → undecided。
import { join } from 'node:path';
import { curlJson, readTokenFile } from './ci-loop-http.mjs';

export const VERCEL_API = 'https://api.vercel.com';
const READY_STATES = new Set(['READY']);
const FAILED_STATES = new Set(['ERROR', 'CANCELED']);
const PENDING_STATES = new Set(['QUEUED', 'BUILDING', 'INITIALIZING']);

const sleep = (ms) => new Promise((resolveSleep) => setTimeout(resolveSleep, ms));

/** Vercel token：环境变量 VERCEL_TOKEN 优先，其次 .tmp/vercel-token.txt；都没有返回 null。 */
export function vercelToken(root) {
  const envToken = (process.env.VERCEL_TOKEN ?? '').trim();
  if (envToken) return envToken;
  return readTokenFile(join(root, '.tmp', 'vercel-token.txt'));
}

/** 查询一次该提交的部署；返回 { state, detail, deployment, found }。 */
export function fetchVercelDeployment(sha, token) {
  const url = `${VERCEL_API}/v6/deployments?sha=${encodeURIComponent(sha)}&limit=5`;
  const headers = [`Authorization: Bearer ${token}`, 'Accept: application/json', 'User-Agent: rust-fancyzones-ci-loop'];
  const res = curlJson(url, { headers });
  if (!res.ok) {
    return { state: 'error', detail: `Vercel 查询失败：${res.error}`, deployment: null, found: false };
  }
  const list = Array.isArray(res.json?.deployments) ? res.json.deployments : [];
  if (list.length === 0) {
    return { state: 'pending', detail: '尚未发现与该提交匹配的 Vercel 部署', deployment: null, found: false };
  }
  const dep = list[0];
  const readyState = String(dep.readyState ?? dep.state ?? '').toUpperCase();
  const deployment = {
    uid: dep.uid ?? dep.id ?? null,
    url: dep.url ? `https://${dep.url}` : null,
    readyState: readyState || null,
    createdAt: dep.createdAt ?? null,
  };
  if (READY_STATES.has(readyState)) {
    return { state: 'success', detail: `部署 READY`, deployment, found: true };
  }
  if (FAILED_STATES.has(readyState)) {
    return { state: 'failed', detail: `部署失败（${readyState}）`, deployment, found: true };
  }
  if (PENDING_STATES.has(readyState)) {
    return { state: 'pending', detail: `部署进行中（${readyState}）`, deployment, found: true };
  }
  return { state: 'pending', detail: `部署状态未识别（${readyState || 'N/A'}）`, deployment, found: true };
}

/**
 * 轮询 Vercel 状态。
 * wait=false 单次快照；wait=true 最多等待 timeoutMs，超时或无部署记 undecided。
 * 返回 { state: success|failed|pending|undecided|error|unmonitored, detail, deployment, found }。
 */
export async function pollVercel({ sha, token, wait, timeoutMs, pollMs, progress }) {
  if (!token) {
    return {
      state: 'unmonitored',
      detail: '缺少 .tmp/vercel-token.txt，未监控 Vercel 部署',
      deployment: null,
      found: false,
    };
  }
  const deadline = Date.now() + (wait ? timeoutMs : 0);
  let last = null;
  for (;;) {
    const res = fetchVercelDeployment(sha, token);
    // error（网络/401）与终态直接返回，不再轮询
    if (res.state === 'error' || res.state === 'success' || res.state === 'failed') return res;
    last = res;
    if (Date.now() >= deadline) break;
    progress?.(`Vercel：${res.detail}`);
    await sleep(pollMs);
  }
  const waitNote = wait ? `等待上限 ${Math.round(timeoutMs / 60000)} 分钟已到` : '单次快照未等待';
  return {
    state: 'undecided',
    detail: `${last?.detail ?? '未获得部署状态'}（${waitNote}）`,
    deployment: last?.deployment ?? null,
    found: last?.found ?? false,
  };
}
