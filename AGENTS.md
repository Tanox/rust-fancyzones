# AGENTS.md

给在本仓库里干活的 AI 代理/维护者看的约定。人类读 `README.md`。

## 这是什么

PowerToys FancyZones 的**外壳**：托盘宿主 + 设置面板（C#/WinForms，net11.0-windows）。
FancyZones 本体（C++）不在这里编译，`app\` 里的二进制来自 `E:\Github\PowerToys` 源码树。

## 命令

```powershell
.\build.ps1                                   # 编译外壳到 app\，并打 dist\zip
.\build.ps1 -RuntimeSource <已有独立版目录>     # 顺便补齐缺失的运行时文件
.\build.ps1 -NoZip                            # 不打 zip
.\build.ps1 -NoRestart                        # 构建后不自动拉起托盘
```

- 编译：`dotnet publish src\FancyZonesTray\FancyZonesTray.csproj -c Release -r win-x64 --self-contained false /p:PublishSingleFile=true -o app`
- 冒烟：`app\FancyZonesTray.exe --get`（能看到键值即外壳与配置目录都正常）
- 本体构建在另一套脚本里：`E:\Github\PowerToys\build-fancyzones.ps1`，不要在这里重复实现

## 目录约定

| 路径 | 说明 |
|---|---|
| `src\FancyZonesTray\` | 源码。`Program.cs`（入口 + CLI）、`TrayContext.cs`（托盘）、`SettingsForm.cs`（面板）、`SettingsStore.cs`（配置读写） |
| `app\` | **构建产物**，不要手工改里面的文件，会被 `build.ps1` 覆盖 |
| `dist\` | 发版 zip |
| `docs\` | 架构、设置项对照、路线图、截图 |

## 硬约束

1. **不要改 PowerToys 源码**。要改行为只能在外壳层做；本体行为靠写配置文件驱动。2. **不要引入 vcpkg 或联网拉依赖**。本机这条路走不通（GitHub Releases 超时），外壳只用 SDK 自带组件。
3. **写配置必须走 `FancyZonesSettingsStore`**：它负责备份（`.bak`）、临时文件替换、保留未知键。绕过它直接 `File.WriteAllText` 会破坏 `settings.json` 的结构（本体要求 `properties.<id>.value` 包装）。
4. **面板里不要 `AutoSize` 套 `AutoSize`**：`FlowLayoutPanel` + `GroupBox` 双 AutoSize 会互相压缩到几像素宽。分组框用固定高度（`42 + 行数*28`）配 `Dock=Top`，并注意 WinForms 的 `Dock=Top` 是按加入顺序反向堆叠。
5. **多行 TextBox 只认 `\r\n`**：配置文件里存的是 `\r` 分隔，读出来必须转换，否则内容会被吞成一行。
6. **窗体不要在 `ApplicationContext` 构造函数里 `Show()`**：消息循环还没起，窗口会创建但不可见。用定时器延后。
7. **启动本体必须指定 `WorkingDirectory`**：否则热键按文件名找不到编辑器。
8. **原生 `TrackBar` 会吃掉滚轮并改自己的值**：滚动面板时会把不透明度改掉。用 `NoWheelTrackBar`（把 WM_MOUSEWHEEL 转发给父容器）。
9. **`Dock=Top` 堆叠会反转 Tab 顺序**：倒序 `Add` 后必须重新按视觉顺序赋 `TabIndex`，否则窗体激活时焦点落到最底部的文本框、页面自动滚过去。滚动复位要放在 `Shown` 的 `BeginInvoke` 里，聚焦发生在 `Shown` 之后。
10. **热键对象的 `win` 不在 `Keys` 的 `Modifiers` 里**：录制时必须用 `GetAsyncKeyState` 查 `VK_LWIN/VK_RWIN`，只靠 `KeyEventArgs` 拿不到 Win 键。
11. **构建前必须没有托盘在跑**：`PublishSingleFile` 覆盖 `app\FancyZonesTray.exe` 时，运行中的实例会锁文件，报错是 `Unable to access file during bundling` + `It is forbidden to change Manifest state`，看不出根因。`build.ps1` 现在会先结束 `app\` 里起的实例、构建完再拉起来；`-NoRestart` 可禁止重启。
12. **CLI 输出在 PowerShell 里抓不到**：外壳是 GUI 子系统进程（WinExe），`$x = exe --get`、`exe --get > file` 都会得到空串/0 字节（PS 不等 GUI 进程退出）。要脚本化取值必须走 `cmd /c "exe --get > file"` 或 `Start-Process -Wait -RedirectStandardOutput`。另外 `--` 开头的参数一律返回退出码 0，成败只能看输出内容。
13. **许可文件必须进产物**：`app\` 里混着 Microsoft PowerToys 的二进制和 7 类第三方库，MIT 要求版权与许可声明随副本附带。`build.ps1` 打包前会把 `LICENSE` 与 `THIRD-PARTY-NOTICES.md` 拷进 `app\`；加新依赖时必须同步补进 `THIRD-PARTY-NOTICES.md`。

## 相关路径

- 本体产物：PowerToys 源码树里的 `x64\Release\PowerToys.FancyZones.exe`（下文用 `$PT` 指该源码树，本机为 `E:\Github\PowerToys`）
- 旧版运行目录（已废弃）：`$PT\FancyZones-Standalone`
- 配置目录：`%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones`
- 自启快捷方式：`[Environment]::GetFolderPath('Startup')\FancyZones.lnk`（该目录可能被系统重定向，不要假定在 `%APPDATA%` 下）
