# 路线图

## 已完成

- [x] 从 PowerToys 源码单独构建 FancyZones 本体（静态 CRT + LTCG，1.11 MB）
- [x] 外壳用 **Rust + 原生 Win32** 完整重写（旧 C#/WinForms 版留 `legacy\csharp\` 对照）：单文件约 265 KB，不再需要 .NET 运行时
- [x] 托盘宿主：图标、编辑器入口、重启、配置目录、开机自启、退出
- [x] 启动时锁定工作目录，修掉热键找不到编辑器的隐患
- [x] 设置面板：21 个开关 + 高亮色 + 不透明度 + 排除应用
- [x] 设置热加载（依赖本体自带的 FileWatcher，无需重启）
- [x] 命令行 `--get / --set / --sethotkey / --layouts / --settings / --path`
- [x] 自启快捷方式在程序搬目录后自动重建
- [x] 布局列表（只读）：列出自定义布局、结构、占用显示器，双击进编辑器
- [x] 编辑器热键录制：点一下按组合键，写进 `fancyzones_editor_hotkey` 对象，本体立即重注册（已实测 Win+Alt+` 切换后立刻生效，再切回原键同样生效）
- [x] 布局切换：面板里选布局套到指定显示器，写入 `applied-layouts.json`（`EnumDisplayDevices` 拼 `monitor-instance`，兼容同 `monitor-number` 的旧条目；写前备份 `.bak`、写后回读校验）
- [x] 滚轮误改滑块、焦点自动滚到底部的两个交互问题

## 待做

### 1. 热键冲突检测

`RegisterHotKey` 失败只在本体日志里报 error，界面无感知。可以在面板保存前先试注册一次（`RegisterHotKey` + `UnregisterHotKey`）来预判冲突。

### 2. 编辑器 self-contained 发布

外壳已经不是框架依赖了（Rust 单文件）。剩下的只有本体拉起的布局编辑器仍要 .NET 11 桌面运行时。改成自带运行时体积 +约 100 MB，换来拷到裸机即用；需要在 PowerToys 源码树里重走 `FancyZonesEditor` 的 `-p:SelfContained=true` 发布流程。

### 3. 多语言

`app\` 里已经保留了 zh-CN / en-US / zh-TW / ja-JP 四套本体资源，但托盘与面板文案是硬编码中文（`src\` 里直接写字符串）。要做多语言需要抽一层文案表 + 按 `GetUserDefaultUILanguage` 取值。

### 4. 剩余设置项

见 `settings-reference.md` 里标记 ⬜ 的项，主要是布局名标签那组和各类颜色。价值不高，按需补。

### 5. 面板悬浮提示

C# 版每个开关都有 tooltip，Rust 版未移植（`TOOLTIPS_CLASS` + `TTM_ADDTOOL`）。想要的话在 `ui.rs` 建控件时顺手挂上。

## 明确不做

- **不接管布局编辑**：布局的增删改仍交给官方编辑器，重写一遍 canvas/grid 的编辑逻辑没有意义。
- **不修改 PowerToys 源码**：唯一改动是把 `global.json` 的 SDK 版本降到本机已装的 11.0.100（原件备份为 `global.json.orig-backup`），业务代码零改动。
- **不附带安装程序**：解压即用，卸载就是删目录（外加清掉 startup 里的快捷方式）。
