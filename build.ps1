# 编译 rust-fancyzones（Rust），组装运行目录 app\ —— **仅限本地开发与排障**。
# 发布资产一律由 GitHub Actions（.github/workflows/build.yml）产出，本脚本产出的 zip 故意用
# `-local.zip` 后缀，永远不会被误当成发布资产或上传到 Release。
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
$appExe = Join-Path $app 'rust-fancyzones.exe'
# 临时文件统一入口（规范见 docs/temp-files.md）：脚本中间产物、测试输出一律进这里
$tmp = Join-Path $root '.tmp'

if ($CleanTmp) {
    if (Test-Path -LiteralPath $tmp) {
        # 保留 .tmp\msvc-lib：本机缺 Windows SDK 导入库时它是编译依赖（由 prepare-msvc-libs.ps1 生成），
        # 删掉会让下一次构建直接链接失败，与 docs/temp-files.md 的「可清理」口径区分开。
        Get-ChildItem -LiteralPath $tmp -Force |
            Where-Object { $_.Name -ne 'msvc-lib' } |
            Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    }
    Write-Host "已清理 $tmp（保留 msvc-lib）"
    return
}

New-Item -ItemType Directory -Force -Path $app | Out-Null
# 预建 .tmp\，保证后续命令可以直接往里写
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
# 本机若缺 Windows SDK 的导入库，先跑 scripts\prepare-msvc-libs.ps1 生成应急库，这里自动接入
$msvcEnv = Join-Path $tmp 'msvc-lib\env.ps1'
if (Test-Path -LiteralPath $msvcEnv) {
    . $msvcEnv
    Write-Host '      已接入应急导入库（.tmp\msvc-lib）'
}

# 正在运行的托盘/本体/编辑器共用同一枚 rust-fancyzones.exe，会锁住 app\rust-fancyzones.exe，
# 覆盖不了（报错是拒绝访问，看不出根因），所以先停机。app\ 与 target\release 下的副本都算自己人，
# 别处（例如用户手动解压的归档）一概不碰。
Write-Host '[1/4] 检查运行中的进程'
$selfDirs = @($app, (Join-Path $root 'target\release'))
$running = @(Get-Process -Name 'rust-fancyzones' -ErrorAction SilentlyContinue |
    Where-Object { $p = $_.Path; $p -and ($selfDirs | Where-Object { $p.StartsWith($_, [StringComparison]::OrdinalIgnoreCase) }) })
$runningAtTarget = @($running | Where-Object { -not $_.Path.StartsWith($app, [StringComparison]::OrdinalIgnoreCase) })
$stoppedFromApp = @($running | Where-Object { $_.Path.StartsWith($app, [StringComparison]::OrdinalIgnoreCase) })
if ($running.Count -gt 0) {
    Write-Host ("      结束 {0} 个进程（构建要替换 rust-fancyzones.exe）" -f $running.Count)
    foreach ($p in $running) { try { $p.Kill(); $p.WaitForExit(5000) | Out-Null } catch { } }
    Start-Sleep -Milliseconds 300
}
else {
    Write-Host '      没有需要结束的进程'
}

Write-Host '[2/4] cargo build --release --locked'
Push-Location $root
try {
    cargo build --release --locked --offline --manifest-path $crate
    if ($LASTEXITCODE -ne 0) { throw "cargo build 失败，退出码 $LASTEXITCODE" }
}
finally {
    Pop-Location
}
if (-not (Test-Path -LiteralPath $bin)) { throw "没有产物：$bin" }

# 托盘、本体与编辑器合并为单一 rust-fancyzones.exe（按 --core / --editor 角色启动）
Copy-Item -LiteralPath $bin -Destination $appExe -Force
# 旧 WPF 编辑器、.NET 运行时与旧分立 exe 已退役：清掉 app\ 里不在白名单内的残留文件与子目录
Write-Host '[3/4] 清理旧运行时残留'
$keep = @('rust-fancyzones.exe', 'LICENSE', 'THIRD-PARTY-NOTICES.md')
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
    $zipName = "rust-fancyzones-v$version-windows-x64-local"
    $zip = Join-Path $dist "$zipName.zip"
    # 归档内固定一层顶层目录 rust-fancyzones/，避免解压时文件散落且不随版本改名
    $topName = 'rust-fancyzones'
    $zipParent = Join-Path $tmp 'zip'
    $stage = Join-Path $zipParent $topName
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    Copy-Item -Path (Join-Path $app '*') -Destination $stage -Recurse -Force
    if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
    # 用系统 tar.exe（bsdtar，-a 按扩展名写 zip）从父目录打包，兼容 PowerShell 5.1 与 7
    $tar = Join-Path $env:SystemRoot 'System32\tar.exe'
    if (-not (Test-Path -LiteralPath $tar -PathType Leaf)) { throw "缺少系统 tar.exe：$tar" }
    & $tar -a -cf $zip -C $zipParent $topName
    if ($LASTEXITCODE -ne 0) { throw "tar.exe 打包失败（退出码 $LASTEXITCODE）" }
    Write-Host ("本地自测包：{0}（{1} MB，顶层目录 {2}/；发布走 CI，勿上传本包）" -f $zip, [math]::Round((Get-Item $zip).Length / 1MB, 1), $topName)
}

# 构建前要是停过 app\ 里的托盘，把新版本起回来，别让用户机器上少个托盘图标
if ($stoppedFromApp.Count -gt 0 -and -not $NoRestart) {
    Start-Process -FilePath $appExe -WorkingDirectory $app
    Write-Host '已重新启动托盘'
}
if ($runningAtTarget.Count -gt 0) {
    Write-Host ("提示：结束了 {0} 个从 target\release 启动的进程，未自动重启（那份不是运行目录）" -f $runningAtTarget.Count)
}
