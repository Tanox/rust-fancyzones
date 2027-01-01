# 测试对账门禁（只读）：源码里每个 #[test] 的函数名都必须出现在 `cargo test --list` 输出中。
# 目的：抓「写了 #[test] 但没被编译（模块未挂载 / #[path] 写错 / cfg 误屏蔽）」的假绿用例。
#   - 未挂载（不在 lib.rs / main.rs 的 mod 树里）的测试文件 → 直接 FAIL；
#   - 按 `#[cfg(...)]` 判定本机不成立的模块（如 Windows 下的 `#[cfg(not(windows))]`）→ 整体跳过。
# 用法：pwsh -File scripts\check-test-parity.ps1 [-ListFile <path>] [-Quiet]
#   -ListFile 直接吃已有的 `cargo test -- --list` 输出（或已剥离 `: test` 后缀的名单），跳过 cargo
# 退出码：0 = 全部对上；1 = 有未挂载的测试文件，或某个 #[test] 未出现在用例列表里。
param(
    [string]$ListFile,
    [switch]$Quiet
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$src = Join-Path $root 'src'

# ---------- 0. 本机平台事实（用于判定 cfg） ----------
$onWindows = [System.Runtime.InteropServices.RuntimeInformation]::IsOSPlatform([System.Runtime.InteropServices.OSPlatform]::Windows)
$onMac = [System.Runtime.InteropServices.RuntimeInformation]::IsOSPlatform([System.Runtime.InteropServices.OSPlatform]::OSX)

function Test-CfgAtom([string]$expr) {
    $e = $expr.Trim()
    if ($e -match '^test$') { return $true }   # 本门禁对账的就是 test 构建
    if ($e -match '^windows$') { return $onWindows }
    if ($e -match '^unix$') { return (-not $onWindows) }
    if ($e -match '^not\s*\((.*)\)$') { return -not (Test-CfgAtom $Matches[1]) }
    if ($e -match '^any\s*\((.*)\)$') {
        foreach ($part in ($Matches[1] -split ',')) { if (Test-CfgAtom $part) { return $true } }
        return $false
    }
    if ($e -match '^all\s*\((.*)\)$') {
        foreach ($part in ($Matches[1] -split ',')) { if (-not (Test-CfgAtom $part)) { return $false } }
        return $true
    }
    if ($e -match '^target_os\s*=\s*"([^"]+)"$') {
        $os = $Matches[1]
        if ($os -eq 'windows') { return $onWindows }
        if ($os -eq 'macos') { return $onMac }
        return (-not $onWindows -and -not $onMac)
    }
    if ($e -match '^target_family\s*=\s*"([^"]+)"$') { return (($Matches[1] -eq 'windows') -eq $onWindows) }
    # 认不出的条件（feature / 自定义）：按「未编译」处理，避免制造假红
    return $false
}

# ---------- 1. 沿 mod 树展开：active（本机编译）与 cfg-blocked（本机不编译） ----------
$allFiles = Get-ChildItem -Path $src -Recurse -Filter '*.rs' | Sort-Object FullName
function Resolve-ModTargets([string]$file, [string]$pathAttr, [string]$name) {
    $dir = Split-Path -Parent $file
    if ($pathAttr) { return @([System.IO.Path]::GetFullPath((Join-Path $dir $pathAttr))) }
    $base = [System.IO.Path]::GetFileNameWithoutExtension($file)
    $parent = if ($base -in @('lib', 'main', 'mod')) { $dir } else { Join-Path $dir $base }
    return @((Join-Path $parent ($name + '.rs')), (Join-Path (Join-Path $parent $name) 'mod.rs'))
}

$active = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
$blocked = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
$queue = New-Object 'System.Collections.Generic.Queue[string]'
foreach ($entry in @('lib.rs', 'main.rs')) {
    $p = Join-Path $src $entry
    if (Test-Path -LiteralPath $p) {
        $full = [System.IO.Path]::GetFullPath($p)
        if ($active.Add($full)) { $queue.Enqueue($full) }
    }
}
while ($queue.Count -gt 0) {
    $cur = $queue.Dequeue()
    $lines = Get-Content -LiteralPath $cur -Encoding UTF8
    for ($i = 0; $i -lt $lines.Count; $i++) {
        $m = [regex]::Match($lines[$i], '^\s*(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;')
        if (-not $m.Success) { continue }
        $pathAttr = $null
        $cfgExpr = $null
        for ($k = $i - 1; $k -ge 0; $k--) {
            $prev = $lines[$k]
            if ($prev -match '^\s*#\[cfg\((.+)\)\]\s*$') { $cfgExpr = $Matches[1]; continue }
            if ($prev -match '^\s*#\[path\s*=\s*"([^"]+)"\]\s*$') { $pathAttr = $Matches[1]; continue }
            if ($prev -notmatch '^\s*#\[') { break }
        }
        $enabled = (-not $cfgExpr) -or (Test-CfgAtom $cfgExpr)
        foreach ($c in (Resolve-ModTargets $cur $pathAttr $m.Groups[1].Value)) {
            if (-not (Test-Path -LiteralPath $c -PathType Leaf)) { continue }
            $full = [System.IO.Path]::GetFullPath($c)
            if ($enabled) {
                if ($active.Add($full)) { $queue.Enqueue($full) }
            } else {
                [void]$blocked.Add($full)
            }
        }
    }
}

function Get-TestNames([string]$file) {
    $names = @()
    $lines = Get-Content -LiteralPath $file -Encoding UTF8
    for ($i = 0; $i -lt $lines.Count; $i++) {
        if ($lines[$i] -notmatch '^\s*#\[test\]') { continue }
        $name = $null
        for ($k = $i + 1; $k -le [Math]::Min($i + 8, $lines.Count - 1); $k++) {
            if ($lines[$k] -match '^\s*(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)') { $name = $Matches[1]; break }
        }
        $names += @{ Name = $name; Line = ($i + 1); File = $file }
    }
    return $names
}

# ---------- 2. 未挂载的测试文件：不在 mod 树里且含 #[test] → 直接失败 ----------
$orphans = @()
foreach ($f in $allFiles) {
    $full = [System.IO.Path]::GetFullPath($f.FullName)
    if ($active.Contains($full) -or $blocked.Contains($full)) { continue }
    if ((Get-TestNames $full).Count -gt 0) { $orphans += $full.Substring($root.Length + 1) }
}
if ($orphans.Count -gt 0) {
    Write-Host "PARITY FAIL $($orphans.Count) 个测试文件未挂载到 mod 树（用例永远不会编译）"
    foreach ($o in $orphans) { Write-Host "  FAIL 未挂载：$o" }
    exit 1
}

# ---------- 3. 源码侧：#[test] 函数名（只统计本机编译的模块） ----------
$sourceTests = @()
foreach ($f in $allFiles) {
    $full = [System.IO.Path]::GetFullPath($f.FullName)
    if ($blocked.Contains($full)) { continue }
    foreach ($t in (Get-TestNames $full)) {
        if (-not $t.Name) {
            Write-Host "PARITY FAIL 无法从 #[test] 解析函数名：$($full.Substring($root.Length + 1)):$($t.Line)"
            exit 1
        }
        $sourceTests += $t.Name
    }
}

# ---------- 4. 编译侧：cargo test --list ----------
if ($ListFile) {
    if (-not (Test-Path -LiteralPath $ListFile)) { throw "ListFile 不存在：$ListFile" }
    $listText = Get-Content -LiteralPath $ListFile -Encoding UTF8
} else {
    Push-Location $root
    try {
        # PS 5.1 下 cargo 的 stderr 进度行在 $ErrorActionPreference='Stop' 时会触发 NativeCommandError，
        # 这里临时恢复 Continue 仅用于收集名单；真正的对账失败仍由下面显式 exit 1 决定。
        $prevEap = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        try { $listText = & cargo test --offline --locked -- --list 2>$null }
        finally { $ErrorActionPreference = $prevEap }
    } finally { Pop-Location }
}
$compiled = @{}
foreach ($raw in $listText) {
    $line = "$raw".Trim()
    if (-not $line) { continue }
    if ($line -match ':\s*bench$') { continue }
    $line = $line -replace ':\s*test$', ''
    if ($line -notmatch '^[A-Za-z_]') { continue }
    $leaf = ($line -split '::')[-1]
    if (-not $compiled.ContainsKey($leaf)) { $compiled[$leaf] = 0 }
    $compiled[$leaf]++
}

# ---------- 5. 对账 ----------
$seen = @{}
foreach ($name in $sourceTests) {
    if (-not $seen.ContainsKey($name)) { $seen[$name] = 0 }
    $seen[$name]++
}
$missing = @()
foreach ($name in ($seen.Keys | Sort-Object)) {
    $got = if ($compiled.ContainsKey($name)) { $compiled[$name] } else { 0 }
    if ($got -lt $seen[$name]) { $missing += "$name（源码 $($seen[$name]) 处，用例列表 $got 处）" }
}
if ($missing.Count -gt 0) {
    Write-Host "PARITY FAIL $($missing.Count) 项：写了 #[test] 但未被编译"
    foreach ($m in $missing) { Write-Host "  FAIL $m" }
    exit 1
}
if (-not $Quiet) {
    $total = ($compiled.Values | Measure-Object -Sum).Sum
    $blockedTests = @($blocked | ForEach-Object { Get-TestNames $_ } | Where-Object { $_.Name }).Count
    Write-Host "PARITY PASS 源码 #[test] $($sourceTests.Count) 个函数（本机不编译模块里的 $blockedTests 个已跳过）/ 用例列表 $total 条，全部对得上"
}
exit 0
