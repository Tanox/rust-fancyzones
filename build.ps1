# 编译 FancyZones 托盘外壳，并组装运行目录 app\
# 用法：.\build.ps1 [-RuntimeSource <已有的独立版目录>] [-NoZip] [-NoRestart]
param(
    [string]$RuntimeSource = '',
    [switch]$NoZip,
    [switch]$NoRestart
)

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$app = Join-Path $root 'app'
$proj = Join-Path $root 'src\FancyZonesTray\FancyZonesTray.csproj'

New-Item -ItemType Directory -Force -Path $app | Out-Null

# 正在运行的托盘会锁住 app\FancyZonesTray.exe，PublishSingleFile 覆盖不了，
# 报错是 "Unable to access file during bundling"，看不出根因，所以先停机。
# 只动从 app\ 里起来的那个进程，别的目录的副本一概不碰。
Write-Host '[1/4] 检查运行中的托盘'
$running = @(Get-Process -Name 'FancyZonesTray' -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.StartsWith($app, [StringComparison]::OrdinalIgnoreCase) })
if ($running.Count -gt 0) {
    Write-Host ("      结束 {0} 个进程（构建要替换 app\FancyZonesTray.exe）" -f $running.Count)
    foreach ($p in $running) { try { $p.Kill(); $p.WaitForExit(5000) | Out-Null } catch { } }
    Start-Sleep -Milliseconds 300
}
else {
    Write-Host '      没有需要结束的实例'
}

Write-Host '[2/4] 编译托盘外壳'
dotnet publish $proj -c Release -r win-x64 --self-contained false `
    /p:PublishSingleFile=true -o $app
if ($LASTEXITCODE -ne 0) { throw "编译失败，退出码 $LASTEXITCODE" }

# 运行时（FancyZones 主程序 + 编辑器）不在这里编译，缺失时从已有目录补
$required = @('PowerToys.FancyZones.exe', 'PowerToys.FancyZonesEditor.exe')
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
        if (-not (Test-Path -LiteralPath (Join-Path $src 'PowerToys.FancyZones.exe'))) {
            throw "RuntimeSource 里没有 PowerToys.FancyZones.exe，看起来不是独立版目录：$src"
        }
    }

    if ($src) {
        Write-Host "[3/4] 从 $src 补齐运行时文件"
        Get-ChildItem -LiteralPath $src -Recurse -File | ForEach-Object {
            $relative = $_.FullName.Substring($src.Length).TrimStart('\')
            if ([string]::IsNullOrWhiteSpace($relative)) { return }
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
        Write-Warning ("缺少 {0}；用 -RuntimeSource 指定已有独立版目录，或先把 FancyZones 本体编好放进来" -f ($missing -join ', '))
    }
}
else {
    Write-Host '[3/4] 运行时文件已就绪'
}

Write-Host '[4/4] 清理与统计'
Get-ChildItem -LiteralPath $app -Recurse -File -Include '*.pdb' | Remove-Item -Force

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
    $zip = Join-Path $dist 'fancyzones-standalone.zip'
    Compress-Archive -Path (Join-Path $app '*') -DestinationPath $zip -Force
    Write-Host ("发版包：{0}（{1} MB）" -f $zip, [math]::Round((Get-Item $zip).Length / 1MB, 1))
}

# 构建前要是停过托盘，把新版本起回来，别让用户机器上少个托盘图标
if ($running.Count -gt 0 -and -not $NoRestart) {
    Start-Process -FilePath (Join-Path $app 'FancyZonesTray.exe') -WorkingDirectory $app
    Write-Host '已重新启动托盘'
}
