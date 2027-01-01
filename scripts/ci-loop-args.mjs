#!/usr/bin/env node
// CI 修复循环命令行参数解析（纯 Node，无第三方依赖）。
export const DEFAULTS = Object.freeze({
  sha: 'HEAD',
  pollSec: 20,
  maxWaitMin: 45,
  vercelTimeoutMin: 10,
  round: null,
  timeoutSec: null,
});

export function usage() {
  return [
    '用法：node scripts/ci-loop.mjs [选项]',
    '',
    '选项：',
    '  --sha <sha|HEAD>            要观察的提交（默认 HEAD，支持短哈希）',
    '  --wait                      轮询等待 CI / Vercel 到终态（默认只查一次快照）',
    '  --once                      只查一次快照（等价于不带 --wait）',
    '  --poll-sec <秒>             轮询间隔（默认 20）',
    '  --max-wait-min <分钟>       GitHub Actions 等待上限（默认 45）',
    '  --vercel-timeout-min <分钟> Vercel 等待上限（默认 10）',
    '  --timeout-sec <秒>          覆盖 GitHub Actions 等待上限（秒）',
    '  --round <n>                 指定轮次文件编号（默认 state 最后一轮 + 1）',
    '  --json                      以单行 JSON 输出最终结果（进度走 stderr）',
    '  --reset                     清除 .tmp/ci-loop/state.json 后重新开始循环',
    '  --help                      显示本帮助',
    '',
    '退出码：0 全绿 | 1 失败需修复 | 2 等待超时未决 | 3 Vercel 未决 | 4 提交未推送/用法错误 | 5 已触发停止条件',
    '文档：docs/ci-loop.md · 规则：.codebuddy/rules/ci-loop.md',
  ].join('\n');
}

function needValue(argv, i, flag) {
  const value = argv[i + 1];
  if (value === undefined || value.startsWith('--')) throw new Error(`参数 ${flag} 缺少取值`);
  return value;
}

function toNumber(value, flag, min) {
  const n = Number(value);
  if (!Number.isFinite(n) || n < min) throw new Error(`参数 ${flag} 取值无效：${value}（需为 ≥ ${min} 的数字）`);
  return n;
}

/** 解析 argv；遇到未知参数或非法取值抛错，由调用方按用法错误处理（退出码 4）。 */
export function parseArgs(argv) {
  const opts = {
    sha: DEFAULTS.sha,
    wait: false,
    once: false,
    json: false,
    reset: false,
    help: false,
    pollSec: DEFAULTS.pollSec,
    maxWaitMin: DEFAULTS.maxWaitMin,
    vercelTimeoutMin: DEFAULTS.vercelTimeoutMin,
    round: null,
    timeoutSec: null,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    switch (arg) {
      case '--sha':
        opts.sha = needValue(argv, i, arg);
        i += 1;
        break;
      case '--wait':
        opts.wait = true;
        break;
      case '--once':
        opts.once = true;
        break;
      case '--json':
        opts.json = true;
        break;
      case '--reset':
        opts.reset = true;
        break;
      case '--help':
      case '-h':
        opts.help = true;
        break;
      case '--poll-sec':
        opts.pollSec = toNumber(needValue(argv, i, arg), arg, 1);
        i += 1;
        break;
      case '--max-wait-min':
        opts.maxWaitMin = toNumber(needValue(argv, i, arg), arg, 1);
        i += 1;
        break;
      case '--vercel-timeout-min':
        opts.vercelTimeoutMin = toNumber(needValue(argv, i, arg), arg, 1);
        i += 1;
        break;
      case '--timeout-sec':
        opts.timeoutSec = toNumber(needValue(argv, i, arg), arg, 1);
        i += 1;
        break;
      case '--round':
        opts.round = Math.floor(toNumber(needValue(argv, i, arg), arg, 1));
        i += 1;
        break;
      default:
        throw new Error(`未知参数：${arg}`);
    }
  }
  // --once 优先于 --wait：单次快照不进入轮询
  if (opts.once) opts.wait = false;
  return opts;
}
