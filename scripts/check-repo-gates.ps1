# 仓库门禁（只读、零新依赖）：单文件 <=200 行 / i18n 10 语言 × 2 分片共 20 个文件各 <=200 行 /
# mod 树覆盖（无孤儿 .rs）/ 每个 #[path] 目标存在 / app.manifest 版本与 Cargo.toml、Cargo.lock 一致 /
# scripts/*.ps1 带 UTF-8 BOM / README.md 的「当前版本」与 Cargo.toml 一致 / 落地页 index.html 引用的资源存在且四语言词条键集一致。
# 用法：pwsh -File scripts\check-repo-gates.ps1 [-Quiet]
# 退出码：0 = 全部通过；1 = 至少一项失败（逐项输出 GATE PASS/FAIL）。
param([switch]$Quiet)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$script:failed = 0

function Report-Gate {
    param([string]$Name, [string[]]$Problems, [string]$OkDetail)
    if ($Problems.Count -eq 0) {
        if (-not $Quiet) { Write-Host "GATE PASS $Name $OkDetail" }
    } else {
        $script:failed++
        Write-Host "GATE FAIL $Name $($Problems.Count) 项"
        foreach ($p in $Problems) { Write-Host "  FAIL $p" }
    }
}

# ---------- G1：src/**/*.rs 行数 <= 200 ----------
$allFiles = Get-ChildItem -Path (Join-Path $root 'src') -Recurse -Filter '*.rs' | Sort-Object FullName
$g1 = @()
$maxLines = 0
foreach ($f in $allFiles) {
    $n = @(Get-Content -LiteralPath $f.FullName -Encoding UTF8).Count
    if ($n -gt $maxLines) { $maxLines = $n }
    if ($n -gt 200) {
        $rel = $f.FullName.Substring($root.Length + 1).Replace('\', '/')
        $g1 += "$rel 共 $n 行（上限 200）"
    }
}
Report-Gate -Name 'G1-src-max-200' -Problems $g1 -OkDetail "$($allFiles.Count) 个 .rs，最大 $maxLines 行"

# ---------- G2：i18n 词条分片：10 语言 × 2 分片共 20 个文件，各 <= 200 行 ----------
$g2 = @()
$langs = @('zh_cn', 'zh_tw', 'en', 'ja', 'ko', 'de', 'fr', 'es', 'ru', 'pt')
$expected = @()
foreach ($l in $langs) { $expected += "${l}_a.rs"; $expected += "${l}_b.rs" }
$i18nDir = Join-Path $root 'src\i18n'
foreach ($name in $expected) {
    $f = Join-Path $i18nDir $name
    $rel = "src/i18n/$name"
    if (-not (Test-Path -LiteralPath $f)) { $g2 += "$rel 缺失"; continue }
    $n = @(Get-Content -LiteralPath $f -Encoding UTF8).Count
    if ($n -gt 200) { $g2 += "$rel 共 $n 行（上限 200）" }
}
# 目录里不得出现未登记的词条分片（匹配 xx_a.rs / xx_yy_a.rs），防止改名后忘删旧文件
$extra = @(Get-ChildItem -LiteralPath $i18nDir -Filter '*.rs' | Where-Object {
    $_.Name -match '^[a-z]{2}(_[a-z]{2})?_[ab]\.rs$' -and ($expected -notcontains $_.Name)
})
foreach ($f in $extra) { $g2 += "src/i18n/$($f.Name) 未登记的词条分片" }
Report-Gate -Name 'G2-i18n-tables' -Problems $g2 -OkDetail '10 语言 × 2 分片共 20 个词条文件均 <= 200 行'

# ---------- 枚举所有 .rs 的 mod / #[path] 声明（G3/G4 共用） ----------
$decls = @{}   # 文件绝对路径 -> @{ Paths = @(...); Mods = @(...) }
$allPathDecls = @()  # 元素：@{ File; Target; TargetExists }
foreach ($f in $allFiles) {
    $full = $f.FullName
    $dir = Split-Path -Parent $full
    $lines = Get-Content -LiteralPath $full -Encoding UTF8
    $mods = @()
    $paths = @()
    for ($i = 0; $i -lt $lines.Count; $i++) {
        $line = $lines[$i]
        $pathAttr = $null
        if ($line -match '^\s*#\[path\s*=\s*"([^"]+)"\]\s*$') { $pathAttr = $Matches[1] }
        $modMatch = [regex]::Match($line, '^\s*(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;')
        if (-not $modMatch.Success) { continue }
        if (-not $pathAttr) {
            # 向上跨过连续属性行（如 #[cfg(test)]）找紧邻的 #[path = "..."]
            for ($k = $i - 1; $k -ge 0; $k--) {
                $prev = $lines[$k]
                if ($prev -match '#\[path\s*=\s*"([^"]+)"\]') { $pathAttr = $Matches[1]; break }
                if ($prev -notmatch '^\s*#\[') { break }
            }
        }
        $name = $modMatch.Groups[1].Value
        $mods += $name
        if ($pathAttr) {
            $target = [System.IO.Path]::GetFullPath((Join-Path $dir $pathAttr))
            $paths += @{ Name = $name; Target = $target }
            $allPathDecls += @{ File = $full; Target = $target; Attr = $pathAttr }
        } else {
            $paths += @{ Name = $name; Target = $null }
        }
    }
    $decls[$full] = $paths
}

# ---------- G3：从 lib.rs / main.rs 递归展开 mod 树，src 下无孤儿 .rs ----------
$reachable = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
$queue = New-Object 'System.Collections.Generic.Queue[string]'
foreach ($entry in @((Join-Path $root 'src\lib.rs'), (Join-Path $root 'src\main.rs'))) {
    if (Test-Path -LiteralPath $entry) {
        if ($reachable.Add($entry)) { $queue.Enqueue($entry) }
    }
}
while ($queue.Count -gt 0) {
    $cur = $queue.Dequeue()
    if (-not $decls.ContainsKey($cur)) { continue }
    $dir = Split-Path -Parent $cur
    $base = [System.IO.Path]::GetFileNameWithoutExtension($cur)
    $isRoot = ($base -eq 'lib' -or $base -eq 'main' -or $base -eq 'mod')
    foreach ($d in $decls[$cur]) {
        $candidates = @()
        if ($d.Target) {
            $candidates += $d.Target
        } else {
            $parent = if ($isRoot) { $dir } else { Join-Path $dir $base }
            $candidates += Join-Path $parent ($d.Name + '.rs')
            $candidates += Join-Path (Join-Path $parent $d.Name) 'mod.rs'
        }
        foreach ($c in $candidates) {
            $c = [System.IO.Path]::GetFullPath($c)
            if (Test-Path -LiteralPath $c) {
                if ($reachable.Add($c)) { $queue.Enqueue($c) }
            }
        }
    }
}
$g3 = @()
foreach ($f in $allFiles) {
    if (-not $reachable.Contains($f.FullName)) {
        $g3 += "孤儿文件：$($f.FullName.Substring($root.Length + 1).Replace('\', '/'))"
    }
}
Report-Gate -Name 'G3-no-orphan-rs' -Problems $g3 -OkDetail "$($reachable.Count) 个文件全部可达"

# ---------- G4：每个 #[path] 目标文件存在 ----------
$g4 = @()
foreach ($d in $allPathDecls) {
    if (-not (Test-Path -LiteralPath $d.Target -PathType Leaf)) {
        $rel = $d.File.Substring($root.Length + 1).Replace('\', '/')
        $g4 += "$rel 的 #[path = `"$($d.Attr)`"] 目标不存在"
    }
}
Report-Gate -Name 'G4-path-targets-exist' -Problems $g4 -OkDetail "$($allPathDecls.Count) 处 #[path] 全部存在"

# ---------- G5：app.manifest 版本 == Cargo.toml + '.0' 且与 Cargo.lock 一致 ----------
$g5 = @()
$cargoToml = Get-Content -LiteralPath (Join-Path $root 'Cargo.toml') -Encoding UTF8 -Raw
$tomlVer = $null
if ($cargoToml -match '(?ms)^\[package\].*?^version\s*=\s*"([^"]+)"') { $tomlVer = $Matches[1] }
if (-not $tomlVer) { $g5 += 'Cargo.toml 未解析到 [package] version' }

$manifest = Get-Content -LiteralPath (Join-Path $root 'app.manifest') -Encoding UTF8 -Raw
$manifestVer = $null
if ($manifest -match 'assemblyIdentity[^>]*\bversion\s*=\s*"([^"]+)"') { $manifestVer = $Matches[1] }
if (-not $manifestVer) { $g5 += 'app.manifest 未解析到 assemblyIdentity version' }

$lock = Get-Content -LiteralPath (Join-Path $root 'Cargo.lock') -Encoding UTF8 -Raw
$lockVer = $null
if ($lock -match '(?ms)\[\[package\]\]\s*\r?\nname\s*=\s*"rust-fancyzones"\s*\r?\nversion\s*=\s*"([^"]+)"') { $lockVer = $Matches[1] }
if (-not $lockVer) { $g5 += 'Cargo.lock 未解析到 rust-fancyzones 版本' }

if ($tomlVer -and $manifestVer -and ($manifestVer -ne ($tomlVer + '.0'))) {
    $g5 += "app.manifest 版本 $manifestVer != Cargo.toml $tomlVer + .0"
}
if ($tomlVer -and $lockVer -and ($lockVer -ne $tomlVer)) {
    $g5 += "Cargo.lock 版本 $lockVer != Cargo.toml $tomlVer"
}
$verDetail = if ($tomlVer) { "Cargo.toml $tomlVer / manifest $manifestVer / lock $lockVer" } else { '未解析到版本' }
Report-Gate -Name 'G5-manifest-version' -Problems $g5 -OkDetail $verDetail

# ---------- G6：scripts/*.ps1 必须带 UTF-8 BOM（含中文的脚本无 BOM 在 Windows PowerShell 5.1 下乱码/解析失败） ----------
$g6 = @()
$scriptFiles = @(Get-ChildItem -LiteralPath (Join-Path $root 'scripts') -Filter '*.ps1' | Sort-Object Name)
foreach ($f in $scriptFiles) {
    $bytes = [System.IO.File]::ReadAllBytes($f.FullName)
    $hasBom = ($bytes.Length -ge 3 -and $bytes[0] -eq 0xEF -and $bytes[1] -eq 0xBB -and $bytes[2] -eq 0xBF)
    if (-not $hasBom) { $g6 += "scripts/$($f.Name) 缺少 UTF-8 BOM" }
}
Report-Gate -Name 'G6-scripts-utf8-bom' -Problems $g6 -OkDetail "$($scriptFiles.Count) 个 .ps1 均带 UTF-8 BOM"

# ---------- G7：README.md 里出现的「当前版本」必须等于 Cargo.toml 的 version ----------
$g7 = @()
$readmePath = Join-Path $root 'README.md'
if (-not (Test-Path -LiteralPath $readmePath)) {
    $g7 += 'README.md 缺失'
} else {
    $readmeLines = @(Get-Content -LiteralPath $readmePath -Encoding UTF8)
    $readmeHits = 0
    for ($i = 0; $i -lt $readmeLines.Count; $i++) {
        if ($readmeLines[$i] -notmatch '当前版本') { continue }
        if ($readmeLines[$i] -match '(\d+\.\d+\.\d+)') {
            $readmeHits++
            if ($tomlVer -and ($Matches[1] -ne $tomlVer)) {
                $g7 += "README.md:$($i + 1) 当前版本 $($Matches[1]) != Cargo.toml $tomlVer"
            }
        }
    }
    if ($readmeHits -eq 0) { $g7 += 'README.md 未找到「当前版本」行' }
}
Report-Gate -Name 'G7-readme-version' -Problems $g7 -OkDetail "README.md 当前版本与 Cargo.toml $tomlVer 一致"

if ($script:failed -gt 0) {
    Write-Host "门禁失败：$($script:failed) 项"
    exit 1
}
# ---------- G8：落地页静态资源与四语言词条 ----------
# 落地页无构建步骤（AGENTS 硬约束），所以「引用的资源是否存在」「四语言键集是否一致」只能靠门禁守。
$g8 = @()
$htmlFile = Join-Path $root 'index.html'
$refs = @()
if (-not (Test-Path -LiteralPath $htmlFile)) {
    $g8 += 'index.html 缺失'
} else {
    $html = Get-Content -LiteralPath $htmlFile -Raw -Encoding UTF8
    $refs = @([regex]::Matches($html, 'landing/[A-Za-z0-9_./\-]+') |
        ForEach-Object { $_.Value } | Sort-Object -Unique)
    if ($refs.Count -eq 0) { $g8 += 'index.html 未引用任何 landing/ 资源' }
    foreach ($rel in $refs) {
        $target = Join-Path $root ($rel.Replace('/', '\'))
        if (-not (Test-Path -LiteralPath $target)) { $g8 += "index.html 引用的 $rel 不存在" }
    }
}
$dictLangs = @('zh-cn', 'zh-tw', 'en', 'ja')
$dictKeys = @{}
foreach ($lang in $dictLangs) {
    $file = Join-Path $root "landing\i18n\$lang.js"
    if (-not (Test-Path -LiteralPath $file)) { $g8 += "缺失词条文件 landing/i18n/$lang.js"; continue }
    $text = Get-Content -LiteralPath $file -Raw -Encoding UTF8
    $keys = @([regex]::Matches($text, "(?m)^\s*'([A-Za-z0-9_.]+)':") | ForEach-Object { $_.Groups[1].Value })
    if ($keys.Count -eq 0) { $g8 += "landing/i18n/$lang.js 未解析出任何键（格式变动？）" }
    if (@($keys | Sort-Object -Unique).Count -ne $keys.Count) { $g8 += "landing/i18n/$lang.js 存在重复键" }
    $dictKeys[$lang] = $keys
}
$baseLang = 'zh-cn'
if ($dictKeys.ContainsKey($baseLang)) {
    $base = @($dictKeys[$baseLang])
    foreach ($lang in $dictLangs) {
        if ($lang -eq $baseLang -or -not $dictKeys.ContainsKey($lang)) { continue }
        $other = @($dictKeys[$lang])
        $missing = @($base | Where-Object { $other -notcontains $_ })
        $extra = @($other | Where-Object { $base -notcontains $_ })
        if ($missing.Count -gt 0) { $g8 += "$lang 缺少键：$($missing -join ', ')" }
        if ($extra.Count -gt 0) { $g8 += "$lang 多出键：$($extra -join ', ')" }
    }
}
$keyCount = if ($dictKeys.ContainsKey($baseLang)) { @($dictKeys[$baseLang]).Count } else { 0 }
Report-Gate -Name 'G8-landing-i18n' -Problems $g8 -OkDetail "index.html 引用 $($refs.Count) 个资源均存在；四语言键集一致（各 $keyCount 键）"

# ---------- G9 跨平台编译（本机装了非 Windows 目标时才跑）----------
# 抓的是「Windows 绿、linux/macOS 红」：Windows 专属模块漏写 #[cfg(windows)]、非 Windows 下的
# 死代码告警，只能靠真编一次别的目标发现（CI 的 Check 矩阵就是这么红的）。
$g9 = @()
$installed = @()
try { $installed = @(& rustup target list --installed 2>$null) } catch { $installed = @() }
$checked = @()
foreach ($target in @('x86_64-unknown-linux-gnu', 'x86_64-apple-darwin')) {
    if ($installed -notcontains $target) { continue }
    Push-Location $root
    $output = & cargo check --offline --locked --target $target 2>&1
    $code = $LASTEXITCODE
    Pop-Location
    $checked += $target
    if ($code -ne 0) {
        $head = @($output | Where-Object { $_ -match '^(error|warning)' } | Select-Object -First 3) -join ' / '
        $g9 += "$target 编译失败：$head"
    }
}
$g9Detail = if ($checked.Count -eq 0) { '本机未装非 Windows 目标，跳过' } else { "$($checked -join '、') 均可编译" }
Report-Gate -Name 'G9-cross-platform-check' -Problems $g9 -OkDetail $g9Detail
if (-not $Quiet) { Write-Host 'GATE ALL PASS' }
exit 0
