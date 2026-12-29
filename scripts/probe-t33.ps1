# T-33 自动化探针：覆盖层高亮像素级校验、非零工作区原点换算、换分辨率布局重算与已吸附窗口重摆。
# 用法：scripts\probe-t33.ps1 [-ExpectedVersion <x.y.z>]
param([string]$ExpectedVersion = '')

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$core = Join-Path $root 'app\rust-fancyzones.exe'
if (-not (Test-Path -LiteralPath $core -PathType Leaf)) { throw "缺少产物：$core（先运行 build.ps1 -NoRestart）" }

if (-not $ExpectedVersion) {
    $inPackage = $false
    foreach ($line in Get-Content -LiteralPath (Join-Path $root 'Cargo.toml')) {
        if ($line -match '^\s*\[(.+)\]\s*$') { $inPackage = ($Matches[1] -eq 'package'); continue }
        if ($inPackage -and $line -match '^\s*version\s*=\s*"([^"]+)"') { $ExpectedVersion = $Matches[1]; break }
    }
}
if (-not $ExpectedVersion) { throw '无法从 Cargo.toml 读取版本号' }

# 隔离配置副本：探针只读配置，不得改写真实配置目录
$stage = Join-Path $root '.tmp\config-test-t33'
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null
$realDir = Join-Path $env:LOCALAPPDATA 'Microsoft\PowerToys\FancyZones'
foreach ($name in @('settings.json', 'applied-layouts.json', 'custom-layouts.json', 'layout-hotkeys.json', 'editor-parameters.json')) {
    $src = Join-Path $realDir $name
    if (Test-Path -LiteralPath $src -PathType Leaf) { Copy-Item -LiteralPath $src -Destination (Join-Path $stage $name) }
}
$settings = Join-Path $stage 'settings.json'
if (-not (Test-Path -LiteralPath $settings -PathType Leaf)) {
    [System.IO.File]::WriteAllText($settings, '{"properties":{}}', (New-Object System.Text.UTF8Encoding($false)))
}
$realSettings = Join-Path $realDir 'settings.json'
$realHashBefore = $null
if (Test-Path -LiteralPath $realSettings -PathType Leaf) {
    $realHashBefore = (Get-FileHash -LiteralPath $realSettings -Algorithm SHA256).Hash
}
$stageHashBefore = (Get-FileHash -LiteralPath $settings -Algorithm SHA256).Hash

$env:RUST_FANCYZONES_CONFIG_DIR = $stage
$pass = 0
function Invoke-Core([string[]]$Arguments) {
    $out = Join-Path $stage 'stdout.txt'
    $err = Join-Path $stage 'stderr.txt'
    $p = Start-Process -FilePath $core -ArgumentList (@('--core') + $Arguments) -RedirectStandardOutput $out -RedirectStandardError $err -NoNewWindow -PassThru
    # PS 5.1：先缓存进程句柄，否则退出后 ExitCode 为空
    $null = $p.Handle
    if (-not $p.WaitForExit(30000)) {
        Stop-Process -Id $p.Id -Force
        throw "CLI 超时未退出：$core $($Arguments -join ' ')"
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
    '覆盖层高亮跟随光标',
    '分区间隙保持色键底色',
    '覆盖层客户区坐标换算',
    '分区几何按新分辨率重算',
    '吸附目标矩形随几何重算',
    '重排开关按原因分别生效',
    '已吸附窗口随显示变化重摆'
)

try {
    $version = Invoke-Core @('--version')
    Assert-Pass ($version.Code -eq 0 -and $version.Text.Contains("rust-fancyzones-core $ExpectedVersion")) '版本一致'

    $probe = Invoke-Core @('--probe')
    $lines = @($probe.Text -split "`r?`n" | Where-Object { $_ -ne '' })
    foreach ($name in $expectedProbes) {
        $hit = @($lines | Where-Object { $_.StartsWith("PROBE PASS ${name}:") })
        Assert-Pass ($hit.Count -ge 1) "探针 PASS：$name"
    }
    $failedLines = @($lines | Where-Object { $_.StartsWith('PROBE FAIL') })
    Assert-Pass ($failedLines.Count -eq 0) '无 FAIL 项'
    Assert-Pass ($probe.Text -match 'PROBE SUMMARY: \d+ passed, 0 failed') '汇总 0 失败'
    Assert-Pass ($probe.Code -eq 0) '探针退出码 0'
    Assert-Pass ((Get-FileHash -LiteralPath $settings -Algorithm SHA256).Hash -eq $stageHashBefore) '隔离配置未被改写'
    if ($realHashBefore) {
        Assert-Pass ((Get-FileHash -LiteralPath $realSettings -Algorithm SHA256).Hash -eq $realHashBefore) '真实配置未被改写'
    }
    Write-Host "T-33 探针全部通过：$pass 项"
}
finally {
    Remove-Item Env:RUST_FANCYZONES_CONFIG_DIR -ErrorAction SilentlyContinue
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
}
