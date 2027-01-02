# 架构说明

> 维护者：Sut（[sutchan](https://github.com/sutchan)） · 更新日期：2026-12-30 · 适用版本：2.0.120

## 为什么会有这个项目

PowerToys 的 FancyZones 分成三块：

- **模块本体**：拖拽吸附、键盘吸附、注册热键、分区覆盖层（原 `PowerToys.FancyZones.exe` C++，本仓库已按 T-13 全面用 Rust 重写，现为 `rust-fancyzones.exe --core`）
- **布局编辑器**：本仓库 Rust 原生实现（v2.0.71 最小闭环，Win32 原生控件 + GDI 分区预览），现为 `rust-fancyzones.exe --editor`；旧 `PowerToys.FancyZonesEditor.exe`（C# WPF）与 .NET 运行时自 v2.0.73 起已移除，不再随包分发
- **外壳**：托盘图标、设置界面、模块开关（原在 `PowerToys.exe` / `Settings.exe`，本仓库用同一枚 Rust exe 的默认角色实现）

本仓库包含外壳、本体与原生编辑器的全部 Rust 源码（零新增依赖，仅 `windows 0.62` + `serde_json`）；`app\` 里只有这一枚本仓库编译的 exe 与两份许可文件，不含来自 microsoft/PowerToys 的二进制。

**单文件三角色**：三个角色编进同一枚 `rust-fancyzones.exe`，由 `src\role.rs::split` 看首个参数分发——无参数=托盘，`--core`=模块本体，`--editor`=布局编辑器；程序内部拉起其它角色时自带对应开关。好处是运行目录只剩一个可执行文件（v2.0.78 起，762,880 字节），更新包与校验都只需处理这一份。

## 进程与文件

```
rust-fancyzones.exe            单文件：按首个参数分角色（托盘 / --core / --editor）

rust-fancyzones.exe            托盘宿主角色（默认，本项目 Rust）
├─ 启动 → rust-fancyzones.exe --core（工作目录固定为程序目录）
├─ 设置面板 → 读写 settings.json
└─ 开机自启 → Startup\rust-fancyzones.lnk（设置面板「常规 → 启动」与托盘菜单读写同一快捷方式）

rust-fancyzones.exe --core     模块本体角色（本项目 Rust）
├─ 单实例互斥量、隐藏消息窗口、WinEvent 拖拽事件、低层键盘钩子
├─ 拖拽吸附、覆盖层、键盘吸附、编辑器/布局/切换热键、配置热加载
├─ 诊断：--version / --dump-zones / --zone-at x,y / --probe（自动化探针）
└─ 拉起 → rust-fancyzones.exe --editor（工作目录固定为程序目录）

rust-fancyzones.exe --editor   布局编辑器角色（本项目 Rust 原生：Win32 控件 + GDI 分区预览，--version / --probe）
```

`--editor` 角色的最小闭环：读取 `custom-layouts.json` 列出布局 → 分区预览（复用本体 `zones::zones_for` 与 `overlay_render::paint_zones`）→ 编辑名称/网格间距、新建（默认 2×2 网格，自动命名「新布局 N」）与删除布局（先弹窗确认，删除时清理 `applied-layouts.json` 中引用该布局的条目）并走 `store::write_verified` 写盘、同步 `applied-layouts.json` → 本体 `watch` 热加载生效。旧 C# WPF 编辑器与 .NET 11 运行时已于 v2.0.73 移除（`update::validate_payload` 自 v2.0.78 起只要求 `rust-fancyzones.exe`，`build.ps1` 清理 `app\` 中除该 exe 与许可文件外的残留）。Rust 本体模块见 `src\fzcore\`（`app` 生命周期、`settings`、`monitor`、`applied`/`zones`、`overlay`、`drag`、`window`、`keyboard`、`editor`、`watch`、`diag`），入口为 `src\entry.rs`（托盘/本体/编辑器共用的唯一二进制入口）。

## 设置热加载链路

这是整个设计的关键：**改配置不需要重启进程**。

```
rust-fancyzones / 面板 写 settings.json（.bak + .tmp + fs::copy）
        ↓（rust-fancyzones-core 监听配置目录文件事件即时触发，另每 400ms 轮询内容指纹兜底：长度 + FNV-1a 64 位哈希）
fzcore::watch 监听 settings.json / applied-layouts.json / custom-layouts.json /
              default-layouts.json / layout-hotkeys.json
        ↓
state::reload_settings / reload_applied → 刷新设置与布局缓存
        ↓
按缓存重新计算已吸附窗口的分区并重排（zoneSetChange_moveWindows=true 时），
日志写入 Logs\rust-fancyzones-core.log（"配置已重载"）
```

所以面板里的"保存并生效"只是写文件，不存在 IPC，也不需要重启。代价是写文件必须干净 —— 写坏一样会触发一次失败的加载（保留旧值，不会崩）。

写盘策略（`settings.json` 走 `src\store.rs`，`applied-layouts.json` 走 `src\applied.rs` / `applied_io.rs`，两者一致）：

1. 备份 `settings.json.bak`
2. 写 `settings.json.tmp`
3. `std::fs::copy(tmp → settings.json)` —— 覆盖同一文件才会触发修改通知
4. 删 tmp

不认识的键原样保留：整个 JSON 树读进 `serde_json::Map`（开启 `preserve_order`，顺序不变），只改自己认识的 `properties.<id>.value`。

## 外壳内部结构

Rust 版没有 GUI 框架，全部是 Win32：

| 模块 | 职责 |
|---|---|
| `lib.rs` / `main.rs` / `entry.rs` / `role.rs` | 共享库 `rust_fancyzones`（`lib.rs`）统一声明全部模块；`main.rs` 仅调用 `run_tray()`；`entry.rs` 是唯一二进制入口，先由 `role.rs::split` 按首个参数选角色（`--core` / `--editor` / 默认托盘），再承载单实例互斥量、更新助手 `--apply-update` 提前分流、`--xxx` 分流到 `cli`、`Comctl32` 初始化（含进度条控件类）、启动托盘消息循环（非 Windows 走 `cross_platform`） |
| `editor\editor*.rs` | Rust 原生布局编辑器（`--editor` 角色）：`editor_ui`（窗口 `rust-fancyzones-editor-wnd`/消息循环/单实例；窗口创建与消息循环在 `editor_ui_run`）、`editor_ui_controls`（控件创建排布、预览自绘、窗口类注册，含新建/删除/默认按钮）、`editor_commands`（列表选中、列表刷新与状态）、`editor_commands_save`（保存写回：名称/间距/快速热键校验）、`editor_commands_ops`（新建/删除/默认布局按钮动作、默认名与确认框）、`editor_hotkey`（0–9 热键控件与即时录制/占用提示，纯解析在 `editor_hotkey_record`）、`editor_default_menu`（「默认…」弹出菜单：设为/恢复水平与垂直默认）、`editor_data`（布局列表读取与写操作重导出）、`editor_data_ops`（保存/新增/删除写盘）、`editor_data_cells`（`custom-layouts.json` 的 `info.cell-child-map` 写回与校验）、`editor_data_percents`（`rows-percentage` / `columns-percentage` 写回与校验）、`editor_data_default`（`default-layouts.json` 写入自定义默认布局、恢复内置默认、删除清理与默认标记查询）、`editor_data_new`（默认 2×2 网格模板与 v4 GUID）、`editor_data_applied`（`applied-layouts.json` 间距同步与删除清理）、`editor_params`（`editor-parameters.json` 目标显示器）、`editor_paint`（编辑器背景与预览自绘：离屏双缓冲整帧一次 `BitBlt` 上屏，缓冲管理在 `editor_backbuffer`，含配套单测 `editor_backbuffer_tests`）、`editor_preview`（等比缩放预览与选区高亮）、`editor_grid`（网格单元格模型、百分比边界命中与编号归一，`editor_grid_parse` 解析容错、`editor_grid_ops` 闭包/合并/拆分与选区像素框、`editor_grid_resize` 边线命中与相邻两段比例重分配、`editor_grid_ui` 预览区拖动合并、双击拆分与 `editor_grid_divider` 拖动边线调比例）、`editor_canvas`（画布参考坐标分区模型、移动/缩放/增删与像素换算，`editor_canvas_resize` 八向手柄命中与按锚点缩放、`editor_canvas_snap` 磁吸对齐、`editor_canvas_drag` 拖拽态与坐标换算、`editor_canvas_ui` 预览区拖动移动/缩放与双击增删、`editor_data_canvas` 写回 `info.zones`）、`editor_probe`/`editor_probe_checks`/`editor_probe_edits`（`--probe` 六项探针，末项在隔离子目录校验网格单元格 / 画布分区 / 默认布局写回）、`editor_templates`（内置网格模板清单与均分/编号工具）、`editor_template_menu`（「新建」模板弹出菜单） |
| `fzcore\` | Rust 本体（入口、WinEvent/钩子、显示器、覆盖层、拖拽吸附、键盘/旋转预览、编辑器桥、热配置、诊断与探针）；模块清单见下节「本体模块一览」 |
| `tray.rs` | `NOTIFYICONDATA` + 隐藏消息窗口；`TrackPopupMenu(TPM_RETURNCMD)` 的返回值直接分发命令（所以没有 WM_COMMAND 分支）；以 `--core` 拉起/结束/重启本体、以 `--editor` 拉起编辑器；含「检查更新…」菜单、启动 3 秒后静默检查与更新结果消息处理；拆分出 `tray_menu.rs`（菜单/命令分发）、`tray_actions.rs`（进程操作与开机自启）、`tray_wnd.rs`（窗口过程：双击托盘图标投递 `WM_OPEN_SETTINGS` 打开设置面板，避开 `&mut Tray` 模态重入）；提权警告气泡 `tray_warning.rs`（置顶工具窗口 + 「不再提示」按钮，按钮经 `Store::disable_elevated_warnings` 写回，绘制与定位在 `tray_warning_paint.rs`） |
| `ui.rs`（模块根）+ `ui\ui_*.rs` | 设置面板：默认窗口 660×700（`ui_metrics.rs` 定义尺寸/行距/分组高度，`ui_open_size.rs` 按 DPI 缩放并按工作区钳制居中），五页默认免滚动；一个自绘滚动容器（子控件的 `WM_COMMAND`/`WM_NOTIFY`/`WM_HSCROLL`/`WM_DIRTY` 转发给主窗体）+ 手排的分组框、复选框、取色器（`FZSwatch` + `ChooseColorW`）、整数编辑框、SysListView32、多行 Edit；底部含「检查更新」按钮；拆分出 27 个 `ui_*.rs`（表单构建/外观/热键字段/布局与排除面板、行控件助手、取色/保存/套用、启动分组自启开关 `ui_form_autostart.rs`、热键与色块子类、滚动容器、窗口过程、打开与通知分发、布局度量 `ui_metrics.rs`、窗口定位 `ui_open_size.rs`，以及关于页自绘卡片 `ui_about.rs` + `ui_about_paint.rs` + `ui_about_gdi.rs`：窗口类 `FZAbout`，圆角卡片内画应用图标 / 粗体标题 / 版本徽标 / 换行描述 / 分隔线 / 两列信息行，配色取 `GetSysColor`，两个原生按钮叠在卡片左下角）；`ui_tabs.rs` 按「分组行」定义页签，同行多组等宽并排 |
| `store.rs` | `settings.json` 读写（`.bak` 备份、临时文件替换、保留未知键） |
| `cli.rs` / `cli_layout.rs` | 命令行：`--get` / `--set` / `--sethotkey` / `--path` / `--settings`、更新类 `--check-update` / `--update` 与布局类 `--layouts` / `--monitors` / `--apply-layout` / `--restore-applied` |
| `monitors.rs` | `EnumDisplayDevices` / `EnumDisplaySettings` 枚举显示器，拼 `monitor` / `monitor-instance` / `monitor-number` / 序列号（对齐本体 `DeviceId::operator==`） |
| `layouts.rs` / `layout_parse.rs` | 布局列表视图；解析 `custom-layouts.json` / `default-layouts.json`（行列、`cell-child-map` → `zone-count`）与占用统计 |
| `applied.rs` / `applied_io.rs` | `applied-layouts.json` 写入：`.bak` 备份、`fs::copy` 覆盖触发本体热加载、写后回读校验、失败从备份恢复 |
| `hotkey.rs` / `keycode.rs` | 热键对象序列化与虚拟键码/修饰键解析（Win 键靠 `GetAsyncKeyState` 补查） |
| `hotkey_probe.rs` | 面板保存前热键冲突预检：`RegisterHotKey` + 立即 `UnregisterHotKey` 试注册，占用时提示且不写配置（与当前配置相同的热键放行） |
| `i18n\` | 界面多语言（Windows 专用）：`GetUserDefaultUILanguage` 的 LANGID（低 10 位主语言 + 高 6 位子语言）选简中/繁中/英文/日文，缺失回退简中；`RUST_FANCYZONES_LANG` 可覆盖；`t`/`tf` 提供词条与 `{0}` 占位符格式化，托盘/面板/弹窗统一走词条表 |
| `update\` | 应用内更新（跨平台）：`version` 版本解析比较、`feed` GitHub Release 解析与平台资产选择（Windows 固定 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`）/`SHA256SUMS.txt`、`sha256` 纯 Rust 校验、`policy` 信任策略（发布构建强制 HTTPS 与验签，`RUST_FANCYZONES_UPDATE_ALLOW_INSECURE=1` 仅调试构建对回环地址的 HTTP 生效）、`signature`/`signature_key`/`base64` 校验清单分离签名验签（Windows CryptoAPI，公钥 DER 内嵌）、`http` 下载抽象（Windows WinHTTP 回环直连、其余走系统代理，TLS 与重定向；macOS/Linux 用系统 `curl`）、`archive_layout` 归档顶层目录归一化（嵌套 `rust-fancyzones/`、旧版同名目录与旧平铺包均兼容，顶层目录与内部二进制同名时先改名再上移）、`mod` 下载/校验/解压编排（大小核对；Windows 生产构建摘要必须来自已验签 `SHA256SUMS.txt`，禁止回退到未签名 `asset.digest`；`tar -tf`/`-tvf` 校验路径与条目类型，解压后遍历拒绝符号链接并限制条目数/总大小；临时目录唯一化并跳过自身进程）与旧目录清理、`cli` 提供 `--check-update` / `--update` / `--apply-update`、`install_win` 更新助手编排（`install_win_stage` 暂存 `payload`、`install_win_wait` 等旧进程退出、`install_win_overwrite` 原地逐文件覆盖与回滚、`apply_result` 失败回执）、`install_unix` 原子替换可执行文件 |
| `update_ui.rs` | Windows 更新交互（仅 Windows）：后台线程检查更新，手动时弹窗确认，自动时返回气泡内容；确认后开进度窗口并在线程里下载、校验、解压、启动更新助手，结果经 `WM_UPDATE_CHECKED` / `WM_UPDATE_APPLIED` 投递回托盘窗口 |
| `update_progress.rs` | Windows 更新进度窗口（仅 Windows）：状态标签 + `msctls_progress32` + 取消按钮，100ms 定时轮询共享原子进度，结束后销毁并通知托盘 |
| `json_util.rs` | 容错 JSON 字段读取 |
| `icon.rs` | 图标：托盘与窗口类优先从 exe 内嵌资源（图标组 ID 1，`app_icon` / `tray_icon_preferred`）加载，失败时回退 `tray_icon` 用 GDI 现画；源文件为 `assets/app.ico`，由 `build.rs` 生成资源对象嵌入（不依赖 `rc.exe`） |
| `shortcut.rs` | `IShellLink` + `IPersistFile` 建/读开机自启快捷方式；`AutostartOp` / `plan` / `apply` 统一面板、托盘菜单与启动核对的决策（缺失保持关闭，存在但目标不符才重建） |
| `platform\windows.rs` | Win32 小工具：宽字符串、控制台附着、进程启停、字体；由 `platform\mod.rs` 按目标平台导出 |
| `platform\win_process.rs` | Windows 进程名匹配 `exe_name_matches`：兼容 `szExeFile` 带/不带 `.exe` 与大小写，供 `pids_by_name` / `kill_by_name` 共用 |
| `platform\macos.rs` / `platform\linux.rs` | 非 Windows 平台实现：控制台输出与配置目录（macOS `~/Library/Application Support/FancyZones/`、Linux `$XDG_CONFIG_HOME/fancyzones`） |
| `backend\` | 跨平台窗口布局后端接口 `WindowBackend`（`DisplayInfo` / `ZoneRect` / `LayoutSpec`）与三平台实现：Windows 复用 `monitors`，macOS 用 CoreGraphics + `layout_assignments`，Linux 占位 |
| `macos\` | macOS 原生实现（仅 `cfg(target_os = "macos")` 编译）：`app`/`window`/`panel`/`controls`/`state` 为 AppKit 菜单栏托盘与设置面板；`displays`/`ax`/`snap` 为 CoreGraphics 显示器枚举与 Accessibility/Quartz 左键抬起吸附；`ffi`/`msg`/`objc` 为 objc/AppKit/CoreFoundation 直接 FFI（零新依赖） |
| `zone_geometry\` | 布局分区几何：解析自定义 `grid`/`canvas` 与内置 `rows/columns/grid/priority-grid/focus` 为归一化分区，`zone_at` 命中与像素矩形换算 |
| `layout_assignments\` | macOS 布局绑定存储 `macos-layouts.json`（`.bak` + `.tmp` + `fs::copy` + 回读校验，失败回滚） |
| `cross_platform.rs` | 非 Windows 入口：macOS 无参数/`--settings` 启动原生面板；Linux 共享 CLI + 占位提示 |
| `w32.rs` / `w32_types.rs` | Win32 控件常量与结构体的收口层 |

### 本体模块一览

`src\fzcore\` 下的模块（按源码顺序列出，括号内为其职责）：

- `app`（入口/日志/panic 钩子）+ `app_runtime`（互斥量/隐藏窗口/键盘钩子/消息循环）+ `win_event_hook`（WinEvent 回调只入队与唤醒、`drain_win_events` 批量分派）+ `win_event_queue`（合并队列：同类覆盖、上限 64、优先丢 `LocationChange`）
- `settings`（+ `settings_load`）
- `default_layouts`（未套用布局时按方向回退 `default-layouts.json`）
- `monitor`
- `applied`/`zones`（+ `zones_hit` 像素几何与命中；`zones_for_normalized` 供编辑器用内存态网格比例实时预览）
- `system_theme`（系统强调色/背景色与高对比度分区配色，供覆盖层与编辑器预览取色）
- `overlay`（GDI 高亮覆盖层 + `overlay_paint` 绘制过程）
- `overlay_render`（覆盖层与离屏探针共用的绘制原语与 `client_rects` 客户区换算）
- `overlay_preview`（旋转预览的暗色底幕/窗口轮廓/显示器编号徽标绘制，由 `overlay` 以子模块引入）
- `app_reapply`（按 `ReapplyReason` 重排已吸附窗口）
- `drag`（+ `drag_snap` 覆盖层与吸附会话
- `drag_tabs` 合并回原窗口的 Chromium 标签页检测）
- `find_mouse`（寻找鼠标指针：`find_mouse_hook` 低层鼠标钩子采样 + `try_lock` 判定（+ `find_mouse_hook_health` 静默摘钩自愈）
- 触发经 `PostMessageW(WM_APP + 8)` 异步到主窗口
- 动画期间记录光标坐标并以 `PostMessageW(WM_APP + 10)` 合并投递跟随消息；`find_mouse_detect` 纯状态机
- `find_mouse_anim` 时间轴与缓动
- `find_mouse_geom` 窗口几何与光晕
- `find_mouse_cursor_ids` 16 系统光标槽位表与热点编解码（纯逻辑）
- `find_mouse_cursor_icon` 全透明编码光标创建
- `find_mouse_cursor` 系统光标隐藏/恢复（`SetSystemCursor` + `SPI_SETCURSORS`
- RAII 守卫
- 自愈）与活动形状识别
- `find_mouse_icon` + `find_mouse_icon_capture` 隐藏前预加载 16 种原始光标源图（`LoadCursorW`/`GetIconInfo`/`DrawIconEx` 1:1）
- `find_mouse_scale` CPU 可分离 Catmull-Rom 双三次重采样（纯函数）
- `find_mouse_canvas` 32 位预乘 alpha DIB
- `find_mouse_paint` 逐帧合成
- `find_mouse_win` 单实例 `UpdateLayeredWindow` 覆盖层
- `find_mouse_session` + `find_mouse_session_present` 会话与呈现管线（跟位置/形状/DPI，画布不变只移动窗口）
- `find_mouse_timer` 帧计时器启停；主窗口计时器 `TIMER_FIND_MOUSE = 4`
- 16ms 帧）
- `settings_load_style`（布局名标签样式键读取，由 `settings_load` 以子模块引入）
- `elevation`（提权窗口判定：未提权时不吸附提权窗口，先读 `enable_warnings_elevated_apps` 门控，开启时经托盘显示每会话一次警告气泡
- 关闭时不弹也不记已警告）
- `window`（`window_info` 窗口判定 / `window_move` 移动吸附与尺寸记录/透明）
- `keyboard`/`commands`/`rotation_preview`（旋转和弦预览与 760ms 延迟提交，+ `rotation_outlines` 窗口轮廓快照
- `rotation_numbers` 纯计算
- `rotation_content` 显示器内容编号轮转）
- `editor`（`editor-parameters.json` 与拉起编辑器）
- `watch`（配置热加载：目录文件事件 `watch_event` + 400ms 轮询兜底）
- `diag`（诊断 CLI）
- `probe*`（`--probe` 自动化探针：离屏像素
- 布局重算
- 真实窗口重摆；`probe_canvas` 为顶层模块，同时供编辑器探针复用）

面板是纯同步代码：主窗体处理 `WM_COMMAND` / `WM_NOTIFY` / `WM_CTLCOLORSTATIC` / `WM_HSCROLL`（`FZScroll` 把挂在它下面的子控件通知转发上来），点「保存并生效」时一次性 `store.save()`。外观、布局名标签与其它组含取色器（`FZSwatch` + `ColorField`）与整数编辑框（`IntField`，保存时 clamp 到设置范围）。

应用内更新链路：托盘窗口同时是更新交互的消息宿主（`update_ui::set_host`）。启动约 3 秒后触发一次静默检查（有新版只弹信息气泡），托盘菜单与设置面板按钮触发手动检查（有新版弹确认框）。确认后在后台线程创建系统临时目录 `rust-fancyzones-update\work-<pid>`，依次下载发行资产与 `SHA256SUMS.txt`，在 Windows 上先用内嵌 RSA-2048 公钥验签 `SHA256SUMS.txt.sig`（缺签名或验签失败即中止），再按清单中的 SHA256 校验更新包（生产构建不允许回退到未签名 `asset.digest`），用系统 `tar` 解压（Windows 仅调用 `%SystemRoot%\System32\tar.exe`，缺失即失败；解压前列目录拒绝绝对路径/盘符/`..`，解压后复核归档哈希并校验必需文件；v2.0.81 起发行归档顶层固定为 `rust-fancyzones/`（v2.0.75–v2.0.80 为与压缩包同名的顶层目录），`archive_layout::normalize_payload_layout` 会在校验前把唯一顶层目录内容上移到根，旧平铺归档照常通过）；v2.0.126 起 Windows 把解压内容暂存到临时工作目录 `work-<pid>\payload`（安装目录同级不再出现 `.rust-fancyzones-new-*`），再把当前 exe 复制为 `work-<pid>\helper\rust-fancyzones-update.exe` 并以 `--apply-update <旧pid> <app目录> <work目录>\payload <工作目录>` 拉起。托盘退出后助手结束残留的本体/编辑器进程，先把将被替换的旧文件备份到 `work-<pid>\backup`，再逐个「复制成 `<名字>.fznew` → 改名覆盖」写进安装目录（旧目录里更新包没有的文件保持原样），最后在原路径启动新 `rust-fancyzones.exe`；任一文件失败按备份回滚全部已覆盖文件并用旧版重启，失败原因写入 `%TEMP%\rust-fancyzones-update\apply-result.txt`，重启后的托盘在启动 3 秒的定时检查里读取一次并以气泡提示（成功不写回执）。新托盘启动后清理超过 24 小时的历史临时更新目录（不清理自身与近期目录）。更新助手在单实例互斥量之前分流，避免被旧实例的互斥量挡住。

## 多平台分层架构

当前 Windows 版全部走 Win32；macOS 已完成原生 AppKit 界面与 Accessibility/Quartz 吸附后端（v2.0.11，待真机验收）；Linux 仍为共享核心 + 后端占位。用户已选定：**各平台原生 UI 分开实现**，且 macOS/Linux 需要**完整窗口布局/吸附后端**。

```
lib.rs（共享库 rust_fancyzones，统一声明并编译全部模块）
├─ 共享核心模块（顶层平铺，由 lib.rs 声明，所有平台编译，不依赖 Win32）
│   ids · json_util · store · store_io · hotkey · keycode · layout_parse · layouts · applied_io
│   cli · cli_layout（窗口后端命令走 backend） · zone_geometry · layout_assignments
├─ platform\   ← 各平台基础能力（setup_console / out / config_dir）同名导出
│   windows.rs / macos.rs / linux.rs（配置目录：Windows LOCALAPPDATA、macOS Application Support、Linux XDG）
├─ backend\    ← WindowBackend trait（platform / displays / apply_layout）
│   ├─ windows.rs：复用 monitors
│   ├─ macos.rs：CoreGraphics displays + layout_assignments（macos-layouts.json）
│   └─ linux.rs：骨架（计划 X11 + Wayland）
├─ entry.rs ──> cfg(windows) windows_entry() ──> tray/ui/applied/monitors/layout_apply + rust-fancyzones 本体
├─ cfg(target_os="macos") ──> macos\（AppKit 托盘/面板 + AX/Quartz 吸附）
└─ cfg(not(windows)) ──> cross_platform.rs（macOS 启动原生面板；Linux 共享 CLI，后端命令返回未实现提示）
```

- **编译隔离**：`Cargo.toml` 中 `windows` crate 放在 `[target.'cfg(windows)'.dependencies]`，非 Windows 不拉 Win32 依赖；`build.rs` 只在 `CARGO_CFG_TARGET_OS=windows` 时输出资源对象与 `/MANIFEST:NO` 链接参数（`build\icon_obj.rs` 把 `assets/app.ico`、`app.manifest` 与 `build\version_info.rs` 生成的 `RT_VERSION` 版本信息装配为含 `.rsrc$01`/`.rsrc$02` 的 COFF 对象，`build\coff.rs` 负责写出，避免依赖 `rc.exe`）；`lib.rs` 用 `#[cfg(windows)]` 门控 Win32 模块（`applied` / `fzcore` / `monitors` / `layout_apply` / `icon` / `shortcut` / `tray` / `ui` / `update_ui` / `update_progress` / `w32` / `w32_types` 等），`#[cfg(target_os = "macos")]` 门控 `macos\`，共享模块无条件编译；唯一二进制入口 `main.rs` 只依赖共享库。
- **共享核心**：`store`（`config_dir()` 委托 `platform::config_dir()`）、`hotkey` / `keycode`、`json_util`、`layout_parse`、`layouts::list_views()`、`applied_io`（`.bak` 恢复）、`cli` / `cli_layout`、`zone_geometry`、`layout_assignments` 不依赖 Win32；仅 Windows 专用字段/函数在非 Windows 用 `#[cfg_attr(not(windows), allow(dead_code))]` 保持 `clippy -D warnings` 通过。`layout_apply`（Windows 显示器匹配与 `--apply-layout` 写入）留在 Windows 侧，macOS 由 `backend\macos.rs` 实现，Linux 占位。
- **接口契约**：`backend::WindowBackend` 定义 `platform()`、`displays()`、`apply_layout(display_id, layout)`；各平台实现同名导出 `PlatformBackend`，由 `backend::platform_backend()` 返回。
- **配置目录**：Windows `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\`；macOS `~/Library/Application Support/FancyZones/`；Linux `$XDG_CONFIG_HOME/fancyzones`（缺省 `~/.config/fancyzones/`）；三者都优先读 `RUST_FANCYZONES_CONFIG_DIR` 用于测试隔离。
- **当前平台能力**：Windows 完整；macOS 共享 CLI + 原生 AppKit 托盘/设置面板 + Accessibility/Quartz 吸附后端与 `macos-layouts.json`（代码完成，本机仅特性模拟检查，待真机验收）；Linux 共享 CLI（`--get / --set / --sethotkey / --layouts / --path / --restore-applied`），`--monitors` / `--apply-layout` 返回未实现提示，无托盘/面板/吸附。
- **macOS 实现要点**：直接通过 `objc_msgSend` / `extern "C"` 调 AppKit、CoreFoundation、CoreGraphics、ApplicationServices，不引入 crate；托盘为 `NSStatusItem` 菜单栏图标，面板为 `NSWindow`；`CGEventTapCreate` 监听左键抬起，`AXUIElementCopyElementAtPosition` + 父链找 `AXWindow`，按 `zone_at`/`zone_pixel_rect` 写 `AXPosition`/`AXSize`；未获辅助功能权限（`AXIsProcessTrusted` 为假）时打开系统设置对应页面。
- **后续阶段**：Linux 用桌面原生托盘与面板（X11/Wayland 分别处理）+ X11/EWMH 自建吸附后端；共享配置格式与布局解析逻辑，不依赖 rust-fancyzones 本体二进制。
- **CI**（`.github\workflows\build.yml`）：`version` 作业从 `Cargo.toml` 读取版本号并校验 `Cargo.lock` 一致、tag `v<版本>` 一致；`check` 在 `windows-latest` / `ubuntu-latest` 跑 fmt、clippy `-D warnings`、test、debug build，Windows 侧另跑 G1–G8 仓库门禁、测试对账与两个探针（工具链含 `llvm-tools-preview` 供资源校验用 `llvm-readobj`）；`build` 以 `needs: [version, check]` 等门禁通过后才矩阵构建 Windows x64/ARM64 与 Linux x64/ARM64 4 个目标，先自检 release 二进制 `--version` 再打包（Linux ARM64 用 `gcc-aarch64-linux-gnu` + `libc6-dev-arm64-cross` 交叉链接）并调用 `scripts\package.ps1 -Standalone` / `scripts\package.sh` 打包 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip` 与 `rust-fancyzones-v<版本>-linux-<arch>.tar.gz`（归档顶层固定为 `rust-fancyzones/`；Windows 侧 `package.ps1` 用系统 `tar.exe -a -cf` 写 zip；Windows 内为单枚 `rust-fancyzones.exe` + `LICENSE` + `THIRD-PARTY-NOTICES.md`，Linux 为共享 CLI；Windows 打包后 CI 断言除顶层目录外无其它目录且所有文件均在该前缀下恰好 3 个，目录条目可选），上传 Artifacts；macOS 的 `check-macos` / `build-macos` 为独立非阻塞作业（`continue-on-error: true`，runner 可用时产出 macOS x64/ARM64 归档），不被 `release` 依赖；推送 `v*` tag 时 `release` 作业（依赖 `version` / `check` / `build` / `audit`，审计失败会阻塞发布）先按 6 个预期资产名核对产物（Windows/Linux 缺失即中止，macOS 缺失只告警）、生成 `SHA256SUMS.txt` 并用 `Verify checksum coverage` 断言条目数与归档数一致，再用 `secrets.UPDATE_SIGNING_KEY` 签名生成 `SHA256SUMS.txt.sig`（`Sign checksums` 步骤，Secret 缺失即失败）并发布 GitHub Release。

## 为什么启动时要指定工作目录

`--core` 角色拉起编辑器时通过 `ShellExecuteEx` 传入程序目录作为工作目录（`fzcore::editor` → `platform::shell_open(&editor, Some(&exe_dir()))`，并附带 `--editor` 角色开关）；托盘启动本体时也用 `Command::current_dir(程序目录)` 并附带 `--core`。编辑器按相对路径读取同目录资源，因此两边都必须锁定工作目录，否则从空 Start-in 的快捷方式启动时编辑器会静默失败 —— 这也是为什么托盘要接管启动。

## 数据文件

都在 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\`：

| 文件 | 内容 | 谁写 |
|---|---|---|
| `settings.json` | 模块级开关、颜色、热键、排除应用 | 本面板 / 原版设置界面 |
| `applied-layouts.json` | 每个 `monitor-instance` 当前用的布局（uuid/type/zone-count/间距） | Rust 本体 `fzcore` 读取；本面板 / `--apply-layout` 也会写（先备份 `.bak`，写后回读校验，失败自动回滚） |
| `custom-layouts.json` | 用户自定义布局（uuid/name/type/info：行列、百分比、cell-child-map） | 布局编辑器 |
| `default-layouts.json` | 内置模板（priority-grid 等）与按显示器方向（水平 / 垂直）的默认布局 | 布局编辑器 / 外部写入；本体 `fzcore\default_layouts.rs` 在未套用布局时回退读取（带缓存，随热加载失效） |
| `layout-hotkeys.json` | 布局快速切换热键（`{"layout-hotkeys":[{"layout-id":"{GUID}","key":0..9}]}`） | 布局编辑器 / `--layout-hotkey` 写；Rust 本体读取 |
| `editor-parameters.json` | 主程序传给编辑器的上下文（当前分区、目标显示器等） | Rust 本体在拉起编辑器前写 |
| `app-zone-history.json` | 每个应用上次所在分区（应用键 = 进程路径 + 可选 `?AUMID`；设备 = 显示器 + 虚拟桌面；另有布局 uuid 与分区集合） | Rust 本体 `fzcore` 读写（先备份 `.bak`，写后回读校验；虚拟桌面切换/启动时同步迁移与清理） |
| `last-used-virtual-desktop.json` | 上次使用的虚拟桌面 GUID（`{"last-used-virtual-desktop":"{GUID}"}`） | Rust 本体 `fzcore` 写（启动与检测到虚拟桌面切换时） |

macOS 侧另用同配置目录下的 `macos-layouts.json` 保存「显示器 id（`display-{CGDirectDisplayID}`）→ 布局 uuid/名称 + 归一化分区列表」绑定（`layout_assignments`，不属于 Windows 本体文件）。

注意 `applied-layouts.json` 以 `monitor-instance` 为主键，同一块屏在分辨率/接口变化后会生成新条目 —— 想改"当前布局"必须命中正确的 instance，否则改了不生效。

## 单实例与共存

本体角色（`rust-fancyzones.exe --core`）使用互斥量 `Local\rust-fancyzones-core_InstanceMutex`（原 C++ 本体为 `Local\PowerToys_FancyZones_InstanceMutex`），两者共用同一份配置目录。**不要与旧 C++ 本体或原版 PowerToys 同时运行**，否则会重复吸附；托盘只用 `--core` 拉起本程序，发行包也不再包含 `PowerToys.FancyZones.exe`。编辑器角色另有 `Local\rust-fancyzones-editor_InstanceMutex`。

托盘自己也有互斥量 `Local\rust-fancyzones_SingleInstance`，防止重复托盘。
