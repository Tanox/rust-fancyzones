# 编译 FancyZones 托盘外壳（Rust），并组装运行目录 app\
# 用法：.\build.ps1 [-NoZip] [-NoRestart] [-CleanTmp]
param(
    [switch]$NoZip,
    [switch]$NoRestart,
    [switch]$CleanTmp
)

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$app = Join-Path $root 'app'
$crate = Join-Path $root 'Cargo.toml'
# 版本号单一来源：Cargo.toml [package] version（独立版包名带版本号，防止旧包被按名误选）
$version = ''
$inPackage = $false
foreach ($line in Get-Content -LiteralPath $crate) {
    if ($line -match '^\s*\[(.+)\]\s*$') { $inPackage = ($Matches[1] -eq 'package'); continue }
    if ($inPackage -and $line -match '^\s*version\s*=\s*"([^"]+)"') { $version = $Matches[1]; break }
}
if (-not $version) { throw '无法从 Cargo.toml 读取版本号' }
$bin = Join-Path $root 'target\release\rust-fancyzones.exe'
$coreBin = Join-Path $root 'target\release\rust-fancyzones-core.exe'
$editorBin = Join-Path $root 'target\release\rust-fancyzones-editor.exe'
$appExe = Join-Path $app 'rust-fancyzones.exe'
# 临时文件统一入口（规范见 docs/temp-files.md）：脚本中间产物、测试输出一律进这里
$tmp = Join-Path $root '.tmp'

if ($CleanTmp) {
    if (Test-Path -LiteralPath $tmp) {
        Get-ChildItem -LiteralPath $tmp -Force | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    }
    Write-Host "已清空 $tmp"
    return
}

New-Item -ItemType Directory -Force -Path $app | Out-Null
# 预建 .tmp\，保证后续命令可以直接往里写
New-Item -ItemType Directory -Force -Path $tmp | Out-Null

# 正在运行的托盘会锁住 app\rust-fancyzones.exe，覆盖不了（报错是拒绝访问，看不出根因），
# 所以先停机。只动从 app\ 里起来的那个进程，别的目录的副本一概不碰。
Write-Host '[1/4] 检查运行中的托盘与本体'
$running = @(Get-Process -Name 'rust-fancyzones' -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.StartsWith($app, [StringComparison]::OrdinalIgnoreCase) })
if ($running.Count -gt 0) {
    Write-Host ("      结束 {0} 个进程（构建要替换 app\rust-fancyzones.exe）" -f $running.Count)
    foreach ($p in $running) { try { $p.Kill(); $p.WaitForExit(5000) | Out-Null } catch { } }
    Start-Sleep -Milliseconds 300
}
else {
    Write-Host '      没有需要结束的托盘实例'
}
$coreRunning = @(Get-Process -Name 'rust-rust-fancyzones-core' -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.StartsWith($app, [StringComparison]::OrdinalIgnoreCase) })
if ($coreRunning.Count -gt 0) {
    Write-Host ("      结束 {0} 个本体进程（构建要替换 app\rust-rust-fancyzones-core.exe）" -f $coreRunning.Count)
    foreach ($p in $coreRunning) { try { $p.Kill(); $p.WaitForExit(5000) | Out-Null } catch { } }
    Start-Sleep -Milliseconds 300
}

Write-Host '[2/4] cargo build --release'
Push-Location $root
try {
    cargo build --release --offline --manifest-path $crate
    if ($LASTEXITCODE -ne 0) { throw "cargo build 失败，退出码 $LASTEXITCODE" }
}
finally {
    Pop-Location
}
if (-not (Test-Path -LiteralPath $bin)) { throw "没有产物：$bin" }
if (-not (Test-Path -LiteralPath $coreBin)) { throw "没有产物：$coreBin" }
if (-not (Test-Path -LiteralPath $editorBin)) { throw "没有产物：$editorBin" }

# crate 名是 rust-fancyzones，对外仍叫 rust-fancyzones.exe（自启快捷方式、旧配置都按这个名字找）
Copy-Item -LiteralPath $bin -Destination $appExe -Force
# Rust 本体：cargo 产物 rust-fancyzones-core.exe → 发行名 rust-rust-fancyzones-core.exe
Copy-Item -LiteralPath $coreBin -Destination (Join-Path $app 'rust-rust-fancyzones-core.exe') -Force
# Rust 原生布局编辑器：cargo 产物 rust-fancyzones-editor.exe → 发行名 rust-rust-fancyzones-editor.exe
Copy-Item -LiteralPath $editorBin -Destination (Join-Path $app 'rust-rust-fancyzones-editor.exe') -Force
# 旧 WPF 编辑器与 .NET 运行时已退役：清掉 app\ 里不在白名单内的残留文件与子目录
Write-Host '[3/4] 清理旧运行时残留'
$keep = @('rust-fancyzones.exe', 'rust-rust-fancyzones-core.exe', 'rust-rust-fancyzones-editor.exe', 'LICENSE', 'THIRD-PARTY-NOTICES.md')
Get-ChildItem -LiteralPath $app -Force | Where-Object { $keep -notcontains $_.Name } | ForEach-Object {
    Remove-Item -LiteralPath $_.FullName -Recurse -Force
}

Write-Host '[4/4] 清理与统计'
Get-ChildItem -LiteralPath $app -Recurse -File -Filter '*.pdb' | Remove-Item -Force -ErrorAction SilentlyContinue

# MIT 要求「版权声明与许可声明随所有副本附带」：本体与第三方库都在 app\ 里，
# 所以许可文件必须跟着产物走，不能只留在仓库根。
foreach ($doc in @('LICENSE', 'THIRD-PARTY-NOTICES.md')) {
    $from = Join-Path $root $doc
    if (Test-Path -LiteralPath $from) {
        Copy-Item -LiteralPath $from -Destination (Join-Path $app $doc) -Force
    }
    else {
        Write-Warning "缺少 $doc，产物将不带许可声明（不合规）"
    }
}

$size = (Get-ChildItem -LiteralPath $app -Recurse -File | Measure-Object Length -Sum).Sum
$count = (Get-ChildItem -LiteralPath $app -Recurse -File).Count
Write-Host ("完成：{0}  （{1} MB / {2} 个文件）" -f $app, [math]::Round($size / 1MB, 1), $count)

if (-not $NoZip) {
    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    $zipName = "rust-fancyzones-v$version-windows-x64-standalone"
    $zip = Join-Path $dist "$zipName.zip"
    # 归档内再嵌套一层与压缩包同名的顶层目录，避免解压时文件散落
    $zipParent = Join-Path $tmp 'zip'
    $stage = Join-Path $zipParent $zipName
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    Copy-Item -Path (Join-Path $app '*') -Destination $stage -Recurse -Force
    if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
    # 用系统 tar.exe（bsdtar，-a 按扩展名写 zip）从父目录打包，兼容 PowerShell 5.1 与 7
    $tar = Join-Path $env:SystemRoot 'System32\tar.exe'
    if (-not (Test-Path -LiteralPath $tar -PathType Leaf)) { throw "缺少系统 tar.exe：$tar" }
    & $tar -a -cf $zip -C $zipParent $zipName
    if ($LASTEXITCODE -ne 0) { throw "tar.exe 打包失败（退出码 $LASTEXITCODE）" }
    Write-Host ("发版包：{0}（{1} MB，顶层目录 {2}/）" -f $zip, [math]::Round((Get-Item $zip).Length / 1MB, 1), $zipName)
}

# 构建前要是停过托盘，把新版本起回来，别让用户机器上少个托盘图标
if ($running.Count -gt 0 -and -not $NoRestart) {
    Start-Process -FilePath $appExe -WorkingDirectory $app
    Write-Host '已重新启动托盘'
}
