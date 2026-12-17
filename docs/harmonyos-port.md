# FreeMD HarmonyOS PC 适配方案

> 状态：**环境就绪 / 待搭壳工程**。DevEco Studio 26.0.1 与 OpenHarmony SDK API 23（6.1.0.32）已安装并识别；当前发布管线只产出 Windows / Linux / macOS 包，鸿蒙版（HAP）是一次独立的平台适配，不是给 electron-builder 加一个目标。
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
| OpenHarmony Public SDK | **6.1.0.32**（API 23 Release，IDE 管理器在线拉取） | 本机 SDK 各组件 `oh-uni-package.json` 校验 |
| DevEco Studio | **26.0.1 Release**（build 261.23567.138.36.2601450） | 新 IDE 可向下兼容编译 API 23 工程，`compatibleSdkVersion` 在允许区间内设到 23；设备侧能力以目标 API 为准，不得使用超 23 的接口 |

### 5.2 本机环境核查与安装结果（2026-12-17）

- 系统：Windows 11 家庭版 24H2（10.0.26300）64 位，AMD64。
- 内存：15.7GB（低于 DevEco 推荐 16GB 线；日常使用可跑，开模拟器时需关闭其他大内存进程）。
- 磁盘：安装前 C 盘约 95GB 可用、D 盘约 736GB；最终 IDE 落 D 盘，SDK 经向导接受默认路径落 C 盘，安装后 C 盘仍约 91.4GB 可用。
- DevEco Studio：安装目录 `D:\ProgramFiles\DevEco Studio`，启动器 `bin\devecostudio64.exe`；内置 Node v24.14.1、ohpm 26.0.1.220、hvigor 包装器 `tools\hvigor\bin\hvigorw.bat`。
- SDK 根目录：`C:\Users\devsh\AppData\Local\OpenHarmony\Sdk`。
  - **API 23（6.1.0.32 Release）**：ArkTS(ets)、JS、Native、Previewer、Toolchains 五组件全部已安装，设置面板状态均为「已安装」；`ets/api` 下 433 个 `.d.ts` 声明；`toolchains/hdc.exe` 就位。
  - API 26.0.0.38：ArkTS、JS、Previewer、Toolchains 已安装；Native 未安装（本工程纯 JS/ArkTS 壳，不自编译 C/C++）。
- 代理：IDE HTTP 代理改为手动配置 `127.0.0.1:7890`（mihomo-party），「检查连接」对 developer.huawei.com 返回成功；直连时 SDK 目录请求会超时回退到本地列表。
- 已自动创建 HVD 模拟器实例：2in1 / Tablet / Foldable / Phone（镜像尚未启动验证）。

### 5.3 待完成项

- [x] DevEco Studio 安装包下载与安装（用户自行完成华为账号登录后下载，装到 D 盘）。
- [x] OpenHarmony SDK API 23 五组件安装并经 IDE 设置面板识别为「已安装」。
- [ ] 华为开发者账号、调试证书与 profile；发布签名证书。
- [ ] 鸿蒙 PC 真机或 2in1 模拟器；`hdc` 连通并能安装调试包。
- [ ] Node ≥ 22（Electron-OH 自编译场景）；源码编译通常在 Ubuntu 环境进行，需确认云主机是否具备。
- [ ] Electron-OH 预编译产物或源码仓库访问权限（GitCode `openharmony-sig/electron` / CPF-Electron）。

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

## 9. 实施进展记录（2026-12-17）

### 9.1 运行时选型与落位

- 运行时：**Electron-OH v34.8.6**（Chromium 132，对齐 OpenHarmony 6.1 / API 23 线），取自 atomgit CPF-Electron/Electron 预编译包；SHA256 已校验匹配。
- 本地工作区：`D:\Project\doubaoWS\freemd-ohos\`（**独立于桌面 FreeMD 仓库，不提交 git**）。
  - 制品：`runtime\v34.8.6-20260929.1-release.zip`；解包 `runtime\extracted\libelectron\`，其中 `lib.unstripped/`（1.15GB 调试符号）不进工程。
  - 构建工程：`ohos_hap\`；产物自检 `electron\build\default\outputs\default\`。
- 载荷落点：`web_engine\src\main\resources\resfile\resources\app\`（main.js / preload.js / logger.js / package.json / renderer 全套含 vendor 离线资源）。
- 原生库落点：`electron\libs\arm64-v8a\`（libelectron / libadapter / libffmpeg / libc++_shared 四个 so）。

### 9.2 工程配置

- `bundleName`：`ai.cypowerai.freemd`；`versionCode` 2002000；`versionName` 2.0.2；应用名 FreeMD。
- `runtimeOS`：**OpenHarmony**（避免触发商业版 HMS loader）；`compileSdkVersion` / `compatibleSdkVersion` 均为数字 **23**。
- 首窗口 metadata：1200×780 居中。
- 权限清单已收窄：移除读粘贴板、目录读写、定位、麦克风、相机、蓝牙、录屏、悬浮窗等 ACL 受限项；保留 INTERNET / 网络信息 / 运行锁 / 打印 / 终止前回调 / 文件访问持久化 / 窗口光标锁定等。

### 9.3 主进程降级适配（OH 副本，不改动桌面基线）

- 移除 `requestSingleInstanceLock` / `second-instance` / `activate`（能力探测 + try/catch）。
- `setAppUserModelId` 包 try/catch；`getPath('documents'/'pictures')` 取不到时回退 userData 子目录。
- 为 OH 创建 Electron Tray（窗口与托盘强绑定）。
- 三份 JS（main/preload/logger）`node --check` 语法通过；渲染入口 `loadFile(__dirname/renderer/index.html)`、preload 与 vendor 相对路径基准核对一致。

### 9.4 商业版 Kit 裁剪（SDK 23 不含 8 个商业 Kit）

摘除适配：AccountKit、AppGalleryKit、CoreSpeechKit、CoreVisionKit、FileManagerServiceKit、ShareKit、StatusBarExtensionKit、StoreKit。

- 从 `JsBindingMethod.ets` 注册表摘除 7 个 Bind 的 import 与 `bind()`；从 `AdapterModule.ets` 摘除 ShareAdapter。
- 物理删除 6 个不兼容 adapter 与 7 个 Bind；`StatusBarManager.ets` 重写为 OH 空实现（保留类名、构造注入与 6 个公共方法签名，`ensureForHiddenWindow` 返回 false 走普通窗口路径）。
- `WebBaseAbility` 的 ShareKit 分享接入置空；`Login.ets` 改占位空页；删除 `StatusBarEntryAbility.ets` 与 `QuickLoginButtonComponent.ets`，并从 module.json5 移除其注册。

### 9.5 构建结果

- `hvigorw assembleApp --no-daemon` **BUILD SUCCESSFUL**。
- 未签名 HAP：`electron\build\default\outputs\default\electron-default-unsigned.hap`，192.67 MB。
- 自检（解压核对）：4 个 so 齐全；FreeMD payload（main/preload/logger/package.json + renderer 全套 vendor 资源）齐全；Chromium 运行时资源（icudtl.dat、resources.pak、chrome_100/200_percent.pak、zh-CN/en-US.pak、snapshot_blob.bin、v8_context_snapshot.bin）齐全；`pack.info` 确认 API 23、deviceType 2in1/tablet、主入口 EntryAbility。
- 交付副本：`dist\FreeMD-2.0.2-ohos-arm64-unsigned.hap`，SHA256 `53BF73C53CFD7B1229C56D5AE0FE66B3E9A43A4707E79B33C527317BE5B270F5`。

### 9.6 运行时已知降级（编译已过，未真机验证）

被摘除 Kit 对应的 JS 绑定在 OH 侧无实现，触发时回调落空，装机后重点核对：

- `shell.showItemInFolder`（文件夹中显示）— 无对等能力，暂降级。
- 桌面快捷方式、自动更新、系统分享、语音 TTS、形状识别 — 本期不暴露。
- `shell.openExternal`（外链打开）**保留**，由 `ExternalProtocolAdapter.OpenExternal` 承载。

### 9.7 当前阻塞：签名

- 未签名 HAP 不能 `hdc app install`；工程内无证书 / profile（无 `.sign` 目录、无 p12/cer/p7b）。
- 当前 `hdc list targets` 为空，**真机尚未连接**，取不到设备 UDID，无法生成绑定设备的调试 profile。
- 签名工具：OpenHarmony SDK 23 `toolchains\lib\hap-sign-tool.jar`，支持本地自签（CA / 应用证书 / profile 证书 / sign-profile / sign-app）；也可在 DevEco Studio 内登录开发者账号走自动签名。
- 待办：连接真机取 UDID → 生成调试证书与 profile（DevEco 自动签名或命令行自签）→ 对 HAP 签名 → `hdc install` 回归首屏、渲染、保存、PDF 导出。
