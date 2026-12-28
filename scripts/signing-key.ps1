# 本机更新签名私钥的加密保管与导出工具。
#
# 用法：
#   scripts\signing-key.ps1 -Save <pem路径>        把明文 PEM 用 DPAPI 加密存入本机保管文件
#   scripts\signing-key.ps1 -Export <输出路径>     解密导出明文 PEM（供 scripts\sign-release.ps1 -SigningKey 使用）
#   scripts\signing-key.ps1 -ToClipboard            解密后复制到剪贴板（配置 GitHub Secret 时粘贴）
#   scripts\signing-key.ps1 -ShowStore              显示保管文件路径与是否存在
#
# 保管文件默认 %USERPROFILE%\.secrets\update-signing-key.dpapi，用 Windows DPAPI
# （当前用户作用域）加密：文件即使被拷走，其它 Windows 账户也无法解密。
# 明文私钥只在导出瞬间落盘，导出文件用后即删（scripts\sign-release.ps1 会自行清理临时目录）。
param(
    [string]$Save = '',
    [string]$Export = '',
    [string]$Store = '',
    [switch]$ToClipboard,
    [switch]$ShowStore
)

$ErrorActionPreference = 'Stop'

if (-not $Store) {
    $Store = Join-Path $env:USERPROFILE '.secrets\update-signing-key.dpapi'
}

function Get-PlainPem {
    # 从保管文件解密出明文 PEM 文本
    if (-not (Test-Path -LiteralPath $Store -PathType Leaf)) {
        throw "找不到保管文件：$Store（先用 -Save <pem路径> 存入）"
    }
    $enc = (Get-Content -LiteralPath $Store -Raw -Encoding UTF8).Trim()
    if (-not $enc) { throw "保管文件为空：$Store" }
    $sec = ConvertTo-SecureString -String $enc
    $ptr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($sec)
    try {
        return [Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr)
    } finally {
        [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr)
    }
}

if ($ShowStore) {
    $exists = Test-Path -LiteralPath $Store -PathType Leaf
    Write-Output ("保管文件：{0}（{1}）" -f $Store, $(if ($exists) { '已存在' } else { '不存在' }))
    exit 0
}

if ($Save) {
    if (-not (Test-Path -LiteralPath $Save -PathType Leaf)) { throw "找不到待保存的私钥：$Save" }
    $plain = (Get-Content -LiteralPath $Save -Raw -Encoding UTF8).Trim()
    if ($plain -notmatch '-----BEGIN .*PRIVATE KEY-----') {
        throw '输入不是 PEM 私钥（缺少 BEGIN 头）'
    }
    $dir = Split-Path -Parent $Store
    if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
    $sec = ConvertTo-SecureString -String $plain -AsPlainText -Force
    $enc = ConvertFrom-SecureString -SecureString $sec
    [System.IO.File]::WriteAllText($Store, $enc, (New-Object System.Text.UTF8Encoding($false)))
    # 收紧 ACL：仅当前用户与 SYSTEM
    $me = [System.Security.Principal.WindowsIdentity]::GetCurrent().Name
    $acl = Get-Acl -LiteralPath $Store
    $acl.SetAccessRuleProtection($true, $false)
    @($acl.Access) | ForEach-Object { $acl.RemoveAccessRule($_) | Out-Null }
    $acl.AddAccessRule((New-Object System.Security.AccessControl.FileSystemAccessRule($me, 'FullControl', 'Allow')))
    $acl.AddAccessRule((New-Object System.Security.AccessControl.FileSystemAccessRule('NT AUTHORITY\SYSTEM', 'FullControl', 'Allow')))
    Set-Acl -LiteralPath $Store -AclObject $acl
    Write-Output ("已加密保存到：{0}" -f $Store)
    Write-Output '明文副本请立即删除（该 PEM 已不再需要留在 .tmp\）'
    exit 0
}

if ($Export) {
    $plain = Get-PlainPem
    $dir = Split-Path -Parent $Export
    if ($dir -and -not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
    [System.IO.File]::WriteAllText($Export, $plain.Trim() + "`n", (New-Object System.Text.UTF8Encoding($false)))
    Write-Output ("已导出明文私钥：{0}（用后即删）" -f $Export)
    exit 0
}

if ($ToClipboard) {
    Set-Clipboard -Value (Get-PlainPem)
    Write-Output '明文私钥已复制到剪贴板（可直接粘贴到 GitHub Secret 输入框）'
    exit 0
}

Write-Output '未指定操作。可用 -Save / -Export / -ToClipboard / -ShowStore，详见脚本头部注释。'
