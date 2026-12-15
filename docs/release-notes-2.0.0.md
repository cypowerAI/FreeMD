## FreeMD 2.0.0

专注阅读体验的 Markdown 阅读器与编辑器。自动识别文档中的**图像**、**公式**、**图表**与**章节结构**，并据此生成可点击、可联动的目录导航。

本次为界面与交互的一次大版本重构：无边框自定义窗口、悬浮式大纲抽屉、控件下沉状态栏，并新增回到顶部火箭按钮。

### 本次更新

- **无边框窗口**：自定义最小化 / 最大化 / 关闭控件；启动默认最大化，还原后回到 1200×780 并按主显示器工作区居中
- **悬浮大纲抽屉**：目录以浮层叠加在正文之上，不再挤占显示区宽度；高度限制在正文区内，右缘手柄可拖拽调宽（180–420px）并记忆；搜索时保留祖先分支，支持展开 / 收起全部；默认收起，点击外部自动关闭
- **状态栏控件**：编辑 / 分栏 / 阅读三视图切换（铅笔、双列、书本图标）、深浅主题切换、保存按钮统一下沉到状态栏；最近记录下拉锚定在按钮正下方显示，不再遮挡标题栏
- **自动保存**：编辑中每 5 秒静默保存一次（仅对已打开的本地文件），未保存状态在状态栏提示
- **回到顶部**：阅读区右下角悬浮圆形火箭按钮，滚动超过 240px 后淡入；点击平滑回到顶部，火箭直立朝上并播放升空动画
- **稳定性修复**：修复主进程标准输出管道断开（EPIPE）导致的未捕获异常崩溃；Windows 打包钩子在杀软占用 exe 时自动重试补写图标与版本资源

### 下载

| 平台 | 文件 | 说明 |
| --- | --- | --- |
| Windows | `FreeMD-2.0.0-win-x64.exe` | NSIS 安装程序，可选安装目录、创建桌面快捷方式，关联 `.md` 文件 |
| Windows | `FreeMD-2.0.0-portable-x64.exe` | 免安装绿色版，双击即用 |
| Linux (x64) | `FreeMD-2.0.0-linux-x64.deb` | Debian / Ubuntu 安装包，`sudo apt install ./FreeMD-2.0.0-linux-x64.deb` |
| Linux (x64) | `FreeMD-2.0.0-linux-x64.AppImage` | 通用免安装包，`chmod +x` 后直接运行，适用于 Fedora / Arch / 其他发行版 |
| macOS (Intel) | `FreeMD-2.0.0-mac-x64.zip` | 解压后把 `FreeMD.app` 拖入「应用程序」 |
| macOS (Apple Silicon) | `FreeMD-2.0.0-mac-arm64.zip` | 解压后把 `FreeMD.app` 拖入「应用程序」 |

### Linux 安装说明

安装后直接用桌面图标或终端命令 `freemd` 启动。deb 内的 `/opt/FreeMD/chrome-sandbox` 已经是 `root:root` 且权限 4755，Ubuntu 23.10+/24.04、Debian 12 可直接启动；图标按 16–512px 多尺寸安装并刷新 hicolor 图标缓存，启动器显示 FreeMD 图标。

缺少系统依赖时：`sudo apt-get install -y libgtk-3-0 libnotify4 libnss3 libxss1 libxtst6 xdg-utils libatspi2.0-0 libsecret-1-0`。

AppImage 版不需要安装：下载后 `chmod +x FreeMD-2.0.0-linux-x64.AppImage` 直接运行，适合 Fedora / Arch 等非 Debian 系发行版，也可用 [AppImageLauncher](https://github.com/TheAssassin/AppImageLauncher) 做桌面集成。

### 功能

- **自动识别**：章节层级（含无 `#` 标题的纯文本笔记启发式识别）、`$...$` 与 `$$...$$` 公式（KaTeX）、mermaid / plantuml 代码块图表、相对 / 绝对 / 网络 / 剪贴板图片、YAML front matter 信息卡、任务列表
- **目录导航**：按 Markdown 原生标题层级生成大纲树，点击跳转、正文滚动高亮当前章节，编辑区与阅读区滚动双向同步；PDF 导出同样按标题生成书签大纲
- **阅读体验**：三档视图（仅编辑 / 分栏 / 仅阅读）、深浅双主题、图片灯箱、图表拖拽缩放与全屏、SVG 导出、代码块一键复制、文档内查找
- **编辑与文件**：CodeMirror 编辑器、格式工具栏、拖拽或粘贴图片自动存入同级 `assets/`、文件夹树浏览、最近打开记录、每 5 秒自动保存、A4 排版 PDF 导出、单实例与 `.md` 文件关联
- **离线与安全**：所有第三方运行时资源（含 Mermaid）随包分发，不依赖 CDN；渲染层关闭 Node 集成、开启上下文隔离与沙箱，HTML 经 DOMPurify 过滤

### 已知说明

- 所有平台的产物均**未做代码签名**。Windows 首次运行可能出现 SmartScreen 提示，选择「更多信息 → 仍要运行」即可。
- macOS 首次打开若提示「无法验证开发者」，请在「访达」中右键点击 `FreeMD.app` → 打开，或执行 `xattr -cr FreeMD.app` 后再启动。
- macOS 包由 Linux 环境下的 `scripts/build-mac-zip.js` 生成（注入官方 Electron 运行时并改写 Info.plist），未使用 Apple 开发者证书签名。
- Mermaid 图表内的字体使用系统字体，中文标签在部分 Linux 发行版上需要安装中文字体（如 `fonts-noto-cjk`）才能正常显示。
- PlantUML 支持范围限于**类图与时序图**：活动图、状态图、用例图、组件图等会给出「暂不支持」的提示；类图里的 `skinparam`、颜色、构造型图标等样式指令会被忽略，布局由 Mermaid 决定。

### 校验

各产物由本仓库 `main` 分支的对应 tag 构建。源码安装与二次打包见 [README](https://github.com/cypowerAI/FreeMD#本地开发)。

SHA256：

| 文件 | SHA256 |
| --- | --- |
| `FreeMD-2.0.0-win-x64.exe` | `3431121708503ef9b9d4ea29833bde9c3a4bc8586fee05ed18614fa70bcb0e7c` |
| `FreeMD-2.0.0-portable-x64.exe` | `3dce853e3a926a8f5d2a3b471f2528fe2ada01279fe4d9991e9e026eafd1c839` |
| `FreeMD-2.0.0-linux-x64.deb` | `719c1aa1daac34c8f42ce452ca5841cfd663dac00acb562965c058774e2632a9` |
| `FreeMD-2.0.0-linux-x64.AppImage` | `5657b883c49869e1393ca26e83721a9df54d9d19107a4c7e318a5c413d7026b2` |
| `FreeMD-2.0.0-mac-x64.zip` | `d8911aa04063f2cad8495b6d76bdb8e4af83bc352f952accba46aa2a5b3ddbf3` |
| `FreeMD-2.0.0-mac-arm64.zip` | `c9106c81baa6811dbf51ace61664ab2e9f7f04e16814158dc18c0863315af061` |
