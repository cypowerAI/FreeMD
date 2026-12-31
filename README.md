# FreeMD

> 专注阅读体验的 Markdown 阅读器与编辑器。自动识别文档中的**图像**、**公式**、**图表**与**章节结构**，并据此生成可点击、可联动的目录导航。

FreeMD 是一个基于 **Tauri v2**（Rust 后端壳 + 原有静态渲染层）的桌面应用：章节大纲以悬浮抽屉形式叠加在正文之上，中间是编辑区，右侧是排版后的阅读视图，「读」和「写」在同一个窗口里，滚动位置双向同步。相比旧版 Electron 实现，安装包体积从百 MB 级降到数 MB 级，主进程内存占用显著下降。

![FreeMD 界面演示](docs/introduce.gif)

---

## 下载安装

从 [Releases](https://github.com/cypowerAI/FreeMD/releases/latest) 页面下载对应平台的安装包（当前版本 **2.1.1**：修复磁盘 Markdown 文档的相对路径图片按文档所在目录加载，其余阅读 / 编辑 / 大纲 / 图表能力保持不变）：

| 平台 | 文件 | 类型 |
| --- | --- | --- |
| Windows x64 | `FreeMD-2.1.1-tauri-x64-setup.exe` | NSIS 安装程序（可选安装目录、创建桌面 / 开始菜单快捷方式，关联 `.md` 文件） |
| Windows x64 | `FreeMD-2.1.1-tauri-x64-portable.zip` | 免安装绿色版，解压后双击 `FreeMD.exe`（`WebView2Loader.dll` 必须与 exe 同目录） |
| Linux x64 | `FreeMD_2.1.1_amd64.deb` | Debian / Ubuntu 安装包，`sudo apt install ./FreeMD_2.1.1_amd64.deb` |
| Linux x64 | `FreeMD_2.1.1_amd64.AppImage` | 通用免安装包，下载后 `chmod +x` 直接运行，适用于 Fedora / Arch / 其他发行版 |

> **Windows 运行时依赖**：需系统已安装 WebView2 运行时（Windows 11 自带；Windows 10 通常随 Microsoft Edge 预装）。便携包不要只拷贝 exe，必须连同 `WebView2Loader.dll` 放在同一目录。
>
> **Linux 包状态**：Linux 安装包为本轮 Tauri 迁移阶段的测试构建，阅读 / 编辑 / 大纲 / 图表渲染等功能可用；**PDF 导出在 Linux 上暂未接入**（见「已知限制」）。
>
> 所有平台产物均**未做代码签名**。Windows 首次运行可能出现 SmartScreen 提示，选择「更多信息 → 仍要运行」即可。

### Linux 安装说明

deb 安装后可从桌面图标或终端启动；AppImage 无需安装，`chmod +x FreeMD_2.1.1_amd64.AppImage` 后直接运行，也可用 [AppImageLauncher](https://github.com/TheAssassin/AppImageLauncher) 做桌面集成。

缺少系统 WebKitGTK 运行时依赖时（Debian / Ubuntu）：

```bash
sudo apt-get install -y libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1 librsvg2-2
```

Mermaid 图表内的中文标签在部分 Linux 发行版上需要安装中文字体（如 `fonts-noto-cjk`）才能正常显示。

---

## 核心能力

### 自动识别

| 识别对象 | 行为 |
| --- | --- |
| **章节结构** | 解析 `#` ~ `######` 标题层级，按 Markdown 原生级别生成大纲树（不自动追加编号）；对没有 Markdown 标题的纯文本笔记，用「第一章」「1. 概述」等行文特征做启发式识别并标注徽标 |
| **公式** | `$...$` 行内公式与 `$$...$$` 块级公式由 KaTeX 渲染，支持矩阵、积分、多行推导 |
| **图表** | 以 `mermaid` 作为代码块语言标记时由 Mermaid 渲染为 SVG：流程图、时序图、类图（UML）、状态图、ER 图、甘特图、饼图等；`plantuml` / `puml` 的 PlantUML 类图在本地转写后同样渲染（无需 Java）；配色随主题变化，语法错误时退回显示源码 |
| **图像** | 相对路径按文档所在目录解析（`assets/x.png`、`../img/a.jpg` 均可），支持绝对路径、网络图片、`data:` 内联图 |
| **元信息** | 解析 YAML front matter 的 title / author / date / tags，渲染成文档信息卡 |
| **任务列表** | `- [ ]` / `- [x]` 渲染为带勾选状态的条目 |

### 阅读与导航

- 大纲点击定位、正文滚动高亮当前章节（scroll-spy）
- 编辑区与阅读区滚动位置双向同步
- 图片点击放大（滚轮缩放），代码块一键复制
- 文档内查找（`Ctrl+F`），命中项高亮并可上/下跳转
- 深色 / 浅色主题，三档视图（仅编辑 / 分栏 / 仅阅读），分栏比例可拖动

### 编辑与文件

- CodeMirror 5 编辑器：GFM 语法着色、行号、括号匹配、自动换行
- 工具栏快捷排版：标题、加粗、斜体、代码、引用、列表、链接、图片、公式
- 拖拽或粘贴图片自动存入文档同级 `assets/` 目录并插入引用
- 打开文件夹后在左侧树中浏览、切换文档
- 保存 / 另存为、未保存修改提醒、最近打开记录
- 一键导出 PDF（A4 排版，公式、图表与代码块保留；按 h1–h6 原始标题层级生成嵌套章节书签）
- 关联 `.md` / `.markdown` 文件，支持「打开方式」直接打开
- 运行日志：主进程与渲染进程的告警、报错、未捕获异常写入用户数据目录下 `logs/freemd.log`（满 2 MB 轮转一份 `freemd.log.1`），可通过「帮助 → 打开日志目录」定位问题

---

## 快捷键

| 快捷键 | 功能 |
| --- | --- |
| `Ctrl/Cmd + N` | 新建文档 |
| `Ctrl/Cmd + O` | 打开文件 |
| `Ctrl/Cmd + Shift + O` | 打开文件夹 |
| `Ctrl/Cmd + S` | 保存 |
| `Ctrl/Cmd + Shift + S` | 另存为 |
| `Ctrl/Cmd + P` | 导出 PDF |
| `Ctrl/Cmd + F` | 文档内查找 |
| `Ctrl/Cmd + 1 / 2 / 3` | 仅编辑 / 分栏 / 仅阅读 |
| `Ctrl/Cmd + Shift + L` | 切换主题 |
| `Ctrl/Cmd + Shift + I` | 开发者工具（开发模式） |

> Tauri 版本的原生菜单与全局加速键尚未移植，上表中部分快捷键在本版需通过工具栏按钮触发；菜单动作通道已保留空订阅，后续批次补齐。

---

## 本地开发

环境要求：Node.js ≥ 18、npm ≥ 9；Rust stable；Linux 构建另需 WebKitGTK 等开发库（见下）。

```bash
git clone https://github.com/cypowerAI/FreeMD.git
cd FreeMD
npm install      # 安装依赖，并通过 postinstall 复制渲染层静态资源到 src/renderer/vendor
npm run tauri:dev   # 启动开发模式
npm run tauri:build # 编译 release 并按当前平台打安装包
```

`src/renderer/vendor/` 存放 markdown-it、KaTeX、highlight.js、CodeMirror、DOMPurify、Mermaid 的运行时文件，由 `scripts/prepare-vendor.js` 从 `node_modules` 复制而来，因此不纳入版本库，应用完全离线运行，不依赖任何 CDN。

## 打包

```bash
# Windows：NSIS 安装包 + 免安装便携目录 zip
# 前置：MinGW-w64（ld ≥ 2.47）、WebView2 运行时；构建时把新版 MinGW bin 放到 PATH 最前
npm run tauri:build

# Linux：deb + AppImage（必须在 Linux 上执行）
# 前置：build-essential、libwebkit2gtk-4.1-dev、libxdo-dev、libssl-dev、
#       libayatana-appindicator3-dev、librsvg2-dev、file、curl、wget
npm run tauri:build
```

产物输出到 `src-tauri/target/<triple>/release/`；便携目录 zip 需把 release 目录内的可执行文件与 `WebView2Loader.dll`（Windows）放在同一目录后打包。

> 旧版 Electron 相关脚本（`pack:win` / `pack:linux` / `dist`）、主进程 `src/main.js`、`preload.js`、`logger.js` 与 `package.json` 内的 electron-builder 配置暂时保留，作为双轨对照；当前发布产物以 Tauri 构建为准。

---

## 项目结构

```
FreeMD/
├── build/                  # 打包资源（应用图标、安装器皮肤位图、Linux after-install 模板）
├── scripts/
│   ├── prepare-vendor.js    # 把第三方运行时资源复制到 renderer/vendor
│   ├── build-mac-zip.js     # 非 macOS 环境下生成 macOS zip（旧 Electron 链路保留）
│   ├── fix-deb-sandbox.sh   # 旧 Electron deb 的 chrome-sandbox 权限修复（保留）
│   └── gen-icon.py
├── src/
│   ├── main.js             # 旧 Electron 主进程（双轨保留，Tauri 不使用）
│   ├── preload.js          # 旧 Electron contextBridge 桥接（保留）
│   ├── logger.js           # 旧 Electron 文件日志（保留；Tauri 侧见 src-tauri/src/log.rs）
│   └── renderer/
│       ├── index.html       # 界面骨架
│       ├── styles.css       # 双主题样式
│       ├── app.js           # 编辑器、大纲、滚动同步、文件操作、Mermaid 渲染
│       ├── markdown.js      # markdown-it + KaTeX + 章节/图像/图表识别管线
│       ├── tauri-bridge.js  # Tauri invoke/listen 桥接（Electron 下保留 preload 注入的 window.freemd）
│       ├── print.css         # PDF 导出排版
│       ├── welcome.md       # 内置示例文档
│       └── assets/          # 示例文档配图
├── src-tauri/
│   ├── Cargo.toml           # Rust 依赖与 release 优化配置
│   ├── tauri.conf.json      # 窗口、前端目录、bundle 目标、文件关联
│   ├── build.rs
│   ├── capabilities/default.json  # Tauri 权限白名单
│   ├── icons/               # 应用图标（ico / png）
│   └── src/
│       ├── main.rs         # 入口
│       ├── lib.rs          # 插件注册、状态、窗口事件转发、命令装配
│       ├── commands.rs      #  former Electron IPC 对应的 Tauri 命令
│       └── log.rs          # 分级文件日志（移植自 src/logger.js）
└── package.json            # 前端依赖、vendor 脚本与 Tauri / Electron 打包命令
```

## 安全设计

- Tauri 后端命令仅在 `lib.rs` 的 `invoke_handler` 中显式注册，窗口权限由 `capabilities/default.json` 白名单限定
- 渲染出的 HTML 经 DOMPurify 过滤，`<script>`、事件属性、表单元素一律移除
- 外部链接通过系统浏览器打开，不会在应用内导航
- 未保存修改在关闭窗口、打开新文档前会二次确认
- 所有第三方运行时资源（含 Mermaid）随包分发，不依赖 CDN

## 已知限制（Tauri 迁移阶段）

- **PDF 导出仅 Windows 接入**：Linux / macOS 上调用导出 PDF 会返回「当前平台暂未接入 PDF 导出」，其余平台的打印管线待第二批补齐。
- **原生菜单 / 全局加速键**：Electron 主进程菜单未移植到 Tauri，工具栏按钮可用，菜单动作通道保留为空订阅。
- **未保存确认框**：Tauri 消息框只有双按钮 + 关闭，关闭按「取消」近似处理，无法区分「不保存」与「取消」。
- **单实例锁 / 文件关联二次唤起**：CLI 启动参数已领取，单实例插件与二次实例事件转发未接。
- **磁盘文档相对图片**：2.1.1 起通过 Tauri asset 协议按文档所在目录解析同目录、子目录（`assets/x.png`）与上级目录（`../img/a.jpg`）图片；网络图片与应用内嵌资源不受影响。
- **安装包品牌皮肤**：electron-builder 的 NSIS 位图 / 自定义钩子不能沿用到 Tauri bundle，本版使用 Tauri 默认安装器外观。
- PlantUML 支持范围限于**类图与时序图**；活动图、状态图、用例图、组件图等会给出「暂不支持」提示。
- 鸿蒙 PC（HarmonyOS / OpenHarmony 2in1）适配仍在推进中，本版本不包含 HAP 产物；进展见 `docs/harmonyos-port.md`。

## 许可

[GPL-3.0](LICENSE)
