# 变更日志

本项目所有值得记录的变更都写在这里。格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循[语义化版本](https://semver.org/lang/zh-CN/)。

## [2.0.179] - 2027-01-02

### 新增

- **设置面板跟随系统暗色主题（T-88d 第二刀）**：新增 `src\ui\ui_theme.rs` —— 读 `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme` 判定深浅色（读不到按浅色），产出一份统一调色板（面板 / 分组框 / 卡片 / 输入框底色、描边、分隔线、正文、次要文字、强调色、强调色前景、开关滑块）与三支缓存画刷（面板、分组框、输入框）。**浅色下调色板各值直接取 `GetSysColor`，外观与之前逐像素一致**；主题进程内只检测一次，切换系统主题后重新打开面板生效。
- 自绘部分全部改走调色板：分组框（`ui_group_paint` 的底色/描边/标题/箭头）、自绘开关（轨道、滑块、按下反馈、焦点框、标题与说明）、关于页卡片（底色、描边、分隔线、标题、版本徽标、描述、信息行）、热键框（底色、描边、捕获态强调色、正文与灰字）、颜色块描边。
- 窗口与原生控件的配色也跟随主题：窗口类 `hbrBackground`、`WM_ERASEBKGND` 走面板画刷；`WM_CTLCOLORSTATIC` 返回分组框底色画刷并设正文色（分组框内静态文本、列表表头不再漏白底）；`WM_CTLCOLOREDIT` 设输入框底色与正文色。

### 变更

- `src\ui\ui_about_gdi.rs` 删掉只服务系统色下标的 `Tone` / `text` / `round_rect`（没有调用点后按 dead code 处理），文本绘制统一收敛到 `ui_theme::text(hdc, font, color, …)`。
- `ui_toggle::switch_colors` 返回值由系统色下标改为 `COLORREF` 数值，测试随之改判。
- 新增 `src\ui\ui_theme_tests.rs`（2 例：暗色调色板颜色必须是合法 `COLORREF`、正文明显亮于底色）。
- **范围**：原生按钮 / 下拉 / 列表 / 页签的外观仍由系统主题绘制（深色化需要 uxtheme 未公开入口），本期只保证自绘面与窗口底色/文本配色一致。

## [2.0.178] - 2027-01-02

### 变更

- **整数输入框失焦即纠正（T-88d「校验与提示对齐上游设置页」第一刀）**：上游设置页用 `NumericUpDown`，空值/非数字/越界根本打不进去；本面板是裸 `EDIT`，原来只在保存时静默 `unwrap_or(default).clamp(min, max)`，用户看不出值被改过。现在**失焦就把不合规的输入纠正并写回**：空与非数字回到默认值，越界收到最近的边界（`低`/`高` 分别记方向）。
- **保存与失焦共用一个判定**：新增 `src\ui\ui_int_guard.rs` 的 `interpret(text, min, max, current) -> Fix { value, issue }`，`ui_form_save.rs` 不再自带一份 `parse + unwrap_or + clamp`，两处口径不会再分叉。
- `src\w32.rs` 补 `EN_KILLFOCUS`（0x0700）；`ui_form_events.rs` 在 `ID_INT_BASE` 区间的 `EN_CHANGE` 分支前加失焦分支，纠正后才置脏。
- 新增 `src\ui\ui_int_guard_tests.rs`（3 例：区间内原样通过、空/非数字保留原值、越界收到边界并记方向）。

### 构建

- 自本版起**构建只由 GitHub Actions 工作流产出**，本地不再执行 `build.ps1`；本地只做 `cargo fmt` 等不产物的静态整理，编译/测试/打包/发布全部由 CI 完成。
## [2.0.177] - 2027-01-02

### 变更

- **分组框改自绘 + 分组可折叠（T-88d 第一刀）**：设置面板 13 个分组里除「关于」卡片外的 12 个原来是原生 `BS_GROUPBOX`——点不出通知、也没法自绘。现在每个分组框都被子类化（`SetWindowLongPtrW(GWLP_WNDPROC)`，原过程存进 `GWLP_USERDATA` 原样转回），`WM_PAINT` 全部自己画：底色 + 圆角边框（半径 10）+ 粗体 9pt 标题 + 折叠箭头（▾ 展开 / ▸ 收起）。
- **点标题条折叠**：`WM_LBUTTONUP` 落在标题条（`TITLE_H = 30` 逻辑像素）就切换折叠。折叠状态存在分组窗自身的窗口属性 `FZCollapsed` 里（属性存在即折叠，不分配内存、不写配置、不发通知），只在本面板会话内有效。
- **排版联动**：折叠的分组高度收成标题条，`layout_groups` 与 `row_fill` 统一改走新的 `group_height_logical(group)`；组内控件跟着隐藏，滚动高度与滚动条范围按新高度重算并钳制。
- **为暗色主题留出口**：绘制全部取系统颜色（`COLOR_BTNFACE` / `COLOR_3DSHADOW` / `COLOR_WINDOWTEXT`），且集中在单一绘制函数里，后续换暗色调色板不再动窗口过程。
- 新增 `src\ui\ui_group.rs`（窗口过程、折叠状态、纯函数 `height_for` / `group_index` / `in_title`）、`src\ui\ui_group_paint.rs`（绘制出口，单独成文件保证 `ui_group.rs` 175 行在 G1 上限内）、`src\ui\ui_group_tests.rs`（3 例：折叠高度、id 反查、标题条命中）。`ui_form_build.rs` 建框时挂自绘过程并把控件 id 起点提为 `group::ID_BASE`。
## [2.0.176] - 2027-01-02

### 变更

- **「备份与恢复」从关于页独立成页（T-88g 后半）**：标签页 5 → 6（常规 / 布局 / 外观 / 高级 / 关于 / 备份）。此前备份分组和关于卡片挤在同一页，导出/恢复/打开目录三枚按钮把卡片压到滚动线以下；独立成页后两页都一屏放得下。
- 关于页只留版本、平台、许可与项目主页/许可证入口；`tab_backup` 词条补 10 语言（总量 261 → 262），README 的页签说明同步。
- 分组下标与各控件摆放表不变（备份仍是第 11 组），`RUST_FANCYZONES_TAB` 的可选范围随之扩到 `0..5`。

## [2.0.175] - 2027-01-02

### 新增

- **设置面板搜索框（T-88f 后半）**：底栏「打开配置文件」与「保存并生效」之间加了一条单行搜索框（空框里显示灰色提示「搜索设置…」）。输入即过滤：命中的**分组**留在原页显示，未命中的分组连同组内控件一起隐藏，滚动高度按剩下的分组重算；当前页一条都没命中时自动跳到第一个有命中的页，全都不命中则保持原样（不把面板刷成白板）。
- **可搜的字段**：分组标题、组内每个控件的文字，外加自绘开关的行内说明（说明不写进窗口文字，按控件 id 从词条表补一份，所以搜「高亮」「透明」这类说明里的词也能命中）。
- **不重建控件**：过滤只翻 `visible` 标记与几何，开关状态、热键、颜色、未保存改动一概不碰；清空搜索框即恢复原版面。

### 变更

- `Pane` 增加 `search`/`query` 两个字段（搜索框句柄与已归一化的查询串）；`row_fill` 改为接收「已过滤的分组行」，`ui_form_layout` 的底栏定位拆到新文件 `ui_form_layout_bars.rs`（守住单文件 200 行）。
- 词条新增 `search_placeholder`（10 语言，总量 260 → 261），切语言时用 `EM_SETCUEBANNER` 重设提示。
- 新增 5 个纯函数单测（归一化去空白与转小写、大小写无关命中、分组保留表、行过滤丢空行、整页命中判定）。

## [2.0.174] - 2027-01-02

### 修复

- **CI 的非 Windows 作业整片红**：`src\lib.rs` 的 `mod monitors;` 漏了 `#[cfg(windows)]`（v2.0.164 拆 `monitor_model` 时留下），ubuntu / macOS 上直接 `error[E0433]: cannot find crate windows`，`Check (ubuntu-latest)`、`Check (macos-latest)`、`MSRV`、macOS 构建全线失败。补上门控后三平台均可编译。
- **非 Windows 下的死代码告警**：`store_io_lock.rs` 的写锁互斥量名与取锁预算只在 Windows 上有使用者，Linux 上被 `clippy -D warnings` 判为 dead code，按 `#[cfg(windows)]` / `#[cfg(all(windows, test))]` 收口。

### 新增

- **仓库门禁 G9 跨平台编译**（`scripts\check-repo-gates.ps1`）：本机装了 `x86_64-unknown-linux-gnu` / `x86_64-apple-darwin` 时（`rustup target list --installed`），对这两个目标各跑一次 `cargo check --offline --locked`，未装则记「跳过」。抓的就是「Windows 绿、linux/macOS 红」——漏写 `#[cfg(windows)]` 的模块和只在非 Windows 出现的 dead code 只有真编一次别的目标才看得见。`docs\testing.md` 的门禁说明同步到 G1–G9。

## [2.0.173] - 2027-01-02

### 变更

- **排除应用从多行编辑框改成列表（T-88g 前半）**：原来要在多行文本框里手打 exe 名，现在是一条单列列表（`SysListView32`）+ 右侧「添加应用…」「删除所选」两枚按钮。添加走系统文件选择框（只列 `*.exe`），只取文件名入列（上游同样按进程名匹配），重名不再加；删除按当前选中行。
- **存盘格式不变**：仍写 `fancyzones_excluded_apps` 的 `\r` 分隔字符串，旧配置照旧读得进，`--get` 的 `|` 输出与本体读取端零改动。解析容错 `\r` / `\n` / 混用与空行，序列化统一回 `\r`。
- **顺手清掉不再需要的东西**：多行编辑框是等宽字体 `MONO_FONT_FACE` 与 `ES_MULTILINE`/`ES_AUTOVSCROLL`/`ES_WANTRETURN` 三个样式位的唯一使用者，随控件一起移除；`Metrics` 只剩一条 `font`，`Inputs` 去掉 `edit`，`ID_EDIT` 常量与 `EN_CHANGE` 分支里的特例一并删掉（整数输入框仍走 `ID_INT_BASE` 区间）。
- **布局**：分组高度 152 → 155（高级页内容 634 → 637，仍在一屏内）；列表 400×88，两枚按钮在右侧 412 处上下排，避免把高级页顶到滚动。
- 新词条 `col_app` / `btn_add_app` / `btn_remove_app` 补 10 语言，总量 257 → **260**；`group_excluded` 文案从「每行一个 exe 名」改为「列表里的进程不参与吸附」。
- 新增 `src\ui\ui_excluded_ops.rs`（添加/删除动作）、`src\ui\ui_excluded_pick.rs`（exe 文件对话框）与 `src\ui\ui_form_excluded_tests.rs`（5 例：`\r` 解析、`\n` 与混用、空行与空白、往返、空列表）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **448 passed / 0 failed / 1 ignored**（新增 5 例）、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 449/449、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.173**。
## [2.0.172] - 2027-01-02

### 新增

- **首次打开设置面板的一句话引导（T-88f 前半）**：以前第一次打开面板只有一屏控件，没有任何说明。现在首次打开会弹一次提示，讲清三条主路径——「布局」页套用/新建/编辑分区、拖窗口时按住 Shift 只吸附不改位置、「外观」页调高亮色与不透明度，并提醒改完点「保存」生效。看完把标记写进 `settings.json` 的 `fancyzones_firstRunSeen`，之后不再打扰；写回失败（配置本身读坏时 `save` 会拒绝覆盖）就下次再弹一次，绝不覆盖用户配置。
- **标记不是上游设置项**：`fancyzones_firstRunSeen` 只是面板自己的状态，不进 `settings_keys` 的 `--set` 白名单，也不出现在设置页控件里，避免与上游 48 键对账时多出一项。
- **`RUST_FANCYZONES_NO_FIRST_RUN`**：设为任意值时打开面板不弹引导，截图与自动化脚本用（README 环境变量表已记）。

### 变更

- 新词条 `first_run_hint` 补齐 **10 语言**（简中/繁中/英/日/韩/德/法/西/俄/葡），词条总量 256 → **257**；`tests_tables` 的固定容量与「新键在全部语言存在」断言同步更新。
- 新增 `src\ui\ui_first_run.rs`（判定 + 弹窗 + 写回，38 行）与 `src\ui\ui_first_run_tests.rs`（5 个用例：缺键视为首次、`true` 后不弹、字符串 `"true"` 也认、非法值回落首次、写标记不碰其它键）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **443 passed / 0 failed / 1 ignored**（新增 5 例）、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 444/444、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.172**。
## [2.0.171] - 2027-01-02

### 变更

- **`src` 平铺目录收拢（T-92 最后一项）**：`src\` 根原来平铺 180 个 `.rs`，其中 63 个 `editor_*.rs`、45 个 `ui_*.rs` 与核心、托盘、平台层混在一起。现在分到 `src\editor\`（原生布局编辑器子模块）与 `src\ui\`（设置面板子模块），根目录只剩 72 个文件。用 `git mv` 移动，git 历史按重命名追踪。
- **模块根不变、只改 `#[path]`**：`src\editor.rs` 与 `src\ui.rs` 仍留在根目录作模块根，各自的 `#[path = "editor_x.rs"]` 改成 `#[path = "editor/editor_x.rs"]`（ui 同理），共 107 处；`src\lib.rs` 的 `mod editor_templates` 补上 `#[path = "editor/editor_templates.rs"]`（它原本靠「模块名 = 文件名」自动发现，移动后必须显式声明）。
- **子目录内部引用不动**：`src\editor\` / `src\ui\` 之间互相 `#[path = "editor_data_cells.rs"]` 这类同目录引用保持原样——`#[path]` 是相对声明所在文件的目录，移动后仍然成立；G4 门禁复跑确认 **266 处 `#[path]` 全部存在**。
- 文档同步：`AGENTS.md` 目录表新增 `src\editor\` + `src\ui\` 分层行并把两处旧路径改掉，`docs\architecture.md` 的 `editor*.rs` / `ui.rs` 两行改为新路径。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **438 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（G4：266 处 `#[path]` 全部存在）、`check-test-parity` 439/439、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.171**。
## [2.0.170] - 2027-01-02

### 变更

- **`Form` 拆分收尾：`Form` 从 46 字段降到 8 字段（T-92 结构收拢完成）**。本版再把两组抽出去：`Rows`（`groups`/`group_defs`/`placements`——布局、滚动、重译三条路径都按这张表走，三者必须一一对应）与 `Data`（`store`/`dirty`/`color`——配置内存态与脏标记），并把 `btn_apply`、`tip` 归入既有的 `Controls`。最终 `Form` 只剩 8 个字段：`hwnd`、`metrics`、`data`、`pane`、`rows`、`collections`、`inputs`、`controls`，`src\ui_form_state.rs` 192 行。
- **`ui_form_save.rs` 拆出 `restyle()`**：字段改名后该文件 204 行（G1 上限 200），把「字体随 DPI 重建」（含旧句柄释放）搬到新文件 `src\ui_form_restyle.rs`（62 行），`ui_form_save.rs` 降到 152 行；两处各自裁剪不再使用的导入（`Foundation::*`、`Graphics::Gdi::*`、`HOTKEY` 的 `hotkey_state`、`ui_open` 的 `Foundation::*`）。
- **链式访问的收尾**：机械改名漏掉「`self` 换行后接 `.字段`」这类 method-chain 写法（`ui_form_appearance`/`ui_form_reload`/`ui_form_save` 共 4 处），用「`self` + 换行 + `.字段`」单独一条正则补齐；`ui_open` 的构造点残留 `color,` 与多余空行一并清掉。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **438 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（`ui.rs` 168 行、`ui_form_state.rs` 192 行、`ui_form_save.rs` 152 行、`ui_form_restyle.rs` 62 行）、`check-test-parity` 439/439、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.170**。
## [2.0.169] - 2027-01-02

### 变更

- **`Form` 拆分第五刀：控件集合与数据集合收进 `Collections`（T-92 结构收拢）**：10 个 `Vec` 字段（29 个自绘开关、2 个枚举下拉、热键行、颜色行、整数行、文案登记表、布局列表灰显标记，以及布局/显示器/备份三份数据）——它们的共性是「建控件时 push、保存或重译时整体遍历」，散着放就要在 5 处各自记得同步。`ui_form_state.rs` 新增 `Collections` + `empty()`，`Form` 字段 23 → 14。
- **文案登记表加 `push_label()` 助手**：原来「登记一条词条键 + 句柄」写成三行链式调用（`self.collections` / `.labels` / `.push((..))`），`ui_form_panes`、`ui_form_appearance`、`ui_form_build` 里共 7 处，收成 `self.collections.push_label(key, hwnd)` 一行；`Form` 的 `retranslate()` 遍历逻辑不变。
- **`ui_form_panes.rs` 再拆一次**：本版改名后该文件 204 行（G1 上限 200），把「排除应用」多行输入区（`build_excluded`，44 行）搬到新文件 `src\ui_form_excluded.rs`（54 行），`ui_form_panes.rs` 降到 161 行，`ui.rs` 增加 `mod form_excluded`。
- `ui_form_save.rs` 同时压到 200 行以内（`captured` 的热键快照先绑 `let hotkeys = &self.collections.hotkeys;` 再迭代）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **438 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（`ui.rs` 171 行、`ui_form_state.rs` 155 行、`ui_form_panes.rs` 161 行、`ui_form_excluded.rs` 54 行）、`check-test-parity` 439/439、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.169**。
## [2.0.168] - 2027-01-02

### 变更

- **`Form` 拆分第四刀：输入类控件收进 `Inputs`（T-92 结构收拢）**：`edit`（排除应用多行框）、`track`/`track_value`（不透明度滑块与数值）、`swatch`（颜色预览）、`list`/`monitor_list`/`lang_combo`/`backup_list`（布局列表、目标显示器、界面语言、备份列表）共 8 枚句柄——它们的共性不是「都是控件」，而是都被同一个「保存时从控件读回值 / 重译时改文案 / 布局时按页搬位置」的循环处理，散在字段表里每加一个输入控件就要在四处补一遍。`ui_form_state.rs` 新增 `Inputs` + `Inputs::empty()`，`Form` 字段 30 → 23。
- **只改 `ui_*.rs` 的收窄策略奏效**：上一版动作型控件同名句柄在 `Editor` 里也有，本版改为只替换 `ui_*.rs`（并跳过 `ui_form_state.rs`/`ui_about.rs`），再靠 `cargo check` 找出构造点残留的 `lang_combo` 初始化并清掉，一次编译通过、没有误伤编辑器。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **438 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（`ui.rs` 180 行、`ui_form_state.rs` 113 行）、`check-test-parity` 439/439、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.168**。
## [2.0.167] - 2027-01-02

### 变更

- **`Form` 拆分第三刀：动作型控件收进 `Controls`（T-92 结构收拢）**：`btn_save`、`btn_close`、`btn_open`、`btn_update`、`autostart_box`、`btn_export_backup`、`btn_restore_backup`、`btn_open_backup_dir` 八枚句柄的共同点被 `restyle()` 用到了——统一换字体、统一判空、拖拽时统一灰显，散在字段表里每加一枚按钮就要回来补一遍。`ui_form_state.rs` 新增 `Controls` + `Controls::empty()`（句柄由 `build()` 回填），`Form` 字段 37 → 30。
- **改名范围收窄踩坑**：同一批字段名在编译器 `Editor` 里也有（`editor_ui_controls`/`editor_ui_layout` 的 `self.btn_close` 等 8 处），机械替换一次过界，改为按 `editor*.rs` 回退并复跑 `cargo check` 收口。
- **`ui_tooltip.rs` 拆到 200 行以内**：本版字段改名让若干行变长，`ui_tooltip.rs` 被 rustfmt 展开到 205 行（G1 上限 200）。把 29 条「设置键 → tooltip 词条键」对照表连同 `tip_key()` 抽到新文件 `src\ui_tooltip_tips.rs`（65 行），`ui_tooltip.rs` 降到 145 行；`tip_key` 改 `pub(crate)` 再 `pub(crate) use` 转出，`ui_toggle_keys.rs` 的 `tooltip::tip_key(...)` 调用点不变，测试用 `#[cfg(test)] use tips::TIPS`。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **438 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（`ui_form_state.rs` 96 行、`ui_tooltip.rs` 145 行、`ui_tooltip_tips.rs` 65 行）、`check-test-parity` 439/439、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.167**。
## [2.0.166] - 2027-01-02

### 变更

- **`Form` 拆分第二刀：字体与度量收进 `Metrics`（T-92 结构收拢）**：`dpi`、`scale`、`font`、`mono` 四个字段总是一起用——改 DPI 却漏换字体、排版用 `scale` 而建控件用 `dpi` 这类错配，靠字段表本身约束不住。`ui_form_state.rs` 新增 `Metrics`（`new(dpi)` 里按 96 基准算 `scale`、按 9pt 建正文/等宽两条字体），`Form` 字段 40 → 37。
- **改名一次到底**：`ui.rs` 的字段与 `HFONT` 导入一起去掉；`ui_open.rs` 构造点改 `metrics: state::Metrics::new(dpi)`（局部 `dpi` 仍供窗口尺寸计算，原有 `p::font` 两行删除）；12 个 `ui_*.rs` 的 `self.<字段>` / `form.<字段>` 改成 `self.metrics.<字段>`；`ui_about.rs` 的 `impl AboutState` 自己有 `dpi`，该文件整体跳过。
- `ui_form_state.rs` 55 行、`ui.rs` 193 行，仍在 G1 单文件 200 行以内。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **438 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 439/439、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.166**。
## [2.0.165] - 2027-01-02

### 变更

- **`Form` 50 字段拆分第一刀（T-92 结构收拢）**：设置面板的 `Form` 字段间彼此无约束，46 个平坦字段里「滚动容器 + 页签」这一组 7 个状态一直是同一坨（内容高、可视高、当前页、每页滚动位置），任一处漏改就会让滚动条与页签脱节。新增 `src\ui_form_state.rs`（`Pane`：`scroll`/`tab`/`tab_index`/`tab_scroll`/`scroll_y`/`content_h`/`view_h`，配 `Pane::new(scroll, pages)`），`Form` 字段 46 → 40，取值路径改为 `self.pane.*`。
- **构造点与改名一次做完**：`ui_open.rs` 唯一的 `Form { … }` 字面量改用 `pane:` 块（`RUST_FANCYZONES_TAB` 初始页覆盖仍在 `Pane::new` 之后设置）；19 个 `ui_*.rs` 里 64 处 `self.<字段>` / `form.<字段>` 收拢成 `self.pane.<字段>` / `form.pane.<字段>`，方法归属不变（仍各自 `impl Form`），`ui_form_state.rs` 24 行。
- 剩下四组（字体/度量、控件句柄、列表与集合、备份与恢复）留待后续版本按同一口径继续拆。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **438 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（`ui_form_state.rs` 24 行）、`check-test-parity` 439/439、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.165**。
## [2.0.164] - 2027-01-02

### 变更

- **显示器与 DPI 模型迁到中性模块（T-92 依赖倒置剩余部分）**：新增 `src\monitor_model.rs`，只放数据与纯换算——`Monitor`（身份/标签）、`MonitorGeom`（`HMONITOR` + 工作区 + DPI）、`dpi_scale`/`scaled`。本体（`fzcore\`）与外壳（面板、卡片编辑器、命令行）现在都依赖它，不再「本体反过来 import 外壳 UI 模块」。
- **原路径全部保留 `pub use` 桥**：`crate::monitors::Monitor`、`crate::fzcore::monitor::MonitorGeom`、`crate::draw_util::{dpi_scale, scaled}` 照旧可用，调用点一处未改；`monitors.rs` 只留 Win32 枚举（`EnumDisplayMonitors`/`EnumDisplayDevices`）、`fzcore\monitor.rs` 只留几何查询与缓存。
- **补推 v2.0.163 漏掉的三个文件**：`v2.0.163` 的提交白名单没包含 `.github\workflows\build.yml`、`docs\ci-loop.md`、`scripts\ci-loop-poll.mjs`，导致 MSRV 作业当时没真正进到远端；本版把这三个文件一并提交，并把它们加进 `push2.ps1` 的白名单，避免再漏。
- 新增 2 个单测（`monitor_model::tests`：DPI 基准换算、`identity`/`label` 规则）。`draw_util` 里同名的 DPI 用例已删，避免两处重复。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **438 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（`monitor_model.rs` 94 行）、`check-test-parity` 439/439、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.164**。


### 变更

- **MSRV 守卫落地（T-92）**：`Cargo.toml` 的 `rust-version = "1.88"` 此前无人验证。`.github/workflows/build.yml` 新增 `msrv` 作业：从 `Cargo.toml` 读出 `rust-version` → 用该工具链装 Rust → `cargo check --locked --all-targets`。工具链版本从清单里取，升级 MSRV 时不用再改 workflow。
- **`msrv` 进必选作业**：`release` 的 `needs` 加入 `msrv`（与 `audit` 同级），MSRV 破线会直接拦住发布；`docs\ci-loop.md` 的必选作业表与 `scripts\ci-loop-poll.mjs` 的 `REQUIRED_JOBS` 同步加入 `MSRV (rust-version from Cargo.toml)`。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.163**。
- 工作流 YAML 用 `yaml.safe_load` 解析通过：作业序列 `version, check, audit, msrv, check-macos, build, build-macos, release, attach-macos`，`release.needs = [version, check, build, audit, msrv]`。
- 真实执行结果在推送后的 GitHub Actions 运行上核验（本机无 1.88 工具链）。


### 变更

- **第十九批 `unsafe` 契约注释（24 处，T-92 该项收尾）**：`editor_cards_paint.rs` 5、`editor_preview.rs` 5、`ui_tooltip.rs` 5、`tray.rs` 3、`tray_wnd.rs` 3、`ui_form_panes.rs` 1、`update\archive.rs` 1、`tray_warning_paint.rs` 1。这一批的文件大多已顶到 G1 的单文件 200 行上限，注释落位因此按文件分别处理：行数还有空余的（`archive`/`tray_warning_paint`/`tray_wnd`）用标准 `// SAFETY:` 前置行或 `# Safety` 段；已经满行的（`editor_cards_paint`/`editor_preview`/`ui_tooltip`/`tray`/`ui_form_panes`）把注释放在 `unsafe {` 块内首语句的行尾，既不增行也不脱离代码。
- **`tray_warning_paint.rs` 修掉一处重复的 `# Safety` 段**（`anchor` 的文档此前被重复写入两遍），并把「保留 `unsafe` 仅为统一签名」的措辞理顺。
- **T-92「`unsafe` 契约注释补齐」覆盖完成**：`src` 根与 `src\update\` 的 `unsafe` 全部带注释，逐文件计数 `unsafe` 数 = 注释数；`src\macos\`（63 处）本机不编译，按既定口径暂缓。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（最大文件仍 ≤200 行）、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.162**。


### 变更

- **第十八批 `unsafe` 契约注释（35 处）**：`editor_canvas_ui.rs` 2 与 `editor_grid_ui.rs` 2（拖拽期间的 `SetCapture`/`ReleaseCapture` 由系统在失焦时释放、不接管所有权）、`ui_form_save.rs` 2（`SetWindowTextW` 只拷贝本帧宽串；换下的旧字体句柄各释放一次）、`update_ui.rs` 2（`GetForegroundWindow` 失败按无所有者处理；后台线程只把窗口句柄还原成整数投递）、`editor_hotkey.rs` 4（界面定位不接管句柄、同步热键文本的宽串存活、`GetWindowTextLengthW`/`GetWindowTextW` 的缓冲容量）、`editor_ui_layout.rs` 8（`place` 定位、客户区出参、旧字体释放、`lparam` 指向的 `RECT` 单次拷贝、`SystemParametersInfoW` 出参、两条 `GetSystemMetrics` 纯查询）、`ui_form_layout.rs` 7（客户区出参、标签/按钮/分组/placement 四类定位、两处隐藏不可见控件）、`ui_open.rs` 8（已存在面板的显示与置前、两处 `CreateWindowExW` 宽串、`Form` 裸指针交接与 `WM_DESTROY` 回收、滑块子类化的旧过程搬运、`window_rect` 定位、`IsDialogMessageW` 只读 `MSG`）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.161**。


### 变更

- **第十七批 `unsafe` 契约注释（33 处）**：`ui_open_size.rs` 2（把原来一处合并注释拆成三条，逐调用注明「不接收指针 / 出参是本帧 `RECT`」）、`editor.rs` 1（`GetLastError` 必须紧跟 `CreateMutexW` 读）、`editor_cards_keys.rs` 1（`GetNextDlgTabItem` 空父窗口返回 NULL）、`editor_grid_divider.rs` 2（`SetCapture`/`ReleaseCapture` 由系统自动释放、不接管所有权）、`tray_menu.rs` 2（弹出菜单独占 + `TrackPopupMenu` 后 `DestroyMenu` 一次、菜单项文本是当场 `p::wide` 局部量）、`ui_form_window.rs` 1（`form_proc` 的 `# Safety`）、`ui_tabs.rs` 1（`SetFocus` 到页签控件）、`editor_cards_window.rs` 6（`cards_proc` 的 `# Safety`、`BeginPaint`/`EndPaint` 配对、离屏 `BitBlt`、`CreateWindowExW` 宽串、`GWLP_USERDATA` 交接与 `WM_DESTROY` 回收一次）、`editor_cards_input.rs` 7（`GetParent` 空句柄兜底、`SendMessageW` 整数入参、`GetClientRect` 出参、`SetFocus`、系统光标资源只借用、`GetScrollInfo` 的 `cb_size`）、`cli_tests.rs` 2（`RegisterHotKey`/`UnregisterHotKey` 同 id 同线程配对，注册失败跳过断言）、`editor_backbuffer_tests.rs` 4（参考 DC 创建失败由断言暴露、未选位图的 DC 可一次释放）、`store_io_lock.rs` 4（互斥量宽串存活区间、超时分支只 `CloseHandle` 不 `ReleaseMutex`、`Drop` 里先释放再关闭）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.160**。


### 变更

- **第十五批 `unsafe` 契约注释（32 处）**：`draw_util.rs` 6（`CreatePen`/`CreateSolidBrush` 失败返 NULL 由调用方跳过、进程级 GDI 缓存只借用不释放、`round_rect_colors`/`fill_solid`/`frame_solid`/`solid` 四个 `unsafe fn` 补 `# Safety` 写明 DC 有效性与「选进 DC 的刷必须先选回再删」）、`editor_cards.rs` 4（`SetScrollInfo` 的 `cb_size` 与只读借用、`GWLP_USERDATA` 只由 `WM_CREATE` 写入 `WM_DESTROY` 回收一次、`RegisterClassExW` 的宽串存活区间与 `extern "system"` 签名）、`update\http_win.rs` 9（WinHTTP 全链：三个宽串活到调用返回、失败 NULL 交给 `Handle` 报错、`AddRequestHeaders` 按切片长度不带 NUL、读数据缓冲容量与 `available` 的关系）、`editor_paint.rs` 7（`GetClientRect` 出参、离屏 `BitBlt` 只在本次调用内读矩形、系统色刷不得删除、自建刷未选入 DC 故可立即释放）、`ui_about_paint.rs` 6（`about_proc` 的 `# Safety` 与 `GWLP_USERDATA` 契约、`BeginPaint`/`EndPaint` 必须同属一个 `WM_PAINT`、`SetWindowRgn` 交出区域所有权）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.159**。


### 变更

- **第十四批 `unsafe` 契约注释（16 处）**：`monitors.rs` 3（`EnumDisplayMonitors` 回调 `# Safety` 与 `&mut handles` 裸指针、`MONITORINFOEXW` 的 `cbSize`）、`editor_backbuffer.rs` 2（建内存 DC/位图的失败兜底、释放必须先选回原位图再删）、`editor_cards_api.rs` 1（`SetFocus` 判空后调）、`editor_ui.rs` 1（`editor_proc` 的 `# Safety`）、`editor_ui_controls.rs` 1（窗口类结构体与类名宽串）、`editor_ui_run.rs` 1（模块句柄与消息循环同线程）、`entry.rs` 1（单实例互斥量：宽串活动区间 + `GetLastError` 必须紧邻）、`update_apply.rs` 1（失败回执异步投递不接管所有权）、`ui_form_appearance.rs` 1 与 `ui_form_fields.rs` 2（色块 `Box::into_raw` 交接、`SetWindowTextW` 只拷贝）、`ui_form_build.rs` 1（分组框压 Z 序）、`ui_form_rows.rs` 1（滑杆数值文本）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.158**。


### 变更

- **第十三批 `unsafe` 契约注释（17 处）**：`tray_warning.rs` 2（气泡创建时的实例句柄与宽串、`bubble_proc` 的 `# Safety`）、`ui_about.rs` 4（`release` 只删自建字体/图标且可重复调用、`create` 的 `Box::into_raw` 交接、`restyle`/`retranslate` 判空后只读写字段）、`ui_form_events.rs` 2（`handle_command` 的 `wparam` 位域约定、`handle_notify` 的 `lparam` 必须是 `NMHDR` 指针）、`ui_toggle.rs` 5（四处整数状态位读写、`paint` 的 `# Safety` 与 `DRAWITEMSTRUCT` 来源）、`update_progress.rs` 2（进度窗口过程 `# Safety`、`open` 的实例句柄与宽串）、`update\signature.rs` 2（CryptoAPI 句柄按「哈希 → 密钥 → 上下文」销毁、验签缓冲区由调用方持有）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.157**。


### 变更

- **第十二批 `unsafe` 契约注释（17 处）**：`icon.rs` 4（本进程 exe 模块句柄、`MAKEINTRESOURCEW(1)` 低地址整数当指针、`pixels` 长度与 `size×size` 一致、`build_hicon` 的 `# Safety` 与 `HICON` 归属）、`shortcut.rs` 4（托盘主线程一次性 STA 初始化不配对释放、`with_link` 的 COM 接口 `Release` 归属、两处闭包里的宽串生命周期与 1024 缓冲上限）、`tray_actions.rs` 3（三处 `Shell_NotifyIconW` 删除同一 `nid` 并立刻清 `added`、销毁时 `DestroyIcon` 只释放自建句柄）、`ui_hotkey.rs` 3（`GWLP_USERDATA` 指针生命周期与窗口一致、`GetAsyncKeyState` 高位读法、`hotkey_proc` 的 `# Safety`）、`ui_scroll.rs` 3（`scroll_proc` / `wheel_child` / `track_proc` 三个 `# Safety`：谁持有 `Form`、只做系统查询）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.156**。


### 变更

- **第十一批 `unsafe` 契约注释（17 处）**：`hotkey_probe.rs` 3（试注册/注销的全局热键 id 是本模块私有，测试用例同 id 注销）、`w32_types.rs` 4（四个 `Default` 的 `mem::zeroed`：`repr(C)` 全整数字段全 0 有效）、`w32.rs` 3（`send`/`post`/`invalidate` 三个薄封装：句柄失效返回 0、失败被忽略）、`tray_warning_paint.rs` 4（`anchor`/`create_button`/`erase_background`/`paint` 四个 `unsafe fn` 补 `# Safety`：谁提供 HDC、`Bubble` 借用独占）、`update\http_win_net.rs` 3（`GetLastError` 必须紧邻失败调用、`Drop` 里句柄只关一次、`WinHttpQueryHeaders` 的长度与本栈帧缓冲）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.155**。


### 变更

- **第十批 `unsafe` 契约注释（16 处）**：`editor.rs` 2（编辑器单实例互斥量：宽串活动区间 + `GetLastError` 必须紧邻读）、`editor_commands.rs` 3（同步 `WM_CLOSE`、两处 `EnableWindow` 只切可用状态）、`editor_commands_save.rs` 2（`GetWindowTextLengthW` 先量长度、`GetWindowTextW` 的缓冲容量与 `max(0)` 切片）、`backup_time.rs` 1（`GetLocalTime` 按值返回）、`ui_widgets.rs` 1（本进程 exe 模块句柄由系统持有）、`ui_form_reload.rs` 1（布尔当整数写 `GWLP_USERDATA`，与 `ui_toggle` 同一约定）、`tray_menu_lang.rs` 1（子菜单所有权交给父菜单）、`ui_form_hotkey_field.rs` 1（`Box::into_raw` 交接，`WM_DESTROY` 回收一次）、`editor_default_menu.rs` 1（弹出菜单在 `TrackPopupMenu` 收尾销毁）、`ui_backup_dialog.rs` 3（`CoInitializeEx` 的 `S_OK`/`S_FALSE` 配对语义、`CoUninitialize` 只在 `S_OK` 时调、`SHCreateItemFromParsingName` 的路径宽串与 COM 接口归属）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.154**。


### 变更

- **第九批 `unsafe` 契约注释（16 处，转向 `src` 根与 `update\`）**：`update\install_win_wait.rs` 1（`PROCESS_SYNCHRONIZE` 等待退出，句柄同块关闭）、`ui_open_size.rs` 3（`GetSystemMetrics` 与 `SystemParametersInfoW` 的 `RECT` 出参）、`ui_classes.rs` 1（`WNDCLASSEXW`/`WNDCLASSW` 全在栈上、类名宽串活到注册返回）、`ui_swatch.rs` 2（`GWLP_USERDATA` 指针由创建方 `Box::into_raw` 放入 + `swatch_proc` 的 `# Safety`）、`ui_form_color.rs` 1（`CHOOSECOLORW` 在本栈帧）、`ui_about_gdi.rs` 3（`measure`/`text`/`round_rect` 三个 `unsafe fn` 补 `# Safety`：DC 与字体句柄归调用方）、`editor_cards_keys.rs` 3（父窗口 / 下一个 Tab 项 / `SetFocus`）、`ui_form_layout_paint.rs` 2（只标脏重画、`SCROLLINFO` 副本）。
  - 口径不变：`unsafe fn` 用 `/// # Safety` 写调用方义务，`unsafe { }` 用行内 `// SAFETY:` 写此刻为何满足前提；不复述代码。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.153**。
- `fzcore\` 余 41 处不再变动；本轮起转补 `src` 根与 `update\`（余量足，单批可塞十几处而不触 200 行上限）。


### 变更

- **第八批 `unsafe` 契约注释（12 处）**：`window_move.rs` 3（`GetWindowRect` 出参在本栈帧、DWM 扩展边框、`WS_SIZEBOX` 读样式位）、`probe_window.rs` 1（探针窗口唯一一次 `DestroyWindow`）、`find_mouse_session.rs` 1（`GetTickCount64` 无指针）、`overlay_render.rs` 1（画刷同块创建/释放、字体由缓存持有）、`watch_event.rs` 3（`PostMessageW` 投递主窗口、`FindFirstChangeNotificationW` 的宽串与句柄所有权、线程体内 `CloseHandle` 只关一次）、`rotation_preview.rs` 2（`SetTimer`/`KillTimer` 只操作本模块定时器 id）、`new_window.rs` 1（WinEvent 回调里 `PostMessageW` 不接管所有权）。
  - 口径不变：`unsafe fn` 用 `/// # Safety` 写调用方义务，`unsafe { }` 用行内 `// SAFETY:` 写此刻为何满足前提；不复述代码。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.152**。
- `fzcore\` 未补 `unsafe` 由 53 降到 **41 处**。


### 变更

- **第七批 `unsafe` 契约注释（17 处）**：`commands_cycle.rs` 3（顶层窗口枚举后的存活查询、`GetForegroundWindow`、`SetForegroundWindow`）、`find_mouse_icon.rs` 1（系统光标句柄只借用不接管）、`app_history_remove.rs` 1（`IsWindowVisible` 对任意句柄只返回布尔）、`drag_tabs.rs` 2（样式位与属主句柄查询）、`desktop_reg.rs` 1（注册表宽串活到调用返回、键句柄同块 `RegCloseKey`、输出缓冲按查询长度重分配）、`overlay_present.rs` 1（覆盖层只读可见性与几何）、`window_corner.rs` 2（DWM 圆角偏好读出参在本栈帧）、`layout_label.rs` 1（静态 `Mutex` 存纯数据，解锁后使用）、`keyboard_match.rs` 1、`overlay_preview.rs` 3（`paint_preview` 的 DC 来源 + `paint_outlines` / `paint_badge` 两个 `unsafe fn` 补 `# Safety`）、`probe_window_win.rs` 1（`probe_proc` 内 `DefWindowProcW` 交回默认过程）。
  - 口径不变：`unsafe fn` 用 `/// # Safety` 写调用方义务，`unsafe { }` 用行内 `// SAFETY:` 写此刻为何满足前提；不复述代码。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.151**。
- `fzcore\` 未补 `unsafe` 由 74 降到 **53 处**。

## [2.0.150] - 2027-01-02

### 变更

- **第六批 `unsafe` 契约注释（16 处）**：`window_props.rs` 3（窗口属性的宽串生命周期与「存的是整数图元不是指针」）、`window_state.rs` 3（`write_exstyle` 的 `# Safety` + 分层属性读写两块）、`desktop.rs` 3（`GetTickCount64`、`CreateInstance` 的 COM 类厂、`IsWindowOnCurrentVirtualDesktop`）、`probe_find_mouse.rs` 3（两次 `GetGuiResources` 与 `GetLastInputInfo`）、`drag_mouse.rs` 4（`mouse_proc` 的 `# Safety`、`PostMessageW`、钩子安装与卸载）。
  - `drag_mouse::mouse_proc` 的 `# Safety` 明确写了 `lparam.0 == 0` 时没有 `MSLLHOOKSTRUCT` 可读，所以先判空再解引用。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.150**（1,084,928 字节）。
## [2.0.149] - 2027-01-02

### 修复

- **`store_io_tests` 偶发 `Timeout`（写互斥量跨进程抢锁）**：`src\store_io_lock.rs` 的跨进程互斥量名固定为 `Local\FancyZonesConfigWrite`，测试进程与本机真实托盘/本体抢同一把锁；并行用例（`concurrent_writes_leave_consistent_content`、`replace_verified_keeps_public_signature_on_nested_call`）在机器负载高时会被 `WaitForSingleObject(.., 5000)` 判成超时，`unwrap()` 直接 panic。本机实测约每 4–7 轮全量测试复现一次，panic 原文为 `called Result::unwrap() on an Err value: Timeout`。
  - 修法：`#[cfg(test)]` 下互斥量名追加进程号（`… .test.<pid>`），测试进程独占一把锁，与真实实例隔离；生产路径仍是同一个全局名字，跨进程互斥语义不变。
  - 根因不止一处：持锁区间里含 `stage`（写临时文件）+ `sync_all` + 回读 + `fs::copy` 四段 IO，重载机器上单个持锁线程就能耗掉数秒，其它等待者会被 5 秒预算判成超时；而两条测试等待预算（2 秒 / 10 秒）比生产超时还短，超时先于结论落地，失败只报 `Timeout`。
  - 因此同时收口预算：`#[cfg(test)]` 取锁预算 60 秒（生产仍 5 秒，托盘/面板不能因另一实例卡住而无响应）；`write_lock_is_reentrant_within_same_thread` 与 `replace_verified_keeps_public_signature_on_nested_call` 的「子线程应能进入」断言从 2 秒 / 10 秒提到 120 秒，并注明这是「证明不死锁的上限」而不是性能阈值。

### 验证

- 本机：`cargo test --lib` 连跑 **11 轮 0 失败**（修复前约 4–8 轮内必现一次）；fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.149**（1,084,928 字节）。
## [2.0.148] - 2027-01-02

### 变更

- **第五批 `unsafe` 契约注释（17 处）**：`elevation.rs` 5（`# Safety` 1 + 令牌/进程句柄 4 块）、`monitor.rs` 5（`collect` 回调的 `# Safety`、`describe` 的三个结构体与 `GetDpiForMonitor`、`EnumDisplayMonitors` 的 `&mut handles`、`of_window` / `of_point` 的 `MONITOR_DEFAULTTONEAREST`）、`overlay_paint.rs` 7（窗口类注册、`overlay_proc`、`paint` / `compose_and_blit` / `surface_for` / `free_surface` / `free_surface_locked` 的内存位图与缓存锁契约）。
  - `overlay_paint` 的 5 个 `unsafe fn` 全部补 `# Safety`：谁调用（`WM_PAINT` 分支 / 注册窗口过程）、HDC 归谁所有（`SURFACES` 缓存）、锁是否已持有（`free_surface_locked`）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.148**（1,084,928 字节）。
## [2.0.147] - 2027-01-02

### 变更

- **第四批 `unsafe` 契约注释（17 处）**：挑体积小、行数余量足的模块先补，避免为了塞注释去拆文件。
  - 回调与钩子：`win_event_hook.rs` 1（`win_event_proc` 的 `# Safety`，指针是 `SetWinEventHook` 唯一调用方给的）；
  - GDI：`find_mouse_cursor_icon.rs` 1（两张位图即时释放、`CreateIconIndirect` 复制、`HCURSOR` 所有权归调用方）、`layout_label_paint.rs` 2（`measure` / `paint` 的 `# Safety`，都要求 `hwnd` 在绘制期内存活）；
  - 句柄与计时器：`find_mouse_screen_dc.rs` 2（`GetDC(None)` 与 `release` 的 `swap(0)` 只归还一次）、`find_mouse_timer.rs` 2、`flash.rs` 2（三个计时器都是「本进程主窗口 + 回调 `None`」）；
  - 窗口属性与查询：`window_tabs.rs` 2（`PCWSTR` 在本栈帧、存的是整数图元）、`app_id.rs` 1（COM 接口 + `PROPVARIANT` 释放 + 256 u16 缓冲）、`app_reapply.rs` 1、`rotation_outlines.rs` 1（`HMONITOR` 只当标识）、`window_place.rs` 1（`length` 已填、放置标志不抢焦点）；
  - 其他：`app_watch_parent.rs` 1（父进程句柄同线程关闭）、`com.rs` 1（`CoInitializeEx(None, …)` 无指针入参）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` 438/438、`probe-t33` 22/22、`probe-t39` 16/16、`build.ps1 -NoRestart` 产出 **2.0.147**（1,084,928 字节）。
## [2.0.146] - 2027-01-02

### 变更

- **第三批 `unsafe` 契约注释（14 处）**：`system_theme.rs` 3（注册表读 DWORD 的宽串与 `size` 初值、`HIGHCONTRASTW.cbSize`、三个 `GetSysColor` 合并为一个 `unsafe` 块共用一条 SAFETY）、`probe_window_win.rs` 4（`unsafe extern "system" fn probe_proc` 补 `# Safety` + 类注册/建窗/`SetWindowPos` 三块）、`layout_label_win.rs` 4（同上，布局名标签窗口）。
- 顺手合并重复的 `unsafe`：`system_theme::high_contrast_colors` 里原先三次 `unsafe { GetSysColor(...) }` 变成一次取三元组，三条同构注释压成一条——这类「只查询、无指针、无需释放」的调用不需要各自背一条注释。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` **438/438**、`probe-t33` **22/22**、`probe-t39` **16/16**、`build.ps1 -NoRestart` 产出 **2.0.146**（1,084,928 字节）。
## [2.0.145] - 2027-01-02

### 变更

- **寻找鼠标指针的 GDI 侧 20 处 `unsafe` 补 `.SAFETY` / `# Safety` 契约**（T-92「unsafe 注释补齐」第二批）：`find_mouse_cursor.rs` 6（系统光标替换的句柄所有权交接、`GetIconInfo` 位图释放、`CURSORINFO` 的 `cbSize`）、`find_mouse_icon_capture.rs` 5（三个 `unsafe fn` 补 `# Safety` 调用约定 + 内联 `metrics_of` 调用点）、`find_mouse_canvas.rs` 5（`unsafe impl Send` 只满足静态 `Mutex` 约束、DIB 指针的可读长度与生命周期、`Drop` 里「先还原旧对象再删位图与 DC」）、`probe_canvas.rs` 4（同上，采样下标已做边界校验）。
- 两类写法分开：`unsafe fn` 用 `/// # Safety` 写调用方义务（谁保证句柄有效、所有权归谁），`unsafe { }` 用行内 `// SAFETY:` 写「为什么此刻满足前提」。四个文件补完后 164 / 147 / 125 / 127 行，均未破 200 行铁律。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**、`check-test-parity` **438/438**、`probe-t33` **22/22**、`probe-t39` **16/16**、`build.ps1 -NoRestart` 产出 **2.0.145**（1,084,928 字节）。
## [2.0.144] - 2027-01-02

### 变更

- **`platform\` 目录的 `unsafe` 全部补上 `// SAFETY:` 契约注释**（T-92「unsafe 注释补齐」的第一批）：此前全仓库 461 处 `unsafe` 只有 3 处带 SAFETY 说明，`src\platform\` 这 20 处（`windows_shell.rs` 8、`windows.rs` 7、`win_role_process.rs` 3、`windows_text.rs` 2）逐条写清「谁保证指针/句柄有效、缓冲区容量从哪来、所有权归谁、哪条路径负责释放」，而不是复述代码。
- 注释只讲不变量，不写「这里调用了 XX API」式废话：快照句柄与 COM 指针的释放路径、`buf` 容量与 API 写入上限的对应关系、`PCWSTR` 的生命周期由哪个栈帧持有、`WM_SETFONT` 不接管字体句柄所有权等，都落在对应调用点上方。
- 行数守住 200：`windows_shell.rs` 补完后一度到 204 行，把 7 条两行注释压成一行后回到 197 行（其它三个文件 198 / 99 / 39）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（416 个 `.rs`）、`check-test-parity` **438/438**、`probe-t33` **22/22**、`probe-t39` **16/16**、`build.ps1 -NoRestart` 产出 **2.0.144**（1,084,928 字节）。
## [2.0.143] - 2027-01-02

### 变更

- **本体消息号定义搬进中性登记表**（T-92「fzcore→外壳依赖倒置」的第一刀）：9 个 `WM_APP` 常量原本定义在 `fzcore\messages.rs`，外壳侧想引用任何一个都得反向依赖本体模块。改为在 `src\wm_app_ids.rs` 的 `core` 分组里**定义**（不再只是转发），`fzcore\messages.rs` 与 `messages_tests.rs` 一并删除，本体 10 处消费点改走 `crate::wm_app_ids::core::…`（`app_runtime` / `win_event_hook` / `drag_mouse` / `new_window` / `watch_event` / `keyboard` / `find_mouse` / `editor` / `probe_find_mouse` / `find_mouse_tests`），常量名与调用点语义不变。
- 号段守卫从两份测试合成一份：`wm_app_ids_tests` 的本体分组断言由「9 个、首尾 +3…+11」加强为**连续无空洞**（逐个核 `WM_APP + 3 … + 11` 各出现一次），并新增 `core::NEXT_FREE = WM_APP + 12`（`#[cfg(test)]`，只用于这条断言）——漏登记或跳号会直接失败。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **437 passed / 0 failed / 1 ignored**（-5：`messages_tests.rs` 随模块删除，断言并入 `wm_app_ids_tests`）、`check-repo-gates` **G1–G8 全 PASS**（416 个 `.rs`、261 处 `#[path]`）、`check-test-parity` **438/438**、`probe-t33` **22/22**、`probe-t39` **16/16**、`build.ps1 -NoRestart` 产出 **2.0.143**（1,084,928 字节）。
## [2.0.142] - 2027-01-02

### 变更

- **WinEvent 回调改为「只入队 + 投递唤醒」**：`WINEVENT_OUTOFCONTEXT` 的回调虽然投递到装钩子的线程，但仍在消息循环里同步执行；回调内做枚举窗口、建覆盖层、移动窗口这类活会卡住循环，并与正在分派的消息互相重入。新增 `src\fzcore\win_event_queue.rs`：`EventKind`（`MoveSizeStart` / `MoveSizeEnd` / `LocationChange` / `Destroy` / `Foreground` / `Create`）、`push`（返回「队列是否由空变非空」，只有这个状态才需要 `PostMessageW`）、`drain`（`mem::take` 一次取走）、`clear`（退出/重装钩子用）；`LocationChange` 与 `Foreground` 同窗口同种类直接覆盖为最新（拖动/悬停时每帧都会来一条，全部排队毫无意义），`MAX_PENDING = 64`，溢出时先丢最老的 `LocationChange`、仍满再丢队首。
- **分派搬进本体窗口过程**：`app_runtime::win_event_proc` 只认事件种类并 `push`，队列由空变非空时向 `HOST` 投 `WM_APP_WIN_EVENT`；`core_wnd_proc` 收到该消息后调 `drain_win_events()` 批量分派（`drag::on_*` / `new_window::track_foreground` / `new_window::post_created`）。`HOST` 由 `set_host(hwnd)` 在窗口创建后登记、`clear_host()` 在退出路径连同队列一起清空，热路径的 `get_unchecked` 不额外做 `IsWindow`。
- `WM_APP` 号段新增 `WM_APP_WIN_EVENT = WM_APP + 11`（`fzcore\messages.rs`），`wm_app_ids` 登记表与两份测试常量表同步到 +11；新增 `win_event_queue_tests.rs` 五条断言（首次入队要求唤醒且同类合并、异类保序、无 `LocationChange` 时丢最老、有 `LocationChange` 时优先丢它、`clear` 清空且下次入队重新要求唤醒）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **442 passed / 0 failed / 1 ignored**（+6）、`check-repo-gates` **G1–G8 全 PASS**（418 个 `.rs`，`app_runtime.rs` 拆出 `win_event_hook.rs` 后均 ≤ 200 行）、`check-test-parity` **443/443**、`probe-t33` **22/22**、`probe-t39` **16/16**、`build.ps1 -NoRestart` 产出 **2.0.142**（1,084,928 字节）。
## [2.0.141] - 2027-01-01

### 变更

- **寻找鼠标指针的屏幕 DC 改为缓存复用**：放大动画期间每一帧都要调一次 `UpdateLayeredWindow`，旧实现每帧 `GetDC(None)` + `ReleaseDC(None)`，等于每秒上百次系统调用加桌面 DC 池的取还。新增 `find_mouse_screen_dc.rs` 承接缓存：`SCREEN_DC`（`AtomicIsize`，`0` 表示未取）、`screen_dc()` 首次呈现时获取、后续帧复用，`release()` 在 `hide()` 与 `destroy()` 归还，不留长期占用的 DC；`find_mouse_win.rs` 因此回到 165 行（拆出前 210 行会破 200 行上限）。
- 复审确认呈现侧不需要额外节流：`find_mouse_session_present::present_at` 已按 `(frame, slot)` 去重，只有帧参数或形状槽位真的变了才重新合成，而同显示器内移动只是改窗口坐标；逐帧成本因此只剩一次 `UpdateLayeredWindow`（放大后的光标位图本身很小），再加时间节流只会让动画丢帧。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **436 passed / 0 failed / 1 ignored**、`check-repo-gates` **G1–G8 全 PASS**（415 个 `.rs`）、测试对账 **437/437**、两探针（22/22 与 16/16，含「寻找鼠标指针时间轴」）、`build.ps1` 产出 2.0.141（1,083,904 字节）。
## [2.0.140] - 2027-01-01

### 变更

- **网格解析合并为一份实现**：本体套用（`zone_geometry\parse_grid.rs`）与布局编辑器（`editor_grid_parse.rs`）各自实现了一套「rows/columns 钳 256 → 百分比列表 → `cell-child-map` 补齐」的解析，口径靠注释互相提示保持一致，改一处漏一处就会漂移。新增 `src\zone_geometry\grid_spec.rs` 收拢 `dims` / `int_list` / `cell_map` / `equal_edges` / `edges`，两处改为调用它：`parse_grid` 只剩「按 `cell-child-map` 合并矩形」与测试（151 → 80 行），`editor_grid_parse` 只剩「百分比补成 10000 基数 + 编号归一」（87 → 28 行）。
- `equal_edges(0)` 返回 `[0.0]` 而不是 `[1.0]`（零列网格没有边界，避免调用方误算成一个满幅分区）；新增 `grid_spec_tests.rs` 三条断言（行列钳制与非正数拒绝、`cell-child-map` 形状不符回退行优先、百分比总和归一与退化均分）。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **436 passed / 0 failed / 1 ignored**（+3）、`check-repo-gates` G1–G8（414 个 `.rs`、260 处 `#[path]`）、测试对账、两探针、`build.ps1` 产出 2.0.140。
## [2.0.139] - 2027-01-01

### 变更

- **消息号收口为全仓库登记表**：新增 `src\wm_app_ids.rs`，把散在托盘（`WM_TRAY` +1、`WM_OPEN_SETTINGS` +4、`WM_UPDATE_CHECKED` +21、`WM_UPDATE_APPLIED` +22、`WM_ELEVATION_WARNING` +23）与设置面板（`WM_DIRTY` +2、`WM_RETRANSLATE` +3）的 `WM_APP` 常量集中登记，本体主窗口那 8 个继续由 `fzcore\messages.rs` 定义并由登记表按分组转出；各消费点改成从登记表 `use`，调用点零改动。文件头按窗口列出现状与「下一可用号」，写明新消息必须先登记再使用。
- 新增 `wm_app_ids_tests.rs` 三条断言：每个窗口分组内部消息号两两互异、全部落在 `WM_APP … WM_APP + 0x3FFF` 保留区内、本体分组仍是 +3…+10 这 8 个。

### 验证

- 本机：fmt 0、clippy `-D warnings` 0、`cargo test` **433 passed / 0 failed / 1 ignored**（+3）、`check-repo-gates` G1–G8、测试对账、两探针、`build.ps1` 产出 2.0.139。
## [2.0.138] - 2027-01-01

### 变更

- **覆盖层负载改按引用传递**：`fzcore\overlay.rs` 的 `PAYLOADS` 由 `HashMap<isize, Payload>` 改为 `HashMap<isize, Arc<Payload>>`，`WM_PAINT` 只克隆一次 `Arc`（引用计数 +1），不再逐帧把 zones / highlighted / style / preview 四份数据整体深拷贝；窗口销毁时与旧负载比较改用 `Arc::as_ref()`，语义不变。
- **GDI 实心画刷收敛到助手函数**：新增 `draw_util::solid(color, draw)`（建刷 → 回调 → 删刷，创建失败整笔跳过）、`fill_solid(hdc, rect, color)`、`frame_solid(hdc, rect, color)`。原先手写「`CreateSolidBrush` + `FillRect`/`FrameRect` + `DeleteObject`」三行的 8 处调用点改为一行，漏删 `DeleteObject` 的隐患与样板代码一并消失；`overlay_preview` 的双画刷徽标与字体补 `is_invalid()` 守卫。`overlay_render.rs` 本来就是按帧复用 + 判空，未改。
- `docs\architecture.md` 里 1966 字符的 `fzcore\` 表格单元格拆成短行，模块清单移到新分节「本体模块一览」（43 条），表格不再被单行撑爆。

### 验证

- 本机：`cargo test` **430 passed / 0 failed / 1 ignored**（+1，新增 `solid_brush_runs_callback_and_releases`）、`check-repo-gates` G1–G8、测试对账、两探针、`build.ps1` 产出 2.0.138。
## [2.0.137] - 2027-01-01

### 修复

- **更新时无法覆盖正在运行的应用程序**：Windows 允许给运行中的 exe 改名，但不允许覆盖或删除它。原来覆盖走「改名覆盖」（目标被占用即 `ERROR_ACCESS_DENIED`），只要安装目录里还剩一个同映像进程（窗口类没建起来的本体、刚拉起的编辑器、旧托盘还没完全退出），整个更新就会回滚并报「覆盖 rust-fancyzones.exe 失败」。现在分三层解决：① 覆盖前按「映像位于安装目录」反复结束并复查同名进程（不再只靠窗口类定位），仍不干净时把残留 pid 写进失败回执；② 改名覆盖被拒时先把旧文件改名挪到 `<名字>.fzold`，再把新文件放到原位置，任何一步失败还原旧名；③ 安装目录里遗留的 `.fznew` / `.fzold*` 由更新助手收尾与启动后延时清理各扫一次，仍被占用就跳过、下次启动再清。
- 新增 `platform::pids_in_dir`（按映像所在目录枚举进程）、`wait::stop_dir_processes`（结束并复查）、`update::install_win_sweep`（中间文件清理）；`replace_file_displaces_running_image` 用真实运行中的 `cmd.exe` 副本验证「运行中的映像也能被覆盖」。

### 验证

- 本机：`cargo test` **429 passed / 0 failed / 1 ignored**（+4）、`check-repo-gates` **G1–G8**、测试对账、两探针、`build.ps1` 产出 2.0.137。
## [2.0.136] - 2027-01-01

### 修复

- **macOS 归档补齐失败**：`attach-macos` 的 `gh release upload` 没有 `--repo`，而该作业刻意不 checkout 源码，`gh` 找不到 git 上下文直接报 `fatal: not a git repository`，于是 `v2.0.135` 的 Release 只发出 4 个归档、两个 macOS zip 没补上（这就是 T-52 真正的原因，此前一直以为是缺 runner）。现在补 `--repo "${{ github.repository }}"` 与 `GH_REPO` 环境变量，两个 `gh` 调用都不再依赖工作目录。
- `v2.0.135` 的 Release 保持原样（代码无问题，只是资产缺两个 macOS zip）；`v2.0.136` 是第一个完整发布 6 个归档 + 重签清单的版本。
## [2.0.135] - 2027-01-01

### 修复

- **CI Windows 上 `fzcore::watch` 测试不稳定**：`scan_detects_same_length_rewrite` 依赖「同长度改写后 mtime 必然变化」。CI 的部分文件系统时间戳粒度粗，两次写在同一个 tick 内完成，元数据缓存直接命中导致断言失败（本机分辨率够细，跑不出来）。测试改为写完显式把 mtime 推后 2 秒，断言只考察「内容哈希识别同长度不同内容」这条路径。产品侧的三级缓存 `Stamp{len, mtime, hash}` 取舍不变。
## [2.0.134] - 2027-01-01

### 修复

- **非 Windows 平台更新验签恒失败（安全且阻断更新）**：`src\update\rsa_math.rs::pow_mod` 用的是「乘后平方」的模幂形式，却按指数**最高位**优先遍历字节与位，导致每一位权重错位——`2^13 mod 1000` 算成 136（正确 192）。Windows 走 CryptoAPI 不受影响，macOS / Linux 客户端则任何签名都验不过，等于自更新被彻底卡死。改为从**最低位**开始遍历（`exponent.iter().rev()` + `0..8`），并补 `pow_mod_matches_known_vectors` / `fixed_width_round_trip` 单测。
- **纯 Rust 验签在 Windows 测试构建里没被编译**：`update\mod.rs` 三个模块原本 `#[cfg(not(windows))]`，本地 `cargo test` 完全覆盖不到这条路径（上面的缺陷因此一直没发现）。改为 `#[cfg(any(not(windows), test))]` + `#[cfg_attr(windows, allow(dead_code))]`，并新增带真实签名向量的 `verifies_real_rsa_signature_and_rejects_tampering`，现在 Windows 上也能回归。
- **CI 上 `install_win` 测试偶发失败**：`install_win_tests.rs` 多个测试并发在 `%TEMP%\rust-fancyzones-update` 下建目录，Windows 的 std `create_dir_all` 在并发创建同一路径时会返回 `ERROR_ALREADY_EXISTS`（os error 183），CI 多核机器上必现、本机单次跑不出来。改为统一走 `ensure_dir`（把「已存在」当成功、其它瞬时错误重试 8 次），并停止在 `cleanup` 里删共享临时根（会把它打进删除挂起态）。

### 验证

- 本机：`cargo test` **425 passed / 0 failed / 1 ignored**（修前 421，新增 4 项）、`check-repo-gates` G1–G8、测试对账 **426/426**、`probe-t33` 22/22、`probe-t39` 16/16、构建 2.0.134。
- 发现手段：push 后 CI 三个 `Check` 作业都在 `Test` 失败，从作业日志里定位到具体断言与 os error。此前 `v2.0.81`–`v2.0.133` 从未 push，CI 一直没机会暴露这两个缺陷。

## [2.0.133] - 2027-01-01

### 变更

- **构建权威来源统一为 GitHub Actions**：发布资产只由 `.github/workflows/build.yml` 产出（Windows x64/arm64、Linux x64/arm64、macOS x64/arm64 + `SHA256SUMS.txt` + 签名 + Release）。本地 `build.ps1` 降级为开发与冒烟工具，它打的包改名为 `dist\rust-fancyzones-v<版本>-windows-x64-local.zip`，与发布用的 `-standalone.zip` 刻意区分，避免被误传上 Release。

### 修复

- **`build` 作业不再越过门禁**：`needs: version` → `needs: [version, check]`，fmt / clippy / test / G1–G8 / 测试对账 / 两个探针任一失败时不再白跑 4 条 release 构建（原先最多浪费 4×45 分钟）。
- **审计口径与注释对齐**：`audit` 注释原写「不阻塞发布」，实际 `release` 的 needs 含 `audit`，即审计失败会拦住发布；注释改为如实描述（安全优先，有已知漏洞的版本不进 Release）。

### 新增

- **发布产物版本自检**：`check` 只校验 debug 二进制，现补 release 二进制自检——Windows x64 用 `Start-Process -RedirectStandardOutput`（GUI 子系统进程直接捕获 stdout 是空串）、Linux x64 直接执行、macOS arm64 在原生 runner 上执行；跨架构目标跳过，避免误红。
- **校验清单完整性**：`release` 新增 `Verify checksum coverage`，断言 `SHA256SUMS.txt` 条目数等于归档数且每个归档都有条目；`attach-macos` 合并重算后做同样断言，防 macOS 补挂时清单漏项导致某个平台的自更新拿不到校验值。
- **G8 落地页门禁**：`scripts\check-repo-gates.ps1` 新增 G8，校验 `index.html` 引用的每个 `landing/` 资源都存在、四语言词条（zh-cn / zh-tw / en / ja 各 198 键）键集完全一致且无重复键；落地页无构建步骤，这是它唯一的自动化守卫。

### 文档

- `docs\release-process.md` 第 2 / 4 / 5 节按「CI 是唯一发布构建链路」重写，`docs\testing.md` 门禁清单补 G8 与 CI 作业表，`docs\architecture.md` 的 CI 段同步新依赖与校验步骤，`README.md` 与 `AGENTS.md` 补构建分工说明。

## [2.0.132] - 2027-01-01

### 性能

- **配置热加载预筛**：`fzcore/watch.rs` 指纹改为「长度 + mtime + 内容哈希」三级缓存，元数据未变时直接复用上轮指纹，400ms 轮询不再每次都读 5 个配置文件并算 FNV；同内容重写只刷新 mtime 不触发重载（新增 2 项回归测试）。

### 安全

- **窗口类冒充防护**：`platform/win_role_process.rs::hwnd_by_class` 校验窗口所属进程的可执行文件必须是本程序，同用户伪冒同名类不再能接收钩子投递的 `WM_APP` 按键/光标消息；查不到映像（跨提权查询失败）时按自身处理，避免把真实本体误判成缺席而重复起实例。
- **配置写层加固**：`store_io.rs` 临时文件由 `fs::write` 改 `create_new` 打开，不覆盖已存在的同名文件、不跟随符号链接；序号复用残留时清掉重试一次。`RUST_FANCYZONES_CONFIG_DIR` 只接受非空绝对路径（三平台统一走 `platform::env_config_dir`），相对路径与空白值回落平台默认目录。

### 文档

- `docs/TASKS.md` 移除本轮完成的 3 项 T-92 待排期条目，`docs/tasks-done.md`、`docs/STATE.md` 记录第 113 轮。

## [2.0.130] - 2026-12-31

### 修复

- **备份恢复回滚完整性**：新增文件（确认时不存在）写入失败后回滚时改为删除该文件，不再留半套恢复结果；写 `.restore.bak` 失败时一并回滚先前已写文件；预检中止时 `skipped` 按「除失败项外全部跳过」计；补 2 项回归测试并确认 `applied` 仍保持「失败前已写入数量」语义（与既有用例 `(2, 1)` 同口径）。
- **提权警告气泡**：`CreateWindowExW` 失败时回收已装箱的 `Bubble`，消除每次失败的内存泄漏；「不再提示」保存失败写诊断日志并保留气泡，让用户能重试，不再误以为已生效。
- **更新助手失败回执**：`restore` 逐项收集还原/删除失败并入原错误（`且回滚不完整`），`revert` 返回 `Result`；覆盖失败、新版无法启动与旧版重启失败统一并入 `apply-result.txt`，不再静默吞错。
- **光标与画布**：寻找鼠标指针的「每进程一次自愈恢复系统光标」提前到钩子安装之前（钩子装不上也能还原全透明光标）；离屏探针画布补 `bits.is_null()` / `SelectObject` 判空与成对释放。
- **输入与命令行**：编辑器参数同步等待 500→5000ms，对齐配置写锁超时，失败写诊断日志；`--get` 布尔键缺键默认值与设置面板开关默认值一致（含一致性单测）；网格分区 `rows`/`columns` clamp 0..256；虚拟桌面注册表二进制值 4096 字节上限。
- **仓库门禁与脚本**：G6 强制 `scripts\*.ps1` 带 UTF-8 BOM、G7 校验 `README.md` 当前版本与 `Cargo.toml` 一致；测试对账脚本兼容 Windows PowerShell 5.1 的原生 stderr 处理。

### 性能

- **覆盖层绘制**：底色/边框/高亮三种画刷提到分区循环外各建一次，高亮索引预转 `HashSet` 命中，编号字体按 DPI 缓存复用（不再每帧 `CreateFontIndirectW` + `DeleteObject`）；创建失败时跳过对应绘制。
- **虚拟桌面查询**：当前桌面 GUID 读取加 500ms TTL 缓存（定时轮询不再每次读注册表）；`IVirtualDesktopManager` 按线程复用，创建失败不缓存、下次重试。

### 内部

- **去重与守卫**：`platform::{set_text, window_text}` 收敛 4 份 `set_text` 与面板文字读取；`w32::clamp_scroll` 统一两处滚动钳制；`w32::WS_TABSTOP` 收敛 5 处样式魔数、`WS_VSCROLL_BIT` 复用 `w32::WS_VSCROLL`；`fzcore::window_enum::top_level_windows` 收敛 5 份 `EnumWindows` 收集回调；`draw_util::{ZONE_FONT_FACE, MONO_FONT_FACE}` 收敛字体族字面量；开关创建调度表加 `debug_assert_eq!` 与 `entries.get()` 防越界；更新工作目录不再预删路径；`ui_retranslate.rs` 删本地 `wide_nul` 复用 `platform::wide`。
- **i18n**：新增 `update_remote_newer` 十语言词条（键数 255→256），远端版本说明改走 i18n；新增 29 个开关与 2 个下拉的简中词条守卫单测；超长测试文件拆分为 `i18n/tests_remote.rs` 与 `platform/windows_text.rs`。
- **Cargo feature 核实**：尝试移除 `Win32_System_IO` 与 `Win32_System_Variant`，实测分别导致 `WriteFile` 与 `PropVariantClear`/`PropVariantToString`/`IPropertyStore::GetValue` 无法解析，故保留两项 feature（源码无直接命名空间引用但被依赖 API 需要）。

### 文档

- `docs/testing.md` 适用版本更新至 2.0.130，门禁清单补 G6/G7 与 i18n 10 语言 × 2 分片口径；`docs/TASKS.md` 开关数校正为 29 个并新增 T-92 待排期小节；`docs/tasks-done.md`、`docs/STATE.md` 记录第 112 轮；`README.md` 版本校正为 2.0.130。
- **门禁实测**：`cargo fmt --all -- --check` 0、`cargo clippy --offline --locked --all-targets -- -D warnings` 0、`cargo test --offline --locked` **417 passed / 0 failed / 1 ignored**、Linux-gnu / Apple-darwin 跨目标 clippy 均 0、`check-repo-gates` **G1–G7 全 PASS**（407 个 `.rs` 最大 200 行、9 个 `.ps1` 带 BOM、版本一致）、`check-test-parity` **418/418 PASS**、`build.ps1 -NoRestart` 产出 2.0.130 exe。

## [2.0.129] - 2026-12-31

### 变更

- **寻找鼠标指针完全对齐 macOS「摇动鼠标指针以定位」**：动画模型从「固定总时长 800ms 的放大 → 0.45s 停留 → 0.2s 淡出」改为**移动驱动**：晃动成立后 0.12s 快速放大（三次缓出、不回弹、不淡入、全程不透明）→ 只要指针还在移动就一直保持放大 → 停止移动 250ms 后用 0.26s 平滑缩回原尺寸并交还系统光标；缩回途中再移动会从当前倍率重新放大（不回跳、不闪）。放大与缩回时长固定对齐 macOS，不再受设置影响。
- **默认手感改为 macOS**：`find_my_mouse_zoom` 默认 240 → **300**（约 3 倍）；`find_my_mouse_duration` 语义由「动画总时长 400–1600」改为「静止判定 100–800（停止移动多久后开始缩回）」，默认 800 → **250**；`find_my_mouse_glow` 默认由开改为**关**（macOS 无光晕）。旧配置非法值仍按「越界忽略并回落默认」处理。
- **保持阶段不再重复合成整块画布**：帧参数未变时跳过重绘，只由跟随消息平移窗口（长保持期不再每 16ms 重采样一次）。
- **文案**：十语言更新「静止判定（ms）」标签与寻找鼠标提示（0.12s 放大到 3 倍、动则保持、停约 0.25s 缩回、Esc 可提前缩回）。
- **文档**：新增 `docs\find-my-mouse.md`（macOS 侧可核实事实与来源、无法核实的参数标定为产品参数、本仓库实现、可调项、与 macOS 的保留差异、验收方式）；`docs\settings-reference.md` 四个 `find_my_mouse*` 行同步新语义与默认值。

### 内部

- `find_mouse_anim.rs` 重写为 `Grow → Full（随指针移动续期）→ Shrink` 状态机（`touch` / `finish` / `tick`），新增 `SHRINK_MS = 260`、`IDLE_MS = 250`，删除 `HOLD_MS` / `FADE_MS` / 回弹过冲 `ease_out_back`；`Timing` 改为 `{grow_ms, shrink_ms, idle_ms}` + `Timing::from_idle`（只把静止判定留给设置）；`params_from(zoom, idle, glow)`。
- `find_mouse_session.rs`：`restart` 改为 `shake`（续期并重呈现），`follow` 现在同时续期静止判定；`find_mouse.rs` 的 `on_shake` 相应改调 `session.shake()`。
- `probe_find_mouse` 的时间轴探针改为断言「峰值 = 目标倍率（不回弹越界）、保持期不衰减、静止后进入缩回并最终 `done`」。单测按新模型重写（`find_mouse_anim_tests` / `find_mouse_timing` / `find_mouse_params` / `find_mouse_geom_tests` / `settings_find_mouse_tests` / `settings_keys_tests` / `i18n::tests`），`cargo test` **406 passed / 0 failed / 1 ignored**。

## [2.0.128] - 2026-12-31

### 新增

- **寻找鼠标指针：放大指针彻底替代系统光标并实时跟随**：动画第一帧呈现后，用 16 枚独立创建的全透明「编码光标」（热点 `x` = 槽位号）逐个 `SetSystemCursor` 替换 16 个系统标准光标 id（箭头 / I 形 / 十字 / 手形 / 缩放等；个别 id 如 `OCR_SIZE` 系统不接受即跳过），结束、`Esc`、关闭开关、配置热加载或进程退出时用 `SystemParametersInfoW(SPI_SETCURSORS)` 还原用户光标方案（含 `.ani` 方案）。会话 `Drop` 兜底恢复，每进程首次装钩子时做一次自愈恢复；结束顺序固定「先收起覆盖层、再恢复系统光标」，重触发保持隐藏不闪动；光标不可见或被系统抑制（`CURSOR_SUPPRESSED`）时不盲目替换。应用私有自定义光标不在替换范围，属已知限制（见 README 说明）。
- **动画期间指针实时跟手并跟随形状切换**：每帧 `GetCursorPos` 更新覆盖层窗口位置（画布内容不变时只改 `UpdateLayeredWindow` 的 dst 点）；动画激活时 `WH_MOUSE_LL` 钩子把最新坐标写入原子量并以 `PostMessageW(WM_APP + 10)` 合并投递（单一待处理标记，队列最多一条），主窗口收到即按最新位置重呈现；隐藏期间由 `GetCursorInfo → GetIconInfo` 的热点编码（未隐藏时按共享句柄匹配）识别当前系统光标形状，从隐藏前预加载的 16 种原始光标源图切换，箭头 ↔ I 形 ↔ 手形等实时跟随；跨显示器 DPI 变化按新 DPI 重建几何与画布。
- **放大指针消除锯齿**：放弃 `DrawIconEx` 放大（近邻插值锯齿），改为 1:1 画进 32 位预乘 DIB 取源像素，CPU 可分离 Catmull-Rom 双三次（a = -0.5）重采样：坐标映射 `src = hot + (s − anchor)/scale`、源像素中心 `k + 0.5`，`scale = 1` 逐像素恒等、任意倍率下热点亚像素精确落在锚点；结果按预乘收口（`RGB ≤ A`），只遍历有效包围盒并跨帧复用行缓冲；光晕仍在最底层、指针 over、整体不透明度最后乘。
- **拓扑与内部**：新增 `find_mouse_cursor_ids.rs`（16 系统光标槽位表、热点编解码、隐藏判定与形状切换纯逻辑）、`find_mouse_cursor_icon.rs`（全透明编码光标创建）、`find_mouse_cursor.rs`（隐藏守卫与恢复、活动形状识别、自愈）、`find_mouse_scale.rs`（双三次重采样纯函数）；`find_mouse_icon.rs` 由「当前光标取图」改为预加载 16 种原始源图（+ `find_mouse_icon_capture.rs`）；`find_mouse_session.rs` 拆出 `find_mouse_session_present.rs`（跟位置/形状/DPI 的呈现管线）；`WM_APP + 10` 登记为 `WM_APP_FIND_MOUSE_CURSOR`。

### 变更

- **设置面板改为单列排版，开关说明不再被截断**：页结构从 27 行双列改为每页每行一个分组（常规 = 拖动与吸附 / 窗口行为 / 启动 / 界面语言），单列下说明可用宽度约 520px，最长一条（自启提示）两行内可读完；窗口默认高度 660×700 → 660×760，开关行 36 → 50、行距 40 → 54，标题与说明作为整体在行内垂直居中，说明改用折行绘制而不是单行省略号。代价是常规页 17 个开关内容高约 1218，超出一屏由既有滚动承担（有意保留，`ui_metrics` 单测断言其余四页 ≤ 可视高度）。
- **页面多余高度均摊**：内容不足一屏的页面按「上下留白 + 分组间距」分配剩余高度（上限 44px/处），修掉此前外观、高级、关于页底部 60–120px 死白。
- **「目标显示器」由常开列表框改为下拉框**：3 行列表框改成 `CBS_DROPDOWNLIST`（创建高度只为展开列表），与「套用到所选显示器」按钮同行对齐；取选择改 `CB_GETCURSEL`，换语言改 `CB_RESETCONTENT`/`CB_ADDSTRING`；因之成为死代码的 `w32::WS_BORDER`、`w32::LB_SETCURSEL` 一并删除。
- **底栏收敛为「打开配置文件 / 保存并生效 / 关闭」**：「检查更新」从底栏移到关于页自绘卡片的第三枚按钮，主操作不再和更新检查挤在一起，启用/禁用逻辑沿用原句柄。
- **颜色行与数值行尺寸统一**：颜色行标签 170 宽、色块统一 30×24、取色按钮统一 96×26，不透明度滑块 250 宽、数值框紧贴滑块右侧；整数行编辑框统一 80 宽，枚举行下拉统一 300 宽。
- **布局列表列宽按单列宽度重算**：180/120/190 → 220/140/220，合计 580，右侧不再留 100 余像素空白。
- **编辑器状态/帮助文字改为按钮行下方通栏独占一行**，不再被窗口右缘截断。
- 新增诊断入口：设置面板支持 `RUST_FANCYZONES_TAB=0..4` 指定打开时的页（越界回落常规页），便于截图与探针逐页核对，不需再点页签。

### 修复

- **编辑器热键起不来时不再静默**：`editor::toggle()` 写参数失败或拉起失败以前只 `eprintln!`，热键路径没有托盘气泡，用户只看到「按了没反应」。现在两条失败分支都写日志并弹一次 `MessageBoxW`（标题 `tray_editor_failed`、正文为失败原因或 `tray_no_editor_body` 拼出的缺失路径，`ModalGuard` 保护重入）；托盘菜单路径仍走既有气泡。
- **`WH_MOUSE_LL` 静默摘钩自愈**：钩子系统 `LowLevelHooksTimeout` 摘钩后 `HOOK != 0` 会误判为已装；新增 `find_mouse_hook_health.rs`，在 `mouse_proc` 每次 `WM_MOUSEMOVE` 记录 64 位 tick 与光标坐标，由本体 400ms 周期计时器在开关开启时调用 `ensure_alive()`，借助 `GetLastInputInfo` 32 位 tick `wrapping_sub` 与光标位置交叉验证，仅在「最近有输入且光标确实变化但钩子 1500ms 未收到移动」时卸载残留句柄并重装、重置 Detector；`sync(false)`/`shutdown()` 停检，600ms 节流避免空转，排除纯键盘输入误判。
- **`WM_DPICHANGED` 收起放大指针动画**：与 `WM_DISPLAYCHANGE` 一致调用 `find_mouse::stop()`，避免缩放突变时旧几何覆盖层残留。
- **回弹重触发回跳**：`Timeline::restart` 的 `from_scale` 上界由 `max_scale` 改为 `render`（绘制预留倍率），消除峰值 ~2.46× 时重触发首帧 ≤2.5% 的回跳。
- **更新提示文案优化**：新增十语言 `update_remote_older` 词条；当远端最高稳定版低于当前版本时，UI 弹窗与 `--check-update`/`--update` CLI 明确提示「远端最新发布 {0} 低于当前版本，尚未发布新版」，不再让人误以为远端有更新；提示组装抽成可单测纯函数 `remote_hint` / `up_to_date_detail`。

### 验证

- `--probe` 新增 5 项 find_mouse 确定性探针（钩子安装卸载幂等、晃动判定触发、动画时间轴、消息/计时器 ID 互斥、GDI `GetGuiResources` delta=0），`PROBE SKIP` 优雅跳过 SendInput 可视检查并说明原因；`scripts\probe-t33.ps1` 与 CI 同步断言。
- 放大指针新增/更新单测：`find_mouse_scale_tests.rs` + `find_mouse_scale_edge_tests.rs`（`scale=1` 逐像素恒等、热点亚像素对齐 1.0–5.0 倍、斜边抗锯齿无硬跳变、alpha 能量守恒、预乘合法性、边界裁剪与非法参数）、`find_mouse_cursor_ids_tests.rs`（槽位表、热点编解码、隐藏判定、形状切换）、`find_mouse_icon_tests.rs`（源图取像素行距与旧式光标 alpha 修正）、`find_mouse_paint_tests.rs`（整体不透明度与预乘合法性）、`find_mouse_geom_tests.rs`（倍率 1.0–5.0 × DPI 96–240 的重采样滤波支撑余量）、`find_mouse_hook_tests.rs`（坐标打包往返与无目标投递为空操作）；测试不真实调用 `SetSystemCursor`/`SPI_SETCURSORS`。`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`、`scripts\check-repo-gates.ps1` 与 `check-test-parity` 全部通过。
- 版本升至 2.0.128（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.127] - 2026-12-31

### 修复

- **分区高亮蓝色区域在悬停/切换布局时闪烁**：覆盖层是「色键抠透明 + 整体 alpha」的分层窗口，此前每次更新都重新 `SetLayeredWindowAttributes` + `SetWindowPos(SWP_SHOWWINDOW)` + 异步标脏，逐笔 GDI 绘制过程会被合成器看到中间帧，表现为蓝块「一帧消失一帧出现」。现在：
  - **只在真需要时改属性**：分层透明度按窗口缓存，值不变不再重设；位置/尺寸不变且已可见时不再 `SetWindowPos`。
  - **双缓冲**：整幅内容先画进与客户区等大的内存位图（尺寸变化自动重建，`WM_DESTROY` 释放 GDI 句柄），最后一次 `BitBlt` 上屏，不再暴露逐笔中间帧。
  - **同步补画**：`RedrawWindow(RDW_INVALIDATE | RDW_UPDATENOW | RDW_NOERASE)` 在呈现时立刻画完这一帧，不留「先显示后绘制」的空窗。
  - **内容未变不重画**：绘制负载（分区、高亮、样式、预览）参与相等比较，同一分区内的连续悬停、跨显示器刷新都不再整窗重绘。
- **修复 `tray_menu_lang` 单测失败**（随上一提交引入）：断言「语言项 ID 之后不再命中」时误把紧接其后的「跟随系统」ID 当作空档，现按 `ID_LANG_SYSTEM == ID_LANG_BASE + Lang::ALL.len()` 的实际布局校正，并规避 `clippy::assertions_on_constants`。

### 内部

- 新增 `src\fzcore\overlay_present.rs`（分层属性/几何缓存 + 同步补画，含 2 项单测）与 `overlay_present_tests.rs`；`overlay_paint.rs` 增加内存位图缓存；`overlay.rs` / `overlay_preview.rs` 改为「内容变了才重画」；`ZoneStyle` / `Preview` 派生 `PartialEq`。

## [2.0.126] - 2026-12-31

### 变更

- **检查更新改为原地覆盖已安装的程序**：确认更新后不再把新版复制到安装目录同级的 `.rust-fancyzones-new-<pid>`，也不再把旧 `app` 改名成 `.rust-fancyzones-old-<pid>` 做目录交换。解压产物先进临时工作目录 `work-<pid>\payload`，更新助手等旧托盘和本体/编辑器退出后，把将被替换的旧文件备份到 `work-<pid>\backup`，再逐个「复制成 `<名字>.fznew` → 改名覆盖」写进当前安装目录；旧目录里更新包没有的文件保持原样，安装目录同级不再残留任何 `.rust-fancyzones-*` 目录。逐文件覆盖只要求目标文件本身未被占用，比整目录改名更耐受安装目录里存在其它被占用文件的情况。
- 覆盖任一文件失败即按备份回滚全部已覆盖文件，并用旧版重启；新版写完后若无法启动也会先还原再启旧版。

### 修复

- **更新失败不再静默**：更新助手把失败原因写入 `%TEMP%\rust-fancyzones-update\apply-result.txt`，重启后的托盘在启动 3 秒的定时检查里读取一次并以「更新失败：<原因>」气泡提示（此前靠退出码回滚、用户看不到原因）。成功不写回执、不打扰。

### 内部

- `src\update\install_win.rs` 改为编排层；新增 `install_win_stage.rs`（暂存 `payload`）、`install_win_wait.rs`（等旧进程退出）、`install_win_overwrite.rs`（原地覆盖 / 回滚，含 `payload_files`、`apply`、`revert`）与 `apply_result.rs`（失败回执读写）。
- `helper_args.rs` 校验改为「新版目录必须是工作目录下的 `payload`」，不再按 `.rust-fancyzones-new-<pid>` 绑名；工作目录仍须是更新临时根的直接子目录且名字带 `work-<pid>-` 前缀。
- 新增 5 个单测（原地覆盖写入、按备份回滚、相对路径收集、空包拒绝、伪造 `payload` 路径拒绝）。

## [2.0.125] - 2026-12-31

### 新增

- **寻找鼠标指针的三项可调设置**（设置面板「高级 → 其它」）：`find_my_mouse_zoom`（放大倍数 150%–500%，默认 240%）、`find_my_mouse_duration`（动画总时长 400–1600ms，默认 800ms，按 3:9:4 拆放大/停留/淡出）、`find_my_mouse_glow`（指针背后是否铺柔和光晕，默认开）。三项同时进 `--set` 白名单（布尔键 + 两个带范围整数键），并在「其它」分组里以「4 个开关 + 重叠算法下拉 + 并排两个数值行」重排，分组高度 186 → 238px，四页内容仍不超默认可视高度 577。
- 新模块 `src\fzcore\find_mouse_timing.rs`（三阶段时长拆分与绘制预留倍率）与 `src\fzcore\find_mouse_params.rs`（由三个设置值派生动画参数），把 `Timeline` 改成可配置（`configured(now, max_scale, timing)`），动画目标倍率与节奏不再写死常量；关闭光晕时 `paint::compose` 跳过径向光晕合成。

### 变更

- 设置键全集 45 → 48（`BOOL_KEYS` 28 → 29、`INT_KEYS` 6 → 8）；`Settings` 增加 `find_my_mouse_zoom` / `find_my_mouse_duration` / `find_my_mouse_glow`，越界值按既有「越界忽略」语义回落默认。
- 四语言词条新增 `find_my_mouse_zoom` / `find_my_mouse_duration` / `find_my_mouse_glow` / `tip_find_my_mouse_glow`（仍各 200 行，压缩了两处短词条行腾位置）；`TIPS` 28 → 29 条。
- 配置热加载（`find_mouse::reload`）会收起进行中的动画，下一条晃动消息即按新参数播放。

## [2.0.124] - 2026-12-31

### 修复

- **Vercel 部署误判为 Rust 项目而失败**：仓库根有 `Cargo.toml`，Vercel 的框架探测会把项目判定为 Rust，随后执行 `cargo metadata`，但 `.vercelignore` 只上传 `index.html` 与 `landing/`、`Cargo.toml` 不在产物里，于是构建失败（`could not find Cargo.toml in /vercel/build`）。`vercel.json` 增加 `"framework": null`（Vercel 文档：该值即 Framework Preset 选「Other」），让静态站点预设覆盖自动探测，不再触发任何 cargo 步骤。

### 变更

- `docs\landing-page.md`：`vercel.json` 与 Framework Preset 两项补充 `framework: null` 的作用与兜底逻辑，适用版本升 2.0.124。

## [2.0.123] - 2026-12-31

### 新增

- **T-90 H1 收尾：测试对账门禁** `scripts\check-test-parity.ps1`：源码里每个 `#[test]` 的函数名都必须出现在 `cargo test -- --list` 里，抓「写了测试但没编译」的假绿（模块未挂载、`#[path]` 写错、`cfg` 误屏蔽）。门禁自建 `lib.rs`/`main.rs` 的 mod 树：未挂载但含 `#[test]` 的文件直接 FAIL；按 `#[cfg(...)]` 判定本机不成立的模块（如 Windows 下的 `#[cfg(not(windows))]`、`sha256_pure`）整体跳过；`cfg(test)` 视为成立（对账的就是测试构建）。接入 CI `Check (Windows)` 作业，本地可用 `-ListFile` 复用已有用例列表。
- 本轮实测：`PARITY PASS` 源码 `#[test]` **353** 个函数（跳过本机不编译的 1 个）/ 用例列表 353 条，完全对得上；删除一行用例列表的负向验证如期报 FAIL 并指出具体函数名。

### 变更

- `docs\testing.md`：测试层级表新增「仓库门禁」一行（`check-repo-gates.ps1` + `check-test-parity.ps1` 的覆盖口径），3.3 补两条门禁命令，适用版本升 2.0.123。

### 修复

- 无运行时代码改动（本轮只加门禁与文档）。T-90 的 H1 模块挂载（v2.0.122 随 T-88c 完成）、H2 CI 门禁缺口（`6f3f8a7`）、H3 编辑器参数协议（`ac20c8e`）、H4 写盘并发原子性（`a624058` / `1e83973`）、H5 句柄与监听线程生命周期（`4278c0b` / `3d3d973` / `fe3e291`）逐项复核确认已落地，T-90 关闭。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（**352 passed / 0 failed / 1 ignored**）全绿。
- `scripts\check-repo-gates.ps1`（G1–G5）与 `scripts\check-test-parity.ps1` 均 PASS；`.\build.ps1 -NoZip -NoRestart` 成功；`scripts\probe-t39.ps1` 16/16、`scripts\probe-t33.ps1` 17/17；真实配置哈希零差异。

## [2.0.122] - 2026-12-31

### 新增

- **T-88c T02–T05 布局编辑器卡片化**：左侧列表换成自绘卡片网格（`src\editor_cards.rs`（内核）/ `editor_cards_window.rs`（窗口过程）/ `editor_cards_api.rs`（读写 API）/ `editor_cards_input.rs` / `editor_cards_keys.rs` / `editor_cards_paint.rs` / `editor_cards_sync.rs`，窗口类 `FZCardGrid`）。模板卡单击即按该模板新建；自定义卡显示名称、默认 H/V 徽标与按分区实时缩略的预览，单击选中、双击/Enter 套用到目标显示器、Delete 二次确认删除、方向键/Home/End 跨两段移动、滚轮与滚动条滚动且所选卡自动滚入视野；卡片自持双缓冲，滚动与选中不闪。
- **双击套用布局**：新增 `editor_params::match_monitor` / `find_monitor`（设备名 + 序号精确匹配，序号变动退化为按设备名），套用只经 `layout_parse::custom_views` + `applied::apply_layout`，状态栏给出「已套用到 …」/「未找到目标显示器」/「套用失败：…」。
- **DPI 与初始尺寸**：编辑器响应 `WM_DPICHANGED`（重设字体 → 重排 → 按系统建议矩形落位），初始窗口 940×640 逻辑像素按 DPI 缩放并按工作区钳制居中；主窗口消息循环接入 `IsDialogMessageW`，Tab 可在控件间移动焦点。
- **探针新增「编辑器卡片布局与缩略图」**：只读纯函数校验卡片几何、命中、内容高与缩略图越界，`scripts\probe-t39.ps1` 期望项 6 → 7；四语言补齐 `editor_templates` / `editor_cards_hint` / `editor_applied_to` / `editor_apply_failed` / `editor_no_monitor`。

### 变更

- 删除 `src\editor_template_menu.rs`：底部「新建」等价单击第一张模板卡；`editor_no_layouts` 文案改为引导点击上方模板卡。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（352 通过；含拆分后重跑）全绿；新增单测 `editor_params_tests.rs`（显示器匹配 3 项）与卡片通知码/控件 id 1 项。
- 隔离配置下 `--editor --probe` 7 项通过、`--core --probe` 回归通过；真实配置哈希零差异。
- 版本升至 2.0.122（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.121] - 2026-12-30

### 新增

- **编辑器卡片几何与缩略图基座**：`src\editor_cards_geom.rs`（卡宽/卡高/段头/内边距、列数、卡片矩形、命中、方向键导航、滚动钳制与可视跟随）与 `src\editor_thumbs.rs`（模板与自定义布局的归一化分区、缩略图映射）。
- **本体写出编辑器参数**：编辑器拉起前写 `editor-parameters.json`（显示器名称、序号、工作区尺寸），窗口消息号集中登记（`src\window_msg.rs`）。

### 修复

- **备份恢复回滚**：恢复写入持锁执行，失败时逆序回滚已写文件。
- **窗口句柄读写**：抽取 `AtomicHwnd` 统一 `fzcore` 内的窗口句柄存取。

### 工程

- 探针脚本支持指定产物路径并接入仓库门禁（`.github\workflows\build.yml`）。

## [2.0.120] - 2026-12-30

### 修复

- **H5 跨平台更新验签与更新源锁定**：非 Windows 新增纯 Rust SHA-256 与 RSA-2048 / SHA-256 PKCS#1 v1.5 验签（零新依赖，`src\update\sha256_pure.rs`、`rsa_math.rs`、`rsa_verify.rs`），全平台统一强制校验 `SHA256SUMS.txt.sig`，禁止非 Windows 回退到未签名 `asset.digest`；release 构建忽略 `RUST_FANCYZONES_UPDATE_URL`，仅 debug/测试允许镜像覆盖。
- **M4 系统解压器路径**：Windows 下 `GetSystemDirectoryW` 获取系统目录拼接 `tar.exe`，不再依赖 `SystemRoot` 环境变量。
- **M5 跨进程写互斥**：`store_io::replace_verified` 持有 `WriteLock`（Windows 命名互斥体 `Local\FancyZonesConfigWrite`，5 秒超时；非 Windows 进程内锁），串行化托盘/面板/本体配置覆盖写，避免嵌套死锁。
- **M6 panic 兜底**：`panic="abort"` 下统一 `std::panic::set_hook` 前置到共享入口 `src\entry.rs`（`src\panic_hook.rs`），落盘角色、版本、位置与 `Backtrace::force_capture()`；移除 `fzcore\app.rs` 局部钩子；清理 `fzcore\app_history.rs` 生产裸 `expect`。
- **M7 CI Windows 实窗探针冒烟**：`.github\workflows\build.yml` 在隔离 `RUST_FANCYZONES_CONFIG_DIR` 下用 `cmd /c` 重定向文件抓 `--core --probe` 输出并断言 `PROBE PASS` 与退出码，结束后清理隔离目录。
- **M8 GDI 缓存与 DPI 公共层**：新增 `src\draw_util.rs`（`FONT_FACE`、`dpi_scale()`、`scaled()`、`cached_font()`、`round_rect_colors()`），按 DPI 缓存字体/笔刷，消除 `WM_DRAWITEM` 反复建删 GDI 对象与 `96.0` / 字体名散落。
- **M9 可维护性与 200 行临界**：`ui_form_events.rs` 派发链改 `match`；`ui_combo::default_for` 未知键返回 `Option::None`；新增 `ui_toggle_keys.rs` 作为开关创建顺序/默认值/说明单一事实源；拆出 `fzcore\window_place.rs`、`fzcore\desktop_reg.rs`、`backup_restore_tests_isolated.rs`；`fzcore\watch_event.rs` 记录关键错误并补 500ms 分段等待与 `stop_events()` 退出路径；`desktop_reg::read_binary` 仅首次查询成功且 size>0 时分配缓冲。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 与隔离配置闭环用例全部通过；工作区源码单文件 ≤200 行。
- 版本升至 2.0.120（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

### 文档

- **补齐项目文档体系**：新增 `docs\usage.md`（使用指南：托盘/面板/编辑器操作、命令行参数与输出、备份恢复、更新）、`docs\module-reference.md`（模块分层与共享核心接口签名/参数/返回值/示例、命令行契约、数据文件 schema）、`docs\development.md`（目录结构、代码风格、分支与提交、版本纪律、文档同步责任与维护责任）、`docs\testing.md`（测试层级与范围、运行方式、隔离要求、CI 作业）；`README.md`、`.github\CONTRIBUTING.md` 与各核心文档补充维护者（Sut / sutchan）、更新日期与适用版本，`README.md` 文档索引登记新文档。
## [2.0.119] - 2026-12-30

### 修复

- **写层并发与原子性**：`store_io::replace_verified` 临时文件加进程号与递增序号，避免托盘/面板/本体并发写同一配置互相覆盖；`backup_export::export_to` 覆盖旧备份前留 `<dest>.bak`、失败从 `.bak` 还原；`.restore.bak` 改走原子校验写盘，恢复写入失败时从 `.restore.bak` 回滚当前文件，并仅在兜底确实生成后才在提示中提及。
- **恢复 TOCTOU 与安全限额**：`RestorePlan` 记录确认时每项内容与最终写入文本，`apply_plan` 写入前统一 preflight，配置在确认后变化则 0 写入中止；备份文件 >32 MB 拒绝导入；当前 `settings.json` 损坏时拒绝合并并提示先走 `.bak` 恢复。
- **COM 资源释放**：`ui_backup_dialog` 仅在 `CoInitializeEx` 返回 `S_OK` 时配对 `CoUninitialize`，Shell 返回的 `PWSTR` 经 `platform::take_pwstr_string` 及时 `CoTaskMemFree`；`startup_dir` 同步复用。
- **恢复后 UI 回显**：新增 `Form::reload_from_store()` 同步全部开关、热键、颜色、整数、下拉、滑块、排除列表与备份历史，避免后续「保存」把旧控件值写回覆盖恢复结果。
- **公共层抽取**：FNV-1a 64 抽至 `src\fnv.rs` 供备份校验与热加载指纹共用；恢复合并逻辑拆至 `src\backup_restore_merge.rs`；新增边界测试模块 `src\backup_restore_tests_apply.rs`。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 与隔离配置闭环用例全部通过。
- 版本升至 2.0.119（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

### 文档

- **文档整理**：`docs/TASKS.md` 只保留未完成（T-88c / T-88d 待排期）/ 受阻 / 明确不做，移除与归档重复的 `## 已完成` 区；T-89、T-88 第一批、T-87 完整条目迁入 `docs/tasks-done.md` 顶部（T-86 去重），「历史完成摘要」改写为 46 条列表；`docs/STATE.md` 精简为最近一轮与上一功能轮摘要，刷新里程碑 / 当前状态 / 基线数字 / 已知坑 / 下一步。
## [2.0.118] - 2026-12-30

### 新增

- **T-89 寻找鼠标指针（仿 macOS 晃动放大指针）**：快速左右晃动鼠标即在光标处平滑放大显示指针并自动淡出。触发为「700ms 时间窗内 ≥2 次方向反转且累计水平位移 ≥100 逻辑像素（按 DPI 缩放）」，左/右/中/X1/X2 任一键按下期间抑制（避免拖拽窗口/框选误触），触发后冷却 500ms。新增模块（全部 ≤200 行）：`src\fzcore\find_mouse_detect.rs`（纯判定状态机 `Detector` + `scaled_threshold`，+ `find_mouse_detect_tests.rs` 11 项单测：正例、单向移动、单次反转、位移阈值边界 100/101、时间窗过期、按键抑制、冷却、亚阈值抖动、纯纵向移动、DPI 换算、零阈值）、`src\fzcore\find_mouse_anim.rs`（时间轴 `Timeline` + 缓动 `ease_out_back(overshoot 1.1)` / `ease_out_cubic` / `ease_in_out`，+ `find_mouse_anim_tests.rs` 7 项：0.15s 放大峰值越界检查、停留、淡出单调、重触发接续、Esc 提前收尾、总时长 800ms）、`src\fzcore\find_mouse_geom.rs`（窗口几何 `geometry` / 图标落位 `placement` / 光晕 `halo_radius` / `halo_layers` / `halo_pixel`，+ `find_mouse_geom_tests.rs` 5 项：热点对齐、负虚拟屏坐标、最大倍率下窗口容纳整个光晕、DPI 留白、光晕两端为 0）、`src\fzcore\find_mouse_hook.rs`（`WH_MOUSE_LL` 回调只做 `GetTickCount64` + 键位查询 + `try_lock` 判定，成立时 `PostMessageW` 投递 `WM_APP + 8`）、`src\fzcore\find_mouse_icon.rs`（`GetCursorInfo` → `CopyIcon` 副本 → `GetIconInfo` 读尺寸/热点，取不到时回退 `IDC_ARROW`）、`src\fzcore\find_mouse_canvas.rs`（32 位预乘 alpha 自上而下 DIB + 内存 DC，`Drop` 释放）、`src\fzcore\find_mouse_paint.rs`（逐帧合成：清屏 → 径向光晕（深色阴影 + 浅色光带，端点为 0 无硬边）→ `DrawIconEx` 放大指针（先画进临时画布再自行 over 合成，透明区不擦光晕）→ 整体不透明度同乘）、`src\fzcore\find_mouse_win.rs`（`WS_POPUP` + `WS_EX_LAYERED / TRANSPARENT / TOPMOST / TOOLWINDOW / NOACTIVATE` 单一覆盖层窗口，`UpdateLayeredWindow(ULW_ALPHA)` 呈现，`WM_NCHITTEST → HTTRANSPARENT`、`WM_MOUSEACTIVATE → MA_NOACTIVATE`）、`src\fzcore\find_mouse_session.rs`（会话：光标副本 + 几何 + 两块画布，`start` / `restart` / `advance` / `present`）、`src\fzcore\find_mouse.rs`（编排：`set_host` / `sync` / `reload` / `on_shake` / `on_timer` / `stop` / `shutdown`，主窗口计时器 id 4、帧间隔 16ms，+ 消息号/计时器 id 不冲突单测）。
- **设置键 `find_my_mouse`（默认 true）**：`src\settings_keys.rs` 新增常量 `FIND_MY_MOUSE` 并加入 `SETTINGS_KEYS`（44 → 45 项）与 `BOOL_KEYS`（27 → 28 项），`--set find_my_mouse=true/false` 走既有白名单与布尔校验；该文件的单测移到 `src\settings_keys_tests.rs`（+1 项新键校验）。`fzcore\settings.rs` 增字段与默认值，`settings_load.rs` 用 `b(...)` 读取；布局名标签样式键的解析拆到新文件 `fzcore\settings_load_style.rs`（`..d.clone()` + `style::apply`，行为不变）以守住 200 行。`src\fzcore\settings_tests.rs` 补 `find_my_mouse_defaults_on_and_reads_config`。
- **面板开关与热加载**：`ui.rs` 的 `MISC_TOGGLES` 增第 3 项（高级 → 其它），`ui_tooltip.rs` 的 `TIPS` 增 `tip_find_my_mouse`，`ui_metrics.rs` 分组 7 高度 146 → 186、`ui_form_appearance.rs` 的重叠判定算法下拉随之下移到 y=144（两个守门单测断言未放宽且通过）；四语言 `src\i18n\` 新增 `find_my_mouse` 与 `tip_find_my_mouse`（zh_TW 用「搖晃滑鼠時放大指標」等台湾用语），四文件各 +1 行仍 200 行、键集一致，`i18n\tests.rs` 补对应键存在性单测。`fzcore\app.rs` 在状态初始化后调 `find_mouse::reload()`、`app_runtime.rs` 的 `poll_watcher` 在重载后同步开关（关闭即卸钩子并收起动画、重新开启恢复监测），`WM_APP_FIND_MOUSE` / `TIMER_FIND_MOUSE` 接入 `core_wnd_proc`，`WM_DISPLAYCHANGE` 收起动画，`panic_free_hooks` 调 `shutdown()`（卸钩子 + 隐藏 + 销毁覆盖层窗口 + 释放图标副本与画布）。

### 修复

- **T-89 覆盖层显示与指针绘制缺陷（QA 第 1 轮）**：`find_mouse_win.rs::present` 在 `UpdateLayeredWindow` 之前先 `IsWindowVisible` 判定，不可见时 `ShowWindow(SW_SHOWNOACTIVATE)`——覆盖层窗口以 `WS_POPUP` 创建且无 `WS_VISIBLE`，而分层窗口不显示时 `UpdateLayeredWindow` 不会呈现任何内容（`hide()` 之后同样要重新显示），否则首次晃动与每次动画结束后的再次晃动都看不到放大指针；`find_mouse_paint.rs::blit_icon` 取临时画布源像素改为按临时画布自身行距（`scratch.width() * 4`，抽纯函数 `src_offset`），不再按本次绘制宽度换算（`DrawIconEx` 按画布行距写 DIB，77 宽画进 83 宽画布时有约 20% 像素错位，表现为放大指针逐行斜切），并新增 `find_mouse_paint_tests.rs` 3 项单测。顺带健壮性：`Canvas::new` 校验 `SelectObject` 返回值（失败即释放位图与 DC 并放弃本次动画）；`sync(true)` 与每次动画结束后按光标所在显示器 DPI 校准位移阈值（`session::cursor_dpi`，换到高 DPI 屏后不必等第一次动画播完才校准）；`on_shake` 再查一次 `find_my_mouse` 设置，避免关闭开关后队列里残留的晃动消息多播一次动画。
- 落地页 `#backup` 区块在英文 / 日文 360×640 与 390×844 下的横向溢出：`landing/responsive.css` 把 `.editor-grid` 单列改为 `minmax(0, 1fr)`，补 `.editor-copy { min-width: 0 }` 与标题/段落/CTA 的 `overflow-wrap: anywhere; white-space: normal`，纯静态、沿用既有断点、CSP 不变。
- `src\backup_restore_tests.rs` 的隔离配置闭环守卫兼容 Windows 反斜杠与正斜杠路径，避免 `.tmp\config-test` 被误拒。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全部通过（**287 passed / 0 failed / 1 ignored**，T-89 新增 30 项：detect 11 + anim 7 + geom 5 + paint 3 + 消息号/计时器 id 1 + settings_keys 1 + settings 1 + i18n 1）；落地页四语言键集一致与 360×640 / 390×844 × 4 语言横向溢出检查均为 0；`src` 无超 200 行文件（i18n 四文件贴边 200）。
- 统一门禁（QA，HEAD `2d8ffe1`）：`build.ps1 -NoZip -NoRestart` 构建成功；`scripts\probe-t39.ps1` **15/15**、`scripts\probe-t33.ps1` **13/13**；`--version` / `--core --version` / `--editor --version` 均为 2.0.118；T-86 回归与 `find_my_mouse` 隔离配置写盘 / `.bak` / 未知键保留 / 非法值拒绝全部通过；设置键 45 项、布尔 28 项；i18n 四语言键集一致（各 200 行）；`src` 309 个 `.rs` / 35,251 行无超 200 行文件。
- 版本升至 2.0.118（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.117] - 2026-12-30

### 新增

- **T-88a 设置面板布尔开关改为自绘开关（含行内说明）**：新增 `src\ui_toggle.rs`（+ `src\ui_toggle_tests.rs`，3 项纯逻辑单测）。27 个行为开关与「启动」页的开机自启开关从 `BS_AUTOCHECKBOX` 换成 `BS_OWNERDRAW` 按钮（不新建窗口类，保留 Tab 聚焦 / 空格 / `BN_CLICKED`，窗口文字即无障碍名称）：开关状态（0/1）存 `GWLP_USERDATA`（不分配堆内存，无生命周期与泄漏问题），`get` / `click`（翻转 + `InvalidateRect`）供保存与事件路径调用；`draw(&DRAWITEMSTRUCT)` 画行底色（按下 `ODS_SELECTED` 时 `COLOR_3DLIGHT`）、9pt 标题（`DT_END_ELLIPSIS`，禁用 `ODS_DISABLED` 转灰）、8pt 灰色行内说明、右侧 40×20 胶囊（开：`COLOR_HIGHLIGHT` 填充 + 描边；关：`COLOR_WINDOW` 填充 + `COLOR_GRAYTEXT` 描边；滑块 16px、内嵌 2px，开在右关在左）、`ODS_FOCUS` 时 1px 焦点框；按 `platform::dpi_of` 缩放并现建现删字体（字号随 DPI 跟随，不缓存句柄）；`hDC` 为空 / 尺寸为 0 / `CtlType != ODT_BUTTON` 时安全返回。纯函数 `switch_track(rc, on)`（轨道与滑块不越界且不重叠，比例随行高缩放）与 `switch_colors(on)`。说明键按控件 ID 依创建顺序（`DRAG` → `WINDOW_BEHAVIOR` → `SWITCH` → `APPEARANCE` → `LABEL_TOGGLE` → `MISC_TOGGLES`）反查 `ui_tooltip` 词条表，自启开关固定 `tip_autostart`，**未新增 i18n 词条**。
  - 接线：`ui_form_rows.rs::add_toggle` 改调 `toggle::create`（标题取 `i18n::t(设置键)`，不再传 label，`ui_form_build.rs::add_flag_toggle` 同步去掉 `label`）；`ui_form_autostart.rs` 自启控件同样改自绘、`autostart_wanted` 改 `toggle::get`；`ui_form_events.rs` 的 `BN_CLICKED` 分支在 `ID_TOGGLE_BASE..` 与自启控件上先 `toggle::click` 再置脏；`ui_form_save.rs` 保存循环改 `toggle::get`（不再 `BM_GETCHECK`）；`ui_form_window.rs` 新增 `WM_DRAWITEM` 分支（`CtlType == ODT_BUTTON` 时 `toggle::draw` 并返回 1），`ui_scroll.rs` 的转发臂加入 `WM_DRAWITEM`（自绘控件挂在滚动容器下，`WM_DRAWITEM` 先到容器再由容器转交窗体）；`w32.rs` 补 `BS_OWNERDRAW` / `WM_DRAWITEM` / `ODT_BUTTON` / `ODS_SELECTED|DISABLED|FOCUS`，删去已无用的 `BS_AUTOCHECKBOX` 与 `BST_CHECKED_VALUE`。
  - 行高与版面：`ui_metrics.rs` 新增 `TOGGLE_H = 36` / `TOGGLE_STEP = 40` 与 `toggle_rows_height(count)`，`GROUP_HEIGHTS` 重算为 0→360、1→400、2→240、3→258、4→262、5→152、6→240、7→146、8→`rows_height(4)`=144、9→80、10→`ABOUT_H`、11→156；`ui_form_appearance.rs` 的外观分组（高亮色 / 不透明度 / 3 个颜色行，y 整体 +28）与布局名标签分组（开关 + 下拉 + 2 颜色 + 3 数值，行位 64/92/120/148/176/204）重排，其它分组的重叠判定算法行 y 76→104。
  - 页面重排（守「默认窗口无滚动」577）：`ui_tabs.rs` 把「备份与恢复」分组从「常规」页移到「关于」页（常规 = 拖动与吸附 + 窗口行为 + 启动 = 510；关于 = 自绘卡片 264 + 备份 156 = 450），守门单测 `default_window_fits_every_page_without_scroll` 与 `pages_cover_all_groups_exactly_once` 未删除、未放宽，全部通过。
- **T-88b 两个枚举设置改为下拉选择**：新增 `src\ui_combo.rs`（4 项单测）。`OVERLAP_OPTIONS`（4 项：Smallest 0 / Largest 1 / Positional 2 / ClosestCenter 3）与 `PLACEMENT_OPTIONS`（7 项：TopLeft 0 / TopCenter 1 / TopRight 2 / **Center 3** / BottomLeft 4 / BottomCenter 5 / BottomRight 6）按上游 `FancyZonesLib\Settings.h:14-35` 实读校正（上游**没有**「左中 / 右中」两项）；`options_for(setting_key)`、`default_for`（算法 0、位置 1，与 `settings_load::in_range_or` 的上游默认一致）、`index_of(opts, value, default)`（值不在表内回落默认项）、`value_of(opts, index, default)`（下标越界回落默认值）、`fill(combo, opts, index)`（`CB_RESETCONTENT` + `CB_ADDSTRING` 当前语言文案 + `CB_SETCURSEL`）、`get(combo, opts, default)`（`CB_GETCURSEL < 0` 回落默认）与 `Form::save_combos()`（保存时读选中项写 `set_int`，并把越界选值归位到默认项以保持回显与落盘一致）。
  - 接线：`ui.rs` 的 `Form` 增 `combos: Vec<(&'static str, HWND)>`（`ui_open.rs` 字面量补 `combos: Vec::new()`），`ui_ids.rs` 增 `ID_COMBO_BASE = 190`；`ui_form_rows.rs` 新增 `add_combo_row(group, y, id)`（`STATIC` 标签 + `COMBOBOX`，`CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP`，创建高度 200 逻辑像素以给出展开列表高度，压成行高会让下拉只剩一项可见）；`ui_form_appearance.rs` 的 `fancyzones_layoutNameLabelPlacement` 与 `fancyzones_overlappingZonesAlgorithm` 由 `add_int_row` 改 `add_combo_row`（字号 / 内边距 / 时长仍为整数输入 + 范围 clamp）；`ui_form_events.rs` 的 `CBN_SELCHANGE`（`ID_COMBO_BASE..`）置脏；`ui_form_save.rs` 在整数行保存后调 `save_combos()`。

### 变更

- 四语言 i18n 新增 11 个下拉选项词条（`opt_overlap_smallest` / `opt_overlap_largest` / `opt_overlap_positional` / `opt_overlap_closest_center`、`opt_place_top_left` / `opt_place_top_center` / `opt_place_top_right` / `opt_place_center` / `opt_place_bottom_left` / `opt_place_bottom_center` / `opt_place_bottom_right`），并把两条标签改短、去掉开发者口径：`fancyzones_layoutNameLabelPlacement` →「标签位置」/「標籤位置」/`Label placement`/「ラベル位置」、`fancyzones_overlappingZonesAlgorithm` →「重叠判定算法」/「重疊判定演算法」/`Overlap algorithm`/「重なり判定アルゴリズム」；四个语言文件各合并一行短行腾位，仍 198 行、键集完全一致。
- 纯搬迁（为守住单文件 200 行，行为不变）：控件 ID 常量移到新文件 `src\ui_ids.rs`（`ui.rs` 用 `use ids::*;` 再导出）；颜色行与整数行构建从 `ui_form_rows.rs` 移到新文件 `src\ui_form_fields.rs`；关于页 GDI 助手（`ui_about_gdi.rs`）可见性 `pub(super)` → `pub(crate)` 供自绘开关复用。
- 版本升至 2.0.117（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）；`README.md` 同步面板描述（27 个自绘开关 + 2 个下拉的控件构成、行内说明与 Dropdown 说明、备份与恢复已移到「关于」页）；`docs\TASKS.md` 的 T-88 段补本轮进展；`docs\STATE.md` 追加第 101 轮。

### 文档

- 按 QA 报告修正三处文档瑕疵：`docs\TASKS.md` 的 T-87 条目把 `docs\upstream-parity-audit.md` 行数由 728 改为实测 731（`wc -l`）；`docs\upstream-parity-audit.md` §10 的 CFG-01 措辞改为「placement / algorithm 对齐上游越界忽略，opacity 上游不校验、本地按 0–100 越界回落默认属有意收紧」；同文件把圆角还原的依据由 `WorkArea::Unsnap` 改为上游真实调用点（`WindowDrag.cpp:133`、`WindowMouseSnap.cpp:134` 的 `ResetRoundCornersPreference` 与 `LayoutAssignedWindows.cpp:20` 的 `DisableRoundCorners`）。

### 验证

- `. .\.tmp\msvc-lib\env.ps1` 后 `cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **257 passed / 0 failed / 1 ignored**（基线 250，净增 7：`ui_toggle` 3 + `ui_combo` 4）；`src` 293 个 `.rs` / 33,397 行全部 ≤200 行（贴边 200：`ui_toggle.rs`、`settings_keys.rs`、`window_move.rs`、`settings_load.rs`、`desktop.rs`、`backup_restore_tests.rs`；i18n 四文件 198）。
- 偏离规格（已在 TASKS 记录）：行内说明为单行、超宽省略（36px 行高放不下两行 8pt 文本，加高行距会让常规 / 外观页超过 577 可视高度，守门单测不允许放宽；代码保留「放得下就折行」的自适应分支，完整文案仍在悬浮提示里）；`switch_track(rc, on)` 多一个 `on` 参数、`switch_colors(on)` 返回系统色下标；开关状态用 `GWLP_USERDATA` 存 0/1 而非 `Box<ToggleState>`。
- 未做（留待统一门禁）：`build.ps1 -NoRestart`、`scripts\probe-t39.ps1` / `probe-t33.ps1`、T-86 回归与真实窗口可视验收（胶囊对齐、行内说明在 100% / 125% / 150% DPI 下的省略、下拉展开高度）。

## [2.0.116] - 2026-12-30

### 修复

- **T-87 上游逐模块比对后的稳定性 / 鲁棒性修复**（依据 `docs\upstream-parity-audit.md` 的 9 条「本轮」项，改动 10 个既有源文件，不新增源文件、不新增依赖、不新增 i18n 键）：
  - **窗口放置语义与外观还原（DRG-01/02/03、WIN-01）**：`fzcore\window_move.rs` 新增纯函数 `plan_placement(show_cmd, visible, snap) -> PlacementPlan` 与 `place_window` / `move_window_to_zone`，`snap_to_zones` 改走 `move_window_to_zone`（吸附语义：最大化窗口先解除最大化、落在目标矩形后**不重新最大化**，对齐上游 `WindowUtils::SizeWindowToRect` 的 `snapZone = true`），`move_window_to` 保留迁移语义（跨屏轮转等仍保持最大化）；`fzcore\window_state.rs` 的拖拽透明化改存 `LayeredSaved{exstyle, cr_key, alpha, dw_flags, has_attrs}`（对齐上游 `WindowDrag` 保存 `crKey/alpha/dwFlags`），原本已分层的窗口退出拖拽后不再丢 alpha，`SetWindowLongPtrW` / `SetLayeredWindowAttributes` 检查返回值、失败只记日志不 panic，`forget_window` 联动 `window_corner::forget`；`fzcore\window_corner.rs` 取消圆角前先用 `DwmGetWindowAttribute` 保存窗口原有圆角偏好，新增 `restore` / `forget`，关闭设置时不再写死 `DWMWCP_DEFAULT`（老系统不识别该属性时静默忽略）。
  - **拖拽入口过滤、覆盖层清理与圆角还原（DRG-04、OVL-01）**：`fzcore\drag_snap.rs` 新增 `can_start`（覆盖层窗口 / 不可处理窗口 / 提权窗口 / 尺寸光标四项合并）与 `cursor_is_size`（`GetCursorInfo` 与四种 `IDC_SIZE*` 光标句柄比对，对齐上游 `IsCursorTypeIndicatingSizeEvent`），拖边框缩放不再误入吸附拖拽；`fzcore\drag.rs` 的入口过滤收敛为一行调用，两个「未吸附 / 离开分区」分支在 `window_props::clear` 之后补 `window_corner::restore`（对齐上游 `WorkArea::Unsnap`）；`fzcore\overlay.rs` 新增 `prune()`（销毁窗口已失效或其显示器已消失的覆盖层并移出注册表与绘制负载），`fzcore\app_runtime.rs` 的 `WM_DISPLAYCHANGE` 分支调用它。
  - **配置读取与热加载兜底（CFG-01/02/03）**：`fzcore\settings_load.rs` 新增 `in_range_or(value, min, max, fallback)`，`overlapping_algorithm`（0–3）、`layout_name_label_placement`（0–6）、`highlight_opacity`（0–100）越界时改为**回落默认值**而非夹取到边界（对齐上游 `Settings.cpp` 的 placement / algorithm 校验）；`fzcore\default_layouts.rs` 的 `load()` 在 `default-layouts.json` 解析失败时**不写缓存**（拆出 `load_with` 注入读取器），半截写入 / 坏 JSON 后下一次查询或配置重载可自动重试；`fzcore\watch_event.rs` 的监视线程退出前 `FindCloseChangeNotification` 关闭通知句柄，不再泄漏。
  - `src\fzcore\settings_tests.rs` 随越界语义更新两条断言（`highlight_opacity` 150 → 50、`layout_name_label_placement` 12 → 1、`overlapping_algorithm` 输入改 9 仍为 0）并新增 `in_range_or` 单测；`docs\upstream-parity-audit.md` 中登记的「遗留」项（含 PROC-01 托盘拉起编辑器不写 `editor-parameters.json`、ROB-01/ROB-02）本轮**维持登记**，不扩大范围。

### 变更

- 版本升至 2.0.116（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。
- 新增 `docs\upstream-parity-audit.md`（T-87 逐模块比对台账、系统设计、任务分解与 §10 代码改动索引）；`docs\STATE.md` 追加第 100 轮；`docs\TASKS.md` 将 T-87 从未完成区迁入「已完成」区顶部。

### 验证

- `cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **250 passed / 0 failed / 1 ignored**（相对 HEAD 的 245 项净增 5 项：`plan_placement` 语义 1、圆角保存/还原 1（原 1 项扩为 2 项）、尺寸光标判定 1、默认布局失败不重缓存 1、`in_range_or` 1）；`src` 288 个 `.rs` / 32,864 行全部 ≤200 行（贴边 200：`window_move.rs`、`settings_load.rs`、`desktop.rs`、`settings_keys.rs`、`i18n\{en,ja,zh_cn,zh_tw}.rs`）。未做（留待统一门禁）：`build.ps1 -NoRestart`、`scripts\probe-t39.ps1` / `probe-t33.ps1`、真实窗口拖拽与高 DPI 人工可视验收。

## [2.0.115] - 2026-12-30

### 修复

- **布局编辑器预览区离屏双缓冲，消除拖拽/缩放时的闪烁与撕裂**：
  - 新增 `src\editor_backbuffer.rs`：缓存与客户区同尺寸的兼容位图和内存 DC；`WM_PAINT` 中整帧（客户区底色 + 分区预览 + 网格选区高亮）先在离屏位图画完，再一次性 `BitBlt` 上屏，不再逐笔露出中间态。位图随客户区尺寸（含 DPI 缩放后的版面变化）重建，`Drop` 在 `WM_DESTROY` 释放 `Editor` 时选回原位图再删位图/DC，避免 GDI 泄漏。新增 3 项单测（`src\editor_backbuffer_tests.rs`）覆盖同尺寸复用、尺寸变化重建与释放后重建。
  - `src\editor_paint.rs` 抽出 `draw_frame` 与 `redraw_preview` / `redraw_all`：拖拽分区、拖动网格边线、切换布局等只失效 `preview_rect` 且 `erase = false`，并 `UpdateWindow` 同步刷新；`WM_SIZE` 整窗不擦底色同步重绘，窗口类移除 `CS_HREDRAW | CS_VREDRAW`；`WM_ERASEBKGND` 维持 `TRUE`，未引入 `WS_EX_COMPOSITED`（避免 SysListView32 渲染异常）。`editor_preview::paint` 与 `editor_probe_checks` 的既有绘制复用保持不变。
- **双击托盘图标改为打开设置面板**：`src\tray_wnd.rs` 的 `WM_TRAY / WM_LBUTTONDBLCLK` 改为向自身投递 `WM_OPEN_SETTINGS`（在构造 `&mut Tray` 之前处理的既有安全路径），不直接调 `ui::open()`，规避模态窗口消息重入导致的 `&mut Tray` 重复借用；右键菜单「打开布局编辑器」(`ID_EDITOR`) 与设置面板布局列表双击进编辑器保持不变。

### 变更

- 版本升至 2.0.115（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）；`README.md` 与 `docs\architecture.md` 同步托盘双击与预览双缓冲说明（`docs\troubleshooting.md` 原已写「双击图标打开设置面板」，核对一致）。

### 验证

- `cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **245 passed / 0 failed / 1 ignored**（本轮新增 3 项离屏缓冲单测）；`src` 无超 200 行文件。未做：真实窗口拖拽/高 DPI 下的人工可视验收与 `build.ps1` 产物构建。

## [2.0.114] - 2026-12-30

### 新增

- **提权窗口警告开关与气泡「不再提示」按钮（T-86）**：
  - `settings.json` 新增 `enable_warnings_elevated_apps`（默认 `true`，对齐上游同名键）：加入 `settings_keys.rs` 白名单（`SETTINGS_KEYS` 43→44、`BOOL_KEYS` 26→27）与常量 `ENABLE_WARNINGS_ELEVATED_APPS`，走既有 `store::Store` 读写层（保留未知键、`.bak` 备份、临时文件替换与写后校验）；`store.rs` 新增纯变更函数 `Store::disable_elevated_warnings`（`#[cfg_attr(not(windows), allow(dead_code))]`），设置面板「高级 → 其它」新增「提示提权窗口警告」开关（沿用 `ID_TOGGLE_BASE` 区间与 `WM_COMMAND` 分发，`ui_metrics.rs` 的「其它」分组由 2 行改 3 行、重叠算法行下移）。
  - 本体 `fzcore\elevation.rs` 的 `warn_once()` 触发前先读该设置：新增纯函数 `warnings_enabled_in`（键缺失默认 true）与 `should_warn`（关闭时不弹气泡、不消耗 `WARNED` 一次性名额；开启时维持每会话一次）。
  - 托盘气泡改为原生 Win32 置顶工具窗口（新 `src\tray_warning.rs` + `src\tray_warning_paint.rs`）：`tray.rs::balloon_warning` 转调 `tray_warning::show`，绘制警告标题与自动换行正文并带「不再提示」按钮（`WS_TABSTOP|BS_PUSHBUTTON`，点击后经 `Store` 写回 `enable_warnings_elevated_apps=false` 并保存，随后 `WM_DESTROY` 释放字体/数据）；气泡落在任务栏右下角上方，15 秒自动收起，重复请求替换旧气泡；`tray_wnd.rs` 的 `WM_ELEVATION_WARNING` 分支与四语言 `elevated_warn_title` / `elevated_warn_body` 不变。
  - 四语言新增 `enable_warnings_elevated_apps` / `tip_elevated_warnings` / `elevated_warn_dismiss`（合并到既有长行，四个语言文件均保持 200 行、键集完全一致）；`ui.rs` 的 `MISC_TOGGLE` 扩为 `MISC_TOGGLES`（两项），`ui_tooltip.rs` 的 `TIPS` 26→27。
  - 纯逻辑单测：`settings_keys.rs`（新键在白名单与布尔集合、`--set` 取值校验）、`fzcore\elevation.rs`（默认值与设置门控、关闭不消耗本会话提示名额）、`store_tests.rs`（`Store::disable_elevated_warnings` 写回且保留未知键、经 `Store` 持久化后 `.bak` 为旧内容且无 `.tmp` 残留）、`i18n\tests.rs`（新键四语言齐全）。

### 变更

- 将 `docs\TASKS.md` 中全部已完成任务（87 条详细条目及原「未完成」区的历史完成摘要）完整迁移至 `docs\tasks-done.md`，逐字段原样保留标题、描述、优先级、完成时间与验证记录；`docs\TASKS.md` 现仅保留未完成任务（当前 0 项）、受阻项与「明确不做」清单。
- 版本升至 2.0.114（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

### 验证

- `cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **242 passed / 0 failed / 1 ignored**（本轮新增 6 项；含并行会话的备份与文档归档改动）；`src` 无超 200 行文件（`settings_keys.rs` / 四个语言文件 / `desktop.rs` / `backup_restore_tests.rs` 恰 200，`ui.rs` 195，`tray.rs` 197，`tray_warning.rs` 151，`tray_warning_paint.rs` 115）。

### 文档

- `README.md` 移除「暂未提供：提权窗口警告气泡的『不再提示』按钮与 `enable_warnings_elevated_apps` 开关」，补能力说明、FAQ 关掉警告气泡的做法，设置键数量 43→44（布尔 26→27）；`docs\settings-reference.md`、`docs\troubleshooting.md`、`docs\architecture.md`、`AGENTS.md`、`docs\STATE.md`、`docs\TASKS.md` / `docs\tasks-done.md` 同步。

## [2.0.113] - 2026-12-30

### 新增

- **编辑器内 0–9 快速切换热键即时录制**：`editor_hotkey.rs` 在 `EN_CHANGE` 时调用 `on_hotkey_change`，按 0–9 即刻录入（连续输入取末位数字）、清空即取消、非法字符还原上次合法值；即时比对 `layout_hotkeys::map()` 提示数字是否被其它布局占用（`editor_hotkey_taken`）或录制成功（`editor_hotkey_recorded`），点「保存」仍走原有冲突校验并写 `layout-hotkeys.json`。新 `src\editor_hotkey_record.rs` 提供纯解析 `parse_input` 与单测；`Editor` 新增 `hotkey_value` / `hotkey_syncing` 字段屏蔽回显触发的递归变更；四语言新增 `editor_hotkey_recorded`，并合并 `editor_quick_hotkey` / `editor_hotkey_none` 行保持 199 行。

### 修复

- `on_hotkey_change` 可见性由 `pub(super)` 改为 `pub(crate)`（跨 `editor::ui::hotkey` 与 `editor::commands` 调用），并清理 `editor_hotkey.rs` 中重复的 `parse_input` 定义与测试，统一使用 `editor_hotkey_record.rs`。

### 验证

- `cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **225 passed**；`src` 无超 200 行文件（`ui.rs` / `desktop.rs` 恰 200，四个语言文件均 199）。
- `.\build.ps1 -NoZip -NoRestart` 通过（release 编译 37.03s，`app\` 0.9 MB / 3 文件）；`.\scripts\probe-t39.ps1` **15/15 通过**（汇总 `6 passed, 0 failed`，真实配置未变）；`.\scripts\probe-t33.ps1` **13/13 通过**。

### 文档

- 版本升至 2.0.113（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）；`README.md` / `docs\troubleshooting.md` 移除「编辑器内录制热键未提供」并同步录制说明；`docs\architecture.md`、`AGENTS.md`、`docs\STATE.md`、`docs\TASKS.md` 同步。

## [2.0.112] - 2026-12-30

### 修复

- **落地页与文档体积数字更正**：把 `index.html`（meta / og / twitter / 首屏 / 统计栏 / 功能 / 项目数据 / 平台描述）、四语言字典 7 个键（`meta.description`、`meta.ogDescription`、`hero.lead`、`hero.statSizeValue`、`features.lead`、`metrics.sizeNewValue`、`platforms.winDesc`）、`README.md` 与 `docs\landing-page.md` 中的旧产物 `745 KB` / `~745 KB` 统一改为「约 900 KB」（英文 `about 900 KB` / `~900 KB`，繁中与日文「約 900 KB」）；`≈ 99.9%` 体积缩小结论保持不变（1 − 899.5 / (678.9 × 1024) ≈ 99.87%）。
- **落地页编辑器陈旧文案更正**：`editor.b4` 及四语言对应词条由「内置模板与画布式布局编辑尚未提供」改为「支持内置网格模板、画布式分区编辑与拖动调整，保存后本体热加载立即生效」，与已实现的模板、画布编辑、八向缩放磁吸与网格边线调比例能力一致，且不依赖版本号。

### 验证

- `node --check landing/i18n/*.js landing/i18n.js landing/theme.js` 通过；脚本核对四语言各 181 键且键集一致、`index.html` 的 175 个 i18n 键全部存在、默认简中逐项一致、无内联 script/style 属性、20 处本地相对资源全部存在、无 `2.0.` 硬编码版本号、无 `745 KB` 残留。
- `. .\.tmp\msvc-lib\env.ps1` 后 `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 均通过（224 passed; 0 failed）。

### 文档

- 版本升至 2.0.112（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.111] - 2026-12-30

### 新增

- **编辑器交互补齐（画布八向缩放 + 磁吸对齐，网格边线调比例）**：
  - 画布布局：缩放手柄由仅右下角扩展为四角与四边中点共 8 向（新 `src\editor_canvas_resize.rs`：`handle_at` 返回 `(分区索引, Anchor)`，上层分区优先、按命中半径判定边或角；`resize_zone(origin, anchor, dx, dy, ref_w, ref_h)` 按锚点移动对应边，最小边长 5%、钳制在参考区域内）；拖动移动或缩放时磁吸对齐（新 `src\editor_canvas_snap.rs`：阈值为预览区 8px 换算的参考坐标量，吸附目标为参考区域边界/中线与其它分区的边缘；移动吸附左/中/右与上/中/下，缩放只吸附正在拖动的边）。
  - 网格布局：拖动内部行/列边线调整相邻两段比例（新 `src\editor_grid_resize.rs`：`divider_at` 按归一化阈值命中更近的水平/垂直边线，`resize_percents` 只重分配两侧两段并保持其总和，每段下限为总和的 5%，靠近均分位置时磁吸对齐）；新 `src\editor_grid_divider.rs` 负责拖动状态与松手写回（无改动不写盘、写盘失败回滚重读）；新 `src\editor_data_percents.rs` 的 `save_percents` / `save_percents_in` 只改 `info.rows-percentage` / `columns-percentage`，保留未知字段与 `.bak` 备份，拒绝非正整数与非网格布局。
  - 拖动期间实时预览：`editor_preview::preview_zones` 对网格布局改用内存态比例（新 `zone_geometry::zones_from_grid` 与 `fzcore::zones::zones_for_normalized`，后者从 `zones_for` 拆出的像素换算与间距规则）；画布布局沿用内存态 `canvas::preview_zones`。
  - 状态栏与提示：新词条 `editor_grid_resized`（四语言齐全）；`editor_grid_hint` / `editor_canvas_hint` 四语言更新为「拖动网格边线可调整行列比例」「拖动八向手柄可缩放（自动磁吸对齐）」。
  - 编辑器 `--probe` 第 6 项 `check_grid` 追加 `save_percents_in` 写回校验（行 `[4000, 6000]` / 列 `[3500, 6500]` 回读一致）；探针项数与脚本断言数不变。

### 测试

- 新增 `src\editor_canvas_snap_tests.rs`（3 项：阈值换算、移动吸附、缩放只吸附拖动边）、`src\editor_grid_resize_tests.rs`（3 项：边线命中、两侧重分配与磁吸、三列与非法下标）、`src\editor_data_percents_tests.rs`（2 项：保留未知字段与备份、拒绝非法输入与非网格布局）；`editor_canvas_tests.rs` 手柄断言更新为 `Anchor` 并新增 `resize_zone_supports_eight_anchors_with_clamping`。
- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` **224 passed**；`src` 无超 200 行文件（`ui.rs` / `desktop.rs` 恰 200，`zh_cn.rs` / `zh_tw.rs` / `en.rs` / `ja.rs` 199）。
- `.\build.ps1 -NoZip -NoRestart` 通过（release 编译 37.34s，`app\` 0.9 MB / 3 文件）；`.\scripts\probe-t39.ps1` **15/15 通过**（第 6 项「编辑器布局编辑写回（网格/画布/默认）」含新增的行列百分比写回校验，汇总 `6 passed, 0 failed`，真实配置三文件未变）；`.\scripts\probe-t33.ps1` **13/13 通过**。调试版 `target\debug\rust-fancyzones.exe --editor --probe` 在 `.tmp\probe-t84` 隔离空目录实跑时第 6 项 PASS（空目录缺夹具致第 1 项按预期 FAIL，未作为验证依据）。

### 文档

- 版本升至 2.0.111（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）；`README.md` 编辑器能力与「暂未提供」同步（已补齐的三项移出未提供清单，暂未提供仅保留编辑器内录制快速切换热键）；`docs\troubleshooting.md`、`docs\architecture.md`、`AGENTS.md` 模块表、`docs\STATE.md`、`docs\TASKS.md` 同步。

## [2.0.110] - 2026-12-30

### 修复

- **落地页消除硬编码版本号漂移**：`badge.version` 由具体版本号改为永不过期的发布入口文案（简中「最新版本见 Releases」/ 繁中「最新版本見 Releases」/ en「Latest on Releases」/ ja「最新は Releases」），首屏与下载区对应徽章改为指向 `https://github.com/sutchan/rust-fancyzones/releases/latest` 的链接；`editor.lead` 四语言与 `index.html` 默认简中去除历史版本号 `v2.0.73` / `v2.0.78` 改为不依赖版本号的措辞。徽章容器 ARIA 从 `role="list"` 调整为 `role="group"` 并移除子项 `role="listitem"`，避免覆盖链接语义。四语言字典仍为各 181 键、键集一致、无空值，`index.html` 默认简中与 `zh-cn.js` 逐项一致，`landing\` 与 `index.html` 中已无 `2.0.` 版本号。

### 验证

- `node --check landing/i18n/*.js landing/i18n.js landing/theme.js` 通过；脚本核对四语言各 181 键且键集相同、`index.html` 的 175 个 i18n 键全部存在、默认简中文本一致、无内联 script/style 属性、20 处本地相对资源全部存在。
- `grep -rn "2\.0\." landing index.html` 无匹配；两处版本徽章均链接 `releases/latest`。
- `. .\.tmp\msvc-lib\env.ps1` 后 `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（215 passed; 0 failed）均通过。

### 文档

- 版本升至 2.0.110（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.109] - 2026-12-30

### 新增

- **落地页项目徽章与「项目数据」区块**：首屏 `.hero-copy` 新增 6 枚紧凑徽章（版本 / MIT License / Rust·Win32 / Windows 10 / 11 / 0 .NET / 1 exe·3 角色）；`#features` 与 `#steps` 之间新增 `#metrics` 项目数据区块（745 KB vs 678.9 MB 体积对比条与 ≈ 99.9% 缩小、43 个设置键的 6 类构成、5 个设置标签页、1 exe : 3 角色、3 个交付文件、4 种界面语言、2 个直接依赖 crate、2 道更新校验、0 .NET 依赖）；下载区新增仓库元信息徽章（GitHub `sutchan/rust-fancyzones`、MIT、版本、README 文档、非官方声明）。徽章全部由 HTML + CSS + 本地 24×24 SVG 实现（无 `style` 属性、无外部图片请求），遵守 `vercel.json` CSP；新样式集中在 `landing\badges.css`（75 行，未改 `base.css`）。体积描述由约 1.5 MB 更正为约 745 KB；四语言字典同步至各 181 键，键集一致、无空值，`index.html` 默认简中文案与 `zh-cn.js` 一致。

### 验证

- `node --check landing/i18n/*.js landing/i18n.js landing/theme.js` 通过；脚本核对四语言各 181 键且键集相同、`index.html` 的 175 个 i18n 键全部存在、无内联 script/style 属性、20 处本地相对资源全部存在、`landing\badges.css` 75 行（≤200）。
- 本地静态服务器 + 内置浏览器检查 375 / 768 / 1440 宽 × 深浅色主题 × 四语言无横向溢出，控制台无错误。
- `. .\.tmp\msvc-lib\env.ps1` 后 `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（215 passed; 0 failed）均通过。

### 文档

- `docs\landing-page.md` 同步 `landing\badges.css`、181 键与徽章/数据区块维护说明。
- 版本升至 2.0.109（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.108] - 2026-12-30

### 修复

- **`scripts\probe-t39.ps1` 补回 UTF-8 BOM**：该脚本在 96c63c9 落盘时丢失 BOM，Windows PowerShell 5.1 按系统 ANSI 解析导致中文断言标签乱码并报语法错误（无法运行）；已补回 `EF BB BF` 头，四个中文断言与汇总标签恢复正常解析。

### 验证

- `.\build.ps1 -NoZip -NoRestart`：`cargo build --release --locked` 通过，`app\` 产物 0.9 MB / 3 文件（`rust-fancyzones.exe` 921,088 字节，v2.0.108 资源）。
- `.\scripts\probe-t39.ps1`：**15/15 通过**（含第 6 项「编辑器布局编辑写回（网格/画布/默认）」、汇总 `6 passed, 0 failed`、退出码 0、真实配置三文件哈希未变）。
- `.\scripts\probe-t33.ps1`：**13/13 通过**（隔离配置与真实配置均未被改写）。

### 文档

- 更正 v2.0.107 记录中探针脚本断言数（15 项，非 17 项）。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 94 轮 / T-83 记录。
- 版本升至 2.0.108（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.107] - 2026-12-30

### 变更

- **编辑器 `--probe` 扩展写回校验**：新增第 6 项探针「编辑器布局编辑写回（网格/画布/默认）」（新 `src\editor_probe_edits.rs`，在配置目录下独立子目录 `edits-check` 自建夹具，跑完即删、不触碰主 fixture 与真实配置）：① 网格：用 `editor_grid::merge` 合并首行两格并 `save_cell_map_in` 写回 `info.cell-child-map`，回读单元格映射一致且 `extra-node` / `unknown-info` 保留；② 画布：`canvas::moved` 移动首个分区并 `canvas::add_at` 新增分区后 `save_canvas_in` 写回 `info.zones`，回读分区与参考尺寸一致且 `ref-width` / `unknown-info` 保留；③ 默认布局：`set_default_in` 写水平默认（校验 `type:"custom"`、`spacing:24`、`show-spacing:false`）、`default_uuids_in` 读回该 uuid 且垂直为空、`reset_default_in` 移除条目后读回为空。`editor_data.rs` 重导出 `save_cell_map_in` / `save_canvas_in` / `set_default_in` / `reset_default_in` / `default_uuids_in`；`scripts\probe-t39.ps1` 断言第 6 项 PASS、汇总改 `6 passed, 0 failed`（共 15 项断言）。验证：调试版 `target\debug\rust-fancyzones.exe --editor --probe` 在 `.tmp` 隔离配置实跑 `PROBE SUMMARY: 6 passed, 0 failed`（退出码 0）；发布版与脚本实跑见 v2.0.108。

### 文档

- `docs\architecture.md`、`AGENTS.md`：编辑器模块表补 `editor_probe_edits`，探针计数改为六项。
- `docs\troubleshooting.md`：`--editor --probe` 说明补本次三项写回校验。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 93 轮 / T-82 记录。
- 版本升至 2.0.107（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.106] - 2026-12-30

### 新增

- **编辑器默认布局可视化管理**：布局编辑器新增「默认…」按钮（菜单：设为水平默认 / 设为垂直默认 / 恢复水平默认 / 恢复垂直默认），把选中的自定义布局写入 `default-layouts.json`（对齐上游 `FancyZonesEditorIO::SerializeDefaultLayouts`：条目 `{monitor-configuration-type: "horizontal"|"vertical", layout: {uuid, type: "custom", show-spacing?, spacing?}}`，网格附带间距字段、画布仅 uuid/type；同方向条目替换、保留其它方向 / 未知配置类型条目与未知字段，经 `store::write_verified` 备份与写后校验）；「恢复默认」移除该方向条目，本体回退内置默认（水平 `priority-grid` 3 区、垂直 `rows` 3 区）；删除布局时同步清理引用它的默认条目（对应上游 `DefaultLayoutsModel::Reset(uuid)`）。列表条目以 `[水平默认]` / `[垂直默认]` 标记当前默认布局，写回后状态栏提示并刷新列表。新增 `src\editor_data_default.rs`（`set_default_in` / `reset_default_in` / `clear_referencing` / `default_uuids_in` 与 4 个单测）、`editor_default_menu.rs`（弹出菜单与 `Action`）；`editor_ui` 增 `ID_DEFAULTS` 与 `btn_defaults`；`editor_commands` 列表文本带默认标记、按钮禁用/启用；`editor_commands_ops` 增 `defaults_menu`；保存写回拆到 `editor_commands_save.rs`，窗口创建与消息循环拆到 `editor_ui_run.rs`（保持源文件 ≤200 行）；四语言新增 `editor_defaults` / `editor_default_set_h|v` / `editor_default_reset_h|v` / `editor_default_horizontal|vertical` / `editor_default_set` / `editor_default_reset` / `editor_default_tag_h|v` 共 11 键。

### 文档

- `README.md`、`docs\troubleshooting.md`：编辑器能力补默认布局管理，能力边界去掉「默认布局未可视化管理」。
- `docs\architecture.md`、`AGENTS.md`：编辑器模块表补 `editor_data_default` / `editor_default_menu` / `editor_commands_save` / `editor_ui_run`。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 92 轮 / T-81 记录。
- 版本升至 2.0.106（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.105] - 2026-12-30

### 新增

- **编辑器画布布局编辑**：在原生编辑器的分区预览区，对画布（canvas）布局支持鼠标自由编辑：拖动分区移动、拖动右下角手柄（预览区 10px 命中半径）缩放、双击分区删除（至少保留一个分区，否则状态栏提示）、双击空白处新增约 1/4 画布大小的分区（居中于光标并钳制在参考区域内）；拖动时预览实时反映内存中的分区位置（`canvas::preview_zones`，不读盘），松开鼠标或增删后写回 `custom-layouts.json` 的 `info.zones`（保留 `ref-width` / `ref-height` 与未知字段，备份 + 写后校验，非画布布局拒绝写入），写盘失败时重新读取布局丢弃未保存改动。新增 `src\editor_canvas.rs`（`CanvasZone` / `CanvasInfo`、`parse` 参考尺寸缺失回退最大外延、`clamp_zone` / `moved` / `resized` / `zone_at` / `handle_at` / `add_at` / `remove` / `preview_zones`）、`editor_canvas_tests.rs`（6 个单测）、`editor_canvas_drag.rs`（拖拽态与预览像素 ↔ 参考坐标换算）、`editor_canvas_ui.rs`（`on_pointer` 按布局类型分发、画布鼠标交互与写回）、`editor_data_canvas.rs`（`save_canvas` 与 2 个单测）；`EditorLayout` 增 `canvas: Option<CanvasInfo>`，`editor_preview::preview_zones` 优先用内存画布分区，`editor_commands::select_index` 选中画布布局时状态栏显示操作提示；四语言新增 `editor_canvas_hint` / `editor_canvas_changed` / `editor_canvas_keep_one`。
- 说明：未移植上游的 8 向缩放手柄、磁吸对齐与边缘吸附；新增分区用双击空白处手势（上游为「+」按钮），删除无 Delete 键入口。

### 文档

- `README.md`、`docs\troubleshooting.md`：编辑器能力与边界补画布布局编辑。
- `docs\architecture.md`、`AGENTS.md`：编辑器模块表补 `editor_canvas*` / `editor_data_canvas` / `editor_paint` / `editor_grid*` / `editor_data_cells`。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 91 轮 / T-80 记录。
- 版本升至 2.0.105（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.104] - 2026-12-30

### 修复

- **快速布局热键切换后立即刷新拖拽高亮**：拖拽过程中用 `Win+Ctrl+Alt+数字` 切换布局时，立即按新布局重算当前显示器分区并清空初始高亮（此前要等指针移动才刷新），对齐上游 `SwitchLayout` 的 `MoveSizeUpdate`。抽出 `drag_wheel::refresh_after_switch`（滚轮切换与键盘快速切换共用），`drag.rs` 重导出为 `refresh_after_switch`，`commands::apply_layout_hotkey` 在 `reload_applied` 后调用。
- **快速布局热键非拖拽时要求松开 `Shift`**：对齐上游 `changeLayoutWhileNotDragging`（`!dragging && !shift && win && ctrl && alt && digit`），拖拽中不限制 `Shift`（`changeLayoutWhileDragging`）。`keyboard_match::is_quick_layout` 增 `dragging` 参数，`classify` 与 `keyboard.rs::on_key_message` 传入 `drag::is_active()`；单测补 `Shift` 组合不触发断言。
- 核对结论：滚轮切换方向（上滚后退 / 下滚前进）、增量累积与吞掉滚轮事件、候选列表（带热键的自定义布局按热键顺序，少于 2 个回退全部自定义布局）及 `PickNextLayoutId` 行为均与上游一致，无需改动。

### 文档

- `docs\STATE.md` / `docs\TASKS.md`：新增第 90 轮 / T-79 记录。
- 版本升至 2.0.104（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.103] - 2026-12-30

### 变更

- **设置面板「关于」页视觉重设计**：去掉原来的 `BS_GROUPBOX`（分组下标 10）+ 4 行 STATIC 文本，改为一整张自绘白底圆角卡片。新窗口类 `FZAbout`（`ui_classes.rs` 的窗口类表 3→4 项）：`WM_SIZE` 用 `CreateRoundRectRgn` + `SetWindowRgn` 按客户区设圆角裁剪（圆角取逻辑 10px 的椭圆直径，区域交给系统后不再删除），`WM_ERASEBKGND` 返回 1，`WM_PAINT` 先在内存 DC 的兼容位图上画完整张卡片再 `BitBlt(SRCCOPY)` 回窗口 DC（取不到位图时回退直接绘制，位图与 DC 在所有路径释放），`WM_DESTROY` 释放字体与图标并释放状态对象；入口沿用 `modal_active()` 与空指针保护。
- 卡片版面（逻辑像素 @96dpi 按 `dpi / 96.0` 缩放，配色全部走 `GetSysColor`，不写死 RGB，随高对比度/主题走）：内边距 22 → 56px 应用图标（`icon::app_icon`，取不到回退 `icon::tray_icon`，`DrawIconEx(DI_NORMAL)`）→ 文本列 `x = PAD + 56 + 16`（15pt 粗体标题取 `about_version` 模板 `{0}` 之前的应用名，为空回退 `rust-fancyzones`；标题右侧 10px 处的 `COLOR_HIGHLIGHT` 胶囊版本徽标，8.5pt 粗体、文本 `v` + `CARGO_PKG_VERSION`、宽 = 文字宽 + 2×8、高 ≥ 20、`COLOR_HIGHLIGHTTEXT` 居中；标题下方 4px 的 9pt `COLOR_GRAYTEXT` 自动换行描述，`DT_CALCRECT` 量高、宽度 = 卡片宽 - 2×PAD - 列偏移）→ Hero 底部 + 14 的 1px `COLOR_3DLIGHT` 分隔线 → 再 + 14 起的两列信息行（行高 26：`about_platform`（带 `ARCH`）与 `about_license` 由 `split_label` 在第一个半角/全角冒号处拆成「标签 / 值」，标签 `COLOR_GRAYTEXT`、值 `COLOR_WINDOWTEXT` 且 `DT_END_ELLIPSIS`，标签列宽 = 所有标签实测最大宽 + 16；无冒号或任一侧为空时整串当值）。
- 「项目主页」「查看许可证」仍是原生 `BUTTON`（`ID_OPEN_HOME` / `ID_OPEN_LICENSE`、`BS_PUSHBUTTON | WS_TABSTOP`、父窗口 `self.scroll`），由 `placements`（`group: 10`）定位后叠在卡片左下角（`x = ABOUT_PAD` 与 `ABOUT_PAD + ABOUT_BTN_W + 10`，`y = ABOUT_H - ABOUT_PAD - ABOUT_BTN_H`）；卡片内不再有别的子窗口，`ui_form_events.rs` 命令处理未变。
- 新增 `src\ui_about.rs`（`AboutState`：标题/版本/描述/两行信息/DPI/三套字体/图标，`Drop` 释放句柄，`create` 写 `GWLP_USERDATA`，`restyle` 同 DPI 幂等，`scaled`，`split_label` + 四语言真实文案 2 个纯字符串单测）、`src\ui_about_paint.rs`（`about_proc`、圆角区域、双缓冲、`draw_card` / `draw_hero` / `draw_rows`）、`src\ui_about_gdi.rs`（DrawText 标志组合、`rect` / `measure` / `text` / `round_rect`）；改 `ui.rs`（`#[path] mod about`，头注释两行合一行以保持 200 行）、`ui_classes.rs`、`ui_form_build.rs`（分组循环里 `index == about::GROUP` 改走 `about::create(scroll, self.dpi)`，不建分组框、不设字体）、`ui_form_about.rs`（只剩两个按钮，删除旧标签与常量）、`ui_form_save.rs::restyle`（`groups.get(about::GROUP)` 后调 `about::restyle`）、`ui_metrics.rs`（新增 `ABOUT_H = 264` / `ABOUT_PAD = 22` / `ABOUT_BTN_W = 124` / `ABOUT_BTN_H = 28`，`GROUP_HEIGHTS[10] = ABOUT_H`，故 10+264+10 = 284 ≤ 577，`default_window_fits_every_page_without_scroll` 仍通过）。
- 说明：未新增 crate，未新增也不修改任何 i18n 词条（全部复用现有 `about_*` 键）。

### 文档

- `docs\architecture.md`：`ui.rs` 行更正为「五页默认免滚动」、`ui_*.rs` 数量同步为 27 个，并补关于页自绘卡片（`ui_about.rs` / `ui_about_paint.rs` / `ui_about_gdi.rs`，窗口类 `FZAbout`）。
- `AGENTS.md`：目录约定表同步 `ui_*.rs` 数量并点出 `ui_about.rs` / `ui_about_paint.rs` / `ui_about_gdi.rs`。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 89 轮 / T-78 记录。
- 版本升至 2.0.103（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

### 验证

- `cargo fmt --all -- --check` 通过；`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警；`cargo test --offline --locked` **203 passed**（含 `ui::about::tests` 2 个）。
- `src` 下无超 200 行文件（`ui.rs`、`desktop.rs` 恰 200；`ui_about.rs` 197、`ui_about_paint.rs` 169、`ui_about_gdi.rs` 70）。
- `.\build.ps1 -NoZip -NoRestart` 重新构建 `app\rust-fancyzones.exe` 通过。

## [2.0.102] - 2026-12-30

### 修复

- **键盘吸附不再吞掉不可处理窗口的 `Win+方向键`**：对齐上游 `FancyZones::ShouldProcessSnapHotkey`（`IsProcessableManually`）：开启 `override_snap_hotkeys` 时，仅当前景窗口可被手动吸附才吞 `Win[+Ctrl+Alt/Alt]+方向键` 并投递吸附动作；桌面、任务栏、被排除应用、非当前虚拟桌面等场景不吞键也不投递，交还系统原生吸附。`keyboard_match::classify` 新增 `snap_ready` 回调参数（只在命中吸附和弦时求值，不给其它按键增加开销），新增 `foreground_ready`（`GetForegroundWindow` + `window::is_processable`，仅读无锁快照），`keyboard.rs::kb_proc` 传入；单测更新并新增 `classify_snap_chord_requires_processable_foreground`。
- 核对结论：`Win+Alt+方向`、`Win+Ctrl+Alt+方向` 的修饰键口径与上游 `(win && !shift && !ctrl) || (win && ctrl && alt)` 一致；后者携带 Alt 仅在 `moveWindowsBasedOnPosition` 开启时触发 Extend，与上游 `WM_PRIV_SNAP_HOTKEY` 分支一致，无需改动。
- 说明：未复刻上游 `ShouldProcessSnapHotkey` 的「工作区布局存在且分区数 > 0」前置检查（需持状态锁，钩子回调内不做），该情形下 `snap_by_keyboard` 返回 false。

### 文档

- `docs\STATE.md` / `docs\TASKS.md`：新增第 88 轮 / T-77 记录。
- 版本升至 2.0.102（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.101] - 2026-12-30

### 新增

- **编辑器网格单元格编辑**：在原生编辑器的分区预览区，对网格布局支持鼠标拖动选择单元格合并为一个分区（选区按上游 `GridData::ComputeClosure` 语义扩展到被部分覆盖的分区，闭包内不足两个分区时不合并），双击已合并的分区可拆回逐格独立分区；写回只修改 `custom-layouts.json` 对应布局的 `info.cell-child-map`（经备份 + 写后校验，保留未知字段），画布布局或非法输入不改写；保存后编辑器重载列表并提示「本体将自动重新加载」，本体热加载生效。新增 `src\editor_grid.rs`（网格模型 `GridInfo` / `CellRect`、百分比边界 `edges`、单元格命中 `cell_at`、编号归一 `normalize`）、`editor_grid_parse.rs`（info 解析与回退）、`editor_grid_ops.rs`（`closure` / `merge` / `split` / `selection_rect`）、`editor_grid_tests.rs`（7 个单测）、`editor_grid_ui.rs`（`WM_LBUTTONDOWN`/`WM_MOUSEMOVE`/`WM_LBUTTONUP`/`WM_LBUTTONDBLCLK` 交互、捕获鼠标与选区高亮框）、`editor_data_cells.rs`（`save_cell_map` 与 3 个单测）、`editor_paint.rs`（编辑器背景与预览自绘），窗口类补 `CS_DBLCLKS`；`EditorLayout` 增 `grid: Option<GridInfo>`，`editor_preview::paint` 支持选区双线高亮；四语言新增 `editor_grid_hint` / `editor_grid_merged` / `editor_grid_split`。
- 说明：未移植上游拖拽分区边线调整比例（`GridResizer`），画布布局编辑仍未提供。

### 文档

- `docs\troubleshooting.md`：原生编辑器能力边界补网格单元格合并/拆分。
- `docs\architecture.md`：编辑器模块表补 `editor_grid*` / `editor_data_cells` / `editor_paint`。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 87 轮 / T-76 记录。
- 版本升至 2.0.101（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.100] - 2026-12-30

### 新增

- **提权窗口拖拽提示**：本体未提权（普通权限运行）时，拖拽以管理员身份运行的窗口不再进入吸附（不显示覆盖层、不写历史/属性），并通过托盘一次性警告气泡提示原因与解决办法（每个本体会话最多一次，对齐上游 `WindowDrag` / `WindowMouseSnap` 的 `!is_process_elevated() && IsProcessOfWindowElevated(window)` 判定）。新增 `src\fzcore\elevation.rs`（`blocks_drag` 纯判定、`first_warning` 一次性开关 2 个单测；`is_current_process_elevated` / `is_window_elevated` 走 `OpenProcessToken` + `GetTokenInformation(TokenElevation)`；`warn_once` 经 `FindWindowW("rust-fancyzones-host")` 向托盘隐藏窗口投递 `WM_ELEVATION_WARNING`）；`drag_snap::blocked_by_elevation` 接入 `drag::on_movesize_start`；`tray.rs` 抽出 `balloon_icon` 并新增 `balloon_warning`（`NIIF_WARNING`），`tray_wnd.rs` 处理 `WM_ELEVATION_WARNING = WM_APP + 23`；四语言新增 `elevated_warn_title` / `elevated_warn_body`。
- 说明：未实现上游的 `enable_warnings_elevated_apps` 开关与「不再提示/禁用」toast 按钮，提示固定每个本体会话一次。

### 文档

- `docs\troubleshooting.md`：热键与吸附补充「拖动管理员窗口不吸附并弹出提示」。
- `docs\architecture.md`：`fzcore\` 模块表补 `elevation`。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 86 轮 / T-75 记录。
- 版本升至 2.0.100（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.99] - 2026-12-30

### 新增

- **Chromium 合并标签页检测**：拖拽开始时记录窗口是否标准窗口（非弹出、非子窗口、带标题栏与可缩放边框、非工具窗）与是否无可见属主；结束时若窗口不再满足标准窗口特征（拖出的标签页被合并回原窗口或窗口已销毁）但仍无可见属主，则与最大化窗口一样放弃吸附，不再写吸附记录或清应用历史（对齐上游 `WindowDrag::MoveSizeEnd`）。新增 `src\fzcore\drag_tabs.rs`（`TabState` / `capture` / `merged_back`，`is_standard_style` 与 `merged_back_state` 2 个单测）；`DragSession` 增 `tabs` 字段，`drag::on_movesize_end` 合并判定进 `maximized` 放弃分支。说明：上游 `FancyZonesWindowUtils::IsStandardWindow` 以标题栏 + 可缩放边框 + 非弹出/非工具窗近似。

### 文档

- `docs\architecture.md`：`drag` 行补 `drag_tabs`。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 85 轮 / T-74 记录。
- 版本升至 2.0.99（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.98] - 2026-12-30

### 新增

- **高对比度主题支持**：系统开启高对比度时，分区覆盖层与编辑器预览的配色优先改用系统高对比度配色（`COLOR_WINDOW` 底色、`COLOR_HIGHLIGHT` 边框/高亮、`COLOR_HIGHLIGHTTEXT` 编号），不再沿用 `fancyzones_systemTheme` 或自定义配色。`src\fzcore\system_theme.rs` 新增 `ContrastColors` 与 `high_contrast_colors()`（`SystemParametersInfoW(SPI_GETHIGHCONTRAST)` + `GetSysColor`，另有 `colorref_rgb` / `high_contrast_enabled` 2 个单测）；`overlay_render::zone_style` 入口优先返回高对比度样式（拖拽/闪现覆盖层、编辑器预览与探针共用同一入口）。

### 文档

- `docs\settings-reference.md`：`fancyzones_systemTheme` 行补充高对比度主题优先说明。
- `docs\architecture.md`：`fzcore\` 模块表补 `system_theme`（系统强调色/背景色与高对比度分区配色）。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 84 轮 / T-73 记录。
- 版本升至 2.0.98（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.97] - 2026-12-30

### 新增

- **旋转预览对齐上游完整绘制**：按住旋转和弦时不再显示分区，而是在各显示器绘制暗色底幕、当前窗口轮廓与居中的显示器内容编号徽标（对齐 `ZonesOverlay::DrawMonitorRotationPreview`）。新增 `src\fzcore\rotation_outlines.rs`（枚举可处理窗口，按所在显示器归类，轮廓按 0.82 收缩并丢弃 `< 18px` 的矩形）、`rotation_numbers.rs`（收缩/最小尺寸判定、六色编号强调色、徽标半径按 `min(宽,高)×0.14` 钳制 82–170 DIP 并随 DPI 缩放、编号轮转 `rotated[target] = numbers[source]`，4 个单测）、`rotation_content.rs`（显示器内容编号表：设备编号优先、缺失回退顺序号，显示器集合变化时重建，提交轮转后编号随内容一起移动，2 个单测）；`overlay` 抽出 `window_for` / `present` 并新增 `overlay_preview`（`show_preview` 与 `paint_preview`），`overlay_paint` 在负载带预览时绘制底幕/轮廓/徽标；`rotation_preview::show` 改为按 `order_monitors` 顺序逐显示器预览，`on_timer` 在轮转后调用 `rotation_content::rotate`；`commands_rotate::order_monitors` / `rotated_index` 提为 `pub(crate)` 并经 `commands` 重导出。
- 说明：上游预览的旋转箭头脉冲动效（D2D 动画）、跨屏模式下的单合成预览层与多显示器 DPI 逐层文案缩放未移植；当前按物理显示器逐层绘制。

### 文档

- `README.md`、`docs\settings-reference.md`：旋转模式说明改为「窗口轮廓 + 显示器内容编号」。
- `docs\architecture.md`：`fzcore\` 模块表补 `rotation_outlines` / `rotation_numbers` / `rotation_content` 与覆盖层预览绘制。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 83 轮 / T-72 记录。
- 版本升至 2.0.97（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.96] - 2026-12-30

### 新增

- **编辑器「新建」可选网格模板**：新增 `src\editor_templates.rs`（6 个内置网格模板：2×2 网格、两列、三列、两行、三行、3×3 网格；`equal_percent` 千分比均分余数补末格、`cell_map` 行优先分区编号，3 个单测）与 `src\editor_template_menu.rs`（`TrackPopupMenu` 在「新建」按钮处弹出模板菜单，取消不动）。`editor_commands_ops::add_layout` 先弹模板菜单，再按所选模板经 `editor_data::add_layout_from` 创建布局；`editor_data_new` 的 `default_layout` 改为 `layout_from_template(template, name, existing)`（模板下标越界回退 2×2），`editor_data_ops` 新增 `add_layout_from` / `add_layout_from_in`（`add_layout_in` 保持默认 2×2），`editor_data_ops_tests` 补模板形状与回退单测。四语言词条新增 `editor_tpl_grid_2x2` / `editor_tpl_cols_2` / `editor_tpl_cols_3` / `editor_tpl_rows_2` / `editor_tpl_rows_3` / `editor_tpl_grid_3x3`。

### 文档

- `docs\troubleshooting.md`：原生编辑器能力边界改为「新建时可从 6 种网格模板中选」，画布编辑仍待后续。
- `docs\architecture.md`：编辑器模块表补 `editor_templates` 与 `editor_template_menu`。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 82 轮 / T-71 记录。
- 版本升至 2.0.96（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.95] - 2026-12-30

### 修复

- **解除吸附清理按应用历史对齐上游 `AppZoneHistory::RemoveAppLastZone`**：`app_history_remove::remove_for` 改为在窗口属性被清除前调用（`drag.rs` 先 `remove_for` 再 `window_props::clear`，对齐上游 `WorkArea::Unsnap` 顺序），并新增规则——同应用其它可见顶层窗口仍带着与本窗口相同的分区属性时保留 `app-zone-history.json` 条目（新增 `another_window_has_zones` 与单测「空分区属性不保留历史」）；此前一处窗口拖离分区就会直接删掉该应用的跨重开历史。

### 文档

- `docs\STATE.md` / `docs\TASKS.md`：新增第 81 轮 / T-70 记录。
- 版本升至 2.0.95（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.94] - 2026-12-30

### 新增

- **默认布局回退（对齐上游 `DefaultLayouts` 与 `AppliedLayouts::ApplyDefaultLayout`）**：新增 `src\fzcore\default_layouts.rs`——显示器没有已套用布局时，按显示器完整矩形宽高判方向（高 > 宽为垂直），从 `default-layouts.json`（`default-layouts` 数组，条目 `{monitor-configuration-type, layout: {uuid, type, show-spacing, spacing, zone-count, sensitivity-radius}}`）取对应方向的默认布局，同类条目以后者为准，空 `uuid` 归一为 `NULL_GUID`；文件缺失、解析失败或缺少该方向条目时回退内置默认（水平 `priority-grid` 3 区、垂直 `rows` 3 区）。解析结果带缓存，`state::reload_applied` 时失效（`default-layouts.json` 已在热加载监视列表中）；`applied::find_for_monitor` 未命中已套用条目时改走该回退。新增 4 个单测（方向判定、内置默认、双方向解析与覆盖、空 uuid 回退）。

### 文档

- `docs\architecture.md`：`default-layouts.json` 数据文件说明补充本体回退读取。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 80 轮 / T-69 记录。
- 版本升至 2.0.94（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.93] - 2026-12-30

### 新增

- **旋转模式对齐上游（和弦按住 + 分区预览 + 760ms 延迟提交）**：新增 `src\fzcore\rotation_preview.rs`——按住旋转和弦时在所有显示器上以覆盖层显示当前生效分区（`show`/`hide`/`is_active`），松开和弦即收起预览（`on_key_up`，经新增主窗口消息 `WM_APP_KB_UP = WM_APP + 7` 在按键释放时投递）；和弦期间按左/右方向键排定 760ms 后的轮转（主窗口计时器 `TIMER_ROTATE = 3`），已有待提交旋转时重复按键被吞掉但不改方向也不叠加（对齐上游 `m_pendingMonitorRotationReverse`）；到点执行一次 `rotate_windows_across_monitors`，和弦仍按住则刷新预览，否则收起（松开和弦后待提交的轮转仍会执行，对齐上游 `HideMonitorRotationPreview`）。`keyboard.rs` 的方向键分支改为要求完整和弦（激活键处于按下态）才触发，修复只按修饰键 + 方向键就会误旋转的问题；`keyboard_match::rotation_chord_down` 提为 `pub(crate)` 供预览模块复用。

### 文档

- `README.md` / `docs\settings-reference.md`：旋转模式说明补充分区预览与 760ms 延迟提交。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 79 轮 / T-68 记录。
- 版本升至 2.0.93（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.92] - 2026-12-30

### 新增

- **分区内切换顺序键（对齐上游 `LayoutAssignedWindows` 的 `GetTabSortKeyWithinZone`）**：新增 `src\fzcore\window_tabs.rs`，以窗口属性 `FancyZones_TabSortKeyWithinZone` 存 `key + 1`（缺失或 0 视为未设置）；`window_props::assign` 吸附时取同显示器、同分区集合其它窗口的最大键 +1 写入并统一建立吸附记录，`clear` 同时移除排序键。`commands_cycle`（`nextTab` / `prevTab`）改为枚举顶层窗口并按当前虚拟桌面、可见、非最小化过滤，取同显示器且分区集合相同的候选，按（排序键, 窗口）排序后以前景窗口为起点环形前进 / 后退。
- **解除吸附时清理按应用分区历史**：新增 `src\fzcore\app_history_remove.rs`（`remove_in` / `remove_for`），拖拽落在分区外或未吸附状态下按当前显示器与当前虚拟桌面从 `app-zone-history.json` 移除该应用的对应条目（应用条目清空时整条删除）。
- **配置目录文件事件即时热加载**：新增 `src\fzcore\watch_event.rs`（`FindFirstChangeNotificationW` + 后台线程 `WaitForSingleObject` → `PostMessageW(WM_APP_CONFIG_CHANGED)`），`app.rs` 启动时调用 `watch::start_events(hwnd)`，`app_runtime.rs` 收到事件即走与 400ms 定时器相同的指纹判定并重排已吸附窗口；事件监听不可用时静默回退到轮询（新增消息号不冲突单测）。

### 文档

- `docs\architecture.md`：热加载流程与 `fzcore\` 模块表补充配置目录文件事件。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 78 轮 / T-67 记录。
- 版本升至 2.0.92（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.91] - 2026-12-29

### 新增

- **虚拟桌面感知（对齐上游 `VirtualDesktop` 与 `SyncVirtualDesktops`）**：新增 `src\fzcore\desktop.rs`（读取 `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops` 的 `CurrentVirtualDesktop` / `VirtualDesktopIDs`，读不到回退 `NULL_GUID`；`last-used-virtual-desktop.json` 持久化上次使用的桌面，启动与 400ms 轮询检测切换）与 `src\fzcore\com.rs`（按线程惰性 `CoInitializeEx`）。`app-zone-history.json` 的设备条目写入当前桌面并只匹配当前桌面（旧版本空值 / `NULL_GUID` 视为任意桌面，下次写入时补记为当前桌面）；启动/切换桌面时 `app_history_sync` 把上次使用桌面的历史迁移到当前桌面并清理已不存在的桌面。`is_processable` 用 `IVirtualDesktopManager::IsWindowOnCurrentVirtualDesktop` 排除非当前桌面窗口（查询失败时放行）；显示器描述、跨屏合成工作区与共享 `monitors` 枚举的 `virtual-desktop` 由 `NULL_GUID` 改为当前桌面 GUID，切换桌面后使显示器缓存失效；`applied-layouts.json` 写入时 `virtual-desktop` 一律取当前桌面（不再沿用文件里的旧值）。
- **应用分区历史按 AUMID 区分**：新增 `src\fzcore\app_id.rs`，`process_path_with_aumid` 经 `SHGetPropertyStoreForWindow` + `IPropertyStore::GetValue(PKEY_AppUserModel_ID)` 读取窗口 AUMID，按上游格式拼成 `路径?AUMID`（取不到时与原路径一致）；`AppZoneHistory` 的查询与写入改用该键。`Cargo.toml` 新增 `Win32_System_Com_StructuredStorage` / `Win32_System_Variant` / `Win32_UI_Shell_PropertiesSystem` 特性（`Cargo.lock` 不变）。
- **已吸附窗口属性持久化（对齐上游 `FancyZonesWindowProperties`）**：新增 `src\fzcore\window_props.rs`，分区集合以两段 64 位位掩码写入窗口属性 `FancyZones_zones`（0–63）与 `FancyZones_zones_max128`（64–127）；键盘吸附、拖拽吸附、历史回放吸附时写入，落在分区外/取消吸附/跨屏轮转时清除。`window_props::assignment` 在进程内记录缺失时从窗口属性恢复并回填状态，启动时 `hydrate()` 扫描顶层窗口恢复已吸附记录（重启后同分区切换、键盘按序号吸附、重排继续生效）；新窗口去重、同分区切换、键盘 `assigned_zones` 改走该入口。新增 `desktop_tests.rs`（3）、`window_props_tests.rs`（2）、`app_id` 单测（1），`app_history_tests.rs` 扩至 5 个（虚拟桌面匹配、旧格式升级、桌面同步迁移/清理）。

### 文档

- `docs\architecture.md`：数据文件表更新 `app-zone-history.json`（Rust 本体读写，键含 `?AUMID`、虚拟桌面）并新增 `last-used-virtual-desktop.json`。
- `docs\settings-reference.md`：`fancyzones_appLastZone_moveWindows` 补充 AUMID 与虚拟桌面维度。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 77 轮 / T-66 记录。
- 版本升至 2.0.91（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.90] - 2026-12-29

### 变更

- **落地页文案同步当前实现**（`index.html` 内嵌简中 + `landing\i18n\{zh-cn,zh-tw,en,ja}.js` 四语言）：`features.f4Desc` 由「4 个标签页」改为 **5 个标签页**（补热键录制控件，仍为 43 个设置键）；`shots.lead` 说明 5 个标签页、此处展示其中 4 页；`features.f2Desc` / `steps.s3Desc` 修正键盘语义——`Win + 方向键` 送窗口到相邻分区，`Win + PageUp / PageDown`（可改键）在同一分区内切换窗口，另补 `Win+Ctrl+Alt+0–9` 快速套用布局；`features.f5Desc` 与 `editor.b2` 补编辑器可分配 0–9 快速切换热键；`editor.b3` 补 `layout-hotkeys.json`；`editor.b4` 删去已不成立的「快速切换热键录制」，只留内置模板与画布式布局编辑；`features.f7Desc` CLI 示例改为 `--get / --set / --sethotkey / --apply-layout / --layout-hotkey / --monitors / --check-update`。
- **落地页可访问性 / 对比度修正**：`#theme-toggle` 由「按压状态按钮」改为「动作按钮」——去掉 `aria-pressed`，`aria-label` / `title` 按目标主题动态更新（深色显示「切换到浅色主题」，浅色显示「切换到深色主题」），`landing\theme.js` 用 `syncToggleLabel()` 在切换主题与语言变化时同步，`landing\i18n.js` 在 `applyLang` 末尾派发 `fz:lang-applied` 事件；四语言字典把 `theme.toggle` 拆成 `theme.toLight` / `theme.toDark`（**125 → 126 键**，四语言键集仍一致）。
- **对比度修正（WCAG AA）**：主按钮 / 选中截图标签页 / 编辑器示意按钮的蓝色渐变由 `#5b96ff → #2f6ff0`（最浅端白字仅 2.90:1）改为共用令牌 `--accent-grad: linear-gradient(180deg, #2b6ae8, #1d4fc4)`（两端点 4.85:1 / 7.08:1）；浅色 `--faint` `#5a6d8c → #556883`、`--ok-text` `#15803d → #166534`、`--warn-text` `#b45309 → #9a4507`；深色 `--faint` `#7689a8 → #7d90b0`。
- **焦点可见性**：`:focus-visible` 不再改 `border-radius`（原先会让胶囊按钮 / 下拉框在聚焦时变方）；`responsive.css` 里横向滚动的 `.shots-tabs` 内边距 5px → 8px，避免焦点环被滚动容器裁剪。

### 新增

- **键盘吸附对齐上游 `WindowKeyboardSnap`**：新增 `src\fzcore\commands_geom.rs`（纯几何：上游 `ChooseNextZoneByPosition` 椭圆距离选分区、`PrepareRectForCycling` 边界位移、按分区序号 `MoveByDirectionAndIndex` 目标、`OrderMonitors` 显示器排序；配 5 个单测）、`commands_keyboard.rs`（分发）与 `commands_extend.rs`（扩展多选）。`moveWindowsBasedOnPosition` 开：`Win+Alt+方向键`（含 `Win+Ctrl+Alt+方向键`）从当前分区/窗口位置扩展多选，连续按键从上一次落点继续并取初始与目标包围区间；普通方向键按椭圆距离挑空闲分区，到边界平移后循环，多显示器 + `moveWindowAcrossMonitors` 先同屏再跨屏按位置查找。`moveWindowsBasedOnPosition` 关：`Win+←/→` 按分区序号移动/绕回，多显示器沿 `OrderMonitors` 顺序逐个尝试，单屏/跨屏合成工作区无目标时按 `restoreSize` 恢复原始位置与尺寸（`window_state` 改记完整 `RECT` 并新增 `restore_window_rect`）。`snap_to_zones` 支持一次吸附多分区并统一记录吸附状态、最近分区、`app-zone-history.json` 与圆角；移除旧 `zone_in_direction`。

### 文档

- `README.md`：布局编辑器「能力」补「分配 0–9 快速切换热键（写 `layout-hotkeys.json`）」，「暂未提供」删去快速切换热键录制；默认热键表修正为 `Win+PageDown` / `Win+PageUp`；版本号升至 2.0.90。
- `docs\landing-page.md`：四语言字典键数更新为 126，补充主题按钮动态标签（`theme.toLight` / `theme.toDark`、`fz:lang-applied`）与对比度基线（`--accent-grad`、`--faint`、`--ok-text`、`--warn-text`）维护规则。
- `docs\STATE.md` / `docs\TASKS.md`：新增第 75 轮 / T-64 记录。
- 版本升至 2.0.90（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）；同版本包含落地页静态资源 / 文档改动与键盘吸附对齐（`src\fzcore\commands_*.rs`）。

## [2.0.89] - 2026-12-29

### 新增

- **跨显示器分区运行时支持（`fancyzones_span_zones_across_monitors`）**：新增 `src\fzcore\viewport.rs`（`combined()` 用全部显示器工作区的最小包围矩形合成虚拟工作区，设备身份 `FancyZones` / `MultiMonitorDevice`，虚拟句柄 -1；`for_point` / `for_window` / `by_handle` / `all` 在跨屏开启时统一返回合并视口）。拖拽开始与移动、覆盖层（跨屏时不再给其它显示器单独画层）、键盘吸附（跨屏时不再拼其它显示器分区）、闪现分区、新窗口策略、重排、滚轮切换、快速布局热键、编辑器参数（只输出合并工作区并标为选中）全部改用合并视口；`union_rects` 带单测。
- **按应用分区历史 `app-zone-history.json`**：新增 `src\fzcore\app_history.rs`（对齐上游 `AppZoneHistory` 字段：`app-path` / `history` / `zoneset-uuid` / `zone-index-set` / `device`），以进程完整路径为键、按显示器设备身份与布局 uuid 记录分区集合，写盘走 `.bak` + 回读校验；拖拽吸附与键盘吸附成功后记录；`fancyzones_appLastZone_moveWindows` 改为查该应用在当前工作区与布局下的历史分区（不再用全局 `last_zone`）。
- **默认排除规则与标题匹配**：`window_info` 补上游 `IsExcludedByDefault`——桌面/外壳窗口、路径含 `SystemApps`、类名 `MsoSplash`/`SysListView32`、默认应用 `POWERTOYS.FANCYZONESEDITOR.EXE`/`WINDOWS.UI.COREWINDOW`/`SEARCHUI.EXE`；用户排除列表新增窗口标题包含回退（`Settings::is_excluded_by_title`，判定方法拆到 `src\fzcore\settings_excluded.rs` 以满足 ≤200 行）。

### 修复

- **重叠分区命中对齐上游 `Layout::ZonesFromPoint`**：`zones_hit::zones_at` 改为按灵敏度半径全量扩边捕获、只命中一个且非严格包含视为未命中、命中分区互不重叠时全部返回；新增 `src\fzcore\zones_algo.rs` 实现 4 种选择算法（0 最小面积 / 1 最大面积 / **2 按位置：交叠区按长短边等分取光标子区** / 3 最近中心：中心距离平方 ≤75 退化为比面积）。拖拽高亮改用 `zones_at`，可直接命中小间隙两侧的多个分区。
- **拖拽期间按/松 Shift 即时切换**：键盘钩子收到 Shift 按下/松开且拖拽进行中时投递 `KIND_REFRESH`，主线程立即重算吸附状态与高亮（不再等鼠标移动）。
- **拖拽中快速切换布局不再闪现分区**：`apply_layout_hotkey` 的闪现条件补 `!drag::is_active()`（对齐上游 `FlashZones` 的 `!dragging` 判断）。

### 文档

- `docs\settings-reference.md` 更新 `appLastZone_moveWindows`、`span_zones_across_monitors`、`excluded_apps`、`overlappingZonesAlgorithm` 的实际语义。
- 版本升至 2.0.89（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`）。

## [2.0.88] - 2026-12-29

### 新增

- **落地页深浅色主题切换**：新增 `landing\theme.js`（在 `<head>` 同步加载，首屏渲染前写入 `html[data-theme]` 防止闪烁；主题优先级 `?theme=` 参数 → `localStorage['fz-landing-theme']` → `prefers-color-scheme` → 默认深色，点击页头 `#theme-toggle` 切换并持久化，未手动选择时跟随系统变化）；`index.html` 页头加入带太阳/月亮 SVG 的主题按钮，并同步更新 `meta[name="theme-color"]`；四语言字典各新增 `theme.toggle`（124 → 125 键），按钮在无 JS 时自动隐藏。
- **落地页设计令牌化**：`landing\base.css` 将全部主题相关颜色抽为 `:root`（深色默认）与 `html[data-theme="light"]`（浅色覆盖）两套令牌，其余 CSS（`hero.css` / `showcase.css` / `sections.css`）改用 `var(--*)`，深色视觉效果保持不变；`responsive.css` 补充小屏页头适配（≤400px 隐藏品牌文字，保证主题按钮 + 语言选择不溢出）。

### 文档

- `docs\landing-page.md` 补充 `landing\theme.js`、主题令牌维护规则、主题优先级与排查说明，四语言字典键数更新为 125。
- 版本升至 2.0.88（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`），仅落地页静态资源与文档改动，未改 Rust 源码。

## [2.0.87] - 2026-12-29

### 文档

- **新增根目录 `PROMPT.md`（项目接力执行指令）**：面向后续接力会话，明确唯一任务清单 `docs/TASKS.md`、交接状态 `docs/STATE.md`、项目硬约束（不改 PowerToys 源码、`--offline --locked`、配置走专属写层、`.tmp/` 卫生、源码 ≤200 行、四语言 i18n 键集一致、跨平台 `cfg` 隔离）、每轮开始/结束流程与停止条件，并填入本项目验收命令（fmt、三平台 clippy、test、产物版本核对、探针脚本）。
- 版本升至 2.0.87（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`），仅文档与版本号改动。

## [2.0.86] - 2026-12-29

### 文档

- **Vercel 部署排查条目**：`docs\landing-page.md`「约束与排查」补充构建日志出现 `cargo metadata --format-version 1 --filter-platform x86_64-unknown-linux-gnu` / `could not find Cargo.toml in /vercel/build` 的原因与处置——仓库根有 `Cargo.toml` 时 Vercel 项目可能被识别为 Rust 框架预设，而 `.vercelignore` 白名单只上传 `index.html` 与 `landing\`，构建容器内没有 `Cargo.toml`；需在 Vercel 控制台把 Framework Preset 改为 `Other`、Build/Output/Install Command 留空后 Redeploy（`vercel.json` schema 不含 `framework`/`buildCommand` 顶层字段，无法在仓库侧覆盖）。
- 版本升至 2.0.86（`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md`），仅文档与版本号改动。

## [2.0.85] - 2026-12-29

### 修复

- **非 Windows 平台 `cargo clippy --all-targets -- -D warnings` 编译失败（CI Linux/macOS 检查）**：① `src\cli_tests.rs` 顶层无条件 `use windows::...` 并调用 `#[cfg(windows)]` 的 `check_hotkey`，在 Linux 报 E0433/E0425/E0422；现把 Windows 专用导入、`PROBE_HOLD_ID`、两个夹具函数与三条热键占用/查重测试（`same_as_current_passes`、`occupied_combo_is_rejected`、`duplicate_with_other_configured_hotkey_is_rejected`）统一加 `#[cfg(windows)]`，跨平台的 `parses_settings_key_aliases` 保留。② `layout_hotkeys::prune_in`（仅 Windows 编辑器删除布局时调用）与 `layouts::custom_layout_ids`（仅 Windows 本体滚轮切换布局时调用）在非 Windows 下成为死代码被 `-D warnings` 拒绝，改为 `#[cfg_attr(not(windows), allow(dead_code))]`（与 `LayoutView` 既有写法一致）。验证：Windows 侧 fmt 通过、clippy `-D warnings` 零告警、test 148 passed；另以 `--target x86_64-unknown-linux-gnu` 与 `--target x86_64-apple-darwin` 实跑 `cargo clippy --offline --locked --all-targets -- -D warnings` 均零告警。
- 版本升至 2.0.85（`Cargo.toml` / `Cargo.lock` / `app.manifest`）。

## [2.0.84] - 2026-12-29

### 修复

- **新窗口策略消息号冲突**：`new_window::WM_APP_NEW_WINDOW` 原与 `drag_mouse::WM_APP_DRAG_MOUSE` 同为 `WM_APP + 4`，主窗口消息循环中鼠标分支排在前面，新建窗口事件被误当作拖拽鼠标消息消费，导致 `openWindowOnActiveMonitor` 与 `appLastZone_moveWindows` 实际不生效。现将新窗口消息顺延为 `WM_APP + 5`（主窗口已占用 `+3` 键盘钩子、`+4` 拖拽鼠标），并新增单测断言三个消息号互不相同。
- 同步上游对比（PowerToys `2817242`）结论记录于本次会话报告，未改动其它功能。

## [2.0.83] - 2026-12-29

### 新增

- **旋转模式（对应上游 `fancyzones_monitorRotation`）**：设置面板热键区扩为 4 个录制框（编辑器 / 上一标签页 / 下一标签页 / 旋转模式，默认 ``Win+Shift+` ``、`Win+PageUp`、`Win+PageDown`、`Alt+X`），保存时对已配置热键做重复检测；按住旋转热键 + `←`/`→`（或 `↑`/`↓`）即把当前窗口按工作区比例移到相邻显示器（`src\fzcore\commands_rotate.rs`：显示器拓扑排序、比例坐标映射、越界回绕），顶到左右/上下边时自动换行；`--sethotkey monitorRotation <组合>` 可改键。
- **快速布局热键（`layout-hotkeys.json`）编辑器 + CLI 两条写入路径**：新增共享数据层 `src\layout_hotkeys.rs`（按 `layout-id` 原地更新保留未知字段、0–9 校验、删除布局时 `prune_in` 清理条目、写盘走 `store::write_verified` 并留 `.bak`）；布局编辑器新增「切换热键 (0–9)」输入框（`src\editor_hotkey.rs`），保存时校验 0–9 与数字键唯一性，非法/被占用则提示并不落盘；新增 CLI `--layout-hotkey <布局名或uuid> <0-9|none>`（`src\cli_layout_hotkey.rs`，uuid 不区分大小写优先匹配、占用冲突提示）；修正本体读取逻辑：`key == 0` 原先被当作无效丢弃，现 0–9 全部生效（与上游 `key` 为数字键 0–9 一致）。
- **`fancyzones_allowPopupWindowSnap`**：设置项此前仅读写，未进入窗口过滤判定。现补上设置面板开关（默认关闭）与 `window_info::is_processable` 判定：为假时 popup 窗口若无标题栏/按钮（非 thick 且无 caption/buttons）则不吸附；为真时放行。
- **`systemTheme` 真正消费**：新增 `src\fzcore\system_theme.rs` 从注册表读取系统强调色（`HKCU\Software\Microsoft\Windows\Dwm\AccentColor`）与浅色/深色模式（`AppsUseLightTheme`），`overlay_render::zone_style` 作为覆盖层唯一取色入口：开启时用强调色作边框与高亮、系统背景色作分区底色、编号色按底色深浅自动取黑/白；关闭时用设置中的四项颜色。覆盖层、布局预览与 `--probe` 探针统一走该入口，避免颜色断言漂移。
- **鼠标类设置全量消费**：新增 `src\fzcore\drag_mouse.rs`（`WH_MOUSE_LL` 钩子）与 `src\fzcore\drag_wheel.rs`。`mouseSwitch`：拖拽中按右键/X 键或中键切换吸附状态，吸附判定改为上游的 `shiftDrag` 与副鼠标键状态的异或语义；`mouseMiddleClickSpanningMultipleZones`：中键（或按住 Ctrl）进入多选，高亮合并起止命中区间包围矩形内的全部分区（`zones_hit::combined_zone_range`，对齐上游 `GetCombinedZoneRange`）；`mouseWheelLayoutSwitch`：拖拽中滚轮按 120 步进累计，在带快速切换热键的自定义布局间循环（少于 2 个时用全部自定义布局），切换后重算当前高亮并显示布局名标签，命中时吞掉滚轮事件；未开启相关项或不在拖拽状态时不装钩子、不吞滚轮。
- **布局名标签位置对齐上游 7 档**：`fancyzones_layoutNameLabelPlacement` 由 0–4 五值改为上游的 0–6（0 左上、1 顶部居中、2 右上、3 居中、4 左下、5 底部居中、6 右下），`layout_label_pos::anchor` 与越界钳制、单测同步。
- **`docs\settings-reference.md` 全面对齐**：43 个设置键按实际消费逻辑改写说明，补充快速布局切换命令与 `--sethotkey` 4 热键名语法、旋转模式与滚轮切换说明。

### 文档

- **`README.md` 按当前状态重写**：改为八个固定板块（项目简介与目标、功能特性、安装与配置、使用示例、依赖项说明、常见问题与注意事项、贡献指南、许可证信息），删除逐文件目录树（70+ 行旧清单）、「原生布局编辑器进展」历史叙述、「与旧位置的关系」等过时内容与重复章节（界面 / 已知限制 / 多平台支持合并为单一事实表）。
- 同步最新实现：单文件三角色、`app\` 3 文件约 0.75 MB、设置面板 5 个标签页（v2.0.79 起新增「关于」页）与 43 个设置键（26 布尔 + 4 热键 + 6 颜色 + 1 滑块 + 5 整数 + 1 排除应用列表）、4 个热键（编辑器 / 下一标签页 / 上一标签页 / 旋转模式，默认 ``Win+Shift+` ``、`Win+]`/`Win+[`、`Alt+X`）与 `--sethotkey [热键名] <组合>` 新语法、快速布局切换 `Win+Ctrl+Alt+数字`、更新验签链、环境变量表、归档固定顶层目录 `rust-fancyzones/`、平台现状（macOS 待真机验收 / Linux 仅共享核心与命令行）、构建与门禁命令、隔离配置目录调试示例。
- 版本升至 2.0.83（`Cargo.toml` / `Cargo.lock` / `app.manifest`）；README 重写本身仅文档改动，不改变程序行为；同版本的功能变更见上方「新增」。

## [2.0.82] - 2026-12-29

### 变更

- **项目地址迁移至 `https://github.com/sutchan/rust-fancyzones`**：`README.md`、`docs\landing-page.md`、`docs\release-process.md`、`.github\ISSUE_TEMPLATE\config.yml`、`.github\SECURITY.md`、`.github\SUPPORT.md` 与落地页 `index.html` 的全部仓库链接（Releases / Issues / 源码 / 更新日志 / 私有漏洞报告等）改为新地址；设置面板「打开主页」按钮（`src\ui_form_events.rs`）与默认更新源 `DEFAULT_FEED_URL`（`src\update\types.rs`）及对应单测断言（`src\update\http_win_tests.rs`）同步；`scripts\sign-release.ps1` 的 `-Owner` 默认值由 `Tanox` 改为 `sutchan`。历史 `CHANGELOG.md` 条目中的旧地址保留原样（不追溯改写历史记录）。
- 版本升至 2.0.82（`Cargo.toml` / `Cargo.lock` / `app.manifest`）。验证：`cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` 125 passed、`build.ps1 -NoZip -NoRestart` 产出 `app\rust-fancyzones.exe`（762,880 字节，版本资源 `2.0.82.0`，ProductName/FileDescription=`rust-fancyzones`）；`--core --version` 报 `rust-fancyzones-core 2.0.82`。

## [2.0.81] - 2026-12-29

### 变更

- **发行压缩包内顶层目录改为固定名 `rust-fancyzones/`**：`build.ps1`（standalone zip）、`scripts\package.ps1`、`scripts\package.sh` 三处打包脚本不再把归档内顶层目录命名为与压缩包同名的 `rust-fancyzones-v<版本>-<os>-<arch>[-standalone]/`，统一改为 `rust-fancyzones/`；压缩包文件名本身保持 `rust-fancyzones-v<版本>-<os>-<arch>[-standalone].zip|tar.gz` 不变，更新器的资产选择与校验逻辑无需改动。`.github\workflows\build.yml` 的 Windows 归档断言同步为固定顶层目录名，压缩包路径仍按版本与平台拼装；README / `AGENTS.md` / `docs\architecture.md` / `docs\release-process.md` / `docs\STATE.md` 同步，历史版本命名保留说明。
- **更新器兼容「顶层目录与内部二进制同名」**：macOS/Linux 归档内为 `rust-fancyzones/rust-fancyzones`，原 `src\update\archive_layout.rs::normalize_payload_layout` 直接把子项 `fs::rename` 到根会撞上同名目录报拒绝访问。改为先校验并把顶层目录改名为临时名 `.fz-top`，再上移子项、删除临时目录并复核负载；`nested_top_directory_is_flattened` 用例改用固定顶层目录名覆盖该冲突场景。
- 版本升至 2.0.81（`Cargo.toml` / `Cargo.lock` / `app.manifest`）。验证：`cargo fmt --all -- --check` 通过、`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警、`cargo test --offline --locked` 125 passed；`build.ps1 -NoRestart` 产出 `dist\rust-fancyzones-v2.0.81-windows-x64-standalone.zip`（328,156 字节），`tar -tf` 条目为 `rust-fancyzones/` 下 `rust-fancyzones.exe`、`LICENSE`、`THIRD-PARTY-NOTICES.md`；`scripts\package.ps1 -Target x86_64-pc-windows-msvc -Standalone` 实跑同结构；`scripts\package.sh` 语法检查通过；`app\rust-fancyzones.exe` 版本资源 `2.0.81.0`。

## [2.0.80] - 2026-12-29

### 修复

- **CI 发布门禁的缺失判定阈值写错**：`release` 的 `Check expected assets` 只在缺 5 个以上资产时才 `exit 1`，也就是说缺 1–4 个 Windows/Linux 归档照样会发布，与步骤注释和 `docs\release-process.md` 写的「Windows/Linux 缺失即中止」矛盾。改为把 Windows x64/arm64 与 Linux x64/arm64 列为必需项逐项硬失败，macOS 两个只 `::warning::`（已知非阻塞缺口，由 `attach-macos` 后续补齐）。
- **`attach-macos` 会在 macOS 构建实际失败时误启动**：`build-macos` 带 `continue-on-error: true`，此时 `needs.build-macos.result` 在 GitHub 上仍是 `success`，所以 `if` 判断拦不住；补齐作业会拉空产物、在 `Verify macOS archives` 报 `::error::`，把整次 tag 运行染成 failure，容易被误读成「发布失败」。新增 `Detect macOS artifacts` 步骤按产物是否存在输出 `found`，后续 Verify / Merge / Sign / Upload 四步都以它为条件，缺失时只告警跳过。
- **`build.ps1 -CleanTmp` 会删掉编译依赖**：本机缺 Windows SDK 导入库时 `.tmp\msvc-lib\` 是必需依赖（由 `scripts\prepare-msvc-libs.ps1` 生成、`build.ps1` 自动 dot-source），原来 `-CleanTmp` 会连它一起清掉，下一次构建直接链接失败。改为保留该子目录，并在 `docs\temp-files.md` 写明这是唯一例外。
- **`build.ps1` 的 cargo 命令缺 `--locked`**：与 CI（`cargo build --locked`）、文档口径不一致，锁文件可能被静默改写、导致「本地能编、CI 版本校验失败」。改为 `cargo build --release --locked --offline`，并同步 `AGENTS.md` 与 `README.md` 的命令示例（含 `-NoZip` 之后的验证命令说明）。
- **`build.ps1` 只结束 `app\` 下的同名进程**：从 `target\release` 直接启动的实例会锁住编译产物，`cargo build` 报拒绝访问却看不出根因。改为同时识别 `app\` 与 `target\release` 两处（只自动重启 `app\` 侧托盘，另一侧仅提示）。
- **`SECURITY.md` / `SUPPORT.md` 的过时与不专业表述**：漏洞上报原写「到仓库主页找维护者联系方式」，改为 GitHub 私有漏洞报告链接 `https://github.com/Tanox/rust-fancyzones/security/advisories/new`；「布局编辑器及 .NET 运行时来自 Microsoft PowerToys」在 v2.0.73 移除 WPF 编辑器后已不成立（编辑器是本仓库 Rust 原生实现），一并更正，并补上依赖范围（`serde_json` + `windows`）与内嵌公钥验签这一安全重点。
- **`README.md` 脚本树数字**：`dist\` 条目仍写「内含 5 个文件」（v2.0.78 起为 3 个文件：单枚 exe + 两份许可），脚本清单缺 `scripts\prepare-msvc-libs.ps1`，均已补齐。

### 变更

- `docs\temp-files.md` 明确 `.tmp\msvc-lib\` 是 `-CleanTmp` 的唯一保留项，与脚本行为对齐。
- 版本升至 2.0.80（`Cargo.toml` / `Cargo.lock` / `app.manifest`）。本轮为审查收口：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（125 passed）、`scripts\smoke-p2.ps1` 9/9、`scripts\probe-t33.ps1` 13/13、`scripts\probe-t39.ps1` 14/14 全部通过；`app\` 3 个文件 0.7 MB，`rust-fancyzones.exe` 762,880 字节，三角色 `--version` 均为 2.0.80。

## [2.0.79] - 2026-12-29

### 修复

- **单文件合并后未验证的编译错误**：`src\fzcore\editor.rs` 的 `Path::new(&platform::exe_dir())` 借用临时值（E0716，release 构建直接失败）；`src\ui_form_about.rs` 残留未使用的 `WindowsAndMessaging::*` 导入（挂 `clippy -D warnings`）；`src\role.rs` 单元测试对 `args(&[...])` 的返回值取切片造成四次 E0716（lib test 无法编译）。
- **过时单元测试**：`src\update\archive_layout.rs` 的 `incomplete_or_multi_top_layout_is_rejected` 在单文件校验下不再成立（夹具里放的就是必需的 `rust-fancyzones.exe`），拆成 `incomplete_top_directory_is_rejected`（缺文件）与 `multiple_top_entries_are_rejected`（多顶层）。
- **`parse_url` 不支持无端口 IPv6 字面量**：新增 `split_host_port`，支持 `https://[::1]/x` 与 `https://[::1]:8443/x`（`WinHttpConnect` 只接受裸地址，故返回去掉方括号的主机名），并补 `ftp://`、`https:///x`、`https://[::1/x` 的拒绝用例。
- **`signature.rs` 在 debug 下空转的断言**：`production_build_never_disables_verification` 在非 release 分支改为校验 `verification_disabled()` 与环境变量口径一致。
- **CI `Upload artifact` 找不到产物**：Windows 作业的上传路径漏了 `-standalone` 后缀，而打包步骤已改为产 `...-standalone.zip`，导致 `Build (x86_64/aarch64-pc-windows-msvc)` 在 `Upload artifact` 一步失败（`No files were found with the provided path`），`release` 被整体跳过。改法：matrix 增加 `suffix` 字段（Windows `-standalone`，Linux / macOS 为空），上传路径按 `${{ matrix.suffix }}` 拼装，与 `src\update\version.rs` 的 `expected_asset_name_for` 保持一致。
- **macOS 归档打包脚本在 CI 上必然失败**：`scripts\package.sh` 里 `echo "已打包：$archive（…）"` 的 `$archive` 紧跟全角括号，CI 的 `bash` 在 `set -u` 且 locale 为 C 时把全角括号的 UTF-8 首字节并入变量名，报 `archive?: unbound variable`（`Build (x86_64-apple-darwin)` 的 `Package (macOS)` 步骤退出码 1，`Upload artifact` 因此 skipped）。同类隐患还有 `"缺少编译产物：$bin（…"` 与 `--target $target）`，一并改为 `${archive}` / `${bin}` / `${target}`。此前 v2.0.75–v2.0.79 的 macOS 作业都在排队阶段被取消，从未跑到该步骤，故一直未暴露。

### 新增

- **`scripts\prepare-msvc-libs.ps1`**：本机缺 Windows 10 SDK 导入库（`LNK1181: 无法打开输入文件“kernel32.lib”` 或 `linker link.exe not found`）时，用 rustup 自带 `llvm-readobj --coff-exports` 读 `System32` 导出表生成 `.def`，再用 MSVC `lib.exe` 生成导入库到 `.tmp\msvc-lib\`，并写出可直接 dot-source 的 `env.ps1`；`build.ps1` 检测到该文件会自动接入。`windows` crate 走 `raw-dylib` 不需要导入库，只补 Rust std 依赖的 kernel32 / ntdll / userenv / ws2_32 / dbghelp 与 CRT。
- 托盘角色支持 `--version`（输出 `rust-fancyzones <版本>`），三个角色版本口径统一。
- `scripts\package.ps1` 新增 `-Standalone` 开关，产出更新器识别的 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`。
- CI `release` 新增 `Check expected assets` 步骤：按 6 个预期资产名核对产物，Windows/Linux 缺失即中止发布，macOS 缺失只 `::warning::`。
- **CI 新增 `Attach macOS assets` 作业**：macOS 归档常因 runner 排队晚于 `release` 完成，过去只能靠人工补传。新作业以 `needs: [version, build-macos, release]` + `if: needs.build-macos.result == 'success'` 在 macOS 构建成功后就地补齐——拉回已发布资产与新归档合并、重算覆盖全部资产的 `SHA256SUMS.txt`、用同一私钥重签、`gh release upload --clobber` 覆盖上传，避免清单只含部分资产导致 macOS 自动更新找不到条目。

### 变更

- **CI 与更新器闭环**：`.github\workflows\build.yml` 的 Windows 打包改用 `scripts\package.ps1 -Standalone`，归档断言改为 3 文件；Windows 归档从此由 CI 直产，发布不再需要本机 `build.ps1` 补传重签（应急流程保留在 `docs\release-process.md` 第 5 节）。
- **文档全量对齐单文件现状**：README、`AGENTS.md`、`docs\architecture.md`、`docs\troubleshooting.md`、`docs\release-process.md`、`docs\roadmap.md`、`THIRD-PARTY-NOTICES.md`、`index.html` 与四语言落地页字典（`hero.statExeValue` 由 3 改为 1，键集仍为 124 且四种语言一致）、`.github\CONTRIBUTING.md` / `SECURITY.md` / `ISSUE_TEMPLATE\bug_report.yml` 全部改为「一枚 `rust-fancyzones.exe`、`--core` / `--editor` 角色、运行目录 3 个文件、约 0.75 MB」口径。
- `src\lib.rs` 顶部模块说明改为 macOS 已完成原生界面与吸附后端（待真机验收）、Linux 仅有共享核心与 CLI；`src\macos\snap.rs` 补注 release 为 `panic="abort"`、`catch_unwind` 只是不把 unwinding 落进 C 栈的兜底；`.gitignore` 注释说明根目录前导 `/` 的历史坑。

### 已知问题

- **macOS 归档未随本版发布**：Release `v2.0.79` 只有 6 个资产（Windows x64/arm64、Linux x64/arm64、`SHA256SUMS.txt` 与 `.sig`），`rust-fancyzones-v2.0.79-macos-x64.zip` 与 `-macos-arm64.zip` 缺失。核实历史 Release（v2.0.28 / 44 / 46 / 57 / 76）的 macOS 资产数均为 0，属长期缺口而非本版回归。原因是 GitHub hosted macOS runner 供给不稳定（同日曾短暂可用，之后连续排队 30 分钟以上拿不到、`runner_name` 恒为空并 `cancelled`），叠加已修复的 `package.sh` 变量 bug 使 macOS 打包从来没能走完。资产会在任一成功的 macOS 构建后由 `Attach macOS assets` 自动补齐，跟踪项见 `docs\TASKS.md` 的 T-52。

### 版本

- 版本升至 2.0.79（`Cargo.toml` / `Cargo.lock` / `app.manifest`）。

## [2.0.78] - 2026-12-29

### 变更（全量重命名为 `rust-fancyzones`，破坏性）

- **包与二进制**：`Cargo.toml` 包名改为 `rust-fancyzones`（库 `rust_fancyzones`），`app\` 运行目录产物改名为 `rust-fancyzones.exe`；重命名阶段曾按 `rust-fancyzones` / `rust-fancyzones-core` / `rust-fancyzones-editor` 三枚二进制拆分，同版内已合并为单枚 `rust-fancyzones.exe`（见下条）。`build\version_info.rs` 的 CompanyName / FileDescription / ProductName 与 `app.manifest` 名称同步为 `rust-fancyzones`（`2.0.78.0`）。原 `FancyZonesTray.exe` / `FancyZonesCore.exe` / `FancyZonesEditor.exe` 不再产出。
- **单文件三角色（同版内完成）**：新增 `src\role.rs`，按首个参数分发角色——无参数=托盘、`--core`=吸附本体、`--editor`=布局编辑器，内部互相拉起时自带开关；删除 `src\bin\rust_fancyzones_core.rs` 与 `src\bin\rust_fancyzones_editor.rs`、`Cargo.toml` 的两条 `[[bin]]`，三个角色共用唯一入口 `src\main.rs` + `src\entry.rs`。`app\` 运行目录由 5 个文件缩到 3 个（`rust-fancyzones.exe` + `LICENSE` + `THIRD-PARTY-NOTICES.md`），exe 由 622 KB（仅托盘）+ 512 KB + 434 KB 变为单文件 762,880 字节；`build.ps1`、`scripts\package.ps1`、`scripts\package.sh`、`smoke-p2.ps1`、`probe-t33.ps1`、`probe-t39.ps1` 与 CI 的归档断言同步改为 3 文件口径。
- **发行归档与更新器**：发行归档与顶层目录改名为 `rust-fancyzones-v<版本>-<os>-<arch>.zip|tar.gz`（Windows 完整独立版 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`）；更新器 `update\feed.rs`、`archive.rs`（`validate_payload` 必需文件为 `rust-fancyzones.exe`，非 Windows 为 `rust-fancyzones`）、`install_win.rs` / `install_unix.rs` / `helper_args.rs` / `workdir.rs` / `http_win.rs` 的更新助手（`rust-fancyzones-update.exe`）、临时目录（`%TEMP%\rust-fancyzones-update\`）、备份/回滚目录（`.rust-fancyzones-new-` / `-old-` / `-failed-`）与 User-Agent 全部同步；`src\update\drill_fixtures.rs` 的 `GOOD_ZIP` / `BAD_ZIP` / `SUMS` 重打包并重签 `GOOD_SIG_B64`。
- **内部运行时标识**：单实例互斥量（`Local\rust-fancyzones_SingleInstance`、`Local\rust-fancyzones-core_InstanceMutex`、`Local\rust-fancyzones-editor_InstanceMutex`）、窗口类（`rust-fancyzones-host`、`rust-fancyzones-core-window`、`rust-fancyzones-editor-wnd`、`rust-fancyzones-settings-wnd`、`rust-fancyzones-zones-overlay` 等）、托盘提示与窗口标题、日志文件名（`Logs\rust-fancyzones-core.log`）、开机自启快捷方式（`rust-fancyzones.lnk`）统一改用 `rust-fancyzones` 命名。
- **环境变量**：`RUST_FANCYZONES_CONFIG_DIR`、`RUST_FANCYZONES_LANG`、`RUST_FANCYZONES_UPDATE_URL`、`RUST_FANCYZONES_UPDATE_ALLOW_INSECURE`；脚本、文档与 CI 同步。
- **旧自启快捷方式迁移**：`src\shortcut.rs` 新增 `remove_legacy()` / `legacy_target_is_ours()`，仅当启动文件夹存在 `FancyZones.lnk` 且目标为旧 `FancyZonesTray.exe` 时删除；托盘启动 `ensure_autostart` 发现旧快捷方式被清理后重建 `rust-fancyzones.lnk`，保存面板自启设置同样清理旧快捷方式；新增单元测试 `legacy_target_only_matches_old_tray_exe`。
- **界面、落地页与文档**：四语言界面词条、四语言落地页字典与 `index.html`、README / AGENTS / 架构与流程文档中的品牌展示名统一为 `rust-fancyzones`（保留 PowerToys / FancyZones 商标声明、配置目录 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones`、43 个 `fancyzones_*` 配置键与 `PowerToys.FancyZonesEditor.exe` 历史说明）；README、`THIRD-PARTY-NOTICES.md`、`docs\release-process.md`、`docs\troubleshooting.md` 注明 v2.0.78 起命名为 `rust-fancyzones-...`、v2.0.37–v2.0.77 为 `FancyZonesTray-...` / `FancyZonesEditor.exe`；CI（`.github\workflows\build.yml`）、`build.ps1`、`scripts\package.ps1` / `package.sh` / `smoke-p2.ps1` / `probe-t33.ps1` / `probe-t39.ps1` 全部改用新名。
- **兼容性**：旧版客户端（≤ v2.0.77）只认 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`，无法自动更新到 v2.0.78 及以后的资产，需手动下载；v2.0.78 客户端只认 `rust-fancyzones-v<版本>-windows-<arch>-standalone.zip`，不再识别旧名资产。已有用户配置（`settings.json` 与 `fancyzones_*` 键、配置目录）保持不变，旧 `FancyZones.lnk` 自启在托盘启动或保存自启设置时自动迁移为 `rust-fancyzones.lnk`。

### 版本

- 版本升至 2.0.78（`Cargo.toml` / `Cargo.lock` / `app.manifest`）。

## [2.0.77] - 2026-12-29

### 新增（应用落地页，纯静态部署 Vercel）

- **纯静态四语言落地页**：仓库根目录新增 `index.html`（内嵌简体中文默认文案，无 JS 也可完整阅读），样式与脚本放在 `landing\`：5 个样式表（`base.css` 设计令牌/页头/按钮/卡片、`hero.css` 首屏与分区示意图、`showcase.css` 设置面板截图标签页与原生编辑器示意、`sections.css` 功能/步骤/平台/下载/页脚、`responsive.css` 1040/880/720/560 断点与 `prefers-reduced-motion`）。`landing\i18n.js` 负责语言切换（优先级 `?lang=` → `localStorage['fz-landing-lang']` → `navigator.language` → 默认 `zh-CN`；支持 `zh-CN` / `zh-TW` / `en` / `ja`，同步 `<html lang>`、`document.title`、description 与 og meta）和设置截图标签页（`role=tablist/tab/tabpanel`、左右方向键/Home/End、`aria-selected` + `tabindex` + `hidden` 同步）。`landing\i18n\{zh-cn,zh-tw,en,ja}.js` 各 124 键（4 个 meta 键 + 120 个 `data-i18n` / `data-i18n-attr` 键），`landing\assets\` 复制 `assets\app.ico`、`docs\banner.png` 与四张 `docs\settings-*.png`。
- **Vercel 配置**：根目录 `vercel.json`（`cleanUrls`、`trailingSlash: false`、全站安全响应头 `X-Content-Type-Options` / `Referrer-Policy` / `X-Frame-Options` / `Permissions-Policy` / CSP `default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'`，`/landing/*` 缓存 `public, max-age=86400, stale-while-revalidate=604800`）与 `.vercelignore`（白名单只上传 `index.html` 与 `landing/**`，Rust 源码、文档与产物不进入部署）；`.gitignore` 补 `.vercel/`。
- **文档**：新增 `docs\landing-page.md`（文件组成、本地预览、Vercel Git 集成与 CLI 部署、自定义域名、内容维护、CSP 与排查）；README 补「落地页（Vercel）」小节、目录树与文档表；AGENTS 补目录约定与硬约束第 13 条。

### 验证

- 字典键集校验：四语言各 124 键，缺失 / 多余均为 0；`index.html` 引用的 120 个 `data-i18n` / `data-i18n-attr` 键全部命中字典且无未使用键；`landing\i18n.js` 通过 `node --check`；`vercel.json` 通过 `JSON.parse`；HTML 无内联 `style` 与内联 `<script>`，id 唯一、`aria-controls` / `aria-labelledby` 目标齐全、关键标签配对。
- 本地静态服务器 + 内置浏览器实测：默认简中正常渲染、无控制台报错；切换 English / 日本語 后标题、正文、`aria-label` 与 `<html lang>` 同步；`?lang=ja` 生效；点击与 `ArrowRight` 切换截图标签页时 `aria-selected`、`hidden`、`.is-active` 面板与焦点同步正确。
- 无头 Chrome 检查 1280 宽四语言首屏与简中整页：页头导航在 1280 / 1152 / 1041 宽均单行（收紧页头间距并缩短日文导航词条），1040px 及以下隐藏导航；1041 / 720 / 420 宽四语言无横向滚动溢出；`text-wrap: balance` 改善长标题换行；日文导航原词条过长导致竖排换行的问题已修正。
- 本轮未改 Rust 源码，未重跑 `cargo fmt` / `clippy` / `test` / `build.ps1`（仅版本三处、文档、静态页与 `.gitignore` 变更）。

## [2.0.76] - 2026-12-29

### 修复（Windows 归档顶层目录在 PowerShell 7 下丢失；CI Check 缺 llvm-tools）

- **Windows 打包改用系统 `tar.exe`（bsdtar，`-a` 按扩展名写 zip）**：`build.ps1` 打 standalone zip 与 `scripts\package.ps1` 打 CI 归档都改为从父目录 `& $tar -a -cf $zip -C <父目录> <顶层目录名>` 并检查 `$LASTEXITCODE`（`$tar = Join-Path $env:SystemRoot 'System32\tar.exe'`，缺失即抛错）。`Compress-Archive -Path <目录>` 在 PowerShell 5.1 下会写同名顶层目录、在 PowerShell 7（GitHub Actions `pwsh` runner）下会把目录内容摊到 zip 根，导致 Windows 构建的 `Verify Windows archive contains only 5 files` 步骤报「目录= 文件=FancyZonesCore.exe,…」。系统 `tar.exe` 在两种 PowerShell 下都写出顶层目录条目 + 5 个文件（共 6 个条目）。
- **CI Windows 归档断言放宽**：`.github\workflows\build.yml` 的 `Verify Windows archive contains only 5 files` 不再强制要求出现目录条目，改为断言除顶层目录 `FancyZonesTray-v<版本>-<os>-<arch>/` 外无其它目录（`$badDirs` 为空）、所有文件均位于该前缀下且去前缀后恰为 5 个白名单文件（`$got` 升序比对 `$want`）。
- **CI `Check` 作业补齐 `llvm-tools-preview`**：`Install Rust toolchain` 的 `components` 由 `rustfmt, clippy` 补为 `rustfmt, clippy, llvm-tools-preview`，修复 v2.0.74 起 `Check (windows-latest)` 的 `Verify exe resources and version info (Windows)` 步骤「未在 Rust 工具链中找到 llvm-readobj.exe」失败（`build-macos` 作业保持 `rustfmt, clippy` 不变）。
- 失败的 `v2.0.75` tag（CI 运行 `52452054424` 已取消，远端与本地 tag 均已删除）按发布流程不复用，改以 `v2.0.76` 提交重新打标签。

### 验证

- `cargo fmt --all -- --check` 通过；`cargo clippy --offline --locked --all-targets -- -D warnings` 零警告；`cargo test --offline --locked` 120 passed。
- `build.ps1 -NoRestart` 组装 `app\`：1.5 MB / 5 个文件；三 exe 版本资源均为 `2.0.76.0`：`FancyZonesTray.exe` 621,568 字节、`FancyZonesCore.exe` 512,512 字节、`FancyZonesEditor.exe` 434,176 字节；`FancyZonesCore.exe --version` 与 `FancyZonesEditor.exe --version` 均输出 2.0.76；`dist\FancyZonesTray-v2.0.76-windows-x64-standalone.zip`（626,361 字节）由系统 `tar.exe` 生成，顶层目录 `FancyZonesTray-v2.0.76-windows-x64-standalone/` 目录条目 + 5 个文件共 6 个条目。
- `scripts\smoke-p2.ps1` 9/9、`scripts\probe-t39.ps1` 14/14、`scripts\probe-t33.ps1` 13/13（v2.0.76 产物）；`.github\workflows\build.yml` YAML 合法；`build.ps1` 与 `scripts\package.ps1` UTF-8 BOM 保留。
- `src\` 199 个 `.rs` / 21,293 行，全部 ≤200 行；本轮未改源码与测试。

## [2.0.75] - 2026-12-29

### 新增（发行包嵌套同名顶层目录；设置面板四页免滚动）

- **发行包再嵌套一层同名顶层目录**：`build.ps1` 打完整独立版 zip 时先把 `app\*` 暂存到 `.tmp\zip\FancyZonesTray-v<版本>-windows-x64-standalone\`，再对该目录本身压缩（`Compress-Archive -Path $stage`），归档顶层目录与压缩包同名、内含 5 个文件；`scripts\package.ps1`（Windows CI 归档）与 `scripts\package.sh`（macOS/Linux）同样在 `.tmp\package\<target>\` 下建同名顶层目录后打包（zip 用 `cd "$parent" && zip -q -r`，tar.gz 用 `tar -czf -C "$parent"`）。`.github\workflows\build.yml` 的 `Verify Windows archive contains only 5 files` 步骤改为断言归档唯一目录为 `FancyZonesTray-v<版本>-<os>-<arch>/`、且去掉该前缀后恰为 5 个白名单文件。更新器兼容旧平铺归档与嵌套归档：新增 `src\update\archive_layout.rs` 的 `normalize_payload_layout`，在 `verify_and_extract` 解压后先试 `validate_payload`，不通过且根目录恰有唯一子目录（且该子目录校验通过）时把内容上移并删除空目录后再校验；新增 3 个单测（嵌套归一化、平铺保留、缺文件/多顶层拒绝）。
- **设置面板改为免滚动布局**：默认窗口尺寸由 600×560 调整为 **660×700**（`src\ui_metrics.rs` 统一定义 `WINDOW_W/H`、`BAR_H`、`PAD_X/Y`、`GAP`、`ROW_STEP=26`、`GROUP_HEAD=40`、`rows_height(n)=40+n*26` 与 `GROUP_HEIGHTS`；`src\ui_open_size.rs` 按 DPI 缩放、按 `SPI_GETWORKAREA` 工作区钳制（最小高度 320）并居中）；`ui_tabs.rs` 页定义由「分组列表」改为「分组行」，常规页「拖动与吸附」「窗口行为」双列并排、其下「启动」（`ui_form_layout.rs` 的 `layout_groups` 按行等宽并排，最后一列吃余量，控件按所在分组列定位与拉伸）；同步收紧行距与组内间距（外观颜色行 y 140/168/196、标签行 y 48..188；布局列表高 160、显示器列表高 62；排除应用编辑框高 120；高级页「其它」分组为复选框 + y=48 的「重叠判定 (0–3)」输入框，组高 `rows_height(2)`）；滚动容器保留为小屏/高缩放下的兜底。新增 `ui_metrics` 2 个单测：断言默认可视高度 577 覆盖四页内容高度且 10 个分组恰各出现一次。四张 `docs\settings-*.png` 用 v2.0.75 面板重拍（646×693，按 DWM 可见边界裁剪），`docs\banner.png` 右侧截屏区域同步换成新版常规页。

### 验证

- `cargo fmt --all -- --check` 通过；`cargo clippy --offline --locked --all-targets -- -D warnings` 零警告；`cargo test --offline --locked` 120 passed（新增 `ui_metrics` 2 项 + `archive_layout` 3 项）。
- `build.ps1 -NoRestart` 组装 `app\`：1.5 MB / 5 个文件；三 exe 版本资源均为 `2.0.75.0`：`FancyZonesTray.exe` 619,008 字节、`FancyZonesCore.exe` 512,512 字节、`FancyZonesEditor.exe` 434,176 字节；`FancyZonesCore.exe --version` 与 `FancyZonesEditor.exe --version` 均输出 2.0.75；`dist\FancyZonesTray-v2.0.75-windows-x64-standalone.zip`（624,581 字节）顶层目录 `FancyZonesTray-v2.0.75-windows-x64-standalone/` 内 5 个文件。
- `scripts\package.ps1 -Target x86_64-pc-windows-msvc` 与 `scripts\package.sh x86_64-unknown-linux-gnu 2.0.75` 本地实跑通过，Windows zip 与 Linux tar.gz 均带同名顶层目录；`.github\workflows\build.yml` YAML 合法。
- `scripts\smoke-p2.ps1` 9/9、`scripts\probe-t39.ps1` 14/14、`scripts\probe-t33.ps1` 13/13（v2.0.75 产物）。
- 隔离配置实窗逐页点击页签（96 DPI，外框 660×700、客户区 644×661）：滚动条 `nMax/nPage` 常规 370/371、布局 462/463、外观 482/483、高级 350/351，四页可滚动量均为 0；四张新截图目视确认无重叠、内容完整。
- `src\` 199 个 `.rs` / 21,293 行，全部 ≤200 行（最大 `src\i18n\zh_cn.rs` 199 行）。

## [2.0.74] - 2026-12-29

### 新增（编辑器支持新建/删除布局；更新 README 头图；CI 断言 `app\` 仅 5 个文件）

- **原生布局编辑器支持新建/删除布局**：编辑器窗口底部新增「新建」「删除」按钮（`ID_NEW=1006` / `ID_DELETE=1007`，与保存/关闭同排右对齐）。「新建」追加一个默认 2×2 网格布局（`rows`/`columns`=2、百分比各 `[5000,5000]`、`cell-child-map` `[[0,1],[2,3]]`、`spacing` 16、`sensitivity-radius` 20），名称按当前语言自动编号「新布局 N」并避开重名，生成 RFC 4122 v4 形式 GUID（大写带花括号，不引入额外随机数依赖），新增后自动选中并提示改名保存；「删除」先弹窗确认（默认按钮「否」），确认后移除布局并清理 `applied-layouts.json` 中引用该布局的已套用条目，选中相邻项。数据层拆分为 `editor_data_ops.rs`（保存/新增/删除写盘，均走 `store::write_verified` 并保留未知字段与 `.bak`）、`editor_data_new.rs`（默认模板与 GUID）、`editor_data_applied.rs`（间距同步与删除清理）、`editor_data_test_support.rs` 与 `editor_data_ops_tests.rs`（6 个新单测）；命令层新增 `editor_commands_ops.rs`（按钮动作、默认名与确认框）；四语言各补 8 个词条（`editor_new`/`editor_delete`/`editor_delete_confirm`/`editor_deleted`/`editor_delete_failed`/`editor_added`/`editor_add_failed`/`editor_new_name`），`editor_no_layouts` 文案改为提示点击「新建」；`--probe` 新增第 5 项「编辑器新增与删除布局」（`scripts\probe-t39.ps1` 同步为 5 项探针 / 14 项断言）。
- **README 头图更新**：`docs\banner.png` 右侧旧版设置面板截屏换成 v2.0.73 实测的常规页滚到底截屏（展示「启动」分组与已勾选的「开机自启」），画布尺寸 1280×320 与左侧标题区保持不变。
- **`app\` 5 文件白名单断言进入 CI 与脚本**：`scripts\smoke-p2.ps1` 新增「app 运行目录仅 5 个文件」断言（三枚 exe + `LICENSE` + `THIRD-PARTY-NOTICES.md`，无子目录）；`scripts\package.ps1` 打包前校验中转目录恰为这 5 个文件；`.github\workflows\build.yml` 的 Windows 构建在打包后新增 `Verify Windows archive contains only 5 files` 步骤，断言 zip 条目恰为该 5 个文件。

### 验证

- `cargo fmt --all -- --check` 通过；`cargo clippy --offline --locked --all-targets -- -D warnings` 零警告；`cargo test --offline --locked` 115 passed（新增 6 个编辑器数据层单测）。
- `build.ps1 -NoZip -NoRestart` 组装 `app\`：1.5 MB / 5 个文件；三个 exe 版本资源均为 `2.0.74.0`：`FancyZonesTray.exe` 617,472 字节、`FancyZonesCore.exe` 512,512 字节、`FancyZonesEditor.exe` 434,176 字节；`FancyZonesCore.exe --version` 与 `FancyZonesEditor.exe --version` 均为 2.0.74。
- 隔离配置实窗实测编辑器：点击「新建」追加「新布局 1」（2×2 网格、v4 GUID），删除弹出确认框（文案含布局名与回退说明），确认后布局移除，配置副本操作前后与列表一致；真实配置未被改写。
- `scripts\smoke-p2.ps1` 9/9、`scripts\probe-t39.ps1` 14/14、`scripts\probe-t33.ps1` 13/13（v2.0.74 产物）；`src\` 196 个 `.rs` / 21,039 行，全部 ≤200 行。

## [2.0.73] - 2026-12-29

### 变更（切换更新校验并移除旧 WPF 编辑器；更新 README 面板截图）

- **更新包校验切换到原生编辑器**：`src\update\archive.rs::validate_payload` 的 Windows 必需文件由 `PowerToys.FancyZonesEditor.exe` 改为 `FancyZonesEditor.exe`；`src\update\tests.rs` 的 `payload_requires_editor_to_protect_installed_runtime` 与 `src\update\drill_tests.rs` 同步断言新文件名。`src\update\drill_fixtures.rs` 的 `GOOD_ZIP` / `BAD_ZIP` 重新打包（三条目为 `FancyZonesTray.exe`、`FancyZonesCore.exe`、`FancyZonesEditor.exe`），`SUMS` 与 `GOOD_SIG_B64` 用本机加密保管的发布签名私钥重签（私钥临时导出到 `.tmp\signing\`，用后立即删除）。
- **移除旧编辑器回退**：`src\fzcore\editor.rs` 删除 `LEGACY_EDITOR_EXE`，`editor_path()` 只返回程序目录下的 `FancyZonesEditor.exe`，`toggle()` 只识别并结束该进程的实例。
- **清理构建脚本与运行目录**：`build.ps1` 移除 `-RuntimeSource` 参数、旧编辑器补齐段与旧 C++ 本体删除分支，改为白名单清理 `app\`（只保留三枚 exe 与 `LICENSE`、`THIRD-PARTY-NOTICES.md`，其余文件与子目录一律删除）；`app\` 从 647 个文件 / 215.5 MB 缩到 **5 个文件 / 1.5 MB**（旧 WPF 编辑器、.NET 11 运行时与语言资源目录全部清掉）。`scripts\package.ps1` 注释同步。
- **文档与许可**：`THIRD-PARTY-NOTICES.md` 重写为只列静态链接的两个 crate，并加「历史版本说明」注记 v2.0.72 及更早归档曾附带 PowerToys WPF 编辑器；`README.md`、`AGENTS.md`、`docs\architecture.md`、`docs\roadmap.md`、`docs\release-process.md`、`docs\troubleshooting.md`、`.github\CONTRIBUTING.md`、Issue 模板与 `.github\workflows\build.yml` 注释同步移除旧编辑器描述与 `-RuntimeSource` 用法。
- **README 面板截图更新**：`docs\settings-general.png` / `settings-layouts.png` / `settings-appearance.png` / `settings-advanced.png` 用隔离配置下的 v2.0.73 面板重拍（600×560，`PrintWindow`），常规页滚到底部展示新增的「启动」分组与「开机自启」复选框；README 截图说明改为 v2.0.73 实测。
- **实测自启切换（v2.0.72 产物）**：隔离配置 + 真实启动文件夹（`SHGetFolderPathW(CSIDL_STARTUP)` → `E:\Users\Admin\Start Menu\Programs\Startup\FancyZones.lnk`）下实测面板「开机自启」勾选/取消并逐次点保存：初始勾选态与快捷方式一致、勾选创建/取消删除、再次勾选重建且目标为 `FancyZonesTray.exe`、提示文案正常，共 10/10 通过；测后已还原原始 `.lnk`（SHA256 `4864D3C8…`）并清理新增进程。

### 验证

- `cargo fmt --all -- --check` 通过；`cargo clippy --offline --locked --all-targets -- -D warnings` 零警告；`cargo test --offline --locked` 109 passed（含重签后的演练四场景与更新载荷校验）。
- `build.ps1 -NoZip -NoRestart` 组装 `app\`：1.5 MB / 5 个文件；三个 exe 的版本资源均为 `2.0.73.0`：`FancyZonesTray.exe` 615,424 字节、`FancyZonesCore.exe` 510,464 字节、`FancyZonesEditor.exe` 411,648 字节；`FancyZonesCore.exe --version` 与 `FancyZonesEditor.exe --version` 均为 2.0.73。
- `scripts\smoke-p2.ps1` 8/8、`scripts\probe-t39.ps1` 13/13、`scripts\probe-t33.ps1` 13/13（v2.0.73 产物）；`src\` 190 个 `.rs` / 20,441 行，全部 ≤200 行。

## [2.0.72] - 2026-12-29

### 新增（T-40 设置面板「启动」分组开机自启开关）

- **面板常规页新增「启动」分组与「开机自启」复选框**（`src\ui_form_autostart.rs`）：初始勾选态读 `Startup\FancyZones.lnk` 是否存在；不往 `settings.json` 写新键，随面板「保存」生效（勾选=创建或重建指向当前 `FancyZonesTray.exe` 的快捷方式，取消=删除）；快捷方式更新失败时保存提示附带警告文案（`autostart_failed`）。四语言各补 `group_startup` / `tip_autostart` / `autostart_failed` 3 个词条，面板结构变为 10 个分组框（常规=拖动与吸附+窗口行为+启动）。
- **自启语义修正**：`shortcut.rs` 新增 `AutostartOp` 与 `plan()` / `apply()`（面板、托盘菜单与启动核对共用）；托盘启动 `ensure_autostart` 仅在快捷方式已存在但指向旧目录时重建，快捷方式缺失时保持关闭（此前缺失会无条件重建，导致取消自启在重启后失效）；托盘菜单勾选态与 `toggle_autostart` 直接读写快捷方式，移除 `Tray.autostart` 缓存字段。

### 验证

- `cargo fmt --all -- --check` 通过；`cargo clippy --offline --locked --all-targets -- -D warnings` 零警告；`cargo test --offline --locked` 109 passed（新增 `shortcut::tests::plan_covers_enable_disable_and_moved_install`）。
- `build.ps1 -NoZip -NoRestart` 组装 `app\`：215.5 MB / 647 文件；三个 exe 版本资源均为 `2.0.72.0`：`FancyZonesTray.exe` 615,424 字节、`FancyZonesCore.exe` 510,976 字节、`FancyZonesEditor.exe` 411,648 字节。
- `scripts\smoke-p2.ps1` 8/8、`scripts\probe-t39.ps1` 13/13、`FancyZonesCore.exe --version` 与 `FancyZonesEditor.exe --version` 均为 2.0.72；`src\` 190 个 `.rs` / 20,452 行，全部 ≤200 行。

## [2.0.71] - 2026-12-29

### 完成（T-39 Rust 原生布局编辑器最小闭环收尾）

- **修复编译错误与警告**：`editor_ui.rs` 补 `windows::core::w` 导入（`w!` 宏）；`editor_commands.rs` 导入 `EnableWindow`、移除未用 `ID_SPACING` 与多余的 `unsafe` 包裹；`editor_probe.rs` 移除未用导入与参数。
- **拆分超 200 行文件**：`editor_ui.rs`（335 行）拆出 `editor_ui_controls.rs`（控件创建/尺寸排布/预览自绘 + 窗口类注册，父模块 `editor_proc` 由子模块引用）；`editor_probe.rs`（301 行）拆出 `editor_probe_checks.rs`（读取/像素/保存写回校验子步骤）；拆分后两者分别为 182 / 131 行，全仓库无超 200 行源码文件。
- **离屏画布复用**：`fzcore\probe_canvas.rs` 由 `fzcore::probe` 私有子模块提升为顶层模块 `crate::fzcore::probe_canvas`（`Canvas` 与四个方法改 `pub(crate)`），`fzcore\probe.rs` 改 `use super::probe_canvas as canvas;`，编辑器探针直接复用同一离屏画布，消除 clippy `duplicate_mod` 错误。
- **构建与 CI 接入**：`build.ps1` 复制 `target\release\fancyzones-editor.exe` 为 `app\FancyZonesEditor.exe`（产物缺失即报错；`-RuntimeSource` 补齐旧 WPF 运行时不再覆盖新编辑器）；`scripts\package.ps1` 的 Windows CI 归档纳入 `FancyZonesEditor.exe`；`.github\workflows\build.yml` 的 exe 资源/版本校验 `$binaries` 纳入 `fancyzones-editor`。
- **新增 `scripts\probe-t39.ps1`**：在 `.tmp\config-test-t39\` 写入合成 fixture（2×2 网格自定义布局 + 指向它的已套用条目），运行 `FancyZonesEditor.exe --version` / `--probe`，断言版本一致、四项探针全部 `PROBE PASS`、无 `PROBE FAIL`、`PROBE SUMMARY: 4 passed, 0 failed`、退出码 0、`.bak` 为保存前原文、保存已落盘，并校验真实配置目录三个文件 SHA256 未变。

### 验证

- `cargo fmt --all -- --check` 通过；`cargo clippy --offline --locked --all-targets -- -D warnings` 零警告；`cargo test --offline --locked` 108 passed（含编辑器数据层 5 项、预览几何 3 项）。
- `build.ps1 -NoZip -NoRestart` 组装 `app\`：215.4 MB / 647 文件；三个 exe 版本资源均为 `2.0.71.0`：`FancyZonesTray.exe` 613,376 字节、`FancyZonesCore.exe` 509,440 字节、`FancyZonesEditor.exe` 410,112 字节。
- `scripts\probe-t39.ps1` 13/13、`scripts\probe-t33.ps1` 13/13、`scripts\smoke-p2.ps1` 8/8、`FancyZonesEditor.exe --version` 输出 `FancyZonesEditor 2.0.71`。
- `src\` 189 个 `.rs` / 20,343 行，全部 ≤200 行。
- 说明：v2.0.69 小节所列「未完成（T-39 剩余）」均已在 v2.0.71 补齐；`update::validate_payload` 暂仍要求 `PowerToys.FancyZonesEditor.exe`，旧 WPF 编辑器与 .NET 运行时仍留在 `app\`（待后续任务切换）。

## [2.0.70] - 2026-12-28

### 文档

- 优化 `README.md`：明确区分当前发版（仍回退旧 C# WPF 编辑器）与在途 Rust 原生编辑器，收敛三处重复描述；新增「诊断与自动化探针」「原生布局编辑器进展」「提交前门禁」说明，补齐 `FancyZonesEditor.exe --probe` 写配置的隔离警告与 GUI 子系统 CLI 取输出提示；拆分长段落、整理目录结构与文档表，提升可读性。

## [2.0.69] - 2026-12-28

### 新增（T-39 Rust 原生布局编辑器，进行中）

- **第三二进制 `fancyzones-editor`**：新增薄入口 `src\bin\fancyzones_editor.rs` 与 `lib.rs` 的 `run_editor`（产物 `FancyZonesEditor.exe`），Windows 专属模块 `src\editor.rs` 及子模块：
  - `editor_ui.rs`：Win32 窗口 `FancyZonesEditorWnd`（默认 720×500、最小 640×420，按 DPI 缩放），含自定义布局列表框、分区预览区、名称/间距编辑框、目标显示器标签、状态栏与保存/关闭按钮；单实例互斥量 `Local\FancyZonesEditor_InstanceMutex`。
  - `editor_data.rs`：读取 `custom-layouts.json`；保存名称与网格间距（范围 -100–400）走 `store::write_verified`（`.bak` 备份 + 回读校验，保留 `info` 等未知字段），并把新间距同步到 `applied-layouts.json` 中引用同一 uuid 的已套用条目。
  - `editor_preview.rs`：按 `editor-parameters.json` 的目标显示器工作区（缺失/损坏回退 1920×1080）等比缩放并居中（比例不同留黑边），分区几何复用本体 `zones::zones_for`，绘制复用 `overlay_render::paint_zones`（与覆盖层同一套配色）。
  - `editor_commands.rs`（列表选中、刷新、保存与状态提示）与 `editor_params.rs`（解析目标显示器）。
  - 命令行：`FancyZonesEditor.exe --version`、`--probe`（`src\editor_probe.rs`：读取自定义布局 → 离屏画布校验预览分区像素 → 保存写回并校验未知字段/备份/已套用条目同步 → 经 `fzcore::watch::Watcher` 校验保存触发本体热加载，输出 `PROBE PASS/FAIL` 与 `PROBE SUMMARY`）。
- **编辑器拉起切换**：`fzcore::editor::editor_path()` 优先 `FancyZonesEditor.exe`，缺失时回退 `PowerToys.FancyZonesEditor.exe`；`fzcore::editor::toggle` 同时识别并结束两种编辑器进程；托盘动作与面板布局列表双击（`tray_actions.rs` / `ui_form_apply.rs`）改用 `editor_path()`；更新助手 `install_win.rs` 额外结束 `FancyZonesEditor`。
- **四语言词条**：简中/繁中/英文/日文各新增 15 个编辑器词条（`editor_*`）。
- **单元测试**：新增 `editor_data_tests.rs`（5 项）与 `editor_preview_tests.rs`（3 项）。

### 未完成（T-39 剩余）

- `build.ps1` 尚未复制 `fancyzones-editor.exe` 为 `app\FancyZonesEditor.exe`，CI 的 exe 资源/版本校验未纳入新产物；`scripts\probe-t39.ps1` 尚未创建。
- `src\editor_ui.rs`（339 行）与 `src\editor_probe.rs`（305 行）超过单文件 200 行上限，待拆分。
- `update::validate_payload` 暂未要求新编辑器；旧 WPF 编辑器与 .NET 运行时暂留 `app\`。
- v2.0.69 尚未做 release 构建与探针实测（本机链接环境缺失，见 `docs\STATE.md` 已知坑）。

## [2.0.68] - 2026-12-28

### 修复（T-33 收尾）

- **探针窗口不再遮挡桌面**：探针③原用 `STATIC` 窗口类 + `WS_OVERLAPPEDWINDOW | WS_VISIBLE` 创建 400×300 带标题栏的顶层窗口，会在用户桌面上弹出并遮挡视线；改为自注册窗口类 `FancyZones_ProbeWindow`（`AtomicBool` 保证只注册一次）+ `WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` + `WS_POPUP | WS_VISIBLE`（160×100），不抢焦点、不入任务栏、面积小。`WS_POPUP` 无 `WS_SIZEBOX`，吸附时只移动位置不改变大小，因此位置比对由整矩形改为**左上角容差比对**（`TOLERANCE = 2` 像素）。
- **探针窗口代码拆分**：`src\fzcore\probe_window.rs`（134 行）只保留断言编排，Win32 支撑（窗口类注册、测试窗口创建、摆位、位置比对、矩形格式化）拆到新文件 `src\fzcore\probe_window_win.rs`（108 行），满足单文件 200 行上限。
- **`app_reapply` 提升为 `fzcore` 顶层模块**：原先以 `#[path]` 挂在 `app_runtime` 下，探针模块无法访问；改为在 `src\fzcore\mod.rs` 声明 `pub(crate) mod app_reapply;`，`app_runtime.rs` 与 `probe_layout.rs` / `probe_window.rs` 统一从 `crate::fzcore::app_reapply` 导入 `reapply_snapped` / `allows_move` / `ReapplyReason`。
- **PowerShell 5.1 退出码修复**：`scripts\probe-t33.ps1` 的 `Start-Process -PassThru` 需先访问 `$p.Handle` 缓存进程句柄，否则进程退出后 `ExitCode` 为空，导致「探针退出码 0」断言失效。

### 文档

- `docs\TASKS.md`：T-33 移入已完成区并补验证记录；`docs\STATE.md` 同步 v2.0.68 基线。

## [2.0.67] - 2026-12-28

### 新增（自动化探针 `--probe`，T-33）

- 新增进程内自动化探针：`FancyZonesCore.exe --probe`（`src\fzcore\probe.rs`，由 `app::run` 在诊断参数分支分流）逐项输出 `PROBE PASS/FAIL <项名>: <详情>` 与 `PROBE SUMMARY: N passed, M failed`，有失败项时退出码为 1。不依赖交互桌面、不移动鼠标、可重复运行：
  - **覆盖层高亮像素级校验**（`probe_overlay.rs` / `probe_canvas.rs`）：在离屏 32bpp DIB 上用真实绘制路径 `overlay_render::paint_zones` 渲染三列分区，逐分区采样本分区中心（高亮色）、其余分区中心（底色）与分区间隙（色键底色）。
  - **非零工作区原点换算**（`probe_client.rs`）：用副屏几何（work 原点 `(1920,48)`）走 `overlay_render::client_rects` 换算后再渲染，核对客户区坐标下的像素位置。
  - **换分辨率后的布局重算**（`probe_layout.rs`）：以 1920×1080 → 2560×1440 合成工作区核对分区数不变、相对比例保持、像素宽度放大，吸附目标矩形随之放大；并核对显示变化与分区集变化分别受 `display_or_work_area_change_move_windows` / `zone_set_change_move_windows` 控制。
  - **已吸附窗口重摆**（`probe_window.rs` / `probe_window_win.rs`）：创建不抢焦点的测试工具窗口并写入 `state.snapped`，调用真实入口 `reapply_snapped`，核对显示变化开关开时窗口移到分区矩形、关时原地不动、分区集变化开关开时才重排。
- 新增 `scripts\probe-t33.ps1`（UTF-8 BOM）：在 `.tmp\config-test-t33\` 隔离配置副本下运行 `--version` 与 `--probe`，逐项断言 7 条 `PROBE PASS`、无 `PROBE FAIL`、汇总 `0 failed`、退出码 0，并核对隔离配置与真实 `settings.json` 哈希未变；结束时清理副本与 `FANCYZONES_CONFIG_DIR`。

### 修复（重排开关语义与覆盖层客户区坐标）

- **显示变化重排开关**：`reapply_snapped` 原先统一按 `zone_set_change_move_windows`（默认 false）判断，默认配置下 `WM_DISPLAYCHANGE` 也不重排。新增 `ReapplyReason::{ZoneSetChanged, DisplayChanged}` 与 `allows_move`：`WM_DISPLAYCHANGE` 按 `display_or_work_area_change_move_windows`、配置热加载按 `zone_set_change_move_windows` 分别判定；`app_reapply.rs` 提升为 `fzcore` 顶层模块（`src\fzcore\app_reapply.rs`）供运行时与探针共用。
- **覆盖层客户区坐标换算**：`overlay::show_for` 原先把屏幕坐标的分区矩形直接交给覆盖层窗口绘制（窗口原点为 `monitor.work` 左上角），工作区原点非 `(0,0)` 的显示器（副屏、顶部/左侧任务栏）上分区整体偏移。新增 `overlay_render::client_rects` 减去 work 原点，真实绘制与探针共用。

### 重构（覆盖层绘制拆分）

- 新增 `src\fzcore\overlay_render.rs`（色键 `KEY_COLOR`、`rgb`、`ZoneStyle`、`paint_zones`、`client_rects`），`overlay.rs` / `overlay_paint.rs` 与离屏探针共用同一段绘制代码；`overlay_paint.rs` 只保留窗口类注册与 `WM_PAINT` 过程。

### CI（exe 资源与版本信息校验）

- `.github\workflows\build.yml` 的 `Check (windows-latest)` 作业在 debug 构建后新增校验步骤：用 PowerShell `FileVersionInfo` 核对 `fancyzones-tray.exe` / `fancyzones-core.exe` 的 `FileVersion` / `ProductVersion` 等于 `Cargo.toml` 版本 + `.0`，`ProductName` 为 `FancyZones Standalone`、`LegalCopyright` 为 `MIT License`；再用 Rust 工具链自带的 `llvm-readobj --coff-resources` 确认 ICON / GROUP_ICON / VERSIONINFO / MANIFEST 四类资源齐全，不符即失败。

### 文档（头图与模块说明）

- `docs\banner.png` 更新：标题旁加入应用图标（取自 `assets\app.ico`），右侧改放带标题栏图标的设置面板 4 标签页截屏（`docs\settings-general.png`），展示当前图标与界面外观。
- README / `docs\architecture.md` / `AGENTS.md` / `docs\troubleshooting.md` 同步 `--probe` 命令、`scripts\probe-t33.ps1` 与 `fzcore` 新增子模块（`overlay_render`、`app_reapply`、`probe*`）。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（100 passed，新增 `allows_move` 开关真值表 2 项与 `client_rects`/`rgb` 4 项）通过。
- `cargo build --release --offline --locked -j 1` 通过并更新 `app\`（`FancyZonesTray.exe` 610,304 字节、`FancyZonesCore.exe` 505,344 字节）；`app\FancyZonesCore.exe --version` 输出 `FancyZonesCore 2.0.67`。
- `app\FancyZonesCore.exe --probe` 7/7 通过（覆盖层高亮 / 分区间隙 / 客户区换算 / 几何重算 / 吸附目标 / 开关分离 / 窗口重摆）；`scripts\probe-t33.ps1` 13/13 通过；`scripts\smoke-p2.ps1` 8/8 通过；真实 `settings.json` 哈希未变。
- T-38 的 CI 校验步骤已在本地用 2.0.67 `app\` 产物实跑脚本逻辑通过，GitHub Windows runner 上首次运行待远端确认。

## [2.0.66] - 2026-12-28

### 新增（图标与版本信息）

- **托盘通知区图标改用 exe 内嵌资源**：`src\icon.rs` 新增 `tray_icon_preferred(size)`，优先用 `LoadImageW` 从内嵌图标组（ID 1，按系统小图标尺寸）加载，失败时才回退 `tray_icon` 程序化绘制；`src\tray.rs` 初始化托盘图标改用它，与窗口图标保持同一来源。
- **exe 版本信息资源**：新增 `build\version_info.rs`，按 `VS_VERSIONINFO` 结构生成 `RT_VERSION`（类型 16，ID 1）资源并随图标/清单一起由 `build\icon_obj.rs` 嵌入两个产物——`FileVersion` / `ProductVersion` 为 `2.0.66.0`（取自 `Cargo.toml`），`ProductName` / `CompanyName` / `FileDescription` 为 `FancyZones Standalone`，`LegalCopyright` 为 `MIT License`；因两个二进制共用同一资源对象，不写 `InternalName` / `OriginalFilename`。资源管理器属性页与 `FileVersionInfo` 均可读到版本信息。

### 文档（界面截图与说明同步）

- README「界面」章节改为 4 张当前标签页截图：`docs\settings-general.png`、`docs\settings-layouts.png`（重拍）、`docs\settings-appearance.png`、`docs\settings-advanced.png`；删除早期单页版的 `docs\settings-top.png` 与 `docs\settings-bottom.png`。
- README 目录树补充 `build\version_info.rs`，`icon.rs` 说明改为托盘/窗口图标优先内嵌资源；已知限制同步二进制大小（`610,304` / `491,520` 字节）与运行目录约 217 MB；`docs\architecture.md` 同步图标来源、版本资源与托盘体积。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（94 passed）通过。
- `cargo build --release --offline --locked -j 1` 通过，`app\` 更新为 v2.0.66（`FancyZonesTray.exe` 610,304 字节、`FancyZonesCore.exe` 491,520 字节）；`llvm-readobj --coff-resources` 校验两产物含 ICON、GROUP_ICON、VERSIONINFO、MANIFEST 四类资源；PowerShell `FileVersionInfo` 读出 `2.0.66.0`；`app\FancyZonesCore.exe --version` 输出 `FancyZonesCore 2.0.66`。
- `scripts\smoke-p2.ps1` 8/8 通过；截图使用 `.tmp\config-shot\` 隔离配置副本（含真实自定义布局），真实 `settings.json` 哈希未变。

## [2.0.65] - 2026-12-28

### 新增（应用图标）

- 新增 `assets/app.ico`（16 / 20 / 24 / 32 / 40 / 48 / 64 / 128 / 256 共 9 个尺寸，深色圆角底 + 蓝色分区条，与托盘图标同一设计）。
- `build.rs` 新增图标资源嵌入：读取 `assets/app.ico` 与 `app.manifest`，由 `build/icon_obj.rs` 装配资源目录（根 → 类型 → ID → 语言 0x0409 → 数据入口）、`build/coff.rs` 生成含 `.rsrc$01` / `.rsrc$02` 的 COFF 目标文件交给链接器（等价 cvtres，不依赖 `rc.exe`），并用 `/MANIFEST:NO` 关闭链接器自动清单；资源段特性与 cvtres 一致（可写），避免只读 `.rsrc` 导致加载器报「不是有效的 Win32 应用程序」。
- 应用图标随两个二进制一起嵌入（`FancyZonesTray.exe` / `FancyZonesCore.exe`），资源管理器与任务栏可显示图标。
- `src/icon.rs` 新增 `app_icon(size)` 从 exe 内嵌图标组（ID 1）加载图标；`src/ui_classes.rs` 的设置面板窗口类与 `src/tray.rs` 的托盘宿主窗口类改用 `WNDCLASSEXW` 并挂上大/小图标（标题栏、Alt+Tab 与消息框显示应用图标）。托盘通知区图标仍由 `tray_icon` 程序化绘制（同一设计）。

### 新增（已有实例时 `--settings` 转发）

- 已有托盘实例在运行时，再次带 `--settings` 启动不再静默退出，而是向运行中的托盘隐藏窗口投递 `WM_OPEN_SETTINGS` 打开或激活设置面板（`src/entry.rs`、`src/tray.rs`、`src/tray_wnd.rs`，新增 1 个单测）。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（94 passed）通过。
- 调试产物资源目录校验：`llvm-readobj --coff-resources` 显示 ICON × 9、GROUP_ICON × 1、MANIFEST × 1；`FancyZonesCore.exe --version` 正常启动。
- `cargo build --release --offline --locked -j 1` 通过并更新 `app\` 产物（`FancyZonesTray.exe` 608,768 字节、`FancyZonesCore.exe` 490,496 字节，均为 v2.0.65）；release 产物资源目录校验同为 ICON × 9 / GROUP_ICON × 1 / MANIFEST × 1，`app\FancyZonesCore.exe --version` 输出 `FancyZonesCore 2.0.65`。
- `src\tray.rs` 在 `--settings` 转发后超过 200 行，将 `WM_OPEN_SETTINGS` 与 `request_open_settings` 移入 `src\tray_wnd.rs`（tray.rs 194 行，`fzcore` 等全部源码 ≤200 行）。

## [2.0.64] - 2026-12-28

### 文档（README 按 v2.0.63 当前状态校正）

- **设置面板描述**：改为 4 个标签页（常规 / 布局 / 外观 / 高级）；删除「11 个设置键已禁用并标注未实现」的过时表述，改为全部 43 个设置键都由本体消费，并列出布局名标签（九宫格位置 0–8）、切换时闪现分区、吸附后取消圆角、新窗口回到上次分区与新窗口开在活动显示器（v2.0.59–v2.0.62 完成）。
- **界面章节**：改为描述 4 标签页与各页分组，并注明现有三张截图是早期单页版截图。
- **目录结构**：`fzcore\` 补充 `layout_label*` / `flash` / `window_corner` / `new_window` 等子模块；`scripts\` 补 `signing-key.ps1`。
- **已知限制**：二进制大小同步为 v2.0.63 实测值（`FancyZonesTray.exe` 495,616 字节、`FancyZonesCore.exe` 377,856 字节）。
- 保留此前未提交的补充：Windows 更新仅信任 System32 `tar.exe`、更新助手句柄等待/退出码/24 小时目录清理、`applied-layouts.json` 严格解析与回滚、CLI 校验与未知参数提示、CI 七个作业（新增 `audit` 阻塞发布）及 `docs\release-process.md` 链接。

### 验证

- 纯文档改动，`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 复核通过（93 passed，与 v2.0.63 代码一致）。

## [2.0.63] - 2026-12-28

### 修复（拆分超长源文件，恢复 200 行上限）

- **`src\fzcore\commands.rs`（210 → 140 行）**：同分区窗口环形切换（`nextTab` / `prevTab`）抽到新文件 `src\fzcore\commands_cycle.rs`（80 行，含其单元测试），主文件只保留键盘吸附与布局切换命令。
- **`src\fzcore\drag.rs`（208 → 155 行）**：拖拽过程中的覆盖层高亮更新抽到新文件 `src\fzcore\drag_move.rs`（60 行），主文件只保留拖拽会话生命周期。
- **`src\fzcore\app_runtime.rs`（208 → 154 行）**：诊断日志写入抽到 `src\fzcore\app_log.rs`（32 行）、配置变化后重排已吸附窗口抽到 `src\fzcore\app_reapply.rs`（39 行）。
- 起因是 T-32 四个批次的新增代码把上述三个文件推过了 200 行上限（`code-split-200` 规则）。本轮只做等价搬迁，外部行为与公开导出契约不变（`commands::cycle_windows`、`drag::on_location_change`、`app_runtime::log` / `reapply_snapped` 的调用方无需改动）。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings` 通过；`cargo test --offline --locked` 93 passed（无新增用例，纯搬迁）。
- `src\` 现有 167 个 `.rs` / 17,672 行，**无文件超过 200 行**（最大 `src\cli.rs` 197 行）。

## [2.0.62] - 2026-12-28

### 新增（T-32 批次 D：新窗口策略 2 项）

- **新增 `src\fzcore\new_window.rs`**：新窗口出现时按设置处理——`fancyzones_openWindowOnActiveMonitor` 开启时把窗口平移到活动显示器的工作区中心（保持尺寸），`fancyzones_appLastZone_moveWindows` 开启时把窗口吸附回上次聚焦过的分区并登记为已吸附。
- **新增两个 WinEvent 钩子**：`EVENT_SYSTEM_FOREGROUND` 用于跟踪活动显示器与上次聚焦的分区（前台窗口本身在吸附记录中时，其分区即成为「上次分区」）；`EVENT_OBJECT_CREATE` 识别新建的顶层窗口。窗口创建事件通过 `PostMessage` 转交主窗口消息循环处理，避免在钩子回调里做窗口操作。
- **状态扩展**：`CoreState` 增加 `last_zone` 记录最近聚焦过的分区；拖拽吸附与键盘吸附成功后同步更新该记录。
- **面板全部启用**：移除 `fancyzones_appLastZone_moveWindows` 与 `fancyzones_openWindowOnActiveMonitor` 的「未实现」禁用标记；`ui_form_build.rs` 的「未实现」开关清单随之清空，标题不再追加「未实现」后缀，四种语言的 `unimplemented_suffix` 文案一并移除。**至此本体不再有未消费的设置键。**

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings` 通过；`cargo test --offline --locked` 93 passed（新增活动显示器初值 1 项）。

## [2.0.61] - 2026-12-28

### 新增（T-32 批次 C：吸附后取消圆角）

- **新增 `src\fzcore\window_corner.rs`**：吸附后按 `fancyzones_disableRoundCornersOnSnap` 设置窗口的 DWM「窗口角偏好」属性——开启时设为 `DWMWCP_DONOTROUND` 取消圆角，关闭时恢复 `DWMWCP_DEFAULT` 交回系统默认。老系统不识别该属性时调用失败即静默忽略，不影响吸附本身。
- **三个吸附路径均接入**：拖拽吸附落区（`fzcore\drag.rs`）、键盘方向键吸附（`fzcore\commands.rs`）、配置热加载后重新套用布局（`fzcore\app_runtime.rs`）。
- **面板启用该功能**：移除 `fancyzones_disableRoundCornersOnSnap` 的「未实现」禁用标记。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings` 通过；`cargo test --offline --locked` 92 passed（新增圆角偏好取值 1 项）。

## [2.0.60] - 2026-12-28

### 新增（T-32 批次 B：切换时闪现分区）

- **新增 `src\fzcore\flash.rs`**：布局快速切换后短暂闪现各显示器当前生效的分区，800 毫秒后由本体主窗口的计时器自动收起（`TIMER_FLASH`），复用既有分区覆盖层绘制，不新增窗口类。
- **判定条件**：仅在「快速布局切换」（`fancyzones_quickLayoutSwitch`）与「切换时闪现分区」（`fancyzones_flashZonesOnQuickSwitch`）同时开启时闪现，与上游语义一致。
- **面板启用该功能**：移除 `fancyzones_flashZonesOnQuickSwitch` 的「未实现」禁用标记。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings` 通过；`cargo test --offline --locked` 91 passed（新增闪现判定 1 项）。

## [2.0.59] - 2026-12-28

### 新增（T-32 批次 A：布局名标签 7 项）

- **新增 `src\fzcore\layout_label.rs`**：布局切换后在屏幕上短暂显示布局名。用独立的分层窗口承载——不抢焦点（`WS_EX_NOACTIVATE`）、点击穿透（`WM_NCHITTEST` 返回 `HTTRANSPARENT`）、圆角背景（`SetWindowRgn` + `CreateRoundRectRgn`）、文字色/背景色/字号/内边距均取自设置；到显示时长后由窗口自身的计时器自动隐藏，退出时也统一隐藏。
- **设置模型补齐 6 个样式字段**：`layout_name_label_placement`（九宫格位置）、`text_color`、`background_color`、`font_size`、`padding`、`duration`，并接入 `fzcore\settings_load.rs` 读取与范围收敛（位置 0–8、字号 8–128、内边距 0–64、时长 300–10000 ms）。
- **位置取值范围由 0–6 扩到 0–8**：面板（`ui_form_appearance.rs`）与 CLI 键范围（`settings_keys.rs`）同步放宽，使九宫格的「右下」（8）可达，与参考文档「左上→右下」一致。
- **面板启用该功能**：移除 `fancyzones_layoutNameLabelEnabled` 的「未实现」禁用标记，其已有的 6 个样式控件随即生效。
- **触发点**：快速布局切换（`Win+Ctrl+Alt+数字`）套用布局成功后显示对应布局名。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings` 通过；`cargo test --offline --locked` 90 passed（新增布局名标签九宫格锚点 2 项 + 样式键读取与收敛 1 项）。

## [2.0.58] - 2026-12-28

### 文档（登记 T-32 与本体缺失功能的核查结论）

- **核查本体未消费的设置键**：逐键核实 `src\` 内引用，`fancyzones_appLastZone_moveWindows`、`fancyzones_openWindowOnActiveMonitor`、`fancyzones_flashZonesOnQuickSwitch`、`fancyzones_disableRoundCornersOnSnap`、`fancyzones_layoutNameLabelEnabled` 这 5 个开关除 `fzcore\settings_load.rs`（读取）与 `i18n`（文案）外**没有任何消费分支**——设置结构里虽有对应字段，但本体从不据此改变行为；面板因此把它们禁用并标注「未实现」。另有 6 个布局名标签样式键（`Placement` / `TextColor` / `BackgroundColor` / `FontSize` / `Padding` / `Duration`）虽已在 CLI 白名单与面板控件里就位，但本体同样不消费。合计 11 个键相对上游 PowerToys FancyZones 缺失。
- **登记 T-32 并分四批实施**：① 布局名标签 7 项（独立分层标签窗口 + 九宫格位置 + 到时自动隐藏）；② 切换时闪现分区；③ 吸附后取消圆角（DWM 窗口角偏好）；④ 新窗口策略 2 项（新增前台窗口事件钩子）。每批补单元测试、移除面板「未实现」标记并同步 `docs\settings-reference.md`。

## [2.0.57] - 2026-12-28

### 新增（本机签名私钥的加密保管）

- **新增 `scripts\signing-key.ps1`**：更新签名私钥不再以明文躺在 `.tmp\`（该目录会话结束即清），改用 Windows DPAPI（当前用户作用域）加密保存到 `%USERPROFILE%\.secrets\update-signing-key.dpapi`，并把文件 ACL 收紧为当前用户与 `SYSTEM`。脚本提供四个操作：`-Save <pem路径>` 加密存入、`-Export <路径>` 解密导出（供 `scripts\sign-release.ps1 -SigningKey` 使用）、`-ToClipboard` 解密后复制到剪贴板（配置 GitHub Secret 时直接粘贴，明文不落盘）、`-ShowStore` 查看保管文件路径。
- **本机私钥已完成迁移**：原 `.tmp\signing\update-signing-key.pem` 已加密转入保管文件并删除明文副本；解密导出内容与原文件逐字节一致（仅末尾 CRLF/LF 差异，签名流程会自行规范化）。
- **文档同步**：`docs\SIGNING-KEY-ROTATION.md` 第 3 节补充 GitHub Secret 的取值方式并新增 3.1 节「本机私钥的加密保管」，第 6 节存储清单改为「不落 `.tmp\`」；`docs\release-process.md` 的发布前置与本机重签步骤改为先从保管文件导出。

### 验证

- `scripts\signing-key.ps1 -Save` / `-Export` / `-ShowStore` / `-ToClipboard` 四个操作实测通过；导出 PEM 与原私钥规范化后完全一致；删除 `.tmp\signing\` 明文副本后仍可从保管文件解密。
- `cargo build --release --offline --locked -j 1` 通过，`app\` 重新组装为 v2.0.57（496,640 / 369,664 字节），`scripts\smoke-p2.ps1` 8/8 通过（含产物内嵌版本一致性校验）。

## [2.0.56] - 2026-12-28

### 修复（T-30：Linux 平台编译失败导致 CI Linux 门禁失败并阻塞 tag 发布）

- **严重缺陷**：GitHub Actions 连续 5 次 `Check (ubuntu-latest)` 失败（Clippy 步骤），两个 Linux 目标 `Build` 随之失败。`release` 作业的 `needs` 含 `check` / `build`，因此**打 `v*` tag 触发发布时，Linux 编译失败会直接阻塞 Release 作业**（push 到 `main` 的运行中 `Release` 显示 `skipped` 属正常——该作业带 `if: startsWith(github.ref, 'refs/tags/v')`，仅 tag 触发；这是本轮核实后对先前表述的纠正）。根因是共享模块按「全平台编译」组织，但消费者实际只有 Windows 与 macOS，非 Windows 目标下整模块退化为死代码，`clippy -D warnings` 直接失败。用 `cargo clippy --target x86_64-unknown-linux-gnu` 在本地复现出 3 类共 27 个错误。
- **Unix HTTP 实现调用不存在的函数**（编译错误）：`src\update\http_unix.rs` 两处调用 `super::insecure_http_allowed()`，但该函数从未存在——信任策略的实际函数是 `policy::http_allowed(url)`（按 URL 判定回环主机，而非无参全局布尔）。Windows 走 WinHTTP 不经过这段代码，因此问题只在 Linux/macOS 暴露。修复：在 `src\update\http.rs` 增加 `http_allowed_for(url)` 转发到统一策略，Unix 侧改用它，判定口径与 `validate_url` 完全一致（避免「校验放行但 curl 拒绝」这类错配）。
- **非 Windows 未用导入**：`src\cli.rs` 的 `use crate::hotkey::Hotkey`（唯一使用者 `check_editor_hotkey` 是 `#[cfg(windows)]`）；`src\store.rs` 再导出的 `value_to_int`（唯一跨模块使用者 `src\layout_apply.rs` 是 Windows 专属模块）。均按平台限定。
- **模块声明按平台限定**：`zone_geometry`（只有 Windows 本体与 macOS 后端使用）、`update\base64` 与 `update\signature_key`（只服务于 Windows 的 CryptoAPI 验签）改为按平台声明，而非逐个加 `allow(dead_code)` 掩盖。
- **保持非 Windows 原有信任语义**：其它平台没有验签实现（不引入第三方库），仍依赖清单里的 SHA256 并允许回退到 `asset.digest`；本次只消除死代码，不收紧也不放宽该策略。

### 验证

- `cargo clippy --offline --locked --all-targets -- -D warnings` 通过（Windows）；新增 `cargo clippy --offline --locked --all-targets --target x86_64-unknown-linux-gnu / x86_64-apple-darwin / aarch64-unknown-linux-gnu -- -D warnings` 三个目标全部零警告——这三个目标此前都会让 CI 失败。
- `cargo fmt --all -- --check`、`cargo test --offline --locked` 通过（单一库测试目标 87 passed）。
- `cargo build --release --offline --locked -j 1` 与 `scripts\smoke-p2.ps1` 8/8 通过。
- **CI 实证**：修复前的运行 `#52244377407`（`@ 89b5b5e`）中 `Check (ubuntu-latest)` 与 `Build (x86_64-unknown-linux-gnu)` / `Build (aarch64-unknown-linux-gnu)` 均为 `failure`；修复后的运行 `#52250766830`（`@ f6c9214`）中这三项全部 `success`，`Check (macos-latest)` 亦首次转为 `success`，两个 Windows Build 与 `Audit dependencies` 同样 `success`。仅两个 macOS 归档 Build 因 GitHub hosted runner 容量不足为 `cancelled`（非编译失败）。

## [2.0.55] - 2026-12-28

### 文档（记录本轮实测到的环境坑）

- **`docs\STATE.md` 已知坑补充**：① `github.com` 被代理层阻断但 `api.github.com` 可达时的 GitHub REST API 推送退路（Git Data API 四步流程），并记明两个易错点——`file mode` 必须取本地 `git ls-tree` 真实值而非 `os.access(X_OK)`（Windows 下恒真会把全部文件标成 100755）、API 会剥离提交消息末尾换行故校验远端要比对 blob SHA 与 mode 而非 SHA 本身；`git credential fill` 须以 stdin 传入 `protocol`/`host` 否则返回空。② release 构建需 `-j 1`（本机可用内存约 6.5 GB，默认并行度报 os error 1455「页面文件太小」）。③ `build.ps1` 在 PowerShell 工具里会被 cargo 的 stderr 误判为失败（`$ErrorActionPreference='Stop'` + native 命令写 stderr 触发 `NativeCommandError`），导致脚本在复制产物前中断、`app\` 里仍是旧版 exe，改用 Bash 跑 cargo 后手工 `cp`。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全部通过（单一库测试目标 87 passed）。
- 版本三处（`Cargo.toml` / `Cargo.lock` / `app.manifest`）与 `CHANGELOG.md` 顶部小节一致。

## [2.0.54] - 2026-12-28

### 修复（文档事实补齐）

- **补写 v2.0.53 的 CHANGELOG 小节**：v2.0.53 提交（`2bba2a6`）bump 了 `Cargo.toml` / `Cargo.lock` / `app.manifest` 至 2.0.53 并新增两份文档，但**漏写 `[2.0.53]` 小节**，违反本仓库铁律与 `docs\release-process.md` 第 1 节第 3 步。本次补齐，内容见下方 `[2.0.53]` 小节。
- **`docs\STATE.md` 版本与基线数字校正**：版本声明由 `2.0.52` 改为 `2.0.53`；源码规模由 16,823 行校正为 16,825 行；补充 `src\ui_form_events.rs` / `ui_form_layout_paint.rs` / `ui_classes.rs` / `ui_tooltip.rs` 拆分后的子模块清单。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全部通过（单一库测试目标 87 passed）。
- `CHANGELOG.md` 顶部小节版本号与 `Cargo.toml` / `Cargo.lock` / `app.manifest` 一致性复核通过。

## [2.0.53] - 2026-12-28

### 文档（补记）

- **新增 `docs\release-process.md`**：发布流程完整说明——版本三处同步（`Cargo.toml` / `Cargo.lock` / `app.manifest`）、本地门禁清单（`fmt` / `clippy -D warnings` / `test` / `build.ps1` / `scripts\smoke-p2.ps1`）、`UPDATE_SIGNING_KEY` Secret 配置、打标签触发 CI 签名、CI 归档与本机 standalone 补传重签的先后顺序与失败回退点。
- **新增 `docs\troubleshooting.md`**：常见故障排查——托盘不显示与单实例互斥、本体日志路径与 1 MiB 轮转、开机自启快捷方式重建、`settings.json` 损坏从 `.bak` 恢复、热加载 400ms 内容指纹、显示器实例 ID 变化后的重新匹配、编辑器热键无反应与冲突预检、拖拽不吸附的退化布局前提、更新验签失败与缺少 `.sig` 的处置、PowerShell 抓不到 GUI 子系统进程 CLI 输出的绕行写法、构建脚本需 UTF-8 BOM、`build.ps1` 文件占用处理、macOS/Linux 平台限制。
- **子模块计数校正**：`AGENTS.md` 与 `README.md` 中设置面板子模块数量由 19 更正为 20（`ui_classes.rs` / `ui_form_events.rs` / `ui_form_layout_paint.rs` / `ui_tooltip.rs` 拆分后）。
- **CI 依赖说明校正**：`README.md` 的 `release` 作业依赖补上 `audit`（RustSec 依赖审计已阻塞发布）。

### 修复

- **更新安装测试临时目录清理**：`src\update\install_win_tests.rs` 的 `Fixture::cleanup` 在移除本测试目录后，额外尝试删除已空的共享临时根 `%TEMP%\FancyZonesTrayUpdate`，避免并发测试残留空目录（仅在目录为空时才会被删除，不影响其他并发测试）。

## [2.0.52] - 2026-12-28

### 审查 P3 低危项修复

- **更新包解压**：Windows 仅调用 `%SystemRoot%\System32\tar.exe`，系统缺少 tar 时直接报错，不再回退 PATH 防止被同名可执行文件劫持（解压后链接/条目校验此前已具备）。
- **模块可见性与死代码**：`fzcore` 仅 `app` 保持公开供第二二进制调用，其余子模块收窄为 `pub(crate)`；同步清理因此暴露的未使用项（`MonitorGeom.monitor_rect`、`RectExt::center`，`refresh_hook_snapshot` 限定 `cfg(test)`），`app::log` 不再对外重导出。
- **几何模块注释**：`zone_geometry/mod.rs` 更正为「Windows 本体与 macOS 后端共用」，`allow(dead_code)` 从模块级收窄到仅 macOS 使用的 `zone_at` / `zone_pixel_rect`。
- **长函数拆分**：`ui_form_window::form_proc` 的 `WM_COMMAND` / `WM_NOTIFY` 分支移入 `ui_form_events.rs`（`handle_command` / `handle_notify`）；`ui_form_layout::layout` 拆为 `layout_bars`（标签栏/滚动容器/按钮栏）与 `layout_groups`（当前页分组与控件定位）。
- **滚轮消息**：`ui_scroll` 处理 `WM_MOUSEWHEEL` 时按光标位置识别布局列表、排除应用多行编辑与显示器下拉，命中时转发给子控件自身滚动，不再总是滚动外层设置页。
- **CI 门禁**：`.github/workflows/build.yml` 的 `release` 作业依赖加入 `audit`，RustSec 审计不再与发布脱钩。
- **此前已随前序版本完成的 P3 项**：`as i32` 截断统一改 `store_io::value_to_int`、`scripts/sign-release.ps1` 版本校验与 Token 环境变量化。
- 新增 `ui_form_events.rs`，源码 156 个 `.rs` / 16,823 行全部 ≤200 行（最大 `fzcore\drag.rs` 199 行）；验证：fmt / clippy `-D warnings` / 87 passed / release 构建零 warning / `build.ps1 -NoZip -NoRestart`（v2.0.52）/ `scripts\smoke-p2.ps1` 8/8 通过。

## [2.0.51] - 2026-12-28

### 审查 P2 中危项修复

- **键盘钩子状态与热键**：新增 `src\fzcore\keyboard_state.rs`（`[AtomicU64; 4]` 位图无锁跟踪 256 个 VK，过滤长按自动重复、统一修饰键掩码），钩子安装时按 `GetAsyncKeyState` 播种已按下的修饰键；快速布局切换与小键盘数字键对齐 PowerToys 的 0–9 口径（`quick_digit`），`state.rs` 注释同步修正。
- **窗口切换与移动**：`cycle_windows` 改为按 Z 序环形遍历同分区可见窗口（过滤最小化窗口，逆向取前一个）；`move_window_to` 非最大化窗口改用 `SetWindowPos`（不激活、不改 Z 序、不复制位图），最大化窗口先同步定位再最大化，消除吸附抢焦点。
- **拖拽与分区**：拖拽落在分区外时恢复原始尺寸并清除 `snapped` 记录；`on_destroy` 仅在确属本窗口会话时清理并隐藏覆盖层；退化自定义分区不再导致整个布局消失（`zones.rs` 跳过、`parse.rs` 过滤），保持稳定分区 id。
- **布局网格解析**：仅当同编号单元格构成完整矩形时才合并，非矩形组合退化为逐格分区；百分比按实际总和归一化（不再强制下限）；拆出 `parse_grid.rs` / `parse_tests.rs` 并补测试。
- **配置文件与绑定恢复**：`layout_assignments` 严格解析（缺字段视为损坏），主文件损坏时从 `.bak` 严格解析并 `replace_verified` 恢复；双损坏时 `assign()` 拒绝覆盖，写入后逐条校验失败则回滚；拆出 `format.rs`。`store_io::value_to_int` 统一用于 `layout_apply` / `layout_parse`，消除 `as i32` 静默截断。
- **CLI 校验**：`--set` 增加类型与范围校验（bool/int 范围/`#RRGGBB`，与面板一致）；`--sethotkey` 改用 `parse_hotkey_spec` 严格校验（拒绝未知令牌、多主键、越界 VK）并支持 `--sethotkey=` 形式；未知参数不再静默拉起托盘。
- **更新与进程管理**：更新助手启动失败清理辅助目录；`new_dir` 重命名/新 exe 启动失败回滚严格检查结果并返回明确退出码，保留失败现场；`wait_pid_exit` 改用 `OpenProcess(SYNCHRONIZE)` + `WaitForSingleObject` 等待真实退出；`cleanup_temp_later` 仅清理超过 24 小时的非本人 `work-*` 目录；解压体积校验元数据读取失败直接报错；`kill_by_name` 移除，编辑器与本体的结束改用 `kill_in_dir` 按程序目录匹配；删除 `update/cli.rs` 中不可达的 `--apply-update` 重复分支。
- **托盘与消息循环**：托盘消息循环抽到 `tray_wnd::pump_messages`，`GetMessageW` 返回 -1 时退出；退出后 `DestroyWindow` 触发 `WM_DESTROY` 执行 `NIM_DELETE` + `DestroyIcon` + 回收 `Box<Tray>`；本体消息循环同样记录 `GetMessageW` 异常退出。
- **测试与文档**：新增键盘状态、环形切换、网格非矩形/归一化/退化过滤、严格解析等测试（79 → 87 passed）；`docs\settings-reference.md` 标注 11 个未实现键（面板已禁用）。
- 拆分 `fzcore\window_state.rs` 保持全部源码 ≤200 行（155 个 `.rs` / 16,785 行）；验证：fmt / clippy `-D warnings` / 87 passed / release 构建零 warning / `build.ps1 -NoZip -NoRestart`（v2.0.51）/ `scripts\smoke-p2.ps1` 8/8 通过。

## [2.0.50] - 2026-12-28

### 安全修复（审查 P0/P1）

- **更新信任链禁止环境变量绕过**：新增 `src\update\policy.rs` 统一信任策略——`insecure_test_mode()` 仅在调试构建读取 `FANCYZONES_UPDATE_ALLOW_INSECURE`，发布构建恒为 `false`；明文 HTTP 仅调试构建放行本地回环地址（严格校验四段 IPv4 / `localhost` / `[::1]`，拒绝 `127.0.0.1.evil.invalid` 与 userinfo 形式）。Windows 生产构建的 `feed::expected_digest` 禁止回退到未签名的 `asset.digest`，必须使用已验签 `SHA256SUMS.txt` 中的摘要；WinHTTP 回环地址改用 `WINHTTP_ACCESS_TYPE_NO_PROXY` 避免被系统代理拦截。
- **签名私钥权限收紧**：`scripts\sign-release.ps1` 移除 `-Token` 参数改用 `$env:GITHUB_TOKEN`，`-Version` 增加 `^\d+\.\d+\.\d+$` 校验，临时私钥文件写入后立即用 ACL 收紧为当前用户与 `SYSTEM`；本机 `.tmp\signing\` 目录与 `update-signing-key.pem` 已按同一 ACL 收紧。

### 并发与可靠性（审查 P1）

- **消除拖拽路径死锁与长持锁**：`drag::is_active()` 改为无锁 `AtomicBool`（`set_session` 统一维护）；`on_location_change` 持锁期间只更新数据，释放锁后再调用 `show_overlays_data` 绘制；`overlay::show_for` 去掉同步 `UpdateWindow`，仅 `InvalidateRect`。
- **键盘钩子无锁快照**：`state::HookSnapshot`（设置 + 布局热键）写入 `OnceLock<RwLock<Option<Arc<...>>>>`，初始化与热加载时发布；钩子回调与主消息处理只读快照，不再争抢主状态锁；`kb_proc` 增加 `lparam.0 != 0` 保护。
- **覆盖层类注册可重试**：`overlay_paint::ensure_class()` 仅在 `RegisterClassW` 成功（或类已存在）后置位，失败时下次拖动可重试而非永久静默失败。
- **父进程监控句柄泄漏**：`watch_parent` 等待结束后 `CloseHandle`。

### 性能与设置项（审查 P1）

- **渲染热路径缓存**：`monitor::all/of_window/of_point/by_handle` 经显示器几何缓存读取，`WM_DISPLAYCHANGE` 时 `monitor::invalidate_cache()`；`zones::custom_layout_kind` 缓存 `uuid → type` 映射，`state::reload_applied()` 时 `zones::invalidate_custom_cache()`。
- **`WM_DISPLAYCHANGE` 消费设置开关**：按 `display_or_work_area_change_move_windows` 决定是否 `reapply_snapped()`，并先清理显示器缓存与拖拽状态。
- **未实现开关显式禁用**：设置面板 5 个本体尚未消费的开关在标题后追加 i18n「未实现」后缀（四语言新增 `unimplemented_suffix`）并用 `EnableWindow(false)` 禁用，避免误导。

### 测试与文档

- **验签演练测试确定性**：重写 `src\update\drill_server.rs` 本地 HTTP 镜像为 RAII（`Mirror` / `TempDir` 自动清理），每连接独立线程、阻塞模式 + `TCP_NODELAY`、整包写入后 `Shutdown::Write`，修复 Windows 上非阻塞继承导致的偶发 404/连接异常（连续 20 次稳定全绿）。
- **文档同步**：`docs\architecture.md`、`README.md`、`AGENTS.md`、`docs\settings-reference.md`、`docs\SIGNING-KEY-ROTATION.md`、`.github\CONTRIBUTING.md`、PR 模板与 Issue 模板（仅布局编辑器归 PowerToys，本体/托盘/面板归本仓库）同步本轮行为与模块清单。
- **模块拆分**：`keyboard.rs` 拆出 `keyboard_match.rs`，`update\mod.rs` 拆出 `types.rs`，`overlay.rs` 的 `ensure_class` 移入 `overlay_paint.rs`；全部源码文件 ≤200 行（当前最大 `drag.rs` 198 行）。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo build --release --offline --locked` 零 warning 通过；`cargo test --offline --locked` 连续 3 次 79 passed（新增 `update::policy` 3 项）；`build.ps1 -NoZip -NoRestart` 产出 v2.0.50（`app\FancyZonesTray.exe` 492,544 字节、`app\FancyZonesCore.exe` 361,472 字节、`app\` 214.8 MB / 646 文件）；`scripts\smoke-p2.ps1` 8/8 通过。

## [2.0.49] - 2026-12-27

### 文档精简

- 删除 `PROMPT.md`，其独有的验收命令与交接流程并入 `AGENTS.md`（验收与交接一节）；`docs\roadmap.md` 仅保留未完成路线（macOS 真机验收、Linux 适配）与「明确不做」；`docs\STATE.md` 压缩历史轮次为里程碑摘要，仅保留最近进展、当前状态、基线数字与已知坑。
- 新增 `docs\SIGNING-KEY-ROTATION.md`：签名密钥生成、GitHub Secret 配置、过渡式轮换步骤与私钥泄露应急清单。
- 修正过时描述：README 更新验签已上线（`SHA256SUMS.txt.sig` + 内嵌公钥）、删除「面板没有悬浮提示」、更新二进制体积与文档索引；`docs\architecture.md` 体积口径同步；`.github\CONTRIBUTING.md` 临时路径示例统一为 `.tmp\`。

### 清理

- 清空 `dist\` 历史发版包（均可由 `build.ps1` 重建）；`cargo clean` 清理 `target\`（约 7.3 GB）；`.tmp\signing\` 删除演练临时文件，仅保留待转存的私钥 `update-signing-key.pem`。

### 代码去重与清理

- 子控件创建统一到 `platform::child_window`（`ui_widgets`、`update_progress_ui` 共用）；WinHTTP 宽字符串改用 `platform::wide`；颜色解析统一走 `fzcore::settings::parse_color`；路径归一化/比较统一到 `platform\windows_shell`（`canonical_clean` / `strip_verbatim` / `same_path`，`update\helper_args.rs` 复用）。
- 写盘统一：`applied.rs` 与 `layout_assignments::assign` 改用 `store::write_verified`，`applied_io` / `layout_assignments` 共用 `store::backup_path`。
- 删除未使用函数 `fzcore::monitor::MonitorGeom::work_contains`、`fzcore::window_info::window_class`。
- 修复 `update\drill_tests.rs` 本地 HTTP 镜像只读取一次请求导致并发测试偶发 404 的问题（循环读取到请求头结束）。
- 版本升为 `2.0.49`，作为本轮发布目标（`v2.0.48` 不单独发布）。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings` 通过；`cargo test --offline --locked` 连续 3 次 76 passed；`build.ps1 -NoZip -NoRestart` 产出 v2.0.49（`app\FancyZonesTray.exe` 492,544 字节、`app\FancyZonesCore.exe` 355,840 字节、`app\` 214.8 MB / 646 文件）；`scripts\smoke-p2.ps1` 8/8 通过。

## [2.0.48] - 2026-12-27

### 测试（验签演练固化）

- **验签链路本地演练固化为集成测试**：新增 `src\update\drill_tests.rs` 与 `src\update\drill_fixtures.rs`，在测试内启动本机 HTTP 镜像覆盖四种场景（正常验签、签名篡改、签名缺失、归档篡改），断言 `update::prepare` 的 fail-closed 行为与解压产物完整；仅在 Windows 运行并由 `src\update\tests.rs` 以 `#[cfg(windows)]` 挂载；夹具为 store 模式最小 zip 与固定 `SHA256SUMS.txt` / `.sig`（不含私钥）。
- 本次改动落实 v2.0.47 未发布周期的后续建议；版本升为 `2.0.48`，后续以 `v2.0.48` 发布（`v2.0.47` 不单独发布）。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings` 通过；`cargo test --offline --locked` 76 passed（新增 `update::tests::drill_tests::prepare_verifies_signature_before_checksum`）。

## [2.0.47] - 2026-12-27

### 安全增强（更新信任链，T-18）

- **发布侧签名**：CI `.github/workflows/build.yml` 的 `release` 作业生成 `SHA256SUMS.txt` 后，用 `secrets.UPDATE_SIGNING_KEY`（RSA-2048 PEM）与 `openssl dgst -sha256 -sign` 生成 `SHA256SUMS.txt.sig`（base64 单行）并随 Release 发布；secret 缺失即失败，拒绝发布未签名更新。本机补齐 `-standalone.zip` 后由 `scripts\sign-release.ps1` 下载全部归档重算 `SHA256SUMS.txt` 并用同一私钥重签替换两资产。
- **客户端验签**：`Cargo.toml` 启用已有 `windows` crate 的 `Win32_Security_Cryptography` feature（无新依赖）；新增 `src\update\signature.rs`（CryptoAPI `CryptAcquireContextW` / `CryptDecodeObjectEx` / `CryptImportPublicKeyInfo` / `CryptVerifySignatureW`）、`src\update\signature_key.rs`（嵌入 RSA 公钥 DER）与 `src\update\base64.rs`（base64 解码）；`UpdateInfo` 增加 `signature_asset`，`verify_and_extract` 先下载并验签 `SHA256SUMS.txt`，再用验签过的校验值核对更新包，生产构建验签失败即中止，仅 `FANCYZONES_UPDATE_ALLOW_INSECURE=1` 允许本地测试跳过。macOS / Linux 维持 SHA256 校验。
- **隔离回归探针**：新增 `scripts\smoke-p2.ps1`，在 `.tmp\config-test-p2` 下验证 `--version`、`--set` 白名单合法写入、未知键与热键对象键拒绝且配置哈希不变、`--get` 隔离路径。

### 验证

- 本地 `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（75 passed，新增 3 项：`base64` 解码、验签开关、真实 RSA 验签正例与篡改拒绝）；`build.ps1 -NoRestart` 生成 2.0.47 产物与 standalone 包；`scripts\smoke-p2.ps1` 隔离冒烟 8/8 通过。
- CI / Release 结果待配置 `UPDATE_SIGNING_KEY` secret 并打 `v2.0.47` tag 后补记。

## [2.0.46] - 2026-12-27

### 修复（CI 发布阻断）

- **Windows Runner 路径规范化断言**：`v2.0.45` 的 CI 运行 `52122427651` 中 `Check (ubuntu-latest)` 与 4 个平台 Build 均通过，但 `Check (windows-latest)` 的 `update::install_win::tests::helper_args_are_validated` 失败：Windows Runner 临时目录含符号链接/重解析点，`canonical_clean` 解析得到真实路径，与未规范化的构造路径直接比较不相等（本机 temp 无重解析点故未复现）。`helper_args::canonical_clean` 改为 `pub(super)`，测试对期望路径同样归一化再比较，并在断言失败时输出 `parsed` / `expected`；生产校验逻辑与行为不变。
- `v2.0.45` tag 的 CI 失败、未创建 Release；本次修复并升版至 `2.0.46` 后重新打 tag 发布。

### 验证

- 本地 `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（72 passed）；CI 运行 `52123067003`：`Check (windows-latest)` / `Check (ubuntu-latest)` / 4 个平台 Build / `Release` 全成功，创建 Release id `499642544`；本机上传 `FancyZonesTray-v2.0.46-windows-x64-standalone.zip`（87,616,621 字节，SHA256 `b85d2910cb34dfa1501cc7dcd1cd27a5324cf6cc8400dca98d5426b3dfa4d909`）并追加进 `SHA256SUMS.txt`（542 字节）；`build.ps1 -NoRestart` 冒烟：`FancyZonesCore 2.0.46`、`--set` 白名单拒绝未知键与热键键。`v2.0.45` tag 的 CI 失败、无 Release，已由本版替代。

## [2.0.45] - 2026-12-27

### 安全加固（P2 批次，T-25）

- **`--set` 配置键白名单**：新增 `src\settings_keys.rs`（43 个 FancyZones 设置键全集），`src\cli.rs` 的 `--set` 只允许写入白名单内非热键键；未知键输出「忽略未知设置项」、热键对象键（`fancyzones_editor_hotkey` / `nextTab_hotkey` / `prevTab_hotkey` / `monitorRotation_hotkey`）提示改用 `--sethotkey`，均不落盘（`settings_keys` 3 个单测）。
- **托盘图标掩码清零**：`src\icon.rs` 的单色掩码位图改为传入全零缓冲区（`CreateBitmap` 原传 `None` 使用未初始化内存）。
- **Unix curl 协议限制**：`src\update\http_unix.rs` 为 `curl` 增加 `--proto` / `--proto-redir` 参数，协议范围与 HTTPS 约束一致（发布构建仅 `https`，显式允许 HTTP 时 `http,https`），防止借 URL 或重定向切到 `file://` 等协议；`http::curl_protocol_args` 参数表由单测覆盖。
- **更新包校验/解压 TOCTOU 加固**：`src\update\mod.rs` 将校验与解压合并为 `verify_and_extract`，期间持有归档只读句柄（Windows `FILE_SHARE_READ` 阻止改写/替换）；解压后 `archive::verify_unchanged` 复核 SHA256 才接受；`workdir::ensure_workdir` 在 Unix 下把工作目录设为 0700；`validate_payload` 移至 `src\update\archive.rs`。
- **更新助手参数绑定与非全局强杀**：`parse_helper_args` 拆至 `src\update\helper_args.rs`，路径 canonicalize 归一化并去掉 `\\?\` 前缀；`new_dir` 名必须为 `.FancyZonesTray-new-{old_pid}`、`workdir` 必须是临时根 `FancyZonesTrayUpdate` 的直接 `work-{old_pid}-*` 子目录；助手结束进程改用 `platform::windows_shell::kill_in_dir`（按可执行文件所在目录匹配），不再全局强杀所有同名进程。
- **处理 `WM_DISPLAYCHANGE`**：`src\fzcore\app_runtime.rs` 收到显示配置变更时记录日志、清理拖拽覆盖层（`drag::reset`）并按新显示器几何重排已吸附窗口（`reapply_snapped`）。

### 验证

- 本地 Windows：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（72 passed，新增 `settings_keys` 3、`http::tests::curl_protocol_args_follow_https_policy` 1、`verify_unchanged_detects_modified_archive` 1、`install_win_tests::helper_args_bind_names_to_old_pid` 1）；`src\` 141 个 `.rs` / 15,367 行，无文件超 200 行；Linux 侧由 CI 复核（含 curl 协议参数与 Unix 0700 分支编译）。

## [2.0.44] - 2026-12-27

### 验证（T-13 / T-1 隔离配置桌面交互自动化探针，纯验证与文档）

- **拖拽吸附与覆盖层**：`.tmp` 隔离配置副本下启动 `FancyZonesCore.exe`，用独立测试窗口 + 合成拖拽验证：拖拽中 `FancyZones_ZonesOverlay` 覆盖层可见、窗口 `WS_EX_LAYERED` 透明生效；松手后窗口吸附到光标所在分区矩形（1185×1408–2070×2112，与 `--dump-zones` 一致），透明样式还原、覆盖层隐藏。
- **键盘吸附与热键**：`Win+Right` 将前台测试窗口吸附到右侧相邻分区（2070×1408–2955×2112）；两个窗口吸附到同一分区后 `Win+PageDown` 成功切换前台窗口；`restoreSize` 路径验证——按住 Shift 拖入分区吸附保存原尺寸，再不带 Shift 拖出后恢复原尺寸（502×352）。
- **布局切换热加载**：运行中执行 `--apply-layout U2720Q-2 3`（主显示器 12→16 分区）再套回「主显示器」（16→12 分区），本体 PID 不变热加载后拖拽仍能吸附到新布局目标分区；`--restore-applied` 成功恢复备份配置。
- **验证基线**：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（66 passed）。探针仅在 `.tmp\accept\` 隔离配置副本操作合成输入与测试窗口，未触碰真实 `settings.json`；探针脚本已清理。
- **仍待人工确认**：覆盖层高亮随光标切换的目视观感、换分辨率/显示接口后再套一次布局。

### 发布

- `v2.0.44` 已发布 GitHub Release（id `499309568`）：CI 产出 Windows x64/arm64 zip、Linux x64/arm64 tar.gz 与 `SHA256SUMS.txt`（Linux Clippy 门禁通过）；本机上传完整独立版 `FancyZonesTray-v2.0.44-windows-x64-standalone.zip`（87,615,092 字节，SHA256 `47621e06e8a5c834c60fc3ff8b401101ac0a859b9e36505bac6cd7dac9565a15`）并追加进 `SHA256SUMS.txt`。
- `v2.0.42` tag 对应提交的 CI 因 Linux Clippy 未通过未产生 Release；误指 `2.0.44` 提交的 `v2.0.43` 标签已删除。v2.0.37–v2.0.43 的全部变更随本次 `v2.0.44` 发布交付。

## [2.0.43] - 2026-12-26

### 修复（发布阻断：Linux CI Clippy 失败导致 Release 跳过）

- **非 Windows 平台未使用导入**：`src\update\mod.rs` 将 `pub use workdir::{cleanup_temp_later, new_workdir};` 拆为 `pub use workdir::new_workdir;` 与 `#[cfg(windows)] pub use workdir::cleanup_temp_later;`。`cleanup_temp_later` 仅 Windows 托盘启动（`src\tray.rs`）调用，Linux CI 执行 `cargo clippy --locked --all-targets -- -D warnings` 时因该再导出未使用报 `error: unused import: cleanup_temp_later`，导致 tag `v2.0.42` 触发的 `Check (ubuntu-latest)` 失败、`Release` 作业被跳过（其余 Version / Windows Check / Audit / 4 个 Build 作业均成功）。`src\update\workdir.rs` 保留函数与非 Windows 的 `allow(dead_code)`，外部行为不变。
- **版本**：v2.0.42 tag 已推送但 CI 失败未产生 Release，本次以修复合入并升版至 2.0.43 重新打 tag 发布。

### 验证

- 本地 Windows：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（66 passed）；本机未安装 Linux target，Linux Clippy 由 CI 复核。

## [2.0.42] - 2026-12-26

### 新增（T-23：面板悬浮提示）

- **开关悬浮说明**：新增 `src\ui_tooltip.rs`，用原生 `tooltips_class32`（`TTS_ALWAYSTIP | TTS_NOPREFIX`、`TTF_IDISHWND | TTF_SUBCLASS`）为 25 个开关逐一挂上 `tooltips_class32` 悬浮提示（原 C# 版有、Rust 版缺失的 roadmap 待做 7）。`TOOLINFO.hwnd` 使用控件父窗口（`FZScroll`），长说明经 `TTM_SETMAXTIPWIDTH` 按 DPI 折行；提示窗口随设置窗体创建、`WM_DESTROY` 销毁。
- **四语言词条**：新增 25 条 `tip_*` 词条（简中 / 繁中 / 英文 / 日文），词条表加 `#[rustfmt::skip]` 保持一行一词条；单测校验 25 个开关均映射到词条且四语言非空。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（66 passed，新增 `ui_tooltip::tests::every_toggle_has_a_translated_tip`）。
- `.tmp` 隔离配置 UI 探针（空配置目录 + 中文界面）：设置窗体与 `tooltips_class32` 窗口创建成功，`TTM_GETTOOLCOUNT` = 25；鼠标移到首个可见开关上后提示框可见，尺寸 382×39（已折行）。
- 打包冒烟：`build.ps1 -NoRestart` 重打包 `app\`（214.8 MB / 646 文件，`FancyZonesTray.exe` 482,816 字节、`FancyZonesCore.exe` 355,840 字节）并产出 `dist\FancyZonesTray-v2.0.42-windows-x64-standalone.zip`（87,615,049 字节）；`scripts\package.ps1 -Target x86_64-pc-windows-msvc` 产出 `dist\FancyZonesTray-v2.0.42-windows-x64.zip`（419,848 字节，4 条目无编辑器）；隔离配置下 `FancyZonesCore.exe --version` 输出 `FancyZonesCore 2.0.42`、`FancyZonesTray.exe --get` 正常读副本配置。

## [2.0.41] - 2026-12-26

### 修复（P1 可靠性批次，T-22）

- **热加载与写盘竞态**：热加载指纹由 `(mtime, len)` 改为内容指纹（长度 + FNV-1a 哈希，`src\fzcore\watch.rs`），可识别同长度改写与覆盖过半截内容；解析失败时 `reload_settings` / `reload_applied` 跳过本轮保留旧状态（新增 `Settings::try_load`、`json_util::read_array_checked`、`applied::try_load_entries`），避免半截文件被当成空配置覆盖运行状态；`settings.json` / `applied-layouts.json` 覆盖写与从 `.bak` 恢复统一走 `store::replace_verified`（临时文件回读校验 + 覆盖后回读校验），恢复不再破坏备份、不再残留临时文件。
- **窗口销毁清理全局表**：`drag::on_destroy` 无条件清理 `state.snapped`、`RESTORE_SIZES`、`TRANSPARENCY`（新增 `window_move::forget_window`），避免系统复用 HWND 时残留记录污染新窗口与表无限增长。
- **滑块子类化写错槽位**：`src\ui_open.rs` 改为把旧窗口过程写入 `GWLP_USERDATA`、把 `track_proc` 写入 `GWLP_WNDPROC`（原先把回调地址写进 `GWLP_USERDATA`，未真正子类化）；滚轮现在转发给滚动容器，不再误改不透明度。
- **热键冲突保存丢改动**：`ui_form_save::save` 改为先热键冲突预检、通过后才写内存 `Store`，并返回是否落盘成功；`WM_CLOSE` 在保存失败（冲突/写盘失败）时保留窗口，不再无条件销毁丢失未保存内容。
- **标签切换滚动钳制**：`layout` 按当前页内容高度钳制 `scroll_y` 并回写 `tab_scroll`（`clamp_scroll`）；`WM_DPICHANGED` 同步按 DPI 比例换算滚动位置（`rescale_scroll` / `scale_scroll`）；布局计算拆出 `src\ui_form_layout_paint.rs`，`src\ui_form_layout.rs` 212 → 163 行，全仓库源码文件均回到 200 行以内。
- **`WM_VSCROLL` 截获子控件滚动条**：`scroll_proc` 仅在 `lparam == 0`（容器自身滚动条）时滚动页面，子控件（列表/多行编辑）的滚动条消息交回 `DefWindowProcW`。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（65 passed，新增 10 个测试：`json_util` 3、`fzcore::watch` 2、`fzcore::settings` 1、`store` 1、`fzcore::window_move` 1、`ui_tabs` 2）。
- `.tmp` 隔离配置 UI 探针（`FANCYZONES_CONFIG_DIR` 指向空目录，不触碰真实配置）：滑块滚轮转发使容器 `nPos 0 → 60` 且滑块位置保持 50 不变；`WM_VSCROLL` 带列表句柄 `lparam` 不滚动（0 → 0）、带 `lparam=0` 正常滚动（0 → 28）；滚动到页底（125）后切到最后一页，`nMax=384`、`page=385`、`nPos=0` 已钳制。

## [2.0.40] - 2026-12-26

### 修复（全面审查 P0 三项）

- **窗口过程模态重入 UB**：新增线程局部 `ModalGuard`（`src\reentry.rs`），所有 `MessageBoxW` / `ChooseColorW` / `TrackPopupMenu` 模态调用进入前标记，UI 与托盘窗口过程在构造 `&mut Form` / `&mut Tray` 之前检查 `modal_active()`，重入消息交 `DefWindowProcW`；正常 `SendMessageW` 子控件通知转发不受影响。
- **低层键盘钩子同步重 I/O 导致被系统静默摘钩**：`WH_KEYBOARD_LL` 回调（`src\fzcore\keyboard.rs`）只做纯内存热键判定并 `PostMessageW` 到本体隐藏窗口（`WM_APP_KB_KEY`，携带按键瞬间修饰键位掩码），配置读盘、布局应用与窗口操作移至主消息循环异步执行；保持原有吞键语义。
- **CI Windows 归档与自更新包安全性**：`scripts\package.ps1` 补打包 `FancyZonesCore.exe`，CI 归档改名为不带 `-standalone` 的 `FancyZonesTray-v<版本>-windows-<arch>.zip`，避免默认更新源选中不含编辑器运行时的包并整体替换掉本机 `app\`；`update::validate_payload` 同步要求 Windows 完整独立版包含 `PowerToys.FancyZonesEditor.exe`。
- **窗口类注册拆分**：新增 `src\ui_classes.rs`，`src\ui_form_window.rs` 由 208 行降至 185 行回到 200 行约束内（`src\ui_form_layout.rs` 212 行仍超限，下轮拆分）。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全通过（55 passed，新增 6 个测试：重入守卫 1、键盘钩子分类 4、更新包 payload 校验 1）。
- `cargo build --release --offline --locked` 成功；`scripts\package.ps1` 实跑确认 CI 归档包含 `FancyZonesTray.exe` 与 `FancyZonesCore.exe` 且文件名不带 `-standalone`。

## [2.0.39] - 2026-12-26

### 新增（T-20：设置窗口多标签页）

- **标签页结构**：设置面板从单页长列表改为 4 个标签页，使用原生 `SysTabControl32`（`src\ui_tabs.rs`）作为标签栏。9 个分组框按设置类别归属：常规（拖动与吸附 / 窗口行为）、布局（布局切换 / 布局）、外观（外观 / 布局名标签）、高级（编辑器热键 / 排除的应用 / 其它）。
- **切换行为**：切换时只显示当前页的分组框及其控件，其余分组框与控件 `SW_HIDE`；滚动范围（`nMax`）按当前页内容高度重算，不再按全部 9 组累加；每页独立记忆自己的滚动位置，切走再切回不丢。
- **自适应**：窗口默认尺寸 600×560、最小尺寸 480×320，均按 DPI 缩放；较矮分辨率由滚动兜底。`WM_GETMINMAXINFO` 最小尺寸由 520×520 放宽，避免低分辨率下无法缩放。
- **控件与词条**：既有控件 ID、设置项读写语义全部不变；新增四语言词条 `tab_general` / `tab_layouts` / `tab_appearance` / `tab_advanced` / `group_hotkey`（简中 / 繁中 / 英文 / 日文）。

### 修复（T-21：`.gitignore` 误忽略源码目录）

- **严重缺陷**：`.gitignore` 的 `bin/` 模式（无前导斜杠）在 Git 中匹配任意层级的同名目录，连带把源码目录 `src\bin\` 整个忽略，导致 `src\bin\fancyzones_core.rs` **从未进入任何提交**（`origin/main` 同样缺失）。后果是全新克隆后 `cargo build` 直接失败：`error: can't find bin 'fancyzones-core' at path src/bin/fancyzones_core.rs`。CI 若检出的是完整仓库同样会失败。
- **修复**：`bin/` 改为 `/bin/`、`obj/` 改为 `/obj/`（仅匹配仓库根目录），并补充注释说明原因；`src\bin\fancyzones_core.rs` 补入版本控制。已用 `git check-ignore -v` 与 `git status --ignored` 全量复核，确认仓库内仅此一处误忽略。
- **附带修正**：`.gitignore` 中 `obj/` 同样存在跨层级误匹配风险（当前仓库无 `obj` 目录，未造成实际影响），一并限定为根目录。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全部通过（单一库测试目标 49 passed）。
- `.tmp` 隔离配置端到端（`FANCYZONES_CONFIG_DIR` 指向配置副本，不触碰真实配置）：
  - 页签控件创建成功，`TCM_GETITEMCOUNT` 返回 4，窗口类为 `FancyZonesSettingsWnd`；
  - 键盘导航逐页切换后，各页可见分组集合与 `PAGES` 映射**完全一致（4/4 通过）**；
  - 各页滚动范围按页重算：`nMax` 分别为 562 / 506 / 532 / 384（视口 437）；
  - 每页滚动位置独立记忆：页 0 滚动至 `nPos=112` → 切到页 1（`nPos=0`）→ 切回页 0 仍为 112；页 1 独立滚动至 56，切至页 3 再切回仍为 56，且未污染页 0；
  - 四页截图渲染正常（分组框、复选框、编辑框、列表、底部按钮栏均正常）。
- 全新 worktree 检出后 `cargo build --offline --locked` 成功，确认 T-21 修复后仓库可从零构建。

## [2.0.38] - 2026-12-26

### 重构（审查建议 T-19：源码模块拆分与双二进制共享模块收敛）

- **共享库收敛**：`Cargo.toml` 新增 `[lib] name = "fancyzones_tray" path = "src\lib.rs"`，全部模块（`fzcore` 公开、其余私有）只在库目标声明一次；两个二进制改为薄入口——`src\main.rs` 仅调用 `fancyzones_tray::run_tray()`，`src\bin\fancyzones_core.rs` 仅调用 `fancyzones_tray::fzcore::app::run(&args)`；原 `main.rs` 的 CLI 分流、`--apply-update` 提前分流、单实例互斥量与 `Comctl32` 初始化迁入 `src\entry.rs`。删除 `fancyzones-core` 通过 `#[path]` 重复声明 15 个共享模块的旧做法。
- **设置面板拆分**（`src\ui.rs` 1927 行 → 16 个文件，主文件 174 行）：表单构建（`ui_form_build` / `appearance` / `hotkey_field` / `panes`）、行控件助手（`ui_form_rows` / `ui_widgets`）、布局与取色/保存/套用（`ui_form_layout` / `ui_form_color` / `ui_form_save` / `ui_form_apply`）、热键与色块子类（`ui_hotkey` / `ui_swatch`）、滚动容器与窗口过程（`ui_scroll` / `ui_form_window`）、窗口打开与通知分发（`ui_open`）。控件 ID、分组顺序与四语言词条保持不变。
- **托盘拆分**（`src\tray.rs` 465 行 → 195 行）：菜单与命令分发（`tray_menu.rs`）、本体与编辑器进程操作及开机自启（`tray_actions.rs`）、窗口过程（`tray_wnd.rs`）。
- **本体与平台拆分**：`fzcore\window.rs` 拆为 `window_info.rs`（窗口判定与光标/修饰键）+ `window_move.rs`（矩形修正/移动吸附/尺寸记录/拖拽透明）；`fzcore\drag.rs` 的覆盖层与吸附会话移入 `drag_snap.rs`；`fzcore\app.rs` 的窗口过程与消息循环移入 `app_runtime.rs`；`fzcore\overlay.rs` 的绘制过程移入 `overlay_paint.rs`；`platform\windows.rs` 的进程/快捷方式/路径操作移入 `windows_shell.rs`。
- **更新与存储拆分**：`update_ui.rs` 的套用线程与结果分发移入 `update_apply.rs`、`update_progress.rs` 的窗口绘制刷新移入 `update_progress_ui.rs`；其余超 200 行文件（`store.rs` / `store_io.rs` / `store_read.rs`、`applied.rs` / `applied_entry.rs`、`cli.rs`、`fzcore\settings.rs` / `settings_load.rs`、`fzcore\zones.rs` / `zones_hit.rs`、`update\mod.rs` / `archive.rs` / `workdir.rs` / `http_win_io.rs` / `http_win_net.rs`、`update_ui.rs` 等）按读写、纯函数与测试外置拆分。
- **测试外置**：`cli_tests.rs`、`store_tests.rs`、`fzcore\settings_tests.rs`、`fzcore\zones_tests.rs`、`update\tests.rs`、`update\feed_tests.rs`、`update\http_win_tests.rs`、`update\install_win_tests.rs`；测试逻辑与断言未改。
- 拆分后 `src\` 共 130 个 `.rs` 文件 / 13,857 行，**无文件超过 200 行**（最大 `update\install_win.rs` 200 行）。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全部通过（单一库测试目标 49 passed；此前 69 passed 含两个二进制重复编译共享模块测试的重复计数，用例集合未减少）。
- `cargo build --release --offline --locked` 成功：`fancyzones-tray.exe` 464,896 字节、`fancyzones-core.exe` 340,480 字节（较 v2.0.37 各自 +512 / +0 字节）；未重跑 `build.ps1`，`app\` 与 `dist\` 未更新。

## [2.0.37] - 2026-12-26

### 修复 / 安全与可靠性（审查建议 T-15、T-16、T-17）

- **配置写入与损坏恢复**（T-15）：`Store::load` 主文件损坏时自动从 `.bak` 恢复并写回；主文件与备份均不可用时记录 `load_error`，`Store::save` 拒绝覆盖（避免静默清空配置）。保存与 `applied-layouts.json` 写入均做 `.bak` 备份、临时文件回读校验、覆盖失败/回读失败自动还原；CLI 读取异常时输出提示。
- **整数收窄防截断**（T-15）：`store::get_int`、`json_util::number`、热键 `code` 解析改用 `i32::try_from`/范围判断，超出范围或非法浮点回退默认值。
- **更新包与下载加固**（T-15）：校验下载文件大小与 Release 声明一致；WinHTTP/curl 下载限制 1.5 GB、正文响应限制 16 MB；`tar -tvf` 拒绝符号链接/硬链接/设备等非文件目录条目，解压后遍历再次校验并限制条目数（20,000）与总字节数（1.5 GB）；解压/校验失败清理已解压目录；更新工作目录加入时间戳且启动清理跳过当前进程目录；`--apply-update` 助手校验参数（PID、绝对路径、目录结构、新目录同级、工作目录位于更新临时根下）。
- **更新源 HTTPS 约束**（T-17 部分）：发布构建仅允许 `https://` 更新地址，本地 `http://` 端到端测试需显式设置 `FANCYZONES_UPDATE_ALLOW_INSECURE=1`。
- **发布资产版本化**（T-17）：Windows 完整独立版资产改名为 `FancyZonesTray-v<版本>-windows-<arch>-standalone.zip`（`build.ps1` 同步按 `Cargo.toml` 版本命名），不再按旧的无版本号 `fancyzones-standalone.zip` 选择，避免误选陈旧的 Release 手工上传资产。
- **错误处理与日志**（T-16）：`update_ui` 互斥量获取在中毒时取回内部数据（替换 `.lock().unwrap()`）；`FancyZonesCore.log` 超过 1 MiB 轮转为 `.old`，并安装 panic 钩子记录 panic 现场。
- **依赖与 CI 治理**（T-17）：`Cargo.toml` 声明 `rust-version = "1.88"`；新增 `.github/dependabot.yml`（cargo + github-actions 周更）；`.github/workflows/build.yml` 所有第三方 Actions 固定到 commit SHA，并新增 RustSec 依赖审计作业（`audit`，非阻塞发布）。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked` 全部通过：本体 27 passed + 托盘 42 passed（合计 69，新增 12 个测试覆盖 store 备份恢复/拒绝覆盖/写校验/整数越界、解压列表与符号链接、HTTP(S) 约束、更新助手参数校验等）。
- 未完成遗留：更新包签名校验（需发布签名密钥与密钥管理决策，T-18 受阻）；超 200 行源码拆分与双二进制共享模块收敛（T-19 待做）。

## [2.0.36] - 2026-12-26

### 变更

- 审查后同步文档与版本事实（纯文档）：移除 README 过时的「命令行热键无冲突提示」限制（v2.0.34 起 Windows `--sethotkey` 保存前已试注册预检，改为注明非 Windows 无预检）；修正 README 许可段（`app\` 内本体已是本仓库 Rust 构建，只有布局编辑器与第三方库来自 PowerToys）；对齐体积口径（`FancyZonesTray.exe` 452,096 字节、`FancyZonesCore.exe` 335,872 字节、`app\` 646 文件 / 214.7 MB、`dist\fancyzones-standalone.zip` 90,429,795 字节）；`app.manifest` 组件版本同步为 `2.0.36.0`；`docs\STATE.md` 补第 26 轮记录并更新当前状态（`origin/main` = `78bec96`，`src\` 87 个 `.rs`）；版本 2.0.35 → 2.0.36（`Cargo.toml` / `Cargo.lock`）。

## [2.0.35] - 2026-12-26

### 变更

- 纯文档：`docs\STATE.md` 补记 v2.0.34 改动已本地提交为 `1ebdc75`（未推送、未发布）；版本号 2.0.34 → 2.0.35（`Cargo.toml` / `Cargo.lock`）。

## [2.0.34] - 2026-12-26

### 修复

- **命令行 `--sethotkey` 接入热键冲突预检（T-14，T-2 遗留）**：`src\cli.rs` 在写入 `settings.json` 前调用 `hotkey_probe::check_change` 试注册（与当前配置相同放行）；组合键被系统或其他程序占用时输出 `hotkey_conflict` 冲突提示并直接返回，不再保存配置。仅 Windows 生效（`#[cfg(windows)]`）。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`：本体二进制 23 passed + 托盘二进制 34 passed（合计 57，新增 2 个 `--sethotkey` 预检测试）。
- `.tmp` 配置副本端到端：外部进程 `RegisterHotKey` 占用 `Win+Ctrl+Alt+Shift+F9` 时 `--sethotkey win+ctrl+alt+shift+F9` 输出冲突提示（`编辑器的热键 ... 已被系统或其他程序占用，设置未保存`），`settings.json` SHA-256 与操作前一致；`--sethotkey win+shift+192`（与当前配置相同）正常保存；`--sethotkey win+ctrl+alt+F10`（空闲组合）保存成功（写入 `code=121`）。
- `cargo build --release --offline --locked` 成功；`app\FancyZonesTray.exe` 452,096 字节、`app\FancyZonesCore.exe` 335,872 字节，`app\` 646 个文件 / 214.7 MB（本次因工具沙箱禁止从 Bash 调用 PowerShell，未直接运行 `build.ps1`，按脚本同样步骤复制产物并重建 `dist\fancyzones-standalone.zip`，90,429,795 字节，646 条目）。

### 变更

- 版本号 2.0.33 → 2.0.34（`Cargo.toml` / `Cargo.lock`）。

## [2.0.33] - 2026-12-26

### 新增

- **T-13 FancyZones 本体（主程序）Rust 完全重构并纳入发行包**：
  - 新增第二二进制 `fancyzones-core`（`src\bin\fancyzones_core.rs` + `src\fzcore\` 18 个 `.rs` 文件，产物 `FancyZonesCore.exe`）：单实例互斥量 `Local\FancyZonesCore_InstanceMutex`、可选 `--parent-pid` 父进程监控、隐藏消息窗口与消息循环；诊断命令行 `--version` / `--dump-zones` / `--zone-at x,y`。
  - `fzcore` 模块：`settings`（设置模型、默认值、颜色解析、排除应用）、`monitor`（显示器身份 / 工作区 / DPI）、`applied` + `zones`（`applied-layouts.json` 设备匹配、`priority-grid` 1–11 预定义形状、custom grid/canvas 与内置布局归一化、spacing 间距、命中算法）、`watch`（400ms 轮询 5 个配置文件热加载）、`overlay`（每屏置顶、点击穿透、不抢焦点的 GDI 覆盖层，绘制分区/高亮/编号）、`drag` + `window` + `state`（WinEvent 拖拽监听、可处理窗口判定、DWM 边框修正、`SetWindowPlacement` 吸附、拖拽透明与恢复尺寸）、`keyboard` + `commands`（`WH_KEYBOARD_LL`：编辑器热键、布局热键、窗口切换、`Win+方向键` 吸附与跨屏）、`editor`（写 `editor-parameters.json`，按程序目录拉起/切换 `PowerToys.FancyZonesEditor.exe`）。
  - 发行包集成：`src\tray.rs` 改为拉起/结束/检测 `FancyZonesCore.exe`；`src\update\install_win.rs` 与 `src\update\mod.rs` 校验 `FancyZonesCore.exe`；`src\i18n\` 四语言文案同步；`build.ps1` 构建并复制 `FancyZonesCore.exe`、移除旧 `PowerToys.FancyZones.exe`、构建前结束 `app\` 内本体、`-RuntimeSource` 只补编辑器运行时。
  - 文档与许可：README / `docs\architecture.md` / `docs\roadmap.md` / AGENTS / PROMPT / THIRD-PARTY-NOTICES / `.github\*` 同步为「Rust 外壳 + Rust 本体 + 仅编辑器来自 PowerToys」。

### 验证

- `cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`：本体二进制 23 passed + 托盘二进制 32 passed（合计 55）。
- `.tmp` 配置副本隔离验证：`--version` 输出 `FancyZonesCore 2.0.33`；`--dump-zones` 列出 3 显示器与真实布局分区；`--zone-at 100,100` 命中 HPN374C 分区 1；`priority-grid` 4 区 `spacing=16` 输出符合外缘 16 / 相邻 16 间距。
- 运行中单实例互斥（第二实例约 0.3s 退出、退出码 0）、日志写入 `Logs\FancyZonesCore.log`、修改配置后记录「配置已重载」、托盘（隔离配置）拉起 `FancyZonesCore.exe`、模拟 `Win+Shift+反引号` 热键拉起 `PowerToys.FancyZonesEditor.exe` 并写出 `editor-parameters.json`（三显示器设备身份/序列号/工作区/选中屏）；测试后进程已清理，真实 `settings.json` SHA-256 仍为 `47c48bf7…`。
- `build.ps1 -NoRestart`：`app\` 214.7 MB / 646 个文件，含 `FancyZonesCore.exe`（335,872 字节）且无 `PowerToys.FancyZones.exe`；`dist\fancyzones-standalone.zip` 87,593,453 字节（83.5 MB，sha256 `6495bf4e69ed…`），646 个条目含 `FancyZonesCore.exe` / 编辑器 / LICENSE / THIRD-PARTY-NOTICES.md，无旧 C++ 本体。
- 未自动化验收（需真实桌面人工确认）：拖拽时覆盖层显示/高亮切换/吸附、`Win+方向键` 键盘吸附与切换窗口热键、`showZonesOnAllMonitors`、拖拽透明与 `restoreSize`。

### 变更

- 版本号 2.0.32 → 2.0.33（`Cargo.toml` / `Cargo.lock`）。

## [2.0.32] - 2026-12-26

### 变更

- 整理清洁 `docs\TASKS.md`（纯文档）：已完成区由逐条长日志压缩为按时间倒序的摘要（保留 T-0/T-2～T-9/T-12 编号供 `docs\roadmap.md` 引用），受阻区 T-10/T-1/T-11 精简为「阻塞原因 / 现状 / 验收」，移除过时重复的 CI 逐次记录与 `%TEMP%` 旧口径；同步版本号 2.0.31 → 2.0.32。

## [2.0.31] - 2026-12-26

### 变更

- 清洁 `docs\STATE.md`（纯文档）：把第 1～21 轮逐条进度日志压缩为里程碑摘要，按主题整合「已知坑」（构建/CLI/面板与多语言/应用内更新/平台与工具环境），并校正过时事实（`origin/main` = `c7980a4` / v2.0.30、最新 Release `v2.0.28`、`src\` 67 个 `.rs` 模块、自动更新功能说明与基线数字）；同步版本号 2.0.30 → 2.0.31。

## [2.0.30] - 2026-12-26

### 变更

- 同步当前体积口径（纯文档）：托盘 `FancyZonesTray.exe` 451,584 字节（约 441 KB，含自动更新功能）、`app\` 运行目录 215.5 MB / 646 文件、`dist\fancyzones-standalone.zip` 87,918,421 字节；更新 README、`docs\architecture.md`、`docs\roadmap.md`、`docs\STATE.md` 基线与现状描述（历史变更记录保留原值）。

## [2.0.29] - 2026-12-26

### 变更

- 记录 tag `v2.0.28` 发布结果（run `51911221166`）：`Version`、`Check (windows-latest)`、`Check (ubuntu-latest)`、4 个 Windows/Linux 构建与 `Release` 全部成功，GitHub Release `v2.0.28`（id `498129013`）已生成，含 `FancyZonesTray-v2.0.28-windows-x64.zip`（233,618 字节）、`...-windows-arm64.zip`（221,675）、`...-linux-x64.tar.gz`（238,765）、`...-linux-arm64.tar.gz`（224,521）、`SHA256SUMS.txt`（518 字节）与手动上传的 `fancyzones-standalone.zip`（87,918,421 字节，sha256 `c85985b1…`，含自包含编辑器、v2.0.28 自动更新功能）；`SHA256SUMS.txt` 已追加完整独立包校验行。macOS 作业仍因 hosted runner 容量排队（非阻塞，不影响发布）。纯文档改动，无代码变更。

## [2.0.28] - 2026-12-26

### 修复

- **非 Windows 平台更新测试失败**：`src\update\feed.rs` 的 `parses_release_and_selects_asset` 硬编码断言选中 Windows 资产 `fancyzones-standalone.zip`，在 Linux 上会按平台选择 `FancyZonesTray-v<版本>-linux-<arch>.tar.gz` 导致测试失败（tag `v2.0.27` 的 CI 中 `Version`、Windows Check、4 个 Windows/Linux 构建成功，但 `Check (ubuntu-latest)` 因该测试失败导致 `Release` skipped、未产出 v2.0.27 Release）。测试改为提供各平台资产并按 `expected_asset_name()` 断言当前平台选择结果；本机 `fmt` / `clippy -D warnings` / `test`（32 passed）通过，改以 tag `v2.0.28` 重新发布。

## [2.0.27] - 2026-12-26

### 修复

- 更新功能加固与验证（`93ef0c2` / tag `v2.0.26` 之后的补充）：WinHTTP 显式启用重定向跟随（`WINHTTP_OPTION_REDIRECT_POLICY_DEFAULT`，GitHub Release 资产 302 到对象存储可直接下载），宽字符串统一以 NUL 结尾；SHA256 校验改为强制（`SHA256SUMS.txt` 与资产 `digest` 均缺失时中止更新）；`.tmp` 本地 HTTP 模拟源端到端验证 `--check-update` / `--update` 的重定向下载、校验、解压、错误校验值、缺失校验值与恶意路径包拒绝。README / `docs\architecture.md` / `docs\roadmap.md` / `docs\TASKS.md` / `docs\STATE.md` 同步更新入口、流程与限制。
- **修复 Linux/非 Windows 编译告警**：`src\update\mod.rs` 的 `cleanup_temp_later` 仅 Windows 托盘启动时调用，加 `#[cfg_attr(not(windows), allow(dead_code))]`，避免 `Check (ubuntu-latest)` 在 `clippy -D warnings` 下失败（tag `v2.0.26` 的 CI 即因该 dead_code 告警失败、Windows/Linux 构建成功但 `Release` 被跳过，故改以 tag `v2.0.27` 发布）。

## [2.0.26] - 2026-12-26

### 新增

- **应用内检查更新与在线安装**（代码提交 `93ef0c2`，本小节补记并同步版本号/文档）：新增 `src\update\`（版本号解析比较、GitHub Release 发布信息与资产选择、SHA256 校验、下载与解压编排、`--apply-update` 更新助手）与 Windows 更新进度界面 `src\update_progress.rs`、`src\update_ui.rs`；网络层 Windows 走 WinHTTP、macOS/Linux 走 curl；Windows 更新包固定为完整独立版 `fancyzones-standalone.zip`；托盘菜单新增「检查更新」与定时检查、自动更新气泡，四语言词条同步补齐；本机 `cargo fmt --check`、`clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（32 passed）通过。
- 本版本同时包含 v2.0.25 的 CI 放宽 macOS 阻塞改动，并以 tag `v2.0.26` 触发发布流程。

## [2.0.25] - 2026-12-26

### 变更

- **CI 放宽 macOS 阻塞**（`.github\workflows\build.yml`）：将 macOS 从 `check` / `build` 矩阵拆出为独立的 `check-macos` 与 `build-macos` 作业并设 `continue-on-error: true`（非阻塞）；`release` 仅依赖 `version` / `check` / `build`（Windows/Linux），因此即使 macOS hosted runner 容量不足导致 macOS 作业排队被取消，tag 仍会正常生成 `SHA256SUMS.txt` 并发布 Windows/Linux 归档 Release。macOS 作业在 runner 可用时照常运行并上传 macOS 归档。
- 重新打 tag 触发发布流程（`tag v2.0.22` 因 macOS 作业被取消导致 `release` skipped、未产出 Release；最终随 v2.0.26 打 tag `v2.0.26` 发布）；Windows 完整独立包 `dist\fancyzones-standalone.zip` 另行上传到该 Release。

## [2.0.24] - 2026-12-26

### 变更

- tag `v2.0.22` 工作流 run `51904112490` 重跑失败/取消作业（attempt 2，用户确认）：3 个 macOS 作业（`Check (macos-latest)`、`Build (x86_64-apple-darwin)`、`Build (aarch64-apple-darwin)`）自 06:18Z 排队 15 分钟后于 06:33Z 再次被 `cancelled`（hosted runner 容量不足），`Release` 作业 `skipped`、仍未生成 v2.0.22 Release 与平台归档；Windows/Linux 作业保持成功。纯文档改动，无代码变更。

## [2.0.23] - 2026-12-26

### 变更

- 记录 tag `v2.0.22` 工作流结果（run `51904112490`）：`Version`、`Check (ubuntu-latest)`、`Check (windows-latest)`、`Build (x86_64-pc-windows-msvc)`、`Build (aarch64-pc-windows-msvc)`、`Build (x86_64-unknown-linux-gnu)`、**`Build (aarch64-unknown-linux-gnu)` 成功**（Linux ARM64 交叉依赖修复已验证）；`Build (aarch64-apple-darwin)`、`Build (x86_64-apple-darwin)`、`Check (macos-latest)` 排队约 20 分钟后因 GitHub hosted runner 容量不足被 `cancelled`（注解「The job was not acquired by Runner of type hosted even after multiple attempts / Due to capacity constraints…」），故 `Release` 作业 `skipped`、未生成 v2.0.22 Release；macOS 链接修复仍待 macOS 真机或 CI 获得 runner 验证。纯文档改动，无代码变更。

## [2.0.22] - 2026-12-26

### 修复

- **macOS 链接失败（arm64）**：`tag v2.0.21` 触发的 CI 中 `Build (aarch64-apple-darwin)` 报 `Undefined symbols for architecture arm64: _kAXParentAttribute / _kAXPositionAttribute / _kAXRoleAttribute / _kAXSizeAttribute`。`src\macos\ffi.rs` 不再用 `extern static kAX*Attribute`，改为声明 `CFStringCreateWithCString` 并用 `ax_attribute` 在运行时构造同值 CFString；`src\macos\ax.rs` 用 `OnceLock` 缓存 `AXRole` / `AXParent` / `AXPosition` / `AXSize` 属性名。本机以 cfg 模拟 `cargo check` 通过。
- **Linux ARM64 交叉链接失败**：`Build (aarch64-unknown-linux-gnu)` 报 `cannot find Scrt1.o / crti.o`，因 `.github\workflows\build.yml` 用 `--no-install-recommends` 只装 `gcc-aarch64-linux-gnu` 未带目标 libc；补装 `libc6-dev-arm64-cross`。
- 说明：`tag v2.0.21` 指向修复前提交、其 Release 工作流因上述构建失败未产出 Release；本版本重新打 tag 走发布流程。

## [2.0.21] - 2026-12-26

### 变更

- 校准 T-3 自包含发版包体积口径：版本号升到 2.0.20 后重建的 `dist\fancyzones-standalone.zip` 为 87,848,117 字节（83.8 MB），文档统一改为该实测值（此前 87,847,976 字节为首次自包含构建数值）。纯文档改动，无代码变更。

## [2.0.20] - 2026-12-26

### 变更

- **T-3 编辑器 self-contained 发布**（`E:\Github\PowerToys` 源码树，不涉及本仓库 Rust 代码）：
  - `build-fancyzones.ps1`：`[3/4]` C# 组件改用 `SelfContained=true` + `RuntimeIdentifier=win-x64` 构建（输出落在 `win-x64` 子目录），`[4/4]` 编辑器发布改为 self-contained；顺带修正 `FancyZonesEditorCommon.csproj` 的旧路径（`src\modules\fancyzones\FancyZonesEditorCommon\`）与脚本文件编码（补 UTF-8 BOM，PowerShell 5.1 才能解析中文）。
  - 编辑器改为自带 .NET 11.0.0 运行时（`runtimeconfig.json` 由 `frameworks` 变为 `includedFrameworks`），`app\` 运行目录由 39 个文件 / 34.8 MB 增至 646 个文件 / 215.4 MB，发版包 `dist\fancyzones-standalone.zip` 由 9,915,729 字节 / 9.5 MB 增至 87,848,117 字节 / 83.8 MB；`FancyZonesEditor`、`FancyZonesEditorCommon` 等 dll 与 `THIRD-PARTY-NOTICES.md` 已同步。
  - 许可：`THIRD-PARTY-NOTICES.md` 补「Microsoft .NET Runtime 11.0.0 + Windows Desktop Runtime 11.0.0（self-contained）」条目与 `D3DCompiler_47_cor3.dll` 可再分发说明。
  - 文档：README / `docs\architecture.md` / `docs\roadmap.md` / `docs\TASKS.md`（T-3 移入已完成）/ `docs\STATE.md`（第 14 轮）同步，删除「编辑器依赖 .NET 11 桌面运行时」的旧表述。

### 验证

- 自包含编辑器在剥离 dotnet 的环境（`PATH=C:\Windows\System32;C:\Windows`、清除 `DOTNET_ROOT`，`Get-Command dotnet` 为空）独立启动：进程存活且响应，日志显示完成参数解析、显示布局遮罩、读取布局模板与自定义布局，无异常。
- 同环境下启动 `app\PowerToys.FancyZones.exe`，用原生探针模拟 `Win+Shift+`` 热键，成功拉起 `app\PowerToys.FancyZonesEditor.exe`（进程响应正常）；结束后真实 `settings.json` SHA-256 仍为 `47C48BF7…`、43 键未变，无残留进程。
- `cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（22 passed）、`build.ps1 -NoRestart`（215.4 MB / 646 文件、zip 83.8 MB）通过。

## [2.0.19] - 2026-12-26

### 新增

- 完善 Windows / macOS / Linux 应用构建工作流（`.github/workflows/build.yml`）：
  - `version` 作业从 `Cargo.toml` 读取版本号（单一来源），校验 `Cargo.lock` 版本一致，推送 tag 时校验 `v<版本>` 与之一致；
  - `check` 作业在三平台跑 `cargo fmt --all -- --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`、`cargo build --locked`，非 Windows 追加 `--version` 输出冒烟；
  - `build` 作业扩为 6 个目标矩阵：Windows `x86_64` / `aarch64`、macOS `x86_64` / `aarch64`、Linux `x86_64` / `aarch64`（Linux ARM64 安装 `gcc-aarch64-linux-gnu` 交叉链接），release 构建后打包为 `FancyZonesTray-v<版本>-<windows|macos|linux>-<x64|arm64>.zip|tar.gz` 并上传 Artifacts；
  - `release` 作业仅在推送 `v*` tag 时运行：汇总 6 个归档、生成 `SHA256SUMS.txt`，由 `softprops/action-gh-release` 发布 GitHub Release（归档含外壳二进制与 `LICENSE` / `THIRD-PARTY-NOTICES.md`，不改变现有手动上传的 `fancyzones-standalone.zip`）。
- 新增本地打包脚本 `scripts/package.ps1`（Windows，UTF-8 BOM、兼容 PowerShell 5.1/7）与 `scripts/package.sh`（macOS/Linux，zip/tar.gz），版本号缺省时从 `Cargo.toml` 读取，中转目录用 `.tmp/package/`，归档输出 `dist/`。

### 变更

- 版本升至 2.0.19；README「构建」增补跨平台工作流说明、归档命名表与本地打包命令，`docs/architecture.md` CI 段同步，目录结构补 `scripts/`。

## [2.0.18] - 2026-12-26

### 变更

- `README.md` 下载链接由 `sutchan/powertoys-fancyzones/releases/latest` 改为本仓库 `Tanox/rust-fancyzones/releases/latest`（按用户确认）。

## [2.0.17] - 2026-12-26

### 变更

- 收尾同步：记录 v2.0.16 已推送 `origin/main`（`f37a085`）、tag `v2.0.16` 与 GitHub Release（资产 `fancyzones-standalone.zip`，9,915,729 字节 / 39 文件）；记录推送触发的 CI 结果——Windows x86_64/aarch64 release 构建与 Windows/Ubuntu Check 通过，`macos-latest` 因 GitHub hosted runner 容量不足排队 15 分钟未被分配而取消（非代码失败）。
- 修正外壳二进制体积口径为 300,032 字节（约 293 KB，与 Release 包内 `FancyZonesTray.exe` 一致），替换文档中旧的 285 KB / 291,840 字节。
- `docs/STATE.md` 更新「下一步」「待用户决策」（去除「暂不推送」过时表述）并新增第 12 轮记录；`docs/TASKS.md` 补 T-5 发布记录与 T-10 的 CI 证据。纯文档改动，无代码变更。

## [2.0.16] - 2026-12-25

### 新增

- T-5 补齐剩余设置项（`docs/settings-reference.md` 中 14 个未接入项全部进面板）：窗口行为加「按窗口位置而非鼠标判定」、布局切换加「显示器旋转热键」开关；外观组新增分区底色 `#AACDFF`、分区边框色 `#FFFFFF`、分区编号色 `#000000` 三个取色器；新增「布局名标签」组（启用开关、位置 0–6、字号 8–128、内边距 0–64、时长 300–10000 整数输入，文字色 `#FFFFFF`、背景色 `#262626` 取色器）与「其它」组（编辑器开在鼠标所在屏开关、重叠判定算法 0–3 整数输入）。`ui.rs` 新增 `ColorField`/`IntField`、`add_color_row`/`add_int_row`/`choose_color`/`pick_color_at`，保存时写回全部新键并对整数按范围 clamp；`w32.rs` 补 `ES_NUMBER`/`ES_AUTOHSCROLL`；四语言词条各新增 18 键（每语言 88 键）。无新依赖、无新模块（`src\` 仍 55 个 `.rs`）。
- 面板开关由 21 个增至 25 个，另含 6 个颜色取色器与 5 个整数输入；新开关/取色器/整数行分别按分组框高度排入 8 个分组。

### 修复

- `FZScroll` 滚动容器（`src\ui.rs` 的 `scroll_proc`）原未转发子控件的 `WM_COMMAND`/`WM_NOTIFY`/`WM_HSCROLL`/`WM_DIRTY`，导致按钮点击（取色器、套用布局）、列表双击与灰显绘制、编辑框/开关的 dirty 标记、滑块标签同步均不生效；现统一 `SendMessageW` 转交主窗体 `form_proc`。

### 验证

- Windows：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（22 passed）与 `build.ps1 -NoZip -NoRestart`（34.8 MB / 39 文件）通过。
- 端到端（`.tmp` 配置副本 + 原生 Rust 探针，`FANCYZONES_CONFIG_DIR` + `FANCYZONES_LANG=zh-CN` 启动 `app\FancyZonesTray.exe --settings`）：面板 77 个控件、全部新增标签均读到；翻转 4 个开关、写入 5 个整数（越界 99→64、100→300 收敛）、点取色按钮弹出标题「颜色」的对话框并取消、保存提示「已写入 settings.json，FancyZones 会立即重载，无需重启。」；保存后副本保持 43 键，仅 9 项预期值变化，取色器颜色保留，`.bak` 生成；真实 `settings.json` SHA-256 全程 `47C48BF7…` 未变，拉起的托盘与 `PowerToys.FancyZones` 已清理。
- CLI（副本）：`--get`（8 项）、`--layouts`（6 条）、`--monitors`（3 条）、`--path`、`--set`（新整数与颜色键）通过，写后仍 43 键。
- 截图：`docs/settings-bottom.png` 重截为 T-5 后的面板底部（排除应用、布局名标签组、其它组与底部按钮）。

## [2.0.15] - 2026-12-25

### 新增

- T-4 托盘与设置面板多语言（`src\i18n\`）：按 `GetUserDefaultUILanguage`（LANGID 低 10 位主语言 + 高 6 位子语言）选择简中（默认）/繁中/英文/日文，词条缺失回退简中；支持 `FANCYZONES_LANG=zh-CN|zh-TW|en-US|ja-JP` 覆盖（验收用）。
- 托盘菜单、气球提示、面板分组/开关/列表表头/按钮/弹窗、布局套用与热键冲突提示全部改走词条表；`Cargo.toml` 的 `windows` 依赖补 `Win32_Globalization` feature，无新 crate。模块：`i18n\{mod,zh_cn,zh_tw,en,ja,tests}.rs`（`src\` 55 个 `.rs`）。

### 验证

- Windows：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（22 passed，含 5 个 i18n 测试）与 `build.ps1 -NoZip -NoRestart`（34.8 MB / 39 文件）通过。
- 端到端（`.tmp` 配置副本 + 原生 Rust 探针，`FANCYZONES_CONFIG_DIR` + `FANCYZONES_LANG` 启动 `app\FancyZonesTray.exe --settings`）：四语言均打开真实面板并读取 38 条控件文案——zh-CN 标题「FancyZones 设置」/「保存并生效」、zh-TW「FancyZones 設定」/「儲存並生效」、en-US「FancyZones Settings」/「Apply to selected monitor」、ja-JP「FancyZones 設定」/「Shift を押しながらスナップ」；真实 `settings.json` SHA-256 保持 `47C48BF7…`，探针期间拉起的 `PowerToys.FancyZones` 已清理。

## [2.0.14] - 2026-12-25

### 修复

- 修复 `platform::pids_by_name` / `kill_by_name` 进程名匹配不到的问题：`PROCESSENTRY32W.szExeFile` 含 `.exe`，原实现直接与调用方传入的 `"PowerToys.FancyZones"` 比较导致始终为空，影响「本体是否已运行」判断、重启本体与退出时结束本体。新增 `src\platform\win_process.rs` 的 `exe_name_matches`（兼容带/不带 `.exe`、大小写不敏感、空名不匹配），`pids_by_name` 改用它。

### 验证

- Windows：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（17 passed，含 4 个进程名匹配测试与当前进程真实快照命中测试）；`build.ps1 -NoZip -NoRestart`（34.7 MB / 39 文件）通过。

## [2.0.13] - 2026-12-25

### 新增

- T-2 编辑器热键冲突预检：新增 `src\hotkey_probe.rs`，保存前用 `RegisterHotKey` + 立即 `UnregisterHotKey` 试注册；被占用时明确告知并保持旧热键。
- 面板 `Form::save` 在写 `fancyzones_editor_hotkey` 与保存前调用 `check_change`：与当前配置相同（本体自己持有）或空热键直接放行，冲突则弹窗提示并提前返回，本次保存不写入 `settings.json`。

### 验证

- Windows：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（13 passed，含占用/放行/修饰键映射）；`build.ps1 -NoZip -NoRestart`（34.7 MB / 39 文件）通过。
- 端到端（`.tmp` 配置副本 + 原生 Rust 探针）：探针持 F9 占用 → 启动托盘 `--settings` 打开真实面板 → 录制 F9 点保存 → 弹出「编辑器热键 F9 已被系统或其他程序占用，设置未保存。请换一个组合键后再保存。」；保存前后 `settings.json` SHA-256 一致（`47C48BF7…`），热键仍为 `Win + Shift + \``，真实配置哈希未变。

## [2.0.12] - 2026-12-25

### 移除

- 按用户确认删除 `legacy\csharp\`（9 个旧 C#/WinForms 外壳源文件与 csproj，早已不参与构建），仓库只保留 Rust 实现；README / PROMPT / AGENTS / roadmap / STATE / THIRD-PARTY-NOTICES 同步移除对旧实现的引用。
- 用户同时确认：旧运行目录 `E:\Github\powertoys-fancyzones\app\` 保留不动；本地提交暂不推送到 origin/main。

## [2.0.11] - 2026-12-25

### 新增

- 多平台第二阶段（T-10 阶段 2，macOS 原生界面与完整窗口吸附后端）：
  - 原生界面 `src\macos\`：直接 FFI 调 AppKit/CoreFoundation（不引入新依赖）——菜单栏托盘（`NSStatusItem` 标题 `FZ`，菜单「打开设置… / 重新载入设置 / 退出」）与设置面板 `NSWindow`（4 个开关、不透明度/高亮色/排除应用输入框、布局与显示器下拉、套用/保存/重新载入按钮、状态栏）；读写走共享 `store` / `layouts` / `backend`。
  - 窗口后端 `src\backend\macos.rs` + `src\macos\{displays,ax,snap}.rs`：CoreGraphics 枚举显示器（`--monitors` 可用），Accessibility/Quartz 吸附后端（`CGEventTapCreate` 监听左键抬起 → `AXUIElementCopyElementAtPosition` 找 `AXWindow` → 按光标所在分区 `AXUIElementSetAttributeValue` 写 size/position）；未获辅助功能权限时打开系统设置对应页面并在状态栏提示。
  - 布局分区几何 `src\zone_geometry\`：解析自定义 `grid`/`canvas` 布局与内置 `rows/columns/grid/priority-grid/focus` 为归一化分区，提供 `zone_at` 命中与像素矩形换算；`src\layout_assignments\`：写入 `macos-layouts.json` 显示器绑定（`.bak` + `.tmp` + `fs::copy` + 回读校验，失败回滚）。
  - macOS 下无参数 / `--settings` 启动原生面板，`--monitors` / `--apply-layout` 接入 macOS 后端（Linux 仍为占位提示）。

### 变更

- 为满足单文件行数上限拆分：`zone_geometry.rs` → `zone_geometry\{mod,parse,defaults,tests}.rs`；`layout_assignments.rs` → `layout_assignments\{mod,tests}.rs`（源码共 47 个 `.rs` 模块，依赖仍为 `windows` + `serde_json`）。
- 文档同步 README / architecture / roadmap / TASKS / STATE / AGENTS / PROMPT。

### 验证

- Windows 本机：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`、`build.ps1 -NoZip` 通过；CLI 冒烟 `--get` / `--layouts`(6) / `--monitors`(3) / `--path` 与真实配置 43 键核对通过。
- macOS 源码本机用 `.tmp\maccheck` 临时 crate（feature 模拟 macOS 目标，剥离链接属性）跑 `cargo clippy --offline --all-targets -- -D warnings` 与 `cargo test --offline`（10 passed）通过；**不等同于 macOS 真机链接/运行**，AppKit/AX/Quartz 实际行为与 `objc_msgSend` 结构体参数 ABI 仍待 macOS 环境/CI 验证。

## [2.0.10] - 2026-12-25

### 新增

- 多平台第二阶段（T-10 阶段 1，共享配置核心跨平台化）：macOS/Linux 骨架现可直接使用 `--get`、`--set`、`--sethotkey`、`--layouts`、`--path`、`--restore-applied`；`--monitors` / `--apply-layout` 暂返回未实现提示。

### 变更

- `store::config_dir()` 委托 `platform::config_dir()`（Windows 逻辑原样迁入 `platform\windows.rs`）；`layouts.rs` 拆为纯列表与 Windows 专用 `layout_apply.rs`；`NULL_GUID` 抽到 `ids.rs`。
- `main.rs` 共享模块改为全平台编译，仅 Win32 模块保留 `cfg(windows)`；`cross_platform.rs` 接入共享 CLI。
- 非 Windows 侧对仅 Windows 使用的字段/函数加 `cfg_attr(not(windows), allow(dead_code))`，保持 `clippy -D warnings` 通过。
- README / architecture / roadmap / TASKS / STATE 同步共享核心成果与剩余 macOS 原生界面/窗口后端路线。

## [2.0.9] - 2026-12-25

### 文档

- 记录用户决策：下一轮优先 T-10（macOS 原生界面与完整窗口吸附后端），TASKS 将其提到未完成首项；本地提交暂不推送。

## [2.0.8] - 2026-12-25

### 新增

- 多平台第一阶段（T-9）：新增 `platform\` 平台抽象层（`windows.rs`/`macos.rs`/`linux.rs`，按 `cfg` 导出控制台输出与配置目录）、`backend\` 跨平台窗口后端接口 `WindowBackend` 与三平台骨架、`cross_platform.rs` 非 Windows 入口骨架（`--version` / `--help` / `--monitors` 占位）。
- CI 检查矩阵扩展为 `windows-latest` / `macos-latest` / `ubuntu-latest`（fmt、clippy `-D warnings`、test、build），Windows 双架构 release 构建保留。

### 变更

- `Cargo.toml` 将 `windows` crate 改为 `[target.'cfg(windows)'.dependencies]` 目标依赖；`build.rs` 仅在 Windows 目标输出清单链接参数；`main.rs` 用 `cfg(windows)` 门控全部 Win32 模块，Windows 行为不变。
- README 新增「多平台支持」表与限制说明；`docs\architecture.md` 新增「多平台分层架构」；`docs\roadmap.md`、`docs\TASKS.md`、`docs\STATE.md`、`AGENTS.md`、`PROMPT.md` 同步 macOS/Linux 路线（原生 UI 分开实现 + 完整窗口吸附后端，分阶段推进）。

## [2.0.7] - 2026-12-25

### 新增

- 临时文件管理规范（`docs/temp-files.md`）：所有临时文件（脚本中间产物、日志、测试输出、取证文件）统一进仓库根的 `.tmp\`，禁止散落根目录；`.gitignore` 已忽略、`build.ps1` 自动预建、`-CleanTmp` 一键清空；测试配置副本统一放 `.tmp\config-test\`。明确例外：`settings.json.tmp` / `applied-layouts.json.tmp` 是配置目录里的原子写中转文件，不受本规范管辖。

### 变更

- `build.ps1` 新增 `-CleanTmp` 开关并预建 `.tmp\`；`AGENTS.md` / `PROMPT.md` / `README.md` / `docs/STATE.md` 里零散的 `%TEMP%` 约定统一改为 `.tmp\` 路径，消除硬编码散落。
- 清理本机 `%TEMP%` 中前几轮遗留的 `fz*` 测试输出（23 项）。

## [2.0.6] - 2026-12-25

### 修复

- 布局列表表头列名（布局 / 结构 / 用于显示器）缺 UTF-16 结尾 `\0`，读越界把相邻内存的文字拼进表头（表现为旧文字混杂）。补上 `encode_utf16().chain(once(0))`。
- 三张面板截图（`docs/settings-top.png` / `settings-layouts.png` / `settings-bottom.png`）重截为 T-1 后的真实面板（含「目标显示器」列表与「套用到所选显示器」按钮）。

## [2.0.5] - 2026-12-25

### 文档

- 全量文档与 v2.0.4 现状对齐：`AGENTS.md` / `PROMPT.md` 的模块清单从 9 个补齐到 19 个；`docs/architecture.md` 模块表补全各模块职责（显示器枚举、布局解析、`applied-layouts.json` 写入链路）。
- 「写配置只走 `store::SettingsStore`」的表述改为「写配置只走专门的写入层」：`settings.json` 走 `store.rs`，`applied-layouts.json` 走 `applied.rs`/`applied_io.rs`（含 `fs::copy` 覆盖触发本体热加载的说明），`AGENTS.md`、`PROMPT.md`、`.github/CONTRIBUTING.md` 同步。
- 外壳体积 240 KB → 265 KB（T-1 后实测），README、`docs/architecture.md`、`docs/roadmap.md`、`docs/TASKS.md`、`docs/STATE.md` 同步。
- `THIRD-PARTY-NOTICES.md` 的 serde 行改为精确版本（serde 1.0.230 / serde_json 1.0.157）。

## [2.0.4] - 2026-12-25

### 文档

- 记录 T-1 真机验收结果：真实配置套用与恢复、本体 FileWatcher 热重载日志、新托盘切换；更新 `docs/TASKS.md` 与 `docs/STATE.md` 的剩余验收与待决策项。

## [2.0.3] - 2026-12-25

### 新增

- 布局切换（T-1）：设置面板布局列表下方新增「目标显示器」选择与「套用到所选显示器」按钮，写入 `applied-layouts.json`；`applied-layout` 按目标布局生成 `uuid`/`type`/`zone-count`/`spacing`/`sensitivity-radius` 等字段，写前备份 `.bak`、写后回读校验，失败自动回滚。
- 新增命令行 `--monitors`（列出当前显示器及 `monitor-instance`/序列号）、`--apply-layout <布局名或uuid> <显示器序号或实例>`、`--restore-applied`（从 `.bak` 回滚）。
- 显示器身份按本体规则拼装：`EnumDisplayDevices` 的 `DISPLAY#<monitor>#<instance>` 拆出 `monitor`/`monitor-instance`，与本体 `DeviceId::operator==` 对齐（instance 不同时退回比较 `monitor-number`），换分辨率/接口后仍落在同一块屏。

### 变更

- 源码按职责拆分：新增 `monitors`/`layout_parse`/`layouts`/`applied`/`applied_io`/`hotkey`/`keycode`/`json_util`/`cli_layout`/`w32_types` 模块，`cli.rs` 与 `w32.rs` 精简。
- `build.ps1` 增加 UTF-8 BOM 并修正 `-Include '*.pdb'` 在 Windows PowerShell 5.1 下误删 `app\` 全部文件的问题（改用 `-Filter '*.pdb'`）。
- README、`docs/roadmap.md`、`docs/architecture.md`、`docs/settings-reference.md` 同步布局切换与新增命令。

## [2.0.2] - 2026-12-25

### 变更

- `build.ps1` 的 cargo 构建补上 `--offline`，与 `AGENTS.md` 硬约束 2 一致。
- `.gitignore` 增加 `.tmp/`、`.tmp-*`、`*_tmp*`；`PROMPT.md` 与 `AGENTS.md` 写明临时文件只放 `.tmp/`、用完即删。
- CI 的 clippy 步骤启用 `-D warnings`，并清掉源码里全部 12 条 clippy 提示（结构体改用初始化语法、去掉无用转换/运算、合并相同分支、`dangling_mut` 等），行为不变。

## [2.0.1] - 2026-12-25

### 文档

- 更新 `PROMPT.md` 接力执行指令：修正远端信息（`origin` 为 `Tanox/rust-fancyzones`、`upstream` 为 `sutchan/powertoys-fancyzones`，补充代理与授权窗说明），`每轮开始` 增加查看 `STATE.md`「待用户决策」的要求，`执行中` 补充版本号与 `CHANGELOG.md` 同步规则。

## [2.0.0] - 2026-12-25

### 重大变更

- **外壳由 C#/WinForms 整体重写为 Rust + 原生 Win32**。产物从约 91 KB 的 framework-dependent 程序（需 .NET 11 桌面运行时）变为约 240 KB 的单文件，不再依赖 .NET 运行时。
- 旧 C# 源码迁移到 `legacy\csharp\FancyZonesTray\`，仅作行为对照，不参与构建。
- 依赖只保留 `windows 0.62` 与 `serde_json` 两个 crate。

### 对齐行为

- 托盘右键菜单六项：打开布局编辑器 / 设置… / 重启 FancyZones / 打开配置目录 / 开机自启（带勾）/ 退出。
- 设置面板：21 个布尔开关 + 分区高亮色 + 高亮不透明度 + 排除应用列表 + 编辑器热键录制 + 只读布局列表。
- 命令行：`--get` / `--set` / `--sethotkey` / `--layouts` / `--path` / `--settings`，输出与旧版逐字一致。
- 配置写回保留未知键（43 键顺序不变），`.bak` 备份 + 临时文件替换策略不变。
- 单实例、开机自启快捷方式重建逻辑不变。

### 修复

- 滚动面板后，列表表头会混入上方残留的旧文字（`SysHeader32` 不擦底色）；现对表头单独重绘。

### 构建

- `build.ps1` 改为 `cargo build --release --offline` + 复制成 `app\FancyZonesTray.exe`，其余停机/重启、补运行时、许可文件、打包逻辑保留。

## [1.0.1] - 2026-12-25

### 修复

- 许可合规：`app\` 与发版包此前不含许可文件（MIT 要求随副本附带声明）。新增 `THIRD-PARTY-NOTICES.md`，`build.ps1` 打包前拷贝 `LICENSE` 与 `THIRD-PARTY-NOTICES.md` 进 `app\`。
- `LICENSE` 版权人改为 Sutchan，并保持纯 MIT 正文（避免被 GitHub 误判为 Other）。

## [1.0.0] - 2026-12-25

### 新增

- 从 PowerToys 源码单独构建 FancyZones 本体（C++）。
- C#/WinForms 托盘宿主：图标、编辑器入口、重启、配置目录、开机自启、退出。
- 设置面板：开关组 + 高亮色 + 不透明度 + 排除应用。
- 设置热加载（依赖本体 FileWatcher，无需重启）。
- 命令行 `--get` / `--set` / `--sethotkey` / `--layouts` / `--path`。
- 只读布局列表、编辑器热键录制、自启快捷方式自动重建。

---

> 注：本项目是 PowerToys FancyZones 的**非官方外壳**，与 Microsoft 无关联，也未获其认可或背书。上游本体（吸附、热键、布局编辑）的功能不在此处维护。
