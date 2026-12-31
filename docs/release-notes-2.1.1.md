## FreeMD 2.1.1

专注阅读体验的 Markdown 阅读器与编辑器。自动识别文档中的**图像**、**公式**、**图表**与**章节结构**，并据此生成可点击、可联动的目录导航。

本次为补丁版本：修复 Tauri 版打开磁盘 Markdown 文档时，相对路径图片未按文档所在目录解析、而同目录 / 子目录图片裂图的问题；阅读、编辑、大纲、图表渲染等其余能力保持不变。

### 本次更新

- **修复磁盘文档相对图片加载**：Tauri WebView 的页面源为 `tauri.localhost`，此前渲染层在 Tauri 分支直接保留图片相对 `src`，浏览器于是按应用资源目录解析，导致文档同目录的图片（如 `sample.png`）与子目录图片（如 `assets/inner.svg`）无法找到而裂图。现改为：相对路径先按当前 `.md` 所在目录拼接为绝对路径（同目录、`assets/` 子目录、`../` 上级目录、`./` 当前目录均支持），再通过 Tauri asset 协议（`convertFileSrc`）转成 WebView 可加载的 asset URL。
- **启用 asset 协议配套配置**：Cargo 依赖开启 `protocol-asset` feature；`tauri.conf.json` 打开 `assetProtocol`（`enable: true`，scope 放开 `**`）；页面 CSP 的 `img-src` 放行 `asset:` 与 `http://asset.localhost`。
- **桥接封装**：`tauri-bridge.js` 暴露 `convertFileSrc` 供渲染层统一调用；未保存到磁盘的文档（欢迎页等打包内嵌资源）保留相对路径，仍由应用资源目录提供，不受影响。
- **版本号**：统一升级为 2.1.1（`package.json` / `Cargo.toml` / `tauri.conf.json` / `Cargo.lock` 同步）。

### 下载

| 平台 | 文件 | 说明 |
| --- | --- | --- |
| Windows x64 | `FreeMD-2.1.1-tauri-x64-setup.exe` | NSIS 安装程序，可选安装目录、创建桌面 / 开始菜单快捷方式，关联 `.md` 文件 |
| Windows x64 | `FreeMD-2.1.1-tauri-x64-portable.zip` | 免安装绿色版，解压后双击 `FreeMD.exe`；`WebView2Loader.dll` 需与 exe 同目录 |
| Linux x64 | `FreeMD_2.1.1_amd64.deb` | Debian / Ubuntu 测试安装包，`sudo apt install ./FreeMD_2.1.1_amd64.deb` |
| Linux x64 | `FreeMD_2.1.1_amd64.AppImage` | 通用免安装包，`chmod +x` 后直接运行 |

### 平台说明

- **Windows**：PDF 导出已接入（走系统自带无头 Edge 打印管线）；需系统已装 WebView2 运行时。便携包不要只拷贝 exe，必须连同 `WebView2Loader.dll` 放在同一目录。
- **Linux**：阅读 / 编辑 / 大纲 / 图表渲染可用；**PDF 导出暂未接入**，调用会返回「当前平台暂未接入 PDF 导出」。缺少 WebKitGTK 运行时依赖时可执行 `sudo apt-get install -y libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1 librsvg2-2`；中文图表标签需 `fonts-noto-cjk`。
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
- 原生菜单 / 全局加速键、三按钮取消语义、单实例 / 文件关联二次唤起、拖拽文件原生路径、安装包品牌皮肤、非 Windows PDF 导出，均为第二批补齐项。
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
| `FreeMD-2.1.1-tauri-x64-setup.exe` | `75F434B3577F86EEA499CEF79FE10018A3F5C4AC658E3DDBBAB4A4015A83D969` |
| `FreeMD-2.1.1-tauri-x64-portable.zip` | `5470CF9D32DEFA4C3F66234BD02C562C5FE9B22AB302E9260C6773171F3B5EAD` |
| `FreeMD_2.1.1_amd64.deb` | `c7c3d4826a1ad255622f4202649035f674e16477a7f6f59aa2a6f3c726fb046b` |
| `FreeMD_2.1.1_amd64.AppImage` | `f02c56dc6b91688994a982947a6544a35254c130f4b34880da0a7afc1ec997db` |
