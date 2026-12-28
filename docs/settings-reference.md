# 设置项对照表

全部来自 `FancyZonesLib/Settings.h`（结构体里的初值就是默认值）。v2.0.16（T-5）后下表中所有设置项均已接入设置面板（开关 / 取色器 / 整数输入，保存时按范围 clamp）；标注「未实现」的键本体尚未消费，面板已禁用并追加「未实现」后缀，避免误以为生效。写盘格式：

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
| `fancyzones_shiftDrag` | 按住 Shift 才触发吸附 | bool | true | ✅ |
| `fancyzones_mouseSwitch` | 鼠标悬停即切换窗口 | bool | false | ✅ |
| `fancyzones_mouseMiddleClickSpanningMultipleZones` | 中键把窗口拉到多显示器分区 | bool | false | ✅ |
| `fancyzones_overrideSnapHotkeys` | 接管 Win+方向键 | bool | false | ✅ |
| `fancyzones_makeDraggedWindowTransparent` | 拖动时窗口半透明 | bool | true | ✅ |
| `fancyzones_allowChildWindowSnap` | 子窗口也能吸附 | bool | false | ✅ |
| `fancyzones_disableRoundCornersOnSnap` | 吸附后取消圆角 | bool | false | ⚠️ 未实现（面板已禁用）|

## 窗口行为

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `fancyzones_zoneSetChange_moveWindows` | 换布局后重排窗口 | bool | false | ✅ |
| `fancyzones_displayOrWorkAreaChange_moveWindows` | 分辨率/工作区变化后重排 | bool | true | ✅ |
| `fancyzones_appLastZone_moveWindows` | 新窗口回到上次分区 | bool | false | ⚠️ 未实现（面板已禁用）|
| `fancyzones_openWindowOnActiveMonitor` | 新窗口开在活动显示器 | bool | false | ⚠️ 未实现（面板已禁用）|
| `fancyzones_restoreSize` | 移动时恢复窗口原大小 | bool | false | ✅ |
| `fancyzones_moveWindowAcrossMonitors` | 跨显示器移动窗口 | bool | false | ✅ |
| `fancyzones_span_zones_across_monitors` | 分区横跨多显示器 | bool | false | ✅ |
| `fancyzones_show_on_all_monitors` | 所有显示器同一布局 | bool | false | ✅ |
| `fancyzones_moveWindowsBasedOnPosition` | 按窗口位置而非鼠标位置判定 | bool | false | ✅ |

## 布局切换

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `fancyzones_quickLayoutSwitch` | 快速切换布局 | bool | true | ✅ |
| `fancyzones_flashZonesOnQuickSwitch` | 切换时闪现分区 | bool | true | ⚠️ 未实现（面板已禁用）|
| `fancyzones_mouseWheelLayoutSwitch` | 滚轮切换布局 | bool | false | ✅ |
| `fancyzones_windowSwitching` | 分区编号跳转窗口 | bool | true | ✅ |
| `fancyzones_monitorRotation` | 显示器旋转热键 | bool | false | ✅ |

## 外观

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `fancyzones_showZoneNumber` | 分区显示编号 | bool | true | ✅ |
| `fancyzones_systemTheme` | 跟随系统主题取色 | bool | true | ✅ |
| `fancyzones_zoneHighlightColor` | 吸附高亮色 | string `#RRGGBB` | `#008CFF` | ✅（取色器） |
| `fancyzones_highlight_opacity` | 高亮不透明度 | int 0–100 | 50 | ✅（滑块） |
| `fancyzones_zoneColor` | 分区底色 | string | `#AACDFF` | ✅ |
| `fancyzones_zoneBorderColor` | 分区边框色 | string | `#FFFFFF` | ✅ |
| `fancyzones_zoneNumberColor` | 编号颜色 | string | `#000000` | ✅ |

## 布局名标签

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `fancyzones_layoutNameLabelEnabled` | 切换时显示布局名 | bool | true | ⚠️ 未实现（面板已禁用）|
| `fancyzones_layoutNameLabelPlacement` | 位置 0–6（左上→右下，1=顶部居中） | int | 1 | ⚠️ 未实现（面板已禁用）|
| `fancyzones_layoutNameLabelTextColor` | 文字色 | string | `#FFFFFF` | ⚠️ 未实现（面板已禁用）|
| `fancyzones_layoutNameLabelBackgroundColor` | 背景色 | string | `#262626` | ⚠️ 未实现（面板已禁用）|
| `fancyzones_layoutNameLabelFontSize` | 字号 | int | 36 | ⚠️ 未实现（面板已禁用）|
| `fancyzones_layoutNameLabelPadding` | 内边距 | int | 12 | ⚠️ 未实现（面板已禁用）|
| `fancyzones_layoutNameLabelDuration` | 显示时长（ms） | int | 1500 | ⚠️ 未实现（面板已禁用）|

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

面板里点击热键框直接按组合键即可录制（Win 不在键盘消息的修饰位里，实现上靠 `GetAsyncKeyState` 判定四个修饰键）；命令行用 `--sethotkey win+shift+192` 或 `--sethotkey=ctrl+alt+K`。

## 其它

| 键 | 含义 | 类型 | 默认 | 面板 |
|---|---|---|---|---|
| `fancyzones_excluded_apps` | 排除的进程名，`\r` 分隔 | string | 空 | ✅（每行一个） |
| `use_cursorpos_editor_startupscreen` | 编辑器开在鼠标所在屏 | bool | true | ✅ |
| `fancyzones_overlappingZonesAlgorithm` | 重叠分区判定 0–3 | int | 0 | ✅ |

## 命令行

```powershell
app\FancyZonesTray.exe --get                          # 打印常用项当前值
app\FancyZonesTray.exe --path                         # 只打印配置文件路径
app\FancyZonesTray.exe --set fancyzones_shiftDrag=True
app\FancyZonesTray.exe --set=fancyzones_highlight_opacity=25
app\FancyZonesTray.exe --sethotkey win+shift+192      # 改编辑器热键
app\FancyZonesTray.exe --layouts                      # 列出布局与占用
app\FancyZonesTray.exe --monitors                     # 列出当前显示器
app\FancyZonesTray.exe --apply-layout 主显示器 2      # 把布局套到指定显示器
app\FancyZonesTray.exe --restore-applied              # 从 .bak 回滚 applied-layouts.json
app\FancyZonesTray.exe --settings                     # 打开面板
app\FancyZonesTray.exe --check-update                 # 只检查更新（输出最新版本信息）
app\FancyZonesTray.exe --update                       # 下载并安装可用更新
```

`--set` 的类型推断：能解析成 bool 就写 bool（颜色键除外，始终按字符串），能解析成 int 就写 int，否则写字符串。

`--set 键=值` 与 `--set=键=值` 均可，同一条命令可重复多个 `--set` 依次写入；不在白名单内的键会被拒绝。
