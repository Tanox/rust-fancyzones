#!/usr/bin/env node
// PostToolUse 钩子：检测到 `git push` 成功后，记录待观察的 HEAD 并提示智能体启动 CI 修复循环。
// 只做本地文件写入与 stdout 提示，不发任何网络请求；非 push 或任何异常一律静默 exit 0，不阻塞工具。

import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

function readStdin() {
  try {
    return readFileSync(0, 'utf8');
  } catch {
    return '';
  }
}

/** 命令文本是否是一次真正的 `git push`（排除 --dry-run 与只读命令）。 */
function isGitPush(command) {
  if (typeof command !== 'string') return false;
  // 允许 `git -C dir push`、`git push origin main`、`git push --force-with-lease` 等
  if (!/\bgit\b[\s\S]*?\bpush\b/.test(command)) return false;
  if (/--dry-run\b|(^|\s)-n(\s|$)/.test(command)) return false;
  return true;
}

/** 工具返回是否代表 push 成功：优先看 exitCode，缺失时看输出是否没有失败字样。 */
function pushSucceeded(response) {
  if (!response || typeof response !== 'object') return false;
  const code = response.exitCode ?? response.exit_code;
  if (typeof code === 'number') return code === 0;
  const out = `${response.stdout ?? ''}\n${response.stderr ?? ''}`;
  if (!out.trim()) return false;
  return !/^(fatal|error):/im.test(out) && !/\bfailed\b/i.test(out);
}

/** 解析项目根目录：优先 CODEBUDDY_PROJECT_DIR，其次钩子载荷的 cwd。 */
function resolveProjectRoot(data) {
  const raw = process.env.CODEBUDDY_PROJECT_DIR || data.cwd || process.cwd();
  return resolve(raw);
}

/** 在 gitCwd 里取当前 HEAD 的 40 位提交哈希；失败返回 null。 */
function headSha(gitCwd) {
  const out = execFileSync('git', ['rev-parse', 'HEAD'], {
    cwd: gitCwd,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'ignore'],
    timeout: 5000,
    windowsHide: true,
  }).trim();
  return /^[0-9a-f]{40}$/i.test(out) ? out.toLowerCase() : null;
}

function main() {
  const raw = readStdin().trim();
  if (!raw) return;
  let data;
  try {
    data = JSON.parse(raw);
  } catch {
    return;
  }
  if (!data || data.tool_name !== 'Bash') return;
  if (!isGitPush(data.tool_input?.command)) return;
  if (!pushSucceeded(data.tool_response)) return;

  const root = resolveProjectRoot(data);
  // git 在工具的实际 cwd 里执行（可能与项目根相同）
  const gitCwd = data.cwd ? resolve(data.cwd) : root;
  const sha = headSha(gitCwd);
  if (!sha) return;

  const stateDir = join(root, '.tmp', 'ci-loop');
  mkdirSync(stateDir, { recursive: true });
  const pending = { sha, pushedAt: new Date().toISOString() };
  writeFileSync(join(stateDir, 'pending-push.json'), `${JSON.stringify(pending, null, 2)}\n`, 'utf8');

  const additionalContext = `检测到 git push 成功。请按 .codebuddy/rules/ci-loop.md 启动 CI 修复循环：node scripts/ci-loop.mjs --sha ${sha} --wait。`;
  const output = {
    continue: true,
    hookSpecificOutput: { hookEventName: 'PostToolUse', additionalContext },
  };
  process.stdout.write(`${JSON.stringify(output)}\n`);
}

try {
  main();
} catch {
  // 钩子绝不能阻塞工具调用：任何异常静默忽略
}
process.exitCode = 0;
