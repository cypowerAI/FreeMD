## FreeMD 2.0.3

专注阅读体验的 Markdown 阅读器与编辑器。自动识别文档中的**图像**、**公式**、**图表**与**章节结构**，并据此生成可点击、可联动的目录导航。

本次为 2.0.2 之后的小版本修订：PDF 导出完成后新增「打开 PDF / 所在目录」入口，其余功能与 2.0.2 保持一致。

### 本次更新

- **导出后直达文件**：点击「导出 PDF」并生成成功后，底部提示条会多出两个按钮——「打开 PDF」用系统默认阅读器直接打开刚生成的 PDF，「所在目录」在文件管理器中定位并选中该文件；提示停留 6 秒，足够完成点击
- **安全边界**：打开本地文件的通道只接受 `.pdf` 路径，其余类型直接拒绝，避免被渲染层滥用为任意文件执行入口
- **版本号**：统一升级为 2.0.3，安装包与源码版本保持同步

### 下载

| 平台 | 文件 | 说明 |
| --- | --- | --- |
| Windows | `FreeMD-2.0.3-win-x64.exe` | NSIS 安装程序，可选安装目录、创建桌面快捷方式，关联 `.md` 文件 |
| Windows | `FreeMD-2.0.3-portable-x64.exe` | 免安装绿色版，双击即用 |
| Linux (x64) | `FreeMD-2.0.3-linux-x64.deb` | Debian / Ubuntu 安装包，`sudo apt install ./FreeMD-2.0.3-linux-x64.deb` |
| Linux (x64) | `FreeMD-2.0.3-linux-x64.AppImage` | 通用免安装包，`chmod +x` 后直接运行，适用于 Fedora / Arch / 其他发行版 |
| macOS (Intel) | `FreeMD-2.0.3-mac-x64.zip` | 解压后把 `FreeMD.app` 拖入「应用程序」 |
| macOS (Apple Silicon) | `FreeMD-2.0.3-mac-arm64.zip` | 解压后把 `FreeMD.app` 拖入「应用程序」 |

### Linux 安装说明

安装后直接用桌面图标或终端命令 `freemd` 启动。deb 内的 `/opt/FreeMD/chrome-sandbox` 已经是 `root:root` 且权限 4755，Ubuntu 23.10+/24.04、Debian 12 可直接启动；图标按 16–512px 多尺寸安装并刷新 hicolor 图标缓存，启动器显示 FreeMD 图标。

缺少系统依赖时：`sudo apt-get install -y libgtk-3-0 libnotify4 libnss3 libxss1 libxtst6 xdg-utils libatspi2.0-0 libsecret-1-0`。

AppImage 版不需要安装：下载后 `chmod +x FreeMD-2.0.3-linux-x64.AppImage` 直接运行，适合 Fedora / Arch 等非 Debian 系发行版，也可用 [AppImageLauncher](https://github.com/TheAssassin/AppImageLauncher) 做桌面集成。

### 功能

- **自动识别**：章节层级（含无 `#` 标题的纯文本笔记启发式识别）、`$...$` 与 `$$...$$` 公式（KaTeX）、mermaid / plantuml 代码块图表、相对 / 绝对 / 网络 / 剪贴板图片、YAML front matter 信息卡、任务列表
- **目录导航**：按 Markdown 原生标题层级生成大纲树，点击跳转、正文滚动高亮当前章节，编辑区与阅读区滚动双向同步；PDF 导出同样按标题生成书签大纲
- **阅读体验**：三档视图（仅编辑 / 分栏 / 仅阅读）、深浅双主题、图片灯箱、图表拖拽缩放与全屏、SVG 导出、代码块一键复制、文档内查找、回到顶部火箭按钮
- **编辑与文件**：CodeMirror 编辑器、格式工具栏、拖拽或粘贴图片自动存入同级 `assets/`、文件夹树浏览、最近打开记录、每 5 秒自动保存、A4 排版 PDF 导出并支持导出后直达文件、单实例与 `.md` 文件关联
- **离线与安全**：所有第三方运行时资源（含 Mermaid）随包分发，不依赖 CDN；渲染层关闭 Node 集成、开启上下文隔离与沙箱，HTML 经 DOMPurify 过滤
- **排障**：运行期异常与渲染层错误自动写入日志文件，便于定位启动失败、导出失败等问题

### 已知说明

- 所有平台的产物均**未做代码签名**。Windows 首次运行可能出现 SmartScreen 提示，选择「更多信息 → 仍要运行」即可。
- macOS 首次打开若提示「无法验证开发者」，请在「访达」中右键点击 `FreeMD.app` → 打开，或执行 `xattr -cr FreeMD.app` 后再启动。
- macOS 包由 Linux 环境下的 `scripts/build-mac-zip.js` 生成（注入官方 Electron 运行时并改写 Info.plist），未使用 Apple 开发者证书签名。
- Mermaid 图表内的字体使用系统字体，中文标签在部分 Linux 发行版上需要安装中文字体（如 `fonts-noto-cjk`）才能正常显示。
- PlantUML 支持范围限于**类图与时序图**：活动图、状态图、用例图、组件图等会给出「暂不支持」的提示；类图里的 `skinparam`、颜色、构造型图标等样式指令会被忽略，布局由 Mermaid 决定。
- 鸿蒙 PC（HarmonyOS / OpenHarmony 2in1）适配仍在推进中，本版本不包含 HAP 产物；进展见 `docs/harmonyos-port.md`。

### 校验

各产物由本仓库 `main` 分支的对应 tag 构建。源码安装与二次打包见 [README](https://github.com/cypowerAI/FreeMD#本地开发)。

SHA256：

| 文件 | SHA256 |
| --- | --- |
| `FreeMD-2.0.3-win-x64.exe` | `5e9bc18eb82b97fd2c54a6c4622aae83d1e3acfc7b139a328292c997c50e6b60` |
| `FreeMD-2.0.3-portable-x64.exe` | `e06298720b058d8c5e9036360eaf164a3e2f72d04df01f8db6891311cc6068f3` |
| `FreeMD-2.0.3-linux-x64.deb` | `b64ca62148e56655b8d285cfedb5a3620a25cf23c60ac96090e47583a1d450e6` |
| `FreeMD-2.0.3-linux-x64.AppImage` | `5e18cbcae1936bfb521a2c7ca7d86d4b77dbcc41cc5f480f48bc285ed6687d07` |
| `FreeMD-2.0.3-mac-x64.zip` | `e0242c2857b96e9ef7bdb03630b62b1071556bc38c2895decc62734286d9f84a` |
| `FreeMD-2.0.3-mac-arm64.zip` | `fd3007f15097c2db59629b519111725b34867a4a07dfb29e6f26c70557f62cba` |
