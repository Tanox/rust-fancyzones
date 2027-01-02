#!/usr/bin/env node
// 必选作业判定与 CI 运行轮询：按 build.yml 的作业名比对终态，支持等待超时与「作业缺失」宽限。
import { fetchBuildRun, fetchJobs } from './ci-loop-gh.mjs';

// 必选作业（build.yml 的 name）：任一失败/取消/超时/跳过即判定失败
export const REQUIRED_JOBS = [
  'Version',
  'Check (windows-latest)',
  'Check (ubuntu-latest)',
  'Audit dependencies',
  'MSRV (rust-version from Cargo.toml)',
  'Build (x86_64-pc-windows-msvc)',
  'Build (aarch64-pc-windows-msvc)',
  'Build (x86_64-unknown-linux-gnu)',
  'Build (aarch64-unknown-linux-gnu)',
];
// tag 运行（refs/tags/v*）额外必选
export const TAG_REQUIRED_JOBS = ['Release'];
// 仅记录不阻塞：macOS 相关作业在 workflow 里是 continue-on-error
export const NON_BLOCKING_JOBS = [
  'Check (macos-latest)',
  'Build (aarch64-apple-darwin)',
  'Build (x86_64-apple-darwin)',
  'Attach macOS assets',
];

const FAIL_CONCLUSIONS = new Set([
  'failure',
  'cancelled',
  'timed_out',
  'skipped',
  'action_required',
  'startup_failure',
  'stale',
]);
// 运行已结束但必选作业连续多轮查不到 → 视为缺失失败（防止 API 抖动一直 pending）
const MISSING_GRACE_POLLS = 3;

const sleep = (ms) => new Promise((resolveSleep) => setTimeout(resolveSleep, ms));

/**
 * 比对作业列表与必选集合。
 * 返回 { state: 'green'|'failed'|'pending', required, passed, failed, pending, nonBlocking }。
 */
export function evaluateJobs(jobs, isTag) {
  const required = isTag ? [...REQUIRED_JOBS, ...TAG_REQUIRED_JOBS] : [...REQUIRED_JOBS];
  // 同名作业（重跑产生多条）取 id 最大的一条
  const byName = new Map();
  for (const job of Array.isArray(jobs) ? jobs : []) {
    if (!job || typeof job.name !== 'string') continue;
    const prev = byName.get(job.name);
    if (!prev || (job.id ?? 0) > (prev.id ?? 0)) byName.set(job.name, job);
  }
  const passed = [];
  const failed = [];
  const pending = [];
  for (const name of required) {
    const job = byName.get(name);
    if (!job) {
      pending.push({ name, status: 'missing', conclusion: 'missing', id: 0, htmlUrl: null });
      continue;
    }
    const base = { name, id: job.id ?? 0, conclusion: job.conclusion ?? null, htmlUrl: job.html_url ?? null };
    if (job.status !== 'completed') {
      pending.push({ ...base, status: job.status ?? 'unknown' });
    } else if (job.conclusion === 'success') {
      passed.push(base);
    } else if (FAIL_CONCLUSIONS.has(job.conclusion)) {
      failed.push(base);
    } else {
      // null / neutral 等未知结论：继续等，超时按未决处理
      pending.push({ ...base, status: job.status ?? 'unknown' });
    }
  }
  const nonBlocking = NON_BLOCKING_JOBS.map((name) => {
    const job = byName.get(name);
    return job ? { name, status: job.status ?? null, conclusion: job.conclusion ?? null } : null;
  }).filter(Boolean);
  const state = failed.length > 0 ? 'failed' : pending.length > 0 ? 'pending' : 'green';
  return { state, required, passed, failed, pending, nonBlocking };
}

/** 把 pending 里标记为 missing 的必选项转成 failed（宽限期用尽后调用）。 */
export function markMissingAsFailed(evaluation) {
  const failed = [...evaluation.failed];
  const pending = [];
  for (const item of evaluation.pending) {
    if (item.conclusion === 'missing') {
      failed.push({ name: item.name, id: 0, conclusion: 'missing', htmlUrl: null });
    } else {
      pending.push(item);
    }
  }
  const state = failed.length > 0 ? 'failed' : pending.length > 0 ? 'pending' : 'green';
  return { ...evaluation, failed, pending, state };
}

/**
 * 轮询该提交的 CI 运行直到终态或超时。
 * 返回 { state, run, jobs, evaluation, note, error, polls }；
 * wait=false 时只查一次快照。state：green / failed / pending（超时或未出现）。
 */
export async function pollBuildRun({ sha, token, wait, timeoutMs, pollMs, progress }) {
  const deadline = Date.now() + (wait ? timeoutMs : 0);
  let polls = 0;
  let missingPolls = 0;
  for (;;) {
    polls += 1;
    const runRes = fetchBuildRun(sha, token);
    let note = null;
    if (runRes.error) {
      note = `查询工作流运行失败：${runRes.error}`;
      if (Date.now() >= deadline) {
        return { state: 'pending', run: null, jobs: [], evaluation: null, note, error: runRes.error, polls };
      }
      progress?.(note);
      await sleep(pollMs);
      continue;
    }
    const run = runRes.run;
    if (!run) {
      note = '尚未发现该提交的 CI 运行（推送后通常数秒内出现）';
      if (Date.now() >= deadline) {
        return { state: 'pending', run: null, jobs: [], evaluation: null, note, error: null, polls };
      }
      progress?.(note);
      await sleep(pollMs);
      continue;
    }
    const label = `#${run.run_number ?? run.id}`;
    if (run.status !== 'completed') {
      note = `CI 运行 ${label} 进行中（${run.status}）`;
      if (Date.now() >= deadline) {
        return { state: 'pending', run, jobs: [], evaluation: null, note, error: null, polls };
      }
      progress?.(note);
      await sleep(pollMs);
      continue;
    }
    const jobsRes = fetchJobs(run.id, token);
    if (jobsRes.error) {
      note = `查询作业失败：${jobsRes.error}`;
      if (Date.now() >= deadline) {
        return { state: 'pending', run, jobs: [], evaluation: null, note, error: jobsRes.error, polls };
      }
      progress?.(note);
      await sleep(pollMs);
      continue;
    }
    const isTag = String(run.ref ?? '').startsWith('refs/tags/');
    let evaluation = evaluateJobs(jobsRes.jobs, isTag);
    if (evaluation.state === 'green' || evaluation.state === 'failed') {
      return { state: evaluation.state, run, jobs: jobsRes.jobs, evaluation, note: null, error: null, polls };
    }
    const onlyMissing = evaluation.pending.length > 0
      && evaluation.pending.every((item) => item.conclusion === 'missing');
    if (onlyMissing) {
      missingPolls += 1;
      if (missingPolls >= MISSING_GRACE_POLLS) {
        evaluation = markMissingAsFailed(evaluation);
        if (evaluation.state === 'failed') {
          return {
            state: 'failed', run, jobs: jobsRes.jobs, evaluation, error: null, polls,
            note: '运行已结束但必选作业缺失（宽限期用尽），按失败处理',
          };
        }
      }
    }
    note = `等待必选作业终态：${evaluation.pending.map((item) => `${item.name}(${item.conclusion ?? item.status})`).join('、')}`;
    if (Date.now() >= deadline) {
      return { state: 'pending', run, jobs: jobsRes.jobs, evaluation, note, error: null, polls };
    }
    progress?.(note);
    await sleep(pollMs);
  }
}
