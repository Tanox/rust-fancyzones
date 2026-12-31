# 提案：布局编辑器卡片化（T-88c T02–T05）

## 背景

- 现状：编辑器左侧仍是 `SysListView32`「名称 [Grid] [H 默认]」纯文本列表，右侧单区预览；与上游 FancyZones 的卡片式窗口 + 布局缩略图差距最大。
- 已有基础：T-88c 设计文档 `docs/t88c-editor-cards-design.md`（890 行，HEAD `b5f7ff7` 复核）定稿；T01 纯逻辑层已落地并挂载（`src/editor_cards_geom.rs`、`src/editor_thumbs.rs` 及两个外置测试，v2.0.121 由提交 `f3b1aba`/`b01f3e4`/`a13347f` 完成）。
- 缺口：卡片控件（自绘窗口类）、主窗口接入与列表替换、双击套用 + i18n + 探针、DPI 变更与初始尺寸钳制，四批（T02–T05）全部未做。

## 目标

用一次可验证的改动把「列表 + 模板弹出菜单」换成「模板卡 + 自定义卡网格」，恢复上游的信息密度与操作手感：

1. 模板卡单击即按该模板新建布局（模板菜单退役）。
2. 自定义卡显示名称、默认 H/V 徽标与按分区实时缩略的预览；单击选中、双击套用到当前显示器、Delete 删除、方向键/Home/End 移动、滚轮与滚动条。
3. 卡片网格自持双缓冲，滚动与选中不闪；所选卡自动滚入视野。
4. 补齐 `WM_DPICHANGED` 与初始窗口工作区钳制。

## 非目标

- 不做显示器卡片条与「已套用」蓝框（Q-2/Q-3，留作 T-88c-2）。
- 不扩模板集（Q-4：不做 Blank/Focus/PriorityGrid）。
- 不改 `custom-layouts.json` / `applied-layouts.json` 的写入层，不新增 crate，不改设置面板。
- 不做卡片圆角/阴影等第二阶段美化。

## 范围

- 新增：`editor_cards.rs`、`editor_cards_paint.rs`、`editor_cards_sync.rs`、`editor_ui_layout.rs`、`editor_probe_cards.rs`、`editor_params_tests.rs`。
- 修改：`editor.rs`、`editor_ui.rs`、`editor_ui_controls.rs`、`editor_ui_run.rs`、`editor_commands.rs`、`editor_commands_ops.rs`、`editor_params.rs`、`editor_probe.rs`、`editor_probe_checks.rs`、四个 `i18n/*.rs` + `i18n/tests.rs`、`scripts/probe-t39.ps1`。
- 删除：`editor_template_menu.rs`。

## 风险

| 风险 | 处理 |
|---|---|
| 单文件 ≤200 行硬顶，`editor_ui_controls.rs` 已 199 行 | 先抽 `editor_ui_layout.rs`，控件构建压到 ~95 行 |
| 自绘控件抢焦点/吞键 | 卡片控件 `WM_GETDLGCODE = DLGC_WANTALLKEYS`，Tab 显式 `GetNextDlgTabItem` |
| `select_index → set_selected → 通知 → select_index` 死循环 | `set_selected` 不回发通知（D4） |
| 卡片控件与主窗口共用字体句柄，重复删除 | 字体所有权留在主窗口，控件只引用 |
| 套用写盘绕层 | 只调 `applied::apply_layout` + `layout_parse::custom_views`（D6） |

## 待明确

- Q-1 模板卡单击即新建（设计建议，本批采用）：误触成本由「新卡立刻选中 + 删除一步可回收」承担。
- Q-2 / Q-3 / Q-4 按设计建议留档，不在本批实现。
