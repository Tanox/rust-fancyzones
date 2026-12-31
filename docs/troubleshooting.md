# 故障排查

> 维护者：Sut（[sutchan](https://github.com/sutchan)） · 更新日期：2026-12-30 · 适用版本：2.0.120

排障前先确认版本：托盘、本体与编辑器是同一枚 `app\rust-fancyzones.exe` 的三个角色，`--version`（托盘）、`--core --version`、`--editor --version` 与设置面板页脚应给出同一版本号；配置默认位于 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\`（可用 `RUST_FANCYZONES_CONFIG_DIR` 临时指向副本）。

## 托盘与启动

- **托盘图标不显示**：确认没有同名进程残留（任务管理器或 `Get-Process rust-fancyzones, rust-fancyzones-core`）。托盘是单实例（互斥量 `Local\rust-fancyzones_SingleInstance`），重复启动只会退出；资源管理器重启后由 `TaskbarCreated` 消息重新添加图标，若仍无图标请重启托盘。双击图标打开设置面板，右键菜单可重启本体/编辑器、切换开机自启、检查更新、退出。
- **本体不启动或频繁退出**：看日志 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\Logs\rust-fancyzones-core.log`（超过 1 MiB 轮转为 `.old`）。本体单实例互斥量为 `Local\rust-fancyzones-core_InstanceMutex`；父进程退出时本体随之退出，请从托盘「重启本体重启」而不是直接结束托盘进程。
- **与原版 PowerToys 冲突**：两者共用配置目录和部分单实例资源，不能同时运行；退出其一后重启另一方。
- **开机自启失效**：自启状态以启动文件夹里的 `rust-fancyzones.lnk` 为唯一事实源（不写入 `settings.json`）。托盘启动时仅在快捷方式已存在但指向旧目录时自动重建，缺失则保持关闭；可在设置面板「常规 → 启动」勾选「开机自启」并点保存，或在托盘菜单重新勾选。

## 设置与布局

- **`settings.json` 损坏**：主文件解析失败时自动从 `settings.json.bak` 恢复并写回；主备都损坏时保留现场、面板保存会拒绝覆盖并提示，需手工修复或删除损坏文件后重建。手改配置建议先备份。
- **改了配置不生效**：本体每 500ms 按内容指纹检查设置与布局文件，正常无需重启；用面板保存可避免手写 JSON 语法错误。`--apply-layout` / `--restore-applied` 写入 `applied-layouts.json` 后同样由热加载生效。
- **套用布局显示未匹配显示器**：显示器身份按 `monitor` + `monitor-instance` 精确匹配，失败时退回 `monitor-number`；换显卡驱动/接口后实例 ID 可能变化，重新在面板选择显示器并套用一次即可。
- **看到「（未实现）」标注**：55 个设置键均已有消费逻辑（v2.0.58–v2.0.62 补齐最后 11 个，v2.0.118 补入 `find_my_mouse`），当前面板不再禁用任何开关；若仍见到该标注说明运行的是旧版本面板，请更新。
- **面板出现滚动条**：默认窗口 660×700 下四页内容均放得下（常规页「拖动与吸附」「窗口行为」双列并排）；窗口尺寸会按当前显示器工作区高度钳制（`ui_open_size.rs`，最小高 320），若屏幕较小或 DPI 缩放较高，面板自动退回滚动（每页独立记忆滚动位置），属预期行为。

## 布局编辑器

- **打不开编辑器或仍弹出旧版界面**：本体只以 `--editor` 拉起同一枚 `app\rust-fancyzones.exe`（Rust 原生，v2.0.71 最小闭环，v2.0.75 起支持新建/删除布局），任务管理器里看到的仍是 `rust-fancyzones.exe`（不再是单独的 editor 进程名）；重复打开会被单实例互斥量 `Local\rust-fancyzones-editor_InstanceMutex` 抑制。保存布局名称/间距或新建/删除布局后由本体热加载生效，无需重启。
- **原生编辑器 `--probe` 写了配置**：`rust-fancyzones.exe --editor --probe` 会修改所选自定义布局的名称与间距并写 `.bak`（并在自身隔离子目录做网格单元格 / 画布分区 / 默认布局写回校验），**禁止在真实配置目录运行**；用 `scripts\probe-t39.ps1`（隔离目录 `.tmp\config-test-t39\` 自带合成布局）或先把 `RUST_FANCYZONES_CONFIG_DIR` 指向 `.tmp\` 副本。
- **原生编辑器能力边界**：支持列出已有自定义布局、查看分区预览、改名与改网格间距，网格布局可在预览区拖动选择单元格合并为一个分区（选区按闭包语义扩展到被部分覆盖的分区）、双击已合并分区拆回单元格、拖动内部边线调整行列比例（磁吸均分点，写回 `rows-percentage` / `columns-percentage`，拖动时实时预览），以及新建（点「新建」从 2×2 网格、两列、三列、两行、三行、3×3 网格六种内置模板中选一种，自动命名「新布局 N」）与删除布局（先弹窗确认，同时清理 `applied-layouts.json` 中引用该布局的条目）；画布布局可在预览区拖动分区移动、拖动四角与四边中点八向手柄缩放（带磁吸对齐）、双击分区删除、双击空白处新增（写回 `info.zones`）；在热键输入框按 0–9 即刻录制（末位数字生效、清空即取消，输入时即时提示数字是否被其它布局占用），点「保存」写入 `layout-hotkeys.json`；也可用 `--layout-hotkey` 分配。

- **默认布局（`default-layouts.json`）**：编辑器右下「默认…」菜单可把选中自定义布局设为水平/垂直默认（写 `{monitor-configuration-type, layout:{uuid, type:"custom", show-spacing?, spacing?}}`，网格带间距、画布仅 uuid/type），或用「恢复水平/垂直默认」移除该方向条目回退内置默认（水平 `priority-grid` 3 区、垂直 `rows` 3 区）；删除布局会同时清理引用它的默认条目。本体在显示器没有已套用布局时按屏幕方向取默认布局，监视该文件并热加载；列表以 `[水平默认]` / `[垂直默认]` 标记当前默认布局。

## 热键与吸附

- **编辑器热键无反应**：先在面板热键框重新录制或执行 `rust-fancyzones.exe --sethotkey win+shift+192`；保存前会试注册检测占用，被其它程序占用时会提示且不保存。本体用低层键盘钩子 `WH_KEYBOARD_LL` 消费热键，需保证本体在运行且未被安全软件拦截。
- **长按热键只触发一次**：这是预期行为，键盘钩子已过滤自动重复。
- **拖拽不出现覆盖层/不吸附**：确认 `fancyzones_shiftDrag` 等开关与当前布局存在；分区为空的退化自定义布局会被跳过；面板「套用到所选显示器」成功后才有可吸附的分区。
- **拖动管理员窗口不吸附并弹出提示**：本体未以管理员身份运行时不会吸附管理员权限窗口（对齐 FancyZones 行为），每个本体会话仅用托盘气泡提示一次（`enable_warnings_elevated_apps` 为 true 时）；点气泡上的「不再提示」会把该键写为 `false` 并持久化，之后不再弹框，也可在面板「高级 → 其它 → 提示提权窗口警告」或 `--set enable_warnings_elevated_apps=False` 关闭；以管理员身份运行 `rust-fancyzones.exe` 即可吸附此类窗口。
- **吸附后窗口尺寸异常**：开启 `fancyzones_restoreSize` 时拖出分区会恢复吸附前尺寸；若窗口粘在分区可用 `Win+Right`/`Win+PageDown` 重新切换。

## 寻找鼠标指针（晃动放大指针）

- **晃动鼠标后指针没有放大？** 触发条件为「700ms 时间窗内至少 2 次方向反转，且累计水平位移 ≥100 逻辑像素（高 DPI 按比例提高）」，慢慢左右移动或只朝一个方向移动不会触发；按住任意鼠标键（左/右/中/X1/X2）期间不触发（避免拖拽窗口、框选误触）；触发后 500ms 内不会重复触发。
- **怎么关掉？** 设置面板「高级 → 其它」取消「晃动鼠标时放大指针」，或 `app\rust-fancyzones.exe --set find_my_mouse=False`；本体热加载配置后立即卸载鼠标钩子并收起正在播放的动画，重新开启立即恢复监测。
- **放大过程中怎么提前结束？** 按 `Esc` 立即从当前不透明度淡出收尾；再快速晃动一次会从当前帧平滑接续重新放大（不会叠加覆盖层或闪烁）。
- **多显示器 / 高 DPI 下位置或大小不对？** 覆盖层按光标所在显示器的工作区与 DPI 生成（虚拟屏坐标可为负），屏边会自动裁剪；若换分辨率或显示器后覆盖层残留，`WM_DISPLAYCHANGE` 会收起动画，重新晃动即可。

## 更新失败

- **提示验签失败 / 缺少 `.sig`**：更新源必须同时提供 `SHA256SUMS.txt` 与 `SHA256SUMS.txt.sig`（官方发布由 CI 用 Secret `UPDATE_SIGNING_KEY` 签名）；`RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 只在调试构建对回环地址有效，发布版恒强制 HTTPS 与验签。
- **找不到可用更新包**：Windows 只认完整独立版 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`（v2.0.78 起；旧版客户端仍认旧名 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`），其它名字的归档（含旧的无 `-standalone` 归档）会被忽略。v2.0.75 起的归档顶层带同名目录（v2.0.78 起为 `rust-fancyzones-v<版本>-<os>-<arch>/`，此前为 `FancyZonesTray-v<版本>-<os>-<arch>/`），更新器 `update\archive_layout.rs` 会自动归一化，旧平铺归档同样可用；手工改包时保持「唯一顶层目录 + 内含 `rust-fancyzones.exe`、`LICENSE`、`THIRD-PARTY-NOTICES.md`」或直接平铺，二者任选其一。
- **检查更新失败**：访问 GitHub API 受限流或断网影响，仅提示失败不影响使用；可稍后重试或手动到 Releases 下载。
- **更新助手失败或卡住**：v2.0.126 起助手在旧托盘退出后**原地覆盖**当前安装目录（不再在安装目录同级创建 `.rust-fancyzones-new-*` / `-old-*` / `-failed-*`），新版文件先暂存到 `%TEMP%\rust-fancyzones-update\work-<pid>\payload`，被替换的旧文件备份在 `work-<pid>\backup`；任一文件写不进去（安装目录无写权限、被杀软/其它进程占用）就按备份回滚全部已覆盖文件并用旧版重启。失败原因写入 `%TEMP%\rust-fancyzones-update\apply-result.txt`，重启后的托盘约 3 秒后以「更新失败：<原因>」气泡提示，可据此关闭占用进程或给安装目录授权后重试。新托盘启动后只清理超过 24 小时的历史临时目录（不清理自身与近期目录）。

## 命令行与日志

- **PowerShell 抓不到 `--get` 等输出**：托盘是 GUI 子系统进程，直接 `exe --get > file` 可能为空，请用 `cmd /c "app\rust-fancyzones.exe --get > .tmp\get.txt"` 或 `Start-Process -Wait -RedirectStandardOutput`；CLI 恒返回 0，成功与否看输出内容。未知参数会打印支持的命令清单而不再拉起托盘。
- **`--set` 被拒绝**：只接受白名单内的键，并校验类型与范围（布尔 `True`/`False`、整数范围、颜色 `#RRGGBB`）；热键对象键请改用 `--sethotkey`；未知键不写入。
- **需要更多现场**：`rust-fancyzones.exe --core --version` / `--core --dump-zones` / `--core --zone-at` / `--core --probe` 可输出诊断信息；本体日志见上文路径。托盘自身没有日志文件，界面报错以弹窗或气泡为准。

## 构建与本机开发

- **`build.ps1` 报语法错**：脚本必须以 UTF-8 BOM 保存（Windows PowerShell 5.1 会按 GBK 解析无 BOM 文件）。
- **`cargo build` 报文件占用**：先结束运行中的 `rust-fancyzones` / `rust-fancyzones-core`（`build.ps1` 会自动处理）；若仍报 `target\release\.fingerprint` 拒绝访问，确认没有残留的 `cargo`/`rustc` 进程后重试。
- **测试不要写真实配置**：设 `RUST_FANCYZONES_CONFIG_DIR` 指向 `.tmp\` 下的副本，或直接跑 `scripts\smoke-p2.ps1`；临时产物统一放 `.tmp\`，会话结束清理（见 `docs/temp-files.md`）。
- **常见验证命令**：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`、`.\build.ps1 -NoZip -NoRestart`、`.\scripts\smoke-p2.ps1`、`.\scripts\probe-t33.ps1`、`.\scripts\probe-t39.ps1`。

## 平台限制

- **macOS**：已有原生托盘/面板与吸附后端代码，但本机未做真机链接与辅助功能授权验收；归档依赖 `macos-latest` CI runner（当前非阻塞）。
- **Release 里找不到 macOS 归档**：正常现象，不是漏传。截至 v2.0.79，所有历史 Release 的 macOS 资产数都是 0——GitHub hosted macOS runner 长期排不到（`runner_name` 恒为空、排队 30 分钟以上被 `cancelled`），叠加 `scripts\package.sh` 里 `$var` 紧跟全角括号导致 `unbound variable` 的打包 bug（v2.0.79 已改为 `${var}`）。修复后无需人工补传：`build.yml` 的 `attach-macos` 会在任一次 macOS 构建成功后自动合并资产、重算并重签 `SHA256SUMS.txt`。主动重试只能网页点 Re-run（本机 PAT 无 `actions:write`）或 push 提交触发；若长期拿不到，可换付费 macOS 大机型或自托管 Mac runner（见 `docs\TASKS.md` T-52）。
- **Linux**：仅共享配置核心与 CLI，无托盘、面板与窗口吸附；`--monitors` / `--apply-layout` 返回未实现提示。
