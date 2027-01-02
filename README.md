![rust-fancyzones：托盘 · 设置面板 · 布局列表](docs/banner.png)

# rust-fancyzones

> **非官方项目。** 与 Microsoft 无关联，也未获其认可或背书。PowerToys、FancyZones 是 Microsoft Corporation 的商标，此处仅用于说明功能对应关系。许可见 [`LICENSE`](LICENSE) 与 [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md)。

**维护者**：Sut（[@sutchan](https://github.com/sutchan)） · **更新日期**：2027-01-02 · **当前版本**：2.0.177

## 项目简介与目标

`rust-fancyzones` 是 PowerToys **FancyZones** 的独立重写版：托盘宿主、设置面板、吸附本体（拖拽/键盘吸附、热键、分区覆盖层）与布局编辑器全部用 **Rust + 原生 Win32** 实现，编译为**一枚** `rust-fancyzones.exe`，**不依赖 .NET 运行时**。

- **轻量单文件**：`app\` 只有 `rust-fancyzones.exe`（约 900 KB）与两份许可文件共 3 个文件，原版安装体积约 678.9 MB。
- **单文件三角色**：同一枚 exe 按首个参数切换角色——无参数是托盘，`--core` 是吸附本体，`--editor` 是布局编辑器（程序内部拉起时自带开关）。
- **配置兼容**：沿用 PowerToys FancyZones 配置目录与 `settings.json` / `custom-layouts.json` / `applied-layouts.json` 格式，写入前备份、写后校验，未识别的键原样保留。
- **可脚本化**：命令行与自动化探针可直接读写设置、套用布局、检查更新与诊断。
- **跨平台分层**：Windows 功能完整；macOS 已完成原生界面与吸附后端代码（待真机验收）；Linux 仅共享配置核心与命令行。

当前版本 **2.0.177**（版本单一来源：`Cargo.toml` 的 `version`）。本仓库包含全部源码，`app\`、`dist\` 是构建产物，不进入版本库。

## 功能特性

**吸附与窗口管理**

- 拖拽吸附（按住 Shift）与鼠标悬停切换、拖动半透明、子/弹窗吸附、吸附后取消圆角等完整拖拽选项。
- 键盘吸附：接管 `Win+方向键`（把当前窗口移到鼠标所在显示器的对应分区），支持跨显示器移动、分区横跨多显示器、所有显示器同一布局。
- 布局切换：快速布局切换热键（`Win+Ctrl+Alt+数字` 直接套用）、滚轮切换布局、切换时闪现分区。
- 布局名标签：切换布局后在屏幕按九宫格位置显示布局名（可调字号、内边距、时长、颜色、位置）。
- 窗口行为：换布局/换分辨率后重排窗口、新窗口回到上次分区、新窗口开在活动显示器、移动时恢复原大小等。
- 4 个可录制、也可用命令行设置的热键（编辑器、下一/上一标签页切换、旋转模式）加上由布局编辑器分配的 `Win+Ctrl+Alt+数字` 快速布局切换热键。
- 排除应用列表（每行一个进程名）。
- 寻找鼠标指针：快速左右晃动鼠标，在光标处平滑放大显示指针（柔和光晕 + 轻微回弹，约 0.8s 自动淡出），便于在密集窗口中找回指针；按 `Esc` 可提前结束，再晃动一次可平滑重启；可在「高级 → 其它」或 `--set find_my_mouse=false` 关闭。

**托盘与设置面板**

- 托盘菜单：打开布局编辑器、设置…、重启 rust-fancyzones、打开配置目录、开机自启、检查更新…、退出（可选同时关闭本体）。
- 设置面板为原生 Win32 界面，默认窗口 660×700（按 DPI 缩放并按工作区钳制，小屏或高缩放下可滚动并记忆各页滚动位置），共 6 个标签页：
  - **常规**：拖动与吸附、窗口行为、启动（开机自启开关直接读写启动文件夹快捷方式 `Startup\rust-fancyzones.lnk`，不写入 `settings.json`）；
  - **布局**：布局切换、布局列表与目标显示器（选中后可一键套用，双击进编辑器）；
  - **外观**：外观、布局名标签；
  - **高级**：热键（编辑器 / 下一标签页 / 上一标签页 / 旋转模式）、排除的应用、其它；
  - **关于**：版本、平台、许可与项目主页/许可证入口；
  - **备份**：备份与恢复（导出 / 从文件恢复 / 打开备份目录），自 v2.0.176 起从关于页独立成页。
- 每个分组框都是自绘的：标题条带 ▾/▸ 箭头，点一下收起/展开该分组（只在本面板会话内有效，不写配置）；箭头、边框与底色全部取系统颜色。
- 控件覆盖全部 **48 个设置键**（29 个自绘开关 + 4 个热键 + 6 个颜色 + 1 个滑块 + 5 个整数输入 + 2 个下拉 + 1 个排除应用列表），保存时按范围收敛；热键录制后保存前会试注册探测冲突，并与其它已配置热键查重，冲突时提示且不保存。
- 布尔开关为自绘开关（右侧胶囊 + 标题下一句行内说明，支持 Tab 聚焦、空格切换，悬停仍给出完整说明）；两个枚举设置（重叠判定算法、布局名标签位置）为下拉选择，选项顺序与取值对齐上游 FancyZones。
- 写盘后本体通过内容指纹热加载立即重载，一般无需重启。
- 四语言界面：简体中文（默认）/ 繁体中文 / English / 日本語，按系统 UI 语言自动选择，缺失回退简中。

**布局编辑器**

- 内置 Rust 原生布局编辑器（`--editor`），自 v2.0.69 起实现、v2.0.71 完成闭环，v2.0.73 起旧 C# WPF 编辑器与 .NET 运行时已从运行目录、更新校验与打包流程移除。
- 能力：列出已有自定义布局、查看分区预览（按目标显示器等比缩放）、新建（从 2×2 网格、两列、三列、两行、三行、3×3 网格六种内置模板中选一种，自动命名「新布局 N」）、删除（确认后同步清理 `applied-layouts.json` 引用与 `default-layouts.json` 默认引用）、改名与改网格间距、网格布局拖动选择单元格合并为一个分区（双击已合并分区可拆回单元格）、拖动网格内部边线调整行列比例（磁吸均分点，写回 `rows-percentage` / `columns-percentage`）、画布（canvas）布局拖动分区移动 / 拖动八向手柄缩放（自动磁吸对齐）/ 双击分区删除 / 双击空白处新增分区、默认布局管理（「默认…」菜单把选中布局设为水平/垂直默认或恢复内置默认，写 `default-layouts.json`，列表以 [水平默认] / [垂直默认] 标记）、分配 0–9 快速切换热键（热键框按 0–9 即时录制、即时提示占用冲突，清空即取消；写 `layout-hotkeys.json`）；保存后同步已套用条目并触发本体热加载。
- 提权窗口警告：本体未提权时拖拽管理员窗口不吸附，托盘弹出带「不再提示」按钮的警告气泡（每会话一次）；点按钮或关闭 `enable_warnings_elevated_apps` 开关后不再提示。

**更新与分发**

- 应用内更新：启动约 3 秒后静默检查（仅气泡提醒），托盘/面板可手动检查并确认后下载；Windows 只接受与版本、架构匹配的 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`。
- 信任链：先验签 Release 的 `SHA256SUMS.txt`（分离签名 `SHA256SUMS.txt.sig` + 内嵌 RSA-2048 公钥），再用验签过的哈希核对更新包；解压前检查条目与数量，失败自动回滚。
- 发版归档：Windows `rust-fancyzones-v<版本>-windows-x64-standalone.zip` / `-windows-arm64-standalone.zip`；macOS `...-macos-x64.zip` / `...-macos-arm64.zip`（CI 受 runner 供给影响，部分 Release 暂无 macOS 资产）；Linux `...-linux-x64.tar.gz` / `...-linux-arm64.tar.gz`。归档内顶层目录固定为 `rust-fancyzones/`，Windows 归档内含 3 个文件。

**多平台现状**

| 平台 | 状态 | 说明 |
|---|---|---|
| Windows 10/11 | 完整可用 | 托盘、设置面板、吸附本体、原生布局编辑器与更新器全部可用 |
| macOS | 代码完成，待真机验收 | 原生 AppKit 菜单栏托盘与设置面板、Accessibility + Quartz 吸附后端；布局绑定独立存 `macos-layouts.json`；仅通过特性模拟检查与单测 |
| Linux | 共享核心 / 命令行可用 | 配置、命令行与布局解析可用；无托盘、面板与吸附，`--monitors` / `--apply-layout` 返回未实现提示 |

## 安装与配置

### 下载安装（Windows）

1. 从 [Releases](https://github.com/sutchan/rust-fancyzones/releases/latest) 下载 `rust-fancyzones-v<版本>-windows-x64-standalone.zip`（ARM64 选 `-windows-arm64-standalone.zip`）。
2. 解压到任意目录（归档顶层是 `rust-fancyzones/`，内含 `rust-fancyzones.exe`、`LICENSE`、`THIRD-PARTY-NOTICES.md`）。
3. 双击 `rust-fancyzones.exe` 启动托盘；右键托盘图标可打开「打开布局编辑器」「设置…」与「开机自启」。
4. 需要开机自启时勾选托盘「开机自启」或设置面板「常规 → 启动」；程序被移动到其他目录后会自动重建快捷方式。

> 与官方 PowerToys **不能同时运行**：两者共用配置目录与同名配置文件，且会互相抢占吸附行为。

### 配置目录与数据文件

| 平台 | 配置目录（可用 `RUST_FANCYZONES_CONFIG_DIR` 覆盖） |
|---|---|
| Windows | `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\` |
| macOS | `~/Library/Application Support/FancyZones/` |
| Linux | `$XDG_CONFIG_HOME/fancyzones/` 或 `~/.config/fancyzones/` |

| 文件 | 内容 | 写入方式 |
|---|---|---|
| `settings.json` | 48 个配置项（`properties.<键>.value` + 未知键保留；含 4 个热键键） | `store::Store`（先备份 `.bak`、临时文件替换、写后校验） |
| `custom-layouts.json` | 自定义布局（分区网格/画布） | 原生布局编辑器（写后校验） |
| `applied-layouts.json` | 各显示器的已套用布局绑定 | `applied.rs`（用 `fs::copy` 覆盖以触发热加载；主文件损坏可从 `.bak` 恢复） |

完整键名、含义、默认值与范围见 [`docs/settings-reference.md`](docs/settings-reference.md)。

### 环境变量

| 变量 | 作用 |
|---|---|
| `RUST_FANCYZONES_CONFIG_DIR` | 指定配置目录（测试/多实例隔离），不读真实配置 |
| `RUST_FANCYZONES_LANG` | 强制界面语言：`zh-CN` / `zh-TW` / `en-US` / `ja-JP`（默认按系统 UI 语言） |
| `RUST_FANCYZONES_UPDATE_URL` | 覆盖更新源（默认 `https://api.github.com/repos/sutchan/rust-fancyzones/releases/latest`）；发布构建仅允许 HTTPS |
| `RUST_FANCYZONES_UPDATE_ALLOW_INSECURE` | 仅调试构建生效：设为 `1` 时对回环地址放行 `http://` 更新源并跳过验签（本地演练用） |
| `RUST_FANCYZONES_NO_FIRST_RUN` | 设为任意值时打开面板不弹首次引导（截图/自动化用） |

### 从源码构建

要求：Rust `1.88+`（`stable-x86_64-pc-windows-msvc`，链接器随 Visual Studio 安装）与 PowerShell（5.1 或 7）。依赖只用本机缓存，本地 cargo 命令一律加 `--offline --locked`（不联网、不改锁文件；CI 用 `--locked`）。

**构建分工（统一口径）**：发布资产只由 GitHub Actions 产出（`.github/workflows/build.yml`：Windows x64/arm64、Linux x64/arm64、macOS x64/arm64 + 校验和 + 签名 + Release）。本地 `build.ps1` 仅用于开发编译与冒烟，它打的包固定叫 `dist\rust-fancyzones-v<版本>-windows-x64-local.zip`，与发布用的 `-standalone.zip` 刻意区分，不要上传到 Release。

```powershell
.\build.ps1                 # 本地 release 构建 → app\，并打 local 自测包
.\build.ps1 -NoZip          # 不打 zip
.\build.ps1 -NoRestart      # 构建后不自动拉起托盘
.\build.ps1 -CleanTmp       # 同时清理 .tmp\（保留 msvc-lib）
```

构建前需关闭正在运行的托盘/本体/编辑器（三者是同一枚 exe 的角色，运行中会锁文件）；`build.ps1` 会自动结束 `app\` 与 `target\release\` 侧的旧进程，组装时会清掉 `app\` 内除 exe 与两份许可文件外的旧残留。需要与发布同形态的归档（例如排查更新包）时用打包脚本：

```powershell
.\scripts\package.ps1 -Target x86_64-pc-windows-msvc -Standalone   # Windows 归档（写 dist\）
```

```bash
cargo build --release --locked --target aarch64-apple-darwin
bash scripts/package.sh aarch64-apple-darwin                       # macOS / Linux 归档
```

提交前门禁（要求零 error 零 warning）：

```powershell
cargo fmt --all -- --check
cargo clippy --offline --locked --all-targets -- -D warnings
cargo test --offline --locked
```

本机缺少 Windows SDK 导入库（报 `LNK1181: 无法打开输入文件“kernel32.lib”` 或找不到 `link.exe`）时，先运行 `.\scripts\prepare-msvc-libs.ps1` 生成应急库到 `.tmp\msvc-lib\`（`build.ps1` 会自动接入；手工跑 cargo 前先 `. .\.tmp\msvc-lib\env.ps1`）。

## 使用示例

更完整的上手步骤、界面操作与命令行参数说明见 [`docs/usage.md`](docs/usage.md)。

### 托盘与设置面板

右键托盘图标：打开布局编辑器、设置…、重启 rust-fancyzones、打开配置目录、开机自启、检查更新…、退出；双击托盘图标打开设置面板。设置面板如下（截图为 v2.0.75 实拍，当时为 4 个标签页；v2.0.79 起新增第 5 个「关于」页，高级页「热键」分组现有 4 个热键输入框）：

![设置面板：常规](docs/settings-general.png)

![设置面板：布局](docs/settings-layouts.png)

![设置面板：外观](docs/settings-appearance.png)

![设置面板：高级](docs/settings-advanced.png)

默认热键：

| 动作 | 默认组合 | 说明 |
|---|---|---|
| 打开布局编辑器 | ``Win+Shift+` `` | 全局生效 |
| 下一 / 上一标签页窗口 | `Win+PageDown` / `Win+PageUp` | 在同一分区内环形切换窗口（需开启 `fancyzones_windowSwitching`，默认开启） |
| 旋转模式 | 按住 `Alt+X` + `←`/`→` | 按住期间在所有显示器显示暗色底幕、窗口轮廓与显示器内容编号（按显示器顺序编号，轮转后编号随窗口移动）；按方向键后延迟 760ms 把窗口按比例移到相邻显示器（需开启旋转模式，默认关闭） |
| 快速套用布局 | `Win+Ctrl+Alt+数字` | 由布局编辑器分配 0–9 热键（需开启快速布局切换） |

### 命令行

外壳同时是脚本工具。输出会附着到调用它的终端；GUI 子系统进程在 PowerShell 里直接 `$x = exe --get` 或 `exe --get > file` 可能抓不到输出，脚本化时请用 `cmd /c "... > file"` 或 `Start-Process -Wait -RedirectStandardOutput`。

```powershell
# 版本 / 配置文件路径 / 当前设置
app\rust-fancyzones.exe --version
app\rust-fancyzones.exe --path
app\rust-fancyzones.exe --get

# 改设置（--set 键=值 或 --set=键=值，可重复多个）
app\rust-fancyzones.exe --set fancyzones_shiftDrag=True
app\rust-fancyzones.exe --set=fancyzones_highlight_opacity=25

# 改热键：省略热键名默认写编辑器热键；名称可用 editor / nextTab / prevTab / monitorRotation
app\rust-fancyzones.exe --sethotkey win+shift+`
app\rust-fancyzones.exe --sethotkey nextTab win+ctrl+k
app\rust-fancyzones.exe --sethotkey monitorRotation=alt+x

# 给自定义布局分配 / 移除 0–9 快速切换热键（目标可用布局名或 uuid，none 移除）
app\rust-fancyzones.exe --layout-hotkey 我的布局 1
app\rust-fancyzones.exe --layout-hotkey "{GUID}" none

# 列出布局与占用情况 / 当前显示器（序号、实例、序列号）
app\rust-fancyzones.exe --layouts
app\rust-fancyzones.exe --monitors

# 把布局套用到指定显示器（布局名或 uuid + 显示器序号或实例）
app\rust-fancyzones.exe --apply-layout 主显示器 2

# 用 applied-layouts.json.bak 回滚已套用绑定
app\rust-fancyzones.exe --restore-applied

# 打开设置面板
app\rust-fancyzones.exe --settings

# 检查更新 / 下载并应用更新（Windows 仅接受完整独立版资产）
app\rust-fancyzones.exe --check-update
app\rust-fancyzones.exe --update
```

**写盘与校验**：`--set` 只接受白名单内的非热键键（48 个设置键中 4 个热键键请用 `--sethotkey`），按类型校验布尔/整数范围/`#RRGGBB` 颜色；`--sethotkey` 严格解析组合键并拒绝未知令牌与越界键码。Windows 下 `--sethotkey` 与面板保存同路径：与当前配置相同放行，否则试注册检测占用，并与其它已配置热键查重。未知 `--` 参数会打印支持的命令清单而不会静默拉起托盘；以 `--` 开头的参数恒返回退出码 0，成败请看输出内容。`--layout-hotkey` 写 `layout-hotkeys.json`（一个数字键只能对应一个布局，占用时拒绝并提示）。

### 诊断与自动化探针

| 调用 | 参数 | 用途 |
|---|---|---|
| `rust-fancyzones.exe --core` | `--version` / `--dump-zones` / `--zone-at x,y` | 本体版本、分区转储、坐标命中查询 |
| `rust-fancyzones.exe --core` | `--probe` | 只读探针：离屏覆盖层像素、几何重算、窗口重摆；输出 `PROBE PASS/FAIL` 与汇总，有失败项时退出码 1 |
| `rust-fancyzones.exe --editor` | `--version` / `--probe` | 原生编辑器诊断；`--probe` **会写配置**，必须指向隔离配置目录（`scripts\probe-t39.ps1` 已封装） |

三个角色都认 `--version`，分别打印 `rust-fancyzones` / `rust-fancyzones-core` / `rust-fancyzones-editor` 加版本号。

### 使用隔离配置目录调试

不想动真实配置时，把配置目录指到仓库的 `.tmp\` 临时目录（规范见 [`docs/temp-files.md`](docs/temp-files.md)）：

```powershell
$env:RUST_FANCYZONES_CONFIG_DIR = ".\.tmp\config-test"
New-Item -ItemType Directory -Force $env:RUST_FANCYZONES_CONFIG_DIR | Out-Null
Copy-Item "$env:LOCALAPPDATA\Microsoft\PowerToys\FancyZones\*" $env:RUST_FANCYZONES_CONFIG_DIR
cmd /c "app\rust-fancyzones.exe --get > .tmp\fz-get.txt"
```

## 依赖项说明

- **运行时依赖**：无（不依赖 .NET、Python 或额外运行库）。Windows 更新解压调用系统自带的 `%SystemRoot%\System32\tar.exe`；macOS/Linux 的 `--check-update` / `--update` 依赖系统 `curl` 与 `tar`。
- **构建依赖**（已固定在 `Cargo.lock`）：
  - `serde_json 1`（启用 `preserve_order`，合并与序列化配置时保留未知键与顺序）；
  - `windows 0.62`（仅 `cfg(windows)`，按功能模块启用 Win32 API）；
  - `build.rs` 离线生成 Windows 资源（图标、版本信息、应用清单），不引入额外 crate。
- **工具链**：Rust `1.88+`（edition 2021，MSVC 工具链 + 链接器）、PowerShell 5.1/7；发布配置启用 `opt-level = "z"`、`lto = true`、`codegen-units = 1`、`strip = true`、`panic = "abort"` 以压缩体积。
- **第三方声明**：`windows` 与 `serde_json` 为 MIT 或 Apache-2.0，随分发附 [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md)。

## 常见问题与注意事项

- **能和原版 PowerToys FancyZones 同时用吗？** 不能。共用配置目录与单实例/吸附逻辑，请二选一。
- **刚改完设置要重启吗？** 不需要。设置面板与 `--set` / `--sethotkey` 写盘后，本体通过指纹热加载立即生效；只有更改系统 UI 语言后需重启托盘。
- **拖拽管理员窗口的警告气泡怎么关掉？** 气泡上的「不再提示」按钮会把 `enable_warnings_elevated_apps` 写为 `false`（走 `store::Store` 备份与写后校验），之后不再弹；也可在设置面板「高级 → 其它」取消「提示提权窗口警告」，或用 `--set enable_warnings_elevated_apps=False`。要恢复提示可重新勾选或 `--set enable_warnings_elevated_apps=True`。
- **晃动鼠标后指针没有放大 / 想关掉？** 需要 700ms 内至少 2 次方向反转且累计水平位移 ≥100 逻辑像素（高 DPI 按比例提高），按住任意鼠标键期间不触发。关闭可在设置面板「高级 → 其它」取消「晃动鼠标时放大指针」，或 `--set find_my_mouse=False`（热加载后立即卸载鼠标钩子并收起动画）。
- **晃动后看到的是放大版指针，原来的系统光标哪去了？** 动画期间会用全透明替身临时替换 16 个系统标准光标，让放大版指针彻底取代系统光标显示（并跟随光标移动与形状切换）；结束、按 `Esc`、关闭开关或退出程序都会用 `SPI_SETCURSORS` 还原你的光标方案（异常退出也会在下次启动装钩子时自愈还原）。**已知限制**：应用私有的自定义光标（不属于系统标准光标）不会被替换，动画期间它会和放大版指针同时可见。
- **命令行抓不到输出或设置「没生效」？** 程序是 GUI 子系统进程，PowerShell 直接重定向可能为空，请用 `cmd /c "app\rust-fancyzones.exe --get > .tmp\out.txt"` 或 `Start-Process -Wait -RedirectStandardOutput`；另外 `--` 参数恒返回退出码 0，请检查输出文本判断成败。
- **热键设置失败？** 面板与 Windows 下的 `--sethotkey` 会在保存前试注册：组合被其他程序占用，或与其它已配置热键重复，都会提示并拒绝保存（与当前配置相同则放行）。
- **`--editor --probe` 会改配置吗？** 会。它会给所选布局改名、改间距并写 `.bak`，请务必配合 `RUST_FANCYZONES_CONFIG_DIR` 指向 `.tmp\` 副本，或直接运行 `scripts\probe-t39.ps1`。
- **构建失败提示找不到 `link.exe` 或 `kernel32.lib`？** 本机缺少 Windows SDK 导入库，先跑 `scripts\prepare-msvc-libs.ps1`（见上文「从源码构建」）。
- **复制 exe 报拒绝访问？** 托盘、本体、编辑器是同一枚 exe，任一在运行都会锁文件；先退出或使用 `build.ps1` 自动清理。
- **macOS / Linux 能用什么？** macOS 的界面与吸附代码已完成但未经真机验收；Linux 仅共享命令行（`--get` / `--set` / `--sethotkey` / `--layouts` / `--path` / `--restore-applied`），`--monitors` / `--apply-layout` 会返回未实现提示。界面、吸附本体与更新器均为 Windows 功能。
- **检查更新失败？** 更新需要访问 GitHub API（或自定义 HTTPS 更新源），并依赖已签名清单；离线、限流或验签失败时只提示而不下载。`RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 只在调试构建且源为回环地址时有效，发布构建忽略。
- **临时文件放哪里？** 调试脚本、日志、测试输出一律放仓库 `.tmp\`（已 `.gitignore`），任务结束即清理；需长期留存的证据写入 `docs\` 或测试断言。

## 贡献指南

- 参与方式与开发约定见 [`.github/CONTRIBUTING.md`](.github/CONTRIBUTING.md)；行为准则见 [`.github/CODE_OF_CONDUCT.md`](.github/CODE_OF_CONDUCT.md)；安全漏洞请按 [`.github/SECURITY.md`](.github/SECURITY.md) 私密上报；支持与提问见 [`.github/SUPPORT.md`](.github/SUPPORT.md)。
- 使用 AI 代理/自动化工具贡献前，请先读 [`AGENTS.md`](AGENTS.md)（硬约束、验收命令与踩坑清单）。
- 基本流程：从 `main` 切 `feature/*` 或 `fix/*` 分支 → 本地通过上述门禁（fmt / clippy `-D warnings` / test，零 warning）→ 文档与 `CHANGELOG.md` 同步 → 提 PR（模板在 `.github/PULL_REQUEST_TEMPLATE.md`）。
- 几条硬约定：不引入新依赖（cargo 使用 `--offline --locked`）；写配置只走 `store::Store` 与 `applied.rs`；不修改 PowerToys 上游源码；不提交 `app\`、`dist\`、`.tmp\`；任何改动同步升一次 patch 版本（`Cargo.toml`、`Cargo.lock`、`app.manifest`、`CHANGELOG.md`）。
- CI（`.github\workflows\build.yml`）含版本校验、Windows/Linux 检查与构建、macOS 检查与构建（非阻塞）、RustSec 依赖审计、tag 发布与签名、macOS 资产补挂共 8 个作业。推送后可用本地脚本 `node scripts\ci-loop.mjs --sha HEAD --wait` 跑「等 CI → 读失败日志 → 修复 → 重推」的自动修复循环（见 [`docs/ci-loop.md`](docs/ci-loop.md)）。

**文档索引**

| 文件 | 内容 |
|---|---|
| [`docs/usage.md`](docs/usage.md) | 使用指南：安装后上手、托盘/面板/编辑器操作、命令行示例、备份恢复与更新 |
| [`docs/architecture.md`](docs/architecture.md) | 进程结构、热加载链路、数据文件、多平台分层 |
| [`docs/module-reference.md`](docs/module-reference.md) | 模块与接口说明：共享核心签名（参数/返回值/示例）、角色模块、命令行契约与数据文件 schema |
| [`docs/settings-reference.md`](docs/settings-reference.md) | 48 个设置键、热键结构与命令行 |
| [`docs/development.md`](docs/development.md) | 开发规范：目录结构、代码风格、分支与提交、版本纪律、文档同步责任、维护责任 |
| [`docs/testing.md`](docs/testing.md) | 测试说明：测试层级与范围、运行方式、隔离要求、CI 作业对应 |
| [`docs/troubleshooting.md`](docs/troubleshooting.md) | 常见故障排查（托盘/配置/热键/吸附/更新/构建） |
| [`docs/roadmap.md`](docs/roadmap.md) | 未完成路线与明确不做边界 |
| [`docs/release-process.md`](docs/release-process.md) / [`docs/SIGNING-KEY-ROTATION.md`](docs/SIGNING-KEY-ROTATION.md) | 发布流程、签名密钥轮换与泄露应急 |
| [`docs/landing-page.md`](docs/landing-page.md) | 落地页（`index.html` + `landing\`）维护与 Vercel 部署 |
| [`docs/temp-files.md`](docs/temp-files.md) | 临时文件规范（统一放 `.tmp\`） |
| [`docs/ci-loop.md`](docs/ci-loop.md) | CI 自动修复循环：触发、流程、脚本参数与退出码、必选作业、停止条件与红线 |
| [`docs/TASKS.md`](docs/TASKS.md) / [`docs/tasks-done.md`](docs/tasks-done.md) / [`docs/STATE.md`](docs/STATE.md) | 任务清单与受阻项 / 已完成归档 / 接力状态与基线数字 |
| [`CHANGELOG.md`](CHANGELOG.md) | 各版本变更记录 |

## 许可证信息

- **本仓库原创部分**（`src\`、`build.ps1`、`docs\`、`landing\` 等）：MIT 许可证，Copyright (c) 2026 Sutchan，全文见 [`LICENSE`](LICENSE)。
- **二进制产物**：`rust-fancyzones.exe` 由本仓库 Rust 源码编译（托盘、本体、编辑器与更新助手均为其角色/路径），不包含旧 PowerToys WPF 编辑器与 .NET 运行时（v2.0.73 起移除）；随包附带的 `LICENSE` 与 [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) 即完整许可说明。
- **第三方组件**：仅静态链接 `windows`、`serde_json` 两个 crate（MIT 或 Apache-2.0）；历史版本曾附带 PowerToys 组件的说明见 `THIRD-PARTY-NOTICES.md`「历史版本说明」。
- **商标**：PowerToys、FancyZones、Microsoft 为 Microsoft Corporation 的商标，本项目与其无关联且未获背书。
