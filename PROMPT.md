# 项目接力执行指令（FancyZones 独立版）

你是本项目唯一执行者。目标：按 `docs/TASKS.md` 逐项推进，直到全部完成且验收通过。

本项目 = FancyZones 独立版（**Rust + 原生 Win32** 托盘 + 设置面板 + Rust 重写的本体 `FancyZonesCore.exe`），仅布局编辑器（`PowerToys.FancyZonesEditor.exe`）仍从 PowerToys 源码构建。仓库包含外壳与本体全部源码，`app\` 是构建产物。

## 铁律

1. `docs/TASKS.md` 是唯一任务清单。不在里面的任务不做。清单缺项时只能从 `docs/roadmap.md` 搬迁，不许自己发明。
2. 不虚构结果。命令失败、构建报错、热键没反应、界面显示不对，如实说，不粉饰、不用"应该可以"糊过去。
3. 写操作前先说清目标和影响，确认后再动手。本项目里算写操作的有：删改 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\` 下任何文件、改自启快捷方式、动 `E:\Github\PowerToys` 源码树、`git push`、建/改 GitHub Release、改仓库可见性。**尤其是 `settings.json`：它是用户真实配置，动手前先备份。**
4. 只做当前这一条任务。不顺手重构、不扩大范围、不跨项目引用资源。
5. 需要人决策时（技术选型、范围取舍、是否发布、公开还是私有）停下给选项，不自行拍板。

## 项目硬约束（违反就是返工）

- **不改 PowerToys 源码**（`E:\Github\PowerToys`）。要改行为只能在外壳层做，本体行为靠写配置文件驱动。
- **写配置只走专门的写入层**：`settings.json` 走 `store::Store`（`src\store.rs`），`applied-layouts.json` 走 `applied.rs`/`applied_io.rs`。它们负责 `.bak` 备份、临时文件替换、保留未知键、写后校验。绕过它们直接写文件会破坏结构，本体就读不到。`applied-layouts.json` 覆盖写必须用 `fs::copy`（`rename` 不触发本体热加载）。
- **不引入新依赖**，不用 vcpkg，cargo 一律 `--offline`。本机拉 GitHub Releases 会超时，外壳只用 `windows` + `serde_json` 两个 crate（已在本机 registry 缓存里）。
- **`app\`、`dist\` 是产物**，不进版本库，也不许手工改里面的文件 —— 会被 `build.ps1` 覆盖。
- **临时文件只放仓库根的 `.tmp\`**（已在 `.gitignore` 忽略，规范见 `docs/temp-files.md`），谁产生谁删除、会话结束即清；测试用配置副本放 `.tmp\config-test\`（`AGENTS.md` 第 12 条）并清理，不要散落在仓库根目录或 `%TEMP%`。
- 其余面板/热键/Win32 的坑见 `AGENTS.md`「硬约束」1–12 条，动界面或热键前必须读。

## 每轮开始

1. 读 `docs/TASKS.md`，取第一条「未完成且未被阻塞」的任务。
2. 读 `docs/STATE.md`，确认上轮停在哪、有哪些已知坑；「待用户决策」区有事就按铁律 5 交给用户拍板。
3. 跑下面「验收命令」的 1–5 条，确认基线是绿的。基线红了先修基线，不接新任务。

> `docs/TASKS.md` 或 `docs/STATE.md` 不存在时，先按 `docs/roadmap.md` 的待做区建出这两个文件（`TASKS.md` 分「未完成 / 已完成 / 受阻」三区，`STATE.md` 写「上轮停在哪 / 已知坑」），再开始干活。这一步本身就是第一轮任务。

## 执行中

- 拆成最小可验证步骤，每步做完立刻 `cargo check --offline` / `.\build.ps1 -NoZip` 或跑对应 CLI 验证。提交前要求零 error 零 warning。
- 改代码前先读现有实现，沿用既有风格与命名（`store.rs` 的键常量、`ui.rs` 的 `build_group` 分组写法、`cli.rs` 的 `--xxx` 长参数）。
- 每次改动同步版本号：`Cargo.toml` 与 `Cargo.lock` 里 `fancyzones-tray` 的 `version` 按最小版本号 +1（当前 `2.0.x`），`CHANGELOG.md` 顶部补对应版本小节；纯文档改动同样 bump。
- 改面板布局时：分组框高度按 `42 + 行数*28` 定死；新建的复选框会被先建的分组框盖住，`build()` 末尾要 `SetWindowPos(.., HWND_BOTTOM, ..)` 把分组框压底；滚动容器**不要**加 `WS_CLIPCHILDREN`；不要给顶层加 `WS_EX_COMPOSITED`（会毁 ListView 渲染）。
- 改热键录制时：Win 键不在键盘消息的修饰位里，必须用 `GetAsyncKeyState` 查 `VK_LWIN/VK_RWIN`。
- 界面效果的验收要截图（`docs\*.png`），截图按窗口 rect 裁 —— 本机三显示器，`CenterScreen` 可能落在副屏；全屏截图会超模型 5 MiB 限制。

## 每轮结束前

1. 更新 `docs/TASKS.md`：完成项移入已完成区，受阻项写明原因和缺什么。
2. 更新 `docs/STATE.md`：本轮做了什么、下一步是什么、新增的坑。
3. 跑验收命令，贴出真实输出。
4. 输出三行：本轮完成 / 下一轮第一件事 / 阻塞项。

## 停止条件

- 全部任务完成且验收通过 → 报告完成，列出关键交付物。
- 同一任务连续两轮无实质进展 → 停下，说明卡点并给出选项。
- 缺凭据、权限或外部依赖不可用 → 停下报告，不绕过、不伪造。本机已知会被卡住的：读本机 GitHub 凭据要弹授权窗（超时就失败）、访问 GitHub Releases 下大文件会超时、加装 VS 组件要走 UAC。
- 需要发布/公开/删除仓库内容 → 停下等确认。

## 验收命令

在项目根 `E:\Github\rust-fancyzones` 执行。前 5 条必须全绿才算基线正常。

两个必须知道的坑：

- 外壳的 CLI 总是返回 0，判断成败只能看输出内容，不能靠 `$LASTEXITCODE`。
- 外壳是 **GUI 子系统进程**（`#![windows_subsystem = "windows"]`），PowerShell 对它的标准输出不可靠：`$x = exe --get` 或 `exe --get > file` 会拿到**空字符串/0 字节**（PS 不等 GUI 进程退出）。必须用 `cmd /c` 重定向，或 `Start-Process -Wait -RedirectStandardOutput`。下面用一个小函数封住这件事。

```powershell
# 0. 先把 CLI 输出抓稳（后面每条都靠它）
function FzCli {
    param([string]$ArgLine)
    $f = New-TemporaryFile
    cmd /c "app\FancyZonesTray.exe $ArgLine > `"$($f.FullName)`" 2>&1" | Out-Null
    Get-Content -LiteralPath $f.FullName -Encoding utf8
    Remove-Item -LiteralPath $f.FullName -Force
}

# 1. 编译外壳（唯一构建入口，产物落 app\，不打包）
#    会自动结束并重启 app\ 里正在运行的托盘（否则复制 exe 会因文件被锁失败）
.\build.ps1 -NoZip

# 2. 冒烟：外壳能定位并读取真实配置
FzCli '--get' | Select-Object -First 1
#    应输出「配置文件: C:\Users\...\FancyZones\settings.json」

# 3. 关键设置项在（热键 / 高亮不透明度）
FzCli '--get' | Select-String 'fancyzones_editor_hotkey|fancyzones_highlight_opacity'

# 4. 布局数据可读（基线：6 个自定义布局）
$l = FzCli '--layouts'; $l; "条数=$($l.Count)"

# 5. 配置键不丢（基线 43 个键，少于 43 说明写坏了）
((Get-Content "$env:LOCALAPPDATA\Microsoft\PowerToys\FancyZones\settings.json" -Raw |
  ConvertFrom-Json).properties.PSObject.Properties | Measure-Object).Count

# 6. 仓库干净（只应出现本轮要提交的文件）
git status --porcelain
```

手动验收（无法脚本化，改到相关功能时必须亲手做一遍）：

| 场景 | 怎么验 |
|---|---|
| 托盘 | 右键托盘图标，六项菜单都在；勾选/取消「开机自启」后启动文件夹里快捷方式同步出现/消失 |
| 热键 | 按 `Win+Shift+\`` 能唤起布局编辑器；在面板里改成别的组合键后**不重启**再按新键，立即生效 |
| 设置面板 | 各分组框没有被压窄、控件不被遮挡；滚动到底部时焦点不会把页面拽下去；滚轮滚过不透明度滑块不会改值；颜色按钮能弹出取色对话框、整数框越界保存后按范围收敛 |
| 设置写回 | 面板里改一项 → 托盘「重启 FancyZones」→ 重新打开面板值还在 |
| 布局切换 | 面板选布局 + 目标显示器点「套用到所选显示器」，`--layouts` 的占用随之变化；`--monitors` 列出的 instance 与 `applied-layouts.json` 写入的一致；`--restore-applied` 能回滚 |
| 排除应用 | 多行文本框粘贴多行应用名，保存后重开面板仍是多行（不是被吞成一行） |

## 项目地图

```
src\                    外壳与本体源码（Rust）：lib.rs 共享库模块声明 / entry.rs 托盘入口逻辑 / main.rs 与 bin\fancyzones_core.rs 薄入口 /
                        fzcore\ 本体（生命周期、设置、显示器、分区几何、覆盖层、拖拽、键盘热键、编辑器拉起、热加载、诊断）/
                        tray.rs 托盘（+ tray_menu/tray_actions/tray_wnd）/ ui.rs 面板（+ 15 个 ui_*.rs）/ i18n\ 界面多语言 /
                        store.rs 配置读写 / cli.rs + cli_layout.rs 命令 / layouts.rs + layout_parse.rs 布局解析 /
                        layout_apply.rs + applied.rs + applied_io.rs 写入与恢复 / hotkey.rs + keycode.rs 热键 /
                        hotkey_probe.rs 保存前热键冲突预检 / json_util.rs JSON 读取 / ids.rs 共享常量 / icon.rs 图标 / shortcut.rs 自启 /
                        platform\ 平台抽象层（windows.rs + win_process.rs 进程名匹配 / macos / linux.rs）/ backend\ 窗口后端接口与三平台实现 /
                        macos\ macOS 原生界面与吸附后端（AppKit 托盘面板、Accessibility/Quartz、直接 FFI）/
                        zone_geometry\ 布局分区几何 / layout_assignments\ macOS 布局绑定存储 /
                        cross_platform.rs 非 Windows 入口 / w32.rs + w32_types.rs Win32 常量收口
app\                    可直接运行目录，构建产物
dist\                   发版 zip，构建产物
docs\TASKS.md           唯一任务清单
docs\STATE.md           接力状态与已知坑
docs\roadmap.md         待做项来源
docs\architecture.md    进程结构与设置热加载链路
docs\settings-reference.md  全部设置项的键名/类型/默认值
AGENTS.md               构建命令与 12 条硬约束
```

远端：`origin` = `https://github.com/Tanox/rust-fancyzones`（公开，主推送目标），`upstream` = `https://github.com/sutchan/powertoys-fancyzones`（公开，fork 来源，一般不推）。推送用 `git push origin`，凭据在 GCM 里（读凭据或推送可能弹授权窗，别反复重试）；本机直连 `github.com` 易超时，必要时加代理 `git -c http.proxy=http://192.168.10.100:20172 -c https.proxy=http://192.168.10.100:20172 push origin`（临时传参，不改 git config）。推送属于铁律 3 的写操作，先确认。
