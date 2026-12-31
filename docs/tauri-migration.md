# FreeMD Tauri 迁移说明

本轮在**不改动 Electron 现有链路**的前提下，并行接入 Tauri v2 后端。该 Tauri 后端已作为 **v2.1.0** 正式发布（Windows x64 安装包 / 便携包，Linux x64 deb / AppImage 测试包）；Electron 相关脚本、主进程与打包配置仍全部保留为双轨对照。

## 目录结构

```
src-tauri/
  Cargo.toml            # Rust 依赖：tauri 2、tauri-plugin-dialog、serde、serde_json、base64
  tauri.conf.json       # 窗口、前端目录、bundle、文件关联
  build.rs
  capabilities/default.json
  icons/                # 由 build/icon.ico、icon.png 复制
  src/
    main.rs             # 入口
    lib.rs              # 插件注册、状态、窗口事件转发、命令装配
    commands.rs         #  former Electron IPC 对应的 Tauri 命令
    log.rs              # 分级文件日志（移植自 src/logger.js）
src/renderer/
  tauri-bridge.js       # 暴露与 Electron preload 同名的 window.freemd，底层走 Tauri invoke/listen
```

前端仍是原有静态 HTML/JS/CSS + vendor 第三方库，没有引入打包器。`tauri-bridge.js` 只在检测到 Tauri 运行时才接管；Electron 下保留 preload 注入的 `window.freemd`，互不影响。

## 桥接映射（Electron IPC → Tauri 命令）

| 前端方法 | Electron 通道 | Tauri 命令 / 实现 |
| --- | --- | --- |
| `info` | `app:info` | `app_info`（版本、平台） |
| `welcome` | `app:welcome` | `welcome`（编译期内嵌 welcome.md） |
| `takeOpenPath` | `app:take-open-path` | `take_open_path`（CLI 文档参数） |
| `writeLog` | `log:write` | `write_log`（写 app_log_dir/freemd.log） |
| `getSettings` / `setSettings` | `settings:get/set` | `settings_get` / `settings_set`（app_data_dir/settings.json） |
| `addRecent` / `clearRecent` | `recent:add/clear` | `recent_add` / `recent_clear` |
| `openDialog` | `file:open-dialog` | `file_open_dialog`（dialog 插件选文件） |
| `readFile` / `writeFile` | `file:read/write` | `read_file` / `write_file` |
| `saveDialog` | `file:save-dialog` | `save_dialog` |
| `openFolderDialog` / `readTree` | `folder:*` | `folder_open_dialog` / `read_tree`（递归目录树，深度 6、上限 3000） |
| `savePastedImage` | `image:save-pasted` | `save_pasted_image`（base64 落盘到 assets/） |
| `saveSvg` | `file:save-svg` | `save_svg` |
| `openExternal` | `shell:open-external` | `open_external`（按平台 start/open/xdg-open） |
| `showItemInFolder` | `shell:show-item` | `show_item_in_folder` |
| `openPath` | `shell:open-path` | `open_path`（仅 PDF） |
| `confirmUnsaved` | `dialog:confirm-unsaved` | `confirm_unsaved`（双按钮消息框） |
| `setTitle` | `window:set-title` | `set_title` |
| `windowMinimize/ToggleMaximize/Close/isMaximized` | `window:*` | 前端桥接直接调用 Tauri window API |
| `onMaximizedChange` | `window:maximized-changed` | 监听 Rust 转发的 maximize/unmaximize 事件 |
| `onCloseRequest` | `request-close` | 窗口 CloseRequested 拦截后转发，确认后再关窗 |
| `onOpenPath` | `open-path` | 预留事件通道（第二轮实例/文件关联待接） |

## 已知差距（本轮测试包未完成）

1. **PDF 导出（Windows 已接入）**：Electron 用 `webContents.printToPDF`。Tauri v2 的 WebView 不暴露等价 COM 句柄，本轮改走**无头 Edge `--headless=new --print-to-pdf`** 复刻 Chromium 打印管线：前端 `buildPrintDocument` 把 KaTeX / hljs / print.css 内联成独立 HTML，经 `export_pdf` 命令传给 Rust；Rust 弹窗选保存路径 → `spawn_blocking` 写临时 HTML 到 temp_dir → 定位本机 Edge（x86/ProgramFiles/LOCALAPPDATA 三个候选路径）→ 独立临时 profile 调无头 Edge 打印 → 校验 PDF 非空 → 清理临时文件。已用 `print_html_to_pdf` 单测在本机跑通（Edge 真实拉起并产出 PDF），并用独立样本文档核验标题/加粗/代码块/表格/SVG/中文排版正常。已知限制：① KaTeX 字体在临时 HTML 中以相对路径引用，temp 目录解析不到时数学符号回退系统字体；② 磁盘文档里的相对路径图片未走 asset 协议映射；③ 非 Windows 平台（macOS/Linux）暂未接入，命令返回"当前平台暂未接入 PDF 导出"。`FREEMD_PDF_OUT` 环境变量可旁路保存对话框，用于自动化冒烟。章节书签：命令行追加 `--export-tagged-pdf`（大纲依赖 tagged PDF 结构树）与 `--generate-pdf-document-outline`，Chromium 按文档 `<h1>~<h6>` 原始层级自动生成嵌套 PDF 大纲（Outlines），页码由排版自动算准；书签标题为 UTF-16BE+BOM 写入，中文无损坏。已用含 h1/h2/h3 的样本文档端到端核验：13 条书签层级嵌套正确、跳转目标（/Dest）齐全。另在 `markdown.js` 渲染入口剥离开头 UTF-8 BOM，避免带 BOM 文档首行标题退化成段落而丢失首条书签。**导出误报修复**：无头 Edge 写出 PDF 与进程退出存在落盘时序差（tagged PDF/大纲生成时更明显），原先在进程退出后立即 `fs::metadata` 校验会抢跑到文件尚未落盘，触发 ENOENT（os error 2）误报"PDF 未生成"，而文件实际稍后写出。改为轮询等待：最多约 6 秒、每 150ms 复查一次，等到文件存在且非空才判定成功，超时才报错；成功 toast 自带"打开 PDF / 所在目录"按钮（`show_item_in_folder` 调 `explorer /select,`）。
2. **原生菜单与快捷键**：Electron 主进程菜单（Ctrl+O/S/P、视图切换等）未移植到 Tauri；测试包内工具栏按钮可用，`onMenuAction` 通道保留为空订阅。
3. **三按钮未保存确认框**：Tauri 消息框只有双按钮 + 关闭，关闭按"取消"近似处理，无法区分"不保存"与"取消"。
4. **单实例锁 / 文件关联二次唤起**：CLI 启动参数已领取，单实例插件与二次实例事件转发未接。
5. **拖放文件原生路径**：依赖 Tauri 给 dropped File 挂载的 `path` 字段；不同平台行为需真机核验。
6. **安装包皮肤**：electron-builder 的 NSIS 位图/自定义钩子不能沿用到 Tauri bundle；本轮使用 Tauri 默认安装器。

## 本地构建

前置：Rust stable（本机装的是 `x86_64-pc-windows-gnu`）、MinGW-w64（ld ≥ 2.47）、WebView2 运行时。

> 踩坑记录：本机旧 MinGW 为 binutils 2.30（2018），与 Rust 1.101 生成的 PE 不兼容，构建脚本/最小程序启动即 `0xc0000139 ENTRYPOINT_NOT_FOUND`；换成 WinLibs GCC 16.2 / binutils 2.47 后正常。新版 MinGW 位于 `D:\Tools\mingw64`，构建时需把其 `bin` 放到 PATH 最前。

```powershell
$env:PATH = "D:\Tools\mingw64\bin;$env:USERPROFILE\.cargo\bin;$env:PATH"
# NSIS 离线缓存：CLI 首次 bundle 会从 GitHub 拉 nsis-3.13.zip，超时则手动下载解压后用环境变量指定
$env:NSIS_PATH = "D:\Tools\nsis-3.13\nsis-3.13"
cd D:\Project\doubaoWS\FreeMD
npx tauri build        # 编译 release 并打 NSIS 安装包
```

### 本机实测产物（v2.1.0 发布包）

| 文件 | 大小 | SHA256 | 说明 |
| --- | --- | --- | --- |
| `release/FreeMD-2.1.0-tauri-x64-portable.zip` | 3.23 MB（3,387,739 字节） | `F7FE59CA6B27B80D6E534E30374280A5159428C637494D84C5B8EEC631A33370` | 解压目录内含 `FreeMD.exe` + `WebView2Loader.dll`（gnu 构建动态链接 WebView2 Loader，二者必须同目录；需系统已装 WebView2 运行时） |
| `release/FreeMD-2.1.0-tauri-x64-setup.exe` | 2.95 MB（3,091,877 字节） | `FB5D999B56B503228FD1F30E482F819FF298C7C5A96AC7FEC45E092F039E0EE9` | NSIS 安装包，已核验安装目录内自动带上 `WebView2Loader.dll` |

release 二进制约 5.3 MB，对比同版本 Electron 包（约 113 MB）体积显著下降。冒烟启动通过：窗口标题、顶栏按钮、欢迎文档元信息块、banner SVG、正文渲染均正常，无前端报错写入日志；PDF 导出 Rust 单测跑通，样本文档 PDF 排版核验正常；便携目录与静默安装包均实测可启动。关闭按钮经 CDP 真实调用前端 `windowClose()` 验证：拦截 → 未保存确认 → 退出进程整条链路正常。

### 内存占用排查与优化（2.0.5 复测）

- **诊断结论**：Tauri Rust 壳主进程仅数 MB，内存大户在 WebView2/Chromium 引擎驻留、GPU 进程，以及启动即全量解析的 vendor 库。经 CDP 实测 JS 堆 used 20–24 MB、DOM/SVG 数量正常，未见 JS 对象泄漏；磁盘盘点 `mermaid.min.js` 约 3.26 MB 为最大源码块。进程枚举时需排除父进程为 `SearchHost.exe`（Windows 搜索框）的系统自带 WebView2 进程树，不计入 FreeMD。
- **措施一：关闭 GPU 合成**。`tauri.conf.json` 窗口配置 `additionalBrowserArgs` 传入 `--disable-gpu-compositing`。注意：一旦设置自定义浏览器参数，会覆盖 wry 默认的 `--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection`，已在自定义串里手动补回这三项。
- **措施二：mermaid 按需加载**。`index.html` 移除 mermaid 同步脚本标签；`app.js` 新增 `ensureMermaid()`（Promise 缓存，动态注入 `<script src="vendor/mermaid/mermaid.min.js">`），`renderMermaidDiagrams` 与打印克隆 `previewHtmlForPrint` 两处改为先 `await ensureMermaid()` 再取 `window.mermaid`；mermaid SVG 缓存上限由 120 收紧到 40。不含图表的普通文档启动时不再解析这 3.3 MB。
- **实测对比**（按 FreeMD 进程树汇总，私有 / 工作集，单位 MB；已排除系统搜索 WebView2 树）：
  - 欢迎页（含 4 个示例图表）：默认 GPU 基线总私有约 338 / WS 584；优化后私有 226.5 / WS 495.1。
  - UML 文档（9 图表、46 SVG、0 渲染报错）：优化后私有 267.1 / WS 537.9；GPU 进程私有 62.6（默认基线 129.2）。
  - 两场景 JS 堆 used 均为 20–21 MB，无泄漏迹象。
- **残留与取舍**：renderer 进程约 93–129 MB 为 WebView2/Chromium 引擎自身驻留，属 Tauri WebView2 方案固有，前端代码难以再大幅压减；KaTeX 因 markdown-it 渲染为同步流程、懒加载需异步化改造，本轮保留同步加载，列入后续批次。

### 本轮已修复的桥接问题

- **事件订阅取错模块**：Tauri v2 全局对象里 `listen` 在 `__TAURI__.event`，不在 `__TAURI__.core`；取错会抛 `listen is not a function` 并中断 boot，导致欢迎文档不渲染。已改为从 `event` 模块取 `listen`，并对缺失模块做无订阅容错。
- **相对图片被改写成 file://**：Electron 下渲染层把相对图片路径转成 `file://` URL；Tauri WebView 源为 `http://tauri.localhost`，`file://` 无法访问，欢迎页 banner 裂图。Tauri 环境下保留相对路径（`window.__FREEMD_TAURI__` 标记），内嵌资源走 tauri 协议。**磁盘文档的相对图片映射已在 v2.1.1 补齐**：相对路径按 `.md` 所在目录拼接绝对路径，经 `convertFileSrc` 走 asset 协议加载（开启 `protocol-asset` feature 与 `assetProtocol` scope）。
- **关闭按钮死循环（点击无反应）**：Tauri v2 中 `WebviewWindow::close()` 同样会触发 `CloseRequested` 事件。初版前端确认后再次调用 `close()`，被 `prevent_close()` 二次拦下，形成死循环，窗口关不掉。对齐 Electron `forceClose` 标志机制修复：Rust 侧新增 `force_close` 状态，`CloseRequested` 回调先查标志，已确认则放行；新增 `request_close`（自定义关闭按钮入口，仍走未保存确认）与 `close_confirmed`（置标志后 `app.exit(0)` 真正退出）两条命令；bridge 的 `windowClose`/`confirmClose` 改走 invoke，不再直接调 `currentWin.close()`。

### 仍存在的链接告警（非阻断）

- 链接器提示 `.rsrc merge failure: multiple non-default manifests`：embed-resource 与 Rust 默认清单重复合并，不影响启动与运行，后续可在资源配置里收敛到单一清单。
- `__TAURI_BUNDLE_TYPE variable not found` 告警：仅与 updater 插件相关，本包未启用自动更新，可忽略。

## 未决事项

- 原生菜单/全局加速键、三按钮取消语义、单实例/文件关联二次唤起、拖拽文件原生路径、安装包品牌皮肤、非 Windows PDF 导出，均为第二批补齐项。Windows PDF 导出已接入（见上）；磁盘文档相对图片的 asset 协议映射已在 v2.1.1 补齐。
- v2.1.0 已推送 main 并打 tag 发布；v2.1.1 修复磁盘文档相对图片加载后同样推送 main 并打 tag 发布。Electron 既有代码与打包产物在仓库内保留不动，作为双轨对照。
