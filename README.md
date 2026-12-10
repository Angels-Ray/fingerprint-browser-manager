# 指纹浏览器管理器

个人日常使用的指纹浏览器 GUI。

基于 **Tauri 2 + React + TypeScript**，管理本机
`fingerprint-chromium` 的长期档案。

## 功能

1. 新建长期指纹档案（固定 seed / 平台 / 语言时区）
2. 列表、搜索、筛选
3. 一键启动 / 停止
4. 编辑代理、主页、备注、标签
5. 删除档案
6. 打开 user-data 目录
7. 扩展库：导入文件夹、本地 CRX/ZIP，或从 Chrome 网上应用店下载；按档案启用，启动时 `--load-extension`

## 默认路径

| 项 | 路径 |
|----|------|
| Chrome | 启动探测：`FPBM_CHROME_PATH` → Linux 上 `~/Application/fingerprint-chromium/chrome`、系统 Chrome/Chromium；Windows 上 `%USERPROFILE%\Application\fingerprint-chromium\chrome.exe`、`%LOCALAPPDATA%\fingerprint-chromium\chrome.exe`、`%PROGRAMFILES%\Google\Chrome\Application\chrome.exe` 等；也可在设置页填写 |
| 数据目录 | Linux：遵循 `XDG_DATA_HOME`，默认 `~/.local/share/fpbm`；Windows：`%LOCALAPPDATA%\fpbm` |
| 扩展库 | `<数据目录>/extensions/<id>/` |

每个档案：

```text
<数据目录>/profiles/<id>/
├── meta.json
├── user-data/
└── run.json        # 仅运行中存在
```

### 本地扩展

1. 顶栏 **扩展库**：导入文件夹、本地 `.crx`/zip，或粘贴 CWS 链接/id 下载入库；可删除并查看占用
2. 档案详情 **勾选**：只决定本档案启用哪些库内扩展
3. id：文件夹用目录名；CRX 用文件名（去扩展名）；商店用 32 位 id；非法字符替换为 `_`，最长 100 字符；同 id 再导入会覆盖
4. 启动参数：仅 `--load-extension=...`（**不需要**开发者模式；不禁用浏览器内已装扩展）
5. 商店下载为非官方 update 接口，需能访问 Google；读取 `HTTPS_PROXY` 环境变量；大扩展（如 DeepL）可能需数分钟
6. 扩展名若为 `__MSG_*__`，会按 `_locales/<default_locale>/messages.json` 解析显示；缺失时回退 `en`
7. 变更扩展后需停止并重新启动该档案才完整生效

## 开发依赖

Linux：

```bash
sudo apt-get install -y \
  libwebkit2gtk-4.1-dev \
  librsvg2-dev \
  patchelf \
  build-essential \
  libssl-dev \
  libgtk-3-dev
```

Windows：安装 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
（勾选「使用 C++ 的桌面开发」）和 WebView2 Runtime（Windows 11 已自带）。

## 运行

需要 Rust 1.95+，支持 Linux 与 Windows。

```bash
cd /path/to/fingerprint-browser-manager
npm install
npm run tauri dev
```

打包：

```bash
npm run tauri build
```

产物在 `src-tauri/target/release/bundle/deb/`（Linux）或
`src-tauri/target/release/bundle/nsis/`（Windows）。

## 发布

推送 `v*` 标签会触发 GitHub Actions，构建 `.deb` 和 Windows `.exe`
安装包并发布到 GitHub Release。

```bash
git tag v0.1.0
git push origin v0.1.0
```

标签版本需要与 `package.json`、`src-tauri/tauri.conf.json` 的 `version` 一致。

## 设计原则

1. 一档案一 `user-data-dir`
2. seed / 平台 / 语言时区创建后锁定，浏览器版本可随 fingerprint-chromium 升级调整
3. 同档案禁止双开
4. 不做 CLI，不做 Turnstile

## UI 字体说明

本机若把 `sans-serif` / `system-ui` 配成 Maple Mono 一类等宽字体，
WebView 按钮里的中文容易视觉偏上。

本项目字体栈优先：

```text
Arial → Liberation Sans → Droid Sans Fallback
```

并保持全局 `line-height: 1.5`，按钮用 `inline-flex` 居中。
