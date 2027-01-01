#!/usr/bin/env node
// 极简 HTTP 层：统一走系统 curl（继承 HTTPS_PROXY、自动跟随重定向），不引入第三方依赖。
// 安全约定：token 只经 curl 参数传递，任何返回值/错误信息里都不得包含 token 原文。
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync } from 'node:fs';
import { dirname } from 'node:path';

const MAX_BUFFER = 32 * 1024 * 1024;

/** 读取 token 文件；不存在、为空、含空白或异常字符一律返回 null（调用方按未配置处理）。 */
export function readTokenFile(filePath) {
  try {
    if (!existsSync(filePath)) return null;
    const raw = readFileSync(filePath, 'utf8').trim();
    if (!raw) return null;
    return /^[A-Za-z0-9_\-.~+/=]{8,}$/.test(raw) ? raw : null;
  } catch {
    return null;
  }
}

function splitStatus(raw) {
  const marker = '\n__HTTP_STATUS__';
  const idx = raw.lastIndexOf(marker);
  if (idx < 0) return { ok: false, status: 0, body: raw, error: '未解析到 HTTP 状态码' };
  const body = raw.slice(0, idx);
  const status = Number(raw.slice(idx + marker.length).trim()) || 0;
  const ok = status >= 200 && status < 300;
  return { ok, status, body, error: ok ? null : `HTTP ${status}` };
}

/** GET 文本：返回 { ok, status, body, error }。 */
export function curlText(url, { headers = [], timeoutSec = 30 } = {}) {
  const args = ['-sS', '-L', '--max-time', String(timeoutSec), '-w', '\n__HTTP_STATUS__%{http_code}'];
  for (const header of headers) args.push('-H', header);
  args.push(url);
  try {
    const out = execFileSync('curl', args, {
      encoding: 'utf8',
      maxBuffer: MAX_BUFFER,
      timeout: (timeoutSec + 15) * 1000,
      windowsHide: true,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    return splitStatus(out);
  } catch (err) {
    const stdout = typeof err.stdout === 'string' ? err.stdout : '';
    const stderr = typeof err.stderr === 'string' ? err.stderr.trim() : '';
    if (stdout.includes('__HTTP_STATUS__')) {
      const parsed = splitStatus(stdout);
      if (!parsed.error) parsed.error = `curl 退出异常：${stderr || err.message}`;
      return parsed;
    }
    return { ok: false, status: 0, body: '', error: `curl 失败：${stderr || err.message}` };
  }
}

/** GET JSON：返回 { ok, status, json, error }。 */
export function curlJson(url, { headers = [], timeoutSec = 30 } = {}) {
  const res = curlText(url, { headers, timeoutSec });
  if (!res.ok) return { ok: false, status: res.status, json: null, error: res.error };
  try {
    return { ok: true, status: res.status, json: JSON.parse(res.body), error: null };
  } catch {
    return { ok: false, status: res.status, json: null, error: `响应不是合法 JSON（HTTP ${res.status}）` };
  }
}

/** 下载文件到 destPath（自动建目录）：返回 { ok, status, error }。 */
export function curlDownload(url, destPath, { headers = [], timeoutSec = 90 } = {}) {
  mkdirSync(dirname(destPath), { recursive: true });
  const args = ['-sS', '-L', '--max-time', String(timeoutSec), '-o', destPath, '-w', '%{http_code}'];
  for (const header of headers) args.push('-H', header);
  args.push(url);
  try {
    const out = execFileSync('curl', args, {
      encoding: 'utf8',
      timeout: (timeoutSec + 15) * 1000,
      windowsHide: true,
      stdio: ['ignore', 'pipe', 'pipe'],
    }).trim();
    const status = Number(out) || 0;
    const ok = status >= 200 && status < 300;
    return { ok, status, error: ok ? null : `HTTP ${status}` };
  } catch (err) {
    const stderr = typeof err.stderr === 'string' ? err.stderr.trim() : '';
    return { ok: false, status: 0, error: `curl 下载失败：${stderr || err.message}` };
  }
}
