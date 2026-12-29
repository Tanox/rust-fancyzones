![rust-fancyzones：托盘 · 设置面板 · 布局列表](docs/banner.png)

# rust-fancyzones

> **非官方项目。** 与 Microsoft 无关联，也未获其认可或背书。PowerToys、FancyZones 是 Microsoft Corporation 的商标，此处仅用于说明这些二进制来自 PowerToys 源码。许可见 [`LICENSE`](LICENSE) 与 [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md)。

把 PowerToys 的 FancyZones 做成独立运行版：托盘外壳、设置面板、吸附本体（拖拽/键盘吸附、热键、分区覆盖层）与布局编辑器全部是 **Rust + 原生 Win32**，编成**一枚 `rust-fancyzones.exe`**，无需 .NET 运行时。原版安装体积 678.9 MB，本版运行目录约 0.75 MB（一个 exe + 两个许可文件）。

**单文件三角色**：同一枚 `rust-fancyzones.exe` 按首个参数切换角色——无参数是托盘，`--core` 是吸附本体，`--editor` 是布局编辑器（内部互相拉起时自带开关）。**布局编辑器现状**：Rust 原生实现已完全接管布局编辑；自 v2.0.73 起旧 `PowerToys.FancyZonesEditor.exe`（C# WPF）与 .NET 运行时已从 `app\`、更新包校验和打包流程中移除，`build.ps1` 会把 `app\` 里除 exe 与许可文件外的旧残留清掉；自 v2.0.74 起支持在编辑器窗口内新建（默认 2×2 网格）与删除布局。详见「[原生布局编辑器进展](#原生布局编辑器进展)」。

本仓库包含外壳、本体与原生编辑器的全部 Rust 源码（`src\`，无 GUI 框架、零新增依赖，仅 `windows 0.62` + `serde_json`）；`app\` 是构建产物，只含这一枚本仓库编译的 exe 与两个许可文件。

> **多平台进展**：Windows 版本功能完整；macOS 已完成原生界面（AppKit 菜单栏托盘 + 设置面板）与完整窗口吸附后端（Accessibility/Quartz，配置绑定独立存 `macos-layouts.json`），代码经本机特性模拟检查、**待 macOS 真机验收**；Linux 已建立平台分层骨架与共享配置核心（共享 CLI 可用），原生界面与后端待实现。详见「[多平台支持](#多平台支持)」。

## 下载

[Releases 页面](https://github.com/sutchan/rust-fancyzones/releases/latest) 提供 Windows 完整独立版归档（自 v2.0.78 起命名为 `rust-fancyzones-v<版本>-windows-x64-standalone.zip`，v2.0.37–v2.0.77 为 `FancyZonesTray-v<版本>-windows-x64-standalone.zip`，更早的 Release 仍为 `fancyzones-standalone.zip`），解压后双击 `rust-fancyzones.exe` 即可使用：托盘、本体与布局编辑器均为 Rust 原生实现，不需要 .NET 运行时。

不想下二进制就克隆源码自己编，见「[构建与验证](#构建与验证)」。

## 功能

### 托盘右键菜单

| 菜单项 | 说明 |
|---|---|
| 打开布局编辑器 | 与 `Win+Shift+\`` 等效，双击托盘图标也行 |
| 设置… | 打开设置面板（见下） |
| 重启 rust-fancyzones | 改完配置或主程序卡住时用 |
| 打开配置目录 | `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\` |
| 检查更新… | 检查 GitHub 最新 Release；发现新版本时弹窗确认，随后应用内下载与当前版本匹配的完整独立版归档、校验 SHA256、解压并备份替换完整独立版目录，托盘自动重启；也可在设置面板点「检查更新」触发 |
| 开机自启 | 勾选状态实时反映启动文件夹里有没有快捷方式（与设置面板「常规 → 启动」同一开关）；程序被搬到别的目录会自动重建指向，取消勾选后重启保持关闭 |
| 退出 | 可选同时关掉 rust-fancyzones |

### 设置面板

原生 Win32 面板分 4 个标签页（常规 / 布局 / 外观 / 高级），默认窗口 660×700（按 DPI 缩放并按显示器工作区钳制，见 `src\ui_open_size.rs`），四页内容在该尺寸下均无需滚动（小屏/高缩放时仍可滚动并记忆滚动位置）：

- **常规**：拖动与吸附、窗口行为、启动（开机自启开关，直接读写 `Startup\rust-fancyzones.lnk`，不写入 `settings.json`，随「保存」生效）；
- **布局**：布局切换、布局列表与目标显示器（选中后可一键套用，双击进编辑器）；
- **外观**：外观、布局名标签；
- **高级**：编辑器热键录制、排除的应用、其它。

控件覆盖 25 个布尔设置项与 1 个不落 `settings.json` 的开机自启复选框、6 个颜色取色器（分区高亮色、分区底色/边框色/编号色、布局名标签文字色/背景色）、高亮不透明度滑块、5 个整数输入（标签位置/字号/内边距/时长、重叠分区判定算法，保存时按范围收敛）与排除应用列表。热键录制点击后直接按组合键，保存前会试注册探测冲突，被占用时提示且不保存。写盘后本体通过内容指纹热加载立即重载，**不需要重启**。

全部 43 个设置键均已由本体消费（v2.0.59–v2.0.62 补齐最后 11 个）：布局名标签（切换布局后按九宫格位置 0–8 显示布局名，到时自动隐藏）、切换时闪现分区（800ms 自动收起）、吸附后取消圆角（DWM 窗口角偏好）、新窗口回到上次分区、新窗口开在活动显示器；面板已无被禁用的开关，详见 `docs\settings-reference.md`。

界面文案支持简体中文（默认）/ 繁体中文 / 英文 / 日文：托盘菜单、设置面板与弹窗按系统 UI 语言自动选择（启动时确定，改系统语言后重启托盘生效），缺失回退简中；验收可用 `RUST_FANCYZONES_LANG=zh-CN|zh-TW|en-US|ja-JP` 覆盖。

### 应用内更新

- **入口**：启动约 3 秒后静默检查一次（发现新版本只弹气泡提醒，不自动下载）；托盘菜单「检查更新…」与设置面板「检查更新」按钮为手动入口，有新版本先确认再下载。
- **资产选择**：Windows 只接受与发布版本号、架构匹配的完整独立版资产 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`（旧的无版本号资产与 CI 外壳小包都不会被选中）。
- **信任链**：下载前先取 Release 的 `SHA256SUMS.txt` 与其分离签名 `SHA256SUMS.txt.sig`，用内嵌 RSA-2048 公钥经 Windows CryptoAPI 验签（签名缺失、篡改或长度不符即中止），再用验签过的校验值强制核对更新包 SHA256 与大小；生产构建的期望摘要必须来自已验签清单，不回退到未签名的 Release `asset.digest`。
- **安装与回滚**：解压前用 `tar` 检查路径/条目类型/数量（Windows 只调用 `%SystemRoot%\System32\tar.exe`，缺失直接报错，不回退 PATH），解压后遍历限制总大小并拒绝符号链接；更新助手校验参数、经进程句柄等待旧进程真实退出后备份替换整个程序目录并重启托盘，失败自动回滚并返回明确退出码；新托盘启动后仅清理超过 24 小时的历史临时更新目录。
- **更新源与演练**：默认 `https://api.github.com/repos/sutchan/rust-fancyzones/releases/latest`，可用 `RUST_FANCYZONES_UPDATE_URL` 覆盖（镜像）；发布构建强制 HTTPS 且强制验签，`RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 仅在调试构建生效，只放行回环地址的 `http://` 并跳过验签，用于本地演练。
- **macOS/Linux**：提供同源的 `--check-update` / `--update` 命令行（网络走系统 `curl`，限制响应与下载体积，更新包为对应平台的 `rust-fancyzones-v<版本>-<os>-<arch>` 归档，替换当前可执行文件，维持 SHA256 校验）。

## 命令行

外壳同时可当脚本工具用（输出会附着到调用它的终端）：

```powershell
# 查看当前值
app\rust-fancyzones.exe --get

# 改设置（两种写法都行）
app\rust-fancyzones.exe --set fancyzones_shiftDrag=True
app\rust-fancyzones.exe --set=fancyzones_highlight_opacity=25

# 改编辑器热键（写的是热键对象，和面板同一条路径）
app\rust-fancyzones.exe --sethotkey win+shift+192

# 列出布局及其占用情况
app\rust-fancyzones.exe --layouts

# 查看当前显示器（序号 / 实例 / 序列号）
app\rust-fancyzones.exe --monitors

# 把布局套用到指定显示器（布局名或 uuid，显示器序号或实例）
app\rust-fancyzones.exe --apply-layout 主显示器 2

# 用 applied-layouts.json.bak 回滚
app\rust-fancyzones.exe --restore-applied

# 打开设置面板 / 只打印配置文件路径
app\rust-fancyzones.exe --settings
app\rust-fancyzones.exe --path

# 检查更新 / 下载并应用更新（Windows 仅接受完整独立版资产）
app\rust-fancyzones.exe --check-update
app\rust-fancyzones.exe --update
```

**写盘与校验**：先备份 `.bak`，再写临时文件、覆盖目标文件；`settings.json` 不认识的键原样保留（实测 43 个键写回后数量与顺序均不变），`applied-layouts.json` 写入前严格解析现有绑定（主文件损坏时从 `.bak` 恢复，两份都损坏则拒绝覆盖），写入后逐条回读校验，失败自动回滚。`--set` 与 `--sethotkey` 均校验白名单、类型与范围，热键组合键严格解析并拒绝未知令牌与越界键码；未知参数会打印支持的命令清单而不再静默拉起托盘。

### 诊断与自动化探针

| 程序 | 参数 | 用途 |
|---|---|---|
| `rust-fancyzones.exe --core` | `--version` / `--dump-zones` / `--zone-at x,y` | 本体版本、分区转储、坐标命中查询 |
| `rust-fancyzones.exe --core` | `--probe` | 只读探针：离屏覆盖层像素、几何重算、窗口重摆，输出 `PROBE PASS/FAIL` 与汇总，有失败项退出码 1 |
| `rust-fancyzones.exe --editor` | `--version` / `--probe` | 原生编辑器诊断（`--probe` **会写配置**，务必在隔离配置目录运行；`scripts\probe-t39.ps1` 已封装） |

三个角色都认 `--version`（分别打印 `rust-fancyzones` / `rust-fancyzones-core` / `rust-fancyzones-editor` 加版本号）。

> **脚本化取输出**：托盘与本体是 GUI 子系统进程，PowerShell 里 `$x = exe --get`、`exe --get > file` 会得到空串/0 字节；需改用 `cmd /c "app\rust-fancyzones.exe --get > file"` 或 `Start-Process -Wait -RedirectStandardOutput`。另外 `--` 开头的参数一律返回退出码 0，成败只能看输出内容。

## 原生布局编辑器进展

Rust 原生编辑器（`src\editor*.rs`，由 `rust-fancyzones.exe --editor` 启动）自 v2.0.69 起在源码中实现、v2.0.71 完成最小闭环并接入打包，已替代 PowerToys 的 C# WPF 编辑器；运行时 `fzcore::editor::editor_path()` 只以 `--editor` 拉起程序目录下的同一枚 `rust-fancyzones.exe`，旧 `PowerToys.FancyZonesEditor.exe` 回退已于 v2.0.73 移除。

- **当前能力（最小闭环）**：列出已有自定义布局、查看分区预览、新建（默认 2×2 网格，自动命名「新布局 N」）/删除布局（先弹窗确认，删除时清理 `applied-layouts.json` 中引用它的已套用条目）、改名与改网格间距；保存后同步 `applied-layouts.json` 并触发本体热加载。支持 `--version` 与 `--probe`（五项探针由 `scripts\probe-t39.ps1` 断言）。
- **打包状态**：`build.ps1` 只复制 `target\release\rust-fancyzones.exe` 为 `app\rust-fancyzones.exe`（本体与编辑器都是它的角色），`scripts\package.ps1` 的 Windows 归档与 `.github\workflows\build.yml` 的资源/版本校验均按这一枚 exe 处理；`update::validate_payload` 自 v2.0.73 起要求随包提供编辑器能力，v2.0.78 合并为同一枚 `rust-fancyzones.exe` 后校验只需该文件，旧 WPF 编辑器与 .NET 运行时不再随包分发。`scripts\smoke-p2.ps1` 断言运行目录恰好为 1 个 exe + 两份许可文件（3 个文件，无子目录）；发行归档自 v2.0.75 起再嵌套一层顶层目录（自 v2.0.81 起固定为 `rust-fancyzones/`，不随版本或平台改名；v2.0.75–v2.0.80 曾为与压缩包同名的 `rust-fancyzones-v<版本>-<os>-<arch>[-standalone]/`，更早为 `FancyZonesTray-v<版本>-<os>-<arch>/`；`build.ps1` standalone zip、`scripts\package.ps1`、`scripts\package.sh` 一致），CI 的 `Verify Windows archive contains only 3 files` 步骤断言唯一顶层目录为 `rust-fancyzones/` 且内含恰好 3 个文件，更新器 `src\update\archive_layout.rs` 兼容平铺与嵌套两种归档。
- **尚未提供**：内置模板、画布布局编辑、快速切换热键录制。
- **测试注意**：`rust-fancyzones.exe --editor --probe` 会修改所选自定义布局的名称与间距并写 `.bak`，**禁止在真实配置目录下运行**；先按下方方法把 `RUST_FANCYZONES_CONFIG_DIR` 指到 `.tmp\` 副本，或直接运行 `scripts\probe-t39.ps1`（自带合成 fixture 于 `.tmp\config-test-t39\`）。

## 目录结构

```
app\                      可直接运行的独立版（双击 rust-fancyzones.exe），构建产物，不进版本库
src\                      托盘 + 设置面板 + 本体 + 原生布局编辑器源码（Rust）
  lib.rs                  共享库入口：统一声明全部模块，三个角色复用同一份实现
  entry.rs                唯一二进制入口：角色分发（role::split）后的更新助手提前分流、CLI 分流、单实例、comctl32 初始化
  role.rs                 --core / --editor 角色开关、窗口类名与分发测试
  main.rs                 托盘二进制薄入口（调用 rust_fancyzones::run_tray）
  editor.rs               原生编辑器入口与单实例互斥（--version / --probe 分流）
  editor_ui.rs            原生编辑器窗口过程、入口与消息循环（rust-fancyzones-editor-wnd）
  editor_ui_controls.rs   原生编辑器子控件创建/排布、预览自绘与窗口类注册
  editor_commands.rs      列表选中、刷新与保存事件
  editor_commands_ops.rs  新建/删除布局按钮动作、默认名与删除确认框
  editor_data.rs          布局列表读取与写操作重导出
  editor_data_ops.rs      custom-layouts.json 保存/新增/删除写盘（write_verified）
  editor_data_new.rs      新建布局默认 2×2 网格模板与 v4 GUID 生成
  editor_data_applied.rs  applied-layouts.json 间距同步与删除后引用清理
  editor_params.rs        editor-parameters.json 目标显示器解析
  editor_preview.rs       按目标显示器等比缩放预览（复用本体 zones / overlay_render）
  editor_probe.rs         编辑器 --probe 探针入口与热加载校验（会写配置，仅用于隔离目录）
  editor_probe_checks.rs  编辑器探针子步骤：读取布局、预览像素与保存写回校验
  fzcore\                 本体模块：生命周期 / 设置 / 显示器 / 分区几何 / 覆盖层 / 拖拽吸附 / 键盘热键 / 热加载 / 诊断（含 window_info/window_move/window_state/drag_snap/app_runtime/app_reapply/overlay_paint/overlay_render/keyboard_state 子模块，以及布局名标签 layout_label*、切换闪现 flash、吸附取消圆角 window_corner、新窗口策略 new_window、自动化探针 probe* 与 probe_window_win）
  tray.rs                 托盘图标与消息循环（菜单/动作/窗口过程拆到 tray_menu.rs / tray_actions.rs / tray_wnd.rs）
  ui.rs                   设置面板主文件（表单构建/控件/热键/色块/滚动/窗口过程拆到 23 个 ui_*.rs 子模块，含 ui_metrics.rs 布局度量、ui_open_size.rs 窗口定位、ui_form_autostart.rs 启动分组）
  store.rs                settings.json 读写（跨平台共享，配置目录由 platform\ 分流）
  hotkey.rs / keycode.rs  热键对象与按键解析
  hotkey_probe.rs         面板保存前热键冲突试注册（RegisterHotKey 探测）
  i18n\                   界面多语言（简中/繁中/英文/日文词条，按系统 UI 语言选择，缺失回退简中）
  update\                 应用内更新核心（版本比较、Release 资产选择、SHA256 与签名验签、下载/解压/安装编排、更新 CLI；archive_layout.rs 兼容平铺与嵌套顶层目录归档；跨平台）
  update_ui.rs            Windows 更新交互（后台检查、确认弹窗、进度窗口联动与结果分发）
  update_progress.rs      Windows 更新进度窗口（下载/校验/解压/准备阶段与取消）
  layouts.rs              布局列表（跨平台共享）
  layout_apply.rs         Windows 显示器选择与 --apply-layout 解析
  layout_parse.rs         布局文件解析（自定义/内置/占用统计）
  applied.rs              applied-layouts.json 写入（Windows：备份/校验/回滚）
  applied_io.rs           配置文件读写与 .bak 恢复（跨平台共享）
  ids.rs                  跨平台共享常量（默认虚拟桌面 NULL_GUID）
  monitors.rs             显示器枚举与 monitor-instance 拼装
  cli.rs / cli_layout.rs  CLI 命令（--get / --set / --sethotkey / --layouts / --path / --monitors / --apply-layout / --restore-applied；前两者除窗口后端命令外跨平台共享）
  json_util.rs            容错 JSON 读取
  icon.rs                 托盘/窗口图标（优先 exe 内嵌资源，失败回退程序化绘制）
  shortcut.rs             开机自启快捷方式（IShellLink）
  platform\               平台抽象层
    mod.rs                按目标平台导出对应实现
    windows.rs / windows_shell.rs  Win32 小工具（宽字符串、子控件、控制台、进程、Shell、路径、字体）
    win_process.rs        Windows 进程名匹配（兼容带/不带 `.exe`，进程查找与结束共用）
    macos.rs / linux.rs   非 Windows 骨架（控制台、配置目录）
  backend\                跨平台窗口布局后端接口（WindowBackend trait + 三平台实现）
    mod.rs / windows.rs / macos.rs / linux.rs
  macos\                  macOS 原生实现（AppKit 菜单栏托盘 + 设置面板、Accessibility/Quartz 吸附后端；仅 macOS 编译）
    app.rs / window.rs / panel.rs / controls.rs / state.rs / displays.rs / ax.rs / snap.rs
    ffi.rs / msg.rs / objc.rs   Objective-C/CoreFoundation/CoreGraphics/ApplicationServices 直接 FFI
  zone_geometry\          布局分区解析（自定义 grid/canvas 与内置布局 → 归一化分区、命中与像素换算）
  layout_assignments\     macOS 布局绑定存储（macos-layouts.json，复用 store 的校验写入与 .bak）
  cross_platform.rs       非 Windows 入口（macOS 启动原生面板，Linux 共享 CLI + 占位提示）
  w32.rs / w32_types.rs   控件常量与结构体的收口层
docs\                     架构、设置项对照、路线图、签名密钥轮换、故障排查、发布流程、落地页部署、任务与接力状态、截图
index.html                应用落地页入口（仓库根目录，Vercel 部署的纯静态单页，默认内嵌简体中文）
landing\                  落地页资源：5 个 CSS（base/hero/showcase/sections/responsive）、i18n.js（语言切换与截图标签页）、i18n\ 四语言字典（各 124 键）、assets\ 图标/头图/四张面板截图
vercel.json               Vercel 静态部署配置：cleanUrls、安全响应头（含 CSP）与 /landing/* 缓存
.vercelignore             Vercel 上传白名单：只发布 index.html 与 landing\，Rust 源码/文档/产物不进入部署
assets\app.ico            应用图标源文件（16–256 共 9 个尺寸，深色圆角底 + 蓝色分区条）
build.rs                  构建脚本：把图标、版本信息与清单资源链进 Windows exe（资源装配见 build\icon_obj.rs，版本资源 build\version_info.rs，COFF 写出 build\coff.rs）
<<<<<<< HEAD
dist\rust-fancyzones-v<版本>-windows-x64-standalone.zip   打包好的发版包（build.ps1 按 Cargo.toml 版本命名；v2.0.75 起归档内嵌套一层顶层目录，v2.0.81 起固定为 `rust-fancyzones/`（此前为同名目录），v2.0.78 起内含 3 个文件：单枚 exe + `LICENSE` + `THIRD-PARTY-NOTICES.md`，v2.0.76 起由系统 tar.exe 打包并写出目录条目），构建产物，不进版本库
=======
dist\rust-fancyzones-v<版本>-windows-x64-standalone.zip   打包好的发版包（build.ps1 按 Cargo.toml 版本命名；v2.0.75 起归档内顶层为同名目录，v2.0.78 起内含 3 个文件：单枚 exe + `LICENSE` + `THIRD-PARTY-NOTICES.md`，v2.0.76 起由系统 tar.exe 打包并写出目录条目），构建产物，不进版本库
>>>>>>> 75ad69686b3a1a60b649baa0e65d5486aed0b83c
build.ps1                 cargo 构建（`--release --locked --offline`）并组装 app\（Windows 完整独立版）
scripts\package.sh        macOS/Linux 发布归档（rust-fancyzones-v<版本>-<os>-<arch>.zip|tar.gz）
scripts\package.ps1       Windows 外壳发布归档（CI 与本地通用）
scripts\prepare-msvc-libs.ps1  本机缺 Windows SDK 导入库时，用 llvm-readobj 导出表 + lib.exe 生成应急库到 .tmp\msvc-lib\（build.ps1 自动接入）
scripts\sign-release.ps1  上传 standalone 后重算并重签 Release 的 SHA256SUMS.txt 与 SHA256SUMS.txt.sig
scripts\signing-key.ps1   签名私钥的本机 DPAPI 加密保管与导出（-Save / -Export / -ToClipboard / -ShowStore）
scripts\smoke-p2.ps1      P2 安全项隔离配置回归探针（--set 白名单、未知键拒绝、app\ 仅 3 个文件等）
scripts\probe-t33.ps1     T-33 自动化探针：隔离配置运行 --probe，断言覆盖层像素、几何重算与窗口重摆
scripts\probe-t39.ps1     T-39 自动化探针：隔离配置运行编辑器 --probe，断言读取/预览/保存写回/热加载/新增删除
```

## 构建与验证

需要 Rust（`stable-x86_64-pc-windows-msvc`，链接器随 VS 安装）与 PowerShell（5.1 或 7，脚本带 UTF-8 BOM）。依赖只用本机缓存，cargo 命令一律加 `--offline --locked`（不联网、不改锁文件）。Windows 完整独立版走下面的脚本；macOS/Linux 无 Win32 依赖，直接 `cargo build --release --locked` 即可（macOS 原生界面与吸附后端为直接 FFI、零新增依赖，尚未真机验证）。

```powershell
.\build.ps1                      # cargo build --release --locked --offline，产物到 app\，并打 dist\zip
.\build.ps1 -NoZip               # 不打 zip
.\build.ps1 -NoRestart           # 构建后不自动拉起托盘
```

构建前必须没有托盘、本体与编辑器在跑（它们是同一枚 exe 的三个角色，运行中会锁文件）：`build.ps1` 会先结束 `app\` 里起的相关进程、构建完再拉起，`-NoRestart` 可禁止重启。组装时会清掉 `app\` 里除 `rust-fancyzones.exe` 与 `LICENSE` / `THIRD-PARTY-NOTICES.md` 外的旧残留；托盘、本体与原生编辑器由同一份 Rust 源码编成一枚 exe，无需 VS 2026 / C++ 工具链或旧 WPF 编辑器构建脚本。打 zip 时归档内固定嵌套一层顶层目录 `rust-fancyzones/`，与 `scripts\package.ps1` / `scripts\package.sh` 的 CI 归档结构一致。

> 本机缺 Windows 10 SDK 的导入库时会报 `LNK1181: 无法打开输入文件“kernel32.lib”` 或 `linker link.exe not found`：先跑 `.\scripts\prepare-msvc-libs.ps1` 生成应急库到 `.tmp\msvc-lib\`（`build.ps1` 会自动接入），手工跑 cargo 前先 `. .\.tmp\msvc-lib\env.ps1`。长期解法仍是装 Windows 10 SDK。

提交前门禁（要求零 error 零 warning）：

```powershell
cargo fmt --all -- --check
cargo clippy --offline --locked --all-targets -- -D warnings
cargo test --offline --locked
```

单独调试可直接 `cargo build --release --offline`，唯一产物是 `target\release\rust-fancyzones.exe`；`build.ps1` 把它复制为 `app\rust-fancyzones.exe`，本体与编辑器通过 `--core` / `--editor` 复用同一文件。

### 跨平台工作流（GitHub Actions + 本地打包）

`.github\workflows\build.yml` 分七个作业：

- `version`：从 `Cargo.toml` 读取版本号（唯一来源），校验 `Cargo.lock` 一致、推送 tag 时 `v<版本>` 与之一致；
- `check`：`windows-latest` / `ubuntu-latest` 跑 `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`、`cargo build --locked`，并在 Windows 上校验 exe 资源与版本信息；
- `check-macos`：独立的 macOS 检查作业（`continue-on-error: true`，非阻塞，含 `--version` 冒烟），runner 容量不足被取消时不影响门禁与发布；
- `build`：Windows / Linux 4 个目标的 release 构建与打包，上传 Actions Artifacts；
- `build-macos`：独立的 macOS x64 / ARM64 构建作业（`continue-on-error: true`，非阻塞），`needs: [version, check-macos]` + `always()` + `max-parallel: 1` 串行排队，runner 可用时产出 macOS 归档；**GitHub hosted macOS runner 供给不稳定**，截至 v2.0.79 还没有任何 Release 带 macOS 归档（同日可能短暂可用、随后连续排队被取消）；
- `audit`：RustSec 依赖审计（`rustsec/audit-check`），与 `release` 联动，存在已知漏洞时不发布；
- `attach-macos`：`needs: [version, build-macos, release]`、`if: needs.build-macos.result == 'success'`——macOS 构建若晚于 `release` 完成，就拉回已发布资产与新归档合并、重算覆盖全部资产的 `SHA256SUMS.txt`、用同一私钥重签后 `gh release upload --clobber`，因此 macOS 归档哪次构建成功就自动补进对应 Release，无需人工补传；macOS 作业被取消时该作业自动跳过。
<<<<<<< HEAD
- `release`：仅在推送 `v*` tag 时汇总 `version` / `check` / `build` 的产物（并要求 `audit` 通过），先核对 6 个预期资产是否齐备（Windows/Linux 缺失即中止，macOS 缺失只告警）、生成 `SHA256SUMS.txt` 并用仓库 Secret `UPDATE_SIGNING_KEY` 签名产出 `SHA256SUMS.txt.sig`，再发布 GitHub Release（不被 macOS runner 阻塞；Secret 缺失则失败；归档内固定为顶层目录 `rust-fancyzones/`，内含 `rust-fancyzones.exe` 与 `LICENSE` / `THIRD-PARTY-NOTICES.md`；Windows 归档由 CI 直接产出更新器认的 `-standalone.zip`，无需本机二次补传，见 `docs\SIGNING-KEY-ROTATION.md` 与 `docs\release-process.md`）。
=======
- `release`：仅在推送 `v*` tag 时汇总 `version` / `check` / `build` 的产物（并要求 `audit` 通过），先核对 6 个预期资产是否齐备（Windows/Linux 缺失即中止，macOS 缺失只告警）、生成 `SHA256SUMS.txt` 并用仓库 Secret `UPDATE_SIGNING_KEY` 签名产出 `SHA256SUMS.txt.sig`，再发布 GitHub Release（不被 macOS runner 阻塞；Secret 缺失则失败；归档内为顶层目录 `rust-fancyzones-v<版本>-<os>-<arch>/`，内含 `rust-fancyzones.exe` 与 `LICENSE` / `THIRD-PARTY-NOTICES.md`；Windows 归档由 CI 直接产出更新器认的 `-standalone.zip`，无需本机二次补传，见 `docs\SIGNING-KEY-ROTATION.md` 与 `docs\release-process.md`）。
>>>>>>> 75ad69686b3a1a60b649baa0e65d5486aed0b83c

| 平台 | Rust 目标 | release 归档 |
|---|---|---|
| Windows x64 / ARM64 | `x86_64-pc-windows-msvc` / `aarch64-pc-windows-msvc` | `rust-fancyzones-v<版本>-windows-x64-standalone.zip` / `...-windows-arm64-standalone.zip` |
| macOS x64 / Apple Silicon | `x86_64-apple-darwin` / `aarch64-apple-darwin` | `rust-fancyzones-v<版本>-macos-x64.zip` / `...-macos-arm64.zip` |
| Linux x64 / ARM64 | `x86_64-unknown-linux-gnu` / `aarch64-unknown-linux-gnu` | `rust-fancyzones-v<版本>-linux-x64.tar.gz` / `...-linux-arm64.tar.gz` |

macOS 两个归档的命名与更新器完全对齐（`src\update\version.rs::expected_asset_name_for` 是唯一事实源），但**当前最新 Release 里还没有它们**：GitHub hosted macOS runner 长期排不到，`scripts\package.sh` 的打包 bug 已修、`attach-macos` 也已在位，等下一次 macOS 构建成功即自动补齐（跟踪项 T-52，见 `docs\TASKS.md`）。需要 macOS 二进制时先看 Release 资产列表，不要假定存在。

本地复用同一套打包脚本（归档写到 `dist\`，中转目录 `.tmp\package\`）。Linux ARM64 交叉编译需安装 `gcc-aarch64-linux-gnu` 并设 `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc`（CI 已自动配置）：

```bash
cargo build --release --locked --target aarch64-apple-darwin
bash scripts/package.sh aarch64-apple-darwin
```

```powershell
.\scripts\package.ps1 -Target x86_64-pc-windows-msvc
```

开发时如果不想动真实配置，用环境变量把配置目录指到仓库的 `.tmp\` 临时目录（规范见 `docs\temp-files.md`）：

```powershell
$env:RUST_FANCYZONES_CONFIG_DIR = ".\.tmp\config-test"
New-Item -ItemType Directory -Force $env:RUST_FANCYZONES_CONFIG_DIR | Out-Null
Copy-Item "$env:LOCALAPPDATA\Microsoft\PowerToys\FancyZones\*" $env:RUST_FANCYZONES_CONFIG_DIR
```

## 多平台支持

| 平台 | 当前状态 | 界面 | 窗口布局 / 吸附后端 | 配置目录 |
|---|---|---|---|---|
| Windows | 完整可用 | 原生 Win32 托盘 + 设置面板 | 同一枚 `rust-fancyzones.exe`：默认托盘、`--core` 为吸附本体（拖拽/键盘吸附、热键、覆盖层）、`--editor` 为 Rust 原生布局编辑器 | `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\` |
| macOS | 原生界面与吸附后端代码完成，**待真机验收** | 原生 AppKit 菜单栏托盘 + 设置面板（`src\macos\`） | 自建 Accessibility + Quartz/CoreGraphics 吸附后端（`macos-layouts.json` 绑定） | `~/Library/Application Support/FancyZones/`（可用 `RUST_FANCYZONES_CONFIG_DIR` 覆盖） |
| Linux | 共享核心 / 命令行可用 | 计划：原生桌面托盘与面板（X11/Wayland 分实现） | 计划：X11/Wayland 自建吸附后端 | `$XDG_CONFIG_HOME/fancyzones` 或 `~/.config/fancyzones/`（可用 `RUST_FANCYZONES_CONFIG_DIR` 覆盖） |

分阶段路线（详见 `docs\roadmap.md`）：第一阶段（已完成）`platform\` 平台抽象层、`backend\` 窗口后端接口与 Windows/macOS/Linux CI 检查矩阵；第二阶段（已完成）**共享配置核心跨平台化**（`store` / `hotkey` / `keycode` / `json_util` / `layout_parse` / `layouts` / `applied_io` / `cli` / `cli_layout` 不依赖 Win32）。macOS 原生界面与吸附后端代码已完成（v2.0.11，`--monitors` / `--apply-layout` 已接入，无参数 / `--settings` 启动原生面板），本机无 macOS 工具链与真机，仅经特性模拟 clippy/单元测试，**真实 AppKit/AX/Quartz 行为待 macOS 环境或 CI 验证**；Linux 仍无托盘、面板与吸附，`--monitors` / `--apply-layout` 返回未实现提示。

## 界面

设置面板使用原生 `SysTabControl32` 标签栏分为 4 页：**常规**（拖动与吸附、窗口行为、启动）、**布局**（布局切换、布局列表与目标显示器）、**外观**（外观、布局名标签）、**高级**（编辑器热键、排除的应用、其它）。默认窗口 660×700，常规页「拖动与吸附」「窗口行为」双列并排、「启动」在其下；四页在默认窗口下均无需滚动（内容高 370 / 462 / 482 / 350，可视高度 577），小屏或高缩放下仍可滚动并记忆滚动位置。

以下四张图是设置面板 4 个标签页的当前界面（v2.0.75 实测截图，默认 660×700 窗口，四页均无需滚动；常规页展示并排的「拖动与吸附」「窗口行为」与「启动」分组）：

![设置面板：常规](docs/settings-general.png)

![设置面板：布局](docs/settings-layouts.png)

![设置面板：外观](docs/settings-appearance.png)

![设置面板：高级](docs/settings-advanced.png)

## 落地页（Vercel）

仓库根目录的 `index.html` 与 `landing\` 是应用落地页：纯静态 HTML/CSS/JS、无构建步骤，四语言（简体中文默认内嵌，繁体中文 / 英文 / 日文可切换，`?lang=zh-TW|en|ja` 可直接指定）。已附带 `vercel.json`（`cleanUrls`、安全响应头含 CSP、`/landing/*` 缓存）与 `.vercelignore`（只上传 `index.html` 与 `landing\`）。部署时在 Vercel 导入本仓库：Root Directory 保持仓库根目录，Framework Preset 选 `Other`，Build / Output / Install Command 全部留空，无需环境变量，点击 Deploy 即可。完整步骤、CLI 用法、自定义域名、内容维护与排查见 `docs\landing-page.md`。

## 文档

| 文件 | 内容 |
|---|---|
| `CHANGELOG.md` | 各版本变更记录 |
| `docs\architecture.md` | 进程结构、设置热加载链路、数据文件、多平台分层架构、为什么必须指定工作目录 |
| `docs\settings-reference.md` | 全部设置项的键名/含义/类型/默认值，热键对象结构，命令行 |
| `docs\temp-files.md` | 临时文件管理规范：统一放 `.tmp\`、自动创建、清理方式与例外 |
| `docs\roadmap.md` | 未完成路线与明确不做的边界 |
| `docs\TASKS.md` / `docs\STATE.md` | 任务清单（含已完成摘要）/ 接力状态、基线数字与已知坑 |
| `docs\SIGNING-KEY-ROTATION.md` | 更新签名密钥的生成、Secret 配置、轮换步骤与泄露应急 |
| `docs\troubleshooting.md` | 常见故障排查：托盘/配置/热键/吸附/更新/CLI/构建与平台限制 |
| `docs\release-process.md` | 发布流程：版本同步、本地门禁、Secret、打标签、CI 签名与 standalone 补传重签 |
| `docs\landing-page.md` | 落地页结构、四语言维护与 Vercel 部署步骤 |
| `AGENTS.md` | 给 AI 代理的约定、验收命令与踩坑清单 |
| `.github\` | 贡献指南、行为准则、安全策略、Issue/PR 模板 |

## 已知限制

- **Rust 原生布局编辑器为最小闭环**：已编入同一枚 `rust-fancyzones.exe`（`--editor`）并由 CI Windows 归档分发，旧 C# WPF 编辑器与 .NET 运行时已移除；自 v2.0.74 起支持新建（默认 2×2 网格）与删除布局，暂不支持内置模板、画布布局编辑与快速切换热键录制，且 `--probe` 仅可在隔离配置目录运行。
- **macOS 原生界面/吸附待真机验收，Linux 尚未实现**：macOS 已有原生 AppKit 托盘/设置面板、Accessibility/Quartz 吸附后端与 `macos-layouts.json` 绑定（本机仅完成 Windows 门禁与特性模拟 clippy/单元测试，真实 AppKit/AX/Quartz 行为、辅助功能授权与拖窗吸附待 macOS 真机/CI 验证）；Linux 仅共享配置核心与 CLI（`--get / --set / --sethotkey / --layouts / --path / --restore-applied`），无托盘、面板与吸附，`--monitors` / `--apply-layout` 暂返回未实现提示；rust-fancyzones 本体二进制仅支持 Windows。
- **热键冲突预检仅 Windows 覆盖命令行**：面板内录制与 Windows 命令行 `--sethotkey` 保存前都会试注册检测占用（与当前配置相同放行），被占用时提示且不保存；非 Windows 平台暂无预检。
- **运行目录约 0.75 MB**：`app\` 只有一枚 `rust-fancyzones.exe` 与两个许可文件（v2.0.73 起旧布局编辑器及其 .NET 11 运行时已移除，v2.0.78 起托盘/本体/编辑器合并为单文件）；`rust-fancyzones.exe` 762,880 字节（约 745 KB）。
- **更新依赖网络与更新源格式**：检查更新访问 GitHub API（或 `RUST_FANCYZONES_UPDATE_URL`，发布构建仅允许 HTTPS），限流/断网时仅提示失败；Windows 更新只认完整独立版 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`，不会选择 CI 的外壳小包或旧的无版本号资产；更新源必须提供 `SHA256SUMS.txt` 与其分离签名 `SHA256SUMS.txt.sig`（官方发布由仓库 Secret `UPDATE_SIGNING_KEY` 签名，客户端内嵌 RSA-2048 公钥验签），缺少签名或验签失败一律中止更新；`RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 仅在调试构建对回环地址生效；macOS/Linux 更新命令依赖系统 `curl` 与 `tar`，维持 SHA256 校验。
- **不能和原版 PowerToys 同时跑**：共用配置目录和单实例互斥量。

## 与旧位置的关系

项目最初在 PowerToys 源码树下的 `FancyZones-Standalone\` 里试跑，后来源码与产物迁到本仓库，`app\` 才是当前版本；旧目录可删掉，自启快捷方式已指向本目录。

## 许可

- **本仓库原创部分**（`src\`、`build.ps1`、`docs\`）：MIT，Copyright (c) 2026 Sutchan，见 [`LICENSE`](LICENSE)。
- **`app\` 与发版 zip 里的二进制**：`rust-fancyzones.exe` 由本仓库 Rust 源码编译，托盘、本体与编辑器是它的三个角色（旧 PowerToys WPF 编辑器与 .NET 运行时自 v2.0.73 起不再分发）；第三方依赖仅静态链接的 crate，说明见 [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md)，该文件随 zip 一同分发。
- **第三方组件**：外壳、本体与编辑器用到的 `windows` / `serde_json` crate 为 MIT 或 Apache-2.0；v2.0.72 及更早版本的归档曾附带 Microsoft PowerToys WPF 编辑器与 .NET 11 运行时及其第三方库，历史版本的许可声明见 [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md)「历史版本说明」。
- **商标**：PowerToys、FancyZones、Microsoft 为 Microsoft Corporation 商标，本项目与其无关联、未获背书。
