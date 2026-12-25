# 任务清单

唯一任务清单。只做这里面的项；新想法先落进本文件再执行。
状态三区：**未完成 / 已完成 / 受阻**。受阻项必须写明缺什么、谁来解。

## 未完成

按顺序做，一次一条。

### T-1 布局切换：面板里选布局，套到指定显示器

来源：`docs/roadmap.md` 待做 1。

要写 `applied-layouts.json`。难点不在写文件，在条目主键是 `device.monitor-instance`（形如 `5&2b41c003&3&UID413957`），分辨率或接口一变就生成新条目。

`applied-layout` 里必须带上与目标布局一致的 `type`、`zone-count`、`sensitivity-radius`；写错的后果不是崩溃，而是本体解析失败后静默回落到默认布局。

验收：
- 选一个自定义布局套到某显示器，本体不重启即生效（拖窗口进分区能吸附）
- `applied-layouts.json` 改动前有备份，解析失败能从备份恢复
- 换分辨率/换接口后再套一次，仍然落在正确显示器上

### T-2 编辑器热键冲突预检

来源：`docs/roadmap.md` 待做 2。

`RegisterHotKey` 失败只写本体日志，界面无感知。做法：面板保存前先 `RegisterHotKey` + `UnregisterHotKey` 试注册一次，占用则提示而不是静默失败。

验收：拿一个已被占用的组合键（例如另一个程序注册过的）录制保存时，面板给出明确提示，`settings.json` 里旧热键保持不动。

### T-3 self-contained 发布

来源：`docs/roadmap.md` 待做 3。

托盘与编辑器目前都是框架依赖，裸机要另装 .NET 11 桌面运行时。改 `-p:SelfContained=true` 体积 +约 100 MB，需重走一遍 `FancyZonesEditor` 的发布流程。

验收：在没装 .NET 11 桌面运行时的机器（或临时清空 PATH 的干净环境）上解压即用。

### T-4 托盘界面多语言

来源：`docs/roadmap.md` 待做 4。

`app\` 里已有 zh-CN / en-US / zh-TW / ja-JP 四套资源，但托盘与面板文案是硬编码中文。要引入 `.resx` 并按系统 UI 语言取文案。

验收：切换系统显示语言后重启托盘，菜单与面板跟随切换。

### T-5 补齐剩余设置项

来源：`docs/roadmap.md` 待做 5。

`docs/settings-reference.md` 里标 ⬜ 的项，主要是布局名标签那组和各类颜色。价值不高，按需补，优先级排在最后。

验收：补一项就对照本体行为验一项，不批量堆 UI。

## 已完成

- **T-6 许可合规修复（A+B）**（2026-12-25）：对照上游核对后，源码层合规、二进制分发不合规（`app\` 与 zip 里 0 个许可文件，MIT 要求随副本附带声明）。已改 `LICENSE`（版权人 Sutchan，保持纯 MIT 正文以免 GitHub 误判成 Other）、新建 `THIRD-PARTY-NOTICES.md`（8 组组件的版本与条款，逐条取自 NuGet 缓存里的 `.nuspec`，附 Microsoft MIT 全文）、README 加非官方声明与「许可」段、`build.ps1` 打包前把两个许可文件拷进 `app\`。产物 37 → 39 文件，仓库转公开，`v1.0.1` 资产已换成带许可的包。
- **T-0 建立接力基础设施**（2026-12-25）：建 `docs/TASKS.md`、`docs/STATE.md`；同时修掉两个基线缺陷——构建被运行中的托盘锁文件搞挂（`build.ps1` 加停机/重启）、CLI 输出在 PowerShell 里抓不到（`Program.cs` 不再对重定向的输出调 `AttachConsole`，文档改用 `cmd /c` 取值）。
- 从 PowerToys 源码单独构建 FancyZones 本体（静态 CRT + LTCG，1.11 MB）
- 托盘宿主：图标、编辑器入口、重启、配置目录、开机自启、退出
- 启动时锁定工作目录，修掉热键找不到编辑器的隐患
- 设置面板：23 个开关 + 高亮色 + 不透明度 + 排除应用
- 设置热加载（依赖本体自带 FileWatcher，无需重启）
- 命令行 `--get / --set / --sethotkey / --layouts / --path`
- 自启快捷方式在程序搬目录后自动重建
- 布局列表（只读）：列出自定义布局、结构、占用显示器
- 编辑器热键录制（实测 Win+Alt+` 切换后立即生效，切回原键同样生效）
- 修掉滚轮误改滑块、焦点自动滚到底部两个交互问题
- 发布到 GitHub：`sutchan/powertoys-fancyzones`（私有），`v1.0.0` Release 含 `fancyzones-standalone.zip`

## 受阻

- 无

## 明确不做

- 不接管布局编辑：增删改仍交给官方编辑器（同 `roadmap.md`）
- 不修改 PowerToys 源码
- 不附带安装程序：解压即用
