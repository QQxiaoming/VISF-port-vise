# VISF / VISE 原生兼容性与共存审计

审计日期：2026-12-22

## 1. 范围和结论

- 审计对象：VISF `da99937` 工作区（含未提交的 Fappages 文本迁移），VISE `v0.9.7` / `55d46f99` 的本地源码。RVA 和容量只适用于所审版本。
- 本文是静态源码审计，不代表已经安装、测试了所有第三方插件。**已确认**表示代码中存在相同入口或明确的状态处理缺陷，不等于已经在用户客户端复现；**条件风险**表示需要两个功能同时操作同一资源。
- 当前没有可供确认的完整第三方插件安装清单。下文点名的 `vise-luau`、ViceHook 和 `vise-mnk` 是本地 VISE 源码中可核对的例子，不代表它们的所有功能都不能与 VISF 共存。
- VISF 是 VISE 插件：要求 Host ABI 1.10、Game UI v1 表中所需字段存在；这不意味着升级 Game UI 的版本号，也不意味着已完成全部原生迁移。

**最重要的结论：**

1. VISF 骨骼 Hook 与 VISE pose FK 使用同一入口；启用 `vise.anim.pose.*` 等功能时存在确定的安装冲突，加载先后影响哪一方失败。
2. VISF 私有文本 Hook 与 VISE native items 的 `_TEXT_SET` / `_ITEM_SET_NAME` 使用同一入口；与 Game UI `text_override` 是两个不同的文本服务，不应混为一谈。
3. VISE Host `register_hook` 不提供同地址 Hook 链。通过 Host 注册只能统一管理资源，**不能**保证与其他插件共用 Hook；VISF 的旧链式兼容注释不适用于当前 VISE Host。
4. 已迁移的 Game UI 资源仍有共享容量、名称和输入竞争；Page/Prompt 某些失败路径目前还不满足本文的清理重试要求。
5. 本轮仅整理审计，不修改运行代码。本文列出的修复方向和测试矩阵是后续工作，不是已完成的兼容保证。

## 2. 不可变约束

### 2.1 存档和游戏数据

- VISF 不得读取、写入或间接修改用户游戏存档，不使用 VISE `save_data_get/set`；独立配置、`people.txt`、照片和进程内状态不应依赖修改存档。读取游戏运行时状态用于正常功能判断不等于持久化存档。
- 不 patch、复制覆盖、VFS overlay 或通过 DirectStorage substitution 修改 `ttdb_ui.ttpf`、`ttdb_peds_*.ttpf` 等游戏数据；可只读导入，不得写回或生成覆盖包。
- UI 图片使用独立资源和 VISE picture API；Mandy Ped skin 效果保持 stock，等待具备相应语义的 VISE core API，不能借 UI picture API 或 TTPF 覆盖冒充完成。

### 2.2 资源与线程

- 依据对应 API 的线程要求，在 VISE script/game thread 注册、轮询和清理 Game UI 资源；`UNAVAILABLE` 等暂时失败必须保留可重试的状态。
- VISF 按进程驻留设计，不承诺热重载或热卸载；不能假定 worker-thread shutdown 可成功移除 Game UI 资源。进程退出时依赖 VISE/操作系统回收，不等于运行中可以丢失句柄。
- VISE 关键桥接缺失时明确失败，不增加私有等价 fallback。VISF、Phone Home App、Contacts 与 Strangers 固定启用，不提供运行时全局禁用/再启用设置。
- 上述是目标约束，**并非所有当前实现均已满足**；Page 和 Prompt 的例外见第 4.4 节。

## 3. 迁移现状

| 能力 | 当前实现 | 仍保留的部分或限制 |
|---|---|---|
| VISE bridge / 启动 | 插件检查 Host ABI、Game UI 表大小和函数指针；主要 gameplay Hook 安装失败则拒绝部分初始化 | 私有文本 Hook 安装失败只警告并继续，可能导致自定义标签缺失；需检查日志 |
| Notice / Toast | `notice_show/cancel` | 文本和本地化仍由 VISF 负责；共享 VISE 池 |
| Prompt | Phone Book、Targeted、Companion、Furniture、Car、Escort 使用 VISE Prompt | 自定义组合键仍使用私有 Prompt；按键和错误清理仍可能竞争 |
| Group / Page | Flirt 动作菜单使用 Group；非 Mandy 任务三选菜单使用 Page | Mandy 剧情选择仍使用原生 Modal；Page 失败路径待修复 |
| 手机 Home / Contact | Fappages、Pester、Strangers tile 和 Lucia story contacts 由 VISE 管理 | 应用内 News/Dating/WhatUp 的 DataModel、转场和部分事件仍是 VISF 专用实现 |
| UI 图片 | 三个 App 图标和 Pester/Strangers 当前人物图使用 `picture_rgba` | 人物图交替使用两个 slot，而非一个；共享 64 项图片池 |
| 文本 | Fappages 的 `BREAKING_NEWS`、`CAF_GOBACK` 使用 `text_override/clear` | 其余自定义标签仍依赖 VISF 私有文本 Hook；两个 stock hash 全局共享 |
| 地图 / GPS | 游戏 stock `BLIP_STYLE_OBJECTIVE`、`blip_ambient_partner`；VISF 管理 blip 和 GPS | 没有自定义样式可直接替换；现有 GPS route 使用共享 slot 1 |
| 动画 / 服装 / 场景 | 保留专用 Hook、内存布局和场景逻辑 | VISE 现有接口不覆盖全部语义，且 pose 入口已与 VISE 冲突 |
| 存档 | 不使用 VISE save data | 永久排除，见第 2 节 |

Fappages 两处文本覆盖的安装、回滚及清理由 script tick 管理，失败保留状态重试；仍须在游戏内验证中英文、切换角色、进入详情及退出后原版 News 恢复。[桥接实现](../mods/intimacy/src/ui/vise_bridge.rs)、[Fappages 实现](../mods/intimacy/src/ui/fappages.rs)。

## 4. 与其他 VISE 插件的共存问题

### 4.1 已确认的同入口 Hook 冲突

| 入口 / 对方功能 | 条件与可能结果 | 证据和处理方向 |
|---|---|---|
| `0x04DA5740` 骨骼 pose FK；`vise-luau` 的 `vise.anim.pose.*`、使用该 VISE pose 服务的 ViceHook 功能 | VISF 的 `crSkeleton::PoseAndUpdateFused` 与 VISE pose FK 对同一入口安装 Hook。VISF 先安装时，VISE pose 服务首次设置 override 可能返回 `UNAVAILABLE`；VISE pose 先安装时，VISF 必需 Hook 注册会失败并中止初始化。只加载 Luau/ViceHook 而不启用相关 pose 功能，不能据此认定一定冲突 | [VISF Hook 列表](../mods/intimacy/src/lib.rs)及 [RVA](../mods/intimacy/src/runtime/rva.rs)；VISE `core/src/core_dll.cpp` 的 `AnimPoseBridge::ensure_installed_locked` 和 `core/include/vise/anim_pose.hpp`。优先设计共享 pose 服务或 VISE 统一调度，并先验证 VISF 的骨骼顺序和语义；不要仅改变加载顺序 |
| `0x0375D280` 文本 lookup；使用 VISE native items `_TEXT_SET` / `_ITEM_SET_NAME` 的插件或脚本 | 两者都要求原始入口并独立安装 Hook。VISF 先占用时，VISE native items 的文本能力可能不提供或安装失败；VISE 先占用时，VISF 私有文本 Hook 无法安装，插件仍启动但部分 VISF 标签可能缺失 | [VISF 文本 Hook](../src/pause_entries.rs)、[插件初始化](../vise-plugin/src/lib.rs)；VISE `core/src/native_items.cpp` 的 `ensure_text_hook` 和 `text_lookup_rva`。应整合文本服务或消除 VISF 对该入口的依赖 |

VISE Game UI 的 `text_override` 使用另一层 lookup（`0x037580D0`），不是上表 native items 的 `_TEXT_SET`；迁移 Fappages 的两个 stock hash **没有**消除 VISF 对 `0x0375D280` 的占用。调用链上的覆盖优先级仍需实机验证。

一般规则：VISE `core/src/offline_core.cpp` 的 Host Hook registry 对同一 RVA 返回 `ALREADY_REGISTERED`，并校验目标指令；core 自行安装的 Hook 虽不一定在此 registry 中，同样可能造成 prologue 不匹配。[VISF Host 适配器](../src/host.rs)明确注明不支持链式管理。[preflight](../mods/intimacy/src/runtime/rva.rs)能识别已有跳转，**不等于**后续 VISE 注册会链入。必要 Hook 任一失败时，VISF 会拒绝部分初始化并尝试回滚；私有文本 Hook 是非致命例外。不可依据旧 standalone loader 的链式行为推断 VISE 共存。

**启动失败回滚缺口：** [安装流程](../mods/intimacy/src/lib.rs)在报告必需 Hook 失败前仍会安装 DualSense vtable Hook；[初始化失败清理](../vise-plugin/src/lib.rs)调用的 `intimacy::shutdown` 没有恢复这两个 slot。因而同入口冲突导致启动失败后，仍可能留下手柄 Hook；如果此后模块被卸载，slot 还可能指向失效代码。是否发生卸载取决于宿主生命周期，不能断言启动失败后一定立即卸载。应在安装成功后再启用副作用，或实现有所有权检查的回滚；这与不支持运行时热卸载是两回事。

### 4.2 Stock 手机页面与全局文本

| 条件风险 | 影响 | 现状 / 后续 |
|---|---|---|
| 其他插件同时改写 News、Dating 或 WhatUp 的 DataModel、页面路径、转场或手机事件 | 页面内容串用、事件被消费、返回或打开错误页面；Home tile 均由 VISE 注册也不能隔离应用内 stock screen | [手机路由](../mods/intimacy/src/ui/phone.rs)、[Fappages](../mods/intimacy/src/ui/fappages.rs)、[Pester](../mods/intimacy/src/ui/pester.rs)。与同类手机插件实测两种打开顺序、切换和退出；长期需要独立页面或统一路由/所有权 |
| 其他插件同时覆盖 `BREAKING_NEWS` `0xFFAF9F30` 或 `CAF_GOBACK` `0xE82BA0B6` | VISE `text_override/clear` 按全局 hash 操作，并无插件 owner 隔离：后写覆盖前写，退出时清除可能移除对方的值 | 当前 Fappages 有失败回滚，但不能恢复另一个插件的先前值；建议 VISE 增加 owner/token 与覆盖栈，或改为不修改 stock hash 的独立文本 |
| 其他插件使用相同手机 app 名或其 JOAAT hash | VISE 按 name hash 查找已有 app 并更新，可能共享 ID、覆盖名称/图标或互相移除 | VISF 名称为 `visf.fappages`、`visf.pester`、`visf.strangers`；VISE `core/src/game_ui.cpp::phone_app_add_impl`。前缀降低但不消除同名或 hash 冲突 |
| 其他插件使用相同 picture 名称 | `picture_rgba` 同名可替换现有图片，可能导致头像或图标互相变化；不同名称的 hash 冲突也可能被拒绝 | VISF 使用 `visf.phone.fappages`、`visf.phone.pester`、`visf.phone.strangers` 和 `visf.phone.profile.0/.1`；VISE `picture_insert_pixels`。应使用唯一命名并在 API 层增加 owner 隔离 |

### 4.3 输入、相机和游戏世界

| 条件风险 | 影响和当前缓解 | 证据 / 后续 |
|---|---|---|
| `vise-mnk` 与 VISF 场景鼠标同时捕获 | 两者都可能使用进程级 Raw Input 鼠标注册，后注册者改变消息接收目标；切换时可能出现镜头不动或鼠标输入丢失。VISF 优先 tap host 的 `GetRawInputData`，否则仅在场景 capture 时临时接管并尝试恢复；这不保证能读取 `vise-mnk` 自己窗口/模块收到的输入 | [VISF mouse](../mods/intimacy/src/input/mouse.rs)；VISE `plugins/vise-mnk/src/plugin_entry.cpp::poll_thread_main`。以启用/禁用、进出场景、切前后台分别验证；长期由宿主共享输入或仲裁 capture |
| 同一物理按键被 VISF 和其他插件同时使用 | Prompt 同屏不代表事件独占，可能一次按键触发多个动作；场景/目标状态下 VISF 还会屏蔽部分底层 control | [输入处理](../mods/intimacy/src/runtime/rva.rs)、[Prompt bridge](../mods/intimacy/src/ui/vise_bridge.rs)。测试手柄和键鼠组合；需要共享焦点/输入仲裁，不能靠物理键轮询伪造 VISE 事件 |
| 其他插件写同一 DualSense `ioPad` vtable slot 或触觉效果 | VISF 保存并调用安装时的前一个指针，但后加载方若直接覆盖而不转发，仍可能丢失输入或效果；触觉写入本身也可能互相覆盖 | [dualsense.rs](../mods/intimacy/src/input/dualsense.rs)。vtable 写入不经过 Host Hook registry；需实测安装顺序、手柄连接及恢复 |
| 其他插件同时控制 script camera、玩家或同一 NPC 的任务、动画、位置、碰撞、服装 | VISF 场景期间的锁定、恢复、相机、动画和衣物操作与对方写入可能互相覆盖；“退出时恢复”也可能覆盖对方中途变更 | [场景运行时](../mods/intimacy/src/runtime/rva.rs)、[服装](../mods/intimacy/src/people/undress.rs)、[动画](../mods/intimacy/src/animation/skeleton.rs)。按对象和生命周期仲裁；不是所有同类插件都必然冲突 |
| 其他插件同时设置导航或原生 objective | VISF 在 escort/bootycall 中设置共享 GPS focus 和 route slot 1，清理时可清掉后来由其他插件设置的路线；objective 也可能竞争 | [GPS 封装](../mods/intimacy/src/runtime/rva.rs)、[escort](../mods/intimacy/src/interaction/escort.rs)、[bootycall](../mods/intimacy/src/interaction/bootycall.rs)。当前没有 owner-aware route API，退出前应先确认所有权或由 VISE 仲裁 |

本地 VISE 发行源码中的具体组合还应注意：

| 插件 | 共存边界 |
|---|---|
| `vise-menu` | VISF 通过其 extension 注册设置；菜单不存在或扩展 ABI 不匹配时设置入口可能不可用，并不自动意味着 VISF gameplay 无法启动。菜单的传送、自由相机、服装等功能若在 VISF 场景中作用于同一对象，存在上表的状态竞争；不是说打开菜单就一定冲突。见 [插件初始化](../vise-plugin/src/lib.rs)及 VISE `plugins/vise-menu/src/trainer.cpp` |
| `vise-vfs` | 其 loose-file/stream 替换可能改变 VISF 依赖的 stock 资源或场景表现，须以实际替换文件为准；VISF 已删除自身的 VFS/TTPF 注入，因此不能仅凭安装 `vise-vfs` 断定 Hook 冲突。见 VISE `plugins/vise-vfs/README.md` |
| `vise-textures` | 其他插件的 `.dgtex` 可以通过 DirectStorage 在运行时替换纹理，可能改变 VISF 使用的 stock 角色或 UI 资源；具体冲突取决于实际 key 和资源。VISF 不再安装自己的 DirectStorage UI 纹理 Hook，不等于其他插件不可能改变画面。见 VISE `plugins/vise-textures/README.md` |

### 4.4 共享容量与错误恢复

VISE 0.9.7 源码中的容量是**整个运行时共享**而非每插件独占：Host Hook 128、Game UI picture 64、phone app 32、Prompt 32、Group 16、Page handle 8；不同类型的限制不可相加理解为同一池。VISE 自身或其他插件也可能占用。文本服务还有独立容量，不能把 Game UI 的 text key、text override 与 native items 文本池视为同一个池。见 VISE `core/include/vise/offline_core.hpp`、`core/include/vise/game_ui_runtime.hpp`、`core/src/game_ui.cpp`。

- VISF 最多按需持有三个 App icon 和两个交替的 profile picture slot，不是“一个人物图片 slot”；空间不足时图片注册可能失败，App 或头像可能无法显示并重试。
- Page close 现在在 `OK/NOT_FOUND` 前保留句柄并重试；已选按钮也等关闭成功后才交付。`page_show` 失败仍不会自动恢复请求，手机选择页会提示并返回列表。实机行为仍需验证。见 [vise_bridge.rs](../mods/intimacy/src/ui/vise_bridge.rs)。
- **代码已确认：Prompt hide 失败可能丢 ID。** Phone Book、Targeted 和 managed prompt 的部分关闭/换标签路径在 `prompt_hide` 失败后仍清零或替换 ID，部分路径忽略返回值；可能遗留 Prompt、产生重复提示或占用共享容量。Group close 则保留 ID 并在失败时重试，不能把两者混为一谈。见 [vise_bridge.rs](../mods/intimacy/src/ui/vise_bridge.rs)。
- Phone App / Contact 清理会保留非 `NOT_FOUND` 失败状态重试；Fappages 的 stock 文本清理也单独保留状态。容量耗尽、`UNAVAILABLE` 和并发状态变化仍需通过注入失败测试及实机验证。

## 5. 新迁移计划

按“先消除冲突，再扩展覆盖面”分阶段交付；每阶段分别构建、回归，并记录游戏内验证结果。以下均为**待完成计划**，不代表已实现或已验证。

### 阶段 1：启动安全与资源清理

- 修复初始化失败后 DualSense vtable slot 未回滚的问题；恢复时检查当前所有权，避免覆盖其他插件后续安装的 Hook。
- 修复 Page 打开失败丢请求、关闭失败丢 handle，以及 Prompt hide 失败丢 ID 的路径；暂时失败保留状态重试。
- **验收：**模拟必需 Hook 安装冲突、`OK`、`NOT_FOUND`、`UNAVAILABLE` 和重复关闭；失败后没有遗留属于 VISF 的 Hook 或 UI 资源，也不破坏其他插件的 slot。

### 阶段 2：统一文本服务

- 在 VISE 中设计共享文本入口的统一所有者和分发机制，协调 `0x0375D280` 与 Game UI 文本服务的调用关系和优先级；不得通过跳过 prologue 校验强装 Hook。
- 按调用方逐批迁移 VISF 标签，验证动态文本、长度、生命周期、本地化和 stock hash 所有权；不要将超出当前 API 限制的文本静默截断。
- 只有所有调用方迁移完毕、等价性和游戏内验证通过后，才移除 VISF 私有文本 Hook。Fappages 两处 stock 文本迁移不等于全部完成。
- **验收：**VISF 与使用 VISE `_TEXT_SET` / `_ITEM_SET_NAME` 的插件分别先启动，两方文本均正常；Fappages 退出后恢复原版 News，且不清除其他插件的覆盖。

### 阶段 3：迁移骨骼入口

- 先对照 VISF pose 前后处理、外部缩放读取和物理重建与 VISE pose API 的语义；不足之处先在 VISE 提供共享能力并验证，再移除 VISF 的同地址 Hook。
- 不通过改变加载顺序、无验证链式覆盖或牺牲现有动画表现来规避冲突。
- **验收：**VISF 场景动画、身体缩放和物理表现正常；与 `vise-luau` pose 分别先启用时均可使用，并验证非 VISF 人物不受影响。

### 阶段 4：手机与输入共存

- 逐步迁移或协调 News/Dating/WhatUp 的 stock 页面路由、事件和所有权；Home tile 已迁移不代表应用内页面已隔离。
- 协调 `vise-mnk` Raw Input 捕获、场景镜头及同键 Prompt 的输入焦点；需要时扩展 VISE 共享输入或仲裁接口。
- **验收：**双方手机应用可先后打开、切换、退出并恢复原版页面；键鼠和手柄在场景前后及切换前后台时均正常。

### 阶段 5：共享资源所有权

- 处理 stock 文本、picture、phone app 和 GPS route 的命名、覆盖和清理竞争；需要时由 VISE 提供 owner/token 与仲裁机制。
- 不能把简单保存并恢复旧值当作并发所有权协议；阶段 2 的文本方案应与本阶段一致。
- **验收：**两个插件先后修改同一资源并以不同顺序退出时，一方的清理不会移除另一方仍持有的资源。

### 阶段 6：深层能力与旧加载链收尾

- 地图当前没有私有 style/sprite 注册可替换；仅在 VISE 提供并实测等价的 blip、route 生命周期后迁移。服装、任务、Ped material、相机和触觉同样以语义等价为前提。
- `loader/`（`xinput1_4.dll` proxy）与 `payload/`（standalone `bbc_mods.dll`）已删除，`local-build-deploy.ps1` 与 CI 仅构建 `vise-plugin` 的 release 产物；根 crate `bbc-mods`、`mods/intimacy` 作为其依赖库保留。standalone detour 路径的残留代码清理见第 9 节。
- **验收：**迁移功能的创建、更新、结束和恢复与现有行为等价；发行物不再依赖旧加载链，也不修改游戏存档或游戏数据文件。

阶段 2、3、5 可能需要同时修改 VISE；如现有 API 无法提供等价语义，应先补齐能力并明确阻塞，不保留等价的私有 fallback。各阶段的跨插件验收按第 6 节执行。

## 6. 共存验证矩阵

每组记录 VISE/VISF 版本、游戏构建、启用插件、加载顺序、操作和两份日志；按功能逐项标记通过/失败/未测，不以“游戏能启动”代替功能验证。

| 组合 | 必测操作与判定 |
|---|---|
| VISF + `vise-luau` pose | 两种启用顺序；对非 VISF 和 VISF 场景人物设置/清除 pose；检查返回值、双方动画、启动及 Hook 日志 |
| VISF + VISE native items 文本功能 | 两种初始化顺序；调用 `_TEXT_SET` / `_ITEM_SET_NAME` 并打开 VISF 标签页面；检查返回值、文本及两方 Hook 日志 |
| VISF + `vise-mnk` | 启用/关闭 mnk；场景前、场景中、场景后和切前后台移动鼠标；验证双方镜头、输入及恢复 |
| VISF + 其他手机插件 | 同时注册 Home App/Contact；先后打开双方页面，切换 News/Dating/WhatUp、返回、收起手机并再次打开；验证事件不串、原版屏幕恢复 |
| VISF + 其他 UI 插件 | 同屏 Prompt、Group、Page、Toast；同键与不同键；制造 `UNAVAILABLE`、资源池满和恢复；无重复提示、丢失选择或遗留句柄 |
| VISF + 导航/场景插件 | 双方先后设置 route、相机和同一 NPC 状态；结束任一功能后确认另一方状态不被错误清除或回滚 |
| 公共边界 | 完整重启游戏；测试 transition 失败、资源不足和暂时不可用；确认没有游戏存档或游戏数据覆盖文件变更 |

现有自动化测试和单插件玩法测试不能证明跨插件共存；特别是 Hook、Raw Input、游戏 UI 与 route 的最终结果需要目标客户端验证。

## 7. 排查与证据索引

- 启动/Hook：查看 `visf.log` 中 `hook preflight failed`、`register_hook rejected RVA`、`hook installation incomplete` 或 `optional VISE text lookup hook`；再对照 VISE 日志中的 Hook 安装/拒绝信息和 RVA。Hook 不同、前缀损坏或游戏版本不匹配也会产生类似症状，不能仅凭报错断言是某个插件造成。
- Pose：检查 VISE 的 `anim pose FK hook install failed` 和 pose API 返回状态；需要确认是否实际调用了 pose 功能。
- 手机/图片/Prompt/Page：检查 `phone_app_add`、`picture_rgba`、`prompt_hide`、`page_show/page_close` 的状态码和发生时间；状态码需结合线程、容量、资源状态解释。
- Raw Input：关注 `sharing host raw mouse input`、`temporarily routing host raw mouse input`、`raw mouse registration changed` 与 `vise-mnk` 启用状态；记录游戏窗口焦点及鼠标接收方。
- 代码入口：[VISF 插件初始化](../vise-plugin/src/lib.rs)、[Host 适配器](../src/host.rs)、[Hook 列表](../mods/intimacy/src/lib.rs)、[Game UI 桥接](../mods/intimacy/src/ui/vise_bridge.rs)；对方实现位于本地 VISE 仓库的 `core/src/core_dll.cpp`、`core/src/native_items.cpp`、`core/src/game_ui.cpp`、`core/src/offline_core.cpp` 和 `plugins/vise-mnk/src/plugin_entry.cpp`。

## 8. 2026-12-25 当前状态复核（VISE 0.9.8 / ABI 1.10，VISF `5810701`）

### 8.1 环境与已验证基线

- 已安装插件：`Kerosene.asi`（ViceHook 兼容，`pose features off`）、`VIPiss.asi`、`vise-luau.asi`、`vise-menu.asi`、`vise-mnk.asi`（standby）、`vise-textures.asi`（standby，0 个 `.dgtex`）、`vise-vfs.asi`、`visf-vise.asi`。
- `visf.log`：`47/47 hooks placed + pad=true ds_trig=true`；`sharing host raw mouse input via GetRawInputData IAT tap`。`vise.log`：`loaded=7, failed=0`、`Luau anim pose FK bridge bound (ready=yes)`、`game ui: text lookup hook installed`、Kerosene `pose features off`。
- 当前**没有实际 hook 冲突报错**，但下面 P0 两项属于「对方一启用即冲突」的待触发状态；ABI 1.9/1.10 只追加了 pause entry 图标与绘制能力，**未提供**跨插件 prompt 排他、输入仲裁或共享 pose/文本所有权，因此第 4/5 节的迁移计划仍然有效。

### 8.2 已完成、无需再迁移

- VISE Host ABI 1.10 入口、`register_tick` / `register_hook`、`vise-menu` extension 设置注册、`pause_entry`、Game UI bridge 主要 surface（notice/toast、prompt/group/page、phone app、picture、text_key/text_override）。
- `strangers_textures.rs` 旧的 DirectStorage `DStorageGetFactory` IAT + factory vtable Hook（`FACTORY_IMPORT = 0x06793FB8`，与 `vise-textures` 的 `kGetFactoryIatRva` 精确同址）已整体置于 `#[cfg(any())]`，当前不使用；人物图改走 CPU 解码 + `picture_rgba`。
- `HUD_PauseMenu` 模糊由 `BLUR_OWNED` 跟踪，只停止自己启动的效果，不抢 VISE `UI.pause`。

### 8.3 剩余待迁移清单（按优先级）

| 级别 | 待迁移项 | 当前位置与冲突对方 | 迁移方向 |
|---|---|---|---|
| **P0** | 骨骼 pose FK `0x04DA5740` | `mods/intimacy/src/runtime/rva.rs:25` `RVA_CR_SKELETON_POSE_UPDATE`（`lib.rs:3309`）；VISE `core/include/vise/anim_pose.hpp:15` / `core/src/core_dll.cpp:2865` `AnimPoseBridge`。`vise.log:109` 显示 bridge 已 `ready=yes`，Kerosene 打开 pose 也会进入同一入口。VISF 先装→VISE pose override 返回 `UNAVAILABLE`；对方先装→VISF 必需 Hook 失败并 `abort_plugin_init`，整包不启动 | VISE 提供共享 pose 服务（owner/优先级/分段调度），VISF 通过 API 注册 pose 段，移除独占 inline Hook；不靠加载顺序规避 |
| **P0** | 文本 lookup `0x0375D280` | `src/pause_entries.rs:24` `RVA_TEXT_LOOKUP` + `install_vise_text_lookup`（1052）+ `hook_text_lookup`（1023），承担 `phone.rs` / `fappages.rs` / `pester.rs` / `native_screen.rs` 的全部 `register_labels()`；VISE `core/src/native_items.cpp:1495` `text_lookup_rva` / `ensure_text_hook`（`_TEXT_SET` / `_ITEM_SET_NAME`）。注意 Game UI `text_override` 用 `0x037580D0`，Fappages 两处 stock hash 迁移**未消除**本冲突 | 把全部 VISF 标签迁至 VISE `text_key` / `text_set`（需 VISE 补 owner/token 隔离），验证完再移除 `0x0375D280` Hook |
| **P1** | DualSense vtable slot 直接改写且无回滚 | `mods/intimacy/src/input/dualsense.rs:332` `install_pad_hooks` 写 `ioPad::Update`/`ApplyEffects`；`intimacy::shutdown()` 不恢复 slot。与 `vise-mnk` 虚拟手柄/其他手柄插件竞争；P0 触发 `abort_plugin_init` 时仍残留 slot | 安装成功后才写 slot；增加带所有权检查的 `restore_pad_hooks()` 并在 `shutdown()`/`abort_plugin_init()` 调用；长期迁至 VISE 托管手柄/触觉接口 |
| **P1** | 宿主 `user32!GetRawInputData` IAT tap | `mods/intimacy/src/input/mouse.rs:345` `patch_host_iat_get_raw_input_data`（当前 `host_iat_slots=1`）；`vise-mnk` 的 `WM_INPUT` / `RegisterRawInputDevices`（`plugins/vise-mnk/src/plugin_entry.cpp:55,398`）当前 standby，启用后可能互相丢失鼠标输入 | VISE 提供共享 raw mouse delta 仲裁或统一输入通道，替代 IAT tap 与临时 `RegisterRawInputDevices` |
| **P1** | Prompt/Group/Page 失败清理与同键排他 | `ui/vise_bridge.rs:1005,1515` `prompt_hide` 失败仍清零 ID；VISE `INPUT_CONTEXT_A/X/Y/B` 无跨插件排他，VISF 只用 `choice_owns` 做内部互斥（见 `vise_bridge.rs` 文件头注释） | VISE 增加 prompt owner/claim 与释放通知；VISF 先修 `prompt_hide` 失败保留 ID 重试 |
| **P2** | Stock 手机应用内路由与事件 | `ui/phone.rs`、`ui/fappages.rs`、`ui/pester.rs` 的 5 个 Hook（`UIItemCreator::OnFullRefresh/OnCollectionChanged`、`UIObjTemplate::OnFullRefresh`、`UIDataModelPath::Canonicalize`、`UIScriptEventMgr::PushEvent`）与 VISE core phone hooks / `phone_comms` / `social-feed` 竞争；Home tile 已迁移但应用内 News/Dating/WhatUp 页面仍私有 | 迁至 VISE `phone_comms` / `social-feed` / 统一路由与所有权 |
| **P2** | 全局共享资源无 owner 隔离 | `text_override` 覆盖 `BREAKING_NEWS 0xFFAF9F30`、`CAF_GOBACK 0xE82BA0B6`；`picture_rgba`、`phone_app_add`、GPS route slot 1 同样按全局 hash/slot 覆盖与清理 | VISE 增加 owner/token 与覆盖栈；VISF 退出前核验所有权 |
| **P2** | 47 个独占 inline Hook 占用共享 128 Hook 槽位 | `mods/intimacy/src/lib.rs:3294` 起 47 个 Hook 均经 `register_hook`，不支持 chaining；其他插件 hook 任一热点（`camManager::PropagateFrame`、`scrThread::UpdateAll`、`CControl::Update`、`RVA_UNLOCK`、`UIItemCreator::*` 等）会导致一方失败 | 可观测类 Hook（`crClipDict::FindClip`、`fwAnimDirector::PlayClip`、`IsPlayingAnim`、`StopLiveSpeech`、timer 类）改用 VISE 事件/只读诊断 API，缩减独占面 |
| **P3** | 死代码与弱耦合清理 | `strangers_textures.rs:238` 起 `#[cfg(any())]` 旧 DirectStorage Hook；`src/pause_entries.rs` 老式 8 Hook 路径仅剩 `install_vise_text_lookup`；`vise-plugin/src/lib.rs:479` `init_language` 直读 `vise-menu-settings.json`；`sync_choice_blur` 自行管理 `HUD_PauseMenu` stack | 删除死代码；语言改走 VISE ABI/事件；模糊改走 VISE UI kit 服务 |

### 8.4 结论

当前可正常单插件运行，但**尚不能宣称与任意 VISE 插件共存**：`0x04DA5740` 与 `0x0375D280` 是两处确定的同入口冲突（P0），DualSense/Raw Input/Prompt 是三个可触发的仲裁缺口（P1）。第 5 节阶段 1–5 均未落地，其中阶段 2（文本）与阶段 3（pose）依赖 VISE 侧补共享能力，是后续迁移的主要阻塞点。

## 9. 确定可迁到 VISE 现有接口的设计清单（2026-12-25）

判定标准：**VISE 0.9.8 / ABI 1.10 已有等价接口，VISF 单方面替换即可保持语义等价或更稳，不要求 VISE 侧改代码**。凡是仍需要 VISE 新增 owner/token、共享调度或输入仲裁的，归入「阻塞」，不冒充可迁。

### 9.1 已完成迁移（基线）

| 自有设计 | VISE 接口 | 状态 |
|---|---|---|
| 独立 loader / detour / tick / 暂停菜单注入 | Host ABI 1.10 入口、`register_tick`、`register_hook`、`register_pause_entry`、`vise-menu` extension | 已迁，`47/47 hooks placed` |
| 私有 toast / HUD prompt / 选择组 | `notice_show/cancel`、`prompt_show_for/prompt_pressed/prompt_hide`、`prompt_shown`、`group_show/close` | 已迁 |
| 私有手机 App / 联系人 / 图片 | `phone_app_add(_clone)/remove/poll`、`phone_contact_callable_*`、`picture_rgba`、`phone_screen_state/grid_snapshot/open_app`、`phone_select_watch/poll` | 已迁 |
| 私有 prompt register 观察 | `prompt_stack_snapshot` | 已迁 |
| 私有 stock News 文本覆盖 | `text_override` / `text_clear` | 已迁（两处 stock hash） |
| 私有 DirectStorage UI 纹理替换 | CPU 解码 + `picture_rgba` | 已迁，旧 Hook 已删除 |
| 原生 `AnimPostFX` 模糊直接调用 | `invoke_native` + `BLUR_OWNED` 所有权检查 | 已迁 |

### 9.2 本次落地（确定可按 VISE 接口契约收敛的部分）

| 项 | 位置与改动 | 依据 |
|---|---|---|
| `group_show` 暂时失败丢选择请求 | `vise_bridge.rs::pump_choice_with` 改为成功后才清 `pending`，`UNAVAILABLE`/`OUT_OF_MEMORY` 保留重试；新增 `group_show_transient_failure_keeps_pending_request` | VISE `group_show` 返回码语义 |
| `prompt_hide` 暂时失败丢 ID | 新增 `vise_hide_settled`（仅 `OK`/`NOT_FOUND` 视为结束），phone book / targeted / managed 三类 prompt 的隐藏与换标签路径均保留 ID 重试；新增 `vise_hide_settled_only_accepts_ok_or_not_found` | VISE `prompt_hide` 返回码语义，避免共享池泄漏与重复 prompt |
| DualSense vtable 无回滚 / 部分初始化污染 | `dualsense.rs::restore_pad_hooks()` 带精确所有权检查，仅在 slot 仍指向 VISF detour 时写回；`install()` 仅在必需 Hook 全成功后写 slot；`shutdown()`（含 `abort_plugin_init`）执行恢复；新增 `vtable_slot_ownership_checks_exact_detour` | 收敛自有 vtable 设计，防止后续插件被覆盖 |
| 同址死代码 | 删除 `strangers_textures.rs` 中 `#[cfg(any())]` 的 630 行上游 DirectStorage Hook（`FACTORY_IMPORT=0x06793FB8`，与 `vise-textures::kGetFactoryIatRva` 同址）；删除 `src/pause_entries.rs` 无调用者的老式 `install()`（143 行）并修正过期注释 | 彻底消除与 `vise-textures` 的同址隐患 |

### 9.3 不能单方面迁移（依赖 VISE 侧补能力）

| 项 | 为什么不是「确定可迁」 |
|---|---|
| `0x0375D280` 文本 lookup（P0） | VISF 的 `register_labels()` 服务游戏脚本的 `0x0375D280` 全域查找；VISE `text_set`/`text_key`/`text_override` 走 `TextHook` 的 `0x037580D0`（LocalizedText 对象路径），**入口不同**，直接替换会让脚本读不到标签。需 VISE 统一两套文本服务。 |
| `0x04DA5740` 骨骼 pose FK（P0） | `vise.anim_pose.v1` 是 per-bone override 服务，语义不等价于 VISF 的骨骼后处理/物理重建，且底层仍争抢同一入口 Hook。需 VISE 提供共享 pose 调度。 |
| DualSense / `GetRawInputData` IAT（P1） | VISE ABI 1.10 没有托管手柄/触觉接口，也没有共享 raw mouse delta 通道；本次只补了安全回滚，输入仲裁仍需 VISE 侧。 |
| 跨插件 Prompt 排他、共享资源 owner 隔离、stock 手机应用内路由、47 个独占 Hook（P1/P2） | VISE `prompt_show_for`、`text_override`、`picture_rgba`、`phone_app_add`、GPS route 均无 owner/token；无统一手机路由事件；无可观测 clip/timer 诊断事件替代独占 Hook。 |
| `init_language` 直读 `vise-menu-settings.json`（P3） | `vise-menu` extension ABI 只暴露菜单行与控件，没有语言查询接口。 |

### 9.4 本轮验证与部署

362 + 14 + 4 项测试全部通过；release 构建完成并增量部署 `visf-vise.asi`，SHA256 `bf23b76d2975d696c2df1ed15969cab403f5279de9db31f3a1b642b2b9b970cf`。跨插件共存仍需按第 6 节矩阵在客户端实测。
