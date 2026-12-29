# P2 安全加固隔离配置回归探针：验证 --set 白名单与 CLI 写入不触碰真实配置。
# 用法：scripts\smoke-p2.ps1 [-ExpectedVersion <x.y.z>]
param([string]$ExpectedVersion = '')

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$core = Join-Path $root 'app\rust-rust-fancyzones-core.exe'
$tray = Join-Path $root 'app\rust-fancyzones.exe'
foreach ($item in @($core, $tray)) {
    if (-not (Test-Path -LiteralPath $item -PathType Leaf)) { throw "缺少产物：$item（先运行 build.ps1 -NoRestart）" }
}

if (-not $ExpectedVersion) {
    $inPackage = $false
    foreach ($line in Get-Content -LiteralPath (Join-Path $root 'Cargo.toml')) {
        if ($line -match '^\s*\[(.+)\]\s*$') { $inPackage = ($Matches[1] -eq 'package'); continue }
        if ($inPackage -and $line -match '^\s*version\s*=\s*"([^"]+)"') { $ExpectedVersion = $Matches[1]; break }
    }
}
if (-not $ExpectedVersion) { throw '无法从 Cargo.toml 读取版本号' }

$stage = Join-Path $root '.tmp\config-test-p2'
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null
$settings = Join-Path $stage 'settings.json'
$real = Join-Path $env:LOCALAPPDATA 'Microsoft\PowerToys\FancyZones\settings.json'
if (Test-Path -LiteralPath $real -PathType Leaf) {
    Copy-Item -LiteralPath $real -Destination $settings
} else {
    [System.IO.File]::WriteAllText($settings, '{"properties":{}}', (New-Object System.Text.UTF8Encoding($false)))
}

$env:RUST_FANCYZONES_CONFIG_DIR = $stage
$pass = 0
function Invoke-Cli([string]$Exe, [string[]]$Arguments) {
    $out = Join-Path $stage 'stdout.txt'
    $err = Join-Path $stage 'stderr.txt'
    $p = Start-Process -FilePath $Exe -ArgumentList $Arguments -RedirectStandardOutput $out -RedirectStandardError $err -NoNewWindow -PassThru
    if (-not $p.WaitForExit(15000)) {
        Stop-Process -Id $p.Id -Force
        throw "CLI 超时未退出：$Exe $($Arguments -join ' ')"
    }
    return (Get-Content -LiteralPath $out -Raw -Encoding UTF8)
}
function Assert-Contains([string]$Text, [string]$Needle, [string]$Label) {
    if (-not $Text.Contains($Needle)) { throw "FAIL [$Label]：输出不含 '$Needle'；实际：$Text" }
    Write-Host "PASS [$Label]"
    $script:pass++
}
function Get-SettingsHash { return (Get-FileHash -LiteralPath $settings -Algorithm SHA256).Hash }

try {
    # 运行目录白名单：只允许三枚 exe 与两份许可文件（旧 WPF 编辑器/.NET 运行时不得回流）
    $appWhitelist = @('rust-fancyzones.exe', 'rust-rust-fancyzones-core.exe', 'rust-rust-fancyzones-editor.exe', 'LICENSE', 'THIRD-PARTY-NOTICES.md') | Sort-Object
    $appEntries = @(Get-ChildItem -LiteralPath (Join-Path $root 'app') -Force)
    $appDirs = @($appEntries | Where-Object { $_.PSIsContainer })
    $appNames = @($appEntries | Where-Object { -not $_.PSIsContainer } | ForEach-Object Name | Sort-Object)
    if ($appDirs.Count -ne 0 -or (Compare-Object $appWhitelist $appNames)) {
        throw "FAIL [app 运行目录仅 5 个文件]：目录=$($appDirs.Name -join ',') 文件=$($appNames -join ',')"
    }
    Write-Host 'PASS [app 运行目录仅 5 个文件]：三枚 exe + LICENSE + THIRD-PARTY-NOTICES.md，无子目录'
    $pass++

    Assert-Contains (Invoke-Cli $core @('--version')) "rust-rust-fancyzones-core $ExpectedVersion" '版本一致'

    $h0 = Get-SettingsHash
    Assert-Contains (Invoke-Cli $tray @('--set', 'fancyzones_shiftDrag=True')) 'fancyzones_shiftDrag := True' '合法开关键写入'
    $h1 = Get-SettingsHash
    if ($h1 -eq $h0) { throw 'FAIL [合法开关键写入]：settings.json 未变化' }

    Assert-Contains (Invoke-Cli $tray @('--set', 'evil_key=1')) '忽略未知设置项: evil_key' '拒绝未知键'
    if ((Get-SettingsHash) -ne $h1) { throw 'FAIL [拒绝未知键]：settings.json 被改写' }
    Write-Host 'PASS [拒绝未知键]：配置哈希未变'
    $pass++

    Assert-Contains (Invoke-Cli $tray @('--set', 'fancyzones_editor_hotkey=dummy')) '热键设置项请使用 --sethotkey: fancyzones_editor_hotkey' '拒绝热键对象键'
    if ((Get-SettingsHash) -ne $h1) { throw 'FAIL [拒绝热键对象键]：settings.json 被改写' }
    Write-Host 'PASS [拒绝热键对象键]：配置哈希未变'
    $pass++

    Assert-Contains (Invoke-Cli $tray @('--set', 'fancyzones_overrideSnapHotkeys=False')) 'fancyzones_overrideSnapHotkeys := False' '第二个合法键写入'
    Assert-Contains (Invoke-Cli $tray @('--get')) (Join-Path $stage 'settings.json') '隔离配置目录生效'
    Write-Host "P2 隔离冒烟全部通过：$pass 项"
}
finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
}
