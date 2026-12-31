# 本机缺 Windows SDK 时的应急导入库生成器（CI 与装了 SDK 的机器都不需要）。
#
# 症状：`cargo build` 报 `LNK1181: 无法打开输入文件“kernel32.lib”` 或 `linker link.exe not found`，
# 而 VS BuildTools 里其实有 link.exe —— 缺的是 Windows 10 SDK 的 um/ucrt 导入库。
#
# 做法：用 Rust 工具链自带的 llvm-readobj 读 System32 里 DLL 的导出表，生成 .def，
# 再用 MSVC 的 lib.exe 生成导入库，最后把 MSVC 的 lib 目录与本目录一起放进 LIB。
# 本项目对 `windows` crate 用的是 raw-dylib（不需要导入库），所以只要补 Rust std 依赖的
# kernel32 / ntdll / userenv / ws2_32 / dbghelp 与少量 CRT 库即可链接。
#
# 用法：
#   .\scripts\prepare-msvc-libs.ps1            # 生成到 .tmp\msvc-lib 并打印要设置的环境变量
#   .\scripts\prepare-msvc-libs.ps1 -OutDir D:\libs
param([string]$OutDir = '')

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $OutDir) { $OutDir = Join-Path $root '.tmp\msvc-lib' }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

function Find-ReadObj {
    $sysroot = & rustc --print sysroot
    $hostLine = & rustc -vV | Where-Object { $_ -like 'host:*' }
    $hostTriple = ($hostLine -split ':\s*', 2)[1].Trim()
    $candidate = Join-Path $sysroot "lib\rustlib\$hostTriple\bin\llvm-readobj.exe"
    if (-not (Test-Path -LiteralPath $candidate)) {
        throw "找不到 llvm-readobj.exe：$candidate（rustup component add llvm-tools-preview）"
    }
    return $candidate
}

function Find-LibExe {
    $onPath = Get-Command lib.exe -ErrorAction SilentlyContinue
    if ($onPath) { return $onPath.Source }
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    $install = ''
    if (Test-Path -LiteralPath $vswhere) {
        $install = & $vswhere -latest -products * -property installationPath
    }
    $roots = @()
    if ($install) { $roots += $install }
    $roots += @(
        (Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\2022\BuildTools'),
        (Join-Path $env:ProgramFiles 'Microsoft Visual Studio\2022\BuildTools')
    )
    foreach ($r in $roots) {
        $msvc = Join-Path $r 'VC\Tools\MSVC'
        if (-not (Test-Path -LiteralPath $msvc)) { continue }
        $ver = Get-ChildItem -LiteralPath $msvc -Directory | Sort-Object Name -Descending | Select-Object -First 1
        if (-not $ver) { continue }
        $lib = Join-Path $ver.FullName 'bin\HostX64\x64\lib.exe'
        if (Test-Path -LiteralPath $lib) { return $lib }
    }
    throw '找不到 lib.exe（需要 Visual Studio Build Tools 的 C++ 工具链）'
}

$readobj = Find-ReadObj
$libexe = Find-LibExe
$msvcLib = Join-Path (Split-Path -Parent (Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $libexe)))) 'lib\x64'

# Rust std 必需：kernel32 / ntdll / userenv / ws2_32 / dbghelp；其余给 CRT 与常见 Win32 API 兜底
$targets = @(
    'kernel32', 'ntdll', 'userenv', 'ws2_32', 'dbghelp', 'ucrtbase',
    'advapi32', 'ole32', 'oleaut32', 'shell32', 'user32', 'gdi32',
    'comctl32', 'dwmapi', 'winhttp', 'bcrypt', 'crypt32', 'shlwapi',
    'uxtheme', 'comdlg32'
)

foreach ($name in $targets) {
    $dll = Join-Path 'C:\Windows\System32' "$name.dll"
    if (-not (Test-Path -LiteralPath $dll)) { Write-Warning "跳过（无 DLL）：$name"; continue }
    $lines = & $readobj --coff-exports $dll 2>$null
    $names = @($lines |
        ForEach-Object { if ($_ -match '^\s{2}Name:\s*(\S.*)$') { $matches[1].Trim() } } |
        Where-Object { $_ } | Sort-Object -Unique)
    if ($names.Count -eq 0) { Write-Warning "跳过（无导出）：$name"; continue }
    $def = Join-Path $OutDir "$name.def"
    $sb = New-Object System.Text.StringBuilder
    [void]$sb.AppendLine("LIBRARY $name.dll")
    [void]$sb.AppendLine('EXPORTS')
    foreach ($n in $names) {
        # 只有含空格的名字才加引号：给普通标识符加引号会被 lib.exe 当成名字的一部分
        if ($n -match '\s') { [void]$sb.AppendLine("`"$n`"") } else { [void]$sb.AppendLine($n) }
    }
    [System.IO.File]::WriteAllText($def, $sb.ToString(), (New-Object System.Text.ASCIIEncoding))
    & $libexe /nologo "/def:$def" /machine:x64 "/out:$(Join-Path $OutDir "$name.lib")" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "lib.exe 失败：$name" }
    Write-Host ("生成 {0}.lib（{1} 个导出）" -f $name, $names.Count)
}

# Rust 命令行里可能出现 ucrt.lib 这个名字，复制一份别名
$ucrt = Join-Path $OutDir 'ucrt.lib'
if (Test-Path -LiteralPath (Join-Path $OutDir 'ucrtbase.lib')) {
    Copy-Item -LiteralPath (Join-Path $OutDir 'ucrtbase.lib') -Destination $ucrt -Force
}

Write-Host ''
Write-Host '生成完毕。运行 cargo 前设置（当前会话有效）：'
$envFile = Join-Path $OutDir 'env.ps1'
$vcBin = Split-Path -Parent $libexe
$envBody = @"
# 由 scripts\prepare-msvc-libs.ps1 生成，供 build.ps1 等脚本自动接入（勿手工编辑）
`$env:LIB = "$msvcLib;$OutDir"
`$env:PATH = "$vcBin;`$env:PATH"
"@
[System.IO.File]::WriteAllText($envFile, $envBody, (New-Object System.Text.UTF8Encoding($false)))
Write-Host ("  . '{0}'" -f $envFile)
Write-Host ("  `$env:LIB = '{0};{1}'" -f $msvcLib, $OutDir)
Write-Host ("  `$env:PATH = '{0};' + `$env:PATH" -f $vcBin)
Write-Host ''
Write-Host '这几行只是临时绕过，长期解法仍是安装 Windows 10 SDK（或修复已有 VS 安装的 SDK 组件）。'