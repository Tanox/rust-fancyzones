# T-88c 布局编辑器卡片化：系统设计与任务分解

- **任务**：T-88c（`docs/TASKS.md` §未完成 / T-88 后续批次，进行中）
- **作者**：高见远（software-architect）· 2026-12-31
- **基线**：`E:\Github\rust-fancyzones`，设计基线 HEAD `b5f7ff7`，版本 **2.0.119**（`Cargo.toml:3`），`cargo test` 287 passed（上一轮门禁口径）
- **本文档只做设计**：不含源码改动、不改版本号、不提交。实施由 software-engineer 执行，QA 走统一门禁。
- **登记范围**（`docs/TASKS.md:11` 原文要点）：编辑器布局列表改卡片 / 缩略图网格；模板卡片语义 = 「以模板新建自定义布局」；含卡片选中态、缩略图按分区实时缩略、键盘上下选择与双击套用、`WM_DPICHANGED` 补全；缩略图基于现有 `editor_preview::preview_zones` 的分区几何；当前选中列表项与「默认布局」按钮功能保留。
- **不在本批**：`ui_*.rs`（设置面板）、四语言以外的 i18n 改造、暗色主题（T-89 已落地，编辑器不跟随）、显示器卡片条（见 §17 Q-2）。
- **并行会话占用**（**禁止触碰**）：截至本文档编译时，工作区有 19 个未提交的修改文件（`src/lib.rs`、`src/editor_ui_run.rs`、`src/ui_about.rs`、`src/ui_about_gdi.rs`、`src/ui_toggle.rs`、`src/ui_combo.rs`、`src/ui_form_{build,events,reload,rows,save,window}.rs`、`src/ui_open*.rs`、`src/update_progress.rs`、`src/tray_warning.rs`、`src/fzcore/{find_mouse_geom,rotation_numbers,window_move}.rs`）与 3 个未跟踪源码文件（`src/draw_util.rs`、`src/ui_toggle_keys.rs`、`src/fzcore/window_place.rs`）。**其中 `src/editor_ui_run.rs` 与编辑器相关**：并行会话已把该文件的 DPI 缩放与字体换成 `draw_util::{dpi_scale, scaled, FONT_FACE}`（4 增 4 删，文件仍 108 行）。本设计**不依赖**这些改动，但 T03/T05 落地时 `editor_ui_run.rs` 必须以磁盘实际内容为基准做增量改动（见 §17 R7）。

---

## 0. 结论摘要

> **落地状态（2026-12-31，v2.0.122）**：T01–T05 全部实现并过统一门禁（`cargo test` 352 passed、`probe-t39.ps1` 16/16、`probe-t33.ps1` 17/17、真实配置零改写），完成记录见 `docs\tasks-done.md` 的 T-88c 条目与 `CHANGELOG.md [2.0.122]`。与本文档的实现差异：① 单文件 ≤200 行硬顶导致 `editor_cards.rs` 再拆出 `editor_cards_window.rs`（窗口过程 + 创建 + 整帧绘制）与 `editor_cards_api.rs`（对外读写 API），键盘处理单列 `editor_cards_keys.rs`；② 卡片区固定 416 逻辑像素（非本文档 §4 的比例分配）；③ 方向键在上下行之间按列对齐而非落到最近卡片。另修两处实现期缺陷：`cards_geom::cols_for` 重复扣滚动条宽度导致只排 1 列、打开时自动滚到「自定义布局」段而看不到模板段（新增 `scroll_to_top`）。设计结论其余条款未改。

1. **替换范围**：`LISTBOX`（`Editor.list`）与「新建」模板弹出菜单被移除，换成一个自绘子窗口控件 `FZCardGrid`（新文件 `editor_cards*.rs`）。主窗口继续负责预览区与底部字段/按钮。
2. **卡片两段**：上段 6 张**模板卡**（`editor_templates::TEMPLATES`，语义 = 以该模板新建自定义布局）；下段 **自定义布局卡**（`self.layouts`，缩略图 + 名称 + 默认 H/V 徽标）。
3. **交互**：单击自定义卡 = 选中（编辑当前对象）；双击或 Enter/Space = **套用到目标显示器**（`applied::apply_layout`）；单击模板卡 = 新建；Delete = 删除选中项；方向键 / Home / End 移动光标卡，滚轮与滚动条滚动，Tab 正常跳出。
4. **缩略图**：`preview::preview_zones(layout, target)` → 归一化 → `thumbs::fit` 映射到卡片缩略图框；模板卡用 `zone_geometry::zones_from_grid` 生成同一套归一化几何。不画编号，等比拉伸（对齐上游小尺寸预览）。
5. **DPI**：补 `WM_DPICHANGED`（重建字体、重排、卡片度量与滚动重算、按系统建议矩形 `SetWindowPos`）。
6. **与上游的 5 处有意差异**（单击套用→改为双击套用等）已在 §1.7 逐条登记，含上游证据行号与回退开关。
7. **规模**：新增 8 个 `.rs`（含 4 个测试文件）+ 修改 11 个 + 删除 1 个（`editor_template_menu.rs`）；纯逻辑单测新增约 18 项；探针 `probe-t39.ps1` 6 passed → **7 passed / 0 failed**。

---

## 1. 上游依据（实证，只读）

上游路径：`E:/Github/PowerToys/src/modules/fancyzones/editor/FancyZonesEditor/`（**未改动**）。

### 1.1 窗口与整体结构

| 事实 | 证据 |
|---|---|
| 窗口可调大小、最小宽 360、按工作区限制最大宽高、`SizeToContent=WidthAndHeight` | `MainWindow.xaml:17`、`MainWindow.xaml.cs:67-69` |
| 主体是一个 `ScrollViewer`，内层 Grid 5 行：模板标题 / 模板 GridView / 自定义标题 / 空状态提示 / 自定义 GridView | `MainWindow.xaml:191-285` |
| 页面背景 `PrimaryBackgroundBrush`，显示器条背景 `TertiaryBackgroundBrush`（分层） | `MainWindow.xaml:190`、`:319` |

### 1.2 显示器卡片条（本批不做，见 §17 Q-2）

| 事实 | 证据 |
|---|---|
| 顶部横向 `ScrollViewer`（`HorizontalScrollBarVisibility=Auto`、`Vertical=Disabled`）+ `GridView x:Name="Monitors"`，`ItemClick="Monitor_ItemClick"`、`SelectionMode=Single`、`TabIndex=0` | `MainWindow.xaml:319-349` |
| 卡片模板：`Border` 宽高绑定 `DisplayWidth/DisplayHeight`，内含「序号（28 号 SemiBold）/ 分辨率 / 缩放 %」三行，Tooltip 也是这三项 | `MainWindow.xaml:82-124` |
| 卡片尺寸按屏幕尺寸统一倍率：`MaxPreviewDisplaySize=180`、`MinPreviewDisplaySize=120`，倍率 = `(120/min + 180/max)/2.5` | `ViewModels/MonitorViewModel.cs:14-15,45-47` |
| 选中态由 `MonitorItemContainerStyle` 画 2px 强调色描边（`IsSelected` 绑 `Selected`）、`Margin=8`、`CornerRadius=4` | `Styles/GridViewStyles.xaml`（`MonitorItemContainerStyle`） |
| 点击显示器卡 = 切换当前桌面，不做布局写入 | `MainWindow.xaml.cs:528-531`、`MonitorViewModel.cs:60-66` |

### 1.3 模板卡片组

| 事实 | 证据 |
|---|---|
| 标题 `Templates`（24 号 SemiBold），`GridView` 绑定 `TemplateModels`、`ItemClick="Layout_ItemClick"`、`MouseDoubleClick="LayoutItem_MouseDoubleClick"`、`SelectionMode=Single`、`TabIndex=1` | `MainWindow.xaml:201-225` |
| 模板共 6 个、顺序固定：Blank / Focus / Columns / Rows / Grid / PriorityGrid（前两个是 CanvasLayoutModel，后四个是 GridLayoutModel） | `Models/MainWindowSettingsModel.cs:45-60`；`Models/LayoutType.cs`（枚举同序） |
| Blank 模板 `TemplateZoneCount=0`；默认布局：Rows=垂直默认、PriorityGrid=水平默认 | `MainWindowSettingsModel.cs:98-105,56-57` |
| 卡片右上角铅笔按钮（36×36、圆形、透明底、glyph `E70F`）仅在 `Type != Blank` 时可见 | `MainWindow.xaml:151-177`；`Converters/LayoutModelTypeBlankToVisibilityConverter.cs:12-16` |

### 1.4 自定义卡片网格

| 事实 | 证据 |
|---|---|
| 标题 `Custom`；`CustomModelsCount==0` 时显示空状态（图标 + `No_Custom_Layouts_Message`，整体 `Opacity=0.6`） | `MainWindow.xaml:227-263` |
| `GridView` 绑定 `CustomModels`，同样 `ItemClick` / `MouseDoubleClick`、`SelectionMode=Single`、`TabIndex=2` | `MainWindow.xaml:264-281` |
| 卡片模板：外层 `Grid` 内 `180×140` 区域（`Margin=16,12,16,16`），行定义 `24 / 124 / 0`；名称 `TextBlock` 16 号 SemiBold、`TextTrimming=CharacterEllipsis`、Tooltip=名称；`LayoutPreview` 在 `Grid.Row=1`、`Margin=0,8,0,8` | `MainWindow.xaml:125-150` |
| 卡片容器样式：`IsSelected` 绑 **`IsApplied`**（即蓝框表示「当前已套用到该显示器」）；`Margin=8`、`CornerRadius=4`、投影 `BlurRadius=6 Opacity=0.24`；悬停描边 `SystemControlHighlightListLowBrush`；已套用/悬停已套用用强调色 2px；`KeyboardNavigation.TabNavigation=Local` | `Styles/GridViewStyles.xaml`（`LayoutItemContainerStyle`） |
| 右键菜单 5 项：Edit / Edit zones（仅自定义）/ Duplicate（仅自定义）/ Create custom from template（仅模板）/ Delete（仅自定义，有分隔符） | `MainWindow.xaml:38-80` |

### 1.5 交互语义（**注意与本地登记的差异**）

| 上游行为 | 证据 |
|---|---|
| **单击**布局/模板卡 = `Select(item)` + `Apply()`（立即写 applied-layouts.json 与 custom-layouts.json） | `MainWindow.xaml.cs:522-526`、`:302-311` |
| **双击**卡片 = `CloseDialog` → 无对话框时 `OnClosing` → 序列化全部配置并 `Shutdown`（**结束编辑器**） | `MainWindow.xaml.cs:139-154`、`:313-324` |
| **Enter / Space**（卡片有焦点）= `Apply()` | `MainWindow.xaml.cs:188-196` |
| **Esc** = 关对话框/关窗 | `MainWindow.xaml.cs:118-124` |
| 新建按钮（右下 `NewLayoutButton`，36 高，`E710` 图标 + `Create_new_layout`）→ 计算默认名（前缀 + 已有最大序号 + 1）→ 打「选类型」对话框（名称框 + Grid/Canvas 单选，默认 Grid）→ 进分区编辑器 | `MainWindow.xaml:287-316`；`MainWindow.xaml.cs:204-237`、`:378-415` |
| 删除：二次确认对话框 → 若是当前已套用布局则退回 Blank 模型 → 各显示器退回 Blank → 删模型 → 序列化 5 个文件 | `MainWindow.xaml.cs:459-500` |
| 复制（Duplicate）：克隆并生成 `name (n)` 后缀 | `MainWindow.xaml.cs:239-290` |
| 设为默认布局：`SetLayoutAsHorizontalDefaultButton` / `Vertical` 四个按钮在编辑对话框里 | `MainWindow.xaml:728-784`；`MainWindow.xaml.cs:638-672` |
| 编辑器里直接改分区（Edit zones）→ 隐藏主窗，开分区编辑器 | `MainWindow.xaml.cs:353-361` |
| 卡片容器按 `WrapPanel` 项尺寸常量 164 / 小屏阈值 900 切换密度 | `MainWindow.xaml.cs:31-33,62-65` |

### 1.6 缩略图渲染（`LayoutPreview`）

| 事实 | 证据 |
|---|---|
| 默认 `IsActualSize=false` → 走小尺寸预览 | `LayoutPreview.xaml.cs:25-27,253-263` |
| 网格小尺寸：按 `RowPercents/ColumnPercents` 建 star 行列，按 `cell-child-map` 合并 span（逐格找连续同 id 的最大行/列跨度），外边距 `spacing/20` | `LayoutPreview.xaml.cs:191-251` |
| 画布：克隆模型按工作区缩放 → `Viewbox Stretch=Uniform` 画每个分区矩形 | `LayoutPreview.xaml.cs:265-311` |
| 大尺寸（实尺）预览：按工作区像素与 `spacing` 精确摆放（卡片里不用） | `LayoutPreview.xaml.cs:115-189` |
| 缩略图**不画编号**、不画文字 | 同上（只画 `Border`） |

### 1.7 与本地登记的差异（本批的 5 个**有意**取舍）

| 维度 | 上游 | T-88c 决定 | 理由 / 回退 |
|---|---|---|---|
| 单击自定义卡 | 选中 + **立即套用**（`MainWindow.xaml.cs:522-526`） | **只选中**（不写盘） | 本地编辑器带大预览 + 字段编辑区，点卡片多半是「看看/改改」；误点即写 `applied-layouts.json` 会让本体热重载换掉桌面分区。回退：`editor_cards_sync.rs` 里把 `CARD_NOTIFY_SELECT` 分支补一次 `apply_selected()` 即变成上游语义（单点改动） |
| 双击卡片 | **结束编辑器**（`MainWindow.xaml.cs:139-142`→`OnClosing`） | **套用到目标显示器** | `docs/TASKS.md:11` 已登记「双击套用」；本地关闭窗口不写盘（写盘即时），双击用于收尾没有语义 |
| Enter / Space | 套用（`:188-196`） | 套用（自定义卡）/ 新建（模板卡） | 与本地双击语义统一 |
| 蓝框含义 | **已套用**（`IsApplied`，`GridViewStyles.xaml`） | **当前选中**（正在编辑的对象） | 本批无「已套用」状态栏与显示器条，`applied-labels` 到显示器的归属放到 T-88c-2 |
| 铅笔 / 右键菜单 / 编辑对话框 | 有（`:151-177`、`:38-80`、`:333-351`） | **不做** | 本地选中卡片后，预览区与字段区就在旁边，编辑是内联的；删除/默认布局已有按钮 |

---

## 2. 本仓库现状事实（逐文件复核，HEAD `b5f7ff7`）

| 文件 | 行数 | 现状与接口 | 本批处置 |
|---|---|---|---|
| `src/editor.rs` | 70 | `run(args)`：`--probe`→`probe::run()`；`--version`；单实例互斥锁；`#[path]` 子模块表（`mod template_menu;` 在 `:43-44`） | **改**：加 8 条 `#[path]` 声明；删 `template_menu` |
| `src/editor_ui.rs` | 118 | ID 常量 1001–1009（`:19-27`）；`MAIN_STYLE=0x00CE_0000\|0x0200_0000`（`:29`）；`struct Editor`（`:32-61`，含 `list: HWND`、`list_label: HWND`、`preview_rect`、`selected: Option<usize>`、`layouts: Vec<EditorLayout>`、`target: TargetMonitor`、`scale: f32`、`font: HFONT`、`style: ZoneStyle`、`buffer: BackBuffer`）；`editor_proc`（`:63-113`：`WM_SIZE`→layout+redraw_all、`WM_GETMINMAXINFO` 640×420、`WM_COMMAND`→`on_command`、`is_pointer_message`→`on_pointer`、`WM_PAINT`、`WM_ERASEBKGND`→1、`WM_CLOSE`、`WM_DESTROY` 删字体+`Box::from_raw`+`PostQuitMessage`） | **改**：删 `list`/`list_label`，加 `cards: HWND`、`font_bold: HFONT`、`ID_CARDS=1010`；最小尺寸改 820×460；补 `WM_DPICHANGED`（T05） |
| `src/editor_ui_controls.rs` | **199** | `register(inst)`（`:21-38`，类 `role::EDITOR_WINDOW_CLASS`，`CS_DBLCLKS`，`hbrBackground=COLOR_BTNFACE`）；样式常量（`:40-47`）；`build()`（`:56-134`，建 8 个 STATIC + LISTBOX + 2 EDIT + 热键 + 5 BUTTON，末尾 `reload_layouts(None)`）；`layout()`（`:136-198`，`margin 12 / header_y 10 / label_h 18 / top 36 / bottom=client.bottom-132 / list_w 180 / 5 个按钮从右往左`） | **改（必须拆分）**：`layout()` 整体搬出到 `editor_ui_layout.rs`；删 LISTBOX 与 `list_label`；改调 `cards::create` |
| `src/editor_ui_run.rs` | 108 | `run()`：`controls::register`；`CreateWindowExW(WS_EX_CONTROLPARENT, …, 720, 500)`（`:29-44`）；`dpi=p::dpi_of(hwnd)`；`Settings::load`；`Editor{…}` 字面量（`:47-75`）；按 DPI 缩放 720×500 居中（`:79-91`）；消息循环 `GetMessage/TranslateMessage/DispatchMessage`（`:97-105`，**无 `IsDialogMessageW`**） | **改**：尺寸 940×640（T05 加工作区钳制）；`Editor` 字面量；`SetFocus(cards)`；循环加 `IsDialogMessageW` |
| `src/editor_commands.rs` | 145 | `layout_text()`（`:20-39`，`名称 [Grid|Canvas] [默认H|默认V]`）；`set_text/set_status`（`:42-51`）；`on_command`（`:53-75`，`ID_LIST+LBN_SELCHANGE`→`select_index`、`ID_NEW`→`add_layout`、`ID_DELETE`、`ID_DEFAULTS`、`ID_SAVE`、`ID_HOTKEY+EN_CHANGE`、`ID_CLOSE`→`WM_CLOSE`）；`reload_layouts(keep)`（`:78-107`，`LB_RESETCONTENT/LB_ADDSTRING/LB_SETCURSEL`）；`clear_fields`（`:109-118`）；`select_index`（`:120-144`，填字段/热键/启停按钮/状态提示/`redraw_preview`） | **改**：删 `layout_text` 与所有 `LB_*`；`reload_layouts` 整体搬到 `editor_cards_sync.rs`；`on_command` 增 `ID_CARDS` 分支 |
| `src/editor_commands_ops.rs` | 135 | `add_layout()`（`:16-29`，`template_menu::choose` → `data::add_layout_from(template,&name)` → `reload_layouts(None)` → `select_uuid` → 状态）；`delete_layout()`（`:32-57`，确认框 → `data::delete_layout` → 相邻项选取）；`defaults_menu()`（`:60-92`）；`next_default_name()`（`:94-108`）；`select_uuid()`（`:110-120`，`LB_SETCURSEL`）；`confirm()`（`:124-135`） | **改**：`add_layout()` 改调 `add_layout_from_template(idx)`；`select_uuid` 挪进 `editor_cards_sync.rs`（或保留但去掉 `LB_SETCURSEL`） |
| `src/editor_commands_save.rs` | 73 | `save()`：校验名称/间距/热键 → `data::save_edit` → `layout_hotkeys::set` → `reload_layouts(Some(index))` | **不改** |
| `src/editor_paint.rs` | 73 | `paint()` 双缓冲；`draw_frame()` 填 `COLOR_BTNFACE` + `preview::paint(...)`（或空预览填 `preview::BG_COLOR`）；`redraw_preview()`（只失效 `preview_rect`）；`redraw_all()` | **基本不改**（卡片自绘，不占主窗画布） |
| `src/editor_preview.rs` | **199** | `BG_COLOR`（`:19`）；`style_from(settings)`（`:24-26`）；`preview_monitor(work)`（`:29-53`）；`preview_zones(layout,&TargetMonitor)->Vec<PixelZone>`（`:56-75`）；`work_rect_in`（`:78-94`）；`scaled`（`:97-111`）；`label_px`（`:115-131`）；`paint(...)`（`:139-168`） | **不改**（缩略图复用其 `preview_zones`；行数已贴顶，禁止再加内容） |
| `src/editor_backbuffer.rs` | 110 | `BackBuffer::{new,acquire,release,size}`，`acquire(ref_dc,w,h)->Option<HDC>` 尺寸变化自动重建，`Drop` 释放 | **复用**（卡片控件各持一个） |
| `src/editor_params.rs` | 64 | `TargetMonitor{label,work_w,work_h}`（`:11-16`，`Default`=「—」/1920×1080）；`load_target()`/`load_target_in(dir)`（`:28-64`，读 `monitors[]` 里 `is-selected` 或首项，`work-area-width/height<=0` 回落默认） | **改**：`TargetMonitor` 增 `name: String`、`number: i32`；加 `match_monitor(target,&[Monitor])` 纯函数 + `find_monitor(target)` |
| `src/editor_templates.rs` | 96 | `GridTemplate{label_key,rows,cols}`；`TEMPLATES` 6 项（2×2 / 列2 / 列3 / 行2 / 行3 / 3×3）；`get(i)`（越界回退 0）；`equal_percent`；`cell_map`；3 个单测 | **不改**（模板集不变，正是登记的「2×2/两列/三列/两行/三行/3×3」） |
| `src/editor_template_menu.rs` | 45 | `choose(owner, anchor)` 原生 `TrackPopupMenu` 选模板 | **删除**（被模板卡片取代；`editor.rs:43-44` 的 mod 声明同时删） |
| `src/editor_grid_ui.rs` / `editor_canvas_ui.rs` | 181 / 175 | 主窗口指针消息按 `is_pointer_message` 分派到网格/画布交互；`is_pointer_message`（grid_ui `:34-39`） | **不改**（卡片是独立子窗口，点卡片的鼠标消息不再进主窗口过程，无冲突） |
| `src/editor_hotkey.rs` | 183 | 热键 `EDIT`（`ES_AUTOHSCROLL|WS_BORDER|WS_TABSTOP`）+ `layout_hotkey(left,y1,edit_y,edit_h)` 直接 `SetWindowPos` | **不改**（`layout()` 搬家后仍调它） |
| `src/editor_default_menu.rs` | 73 | 「默认…」按钮的弹出菜单（设/复位 水平/垂直默认） | **不改** |
| `src/editor_data*.rs` | 127/149/109/171/85/… | `load_layouts`、`default_uuids()`、`add_layout_from(template,name)`、`add_layout_in(dir,name)`（= 模板 0）、`delete_layout(uuid)`、`save_edit`、`save_cell_map`、`save_canvas`、`set_default/reset_default` | **不改**（新建/删除/默认/改名全部继续走这里） |
| `src/editor_probe.rs` / `_checks.rs` / `_edits.rs` | 174 / 186 / 187 | `run()` 汇总 `ProbeResult` 并打 `PROBE PASS/FAIL`、`PROBE SUMMARY: N passed, M failed`（`:159-173`）；`check_pixels/check_saved/probe_target/synthetic_monitor` 在 checks；编辑写回校验在 edits | **改**：`run()` 追加 `cards::check(&dir)`；`probe_target()` 补 `name/number` 字段；新增 `editor_probe_cards.rs` |
| `scripts/probe-t39.ps1` | 136 | `$expectedProbes` 6 项 + `PROBE SUMMARY: 6 passed, 0 failed` + 版本断言 + `.bak`/真实配置未改写断言 | **改**：`$expectedProbes` 加 1 项、SUMMARY 6→7 |
| `src/i18n/{en,ja,zh_cn,zh_tw}.rs` | 各 **200（硬顶）** | `#[rustfmt::skip] pub const PAIRS: &[(&str,&str)]`；编辑器键块 `editor_*` 位于 147–190 行区间（逐语言行位不同） | **改**：+5 新键，合并既有行腾出 5 行（§9） |

**可用复用清单（避免重复造轮子）**

- `preview::preview_zones` / `preview::BG_COLOR` / `preview::style_from`（`editor_preview.rs:56,19,24`）
- `BackBuffer`（`editor_backbuffer.rs:10`）
- `zone_geometry::zones_from_grid`（`src/zone_geometry/mod.rs:30`）、`zone_geometry::default_zones`（`:39`，支持 `rows/columns/grid/priority-grid/focus`）
- `applied::apply_layout(&LayoutView,&Monitor)`（`src/applied.rs:18`）、`layout_apply::current_monitors()`（`src/layout_apply.rs:10`）、`layout_parse::custom_views(&[])`（`src/layout_parse.rs:38`）
- `w32::{send,post,invalidate}`、`w32::ScrollInfo`、`w32::SIF_TRACKPOS`、`p::{font,set_font,wide,child_window,dpi_of}`、`p::msg`、`crate::reentry::ModalGuard`（模态前必须 `enter()`，`editor_proc:70` 靠 `modal_active()` 兜底）
- 滚动/焦点先例：`ui_scroll.rs:15-94`（`WM_VSCROLL`/`WM_MOUSEWHEEL`/`ScrollInfo`）、`ui_hotkey.rs:56-84`（`WM_SETFOCUS`/`WM_KILLFOCUS`/`WM_KEYDOWN`/`WM_GETDLGCODE→4`）

---

## 3. 方案总览（架构决策）

**决策 D1：卡片用独立自绘子窗口类 `FZCardGrid`，不在主窗口客户区画。**
- 选项 A（采用）：子窗口控件，状态放 `GWLP_USERDATA`，自己处理 `WM_PAINT/WM_LBUTTONDOWN/WM_MOUSEMOVE/WM_LBUTTONUP/WM_LBUTTONDBLCLK/WM_KEYDOWN/WM_MOUSEWHEEL/WM_VSCROLL/WM_SETFOCUS/WM_KILLFOCUS`。
- 选项 B（否决）：主窗口内画 + 复用 `is_pointer_message`。否决理由：主窗口过程已有 `on_pointer`→网格/画布拖拽路由（`editor_grid_ui.rs:34-39` 的四条消息），叠加卡片命中要做矩形分区判断，容易与预览区拖拽互相误触发；且 `WM_GETDLGCODE`/焦点/滚动条都得挤进主窗口过程，风险高。
- 先例：`ui_swatch.rs`/`ui_hotkey.rs`/`ui_about.rs` 都是「自建类 + 状态进 `GWLP_USERDATA` + `WM_ERASEBKGND` 返回 1 + `WM_DESTROY` 里 `Box::from_raw`」。

**决策 D2：纯逻辑与绘制分离**，几何/缩略图做成不碰 HWND 的纯函数（可 `cargo test` 直测、可被 `--probe` 校验）：
`editor_cards_geom.rs`（排布/命中/导航/滚动钳制）与 `editor_thumbs.rs`（分区归一化 + 适配矩形）；`editor_cards.rs` 只做窗口过程与状态机；`editor_cards_paint.rs` 只做绘制。

**决策 D3：一个控件、两段内容（不拆两个 GridView）。**
`items` 是一维列表：`[模板卡 × 6] ++ [自定义卡 × n]`，用 `template_count` 切分。理由：键盘上下/左右可以连续跨越两段（上游是两个独立 GridView + 两个 TabIndex，焦点要按两次 Tab 才能跳区），Tab 只停一次更省事；且只有一个滚动坐标空间。

**决策 D4：`select()` 不回发通知。** 只有**用户输入**（点击/键盘/滚动）才向父窗口发 `WM_COMMAND`；父窗口调 `cards::set_selected` 同步选中态时不得再触发通知，否则 `select_index → set_selected → SELECT → select_index` 会死循环。

**决策 D5：模板卡语义 = 新建（按 `docs/TASKS.md:11` 已定）。**
单击模板卡 → `data::add_layout_from(tpl_index, &next_default_name())` → 重载 → 选中新卡。底部「新建」按钮保留，等价于模板下标 0（2×2），因此 `editor_template_menu.rs` 删除。

**决策 D6：套用走 `crate::applied::apply_layout`，不走 `editor_data*`。**
`editor_data*` 只负责 `custom-layouts.json`（+ `applied-layouts.json` 的间距同步）；「套用到显示器」写的是 `applied-layouts.json`，其专属写层是 `applied.rs`（自带 `.bak` + 临时文件 + 写后回读校验，见 `applied.rs:1-6` 文档头）。**不得**在编辑器里自己拼 JSON。

---

## 4. 布局与几何规格

### 4.1 窗口与区域划分（逻辑 px，`px(v)=round(v*scale)`，`scale=dpi/96`）

| 项 | 值 | 备注 |
|---|---|---|
| 默认窗口外框 | **940 × 640** | 原 720×500；T05 加工作区钳制（见 §8.3） |
| 最小窗口 | **820 × 460** | `WM_GETMINMAXINFO`（原 640×420） |
| `margin` | 12 | 沿用 |
| `header_y` / `label_h` | 10 / 18 | 沿用 |
| `top` | 36 | 沿用 |
| `bottom` | `client.bottom - px(132)` | 沿用（底部字段 + 状态 + 按钮总高） |
| **卡片区** | x=`margin`, y=`top`, w=**416**, h=`bottom-top` | 替换原 `list_w=180`；416 = 内容 400 + 滚动条 16 |
| 预览区 | x=`margin+416+margin`= **440**, 右=`client.right-margin`, 同 y/h | 940 宽时预览宽 = 940-440-12 = **488** |
| 底部 | 不变（名称/间距/热键 + 状态 + 5 按钮） | `editor_ui_controls.rs:167-197` 原样搬进 `editor_ui_layout.rs` |

> 卡片区不再有独立的「自定义布局」静态标签：两段内容的段标题由卡片控件自绘（§4.3）。

### 4.2 卡片度量（逻辑 px，全部乘 `scale` 后取整）

| 常量 | 值 | 说明 |
|---|---|---|
| `CARD_W` | 188 | 上游卡片 180 宽（`MainWindow.xaml:128`），本地加 8 容纳滚动条与边框 |
| `CARD_H` | 128 | 名称 18 + 缩略图 92 + 上下留白 18 |
| `CARD_GAP` | 8 | 上游 `Margin=8` 相当于卡间 16；本地取 8 以在 400 宽内容区放 2 列 |
| `SEC_HEAD` | 24 | 段标题行高 |
| `SEC_GAP` | 10 | 两段之间 |
| `PAD` | 4 | 内容首尾留白 |
| `SB_W` | 16 | 预留给 `WS_VSCROLL` 的宽度 |
| `EMPTY_H` | 52 | 空状态提示行高 |
| `THUMB_INSET` | 8（左右/底）、名称行下 4 | 见下 |

**卡片内部**（左上角为卡片 `left/top`）：

```
name_h  = px(18)                 名称行：left+8, top+6, 右留 8
badge   = 名称行右侧（DT_RIGHT）   默认 H/V 徽标，灰字
thumb   = left+8, top+6+18+4, 宽 card_w-16, 高 card_h-6-18-4-8
          → 188×128 卡片：缩略图 172×92（≈1.87，贴近 16:9）
```

**列数**：`cols = max(1, (content_w + CARD_GAP) / (CARD_W + CARD_GAP))`，`content_w = view_w - SB_W`。
- 416 宽 → content 400 → `(400+8)/(188+8)=2.08` → **2 列**；
- 窗口拉到最窄 820：卡片区仍 416（固定），列数不变（保证预览区不被压没）；
- 若未来卡片区可伸缩，公式在更窄时会自动退成 1 列（有单测覆盖）。

### 4.3 内容高度与滚动

```
content_h = PAD + SEC_HEAD + tpl_rows*CARD_H + (tpl_rows-1)*GAP          // 模板段（tpl=6，2 列→3 行）
          + SEC_GAP
          + SEC_HEAD + custom_block + PAD
custom_block = custom_rows*CARD_H + (custom_rows-1)*GAP    // custom>0
             | EMPTY_H                                     // custom==0（画 editor_no_layouts）
max_scroll  = max(0, content_h - view_h)
```

- 940×640 时：`client ≈ 940×601` → `view_h = 601-132-36 = 433`；`content_h = 4+24+(3*128+16=400)+10+24+128+4 = 594` → `max_scroll = 161`。
- 模板段正好占满首屏（`4+24+400=428 ≤ 433`），自定义段标题在 438 处微微露头 → 天然提示「下面还有」。
- **滚动策略**：`WS_VSCROLL`；`WM_VSCROLL` 处理 `SB_LINEUP/LINEDOWN/PAGEUP/PAGEDOWN/THUMBTRACK/THUMBPOSITION/TOP/BOTTOM`（照抄 `ui_scroll.rs:29-63` 的写法，步长 3 行 = `px(60)`，页步 = `view_h`）；`WM_MOUSEWHEEL` 每格 `px(60)`（`delta/120`，符号取反）；每次改动后 `SetScrollInfo(SB_VERT, {nMin 0, nMax content_h, nPage view_h, nPos scroll})` 并整帧重绘。
- **自动跟随**：`ensure_visible(card_rect, scroll, view_h)` → 选中/光标卡滚出视野时把它顶到视野边界（上下各留 `px(8)` 余量），再 `clamp(0, max_scroll)`。

### 4.4 与双缓冲的配合

- 卡片控件自持一个 `BackBuffer`（`editor_backbuffer.rs:10`）：`paint()` 里 `buffer.acquire(dc, w, h)`，成功则整帧画到离屏位图再 `BitBlt`；失败（GDI 建不出来）退回直接画窗口 DC（与 `editor_paint.rs:23-30` 同构）。
- 主窗口的 `BackBuffer` 只画预览区，**互不共用**（两个 HWND 两个客户区尺寸）。
- 卡片控件**不设** `CS_HREDRAW|CS_VREDRAW`（沿用 `editor_ui_controls.rs:19-20` 的结论：拖动边框时避免系统反复整窗失效导致闪烁），`WM_SIZE` 里自己重算列数/滚动/整帧重绘。
- `WM_ERASEBKGND` 返回 1（不擦底，整帧覆盖）。

---

## 5. 状态模型与事件路由

### 5.1 卡片控件状态（`GWLP_USERDATA` → `Box<CardGridState>`）

```rust
pub(crate) struct CardItem {
    pub(crate) title: String,          // 已本地化：模板用 i18n::t(label_key)，布局用 layout.name
    pub(crate) badge: Option<&'static str>, // 徽标词条键（editor_default_tag_h / _v），None=不画
    pub(crate) zones: Vec<ZoneRect>,   // 归一化 0..1 分区（缩略图几何，同步时算好）
}

pub(crate) struct CardGridState {
    pub items: Vec<CardItem>,     // [模板卡 × template_count] ++ [自定义卡 × n]
    pub template_count: usize,    // 6
    pub cursor: Option<usize>,    // 键盘/点击光标（可为模板卡）
    pub selected: Option<usize>,  // 当前选中的自定义卡（绝对下标，≥template_count）
    pub hover: Option<usize>,     // 悬停高亮
    pub scroll: i32,              // 0..max_scroll
    pub cols: usize,
    pub view: RECT,               // 客户区
    pub scale: f32,
    pub font: HFONT,              // 正文（与主窗口同一 HFONT）
    pub font_bold: HFONT,         // 卡片名称（粗体）
    pub style: ZoneStyle,         // 缩略图配色（来自设置）
    pub focused: bool,
    pub buffer: BackBuffer,
}
```

### 5.2 消息与通知

**控件 → 父窗口**（`SendMessage(GetParent(hwnd), WM_COMMAND, ((code as usize) << 16) | ID_CARDS, hwnd as isize)`）

| code | 名 | 触发 | 附加信息 |
|---|---|---|---|
| 1 | `CARD_NOTIFY_SELECT` | 单击自定义卡 / 键盘光标落在自定义卡 / Home/End 等导致的选中变化 | 父窗口用 `cards::selected(hwnd)` 取绝对下标 |
| 2 | `CARD_NOTIFY_ACTIVATE` | 双击（卡片面积上）/ Enter / Space | 父窗口用 `cards::cursor(hwnd)` 取光标卡；`< template_count` ⇒ 模板新建，否则套用 |

**父窗口 → 控件**（普通函数，不发通知）

| 函数 | 作用 |
|---|---|
| `cards::register(inst) -> bool` | 注册窗口类 `FZCardGrid`（`CS_DBLCLKS`，`hbrBackground=COLOR_BTNFACE`） |
| `cards::create(parent, id) -> HWND` | `CreateWindowExW(0, "FZCardGrid", "", WS_CHILD\|WS_VISIBLE\|WS_VSCROLL\|WS_TABSTOP, …)` |
| `cards::set_items(hwnd, Vec<CardItem>, template_count)` | 换内容，重算 `cols`/`content_h`、钳制 `scroll`、清 `hover`、重设滚动条、重绘（**不动 `selected`/`cursor`**，由调用方随后 `set_selected`） |
| `cards::set_selected(hwnd, Option<usize>)` | 设选中卡（绝对下标）+ 必要时 `ensure_visible` + 重绘；**不回发通知** |
| `cards::set_cursor(hwnd, Option<usize>)` | 仅供父窗口在重建后把光标收回第一张自定义卡 |
| `cards::set_scale(hwnd, f32)` / `cards::set_font(hwnd, HFONT, HFONT)` / `cards::set_style(hwnd, ZoneStyle)` | DPI / 字体 / 配色 |
| `cards::select(hwnd) -> Option<usize>` / `cards::cursor(hwnd) -> Option<usize>` / `cards::items_len(hwnd) -> usize` | 读取 |
| `cards::focus(hwnd)` | `SetFocus` 到卡片控件（初始焦点） |

### 5.3 控件侧输入处理

| 消息 | 处理 |
|---|---|
| `WM_LBUTTONDOWN` | `SetFocus(hwnd)`（子窗口点击不自带焦点）；`hit(pt, scroll)` → 命中模板卡：设 `cursor` → 重绘 + 发 `ACTIVATE`（单击模板即新建，§1.7/§D5）；命中自定义卡：设 `cursor` 与 `selected` → 重绘 + 发 `SELECT`；没命中（空白/段标题）→ 不改状态，仅 `SetFocus` |
| `WM_MOUSEMOVE` | 更新 `hover`（变了才重绘）；光标为 `IDC_HAND`（卡片上）或 `IDC_ARROW`（空白） |
| `WM_LBUTTONUP` | 无状态（未做拖拽滚动，保持简单） |
| `WM_LBUTTONDBLCLK` | 命中任意卡 → 设 `cursor`（自定义卡同时设 `selected` 并发 `SELECT`）→ 发 `ACTIVATE` |
| `WM_KEYDOWN` | `VK_LEFT/RIGHT` ±1；`VK_UP/DOWN` ±`cols`；`VK_HOME` 0；`VK_END` `len-1`；`VK_RETURN`/`VK_SPACE` → `ACTIVATE`；`VK_DELETE` → 命中 `self.selected` 时发 `ACTIVATE` 的另一条路径？**否**：见下；`VK_PRIOR/NEXT` → 翻页滚动；`VK_TAB` → 用 `GetNextDlgTabItem` 显式跳焦点 |
| `WM_GETDLGCODE` | `LRESULT(4)`（`DLGC_WANTALLKEYS`，照 `ui_hotkey.rs:84`）：否则 `IsDialogMessageW` 会把方向键/Enter 当对话框导航吞掉 |
| `WM_MOUSEWHEEL` | `scroll_by(-notches * px(60))`，重绘；返回 0 |
| `WM_VSCROLL` | 同上，按 `LOWORD(wparam)` 分支；`lparam == 0` 才是自己的滚动条（照 `ui_scroll.rs:31` 的判断） |
| `WM_SETFOCUS` / `WM_KILLFOCUS` | `focused = true/false`，重绘（画/擦焦点框） |
| `WM_SIZE` | 更新 `view`、重算 `cols`/`content_h`、钳制 `scroll`、重设滚动条、整帧重绘 |
| `WM_PAINT` | `buffer.acquire` → `paint::draw_frame(&mut state, mem, &client)` → `BitBlt` |
| `WM_DESTROY` | `SetWindowLongPtrW(GWLP_USERDATA, 0)`；`drop(Box::from_raw(ptr))`（`BackBuffer::drop` 释放 GDI） |

**Delete 键的两条路径统一**：卡片控件只发 `CARD_NOTIFY_ACTIVATE`（Enter / 双击）与 `CARD_NOTIFY_SELECT`；**`VK_DELETE` 由父窗口处理**——控件在 `WM_KEYDOWN` 命中 `VK_DELETE` 时直接 `SendMessage(parent, WM_COMMAND, (CARD_NOTIFY_DELETE << 16) | ID_CARDS, …)`，新增第三个通知码 `CARD_NOTIFY_DELETE = 3`。父窗口调 `delete_layout()`（走既有二次确认）。

> 即通知码共 3 个：`SELECT = 1`、`ACTIVATE = 2`、`DELETE = 3`。

### 5.4 父窗口处理（`editor_commands.rs::on_command` 新分支）

```rust
if id == ID_CARDS {
    match code {
        CARD_NOTIFY_SELECT => { let i = cards::selected(self.cards); self.on_card_selected(i); }   // → select_index
        CARD_NOTIFY_ACTIVATE => self.on_card_activate(),   // 模板卡→新建；自定义卡→套用
        CARD_NOTIFY_DELETE => self.delete_layout(),
        _ => {}
    }
}
```

- `on_card_activate()`：`let idx = cards::cursor(self.cards)?`；`idx < tpl_count` → `add_layout_from_template(idx)`；否则先 `select_index(idx - tpl_count)` 再 `apply_selected()`。
- `on_card_selected(abs)`：`abs >= tpl_count` → `select_index(abs - tpl_count)`；否则忽略（模板卡不改变编辑对象）。
- `select_index(i)` 末尾追加 `cards::set_selected(self.cards, Some(tpl_count + i))`（幂等、无通知）。
- `clear_fields()` 追加 `cards::set_selected(self.cards, None)`（无布局可编辑时不留残框）。

### 5.5 与现有 `SysListView32` 的迁移策略

**结论：完全替换，不保留 `LISTBOX`。**

| 旧接口 | 去向 |
|---|---|
| `Editor.list: HWND` / `list_label: HWND` | 删字段，换 `Editor.cards: HWND` |
| `ID_LIST: usize = 1001` | 删除常量（不保留别名，避免两套 id 并存） |
| `layout_text()`（拼 `名称 [Grid] [H 默认]` 文本） | 删除；信息改为卡片名称 + 徽标 + 缩略图 |
| `reload_layouts(keep)`（`editor_commands.rs:78-107`） | 整体搬到 `editor_cards_sync.rs`，**函数名与签名不变**（`(&mut self, keep: Option<usize>)`）——所有 6 处调用点（`canvas_ui:164,170`、`ops:23,52,87`、`save:70`、`grid_ui→save_cell_map`）**零改动** |
| `select_uuid(uuid)`（`ops:110-120`） | 保留，去掉 `LB_SETCURSEL`，改由 `select_index` 里的 `set_selected` 同步 |
| `editor_probe*.rs` | 探针**不依赖任何列表控件**（只调 `data::*`、`preview::*` 等纯函数，`editor_probe.rs:112-157`），替换后无需兼容层；新增校验只调 `editor_cards_geom`/`editor_thumbs` 纯函数 |

---

## 6. 缩略图绘制规格

### 6.1 几何来源（`editor_thumbs.rs`，纯函数）

```rust
/// 布局 → 归一化分区（0..1）。直接复用预览同一套几何（含间距）。
pub(crate) fn zones_of(layout: &EditorLayout, work: &TargetMonitor) -> Vec<ZoneRect>;
/// 模板下标 → 归一化分区（均匀 ROWS×COLS 网格，等价于用该模板新建后的形状）。
pub(crate) fn template_zones(index: usize) -> Vec<ZoneRect>;
/// 归一化分区 → 卡片缩略图框内的像素矩形（线性映射，1px 最小尺寸）。
pub(crate) fn fit(zones: &[ZoneRect], bounds: RECT) -> Vec<RECT>;
```

- `zones_of`：调 `preview::preview_zones(layout, work)`（`editor_preview.rs:56-75`）取 `Vec<PixelZone>`，把 `rect` 各边除以 `work.work_w / work.work_h`（`<=0` 时用 `1`）得到 0..1 的 `ZoneRect`。**这样缩略图与右侧大预览、与本体覆盖层是同一套几何**——网格合并（`cell_map`）、画布参考坐标、间距全都自动一致，符合登记口径「基于现有 `preview_zones`」。
- `template_zones`：`zone_geometry::zones_from_grid(&equal_percent(rows), &equal_percent(cols), &cell_map(rows, cols))`，行列取自 `editor_templates::get(index)`（`editor_templates.rs:44-46,49-65`）。全 6 个模板都生成 `rows×cols` 个分区。
- `fit`：`x' = left + round(z.left * w)` 等线性映射，宽高 `max(1, …)`；`bounds` 退化（宽或高 ≤0）直接返回空。
- 归一化后**不额外加间距**：间距已由 `preview_zones` 折进 `rect`；缩略图只做整体缩放。
- 编号：**不画**（与上游小尺寸预览一致，`LayoutPreview.xaml.cs:191-251` 只画 Border）。

### 6.2 绘制（`editor_cards_paint.rs`）

单张卡片按顺序：

1. **卡底**：`FillRect(card, COLOR_WINDOW)`（浅色卡面，与 `ui_about_paint.rs:99` 同风格；圆角留待 §14.3）。
2. **缩略图底**：`FillRect(thumb, preview::BG_COLOR)`（`0x00181818`，与大预览同底色，「缩略图=预览的小号版本」）。
3. **分区**：`thumbs::fit(zones, thumb)` → 每个矩形 `FillRect(style.zone_color)` + `FrameRect(style.border_color)`；矩形数 0 时只留底色（不崩）。
4. **名称**：`font_bold` + `DrawTextW(DT_LEFT|DT_VCENTER|DT_SINGLELINE|DT_END_ELLIPSIS)`，颜色 `COLOR_WINDOWTEXT`；超长省略（对齐上游 `TextTrimming=CharacterEllipsis`）。
5. **徽标**（`badge = Some(key)`）：`font`（常规）+ `DrawTextW(DT_RIGHT|DT_VCENTER|DT_SINGLELINE)`，颜色 `COLOR_GRAYTEXT`，内容 `i18n::t(key)`（`editor_default_tag_h/_v`）。
6. **边框**（优先级从高到低，只画一种）：
   - 选中（`selected == Some(i)`）：2px 强调色 —— `GetSysColor(COLOR_HIGHLIGHT)`，用「外框 + 内缩 1px 再框一次」（同 `editor_preview.rs:171-187` 的画法，避免建笔）；
   - 悬停（`hover == Some(i)`）：1px `COLOR_GRAYTEXT`；
   - 常态：1px `COLOR_3DLIGHT`（照 `ui_about_paint.rs:103`）。
7. **焦点框**（`focused && cursor == Some(i)`）：`DrawFocusRect(card_rect)`（系统虚线，XOR 语义，与边框不冲突）。
8. **段标题**（`SEC_HEAD` 高）：`font_bold`，左对齐，内容 `i18n::t("editor_templates")` / `i18n::t("editor_layouts")`；底部 1px 分隔线（`COLOR_3DLIGHT`）。
9. **空状态**（`custom == 0`）：自定义段内画一行 `i18n::t("editor_no_layouts")`，`COLOR_GRAYTEXT`，左缩进 8（对齐上游 `No_Custom_Layouts_Message`，`MainWindow.xaml:255-263` 的图标本地不画）。
10. 除卡片矩形外，整帧先 `FillRect(client, COLOR_BTNFACE)`（与主窗底色一致）。

### 6.3 一致性与边界

| 场景 | 行为 |
|---|---|
| 网格布局（含合并单元 `cell_map` 重复 id） | `zones_from_grid` 已把同 id 合并成一个分区 → 缩略图分区数与右侧预览一致 |
| 画布布局（`zones` + `ref-width/height`） | `canvas::preview_zones` 换算后归一化；`ref` 缺失时 `canvas::parse` 已回退为分区外延（`editor_canvas.rs:57-60`） |
| 网格布局但 `info` 不合法（`grid: None`） | `preview_zones` 走 `zones::zones_for` 回退默认形状；缩略图同样得到结果，不 panic |
| 画布 1 个分区 / 0 个分区 | `fit` 返回 1 / 0 个矩形；0 个只画底色 |
| 极窄卡片（缩到 1 列） | 缩略图框仍 ≥40px 宽；`fit` 每边 `max(1, …)` |
| 间距 400（上限） | 归一化矩形可能退化到 0 宽 → `fit` 保底 1px |

---

## 7. 条目数据与写回（全部走既有写层）

| 动作 | 入口 | 调用链 | 写盘层 |
|---|---|---|---|
| 模板卡单击 / Enter | `CARD_NOTIFY_ACTIVATE` → `add_layout_from_template(idx)` | `data::add_layout_from(idx, &next_default_name())` → 成功则 `reload_layouts(None)`（内部按 uuid 选中新卡）→ 状态 `editor_added` | `editor_data_ops.rs:65` → `editor_data_new.rs:19` → `store::write_verified` |
| 底部「新建」按钮 | `ID_NEW` → `add_layout_from_template(0)` | 同上（等价于第 1 张模板卡） | 同上 |
| 双击/Enter 套用 | `apply_selected()` | 见下 | `applied::apply_layout` |
| 删除（按钮或 Delete 键） | `delete_layout()`（沿用 `ops:32-57`） | 二次确认 → `data::delete_layout(uuid)` → 相邻项选取 | `editor_data_ops.rs:100`（连带 `prune_applied`/`clear_referencing`/`layout_hotkeys::prune_in`） |
| 设为默认 | `defaults_menu()`（沿用 `ops:60-92`） | `data::set_default/reset_default` | `editor_data_default.rs` |
| 改名 / 改间距 / 热键 | `save()`（沿用 `editor_commands_save.rs:22-72`） | `data::save_edit` + `layout_hotkeys::set` | 同上 |

**`apply_selected()`（新，在 `editor_cards_sync.rs`）**

```rust
pub(super) fn apply_selected(&mut self) {
    let Some(index) = self.selected else { return; };
    let Some(layout) = self.layouts.get(index).cloned() else { return; };
    let Some(monitor) = super::params::find_monitor(&self.target) else {
        self.set_status(i18n::t("editor_no_monitor"));      // 回退：参数文件缺失/显示器已拔出
        return;
    };
    let views = crate::layout_parse::custom_views(&[]);      // 从配置重读，保证 apply_type/geometry 与设置面板一致
    let Some(view) = views.iter().find(|v| v.uuid.eq_ignore_ascii_case(&layout.uuid)) else {
        self.set_status(&i18n::tf("editor_apply_failed", &[&layout.uuid]));
        return;
    };
    match crate::applied::apply_layout(view, &monitor) {
        Ok(_) => self.set_status(&i18n::tf("editor_applied_to", &[&monitor.label()])),
        Err(err) => self.set_status(&i18n::tf("editor_apply_failed", &[&err])),
    }
}
```

- **为什么从配置重读 `LayoutView`**：`LayoutView` 的 `apply_type`（必须为 `custom`）与 `geometry` 由 `layout_parse` 统一生成（`layout_parse.rs:38-84`），与设置面板「套用到所选显示器」写出的条目结构保持一致；用内存结构手拼会漏字段。
- **目标显示器解析**（`editor_params.rs` 新增，纯函数便于单测）：
  ```rust
  pub(crate) fn match_monitor(target: &TargetMonitor, list: &[Monitor]) -> Option<Monitor>;
  pub(crate) fn find_monitor(target: &TargetMonitor) -> Option<Monitor>; // = match_monitor(target, &layout_apply::current_monitors())
  ```
  匹配键：`(monitor 名, monitor-number)`，均取自 `editor-parameters.json` 的 `is-selected` 项（本体写入字段见 `fzcore/editor.rs:32-53`：`monitor`、`monitor-number`）。`name` 为空（文件缺失/损坏 → `TargetMonitor::default()`）直接 `None`。
- **失败处理**：全部走状态栏文案，不弹模态、不 panic；`apply_layout` 内部已有 `.bak` + 校验失败回滚（`applied.rs:1-6`）。
- **不写 `custom-layouts.json`**：套用不改布局定义。

---

## 8. `WM_DPICHANGED` 补全

### 8.1 现状缺陷

`editor_ui_run.rs:45` 只在创建窗口时 `p::dpi_of(hwnd)` 取一次 DPI，`Editor.scale` 与 `font` 此后再不更新；主窗口过程（`editor_ui.rs:74-112`）**没有处理 `WM_DPICHANGED`**——把编辑器窗口拖到另一块不同缩放的显示器上，控件尺寸与字体都不跟随。

### 8.2 处理流程（`editor_ui_layout.rs::on_dpi_changed`）

```
WM_DPICHANGED(wparam, lparam)
  dpi    = LOWORD(wparam)                       // 新 DPI
  scale  = dpi / 96.0                           // self.scale
  font      = p::font("Microsoft YaHei UI", 9.0, dpi, false)   // 旧 HFONT DeleteObject
  font_bold = p::font("Microsoft YaHei UI", 9.0, dpi, true)    // 同上
  p::set_font(...) 逐个作用于 name_label / spacing_label / monitor_label / status /
                   name_edit / spacing_edit / hotkey_label / hotkey_edit / 5 个按钮 / preview_label
  cards::set_font(self.cards, font, font_bold); cards::set_scale(self.cards, self.scale);
  self.layout();                                // 重排全部子窗口（含 cards 的 SetWindowPos）
  suggested = *(lparam as *const RECT)          // 系统建议的新窗口矩形
  if suggested.right > suggested.left && suggested.bottom > suggested.top {
      SetWindowPos(hwnd, None, suggested.left, suggested.top, w, h, SWP_NOZORDER|SWP_NOACTIVATE);
  }
  self.redraw_all();
```

- 守卫：`dpi == 0` 直接返回；`suggested` 退化时不 `SetWindowPos`。
- 顺序要点：**先换字体再 `layout()`**（`layout()` 里按新 `scale` 算尺寸），**先 `layout()` 再 `SetWindowPos`**（后者触发 `WM_SIZE` → 再 `layout()` 一次，幂等）。
- 卡片控件内部 `set_scale` 负责：`cols` 重算、`content_h` 重算、`scroll` 钳制、重设滚动条、整帧重绘（`BackBuffer` 尺寸随 `acquire` 自动重建）。

### 8.3 初始尺寸的工作区钳制（T05 一并做）

`editor_ui_run.rs:79-91` 现在是「按 DPI 缩放 720×500 并居中」，不判工作区。新默认 940×640 在 1366×768@150% 下会超出工作区（940×1.5=1410 > 1366）。
**做法**（不改 `ui_*`，公开范围限制；照 `ui_open_size.rs:11-38` 的思路在编辑器侧写一份）：

```rust
// editor_ui_layout.rs
pub(super) fn initial_rect(dpi: u32) -> (i32, i32, i32, i32);
// desired = (940*scale, 640*scale)；SystemParametersInfoW(SPI_GETWORKAREA) 取工作区；
// width = min(desired_w, work_w)；height = min(desired_h, work_h - 16*scale).max(460*scale)；
// 居中；SPI 失败时退回 GetSystemMetrics(SM_CXSCREEN/SM_CYSCREEN)
```
`WM_GETMINMAXINFO` 的最小值仍是 `820×460`（用户手动缩不放任更小）；程序化初值可小于最小跟踪尺寸（与设置面板 660×700 / 最小 480×320 的同一取舍）。

---

## 9. i18n（四语言各 200 行硬顶）

`src/i18n/{zh_cn,zh_tw,en,ja}.rs` 当前**各恰 200 行**（含头部与 `];` 结尾），块内 `#[rustfmt::skip]`（`en.rs:3`），所以「一行多键」不会被 rustfmt 拆回去。`i18n/tests.rs:46-67` 校验四语言键集完全一致、无空值、无重复。

### 9.1 新增 5 键（四语言文案定稿）

| 键 | zh_cn | zh_tw（台湾用语） | en | ja |
|---|---|---|---|---|
| `editor_templates` | 模板 | 範本 | Templates | テンプレート |
| `editor_cards_hint` | 单击模板卡新建布局；单击选中，双击套用到当前显示器；方向键选择，Enter 套用，Delete 删除 | 點擊範本卡新增配置；點擊選取，雙擊套用至目前顯示器；方向鍵選擇，Enter 套用，Delete 刪除 | Click a template to create a layout; click to select, double-click to apply to this monitor; arrow keys move, Enter applies, Delete removes | テンプレートをクリックしてレイアウトを作成。クリックで選択、ダブルクリックで適用、矢印キーで移動、Enter で適用、Delete で削除 |
| `editor_applied_to` | 已套用到 {0} | 已套用至 {0} | Applied to {0} | {0} に適用しました |
| `editor_apply_failed` | 套用失败：{0} | 套用失敗：{0} | Apply failed: {0} | 適用に失敗：{0} |
| `editor_no_monitor` | 无法套用：未找到目标显示器（请从托盘或热键打开编辑器） | 無法套用：找不到目標顯示器（請從系統匣或快速鍵開啟編輯器） | Cannot apply: target monitor not found; open the editor from the tray or the hotkey | 適用できません：対象モニターが見つかりません（トレイまたはホットキーから開いてください） |

注：三年語境下的 `{0}` 占位由 `i18n::tf` 填充（`editor_applied_to` 只含一个占位）。

### 9.2 腾出行数（每文件 5 行；逐文件按现状行位给精确动作）

| 文件 | 现状 | 动作（合并相邻同类键，`#[rustfmt::skip]` 保证不被拆回） |
|---|---|---|
| `en.rs` | `editor_tpl_*` 占 `:173-178` 六行 | 把 6 个 `editor_tpl_*` 合并成 **2 行**（3 键/行，沿 `editor_defaults` `:186` 一行 11 键的风格）→ 腾 4 行；再合并 `editor_kind_grid`+`editor_kind_canvas`（`:163-164`）→ 腾 1 行。合计 5 ✔ |
| `ja.rs` | 同 en（`:173-178` 六行、`:163-164` 两行） | 同上：6→2 行 + kind 两行合一 = 腾 5 ✔ |
| `zh_tw.rs` | 同 en（`:173-178`、`:163-164`） | 同上 ✔ |
| `zh_cn.rs` | `editor_tpl_*` **已合并在 `:184` 一行** | 改腾其它 5 处：`editor_title`+`editor_layouts`（`:158-159`）、`editor_preview`+`editor_name`（`:160-161`）、`editor_kind_grid`+`editor_kind_canvas`（`:174-175`）、`editor_new`+`editor_delete`（`:176-177`）、`editor_saved`+`editor_save_failed`（`:168-169`）→ 腾 5 ✔ |

新键插在 `editor_defaults`（en `:186`）之后、`tab_about` 之前（编辑器词条区末尾），四语言**同一相对位置**便于 diff 与后续维护。

### 9.3 需要同步改文案的既有键（不改键名）

| 键 | 现状 zh_cn | 新 zh_cn | 理由 |
|---|---|---|---|
| `editor_no_layouts` | 没有自定义布局，点击「新建」创建一个 | 没有自定义布局，点击模板卡或「新建」创建一个 | 模板卡片成为主入口（`editor_template_menu.rs` 被删） |
| `editor_layouts` | 自定义布局 | 保持不变（用作自定义段标题） | — |

### 9.4 守卫测试

`src/i18n/tests.rs` 增 1 个测试（照 `elevated_warning_keys_present_in_all_languages` `:69-82` 的写法）：断言 5 个新键在四语言里都非空且不等于键名；并顺带断言 `zh_tw` 的 `editor_templates == "範本"`（台湾用语）。**不加「四文件行数 ≤200」的断言**（行数是硬约束但已有 CI 门禁 `wc -l` 口径，不塞进单测）。

---

## 10. 文件清单与拆分计划（单文件 ≤200 行硬顶）

### 10.1 新增（10 个）

| 文件 | 预估行数 | 职责 | 关键导出 |
|---|---|---|---|
| `src/editor_cards_geom.rs` | ~140 | 纯几何：列数/内容高/卡片矩形/命中/键盘导航/滚动钳制 | `cols_for`、`content_height`、`card_rects`、`hit`、`next_index`、`ensure_visible`、`clamp_scroll` |
| `src/editor_cards_geom_tests.rs` | ~110 | 上者单测（约 8 项） | — |
| `src/editor_thumbs.rs` | ~110 | 缩略图几何：归一化分区 + 适配 | `zones_of`、`template_zones`、`fit` |
| `src/editor_thumbs_tests.rs` | ~90 | 上者单测（约 6 项） | — |
| `src/editor_cards.rs` | ~185 | `CardItem`/`CardGridState`、窗口过程、对外 API、类注册 | `register`、`create`、`set_items`、`set_selected`、`select`、`cursor`、`items_len`、`set_scale`、`set_font`、`set_style`、`focus` |
| `src/editor_cards_paint.rs` | ~165 | 卡片整帧绘制（卡底/缩略图/名称/徽标/边框/焦点/段标题/空状态） | `draw_frame` |
| `src/editor_cards_sync.rs` | ~160 | 主窗口侧同步：建卡项、重建、选中、模板新建、套用、卡片命令分派 | `rebuild_cards`、`reload_layouts`（同名迁移）、`add_layout_from_template`、`apply_selected`、`on_cards_command` |
| `src/editor_ui_layout.rs` | ~150 | 窗口布局纯函数 + 落位、`on_dpi_changed`、`initial_rect` | `layout`、`on_dpi_changed`、`initial_rect` |
| `src/editor_probe_cards.rs` | ~120 | 探针卡片校验（几何/缩略图/模板新建，无写盘） | `check(dir)` |
| `src/editor_params_tests.rs` | ~60 | `match_monitor` / 身份解析单测（约 3 项） | — |

> 上表 10 个（其中 4 个测试文件），代码文件 6 个 + 探针 1 个。

### 10.2 修改（11 个）

| 文件 | 现状行数 | 改动 | 预估行数 |
|---|---|---|---|
| `src/editor.rs` | 70 | 8 条 `#[path]` 声明；删 `template_menu` 两条 | ~84 |
| `src/editor_ui.rs` | 118 | 删 `list`/`list_label`，加 `cards`/`font_bold`/`ID_CARDS`；最小尺寸；`WM_DPICHANGED` 分支 | ~132 |
| `src/editor_ui_controls.rs` | **199** | 移出 `layout()`；删 LISTBOX/标签；建 cards 控件；`register` 追加卡片类注册（若放这里） | ~95 |
| `src/editor_ui_run.rs` | 108 | 窗口 940×640 + `initial_rect`；`Editor` 字面量；`SetFocus(cards)`；消息循环加 `IsDialogMessageW` | ~118 |
| `src/editor_commands.rs` | 145 | 删 `layout_text`/`LB_*`/`reload_layouts` 主体；`on_command` 增 `ID_CARDS` 分支；`select_index`/`clear_fields` 同步 cards | ~80 |
| `src/editor_commands_ops.rs` | 135 | `add_layout` 改调模板新建；`select_uuid` 去 `LB_SETCURSEL` | ~120 |
| `src/editor_paint.rs` | 73 | 仅 `draw_frame` 里去掉「无选中」以外的列表相关假设（如有），预计无实质改动 | ~73 |
| `src/editor_params.rs` | 64 | `TargetMonitor` +2 字段；`match_monitor`/`find_monitor`；解析 `monitor`/`monitor-number` | ~95 |
| `src/editor_probe.rs` | 174 | `run()` 追加 `cards::check(&dir)`；`mod cards;` 声明 | ~180 |
| `src/editor_probe_checks.rs` | 186 | `probe_target()` 补 `name`/`number` 字段（`TargetMonitor` 字面量） | ~190 |
| `src/i18n/{en,ja,zh_cn,zh_tw}.rs` + `tests.rs` | 200×4 / 94 | +5 键、腾 5 行；`tests.rs` +1 测试 | 200×4 / ~104 |
| `scripts/probe-t39.ps1` | 136 | `$expectedProbes` +1、SUMMARY 6→7 | ~140 |

### 10.3 删除（1 个）

- `src/editor_template_menu.rs`（45 行）——模板弹出菜单被模板卡片取代，且 `editor.rs:43-44` 的 mod 声明同时删除（否则编译器报未使用模块）。

### 10.4 触及的边界文件（行数预警）

| 文件 | 现状 | 结论 |
|---|---|---|
| `editor_ui_controls.rs` | 199 | **必须先抽 `editor_ui_layout.rs`**（否则必超） |
| `editor_preview.rs` | 199 | **一行都不加**（缩略图逻辑全在新 `editor_thumbs.rs`，只调用其公开函数） |
| `editor_probe_checks.rs` | 186 | 只加 2 个字段字面量（+2~4 行）；新校验放 `editor_probe_cards.rs` |
| `editor_probe_edits.rs` | 187 | **不动** |
| `editor_grid_ui.rs` 181 / `editor_canvas_ui.rs` 175 / `editor_hotkey.rs` 183 | 边界 | **不动** |
| `i18n/*.rs` | 200（硬顶） | 新增键必须同批腾行，`cargo fmt` 后再 `wc -l` 复核（`#[rustfmt::skip]` 下不会被拆行） |

---

## 11. 数据结构与接口（classDiagram）

```mermaid
classDiagram
    class Editor {
        +hwnd: HWND
        +cards: HWND
        +preview_rect: RECT
        +name_edit: HWND
        +spacing_edit: HWND
        +hotkey_edit: HWND
        +status: HWND
        +layouts: Vec~EditorLayout~
        +selected: Option~usize~
        +target: TargetMonitor
        +scale: f32
        +font: HFONT
        +font_bold: HFONT
        +style: ZoneStyle
        +buffer: BackBuffer
        +build(inst)
        +layout()
        +on_command(hwnd, wparam)
        +on_cards_command(code)
        +select_index(i)
        +clear_fields()
    }
    class CardItem {
        +title: String
        +badge: Option~str~
        +zones: Vec~ZoneRect~
    }
    class CardGridState {
        +items: Vec~CardItem~
        +template_count: usize
        +cursor: Option~usize~
        +selected: Option~usize~
        +hover: Option~usize~
        +scroll: i32
        +cols: usize
        +view: RECT
        +scale: f32
        +font: HFONT
        +font_bold: HFONT
        +style: ZoneStyle
        +focused: bool
        +buffer: BackBuffer
    }
    class cards_api {
        +register(inst) bool
        +create(parent, id) HWND
        +set_items(hwnd, items, template_count)
        +set_selected(hwnd, sel)
        +select(hwnd) Option~usize~
        +cursor(hwnd) Option~usize~
        +set_scale(hwnd, scale)
        +set_font(hwnd, font, font_bold)
        +set_style(hwnd, style)
        +focus(hwnd)
    }
    class geom {
        +cols_for(view_w, scale) usize
        +content_height(tpl, custom, cols, scale) i32
        +card_rects(tpl, custom, cols, scale) Vec~RECT~
        +hit(rects, pt, scroll) Option~usize~
        +next_index(cur, len, key, cols) Option~usize~
        +ensure_visible(rc, scroll, view_h) i32
        +clamp_scroll(scroll, content_h, view_h) i32
    }
    class thumbs {
        +zones_of(layout, work) Vec~ZoneRect~
        +template_zones(index) Vec~ZoneRect~
        +fit(zones, bounds) Vec~RECT~
    }
    class cards_paint {
        +draw_frame(state, hdc, client)
    }
    class sync_mod {
        +rebuild_cards(keep)
        +reload_layouts(keep)
        +add_layout_from_template(idx)
        +apply_selected()
        +on_cards_command(code)
    }
    class params {
        +TargetMonitor: label, work_w, work_h, name, number
        +load_target() TargetMonitor
        +match_monitor(target, list) Option~Monitor~
        +find_monitor(target) Option~Monitor~
    }
    class Applied {
        +apply_layout(view, monitor) Result~String~
    }
    class Data {
        +load_layouts() Result~Vec~
        +add_layout_from(template, name) Result~EditorLayout~
        +delete_layout(uuid) Result~
        +save_edit(uuid, name, spacing) Result~
        +default_uuids() (Option~String~, Option~String~)
    }
    Editor --> CardGridState : 持有 cards HWND
    Editor --> sync_mod : impl Editor
    CardGridState --> CardItem : items
    CardGridState --> BackBuffer : buffer
    cards_api ..> CardGridState : GWLP_USERDATA
    cards_paint ..> thumbs : 缩略图矩形
    cards_paint ..> CardGridState : 读取
    sync_mod ..> cards_api : 推数据
    sync_mod ..> thumbs : 算 zones
    sync_mod ..> Data : 新建/删除/改名
    sync_mod ..> Applied : 套用
    sync_mod ..> params : 目标显示器
    geom ..> CardGridState : 纯函数算排布
```

---

## 12. 程序调用流程（sequenceDiagram）

### 12.1 打开编辑器 → 建卡 → 首屏

```mermaid
sequenceDiagram
    participant Run as editor_ui_run::run
    participant UI as editor_ui.rs (editor_proc)
    participant Ctl as editor_ui_controls::build
    participant Card as editor_cards (FZCardGrid)
    participant Sync as editor_cards_sync
    participant Data as editor_data::load_layouts
    participant Th as editor_thumbs
    Run->>Run: GetModuleHandleW / controls::register(含 cards::register)
    Run->>UI: CreateWindowExW(940x640) + GWLP_USERDATA(Editor)
    Run->>Ctl: form.build(inst)
    Ctl->>Card: cards::create(hwnd, ID_CARDS)
    Ctl->>Sync: reload_layouts(None)
    Sync->>Data: load_layouts()
    Data-->>Sync: Vec<EditorLayout>
    Sync->>Th: template_zones(0..5) / zones_of(layout, target)
    Th-->>Sync: Vec<ZoneRect>
    Sync->>Card: set_items([模板卡x6] ++ [自定义卡xn], template_count=6)
    Card->>Card: 重算 cols/content_h/滚动条
    Sync->>Card: set_selected(Some(6+0))
    Card->>Card: ensure_visible + InvalidateRect
    Sync->>UI: select_index(0) -> 填字段/状态/redraw_preview
    Run->>Card: cards::focus(cards) / SetFocus
    Run->>Run: GetMessage 循环(Translate + IsDialogMessageW + Dispatch)
```

### 12.2 单击选中 / 键盘移动

```mermaid
sequenceDiagram
    participant U as 用户
    participant Card as editor_cards
    participant UI as editor_proc -> on_command
    participant Sync as editor_cards_sync
    participant Pv as editor_paint
    U->>Card: WM_LBUTTONDOWN（自定义卡 i）
    Card->>Card: SetFocus + hit() + cursor/selected 更新 + 重绘
    Card->>UI: WM_COMMAND(ID_CARDS, CARD_NOTIFY_SELECT)
    UI->>Sync: on_cards_command(SELECT)
    Sync->>Sync: select_index(i - 6)
    Sync->>Card: set_selected(Some(i))  // 无通知，避免回路
    Sync->>Pv: redraw_preview()
    U->>Card: WM_KEYDOWN(VK_DOWN)
    Card->>Card: geom::next_index(cursor, len, DOWN, cols) + ensure_visible + 重绘
    Card->>UI: WM_COMMAND(ID_CARDS, CARD_NOTIFY_SELECT)
    UI->>Sync: on_cards_command(SELECT) → select_index
```

### 12.3 双击套用 / 模板卡新建 / DPI 变更

```mermaid
sequenceDiagram
    participant U as 用户
    participant Card as editor_cards
    participant Sync as editor_cards_sync
    participant P as editor_params
    participant A as applied::apply_layout
    participant D as editor_data_ops
    participant Lay as editor_ui_layout

    U->>Card: WM_LBUTTONDBLCLK（自定义卡）
    Card->>Sync: WM_COMMAND(ACTIVATE)
    Sync->>P: find_monitor(target)
    P-->>Sync: Option<Monitor>
    Sync->>A: apply_layout(&LayoutView, &Monitor)
    A-->>Sync: Result<String>
    Sync->>Sync: set_status(editor_applied_to / editor_apply_failed / editor_no_monitor)

    U->>Card: 单击模板卡 j
    Card->>Sync: WM_COMMAND(ACTIVATE, cursor=j)
    Sync->>D: add_layout_from(j, next_default_name())
    D-->>Sync: EditorLayout(uuid)
    Sync->>Sync: reload_layouts(None) → 按 uuid 选中新卡 + status(editor_added)

    U->>Card: （把窗口拖到另一 DPI 显示器）
    Card->>Lay: WM_DPICHANGED（主窗口过程转发）
    Lay->>Lay: 重建 font/font_bold + 逐个 set_font
    Lay->>Card: set_font + set_scale（重算 cols/content_h/滚动）
    Lay->>Lay: layout() → SetWindowPos(建议矩形) → redraw_all()
```

---

## 13. 探针扩展与断言口径

`scripts/probe-t39.ps1` 现在按白名单断言 6 条 `PROBE PASS <name>:` + `PROBE SUMMARY: 6 passed, 0 failed`（`:101-125`）。新增 **1 条**（`editor_probe_cards.rs::check(dir) -> ProbeResult`）：

- **name**：`编辑器卡片网格与缩略图`
- **校验内容**（**全部纯函数，不写盘**，避免破坏脚本里 `.bak == $fixtureBefore` 与「保存写回已落盘」的既有断言）：
  1. `geom::card_rects(6, 0, cols, scale)` / `(6, 3, cols, scale)` 在 `view=416×(433/600)` × `scale=1.0/1.25/1.5`：数量 == `6+custom`；两两不重叠；全部落在 `[0, content_h)` 内。
  2. `geom::hit(rects, 每张卡中心, 0)` 逐个回该下标；`hit(rects, (-1,-1), 0) == None`。
  3. `geom::next_index(0, 9, LEFT/RIGHT/UP/DOWN/HOME/END, 2)` 分别得 `None / 1 / None / 2 / 0 / 8`（上越界回 `None` 或自身，按实现契约断言）。
  4. `geom::ensure_visible` / `clamp_scroll`：滚出上方/下方时被拉回且不越过 `[0, max_scroll]`。
  5. `thumbs::zones_of(fixture 2×2 网格布局, probe_target())`：4 个归一化矩形，坐标 ∈ `[0,1]`，`left<right && top<bottom`。
  6. `thumbs::fit(zones, 172×92)`：4 个矩形全部在框内、互不重叠、面积 ≥1。
  7. `thumbs::template_zones(i)`（i=0..5）分区数 == `rows*cols`（`editor_templates::get(i)`）。
  8. `params::match_monitor`：用 fixture 的 `editor-parameters.json`（脚本已在 `$stage` 里放 `custom-layouts.json`/`applied-layouts.json`；**探针自建**一个临时子目录写参数文件，`load_target_in` 读取）→ 断言解析出 `monitor` 名与 `monitor-number`；给一串合成 `Monitor` 能匹配上；`name` 为空时返回 `None`。

`scripts/probe-t39.ps1` 同步改两处：
- `$expectedProbes` 数组追加 `'编辑器卡片网格与缩略图'`；
- 断言行 `'PROBE SUMMARY: 6 passed, 0 failed'` → `'PROBE SUMMARY: 7 passed, 0 failed'`（`:117`）。
- 其余断言（版本一致、`.bak`、写回落盘、真实配置未被改写、退出码 0）**不动**；`probe-t33.ps1`（13/13，本体侧）不受影响，只需回归确认仍通过。

---

## 14. 测试计划

### 14.1 纯逻辑单测（新增约 18 项）

| 文件 | 数量 | 断言要点 |
|---|---|---|
| `editor_cards_geom_tests.rs` | 8 | ① `cols_for`：view 416/（280 退 1 列）/640 × scale 1.0/1.25/1.5；② `content_height`：custom 0/1/2/5 单调增、公式精确值；③ `card_rects`：数量、无重叠、在 content 内、行优先顺序；④ `hit`：每张卡中心命中自身、卡外 1px 未命中、负 scroll 偏移换算；⑤ `next_index`：四向 + Home/End + 边界 + `None` 入口；⑥ `ensure_visible`：上/下/已可见/超界钳制；⑦ `clamp_scroll` 起止；⑧ 空列表（template_count=0, custom=0）不 panic |
| `editor_thumbs_tests.rs` | 6 | ① 2×2 网格 → 4 个归一化矩形，均在 0..1；② 合并单元（`cell_map` 同 id）→ 分区数减少且与 `zones_from_grid` 一致；③ 画布 2 分区 → 2 个矩形；④ `template_zones(0..5)` 计数 == rows×cols；⑤ `fit` 越界/退化 bounds/1px 保底/空输入；⑥ 间距>0 时矩形内缩（与 spacing=0 对比左边更大） |
| `editor_params_tests.rs` | 3 | ① `load_target_in` 从 fixture 解析 `label/work_w/work_h/name/number`；② `match_monitor` 按 (name, number) 命中、错号不命中；③ `name` 为空 → `None` |
| `src/i18n/tests.rs` | 1 | 5 个新键四语言非空且不等于键名；`zh_tw` 用词校验 |

### 14.2 必须回归的既有测试

- `editor_templates`（3 项，未改动）、`editor_preview_tests`（89 行，未改动）、`editor_backbuffer_tests`、`editor_data*_tests`、`editor_grid/canvas` 系列全绿。
- `i18n/tests.rs::all_languages_have_identical_complete_keys`（键数变化后仍须一致）。
- 全量：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`、`.\build.ps1 -NoRestart`、`scripts\probe-t39.ps1`（7/7）、`scripts\probe-t33.ps1`（13/13）。
- `src` 下无 >200 行文件（重点复核上表边界文件）。

### 14.3 可选的第二阶段美化（不在本批，登记备查）

- 并行会话的 `src/draw_util.rs`（未提交，提供 `FONT_FACE` / `dpi_scale` / `scaled` / `cached_font` / `round_rect_colors`）已在 `src/editor_ui_run.rs` 里用上（字体与 DPI 缩放）。若它最终入库，可把卡片绘制也切过去：圆角卡面（`RoundRect`，`CornerRadius=4` 对齐上游 `GridViewStyles.xaml`）、缓存笔刷不再每次现建现删。**本批不依赖它**（卡片绘制自建 pen/brush 即可），也**不修改它**；T03/T05 改 `editor_ui_run.rs` 时**保留**已接入的 `draw_util::` 调用。

### 14.4 留给 QA 的人工真机验收项（无法自动化）

1. 编辑器默认打开（940×640）：左侧模板段 6 张卡全可见、自定义段标题微露、右侧预览 488 宽正常。
2. 缩略图与右侧预览一致：2×2 / 2 列 / 3 行 / 3×3 模板卡，以及网格合并后的自定义卡、画布自定义卡（含 1 分区与多个分区）。
3. 单击自定义卡 → 蓝框跟随、名称/间距/热键字段与预览同步；单击模板卡 → 立刻多出一张新卡且被选中，状态栏「已新建」。
4. 双击自定义卡 → 状态栏「已套用到 <显示器 label>」；随后拖窗口验证本体已按新布局吸附（热加载）。
5. 键盘：方向键在卡片间移动（含跨段）、Home/End、Enter 套用、Space 套用、Delete 弹确认框、Tab 能跳到名称/间距/热键框再跳回。
6. 滚轮与滚动条：滚到底再滚回，选中卡自动跟随可见；无残影、无闪烁（拖动窗口边框时也不闪）。
7. DPI：窗口初始在 125%/150% 显示器上打开；把窗口拖到另一块不同缩放的显示器 ↔ 字体、卡片、缩略图、滚动位置全部跟随且清晰不糊。
8. 多显示器差异：在副屏打开编辑器（`use_cursorpos_editor_startupscreen` 开/关各一次）→ 预览与「已套用」对象正确。
9. 空状态：把自定义布局全部删除后，自定义段显示提示文案，卡片网格只剩 6 张模板卡，底部字段/删除/默认按钮灰显。
10. 浅色主题下卡片可读性（与 T-89 暗色面板并置时观感不突兀），并**重拍** `docs/` 里编辑器相关截图（既有 `docs/settings-*.png` 是 v2.0.75 旧图；编辑器截图同样过期）。

---

## 15. 任务分解（5 个任务，按依赖排序）

| ID | 任务名 | 源文件 | 依赖 | 优先级 | 验收点 |
|---|---|---|---|---|---|
| **T01** | 卡片几何与缩略图纯逻辑层 | `src/editor_cards_geom.rs`(新)、`src/editor_cards_geom_tests.rs`(新)、`src/editor_thumbs.rs`(新)、`src/editor_thumbs_tests.rs`(新)、`src/editor.rs`（mod 声明） | — | P0 | `cargo test --offline --locked` 新增 14 项全绿；四文件 ≤200 行；`clippy -D warnings` 零告警 |
| **T02** | 卡片控件（自绘窗口类 + 绘制） | `src/editor_cards.rs`(新)、`src/editor_cards_paint.rs`(新)、`src/editor_cards_geom.rs`（如需补 `pub(crate)` 可见性）、`src/w32.rs`（缺常量时补） | T01 | P0 | 类注册成功；控件可独立创建并响应输入；文件 ≤200 行；无 `unwrap/expect` 新增 |
| **T03** | 主窗口接入、交互与列表替换 | `src/editor_ui.rs`、`src/editor_ui_controls.rs`、`src/editor_ui_layout.rs`(新)、`src/editor_ui_run.rs`、`src/editor_paint.rs`、`src/editor_commands.rs`、`src/editor_commands_ops.rs`、`src/editor_cards_sync.rs`(新)、删 `src/editor_template_menu.rs` | T01、T02 | P0 | `cargo build` 通过；LISTBOX 与模板菜单彻底消失（全仓 `LB_`/`ID_LIST` 无引用）；单击/双击/键盘/滚轮/新建/删除/默认/保存全链路可用；`editor_ui_controls.rs` < 120 行 |
| **T04** | 双击套用、目标显示器解析、i18n 与探针 | `src/editor_params.rs`、`src/editor_params_tests.rs`(新)、`src/editor_cards_sync.rs`（`apply_selected`）、`src/editor_probe.rs`、`src/editor_probe_checks.rs`、`src/editor_probe_cards.rs`(新)、`src/i18n/{zh_cn,zh_tw,en,ja}.rs`、`src/i18n/tests.rs`、`scripts/probe-t39.ps1` | T01–T03 | P0 | 套用写入 `applied-layouts.json` 且状态栏正确；四语言各 200 行且键集一致；`probe-t39.ps1` 7 passed / 0 failed；`probe-t33.ps1` 13/13 回归 |
| **T05** | DPI 变更、初始尺寸钳制与版本/文档收尾 | `src/editor_ui_layout.rs`（`on_dpi_changed`、`initial_rect`）、`src/editor_ui.rs`（`WM_DPICHANGED` 分支）、`src/editor_ui_run.rs`（改用 `initial_rect`）、`Cargo.toml`、`Cargo.lock`、`app.manifest`、`CHANGELOG.md`、`docs/TASKS.md`、`docs/STATE.md` | T03（T04 可并行） | P1 | 拖动跨 DPI 显示器字体/尺寸/滚动跟随；最小版本号 +1（2.0.119→2.0.120）；全量门禁 + 两探针通过 |

**实现顺序说明**：T01 可独立编译与测试（不碰任何窗口代码），先把几何/缩略图钉死；T02 依赖 T01 的纯函数；T03 是唯一的大改（替换控件），做完即有肉眼可见的卡片界面；T04 把「双击套用」闭环并补齐 i18n/探针；T05 收 DPI 与版本文档。
**T03 与 T04 的界面态**：T03 完成后双击暂无动作（状态栏无提示），T04 补上套用；这样拆是为了让 `i18n` 与探针改动集中在最后一批、一次验收到位。

---

## 16. 共享知识（跨文件约定）

1. **ID 与通知码**：既有控件 id 1001–1009 不变；**新增 `ID_CARDS: usize = 1010`**；通知码 `CARD_NOTIFY_SELECT = 1`、`CARD_NOTIFY_ACTIVATE = 2`、`CARD_NOTIFY_DELETE = 3`，通过 `WM_COMMAND` 的 `HIWORD` 传（与 `LBN_SELCHANGE`/`BN_CLICKED` 同一套路），`LOWORD` 恒为 1010。
2. **度量常量**（逻辑 px，`px(v)=round(v*scale)`）：`CARD_W=188`、`CARD_H=128`、`CARD_GAP=8`、`SEC_HEAD=24`、`SEC_GAP=10`、`PAD=4`、`SB_W=16`、`EMPTY_H=52`；窗口默认 `940×640`、最小 `820×460`、卡片区宽 `416`。**所有常量只在 `editor_cards_geom.rs` / `editor_ui_layout.rs` 各定义一次**，别处引用不复制字面量。
3. **缩放唯一入口**：`scale` 由 `p::dpi_of(hwnd)/96.0` 得来，控件内一律 `(v as f32 * scale).round() as i32`（文件内定义私有 `px()` 闭包，照 `editor_ui_controls.rs:141-142`）。
4. **状态唯一持有**：`CardGridState` 只躺在卡片控件的 `GWLP_USERDATA`（`Box::into_raw`），`Editor` 只存 `cards: HWND`。跨模块读写一律走 `cards::*` 函数，**不要**在别处再复制一份 `items`/`selected`。
5. **方向约定**：`items` 绝对下标；模板卡 `[0, template_count)`；自定义卡 `[template_count, len)`。`selected` 恒为绝对下标或 `None`；`Editor.selected` 是布局下标（`abs - template_count`）。转换只在 `editor_cards_sync.rs` 里做。
6. **通知方向**：控件 → 父窗口只能用 `WM_COMMAND(ID_CARDS, code)`；父窗口 → 控件只用 `cards::set_*`，且 `set_selected` **不得**回发通知（§D4）。
7. **缩略图几何唯一来源**：`editor_thumbs::zones_of`（复用 `preview::preview_zones`）。**不得**在绘制里另行解析 `row_percent`/`canvas.zones`。
8. **写盘铁律**：`custom-layouts.json` 只经 `editor_data_ops.rs`；`applied-layouts.json` 只经 `crate::applied::apply_layout`。两处都已带 `.bak` + 临时文件 + 写后回读校验；编辑器内**禁止** `fs::write` 直接写配置。
9. **无 panic 约定**：新代码不用 `unwrap()/expect()/panic!`；字符串/坐标一律 `max(1)`/`clamp` 兜底；`GetWindowLongPtrW` 取到空指针时 `DefWindowProcW` 直通（照 `editor_ui.rs:69-72`）。
10. **模态**：任何 `MessageBox`/`TrackPopupMenu` 前必须 `crate::reentry::ModalGuard::enter()`（`editor_commands_ops.rs:124-135` 已有先例）。
11. **i18n**：新键只加在 4 个 `i18n/*.rs` 的编辑器词条区同位置；`#[rustfmt::skip]` 下可多键一行，但**同批必须腾出等量行**，落盘后 `wc -l` 复核每文件 == 200。
12. **`WM_DPICHANGED`**：只在主窗口过程处理（子控件跟随父窗口 `set_font/set_scale`），不要在卡片控件里自己处理 DPI 消息。

---

## 17. 待明确与风险

| 编号 | 事项 | 状态 / 我的建议 |
|---|---|---|
| **Q-1** | 单击模板卡**立刻新建**（我的方案，对齐「卡片即操作」）vs **双击/Enter 才新建**（防误触写盘） | 建议立刻新建（上游单击即生效的即时性 + 新卡立刻被选中、删除一步可回收）。若担心误触，改一个分支即可（`WM_LBUTTONDOWN` 命中模板卡只设 `cursor` 不发 `ACTIVATE`），**请主理人确认** |
| **Q-2** | **显示器卡片条不在本批**（`docs/TASKS.md:11` 未登记）。纳入需要：`editor_params` 解析全部 `monitors[]`、顶部横排卡片（建议几何：整宽、高 68、卡宽按 `120..180` 倍率、`Margin=8`，照 `MonitorViewModel.cs:14-15,45-47`）、点击切目标显示器、卡面「已套用」状态取 `layout_parse::applied_labels()` 的 `"{monitor} #{n}"` 与当前显示器比对、双写路径回归探针 | 建议留作 **T-88c-2**；本批把 `TargetMonitor` 的身份字段与 `match_monitor` 先埋好（T04 已含），下批直接接显示器条 + 卡面「已套用」框（同时恢复上游的蓝框语义） |
| **Q-3** | 「已套用」状态标记本批**不做**（蓝框只表示选中） | 见 §1.7；如主理人要求本批就显示，需 1 个新 i18n 键 + 每张卡一次 `applied_labels()` 比对（成本约 +40 行），建议随 Q-2 一起做 |
| Q-4 | `editor_templates.rs` 是否也要像上游一样扩成 6 个「非均匀」模板（无布局/焦点/优先网格） | **不做**：`docs/TASKS.md:11` 已明确模板集为现状 6 个网格；上游的 Blank/Focus/PriorityGrid 属另一语义（套用内置布局），本地没这个概念 |
| Q-5 | 默认窗口 940×640 是否接受（原 720×500） | 建议接受；T05 已加工作区钳制，1366×768@150% 不会被顶出屏幕。若嫌大，改小卡片（`CARD_W=160/CARD_H=110`）也能塞下同一套两段内容 |
| **风险 R1** | `editor_ui_controls.rs` 已 199 行，若 T03 不彻底搬走 `layout()` 必超 200 | 已在 T03 强制「先抽 `editor_ui_layout.rs`」；`editor_preview.rs`（199）明令零改动 |
| **风险 R2** | 加 `IsDialogMessageW` 后，原有 `EDIT`/`BUTTON` 的键盘行为会变化（Tab 开始生效、Enter 可能触发按钮、Esc 可能触发 `WM_CLOSE`） | 这属于修好既有缺陷；但需 QA 重点回归：名称/间距/热键框输入（`EN_CHANGE`）、`Enter` 在字段内的行为、Esc 是否该关窗（上游 Esc 关对话框/关窗，本地若不想要可在 `on_command` 拦 `IDCANCEL`）。已在 §14.4 人工验收第 5 项列出 |
| **风险 R3** | `WM_GETDLGCODE` 返回 `DLGC_WANTALLKEYS` 后 `VK_TAB` 不会再被 `IsDialogMessageW` 用来切焦点 | 控件内显式处理：`VK_TAB` → `GetNextDlgTabItem(GetParent(hwnd), hwnd, shift)` → `SetFocus`（含 Shift 反向）；人工验收第 5 项断言 |
| **风险 R4** | 每张自定义卡的缩略图都要跑一次 `preview_zones`（`zones::zones_for` + 网格解析） | 卡片数通常 < 10，且只在 `reload_layouts`（编辑写回后）重算一次；未做缓存，先接受。若后续卡多可加 `Vec` 缓存按 uuid 失效 |
| **风险 R5** | 套用写 `applied-layouts.json` 会触发本体热加载；编辑器自身正在拖预览区时可能并发 | 现有 `watcher`/热加载与编辑器无关（编辑器只读 custom-layouts），`apply_layout` 自带校验与回滚；探针 `probe-t33` 回归覆盖热加载 |
| 风险 R6 | `TargetMonitor` 增字段会破坏 `editor_probe_checks::probe_target()` 的字面量构造 | T04 同批改（仅 1 处 + `Default`）；`grep "TargetMonitor {"` 只有 2 处（`editor_params.rs:59`、`editor_probe_checks.rs:23`） |
| 风险 R7 | 并行会话正在改 19 个文件（其中 `src/editor_ui_run.rs` 的 DPI/字体已切 `draw_util`）并新增 `draw_util.rs` / `ui_toggle_keys.rs` / `fzcore/window_place.rs` | 本批**不碰** `ui_*.rs` / `draw_util.rs` 等；`git status` 里它们的改动不得回退。**`editor_ui_run.rs` 是本批必改文件且有并行改动** → T03 开工第一步先重读磁盘实际内容，只做增量、保留 `draw_util::` 调用；冲突以磁盘为准。若 `draw_util` 入库后另有美化任务见 §14.3 |
| 明确不做 | T-88d（面板信息架构/折叠/暗色）、上游的铅笔/右键菜单/编辑对话框/复制布局、模板的 Blank/Focus/PriorityGrid 语义、显示器卡片条 | 登记备查 |

---

## 18. 交付物与自检

- 本文件：`docs/t88c-editor-cards-design.md`（新增，设计文档）。
- 自检：① 上游每条依据都标了 `文件:行号`（`MainWindow.xaml`、`MainWindow.xaml.cs`、`LayoutPreview.xaml.cs`、`GridViewStyles.xaml`、`MainWindowSettingsModel.cs`、`MonitorViewModel.cs`、`MonitorInfoModel.cs`、`LayoutModelTypeBlankToVisibilityConverter.cs`）；② 本地每条现状都标注了本轮实测行号；③ 未改任何源码、未改版本号、未提交；④ 行数预算逐文件给出，边界文件（199/186/187）显式处理；⑤ 四语言腾行给到逐文件逐行位；⑥ 探针断言口径（6→7 passed）与脚本改动点写明。
