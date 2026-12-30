# T-90 全面审查高优先级修复（H1–H5）：系统设计与任务分解

- **任务**：T-90（`docs/TASKS.md:8-16` 登记，2026-12-30 用户选定）
- **作者**：高见远（software-architect）
- **基线**：HEAD `314ba38`、`Cargo.toml:3` = **2.0.120**、`cargo test` 304 passed / 1 ignored（**编译用例 305**，`#[test]` 文本 314）；`src` 327 个 `.rs` / 36,771 行；无 >200 行 `.rs`（i18n 四语言各 200 为上限）
- **本文档只做设计**：不改源码、不改版本号、不提交。实施由 software-engineer 执行，QA 走统一门禁。
- **硬约束**：保持原有功能不变、不引入新 crate / 新框架、单 `.rs` ≤200 行、四语言各 200 行且键集一致、写盘仍走 `store`/`applied` 层并保留 `.bak` 与未知字段、`cargo --offline --locked`、`probe-t39.ps1`（15/15）与 `probe-t33.ps1`（13/13）继续通过。

---

## 0. 结论摘要

| 项 | 选定方案（一句话） | 主要文件 | 任务 |
|---|---|---|---|
| **H1** | `cards_geom` + `thumbs` 以 **`#[cfg(test)]`** 挂入 `editor.rs`（保住 8 项单测、零生产行为、无 dead_code 告警），修 `editor_thumbs.rs:11` 路径、补 `editor_thumbs_tests.rs`（4 项）、修 `docs/testing.md`，新增 `scripts/check-repo-gates.ps1` 做「孤儿文件 / `#[path]` 存在 / 200 行 / i18n 200 行 / manifest 版本」五门禁 | `src/editor.rs`、`src/editor_thumbs.rs`、`src/editor_thumbs_tests.rs`(新)、`docs/testing.md`、`scripts/check-repo-gates.ps1`(新) | T01 |
| **H2** | CI `check (windows-latest)` 增 3 步：`check-repo-gates.ps1`、`probe-t33.ps1`、`probe-t39.ps1`；探针脚本加 `-ExePath`（CI 用 `target\debug\rust-fancyzones.exe`，因 `build.ps1:69` 带 `--offline` 在 CI 不可用）；汇总断言改由 `$expectedProbes.Count` 推导；`probe-t33` 5 个隔离副本全部纳入哈希校验 | `.github/workflows/build.yml`、`scripts/probe-t33.ps1`、`scripts/probe-t39.ps1` | T05 |
| **H3** | 新消息 `WM_APP + 9 = WM_APP_EDITOR_PARAMS`（全部 `WM_APP` 号集中登记到新 `src/fzcore/messages.rs`）；**本体启动末尾无条件写一次参数** + 托盘/面板拉起前 `SendMessageTimeoutW`（≤500ms）请本体重写并回执；托盘侧新增「等本体窗口出现（≤1s）→ 请求 → 拉起」 | `src/fzcore/messages.rs`(新)、`src/fzcore/app_timers.rs`(新，腾行)、`app_runtime.rs`、`app.rs`、`fzcore/editor.rs`、`tray_actions.rs`、`ui_form_apply.rs`、`platform/win_role_process.rs` | T04 |
| **H4** | `WriteLock` 改为**线程级可重入**（thread_local 深度计数，Windows/非 Windows 都安全）；`store::with_write_lock` 为唯一外层入口；`write_verified`/`backup_export::export_to`/`backup_restore_apply::apply_plan` 整体在锁内；恢复失败**逆序回滚全部已写文件**；`editor-parameters.json` 改走 `store::replace_verified`（无 `.bak`，尊重 EDT-02 裁决） | `store_io_lock.rs`、`store_io.rs`、`store.rs`、`backup_export.rs`、`backup_restore_apply.rs`、`fzcore/editor.rs`、`store_io_tests.rs` | T02 |
| **H5** | 新建 `src/atomic_hwnd.rs`（`AtomicHwnd`：`set/clear/get()->Option<HWND>/raw/get_unchecked`）替换 **12** 处 HWND 静态（候选 14 处 `AtomicIsize` 静态中**排除 2 处**，均已实读确认：`platform/windows.rs:73 OUT_HANDLE` 是 stdout 句柄不是窗口；`new_window.rs:20 ACTIVE_MONITOR` 实为 `HMONITOR`（`:50 store(m.handle)` ← `monitor.rs:106 hmon.0 as isize`，`:64` 传 `viewport::by_handle(raw: isize)`），不满足 `IsWindow` 语义，保留 `AtomicIsize`）；`watch_event` 用 `Mutex<Option<JoinHandle>>` 做单实例 + `stop_events` join（≤500ms）+ `HOST.clear()` 移出线程；`find_mouse_win::ensure_class` 加互斥 + `ERROR_CLASS_ALREADY_EXISTS` 容错 + `GetDC` 判空；`find_mouse_hook::install` 先装钩成功再写 `TARGET` | `src/atomic_hwnd.rs`(新)、`src/lib.rs`、`fzcore/watch_event.rs`、`find_mouse_win.rs`、`find_mouse_hook.rs` + 11 处静态替换 | T03 |

**任务顺序**：T01（H1）→ T02（H4）→ T03（H5）→ T04（H3，依赖 T02/T03 的 `editor.rs`/`watch_event.rs`）→ T05（H2 + 版本/文档收尾）。T02 与 T03 可并行。

---

## 1. H1 未挂载卡片模块（门禁假绿）

### 1.1 现状实证

| 证据 | 位置 | 事实 |
|---|---|---|
| 未挂载模块 A | `src/editor_cards_geom.rs`（178 行，`:175-178` 为 `#[cfg(test)] #[path = "editor_cards_geom_tests.rs"] mod tests;`） | 不在 `src/editor.rs:11-46` 的 18 条 `#[path]` 声明中，也不在 `src/lib.rs` 任何 `mod` 中 |
| 未挂载测试 A | `src/editor_cards_geom_tests.rs`（133 行，8 个 `#[test]`） | 只有父模块 `editor_cards_geom.rs` 引用它，父模块未编译即整块不编译 |
| 未挂载模块 B | `src/editor_thumbs.rs`（64 行） | 同样未挂载；`:11` `use super::templates;`、`:62-64` `#[path = "editor_thumbs_tests.rs"] mod tests;`，而该测试文件**不存在** |
| 悬空路径 | `src/editor.rs:11-46` | 无 `mod templates;`；模板模块实际是 `crate::editor_templates`（`src/lib.rs:62`），故 `editor_thumbs.rs:11` 接入后会编译失败 |
| 悬空注释 | `src/editor_cards_geom.rs:26` | 注释提到 `editor_cards_input.rs`（T-88c T02 尚未创建的文件） |
| 关键数字 | 实测 `cargo test --offline --locked -- --list` | 编译 **305** 用例；文本 `#[test]` **314**；差 **9** = 8（`editor_cards_geom_tests.rs`）+ 1（`src/update/sha256_pure.rs::matches_known_sha256_vectors`，`src/update/mod.rs:32-33` 的 `#[cfg(not(windows))]`，仅 Linux 编译，已由 ubuntu CI 覆盖） |
| 文档失实 | `docs/testing.md:27` | 已列 `editor_cards_geom_tests.rs`「卡片网格几何」——修 H1 后变真；`docs/testing.md:28`「内联单测（…事件分发…）」失实：`src/ui_form_events.rs` 无任何 `#[test]`，内联单测实际只有 `src/ui_metrics.rs:75,89` 两项 |

递归展开 `src/lib.rs`/`src/main.rs` 的 mod 树实测（脚本见 §1.4）：可达 324 文件、不可达 3 个（`editor_cards_geom.rs`、`editor_cards_geom_tests.rs`、`editor_thumbs.rs`）。

### 1.2 方案抉择

**结论：两个模块都挂载，`editor_thumbs_tests.rs` 本轮补齐；否决「先移出文件回 T-88c 再引入」。**

| 备选 | 评价 | 结论 |
|---|---|---|
| **A. `#[cfg(test)]` 挂载 + 补 `editor_thumbs_tests.rs`** | 8 项单测真跑；`editor_cards_geom.rs` 的生产消费者是 T-88c T02（卡片控件，尚未存在），非 `cfg(test)` 挂载会触发 `dead_code` 警告、`clippy -D warnings` 会红；`#[cfg(test)]` 挂载**零告警、零生产行为变化**，且 T-88c T02 一旦在非测试代码引用 `cards_geom`/`thumbs` 会立刻得到「模块不可见」的编译错误 → 自证式提醒去掉 `cfg(test)` | **采用** |
| B. 直接非 `#[cfg(test)]` 挂载 + `#![allow(dead_code)]` | 需在文件顶部加 `#![allow(dead_code)]`，给未来留了一个不清理就长期存在的告警豁免 | 否决 |
| C. 先删除 `editor_thumbs.rs` 回 T-88c 再引入 | 丢掉 T-88c T01 已提交成果（`f3b1aba`/`b01f3e4`），且与 `docs/t88c-editor-cards-design.md` §6 的既定接口（`zones_of/template_zones/fit`）冲突，T02 要重写 | 否决 |
| D. 立即给 `cards_geom` 接一个生产调用以消除 dead_code | 会提前引入 T-88c 卡片逻辑，扩大本轮范围 | 否决 |

### 1.3 精确改动清单

| 文件 | 改动 | 预估行数 |
|---|---|---|
| `src/editor.rs`（70） | 在 `:44`（`template_menu` 声明）之后、`:45`（`ui`）之前插入 2 段（按模块名字母序 `template_menu` → `thumbs` → `ui`；`cards_geom` 插在 `canvas_ui`（`:19-20`）与 `command_ops`（`:21-22`）之间）：<br>`#[cfg(test)]`<br>`#[path = "editor_cards_geom.rs"]`<br>`mod cards_geom;`<br>`#[cfg(test)]`<br>`#[path = "editor_thumbs.rs"]`<br>`mod thumbs;`<br>并在 `editor.rs` 头部模块注释补一句：这两个模块的消费者是 T-88c T02 卡片控件，本轮先以 `#[cfg(test)]` 挂载保测试 | 70→**76** |
| `src/editor_thumbs.rs`（64） | ① `:11` `use super::templates;` → `use crate::editor_templates;`（调用点 `templates::get/equal_percent/cell_map` 不变，仍是 `editor_templates::{get, equal_percent, cell_map}`，`src/editor_templates.rs:44,49,61` 均为 `pub(crate)`）；② 文件头补一行说明 `#[cfg(test)]` 挂载现状与「T-88c T02 去掉外层 cfg(test)」；③ `:63` 的 `#[path = "editor_thumbs_tests.rs"]` 随新文件生效 | 64→**66** |
| `src/editor_thumbs_tests.rs` | **新建**：`use super::*;` + 4 项测试（见 §1.5） | 新增 ~**90** |
| `src/editor_cards_geom.rs`（178） | 仅 `:26` 注释更正：`editor_cards_input.rs` → 「T-88c T02 的卡片控件（`editor_cards*.rs`）」；不改代码 | 178（不变） |
| `docs/testing.md`（110） | ① `:27` 保留 `editor_cards_geom_tests.rs`，追加 `editor_thumbs_tests.rs`；② `:28` 删「事件分发」，改为「内联单测（`ui_metrics` 尺寸约束、页签分组覆盖）」 | 110（不变） |
| `scripts/check-repo-gates.ps1` | **新建**（见 §1.4） | 新增 ~**170** |

> 边界说明：`editor_cards_geom.rs` 178 行不动；`editor_thumbs.rs` 66 行；`src/editor.rs` 76 行。均 ≤200。

### 1.4 新门禁脚本 `scripts/check-repo-gates.ps1`

零新依赖（只用 PowerShell 5.1 内置 + `git`），**UTF-8 with BOM**（中文 `Write-Host` 在 PS 5.1 必须带 BOM，照 `scripts/probe-t39.ps1:1` 的 `﻿` 前缀）。

```powershell
# 仓库门禁：单文件 ≤200 行 / i18n 四语言 ==200 行 / mod 树覆盖（无孤儿 .rs）/
#           #[path] 目标存在 / app.manifest 版本与 Cargo.toml 一致 / PROBE 探针名清单与脚本一致
param([switch]$Quiet)
$ErrorActionPreference = 'Stop'
# ... $root = Split-Path -Parent $PSScriptRoot; $fail = 0; function Fail($m){...; $script:fail++}
```

**检查项（每条失败记 1 条，末尾统一 `exit 1`）**：

| # | 检查 | 实现要点 | 当前基线预期 |
|---|---|---|---|
| G1 | `src/**/*.rs` 行数 ≤ 200 | `Get-ChildItem -Recurse -Filter *.rs` → `(Get-Content).Count` | 通过（最大 200） |
| G2 | `src/i18n/{en,ja,zh_cn,zh_tw}.rs` 各 **== 200** 行 | 4 文件逐一断言 | 通过（200×4） |
| G3 | **无孤儿 `.rs`**：从 `src/lib.rs`、`src/main.rs` 递归展开 `mod X;`（同目录 `X.rs` 或 `X/mod.rs`）与 `#[path = "..."] mod Y;`（相对当前文件所在目录），`src/**/*.rs` 必须全部可达（`lib.rs`、`main.rs`、`mod.rs` 例外） | 正则 + 栈遍历；不可达文件逐个 `Fail "孤儿文件：<路径>"` | 修 H1 前失败 3 个；修后通过 |
| G4 | 每个 `#[path = "..."]` 目标文件存在 | 遍历所有声明，`Test-Path` | 修 H1 前失败 1 个（`editor_thumbs_tests.rs`）；修后通过 |
| G5 | `app.manifest` 的 `assemblyIdentity version="X.0"` == `Cargo.toml` `[package] version` + `.0`，且 `Cargo.lock` 的 `rust-fancyzones` 版本一致 | 三个正则取值比较 | 通过（2.0.120 / 2.0.120.0） |
| G6 | `scripts/probe-t33.ps1`、`scripts/probe-t39.ps1` 的 `$expectedProbes` 名字全部能在对应 `--probe` 输出里找到（可选：只在传 `-RunProbes` 时执行；CI 由实跑探针步骤覆盖） | 静态检查默认跳过；不引入运行依赖 | 通过 |

**退出码约定**：`0` = 全部通过；`1` = 至少一条失败（逐条打印 `FAIL [Gx] ...` 与汇总 `门禁失败：N 项`）。
**与 `.tmp` 的关系**：脚本只读仓库、不落盘（不建 `.tmp`），符合 `docs/temp-files.md` 与 `tmp-hygiene`。

**为什么 G1–G5 足够挡「假绿」**：G3/G4 直接消除「文件在 `src` 下但没编译」这类盲区（本轮 H1 的根因）；G1/G2 把 200 行硬顶与 i18n 硬顶从「人工自查」变成 CI 断言；G5 消除 `app.manifest` 手写版本漂移。
**「`#[test]` 文本数 == 编译用例数」不直接做门禁**：Windows 上必然差 1（`sha256_pure.rs` 受 `#[cfg(not(windows))]` 门控，`src/update/mod.rs:32-33`），在 Linux 上又差 8（若 H1 未修）。正确口径 = 「孤儿文件 0」（G3）+ 双平台 `cargo test`（CI 矩阵已含 `ubuntu-latest`，`build.yml:71-74`），这一组合已能保证每个 `#[test]` 至少在一个平台编译执行。

### 1.5 测试清单（`src/editor_thumbs_tests.rs`，4 项）

| # | 测试名 | 断言 |
|---|---|---|
| 1 | `template_zones_match_editor_templates_grid` | 对 `0..editor_templates::TEMPLATES.len()`（6 个：`editor_templates.rs:10-39`）逐一：`template_zones(i)` 的分区数 == `rows*cols`，且与 `zones_from_grid(&equal_percent(rows), &equal_percent(cols), &cell_map(rows, cols))` 完全相等（同源）；越界索引回退默认 2×2（4 分区） |
| 2 | `zones_of_normalizes_grid_layout_into_unit_square` | 构造 `EditorLayout`（`uuid/name/kind="grid"/spacing=0/show_spacing=false/sensitivity_radius=20`、`grid: Some(GridInfo{rows:2, cols:2, row_percent:[5000,5000], col_percent:[5000,5000], cell_map:[[0,1],[2,3]]})`、`canvas: None`）与 `TargetMonitor{label:"t", work_w:1920, work_h:1080}`；断言 `zones_of(...).len() == 4`，每个分区 `left>=0.0 && right<=1.0 && top>=0.0 && bottom<=1.0 && right>left && bottom>top`（`GridInfo` 字段见 `src/editor_grid.rs:14-21`） |
| 3 | `fit_maps_linearly_into_bounds` | `fit(&zone(0.25,0.25,0.75,0.75), RECT{0,0,100,100})` == `RECT{25,25,75,75}`；偏移框 `RECT{10,20,110,120}` 同 rel 尺寸平移；离框归一化值（`-0.2` / `1.2`）被 clamp 到框内 |
| 4 | `fit_floors_one_pixel_and_handles_degenerate_bounds` | 框退化（`right<=left` 或 `bottom<=top`）返回空 `Vec`；1×1 框内多个分区每个至少 1px 且不越框（`right<=bounds.right && bottom<=bounds.bottom`）；空分区列表返回空 |

> 8 项既有 `editor_cards_geom_tests.rs` 用例随 `#[cfg(test)] mod cards_geom;` 生效，`cargo test` 预期 **305 → 317** 编译用例（305 + 8 + 4）。
> `docs/testing.md` 行 27 的编辑器测试文件清单随本次同步（不改行数）。

### 1.6 风险与回退

| 风险 | 说明 | 缓解 |
|---|---|---|
| R1-1 | `#[cfg(test)]` 挂载后 `clippy --all-targets -D warnings` 可能报模块内 `dead_code`（如某函数只有注释提及、测试未覆盖） | 先跑 `cargo clippy --offline --locked --all-targets -- -D warnings`；若报某函数未用，把它纳入 §1.5 的测试断言或在同文件内合并到已测函数（不改外部接口） |
| R1-2 | `editor_thumbs.rs` 的 `use crate::editor_templates` 在 `cfg(test)` 下解析正常，但 T-88c T02 去掉 `cfg(test)` 时需同时评估是否要 `use super::templates` 风格统一 | 文档已注明：T-88c T02 启用时**只删 `#[cfg(test)]` 一行**，不改其他代码 |
| R1-3 | `docs/testing.md:28` 删除「事件分发」后有人以为丢了覆盖 | 在 `docs/testing.md` 该行注明「事件分发走 `ui_form_events.rs` 的运行时路径，无独立单测（T-90 修正失实声明）」 |
| 回退点 | 若 G3 门禁在 CI 上误报（编码/路径问题），可先仅在 windows job 运行、`fail-fast: false` 已允许其它 job 继续；门禁脚本本身可单独 `-SkipModTree` 开关临时降级（不建议长期） |

---

## 2. H2 CI 门禁缺口

### 2.1 现状实证

| 证据 | 位置 | 事实 |
|---|---|---|
| CI check 步骤 | `.github/workflows/build.yml:89-99` | 仅 `cargo fmt --all -- --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`、`cargo build --locked` |
| Windows 冒烟 | `build.yml:101-122` | 只断言 `Select-String -Pattern 'PROBE PASS' -Quiet`（`:116`），**不校验数量**；只看 `--core --probe` |
| 资源版本校验 | `build.yml:124-156` | 校验 exe 的 FileVersion/ProductVersion（来自 `build/build/version_info.rs` 读 `CARGO_PKG_VERSION`），**不校验 `app.manifest`** |
| version 作业 | `build.yml:42-62` | 只核对 `Cargo.toml` ↔ `Cargo.lock` ↔ tag；`app.manifest:3` 的 `2.0.120.0` 无校验 |
| 探针脚本未接入 | `build.yml` 全文 | `grep -n "probe-t39\|probe-t33\|smoke-p2"` 仅命中注释 `:301` |
| 200 行 / i18n 行数 | `build.yml` 全文 | 无任何检查 |
| probe-t33 断言松 | `scripts/probe-t33.ps1:83` | `PROBE SUMMARY: \d+ passed, 0 failed`（不锁 `passed` 数）；`:24-27` 拷贝 5 个隔离配置，`:85` 只比对 `settings.json` 1 个哈希 |
| probe-t39 断言硬编码 | `scripts/probe-t39.ps1:119` | `PROBE SUMMARY: 6 passed, 0 failed`（数量写死；`:98-105` 的 `$expectedProbes` 有 6 项） |
| 探针硬编码 exe 路径 | `probe-t33.ps1:7` `app\rust-fancyzones.exe`；`probe-t39.ps1:8` 同 | CI 无 `app\`；`build.ps1:69` 的 `cargo build --release --locked --offline` 在 CI 会因 `--offline` 失败（CI 需联网拉 crate，除非缓存齐备）→ **CI 不能直接跑 `build.ps1`** |

### 2.2 方案与 CI 步骤（精确 yaml）

**原则**：CI 不引入 release 构建、不跑 `build.ps1`；用 `check` job 已产出的 debug exe（`build.yml:98-99` 的 `cargo build --locked` → `target/debug/rust-fancyzones.exe`）跑两个探针脚本（脚本新增 `-ExePath` 参数，默认仍是 `app\rust-fancyzones.exe` 以保持本地用法不变）。

`.github/workflows/build.yml` 在 `Build (debug)`（`:98-99`）之后、`Probe smoke`（`:101-122`）之前/之后插入（建议替换原 `Probe smoke` 步骤，见 §2.6 风险）：

```yaml
      - name: Repo gates (200 行 / i18n / mod 树 / manifest 版本)
        if: runner.os == 'Windows'
        shell: pwsh
        run: ./scripts/check-repo-gates.ps1

      - name: Core probe t33 (Windows, isolated config)
        if: runner.os == 'Windows'
        shell: pwsh
        run: ./scripts/probe-t33.ps1 -ExePath 'target\debug\rust-fancyzones.exe'

      - name: Editor probe t39 (Windows, isolated config)
        if: runner.os == 'Windows'
        shell: pwsh
        run: ./scripts/probe-t39.ps1 -ExePath 'target\debug\rust-fancyzones.exe'
```

**现有 `Probe smoke`（`:101-122`）处置**：`probe-t33.ps1` 做的事与它重叠（同一个 `--core --probe`，但断言更严：7 项 probe 名 + 汇总数量 + 退出码 + 隔离副本哈希 + 真实配置哈希）。**建议删除该内联步骤**，只保留 `probe-t33.ps1` 一个入口（一处维护）。若担心回退成本，可先保留（两步并存）——**需主理人拍板（§10 Q-1）**。

**CI 上 `probe-t33.ps1` 的适配性**：
- `:23-27` 读 `$env:LOCALAPPDATA\Microsoft\PowerToys\FancyZones` 真实配置——CI runner 上不存在 → `Copy-Item` 全部跳过、`$realHashBefore` 为 `$null`（`:34-36`）、`:86` 的 `if ($realHashBefore)` 跳过 → **无副作用**。
- `:29-31` 若 `settings.json` 缺失会写一份最小 `{"properties":{}}` 到隔离目录。
- 由 `RUST_FANCYZONES_CONFIG_DIR` 隔离（`:39`），脚本 `finally` 清理（`:91-94`）。
- 探针本体 `--core --probe` 已由现有 CI 证明可在 runner 上跑通（v2.0.120 的 M7 步骤）。

**CI 上 `probe-t39.ps1` 的适配性**：`--editor --probe` 走 `src/editor.rs:52-54` 的 `probe::run()`，经 grep 确认 `editor_probe*.rs` 不创建窗口、不枚举显示器（只有 `check_reload` 用 `Watcher` + 离屏像素比对），CI 无桌面也可跑。

### 2.3 探针脚本改造

**`scripts/probe-t33.ps1`（94 → ~108 行）**

| 改动 | 位置 | 内容 |
|---|---|---|
| ① 加 `-ExePath` | `:2-3` 参数块 | `param([string]$ExpectedVersion = '', [string]$ExePath = '')`；`:7` 改为 `$core = if ($ExePath) { if ([System.IO.Path]::IsPathRooted($ExePath)) { $ExePath } else { Join-Path $root $ExePath } } else { Join-Path $root 'app\rust-fancyzones.exe' }` |
| ② 汇总锁数量 | `:83` | `Assert-Pass ($probe.Text -match ("PROBE SUMMARY: {0} passed, 0 failed" -f $expectedProbes.Count)) '汇总 N 通过 0 失败'` |
| ③ 5 个隔离副本全哈希 | `:24-37` 与 `:85` | 拷贝时记录 `$stageHashes[$name] = (Get-FileHash ...)`；`:85` 改为逐个比对 `@('settings.json','applied-layouts.json','custom-layouts.json','layout-hotkeys.json','editor-parameters.json')` 中**本次存在的**文件（`.bak` 文件不算）；每项一条 `Assert-Pass`（文案：`隔离配置未被改写：<name>`）；真实配置同理已有 `:86-88` |
| ④ 版本断言 | `:73` 不变 | `rust-fancyzones-core $ExpectedVersion`（`--core --version` 行为） |

**`scripts/probe-t39.ps1`（136 → ~148 行）**

| 改动 | 位置 | 内容 |
|---|---|---|
| ① 加 `-ExePath` | `:4` 参数块 | 同 t33 写法；`:8` 定位 `$editor` |
| ② 汇总锁数量 | `:119` | `"PROBE SUMMARY: {0} passed, 0 failed" -f $expectedProbes.Count`（T-88c 未来扩到 7 项时自动跟随，不再手工改数字） |
| ③ 真实配置哈希已有（`:67-74`、`:125-130`） | 不改 | CI 上目录不存在时循环为空，天然跳过 |

> **两处保留但不在 CI 断言的项目**：`probe-t39.ps1:112`、`:113` 的 `$lines`/`startswith` 逻辑与 `:121-124` 的 `.bak` 与写回落盘断言保持原样（CI 上同样生效）。
> **BOM 要求**：两个 `.ps1` 均已是 UTF-8 BOM；修改时用保留 BOM 的编辑器/`[System.IO.File]::WriteAllText($p, $text, (New-Object System.Text.UTF8Encoding($true)))`，否则 PS 5.1 读中文会乱码并导致 `Assert-Pass` 标签判断失效。

### 2.4 门禁脚本接入（`check-repo-gates.ps1`）

见 §1.4；CI 只在 `runner.os == 'Windows'` 运行（脚本用 Windows 路径处理，避免在 ubuntu pwsh 下踩路径分隔符差异）。

### 2.5 测试与门禁断言清单

| 断言 | 期望 |
|---|---|
| `./scripts/check-repo-gates.ps1` 退出码 | 0（修完 H1 后） |
| 本地 `probe-t33.ps1`（默认 `app\` 下 release exe） | 13/13 通过、`PROBE SUMMARY: 7 passed, 0 failed`（7 项 probe 名全中） |
| 本地 `probe-t39.ps1`（默认 `app\` 下 release exe） | 15/15 通过、`PROBE SUMMARY: 6 passed, 0 failed` |
| CI `check (windows-latest)` | 新增 3 步全绿；`ubuntu-latest` 不受影响（`--locked` 仍可跑） |
| CI `check (ubuntu-latest)` | `cargo test --locked` 覆盖 `sha256_pure.rs` 的 1 项非 Windows 测试（`update/mod.rs:32-33`） |

### 2.6 风险与回退

| 风险 | 说明 | 缓解 |
|---|---|---|
| R2-1 | CI runner 上 `probe-t33.ps1` 的覆盖层/像素校验依赖桌面会话，可能 flaky | 先在 PR 上跑 2 次观察；如 flaky 把该步设 `continue-on-error: true` 并在 `docs/TASKS.md` 登记；不阻塞合并（仅 `check` 的 fmt/clippy/test/build 保持硬门禁） |
| R2-2 | `probe-t39.ps1` 写隔离目录 `.tmp\config-test-t39`，CI 仓库根可用 `.tmp`（`.gitignore` 已忽略） | `finally` 清理已实现（`:133-136`）；CI 无需额外步骤 |
| R2-3 | `check-repo-gates.ps1` 中文输出在 PS 5.1/CI 乱码 | 强制 UTF-8 BOM；`Write-Host` 不用 emoji；失败信息用 `FAIL [Gx] <ascii path>` 便于日志检索 |
| R2-4 | 删除现有 `Probe smoke` 步骤失去「`--core --probe` 只要有 PROBE PASS」的粗校验 | `probe-t33.ps1` 是其严格超集；若保留两步也不冲突（只是多 ~10 秒） |
| 回退点 | CI 新增步骤与 `-ExePath` 参数彼此独立：可单独回退脚本参数（默认行为不变）而不影响 CI；也可单独去掉工作流步骤，脚本本地用法不受影响 |

---

## 3. H3 PROC-01 编辑器参数协议

### 3.1 现状实证

| 证据 | 位置 | 事实 |
|---|---|---|
| 托盘拉起编辑器 | `src/tray_actions.rs:48-65` | `open_editor`：本体没跑就 `start_fz()`（`:49-51`）；`last_start` 在 800ms 内则 `sleep(800)`（`:52-56`）；直接 `shell_open_args(editor, EDITOR_FLAG, ...)`（`:59`）；**全程不写 `editor-parameters.json`** |
| 唯一写参数处 | `src/fzcore/editor.rs:51-98` `save_parameters()` | 仅被 `toggle()`（`:108`）调用；`toggle` 是**热键**路径（`fzcore/commands*.rs` 调） |
| 参数文件读取与回退 | `src/editor_params.rs:34-66` | 文件缺失/坏 JSON/无 `monitors` → `TargetMonitor::default()`（`:18-25`：`label "—"`, `1920×1080`）→ 编辑器按单屏 1080p 预览 |
| 面板路径 | `src/ui_form_apply.rs:76-78` `list_double_click()` → `crate::fzcore::editor::launch_editor()` | 同样不写参数、也不起本体 |
| 本体启动 | `src/fzcore/app.rs:85-100` | 启动流程已 `state::with`、`find_mouse::reload`、`desktop::init`、`window_props::hydrate`、`watch::start_events`（`:96`）——**没有写参数** |
| 消息号占用 | `keyboard.rs:30,32`（`+3`, `+7`）、`drag_mouse.rs:18`（`+4`）、`new_window.rs:17`（`+5`）、`watch_event.rs:23`（`+6`）、`find_mouse.rs:39`（`+8`） | `WM_APP+3..=+8` 全部占用；**`+9` 空闲**；无集中登记表（各模块各自定义 + 3 处互异单测：`find_mouse.rs:163-168`、`new_window.rs:150-152`、`watch_event.rs:124-136`） |
| 已有窗口查找能力 | `src/platform/win_role_process.rs:1-33` | 只有 `pids_by_class`/`kill_class_in_dir`（内部用 `FindWindowW`）；无「按类返回 HWND」公开函数 |
| API 可用性 | `windows 0.62.2` 本地核对 | `SendMessageTimeoutW(hwnd,msg,wparam,lparam,SEND_MESSAGE_TIMEOUT_FLAGS,utimeout,u32)->LRESULT`；`SMTO_ABORTIFHUNG=2`、`SMTO_BLOCK=1`、`SMTO_NORMAL=0`（`WindowsAndMessaging`）；`IsWindow(Option<HWND>)->BOOL` |
| 边界文件 | `src/fzcore/app_runtime.rs` **196 行**、`src/fzcore/app.rs` 185、`fzcore/editor.rs` 115、`tray_actions.rs` 140 | `app_runtime.rs` 只剩 4 行余量 → **必须先腾行** |

### 3.2 方案抉择

| 备选 | 评价 | 结论 |
|---|---|---|
| **A. 本体启动末尾无条件写一次 + 打开前 `WM_APP_EDITOR_PARAMS` 请求重写（`SendMessageTimeoutW` ≤500ms），托盘侧加「等本体窗口就绪」轮询** | 同时覆盖「托盘已开本体」「本体启动瞬间」「热键/面板/托盘三条拉起路径」；消息同步返回可判断成败；不阻塞 UI 超过 500ms；不新增进程/协议文件 | **采用** |
| B. 托盘自己写 `editor-parameters.json`（调 `fzcore::editor::save_parameters`） | 依赖本体 `state`（`state::with` 的 `settings`/`applied` 在同进程未初始化）；托盘进程多装一份显示器枚举与 `applied` 序列号逻辑，且与本体写入竞争（谁是最新？） | 否决 |
| C. 托盘 → 本体 `PostMessage`（异步，不等回执） | 无法保证拉起编辑器前写完；比 `sleep` 好但仍是竞态 | 否决 |
| D. 用文件锁/参数文件时间戳做「就绪」判定 | 需新协议与超时语义，复杂 | 否决 |
| E. 改 `build.ps1`/自启脚本预先写参数 | 只覆盖启动一瞬间，显示器变化后失效 | 否决 |

**关键设计决策**：
1. **本体启动末尾写一次**（`app.rs`，在 `watch::start_events` 之后、进入消息循环前）：覆盖「托盘刚起本体 → 参数已就绪」这一最常见场景，让 800ms `sleep` 不再是必需（仍保留但可缩短，见下）。
2. **打开前请求**：`fzcore::editor::request_save_parameters(timeout_ms)` 发 `WM_APP_EDITOR_PARAMS` 让本体同步写参数并在 `LRESULT` 回 1/0（`SendMessageTimeoutW` 使 UV 线程阻塞 ≤500ms）。
3. **托盘 `open_editor` 的等待逻辑**：`start_fz()` 后如果本体窗口在 1s 内没出现，按原逻辑照常拉起编辑器（用现有参数文件兜底）；出现则直接发请求（请求本身带 500ms 超时）→ 总阻塞上限 1.5s，比原 `sleep(800)` 更**确定**且多数情况下 0 等待（窗口已在则直接请求，请求成功 <1ms）。
4. **保留 `sleep` 兜底但缩短**：`last_start` 在 300ms 内的既有 `sleep(800)` 改为不设盲睡，改为「轮询 `platform::hwnd_by_class(CORE_WINDOW_CLASS)`，每 50ms 一次、上限 1000ms」；轮询到即退出。**若 1000ms 内没等到，不报错、直接拉起编辑器**（与原行为一致）。
5. **面板路径**（`ui_form_apply.rs:77`）：改调 `launch_editor_with_params()`（先请求、再拉起）。面板与托盘是同一进程；`launch_editor_with_params` 同时被托盘与面板复用。

### 3.3 精确改动清单

| 文件 | 改动 | 预估行数 |
|---|---|---|
| **`src/fzcore/messages.rs`**（新） | `WM_APP` 常量集中登记（7 个，全部 `pub(crate)`）：`WM_APP_KB_KEY = WM_APP+3`、`WM_APP_DRAG_MOUSE = +4`、`WM_APP_NEW_WINDOW = +5`、`WM_APP_CONFIG_CHANGED = +6`、`WM_APP_KB_UP = +7`、`WM_APP_FIND_MOUSE = +8`、**`WM_APP_EDITOR_PARAMS = +9`**；文件头写「占号规则：新消息取下一个未用号段并在本表登记，附冲突单测」；`#[cfg(test)] #[path = "messages_tests.rs"] mod tests;` | 新增 ~**55** |
| **`src/fzcore/messages_tests.rs`**（新） | ① 7 个常量两两互异；② 7 个常量都 `> WM_APP` 且 `<= WM_APP + 15`（防越界到 `WM_APP+16` 后与其它自定义消息冲突）；③ 保留原 3 处交叉断言语义（`WM_APP_CONFIG_CHANGED != KB_KEY/DRAG/NEW_WINDOW`） | 新增 ~**45** |
| `src/fzcore/keyboard.rs`（195） | 常量 `:30`/`:32` 改为 `pub(crate) use super::messages::{WM_APP_KB_KEY, WM_APP_KB_UP};`（2 行替换 4 行，**−2 行**，196→193），保留 `WM_APP` 的 `use`（若不再直接使用则从 `use windows::...` 去掉，避免 unused） | 195→**193** |
| `src/fzcore/drag_mouse.rs`（180） | `:18` 常量删除，改 `pub(crate) use super::messages::WM_APP_DRAG_MOUSE;` | 180→**179** |
| `src/fzcore/new_window.rs`（153） | `:16-17` 常量改为 `pub(crate) use super::messages::WM_APP_NEW_WINDOW;`（−1） | 153→**152** |
| `src/fzcore/watch_event.rs`（158） | `:23` 常量改为 `pub(crate) use super::messages::WM_APP_CONFIG_CHANGED;`（同时 T03 会大改本文件，见 §5） | 随 T03 结算 |
| `src/fzcore/find_mouse.rs`（172） | `:38-39` 常量改为 `pub(crate) use super::messages::WM_APP_FIND_MOUSE;` | 172→**171** |
| `src/fzcore/drag.rs` | `:33` 的 `pub(crate) use drag_mouse::WM_APP_DRAG_MOUSE;` 保持不变（re-export 链不变，调用点零改动） | 不变 |
| `src/fzcore/app_runtime.rs`（**196**） | ① 腾行：把 3 条不依赖 `WindowData` 的计时器分支（`TIMER_FLASH` `:124-128`、`TIMER_ROTATE` `:130-134`、`TIMER_FIND_MOUSE` `:141-145`）搬进新 `app_timers.rs`，原处换 2 行 `WM_TIMER if crate::fzcore::app_timers::handles(wparam.0) => { crate::fzcore::app_timers::run(wparam.0); LRESULT(0) }`（净省 ~7 行）；② 新增 1 个分支（4 行）：`m if m == crate::fzcore::messages::WM_APP_EDITOR_PARAMS => { crate::fzcore::editor::on_params_request() }`；③ `WM_DISPLAYCHANGE` 分支（`:150` 附近）追加 `let _ = crate::fzcore::editor::save_parameters();`（+1 行） | 196→**193** |
| **`src/fzcore/app_timers.rs`**（新） | `handles(timer: usize) -> bool`、`run(timer: usize)`：分派 `flash::on_timer()` / `rotation_preview::on_timer()` / `find_mouse::on_timer()`（3 个 `TIMER_*` 常量均 `pub(super)`，fzcore 内可见：`flash.rs:15`、`rotation_preview.rs:18`、`find_mouse.rs:41`）；`#[cfg(test)]` 内联 2 项（`handles` 只对 3 个 timer 为真、其它 timer 为假） | 新增 ~**60** |
| `src/fzcore/app.rs`（185） | 在 `:96` `super::watch::start_events(hwnd);` 之后加 2 行：`// 编辑器参数：本体一起就把显示器/工作区写到 editor-parameters.json（失败不阻塞启动）`<br>`let _ = super::editor::save_parameters();` | 185→**188** |
| `src/fzcore/editor.rs`（115） | ① 新增 `pub(crate) const EDITOR_PARAMS_WAIT_MS: u32 = 500;`；② 新增 `pub(crate) fn on_params_request() -> LRESULT`（`save_parameters()` 成功 → `LRESULT(1)`，失败 `log(...)` → `LRESULT(0)`）；③ 新增 `pub fn request_save_parameters(timeout_ms: u32) -> bool`（`platform::hwnd_by_class(role::CORE_WINDOW_CLASS)` → `SendMessageTimeoutW(Some(hwnd), messages::WM_APP_EDITOR_PARAMS, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG|SMTO_BLOCK, timeout_ms, Some(&mut result))` → 返回 `result != 0`）；④ 新增 `pub fn launch_editor_with_params() -> bool`（`let _ = request_save_parameters(EDITOR_PARAMS_WAIT_MS); launch_editor()`）；⑤ `save_parameters` 的写盘改走 `store::replace_verified`（见 §4.3 第 6 行） | 115→**~165** |
| `src/platform/win_role_process.rs`（33） | 新增 `pub fn hwnd_by_class(class: &str) -> Option<HWND>`（`FindWindowW` + `!hwnd.0.is_null()`）；`pids_by_class` 改为复用它（`if let Some(hwnd) = hwnd_by_class(class) { ... }`） | 33→**~45** |
| `src/tray_actions.rs`（140） | `open_editor`（`:48-65`）改为：① 若 `pids_by_class(CORE_WINDOW_CLASS).is_empty()` → `start_fz()`；② `wait_core_window(1000)`：循环 `hwnd_by_class(CORE_WINDOW_CLASS).is_some()` 每 50ms，最多 1000ms（新增私有 fn，~12 行）；③ `let _ = crate::fzcore::editor::launch_editor_with_params();` 替代 `shell_open_args(...)`（失败球泡提示改为读返回值；`launch_editor_with_params` 内 `launch_editor` 返回 bool） | 140→**~152** |
| `src/ui_form_apply.rs`（79） | `:77` `crate::fzcore::editor::launch_editor();` → `crate::fzcore::editor::launch_editor_with_params();` | 79（不变） |
| `src/lib.rs`（91） | 无需改（`fzcore` 已在 `src/lib.rs:64` 作为 `pub mod fzcore`） | 91（不变） |

**`src/fzcore/mod.rs`**：新增 `pub(crate) mod messages;`、`pub(crate) mod app_timers;`（2 行，44→46）。

### 3.4 共享知识（协议与常量）

```
WM_APP 号段表（唯一登记处 src/fzcore/messages.rs）
  WM_APP + 3  WM_APP_KB_KEY         键盘钩子按键（keyboard.rs）
  WM_APP + 4  WM_APP_DRAG_MOUSE     拖拽鼠标钩子（drag_mouse.rs）
  WM_APP + 5  WM_APP_NEW_WINDOW     新窗口出现（new_window.rs）
  WM_APP + 6  WM_APP_CONFIG_CHANGED 配置变更（watch_event.rs）
  WM_APP + 7  WM_APP_KB_UP          按键释放（keyboard.rs）
  WM_APP + 8  WM_APP_FIND_MOUSE     晃动触发（find_mouse.rs）
  WM_APP + 9  WM_APP_EDITOR_PARAMS  写编辑器参数请求（新增，同步回执）
  → 下一个可用号：WM_APP + 10（新消息必须先登记 + 在 messages_tests.rs 加互异断言）
```

**协议时序**（托盘/面板 → 本体）：

```
Tray/Form                Core(hidden window)              editor-parameters.json
  |-- start_fz() (若未运行) -->|                              |
  |-- wait_core_window(≤1000ms, 50ms 步长) ------------------>|
  |-- SendMessageTimeoutW(WM_APP+9, timeout=500ms) -->|       |
  |                                                  |-- save_parameters() -->| (replace_verified)
  |<- LRESULT(1 成功 / 0 失败 / 超时返回 0) ----------|       |
  |-- launch_editor() --> ...                                |
```

- `EDITOR_PARAMS_WAIT_MS = 500`（`fzcore/editor.rs`）；`WAIT_CORE_WINDOW_MS = 1000`（`tray_actions.rs` 私有）。
- `SendMessageTimeoutW` 超时或失败 → 视为「参数可能是旧的」→ 仍拉起编辑器（与现状等价，不新增阻塞或报错）。
- **UI 阻塞上限**：托盘 `open_editor` 全程 ≤ 1000ms（等窗口）+ 500ms（等回执）= 1500ms，且都是 `Sleep`/同步消息，不在托管 UI 渲染线程；面板 `list_double_click` 只走 500ms 上限（`hwnd_by_class` 立即返回，无等待循环）。
- 失败路径一律 `log(...)`（`app_runtime::log`）或忽略，不弹窗、不阻塞。
- **不写 `.bak`**：`editor-parameters.json` 是一次性参数文件（`docs/upstream-parity-audit.md:112` EDT-02 裁决），走 `store::replace_verified`（有写锁 + 临时文件 + 回读校验，无 `.bak`）。

### 3.5 测试与门禁断言

| # | 测试/断言 | 位置 |
|---|---|---|
| 1 | 7 个 `WM_APP` 常量两两互异 + 落在 `(WM_APP, WM_APP+16]` | `fzcore/messages_tests.rs` |
| 2 | `app_timers::handles` 只认 `TIMER_FLASH/TIMER_ROTATE/TIMER_FIND_MOUSE`，其它（含 `TIMER_WATCH=1`）为假 | `app_timers.rs` 内联 |
| 3 | `save_parameters()` 在 `RUST_FANCYZONES_CONFIG_DIR` 隔离下写出可被 `editor_params::load_target_in` 读回的文件（已有 `editor_probe` 覆盖读取；新增 1 项对写→读往返：`label/work_w/work_h` 与 `TargetMonitor::default()` 不同即可） | 复用 `editor_probe_checks::probe_target` / 新测试放 `fzcore/editor_tests.rs`（不存在文件，需新建 ~50 行，或放现有 `settings_tests.rs` 不贴切 → **新建 `src/fzcore/editor_tests.rs`**） |
| 4 | `request_save_parameters(0)` 在无本体窗口时返回 `false`（不 panic、不阻塞） | `fzcore/editor_tests.rs`（`hwnd_by_class` 查无窗口的类名 → `false`） |
| 5 | 手动验收 | `probe-t39.ps1` 不覆盖本路径（它是 `--probe` 直调）；由 QA 人工真机：托盘右键「布局编辑器」在**多屏**下打开 → 编辑器预览比例与目标屏一致；托盘未运行时点「布局编辑器」→ 本体被拉起后编辑器仍读到参数；设置面板双击布局列表打开编辑器同样生效 |
| 6 | 回归 | `probe-t33.ps1`（`--core --probe` 内部 `save_parameters` 不应影响只读断言）、`probe-t39.ps1` |

> 待新增 `src/fzcore/editor_tests.rs`（~50 行）：`save_parameters_roundtrips_via_load_target_in`、`request_without_core_window_returns_false`、`params_request_handler_returns_one_or_zero`（用 `RUST_FANCYZONES_CONFIG_DIR` + 临时目录；注意不要用真实配置目录）。

### 3.6 风险与回退

| 风险 | 说明 | 缓解 |
|---|---|---|
| R3-1 | 托盘 `open_editor` 在新逻辑下仍可能因本体慢启动拿不到参数 | `wait_core_window(1000)` 后仍 `request`（500ms）；失败照常拉起（不劣化现状） |
| R3-2 | `SendMessageTimeoutW` 打本体主线程：若本体正忙（如拖拽每帧）会慢 ≤500ms | `SMTO_ABORTIFHUNG` 在挂起时立即返回；超时即放弃；`on_params_request` 只做 `monitor::all()` + `store::replace_verified`（几毫秒） |
| R3-3 | `monitor::all()` 在主线程调用枚举显示器（可能有数十毫秒） | 与 `--probe` 现有调用一致（`probe` 也走 `monitor::all`），可接受；不缓存 |
| R3-4 | 常量迁移 `pub(super)` → `pub(crate)` 会否破坏现有 `pub(super)` 可见性假设？ | 由更宽（`pub(crate)`）替代更窄，所有原调用点仍可见；`drag.rs:33` 的 re-export 保持 |
| R3-5 | `app_runtime.rs` 腾行后接近 200 行 | 目标 193；若仍 >200，则把 `WM_TIMER(1)` 分支与 `poll_watcher(data)` 搬进 `app_timers.rs`（改签名传 `&mut WindowData`，见 §11 风险 R3） |
| 回退点 | H3 全部为增量 API（`request_save_parameters`/`launch_editor_with_params`）；回退只需 `tray_actions`/`ui_form_apply` 改回旧调用并删除 `WM_APP_EDITOR_PARAMS` 分支（保留 `save_parameters` 启动写入也可独立保留） |

---

## 4. H4 写盘并发原子性

### 4.1 现状实证

| 证据 | 位置 | 事实 |
|---|---|---|
| 备份在锁外 | `src/store_io.rs:106-112` | `write_verified` 先 `fs::copy(file, &bak)`（`:110`）再调 `replace_verified`（`:112`）；`WriteLock::acquire()` 在 `replace_verified` 内部 `:68` |
| 锁实现 | `src/store_io_lock.rs:24-35` | `CreateMutexW("Local\\FancyZonesConfigWrite")` + `WaitForSingleObject(5000ms)`；`Drop`（`:46-55`）`ReleaseMutex` + `CloseHandle`；非 Windows 用 `static PROCESS_LOCK: Mutex<()>`（`:14`, `:40`）**非重入** |
| 导出面 | `src/store.rs:12` | `pub(crate) use store_io::{backup_path, replace_verified, write_verified};`（无 `with_write_lock`） |
| 恢复写层 | `src/backup_restore_apply.rs:13-73` | `apply_plan`：预检段 `:20-37`、写入段 `:38-71` 均**无外层锁**；每文件 `store::replace_verified(&bak, cur)`（`:52`）写 `.restore.bak`、`write_entry`（`:101-112`）按类型走 `Store::save_to`/`applied_io::apply_restored`/`write_verified`；失败时 `failure_message`（`:76-98`）**只回滚当前文件**，不回滚已成功写入的更早文件 |
| 备份导出 | `src/backup_export.rs:46-65` | `export_to`：`:54` `fs::copy(dest,&bak)` 在 `store::replace_verified`（`:56`）之外，无锁 |
| 参数文件 | `src/fzcore/editor.rs:89-97` | 固定 `editor-parameters.json.tmp` 名 + `fs::write` + `fs::copy`；无锁、无回读校验；`fs::remove_file` 忽略错误 |
| 现有防死锁用例 | `src/store_io_tests.rs:28-41` | `write_lock_is_released_on_failure_and_no_nested_deadlock`：故障注入后 `write_verified` 仍能成功（证明锁释放、且 `write_verified → replace_verified` 的当前单层加锁不死锁） |
| 隐式嵌套危险 | `apply_plan` 内 `write_entry` 的 `settings.json` 分支走 `Store::save_to` → `store_io::write_verified` → `replace_verified`；若外层加锁，非 Windows 的 `Mutex` 会**自锁死**（`std::sync::Mutex` 不可重入），Windows 上 `WaitForSingleObject` 同线程递归成功但 `Drop` 只 `ReleaseMutex` 一次 → 持有计数残留 | 必须做**线程级可重入**（见 §4.2） |
| 边界 | `src/store.rs` **190 行**（只剩 10 行余量） | 不要在 `store.rs` 新增函数体，只在 `:12` 的 `use` 行上加一个名字 |

### 4.2 方案抉择

| 备选 | 评价 | 结论 |
|---|---|---|
| **A. `WriteLock` 改为线程级可重入（thread_local 深度计数），`store::with_write_lock` 为唯一外层入口；`write_verified`/`export_to`/`apply_plan` 整体在锁内；恢复失败逆序回滚** | 改动集中在 `store_io_lock.rs` + 2 个调用方；对外签名不变；`replace_verified` 的既有公开语义保持；嵌套加锁安全（Windows/非 Windows 统一） | **采用** |
| B. 提供 `replace_verified_locked` 内部函数，调用方负责持锁 | 需要「忘记持锁就是 bug」的隐式契约；3 个模块（store_io/backup_export/backup_restore_apply）+ `Store::save_to` 都要改成带锁版本，漏一处就回归；且 `Store::save_to` 是 `pub` 的（`store.rs`）不好拆 | 否决 |
| C. 用文件锁（`CreateFileW` + `LOCKFILE_EXCLUSIVE_LOCK`）替代命名互斥 | 引入新协议；跨进程已由命名互斥覆盖 | 否决 |
| D. 只把 `fs::copy` 移进 `replace_verified` 内部（不动嵌套） | 无法覆盖 `export_to`（备份文件在另一个路径）与 `apply_plan`（多文件事务） | 否决 |
| `WriteLock` 不重入但改 `apply_plan` 不调 `write_verified` | 需重写 `write_entry` 的 3 个分支（复制 `Store::save_to` 逻辑），易与写层漂移 | 否决 |

**核心不变量（写进 `store_io_lock.rs` 文件头注释）**：
> 同一线程内可多次 `acquire()`（深度计数），只有深度 0→1 时真正创建/等待系统互斥，深度 1→0 时释放并 `CloseHandle`；跨线程/跨进程仍互斥（Windows 命名互斥量 + 非 Windows `Mutex` 的 `PROCESS_LOCK` 继续用于跨线程，重入判断在它**之前**）。

> 注意：非 Windows 的 `PROCESS_LOCK` 是 `static Mutex<()>`，被「同进程内其他线程」看到；重入深度必须与它配合：仅当本线程 `DEPTH == 0` 才去 `PROCESS_LOCK.lock()`，否则直接 `DEPTH += 1`。这样同一线程嵌套不会二次 `lock()` 自锁。

### 4.3 精确改动清单

| # | 文件 | 改动 | 预估行数 |
|---|---|---|---|
| 1 | `src/store_io_lock.rs`（56） | 顶层加 `thread_local! { static DEPTH: Cell<u32> = const { Cell::new(0) }; }`；`struct WriteLock { held: bool, handle: HANDLE }`（`held=false` 表示重入分支，不持新句柄）；`acquire()`：`if DEPTH.with(|d| d.get()) > 0 { DEPTH += 1; return Ok(WriteLock{held:false,handle:default}) }` → 否则（Windows 或非 Windows）取得系统锁后 `DEPTH = 1; held=true`；`Drop`：`DEPTH -= 1`，仅当 `held && DEPTH == 0` 时才 `ReleaseMutex`+`CloseHandle`（Windows）/ 释放 `MutexGuard`（非 Windows——需把 guard 存进结构体，可改用 `Option<MutexGuard<'static,()>>` 字段并 `#[cfg]` 分平台）。文件头注释写不变量 | 56→**~100** |
| 2 | `src/store_io.rs`（127） | ① 新增 `pub(crate) fn with_write_lock<T>(f: impl FnOnce() -> T) -> io::Result<T>`：`let _lock = lock::WriteLock::acquire()?; Ok(f())`；② `write_verified` 改为在 `with_write_lock` 闭包内做「`fs::copy` → `replace_verified` → 失败时读 `.bak` 回滚」**并删除 `write_verified` 内部原有的无锁备份逻辑**（现 `:106-123` 整体重排；`replace_verified` 保持原样，内部仍 `WriteLock::acquire()` → 重入分支立即通过） | 127→**~150** |
| 3 | `src/store.rs`（190） | **仅** `:12` 一行：`pub(crate) use store_io::{backup_path, replace_verified, with_write_lock, write_verified};`（不改行数） | 190（不变） |
| 4 | `src/backup_export.rs`（160） | `export_to` 的 `:46-65`：`store::with_write_lock(|| { ...build_backup 前的目录创建不含锁... })` 包裹「`let bak…` → `fs::copy` → `store::replace_verified` → 失败回滚」；`build_backup` 留在锁外（只读）。注意闭包返回 `Result<(), String>` → `with_write_lock` 泛型 `T = Result<(),String>`，外层 `?` 处理 | 160→**~168** |
| 5 | `src/backup_restore_apply.rs`（112） | ① `apply_plan` 整段（预检 + 写入）包进 `store::with_write_lock(|| {...})`（返回 `RestoreSummary`，无需 `?` 处理：`with_write_lock(|| apply_plan_locked(...)).unwrap_or_else(|_| 加锁超时的 summary)`）；② 新增 `fn apply_plan_locked(plan, config_dir) -> RestoreSummary`（原内容）；③ 写入段新增 `applied: Vec<(PathBuf, PathBuf)>`（已写文件 + 其 `.restore.bak`），每成功写 1 个 push；④ `write_entry` 失败时：先构造失败文案（原 `failure_message`），再**逆序回滚** `applied` 里每一项（`fs::read_to_string(bak)` → `store::replace_verified(target, &cur)`），每项结果追加进错误文案（成功/失败都说明），再回滚当前文件（原逻辑）；⑤ 新增私有 `fn rollback(applied: &[(PathBuf, PathBuf)], msg: &mut String)`（~35 行）；⑥ `.restore.bak` 也被重入锁覆盖（原 `:52` `store::replace_verified` 已带锁） | 112→**~170** |
| 6 | `src/fzcore/editor.rs`（115） | `:89-97` 替换为：`store::replace_verified(&file, &text).map_err(|e| format!("写 editor-parameters.json 失败：{e}"))?;` —— **无 `.bak`**（EDT-02 裁决）；保留 `fs::create_dir_all(&dir)`（`:90`，`replace_verified` 不建目录）；`serde_json::to_string` 保留 | 115→**~110**（净 −5，后面 T04 再加 ~50） |
| 7 | `src/store_io_tests.rs`（64） | 新增 4 项测试（见 §4.5） | 64→**~150** |
| 8 | `src/backup_restore_tests_apply.rs`（现存 ~120） | 新增 1 项「第 3 个文件写失败 → 逆序回滚前 2 个」的端到端测试（若该文件超 200，放新 `src/backup_restore_tests_rollback.rs`） | ~120→**~170** 或新建 ~60 |

**为什么 `apply_plan` 的加锁超时不 panic**：`with_write_lock` 返回 `io::Result<T>`；锁超时（5s）时给 `RestoreSummary { failed: 1, error: Some("等待配置写互斥量超时".into()), .. }` —— 与现有失败路径风格一致（`RestoreSummary` 字段：`failed/skipped/applied/restore_bak/error`，见 `backup_restore_apply.rs` 使用处）。

### 4.4 共享知识（锁语义 API）

```
store_io_lock.rs（私有于 store_io）
  struct WriteLock { held: bool, ... }        // held=false 为同线程重入分支
  WriteLock::acquire() -> io::Result<WriteLock>
    // 线程内重入：DEPTH>0 → DEPTH+=1，不触碰系统锁；DEPTH==0 → 取系统锁后 DEPTH=1
  Drop：DEPTH-=1，且仅 held && DEPTH==0 时释放系统锁（ReleaseMutex+CloseHandle / MutexGuard drop）

store_io.rs（经 store.rs:12 导出）
  pub(crate) fn with_write_lock<T>(f: impl FnOnce() -> T) -> io::Result<T>
  pub fn write_verified(file: &Path, json: &str) -> io::Result<()>        // 语义不变；备份也在锁内
  pub(crate) fn replace_verified(file: &Path, text: &str) -> io::Result<()> // 语义不变（无 .bak）；可安全嵌套

使用约定（新增）
  · 需要「多个写操作原子化」的调用方：store::with_write_lock(|| { ... })，闭包内可自由调 write_verified / replace_verified / Store::save_to
  · 禁止在闭包外先备份再进闭包（会被锁外并发写穿透）
  · 写盘失败回滚也必须在同一闭包内完成（拿到的锁才是同一把）
```

### 4.5 测试清单（`store_io_tests.rs` +4，`backup_restore_tests_apply.rs` +1）

| # | 测试名 | 断言 |
|---|---|---|
| 1 | `write_lock_is_reentrant_within_same_thread` | 线程内 `with_write_lock(|| { let _ = with_write_lock(|| write_verified(...)); })` 两次嵌套都成功（非 Windows 也不死锁）；`DEPTH` 归零后可再次从别的线程获取，且外层还在时子线程 acquire 被阻塞直到外层退出（用 `std::sync::mpsc` + `recv_timeout` 断言） |
| 2 | `write_verified_takes_backup_under_the_same_lock` | 线程 A：`with_write_lock(|| { std::thread::sleep(150ms); write_verified(file, "A2") })`；线程 B：随机 10ms 后 `write_verified(file, "B1")`；断言最终文件内容与 `.bak` 是「A2 的备份 = A1」且「B1 的备份 = A2（B 在后）」——即两线程的「备份 + 覆盖」互不交错（无「B 备份读到 A 半写」）。用 2 线程 + 200ms 上限避免偶发 |
| 3 | `replace_verified_keeps_public_signature_on_nested_call` | `write_verified` 内部 `replace_verified` 重入后 `WriteLock` 深度归零（后续其它线程可立即成功），证明 Drop 只释放一次且不残留持有计数（用 2 线程各 5 轮写验证） |
| 4 | `export_to_backup_is_written_under_lock` | 在 `with_write_lock` 中调用 `export_to`（模拟嵌套）成功且 `.bak` 为旧内容；失败回滚后目标文件是旧内容 |
| 5 | `apply_plan_rolls_back_all_applied_files_in_reverse` | 构造 3 差分的 `RestorePlan`（settings.json / applied-layouts.json / custom-layouts.json），让第 3 个目标目录/文件只读失败（Windows 上把目标父目录 ACL 只读较难 → 用「让第 3 个目标路径是目录」的注入方式：直接把 `config_dir/custom-layouts.json` 建成目录 → `write_verified` 的 `fs::copy` 失败）；断言 summary.failed==1、前 2 个文件回到确认时内容、`error` 文案含「已回滚」三次信息 |

> 若测试 5 的「目录占位」注入在 Windows 上 `fs::copy` 报错路径不确定，改用 `store_io_tests.rs` 已有 `force_next_tmp` 注入故障（`store_io.rs:17-25`，`#[cfg(test)]`）：让下一次临时文件路径指向已存在目录 → `fs::write` 失败。此机制已在 `store_io_tests.rs:33-35` 验证可用。

### 4.6 风险与回退

| 风险 | 说明 | 缓解 |
|---|---|---|
| R4-1 | 可重入深度计数在 panic 展开时不减（`panic="abort"` 生产下进程终止，无影响；测试下 panic 可能影响同线程后续测试） | `Drop` 减计数；测试里避免 panic 路径；`DEPTH` 用 `Cell<u32>` + `saturating_sub` |
| R4-2 | `apply_plan` 逆序回滚失败时文案过长 | 文案逐条拼接，最多 3-4 条（`BACKUP_FILES` 数量 5，`backup_format.rs`）；不影响行数 |
| R4-3 | `store.rs` 190 行临界：加 `with_write_lock` 名字到现有 `use` 行不改行数 | 若 fmt 把该行拆成多行（超过 100 列会拆）→ 用 `#[rustfmt::skip]` 或把 `pub(crate) use` 拆成 2 行仍 ≤200；实测 `cargo fmt --all -- --check` 后 `wc -l` 复核 |
| R4-4 | `write_verified` 重排后行为变化（锁粒度更粗：备份 + 覆盖 + 回滚一次锁） | 这是本项的目的；`store_io_tests.rs:28-41` 原用例仍须通过（锁释放 + 无嵌套死锁） |
| R4-5 | `.restore.bak` 也被锁重入覆盖（原 `:52` 已带锁）→ 变慢 | 锁是线程内重入，无额外等待；变慢不可测 |
| 回退点 | `WriteLock` 的可重入改造可单独回退（回到当前实现）；`with_write_lock` 不改变 `write_verified` 既有调用方签名，回退 `with_write_lock` 只需恢复 `write_verified` 的锁外备份（即当前代码） |

---

## 5. H5 句柄/监听线程生命周期

### 5.1 现状实证

| 证据 | 位置 | 事实 |
|---|---|---|
| 无单实例守卫 | `src/fzcore/watch_event.rs:63-112` | `start_events(host)` 每次都 `FindFirstChangeNotificationW` + `std::thread::spawn`；两次调用 → 两个线程共享 `STOP`/`HOST`；先退出者在 `:110` 把 `HOST.store(0)` 清掉，另一线程仍在跑（但 `notify_host(0)` 直接返回 → 静默失效） |
| 不 join | `:115-117` | `stop_events()` 只 `STOP.store(true)`；线程最多 500ms（`WAIT_SLICE_MS`，`:26`）后才感知；主线程若已 `DestroyWindow`，线程仍可能 `PostMessageW` 旧 `HWND`（`:55-56`，`PostMessageW` 对已销毁窗口返回错误，不会崩但产生日志噪声） |
| 停止入口 | `src/fzcore/app_runtime.rs:175`（`panic_free_hooks`） | 由 `src/fzcore/app.rs:174` 在消息循环退出、`drop(Box::from_raw(raw))` 之后调用 → 窗口此时已 DestroyWindow |
| 钩子安装顺序 | `src/fzcore/find_mouse_hook.rs:55-56` | `install()` 先 `TARGET.store(target)` 再 `HOOK.lock()`/`SetWindowsHookExW`；若装钩失败，`TARGET` 仍被写了（后续未装钩也无回调，问题轻微，但语义上是「先写目标再装钩」） |
| 类注册竞态 | `src/fzcore/find_mouse_win.rs:22-45` | `ensure_class()` 用 `AtomicBool CLASS_READY` 无锁双检；并发时两个线程都可能 `RegisterClassW`，第二个返回 0 → `return false`（把已注册当失败）；`GetLastError()==ERROR_CLASS_ALREADY_EXISTS(1410)`（`windows 0.62` 常量存在）未处理 |
| `GetDC` 未判空 | `src/fzcore/find_mouse_win.rs:126` | `let screen = GetDC(None);` 后直接 `UpdateLayeredWindow(... Some(screen) ...)`；`ReleaseDC(None, screen)` 在 `:148` 无条件调用 |
| HWND 静态散落 | 14 处 `static …AtomicIsize`（见下） | `drag_mouse.rs:30` TARGET、`find_mouse.rs:45` HOST、`find_mouse_hook.rs:33` TARGET、`find_mouse_win.rs:22` WINDOW、`flash.rs:19` HOST、`keyboard.rs:176` HOOK_TARGET、`layout_label_win.rs:17` WINDOW、`new_window.rs:20` ACTIVE_MONITOR、`new_window.rs:23` HOST、`rotation_preview.rs:22` HOST、`watch_event.rs:28` HOST、`platform/windows.rs:73` **OUT_HANDLE（stdout/console 句柄，不是窗口 → 排除）**、`ui.rs:13` SETTINGS_HWND、`update_ui.rs:34` HOST_HWND。**实读定案**：14 个候选中排除 2 个 —— `platform/windows.rs:73 OUT_HANDLE`（stdout 句柄，非 HWND）与 `new_window.rs:20 ACTIVE_MONITOR`（`:50` 存 `m.handle` ← `monitor.rs:106 hmon.0 as isize`，`:60` 读出传 `viewport::by_handle(raw: isize)` → 是 **HMONITOR 不是 HWND**，保留 `AtomicIsize`）→ **实际替换 12 处** |
| 边界 | `keyboard.rs` **195**、`ui.rs` **187**、`drag_mouse.rs` 180、`layout_label_win.rs` 118、`rotation_preview.rs` 147 | 替换 `AtomicIsize` 为 `AtomicHwnd` 时**不得增加行数**（import 行尽量复用已有 `use`，或 `use crate::atomic_hwnd::AtomicHwnd;` 占一行 → 需在别处省 1 行） |

### 5.2 方案抉择

| 备选 | 评价 | 结论 |
|---|---|---|
| **`AtomicHwnd` 封装放新建 `src/atomic_hwnd.rs`** | 语义清晰（HWND 原子槽 + `IsWindow` 校验），与 `w32.rs`（控件样式常量 129 行）不混；`fzcore`、`platform`、`ui`、`update_ui` 都能用；`lib.rs` 加 1 行声明 | **采用** |
| 放进 `src/w32.rs`（129 行 +~45 → 174） | 混「控件样式/消息封装」与「句柄原子槽」两类职责；`w32.rs` 的文档注释（`:1-4`）明确是控件层 | 否决（可选） |
| 放进 `src/w32_types.rs`（119 行） | 那是「按 C 布局定义的结构体」（`WNDCLASSEXW` 等），不含逻辑 | 否决 |
| `STOP`/`HOST` 改成 `Mutex<Option<JoinHandle>>` 单实例 | 最简单直接：`start_events` 若 `THREAD` 有活句柄先返回（仅刷新 `HOST`）；`stop_events` 取出句柄 `join()`（≤500ms）后再 `HOST.clear()` | **采用** |
| 用 `AtomicBool::compare_exchange` 单实例 | 需再管「线程结束但标志未清」的恢复路径，不如 `JoinHandle::is_finished()` 精确 | 否决 |
| `install` 改为「装钩成功后再写 TARGET」 | 语义更正确（失败不留悬空目标）；已装钩分支仅刷新 `TARGET` | **采用** |
| 12 处 `AtomicHwnd` 全替换 | 机械、可单测；但 `keyboard.rs` 195 行与 `ui.rs` 187 行临界 | **本轮全换**（排除 2 处非 HWND：`OUT_HANDLE`、`ACTIVE_MONITOR`；每处只换类型与属性，行数不增；风险批次见 §5.5） |

**`AtomicHwnd` API（共享知识）**：

```rust
//! 原子 HWND 槽（`HWND` 非 `Send`，以 `isize` 静态存储的统一封装）。
pub(crate) struct AtomicHwnd(AtomicIsize);

impl AtomicHwnd {
    pub(crate) const fn new() -> Self;                 // 0
    pub(crate) fn set(&self, hwnd: HWND);              // Release 存 isize
    pub(crate) fn clear(&self);                        // set(0)
    pub(crate) fn raw(&self) -> HWND;                  // 原值（不校验；0 → 无效 HWND）
    pub(crate) fn get(&self) -> Option<HWND>;          // 非 0 且 IsWindow(Some(h)) 为真
    pub(crate) fn get_unchecked(&self) -> Option<HWND>;// 非 0 即返回（热路径/钩子回调内不做系统调用）
}
#[cfg(test)]
#[path = "atomic_hwnd_tests.rs"]
mod tests;
```

- `#[cfg(windows)] mod atomic_hwnd;` 放 `src/lib.rs`（`mod w32;` 附近，`:83-85`）。
- 替换映射：`X.load(Ordering::Acquire)`（判 0 的）→ `X.get_unchecked()`（钩子回调/热路径：`find_mouse_hook.rs:93`、`drag_mouse.rs` TARGET）或 `X.get()`（其余需要有效窗口的场景：`flash`、`rotation_preview`、`new_window`、`watch_event`、`layout_label_win`、`update_ui`、`ui`）；`X.store(0, …)` → `X.clear()`；`X.store(hwnd.0 as isize, …)` → `X.set(hwnd)`。
- **行为变化**：`get()` 的 `IsWindow` 校验使「已销毁窗口」被当作 `None`（原代码会拿 stale HWND 继续调 `SetWindowPos`/`PostMessageW` 等失败 API）→ 属预期修复，不改变正常路径（窗口有效时返回值相同）。

### 5.3 精确改动清单

| # | 文件 | 改动 | 预估行数 |
|---|---|---|---|
| 1 | **`src/atomic_hwnd.rs`**（新） | 上述 API + 文件头说明；无 `unwrap/expect` | 新增 ~**45** |
| 2 | **`src/atomic_hwnd_tests.rs`**（新） | 4 项：`new_is_zero_and_get_is_none`、`set_then_raw_roundtrip`、`clear_makes_get_none`、`get_rejects_invalid_handle`（`set(HWND(1 as *mut c_void))`→`get()` 为 `None`，`raw()` 非 0）、`get_unchecked_returns_nonzero_handle` | 新增 ~**65** |
| 3 | `src/lib.rs`（91） | `#[cfg(windows)] mod atomic_hwnd;`（插在 `mod applied;` 前或 `mod w32;` 附近） | 91→**93** |
| 4 | `src/fzcore/watch_event.rs`（158） | ① `static HOST: AtomicHwnd = AtomicHwnd::new();`（替换 `:28`）② 新增 `static THREAD: Mutex<Option<std::thread::JoinHandle<()>>> = Mutex::new(None);`（+2 行）③ `start_events`：开头 `let mut slot = THREAD.lock()...; if slot.as_ref().is_some_and(|h| !h.is_finished()) { HOST.set(host); return; } *slot = Some(spawn(...))`（把 `let handle = THREAD.lock().take()`? 简化：若旧 handle 已 finished → 丢弃；再 `*slot = Some(std::thread::spawn(...))`）④ 线程体内去掉 `:110` 的 `HOST.store(0)`（改由 `stop_events` 清）⑤ `stop_events`：`STOP.store(true, Release); if let Some(h) = THREAD.lock()...take() { let _ = h.join(); } HOST.clear();`（join 最多 ~500ms）⑥ 线程内 `notify_host(HOST.get_unchecked()...)`（热路径判 0 即可，不额外 `IsWindow`） | 158→**~180**（若 >200 拆 `watch_event_tests.rs`，−40 → ~140） |
| 5 | `src/fzcore/find_mouse_hook.rs`（122） | ① `static TARGET: AtomicHwnd`；② `install(target)`：先取 `HOOK.lock()`，若已装 → `TARGET.set(target); return true`；未装 → `SetWindowsHookExW` 成功后再 `*slot = hook` + 重置 `DETECTOR` + `TARGET.set(target)`；失败返回 false 且**不写 TARGET**（+2 行）③ `post_trigger` 用 `TARGET.get_unchecked()` | 122→**~124** |
| 6 | `src/fzcore/find_mouse_win.rs`（167） | ① `static WINDOW: AtomicHwnd`；`existing()` 用 `.get()`（`get()` 内已 `IsWindow`，去掉外层 `IsWindow` 调用 —— 净 0 行）② `ensure_class()`：加 `static CLASS_LOCK: Mutex<()> = Mutex::new(());`，双检 + `RegisterClassW(...) == 0` 时判 `GetLastError() == ERROR_CLASS_ALREADY_EXISTS` 视为已注册（+8 行）③ `present()` 的 `:126` `let screen = GetDC(None); if screen.is_invalid() { return; }`（+3 行） | 167→**~178** |
| 7 | `src/fzcore/flash.rs`（75） | `HOST: AtomicHwnd`；调用点改 `HOST.get()`（1-2 处） | 75（±0） |
| 8 | `src/fzcore/rotation_preview.rs`（147） | 同上 | 147（±0） |
| 9 | `src/fzcore/new_window.rs`（153） | `HOST: AtomicHwnd`（`:23`：`post_created` 用 `.get_unchecked()`）；**`ACTIVE_MONITOR` 确认是 `HMONITOR`（`:50` 存 `m.handle` ← `monitor.rs:106 hmon.0 as isize`；`:60-64` 读出传 `viewport::by_handle(raw: isize)`）→ 保留 `AtomicIsize`，不替换**（文件头 `use std::sync::atomic::{AtomicIsize, Ordering}` 不变，`AtomicHwnd` 另起一行 `use crate::atomic_hwnd::AtomicHwnd;`） | 153→**~152**（常量迁移在 T04 再 −1） |
| 10 | `src/fzcore/layout_label_win.rs`（118） | `WINDOW: AtomicHwnd` + `existing()` 用 `.get()` | 118（±0） |
| 11 | `src/fzcore/keyboard.rs`（**195**） | `HOOK_TARGET: AtomicHwnd`（+1 行 import；常量迁移已 −2 行 → 净 −1 → 194） | 195→**194** |
| 12 | `src/fzcore/drag_mouse.rs`（180） | `TARGET: AtomicHwnd`；`install` 路径同 `find_mouse_hook` 的语义（先装钩成功再写 TARGET，若结构相同则同改） | 180→**~181** |
| 13 | `src/fzcore/find_mouse.rs`（172） | `HOST: AtomicHwnd` | 172→**~172** |
| 14 | `src/ui.rs`（**187**） | `SETTINGS_HWND: AtomicIsize` → `AtomicHwnd`（`ui_open.rs:22`、`ui_form_window.rs:111` 的使用点：`load(SeqCst)` → `.get()`/`.raw()`；`store(0…)` → `.clear()`）；import +1 行 | 187→**~188** |
| 15 | `src/update_ui.rs`（156） | `HOST_HWND: AtomicHwnd`；`:49` `store` → `set`；`:57/:70` `load` → `.get()` | 156→**~157** |
| 16 | `src/platform/windows.rs`（183） | **不动**（`:73 OUT_HANDLE` 是 stdout/console 句柄，非 HWND；保留 `AtomicIsize`） | 183（不变） |

> **`new_window.rs:20 ACTIVE_MONITOR` 已实读定案（不是待定项）**：`:20` 注释「上一次前台窗口所在的显示器句柄」、`:50 ACTIVE_MONITOR.store(m.handle, …)`、`monitor.rs:106 handle: hmon.0 as isize`（`hmon` 为 `HMONITOR`）、`:59-65 active_monitor() -> Option<MonitorGeom>` 把 raw 传给 `viewport::by_handle(raw: isize)`（`viewport.rs:60`）。**是 `HMONITOR` 不是 `HWND`**，不满足 `AtomicHwnd::get()` 的 `IsWindow` 语义 → **保留 `AtomicIsize`，实际替换 12 处**（候选 14 − `OUT_HANDLE` − `ACTIVE_MONITOR`）。

### 5.4 测试清单

| # | 测试 | 位置 |
|---|---|---|
| 1 | `AtomicHwnd` 5 项（§5.3 第 2 行） | `atomic_hwnd_tests.rs` |
| 2 | `watch_events_start_is_single_instance_and_stop_joins`：调 `start_events(fake_host)` 两次（`fake_host` 用 `HWND(1 as *mut c_void)` 无效窗口，线程不会真收发消息：`notify_host` 用 `PostMessageW` 失败只写日志；或恒返回无效 HWND 即可）→ 线程数不翻倍（用 `THREAD.lock().unwrap().as_ref().is_some()` 断言）；`stop_events()` 返回耗时 < 1000ms 且 `THREAD` 为 `None` | `watch_event.rs` 内联或新 `watch_event_tests.rs` |
| 3 | `ensure_class_is_idempotent_after_first_call`（调两次仍 true） | `find_mouse_win.rs`（需真 `RegisterClassW`，测试环境可注册；已有类名唯一） |
| 4 | `install_rejects_or_leaves_target_untouched`（`install` 用非法目标不发生 panic；结构上验证失败分支不写 TARGET，可通过 `TARGET.get_unchecked().is_none()` 断言） | `find_mouse_hook.rs` 内联（仅当能安全调用 `install`；否则只断言 `post_trigger` 对 0 目标不 panic） |
| 5 | 回归：`watch_tests.rs`、`find_mouse_*_tests.rs`、`keyboard_tests.rs` 现有项全过 | 既有 |

> 注意：`watch_event.rs:149-157` 现有 `stop_signal_is_idempotent_and_notify_host_ignores_zero` 会调 `stop_events()` 两次 → 新实现 `stop_events` 幂等（`THREAD` 已 `None` 时直接 `HOST.clear()`）→ 用例保持通过。

### 5.5 风险与回退

| 风险 | 说明 | 缓解 |
|---|---|---|
| R5-1 | `stop_events` 在主线程 `join` 最多等 500ms（`WAIT_SLICE_MS`），退出路径感觉变慢 | 可把 `WAIT_SLICE_MS` 从 500 降到 200（线程响应更快；`FindNextChangeNotification` 循环仍每 200ms 检查 STOP）；或 `stop_events` 先 `STOP.store(true)` 后 `join`，`join` 在退出路径（`panic_free_hooks`）本就允许短暂等待（<1s 上限） |
| R5-2 | `AtomicHwnd::get()` 的 `IsWindow` 调用增加一次系统调用（每帧路径若用 `get()` 会变慢） | 热路径一律用 `get_unchecked()`（钩子回调、`notify_host`、`drag_mouse` TARGET）；只对「偶发路径」（flash/rotation_preview/new_window/watch/update_ui/ui）用 `get()` |
| R5-3 | `keyboard.rs` 194 / `ui.rs` 188 临界，import 行可能触发 fmt 拆行 | 实施后 `cargo fmt` + `wc -l` 复核；若超，把新增 `use` 合并进现有 `use crate::...` 组（Rust 支持 `use crate::{atomic_hwnd::AtomicHwnd, platform};`） |
| R5-4 | `find_mouse_win::ensure_class` 加锁后，若 `RegisterClassW` 因其它错误失败（非 1410），`CLASS_READY` 保持 false 且每次重试都加锁 | 失败路径返回 false（原行为）；`CLASS_LOCK` 只在首次，重试代价一次 `lock`，可接受 |
| R5-5 | `drag_mouse.rs` 的 `install` 结构与 `find_mouse_hook.rs` 是否相同需实读 | 实施时先读 `drag_mouse.rs:35-70`；若不同则不套用「先装钩再写 TARGET」，仅替换类型（不强改语义） |
| R5-6 | ~~13→12 处替换数量待定~~ **已定案：替换 12 处**（实读 `new_window.rs:20-65` + `monitor.rs:106` + `viewport.rs:60`：`ACTIVE_MONITOR` 存的是 `HMONITOR`，不是 `HWND`） | 实施前 `grep -rn "AtomicIsize" src/` 清点一次；改完 `src/` 应**只剩** `platform/windows.rs:73`（`OUT_HANDLE`）与 `new_window.rs:20`（`ACTIVE_MONITOR`）两处 `AtomicIsize` 静态 |
| 回退点 | `AtomicHwnd` 新增文件可删（`lib.rs` 一行）；`watch_event` 单实例/join 可单独回退（恢复 `stop_events` 只置 `STOP`）；`ensure_class` 锁可单独回退 | 各点独立 |

---

## 6. 文件清单总表

### 6.1 新增（8 个）

| 文件 | 预估行数 | 用途 | 任务 |
|---|---|---|---|
| `src/editor_thumbs_tests.rs` | ~90 | `editor_thumbs.rs` 4 项纯逻辑单测 | T01 |
| `scripts/check-repo-gates.ps1` | ~170 | 200 行 / i18n 200 行 / mod 树 / `#[path]` / manifest 版本 五门禁 | T01（CI 接入在 T05） |
| `src/fzcore/messages.rs` | ~55 | `WM_APP` 常量集中登记（7 个） | T04 |
| `src/fzcore/messages_tests.rs` | ~45 | 常量互异与区间断言 | T04 |
| `src/fzcore/app_timers.rs` | ~60 | 把 3 条 `TIMER_*` 分支搬出 `app_runtime.rs`（腾行）+ 内联 2 测试 | T04 |
| `src/fzcore/editor_tests.rs` | ~50 | `save_parameters` 往返 / 无本体请求返回 false / 处理器返回 1 或 0 | T04 |
| `src/atomic_hwnd.rs` | ~45 | `AtomicHwnd` 封装 | T03 |
| `src/atomic_hwnd_tests.rs` | ~65 | `AtomicHwnd` 5 项单测 | T03 |
| `src/backup_restore_tests_rollback.rs` | ~60 | （可选，若 `backup_restore_tests_apply.rs` 超 200 时新建）逆序回滚端到端 | T02 |

### 6.2 修改（28 个，现状 → 预估行数）

| 文件 | 现状 | 改后 | 改动摘要 | 任务 |
|---|---|---|---|---|
| `src/editor.rs` | 70 | ~76 | `#[cfg(test)]` 挂载 `cards_geom` + `thumbs` | T01 |
| `src/editor_thumbs.rs` | 64 | ~66 | `use crate::editor_templates`、注释 | T01 |
| `src/editor_cards_geom.rs` | 178 | 178 | 仅注释更正 | T01 |
| `docs/testing.md` | 110 | 110 | `:27` 加 `editor_thumbs_tests.rs`、`:28` 删「事件分发」 | T01 |
| `src/store_io_lock.rs` | 56 | ~100 | `WriteLock` 线程级可重入 | T02 |
| `src/store_io.rs` | 127 | ~150 | `with_write_lock`、`write_verified` 持锁包备份+回滚 | T02 |
| `src/store.rs` | 190 | 190 | `:12` `use` 行加 `with_write_lock` | T02 |
| `src/backup_export.rs` | 160 | ~168 | `export_to` 持锁 | T02 |
| `src/backup_restore_apply.rs` | 112 | ~170 | `apply_plan` 持锁 + 逆序回滚 | T02 |
| `src/store_io_tests.rs` | 64 | ~150 | +4 测试 | T02 |
| `src/backup_restore_tests_apply.rs` | ~120 | ~170 | +1 逆序回滚测试 | T02 |
| `src/fzcore/editor.rs` | 115 | ~165 | 参数文件走 `replace_verified`（T02）; `params` 请求 API（T04） | T02+T04 |
| `src/atomic_hwnd.rs` | — | 45 | （新） | T03 |
| `src/lib.rs` | 91 | ~93 | `mod atomic_hwnd;` | T03 |
| `src/fzcore/watch_event.rs` | 158 | ~180 | 单实例 + join + `AtomicHwnd` + 常量迁移 | T03（迁移部分 T04 结算） |
| `src/fzcore/find_mouse_hook.rs` | 122 | ~124 | 装钩顺序 + `AtomicHwnd` | T03 |
| `src/fzcore/find_mouse_win.rs` | 167 | ~178 | `ensure_class` 锁 + `GetDC` 判空 + `AtomicHwnd` | T03 |
| `src/fzcore/flash.rs` | 75 | 75 | `AtomicHwnd` | T03 |
| `src/fzcore/rotation_preview.rs` | 147 | 147 | `AtomicHwnd` | T03 |
| `src/fzcore/new_window.rs` | 153 | ~152 | `HOST` → `AtomicHwnd`（`ACTIVE_MONITOR` 是 `HMONITOR` 保留 `AtomicIsize`）+ 常量迁移 | T03（迁移 T04） |
| `src/fzcore/layout_label_win.rs` | 118 | 118 | `AtomicHwnd` | T03 |
| `src/fzcore/keyboard.rs` | **195** | ~194 | `AtomicHwnd` + 常量迁移 | T03（迁移 T04） |
| `src/fzcore/drag_mouse.rs` | 180 | ~181 | `AtomicHwnd` | T03 |
| `src/fzcore/find_mouse.rs` | 172 | ~171 | `AtomicHwnd` + 常量迁移 | T03（迁移 T04） |
| `src/ui.rs` | **187** | ~188 | `SETTINGS_HWND` → `AtomicHwnd` | T03 |
| `src/update_ui.rs` | 156 | ~157 | `HOST_HWND` → `AtomicHwnd` | T03 |
| `src/fzcore/messages.rs`(新) 等 | — | — | 见 6.1 | T04 |
| `src/fzcore/app.rs` | 185 | ~188 | 启动末尾 `save_parameters()` | T04 |
| `src/fzcore/app_runtime.rs` | **196** | ~193 | 搬 3 条 timer 分支 + 新分支 + displaychange 刷新 | T04 |
| `src/fzcore/mod.rs` | 44 | ~46 | `mod messages; mod app_timers;` | T04 |
| `src/platform/win_role_process.rs` | 33 | ~45 | `hwnd_by_class` | T04 |
| `src/tray_actions.rs` | 140 | ~152 | 等窗口 + 请求 + 拉起 | T04 |
| `src/ui_form_apply.rs` | 79 | 79 | `launch_editor_with_params()` | T04 |
| `scripts/probe-t33.ps1` | 94 | ~108 | `-ExePath` + 计数 + 5 副本哈希 | T05 |
| `scripts/probe-t39.ps1` | 136 | ~148 | `-ExePath` + 计数 | T05 |
| `.github/workflows/build.yml` | 590 | ~615 | 新增 3 步（或替换 1 步） | T05 |
| `Cargo.toml`/`Cargo.lock`/`app.manifest`/`CHANGELOG.md`/`docs/TASKS.md`/`docs/STATE.md` | — | — | 版本 2.0.120→2.0.121 + 台账 | T05 |

> 边界文件清单（实测 2026-12-30，HEAD `314ba38`）：`editor_ui_controls.rs` 199、`editor_preview.rs` 199、`fzcore/drag.rs` 199、`ui_about.rs` 198、`tray.rs` 197、`fzcore/overlay.rs` 196、`fzcore/app_runtime.rs` **196**、`fzcore/keyboard.rs` **195**、`fzcore/window_info.rs` 194、`fzcore/app_history.rs` 194、`update/archive.rs` 193、`fzcore/default_layouts.rs` 192、`ui_form_panes.rs` 192、`store.rs` **190**、`ui_open.rs` 189、`ui_form_save.rs` 191、`fzcore/commands_keyboard.rs` 189、`ui.rs` **187**、`fzcore/settings_tests.rs` 187、`fzcore/app.rs` 185、`fzcore/settings_load.rs` 200、`fzcore/window_move.rs` 200、`i18n/*.rs` 200×4（不动）。

---

## 7. 任务分解（5 个任务，按依赖排序）

| ID | 任务名 | 源文件 | 依赖 | 优先级 | 验收点 |
|---|---|---|---|---|---|
| **T01** | H1：挂载卡片模块 + 补 `editor_thumbs_tests.rs` + 修 `docs/testing.md` + 新建 `check-repo-gates.ps1` | `src/editor.rs`、`src/editor_thumbs.rs`、`src/editor_thumbs_tests.rs`(新)、`src/editor_cards_geom.rs`（注释）、`docs/testing.md`、`scripts/check-repo-gates.ps1`(新) | — | P0 | `cargo test --offline --locked` 编译用例 **305→317** 全绿（+8 既有 +4 新）；`cargo clippy --offline --locked --all-targets -- -D warnings` 零告警；`scripts/check-repo-gates.ps1` 退出 0（G1–G5 全过）；`wc -l` 各文件 ≤200 |
| **T02** | H4：可重入 `WriteLock` + `with_write_lock` + `write_verified`/`export_to`/`apply_plan` 持锁 + 逆序回滚 + 参数文件走 `replace_verified` | `src/store_io_lock.rs`、`src/store_io.rs`、`src/store.rs`、`src/backup_export.rs`、`src/backup_restore_apply.rs`、`src/fzcore/editor.rs`、`src/store_io_tests.rs`、`src/backup_restore_tests_apply.rs`（或新 `backup_restore_tests_rollback.rs`） | —（与 T03 可并行） | P0 | 新增 5 项测试全绿（含 `write_lock_is_reentrant_within_same_thread`、`write_verified_takes_backup_under_the_same_lock`、`apply_plan_rolls_back_all_applied_files_in_reverse`）；既有 `store_io_tests.rs` 3 项仍过；`cargo test` 全绿；`store.rs` ≤200 |
| **T03** | H5：`AtomicHwnd` + `watch_event` 单实例/join + `ensure_class` 锁 + `install` 顺序 + 12 处静态替换（14 候选排除 `OUT_HANDLE`/`ACTIVE_MONITOR`） | `src/atomic_hwnd.rs`(新)、`src/atomic_hwnd_tests.rs`(新)、`src/lib.rs`、`fzcore/watch_event.rs`、`fzcore/find_mouse_hook.rs`、`fzcore/find_mouse_win.rs`、`fzcore/flash.rs`、`fzcore/rotation_preview.rs`、`fzcore/new_window.rs`、`fzcore/layout_label_win.rs`、`fzcore/keyboard.rs`、`fzcore/drag_mouse.rs`、`fzcore/find_mouse.rs`、`ui.rs`、`update_ui.rs` | — | P0 | `AtomicHwnd` 5 项新测试 + `watch_event` 新测试全绿；`grep -rn "AtomicIsize" src/` 仅剩 2 处静态（`platform/windows.rs:73` OUT_HANDLE、`new_window.rs:20` ACTIVE_MONITOR），零 `AtomicHwnd` 漏换；`stop_events` 耗时 < 1s；`keyboard.rs` ≤200 |
| **T04** | H3：`WM_APP` 集中登记 + `WM_APP_EDITOR_PARAMS` 协议 + 本体启动写参 + 托盘/面板拉起前请求 + `app_runtime.rs` 腾行 | `fzcore/messages.rs`(新)、`fzcore/messages_tests.rs`(新)、`fzcore/app_timers.rs`(新)、`fzcore/editor_tests.rs`(新)、`fzcore/mod.rs`、`fzcore/app.rs`、`fzcore/app_runtime.rs`、`fzcore/editor.rs`、`fzcore/keyboard.rs`、`fzcore/drag_mouse.rs`、`fzcore/new_window.rs`、`fzcore/find_mouse.rs`、`fzcore/watch_event.rs`、`platform/win_role_process.rs`、`tray_actions.rs`、`ui_form_apply.rs` | T02、T03（同文件串行） | P0 | `messages` 互异测试 + `editor_tests` 3 项 + `app_timers` 2 项全绿；`app_runtime.rs` ≤200；`probe-t33.ps1` 13/13、`probe-t39.ps1` 15/15；人工真机：多屏托盘开编辑器预览比例正确 |
| **T05** | H2：CI 门禁接入 + 探针脚本 `-ExePath`/计数/哈希 + 版本与文档收尾 | `.github/workflows/build.yml`、`scripts/probe-t33.ps1`、`scripts/probe-t39.ps1`、`Cargo.toml`、`Cargo.lock`、`app.manifest`、`CHANGELOG.md`、`docs/TASKS.md`、`docs/STATE.md` | T01–T04 | P0 | 本地 `probe-t33.ps1`（默认 exe）13/13 且 `7 passed`；`probe-t39.ps1` 15/15 且 `6 passed`；`check-repo-gates.ps1` exit 0；CI `check (windows-latest)` 新增 3 步成功（首次 PR 实跑确认）；版本 2.0.121 五处同步；`cargo test` 数（预计 **~328**：305 + 8 + 4 + 5 + 2 + 3 + 1 + 混合新增）以实跑为准并写入 `docs/STATE.md` |

**实施顺序说明**：T01 先做（门禁脚本 G3/G4 通过后 CI 才可接入）；T02/T03 独立可并行；T04 依赖 T02（`fzcore/editor.rs` 写盘改动）与 T03（`watch_event.rs`、`find_mouse*.rs` 等文件），同文件串行避免冲突；T05 最后统一版本与 CI。
**为什么 T05 含版本号**：本轮是「一次交付」（用户已选定 H1–H5），按 `AGENTS.md:64` 最小版本号 +1 → 2.0.120→2.0.121；若主理人要求分多次提交，可每任务各自 bump（此时 TASK 表去掉版本号，由各任务自升），需拍板（§10 Q-2）。

---

## 8. 共享知识（跨任务约定）

1. **新消息号**：`WM_APP_EDITOR_PARAMS = WM_APP + 9`（`src/fzcore/messages.rs`）；**此后所有 `WM_APP` 号必须先在该文件登记 + `messages_tests.rs` 加互异断言**；下一可用号 `WM_APP + 10`。既有 6 个常量（`+3..=+8`）迁入 `messages.rs` 并由各模块 `pub(crate) use` 别名保留（调用点零改动）。
2. **`AtomicHwnd`**（`src/atomic_hwnd.rs`）：`new()/set(HWND)/clear()/raw()->HWND/get()->Option<HWND>/get_unchecked()->Option<HWND>`；热路径（钩子回调/`notify_host`/`drag_mouse`）只用 `get_unchecked()`，其它用 `get()`（带 `IsWindow`）。
3. **锁语义**：`WriteLock` 线程内可重入（`thread_local` `DEPTH`）；新增 `store::with_write_lock<T>(impl FnOnce() -> T) -> io::Result<T>`；**多步写盘必须整体在闭包内**（备份 / 覆盖 / 回滚同一把锁）；`write_verified` / `replace_verified` 签名不变。
4. **参数文件写盘**：`editor-parameters.json` 用 `store::replace_verified`（无 `.bak`，EDT-02 裁决）；**禁止**再出现固定名 `.tmp` 与无锁 `fs::copy`。
5. **`#[cfg(test)]` 挂载约定**：`editor_cards_geom` 与 `editor_thumbs` 当前 `#[cfg(test)]` 挂载；T-88c T02 首步是**删除 `#[cfg(test)]` 两行**（不改其它代码）并在 `docs/t88c-editor-cards-design.md` §10 标注。
6. **门禁口径**：`#[test]` 文本 314 与编译 305 的差 = 8（未挂载，T01 修复）+ 1（`sha256_pure.rs` 非 Windows，ubuntu CI 覆盖）；门禁不直接比数字，改比「孤儿文件 = 0」（G3）+ 双平台 test。
7. **CI 探针运行**：CI 不跑 `build.ps1`（其 `cargo build … --offline` 在 CI 无缓存时失败），用 `cargo build --locked` 产出的 `target\debug\rust-fancyzones.exe` 经 `-ExePath` 传给两个探针脚本；本地/发布按默认 `app\` 路径（`-ExePath` 缺省值）。
8. **PowerShell 文件编码**：所有 `scripts/*.ps1` 必须是 **UTF-8 with BOM**（PS 5.1 读中文必需）；`-ExePath` 用相对仓库根路径、脚本内部 `Join-Path $root`。
9. **`IsWindow` 语义**：`AtomicHwnd::get()` 对已销毁窗口返回 `None`（视为不存在），属行为修正；不改变窗口有效时的结果。
10. **不改的东西**：`platform/windows.rs:73 OUT_HANDLE`（stdout 句柄非 HWND）；`new_window.rs:20 ACTIVE_MONITOR`（**已实读确认是 `HMONITOR`**，保留 `AtomicIsize`）；不改 `probe-t39.ps1` 的 `.bak`/写回落盘断言；不新增 crate/框架；不改 `ui_*.rs` 功能逻辑（仅 `ui_form_apply.rs:77` 一行调用与 `ui.rs` 静态类型）。
11. **`--core --probe` 不写 `editor-parameters.json`**（**已实读确认**）：`src/fzcore/app.rs:30-32` 在创建互斥量/窗口/`state::with` **之前**就 `if args.iter().any(|a| a == "--probe") { return if super::probe::run() == 0 { 0 } else { 1 }; }`；`--core --version`/`--core --dump-zones` 走 `:33-35` 的 `diag::run(args)` 同样提前返回。全仓只有 `fzcore/editor.rs:51 save_parameters()` 写该文件（唯一调用点现为 `editor.rs:108` 热键 `toggle`；T04 新增 `app.rs` 启动末尾一处，**在 `:31` 之后**）。→ 探针进程不会改写隔离目录任何文件，**`probe-t33.ps1` 的 5 个隔离副本可全部纳入哈希断言**。

---

## 9. 测试与门禁清单（汇总）

**本地门禁（QA 逐项执行）**
- `cargo fmt --all -- --check`
- `cargo clippy --offline --locked --all-targets -- -D warnings`（零告警）
- `cargo test --offline --locked`（预计 305 → **~328**，以实跑为准；新增：+8 既有卡几何、+4 `editor_thumbs`、+4 `store_io_tests`、+1 回滚、+5 `atomic_hwnd`、+1~2 watch_event、+1 `ensure_class`、+7 `messages`/`app_timers`/`editor_tests`）
- `.\build.ps1 -NoRestart`（版本 2.0.121 构建）
- `scripts/probe-t33.ps1`（13/13，`PROBE SUMMARY: 7 passed`）与 `scripts/probe-t39.ps1`（15/15，`PROBE SUMMARY: 6 passed`）
- `scripts/check-repo-gates.ps1`（exit 0）
- 真实配置哈希零差异、`app\rust-fancyzones.exe` 版本资源 2.0.121
- 人工真机：托盘（本体未运行/已运行）打开编辑器读对参数；设置面板双击布局列表；多屏/单屏

**CI（T05 后）**
- `check (windows-latest)`：`check-repo-gates.ps1` + `probe-t33.ps1 -ExePath target\debug\rust-fancyzones.exe` + `probe-t39.ps1 -ExePath …`
- `check (ubuntu-latest)`：现有 fmt/clippy/test/build + `--version` 冒烟（不变，已覆盖 `sha256_pure` 非 Windows 测试）

**已知不可自动化（QA 真机）**
- 托盘右键「布局编辑器」在多屏下的目标显示器正确性（H3）
- 编辑器窗口预览比例与显示器几何一致
- 静默 `join` 带来的退出耗时体感（H5）

---

## 10. 待明确与需用户拍板

| 编号 | 事项 | 我的建议 |
|---|---|---|
| **Q-1** | CI 是否**删除**现有内联 `Probe smoke` 步骤（`build.yml:101-122`）并替换为 `probe-t33.ps1`？ | **建议替换**（`probe-t33.ps1` 是其严格超集；两步并存多花 ~10s 且两处维护）；如求稳可先并存 1 个 PR 观察 |
| **Q-2** | 版本号：整批 H1–H5 只在 T05 升一次 2.0.120→**2.0.121**，还是每任务各自 bump？ | **建议整批一次**（单次交付更清晰；`CHANGELOG.md` 单小节列 H1–H5） |
| **Q-3** | `editor_thumbs.rs` 的处置（挂载 + 补 4 项测试 vs 移出回 T-88c） | **建议挂载 + 补测试**（保住 T-88c T01 已提交成果与设计文档 §6 的接口；见 §1.2） |
| **Q-4** | H5 的 **12 处** `AtomicIsize` 是否本轮全部替换（含 `keyboard.rs:176`、`ui.rs:13`、`update_ui.rs:34`；`new_window.rs:20 ACTIVE_MONITOR` 与 `platform/windows.rs:73 OUT_HANDLE` 已排除） | **建议全换**（机械、可单测；若嫌面大可只换 `watch_event`+`find_mouse*`+`drag_mouse` 4 处共 7 个静态，其余登记，但收益减半） |
| **Q-5** | ~~`probe-t33.ps1` 的 5 个隔离副本哈希校验是否会被 H3 的 `save_parameters()` 破坏？~~ **已实读澄清，无需拍板** | `fzcore/app.rs:30-32`：`--probe` 在互斥量/窗口/`state::with` 之前 `return`，走 `super::probe::run()`；`diag` 路径 `:33-35` 同样提前返回 → **探针进程不执行启动末尾的 `save_parameters()`**；全仓 `editor-parameters.json` 唯一写点 `fzcore/editor.rs:51`。**结论：`probe-t33.ps1` 可对 5 个隔离副本全部做哈希断言（含 `editor-parameters.json`）**；CI 是在系统临时目录建隔离副本，不受真实配置影响 |

---

## 11. 风险登记（跨任务）

| 编号 | 风险 | 缓解 / 回退 |
|---|---|---|
| R-1 | `app_runtime.rs`（196）腾行不足 → 超 200 | 已设计搬 3 条 timer 分支（净省 ~7）；若仍紧，再把 `WM_TIMER(1)`+`poll_watcher(data)` 搬进 `app_timers.rs`（需传 `&mut WindowData`，把 `WindowData` 提为 `pub(super)`） |
| R-2 | `keyboard.rs`（195）/`ui.rs`（187）/`store.rs`（190）临界 | 新增 `use` 合并进现有 `use` 组；实施后 `cargo fmt` + `wc -l` 复核 |
| R-3 | H3 与 H5 都改 `watch_event.rs`、`find_mouse*.rs`、`keyboard.rs`、`drag_mouse.rs`、`new_window.rs` | 任务串行（T03 完成并过门禁后再做 T04）；同文件改动只做增量 |
| R-4 | 可重入 `WriteLock` 的 `thread_local` 计数与 panic | `Drop` 递减 + `saturating_sub`；`panic="abort"` 生产无展开风险 |
| R-5 | `probe-t33.ps1` 在 CI 的桌面依赖 flaky | 首次 PR 观察；必要时 `continue-on-error: true` 并登记 |
| R-6 | ~~H3 后 `--core --probe` 可能写 `editor-parameters.json`~~ **已排除**（§10 Q-5 实读：`app.rs:30-32` `--probe` 提前返回，不执行启动末尾 `save_parameters()`） | `probe-t33.ps1` 对 5 个隔离副本全部哈希断言；T05 首次 CI 实跑复核 |
| R-7 | 并行会话（若本轮期间出现）改动同一文件 | 开工前 `git status` 复核；只做增量、不回退他人改动；冲突以磁盘为准 |

---

## 12. 交付物与自检

- 本文件：`docs/t90-remediation-design.md`（新增，设计文档）。
- 自检：未改源码、未改版本号、未 commit/push；所有 `文件:行号` 均为 2026-12-30 在 HEAD `314ba38` 实测（`wc -l` / `sed -n` / `grep -n` / `cargo test -- --list`）；每条改动给出预估行数与 200 行边界处置；5 项各有「备选与否决理由」「共享知识」「测试断言」「风险与回退」；任务表 5 个、按依赖排序、每个 ≥3 文件。
