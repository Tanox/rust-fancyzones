# 路线图

## 已完成

- [x] 从 PowerToys 源码单独构建 FancyZones 本体（静态 CRT + LTCG，1.11 MB）
- [x] 托盘宿主：图标、编辑器入口、重启、配置目录、开机自启、退出
- [x] 启动时锁定工作目录，修掉热键找不到编辑器的隐患
- [x] 设置面板：23 个开关 + 高亮色 + 不透明度 + 排除应用
- [x] 设置热加载（依赖本体自带的 FileWatcher，无需重启）
- [x] 命令行 `--get / --set / --settings / --path`
- [x] 自启快捷方式在程序搬目录后自动重建
- [x] 布局列表（只读）：列出自定义布局、结构、占用显示器，双击进编辑器
- [x] 编辑器热键录制：点一下按组合键，写进 `fancyzones_editor_hotkey` 对象，本体立即重注册（已实测 Win+Alt+` 切换后立刻生效，再切回原键同样生效）
- [x] 滚轮误改滑块、焦点自动滚到底部的两个交互问题

## 待做

### 1. 布局切换（写入 `applied-layouts.json`）

需求：在面板里选一个布局，直接套到指定显示器。

难点在数据结构而不是写文件 —— 条目主键是 `device.monitor-instance`（形如 `5&2b41c003&3&UID413957`），分辨率/接口变化后会生成新条目。要正确切换需要：

1. 用 `EnumDisplayDevices` + `EnumDisplaySettings` 自己拼出当前 `monitor-instance`
2. 或在 `applied-layouts.json` 里按 `monitor` + `monitor-number` 做模糊匹配，取最近写入的那条
3. `applied-layout` 里必须带上与目标布局一致的 `type`、`zone-count`、`sensitivity-radius`

写错的后果不是崩溃，而是本体解析失败后回落到默认布局，所以需要先备份再写。

### 2. 热键冲突检测

`RegisterHotKey` 失败只在本体日志里报 error，界面无感知。可以在面板保存前先试注册一次（`RegisterHotKey` + `UnregisterHotKey`）来预判冲突。

### 3. self-contained 发布

编辑器与托盘目前都是框架依赖（需要 .NET 11 桌面运行时）。改成自带运行时体积 +约 100 MB，换来拷到裸机即用。用 `-p:SelfContained=true -p:PublishSingleFile=true` 即可，但要重新走一遍 FancyZonesEditor 的发布流程。

### 4. 多语言

`app\` 里已经保留了 zh-CN / en-US / zh-TW / ja-JP 四套资源，但托盘界面是硬编码中文。要做多语言需要引入 `.resx`。

### 5. 剩余设置项

见 `settings-reference.md` 里标记 ⬜ 的项，主要是布局名标签那组和各类颜色。价值不高，按需补。

## 明确不做

- **不接管布局编辑**：布局的增删改仍交给官方编辑器，重写一遍 canvas/grid 的编辑逻辑没有意义。
- **不修改 PowerToys 源码**：唯一改动是把 `global.json` 的 SDK 版本降到本机已装的 11.0.100（原件备份为 `global.json.orig-backup`），业务代码零改动。
- **不附带安装程序**：解压即用，卸载就是删目录（外加清掉 startup 里的快捷方式）。
