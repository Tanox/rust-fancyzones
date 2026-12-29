# 编译 FancyZones 托盘外壳（Rust），并组装运行目录 app\
# 用法：.\build.ps1 [-RuntimeSource <已有的独立版目录>] [-NoZip] [-NoRestart] [-CleanTmp]
param(
    [string]$RuntimeSource = '',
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
$bin = Join-Path $root 'target\release\fancyzones-tray.exe'
$coreBin = Join-Path $root 'target\release\fancyzones-core.exe'
$editorBin = Join-Path $root 'target\release\fancyzones-editor.exe'
$appExe = Join-Path $app 'FancyZonesTray.exe'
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

# 正在运行的托盘会锁住 app\FancyZonesTray.exe，覆盖不了（报错是拒绝访问，看不出根因），
# 所以先停机。只动从 app\ 里起来的那个进程，别的目录的副本一概不碰。
Write-Host '[1/4] 检查运行中的托盘与本体'
$running = @(Get-Process -Name 'FancyZonesTray' -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.StartsWith($app, [StringComparison]::OrdinalIgnoreCase) })
if ($running.Count -gt 0) {
    Write-Host ("      结束 {0} 个进程（构建要替换 app\FancyZonesTray.exe）" -f $running.Count)
    foreach ($p in $running) { try { $p.Kill(); $p.WaitForExit(5000) | Out-Null } catch { } }
    Start-Sleep -Milliseconds 300
}
else {
    Write-Host '      没有需要结束的托盘实例'
}
$coreRunning = @(Get-Process -Name 'FancyZonesCore' -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.StartsWith($app, [StringComparison]::OrdinalIgnoreCase) })
if ($coreRunning.Count -gt 0) {
    Write-Host ("      结束 {0} 个本体进程（构建要替换 app\FancyZonesCore.exe）" -f $coreRunning.Count)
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

# crate 名是 fancyzones-tray，对外仍叫 FancyZonesTray.exe（自启快捷方式、旧配置都按这个名字找）
Copy-Item -LiteralPath $bin -Destination $appExe -Force
# Rust 本体：cargo 产物 fancyzones-core.exe → 发行名 FancyZonesCore.exe
Copy-Item -LiteralPath $coreBin -Destination (Join-Path $app 'FancyZonesCore.exe') -Force
# Rust 原生布局编辑器：cargo 产物 fancyzones-editor.exe → 发行名 FancyZonesEditor.exe
Copy-Item -LiteralPath $editorBin -Destination (Join-Path $app 'FancyZonesEditor.exe') -Force
# 旧 C++ 本体已被 Rust 本体替代，不再随包分发
$legacyCore = Join-Path $app 'PowerToys.FancyZones.exe'
if (Test-Path -LiteralPath $legacyCore) { Remove-Item -LiteralPath $legacyCore -Force }

# 旧 WPF 编辑器与 .NET 运行时暂留 app\（更新校验仍要求 PowerToys.FancyZonesEditor.exe），缺失时从已有独立版目录补
$required = @('PowerToys.FancyZonesEditor.exe')
$missing = $required | Where-Object { -not (Test-Path (Join-Path $app $_)) }

if ($missing) {
    # 复制源必须是明确给出、真实存在、且不是盘符根/上级目录的绝对路径
    $src = $null
    if ($RuntimeSource.Trim().Length -gt 0) {
        $candidate = [System.IO.Path]::GetFullPath($RuntimeSource.Trim())
        if (-not [System.IO.Path]::IsPathRooted($candidate)) { throw "RuntimeSource 必须是绝对路径" }
        if (Test-Path -LiteralPath $candidate -PathType Container) { $src = (Resolve-Path -LiteralPath $candidate).Path }
        else { throw "RuntimeSource 不存在或不是目录：$candidate" }
        if ($src -eq [System.IO.Path]::GetPathRoot($src)) { throw "拒绝以盘符根目录作为复制源：$src" }
        if (-not (Test-Path -LiteralPath (Join-Path $src 'PowerToys.FancyZonesEditor.exe'))) {
            throw "RuntimeSource 里没有 PowerToys.FancyZonesEditor.exe，看起来不是独立版目录：$src"
        }
    }

    if ($src) {
        Write-Host "[3/4] 从 $src 补齐运行时文件"
        Get-ChildItem -LiteralPath $src -Recurse -File | ForEach-Object {
            $relative = $_.FullName.Substring($src.Length).TrimStart('\')
            if ([string]::IsNullOrWhiteSpace($relative)) { return }
            # 外壳、Rust 本体与原生编辑器不许被源目录覆盖；旧 C++ 本体也不再复制
            if ($relative -ieq 'FancyZonesTray.exe' -or $relative -ieq 'FancyZonesCore.exe' -or $relative -ieq 'FancyZonesEditor.exe' -or $relative -ieq 'PowerToys.FancyZones.exe') { return }
            $target = Join-Path $app $relative
            $targetFull = [System.IO.Path]::GetFullPath($target)
            if (-not $targetFull.StartsWith([System.IO.Path]::GetFullPath($app), [StringComparison]::OrdinalIgnoreCase)) {
                throw "目标路径越界：$targetFull"
            }
            New-Item -ItemType Directory -Force -Path (Split-Path $targetFull) | Out-Null
            Copy-Item -LiteralPath $_.FullName -Destination $targetFull -Force
        }
    }
    else {
        Write-Warning ("缺少 {0}；用 -RuntimeSource 指定已有独立版目录，或先把编辑器放进来" -f ($missing -join ', '))
    }
}
else {
    Write-Host '[3/4] 运行时文件已就绪'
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
    $zip = Join-Path $dist "FancyZonesTray-v$version-windows-x64-standalone.zip"
    Compress-Archive -Path (Join-Path $app '*') -DestinationPath $zip -Force
    Write-Host ("发版包：{0}（{1} MB）" -f $zip, [math]::Round((Get-Item $zip).Length / 1MB, 1))
}

# 构建前要是停过托盘，把新版本起回来，别让用户机器上少个托盘图标
if ($running.Count -gt 0 -and -not $NoRestart) {
    Start-Process -FilePath $appExe -WorkingDirectory $app
    Write-Host '已重新启动托盘'
}
