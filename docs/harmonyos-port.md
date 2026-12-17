# FreeMD HarmonyOS PC 适配方案

> 状态：**方案评估 / 待启动**。当前发布管线只产出 Windows / Linux / macOS 包，鸿蒙版（HAP）是一次独立的平台适配，不是给 electron-builder 加一个目标。
> 评估基线：代码版本 2.0.2 + 后台日志提交；运行时 Electron 33.4.11 / Chromium 130 / Node 20.18。

## 1. 背景与结论

鸿蒙 PC（纯血 HarmonyOS NEXT / OpenHarmony 2in1）不兼容 APK，应用以 **HAP** 形式分发，开发语言为 ArkTS/ArkUI，系统 Web 容器为 ArkWeb。FreeMD 现有技术栈是 Electron（Chromium + Node），不能通过现有 `electron-builder` 直接打包到鸿蒙。

**已拍板决策（2026-12-17）：**

- 路线：**A — Electron-OH 移植**。
- 目标系统：**KaihongOS 6.1.1**，内核 **OpenHarmony 6.1.0.35**（对应 **API 23 / OpenHarmony 6.1 Release** 线）。
- 功能：**PDF 导出保留不砍**，按路线 A 实测 `printToPDF`，不可用时再走 ArkTS 打印/转 PDF 兜底。

可行路径有三条：

| 路线 | 渲染 / Node 来源 | 代码复用度 | HAP 体积参考 | 主要代价 |
| --- | --- | --- | --- | --- |
| **A. Electron-OH 移植** | OpenHarmony SIG 适配的 Electron 运行时（自带 Chromium + Node） | 主进程 / 渲染层复用最多，约 80–90% | 300 MB 级（自带内核） | 依赖 Electron-OH 运行时能力覆盖度；需 JIT / 可写代码内存权限；版本要对齐到 OHOS 适配分支（34 / 37） |
| **B. ArkWeb + 内嵌 Node 壳** | 系统 ArkWeb 渲染 + 进程内 `libnode.so` | 渲染层复用，主进程能力需重写垫片 | 80–130 MB 级 | 自维护平台垫片；文件、对话框、打印等能力逐一对接 ArkTS |
| **C. ArkTS / ArkUI 原生重写** | ArkUI 组件，预览区可内嵌 ArkWeb | 最低，需重写 UI 与交互 | 最小 | 工作量最大；Markdown 渲染管线需重新落地 |

**初步推荐：先走路线 A 做真机验证**（最快验证现有功能能否在鸿蒙 PC 跑起来）；若 HAP 体积、JIT 权限或运行时 API 缺口无法接受，再退到路线 B。路线 C 仅在产品要求原生体验时立项。

## 2. 现状审计：代码用到的平台能力

### 2.1 主进程（`src/main.js`）

| 能力分组 | 具体用法 | 鸿蒙侧适配判断 |
| --- | --- | --- |
| 应用生命周期 | `app.whenReady`、`app.quit`、`app.on('activate'/'window-all-closed'/'before-quit')`、`requestSingleInstanceLock`、`second-instance`、`open-file` | OHOS 以 Ability 生命周期取代单实例锁；文件拉起走 DeepLink / open-url。需替换生命周期接线 |
| 路径 | `app.getPath('userData'/'documents'/'pictures')`、`os.tmpdir()` | 映射到应用沙箱目录；文档/图片目录经 ArkTS 桥接获取；临时目录用沙箱缓存目录 |
| 窗口 | `BrowserWindow`（无边框 `frame:false`、最小宽高、`show:false`、`autoHideMenuBar`、图标、背景色）、`maximize/minimize/isMaximized/getBounds/restore`、`resize/move/maximize/unmaximize/close/closed` 事件 | Electron-OH NodeHandle 已适配窗口管理与三键；无边框拖拽区、边界持久化需在真机验证 |
| 窗口内容 | `loadFile`、`webContents.send/on`、`executeJavaScript`、`console-message`、`did-finish-load`、`setWindowOpenHandler`、`will-navigate`、`capturePage`、`openDevTools` | IPC 与消息通道为核心能力，应可用；`capturePage` 仅冒烟测试用，生产可禁用；DevTools 仅调试包保留 |
| 对话框 | `dialog.showOpenDialog` / `showSaveDialog` / `showMessageBox` | Electron-OH 覆盖度待验证；兜底方案：桥接 ArkTS `@ohos.file.picker` 选文件/存文件，`AlertDialog` 弹确认框 |
| 外部能力 | `shell.openExternal`、`shell.showItemInFolder` | 打开外链桥接系统浏览器（Want 跳转）；「在文件夹中显示」在鸿蒙无对等能力，先隐藏或禁用 |
| 应用菜单 | `Menu.setApplicationMenu` / `buildFromTemplate`，含文件/编辑/视图/帮助 | 鸿蒙 PC 不沿用桌面菜单栏；现有工具栏已覆盖主要操作，原生菜单在 OHOS 侧置空，操作入口保留在应用内 |
| 屏幕 | `screen.getPrimaryDisplay().workArea`、`getAllDisplays()` | 经桥接取窗口可用区域；多屏支持按 Electron-OH 能力降级 |
| 文件系统 | `fs/fsp/path` 读写、目录树遍历、图片粘贴落盘 | Node fs 在 Electron-OH 内置 Node 下可用；跨沙箱访问必须经 picker 授权 URI 并持久化 |
| PDF 导出 | 离屏 `BrowserWindow` + `printToPDF`（A4、背景、页边距、目录大纲） | **最大不确定项**：Electron-OH 是否保留 `printToPDF` 需实测；不可用时改为「HTML 存沙箱 → ArkTS 打印/转 PDF」或首版本隐藏导出入口 |
| 渲染偏好 | `preload`、`contextIsolation`、`nodeIntegration:false`、`sandbox:true`、`spellcheck:false` | 安全基线保持不变；`sandbox` 在 Electron-OH 的行为需验证 |

### 2.2 预load 桥接（`src/preload.js`）

- `contextBridge` + `ipcRenderer.invoke/on`：核心通道，沿用。
- `webUtils.getPathForFile`：拖拽/粘贴取本地路径；鸿蒙文件拖拽语义不同，需经桥接返回授权路径。

### 2.3 渲染层（`src/renderer/`）

第三方依赖全部为纯 JS / CSS / 字体，无原生 `.node` 模块、无 WASM：

- CodeMirror 5.65.18、markdown-it 14.1.0、KaTeX 0.16.11、highlight.js 11.10、DOMPurify 3.1.6、Mermaid 10.9.8。
- 用到的 Web 能力：Pointer Events、Fullscreen、`dataset/classList/closest`、Promise/async、FileReader、拖放、`navigator.clipboard.writeText`。
- 结论：渲染层在 ArkWeb / Electron-OH 内置 Chromium 内运行风险较低；剪贴板在鸿蒙容器内需补降级兜底。

## 3. 工程改造点（路线 A 预估）

1. **运行时对齐**：将工程基线对齐到 Electron-OH 适配分支（34 或 37.2.1），不沿用上游 Electron 33；预编译产物方案不支持 addon / ArkTS 互调，需要互调时走自编译方案。
2. **新增鸿蒙壳工程**：DevEco Studio Stage 模型工程，Ability 内通过 NodeHandle / XComponent 嵌入 Electron 容器；应用 payload（`resources/app`）沿用现有 `src/` 与 vendor 静态资源。
3. **平台桥接层**：在主进程与 ArkTS 之间加一层 `platform-oh` 适配，统一暴露文件选择、保存、消息框、外链、沙箱路径、日志目录接口；主进程业务代码只调用抽象接口，不直接散落 OHOS 判断。
4. **生命周期与文件拉起**：去掉单实例锁假设；DeepLink 接收文档路径，替代命令行 `open-file`。
5. **菜单与桌面能力降级**：原生菜单栏置空；「显示在文件夹中」按平台能力隐藏；PDF 导出按实测结果保留或隐藏。
6. **资源与签名**：应用名、图标、`module.json5`、权限声明、调试 / 发布签名；vendor 离线资源随包分发，保持不依赖 CDN。
7. **日志路径**：`logger.js` 落盘目录切换到 OHOS 沙箱日志目录；「帮助 → 打开日志目录」改为在容器内展示路径或经桥接打开。

## 4. 权限清单（待按最终方案核实）

- `ohos.permission.kernel.ALLOW_WRITABLE_CODE_MEMORY`：Electron 自带 Node / JIT 运行需要，上架需申请受限权限（Electron-OH 已知要求）。
- 文件读写：通过系统 picker 获取临时授权 URI，必要时 `fileAccessPersist` 持久化；不预设全盘读写权限。
- 打印：若保留 PDF / 打印能力，按 `@ohos.print` 要求声明 `ohos.permission.PRINT`。
- 应用不发起网络请求（vendor 全离线），原则上不需要联网权限。

## 5. 环境准备清单

### 5.1 版本配套（已核查）

| 项 | 对齐版本 | 依据 |
| --- | --- | --- |
| 目标系统 | KaihongOS 6.1.1 / OpenHarmony 内核 6.1.0.35 | 用户指定 |
| API Level | **API 23**（OpenHarmony 6.1 Release） | 内核 6.1.0.35 属 6.1 Release 线 |
| OpenHarmony Public SDK | **6.1.0.31**（API 23 Release） | 6.1-Release 公开目录 |
| DevEco Studio | **6.1.0 Release** | 与 API 23 配套；HarmonyOS 6.1.1(24) 才对应 API 24 / DevEco 6.1.1 |

### 5.2 本机环境核查（2026-12-17）

- 系统：Windows 11 家庭版 24H2（10.0.26300）64 位，AMD64。
- 内存：15.7GB（低于 DevEco 推荐 16GB 线；日常使用可跑，开模拟器时需关闭其他大内存进程）。
- 磁盘：C 盘可用 95.2GB；D 盘可用 735.1GB → IDE 与 SDK 一律落 D 盘。
- 既有安装：未发现 DevEco Studio / HarmonyOS / OpenHarmony SDK；全局仅有 `@deveco/deveco-code` 0.2.1（Agent CLI，不替代 IDE）。
- 目录规划：安装目录 `D:\DevEco Studio`；安装包 / SDK 缓存 `D:\DevEcoStudio-Downloads`。

### 5.3 待完成项

- [ ] DevEco Studio 6.1.0 Release 安装包下载（**卡点**：安装包仅华为开发者下载中心分发，强制登录华为账号；匿名访问 302 到 CAS 登录页，无公开直链，归档站只有 3.1 及更早旧版）。
- [ ] IDE 安装到 `D:\DevEco Studio`，JDK / Node / 模拟器组件按需安装。
- [x] OpenHarmony Public SDK 6.1.0.31 预下载并解压（API 23，Windows 组件）：
  - 原始包：`D:\DevEcoStudio-Downloads\ohos-sdk-windows_linux-public.tar.gz`（2384.1MB），SHA256 `b833b75a64ee46bbd7880921abbb49b733ec5c8171b6684c9b524d57f624cee0`，校验通过。
  - 组件 zip：`D:\DevEcoStudio-Downloads\sdk-public\windows\`（ets / js / native / previewer / toolchains）。
  - 已解压标准布局：`D:\DevEcoStudio-Downloads\sdk-public\ohos-sdk\`（`ets/ js/ native/ previewer/ toolchains/ manifest_tag.xml`）；IDE 装好后在 Settings > OpenHarmony SDK 指向该目录，或由 IDE 重新下载对齐。
- [ ] 华为开发者账号、调试证书与 profile；发布签名证书。
- [ ] 鸿蒙 PC 真机或 2in1 模拟器；`hdc` 连通。
- [ ] Node ≥ 22（Electron-OH 自编译场景）；源码编译通常在 Ubuntu 环境进行，需确认云主机是否具备。
- [ ] Electron-OH 预编译产物或源码仓库访问权限（GitCode `openharmony-sig/electron` / CPF-Electron）。

> 下载源已排查排除：`repo.huaweicloud.com/deveco/` 为 SPA 门户无静态包；`repo.huaweicloud.com/openharmony/deveco/` 404；开鸿平台 freedownload 仅旧版 DevEco 3.5 且需申请；npm `@deveco/deveco-cli` 为薄编排层，不自带 IDE/SDK。

## 6. 里程碑建议

| 阶段 | 目标 | 验收 |
| --- | --- | --- |
| M0 环境与账号 | 工具链、证书、真机/模拟器、Electron-OH 运行时就绪 | 示例工程可打包安装到设备 |
| M1 窗口跑通 | FreeMD 渲染静态资源在鸿蒙容器内显示，主题/视图/编辑器基础可用 | 启动不白屏，编辑器可输入，大纲与阅读区联动 |
| M2 能力桥接 | 文件打开/保存/另存、最近记录、图片粘贴落盘、消息确认、外链跳转接通 | 核心文档读写闭环 |
| M3 功能回归 | 公式、Mermaid/PlantUML、代码高亮、图片灯箱、拖拽、全屏、日志落盘逐项过 | 与桌面版功能清单对齐，缺口登记 |
| M4 导出方案 | PDF 导出落地（Chromium `printToPDF` 或 ArkTS 打印链路）；不可行则首版本隐藏 | 导出文件可在系统侧打开 |
| M5 签名发布 | 权限申请、HAP 签名打包、真机回归、版本号与发布说明 | 产出可安装 HAP 与发布记录 |

## 7. 已知风险与坑位

- **冷启动闪白/灰屏**：Electron 的 `show:false` 优化在鸿蒙底层不生效，需在 ArkTS 侧加 loading 占位。
- **虚拟键盘拉起**：容器失焦会导致键盘不弹起，需在容器节点配置默认焦点。
- **包名 / 权限缺失导致 crash**：改应用包名后必须补齐声明权限，否则启动崩溃。
- **`.node` 原生插件**：Electron-OH 支持较差；本项目当前无原生模块，后续引入依赖需先确认 OHOS 可用性。
- **`printToPDF` 不确定**：必须在 M1 阶段尽早验证，避免 M4 才发现导出链路不可用。
- **体积**：路线 A 自带 Chromium，HAP 预计 300 MB 级，上架市场可能面临大小与审核关注；路线 B 体积更优但垫片成本高。
- **系统版本碎片**：ArkWeb 内核版本随系统迭代（4.1–5.1 为 M114，6.0/6.1 为 M132，7.0 为 M144），渲染层语法需按最低目标系统内核回退检查。

## 8. 待决策项

已确认：路线 A；目标 KaihongOS 6.1.1 / OpenHarmony 6.1.0.35；PDF 导出保留；本机安装 DevEco Studio。

仍待确认：

1. 交付形态：内部测试 HAP、上架应用市场，还是先出适配工程源码。
2. 签名材料：调试证书 / profile 由谁提供；是否需要发布证书。
3. 调试设备：真机 2in1 PC 还是模拟器；`hdc` 连接方式。
4. 体积接受度：路线 A 自带 Chromium，HAP 预计 300MB 级；若市场有大小限制，需提前评估路线 B。
5. 华为开发者账号：登录态由本人在下载中心完成（下载 IDE 安装包的前置条件）。
