# 需求：布局编辑器卡片化（T-88c T02–T05）

## 功能需求

### FR-01 卡片网格控件

- 触发：编辑器窗口创建子控件。
- 行为：注册 `FZCardGrid` 类（`CS_DBLCLKS`、`hbrBackground=COLOR_BTNFACE`），创建 `WS_CHILD|WS_VISIBLE|WS_VSCROLL|WS_TABSTOP` 子窗口；内容为 `[模板卡 × 6] ++ [自定义卡 × n]`；自持 `BackBuffer` 整帧绘制。
- 异常：`GWLP_USERDATA` 为空 → `DefWindowProcW` 直通；GDI 建缓冲失败 → 直接画窗口 DC。
- 关联 AC：AC-01、AC-06。

### FR-02 输入与通知

- 触发：鼠标/键盘/滚轮/滚动条。
- 行为：单击模板卡 → 发 `ACTIVATE`（新建）；单击自定义卡 → 设光标与选中并发 `SELECT`；双击/Enter/Space → 发 `ACTIVATE`；Delete → 发 `DELETE`；方向键/Home/End 按列移动并 `ensure_visible`；滚轮与 `WM_VSCROLL` 步长 `px(60)`/页步 `view_h`。
- 异常：无命中不改状态；`len == 0` 键盘不动；`WM_VSCROLL` 的 `lparam != 0` 不处理（非自身滚动条）。
- 关联 AC：AC-02、AC-03。

### FR-03 列表替换与选中同步

- 触发：`reload_layouts(keep)` 或 `select_index(i)`。
- 行为：`reload_layouts` 重建卡项（模板标题取词条、自定义卡标题取名称 + 默认徽标 + 缩略图分区）→ `set_items` → 选中 `keep`/首项；`select_index` 末尾 `cards::set_selected(Some(6+i))`；`clear_fields` 时 `set_selected(None)`。
- 异常：读盘失败 → 清空卡片 + 状态提示 + 全灰按钮；布局数为 0 → 画空状态文案。
- 关联 AC：AC-01、AC-04。

### FR-04 双击套用

- 触发：`ACTIVATE` 落在自定义卡。
- 行为：`params::find_monitor` 定位目标显示器 → `layout_parse::custom_views` 取 `LayoutView` → `applied::apply_layout` → 状态栏「已套用到 X」。
- 异常：找不到显示器 → `editor_no_monitor`；找不到布局 → `editor_apply_failed`；写盘失败 → 状态栏原因，不 panic、不弹模态。
- 关联 AC：AC-05。

### FR-05 DPI 与初始尺寸

- 触发：`WM_DPICHANGED`；窗口首次创建。
- 行为：按新 DPI 重设字体并 `layout()`，卡片控件 `set_font`/`set_scale`，再按系统建议矩形 `SetWindowPos`；初始尺寸 940×640 按 DPI 缩放后按工作区钳制并居中。
- 异常：`dpi == 0` 直接返回；建议矩形退化则不改位置；`SPI_GETWORKAREA` 失败退回屏幕尺寸。
- 关联 AC：AC-06。

### FR-06 探针与回归

- 触发：`--editor --probe`。
- 行为：新增「编辑器卡片布局与缩略图」校验项（纯函数，不写盘），`probe-t39.ps1` 期望项 6 → 7。
- 关联 AC：AC-07。

## 非功能需求

- NFR-01 单文件 ≤200 行；`cargo fmt --check` / `clippy -D warnings` / `cargo test` 零告警零失败。
- NFR-02 新增代码不用 `unwrap/expect/panic!`；坐标与字符串一律 `clamp`/`max(1)` 兜底。
- NFR-03 写盘只经既有写层（`editor_data_ops`、`applied`），编辑器内禁止 `fs::write` 直写配置。
- NFR-04 四语言词条键集一致，每文件 200 行。
- NFR-05 隔离配置验证：探针与真机冒烟都不得改动真实配置。

## 验收标准

| 编号 | 断言 |
|---|---|
| AC-01 | 编辑器打开即见 6 张模板卡与全部自定义卡，缩略图分区数与右侧预览一致 |
| AC-02 | 单击模板卡新建并选中新卡；单击自定义卡仅选中；双击/Enter 套用；Delete 二次确认后删除 |
| AC-03 | 方向键跨两段连续移动；Home/End 到首尾；滚轮与滚动条可滚到自定义段末尾 |
| AC-04 | 改名/改间距/改热键保存后卡片名与缩略图同步刷新，选中不丢 |
| AC-05 | 双击套用后 `applied-layouts.json` 有该显示器条目、状态栏文案正确；无显示器时提示而不写盘 |
| AC-06 | 拖到不同 DPI 显示器后字重、尺寸、滚动位置正确；1366×768@150% 下窗口不超出工作区 |
| AC-07 | `probe-t39.ps1` 7 项全通过、`probe-t33.ps1` 13/13 回归、真实配置哈希零差异 |
