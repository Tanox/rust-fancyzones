# 落地页与 Vercel 部署

> 维护者：Sut（[sutchan](https://github.com/sutchan)） · 更新日期：2026-12-31 · 适用版本：2.0.124

应用落地页部署在 Vercel：纯静态 HTML/CSS/JS，没有构建步骤、不跑 npm / cargo、不需要任何环境变量。默认显示简体中文，支持简中 / 繁中 / 英文 / 日文四种语言，并提供深色 / 浅色主题切换（深色为默认）。

## 文件组成

| 路径 | 说明 |
|---|---|
| `index.html` | 入口页（仓库根目录）。内嵌简体中文文案，无 JS 时也能完整阅读；`data-i18n` / `data-i18n-attr` 标记可替换文本与属性 |
| `landing\base.css` | 设计令牌、重置、页头、按钮、章节标题、卡片 |
| `landing\hero.css` | 首屏排版、统计栏与桌面分区示意图 |
| `landing\showcase.css` | 设置面板截图标签页与原生编辑器示意 |
| `landing\sections.css` | 功能、三步上手、平台支持、下载 CTA、页脚 |
| `landing\badges.css` | 首屏项目徽章条、`#metrics` 项目数据区块（体积对比条与指标卡）、下载区仓库徽章与对应响应式规则（≤200 行，不新增设计令牌） |
| `landing\responsive.css` | 1040 / 880 / 720 / 560 / 400 断点与 `prefers-reduced-motion` |
| `landing\theme.js` | 深浅色主题：在 `<head>` 同步加载，渲染前写入 `html[data-theme]` 避免闪烁；点击 `#theme-toggle` 切换并持久化，未手动选择时跟随系统 `prefers-color-scheme`；按钮为「动作按钮」，按当前主题把 `aria-label` / `title` 写成**点击后要切换到的目标**（深色→「切换到浅色主题」，浅色→「切换到深色主题」），并监听 `fz:lang-applied` 在换语言后重取文案 |
| `landing\i18n.js` | 语言切换（探测、应用字典、持久化）与截图标签页（点击 / 方向键 / `aria-selected` / `hidden`）；`applyLang` 末尾派发 `fz:lang-applied` 供主题按钮同步标签 |
| `landing\i18n\zh-cn.js` 等 4 个 | 四语言字典：`window.FZ_I18N['zh-CN' \| 'zh-TW' \| 'en' \| 'ja']`，各 181 键（`badge.*` 徽章条、`metrics.*` 项目数据、`badges.*` 仓库元信息与原有词条），键集必须完全一致（含 `theme.toLight` / `theme.toDark`） |
| `landing\assets\` | 站点资源：`app.ico`（来自 `assets\app.ico`）、`banner.png` 与四张 `settings-*.png`（来自 `docs\`） |
| `vercel.json` | `framework: null`（强制 Framework Preset = Other，防止 Vercel 因仓库根有 `Cargo.toml` 误判为 Rust 项目）、`cleanUrls`、`trailingSlash: false`、全站安全响应头（含 CSP）、`/landing/*` 长缓存 |
| `.vercelignore` | 白名单：只上传 `index.html` 与 `landing\**`，Rust 源码、文档与构建产物不进入部署 |

## 本地预览

任选一种把仓库根目录当作站点根：

```powershell
# 直接双击打开 index.html 也可以（资源均为相对路径）
# 或者起一个本地静态服务器，例如 Python 3：
python -m http.server 8000
# 然后访问 http://localhost:8000/ ，?lang=en / ?lang=zh-TW / ?lang=ja 可直接预览对应语言
```

修改样式或脚本后请强刷页面（`Ctrl+F5`），`landing\*.css` 与 `landing\i18n\*` 在 Vercel 上带 1 天缓存。

## 部署到 Vercel（Git 集成）

1. 把仓库推送到 GitHub（`origin/main`）。不需要额外分支或流水线，本仓库的 GitHub Actions 只负责桌面应用构建发布。
2. 登录 [vercel.com](https://vercel.com) → **Add New… → Project** → **Import Git Repository**，选择 `sutchan/rust-fancyzones`。
3. 导入页按下面填写（关键项不要改错）：

   | 配置项 | 取值 | 说明 |
   |---|---|---|
   | Root Directory | 仓库根目录（留空 / `./`） | `index.html`、`vercel.json`、`.vercelignore` 都在根目录 |
   | Framework Preset | `Other` | 纯静态站点，不启用框架预设；由 `vercel.json` 的 `framework: null` 兜底，导入页即使误判也会被覆盖 |
   | Build Command | 留空 | 无构建步骤 |
   | Output Directory | 留空 | 直接发布上传的静态文件 |
   | Install Command | 留空 | 不执行 npm install |
   | Environment Variables | 不配置 | 站点没有后端与环境变量依赖 |

4. 点击 **Deploy**，等待数秒即可得到 `https://<项目名>.vercel.app/`。
5. 之后推送 `main` 默认触发 Production 部署，其他分支 / PR 生成 Preview 链接；不需要在本仓库配置 Vercel 的 GitHub Actions 工作流。

## 可选：Vercel CLI 部署

```powershell
npm i -g vercel
cd E:\Github\rust-fancyzones
vercel            # 首次会引导登录并关联项目（生成 .vercel/，已 gitignore）
vercel --prod     # 发布到生产地址
```

CLI 会读取根目录的 `vercel.json` 与 `.vercelignore`，上传内容与 Git 集成方式一致。

## 自定义域名

Vercel 项目 → **Settings → Domains** 添加域名并按页面提示到 DNS 服务商配置记录（HTTPS 证书自动签发）。`vercel.json` 只使用相对路径资源，换域名不需要改代码。

## 内容维护

- **改文案**：同步修改 `landing\i18n\` 四个字典中同一个键，并更新 `index.html` 中对应的默认简体中文（无 JS 回退与未切换前首屏）。四个字典键集必须完全一致；新增键时在 `index.html` 用 `data-i18n="键名"`（替换文本）或 `data-i18n-attr="属性:键名"`（多个用 `;` 分隔）引用。`meta.title` / `meta.description` / `meta.ogTitle` / `meta.ogDescription` 由 `landing\i18n.js` 直接写入文档标题与 meta，不在 HTML 上挂 `data-i18n`。
- **换截图**：替换 `landing\assets\settings-*.png`（默认面板 646×693，与 `docs\` 同名图一致）或 `banner.png`；四张面板截图更新后记得到 `docs\` 同步源图与 `docs\STATE.md` 的截图基线。
- **换图标**：`assets\app.ico` 更新后复制到 `landing\assets\app.ico`。
- **徽章与项目数据**：`hero.badges`（版本 / MIT / Rust·Win32 / Windows 10/11 / 0 .NET / 1 exe·3 roles）、`#metrics`（900 KB vs 678.9 MB 体积对比、43 个设置键构成、5 标签页、3 文件、4 语言、2 依赖、2 道更新校验、0 .NET）与下载区 `.repo-badges` 全部使用 HTML + CSS + 本地 24×24 内联 SVG（无 `style` 属性、无外部图片请求），遵守 CSP；对比条宽度由 `landing\badges.css` 的 `.compare-fill.is-ours` / `.is-old` 控制，数字和说明均走 i18n。改动时同步四语言字典与 `index.html` 默认简中文案；**不要在落地页硬编码具体版本号**（否则每次发版都会漂移），版本徽章统一用「最新版本见 Releases」一类文案并指向 `releases/latest`。
- **改样式**：按职责放入对应 CSS，改完在 1440 / 1280 / 1152 / 1041 / 768 / 720 / 560 / 420 / 375 宽度与四语言下检查无横向溢出、页头导航不换行（1040px 及以下隐藏导航）；深色与浅色两套主题都要检查。
- **主题配色**：全部颜色集中在 `landing\base.css` 的 `:root`（深色默认）与 `html[data-theme="light"]`（浅色覆盖）两块设计令牌中，其余 CSS 只用 `var(--*)`。新增颜色时须同时在两块令牌里补全，不要在组件样式中写死颜色；两主题共用的渐变放在 `:root` 的 `--accent-grad`（浅色块不重复定义）。
- **对比度基线（WCAG AA，v2.0.90 起）**：小字（正文、说明、pill、标签页、页脚小字等）≥ 4.5:1，大标题 ≥ 3:1，图标类非文字 ≥ 3:1。改动令牌前先按实际层叠核算（半透明 `rgba` 背景须自底向上合成）：`--faint` 是深色 `#7d90b0` / 浅色 `#556883`（最差组合 5.17 / 4.88），`--ok-text` 浅色 `#166534`、`--warn-text` 浅色 `#9a4507`（压在 `--ok-bg` / `--warn-bg` 上仍需 ≥ 4.5），`--accent-grad` 两端点 `#2b6ae8` / `#1d4fc4` 对白字 4.85 / 7.08。**不要把渐变最浅端调回 `#5b96ff` 一类亮蓝**（白字仅约 2.9:1）。
- **主题按钮语义**：`#theme-toggle` 是动作按钮，不是开关——**不要加 `aria-pressed`，也不要用 `data-i18n-attr` 绑固定文案**（语言切换会覆盖动态标签）。按钮文案由 `landing\theme.js` 的 `syncToggleLabel()` 依「当前主题 + 当前语言」写入 `theme.toLight` / `theme.toDark`；`index.html` 里的静态 `aria-label` / `title`（「切换到浅色主题」）只是无 JS / 脚本未生效时的默认值。新增语言或改按钮文案时，两个键都要一起改。
- **焦点可见性**：`:focus-visible` 用 `outline: 2px solid var(--accent-soft)` + `outline-offset: 3px`，**不要**再在 `:focus-visible` 里写 `border-radius`（会让胶囊按钮 / 下拉框在聚焦时变方）。给可聚焦元素套 `overflow: auto/hidden` 的容器要留出 ≥ 5px 内边距，否则焦点环会被裁剪（如小屏的 `.shots-tabs`）。
- **主题优先级**：`?theme=light|dark` 查询参数（仅本次访问、不写回存储）→ `localStorage['fz-landing-theme']` → `prefers-color-scheme` → 默认 `dark`；点击页头按钮会持久化选择。无 JS 时按钮自动隐藏，页面按深色渲染。
- **语言优先级**：`?lang=` 查询参数 → `localStorage['fz-landing-lang']` → `navigator.language` → 默认 `zh-CN`；URL 参数只覆盖当前访问、不写回存储，下拉选择会持久化。

## 约束与排查

- `vercel.json` 的 CSP 为 `default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'`：**不能在 `index.html` 写内联 `<script>` 或 `style="..."` 属性**，新增脚本请放到 `landing\` 下的外部文件；CSS 内联 SVG 的 `data:` 图片已放行。
- `.vercelignore` 是白名单（`/*` 后只放行 `/index.html` 与 `/landing/`）：新增静态资源必须放进 `landing\`，否则部署后会 404。
- 页面 404：确认 Root Directory 是仓库根目录、Output Directory 留空。
- 构建日志报 `[BUILD_FAILED] ... cargo metadata --format-version 1 --filter-platform x86_64-unknown-linux-gnu` 与 `could not find Cargo.toml in /vercel/build`：说明 Vercel 项目被识别成 **Rust** 框架预设（仓库根有 `Cargo.toml`，自动探测容易选错），而 `.vercelignore` 白名单只上传了 `index.html` 与 `landing\`，构建容器里自然没有 `Cargo.toml`。修复：Vercel 项目 → **Settings → Build and Deployment → Framework Preset** 改为 `Other`，确认 Build Command / Output Directory / Install Command 均留空并 Save，再到 **Deployments** 对最新部署点 **Redeploy**。该设置属于 Vercel 项目配置，不能通过 `vercel.json` 覆盖（schema 不含 `framework` / `buildCommand` 顶层字段，写了会被拒绝）。
- 样式 / 脚本 404：确认资源用相对路径 `landing/...` 引用，且文件位于 `landing\` 内。
- 语言不切换或控制台报 CSP 错误：检查是否误加了内联脚本 / 内联样式。
- 主题不切换或首屏闪一下深色：确认 `landing\theme.js` 仍是 `<head>` 里的同步 `<script>`（不能加 `defer`/`async`），且 `index.html` 中保留了 `#theme-toggle` 按钮与 `meta[name="theme-color"]`。
- 部署后仍是旧样式：`/landing/*` 有 1 天缓存，可强刷或重新部署；`index.html` 本身不缓存。
