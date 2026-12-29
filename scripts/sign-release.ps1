# 重算并签名 GitHub Release 的 SHA256SUMS.txt（含本机后补的 -standalone.zip）。
# 用法：scripts\sign-release.ps1 -Version <x.y.z> [-SigningKey <pem路径>]
# Token 只经环境变量 GITHUB_TOKEN 传入；私钥也可经 UPDATE_SIGNING_KEY 传入（PEM 文本），不入库、用后即删。
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [string]$SigningKey = '',
    [string]$Owner = 'sutchan',
    [string]$Repo = 'rust-fancyzones'
)

$ErrorActionPreference = 'Stop'
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "版本号格式非法：$Version" }
$Token = $env:GITHUB_TOKEN
if (-not $Token) { throw '请通过环境变量 GITHUB_TOKEN 提供 GitHub Token' }
if (-not $SigningKey -and -not $env:UPDATE_SIGNING_KEY) { throw '请提供签名私钥：-SigningKey 或环境变量 UPDATE_SIGNING_KEY' }
if (-not (Get-Command openssl -ErrorAction SilentlyContinue)) { throw '需要 openssl 命令行生成 RSA 签名' }

if ($env:HTTPS_PROXY) {
    [System.Net.WebRequest]::DefaultWebProxy = New-Object System.Net.WebProxy($env:HTTPS_PROXY)
}
$headers = @{
    'Authorization' = "Bearer $Token"
    'Accept'        = 'application/vnd.github+json'
    'User-Agent'    = 'fancyzones-release-signer'
}
$api = "https://api.github.com/repos/$Owner/$Repo"
$root = Split-Path -Parent $PSScriptRoot
$stage = Join-Path $root ".tmp\sign-release-$Version"
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null

try {
    $release = Invoke-RestMethod -Uri "$api/releases/tags/v$Version" -Headers $headers
    $releaseId = $release.id
    Write-Host "Release v$Version（id=$releaseId）"

    # 1. 下载所有归档资产，重算覆盖 standalone 的完整校验清单
    $sums = New-Object System.Collections.Generic.List[string]
    foreach ($asset in ($release.assets | Sort-Object name)) {
        if ($asset.name -notmatch '\.(zip|tar\.gz)$') { continue }
        $dest = Join-Path $stage $asset.name
        Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $dest -Headers @{ 'User-Agent' = 'fancyzones-release-signer' }
        $hash = (Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash.ToLowerInvariant()
        $sums.Add("$hash  $($asset.name)")
        Write-Host "  $hash  $($asset.name)"
    }
    if ($sums.Count -eq 0) { throw 'Release 中未找到任何 zip/tar.gz 归档' }

    $sumsPath = Join-Path $stage 'SHA256SUMS.txt'
    [System.IO.File]::WriteAllText($sumsPath, (($sums -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding($false)))

    # 2. 用 RSA 私钥生成 SHA256SUMS.txt 的分离签名（base64 单行）
    $keyPath = Join-Path $stage 'signing-key.pem'
    $pem = if ($SigningKey) { Get-Content -LiteralPath $SigningKey -Raw } else { $env:UPDATE_SIGNING_KEY }
    [System.IO.File]::WriteAllText($keyPath, $pem.Trim() + "`n", (New-Object System.Text.UTF8Encoding($false)))
    # 临时私钥只放行当前用户与 SYSTEM，避免同机其它用户读取
    $acl = Get-Acl -LiteralPath $keyPath
    $acl.SetAccessRuleProtection($true, $false)
    @($acl.Access) | ForEach-Object { $acl.RemoveAccessRule($_) | Out-Null }
    $me = "$env:USERDOMAIN\$env:USERNAME"
    $acl.AddAccessRule((New-Object System.Security.AccessControl.FileSystemAccessRule($me, 'FullControl', 'Allow')))
    $acl.AddAccessRule((New-Object System.Security.AccessControl.FileSystemAccessRule('NT AUTHORITY\SYSTEM', 'FullControl', 'Allow')))
    Set-Acl -LiteralPath $keyPath -AclObject $acl
    $sigPath = Join-Path $stage 'SHA256SUMS.txt.sig'
    & openssl dgst -sha256 -sign $keyPath -out $sigPath $sumsPath
    if ($LASTEXITCODE -ne 0) { throw 'openssl 签名失败' }
    $b64 = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes($sigPath))
    [System.IO.File]::WriteAllText($sigPath, $b64, (New-Object System.Text.UTF8Encoding($false)))
    Remove-Item -LiteralPath $keyPath -Force

    # 3. 删除旧的校验与签名资产，再上传新资产（uploads.github.com 而非 api.github.com）
    foreach ($asset in $release.assets) {
        if ($asset.name -in @('SHA256SUMS.txt', 'SHA256SUMS.txt.sig')) {
            Invoke-RestMethod -Uri "$api/releases/assets/$($asset.id)" -Headers $headers -Method Delete
        }
    }
    foreach ($name in @('SHA256SUMS.txt', 'SHA256SUMS.txt.sig')) {
        $upload = "https://uploads.github.com/repos/$Owner/$Repo/releases/$releaseId/assets?name=$name"
        $upHeaders = $headers.Clone()
        $upHeaders['Content-Type'] = 'text/plain'
        Invoke-RestMethod -Uri $upload -Headers $upHeaders -Method Post -InFile (Join-Path $stage $name) | Out-Null
        Write-Host "已上传 $name"
    }
}
finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
}
