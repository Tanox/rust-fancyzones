# 更新签名密钥轮换预案

> 维护者：Sut（[sutchan](https://github.com/sutchan)） · 更新日期：2026-12-30 · 适用版本：2.0.120

适用版本：v2.0.47 起的更新验签链路（T-18）。本文说明签名密钥的组成、生成与配置、常规轮换步骤，以及私钥泄露时的应急处理。

## 1. 密钥体系现状

| 项 | 位置 | 说明 |
|---|---|---|
| 公钥（DER SubjectPublicKeyInfo） | `src\update\signature_key.rs` 的 `PUBLIC_KEY_DER`（294 字节，RSA-2048） | 编译进客户端，运行时用 Windows CryptoAPI 验签 |
| 私钥（PEM） | GitHub Secret `UPDATE_SIGNING_KEY`；本机加密保管 `%USERPROFILE%\.secrets\update-signing-key.dpapi`（DPAPI 当前用户加密，见 `scripts\signing-key.ps1`） | 不入库、不进日志、不进 `.tmp\`；明文只在导出瞬间落盘 |
| 签名资产 | Release 的 `SHA256SUMS.txt.sig`（base64 单行，344 字符） | 签名对象为 GitHub Release 的 `SHA256SUMS.txt` 正文，覆盖全部归档资产 |
| 发布侧 | `.github\workflows\build.yml` 的 `Sign checksums` 步骤；`scripts\sign-release.ps1`（含本机补传的 standalone 时重签） | 缺少 Secret 时 CI 直接失败，拒绝发布未签名更新 |

客户端行为：`src\update\mod.rs` 的 `verify_and_extract` 先下载 `SHA256SUMS.txt` 与其 `.sig`，验签通过后才用清单校验更新包；缺少 `.sig`、签名不符、签名长度不是 256 字节均中止更新（fail-closed）。仅调试构建在设置 `RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 时可跳过验签并只对回环地址放行 HTTP；发布构建恒强制验签。**当前只内嵌一把公钥，不支持多公钥或双签。**

## 2. 生成新密钥对

以下命令在仓库根目录执行，临时文件放 `.tmp\signing\`，用完删除：

```powershell
mkdir .tmp\signing -Force
openssl genrsa -out .tmp\signing\update-signing-key.pem 2048
openssl rsa -in .tmp\signing\update-signing-key.pem -pubout -outform DER -out .tmp\signing\update-public-key.der
```

公钥转成 Rust 字节数组填入 `src\update\signature_key.rs`（首两字节应为 `0x30, 0x82`，RSA-2048 SPKI 共 294 字节）。注意 OpenSSL `dgst -sign` 的 RSA 签名字节序与 CryptoAPI 相反，客户端 `verify_signature` 已做 `sig.reverse()`，无需在密钥侧处理。

同时刷新区内固定测试向量（两处都依赖私钥）：

- `src\update\signature.rs` 的 `SIG_B64`：对内容 `SHA256SUMS test vector\n` 签名后 `base64 -w0`，用 `concat!` 分行写入。
- `src\update\drill_fixtures.rs` 的 `GOOD_SIG_B64`：对 `SUMS` 常量正文（末尾含 `\n`）签名后 `base64 -w0`。

生成测试签名：

```powershell
[IO.File]::WriteAllText(".tmp\signing\msg.txt", "SHA256SUMS test vector`n", (New-Object Text.UTF8Encoding($false)))
openssl dgst -sha256 -sign .tmp\signing\update-signing-key.pem -out .tmp\signing\msg.sig .tmp\signing\msg.txt
[Convert]::ToBase64String([IO.File]::ReadAllBytes(".tmp\signing\msg.sig"))
```

换钥后必须 `cargo test --offline --locked` 通过（`verifies_real_rsa_signature_and_rejects_tampering` 与 `drill_tests::prepare_verifies_signature_before_checksum` 会验证新向量），然后删除 `.tmp\signing\`。

## 3. 配置 GitHub Secret

1. 仓库 Settings → Secrets and variables → Actions → New repository secret。
2. 名称为 `UPDATE_SIGNING_KEY`，值为 PEM 全文（含 `-----BEGIN ...-----` 与 `-----END ...-----`）。取值方式二选一：
   - 本机有加密保管文件时：`.\scripts\signing-key.ps1 -ToClipboard`，在 Secret 输入框直接粘贴（明文只进剪贴板，不落盘、不进日志）；
   - 手上只有明文 PEM 时：`Get-Content -Raw <pem路径> | Set-Clipboard`。
3. 用公钥核对 Secret 与内嵌公钥配对：`openssl rsa -in key.pem -pubout -outform DER` 的输出应与 `PUBLIC_KEY_DER` 字节一致。

CI 不校验 Secret 与内嵌公钥是否匹配（匹配错误只会在客户端验签时暴露），所以第 3 步不可省略。

### 3.1 本机私钥的加密保管

私钥不放在仓库内、不放在 `.tmp\`（`.tmp\` 会话结束即清）。保管文件默认 `%USERPROFILE%\.secrets\update-signing-key.dpapi`，用 Windows DPAPI（当前用户作用域）加密，只有当前 Windows 账户能解密；文件 ACL 收紧为当前用户与 `SYSTEM`。

```powershell
# 存入（明文 PEM → 加密保管文件；成功后立即删除明文副本）
.\scripts\signing-key.ps1 -Save .tmp\signing\update-signing-key.pem

# 复制明文到剪贴板（配置 GitHub Secret 用）
.\scripts\signing-key.ps1 -ToClipboard

# 导出明文 PEM 给 sign-release.ps1 用（用后即删）
.\scripts\signing-key.ps1 -Export .tmp\signing\update-signing-key.pem
.\scripts\sign-release.ps1 -Version X.Y.Z -SigningKey .tmp\signing\update-signing-key.pem

# 查看保管文件路径与是否存在
.\scripts\signing-key.ps1 -ShowStore
```

`scripts\signing-key.ps1` 必须带 UTF-8 BOM（与其它 `scripts\*.ps1` 同要求）。

## 4. 常规轮换步骤（无泄露，平滑切换）

旧客户端只信任内嵌的旧公钥，因此新私钥签名的版本无法被旧客户端接受。轮换按以下顺序进行：

1. 按第 2 节生成新密钥对并妥善备份新私钥；此时 GitHub Secret 仍保持旧私钥。
2. 修改 `src\update\signature_key.rs` 为新公钥并刷新两处固定向量，升版并提交推送；**本版本的 Release 仍由旧私钥签名**（CI 使用旧 Secret）。
3. 该版本发布后，新安装或已升级的客户端内嵌新公钥；但本次 Release 的校验文件是旧私钥签的，因此**不能**在此时立刻停用旧密钥——需保留旧 Secret，直到确认目标用户群已升级到含新公钥的版本。
4. 将 GitHub Secret `UPDATE_SIGNING_KEY` 替换为新私钥，发布下一个版本；此后只有内嵌新公钥的客户端能验签通过。
5. 尚未升级的旧客户端会验签失败并中止更新（fail-closed，不破坏现有安装，但无法自动更新），需在更新说明中提示手动下载一次，或保留旧密钥签名通道一段时间（例如新旧客户端分别对应两个维护分支）。

因为当前不支持多公钥或双签，每次轮换都要预留「新旧版本并存的过渡期」，并把过渡期写入发布说明。若后续需要免过渡的双密钥支持，需先扩展 `signature.rs` 的密钥列表与验签循环。

## 5. 应急处理（私钥泄露或疑似泄露）

1. 立即在 GitHub 删除/替换 `UPDATE_SIGNING_KEY`，并移除本机任何私钥副本；停止用泄露密钥签名新 Release。
2. 用新密钥对发布新版本（含新公钥）。注意：已安装的旧客户端信任的是泄露公钥，无法通过自动更新安全地切换到新密钥，因此应急版本必须通过手动下载渠道分发，并在下载页说明原因。
3. 评估泄露窗口内已发布的 Release 资产是否被篡改；对历史版本可用旧公钥人工复核已有 `.sig`，但一旦私钥泄露就不再可信，应以 GitHub 资产自身哈希与人工核验为准。
4. 记录事件时间线、受影响版本与用户指引；若旧密钥曾被公开（聊天、日志、提交），按第 2 节整体换新并刷新固定测试向量。

## 6. 存储与访问控制清单

- 私钥只放密码管理器或离线备份，绝不入库、不进日志、不贴聊天、不放 `dist\`。
- 本机保管用 `%USERPROFILE%\.secrets\update-signing-key.dpapi`（DPAPI 当前用户加密），不放 `.tmp\`；明文只在导出给 `sign-release.ps1` 或粘贴 GitHub Secret 时短暂出现，导出文件用后立即删除。
- GitHub Secret 仅仓库管理员可见；workflow 中只经环境变量注入（`env: UPDATE_SIGNING_KEY: ${{ secrets.UPDATE_SIGNING_KEY }}`），不写入命令行参数。
- 轮换或人员变动后复核 GitHub 仓库访问权限与 Secret 配置。

## 7. 轮换检查清单

- [ ] 新密钥对已生成并备份，旧私钥仍可用（过渡期）
- [ ] `PUBLIC_KEY_DER` 更新，`SIG_B64` 与 `GOOD_SIG_B64` 已刷新
- [ ] `cargo fmt --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全绿
- [ ] 过渡版本的 Release 由旧私钥签名（CI `Sign checksums` 成功）
- [ ] 确认目标用户已升级后再替换 Secret，并发布新密钥签名的版本
- [ ] 使用 `scripts\sign-release.ps1` 补传 standalone 后重新签名，并核对 Release 上 `.sig` 与 `SHA256SUMS.txt` 已更新
- [ ] 临时密钥副本与 `.tmp\signing\` 已清理，私钥已存入加密保管文件（`scripts\signing-key.ps1 -Save`）
