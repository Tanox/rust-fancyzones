> 维护者：Sut（sutchan） · 更新日期：2026-12-30 · 适用版本：2.0.120

# 模块与接口说明

本文件描述仓库内模块分层、跨模块接口（参数、返回值、示例）与外部契约（命令行、数据文件）。进程结构、热加载链路与 Win32 细节见 [`architecture.md`](architecture.md)；设置键表见 [`settings-reference.md`](settings-reference.md)。

## 1. 接口稳定性与可见性

- **Rust 库对外只导出两项**：`rust_fancyzones::run_tray()`（唯一二进制入口，按 `role.rs` 分发角色）与 Windows 下的 `rust_fancyzones::fzcore`（仅 `fzcore::app::run` 供入口调用）。`lib.rs` 中其余模块均为 crate 私有（`mod`），下表列出的是**crate 内跨模块接口**，不是对外 SDK。
- **真正稳定的外部契约**是：可执行文件的三角色开关、命令行参数与输出、配置目录下的 JSON 文件格式、环境变量。修改这些内容需要同步本文与 [`usage.md`](usage.md)。

## 2. 模块分层总览

```
main.rs → lib.rs::run_tray() → entry.rs（唯一入口）
  ├─ role.rs::split            --core / --editor / 默认托盘
  ├─ 更新助手 --apply-update（早于单实例互斥量分流）
  ├─ cli.rs / cli_*.rs         所有 "--" 参数（--settings 除外）
  └─ 角色分发
       ├─ 默认（Windows）→ tray.rs（托盘宿主） + ui*.rs（设置面板）
       ├─ --core         → fzcore\（吸附本体，仅 Windows）
       └─ --editor       → editor*.rs（原生布局编辑器，仅 Windows）
非 Windows：cross_platform.rs（macOS 原生面板 / Linux 共享 CLI）

共享核心（全平台编译）
  store* · applied_io · settings_keys · hotkey/keycode · layout_parse · layouts
  layout_hotkeys · layout_assignments · layout_parse · json_util · ids · fnv
  backup_*（导出/恢复） · cli* · update\ · backend\ · platform\ · zone_geometry（Windows/macOS）
```

| 目录 / 文件 | 职责 |
|---|---|
| `src\lib.rs`、`main.rs`、`entry.rs`、`role.rs` | 库声明、薄入口、角色分发、单实例与 `Comctl32` 初始化 |
| `src\fzcore\` | Windows 吸附本体（`--core`）：窗口事件、覆盖层、拖拽/键盘吸附、热加载、`--probe` |
| `src\editor*.rs` | 原生布局编辑器（`--editor`）：列表、预览、网格/画布编辑、默认布局、热键、探针 |
| `src\tray*.rs`、`src\ui*.rs` | 托盘宿主与设置面板（`ui_*` 子模块按表单/控件/事件拆分为 ≤200 行） |
| `src\store*.rs`、`applied*.rs` | `settings.json` 与 `applied-layouts.json` 写层（`.bak` 备份、临时文件替换、写后校验） |
| `src\backup_*.rs` | 备份导出 / 校验 / 恢复计划与合并（6 类配置文件） |
| `src\layout_*.rs`、`zone_geometry\`、`layouts.rs` | 布局列表视图、快速热键、分区解析与像素几何 |
| `src\update\` | 更新检查、验签、下载、解压、原地覆盖安装与更新助手 |
| `src\hotkey*.rs`、`keycode.rs` | 热键模型、组合键解析、保存前占用预检 |
| `src\platform\`、`backend\`、`macos\`、`cross_platform.rs` | 平台抽象、窗口后端 trait 与 macOS 原生实现 |
| `src\i18n\` | 四语言词条（Windows 界面、托盘、弹窗、编辑器） |

## 3. 共享核心接口

### 3.1 `store`：`settings.json` 读写

| 接口 | 参数 | 返回 | 说明 |
|---|---|---|---|
| `config_dir() -> PathBuf` | — | 配置目录 | 委托 `platform::config_dir()`，优先 `RUST_FANCYZONES_CONFIG_DIR` |
| `settings_file() -> PathBuf` | — | `settings.json` 路径 | — |
| `Store::load() -> Store` | — | 配置对象 | 主文件损坏时从 `.bak` 恢复；恢复失败记入 `load_error`，此后 `save` 拒绝覆盖 |
| `Store::load_error(&self) -> Option<&str>` | — | 错误文本 | 无异常为 `None` |
| `Store::from_text(&str) -> Option<Store>` | JSON 文本 | `Some(Store)` / `None` | 解析失败返回 `None`，只用于测试与恢复 |
| `get_bool / get_int / get_string / get_hotkey / describe_hotkey` | `id`、默认值（`describe_hotkey` 仅 `id`） | 对应类型 / 文本 | 从 `properties.<id>.value` 读取并带默认值 |
| `set_bool / set_int / set_string / set_hotkey` | `id`、值 | — | 只改已知键，未知键与顺序原样保留 |
| `disable_elevated_warnings()` | — | — | 把 `enable_warnings_elevated_apps` 置为 `false`（警告气泡「不再提示」用） |
| `Store::save(&self) -> io::Result<()>` | — | 写入结果 | 备份 `.bak` → 写 `.tmp` → 校验后 `fs::copy` 覆盖；跨进程写锁为 `Local\FancyZonesConfigWrite`（5 秒超时） |

```rust
let mut store = store::Store::load();
store.set_bool("fancyzones_shiftDrag", false);
store.set_int("fancyzones_highlight_opacity", 25);
store.save()?; // 写盘成功后本体经内容指纹热加载
```

### 3.2 `applied` / `applied_io`：已套用布局绑定

| 接口 | 参数 | 返回 | 说明 |
|---|---|---|---|
| `apply_layout(&LayoutView, &Monitor) -> Result<String, String>` | 布局视图、目标显示器 | 成功提示 / 失败原因 | 备份 `.bak` 后写 `applied-layouts.json`，写后回读校验，失败从备份恢复；`uuid` 或 `monitor.monitor` 为空直接报错 |
| `applied_file() -> PathBuf` / `backup_file() -> PathBuf` | — | 主文件 / `.bak` 路径 | — |
| `restore_backup() -> Result<String, String>` | — | 成功提示 / 失败原因 | 先校验 `.bak` 可解析再覆盖主文件（`--restore-applied`） |
| `load_or_restore() -> Result<Value, String>` | — | 配置根对象 | 主文件损坏时尝试 `.bak`；无备份返回 `Err`，不覆盖坏文件 |

`Monitor`（`monitors.rs`）字段：`monitor`、`instance`、`number`、`serial`、`virtual_desktop`、`device_name`、`width`、`height`、`primary`。

### 3.3 布局解析与几何（`layouts`、`layout_parse`、`zone_geometry`）

| 接口 | 参数 | 返回 | 说明 |
|---|---|---|---|
| `layouts::list_views() -> Vec<LayoutView>` | — | 布局列表（按已套用次数、名称排序） | 自定义布局为空时回退 `default-layouts.json` |
| `layouts::custom_layout_ids() -> Vec<String>` | — | 自定义布局 uuid 列表 | 与编辑器顺序一致 |
| `layout_parse::applied_labels() -> Vec<(String, Vec<String>)>` | — | `(monitor-instance, [布局 uuid/名])` | 读取 `applied-layouts.json` |
| `layout_parse::custom_views(applied) / default_views(applied)` | 已套用标签 | `Vec<LayoutView>` | 解析已套用计数与展示文字 |
| `zone_geometry::zones_for_view(&LayoutView) -> Vec<ZoneRect>` | 布局视图 | 归一化分区（0.0–1.0） | 自定义布局按 uuid 回查 `custom-layouts.json`；内置按 `apply_type` + `zone_count` |
| `zone_geometry::zones_from_grid(&[i32], &[i32], &[Vec<i32>]) -> Vec<ZoneRect>` | 行百分比、列百分比、单元格表 | 归一化分区 | 编辑器拖动网格边线时实时预览 |
| `zone_geometry::default_zones(kind, zone_count) -> Vec<ZoneRect>` | `rows`/`columns`/`grid`/`priority-grid`/`focus` | 归一化分区 | 对齐上游内置模板；未知类型返回空 |
| `zone_geometry::zone_at(&[ZoneRect], nx, ny) -> Option<usize>` | 归一化坐标 | 命中分区下标 | 命中多个取最小面积，落在间隙取最近中心（macOS 吸附用） |
| `zone_geometry::zone_pixel_rect(dx, dy, dw, dh, &ZoneRect) -> (f64, f64, f64, f64)` | 显示器原点与宽高 | `(x, y, width, height)` | 归一化坐标超界先钳制到 `[0,1]` |

`LayoutView` 字段：`uuid`、`name`、`geometry`、`applied_count`、`applied_to`、`zone_count`、`show_spacing`、`spacing`、`sensitivity_radius`、`apply_type`（自定义布局固定 `"custom"`）。

### 3.4 热键（`hotkey`、`keycode`、`hotkey_probe`、`layout_hotkeys`）

| 接口 | 参数 | 返回 | 说明 |
|---|---|---|---|
| `Hotkey { win, ctrl, alt, shift, code }` | — | — | `code` 为虚拟键码，`0` 表示未设置 |
| `Hotkey::describe(&self) -> String` | — | 如 `Win + Shift + 192` | 未设置返回「未设置」 |
| `key_name(code: i32) -> String` | 虚拟键码 | 可读键名 | 字母数字、F1–F24、方向键、PageUp/Down 等，其余 `VKxx` |
| `keycode::parse_hotkey_spec(&str) -> Result<Hotkey, String>` | 如 `win+shift+192` 或 `alt+x` | 热键或错误文本 | 严格解析，拒绝未知令牌与越界键码 |
| `layout_hotkeys::map() -> HashMap<String, i32>` | — | `uuid → 0..9` | 读 `layout-hotkeys.json` |
| `layout_hotkeys::set(uuid, Option<i32>) -> Result<(), String>` | 布局 uuid、`Some(数字)` / `None` | 结果 | 一个数字键只能对应一个布局，占用时拒绝；热加载生效 |
| `layout_hotkeys::prune_in(dir, uuid)` | 目录、uuid | 结果 | 删除布局后清理其热键条目 |

### 3.5 备份（`backup_export`、`backup_format`、`backup_restore*`）

| 接口 | 参数 | 返回 | 说明 |
|---|---|---|---|
| `backup_export::export_to(config_dir, dest, app_version) -> Result<PathBuf, String>` | 配置目录、目标文件、应用版本 | 写入路径 / 错误 | 导出 `settings.json`、`custom-layouts.json`、`default-layouts.json`、`applied-layouts.json`、`layout-hotkeys.json`、`app-zone-history.json`，每项含 FNV-1a 64 校验和 |
| `backup_export::list_backups() -> Vec<BackupInfo>` | — | 按时间倒序的历史备份 | 读取 `<配置目录>\backups\` |
| `backup_export::default_name() -> String` | — | `fancyzones-backup-v1-YYYYMMDD-HHMMSS.json` | 重名追加 `-2` / `-3` |
| `backup_format::parse_backup(&str) -> Result<BackupFile, String>` | 备份文本 | 解析结果 | 校验格式版本、字段与每项校验和 |
| `backup_restore::validate_and_plan(path, config_dir) -> Result<RestorePlan, String>` | 备份路径、配置目录 | 恢复计划 | 不写盘，计算新增/覆盖/跳过与逐项明细 |
| `backup_restore_merge` / `backup_restore_apply` | 计划与目标 | 结果 | 执行恢复，覆盖前写 `<文件名>.restore.bak`；失败回滚 |

### 3.6 更新（`update`）

| 接口 | 参数 | 返回 | 说明 |
|---|---|---|---|
| `update::check() -> Result<CheckResult, String>` | — | `UpToDate { current }` 或 `Available(Box<UpdateInfo>)` | 读取 `feed_url()`（发布构建锁定 GitHub API，调试构建可用 `RUST_FANCYZONES_UPDATE_URL` 覆盖） |
| `update::prepare(&UpdateInfo, workdir, progress) -> Result<PathBuf, String>` | 更新信息、工作目录、进度回调 `FnMut(Stage, u64, u64) -> bool` | 解压目录 / 错误 | 下载并核对大小/上限 → 验签与哈希校验 → 解压；回调返回 `false` 返回错误 `CANCELLED`（「已取消」） |
| `update::cli::run(&[String]) -> bool` | 参数表 | 是否已处理 | 处理 `--check-update` / `--update` |
| `Version::parse(&str) -> Option<Version>` / `Version::current() -> Version` | 版本文本 | 版本对象 | 当前版本取自 `Cargo.toml` 编译期常量 |

### 3.7 配置键白名单（`settings_keys`）

- `SETTINGS_KEYS: [&str; 45]`：`settings.json` 的 `properties` 键全集；`HOTKEY_KEYS`（4 项）、`BOOL_KEYS`（28 项）、`INT_KEYS`（6 项，带最小/最大值）、`COLOR_KEYS`（6 项）为其分类子集。
- `validate_set_key(key: &str) -> Result<(), String>`：拒绝未知键与热键键（热键走 `--sethotkey`）。
- `validate_set_value(key: &str, raw: &str) -> Result<(), String>`：校验布尔、整数范围与 `#RRGGBB` 颜色。

### 3.8 跨平台窗口后端（`backend`）

```rust
pub trait WindowBackend {
    fn platform(&self) -> &'static str;
    fn displays(&self) -> Result<Vec<DisplayInfo>, String>;
    fn apply_layout(&self, display_id: &str, layout: &LayoutSpec) -> Result<(), String>;
}
```

- `DisplayInfo { id, name, x, y, width, height, primary }`；`ZoneRect { left, top, right, bottom }`（归一化）；`LayoutSpec { uuid, name, zones }`。
- `platform_backend() -> PlatformBackend` 返回当前平台实现：Windows 复用 `monitors`，macOS 用 CoreGraphics + `layout_assignments`（`macos-layouts.json`），Linux 为占位（返回未实现提示）。
- `layout_assignments::{load_all, assign, find_for_display}` 读写 `macos-layouts.json`；`assign(&Assignment) -> Result<(), String>` 同样走 `.bak` + 校验写层，现有文件损坏且无备份时拒绝覆盖。

## 4. 本体、编辑器与外壳模块

| 模块 | 入口 / 关键接口 | 说明 |
|---|---|---|
| `fzcore` | `fzcore::app::run(args: &[String]) -> i32` | 本体角色入口，返回进程退出码；`--version` / `--dump-zones` / `--zone-at x,y` / `--probe` 由 `fzcore::diag` 与 `probe*` 处理 |
| `fzcore::watch` | `Watcher::new()`、`Watcher::poll() -> bool`、后台监听线程 | 配置热加载：文件事件 + 400ms 内容指纹兜底 |
| `editor` | `editor_ui::run`（窗口 `rust-fancyzones-editor-wnd`） | 原生编辑器；`--probe` 会写隔离配置 |
| `tray` | 托盘窗口、菜单与命令分发 | 拉起本体/编辑器、提权警告气泡、更新交互宿主 |
| `ui` | 设置面板窗体与 `ui_*` 子模块 | 45 键控件、保存、套用布局、备份与恢复 |
| `entry` | `run_tray()` 内部分流 | 先处理 `--apply-update`，再分流 `--version` / `--xxx` / 角色 |

## 5. 外部契约：命令行与退出码

完整参数与示例见 [`usage.md`](usage.md) 第 5 节；要点：

- 参数以 `--` 开头时，除 `--core` / `--editor` 角色开关外均由 CLI 处理，**恒返回退出码 0**，成败看输出文本；`--core --probe` 有失败项时退出码为 1。
- 未知参数打印：`未知参数: <参数>` 与支持清单（`--version / --get / --set / --sethotkey / --layouts / --monitors / --apply-layout / --restore-applied / --path / --check-update / --update / --settings`），不拉起托盘。
- `--settings` 启动设置面板而不是执行 CLI；`--version` 打印角色名与版本号后退出。

## 6. 数据文件 schema

| 文件 | 顶层键 | 说明 |
|---|---|---|
| `settings.json` | `properties.<键>.value` | 45 键，未知键保留；键表见 [`settings-reference.md`](settings-reference.md) |
| `custom-layouts.json` | `custom-layouts: []` | 每项含 `uuid`、`name`、`type`（`grid`/`canvas`）、`info`（行列、百分比、`cell-child-map`、间距、`zones`） |
| `default-layouts.json` | `default-layouts: []` | 按显示器方向的默认布局引用 |
| `applied-layouts.json` | `applied-layouts: []` | 以 `monitor-instance` 为主键的已套用绑定 |
| `layout-hotkeys.json` | `layout-hotkeys: [{layout-id, key}]` | `key` 为 0–9 |
| `macos-layouts.json` | 布局绑定列表 | macOS 专用，见 `layout_assignments` |

写入约定：`settings.json` 与 `applied-layouts.json` 必须走 `Store` / `applied_io`，其它写层同样先 `.bak`、写临时文件、回读校验；`applied-layouts.json` 必须用 `fs::copy` 同路径覆盖才能触发本体热加载（`rename` 不触发）。
