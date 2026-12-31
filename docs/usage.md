> 维护者：Sut（sutchan） · 更新日期：2026-12-30 · 适用版本：2.0.120

# 使用指南

面向直接使用 `rust-fancyzones` 的读者：安装后怎么启动、界面怎么操作、常用功能有哪些、命令行怎么用。安装包获取、从源码构建与依赖说明见 [`README.md`](../README.md)，逐项设置键见 [`settings-reference.md`](settings-reference.md)。

## 1. 获取与首次启动

1. 从 [Releases](https://github.com/sutchan/rust-fancyzones/releases/latest) 下载 `rust-fancyzones-v<版本>-windows-x64-standalone.zip`（ARM64 选 `-windows-arm64-standalone.zip`）。
2. 解压到任意目录，归档内顶层目录 `rust-fancyzones/` 含 3 个文件：`rust-fancyzones.exe`、`LICENSE`、`THIRD-PARTY-NOTICES.md`。
3. 双击 `rust-fancyzones.exe`（无参数）启动托盘宿主，托盘图标出现在通知区域；程序会自动以 `--core` 拉起本体。
4. 右键托盘图标选择「设置…」或双击托盘图标打开设置面板；选择「打开布局编辑器」或按 `Win+Shift+\`` 打开编辑器。
5. 首次使用先在面板「布局」页选中一个布局，确认目标显示器后点「套用到所选显示器」，之后拖拽窗口即可吸附。

> 与官方 PowerToys FancyZones **不能同时运行**：两者共用配置目录与同名配置文件，并会互相抢占吸附行为，请二选一。

## 2. 托盘与设置面板

**托盘菜单**：打开布局编辑器、设置…、重启 rust-fancyzones、打开配置目录、开机自启、检查更新…、退出（退出时可选择同时关闭本体）。双击托盘图标进入设置面板。

设置面板为原生 Win32 界面，默认 660×700，共 5 个标签页：

| 标签页 | 作用 |
|---|---|
| 常规 | 拖动与吸附、窗口行为、启动（开机自启开关读写 `Startup\rust-fancyzones.lnk`，不写入 `settings.json`） |
| 布局 | 布局切换、布局列表与目标显示器；选中后「套用到所选显示器」，双击布局可进编辑器 |
| 外观 | 外观（分区颜色、不透明度、高亮等）、布局名标签 |
| 高级 | 热键（编辑器 / 下一标签页 / 上一标签页 / 旋转模式）、排除的应用、其它 |
| 关于 | 版本与许可信息、备份与恢复 |

- 点「保存并生效」后写盘，本体通过内容指纹热加载立即重载，一般无需重启。
- 布尔项是自绘开关（可 Tab 聚焦、空格切换，悬停给出完整说明）；枚举项是下拉框；热键保存前会试注册检测占用并查重，冲突时提示且不保存。
- 界面语言支持简体中文 / 繁體中文 / English / 日本語，默认跟随系统 UI 语言；可用环境变量 `RUST_FANCYZONES_LANG`（`zh-CN` / `zh-TW` / `en-US` / `ja-JP`）覆盖，更改系统语言后需重启托盘。

## 3. 布局编辑器

通过托盘菜单、面板布局页双击或 `Win+Shift+\`` 打开（也可 `rust-fancyzones.exe --editor`）。当前版本的能力：

- 列出已有自定义布局并查看分区预览（按目标显示器等比缩放）。
- 新建布局：内置 2×2 网格、两列、三列、两行、三行、3×3 网格六种模板，自动命名「新布局 N」。
- 删除布局：确认后同步清理 `applied-layouts.json` 引用与 `default-layouts.json` 默认引用。
- 改名、改网格间距；保存后同步已套用条目并触发热加载。
- **网格布局**：在预览区拖动选择单元格合并为一个分区（双击已合并分区拆回单元格）；拖动内部边线调整行列比例（磁吸均分点，写回 `rows-percentage` / `columns-percentage`）。
- **画布布局**：拖动分区移动，拖动四角或四边中点八向手柄缩放（带磁吸对齐），双击分区删除，双击空白处新增（写回 `info.zones`）。
- **默认布局**：右下「默认…」菜单把选中布局设为水平/垂直默认或恢复内置默认（写 `default-layouts.json`），列表以 `[水平默认]` / `[垂直默认]` 标记。
- **快速切换热键**：热键框按 `0–9` 即时录制并提示冲突，清空即取消，保存写入 `layout-hotkeys.json`。

## 4. 常用交互与默认热键

| 动作 | 操作 |
|---|---|
| 拖拽吸附 | 按住 `Shift` 拖动窗口，松开时吸附到光标所在分区；可配置悬停切换、拖动半透明、子/弹窗吸附等 |
| 键盘吸附 | `Win+方向键` 把当前窗口移到鼠标所在显示器的对应分区 |
| 快速套用布局 | `Win+Ctrl+Alt+数字`（需在编辑器为布局分配 0–9 热键，并开启快速布局切换） |
| 切换同一分区内的窗口 | `Win+PageDown` / `Win+PageUp` |
| 旋转模式 | 按住 `Alt+X`，再按 `←`/`→` 预览跨显示器轮转，松开后窗口移动到相邻显示器（默认关闭） |
| 布局名标签 | 切换布局后在屏幕九宫格位置显示布局名，位置/字号/颜色/时长可调 |
| 寻找鼠标指针 | 快速左右晃动鼠标，在光标处放大显示指针并自动淡出；动画期间临时隐藏系统光标、指针实时跟手并跟随形状切换（箭头/I 形/手形等）；`Esc` 提前结束 |

默认热键：打开布局编辑器 ``Win+Shift+` ``；下一标签页 `Win+PageDown`；上一标签页 `Win+PageUp`；旋转模式按住 `Alt+X`。全部可在面板「高级 → 热键」录制或用 `--sethotkey` 修改。

## 5. 命令行

`rust-fancyzones.exe` 同时是脚本工具。所有 `--` 开头的参数由 CLI 处理并恒返回退出码 0，成败以输出内容为准。外壳是 GUI 子系统进程，PowerShell 直接 `$x = exe --get` 或 `exe --get > file` 可能抓不到输出，脚本化时请用 `cmd /c "... > file"` 或 `Start-Process -Wait -RedirectStandardOutput`。

```powershell
# 查看版本 / 配置路径 / 常用项当前值
app\rust-fancyzones.exe --version
app\rust-fancyzones.exe --path
app\rust-fancyzones.exe --get

# 写设置（--set 键=值 或 --set=键=值，可重复；只接受 45 个已知键中的非热键键）
app\rust-fancyzones.exe --set fancyzones_shiftDrag=True
app\rust-fancyzones.exe --set=fancyzones_highlight_opacity=25
app\rust-fancyzones.exe --set find_my_mouse=False

# 写热键：省略键名默认改编辑器热键；名称可用 editor / nextTab / prevTab / monitorRotation
app\rust-fancyzones.exe --sethotkey win+shift+`
app\rust-fancyzones.exe --sethotkey nextTab win+ctrl+k
app\rust-fancyzones.exe --sethotkey monitorRotation=alt+x

# 给自定义布局分配 / 移除 0–9 快速切换热键（目标可用布局名或 uuid，none 移除）
app\rust-fancyzones.exe --layout-hotkey 我的布局 1
app\rust-fancyzones.exe --layout-hotkey "{GUID}" none

# 列出布局与占用 / 当前显示器 / 套用布局 / 从备份回滚已套用绑定
app\rust-fancyzones.exe --layouts
app\rust-fancyzones.exe --monitors
app\rust-fancyzones.exe --apply-layout 主显示器 2
app\rust-fancyzones.exe --restore-applied

# 打开面板 / 检查与安装更新
app\rust-fancyzones.exe --settings
app\rust-fancyzones.exe --check-update
app\rust-fancyzones.exe --update
```

参数与返回约定：

| 命令 | 参数 | 输出 / 结果 |
|---|---|---|
| `--version` | 无 | `rust-fancyzones <版本>`（`--core --version` / `--editor --version` 打印各自角色名与同一版本号） |
| `--path` | 无 | 仅打印 `settings.json` 绝对路径 |
| `--get` | 无 | 首行配置文件路径，随后打印常用键当前值（热键为文本描述，排除应用用 `\|` 连接每行） |
| `--set` | `键=值`，可重复 | 逐项回显 `键 := 值`，写盘成功打印「已保存，rust-fancyzones 会自动重载。」；非法键/值只打印原因并跳过 |
| `--sethotkey` | `[名称] 组合` 或 `名称=组合` | 写回热键；Windows 下会试注册检测占用并与其它热键查重，失败打印原因不写入 |
| `--layout-hotkey` | `<布局名或uuid> <0-9\|none>` | 写 `layout-hotkeys.json`；数字已被其它布局占用时拒绝并提示 |
| `--layouts` | 无 | 列出布局名、几何类型、已套用显示器（无布局时提示「还没有自定义布局」） |
| `--monitors` | 无 | 列出显示器序号、实例 ID、序列号等（Linux 返回未实现提示） |
| `--apply-layout` | `<布局名或uuid> <显示器序号或实例>` | 写入 `applied-layouts.json`，失败返回具体原因（Linux 未实现） |
| `--restore-applied` | 无 | 用 `applied-layouts.json.bak` 回滚已套用绑定 |
| `--check-update` / `--update` | 无 | 检查 / 下载并安装更新；签名或网络失败时只输出提示 |
| `--settings` | 无 | 打开设置面板 |
| 未知 `--xxx` | — | 打印支持的命令清单，不拉起托盘 |

`--set` 的值按类型推断：能解析为布尔就写布尔（颜色键始终按字符串），能解析为整数就写整数，否则写字符串；白名单之外的键与越界值会被拒绝。完整键表见 [`settings-reference.md`](settings-reference.md)。

### 诊断与自动化探针

| 调用 | 参数 | 用途 |
|---|---|---|
| `rust-fancyzones.exe --core` | `--version` / `--dump-zones` / `--zone-at x,y` | 本体版本、分区转储、坐标命中查询 |
| `rust-fancyzones.exe --core` | `--probe` | 只读探针：离屏覆盖层像素、几何重算、窗口重摆；输出 `PROBE PASS/FAIL`，有失败项退出码 1 |
| `rust-fancyzones.exe --editor` | `--version` / `--probe` | 编辑器版本检查；`--probe` **会写配置**，必须在隔离配置目录运行（`scripts\probe-t39.ps1` 已封装） |

### 使用隔离配置目录

不想动真实配置时，把配置目录指到仓库 `.tmp\` 下的副本（规范见 [`temp-files.md`](temp-files.md)）：

```powershell
$env:RUST_FANCYZONES_CONFIG_DIR = ".\.tmp\config-test"
New-Item -ItemType Directory -Force $env:RUST_FANCYZONES_CONFIG_DIR | Out-Null
Copy-Item "$env:LOCALAPPDATA\Microsoft\PowerToys\FancyZones\*" $env:RUST_FANCYZONES_CONFIG_DIR
cmd /c "app\rust-fancyzones.exe --get > .tmp\fz-get.txt"
```

## 6. 备份与恢复

设置面板「关于」页 →「备份与恢复」：

- **导出备份**：把 6 类配置文件（`settings.json`、`custom-layouts.json`、`default-layouts.json`、`applied-layouts.json`、`layout-hotkeys.json`、`app-zone-history.json`）打包为单个 JSON，默认保存到 `<配置目录>\backups\fancyzones-backup-v1-YYYYMMDD-HHMMSS.json`，也可另存为。
- **从文件恢复**：选中历史备份或通过文件对话框选择 `.json`；先校验版本与每项校验和，再列出新增 / 覆盖 / 跳过项并确认。覆盖前会把现有文件备份为 `<文件名>.restore.bak`。
- 恢复完成后不会自动重启托盘；若热键或布局未立即生效，请重启托盘。备份文件校验失败时不会修改任何配置。

## 7. 更新

- 启动约 3 秒后静默检查一次更新（有新版仅气泡提醒）；托盘菜单「检查更新…」与面板「检查更新」按钮为手动检查，确认后下载并安装。
- 更新包必须通过 `SHA256SUMS.txt` 与分离签名 `.sig`（RSA-2048）验签，再按清单哈希核对；失败自动回滚。
- 更新源与环境变量见 [`README.md`](../README.md)「环境变量」。

## 8. 相关文档

- 设置键、默认值与范围：[`settings-reference.md`](settings-reference.md)
- 故障排查：[`troubleshooting.md`](troubleshooting.md)
- 架构与数据文件：[`architecture.md`](architecture.md)
- 模块 / 接口说明：[`module-reference.md`](module-reference.md)
