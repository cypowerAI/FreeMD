## FreeMD 2.0.4

专注阅读体验的 Markdown 阅读器与编辑器。自动识别文档中的**图像**、**公式**、**图表**与**章节结构**，并据此生成可点击、可联动的目录导航。

本次为 2.0.3 之后的小版本修订：修复错误提示条上残留「打开 PDF / 所在目录」按钮的问题，其余功能与 2.0.3 保持一致。

### 本次更新

- **修复提示条按钮残留**：此前在点击打不开的本地链接、保存失败等非 PDF 场景，底部提示条可能残留上一次 PDF 导出时出现的「打开 PDF」「所在目录」按钮。原因是动作按钮组的 `display` 样式覆盖了内建 `hidden` 隐藏规则；本版本补上 `[hidden]` 选择器后，普通提示只显示消息文本，动作按钮仅在 PDF 导出成功后出现
- **版本号**：统一升级为 2.0.4，安装包与源码版本保持同步

### 下载

| 平台 | 文件 | 说明 |
| --- | --- | --- |
| Windows | `FreeMD-2.0.4-win-x64.exe` | NSIS 安装程序，可选安装目录、创建桌面快捷方式，关联 `.md` 文件 |
| Windows | `FreeMD-2.0.4-portable-x64.exe` | 免安装绿色版，双击即用 |
| Linux (x64) | `FreeMD-2.0.4-linux-x64.deb` | Debian / Ubuntu 安装包，`sudo apt install ./FreeMD-2.0.4-linux-x64.deb` |
| Linux (x64) | `FreeMD-2.0.4-linux-x64.AppImage` | 通用免安装包，`chmod +x` 后直接运行，适用于 Fedora / Arch / 其他发行版 |
| macOS (Intel) | `FreeMD-2.0.4-mac-x64.zip` | 解压后把 `FreeMD.app` 拖入「应用程序」 |
| macOS (Apple Silicon) | `FreeMD-2.0.4-mac-arm64.zip` | 解压后把 `FreeMD.app` 拖入「应用程序」 |

### Linux 安装说明

安装后直接用桌面图标或终端命令 `freemd` 启动。deb 内的 `/opt/FreeMD/chrome-sandbox` 已经是 `root:root` 且权限 4755，Ubuntu 23.10+/24.04、Debian 12 可直接启动；图标按 16–512px 多尺寸安装并刷新 hicolor 图标缓存，启动器显示 FreeMD 图标。

缺少系统依赖时：`sudo apt-get install -y libgtk-3-0 libnotify4 libnss3 libxss1 libxtst6 xdg-utils libatspi2.0-0 libsecret-1-0`。

AppImage 版不需要安装：下载后 `chmod +x FreeMD-2.0.4-linux-x64.AppImage` 直接运行，适合 Fedora / Arch 等非 Debian 系发行版，也可用 [AppImageLauncher](https://github.com/TheAssassin/AppImageLauncher) 做桌面集成。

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
| `FreeMD-2.0.4-win-x64.exe` | `4fa336ea210283ab30721f5e62dc186d314bd700fddfe8e74668bba7a73e7cdb` |
| `FreeMD-2.0.4-portable-x64.exe` | `ba8525e590b60e87fb97764c856bcb12edfcd2e0ebcd92486c7c3ae0266a26d6` |
| `FreeMD-2.0.4-linux-x64.deb` | `802cae76cafee14a394189619331266607c53e55dfc249a50be12eba91b9d4cb` |
| `FreeMD-2.0.4-linux-x64.AppImage` | `78e0434f105fe9bd7366386dd69cc0fababb2fe5837f3534b593d8eb66a45d0b` |
| `FreeMD-2.0.4-mac-x64.zip` | `6609b93bffc38ac79c62a807aad2b9b12f1c30bab393589003f3ef8f965721e5` |
| `FreeMD-2.0.4-mac-arm64.zip` | `7a32a4285948098412838607f3d6fa1dd85821a041252c96311cbf5892ba5b33` |
