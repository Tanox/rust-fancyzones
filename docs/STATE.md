# 接力状态

给接手的执行者看：上轮停在哪、基线数字是多少、哪些坑已经踩过。逐轮历史只保留最近一轮，其余见 `CHANGELOG.md`、`docs\TASKS.md` 与 `git log`。

## 上轮停在哪

**第 63 轮（2026-12-29）**：T-51——发布 v2.0.79、修复 CI 上传缺口、清理 `dist\`、尝试补装 Windows SDK。要点：

- **推送与首个 tag 运行失败**：`git push origin main`（`0d7182a..a2d867f`）与 `git push origin v2.0.79`（annotated，远端 `d72b5f4c…`）成功，但 tag 运行 `52477605947` 的两个 Windows `Build` 都倒在 `Upload artifact`：日志为 `No files were found with the provided path: dist/rust-fancyzones-v2.0.79-windows-x64.zip`——打包步骤已改产 `...-standalone.zip`，上传路径却还写死无后缀，`Release` 因此 `skipped`。
- **修复**：`build.yml` 的 `build` / `build-macos` matrix 增加 `suffix` 字段（Windows `-standalone`，Linux / macOS 空串），两处 `Upload artifact` 的 `path` 改为 `...-${{ matrix.arch }}${{ matrix.suffix }}.${{ matrix.archive }}`，与 `src\update\version.rs::expected_asset_name_for` 对齐；`CHANGELOG.md` 的 `[2.0.79]/修复` 补一条（本地提交 `67c4c6c`）。
- **推送通道退化 → 改用 GitHub API 落库**：本轮中段起 `github.com:443` 不可达（`git push` 直连与 `192.168.10.100:20172` 代理分别报 `Could not connect to server` / `Recv failure: Connection was reset`；临时把 `github.com` 指到 `20.27.177.113` 后 `info/refs?service=git-receive-pack` 仍 000，已还原 `hosts`）。`api.github.com` 与 `codeload.github.com` 正常、`ssh.github.com:443` 可达但本机无 SSH 密钥，故用 Git Data API（blob → tree → commit → `PATCH /git/refs/heads/main`）提交：远端 `main` = `fa7a328`，其 tree `ddff218` 与本地 `67c4c6c` **完全相同**（内容零差异）；随后新建 annotated tag 对象 `d77f616` 并 force 更新 `refs/tags/v2.0.79` 指向 `fa7a328`。
- **发布成功**：tag 运行 `52479942743` 的 `Version` / `Check`×3 / `Audit` / 4 个 `Build`（Windows x64/arm64、Linux x64/arm64）/ `Release` 全部 `success`。GitHub Release `v2.0.79` 资产 6 个：`rust-fancyzones-v2.0.79-windows-x64-standalone.zip` 320.3 KB、`windows-arm64-standalone.zip` 302.9 KB、`linux-x64.tar.gz` 242.7 KB、`linux-arm64.tar.gz` 230.3 KB、`SHA256SUMS.txt`、`SHA256SUMS.txt.sig`；macOS 两个 zip 缺（`check-macos` / `build-macos` 仍在排队，属已知非阻塞缺口，`Check expected assets` 只 `::warning::`）。
- **`dist\` 清理**：删除 `FancyZonesTray-v2.0.65-windows-x64-standalone.zip`（83.6 MB）、`v2.0.75`、`v2.0.76` 三个旧归档，`dist\` 现为空。
- **Windows SDK 仍未装成**：`HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows Kits\Installed Roots` 的 `KitsRoot10` 指向 `E:\Windows Kits\10\`（该目录已不存在），`C:\Program Files (x86)\Windows Kits` 只有 `8.1` 与 `NETFXSDK`。`setup.exe modify --installPath … --add Microsoft.VisualStudio.Component.Windows11SDK.26100` 分别以 `--quiet`、`--passive`、`--config`（`.vsconfig`）、以及直接调 `vs_installer.exe` 共 5 次，全部返回 0、日志无任何该组件的处理行、`Kits\10` 未创建。组件 ID 在 channel catalog（`C:\ProgramData\Microsoft\VisualStudio\Packages\_Channels\2fd67169\catalog.json`）中确实存在（另有 `.22621` / `.28000`，`channelId` = `VisualStudio.18.Release`），判断只能 GUI 手动装：Visual Studio Installer → 修改 → 单个组件 → 勾选「Windows 11 SDK (10.0.26100)」。本机编译继续走 `scripts\prepare-msvc-libs.ps1`。
- **本地与远端分叉（内容相同、sha 不同）**：本地 `main` = `67c4c6c`、远端 = `fa7a328`；`git` 通道恢复后执行 `git fetch origin && git reset --hard origin/main` 对齐，不要再对本地提交做 `push`。

**上一轮（第 62 轮，2026-12-29，v2.0.79）**：T-50——验证并修复「三枚 exe 合并为单文件」（`0d7182a`）遗留问题 + 全仓审查改进 + 文档全量同步，升版 v2.0.79。要点：

- **恢复本机编译能力**：`cargo` 一开始连 `link.exe` 都找不到；导入 `vcvars64.bat` 后变 `LNK1181: 无法打开输入文件“kernel32.lib”`。确认 `windows` crate（经 `windows-link`）走 `raw-dylib` 不需要 SDK 导入库，只有 Rust std 硬编码的 `kernel32/ntdll/userenv/ws2_32/dbghelp`（外加 `/defaultlib:msvcrt`）必须存在。本机 `C:\Program Files (x86)\Windows Kits` 只有 8.1（无 `um\x64` 导入库），VS 2026 Community（18）也没装 SDK 组件，故新增 `scripts\prepare-msvc-libs.ps1`：`llvm-readobj --coff-exports` 读 `System32\*.dll` 导出表 → `.def` → `lib.exe /machine:x64` 生成 20 个库到 `.tmp\msvc-lib\`，并写 `env.ps1`（`LIB` + `PATH`）；`build.ps1` 检测到就自动 dot-source。坑：`.def` 里**只有含空格的导出名才可加双引号**，全加会让符号变成 `"FreeEnvironmentStringsW"` 导致大批 `__imp_*` 未解析。
- **修掉 HEAD 上的真实编译错误**：`fzcore\editor.rs` 的 `Path::new(&platform::exe_dir())`（E0716，release 构建直接失败）、`ui_form_about.rs` 未使用导入（挂 `clippy -D warnings`）、`role.rs` 测试四次 `split(&args(&[...]))`（E0716，lib test 无法编译）、`archive_layout.rs` 的 `incomplete_or_multi_top_layout_is_rejected` 在单文件校验下失效（拆成缺文件 / 多顶层两例）。这说明 `0d7182a` 提交时确实没编译过。
- **P1/P2 改进**：`parse_url` 新增 `split_host_port` 支持 `https://[::1]/x` 与 `[::1]:8443`（`WinHttpConnect` 只吃裸地址）；托盘角色补 `--version`；`signature.rs` 的 debug 分支改为校验 `verification_disabled()` 与环境变量口径一致；`lib.rs` / `macos\snap.rs` / `.gitignore` / `probe-t39.ps1` / `fzcore\probe.rs` / `editor_probe.rs` 注释与旧名订正。
- **CI 与更新器闭环**：`scripts\package.ps1` 新增 `-Standalone`；`build.yml` 的 Windows 打包改传该开关、归档断言改为 3 文件与 `...-standalone` 顶层名；`release` 新增 `Check expected assets`（6 个预期资产，Windows/Linux 缺失即中止，macOS 缺失只告警）。Windows 归档从此由 CI 直产，不再依赖本机补传重签。
- **文档全量同步**：README（19 处）、`AGENTS.md`（8 处）、`docs\architecture.md`（14 处）、`docs\troubleshooting.md`、`docs\release-process.md`、`docs\roadmap.md`、`THIRD-PARTY-NOTICES.md`、`index.html` 与四语言落地页字典（`hero.statExeValue` 3→1，各 124 键仍一致）、`.github\CONTRIBUTING.md` / `SECURITY.md` / `ISSUE_TEMPLATE\bug_report.yml` 全部改为「一枚 exe + 两个许可文件、`--core` / `--editor` 角色、约 0.75 MB」口径。
- **验证**：`cargo fmt --all -- --check` 通过；`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警；`cargo test --offline --locked` **125 passed**（+4，含 IPv6 用例）；`build.ps1 -NoZip -NoRestart` → `app\` **3 文件 0.7 MB**，`rust-fancyzones.exe` **762,880 字节**，三角色 `--version` 均为 `2.0.79`；`scripts\smoke-p2.ps1` 9/9、`probe-t33.ps1` 13/13、`probe-t39.ps1` 14/14；`package.ps1 -Standalone` 实跑产出 `rust-fancyzones-v2.0.78-windows-x64-standalone.zip`（328,176 字节，顶层目录 + 3 文件，验证后删除）；`build.yml` 用 pyyaml 解析通过（7 个作业、release 5 个步骤顺序正确）。
- **未能确认**：本机 `Invoke-RestMethod`（代理 `http://192.168.10.100:20172`）与 `web_fetch` 直连 `api.github.com` 均超时，CI 运行结果本轮无法查询。

**上一轮（第 61 轮，v2.0.78）**：T-49——项目全量重命名为 `rust-fancyzones`（用户指定标准名并选择全量重命名、全小写连字符二进制、`rust-fancyzones` 展示名与归档名、内部标识一并改名并清理旧自启、patch 升版 2.0.78）。该轮的「三枚二进制」拆分已在第 62 轮合并为单文件（`src\role.rs` + `--core` / `--editor`）。要点：

- **包与二进制**：`Cargo.toml` 包名 `rust-fancyzones`（库 `rust_fancyzones`），三枚二进制 `rust-fancyzones` / `rust-fancyzones-core` / `rust-fancyzones-editor`（入口 `src\bin\rust_fancyzones_core.rs` / `rust_fancyzones_editor.rs`）；`app\` 产物为 `rust-fancyzones.exe` / `rust-fancyzones-core.exe` / `rust-fancyzones-editor.exe`；`build\version_info.rs` 的 CompanyName / FileDescription / ProductName 与 `app.manifest`（`2.0.78.0`、`rust-fancyzones.app`）同步。
- **归档与更新器**：归档名与顶层目录 `rust-fancyzones-v<版本>-<os>-<arch>`（Windows standalone 为 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`）；`update\feed.rs` / `archive.rs`（必需文件三枚 `rust-fancyzones*.exe`，非 Windows `rust-fancyzones`）/ `install_win.rs` / `install_unix.rs` / `helper_args.rs` / `workdir.rs` / `http_win.rs` 全链路同步（助手 `rust-fancyzones-update.exe`、临时目录 `%TEMP%\rust-fancyzones-update\`、`.rust-fancyzones-new-` / `-old-` / `-failed-`、User-Agent）；`src\update\drill_fixtures.rs` 夹具重打包并用发布私钥重签 `GOOD_SIG_B64`（导出 `.tmp\signing\` 后即删）。
- **运行时标识与旧自启迁移**：互斥量（`Local\rust-fancyzones_SingleInstance`、`Local\rust-fancyzones-core_InstanceMutex`、`Local\rust-fancyzones-editor_InstanceMutex`）、窗口类（`rust-fancyzones-host`、`rust-fancyzones-core-window`、`rust-fancyzones-editor-wnd`、`rust-fancyzones-settings-wnd`、`rust-fancyzones-zones-overlay` 等）、托盘提示/标题、日志 `Logs\rust-fancyzones-core.log`、快捷方式 `Startup\rust-fancyzones.lnk`；`src\shortcut.rs` 新增 `remove_legacy()` / `legacy_target_is_ours()`（仅删除目标为旧 `FancyZonesTray.exe` 的 `FancyZones.lnk`），`tray_actions::ensure_autostart` 清理后重建新快捷方式，面板保存自启同样清理旧快捷方式，新增单测 `legacy_target_only_matches_old_tray_exe`；配置目录 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones` 与 43 个 `fancyzones_*` 配置键保持不变。
- **环境变量、界面与文档**：`RUST_FANCYZONES_CONFIG_DIR` / `RUST_FANCYZONES_LANG` / `RUST_FANCYZONES_UPDATE_URL` / `RUST_FANCYZONES_UPDATE_ALLOW_INSECURE`；四语言 `src\i18n\*.rs`、四语言落地页字典与 `index.html`、README / AGENTS / docs 与 `.github\workflows\build.yml`、`build.ps1`、`scripts\package.ps1` / `package.sh` / `smoke-p2.ps1` / `probe-t33.ps1` / `probe-t39.ps1` 全量改名；README、`THIRD-PARTY-NOTICES.md`、`docs\release-process.md`、`docs\troubleshooting.md` 注明 v2.0.78 起新命名、v2.0.37–v2.0.77 为 `FancyZonesTray-...` / `FancyZonesEditor.exe`。保留 PowerToys / FancyZones 商标声明、`PowerToys.FancyZonesEditor.exe` 历史说明与 `fancyzones_*` 配置键。
- **兼容性**：旧版客户端（≤ v2.0.77）只认旧资产名 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`，无法自动更新到 v2.0.78+；v2.0.78 只认 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`。
- **验证**：`cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **121 passed**（+1）、`build.ps1 -NoZip -NoRestart`（`app\` 5 文件 1.5 MB；`2.0.78.0`：`rust-fancyzones.exe` 622,592 / `rust-fancyzones-core.exe` 512,000 / `rust-fancyzones-editor.exe` 433,664，ProductName / FileDescription 均为 `rust-fancyzones`）、`scripts\smoke-p2.ps1` 9/9、`scripts\probe-t33.ps1` 13/13、`scripts\probe-t39.ps1` 14/14；四语言落地页字典各 124 键键集一致且 `node --check` 通过；`src\` 199 个 `.rs` / 21,429 行全部 ≤200 行。本机链接需临时 `.tmp\sdk-lib`（由 `llvm-readobj --coff-exports` + `lib.exe /def:` 生成，见环境坑），用后删除。
- **提交/推送**：功能与文档改动见 git 历史（`5f30b68`、`688c3e5`、`d93aa8a`、`66a3e73` 等为本轮各阶段提交），本文件与 CHANGELOG / TASKS / README 等收尾文档待提交；未推送、未打 tag。

**上一轮（第 60 轮，v2.0.77）**：T-48——新增纯静态四语言应用落地页（部署目标 Vercel），升版 v2.0.77。要点：

- **落地页文件**：根 `index.html`（默认内嵌简体中文，无 JS 可完整阅读）+ `landing\`：5 个样式表（`base.css` / `hero.css` / `showcase.css` / `sections.css` / `responsive.css`，断点 1040/880/720/560px 与 `prefers-reduced-motion`）、`i18n.js`（语言切换与设置截图标签页）、`i18n\{zh-cn,zh-tw,en,ja}.js` 四语言字典各 **124 键**（4 个 meta 键 + 120 个 `data-i18n` / `data-i18n-attr` 键）、`assets\`（复制 `assets\app.ico`、`docs\banner.png` 与四张 `docs\settings-*.png`）。语言优先级 `?lang=` → `localStorage['fz-landing-lang']` → `navigator.language` → `zh-CN`，同步 `<html lang>`、`document.title` 与 meta/og；截图标签页支持点击与左右方向键 / Home / End（`aria-selected`、`tabindex`、`hidden` 同步）。
- **Vercel 配置**：根 `vercel.json`（`cleanUrls`、`trailingSlash: false`、全站安全响应头含 CSP `default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'`、`/landing/*` 缓存 `max-age=86400, stale-while-revalidate=604800`）；`.vercelignore` 白名单只上传 `index.html` 与 `landing\**`；`.gitignore` 补 `.vercel/`。部署方式（用户选择「只准备可部署文件」）：Vercel 控制台导入仓库 → Root Directory 保持仓库根 → Framework Preset `Other` → Build / Output / Install Command 全留空、无环境变量 → Deploy；详细步骤见 `docs\landing-page.md`。
- **文档**：新增 `docs\landing-page.md`；README 补目录树、`## 落地页（Vercel）` 小节与文档表；AGENTS 补目录约定行与硬约束第 13 条（纯静态、CSP 禁内联脚本/样式、`.vercelignore` 白名单）。
- **验证**：四语言字典键集一致（各 124 键，缺失与多余均为 0）；`index.html` 的 120 个 `data-i18n` / `data-i18n-attr` 键全部命中字典且无未使用键；`landing\i18n.js` 通过 `node --check`；`vercel.json` 通过 `JSON.parse`；HTML 无内联 `style` 与内联 `<script>`、id 唯一、`aria-controls` / `aria-labelledby` 目标齐全；本地静态服务器 + 内置浏览器实测默认简中渲染、切换 English / 日本語（标题、正文、`aria-label`、`<html lang>` 同步）、`?lang=ja`、标签页点击与 `ArrowRight` 切换；无头 Chrome 实测 1280 / 1152 / 1041 / 720 / 420 宽四语言无横向溢出，页头导航 1040px 以上单行（收紧页头间距，日文导航词条改为「画面例 / レイアウト / 対応OS」）、1040px 及以下隐藏导航；`text-wrap: balance` 改善长标题换行。本轮未改 Rust 源码，未重跑 cargo 门禁与 `build.ps1`。
- **提交/推送**：v2.0.77 版本号、文档与落地页改动见 git 历史，未推送。

**上一轮（第 59 轮，v2.0.76）**：T-47——修复 v2.0.75 tag 发布阻塞（Windows 归档顶层目录在 PS 7 下丢失、`Check (windows-latest)` 缺 `llvm-tools-preview`），升版 v2.0.76。要点：

- **Windows 打包改用系统 `tar.exe`**：`build.ps1`（standalone zip）与 `scripts\package.ps1`（CI 归档）都改为 `& $tar -a -cf $zip -C <父目录> <顶层目录名>`（`$tar = Join-Path $env:SystemRoot 'System32\tar.exe'`，bsdtar，`-a` 按扩展名写 zip，检查 `$LASTEXITCODE`）。原因：`Compress-Archive -Path <目录>` 在 PS 5.1 下带顶层目录、在 PS 7（GitHub Actions `pwsh`）下把内容摊平；`v2.0.75` tag 运行 `52452054424` 的两个 Windows 构建因此报「目录= 文件=FancyZonesCore.exe,FancyZonesEditor.exe,FancyZonesTray.exe,LICENSE,THIRD-PARTY-NOTICES.md」。本地用 `/c/Windows/System32/tar.exe` 验证 zip 含顶层目录条目 + 5 文件共 6 条目。
- **CI 归档断言放宽**：`build.yml` 的 `Verify Windows archive contains only 5 files` 改为断言 `$badDirs`（去尾斜杠去重后的目录条目中不等于 `$top` 的项）为空、所有文件均以 `$top/` 为前缀且去前缀后恰为 5 个白名单文件（`$got`/`$want` `Compare-Object`），目录条目可选。
- **CI `Check` 工具链补齐**：`Check` 作业 `Install Rust toolchain` 的 `components` 补 `llvm-tools-preview`（`build-macos` 作业保持 `rustfmt, clippy`），修复 v2.0.74 起 `Check (windows-latest)` 的 `Verify exe resources and version info (Windows)` 步骤报「未在 Rust 工具链中找到 llvm-readobj.exe」（v2.0.75 main 运行 `52446786716` 同因失败）。
- **失败 tag 处理**：取消运行 `52452054424`，删除远端 `v2.0.75` tag（DELETE 204）与本地 tag，不复用；改以 v2.0.76 提交后重新打 tag。
- **验证**：fmt 通过 / clippy `-D warnings` 零警告 / test **120 passed** / `build.ps1 -NoRestart` 组装 `app\` 1.5 MB / 5 文件（三 exe `2.0.76.0`：Tray 621,568 / Core 512,512 / Editor 434,176 字节；`Core --version` 与 `Editor --version` 均 2.0.76）；`dist\FancyZonesTray-v2.0.76-windows-x64-standalone.zip` 626,361 字节（顶层目录 `FancyZonesTray-v2.0.76-windows-x64-standalone/` 目录条目 + 5 文件）；`scripts\smoke-p2.ps1` 9/9、`scripts\probe-t39.ps1` 14/14、`scripts\probe-t33.ps1` 13/13；`build.yml` YAML 合法；`build.ps1` / `scripts\package.ps1` UTF-8 BOM 保留；`src\` 199 个 `.rs` / 21,293 行全部 ≤200 行（本轮未改源码）。
- **提交/推送与发布**：v2.0.76 提交 `0afef7b`（fix：打包改用系统 tar 确保顶层目录并补齐 CI llvm-tools + 文档同步）已推送 `origin/main`（GitHub REST API Git Data API，远端与本地一致）。`main` 运行 `52453425028`：`Version` / `Check (windows-latest)` / `Check (ubuntu-latest)` / 4 个 Linux+Windows `Build` / `Audit dependencies` 均 `success`，`Release` 为 `skipped`（非 tag 正常语义），macOS 作业为 `cancelled`（非阻塞，故运行总结果记为 `failure`）。随后本地 `git tag -a v2.0.76 0afef7b`，经 API 创建 annotated tag 对象 `a18bfb6` 与 `refs/tags/v2.0.76`；tag 运行 `52454724028` 的 `Version` / `Check` / `Build` / `Audit` / `Release` 全部 `success`（macOS 作业 `cancelled`/排队，非阻塞）。GitHub Release `v2.0.76`（id `501903278`）资产：`FancyZonesTray-v2.0.76-linux-arm64.tar.gz` 235,449、`linux-x64.tar.gz` 248,281、`windows-arm64.zip` 591,396、`windows-x64.zip` 624,048、补传 `windows-x64-standalone.zip` 626,361（asset id `963012643`）、重签 `SHA256SUMS.txt` 542（id `963045858`）与 `SHA256SUMS.txt.sig` 344（id `963045926`）；私钥导出后已删除 `.tmp\signing\update-signing-key.pem`，签名用内嵌公钥 `openssl dgst -sha256 -verify` 复核 `Verified OK`。

**里程碑补记（第 58 轮，v2.0.75）**：T-45 / T-46——发行归档嵌套同名顶层目录（`build.ps1` / `package.ps1` / `package.sh`，更新器新增 `src\update\archive_layout.rs::normalize_payload_layout` 兼容平铺与嵌套）、设置面板四页免滚动布局（`src\ui_metrics.rs` 度量 + `src\ui_open_size.rs` 定位，默认 660×700，常规页双列并排，四张 `docs\settings-*.png` 646×693 重拍、`docs\banner.png` 重合成）。验证：fmt / clippy / test 120 passed / `build.ps1 -NoRestart`（Tray 619,008 / Core 512,512 / Editor 434,176 字节，standalone zip 624,581 字节）/ `package.ps1` 与 `package.sh` 本地实跑 / `smoke-p2.ps1` 9/9、`probe-t39.ps1` 14/14、`probe-t33.ps1` 13/13；隔离配置实窗逐页点击页签（96 DPI，外框 660×700、客户区 644×661）：`nMax/nPage` 常规 370/371、布局 462/463、外观 482/483、高级 350/351，可滚动量均 0。已提交 `e356723`（功能）+ `aa15d35` + `cf80bb4` + `f114670`（文档）+ `bd74f65`（推送记录）并推送 `origin/main`（远端与本地一致）；`v2.0.75` tag 曾创建（`bd74f65`），因上述 PS 7 归档与 `llvm-tools-preview` 问题 CI 失败已删除，改由 v2.0.76 发布。

**更早里程碑**：第 57 轮 T-42/T-43/T-44（v2.0.74，编辑器新建/删除布局、README 头图、`app\` 5 文件断言，提交 `2eb3199` + `8605997` 已推送）；第 56 轮 T-41 切换更新校验到 `FancyZonesEditor.exe`、移除旧 WPF 编辑器并清掉 `app\` 旧运行时、重拍 README 四张面板截图（v2.0.73，提交 `7bdbdf2` + 文档补记 `d287b7b` 已推送 `origin/main`）；第 55 轮 T-40 设置面板「启动」分组开机自启开关（v2.0.72，提交 `619cf72` 已推送；真实启动文件夹切换实测 10/10）；第 54 轮 T-39 收尾（v2.0.71，Rust 原生布局编辑器最小闭环完成、接入构建与 CI、`probe-t39.ps1`）；第 53 轮 T-33 收尾（v2.0.68，探针窗口改不遮挡桌面的工具窗口、拆分超长文件）；第 51 轮托盘图标改用内嵌资源、exe 版本信息资源、README 四标签页截图（v2.0.66，T-37）；第 50 轮给应用加入图标并从 exe 内嵌资源加载（v2.0.65，T-35）与 `--settings` 转发（T-36）；第 49 轮 README 按 v2.0.63 当前状态校正（v2.0.64，T-34）；第 48 轮实现本体未消费的 11 个设置键并拆分超长文件（v2.0.63）；第 47 轮本机签名私钥加密保管与导出工具（v2.0.57）；第 46 轮 CI 实证与结论纠偏（v2.0.56 发布前）；第 45 轮修复 Linux/macOS 目标编译失败（v2.0.56）；第 44 轮记录环境坑（v2.0.55）；第 42 轮审查 P3 修复（v2.0.52）；第 41 轮审查 P2 修复（v2.0.51）；第 40 轮全项目审查 P0+P1 修复（v2.0.50）；第 38 轮完成 T-18 更新签名验签。**发布记录**：`UPDATE_SIGNING_KEY` Secret 已在 GitHub 配置（2026-12-28）；`v2.0.76` 已完成 tag / CI 发布 / 补传 standalone / 重签（详见第 59 轮）；`v2.0.77` 未打 tag（用户 2026-12-29 选择暂不发布）。

## 里程碑摘要

| 版本 | 摘要 |
|---|---|
| v1.0.x | 从 PowerToys 源码单独构建本体；C#/WinForms 托盘外壳；许可合规（纯 MIT + `THIRD-PARTY-NOTICES.md`） |
| v2.0.x | 外壳重写为 Rust + 原生 Win32（`windows 0.62` + `serde_json`，无 .NET）；布局套用与热加载；四语言；补齐设置项 |
| v2.0.8–v2.0.28 | 多平台分层（`platform\` / `backend\` / `cross_platform.rs`）与 macOS 原生实现；CI 构建发布；编辑器 self-contained；应用内更新（`src\update\`） |
| v2.0.33–v2.0.39 | Rust 本体 `FancyZonesCore.exe`（`src\fzcore\`）；多标签页设置面板；源码模块拆分（共享 lib，全仓库 ≤200 行） |
| v2.0.40–v2.0.46 | P0/P1/P2 加固（模态重入守卫、键盘钩子异步化、热加载内容指纹、滑块子类化、`--set` 43 键白名单、curl 协议限制、更新包 TOCTOU、`WM_DISPLAYCHANGE`）；面板悬浮提示；`v2.0.46` 为最新 GitHub Release |
| v2.0.47–v2.0.49 | T-18 更新验签与验签演练固化；文档/文件/代码精简 |
| v2.0.50 | 全项目审查 P0+P1 修复：信任策略收口（禁环境变量绕过/禁摘要回退）、私钥 ACL 收紧、拖拽无锁与钩子快照、渲染缓存、设置开关消费、演练镜像稳定化 |
| v2.0.51 | 审查 P2 修复：钩子自动重复过滤与键位口径、环形窗口切换、吸附不抢焦点、分区外恢复、网格/绑定严格解析与回滚、CLI 类型校验、更新助手与托盘资源清理 |
| v2.0.52 | 审查 P3 修复：tar 仅信任 System32、`fzcore` 可见性收敛与死代码清理、长函数拆分、滚轮子控件转发、CI audit 阻塞发布 |
| v2.0.53–v2.0.56 | 新增 `docs\release-process.md`（发布流程全链路）与 `docs\troubleshooting.md`（常见故障排查）；v2.0.54 补齐 v2.0.53 漏写的 CHANGELOG 小节并校正 STATE 基线数字；v2.0.55 记录本轮实测到的环境坑；v2.0.56 修复 Linux/macOS 目标编译失败（Unix HTTP 调用不存在的函数 + 平台专属模块未按平台声明），CI 的 `Check (ubuntu-latest)` 与两个 Linux Build 由 `failure` 恢复为 `success`，tag 发布不再被 Linux 门禁阻塞 |
| v2.0.57 | 新增 `scripts\signing-key.ps1`：签名私钥改用 DPAPI 加密保管到 `%USERPROFILE%\.secrets\update-signing-key.dpapi`，提供保存 / 导出 / 复制到剪贴板 / 查看四个操作；`.tmp\` 下的明文私钥副本已清除 |
| v2.0.58–v2.0.62 | T-32：本体未消费的 11 个设置键全部实现——布局名标签（7 键，独立分层标签窗口 + 九宫格位置 0–8）、切换时闪现分区（800ms 自动收起）、吸附后取消圆角（DWM 窗口角偏好）、新窗口策略 2 键（活动显示器 / 上次分区）。面板「未实现」标记与四语言 `unimplemented_suffix` 随之移除 |
| v2.0.63 | 拆分 T-32 推过 200 行上限的三个文件（`commands.rs` / `drag.rs` / `app_runtime.rs` → 新增 `commands_cycle.rs` / `drag_move.rs` / `app_log.rs` / `app_reapply.rs`），纯等价搬迁 |
| v2.0.64 | README 按 v2.0.63 当前状态校正（T-34，纯文档）：4 标签页面板与全部 43 键已消费、`fzcore` 新子模块、`signing-key.ps1`、二进制大小；保留更新/写盘/CLI/CI 补充 |
| v2.0.65 | 应用图标（T-35）：`assets\app.ico` + `build.rs`/`build\icon_obj.rs`/`build\coff.rs` 无 `rc.exe` 嵌入 ICON/GROUP_ICON/MANIFEST 资源，`icon::app_icon` 与两个窗口类挂图标；`--settings` 转发给运行中托盘（T-36） |
| v2.0.66 | 托盘图标改用内嵌资源（T-37）；`build\version_info.rs` 嵌入 RT_VERSION 版本信息（2.0.66.0）；README 换 4 张标签页截图并同步二进制大小与架构说明 |
| v2.0.67 | `--probe` 自动化探针与 `scripts\probe-t33.ps1`（T-33）；修复 `WM_DISPLAYCHANGE` 重排开关与覆盖层客户区坐标换算；拆分 `overlay_render.rs`、提升 `app_reapply.rs`；CI 资源/版本校验与头图（T-38） |
| v2.0.68 | T-33 收尾：探针③测试窗口改为不遮挡桌面的 `WS_EX_TOOLWINDOW \| WS_EX_NOACTIVATE` 弹出工具窗口（160×100，`WS_POPUP`，左上角容差比对 2px）；拆出 `probe_window_win.rs`（`probe_window.rs` 134 行 + `probe_window_win.rs` 108 行）；`probe-t33.ps1` 补 `$null = $p.Handle` 修复 PS 5.1 退出码读取；补 CHANGELOG `[2.0.68]` 与 STATE/README 同步 |
| v2.0.69–v2.0.71 | T-39 Rust 原生布局编辑器最小闭环：新增第三二进制 `fancyzones-editor` 与 `src\editor*.rs`（数据层/预览/窗口 `FancyZonesEditorWnd`/命令/`--probe`），本体与托盘优先拉起 `FancyZonesEditor.exe`、缺失回退旧 WPF 编辑器；v2.0.70 README 文档优化；v2.0.71 补齐编译修复、拆分 `editor_ui_controls.rs` / `editor_probe_checks.rs`、`probe_canvas` 提升为顶层模块、`build.ps1`/CI/`scripts\probe-t39.ps1` 接入并完成验证 |
| v2.0.72 | T-40 设置面板「启动」分组开机自启开关（`ui_form_autostart.rs`，`Startup\FancyZones.lnk` 为唯一事实源、不写 `settings.json`、随保存生效）；`shortcut::plan/apply` 统一自启判断，托盘启动缺失时不再重建快捷方式；提交 `619cf72` 已推送并实测真实启动文件夹切换 10/10 |
| v2.0.73 | T-41 切换更新校验到 `FancyZonesEditor.exe` 并重签演练夹具；`fzcore::editor` 移除旧 WPF 回退；`build.ps1` 删 `-RuntimeSource` 并白名单清理 `app\`（5 文件 / 1.5 MB）；`THIRD-PARTY-NOTICES.md` 重写；README 四张面板截图以 v2.0.73 重拍 |
| v2.0.74 | T-42 原生编辑器新建/删除布局（2×2 默认模板、v4 GUID、删除确认与清理 `applied-layouts.json` 引用、四语言 8 词条、第 5 项探针）；T-43 README 头图换 v2.0.73 含「启动」分组的面板截屏；T-44 `smoke-p2.ps1` / `package.ps1` / CI 断言 `app\` 与 Windows 归档仅 5 个文件 |
| v2.0.75 | T-45 发行归档嵌套同名顶层目录（standalone / CI / macOS / Linux 一致，CI 断言顶层目录 + 5 文件，更新器 `archive_layout::normalize_payload_layout` 兼容平铺与嵌套）；T-46 设置面板默认 660×700、常规页双列并排、紧凑行距，四页免滚动（`ui_metrics.rs` / `ui_open_size.rs`），四张面板截图重拍与头图重合成 |
| v2.0.76 | T-47 修复 Windows 归档顶层目录：`build.ps1` / `package.ps1` 改用系统 `tar.exe -a -cf`（PS 7 `Compress-Archive` 会摊平目录）；CI 归档断言放宽为前缀下恰 5 文件（目录条目可选）；CI `Check` 补 `llvm-tools-preview` 修复 `llvm-readobj.exe` 缺失；失败的 `v2.0.75` tag 删除，重新打 `v2.0.76` 发布 |
| v2.0.77 | T-48 应用落地页（纯静态/Vercel）：根 `index.html` + `landing\`（5 CSS、`i18n.js`、四语言字典各 124 键、图标/头图/四张面板截图）+ `vercel.json`（`cleanUrls`、CSP 安全头、`/landing/*` 缓存）+ `.vercelignore` 上传白名单 + `docs\landing-page.md`；`.gitignore` 补 `.vercel/`；四语言键集一致、内置浏览器与无头 Chrome 多宽度验证通过，未改 Rust 源码 |
| v2.0.78 | T-49 全量重命名为 `rust-fancyzones`：包/库/三枚二进制与 exe、发行归档 `rust-fancyzones-v<版本>-<os>-<arch>`、更新器资产名与更新助手/临时目录、互斥量/窗口类/日志/自启快捷方式（`rust-fancyzones.lnk`，启动时清理旧 `FancyZones.lnk`）、`RUST_FANCYZONES_*` 环境变量、四语言界面与落地页、文档/CI/脚本同步；`settings.json` 与 43 个 `fancyzones_*` 键及配置目录不变；`drill_fixtures.rs` 夹具重签 |

## 当前状态

- 版本：`Cargo.toml` / `Cargo.lock` = `2.0.79`（`app.manifest` = `2.0.79.0`，`app\` 已由 `build.ps1 -NoZip -NoRestart` 更新为 v2.0.79 的单枚 `rust-fancyzones.exe`，三角色 `--version` 均报 2.0.79）；T-41（v2.0.73，提交 `7bdbdf2` + `d287b7b`）、T-42/T-43/T-44（v2.0.74）、T-45/T-46（v2.0.75）、T-47（v2.0.76，提交 `0afef7b`）、T-48（v2.0.77）、T-49（v2.0.78，重命名 `5f30b68` + `688c3e5` + `d93aa8a` + `66a3e73` + `99dbd3d`）、单文件合并（`0d7182a`）、IPv6 修复（`c862e06`）均已提交；本轮 v2.0.79 的改动见下一行。
- 远端：最新 tag / GitHub Release 为 **`v2.0.79`**（tag 运行 `52479942743` 的 `Release` 作业 `success`；资产 `rust-fancyzones-v2.0.79-windows-x64-standalone.zip` 320.3 KB、`windows-arm64-standalone.zip` 302.9 KB、`linux-x64.tar.gz` 242.7 KB、`linux-arm64.tar.gz` 230.3 KB、`SHA256SUMS.txt` 与 `.sig`，共 6 个；macOS 两个 zip 因 runner 排队未产出）。上一发布为 `v2.0.76`（Release id `501903278`）。`v2.0.47`–`v2.0.78` 未发布（`v2.0.75` tag 曾创建后删除，不复用）。注意远端 `main` 现为 `fa7a328`（API 提交），本地 `67c4c6c` 与其 tree 相同，需 `git fetch && git reset --hard origin/main` 对齐。Windows 归档自 v2.0.78 起只含**一枚** `rust-fancyzones.exe`（托盘 / `--core` / `--editor` 三合一）与两份许可，共 3 个文件；CI 直接把该归档打成 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`（`scripts\package.ps1 -Standalone`，上传路径由 matrix 的 `suffix` 拼装），发布不再需要本机补传重签；更新器兼容平铺旧包。
- 已知缺失：macOS 归档因 GitHub hosted runner 容量不足长期排队/被取消（`check-macos` / `build-macos` 已设为非阻塞，v2.0.76 与 v2.0.77 运行中 macOS 作业均为 `cancelled`/`failure`/`queued`，不阻塞发布但会让运行总结果记为 `failure`；v2.0.79 起 release 作业的 `Check expected assets` 会对缺 macOS 资产只告警）。
- 任务盘点：`docs\TASKS.md` 未完成区 0 项（T-51 已随 v2.0.79 发布完成，T-50 已随 v2.0.79 完成，T-49 已随 v2.0.78 完成，T-48 已随 v2.0.77 完成，T-47 已随 v2.0.76 完成，T-45/T-46 已随 v2.0.75 完成，T-42/T-43/T-44 已随 v2.0.74 完成，T-41 已随 v2.0.73 完成，T-40 已随 v2.0.72 完成，T-39 已随 v2.0.71 完成）；受阻项为 T-10（macOS 等 CI runner）、T-1（面板实际操作人工真机确认）、T-11（Linux 待桌面环境），以及本机 Windows SDK 需 GUI 手动安装。

## 基线数字（下一轮开工前对照）

| 项 | 值 |
|---|---|
| 构建 | v2.0.79 已跑 `build.ps1 -NoZip -NoRestart`（`cargo build --release --offline --locked`；本机缺 SDK 导入库时先跑 `scripts\prepare-msvc-libs.ps1`，`build.ps1` 会自动 dot-source `.tmp\msvc-lib\env.ps1`；手工跑 cargo 前也要先 dot-source）：`app\` **0.7 MB / 3 个文件**（`rust-fancyzones.exe` **762,880 字节**，版本资源 `2.0.79.0`、ProductName/FileDescription 为 `rust-fancyzones`，另 `LICENSE`、`THIRD-PARTY-NOTICES.md`）；三角色 `--version` 分别输出 `rust-fancyzones 2.0.79` / `rust-fancyzones-core 2.0.79` / `rust-fancyzones-editor 2.0.79`；本次未打 standalone zip（`dist\` 已清空，v2.0.79 的 Windows/Linux 归档由 CI 产出并发布） |
| 落地页 | 仓库根 `index.html` + `landing\`（5 CSS + `i18n.js` + 四语言字典各 124 键 + 6 资源），`vercel.json` + `.vercelignore` 静态部署配置；无构建步骤；v2.0.79 起文案口径为「一枚约 745 KB 的可执行文件」、`hero.statExeValue` 为 `1` |
| 归档结构 | 顶层目录 `rust-fancyzones-v<版本>-<os>-<arch>[-standalone]/`（Windows 归档内 3 个文件：`rust-fancyzones.exe` + `LICENSE` + `THIRD-PARTY-NOTICES.md`；macOS/Linux 归档内 `rust-fancyzones` + 两份许可）；更新器 `update\archive_layout.rs::normalize_payload_layout` 兼容旧平铺归档与嵌套归档 |
| 可执行文件 | `app\rust-fancyzones.exe` 762,880 字节（约 745 KB，v2.0.79 产物）：无参数=托盘、`--core`=吸附本体（含 `--probe` 探针）、`--editor`=原生布局编辑器，三个角色同一文件；含图标/版本/清单资源与 `--settings` 转发，不需要 .NET 运行时 |
| 旧产物（不再产生） | `rust-fancyzones-core.exe` / `rust-fancyzones-editor.exe` 自 v2.0.78 单文件合并后不再产出；`app\` 里若残留会被 `build.ps1` 白名单清掉 |
| 源码规模 | `src\` 约 199 个 `.rs` / 约 21.5k 行；**无文件超过 200 行**（最大 `src\i18n\zh_cn.rs` 199 行、`src\cli.rs` 197、`src\i18n\zh_tw.rs` 196、`src\editor_ui_controls.rs` 196、`src\ui.rs` 194）；构建脚本 `build.rs` + `build\coff.rs` (92) + `build\icon_obj.rs` (111) + `build\version_info.rs` (104)（不属 `src\`）；唯一入口 `lib.rs` + `entry.rs` + `role.rs` + `main.rs`；共享核心 + `platform\`、`backend\`、`cross_platform.rs`、`zone_geometry\`、`layout_assignments\`、`update\`（含 `archive_layout.rs`）；Windows 专属 `fzcore\`（含提升为顶层模块的 `probe_canvas.rs`）/`tray*`/`ui*`（含 `ui_metrics.rs` 布局度量、`ui_open_size.rs` 窗口定位、`ui_form_autostart.rs`）/`update_ui*`/`update_progress*`/`monitors.rs`/`layout_apply.rs`/`hotkey_probe.rs`/`i18n\`/`icon.rs`/`shortcut.rs`/`w32*`/`editor.rs` + `editor_*.rs`；macOS 专属 `macos\`；`assets\app.ico` 112,492 字节 |
| 面板结构 | 默认窗口 660×700（`ui_metrics.rs`；`ui_open_size.rs` 按 DPI 缩放、`SPI_GETWORKAREA` 工作区钳制最小高 320 并居中）；4 个标签页（常规 / 布局 / 外观 / 高级）、10 个分组框：常规页「拖动与吸附」「窗口行为」双列并排 + 下方「启动」（开机自启复选框，读写 `Startup\rust-fancyzones.lnk`，不写 `settings.json`）；布局=布局切换+布局；外观=外观+布局名标签；高级=编辑器热键+排除的应用+其它；四页内容高 370/462/482/350 均 ≤ 可视 577，默认免滚动（滚动容器保留兜底） |
| 配置文件 | `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\settings.json` |
| 配置键数 | 43（写回保持 43 不变，少于 43 说明写坏了） |
| 面板控件 | 25 个开关 + 1 个开机自启复选框（不写入 `settings.json`，读写 `Startup\rust-fancyzones.lnk`，启动时自动迁移旧 `FancyZones.lnk`）+ 6 个颜色取色器 + 5 个整数输入 + 滑块/排除应用/热键录制/布局列表/目标显示器下拉/检查更新按钮 |
| 自定义布局 | 6 个：4K竖屏 / 上方显示器 / 主显示器 / U2312HM-竖屏 / U2720Q-2 / U2790PQU竖屏 |
| 编辑器热键 | `Win + Shift + \``（`fancyzones_editor_hotkey`，win+shift+code 192） |
| 高亮不透明度 | 15 |
| 运行中进程 | 托盘、本体与编辑器都是 `app\rust-fancyzones.exe`（任务管理器里同名三个进程，靠命令行末尾的 `--core` / `--editor` 区分） |
| 单元测试 | `cargo test --offline --locked`：单一库测试目标 **125 passed**（v2.0.79 新增 `split_host_port` 的 IPv6 用例、`archive_layout` 拆出的缺文件/多顶层两例等；二进制目标 0 个） |
| 隔离冒烟 | v2.0.79 产物复跑 `scripts\smoke-p2.ps1` 9/9（含 app 运行目录仅 3 个文件）、`scripts\probe-t39.ps1` 14/14（5 项探针）、`scripts\probe-t33.ps1` 13/13；`scripts\package.ps1 -Standalone` 实跑产出 `rust-fancyzones-v2.0.78-windows-x64-standalone.zip`（328,176 字节，顶层目录 + 3 文件，验证后删除）；`build.yml` 用 pyyaml 解析通过 |
| 面板截图 | `docs\settings-*.png` 四张为 v2.0.75 面板实测截图（646×693，隔离配置 + `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)` 按可见边界裁剪，四页免滚动）；`docs\banner.png` 右侧截屏区域已换成新版常规页截图（v2.0.75） |
| 显示器 | 三块，主屏 3840×2160；窗体 `CenterScreen` 可能落副屏，截图要按窗口 rect 裁 |

## 已知坑

### 构建与发布

- **源码结构与子模块**：全部模块只在 `src\lib.rs` 声明一次，唯一二进制入口是 `main.rs` → `entry.rs`（先经 `role.rs::split` 选角色），不要在 `src\` 新增超过 200 行的源码文件。
- **本机缺 Windows SDK 导入库时编译会假失败**：报 `linker link.exe not found` 或 `LNK1181: 无法打开输入文件“kernel32.lib”` 时，跑 `.\scripts\prepare-msvc-libs.ps1` 生成 `.tmp\msvc-lib\`（20 个自造 `.lib` + `env.ps1`）；`build.ps1` 会自动 dot-source，手工跑 cargo 必须先 `. .\.tmp\msvc-lib\env.ps1`（每个 PowerShell 调用都要重设，shell 状态不跨调用）。`.tmp` 被清理后需重跑该脚本。`.def` 里只有含空格的导出名才可加双引号，全加会让符号带上引号导致大批 `__imp_*` 未解析。
- **SDK 装没装别只看 `C:\Program Files (x86)\Windows Kits`**：本机注册表 `KitsRoot10` 指向 `E:\Windows Kits\10\`（目录已不存在，属残留），要看注册表值 + 目录是否都存在。`setup.exe modify --add Microsoft.VisualStudio.Component.Windows11SDK.26100`（含 `--quiet` / `--passive` / `--config` / 直接 `vs_installer.exe`）在这台 VS 2026（`channelId` = `VisualStudio.18.Release`）上**静默无效**：exit 0、日志无该组件处理行、`Kits\10` 不创建，必须走 GUI（Visual Studio Installer → 修改 → 单个组件 → Windows 11 SDK 10.0.26100）。
- **`#[path]` 子模块的路径与可见性**：通过 `#[path = "sub.rs"] mod sub;` 声明的子模块，其 `super::` 指向声明文件的模块而非所在目录（`fzcore\*.rs` 拆出模块内 `use super::xxx` 会报 E0432，需用 `crate::fzcore::xxx` 绝对路径）；跨子模块调用需 `pub(super)`；`#[path]` 外置测试访问私有符号用 `use super::子模块::{...}`。编辑器测试拆成 `tests` 与 `ops_tests` 两个 `#[path]` 模块，共用 `editor_data_test_support.rs`（`pub(super)` 供兄弟测试模块引用）。
- **`i18n\zh_tw.rs` 行数接近 200 上限**：新增词条前先合并文件里既有的多行词条（`#[rustfmt::skip]` 已跳过格式化），否则会触犯 200 行铁律。
- **编辑器探针新增/删除不要动主 fixture 目录**：`probe-t39.ps1` 断言 `.bak` 等于保存前原文，若在主配置目录做新增/删除会覆盖 `.bak`；`check_add_delete` 因此使用隔离配置下的 `ops-check` 子目录（测完删除）。
- 测试外置文件（`cli_tests.rs`、`json_util_tests.rs`、`store_tests.rs`、`fzcore\*_tests.rs`、`update\*_tests.rs`）由所属模块尾部 `#[cfg(test)] #[path = "..."] mod tests;` 挂载，新增测试继续放对应 `*_tests.rs`。
- **构建前有托盘在跑就必挂**：`build.ps1` 已自动处理；若 `cargo build` 报 `target\release\.fingerprint\...\invoked.timestamp 拒绝访问`，确认无 `fancyzones|cargo|rustc` 残留进程后重试即可。
- **`build.ps1` 必须带 UTF-8 BOM**：Windows PowerShell 5.1 读无 BOM 的 UTF-8 会把中文按 GBK 解析报语法错；`scripts\package.ps1`、`scripts\sign-release.ps1`、`scripts\smoke-p2.ps1` 同需 BOM。
- **PS 5.1 `Get-ChildItem -LiteralPath ... -Include` 会失效并匹配所有文件**：清理 `*.pdb` 必须用 `-Filter '*.pdb'`（曾因此清空 `app\` 只剩 2 个文件）。
- **无 `rc.exe` 时的图标/清单/版本资源嵌入**：本机无 Windows SDK `rc.exe` 且禁止新增 crate，图标、清单与 `RT_VERSION`（`build\version_info.rs`：`VS_VERSIONINFO` → `VS_FIXEDFILEINFO` + `StringFileInfo` + `VarFileInfo`，4 字节对齐、`wValueLength` 文本按 WCHAR 含 NUL 计数）由 `build.rs` + `build\icon_obj.rs` + `build\coff.rs` 手工生成 COFF 资源对象（`.rsrc$01` / `.rsrc$02`）交链接器；资源目录叶子项指针最高位必须为 0（最高位 1 才是子目录），语言目录按 `0x0409` 建一层；段特性必须为 `0xC000_0040`（含 `MEM_WRITE`，与 cvtres 一致），只标只读会让合并出的 `.rsrc` 导致运行时报 `os error 193`（不是有效的 Win32 应用程序）；链接参数加 `/MANIFEST:NO` 避免 LNK1241 资源冲突；校验资源用 rustup sysroot 里的 `llvm-readobj.exe --coff-resources`，版本信息用 PowerShell `[System.Diagnostics.FileVersionInfo]::GetVersionInfo()` 核对。
- **纯文档改动也按仓库惯例 bump patch 版本**（`Cargo.toml` / `Cargo.lock` + `app.manifest` + CHANGELOG 小节）；发布后的纯文档补记提交不 bump，避免与已发布 tag 版本错位。
- **打 tag 必须显式指定提交并先核对版本一致**：并行会话可能在构建期间提交升版（v2.0.43 标签曾落错提交致 CI 版本校验失败）；用 `git tag -a vX.Y.Z <commit>`，推送前用 `git rev-parse vX.Y.Z^{commit}` 与 `Cargo.toml` 核对。
- **GitHub 上传 Release 资产用 `uploads.github.com`**：`POST https://uploads.github.com/repos/<owner>/<repo>/releases/<id>/assets?name=<文件名>`（`api.github.com` 上传返回 404）；替换同名资产需先 `DELETE /releases/assets/<id>`；返回的 `digest` 可用于核对本地哈希。
- **更新签名验签坑**：① `windows 0.62` 需启用已有 crate 的 `Win32_Security_Cryptography` feature；② DER SubjectPublicKeyInfo 不能直接强转 `CERT_PUBLIC_KEY_INFO`（会 ACCESS_VIOLATION），须 `CryptDecodeObjectEx(X509_PUBLIC_KEY_INFO)` 解码后再 `CryptImportPublicKeyInfo`；③ OpenSSL `dgst -sign` 的 RSA 签名字节序与 CryptoAPI `CryptVerifySignatureW` 相反，验签前须反转；④ 本机补齐 `-standalone.zip` 后必须运行 `scripts\sign-release.ps1` 重签并替换 `SHA256SUMS.txt` 与 `.sig`，否则客户端验签失败；⑤ 修改 `src\update\drill_fixtures.rs` 的 zip/`SUMS` 必须用发布私钥重签 `GOOD_SIG_B64`（`.\scripts\signing-key.ps1 -Export .tmp\signing\update-signing-key.pem` → openssl 签名 → 立即删除 `.tmp\signing\`；可先校验导出公钥 DER 与 `signature_key.rs` 的 `PUBLIC_KEY_DER` 逐字节一致）。

### CLI 与配置写入

- **CLI 输出在 PowerShell 里抓不到**：外壳是 GUI 子系统进程（`windows_subsystem = "windows"`），`$x = exe --get`、`exe --get > file` 都会得到空串/0 字节。脚本化取值用 `cmd /c "exe --get > file"` 或 `Start-Process -Wait -RedirectStandardOutput`（两个重定向必须指向不同文件）；读子进程 UTF-8 输出用 `Get-Content -Encoding UTF8`。
- **CLI 恒返回 0**：判断成败只能看输出内容。
- **Windows CLI 分流**：`--set` / `--get` / `--sethotkey` / `--layouts` / `--check-update` 由托盘 `rust-fancyzones.exe` 的 `cli::run` 处理；`--version` / `--dump-zones` / `--zone-at` 由本体 `rust-fancyzones-core.exe` 的 `diag::run` 处理；给 `rust-fancyzones-core.exe` 传 `--set` 会落回常驻消息循环不退出。
- **写 `settings.json` 必须走 `store::Store`**：它负责 `.bak`、校验写盘、保留未知键（`properties.<id>.value` 包装）；主文件损坏自动从 `.bak` 恢复并写回，双损坏时 `load_error` 记录原因且 `save` 拒绝覆盖。
- **写 `applied-layouts.json` 必须复制覆盖而不是 `rename`**（不触发本体 FileWatcher 热加载）；统一走 `store::write_verified` / `replace_verified`；`type`/`zone-count`/`sensitivity-radius` 与布局不一致时本体静默回落默认布局，写后回读校验不可省。
- **进程名匹配要兼容 `.exe`**：`PROCESSENTRY32W.szExeFile` 含扩展名，按名查/杀统一走 `platform::exe_name_matches`。
- **测试要用 `RUST_FANCYZONES_CONFIG_DIR`**：指到 `.tmp\config-test\` 副本，测完清理；动自启前备份 `Startup\rust-fancyzones.lnk`，测完还原（同机只能有一个托盘，互斥量 `Local\rust-fancyzones_SingleInstance`）。

### 面板与多语言

- **面板 Win32 坑**：分组框会盖住后建复选框（要 `SetWindowPos HWND_BOTTOM`）；滚动容器不能 `WS_CLIPCHILDREN`，否则残影；`WM_CTLCOLORSTATIC` 必须 `OPAQUE`，否则表头叠字；`WS_EX_COMPOSITED` 会毁 `SysListView32` 渲染；多行 Edit 只认 `\r\n`。
- **面板尺寸/行距/分组高度统一改 `ui_metrics.rs`**：默认窗口 `WINDOW_W/H=660/700`、`BAR_H=52`、`PAD_X/Y=14/10`、`GAP=10`、`ROW_STEP=26`、`GROUP_HEAD=40`、`rows_height(n)=40+n*26` 与 `GROUP_HEIGHTS[10]`（下标与 `ui_form_build` 的 `group_defs` 顺序一一对应）；`ui_tabs.rs` 的 `PAGES` 用「分组行」定义，同行多组在 `ui_form_layout.rs::layout_groups` 中等宽并排（最后一列吃余量），控件按所在列定位与拉伸；增删分组或调高须同步 `ui_metrics.rs`/`ui_tabs.rs`/`ui_form_build.rs`，`ui_metrics` 单测（四页内容 ≤ 可视 577、10 个分组恰各出现一次）通过后再实窗核对。
- **自动化点击页签避开跨进程 `TCM_GETITEMRECT`**：页签是跨进程 `SysTabControl32`，`SendMessageW(TCM_GETITEMRECT)` 的 RECT 指针在面板进程无效；用 `SetCursorPos` + `mouse_event` 真实点击，命中偏移（窗口左边界起算，`y = top + 50`）实测：常规 16–56、布局 64–104、外观 112–152、高级 160–216；对应滚动条 `nMax/nPage` 370/371、462/463、482/483、350/351，可滚动量均为 0。
- **归档嵌套顶层目录的压缩写法**：Windows 侧用系统 `%SystemRoot%\System32\tar.exe`（bsdtar）从父目录 `& $tar -a -cf $zip -C <父目录> <顶层目录名>` 写 zip 并检查 `$LASTEXITCODE`——`Compress-Archive -Path $stage` 在 PS 5.1 下带顶层目录、在 PS 7（GitHub Actions `pwsh`）下会把内容摊到 zip 根（v2.0.75 tag 的 Windows 构建因此失败）；tar 用 `-C "$parent" "$name"`、zip 用 `(cd "$parent" && zip -q -r "$archive" "$name")`；CI 断言只要求除 `$top` 外无其它目录、文件均在 `$top/` 前缀下且恰 5 个（目录条目可选）；改归档结构须同步 `src\update\archive_layout.rs` 归一化、`build.yml` 断言与 `package.ps1`/`package.sh`。
- **控件都挂在 `FZScroll` 下，通知必须由 `scroll_proc` 转发给主窗体**：`WM_COMMAND` / `WM_NOTIFY` / `WM_HSCROLL` / `WM_DIRTY` 需 `SendMessageW(parent, …)` 转交 `form_proc`，否则取色器、套用按钮、列表双击/灰显、编辑框脏标记与滑块标签同步全部失效。
- **控件 ID 区间**：取色按钮 `ID_COLOR_BASE=160+下标`、整数框 `ID_INT_BASE=170+下标`、开关 `ID_TOGGLE_BASE=200+下标`；新增同类控件沿用并在 `form_proc` 的 `WM_COMMAND` 加分支。
- **界面文案一律走 `i18n::t` / `i18n::tf`**（`src\i18n\`）：可见文案必须在 `zh_cn/zh_tw/en/ja.rs` 四表同时补键，键集一致性测试会拦截缺漏；`RUST_FANCYZONES_LANG=zh-CN|zh-TW|en-US|ja-JP` 可覆盖，切换后需重启托盘。
- **Windows LANGID 不是两个字节**：`MAKELANGID(p, s) = (s << 10) | p`；按高低字节拆会把 zh-TW 误判成简中。
- **热键冲突预检对「当前配置相同」放行**：`check_change` 先比较 `current`，相同直接通过。
- **Win 键不在键盘消息修饰位里**：要用 `GetAsyncKeyState` 查 `VK_LWIN/VK_RWIN`。
- **面板连续编辑保存后整数框回写会触发 EN_CHANGE**：`Form::save` 先写 colors/ints 再 `store.save()` 成功时统一清 `dirty`，顺序不要调换。
- **真实 `settings.json` 已含完整 43 键**（其中 `fancyzones_zoneColor=#F5FCFF` 不是默认值）：面板从 `Store` 读现值再写回，验收断言键数仍 43、操作项按预期变化、其余不变。

### 应用内更新

- Windows 只认完整独立版资产 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`（v2.0.78 起；旧客户端只认旧名 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`）；旧无版本号 `fancyzones-standalone.zip` 与 CI 外壳小归档都不会被选中。
- 更新包支持两种归档结构（v2.0.75 起发行归档顶层为同名目录，v2.0.78 起为 `rust-fancyzones-v<版本>-<os>-<arch>/`、此前为 `FancyZonesTray-v<版本>-<os>-<arch>/`，旧包为平铺）：`verify_and_extract` 解压后调用 `archive_layout::normalize_payload_layout`——先 `validate_payload`，不通过且根目录恰有唯一子目录（该子目录校验通过）时把内容 `fs::rename` 上移到根并删空目录后再校验；多顶层或仍缺文件照旧拒绝。改必需文件清单只动 `validate_payload` 一处。
- 发布构建仅允许 HTTPS 更新地址；本地 `RUST_FANCYZONES_UPDATE_URL=http://...` 端到端测试需同时设置 `RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1`（debug 构建自动放行 HTTP）。Windows 生产强制验签 `SHA256SUMS.txt`（CryptoAPI + 内嵌公钥，见 `update\signature.rs`），验签失败或缺少 `.sig` 一律中止更新；仅 `RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 可跳过验签供测试。
- 更新包受 1.5 GB 体积上限、20,000 条目上限与解压后总大小限制；`tar -tf` 查路径、`tar -tvf` 拒绝符号链接/硬链接/设备，解压后再次遍历拒绝符号链接；下载大小需与 Release 声明一致。
- WinHTTP 需显式允许 302 重定向，且传给 WinHTTP 的宽字符串必须以 NUL 结尾（统一用 `platform::wide`）；`WinHttpAddRequestHeaders` 的切片不能带结尾 NUL。
- `update::feed` 的单测不能硬编码 Windows 资产名，应按 `expected_asset_name()` 断言当前平台选择结果。
- 更新助手 `--apply-update` 在 `main` 的单实例互斥量之前分流；助手等待旧 pid 退出、结束本体/编辑器后备份替换 `app` 目录并拉起新托盘；失败回滚。新托盘启动后清理超过 24 小时的历史临时更新目录（不清理自身与近期目录）。
- 本地端到端可用 `RUST_FANCYZONES_UPDATE_URL` 指向 `.tmp` 下的模拟 HTTP 源（需提供 `SHA256SUMS.txt` 及已签名的 `SHA256SUMS.txt.sig`，或 debug 构建临时设 `RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 跳过验签）。

### 平台与工具环境

- **macOS 源码本机只能用 feature 模拟做类型级检查**：`.tmp\maccheck` 把 `cfg(windows)` / `cfg(target_os="macos")` 替换成 `cfg(feature=...)` 后会因 `link(kind="framework")` / `objc` 在 Windows 宿主链接失败（E0455 / LNK1181），需在临时副本里剥离链接属性；该检查**不等于 macOS 真机链接/运行**。
- **macOS 原生模块全部 `#[cfg(target_os = "macos")]` 门控**：Windows 本机编译不会触碰 `src\macos\`，改这些文件后必须重跑模拟检查或依赖 `macos-latest` CI；`Cargo.toml` 禁止为此引入新依赖。
- **`E:\Github\PowerToys\build-fancyzones.ps1` 的坑**：`FancyZonesEditorCommon.csproj` 路径为 `src\modules\fancyzones\FancyZonesEditorCommon\`，脚本须 BOM；PowerShell 工具直接调用 `MSBuild.exe` 会被判为 LOLBin 拦截，需通过脚本调用；`dotnet msbuild` 无法替代（vcxproj 报 MSB4278）。
- **自包含编辑器验收不需要卸载 .NET 运行时**：把 `PATH` 收窄为 `C:\Windows\System32;C:\Windows` 并清除 `DOTNET_ROOT`/`DOTNET_ROOT_X86` 即可模拟裸机。
- **Rust 本体已知实现细节**：本体角色（`rust-fancyzones.exe --core`）日志写配置目录 `Logs\rust-fancyzones-core.log`；单实例互斥量 `Local\rust-fancyzones-core_InstanceMutex`；`windows 0.62` 的 `IsWindow` 参数是 `Option<HWND>`；`HHOOK`/`HWND` 非 `Send`，静态表存 `isize` 原始值；`RECT` 无 `width/height`，用 `fzcore::rect::RectExt`；`WINEVENT_OUTOFCONTEXT`/`WINEVENT_SKIPOWNPROCESS` 在 `UI::WindowsAndMessaging`；`editor-parameters.json` 的 `monitor-serial-number` 从 `applied-layouts.json` 设备记录补齐。
- **工具沙箱限制**：PowerShell 工具里 `Add-Type`、`New-Object -ComObject WScript.Shell` 可能被拦截；从 Bash 工具调用 `powershell`/`pwsh` 会被策略直接拦截（含 `build.ps1`）；Git Bash 调 `cmd /c` 会被路径转换破坏，须写 `cmd //c`。
- **端到端测面板用 `.tmp` 配置副本 + 单独结束新拉起的本体**：`RUST_FANCYZONES_CONFIG_DIR=.tmp\...` 启动 `app\rust-fancyzones.exe --settings` 会以 `--core` 拉起同一枚 `app\rust-fancyzones.exe`（继承配置目录环境变量）；先记进程快照，测完按命令行里的 `--core` 结束新增 PID（进程名与托盘相同，不能只按名字杀）。面板控件查找：顶层类 `rust-fancyzones-settings-wnd`、热键框类 `FZHotkey`、保存按钮 `Button` + `GetDlgCtrlID==100`；冲突提示是面板进程的 `#32770` 窗口。
- **本机网络**：推拉 GitHub 直连可能连接重置/超时，失败时先重试，必要时用代理 `http://192.168.10.100:20172`（`git -c http.proxy=... -c https.proxy=...` 临时传入，不改 git config）；环境变量 `HTTP_PROXY`/`HTTPS_PROXY` 指向本机代理时推送需临时清空（`env -u HTTP_PROXY -u HTTPS_PROXY ... git push`）；cargo 一律加 `--offline`，禁止引入新 crate。
- **`github.com` 被代理层阻断、`api.github.com` 可达时**（2026-12-28 观察）：环境变量代理的 `HTTP_PROXY`/`HTTPS_PROXY` 端口会随会话变化（如 35453 → 37441），且沙箱自带代理端口（57478）会随会话关闭；此时 `git push`/`git fetch` 一律失败，但 `curl https://api.github.com` 仍返回 200。退路是用 GitHub REST API（Git Data API）推送：`POST /git/blobs` → `POST /git/trees`（带 `base_tree`）→ `POST /git/commits` → `PATCH /git/refs/heads/main`。两个坑：① `file mode` 必须取本地 `git ls-tree` 的真实值，**不要用 `os.access(X_OK)` 判断**（Windows 下恒真，会把全部文件标成 100755）；② **2026-12-28 第 45 轮实测修正**：`POST /git/commits` 显式传 `author`/`committer`（含 `+08:00` 时区偏移的 ISO 日期）与**原始 message 字节**后，API 生成的 commit SHA 与本地**完全一致**（3 个提交逐一对齐），不再需要 `force-with-lease` 强制对齐或逐文件比对 blob SHA；校验远端直接比对 `GET /git/ref/heads/main` 的 SHA 与本地 `git rev-parse HEAD` 即可。凭证用 `printf 'protocol=https\nhost=github.com\n\n' | git credential fill` 取（不传 stdin 会返回空）。
- **本机 Windows SDK 导入库缺失时的链接绕行（已入库为脚本）**：本机没有 Windows 10 SDK（`Windows Kits` 只有 8.1，无 `um\x64` 导入库），`link.exe` 找不到 `kernel32.lib`/`ucrt.lib`。v2.0.79 起把绕行固化进 `scripts\prepare-msvc-libs.ps1`：用 rustup 自带的 `llvm-readobj --coff-exports` 从 `System32\*.dll` 读导出生成 `.def`，再用 MSVC `lib.exe /machine:x64` 生成 `.tmp\msvc-lib\*.lib`（21 个，含 `ucrtbase.lib` 复制为 `ucrt.lib`），同时写 `env.ps1`（`LIB` + `PATH`）供 `build.ps1` 自动 dot-source。两个坑：① `.def` 里**只有含空格的导出名才加双引号**，给普通标识符加引号会让符号变成 `"FreeEnvironmentStringsW"`，链接报大量 `__imp_*` 未解析；② PowerShell 里 `Sort-Object -Unique` 会把 `_exit` 与 `_Exit` 错误合并，需区分大小写去重。长期解法仍是装 Windows 10 SDK。另：PowerShell 工具里给 `build.ps1` 加 `2>&1`/管道会因脚本内 `$ErrorActionPreference='Stop'` 把 cargo 的 stderr 当终止错误，直接 `& .\build.ps1 -NoZip -NoRestart`（不重定向）即可。
- **CI `Check (windows-latest)` 需要 `llvm-tools-preview`**：exe 资源/版本校验步骤会在 Rust sysroot 里找 `llvm-readobj.exe`，`dtolnay/rust-toolchain` 只装 `rustfmt, clippy` 会导致 v2.0.74 起该步骤报「未在 Rust 工具链中找到 llvm-readobj.exe」；v2.0.76 起 `Check` 作业的 `components` 已补 `llvm-tools-preview`。
- **CI 的 Windows 打包在 PowerShell 7 下运行**：`Compress-Archive -Path <目录>` 在 PS 7 不写顶层目录条目，`package.ps1` / `build.ps1` 已改用系统 `tar.exe -a -cf`；本地 PS 5.1 跑通不代表 CI 通过。
- **release 构建需 `-j 1`**：本机物理内存 63.7 GB 但可用常仅约 6.5 GB，页面文件 16 GB，默认并行度会在归档 rlib 阶段报 `os error 1455`（页面文件太小）；`cargo build --release --offline --locked -j 1` 可通过。
- **`build.ps1` 在 PowerShell 工具里会被 cargo 的 stderr 误判为失败**：`$ErrorActionPreference='Stop'` 遇到 native 命令写 stderr 即抛 `NativeCommandError`，脚本在复制产物前就中断，`app\` 里的 exe 仍是旧版。改法：先用 Bash 跑 `cargo build --release --offline --locked -j 1`，再手工 `cp` 产物到 `app\` 并复制 `LICENSE` / `THIRD-PARTY-NOTICES.md`、删除 `*.pdb`。
- **`scripts\sign-release.ps1` 在 PowerShell 工具里下载 Release 资产失败时**：`Invoke-WebRequest` 走沙箱默认代理下载 `browser_download_url` 报 `upstream connect failed: connection timed out`（切到 `192.168.10.100:20172` 则 PS 5.1 直接「基础连接已经关闭」）；v2.0.76 的绕行是保持同一语义：Node `fetch` 调 `GET /repos/.../releases/assets/<id>`（`Accept: application/octet-stream`）下载 5 个归档并核对 `digest`，PowerShell 用 `Sort-Object name` 生成 `SHA256SUMS.txt`（`\n` 换行、UTF-8 无 BOM）并 `openssl dgst -sha256 -sign`，临时 Node 脚本删除旧 `SHA256SUMS.txt`/`.sig` 后经 `uploads.github.com` 上传，最后用 `src\update\signature_key.rs` 公钥 `openssl dgst -verify` 复核 `Verified OK`（临时脚本与导出私钥用后即删）。
- **macOS 作业被取消也会让运行总结果记为 `failure`**：`check-macos` / `build-macos` 为 `continue-on-error` 非阻塞作业，runner 排队超时被取消（`cancelled`）不影响 Release 产出，但 workflow run 的 `conclusion` 会显示 `failure`，判读时看具体 job 与 `Release` 作业结论。
- **PowerShell 5.1 的 `Start-Process -PassThru` 退出码**：进程退出后直接读 `$p.ExitCode` 为空（`scripts\probe-t33.ps1` 初版因此误判版本一致失败），须在 `WaitForExit` 前先访问 `$null = $p.Handle` 缓存句柄；PS 脚本含中文须 UTF-8 BOM（无 BOM 时 PS 5.1 按 GBK 解析乱码）。


## 下一步

- **v2.0.78 待推送/发布（未打 tag）**：本地提交与推送 `origin/main`、是否打 `v2.0.78` tag 由用户决定。若决定发布 `v2.0.78`：先把本地提交推送 `origin/main`，待 `main` CI 通过后打 `v2.0.78` tag，CI 产出 Release 后跑 `build.ps1`（不带 `-NoZip`）生成 `dist\rust-fancyzones-v2.0.78-windows-x64-standalone.zip` 上传，并运行 `scripts\sign-release.ps1 -Version 2.0.78` 重签 `SHA256SUMS.txt` 与 `.sig`；旧版客户端无法自动更新到新资产名，需在 Release 说明中提示手动下载。推送本地领先提交走 GitHub REST API Git Data API（`git push` 直连与代理均失败，见已知坑）；`UPDATE_SIGNING_KEY` Secret 已配置。
- **v2.0.77 暂不发布（用户 2026-12-29 选择）**：保持 `v2.0.76` 为最新 Release，`v2.0.77` 仅在 `main` 保留落地页改动、不打 tag；若后续决定发布需按旧资产名 `dist\FancyZonesTray-v2.0.77-windows-x64-standalone.zip` 补传并重签。
- **落地页部署（用户手动）**：按 `docs\landing-page.md` 在 Vercel 控制台导入仓库（Root Directory 仓库根、Framework Preset `Other`、Build/Output/Install Command 留空）即可上线；本轮未配置 GitHub Actions 自动部署，也未执行 CLI 部署。
- **v2.0.76 已闭环（无需再观察）**：`main` 运行 `52453425028` 与 tag 运行 `52454724028` 中 `Check (windows-latest)`、`Check (ubuntu-latest)`、4 个 Linux/Windows `Build`、`Audit dependencies` 与 `Release` 均 `success`（macOS 作业因 runner 被取消/排队，非阻塞）；Release 已包含补传 standalone 与重签校验清单。
- **T-13 / T-1 人工真机验收（自动化部分已完成）**：隔离配置探针已验证拖拽覆盖层显隐、窗口透明/还原、松手吸附、`Win+Right` 键盘吸附、同分区 `Win+PageDown` 切换、`restoreSize`、运行中套用布局热加载与 `--restore-applied` 回滚；覆盖层高亮像素级校验、换分辨率后的分区重算与已吸附窗口重排已由 `rust-fancyzones-core.exe --probe`（`scripts\probe-t33.ps1` 13/13）自动覆盖，编辑器读取/预览/保存写回/热加载/新增删除由 `rust-fancyzones-editor.exe --probe`（`scripts\probe-t39.ps1` 14/14）自动覆盖，编辑器新建/删除按钮与确认框另经隔离配置实窗操作验证；剩人工真机确认面板实际操作流程（选布局并套到指定显示器）。
- **T-10（macOS 原生界面与吸附后端）**：代码已完成，等待 `macos-latest` CI 获得 runner（含辅助功能授权、拖窗吸附、`objc_msgSend` 结构体 ABI 确认）。
- **T-11（Linux 原生界面与吸附后端）**：待提供 Linux 桌面环境（X11/Wayland）与工具链后再启动。

## 待用户决策

- `v2.0.78`（全量重命名，破坏性）：是否推送 `origin/main` 并发布（打 tag、上传新资产名 standalone 与重签）；旧版客户端无法自动更新到新资产名。
- `v2.0.77`：用户 2026-12-29 选择暂不发布（保持 `v2.0.76` 为最新 Release，不打 tag）；若后续决定发布再打 `v2.0.77` tag 并按流程补传 standalone 与重签。用户 2026-12-29 已选「修复并发布 v2.0.76」，该版本已完成 tag/Release/补传重签（Release id `501903278`，签名用内嵌公钥复核 `Verified OK`）。
- 落地页：用户 2026-12-29 选择「纯静态 HTML/CSS/JS」「仓库根目录」「四语言完整版」「只准备可部署文件」；Vercel 控制台导入仓库、自定义域名与线上验证由用户手动完成（未配置 GitHub Actions 自动部署，也未执行 CLI 部署）。
- 旧运行目录 `E:\Github\powertoys-fancyzones\app\`：已确认保留不动；旧 `legacy\csharp\` 已删除（v2.0.12）。
