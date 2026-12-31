# 设计：布局编辑器卡片化（T-88c T02–T05）

完整设计与上游实证见 `docs/t88c-editor-cards-design.md`（§4 几何、§5 状态与消息、§6 绘制、§7 写回、§8 DPI、§9 i18n、§10 文件清单、§15 任务分解）。本文件只记录实施口径与落地差异，避免两份设计漂移。

## 1. 架构决策（沿用设计文档）

| 编号 | 决策 |
|---|---|
| D1 | 卡片用独立自绘子窗口类 `FZCardGrid`，状态放 `GWLP_USERDATA` |
| D2 | 几何/缩略图为不碰 HWND 的纯函数（已有 `editor_cards_geom.rs` / `editor_thumbs.rs`） |
| D3 | 一个控件两段内容：`items = 模板 × 6 ++ 自定义 × n`，`template_count` 切分 |
| D4 | `set_selected` / `set_items` 不回发通知，只有用户输入才发 `WM_COMMAND` |
| D5 | 模板卡语义 = 新建；`editor_template_menu.rs` 删除，底部「新建」等价模板 0 |
| D6 | 套用只经 `layout_parse::custom_views` + `applied::apply_layout`，编辑器不拼 JSON |

## 2. 组件与数据流

```mermaid
flowchart LR
    A[editor_ui_run: 建窗/字体/初始矩形] --> B[editor_ui_controls::build: 建卡控件]
    B --> C[editor_cards_sync::reload_layouts]
    C --> D[editor_cards::set_items]
    D --> E[editor_cards_paint::draw_frame]
    E --> F[editor_cards_geom + editor_thumbs 纯函数]
    D -->|WM_COMMAND SELECT/ACTIVATE/DELETE| C
    C --> G[editor_commands: select_index / delete_layout]
    C --> H[applied::apply_layout]
```

## 3. 关键接口

```rust
// editor_cards.rs
pub(crate) fn register(inst: HINSTANCE) -> bool;
pub(crate) fn create(parent: HWND, id: usize, inst: HINSTANCE) -> HWND;
pub(crate) fn set_items(hwnd: HWND, items: Vec<CardItem>, template_count: usize);
pub(crate) fn set_selected(hwnd: HWND, index: Option<usize>);
pub(crate) fn set_cursor(hwnd: HWND, index: Option<usize>);
pub(crate) fn selected(hwnd: HWND) -> Option<usize>;
pub(crate) fn cursor(hwnd: HWND) -> Option<usize>;
pub(crate) fn items_len(hwnd: HWND) -> usize;
pub(crate) fn set_scale(hwnd: HWND, scale: f32);
pub(crate) fn set_font(hwnd: HWND, font: HFONT, font_bold: HFONT);
pub(crate) fn set_style(hwnd: HWND, style: ZoneStyle);
pub(crate) fn focus(hwnd: HWND);

// editor_cards_sync.rs（impl Editor）
pub(super) fn reload_layouts(&mut self, keep: Option<usize>);
pub(super) fn on_cards_command(&mut self, code: u32);
fn add_layout_from_template(&mut self, template: usize);
fn apply_selected(&mut self);

// editor_ui_layout.rs
pub(super) fn initial_rect(dpi: u32) -> (i32, i32, i32, i32);   // x, y, w, h
```

## 4. 数据模型

- `CardItem { title: String, badge: Option<&'static str>, zones: Vec<ZoneRect> }`；`zones` 由 `thumbs::template_zones`（模板）或 `thumbs::zones_of(layout, &target)`（自定义）在同步时算好，绘制不再解析配置。
- `CardGridState` 只持 `items/template_count/cursor/selected/hover/scroll/cols/view/scale/font/font_bold/style/focused/buffer`；`content_h` 每次按 `cards_geom::content_height` 现算，不进状态（单一事实源）。
- 绝对下标约定：模板 `[0,6)`、自定义 `[6,6+n)`；`Editor.selected` 仍是布局下标，转换只在 `editor_cards_sync.rs` 做。

## 5. 错误处理

| 场景 | 行为 |
|---|---|
| GDI 缓冲建不出 | 退回窗口 DC 直绘（与 `editor_paint.rs` 同构） |
| `GWLP_USERDATA` 空 | `DefWindowProcW` 直通 |
| 读盘失败 | 清卡片、清字段、状态栏原因 |
| 目标显示器缺失 | 状态栏 `editor_no_monitor`，不写盘 |
| 套用写盘失败 | 状态栏 `editor_apply_failed` + 原因 |

## 6. 与既有设计的差异（实施期收敛）

1. `content_h` 不落状态，避免重建后忘记同步。
2. 卡片控件不处理 `WM_DPICHANGED`（只在主窗口处理并按 §8.2 顺序下发 `set_font`/`set_scale`）。
3. 字体句柄归主窗口所有，控件 `WM_DESTROY` 只释放 `BackBuffer`。
4. 探针新增项只读纯函数 + 隔离目录，不建窗口（无 UI 自动化）。
