# VISF / VISE 原生兼容性与共存审计

审计日期：2026-12-25（历史快照，基线 VISE 0.9.8 / ABI 1.10；下游更新见 §0）

## 0. 2026-12-30 增补：跟进 VISE 1.2.1 / 1.2.2

本地 VISE 已到 **v1.2.2**（`f7af7c8d`），Host ABI 仍为 **1.11**、Game UI v1 为 append-only 表（VISF 现用偏移到 920 / 表长门控 928）。VISF 代码基线同步跟进如下，**下列条目取代本文历史快照中对应的过时结论**：

1. **Host `register_hook` 现已支持同地址多插件链入（1.2.2，core#637）**：`Core::add_hook` 允许不同 owner 在同一 RVA 各占一个 Hook 槽；`EntryHook::install` 用 `installed_detour_prefix` 识别已装的 `E9 rel32`(5B) / `FF25 abs64`(14B) 跳板并跳过前缀比对 `expected` 尾部，`uninstall` 拒绝拆掉后链仍依赖的 stub。据此 `lifecycle::install_hook` 改为**总是先走 Host `detour_rip`**，失败且为 `Coexist` 时才回退私有 `detour_chainable`。这解决了历史结论 3 与 §10.2 中「反向加载顺序下后加载 VISE pose/native hook 安装失败」和「链入由 VISF 私有实现、依赖加载顺序」的问题；Host 管理 trampoline 与卸载所有权也降低了 §10.2 的卸载覆盖风险。仍未实机验证，跳板形态与加载顺序矩阵仍须按第 6 节补测。
2. **picture 池 64→256 + 30 帧延迟退役（1.2.2，#640）**：§4.4 与 §3 的「共享 64 项图片池」历史容量已提升至 256；`picture_rgba` 纹理延迟退役降低头像轮换压力。VISF 无硬编码 64，两 slot 交替策略可保留。
3. **新增原生设置页条件显示（1.2.1，#587/#622）**：`vise_gameui_api_v1` 在偏移 920 追加 `settings_page_row_set_visible_when`（表长门控 928）；`vise_bridge::SettingsPagesApi` 已能力门控接入，`native_settings.rs` 对 3 组明确主从开关应用显隐规则。旧于 1.2.1 的 Host 无此能力，全部行照常显示，行为不变。注意偏移 928/936/944 的 `settings_choice_add` / `settings_row_set` / `settings_row_needs` 属于旧 vise-menu `settings_rows` 表，与 VISF 使用的 `settings_page_*` 行表不同，未接入。
4. **`VISE_PAUSE_ENTRY_FLAG_BUNDLED = 1<<1`（1.2.2，#651）**：VISF 单条目用 `FLAG_NONE`（本就 bundled），仅补 ABI 常量。
5. **Host 侧自动获益**：1.2.1/1.2.2 的 flat frame pacing、phone grid offset 锁 / reminder 隔离 / 读档 Home 状态重置（#581/#590/#600）、外部 D3D11 overlay VRAM（#585/#601）、`clancy_native.dll` 与 Tequila Native E9 链（#645/#650/#662）、W^X trampoline 与杀软误报缓解，均在 VISE 侧，VISF 无需改动。
6. **语音入口共存降级（移植自 `SaigyoujiYusora/VISF-port-vise` `d2e88f1`）**：`RVA_AUD_SPEECH_PLAY`（`aud_speech_line_play_q`，`mandy_sink::hook_speech_line_play`）与 `protagonist-swap.dll` 等插件重叠。现已纳入 `CONFLICT_RVAS` 与 `Feature::SpeechLinePlay`，归入 `HookTier::Coexist`：优先 Host 原生链入，失败时仅降级语音触发并给出修复提示，不再触发整包中止；单测 `speech_line_play_degrades_instead_of_aborting` 覆盖，`protagonist-swap.dll` 共存效果待实机验证。

**2026-12-30 Windows 实测状态**（详见 `docs/port-fixes.md` 末段）：VISE 官方 `VISE-Runner-Bundle-1.2.2-windows-x64.zip` 已安装到 `Larp/bin`（ABI 1.11）；`scripts\check.ps1` 最终 **534 passed / 0 failed / 2 ignored**，`scripts\deploy.ps1` 通过，当前 `visf-vise.asi` SHA256 `94C802CBEF54021B6DC5F4C2C4DF1FAF0DED0D4E42B5A55E4C37F86ABB3612DD`，25 个动画包校验一致。因此 §0.1 与 §0.3 已从「代码适配」推进到「编译/单测/部署通过」；仍待游戏内实机确认的只有 Host 原生链入的两种加载顺序（VISF→VISE / VISE→VISF）与条件显隐效果，跳板形态矩阵仍按第 6 节补测。

## 1. 范围和结论

- 审计对象：当前 VISF 分支 `feature/vise-port`（HEAD `9a5ada1`，含 `bbeb72e`），并沿用此前记录的 VISE 0.9.8 / ABI 1.10 接口基线。RVA 和容量只适用于所审版本。
- 本文是静态源码审计，不代表已经安装、测试了所有第三方插件。**已确认**表示代码中存在相同入口或明确的状态处理缺陷，不等于已经在用户客户端复现；**条件风险**表示需要两个功能同时操作同一资源。
- 当前没有可供确认的完整第三方插件安装清单。下文点名的 `vise-luau`、ViceHook 和 `vise-mnk` 是本地 VISE 源码中可核对的例子，不代表它们的所有功能都不能与 VISF 共存。
- VISF 是 VISE 插件：要求 Host ABI 1.10、Game UI v1 表中所需字段存在；这不意味着升级 Game UI 的版本号，也不意味着已完成全部原生迁移。

**最重要的结论：**

1. VISF 骨骼 Hook 与 VISE pose FK 使用同一入口。当前 VISF 对少数外观/骨骼入口增加了受限的前置链式 detour 和按功能降级；这缓解了已存在纯跳板时的启动冲突，但仍依赖加载顺序、跳板形态及卸载时的所有权。
2. VISF 私有文本 Hook 与 VISE native items 的 `_TEXT_SET` / `_ITEM_SET_NAME` 使用同一入口；与 Game UI `text_override` 是两个不同的文本服务，不应混为一谈。
3. VISE Host `register_hook` 仍不提供同地址 Hook 链。VISF 现在仅对列入共存策略的少数 RVA 使用 VISE 插件侧的自定义前置链式 detour；它不构成通用 Hook 仲裁。**（2026-12-30 更新：VISE 1.2.2 core#637 起 Host 已支持同 RVA 多插件链入，VISF 改为优先走 Host，见 §0.1）**
4. 交互选择已改用 VISE Group/Notice，且 Group 请求重试、Prompt hide 失败保留 ID 和 DualSense slot 回滚已修复；共享容量、名称、跨插件输入排他及链式 Hook 的卸载所有权仍未解决。
5. 本轮复核为静态源码检查；未验证当前游戏客户端的加载顺序、实机兼容或发行部署。本文列出的修复方向和测试矩阵不是已完成的兼容保证。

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
| Prompt | Phone Book、Targeted、Companion、Furniture、Car、Escort 使用 VISE Prompt | 自定义组合键仍使用私有 Prompt；跨插件按键排他仍未提供 |
| Group / Page | Flirt 动作菜单及交互选择对话框使用 VISE Group/Notice；Page 用于非 Mandy 任务菜单 | 旧 Channel 7 Modal / `UIEventBus::Dispatch` 对话框 Hook 已移除；Page 打开失败仍按现有路径提示并返回列表 |
| 手机 Home / Contact | Fappages、Pester、Strangers tile 和 Lucia story contacts 由 VISE 管理 | 应用内 News/Dating/WhatUp 的 DataModel、转场和部分事件仍是 VISF 专用实现 |
| UI 图片 | 三个 App 图标和 Pester/Strangers 当前人物图使用 `picture_rgba` | 人物图交替使用两个 slot，而非一个；共享 64 项图片池（VISE 1.2.2 起提升至 256 + 延迟退役，见 §0.2） |
| 文本 | Fappages 的 `BREAKING_NEWS`、`CAF_GOBACK` 使用 `text_override/clear` | 其余自定义标签仍依赖 VISF 私有文本 Hook；两个 stock hash 全局共享 |
| 地图 / GPS | 游戏 stock `BLIP_STYLE_OBJECTIVE`、`blip_ambient_partner`；VISF 管理 blip 和 GPS | 没有自定义样式可直接替换；现有 GPS route 使用共享 slot 1 |
| 动画 / 服装 / 场景 | 保留专用 Hook、内存布局和场景逻辑 | VISE 现有接口不覆盖全部语义；pose 入口使用受限共存 Hook 策略，语义和加载顺序仍须验证 |
| 存档 | 不使用 VISE save data | 永久排除，见第 2 节 |

Fappages 两处文本覆盖的安装、回滚及清理由 script tick 管理，失败保留状态重试；仍须在游戏内验证中英文、切换角色、进入详情及退出后原版 News 恢复。[桥接实现](../mods/intimacy/src/ui/vise_bridge.rs)、[Fappages 实现](../mods/intimacy/src/ui/phone/fappages.rs)。

## 4. 与其他 VISE 插件的共存问题

### 4.1 已确认的同入口 Hook 冲突

| 入口 / 对方功能 | 条件与可能结果 | 证据和处理方向 |
|---|---|---|
| `0x04DA5740` 骨骼 pose FK；`vise-luau` 的 `vise.anim.pose.*`、使用该 VISE pose 服务的 ViceHook 功能 | 当前将此 RVA 分类为 `Coexist`：若入口是已识别的纯跳转跳板，VISF 可尝试在前方链入；不能链入时只降级相关外观/骨骼功能，不再因此必然中止整包。若 VISF 先占用原始入口，之后尝试安装的 VISE `register_hook` 仍不支持链入，pose 服务可能不可用。即使链入成功，骨骼写入顺序和语义仍须实测 | [共存策略](../mods/intimacy/src/runtime/hook_policy.rs)、[VISF Hook 安装](../mods/intimacy/src/lib.rs)及 [RVA](../mods/intimacy/src/runtime/rva.rs)；VISE pose 实现见 `core/src/core_dll.cpp` 的 `AnimPoseBridge::ensure_installed_locked` 和 `core/include/vise/anim_pose.hpp`。前置链仅识别少数纯跳板格式，不等于共享 pose 调度 |
| `0x0375D280` 文本 lookup；使用 VISE native items `_TEXT_SET` / `_ITEM_SET_NAME` 的插件或脚本 | 两者都要求原始入口并独立安装 Hook。VISF 先占用时，VISE native items 的文本能力可能不提供或安装失败；VISE 先占用时，VISF 私有文本 Hook 无法安装，插件仍启动但部分 VISF 标签可能缺失 | [VISF 文本 Hook](../src/pause_entries.rs)、[插件初始化](../vise-plugin/src/lib.rs)；VISE `core/src/native_items.cpp` 的 `ensure_text_hook` 和 `text_lookup_rva`。应整合文本服务或消除 VISF 对该入口的依赖 |

VISE Game UI 的 `text_override` 使用另一层 lookup（`0x037580D0`），不是上表 native items 的 `_TEXT_SET`；迁移 Fappages 的两个 stock hash **没有**消除 VISF 对 `0x0375D280` 的占用。调用链上的覆盖优先级仍需实机验证。

一般规则：VISE `core/src/offline_core.cpp` 的 Host Hook registry 对同一 RVA 校验目标指令，不提供通用链式管理；core 自行安装的 Hook 也可能造成 prologue 不匹配。VISF 仅对 `hook_policy::CONFLICT_RVAS` 中列出的外观/骨骼入口，在识别到纯跳转跳板时调用 VISE 插件侧的 `detour_chainable`，绕过 Host registry 前置链入；普通代码序言、未支持跳转形式和其他 RVA 不适用。必需 Hook 失败仍拒绝部分初始化；共存 Hook 失败则降级对应功能；私有文本 Hook 仍是非致命例外。不要据此推断 VISE 的后续 Hook 注册会链入，也不可据此保证加载顺序无关。

**链式 Hook 生命周期风险：** 当前 `restore_chained_hooks` 会在 shutdown 时无条件把保存的字节写回入口；若 VISF 链入后另一个插件又改写同一入口，恢复操作可能覆盖后加载的 Hook。链式卸载尚无入口所有权核验。另，`with_writable_code` 未检查 `VirtualProtect` 失败便继续执行写操作；保护切换失败时可能触发访问异常。修复并验证所有权安全的恢复及保护失败处理前，不应把链式 detour 视为可安全热卸载。

### 4.2 Stock 手机页面与全局文本

| 条件风险 | 影响 | 现状 / 后续 |
|---|---|---|
| 其他插件同时改写 News、Dating 或 WhatUp 的 DataModel、页面路径、转场或手机事件 | 页面内容串用、事件被消费、返回或打开错误页面；Home tile 均由 VISE 注册也不能隔离应用内 stock screen | [手机路由](../mods/intimacy/src/ui/phone/mod.rs)、[Fappages](../mods/intimacy/src/ui/phone/fappages.rs)、[Pester](../mods/intimacy/src/ui/phone/pester.rs)。与同类手机插件实测两种打开顺序、切换和退出；长期需要独立页面或统一路由/所有权 |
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
| 其他插件同时设置导航或原生 objective | VISF 在 escort/bootycall 中设置共享 GPS focus 和 route slot 1，清理时可清掉后来由其他插件设置的路线；objective 也可能竞争 | [GPS 封装](../mods/intimacy/src/runtime/rva.rs)、[escort](../mods/intimacy/src/interaction/escort.rs)、[bootycall](../mods/intimacy/src/interaction/companion.rs)。当前没有 owner-aware route API，退出前应先确认所有权或由 VISE 仲裁 |

本地 VISE 发行源码中的具体组合还应注意：

| 插件 | 共存边界 |
|---|---|
| `vise-menu` | VISF 通过其 extension 注册设置；菜单不存在或扩展 ABI 不匹配时设置入口可能不可用，并不自动意味着 VISF gameplay 无法启动。菜单的传送、自由相机、服装等功能若在 VISF 场景中作用于同一对象，存在上表的状态竞争；不是说打开菜单就一定冲突。见 [插件初始化](../vise-plugin/src/lib.rs)及 VISE `plugins/vise-menu/src/trainer.cpp` |
| `vise-vfs` | 其 loose-file/stream 替换可能改变 VISF 依赖的 stock 资源或场景表现，须以实际替换文件为准；VISF 已删除自身的 VFS/TTPF 注入，因此不能仅凭安装 `vise-vfs` 断定 Hook 冲突。见 VISE `plugins/vise-vfs/README.md` |
| `vise-textures` | 其他插件的 `.dgtex` 可以通过 DirectStorage 在运行时替换纹理，可能改变 VISF 使用的 stock 角色或 UI 资源；具体冲突取决于实际 key 和资源。VISF 不再安装自己的 DirectStorage UI 纹理 Hook，不等于其他插件不可能改变画面。见 VISE `plugins/vise-textures/README.md` |

### 4.4 共享容量与错误恢复

此前核对的 VISE 0.9.7 源码容量是**整个运行时共享**而非每插件独占：Host Hook 128、Game UI picture 64（VISE 1.2.2 起 256，见 §0.2）、phone app 32、Prompt 32、Group 16、Page handle 8；不同类型的限制不可相加理解为同一池。本文沿用该历史容量记录，尚未从 VISE 0.9.8 源码复核；部署时需确认上限未变。VISE 自身或其他插件也可能占用。文本服务还有独立容量，不能把 Game UI 的 text key、text override 与 native items 文本池视为同一个池。见 VISE `core/include/vise/offline_core.hpp`、`core/include/vise/game_ui_runtime.hpp`、`core/src/game_ui.cpp`。

- VISF 最多按需持有三个 App icon 和两个交替的 profile picture slot，不是“一个人物图片 slot”；空间不足时图片注册可能失败，App 或头像可能无法显示并重试。
- Page close 现在在 `OK/NOT_FOUND` 前保留句柄并重试；已选按钮也等关闭成功后才交付。`page_show` 失败仍不会自动恢复请求，手机选择页会提示并返回列表。实机行为仍需验证。见 [vise_bridge.rs](../mods/intimacy/src/ui/vise_bridge.rs)。
- 当前 Prompt hide 在 `OK` / `NOT_FOUND` 才清除 ID；暂时失败会保留 ID 重试。`group_show` 暂时失败也保留请求；这些处理已有单元测试，但容量耗尽和游戏内恢复仍须验证。见 [vise_bridge.rs](../mods/intimacy/src/ui/vise_bridge.rs)。
- Phone App / Contact 清理会保留非 `NOT_FOUND` 失败状态重试；Fappages 的 stock 文本清理也单独保留状态。容量耗尽、`UNAVAILABLE` 和并发状态变化仍需通过注入失败测试及实机验证。

## 5. 新迁移计划

按“先消除冲突，再扩展覆盖面”分阶段交付；每阶段分别构建、回归，并记录游戏内验证结果。以下计划中已在当前分支落地的部分以完成状态说明；其余内容不代表已实现或已验证。

### 阶段 1：启动安全与资源清理

- ✅ 已修复必需 Hook 失败前安装 DualSense vtable slot 的问题，并在 shutdown 时仅恢复仍指向 VISF detour 的 slot。
- ✅ 已修复 Prompt hide 失败丢 ID、Group show 暂时失败丢请求；Page close 失败保留 handle。Page show 失败仍提示并返回列表，不自动重试。
- **剩余验收：**注入必需 Hook 安装冲突、`OK`、`NOT_FOUND`、`UNAVAILABLE` 和重复关闭；确认没有遗留 VISF UI 资源，且恢复不破坏其他插件的 slot。当前分支链式 Hook 的 shutdown 所有权风险另见第 10 节。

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
- 旧的独立 loader / payload 构建目标已删除，`scripts/` 与 CI 仅构建 `crates/visf-vise` 的 release 产物，并合并为单一 VISE 插件 crate。当前 `vise::host::detour` 是转交 VISE `register_hook` 的适配器；`detour_chainable` 仅用于第 10 节所述的有限共存策略，不是 standalone 加载路径。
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

## 8. 2026-12-25 运行基线快照（VISE 0.9.8 / ABI 1.10，VISF `5810701`，早于当前分支提交）

### 8.1 环境与已验证基线

- 已安装插件：`Kerosene.asi`（ViceHook 兼容，`pose features off`）、`VIPiss.asi`、`vise-luau.asi`、`vise-menu.asi`、`vise-mnk.asi`（standby）、`vise-textures.asi`（standby，0 个 `.dgtex`）、`vise-vfs.asi`、`visf-vise.asi`。
- `visf.log`：`47/47 hooks placed + pad=true ds_trig=true`；`sharing host raw mouse input via GetRawInputData IAT tap`。`vise.log`：`loaded=7, failed=0`、`Luau anim pose FK bridge bound (ready=yes)`、`game ui: text lookup hook installed`、Kerosene `pose features off`。
- 当前**没有实际 hook 冲突报错**，但下面 P0 两项属于「对方一启用即冲突」的待触发状态；ABI 1.9/1.10 只追加了 pause entry 图标与绘制能力，**未提供**跨插件 prompt 排他、输入仲裁或共享 pose/文本所有权，因此第 4/5 节的迁移计划仍然有效。

### 8.2 已完成、无需再迁移

- VISE Host ABI 1.10 入口、`register_tick` / `register_hook`、`vise-menu` extension 设置注册、`pause_entry`、Game UI bridge 主要 surface（notice/toast、prompt/group/page、phone app、picture、text_key/text_override）。
- `people/strangers/portraits.rs` 旧的 DirectStorage `DStorageGetFactory` IAT + factory vtable Hook（`FACTORY_IMPORT = 0x06793FB8`，与 `vise-textures` 的 `kGetFactoryIatRva` 精确同址）已整体置于 `#[cfg(any())]`，当前不使用；人物图改走 CPU 解码 + `picture_rgba`。
- `HUD_PauseMenu` 模糊由 `BLUR_OWNED` 跟踪，只停止自己启动的效果，不抢 VISE `UI.pause`。

### 8.3 剩余待迁移清单（按优先级）

| 级别 | 待迁移项 | 当前位置与冲突对方 | 迁移方向 |
|---|---|---|---|
| **P0** | 骨骼 pose FK `0x04DA5740`（现为有条件缓解） | `mods/intimacy/src/runtime/hook_policy.rs` 将其列入 `CONFLICT_RVAS`；VISE 0.9.8 基线显示 `AnimPoseBridge` 已就绪。VISF 可对已识别纯跳板前置链入；反向加载仍可能使 VISE 注册失败，链入失败时 VISF 降级相关功能。Kerosene/Modmee 等第三方跳板形态也不保证兼容 | 提供 VISE 共享 pose 调度；在此之前分别验证双方加载顺序、链入结果、pose 语义及 shutdown 恢复 |
| **P0** | 文本 lookup `0x0375D280` | `src/pause_entries.rs` `RVA_TEXT_LOOKUP` + `install_vise_text_lookup` / `hook_text_lookup`，承担 `phone/mod.rs` / `phone/fappages.rs` / `phone/pester.rs` / `native_screen.rs` 的 `register_labels()`；VISE `core/src/native_items.cpp` `text_lookup_rva` / `ensure_text_hook`（`_TEXT_SET` / `_ITEM_SET_NAME`）。Game UI `text_override` 用不同入口 `0x037580D0`；Fappages 两处 stock hash 迁移**未消除**此问题。该 Hook 是可选安装，冲突会缺失相关标签但不因此中止初始化 | 将全部 VISF 标签迁至真正等价的共享服务；当前 VISE text API 入口不同，需先补齐统一服务及 owner/token 隔离 |
| **P1** | DualSense vtable slot 直接改写与其他输入插件竞争 | `mods/intimacy/src/input/dualsense.rs` 写 `ioPad::Update` / `ApplyEffects`；当前仅在必需 Hook 全成功后安装，`restore_pad_hooks()` 只在 slot 仍指向 VISF detour 时恢复。回滚缺口已修，但仍无 VISE 托管手柄/触觉接口，其他插件写同 slot 时仍有竞争 | 长期迁至 VISE 托管手柄/触觉接口；继续验证插件先后加载及恢复所有权 |
| **P1** | 宿主 `user32!GetRawInputData` IAT tap | `mods/intimacy/src/input/mouse.rs:345` `patch_host_iat_get_raw_input_data`（当前 `host_iat_slots=1`）；`vise-mnk` 的 `WM_INPUT` / `RegisterRawInputDevices`（`plugins/vise-mnk/src/plugin_entry.cpp:55,398`）当前 standby，启用后可能互相丢失鼠标输入 | VISE 提供共享 raw mouse delta 仲裁或统一输入通道，替代 IAT tap 与临时 `RegisterRawInputDevices` |
| **P1** | Prompt/Group/Page 的跨插件排他和资源容量 | 本分支 `prompt_hide` 非 `OK/NOT_FOUND` 时保留 ID 重试；`group_show` 暂时失败保留请求重试。VISE `INPUT_CONTEXT_A/X/Y/B` 仍无跨插件排他，VISF 互斥只覆盖自身 prompt 与 choice | VISE 增加 prompt owner/claim 与释放通知；验证资源池满、暂时不可用和不同插件同时使用相同输入 |
| **P2** | Stock 手机应用内路由与事件 | `ui/phone/mod.rs`、`ui/phone/fappages.rs`、`ui/phone/pester.rs` 的 5 个 Hook（`UIItemCreator::OnFullRefresh/OnCollectionChanged`、`UIObjTemplate::OnFullRefresh`、`UIDataModelPath::Canonicalize`、`UIScriptEventMgr::PushEvent`）与 VISE core phone hooks / `phone_comms` / `social-feed` 竞争；Home tile 已迁移但应用内 News/Dating/WhatUp 页面仍私有 | 迁至 VISE `phone_comms` / `social-feed` / 统一路由与所有权 |
| **P2** | 全局共享资源无 owner 隔离 | `text_override` 覆盖 `BREAKING_NEWS 0xFFAF9F30`、`CAF_GOBACK 0xE82BA0B6`；`picture_rgba`、`phone_app_add`、GPS route slot 1 同样按全局 hash/slot 覆盖与清理 | VISE 增加 owner/token 与覆盖栈；VISF 退出前核验所有权 |
| **P2** | 共享 128 Hook 槽位与独占 inline Hook 面 | 运行基线记录约 47 个 Hook，但当前共存候选 RVA 可绕过 VISE registry 进行前置链入；其余正常路径仍受 Host Hook registry 的 128 槽共享容量和不支持 chaining 约束。实际槽位占用随加载顺序及成功链入数变化，不能再概括为固定 47/128 | 将可观测类 Hook 改用 VISE 事件/只读诊断 API，缩减独占面；记录实际注册/链入/降级数量 |
| **P3** | 弱耦合清理 | `vise-plugin/src/lib.rs` `init_language` 直读 `vise-menu-settings.json`；`sync_choice_blur` 自行管理 `HUD_PauseMenu` stack。此前列出的 DirectStorage 死代码和旧 pause-entry 安装路径已由先前提交删除 | 语言改走 VISE ABI/事件；模糊改走 VISE UI kit 服务 |

### 8.4 结论

此前运行基线可正常单插件运行，但**尚不能宣称与任意 VISE 插件共存**：当前分支缓解了部分外观/骨骼同址 Hook 的单向冲突，并修复 Prompt 重试和 DualSense 回滚；pose 仍有加载顺序、跳板识别、语义和卸载风险，`0x0375D280` 文本入口仍不兼容。第 5 节阶段 2（文本）及阶段 3（pose）仍需 VISE 侧共享能力；跨插件输入排他、资源所有权和手机路由也未解决。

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
| 同址死代码 | 删除 `people/strangers/portraits.rs` 中 `#[cfg(any())]` 的 630 行上游 DirectStorage Hook（`FACTORY_IMPORT=0x06793FB8`，与 `vise-textures::kGetFactoryIatRva` 同址）；删除 `src/pause_entries.rs` 无调用者的老式 `install()`（143 行）并修正过期注释 | 彻底消除与 `vise-textures` 的同址隐患 |

### 9.3 不能单方面迁移（依赖 VISE 侧补能力）

| 项 | 为什么不是「确定可迁」 |
|---|---|
| `0x0375D280` 文本 lookup（P0） | VISF 的 `register_labels()` 服务游戏脚本的 `0x0375D280` 全域查找；VISE `text_set`/`text_key`/`text_override` 走 `TextHook` 的 `0x037580D0`（LocalizedText 对象路径），**入口不同**，直接替换会让脚本读不到标签。需 VISE 统一两套文本服务。 |
| `0x04DA5740` 骨骼 pose FK（P0，有条件缓解） | `vise.anim_pose.v1` 是 per-bone override 服务，语义不等价于 VISF 的骨骼后处理/物理重建。VISF 当前能对特定纯跳板前置链入，但不提供共享调度、任意加载顺序兼容或安全卸载；要保证双方 pose 功能仍需 VISE 共享 pose 调度。 |
| DualSense / `GetRawInputData` IAT（P1） | VISE ABI 1.10 没有托管手柄/触觉接口，也没有共享 raw mouse delta 通道；本次只补了安全回滚，输入仲裁仍需 VISE 侧。 |
| 跨插件 Prompt 排他、共享资源 owner 隔离、stock 手机应用内路由、47 个独占 Hook（P1/P2） | VISE `prompt_show_for`、`text_override`、`picture_rgba`、`phone_app_add`、GPS route 均无 owner/token；无统一手机路由事件；无可观测 clip/timer 诊断事件替代独占 Hook。 |
| `init_language` 直读 `vise-menu-settings.json`（P3） | `vise-menu` extension ABI 只暴露菜单行与控件，没有语言查询接口。 |

### 9.4 本轮验证与部署

此前 `5810701` 基线记录的 362 + 14 + 4 项测试全部通过；release 构建完成并增量部署 `visf-vise.asi`，SHA256 `bf23b76d2975d696c2df1ed15969cab403f5279de9db31f3a1b642b2b9b970cf`。该结果不覆盖本分支后续提交；跨插件共存仍需按第 6 节矩阵在客户端实测。

## 10. 当前分支提交复核（`bbeb72e`、`9a5ada1`）

### 10.1 已落地且改善共存的变更

- standalone `loader/` 与 `payload/` 已删除，发行链改为 VISE 插件；这是部署路径变化，不代表所有运行时 Hook 已由 VISE API 管理。
- 旧 Channel 7 `modal_dialogue_template` / `UIEventBus::Dispatch` 私有对话框路径已移除。交互选择改用 VISE `group_show/group_close` 和 Notice，回答由 VISF 的逐帧输入 latch 捕获；VISF 会隐藏自己的同键 Prompt 并锁定大部分游戏控制。它不再占用旧 Modal Hook，但仍没有跨插件 prompt/input claim，其他插件监听相同物理键或 context 时仍须实测。
- `group_show` 暂时失败会保留待处理请求重试；Prompt hide 只有 `OK` / `NOT_FOUND` 才清除 ID；DualSense vtable Hook 仅在必需 Hook 全成功后安装，并在 shutdown 时进行精确 detour 所有权检查后恢复。
- `hook_policy` 将 outfit、skeleton、face、groom/cloth 等少数 Hook 分为 Required 与 Coexist。Coexist 入口先尝试正常 detour；已有受支持的纯跳转跳板时由 VISE 插件侧 `detour_chainable` 前置链接；失败则只降级相关功能。该路径对所有其他 Hook、特别是文本 lookup `0x0375D280`，不生效。

### 10.2 代码审查发现与尚未验证项

| 优先级 | 发现 | 影响 / 验证要求 |
|---|---|---|
| 高（已修复，见 §10.3） | `restore_chained_hooks()` 无条件把保存的入口字节写回，没有确认入口仍由本插件拥有 | 若其他插件在 VISF 链入后再次改写该 RVA，VISF shutdown 可能覆盖对方 Hook。现已核验入口仍指向本插件 detour 才写回；写回成功才释放 trampoline，否则保留以免悬空。仍需实机测试加载 VISF 后再加载另一 Hook，再 shutdown VISF |
| 高（已修复，见 §10.3） | `with_writable_code()` 忽略 `VirtualProtect` 失败，仍执行 patch/restore 写操作 | 保护切换失败时写只读/执行页可能触发访问异常；现已显式返回 `Unprotect` / `Restore` 失败，前者跳过写入，后者尽力回滚。需覆盖安装与恢复失败路径的实机验证 |
| 中（日志已落地） | 链式跳板只识别 `E9 rel32`、`FF 25 [RIP+0]` 和 `movabs/jmp rax`，且要求目标为可执行页 | 其他 detour 形式会使对应共存功能降级；现已记录 `front-chained` / `coexist-degraded` 日志（RVA、加载顺序、跳板形式与字节、外部目标、失败原因），尚未扩展跳板识别范围 |
| 中 | VISE `register_hook` 本身仍不支持链入；VISF 先安装原始入口时，后加载 VISE pose/native hooks 仍可能安装失败 | 按 VISF→VISE 和 VISE→VISF 两种顺序验证 pose 与文本。当前前置链不能消除反向加载失败 |
| 中 | 选择 Group 通过全局 `INPUT_CONTEXT_A/X/Y/B` 显示，回答另由 VISF 自己采样 | 测试其他插件同时显示相同 context、键鼠与手柄组合，以及从 choice 退出时的重复触发；本分支不提供跨插件排他 |

当前仅能确认上述实现路径和静态风险；本分支的新增单元测试、构建及游戏内加载矩阵结果未包含在此前 `5810701` 基线记录中，需分别重新验证。至少补测第 6 节的两种加载顺序、链入/降级、后加载插件改写后的 shutdown、暂时不可用资源及完整进程重启。

### 10.3 审阅意见修补（非阻塞部分）

在 `vise-plugin/src/lib.rs` 落地不依赖 VISE 侧 API 的两项高优先级修复与诊断日志：

- `with_writable_code()` 返回 `Result<T, ProtectFailure>`：`VirtualProtect` 获取写权限失败时直接返回 `Unprotect` 且不执行闭包；恢复原保护失败时返回 `Restore`，安装路径尽力回滚已写入的保存字节、释放 trampoline 并降级对应共存 Hook；恢复路径保留 trampoline 并告警。
- `ChainedHook` 记录本插件 detour 地址；`restore_chained_hooks()` 先读入口 5 字节，仅当仍是指向本插件 detour 的 `E9 rel32` 才写回保存字节并在成功后释放 trampoline；若入口已被其他插件接管，跳过写回且保留 trampoline，避免覆盖对方 Hook 或留下悬空指针。
- 新增 `front-chained` / `coexist-degraded` 日志（RVA、`load_order=foreign-first`、跳板形式与字节、外部跳转目标、trampoline 与失败原因），入口在 patch 前做快照以避免日志失真与切片别名问题。
- 新增 3 个单测：`with_writable_code_never_writes_when_protect_fails`、`owns_chained_entry_only_accepts_our_jump`、`trampoline_shape_reports_the_foreign_jump_format`。382 + 12 + 10 项单测通过、release 构建完成并增量部署 `visf-vise.asi`，SHA256 `6440F08E4AADB7BE3D58F7CD87FF2358B73CB17D88A4EC7DACB48C7111347BEC`。

阻塞项（VISE `register_hook` 反向链入、跨插件 Prompt/输入排他、共享资源 owner 隔离、stock 应用内路由）未变动，仍按第 5 节与第 8.3 节等待 VISE 侧能力或实机验证矩阵。
