# 任务：布局编辑器卡片化（T-88c T02–T05）

## 实施（Setup → Implementation）

- [ ] **T02 卡片控件与绘制**（复杂度 High，依赖 T01 已完成）
  - 新增 `src/editor_cards.rs`：`CardItem`/`CardGridState`、类注册、`create`、窗口过程（输入/滚动/焦点/绘制）、对外 API。
  - 新增 `src/editor_cards_paint.rs`：卡底、缩略图、名称、徽标、边框/焦点、段标题、空状态。
  - 改 `src/editor.rs`：挂载 `cards`/`cards_paint`（并去掉 `cards_geom`/`thumbs` 的 `#[cfg(test)]`）。
  - 验收：`cargo check` 通过；两文件 ≤200 行；无新增 `unwrap/expect`。
- [ ] **T03 主窗口接入与列表替换**（复杂度 High，依赖 T02）
  - 新增 `src/editor_ui_layout.rs`：`layout()` 从 `editor_ui_controls.rs` 移出并换成卡片区；`initial_rect`。
  - 新增 `src/editor_cards_sync.rs`：`reload_layouts`、`on_cards_command`、模板新建、`select_uuid`。
  - 改 `editor_ui.rs`（字段 `cards`/`font_bold`、`ID_CARDS`、`WM_DPICHANGED` 分支）、`editor_ui_controls.rs`（删 LISTBOX/标签、建卡控件）、`editor_ui_run.rs`（940×640、`initial_rect`、卡片焦点、`IsDialogMessageW`）、`editor_commands.rs`（`ID_CARDS` 分支、删 `layout_text`/`LB_*`/`reload_layouts`）、`editor_commands_ops.rs`（`add_layout` 改模板新建、`select_uuid` 去 `LB_SETCURSEL`）。
  - 删除 `src/editor_template_menu.rs` 与其 `mod` 声明。
  - 验收：全仓 `LB_`/`ID_LIST`/`template_menu` 无引用；单击/双击/键盘/滚轮/新建/删除/默认/保存链路编译通过。
- [ ] **T04 双击套用、显示器解析、i18n 与探针**（复杂度 Medium，依赖 T03）
  - `editor_params.rs`：`TargetMonitor` +`name`/`number`；`match_monitor`、`find_monitor`；新增 `editor_params_tests.rs`。
  - `editor_cards_sync.rs::apply_selected`；`editor_probe.rs` 挂 `cards` 校验；新增 `editor_probe_cards.rs`；`editor_probe_checks.rs` 补 `TargetMonitor` 字段。
  - 四语言各 +5 键（`editor_templates`/`editor_cards_hint`/`editor_applied_to`/`editor_apply_failed`/`editor_no_monitor`），同批腾 5 行；`editor_no_layouts` 文案同步；`i18n/tests.rs` +1 键存在性测试。
  - `scripts/probe-t39.ps1` 期望项 6 → 7。
  - 验收：键集一致、四文件 200 行；探针 7 项通过。

## 测试

- [ ] **T05 DPI、初始尺寸与收尾**（复杂度 Medium，依赖 T03）
  - `editor_ui_layout.rs::on_dpi_changed` + `WM_DPICHANGED` 分支；`initial_rect` 工作区钳制接入 `editor_ui_run.rs`。
  - 单元测试：`editor_cards_geom`/`editor_thumbs`（既有）+ `editor_params_tests`（新增 3 项）+ 消息号/通知码不冲突 1 项。
  - 门禁：`cargo fmt --check`、`cargo clippy -D warnings`、`cargo test`、`build.ps1 -NoZip -NoRestart`、`probe-t39.ps1`、`probe-t33.ps1`、真实配置哈希零差异。

## 文档

- [ ] 版本 +1：`Cargo.toml` / `Cargo.lock` / `app.manifest` / `README.md` / `CHANGELOG.md`。
- [ ] `docs/TASKS.md` 的 T-88c 段更新进展（完成项移入 `docs/tasks-done.md`）；`docs/STATE.md` 换本轮摘要与基线数字。
- [ ] `docs/t88c-editor-cards-design.md` 标记 T02–T05 落地状态（不改设计结论）。

## 依赖与顺序

`T02 → T03 → (T04 ∥ T05)`。T04 的 i18n/探针与 T05 的 DPI 收尾互不阻塞，但同批提交以保证探针与词条一次验收到位。
