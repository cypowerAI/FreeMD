## FreeMD 2.1.0

专注阅读体验的 Markdown 阅读器与编辑器。自动识别文档中的**图像**、**公式**、**图表**与**章节结构**，并据此生成可点击、可联动的目录导航。

本次为框架级版本：应用后端由 Electron 迁移至 **Tauri v2**（Rust 壳 + 原有静态渲染层），安装包体积从百 MB 级降到数 MB 级，主进程内存占用显著下降；阅读、编辑、大纲、图表渲染等既有能力保持不变，并在迁移过程中修复了若干桥接与导出问题。

### 本次更新

- **框架迁移至 Tauri v2**：新增 Rust 后端壳（`src-tauri/`）， former Electron IPC 通道一一对应为 Tauri 命令；前端复用原有静态 HTML/JS/CSS 与离线 vendor 资源，`tauri-bridge.js` 仅在 Tauri 运行时接管，旧 Electron 链路保留为双轨对照。
- **内存占用优化**：
  - 关闭 GPU 合成（窗口参数 `--disable-gpu-compositing`），GPU 进程私有内存明显下降；
  - Mermaid 改为按需懒加载（Promise 缓存，出现图表占位节点时才注入脚本），不含图表的普通文档启动时不再解析约 3.3 MB 的 mermaid 源码；
  - 经 CDP 复测 JS 堆 used 稳定在 20–21 MB，未见前端对象泄漏；渲染进程的 WebView2/Chromium 引擎驻留为该方案固有开销。
- **PDF 章节书签**：导出 PDF 时按 Markdown 原始 h1–h6 标题层级生成嵌套大纲书签（Outlines），页码由排版自动算准；书签标题 UTF-16BE+BOM 写入，中文无损坏。
- **修复导出误报**：无头浏览器写出 PDF 与进程退出存在落盘时序差，原先在进程退出后立即校验会抢跑到文件尚未落盘而误报「PDF 未生成（os error 2）」；改为轮询等待（最多约 6 秒、每 150 ms），文件存在且非空才判定成功，超时才报错。
- **剥离 UTF-8 BOM**：渲染入口先去除文档开头的 BOM，避免带 BOM 的首行标题被退化成段落而丢失首条书签。
- **修复关闭按钮无响应**：Tauri v2 中 `close()` 同样触发 `CloseRequested`，初版确认后再次关闭被拦截回调二次拦下形成死循环；对齐 `forceClose` 标志机制，确认后置标志放行退出。
- **修复桥接订阅取错模块**：Tauri v2 的 `listen` 在 `__TAURI__.event` 而非 `core`，取错会中断启动导致欢迎文档不渲染，已修正并对缺失模块做无订阅容错。
- **版本号**：统一升级为 2.1.0（`package.json` / `Cargo.toml` / `tauri.conf.json` / `Cargo.lock` 同步）。

### 下载

| 平台 | 文件 | 说明 |
| --- | --- | --- |
| Windows x64 | `FreeMD-2.1.0-tauri-x64-setup.exe` | NSIS 安装程序，可选安装目录、创建桌面 / 开始菜单快捷方式，关联 `.md` 文件 |
| Windows x64 | `FreeMD-2.1.0-tauri-x64-portable.zip` | 免安装绿色版，解压后双击 `FreeMD.exe`；`WebView2Loader.dll` 需与 exe 同目录 |
| Linux x64 | `FreeMD_2.1.0_amd64.deb` | Debian / Ubuntu 测试安装包，`sudo apt install ./FreeMD_2.1.0_amd64.deb` |
| Linux x64 | `FreeMD_2.1.0_amd64.AppImage` | 通用免安装包，`chmod +x` 后直接运行 |

### 平台说明

- **Windows**：PDF 导出已接入（走系统自带无头 Edge 打印管线）；需系统已装 WebView2 运行时。便携包不要只拷贝 exe，必须连同 `WebView2Loader.dll` 放在同一目录。
- **Linux**：安装包为 Tauri 迁移阶段测试构建，阅读 / 编辑 / 大纲 / 图表渲染可用；**PDF 导出暂未接入**，调用会返回「当前平台暂未接入 PDF 导出」。缺少 WebKitGTK 运行时依赖时可执行 `sudo apt-get install -y libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1 librsvg2-2`；中文图表标签需 `fonts-noto-cjk`。
- **macOS**：本版本不提供 macOS 产物。

### 功能

- **自动识别**：章节层级（含无 `#` 标题的纯文本笔记启发式识别）、`$...$` 与 `$$...$$` 公式（KaTeX）、mermaid / plantuml 代码块图表、相对 / 绝对 / 网络 / 剪贴板图片、YAML front matter 信息卡、任务列表
- **目录导航**：按 Markdown 原生标题层级生成大纲树，点击跳转、正文滚动高亮当前章节，编辑区与阅读区滚动双向同步；PDF 导出同样按标题生成书签大纲
- **阅读体验**：三档视图（仅编辑 / 分栏 / 仅阅读）、深浅双主题、图片灯箱、图表拖拽缩放与全屏、SVG 导出、代码块一键复制、文档内查找、回到顶部按钮
- **编辑与文件**：CodeMirror 编辑器、格式工具栏、拖拽或粘贴图片自动存入同级 `assets/`、文件夹树浏览、最近打开记录、自动保存、A4 排版 PDF 导出并支持导出后直达文件、`.md` 文件关联
- **离线与安全**：所有第三方运行时资源（含 Mermaid）随包分发，不依赖 CDN；Tauri 命令白名单注册，渲染 HTML 经 DOMPurify 过滤
- **排障**：运行期异常与渲染层错误自动写入日志文件，便于定位启动失败、导出失败等问题

### 已知说明

- 所有平台产物均**未做代码签名**。Windows 首次运行可能出现 SmartScreen 提示，选择「更多信息 → 仍要运行」即可。
- 原生菜单 / 全局加速键、三按钮取消语义、单实例 / 文件关联二次唤起、拖拽文件原生路径、磁盘文档相对图片的 asset 协议映射、安装包品牌皮肤、非 Windows PDF 导出，均为第二批补齐项。
- 链接器提示 `.rsrc merge failure: multiple non-default manifests`（embed-resource 与 Rust 默认清单重复合并），不影响启动与运行；`__TAURI_BUNDLE_TYPE variable not found` 告警仅与未启用的 updater 插件相关，可忽略。
- Linux 编译有两条非阻断 Rust warning：跨平台 `cfg` 下未使用的 `std::process::Command` 导入、以及非 Windows 分支 return 之后的不可达语句；不影响二进制运行，列入后续批次清理。
- Mermaid 图表内字体使用系统字体，中文标签在部分 Linux 发行版上需安装中文字体（如 `fonts-noto-cjk`）才能正常显示。
- PlantUML 支持范围限于**类图与时序图**：活动图、状态图、用例图、组件图等会给出「暂不支持」提示。
- 鸿蒙 PC（HarmonyOS / OpenHarmony 2in1）适配仍在推进中，本版本不包含 HAP 产物；进展见 `docs/harmonyos-port.md`。

### 校验

各产物由本仓库 `main` 分支的对应 tag 构建。源码安装与二次打包见 [README](https://github.com/cypowerAI/FreeMD#本地开发)。

SHA256：

| 文件 | SHA256 |
| --- | --- |
| `FreeMD-2.1.0-tauri-x64-setup.exe` | `FB5D999B56B503228FD1F30E482F819FF298C7C5A96AC7FEC45E092F039E0EE9` |
| `FreeMD-2.1.0-tauri-x64-portable.zip` | `F7FE59CA6B27B80D6E534E30374280A5159428C637494D84C5B8EEC631A33370` |
| `FreeMD_2.1.0_amd64.deb` | `b34616bed07a96cc8672cda47e698a2afb53f1b835e36a84368b53e970e73bf5` |
| `FreeMD_2.1.0_amd64.AppImage` | `be15977cf8c16604f776487dab15d52568f21453e9bdad49117f1aea2b40bfd0` |
