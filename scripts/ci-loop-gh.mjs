#!/usr/bin/env node
// GitHub 侧查询：远端是否已推送、Actions 工作流运行/作业查询、失败作业日志下载。
// 常量与 build.yml 的作业名一一对应（改 workflow 的 name 时必须同步这里的必选/非阻塞列表）。
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { curlDownload, curlJson, readTokenFile } from './ci-loop-http.mjs';
import { extractErrorLines, safeJobName, stripAnsi, tailLines } from './ci-loop-errors.mjs';

export const OWNER = 'sutchan';
export const REPO = 'rust-fancyzones';
export const API = 'https://api.github.com';
export const WORKFLOW_FILE = '.github/workflows/build.yml';
export const WORKFLOW_NAME = 'CI';

const LOG_TAIL_LINES = 400;

/** GitHub token：环境变量 GITHUB_TOKEN 优先，其次 .tmp/github-token.txt；都没有返回 null（匿名 60 次/小时）。 */
export function githubToken(root) {
  const envToken = (process.env.GITHUB_TOKEN ?? '').trim();
  if (envToken) return envToken;
  return readTokenFile(join(root, '.tmp', 'github-token.txt'));
}

/** 组装 GitHub API 请求头（带 token 时加 Authorization，绝不打印）。 */
export function ghHeaders(token) {
  const headers = ['Accept: application/vnd.github+json', 'User-Agent: rust-fancyzones-ci-loop'];
  if (token) headers.push(`Authorization: Bearer ${token}`);
  return headers;
}

/**
 * 提交是否已到远端（CI 能否被触发）。
 * 先走 GitHub API（快）：commits/<sha> 200=已在远端、404/422=未推送；
 * API 不可判断（403 限流/网络错误）时回退 git ls-remote 全 refs 比对提交哈希。
 * 两路都不可用返回 { pushed: false, error }。
 */
export function isShaPushed(root, sha, token) {
  const viaApi = checkCommitViaApi(sha, token);
  if (viaApi !== null) return { pushed: viaApi, error: null, via: 'api' };
  const viaGit = gitLsRemoteContains(root, sha);
  if (!viaGit.error) return { pushed: viaGit.pushed, error: null, via: 'ls-remote' };
  return { pushed: false, error: `GitHub API 与 git ls-remote 均不可用（${viaGit.error}）`, via: null };
}

function checkCommitViaApi(sha, token) {
  const url = `${API}/repos/${OWNER}/${REPO}/commits/${sha}`;
  const res = curlJson(url, { headers: ghHeaders(token), timeoutSec: 20 });
  if (res.ok) return true;
  if (res.status === 404 || res.status === 422) return false;
  return null;
}

function gitLsRemoteContains(root, sha) {
  try {
    const out = execFileSync('git', ['ls-remote', 'origin'], {
      cwd: root,
      encoding: 'utf8',
      timeout: 20000,
      windowsHide: true,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    const target = sha.toLowerCase();
    const pushed = out
      .split(/\r?\n/)
      .some((line) => line.toLowerCase().startsWith(`${target}\t`));
    return { pushed, error: null };
  } catch (err) {
    const stderr = typeof err.stderr === 'string' ? err.stderr.trim() : '';
    return { pushed: false, error: stderr || err.message };
  }
}

function newestFirst(a, b) {
  const ta = Date.parse(a.created_at ?? 0) || 0;
  const tb = Date.parse(b.created_at ?? 0) || 0;
  if (tb !== ta) return tb - ta;
  return (b.id ?? 0) - (a.id ?? 0);
}

/** 查询该提交最新的 CI（build.yml）运行；返回 { run, error }，尚无运行时 run 为 null。 */
export function fetchBuildRun(sha, token) {
  const url = `${API}/repos/${OWNER}/${REPO}/actions/runs?head_sha=${encodeURIComponent(sha)}&per_page=30`;
  const res = curlJson(url, { headers: ghHeaders(token) });
  if (!res.ok) return { run: null, error: res.error ?? 'runs 查询失败' };
  const all = Array.isArray(res.json?.workflow_runs) ? res.json.workflow_runs : null;
  if (!all) return { run: null, error: 'runs 响应缺少 workflow_runs 字段' };
  const runs = all
    .filter((r) => r.path === WORKFLOW_FILE || r.name === WORKFLOW_NAME)
    .sort(newestFirst);
  return { run: runs[0] ?? null, error: null };
}

/** 查询某次运行的全部作业；返回 { jobs, error }。 */
export function fetchJobs(runId, token) {
  const url = `${API}/repos/${OWNER}/${REPO}/actions/runs/${runId}/jobs?per_page=100`;
  const res = curlJson(url, { headers: ghHeaders(token) });
  if (!res.ok) return { jobs: [], error: res.error ?? 'jobs 查询失败' };
  const jobs = Array.isArray(res.json?.jobs) ? res.json.jobs : null;
  if (!jobs) return { jobs: [], error: 'jobs 响应缺少 jobs 字段' };
  return { jobs, error: null };
}

/**
 * 下载失败作业日志到 .tmp/ci-loop/round-<n>/<安全作业名>.log（截尾 400 行），
 * 并提取关键错误行。返回 { dir, entries }，entries 在 failed 项基础上补 logFile/errors/note。
 */
export function downloadFailedLogs(root, roundNo, failed, token) {
  const dir = join(root, '.tmp', 'ci-loop', `round-${roundNo}`);
  mkdirSync(dir, { recursive: true });
  const entries = [];
  for (const job of failed) {
    const entry = { ...job, logFile: null, errors: [], note: null };
    if (!job.id) {
      entry.note = '作业未出现在运行中，无日志可下载';
      entries.push(entry);
      continue;
    }
    const dest = join(dir, `${safeJobName(job.name)}.log`);
    if (existsSync(dest)) {
      try {
        unlinkSync(dest);
      } catch {
        // 旧日志删不掉不影响后续覆盖写入
      }
    }
    const url = `${API}/repos/${OWNER}/${REPO}/actions/jobs/${job.id}/logs`;
    const res = curlDownload(url, dest, { headers: ghHeaders(token), timeoutSec: 90 });
    if (!res.ok) {
      entry.note = `日志下载失败：${res.error}`;
      entries.push(entry);
      continue;
    }
    try {
      const raw = stripAnsi(readFileSync(dest, 'utf8'));
      entry.errors = extractErrorLines(raw);
      writeFileSync(dest, `${tailLines(raw, LOG_TAIL_LINES)}\n`, 'utf8');
      entry.logFile = dest;
    } catch (err) {
      entry.note = `日志读取失败：${err.message}`;
    }
    entries.push(entry);
  }
  return { dir, entries };
}
