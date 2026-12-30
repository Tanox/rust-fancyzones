# 临时文件管理规范

> 维护者：Sut（[sutchan](https://github.com/sutchan)） · 更新日期：2026-12-30 · 适用版本：2.0.120

目标：仓库根目录保持整洁；临时文件的**产生、存放、清理**行为一致且可预期。

## 规则

1. **禁止在仓库根目录（或任何非约定位置）创建临时文件**。脚本中间产物、日志、缓存、下载文件、测试输出、调试打印、取证截图等，一律进 `.tmp\`。
2. **统一目录**：`<仓库根>\.tmp\`，唯一入口，不再有第二个临时目录。
   - PowerShell 脚本里用 `Join-Path $PSScriptRoot '.tmp'`（`build.ps1` 顶部的 `$tmp` 变量就是这个定义），不要在别处散写 `.tmp` 字符串字面量。
   - 手工命令/测试在仓库根目录执行，输出写相对路径 `.tmp\...`。
3. **自动创建**：写入前 `New-Item -ItemType Directory -Force`；`build.ps1` 启动时也会预建，保证目录始终可用。
4. **版本控制忽略**：`.gitignore` 已覆盖 `.tmp/`、`.tmp-*`、`*_tmp*`，目录内容永不入库。
5. **用完即删**：谁产生谁删除；整目录清理用 `.\build.ps1 -CleanTmp`（清空 `.tmp\` 后退出，不构建）。**唯一例外是 `.tmp\msvc-lib\`**：那是本机缺 Windows SDK 导入库时的编译依赖（`scripts\prepare-msvc-libs.ps1` 生成，`build.ps1` 自动 dot-source），`-CleanTmp` 会刻意保留它；确实要删就手动删完再重跑该脚本。
6. **需要长期留存的证据**（截图、基准数据）并入 `docs/` 或测试断言，不要赖在 `.tmp/` 里。
7. **测试配置副本**统一放 `.tmp\config-test\`（`$env:RUST_FANCYZONES_CONFIG_DIR` 指过去），测完删除——不再用 `%TEMP%`，避免机器上散落多个副本。

## 例外（不受本规范管辖）

- **`settings.json.tmp` / `applied-layouts.json.tmp`**：这是原子写盘的中转文件，必须与目标文件**同目录**（`fs::copy` 覆盖同路径才触发本体 FileWatcher 热加载），位于配置目录 `%LOCALAPPDATA%\Microsoft\PowerToys\FancyZones\`，与仓库临时目录无关。
- **`target\`、`app\`、`dist\`**：构建产物目录，按各自规则管理（见 `AGENTS.md`）。
