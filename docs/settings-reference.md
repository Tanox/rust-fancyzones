# 设置项对照表

> 维护者：Sut（[sutchan](https://github.com/sutchan)） · 更新日期：2026-12-30 · 适用版本：2.0.120

全部来自 `FancyZonesLib/Settings.h`（结构体里的初值就是默认值）。v2.0.16（T-5）后下表中所有设置项均已接入设置面板（开关 / 取色器 / 整数输入，保存时按范围 clamp）；v2.0.59–v2.0.62（T-32）之后本体已无未消费键，下表不再存在「未实现」标记，面板也没有被禁用的开关。v2.0.83 起 43 个键全部按上游语义消费并对齐（鼠标三项、系统主题、弹出式窗口吸附、布局名标签 0–6 七位置、跨屏轮转模式）；v2.0.114（T-86）补入第 44 个键 `enable_warnings_elevated_apps` 与气泡「不再提示」按钮；v2.0.118（T-89）补入第 45 个键 `find_my_mouse`（晃动鼠标放大指针，本仓库自有键，上游无对应项）。写盘格式：

```json
{
  "name": "FancyZones",
  "version": "1.0",
  "properties": {
    "fancyzones_shiftDrag": { "value": true }
  }
}
```

## 拖动与吸附

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `fancyzones_shiftDrag` | 按住 Shift 才触发吸附（与副鼠标键状态按异或决定） | bool | true | ✅ |
| `fancyzones_mouseSwitch` | 副鼠标键（右键/X 键或中键）切换吸附；与 Shift 按异或决定是否吸附 | bool | false | ✅ |
| `fancyzones_mouseMiddleClickSpanningMultipleZones` | 中键或按住 Ctrl 多选分区（合并起止命中区间内的全部分区） | bool | false | ✅ |
| `fancyzones_overrideSnapHotkeys` | 接管 Win+方向键：`Win+方向键`（可叠加 `Ctrl+Alt` 或 `Alt`）经键盘钩子拦截并执行键盘吸附；方向键是否处理取决于 `moveWindowsBasedOnPosition`（关时仅 `←/→` 按分区序号，开时四向） | bool | false | ✅ |
| `fancyzones_makeDraggedWindowTransparent` | 拖动时窗口半透明 | bool | true | ✅ |
| `fancyzones_allowChildWindowSnap` | 子窗口也能吸附 | bool | false | ✅ |
| `fancyzones_allowPopupWindowSnap` | 弹出式窗口也能吸附（放宽 `WS_POPUP` 过滤） | bool | false | ✅ |
| `fancyzones_disableRoundCornersOnSnap` | 吸附后取消圆角 | bool | false | ✅ 已实现|

## 窗口行为

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `fancyzones_zoneSetChange_moveWindows` | 换布局后重排窗口 | bool | false | ✅ |
| `fancyzones_displayOrWorkAreaChange_moveWindows` | 分辨率/工作区变化后重排 | bool | true | ✅ |
| `fancyzones_appLastZone_moveWindows` | 新窗口按应用回到上次分区：吸附成功后写入 `app-zone-history.json`（按进程路径 + `?AUMID`、显示器、当前虚拟桌面与布局记录分区集合），新窗口出现时查同应用在当前工作区、当前虚拟桌面与当前布局下的记录并吸附 | bool | false | ✅ 已实现|
| `fancyzones_openWindowOnActiveMonitor` | 新窗口开在活动显示器 | bool | false | ✅ 已实现|
| `fancyzones_restoreSize` | 移动时恢复窗口原大小；键盘吸附按分区序号在单屏/跨屏合成工作区无目标可吸附时，恢复吸附前的位置与尺寸（`restore_window_rect`） | bool | false | ✅ |
| `fancyzones_moveWindowAcrossMonitors` | 跨显示器移动/吸附窗口：键盘吸附多显示器时先留在当前屏（按位置不循环 / 按序号不绕回），再沿显示器顺序跨屏找目标，所有显示器都找不到时按位置从另一侧屏外循环重试 | bool | false | ✅ |
| `fancyzones_span_zones_across_monitors` | 分区横跨多显示器：开启时把所有显示器工作区并成一个虚拟工作区（设备 `FancyZones` / `MultiMonitorDevice`，布局条目按该身份读写），拖拽吸附、键盘吸附、覆盖层/闪现、滚轮与热键切换布局、新窗口策略、编辑器参数统一走合并工作区 | bool | false | ✅ |
| `fancyzones_show_on_all_monitors` | 所有显示器同一布局 | bool | false | ✅ |
| `fancyzones_moveWindowsBasedOnPosition` | 键盘吸附判定方式：开＝按窗口位置用椭圆距离选方向分区并循环（按住 `Alt` 走 `Win+Alt+方向键` 扩展多选，从上一次落点继续）、关＝`Win+←/→` 按分区序号循环（跨屏按 `OrderMonitors` 显示器顺序） | bool | false | ✅ |

## 布局切换

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `fancyzones_quickLayoutSwitch` | 快速切换布局 | bool | true | ✅ |
| `fancyzones_flashZonesOnQuickSwitch` | 切换时闪现分区 | bool | true | ✅ 已实现|
| `fancyzones_mouseWheelLayoutSwitch` | 拖拽时滚轮切换布局（候选为带快速切换热键的自定义布局，少于 2 个时用全部自定义布局） | bool | false | ✅ |
| `fancyzones_windowSwitching` | 分区编号跳转窗口 | bool | true | ✅ |
| `fancyzones_monitorRotation` | 跨屏轮转模式：按住 `fancyzones_monitorRotation_hotkey` 和弦期间在所有显示器显示暗色底幕、窗口轮廓与显示器内容编号（设备编号优先，缺失回退顺序号；轮转后编号随内容移动），按左/右方向键排定 760ms 后把可处理窗口按工作区比例移到相邻显示器（重复按键不累积，松开和弦收起预览，待提交的轮转仍会执行） | bool | false | ✅ 已实现 |

## 外观

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `fancyzones_showZoneNumber` | 分区显示编号 | bool | true | ✅ |
| `fancyzones_systemTheme` | 跟随系统主题取色（系统强调色作边框/高亮，浅色/深色背景色作底色，编号色按底色自动取黑/白）；系统开启高对比度主题时优先改用高对比度配色（窗口色作底色、高亮色作边框/高亮、高亮文字色作编号） | bool | true | ✅ |
| `fancyzones_zoneHighlightColor` | 吸附高亮色 | string `#RRGGBB` | `#008CFF` | ✅（取色器） |
| `fancyzones_highlight_opacity` | 高亮不透明度 | int 0–100 | 50 | ✅（滑块） |
| `fancyzones_zoneColor` | 分区底色 | string | `#AACDFF` | ✅ |
| `fancyzones_zoneBorderColor` | 分区边框色 | string | `#FFFFFF` | ✅ |
| `fancyzones_zoneNumberColor` | 编号颜色 | string | `#000000` | ✅ |

## 布局名标签

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `fancyzones_layoutNameLabelEnabled` | 切换时显示布局名 | bool | true | ✅ 已实现|
| `fancyzones_layoutNameLabelPlacement` | 位置 0–6（七位置：0 左上、1 顶部居中、2 右上、3 居中、4 左下、5 底部居中、6 右下） | int | 1 | ✅ 已实现|
| `fancyzones_layoutNameLabelTextColor` | 文字色 | string | `#FFFFFF` | ✅ 已实现|
| `fancyzones_layoutNameLabelBackgroundColor` | 背景色 | string | `#262626` | ✅ 已实现|
| `fancyzones_layoutNameLabelFontSize` | 字号 | int | 36 | ✅ 已实现|
| `fancyzones_layoutNameLabelPadding` | 内边距 | int | 12 | ✅ 已实现|
| `fancyzones_layoutNameLabelDuration` | 显示时长（ms） | int | 1500 | ✅ 已实现|

## 热键（对象结构）

| 键 | 默认 |
|---|---|
| `fancyzones_editor_hotkey` | Win + Shift + `（code 192） |
| `fancyzones_nextTab_hotkey` | Win + PageDown |
| `fancyzones_prevTab_hotkey` | Win + PageUp |
| `fancyzones_monitorRotation_hotkey` | Alt + X |

```json
"fancyzones_editor_hotkey": {
  "value": { "win": true, "ctrl": false, "alt": false, "shift": true, "code": 192, "key": "" }
}
```

`code` 是 Win32 虚拟键码（`VK_OEM_3` = 192）。本体通过全局低层键盘钩子（`WH_KEYBOARD_LL`）监听热键，改配置后热加载生效，无需重启；`RegisterHotKey` 只用于面板保存前的热键冲突预检（`hotkey_probe.rs`）。

面板里点击热键框直接按组合键即可录制（Win 不在键盘消息的修饰位里，实现上靠 `GetAsyncKeyState` 判定四个修饰键）；保存时与其它热键重复会拒绝，并用 `RegisterHotKey` 预检占用。命令行用法：`--sethotkey [editor|nextTab|prevTab|monitorRotation] <组合>` 或 `--sethotkey=<热键名>=<组合>`（省略热键名默认改编辑器热键）。跨屏轮转模式下按住 `monitorRotation` 热键再按左/右方向键即可把全部可处理窗口轮转到相邻显示器（逆时针/顺时针）。

## 快速布局切换热键（`layout-hotkeys.json`）

`Win+Ctrl+Alt+0–9` 的布局绑定不在 `settings.json` 里，而是配置目录下的 `layout-hotkeys.json`：

```json
{
  "layout-hotkeys": [
    { "layout-id": "{GUID}", "key": 1 }
  ]
}
```

- 原生布局编辑器（`--editor`）每个布局有「切换热键 (0–9)」输入框，保存时写回（留空表示移除；同一数字只能给一个布局）。
- 命令行：`--layout-hotkey <布局名或uuid> <0-9|none>`（`none` 移除；数字已被其它布局占用时拒绝并提示）。
- 删除布局时自动清理对应记录；本体热加载该文件后立即生效；拖拽时滚轮切换布局优先在这些带热键的自定义布局间循环。

## 其它

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `enable_warnings_elevated_apps` | 提权窗口拖拽警告气泡开关（对齐上游同名键）：开启时本体未提权却拖拽管理员窗口会弹一次警告气泡（每会话一次），气泡上的「不再提示」按钮把该键写为 `false`；关闭后不弹气泡、也不消耗本会话的一次性提示名额。键名不带 `fancyzones_` 前缀，仍在 `--set` 白名单内（布尔值） | bool | true | ✅ |
| `find_my_mouse` | 寻找鼠标指针开关（本仓库自有键，上游无对应项）：开启时全局鼠标钩子检测快速左右晃动（700ms 窗内 ≥2 次方向反转且累计水平位移 ≥100 逻辑像素，按 DPI 缩放），在光标处显示放大指针覆盖层，行为对齐 macOS「摇动鼠标指针以定位」：0.12s 快速放大到设置倍率（不淡入、不回弹、全程不透明）→ 指针继续移动就一直保持放大 → 静止 0.25s 后用 0.26s 平滑缩回原尺寸并交还系统光标（Esc 可提前缩回）；动画期间用全透明替身临时替换 16 个系统标准光标并随之隐藏（结束/关闭/退出即 `SPI_SETCURSORS` 还原，应用私有自定义光标不在替换范围），放大指针每帧跟手并跟随光标形状切换；左/右/中/X1/X2 按下期间抑制；关闭即卸钩子并收起动画。键名不带 `fancyzones_` 前缀，仍在 `--set` 白名单内（布尔值） | bool | true | ✅（高级 → 其它） |
| `find_my_mouse_zoom` | 放大倍数（百分比）：目标倍率 = 值 / 100，150–500，默认 300（约 3 倍，与 macOS 观感一致）；覆盖层窗口与临时画布按该倍率的 1.05 倍预留。越界值忽略并回落默认 | int | 300 | ✅（高级 → 其它） |
| `find_my_mouse_duration` | 静止判定（毫秒）：100–800，指针停止移动多久后开始缩回（默认 250）；放大 120ms 与缩回 260ms 固定对齐 macOS，不受此键影响。越界值忽略并回落默认 | int | 250 | ✅（高级 → 其它） |
| `find_my_mouse_glow` | 放大指针背后是否铺「深色阴影 + 浅色光带」两层径向柔光：macOS 没有光晕，默认关；打开后深色与浅色背景上都更醒目，觉得抢眼可再关闭 | bool | false | ✅（高级 → 其它） |
| `fancyzones_excluded_apps` | 排除的进程名，`\r`/`\n` 分隔，每行一个；按进程文件名匹配（忽略大小写、兼容带不带 `.exe`），窗口标题包含排除项也排除。另有对齐上游的默认排除：路径含 `SystemApps`、窗口类 `MsoSplash`/`SysListView32`/`Progman`/`WorkerW`/`Shell_TrayWnd`/`Shell_SecondaryTrayWnd` 等系统窗口，以及 `POWERTOYS.FANCYZONESEDITOR.EXE`、`WINDOWS.UI.COREWINDOW`、`SEARCHUI.EXE` | string | 空 | ✅（每行一个） |
| `use_cursorpos_editor_startupscreen` | 编辑器开在鼠标所在屏 | bool | true | ✅ |
| `fancyzones_overlappingZonesAlgorithm` | 重叠分区命中算法：0=最小面积、1=最大面积、2=按位置（交叠区按长短边等分取光标所在子区）、3=最近中心（两中心距离平方 ≤75 时退化为比面积）；按灵敏度半径全量扩边捕获，只命中一个且非严格包含视为未命中，命中分区互不重叠时全部返回 | int | 0 | ✅ |

## 命令行

```powershell
app\rust-fancyzones.exe --get                          # 打印常用项当前值
app\rust-fancyzones.exe --path                         # 只打印配置文件路径
app\rust-fancyzones.exe --set fancyzones_shiftDrag=True
app\rust-fancyzones.exe --set=fancyzones_highlight_opacity=25
app\rust-fancyzones.exe --sethotkey editor win+shift+192   # 改编辑器热键
app\rust-fancyzones.exe --sethotkey nextTab win+ctrl+k     # 改下一标签页热键
app\rust-fancyzones.exe --layout-hotkey 我的布局 1         # 绑定快速布局切换热键
app\rust-fancyzones.exe --layout-hotkey {GUID} none        # 移除快速布局切换热键
app\rust-fancyzones.exe --layouts                      # 列出布局与占用
app\rust-fancyzones.exe --monitors                     # 列出当前显示器
app\rust-fancyzones.exe --apply-layout 主显示器 2      # 把布局套到指定显示器
app\rust-fancyzones.exe --restore-applied              # 从 .bak 回滚 applied-layouts.json
app\rust-fancyzones.exe --settings                     # 打开面板
app\rust-fancyzones.exe --check-update                 # 只检查更新（输出最新版本信息）
app\rust-fancyzones.exe --update                       # 下载并安装可用更新
```

`--set` 的类型推断：能解析成 bool 就写 bool（颜色键除外，始终按字符串），能解析成 int 就写 int，否则写字符串。

`--set 键=值` 与 `--set=键=值` 均可，同一条命令可重复多个 `--set` 依次写入；不在白名单内的键会被拒绝。
