# 发布流程

> 维护者：Sut（[sutchan](https://github.com/sutchan)） · 更新日期：2027-01-01 · 适用版本：2.0.133

适用对象：维护本仓库 Release 的发布者。签名密钥的生成、轮换与泄露应急见 `docs\SIGNING-KEY-ROTATION.md`；设置项与更新链路细节见 `docs\architecture.md` 与 `docs\settings-reference.md`。

## 1. 版本升级与文档同步

1. 修改代码并确保全部本地门禁通过（见第 2 节）。
2. 同步版本号三处：`Cargo.toml` 的 `version`、`Cargo.lock` 中 `rust-fancyzones` 的 `version`、`app.manifest` 的 `assemblyIdentity version`（`x.y.z.0`）。
3. 在 `CHANGELOG.md` 顶部新增 `## [x.y.z] - YYYY-MM-DD` 小节；更新 `docs/STATE.md`（上轮停在哪、里程碑摘要、当前状态、基线数字）与 `docs/TASKS.md`。
4. 提交（遵循 `docs/STATE.md` 的 git 约定；纯文档改动同样按仓库惯例 bump patch 版本）。

## 2. 本地门禁（提交前必跑；**发布构建不在本地做**）

> 构建权威来源只有一个：GitHub Actions（`.github\workflows\build.yml`）。本地不产出任何发布资产——`build.ps1` 只是开发期编译 + 冒烟工具，它打的包固定叫 `dist\rust-fancyzones-v<版本>-windows-x64-local.zip`，故意与发布用的 `-standalone.zip` 区分，避免被误传上 Release。

```powershell
cargo fmt --all -- --check
cargo clippy --offline --locked --all-targets -- -D warnings
cargo test --offline --locked
.\build.ps1 -NoZip -NoRestart
.\scripts\smoke-p2.ps1
.\scripts\probe-t33.ps1
.\scripts\probe-t39.ps1
pwsh -File .\scripts\check-repo-gates.ps1   # G1–G8（G8 = 落地页资源与四语言键集）
```

- `build.ps1` 只组装本地运行目录 `app\`（单一 `rust-fancyzones.exe` + `LICENSE` + `THIRD-PARTY-NOTICES.md`，并清理其它残留）并可选打本地自测包；**它不是发版工具**。正式归档由 CI 调 `scripts\package.ps1 -Standalone` / `scripts\package.sh` 产出（顶层固定 `rust-fancyzones/`）。
- 本机缺 Windows 10 SDK 导入库时（报 `LNK1181: 无法打开输入文件“kernel32.lib”`），先跑 `.\scripts\prepare-msvc-libs.ps1` 生成应急库到 `.tmp\msvc-lib\`，`build.ps1` 会自动接入。
- 源码单文件不得超过 200 行；`src\` 下不得散落临时文件，临时产物统一放 `.tmp\` 并在发布前清理（私钥不落 `.tmp\`，改存 `%USERPROFILE%\.secrets\update-signing-key.dpapi`，见第 3 节）。

## 3. 发布前置：配置签名 Secret

- 仓库 Settings → Secrets and variables → Actions → 新建 `UPDATE_SIGNING_KEY`，值为 PEM 格式 RSA-2048 私钥全文（与 `src\update\signature_key.rs` 内嵌公钥配对，核对方法见 `docs\SIGNING-KEY-ROTATION.md` 第 3 节）。
- 取值方式：`.\scripts\signing-key.ps1 -ToClipboard` 把本机加密保管的私钥复制到剪贴板后粘贴（保管文件为 `%USERPROFILE%\.secrets\update-signing-key.dpapi`，DPAPI 当前用户加密，明文不落盘）。
- 缺少或错误配置时，CI 的 `Sign checksums` 步骤会失败，Release 不会产出未签名资产。

## 4. 打标签与触发 CI

1. 先确认 HEAD 的版本号一致：`Cargo.toml` / `Cargo.lock` / `app.manifest` 与拟打标签 `vX.Y.Z` 对应。
2. 显式指向提交打附注标签，避免并行提交导致标签落错：

```powershell
git tag -a vX.Y.Z <commit> -m "vX.Y.Z"
git rev-parse vX.Y.Z^{commit}
git push origin main
git push origin vX.Y.Z
```

3. `.github\workflows\build.yml` 在推送 `v*` 标签时运行（**唯一的发布构建链路**）：
   - `version`：校验 `Cargo.toml`、`Cargo.lock` 与标签版本一致；
   - `check`：`windows-latest` / `ubuntu-latest` 上的 fmt、clippy `-D warnings`、test、debug build，Windows 侧另跑 G1–G8 仓库门禁、测试对账、两个探针与 exe 资源校验；
   - `build`（`needs: [version, check]`）：门禁通过后才跑 Windows x64/arm64 与 Linux x64/arm64 四条 release 构建，先自检 release 二进制的 `--version`（Windows 经 `Start-Process` 重定向读取，Linux 直接执行；跨架构目标跳过），再调 `scripts\package.ps1 -Standalone` / `package.sh` 打包并断言 Windows 归档恰含 3 个文件，最后上传 Artifacts；
   - `audit`：RustSec 依赖审计，**失败会阻塞发布**（`release` 的 needs 含本作业）；
   - `release`：依赖 `version`、`check`、`build`、`audit`，先用 `Check expected assets` 核对 6 个预期资产（Windows/Linux 缺失即失败，macOS 缺失只告警），生成 `SHA256SUMS.txt` 后用 `Verify checksum coverage` 断言清单条目数与归档数一致且每个归档都有条目，再用 `UPDATE_SIGNING_KEY` 签出 `SHA256SUMS.txt.sig`，发布 GitHub Release。
   - macOS 作业（`check-macos` / `build-macos`）为 `continue-on-error`，不阻塞发布。`build-macos` 若晚于 `release` 完成，由 `Attach macOS assets` 作业追加资产：`needs: [version, build-macos, release]`、`if: needs.build-macos.result == 'success'`，步骤为拉回已发布资产与新 zip 合并、重算覆盖全量资产的 `SHA256SUMS.txt`（同样校验覆盖数一致）、用同一私钥重签、`gh release upload --clobber`；macOS 作业排队被取消时该作业自动跳过，发布仍只含 Windows/Linux。
   - 注意 `scripts\package.sh` 里引用变量必须写 `${var}`：`$var` 紧跟中文或全角字符时，CI 的 bash 在 `set -u` + C locale 下会把 UTF-8 首字节并进变量名，报 `unbound variable`（v2.0.79 的 macOS 打包就是这样失败的）。
   - **macOS 长期缺产时的口径**：截至 v2.0.79，所有历史 Release 的 macOS 资产数都是 0，属长期缺口（见 `docs\TASKS.md` 受阻项 T-52）。原因是 GitHub hosted macOS runner 供给不稳定——同一账号可能某天早上能拿到、半小时后就连续排队 30 分钟以上拿不到并 `cancelled`（`runner_name` 恒为空），仓库是 public 不涉额度，不能用改代码解决。**此时照常发布 Windows/Linux 即可**，不要为 macOS 阻塞版本；`Release` 作业的 `Check expected assets` 对 macOS 缺失只告警，`Attach macOS assets` 会在日后任一成功的 macOS 构建后自动把两个 zip 与重签的 `SHA256SUMS.txt` 补进该 Release。想主动重试只能网页 Actions → Re-run failed jobs（本机 PAT 无 `actions:write`，`rerun-failed-jobs` 返回 403）或 push 提交触发。若长期拿不到，可选付费 macOS 大机型（`macos-15-large` 等）或自托管 Mac runner。
   - **判读提示**：`release` 作业带 `if: startsWith(github.ref, 'refs/tags/v')`，因此在 push 到 `main` 的运行中它显示 `skipped` 属正常语义，**不是失败**；只有 tag 运行里 `release` 因 `needs`（`version` / `check` / `build` / `audit`）中某项失败而被跳过时，才说明发布被阻塞。

4. 失败标签不要复用：修复后删除远端失败 tag 与本地 tag，重新打在新提交上再推。

## 5. 应急：手工补传 / 重打 Windows 独立版

正常情况下 **CI 已经把 Windows 归档打成更新器认的 `-standalone.zip`**（`scripts\package.ps1 -Standalone`，内容与 `app\` 一致），本节只在 CI 归档损坏、缺失或需要人工重打时使用。

v2.0.75 起三种打包（`build.ps1` 的本地自测包、`scripts\package.ps1`、`scripts\package.sh`）的归档顶层都嵌套一层目录（自 v2.0.81 起固定为 `rust-fancyzones/`；v2.0.75–v2.0.80 曾为与压缩包同名的 `rust-fancyzones-v<版本>-<os>-<arch>/`，更早为 `FancyZonesTray-v<版本>-<os>-<arch>/`），更新器 `src\update\archive_layout.rs` 兼容平铺与嵌套两种结构。`scripts\smoke-p2.ps1` 断言 `app\` 恰好 3 个文件（`rust-fancyzones.exe` + `LICENSE` + `THIRD-PARTY-NOTICES.md`，无子目录）；`scripts\package.ps1` 打包前校验中转目录恰为这 3 个白名单文件（并用系统 `tar.exe -a -cf` 从父目录写 zip，v2.0.76 起），CI 的 `Verify Windows archive contains only 3 files` 步骤断言除顶层目录 `rust-fancyzones/` 外无其它目录且去前缀后恰好 3 个文件（目录条目可选）；

1. 在干净提交上构建：`.\build.ps1` 只产本地自测包 `dist\rust-fancyzones-vX.Y.Z-windows-x64-local.zip`（**不能上传**，名字与发布资产不同）；需要一份正式形态的 `-standalone.zip` 时用 `.\scripts\package.ps1 -Target x86_64-pc-windows-msvc -Version X.Y.Z -Standalone` 单独产出（归档顶层目录 `rust-fancyzones/` 内含 3 个文件，脚本产物在 `dist\`）。
2. 上传 standalone 到对应 Release（可用 GitHub web 或 REST API：`POST https://uploads.github.com/repos/sutchan/rust-fancyzones/releases/<id>/assets?name=<文件名>`；同名替换需先 `DELETE /releases/assets/<id>`）。
3. 重算并重签校验清单（需要 `GITHUB_TOKEN` 环境变量、`openssl` 与私钥 `-SigningKey` 或 `UPDATE_SIGNING_KEY` 环境变量）：

```powershell
$env:GITHUB_TOKEN = '<token>'
# 从本机加密保管文件导出明文私钥（用后即删）
.\scripts\signing-key.ps1 -Export .tmp\signing\update-signing-key.pem
.\scripts\sign-release.ps1 -Version X.Y.Z -SigningKey .tmp\signing\update-signing-key.pem
```

脚本会下载 Release 全部归档资产、重算 `SHA256SUMS.txt`（覆盖 standalone）、用私钥生成 `SHA256SUMS.txt.sig` 并上传替换，临时文件在 `.tmp\sign-release-X.Y.Z\`（用后清理）。

## 6. 发布后验证与回滚

- 核对 Release 资产齐全：Windows/Linux 归档（Windows 为 `rust-fancyzones-vX.Y.Z-windows-x64-standalone.zip` 与 `...-windows-arm64-standalone.zip`）、macOS 归档、`SHA256SUMS.txt`、`SHA256SUMS.txt.sig`。
- 本机用 `SHA256SUMS.txt` 校验下载的归档；用 `scripts\smoke-p2.ps1` 验证新 `app\` 的 CLI、配置隔离与运行目录 3 文件白名单；必要时用隔离配置指向本地镜像验证 `--check-update` / `--update` 的验签链路。
- 已发布版本若发现严重问题：不要覆盖已有 tag 资产后静默重发；应发布新的 patch 版本并在 `CHANGELOG.md` 说明。若仅 standalone 补传/重签出错，重新执行第 5 节流程覆盖 `SHA256SUMS.txt` 与 `.sig` 即可，旧客户端下次检查更新会按新清单校验。
- 私钥泄露或疑似泄露按 `docs\SIGNING-KEY-ROTATION.md` 第 5 节应急处理。
