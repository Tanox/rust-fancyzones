#!/usr/bin/env node
// 报告输出：每轮 round-N.json / round-N.md 归档与人读摘要。
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { stateDir } from './ci-loop-state.mjs';

export function roundFilePaths(root, roundNo) {
  return {
    jsonPath: join(stateDir(root), `round-${roundNo}.json`),
    mdPath: join(stateDir(root), `round-${roundNo}.md`),
  };
}

/** 写入每轮 JSON 与 Markdown 报告，返回路径。 */
export function writeRoundFiles(root, roundNo, result) {
  const { jsonPath, mdPath } = roundFilePaths(root, roundNo);
  mkdirSync(stateDir(root), { recursive: true });
  writeFileSync(jsonPath, `${JSON.stringify(result, null, 2)}\n`, 'utf8');
  writeFileSync(mdPath, `${renderRoundMarkdown(result)}\n`, 'utf8');
  return { jsonPath, mdPath };
}

/** 每轮 Markdown 报告：判定、失败作业与错误摘要、非阻塞作业、下一步。 */
export function renderRoundMarkdown(result) {
  const lines = [];
  lines.push(`# CI 修复循环 · 第 ${result.round} 轮（循环第 ${result.cycleRound} 轮）`);
  lines.push('');
  lines.push(`- 提交：\`${result.sha}\``);
  lines.push(`- 判定：\`${result.verdict}\`（退出码 ${result.exitCode}）`);
  if (result.runId) {
    const label = result.runNumber ? `#${result.runNumber}` : `#${result.runId}`;
    lines.push(`- CI 运行：${result.runUrl ? `[${label}](${result.runUrl})` : label}`);
  }
  if (result.stopReason) lines.push(`- 停止原因：\`${result.stopReason}\``);
  lines.push(`- Vercel：\`${result.vercel?.state ?? 'unknown'}\` — ${result.vercel?.detail ?? ''}`);
  lines.push('');

  const failedJobs = result.failedJobs ?? [];
  if (failedJobs.length > 0) {
    lines.push('## 失败必选作业', '');
    for (const job of failedJobs) {
      lines.push(`### ${job.name}（${job.conclusion}）`);
      if (job.logFile) lines.push(`- 日志：\`${job.logFile}\``);
      if (job.note) lines.push(`- 备注：${job.note}`);
      if (Array.isArray(job.errors) && job.errors.length > 0) {
        lines.push('', '```text', ...job.errors.slice(0, 20), '```');
      }
      lines.push('');
    }
  }
  if (result.gh?.pending?.length > 0) {
    lines.push('## 未终态必选作业', '');
    for (const item of result.gh.pending) {
      lines.push(`- ${item.name}（${item.conclusion ?? item.status}）`);
    }
    lines.push('');
  }
  if (result.gh?.nonBlocking?.length > 0) {
    lines.push('## 非阻塞作业（仅记录，不影响判定）', '');
    for (const job of result.gh.nonBlocking) {
      lines.push(`- ${job.name}：${job.conclusion ?? job.status}`);
    }
    lines.push('');
  }
  lines.push('## 下一步', '', result.nextAction ?? '', '');
  return lines.join('\n');
}

/** 人类可读摘要（普通模式输出到 stdout）。 */
export function renderHumanSummary(result) {
  const lines = [];
  lines.push(`[ci-loop] 判定：${result.verdict}（退出码 ${result.exitCode}）`);
  lines.push(`提交：${result.shortSha ?? result.sha}（循环第 ${result.cycleRound}/${result.maxRounds} 轮，round-${result.round}）`);
  if (result.runId) {
    const label = result.runNumber ? `#${result.runNumber}` : `#${result.runId}`;
    lines.push(`CI 运行：${label}${result.runUrl ? ` ${result.runUrl}` : ''}`);
  }
  lines.push(`GitHub 必选作业：${result.gh.state}${result.gh.note ? `（${result.gh.note}）` : ''}`);
  if (result.gh.error) lines.push(`  查询错误：${result.gh.error}`);
  for (const job of result.failedJobs ?? []) {
    lines.push(`  x ${job.name}（${job.conclusion}）`);
    if (job.logFile) lines.push(`    日志：${job.logFile}`);
    if (job.note) lines.push(`    备注：${job.note}`);
    for (const line of (job.errors ?? []).slice(0, 8)) lines.push(`    | ${line}`);
  }
  for (const item of result.gh.pending ?? []) {
    lines.push(`  ... ${item.name}（${item.conclusion ?? item.status}）`);
  }
  for (const job of result.gh.nonBlocking ?? []) {
    lines.push(`  - 非阻塞 ${job.name}：${job.conclusion ?? job.status}`);
  }
  lines.push(`Vercel：${result.vercel?.state ?? 'unknown'}${result.vercel?.detail ? ` - ${result.vercel.detail}` : ''}`);
  if (result.stopReason) lines.push(`停止原因：${result.stopReason}`);
  if (result.roundMd) lines.push(`报告：${result.roundMd}`);
  lines.push(`下一步：${result.nextAction}`);
  return lines.join('\n');
}
