# 组装 Windows CI 归档（托盘 + Rust 本体 + Rust 原生布局编辑器）：rust-fancyzones-v<版本>-windows-<x64|arm64>.zip
# 用法：scripts\package.ps1 -Target <rust-target-triple> [-Version <x.y.z>]
# 归档内容：顶层目录 rust-fancyzones-v<版本>-windows-<x64|arm64>/，内含 rust-fancyzones.exe + rust-rust-fancyzones-core.exe + rust-rust-fancyzones-editor.exe + LICENSE + THIRD-PARTY-NOTICES.md，
# 中转目录用 .tmp\package\；刻意不带 -standalone 后缀，与更新源下载的完整独立版资产区分。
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

$bin = Join-Path $root "target\$Target\release\rust-fancyzones.exe"
$core = Join-Path $root "target\$Target\release\rust-fancyzones-core.exe"
$editor = Join-Path $root "target\$Target\release\rust-fancyzones-editor.exe"
foreach ($item in @($bin, $core, $editor)) {
    if (-not (Test-Path -LiteralPath $item -PathType Leaf)) {
        throw "缺少编译产物：$item（先运行 cargo build --release --locked --target $Target）"
    }
}

$name = "rust-fancyzones-v$Version-windows-$arch"
$stage_parent = Join-Path $root ".tmp\package\$Target"
# 归档内再嵌套一层与压缩包同名的顶层目录，避免解压时文件散落
$stage = Join-Path $stage_parent $name
if (Test-Path -LiteralPath $stage_parent) { Remove-Item -LiteralPath $stage_parent -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null
# crate 名是 rust-fancyzones / rust-fancyzones-core / rust-fancyzones-editor，对外仍叫 rust-fancyzones.exe / rust-rust-fancyzones-core.exe / rust-rust-fancyzones-editor.exe
Copy-Item -LiteralPath $bin -Destination (Join-Path $stage 'rust-fancyzones.exe') -Force
Copy-Item -LiteralPath $core -Destination (Join-Path $stage 'rust-rust-fancyzones-core.exe') -Force
Copy-Item -LiteralPath $editor -Destination (Join-Path $stage 'rust-rust-fancyzones-editor.exe') -Force
foreach ($doc in @('LICENSE', 'THIRD-PARTY-NOTICES.md')) {
    $src = Join-Path $root $doc
    if (-not (Test-Path -LiteralPath $src -PathType Leaf)) { throw "缺少合规文件：$src" }
    Copy-Item -LiteralPath $src -Destination (Join-Path $stage $doc) -Force
}

# 归档白名单：只允许三枚 exe 与两份许可文件（与 smoke-p2.ps1 的 app 目录断言一致）
$allowed = @('rust-fancyzones.exe', 'rust-rust-fancyzones-core.exe', 'rust-rust-fancyzones-editor.exe', 'LICENSE', 'THIRD-PARTY-NOTICES.md') | Sort-Object
$entries = @(Get-ChildItem -LiteralPath $stage -Force)
$dirs = @($entries | Where-Object { $_.PSIsContainer })
$names = @($entries | Where-Object { -not $_.PSIsContainer } | ForEach-Object Name | Sort-Object)
if ($dirs.Count -ne 0 -or (Compare-Object $allowed $names)) {
    throw "归档内容不符（应恰好 5 个文件）：目录=$($dirs.Name -join ',') 文件=$($names -join ',')"
}

$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Force -Path $dist | Out-Null
$zip = Join-Path $dist "$name.zip"
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
# 用系统 tar.exe（bsdtar，-a 按扩展名写 zip）从父目录打包同名顶层目录；
# Compress-Archive -Path <目录> 在 PowerShell 5.1 与 7 下对顶层目录的处理不一致（PS 7 会摊平）。
$tar = Join-Path $env:SystemRoot 'System32\tar.exe'
if (-not (Test-Path -LiteralPath $tar -PathType Leaf)) { throw "缺少系统 tar.exe：$tar" }
& $tar -a -cf $zip -C $stage_parent $name
if ($LASTEXITCODE -ne 0) { throw "tar.exe 打包失败（退出码 $LASTEXITCODE）" }
Write-Host ("已打包：{0}（{1} 字节）" -f $zip, (Get-Item -LiteralPath $zip).Length)
