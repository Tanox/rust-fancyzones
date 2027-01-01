# 接力状态

给接手的执行者看：上轮停在哪、基线数字是多少、哪些坑已经踩过。逐轮历史只保留最近一轮，其余见 `CHANGELOG.md`、`docs\tasks-done.md` 与 `git log`。

## 上轮停在哪

**第 118 轮（2027-01-01，v2.0.137）**：修「安装更新版时无法覆盖正在运行的应用程序」。先实测确认 Windows 语义：给运行中的 exe **改名**可以（复制一个 `cmd.exe` 到临时目录跑起来，`Rename-Item` 成功），**覆盖或删除**它会失败（`The process cannot access the file ... being used by another process`）。旧实现只有一层 `rename(tmp, target)`，目标被占用即 `ERROR_ACCESS_DENIED` → 整次更新回滚，报「覆盖 rust-fancyzones.exe 失败」；触发条件是安装目录里还剩任一同映像进程（窗口类没建起来的本体、刚拉起的编辑器、旧托盘未完全退出）。改成三层：① `stop_old_instances` 先按窗口类杀，再用新增的 `platform::pids_in_dir`（按「映像位于安装目录」枚举）+ `wait::stop_dir_processes`（循环结束并复查 6s）兜底，返回残留 pid 写进失败回执；② `overwrite::replace_file` 改名覆盖被拒时走新增 `displaced_rename`：旧文件改名挪到 `<名字>.fzold`（唯一名，占用则 `.fzold-<pid>-<n>`）后放入新文件，任何一步失败还原旧名；③ 新增 `update/install_win_sweep.rs`（`.fznew`/`.fzold*` 清理），更新助手收尾调一次、托盘启动 4s 后 `cleanup_temp_later` 再调一次。门禁：fmt 0、clippy `-D warnings` 0、`cargo test` **429 passed / 0 failed / 1 ignored**（+4：`replace_file_displaces_running_image`（真实运行中的 cmd.exe 副本）、`replace_file_leaves_no_temp_for_normal_target`、`sweep_removes_update_leftovers_only`、`sweep_on_missing_dir_is_noop`）、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` **430/430**、`probe-t33` **22/22**、`probe-t39` **16/16**、`build.ps1 -NoRestart` 产出 **2.0.137**（1,085,952 字节）+ `dist\rust-fancyzones-v2.0.137-windows-x64-local.zip`。
**第 117 轮（2027-01-01，v2.0.136，纯文档）**：`d006755`（T-52 归档 + STATE 同步）推送完成，`main` 与远端同步。push 期间本机 DNS 仍把 `github.com` 解析到被污染地址（本轮见到 `205.251.194.8`、`20.6.7.17`），git 连续 6 次连接超时，靠重试直连才成功；顺带把 `.tmp\ghproxy.ps1` 从 PowerShell `TcpListener` 版改成 `Add-Type` 的 C# 版（`PinProxy`：白名单主机固定到已验证 IP、其余照常解析；两个坑：`Task.Run` 的脚本块里取不到 `$script:` 变量，`CONNECT` 行要 `Split(' ')` 取第二段而不是 `Substring(8)`）。CI：run `53130609185`（sha `d006755`）首次 attempt 里 11 个作业 success，只有 `Build (aarch64-apple-darwin)` 排队 15 分钟后被 GitHub 取消（macOS runner 无可用容量，queued 作业 15 分钟超时；`runner_name` 为空、没有任何 step 执行），整 run 判 failure；`POST /actions/runs/{id}/rerun-failed-jobs` 重跑 attempt 2 后 12 个作业全部 success，`Release` 与 `Attach macOS assets` 按预期 skipped（非 tag）。**结论：macOS 作业被取消与代码、工作流都无关，处置动作就是重跑失败作业。**
**第 116 轮（2027-01-01，v2.0.136）**：`v2.0.135` 首次真发版（tag → CI → Release）全链路跑通：6 个构建目标全 success、`Release` 成功产出 4 个归档 + `SHA256SUMS.txt` + `.sig`，但 `attach-macos` 在 `Upload macOS assets to release` 步骤失败——`gh release upload` 没带 `--repo`，而该作业刻意不 checkout 源码，`gh` 找不到 git 上下文报 `fatal: not a git repository`。**这就是 T-52 的真正原因（此前一直归因为「缺 macOS runner」）**：两个 macOS 构建本身一直是 successful，只是补挂那一步的 `gh` 调用缺仓库参数。修法：给该步骤补 `--repo "${{ github.repository }}"` 与 `GH_REPO` 环境变量，两个 `gh` 调用都不再依赖工作目录。`v2.0.135` 的 Release 保持原样（代码无缺陷，只是资产缺两个 macOS zip）；`v2.0.136` 用于验证修复，预期成为第一个完整发布 6 归档 + 重签清单的版本。另：`UPDATE_SIGNING_KEY` secret 已确认存在（`Sign checksums` 在 2.0.135 已成功）。
**第 115 轮（2027-01-01，v2.0.134 → 2.0.135，已发布）**：把 2.0.133 push 上远端后，CI 三个 `Check` 作业全在 `Test` 失败（此前 `v2.0.81`–`v2.0.133` 从未 push，CI 从没跑到过）。从作业日志定位到两个真实缺陷并修掉：① **`rsa_math::pow_mod` 指数位序错**——用「乘后平方」形式却按最高位优先遍历（`2^13 mod 1000` 算成 136 而非 192），Windows 走 CryptoAPI 不受影响，macOS/Linux 客户端的更新验签因此**恒定失败**、自更新被彻底卡死；改为 `exponent.iter().rev()` + `0..8` 从最低位开始，补 2 项单测。② **纯 Rust 验签在 Windows 测试构建下根本不编译**（三个模块原 `#[cfg(not(windows))]`，本地测试覆盖不到），改 `#[cfg(any(not(windows), test))]` + `#[cfg_attr(windows, allow(dead_code))]`，新增真实签名向量回归（篡改内容 / 翻转首字节 / 截短签名三种否定用例）。③ 顺带修 CI 偶发失败：`install_win_tests.rs` 多测试并发在 `%TEMP%\rust-fancyzones-update` 下建目录，Windows std `create_dir_all` 并发同一路径会返回 `ERROR_ALREADY_EXISTS`（os 183），改统一 `ensure_dir`（已存在视为成功 + 瞬时错误重试 8 次），`cleanup` 不再删共享临时根。门禁：fmt / clippy `-D warnings` / `cargo test` **425 passed / 0 failed / 1 ignored**（+4）、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` **426/426**、`probe-t33` **22/22**、`probe-t39` **16/16**、`build.ps1` 产出 2.0.134（1,082,368 字节）+ `-local.zip`。另：本机 DNS 对 `github.com` 间歇返回被污染地址（`20.247.166.64` / `198.51.44.8` 等），git/curl 直连会超时，重试或固定到 `20.205.243.166` 才能 push；`gh` 未安装，查 CI 用 `git credential fill` 取已存 PAT 走 REST API。
**第 114 轮（2027-01-01，v2.0.133）**：按用户指令把构建权威来源统一到 GitHub Actions，并审查唯一工作流 `.github\workflows\build.yml`。修掉三处真问题：① `build` 原 `needs: version`，门禁失败也白跑 4 条 release 构建 → 改 `needs: [version, check]`；② `audit` 注释写「不阻塞发布」而 `release.needs` 实际含 `audit`，改为如实描述（审计失败阻塞发布）；③ debug 二进制有 `--version` 校验而 release 产物没有 → 新增 Windows x64（`Start-Process -RedirectStandardOutput`，GUI 子系统直接捕获得空串）/ Linux x64 / macOS arm64（仅 `aarch64-apple-darwin`，x86_64 需 Rosetta 故跳过）三步自检。另补 `release` 的 `Verify checksum coverage`（条目数 == 归档数）与 `attach-macos` 合并重算后的同款断言；门禁脚本新增 **G8**（`index.html` 引用的 17 个 `landing/` 资源存在 + 四语言各 198 键键集一致 + 空键/重复键检查，负向验证删 `zh-tw` 的 `nav.features` 如期 FAIL）；本地 `build.ps1` 包名改 `-local.zip` 并注明「发布走 CI，勿上传本包」，`README.md` / `AGENTS.md` / `docs\release-process.md` / `docs\testing.md` / `docs\architecture.md` 同步。门禁：fmt / clippy `-D warnings` / `cargo test` **421 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（408 个 `.rs`）、`check-test-parity` **422/422**、`probe-t33` **22/22**、`probe-t39` **16/16**、`build.ps1` 产出 **2.0.133**（1,082,368 字节）+ `dist\rust-fancyzones-v2.0.133-windows-x64-local.zip`。YAML 结构用 PyYAML 校验（本机默认无 PyYAML，需 `pip install pyyaml`）。有意未做：MSRV 守卫（`rust-version = 1.88` 无工具链可验，勿盲加 job 首次即红）。
**第 113 轮（2027-01-01，v2.0.132）**：T-92 剩余待排期项里的「配置轮询预筛 / 配置写层加固 / 窗口类冒充防护」三项。`fzcore/watch.rs` 指纹改三级缓存 `Stamp{len, mtime, hash}`，元数据未变直接复用不读盘不算哈希，同内容重写不触发重载（+2 测试）；`store_io.rs` 临时文件改 `create_new` + `sync_all`，序号残留清掉重试一次；`platform/mod.rs::env_config_dir_from` 只接受非空绝对路径，三平台统一调用（+1 测试）；`platform/win_role_process.rs::hwnd_by_class` 校验窗口所属进程映像必须是本程序（`process_image_path` 提为 `pub(crate)`），查不到映像按自身处理，新增 `win_role_process_tests.rs`（+1 测试）。门禁：fmt / clippy `-D warnings` / `cargo test` **421 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G7 全 PASS**（408 个 `.rs` 最大 200 行、256 处 `#[path]`、版本 2.0.132）、`check-test-parity` **422/422**、`probe-t33` **22/22**、`probe-t39` **16/16**、`build.ps1` 产出 **2.0.132** exe。注意：2.0.131 由并行会话占用但 CHANGELOG 尚未有小节，本轮按最小 +1 直接升 2.0.132。
**第 112 轮（2026-12-31，v2.0.130）**：T-92 全面审查修复（全量 P1 + P2 去重 + 文档/BOM/门禁）。代码与版本见 `259435e`（65 文件），本轮补齐超长文件拆分、文档、脚本容错与构建产物。A 组：备份恢复新增文件回滚改删除、`.restore.bak` 失败回滚更早已写文件、预检 skipped 计数对齐（新增 `backup_restore_tests_add.rs` 2 项，修正 `applied` 语义断言为 `(1, 1)`）；提权气泡 `Box` 泄漏回收与保存失败保留气泡；更新覆盖还原失败项并入回执、旧版重启失败不再静默；寻找鼠标光标自愈前置与探针画布判空；网格行列 clamp 256、注册表值 4096 上限、编辑器参数等待 5000ms、CLI `--get` 布尔默认值对齐面板；仓库门禁新增 G6（脚本 UTF-8 BOM）/G7（README 版本一致）并给两个脚本补 BOM。B 组：覆盖层画刷/字体缓存与高亮集合加速、虚拟桌面 GUID 500ms TTL 缓存与 COM 对象线程局部复用。C 组：`platform::{set_text, window_text}`、`w32::clamp_scroll`/`WS_TABSTOP`、`fzcore::window_enum::top_level_windows`、`draw_util` 字体族常量等去重，十语言新增 `update_remote_newer` 与 29 开关 + 2 下拉守卫单测；`Cargo.toml` 两个 `windows` feature 实测为 `WriteFile` 与 `PropVariant*` 所需，不能删。D 组：超长 `tests.rs`/`windows.rs` 拆为 `i18n/tests_remote.rs`/`platform/windows_text.rs`，文档同步 2.0.130，T-92 未覆盖项登记在 `docs/TASKS.md`。门禁：fmt / clippy `-D warnings` / `cargo test` **417 passed / 0 failed / 1 ignored**、Linux-gnu 与 Apple-darwin 跨目标 clippy 均 0、`check-repo-gates` **G1–G7 全 PASS**（407 个 `.rs` 最大 200 行、9 个脚本带 BOM、版本 2.0.130）、`check-test-parity` **418/418 PASS**、`build.ps1 -NoRestart` 产出 **2.0.130** exe。
**第 111 轮（2026-12-31，v2.0.129）**：把「寻找鼠标指针」完全对齐 macOS「摇动鼠标指针以定位」。核对 Apple 支持文档与外部说明的可核实事实：快速左右晃动 → 指针**暂时变大**、**停止移动后**缩回、默认开启、**没有**倍率/时长/光晕等可调项（来源见新增 `docs\find-my-mouse.md`）。动画模型由「固定总时长 800ms 的放大→停留→淡出」改为**移动驱动**：晃动成立后 0.12s 三次缓出放大到目标倍率（无回弹、无淡入、全程不透明）→ 指针继续移动就一直保持（钩子每条跟随消息把「静止截止」推到 `now+idle`）→ 静止 250ms 后用 0.26s 平滑缩回并交还系统光标；缩回途中再移动从当前倍率重新放大、不回跳。默认手感改为 macOS：`find_my_mouse_zoom` 240→**300**、`find_my_mouse_duration` 语义由「动画总时长 400–1600」改为「静止判定 100–800」且默认 800→**250**、`find_my_mouse_glow` 默认开→**关**；十语言更新「静止判定（ms）」标签与提示文案。`find_mouse_anim.rs` 重写为 `Grow→Full(续期)→Shrink`（`touch`/`finish`/`tick`，删 `HOLD_MS`/`FADE_MS`/`ease_out_back`），`Timing{grow,shrink,idle}+from_idle`，`params_from(zoom,idle,glow)`，`session.restart→shake`、`follow` 兼续期，保持阶段帧不变时跳过重绘，`probe_find_mouse` 时间轴探针改为断言「峰值=目标倍率、保持不衰减、静止后缩回并 done」。门禁：fmt / clippy `-D warnings` / `cargo test` **406 passed / 0 failed / 1 ignored**、`check-repo-gates` G1–G5 全 PASS（403 个 .rs，最大 200 行）、`check-test-parity` **407/407**、`build.ps1 -NoZip` 零告警产出 **2.0.129** 并重启托盘。实机验证：`.tmp\fzshake3.ps1` 用 `SendInput` 合成晃动并按 100ms 步进抓帧（`.tmp\fzmouse2\t000..t1300.png`）——t000–t400 保持约 3 倍放大、t500–t600 平滑缩回、t700 起覆盖层收起；（`CopyFromScreen` 不包含系统光标，所以收起后的帧里「看不到光标」是取证假象，不是光标丢失）。`--set` 与面板显示同步：高级页「其它」显示「放大倍数（%）/ 静止判定（ms）」与关闭态光晕开关。
**第 110 轮（2026-12-31，v2.0.128）**：设置面板可读性与编辑器版面（T-88e，源自 `docs\product-ui-review.md`）。页结构改单列（每页每行一个分组：常规 = 拖动与吸附/窗口行为/启动/界面语言），开关行 36→50、行距 40→54、窗口 660×760，标题与说明整块垂直居中、说明改折行 → 17 条说明不再出现「…」；内容不足一屏的页面把剩余高度均摊到上下留白与分组间距（上限 44px），修掉页底 60–120px 死白；「目标显示器」由常开列表框改 `COMBOBOX` 下拉并与套用按钮同行；底栏只留「打开配置文件/保存并生效/关闭」，「检查更新」移到关于页卡片第三枚按钮；颜色行标签 170、色块 30×24、取色按钮 96×26，整数框 80，枚举下拉 300；布局列表列宽 220/140/220；编辑器状态/帮助文字改按钮行下方通栏；编辑器热键拉起失败（写参数失败或起不来）由静默日志改成 `MessageBoxW` 提示。另加 `RUST_FANCYZONES_TAB=0..4` 诊断入口指定初始页。`ui_form_layout.rs` 超出 200 行，均摊计算拆到新增 `ui_form_layout_fill.rs`。门禁：fmt / clippy `-D warnings` / `cargo test` **408 passed / 0 failed / 1 ignored**、`check-repo-gates` G1–G5 全 PASS（403 个 .rs，最大 200 行）、`check-test-parity` 409/409、`build.ps1 -NoZip` 零告警产出 2.0.128 并重启托盘；五页与编辑器均用真实屏幕截图核对（关于页 `v4-a.png` 的空白是 `PrintWindow` 不触发自绘窗口 `WM_PAINT` 的假象，屏幕截图里卡片与按钮正常，徽标已是 v2.0.128）。
**第 109 轮（2026-12-31，v2.0.127）**：修覆盖层蓝块闪烁。根因是色键分层窗口每次更新都重设分层属性、`SetWindowPos(SWP_SHOWWINDOW)` 且异步标脏，逐笔 GDI 绘制会漏出中间帧。改为：`overlay_present.rs` 按窗口缓存 alpha/rect，值不变不重设；位置尺寸不变不重设；呈现后 `RedrawWindow(RDW_INVALIDATE|RDW_UPDATENOW|RDW_NOERASE)` 同步画完；`overlay_paint.rs` 增加与客户区等大的内存位图（双缓冲、尺寸变化重建、`WM_DESTROY` 释放），整幅一次 `BitBlt`；`Payload`/`Preview`/`ZoneStyle` 参与相等比较，内容未变完全不重画（同一分区连续悬停、跨屏刷新零重绘）。顺带修上一提交引入的 `tray_menu_lang` 单测（把「跟随系统」ID 当成空档）与 `clippy::assertions_on_constants`。门禁：`cargo test` **381 passed**、fmt/clippy 零告警、`--core --probe` 7/7（覆盖层像素与坐标换算全过）、`build.ps1` 产出 2.0.127 并重启托盘。
**第 108 轮（2026-12-31，v2.0.126）**：检查更新改为原地覆盖已安装程序。确认更新后不再把新版复制到安装目录同级的 `.rust-fancyzones-new-<pid>`、也不做目录改名交换：解压产物暂存到 `%TEMP%\rust-fancyzones-update\work-<pid>\payload`，更新助手等旧托盘与本体/编辑器退出后把将被替换的旧文件备份到 `work-<pid>\backup`，再逐个「复制成 `<名字>.fznew` → 改名覆盖」写进安装目录并原路径启动新 exe；旧目录里更新包没有的文件保持原样，安装目录同级不再残留 `.rust-fancyzones-*`。任一文件失败按备份回滚全部已覆盖文件并启旧版；新版起不来先还原再启旧版。失败原因写 `%TEMP%\rust-fancyzones-update\apply-result.txt`，重启后托盘在 3 秒定时检查里读一次并气泡提示「更新失败：<原因>」。新增 `install_win_stage.rs` / `install_win_wait.rs` / `install_win_overwrite.rs` / `apply_result.rs`，`install_win.rs` 收敛为编排层，`helper_args.rs` 改为校验「新版目录 = 工作目录下 payload」。门禁：`cargo test` **376 passed**（+5）、fmt/clippy 零告警、G1–G5 PASS、测试对账 377/377、`build.ps1` 产出 2.0.126。
**第 107 轮（2026-12-31，v2.0.125）**：寻找鼠标指针的可调项落地。新增三个设置键 `find_my_mouse_zoom`（150–500%，默认 240）、`find_my_mouse_duration`（400–1600ms，默认 800，按 3:9:4 拆放大/停留/淡出）、`find_my_mouse_glow`（默认开），全部进 `--set` 白名单（`SETTINGS_KEYS` 45→48、`BOOL_KEYS` 28→29、`INT_KEYS` 6→8），面板「高级 → 其它」重排为「4 个开关 + 重叠算法下拉 + 并排两个数值行」，分组高 186→238（高级页 574 ≤ 577）。动画改可配置：新增 `find_mouse_timing.rs`（`Timing::from_total` 三阶段拆分 + `render_scale`）与 `find_mouse_params.rs`（由三设置值派生 `Params`），`Timeline::configured(now, max_scale, timing)` 取代写死常量；`paint::compose` 增加 `glow` 形参，关闭时跳过径向光晕。四语言各 +4 词条（仍各 200 行，压缩两处短词条行腾位）、`TIPS` 28→29。门禁：`cargo test` 359 passed、fmt/clippy 零告警、G1–G5 PASS、测试对账 PASS、`build.ps1` 产出 2.0.125。

**第 106 轮（2026-12-31，v2.0.124）**：修 Vercel 部署失败。仓库根有 `Cargo.toml`，Vercel 框架探测把项目判成 Rust 并执行 `cargo metadata`，但 `.vercelignore` 只上传 `index.html` + `landing/`，`Cargo.toml` 不在产物里 → `could not find Cargo.toml in /vercel/build`。`vercel.json` 增加 `"framework": null`（Vercel 文档明确该值等价于 Framework Preset 选「Other」），静态预设覆盖自动探测，不再触发 cargo 步骤；`docs\landing-page.md` 同步说明。门禁复核：352 passed、G1–G5 PASS、构建 2.0.124 通过。

**第 105 轮（2026-12-31，v2.0.123）**：T-90 收尾（H1–H5 全关闭）。新增 `scripts\check-test-parity.ps1` 测试对账门禁——自建 `lib.rs`/`main.rs` 的 mod 树，未挂载但含 `#[test]` 的文件直接 FAIL，按 `#[cfg(...)]` 跳过本机不编译模块，其余每个 `#[test]` 都必须在 `cargo test -- --list` 里（实测 353/353 对得上，删行负向验证如期 FAIL）；已接入 CI `Check (Windows)` 与 `docs\testing.md`。H2–H5 复核确认早已落地（CI 探针+仓库门禁、编辑器参数同步协议、写盘同锁与逆序回滚、`AtomicHwnd` + 监听线程 join）。门禁全绿：`cargo test` 352 passed、`check-repo-gates` G1–G5 PASS、`check-test-parity` PASS、两探针 16/16 与 17/17、`build.ps1` 成功（2.0.123）。**下一步候选**：T-88d 面板信息架构，或审查报告里的中 12 / 低 15 项。

**上一轮（第 104 轮，2026-12-31，v2.0.122）**：T-88c 布局编辑器卡片化落地——编辑器左侧文本列表换成自绘卡片网格（模板段 6 张卡单击新建 + 自定义段缩略图/名称/默认徽标，选中、双击或 Enter 套用、方向键与滚轮导航、Delete 删、DPI 变更重算、新探针项「编辑器卡片布局与缩略图」）。规格归档在 `.spec-flow\archive\editor-cards\`。已完成 T-88c 条目见 `docs\tasks-done.md`。

**上一轮（第 103 轮，2026-12-30）**：文档整理（与并行会话共用 v2.0.119，纯文档，未改 Rust 源码）。改动：`docs\TASKS.md` 只保留未完成（T-88 后续批次，待排期）/ 受阻（T-52 / T-10 / T-1 / T-11）/ 明确不做，去掉与归档重复的「已完成」区；T-89、T-88 第一批、T-87 三条已完成条目逐字节迁入 `docs\tasks-done.md` 顶部（T-86 两处各有一份，去重保留归档侧）；`docs\tasks-done.md` 的「历史完成摘要」由一整段改写为逐条列表（46 条）；`docs\STATE.md` 精简为最近一轮 + 刷新里程碑 / 当前状态 / 基线数字 / 下一步 / 待用户决策，删除已过时的 2.0.8x 基线与重复条目。版本保持 `2.0.119`（并行会话已先升至 2.0.119，本轮不重复升版）；`CHANGELOG.md` 的 `[2.0.119]` 由并行会话写入，本轮不认领该提交的代码改动。


## 里程碑摘要

| 版本 | 摘要 |
|---|---|
| v1.0.x | 从 PowerToys 源码单独构建本体；C#/WinForms 托盘外壳；许可合规（纯 MIT + `THIRD-PARTY-NOTICES.md`） |
| v2.0.x | 外壳重写为 Rust + 原生 Win32（`windows 0.62` + `serde_json`，无 .NET）；布局套用与热加载；四语言；补齐设置项 |
| v2.0.8–v2.0.28 | 多平台分层（`platform\` / `backend\` / `cross_platform.rs`）与 macOS 原生实现；CI 构建发布；编辑器 self-contained；应用内更新（`src\update\`） |
| v2.0.33–v2.0.39 | Rust 本体 `FancyZonesCore.exe`（`src\fzcore\`）；多标签页设置面板；源码模块拆分（共享 lib，全仓库 ≤200 行） |
| v2.0.40–v2.0.46 | P0/P1/P2 加固（模态重入守卫、键盘钩子异步化、热加载内容指纹、滑块子类化、`--set` 43 键白名单、curl 协议限制、更新包 TOCTOU、`WM_DISPLAYCHANGE`）；面板悬浮提示 |
| v2.0.47–v2.0.49 | T-18 更新验签与验签演练固化；文档/文件/代码精简 |
| v2.0.50 | 全项目审查 P0+P1 修复：信任策略收口（禁环境变量绕过/禁摘要回退）、私钥 ACL 收紧、拖拽无锁与钩子快照、渲染缓存、设置开关消费、演练镜像稳定化 |
| v2.0.51 | 审查 P2 修复：钩子自动重复过滤与键位口径、环形窗口切换、吸附不抢焦点、分区外恢复、网格/绑定严格解析与回滚、CLI 类型校验、更新助手与托盘资源清理 |
| v2.0.52 | 审查 P3 修复：tar 仅信任 System32、`fzcore` 可见性收敛与死代码清理、长函数拆分、滚轮子控件转发、CI audit 阻塞发布 |
| v2.0.53–v2.0.56 | 新增 `docs\release-process.md` 与 `docs\troubleshooting.md`；v2.0.54 补齐漏写的 CHANGELOG 小节并校正基线；v2.0.56 修复 Linux/macOS 目标编译失败，CI 的 `Check (ubuntu-latest)` 与两个 Linux Build 恢复 `success` |
| v2.0.57 | 新增 `scripts\signing-key.ps1`：签名私钥改用 DPAPI 加密保管到 `%USERPROFILE%\.secrets\update-signing-key.dpapi`，提供保存 / 导出 / 复制到剪贴板 / 查看四个操作 |
| v2.0.58–v2.0.62 | T-32：11 个未消费设置键全部实现——布局名标签（7 键，独立分层标签窗口 + 九宫格 0–8）、切换时闪现分区、吸附后取消圆角、新窗口策略 2 键；面板「未实现」标记移除 |
| v2.0.63 | 拆分 T-32 推过 200 行的三个文件（`commands.rs` / `drag.rs` / `app_runtime.rs` → `commands_cycle.rs` / `drag_move.rs` / `app_log.rs` / `app_reapply.rs`），纯等价搬迁 |
| v2.0.64 | README 按 v2.0.63 当前状态校正（T-34，纯文档） |
| v2.0.65 | 应用图标（T-35）：`assets\app.ico` + `build.rs`/`build\icon_obj.rs`/`build\coff.rs` 无 `rc.exe` 嵌入 ICON/GROUP_ICON/MANIFEST 资源；`--settings` 转发给运行中托盘（T-36） |
| v2.0.66 | 托盘图标改用内嵌资源（T-37）；`build\version_info.rs` 嵌入 RT_VERSION 版本信息；README 换 4 张标签页截图 |
| v2.0.67 | `--probe` 自动化探针与 `scripts\probe-t33.ps1`（T-33）；修复 `WM_DISPLAYCHANGE` 重排开关与覆盖层客户区坐标换算；CI 资源/版本校验与头图（T-38） |
| v2.0.68 | T-33 收尾：探针测试窗口改不遮挡桌面的工具窗口（160×100）；拆 `probe_window_win.rs`；`probe-t33.ps1` 补 `$null = $p.Handle` 修复 PS 5.1 退出码读取 |
| v2.0.69–v2.0.71 | T-39 Rust 原生布局编辑器最小闭环：新增 `src\editor*.rs`（数据层/预览/窗口/命令/`--probe`）与 `probe-t39.ps1`；v2.0.71 补齐编译修复并接入 build/CI |
| v2.0.72 | T-40 设置面板「启动」分组开机自启开关（`ui_form_autostart.rs`，`Startup\FancyZones.lnk` 为唯一事实源、不写 `settings.json`）；`shortcut::plan/apply` 统一自启判断 |
| v2.0.73 | T-41 更新校验切到 `FancyZonesEditor.exe` 并重签演练夹具；`fzcore::editor` 移除旧 WPF 回退；`build.ps1` 删 `-RuntimeSource` 并白名单清理 `app\`；`THIRD-PARTY-NOTICES.md` 重写；面板截图以 v2.0.73 重拍 |
| v2.0.74 | T-42 原生编辑器新建/删除布局（2×2 模板、v4 GUID、删除确认、四语言 8 词条、第 5 项探针）；T-43 README 头图更新；T-44 `smoke-p2.ps1` / `package.ps1` / CI 断言 `app\` 与归档文件白名单 |
| v2.0.75 | T-45 发行归档嵌套同名顶层目录、更新器 `normalize_payload_layout` 兼容平铺与嵌套；T-46 设置面板默认 660×700、常规页双列并排、四页免滚动（`ui_metrics.rs` / `ui_open_size.rs`） |
| v2.0.76 | T-47 修复 Windows 归档顶层目录：`build.ps1` / `package.ps1` 改用系统 `tar.exe -a -cf`；CI `Check` 补 `llvm-tools-preview`；删除失败的 `v2.0.75` tag，改发 `v2.0.76` |
| v2.0.77 | T-48 应用落地页（纯静态/Vercel）：根 `index.html` + `landing\`（CSS、`i18n.js`、四语言字典）+ `vercel.json` + `.vercelignore` + `docs\landing-page.md` |
| v2.0.78 | T-49 全量重命名为 `rust-fancyzones`：包/库/二进制、归档名、更新器资产名与助手、互斥量/窗口类/日志/自启快捷方式、`RUST_FANCYZONES_*` 环境变量、文档/CI/脚本同步；配置目录与 `fancyzones_*` 键不变 |
| v2.0.79 | T-50/T-51：单文件三角色（`--core` / `--editor`）修复与 CI 直产 standalone；`scripts\package.sh` 修复全角括号变量；`build-macos` 串行化 + `Attach macOS assets`；发布 v2.0.79（6 资产，macOS 缺 runner 记 T-52） |
| v2.0.80 | T-53 全仓审查修 7 处缺陷（CI 资产门禁、`attach-macos` 误启动、`-CleanTmp` 保留 msvc-lib、`build.ps1` 加 `--locked` 等）；发布 **v2.0.80**（当前最新 GitHub Release，6 资产） |
| v2.0.81–v2.0.83 | T-54 归档顶层目录固定 `rust-fancyzones/` 并修更新器同名冲突；T-55 仓库地址迁移 `sutchan/rust-fancyzones`；T-56 README 重写；T-57 对齐上游旋转模式 / 4 个热键框 / 43 键消费 / 编辑器+CLI 快速布局热键 |
| v2.0.84–v2.0.90 | T-58 上游比对并修新窗口消息号冲突；T-59 跨平台 clippy；T-60 Vercel 排查文档；T-61 `PROMPT.md`；T-62/64 落地页主题与对比度；T-63/65 跨屏分区、命中算法、应用分区历史、键盘吸附对齐；T-66 虚拟桌面 / AUMID / 窗口属性持久化；T-67 排序键 + 配置事件热加载；T-68 旋转预览；T-69 默认布局回退；T-70 `RemoveAppLastZone` |
| v2.0.91–v2.0.102 | 编辑器补齐：模板菜单（T-71）、旋转预览完整绘制（T-72）、高对比度主题（T-73）、Chromium 合并标签页（T-74）、提权窗口拖拽提示（T-75）、网格单元格编辑（T-76）、键盘前景门控（T-77）、关于页自绘卡片（T-78） |
| v2.0.103–v2.0.114 | 快速切换细节（T-79）、画布布局编辑（T-80）、默认布局可视管理（T-81）、编辑器 `--probe` 写回校验（T-82/83）、画布八向缩放 + 磁吸 + 网格调比例（T-84）、编辑器热键即时录制（T-85）、任务文档归档（tasks-done.md）、提权警告开关与气泡「不再提示」（T-86） |
| v2.0.115–v2.0.118 | 编辑器预览双缓冲 + 托盘双击改开设置（v2.0.115）；T-87 上游逐模块比对 9 项稳定性修复（v2.0.116）；T-88 第一批：28 个行为开关改自绘开关 + 行内说明、两个枚举改下拉、面板「备份与恢复」移入关于页（v2.0.117）；T-89 寻找鼠标指针（v2.0.118） |
| v2.0.119 | 并行会话：备份/恢复功能修复（写层并发、TOCTOU、COM 释放、恢复后 UI 回显）；文档整理：TASKS/tasks-done 职责分离、STATE 精简（本轮，纯文档） |

## 当前状态

- 版本：`Cargo.toml` / `Cargo.lock` = `2.0.137`（`app.manifest` = `2.0.137.0`）；`app\rust-fancyzones.exe` 已是 v2.0.137 构建产物（1,085,952 字节）。
- 工作区：本轮改动＝`src\platform\win_role_process.rs`（新增 `pids_in_dir`）、`src\update\install_win.rs`、`src\update\install_win_wait.rs`、`src\update\install_win_overwrite.rs`、`src\update\workdir.rs`、新增 `src\update\install_win_sweep.rs` / `install_win_sweep_tests.rs`、`src\update\install_win_overwrite_tests.rs`；另含 `Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md` / `CHANGELOG.md` / 本轮 `docs\`。续做前先 `git status` / `git log`，勿回退或覆盖他人改动，提交时只 `git add` 自己的文件。
- 远端：最新 tag 与 GitHub Release 均为 **`v2.0.136`**（2027-01-01，**8 个资产**：Windows x64/arm64、Linux x64/arm64、**macOS x64/arm64** 共 6 个归档 + `SHA256SUMS.txt` + `.sig`）；`main` 与远端同步，发布资产只由 CI 产出。
- 任务盘点：`docs\TASKS.md` 未完成 1 项（T-88 后续批次仅剩 T-88d 面板信息架构，待排期）；受阻 3 项：T-10（macOS 真机验收）、T-1（面板套用布局人工真机确认）、T-11（Linux 待桌面环境）；T-52 已于 v2.0.136 关闭（首个 6 归档完整发布）。已完成条目统一在 `docs\tasks-done.md`（T-90 已于 v2.0.123 关闭）。
- 已知缺失：macOS 归档已随 `v2.0.136` 正常发布；T-52 的真因是 `gh release upload` 缺 `--repo`（不是缺 macOS runner）；本机仍缺 Windows SDK 导入库（靠 `.tmp\msvc-lib` 绕行）。

## 基线数字（下一轮开工前对照）

| 项 | 值 |
|---|---|
| 构建 | 最近一次成功构建为 v2.0.137：`build.ps1`（`cargo build --release --locked --offline`；本机缺 SDK 导入库时先跑 `scripts\prepare-msvc-libs.ps1`，`build.ps1` 自动 dot-source `.tmp\msvc-lib\env.ps1`）：`app\` 3 个文件，`rust-fancyzones.exe` **1,085,952 字节**（v2.0.137） |
| 落地页 | 仓库根 `index.html` + `landing\`（5 CSS + `theme.js` + `i18n.js` + 四语言字典各 198 键 + 资源），`vercel.json` + `.vercelignore` 静态部署配置；无构建步骤；`hero.statExeValue` 为 1 |
| 归档结构 | 顶层目录固定为 `rust-fancyzones/`（v2.0.81 起）；Windows 归档内 3 个文件：`rust-fancyzones.exe` + `LICENSE` + `THIRD-PARTY-NOTICES.md`；macOS/Linux 归档内 `rust-fancyzones` + 两份许可；更新器 `update\archive_layout.rs::normalize_payload_layout` 兼容平铺、旧同名目录与顶层目录同名内部二进制 |
| 可执行文件 | `app\rust-fancyzones.exe` 1,085,952 字节（v2.0.137 产物）：无参数=托盘、`--core`=吸附本体（含 `--probe`）、`--editor`=原生布局编辑器，三个角色同一文件；含图标/版本/清单资源与 `--settings` 转发，不需要 .NET 运行时 |
| 旧产物（不再产生） | `rust-fancyzones-core.exe` / `rust-fancyzones-editor.exe`（单文件合并前产物）与旧 C# WPF 编辑器均已移除；`app\` 里若残留会被 `build.ps1` 白名单清掉 |
| 源码规模 | 本轮实测（2026-12-31）：`src\` **408 个 `.rs`**，**无文件超过 200 行**（贴边 200：`editor_cards_input.rs`、`editor_cards_paint.rs`、`i18n` 四文件、`ui_toggle.rs`、`fzcore\desktop.rs`、`fzcore\window_move.rs` 等）；构建脚本 `build.rs` + `build\coff.rs` + `build\icon_obj.rs` + `build\version_info.rs`（不属 `src\`）；唯一入口 `lib.rs` + `entry.rs` + `role.rs` + `main.rs` |
| 面板结构 | 默认窗口 660×760（`ui_metrics.rs`；`ui_open_size.rs` 按 DPI 缩放、工作区钳制最小高 320 并居中）；**5 个标签页**（常规 / 布局 / 外观 / 高级 / 关于）、**13 个分组框**（`GROUP_HEIGHTS[13]`）；自 v2.0.128 起**每页每行一个分组**（单列），常规页自上而下「拖动与吸附 / 窗口行为 / 启动 / 界面语言」，开关说明整段折行不再截断（「常规」有意超出 1–2 屏靠滚动）；页面内容不足一屏时把多余高度均摊到留白与组间距（`GAP_FILL_MAX=44`）；「备份与恢复」在「关于」页；其余四页内容高 ≤ 可视 637（`ui_metrics` 守门单测） |
| 面板控件 | 28 个自绘行为开关（`BS_OWNERDRAW`，`ui_toggle.rs`）+ 1 个开机自启自绘开关（不写入 `settings.json`）+ 2 个下拉框（重叠算法 4 项 / 布局名标签 7 项，`ui_combo.rs`）+ 6 个颜色取色器 + 5 个整数输入 + 滑块 / 排除应用多行编辑 / 热键录制 / 布局列表 / 目标显示器下拉 / 检查更新按钮 |
| 配置文件 | `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\settings.json` |
| 配置键数 | **48**（`SETTINGS_KEYS` 48 项、`BOOL_KEYS` 29 项、`INT_KEYS` 8 项；含 `find_my_mouse` 与三个可调项 `zoom`/`duration`/`glow`） |
| 自定义布局 | 6 个：4K竖屏 / 上方显示器 / 主显示器 / U2312HM-竖屏 / U2720Q-2 / U2790PQU竖屏 |
| 编辑器热键 | `Win + Shift + \``（`fancyzones_editor_hotkey`，win+shift+code 192） |
| 高亮不透明度 | 15 |
| 运行中进程 | 托盘、本体与编辑器都是 `app\rust-fancyzones.exe`（任务管理器里同名进程，靠命令行末尾的 `--core` / `--editor` 区分；编辑器探针为 `app\rust-fancyzones.exe --editor --probe`） |
| 单元测试 | `cargo test --offline --locked`：v2.0.137 门禁实测 **429 passed / 0 failed / 1 ignored**；`scripts\check-test-parity.ps1` 对账 **430/430** |
| 隔离冒烟 | v2.0.137 统一门禁：`build.ps1` exit 0（产出 `-local.zip`）、`scripts\check-repo-gates.ps1` G1–G8 PASS、`scripts\check-test-parity.ps1` PASS、`scripts\probe-t39.ps1` **16/16**（探针 7 项）、`scripts\probe-t33.ps1` **22/22**、三角色 `--version` 均 2.0.137、真实配置三份 json 哈希零差异 |
| 面板截图 | `docs\settings-*.png` 四张为 v2.0.75 面板实测截图（646×693，隔离配置裁剪，四页免滚动）；`docs\banner.png` 右侧截屏区为 v2.0.75 常规页。v2.0.103 起（关于页卡片、v2.0.117 自绘开关、v2.0.118 新开关）截图尚未重拍 |
| 显示器 | 三块，主屏 3840×2160；窗体 `CenterScreen` 可能落副屏，截图要按窗口 rect 裁 |

## 已知坑

### 构建与发布

- **源码结构与子模块**：全部模块只在 `src\lib.rs` 声明一次，唯一二进制入口是 `main.rs` → `entry.rs`（先经 `role.rs::split` 选角色），不要在 `src\` 新增超过 200 行的源码文件。
- **本机缺 Windows SDK 导入库时编译会假失败**（详情与绕行脚本见「平台与工具环境」）：报 `linker link.exe not found` 或 `LNK1181: 无法打开输入文件“kernel32.lib”` 时先跑 `.\scripts\prepare-msvc-libs.ps1`，再 `. .\.tmp\msvc-lib\env.ps1`（或直接让 `build.ps1` 自动 dot-source）。
- **CI 的 macOS 作业会因排队超时被取消**：`macos-latest` 无可用容量时，queued 作业约 15 分钟后被 GitHub 直接取消（`conclusion=cancelled`、`runner_name` 为空、没有任何 step），整 run 判 failure，但代码与工作流都没问题。处置：`POST /repos/{owner}/{repo}/actions/runs/{id}/rerun-failed-jobs` 重跑即可（第 117 轮 attempt 2 全绿）。不要据此改工作流，也别归因成 macOS 目标编译失败。- **`#[path]` 子模块的路径与可见性**：通过 `#[path = "sub.rs"] mod sub;` 声明的子模块，其 `super::` 指向声明文件的模块而非所在目录（`fzcore\*.rs` 拆出模块内 `use super::xxx` 会报 E0432，需用 `crate::fzcore::xxx` 绝对路径）；跨子模块调用需 `pub(super)`；`#[path]` 外置测试访问私有符号用 `use super::子模块::{...}`。编辑器测试拆成 `tests` 与 `ops_tests` 两个 `#[path]` 模块，共用 `editor_data_test_support.rs`。
- **`i18n\*.rs` 四个语言文件都贴 200 行上限**：新增词条前先合并文件里既有的多行词条（`#[rustfmt::skip]` 已跳过格式化），否则会触犯 200 行铁律；`ui_toggle.rs`、`fzcore\window_move.rs`、`fzcore\desktop.rs` 同样贴边。
- **编辑器探针新增/删除不要动主 fixture 目录**：`probe-t39.ps1` 断言 `.bak` 等于保存前原文，若在主配置目录做新增/删除会覆盖 `.bak`；`check_add_delete` 因此使用隔离配置下的 `ops-check` 子目录（测完删除）。
- 测试外置文件（`cli_tests.rs`、`json_util_tests.rs`、`store_tests.rs`、`fzcore\*_tests.rs`、`update\*_tests.rs` 等）由所属模块尾部 `#[cfg(test)] #[path = "..."] mod tests;` 挂载，新增测试继续放对应 `*_tests.rs`。
- **构建前有托盘在跑就必挂**：`build.ps1` 已自动处理（同时识别 `app\` 与 `target\release` 两处进程，只自动重启 `app\` 侧托盘）；若 `cargo build` 报 `target\release\.fingerprint\...\invoked.timestamp 拒绝访问`，确认无 `fancyzones|cargo|rustc` 残留进程后重试即可。
- **`build.ps1` 必须带 UTF-8 BOM**：Windows PowerShell 5.1 读无 BOM 的 UTF-8 会把中文按 GBK 解析报语法错；`scripts\package.ps1`、`scripts\sign-release.ps1`、`scripts\smoke-p2.ps1`、`scripts\probe-t39.ps1` 同需 BOM（`probe-t39.ps1` 曾丢失 BOM 导致 PS 5.1 报语法错误）。
- **PS 5.1 `Get-ChildItem -LiteralPath ... -Include` 会失效并匹配所有文件**：清理 `*.pdb` 必须用 `-Filter '*.pdb'`（曾因此清空 `app\` 只剩 2 个文件）。
- **无 `rc.exe` 时的图标/清单/版本资源嵌入**：本机无 Windows SDK `rc.exe` 且禁止新增 crate，图标、清单与 `RT_VERSION`（`build\version_info.rs`：`VS_VERSIONINFO` → `VS_FIXEDFILEINFO` + `StringFileInfo` + `VarFileInfo`，4 字节对齐、`wValueLength` 文本按 WCHAR 含 NUL 计数）由 `build.rs` + `build\icon_obj.rs` + `build\coff.rs` 手工生成 COFF 资源对象（`.rsrc$01` / `.rsrc$02`）交链接器；资源目录叶子项指针最高位必须为 0（最高位 1 才是子目录），语言目录按 `0x0409` 建一层；段特性必须为 `0xC000_0040`（含 `MEM_WRITE`），只标只读会让合并出的 `.rsrc` 导致运行时报 `os error 193`；链接参数加 `/MANIFEST:NO` 避免 LNK1241 资源冲突；校验资源用 rustup sysroot 里的 `llvm-readobj.exe --coff-resources`，版本信息用 PowerShell `[System.Diagnostics.FileVersionInfo]::GetVersionInfo()` 核对。
- **纯文档改动也按仓库惯例 bump patch 版本**（`Cargo.toml` / `Cargo.lock` + `app.manifest` + `README.md` + CHANGELOG 小节）；发布后的纯文档补记提交不 bump，避免与已发布 tag 版本错位；与并行会话同版本时共享版本号即可，不要叠加再 bump。
- **打 tag 必须显式指定提交并先核对版本一致**：并行会话可能在构建期间提交升版（v2.0.43 标签曾落错提交致 CI 版本校验失败）；用 `git tag -a vX.Y.Z <commit>`，推送前用 `git rev-parse vX.Y.Z^{commit}` 与 `Cargo.toml` 核对。
- **GitHub 上传 Release 资产用 `uploads.github.com`**：`POST https://uploads.github.com/repos/<owner>/<repo>/releases/<id>/assets?name=<文件名>`（`api.github.com` 上传返回 404）；替换同名资产需先 `DELETE /releases/assets/<id>`；返回的 `digest` 可用于核对本地哈希。
- **更新签名验签坑**：① `windows 0.62` 需启用已有 crate 的 `Win32_Security_Cryptography` feature；② DER SubjectPublicKeyInfo 不能直接强转 `CERT_PUBLIC_KEY_INFO`（会 ACCESS_VIOLATION），须 `CryptDecodeObjectEx(X509_PUBLIC_KEY_INFO)` 解码后再 `CryptImportPublicKeyInfo`；③ OpenSSL `dgst -sign` 的 RSA 签名字节序与 CryptoAPI `CryptVerifySignatureW` 相反，验签前须反转；④ 本机补齐 `-standalone.zip` 后必须运行 `scripts\sign-release.ps1` 重签并替换 `SHA256SUMS.txt` 与 `.sig`，否则客户端验签失败；⑤ 修改 `src\update\drill_fixtures.rs` 的 zip/`SUMS` 必须用发布私钥重签 `GOOD_SIG_B64`（`.\scripts\signing-key.ps1 -Export .tmp\signing\update-signing-key.pem` → openssl 签名 → 立即删除 `.tmp\signing\`；可先校验导出公钥 DER 与 `signature_key.rs` 的 `PUBLIC_KEY_DER` 逐字节一致）。
- **归档嵌套顶层目录的压缩写法**：Windows 侧用系统 `%SystemRoot%\System32\tar.exe`（bsdtar）从父目录 `& $tar -a -cf $zip -C <父目录> <顶层目录名>` 写 zip 并检查 `$LASTEXITCODE`——`Compress-Archive -Path $stage` 在 PS 5.1 下带顶层目录、在 PS 7（GitHub Actions `pwsh`）下会把内容摊到 zip 根（v2.0.75 tag 的 Windows 构建因此失败）；tar 用 `-C "$parent" "$name"`、zip 用 `(cd "$parent" && zip -q -r "$archive" "$name")`；CI 断言只要求除 `$top` 外无其它目录、文件均在 `$top/` 前缀下且为当前白名单（Windows 3 个文件）；改归档结构须同步 `src\update\archive_layout.rs` 归一化、`build.yml` 断言与 `package.ps1`/`package.sh`。
- **`build.ps1 -CleanTmp` 不清 `.tmp\msvc-lib`**：那是本机缺 Windows SDK 导入库时的编译依赖，删掉下一次构建直接链接失败（`LNK1181`）；确实要删，删完必须重跑 `scripts\prepare-msvc-libs.ps1`。
- **`build.ps1` 在 PowerShell 工具里会被 cargo 的 stderr 误判为失败**：`$ErrorActionPreference='Stop'` 遇到 native 命令写 stderr 即抛 `NativeCommandError`，脚本在复制产物前就中断，`app\` 里的 exe 仍是旧版。改法：用独立进程 `& powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\build.ps1 -NoZip -NoRestart`，不要对 `build.ps1` 做 `2>&1` / `*>` 重定向；或先在 Bash 跑 `cargo build --release --offline --locked -j 1` 再手工 `cp` 产物到 `app\` 并复制 `LICENSE` / `THIRD-PARTY-NOTICES.md`、删除 `*.pdb`。
- **release 构建需 `-j 1`**：本机物理内存 63.7 GB 但可用常仅约 6.5 GB，页面文件 16 GB，默认并行度会在归档 rlib 阶段报 `os error 1455`（页面文件太小）；`cargo build --release --offline --locked -j 1` 可通过。

### CLI 与配置写入

- **CLI 输出在 PowerShell 里抓不到**：外壳是 GUI 子系统进程（`windows_subsystem = "windows"`），`$x = exe --get`、`exe --get > file` 都会得到空串/0 字节。脚本化取值用 `cmd /c "exe --get > file"` 或 `Start-Process -Wait -RedirectStandardOutput`（两个重定向必须指向不同文件）；读子进程 UTF-8 输出用 `Get-Content -Encoding UTF8`。
- **CLI 恒返回 0**：判断成败只能看输出内容。
- **Windows CLI 分流（v2.0.78 起单文件三角色）**：`--set` / `--get` / `--sethotkey` / `--layouts` / `--check-update` / `--layout-hotkey` 由托盘角色（无参数）`rust-fancyzones.exe` 的 `cli::run` 处理；`--version` / `--dump-zones` / `--zone-at` / `--probe` 由本体角色 `rust-fancyzones.exe --core` 的 `diag::run` 处理（编辑器探针为 `--editor --probe`）；给 `--core` 传 `--set` 会落回常驻消息循环不退出。
- **写 `settings.json` 必须走 `store::Store`**：它负责 `.bak`、校验写盘、保留未知键（`properties.<id>.value` 包装）；主文件损坏自动从 `.bak` 恢复并写回，双损坏时 `load_error` 记录原因且 `save` 拒绝覆盖。
- **写 `applied-layouts.json` 必须复制覆盖而不是 `rename`**（不触发本体 FileWatcher 热加载）；统一走 `store::write_verified` / `replace_verified`；`type`/`zone-count`/`sensitivity-radius` 与布局不一致时本体静默回落默认布局，写后回读校验不可省。
- **进程名匹配要兼容 `.exe`**：`PROCESSENTRY32W.szExeFile` 含扩展名，按名查/杀统一走 `platform::exe_name_matches`。
- **测试要用 `RUST_FANCYZONES_CONFIG_DIR`**：指到 `.tmp\config-test\` 副本，测完清理；动自启前备份 `Startup\rust-fancyzones.lnk`，测完还原（同机只能有一个托盘，互斥量 `Local\rust-fancyzones_SingleInstance`）。

### 面板与多语言

- **面板 Win32 坑**：分组框会盖住后建复选框（要 `SetWindowPos HWND_BOTTOM`）；滚动容器不能 `WS_CLIPCHILDREN`，否则残影；`WM_CTLCOLORSTATIC` 必须 `OPAQUE`，否则表头叠字；`WS_EX_COMPOSITED` 会毁 `SysListView32` 渲染（编辑器也别加，改用离屏双缓冲）；多行 Edit 只认 `\r\n`。
- **面板尺寸/行距/分组高度统一改 `ui_metrics.rs`**：默认窗口 `WINDOW_W/H=660/700`、`BAR_H=52`、`PAD_X/Y=14/10`、`GAP=10`、`ROW_STEP=26`、`GROUP_HEAD=40`、`rows_height(n)=40+n*26`、`TOGGLE_H=36` / `TOGGLE_STEP=40`、`toggle_rows_height(n)=GROUP_HEAD+n*TOGGLE_STEP`、`ABOUT_H=264` 与 `GROUP_HEIGHTS[12]`（下标与 `ui_form_build` 的 `group_defs` 顺序一一对应）；`ui_tabs.rs` 的 `PAGES` 为 5 页，用「分组行」定义，同行多组在 `ui_form_layout.rs::layout_groups` 中等宽并排（最后一列吃余量），控件按所在列定位与拉伸；增删分组或调高须同步 `ui_metrics.rs`/`ui_tabs.rs`/`ui_form_build.rs`，`ui_metrics` 单测（四页内容 ≤ 可视 577、12 个分组恰各出现一次）通过后再实窗核对。
- **自动化点击页签避开跨进程 `TCM_GETITEMRECT`**：页签是跨进程 `SysTabControl32`，`SendMessageW(TCM_GETITEMRECT)` 的 RECT 指针在面板进程无效；用 `SetCursorPos` + `mouse_event` 真实点击，命中偏移（窗口左边界起算，`y = top + 50`）实测：常规 16–56、布局 64–104、外观 112–152、高级 160–216（v2.0.117 新增的「关于」页紧随其后，未单独量）；对应滚动条 `nMax/nPage` 370/371、462/463、482/483、350/351，可滚动量均为 0。
- **控件都挂在 `FZScroll` 下，通知必须由 `scroll_proc` 转发给主窗体**：`WM_COMMAND` / `WM_NOTIFY` / `WM_HSCROLL` / `WM_DIRTY` / `WM_DRAWITEM` 需 `SendMessageW(parent, …)` 转交 `form_proc`，否则取色器、套用按钮、列表双击/灰显、编辑框脏标记、滑块标签同步与自绘开关绘制全部失效。
- **控件 ID 区间**：取色按钮 `ID_COLOR_BASE=160+下标`、整数框 `ID_INT_BASE=170+下标`、下拉框 `ID_COMBO_BASE=190+下标`、开关 `ID_TOGGLE_BASE=200+下标`；新增同类控件沿用并在 `form_proc` 的 `WM_COMMAND` 加分支。
- **自绘开关与下拉**：开关状态存 `GWLP_USERDATA`（0/1），`BN_CLICKED` 先 `toggle::click` 再标脏；窗口文字即无障碍名称，行内说明键按控件 ID 反查 `ui_tooltip`；下拉为 `CBS_DROPDOWNLIST`，创建高度 200 逻辑像素，`CBN_SELCHANGE` 置脏，保存由 `Form::save_combos()` 写回。
- **界面文案一律走 `i18n::t` / `i18n::tf`**（`src\i18n\`）：可见文案必须在 `zh_cn/zh_tw/en/ja.rs` 四表同时补键，键集一致性测试会拦截缺漏；`RUST_FANCYZONES_LANG=zh-CN|zh-TW|en-US|ja-JP` 可覆盖，切换后需重启托盘。
- **Windows LANGID 不是两个字节**：`MAKELANGID(p, s) = (s << 10) | p`；按高低字节拆会把 zh-TW 误判成简中。
- **热键冲突预检对「当前配置相同」放行**：`check_change` 先比较 `current`，相同直接通过。
- **Win 键不在键盘消息修饰位里**：要用 `GetAsyncKeyState` 查 `VK_LWIN/VK_RWIN`（录制热键与寻找鼠标指针都用此口径）。
- **面板连续编辑保存后整数框回写会触发 EN_CHANGE**：`Form::save` 先写 colors/ints 再 `store.save()` 成功时统一清 `dirty`，顺序不要调换。
- **真实 `settings.json` 未被改写**：仍含原有 43 键（其中 `fancyzones_zoneColor=#F5FCFF` 不是默认值），v2.0.114 / v2.0.118 新增的 `enable_warnings_elevated_apps`、`find_my_mouse` 由缺省值提供；测试一律走 `RUST_FANCYZONES_CONFIG_DIR`，验收写回键数按 `SETTINGS_KEYS` 45 项为准。
- **覆盖层与编辑器渲染坑**：`WS_POPUP` 分层窗口没有 `WS_VISIBLE` 时 `UpdateLayeredWindow` 不会显示，呈现前先判 `IsWindowVisible`，不可见就 `ShowWindow(SW_SHOWNOACTIVATE)`；`DrawIconEx` 写入的 DIB 需按画布 `stride = width * 4` 取行（否则放大指针逐行斜切）。编辑器预览用 `editor_backbuffer.rs` 离屏双缓冲整帧 `BitBlt`，局部重绘走 `redraw_preview`（只 `InvalidateRect(preview_rect, erase=false)` + `UpdateWindow`）。

### 应用内更新

- Windows 只认完整独立版资产 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`（v2.0.78 起；旧客户端只认旧名 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`）；旧无版本号 `fancyzones-standalone.zip` 与 CI 外壳小归档都不会被选中。
- 更新包支持三种归档结构（v2.0.81 起发行归档顶层固定为 `rust-fancyzones/`；v2.0.75–v2.0.80 为与压缩包同名的顶层目录；更早为平铺）：`verify_and_extract` 解压后调用 `archive_layout::normalize_payload_layout`——先 `validate_payload`，不通过且根目录恰有唯一子目录（该子目录校验通过）时先把顶层目录改名为 `.fz-top`（避免与内部二进制 `rust-fancyzones` 同名冲突），再把子项 `fs::rename` 上移到根、删临时目录并复核；多顶层或仍缺文件照旧拒绝。改必需文件清单只动 `validate_payload` 一处。
- 发布构建仅允许 HTTPS 更新地址；本地 `RUST_FANCYZONES_UPDATE_URL=http://...` 端到端测试需同时设置 `RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1`（debug 构建自动放行 HTTP）。Windows 生产强制验签 `SHA256SUMS.txt`（CryptoAPI + 内嵌公钥，见 `update\signature.rs`），验签失败或缺少 `.sig` 一律中止更新；仅 `RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 可跳过验签供测试。
- 更新包受 1.5 GB 体积上限、20,000 条目上限与解压后总大小限制；`tar -tf` 查路径、`tar -tvf` 拒绝符号链接/硬链接/设备，解压后再次遍历拒绝符号链接；下载大小需与 Release 声明一致。
- WinHTTP 需显式允许 302 重定向，且传给 WinHTTP 的宽字符串必须以 NUL 结尾（统一用 `platform::wide`）；`WinHttpAddRequestHeaders` 的切片不能带结尾 NUL。
- `update::feed` 的单测不能硬编码 Windows 资产名，应按 `expected_asset_name()` 断言当前平台选择结果。
- 更新助手 `--apply-update` 在 `main` 的单实例互斥量之前分流；v2.0.126 起助手等待旧 pid 退出、结束本体/编辑器后**原地逐文件覆盖**安装目录（`work-<pid>\payload` → 备份到 `work-<pid>\backup` → `<名字>.fznew` 改名覆盖），不再做目录改名交换，安装目录同级不留 `.rust-fancyzones-*`；失败按备份回滚并启旧版，失败原因写 `apply-result.txt` 供重启后的托盘气泡提示。
- 本地端到端可用 `RUST_FANCYZONES_UPDATE_URL` 指向 `.tmp` 下的模拟 HTTP 源（需提供 `SHA256SUMS.txt` 及已签名的 `SHA256SUMS.txt.sig`，或 debug 构建临时设 `RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 跳过验签）。

### 平台与工具环境

- **macOS 源码本机只能用 feature 模拟做类型级检查**：`.tmp\maccheck` 把 `cfg(windows)` / `cfg(target_os="macos")` 替换成 `cfg(feature=...)` 后会因 `link(kind="framework")` / `objc` 在 Windows 宿主链接失败（E0455 / LNK1181），需在临时副本里剥离链接属性；该检查**不等于 macOS 真机链接/运行**。
- **macOS 原生模块全部 `#[cfg(target_os = "macos")]` 门控**：Windows 本机编译不会触碰 `src\macos\`，改这些文件后必须重跑模拟检查或依赖 `macos-latest` CI；`Cargo.toml` 禁止为此引入新依赖。
- **Rust 本体已知实现细节**：本体角色（`rust-fancyzones.exe --core`）日志写配置目录 `Logs\rust-fancyzones-core.log`；单实例互斥量 `Local\rust-fancyzones-core_InstanceMutex`；`windows 0.62` 的 `IsWindow` 参数是 `Option<HWND>`；`HHOOK`/`HWND` 非 `Send`，静态表存 `isize` 原始值；`RECT` 无 `width/height`，用 `fzcore::rect::RectExt`；`WINEVENT_OUTOFCONTEXT`/`WINEVENT_SKIPOWNPROCESS` 在 `UI::WindowsAndMessaging`；`editor-parameters.json` 的 `monitor-serial-number` 从 `applied-layouts.json` 设备记录补齐。Windows 0.62 函数命名空间分散：`InvalidateRect`/`RedrawWindow` 在 `Graphics::Gdi`，`SetScrollInfo` 在 `UI::Controls`，`SetFocus` 在 `UI::Input::KeyboardAndMouse`，`GetParent` 返回 `Result<HWND>` 需 `.unwrap_or_default()`。
- **工具沙箱限制**：PowerShell 工具里 `Add-Type`、`New-Object -ComObject WScript.Shell` 可能被拦截；从 Bash 工具调用 `powershell`/`pwsh` 会被策略直接拦截（含 `build.ps1`）；Git Bash 调 `cmd /c` 会被路径转换破坏，须写 `cmd //c`；`build.ps1` 用独立 `powershell.exe -File` 进程跑。
- **端到端测面板用 `.tmp` 配置副本 + 单独结束新拉起的本体**：`RUST_FANCYZONES_CONFIG_DIR=.tmp\...` 启动 `app\rust-fancyzones.exe --settings` 会以 `--core` 拉起同一枚 `app\rust-fancyzones.exe`（继承配置目录环境变量）；先记进程快照，测完按命令行里的 `--core` 结束新增 PID（进程名与托盘相同，不能只按名字杀）。面板控件查找：顶层类 `rust-fancyzones-settings-wnd`、热键框类 `FZHotkey`、保存按钮 `Button` + `GetDlgCtrlID==100`；冲突提示是面板进程的 `#32770` 窗口。
- **本机网络**：推拉 GitHub 直连可能连接重置/超时，失败时先重试，必要时用代理 `http://192.168.10.100:20172`（`git -c http.proxy=... -c https.proxy=...` 临时传入，不改 git config）；环境变量 `HTTP_PROXY`/`HTTPS_PROXY` 指向本机代理时推送需临时清空（`env -u HTTP_PROXY -u HTTPS_PROXY ... git push`）；cargo 一律加 `--offline`，禁止引入新 crate。
- **`github.com` 被代理层阻断、`api.github.com` 可达时**：此时 `git push`/`git fetch` 失败，退路是用 GitHub REST API（Git Data API）：`POST /git/blobs` → `POST /git/trees`（带 `base_tree`）→ `POST /git/commits` → `PATCH /git/refs/heads/main`。两个坑：① `file mode` 必须取本地 `git ls-tree` 的真实值，不要用 `os.access(X_OK)` 判断（Windows 下恒真）；② `POST /git/commits` 显式传 `author`/`committer`（含 `+08:00` 偏移的 ISO 日期）与原始 message 字节后，API 生成的 commit SHA 与本地一致。凭证用 `printf 'protocol=https\nhost=github.com\n\n' | git credential fill` 取。
- **本机 Windows SDK 导入库缺失时的链接绕行（已入库为脚本）**：本机没有 Windows 10 SDK（注册表 `KitsRoot10` 指向已不存在的 `E:\Windows Kits\10\`，`C:\Program Files (x86)\Windows Kits` 只有 8.1 且无 `um\x64` 导入库），`link.exe` 找不到 `kernel32.lib`/`ucrt.lib`。`scripts\prepare-msvc-libs.ps1` 用 rustup 自带 `llvm-readobj --coff-exports` 从 `System32\*.dll` 读导出生成 `.def`，再用 MSVC `lib.exe /machine:x64` 生成 `.tmp\msvc-lib\*.lib`（21 个，含 `ucrtbase.lib` 复制为 `ucrt.lib`），写 `env.ps1`（`LIB` + `PATH`）供 `build.ps1` 自动 dot-source。两个坑：① `.def` 里只有含空格的导出名才加双引号；② PowerShell `Sort-Object -Unique` 会把 `_exit` 与 `_Exit` 错误合并，需区分大小写去重。`setup.exe modify --add Microsoft.VisualStudio.Component.Windows11SDK.26100` 在这台 VS 2026 上静默无效（exit 0、无日志行），长期解法需 GUI 手动安装：Visual Studio Installer → 修改 → 单个组件 → Windows 11 SDK (10.0.26100)。
- **CI `Check (windows-latest)` 需要 `llvm-tools-preview`**：exe 资源/版本校验步骤在 Rust sysroot 里找 `llvm-readobj.exe`，`dtolnay/rust-toolchain` 只装 `rustfmt, clippy` 会失败；v2.0.76 起已补 `llvm-tools-preview`。
- **CI 的 Windows 打包在 PowerShell 7 下运行**：`Compress-Archive -Path <目录>` 在 PS 7 不写顶层目录条目，`package.ps1` / `build.ps1` 已改用系统 `tar.exe -a -cf`；本地 PS 5.1 跑通不代表 CI 通过。
- **`scripts\sign-release.ps1` 在 PowerShell 工具里下载 Release 资产失败时**：`Invoke-WebRequest` 走沙箱默认代理下载 `browser_download_url` 超时；绕行是用 Node `fetch` 调 `GET /repos/.../releases/assets/<id>`（`Accept: application/octet-stream`）下载并核对 `digest`，PowerShell 用 `Sort-Object name` 生成 `SHA256SUMS.txt`（`\n` 换行、UTF-8 无 BOM）并 `openssl dgst -sha256 -sign`，上传后以 `signature_key.rs` 公钥 `openssl dgst -verify` 复核 `Verified OK`（临时脚本与导出私钥用后即删）。
- **macOS 作业被取消也会让运行总结果记为 `failure`**：`check-macos` / `build-macos` 为 `continue-on-error` 非阻塞作业，runner 排队超时被取消不影响 Release 产出，但 workflow run 的 `conclusion` 会显示 `failure`，判读时看具体 job 与 `Release` 作业结论。macOS runner 供给与并发不能靠改代码消除，属平台侧资源调度。
- **本机 PAT 没有 `actions:write`**：`POST /actions/runs/<id>/rerun-failed-jobs` 返回 403；想重跑失败作业只能在网页点 Re-run，或 push 一个提交触发新运行。
- **job 级 `continue-on-error` 会让 `needs.<job>.result` 仍是 `success`**：`build-macos` 带该开关时即使失败/被取消，下游 `if: needs.build-macos.result == 'success'` 也成立；判断有没有产物只能看 artifact 是否存在——现由 `Detect macOS artifacts` 输出 `found`，后续步骤以它为条件。
- **发布门禁别用「缺失数量阈值」**：`Check expected assets` 需把 Windows/Linux 四件套列为必需项逐项失败，只给 macOS 留告警口子。
- **PowerShell 5.1 的 `Start-Process -PassThru` 退出码**：进程退出后直接读 `$p.ExitCode` 为空（`scripts\probe-t33.ps1` 初版因此误判版本一致失败），须在 `WaitForExit` 前先访问 `$null = $p.Handle` 缓存句柄；PS 脚本含中文须 UTF-8 BOM（无 BOM 时 PS 5.1 按 GBK 解析乱码）。

## 下一步

- **发布链路（本轮已定）**：发布资产只由 GitHub Actions（`.github\workflows\build.yml`）产出，本地 `build.ps1` 产出 `dist\rust-fancyzones-v<版本>-windows-x64-local.zip` 仅供自测、不得上传。首次真发版前先用 `workflow_dispatch` 跑一次，确认 6 个目标 + checksum 覆盖 + 签名全绿，再打 `v*` tag。
- **T-88 后续批次（待排期）**：T-88d 面板信息架构（分组折叠与页签重排、暗色主题）、T-88f 首次引导与设置搜索、T-88g 排除应用改列表 + 备份恢复搬家。开工前先复读 `docs\upstream-parity-audit.md` 与上游截图，重新出方案与任务分解；受 Win32/GDI 自绘与单文件 ≤200 行约束。
- **T-92 剩余待排期**：WinEvent 回调异步化、`find_mouse_win` 呈现 DC 缓存/节流、WM_APP 消息号登记表、`fzcore→外壳`依赖倒置、`unsafe` 注释补齐、`Form` 50 字段拆分、覆盖层 payload 改 `Arc`、网格解析合并、GDI 判空收敛、MSRV 守卫、`docs/architecture.md` 长行拆分（清单见 `docs\TASKS.md`）。
- **T-89 真机可视验收**：晃动手感、100% / 125% / 150% / 200% DPI 观感、多显示器负坐标、光晕在浅/深色壁纸上的对比度；覆盖层不抢焦点 / 不进任务栏与 Alt+Tab；连续晃动、`WM_DISPLAYCHANGE`、长跑无 GDI/句柄泄漏。
- **macOS 归档缺口（T-52）**：`v2.0.80` Release 只有 6 个资产，缺两个 macOS zip。代码侧已无已知缺陷，只等 GitHub 分到 macOS runner；主动重试只有网页 Actions → Re-run failed jobs 或 push 触发新运行。若长期拿不到，可选付费 macOS 大机型或自托管 Mac runner（待用户拍板）。
- **T-1 人工真机复测**：自动化探针已覆盖拖拽/键盘吸附、套用布局热加载与回滚、覆盖层像素级校验、编辑器读/写/热加载/新增删除；剩人工确认面板实际操作流程（选布局并套到指定显示器）。
- **T-10 / T-11**：macOS 原生界面待 `macos-latest` runner 真机验收；Linux 原生界面待提供 X11/Wayland 桌面环境与工具链。
- **Windows SDK 需 GUI 手动安装（非阻塞）**：Visual Studio Installer → 修改 → 单个组件 → 勾选「Windows 11 SDK (10.0.26100)」。装成前本机编译一律先 `. .\.tmp\msvc-lib\env.ps1`（`build.ps1` 会自动 dot-source）。
- **落地页部署（用户手动）**：按 `docs\landing-page.md` 在 Vercel 控制台导入仓库（Root Directory 仓库根、Framework Preset `Other`、Build/Output/Install Command 留空）即可上线。
- **版本纪律**：当前 `2.0.136` 已发布（含 macOS 两个归档，T-52 关闭），最新 Release 仍是 `v2.0.80`；发布前按 `docs\release-process.md` 核对 `Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md` / `CHANGELOG.md` 一致，重建 `app\rust-fancyzones.exe` 并跑 fmt / clippy / test / `build.ps1` / 两个探针脚本，再打 tag。

## 待用户决策

- **macOS 构建路线**：已解决——hosted runner 正常产出，缺资产是 `gh` 缺 `--repo`，v2.0.136 起 6 个归档齐全；付费大机型/自托管不再必要。
- **Windows SDK**：是否走 GUI 安装（Visual Studio Installer → 修改 → 单个组件 → Windows 11 SDK 10.0.26100）；不装也不阻塞本机编译（靠 `.tmp\msvc-lib`）。
- **T-88d / T-88f / T-88g 排期**：是否安排后续批次对齐上游面板信息架构、首次引导与排除应用列表。
- **推送与发版**：本地 `main` 领先 `origin/main` 若干提交，是否推送、是否打 tag 发布待定；另需确认仓库 secret `UPDATE_SIGNING_KEY` 已配置（CI `Sign checksums` 缺失即失败，且须与 `src\update\signature_key.rs` 内嵌公钥配对）。落地页上线（Vercel 控制台导入）由用户手动完成。
