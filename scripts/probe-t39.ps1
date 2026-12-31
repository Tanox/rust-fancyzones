# T-39 自动化探针：Rust 原生布局编辑器（`rust-fancyzones.exe --editor --probe`）
# 隔离配置下校验：读取自定义布局 → 预览分区绘制 → 保存写回 → 本体热加载 → 新增/删除布局 → 网格单元格 / 画布分区 / 默认布局写回 → 卡片几何与缩略图。
# 用法：scripts\probe-t39.ps1 [-ExpectedVersion <x.y.z>] [-ExePath <exe 路径>]
param([string]$ExpectedVersion = '', [string]$ExePath = '')

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$editor = if ($ExePath) {
    if ([System.IO.Path]::IsPathRooted($ExePath)) { $ExePath } else { Join-Path $root $ExePath }
} else {
    Join-Path $root 'app\rust-fancyzones.exe'
}
if (-not (Test-Path -LiteralPath $editor -PathType Leaf)) { throw "缺少产物：$editor（先运行 build.ps1 -NoRestart，或用 -ExePath 指定）" }

if (-not $ExpectedVersion) {
    $inPackage = $false
    foreach ($line in Get-Content -LiteralPath (Join-Path $root 'Cargo.toml')) {
        if ($line -match '^\s*\[(.+)\]\s*$') { $inPackage = ($Matches[1] -eq 'package'); continue }
        if ($inPackage -and $line -match '^\s*version\s*=\s*"([^"]+)"') { $ExpectedVersion = $Matches[1]; break }
    }
}
if (-not $ExpectedVersion) { throw '无法从 Cargo.toml 读取版本号' }

# 隔离配置目录：探针只读写这里，不得改动真实配置
$stage = Join-Path $root '.tmp\config-test-t39'
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null

# 合成 fixture：2×2 网格自定义布局 + 指向它的已套用条目，四步探针可复现
$gridUuid = '{11111111-2222-3333-4444-555555555555}'
$layoutsJson = @'
{
  "custom-layouts": [
    {
      "uuid": "{11111111-2222-3333-4444-555555555555}",
      "name": "ProbeGrid",
      "type": "grid",
      "extra-node": { "keep": true },
      "info": {
        "rows": 2,
        "columns": 2,
        "rows-percentage": [5000, 5000],
        "columns-percentage": [5000, 5000],
        "cell-child-map": [[0, 1], [2, 3]],
        "show-spacing": true,
        "spacing": 0,
        "sensitivity-radius": 20,
        "unknown-info": "keep"
      }
    }
  ]
}
'@
$appliedJson = @"
{
  "applied-layouts": [
    {
      "device": { "monitor": "PROBE", "monitor-number": 1 },
      "applied-layout": { "uuid": "$gridUuid", "type": "custom", "show-spacing": true, "spacing": 0 }
    }
  ]
}
"@
$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText((Join-Path $stage 'settings.json'), '{"properties":{}}', $utf8)
[System.IO.File]::WriteAllText((Join-Path $stage 'custom-layouts.json'), $layoutsJson, $utf8)
[System.IO.File]::WriteAllText((Join-Path $stage 'applied-layouts.json'), $appliedJson, $utf8)
$fixtureBefore = [System.IO.File]::ReadAllText((Join-Path $stage 'custom-layouts.json'))

# 真实配置基线哈希（探针结束后核对未被改写）
$realDir = Join-Path $env:LOCALAPPDATA 'Microsoft\PowerToys\FancyZones'
$realHashes = @{}
foreach ($name in @('settings.json', 'custom-layouts.json', 'applied-layouts.json')) {
    $path = Join-Path $realDir $name
    if (Test-Path -LiteralPath $path -PathType Leaf) {
        $realHashes[$name] = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
    }
}

$env:RUST_FANCYZONES_CONFIG_DIR = $stage
$pass = 0
function Invoke-Editor([string[]]$Arguments) {
    $out = Join-Path $stage 'stdout.txt'
    $err = Join-Path $stage 'stderr.txt'
    $p = Start-Process -FilePath $editor -ArgumentList (@('--editor') + $Arguments) -RedirectStandardOutput $out -RedirectStandardError $err -NoNewWindow -PassThru
    # PS 5.1：先缓存进程句柄，否则退出后 ExitCode 为空
    $null = $p.Handle
    if (-not $p.WaitForExit(30000)) {
        Stop-Process -Id $p.Id -Force
        throw "探针超时未退出：$editor $($Arguments -join ' ')"
    }
    $text = ''
    if (Test-Path -LiteralPath $out) { $text = [System.IO.File]::ReadAllText($out, [System.Text.Encoding]::UTF8) }
    return @{ Text = $text; Code = $p.ExitCode }
}
function Assert-Pass([bool]$Condition, [string]$Label) {
    if (-not $Condition) { throw "FAIL [$Label]" }
    Write-Host "PASS [$Label]"
    $script:pass++
}

$expectedProbes = @(
    '编辑器读取自定义布局',
    '编辑器预览分区绘制',
    '编辑器保存写回保留未知字段',
    '编辑器保存触发本体热加载',
    '编辑器新增与删除布局',
    '编辑器布局编辑写回（网格/画布/默认）',
    '编辑器卡片布局与缩略图'
)

try {
    $version = Invoke-Editor @('--version')
    Assert-Pass ($version.Code -eq 0 -and $version.Text.Contains("rust-fancyzones-editor $ExpectedVersion")) '版本一致'

    $probe = Invoke-Editor @('--probe')
    $lines = @($probe.Text -split "`r?`n" | Where-Object { $_ -ne '' })
    foreach ($name in $expectedProbes) {
        $hit = @($lines | Where-Object { $_.StartsWith("PROBE PASS ${name}:") })
        Assert-Pass ($hit.Count -ge 1) "探针 PASS：$name"
    }
    $failedLines = @($lines | Where-Object { $_.StartsWith('PROBE FAIL') })
    Assert-Pass ($failedLines.Count -eq 0) '无 FAIL 项'
    Assert-Pass ($probe.Text -match ('PROBE SUMMARY: {0} passed, 0 failed' -f $expectedProbes.Count)) '汇总 N 通过 0 失败'
    Assert-Pass ($probe.Code -eq 0) '探针退出码 0'
    $bak = Join-Path $stage 'custom-layouts.json.bak'
    Assert-Pass ((Test-Path -LiteralPath $bak) -and ([System.IO.File]::ReadAllText($bak) -eq $fixtureBefore)) '保存前原文已备份为 .bak'
    $changed = [System.IO.File]::ReadAllText((Join-Path $stage 'custom-layouts.json'))
    Assert-Pass ($changed -ne $fixtureBefore -and $changed.Contains('·探针')) '保存写回已落盘'
    foreach ($name in $realHashes.Keys) {
        $path = Join-Path $realDir $name
        $now = $null
        if (Test-Path -LiteralPath $path -PathType Leaf) { $now = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash }
        Assert-Pass ($now -eq $realHashes[$name]) "真实配置未被改写：$name"
    }
    Write-Host "T-39 探针全部通过：$pass 项"
}
finally {
    Remove-Item Env:RUST_FANCYZONES_CONFIG_DIR -ErrorAction SilentlyContinue
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
}
