#!/usr/bin/env node
// 日志文本处理：去 ANSI、截尾、提取关键错误行、作业名安全化（纯函数，无 I/O）。

const ERROR_PATTERN = /error\[|error:|error C\d|LNK\d+|\bFAILED\b|\bpanicked\b|AssertionError|exit code|GATE\s+FAIL|\bFAIL\b|failed:|Build failed|Test failed|失败/i;
const TIMESTAMP_PREFIX = /^\d{4}-\d{2}-\d{2}T[\d:.]+Z\s*/;

/** 去掉 ANSI 颜色/控制序列（GitHub Actions 日志常带）。 */
export function stripAnsi(text) {
  return String(text ?? '').replace(/\u001b\[[0-9;?]*[A-Za-z]/g, '');
}

/** 取文本最后 n 行（用于落盘截尾）。 */
export function tailLines(text, n = 400) {
  const lines = String(text ?? '').split(/\r?\n/);
  return lines.slice(Math.max(0, lines.length - n)).join('\n');
}

/** 从日志里挑出最像根因的错误行：去时间戳前缀、去重、限量、单行截断。 */
export function extractErrorLines(text, max = 40) {
  const out = [];
  const seen = new Set();
  for (const raw of stripAnsi(text).split(/\r?\n/)) {
    const line = raw.trim().replace(TIMESTAMP_PREFIX, '');
    if (!line || line.length > 1000) continue;
    if (!ERROR_PATTERN.test(line)) continue;
    const key = line.toLowerCase().slice(0, 180);
    if (seen.has(key)) continue;
    seen.add(key);
    out.push(line.slice(0, 300));
    if (out.length >= max) break;
  }
  return out;
}

/** 作业名 → 可做文件名的短串（保留字母数字与 ._-, 其余替换为下划线）。 */
export function safeJobName(name) {
  const cleaned = String(name ?? 'job')
    .replace(/[^A-Za-z0-9._-]+/g, '_')
    .replace(/^_+|_+$/g, '')
    .slice(0, 80);
  return cleaned || 'job';
}
