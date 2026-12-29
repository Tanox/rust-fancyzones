# 组装 Windows CI 归档（托盘 + Rust 本体 + Rust 原生布局编辑器，不含旧 WPF 编辑器 .NET 运行时）：FancyZonesTray-v<版本>-windows-<x64|arm64>.zip
# 用法：scripts\package.ps1 -Target <rust-target-triple> [-Version <x.y.z>]
# 归档内容：FancyZonesTray.exe + FancyZonesCore.exe + FancyZonesEditor.exe + LICENSE + THIRD-PARTY-NOTICES.md，
# 中转目录用 .tmp\package\；刻意不带 -standalone 后缀，避免被默认更新源选中后删掉本机旧编辑器运行时。
param(
    [Parameter(Mandatory = $true)][string]$Target,
    [string]$Version = ''
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$archMap = @{
    'x86_64-pc-windows-msvc'  = 'x64'
    'aarch64-pc-windows-msvc' = 'arm64'
}
if (-not $archMap.ContainsKey($Target)) {
    throw "不支持的 Windows 目标：$Target"
}
$arch = $archMap[$Target]

if (-not $Version) {
    # 版本号单一来源：Cargo.toml 的 [package] version
    $inPackage = $false
    foreach ($line in Get-Content -LiteralPath (Join-Path $root 'Cargo.toml')) {
        if ($line -match '^\s*\[(.+)\]\s*$') { $inPackage = ($Matches[1] -eq 'package'); continue }
        if ($inPackage -and $line -match '^\s*version\s*=\s*"([^"]+)"') { $Version = $Matches[1]; break }
    }
    if (-not $Version) { throw '无法从 Cargo.toml 读取版本号' }
}

$bin = Join-Path $root "target\$Target\release\fancyzones-tray.exe"
$core = Join-Path $root "target\$Target\release\fancyzones-core.exe"
$editor = Join-Path $root "target\$Target\release\fancyzones-editor.exe"
foreach ($item in @($bin, $core, $editor)) {
    if (-not (Test-Path -LiteralPath $item -PathType Leaf)) {
        throw "缺少编译产物：$item（先运行 cargo build --release --locked --target $Target）"
    }
}

$name = "FancyZonesTray-v$Version-windows-$arch"
$stage = Join-Path $root ".tmp\package\$Target"
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null
# crate 名是 fancyzones-tray / fancyzones-core / fancyzones-editor，对外仍叫 FancyZonesTray.exe / FancyZonesCore.exe / FancyZonesEditor.exe
Copy-Item -LiteralPath $bin -Destination (Join-Path $stage 'FancyZonesTray.exe') -Force
Copy-Item -LiteralPath $core -Destination (Join-Path $stage 'FancyZonesCore.exe') -Force
Copy-Item -LiteralPath $editor -Destination (Join-Path $stage 'FancyZonesEditor.exe') -Force
foreach ($doc in @('LICENSE', 'THIRD-PARTY-NOTICES.md')) {
    $src = Join-Path $root $doc
    if (-not (Test-Path -LiteralPath $src -PathType Leaf)) { throw "缺少合规文件：$src" }
    Copy-Item -LiteralPath $src -Destination (Join-Path $stage $doc) -Force
}

$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Force -Path $dist | Out-Null
$zip = Join-Path $dist "$name.zip"
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -Force
Write-Host ("已打包：{0}（{1} 字节）" -f $zip, (Get-Item -LiteralPath $zip).Length)
