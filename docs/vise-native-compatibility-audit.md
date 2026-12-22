# VISF / VISE 原生兼容性审计

审计日期：2026-12-21

## 1. 总结

当前分支目标调整为 **VISF 只作为 VISE 插件运行**。不再维持 VODKA/LARP/独立 xinput loader 等非 VISE 加载路径，也不再设计“双栈 fallback”。VISF 已大量使用游戏原生 UI、输入和事件，后续目标是：

1. 通过 `vise_core.dll` 的 `vise_core_get_gameui_api` 获取 `vise_gameui_api_v1`；
2. VISE Host 提供基础能力时通过 `HostApi` 注册 Tick、Hook 和查询能力；
3. VISE Game UI 提供的能力必须走标准桥接，不再保留等价的 VISF 私有实现；
4. VISE Game UI 缺失关键能力时插件拒绝启动、明确报错，不伪装成功；
5. 深层动画、骨骼、服装、任务、摄像机、DualSense 等没有公开 VISE API 的功能继续由 VISF 专用实现负责，但 Hook 仍通过 VISE Host 注册。

## 1.1 不修改用户存档原则

VISF **不得读取、写入或间接修改用户游戏存档**。

- 禁止使用 VISE `save_data_get/save_data_set` 存放 VISF 数据；
- 禁止借助 VISE/原生 API 修改 story save、autosave、mission flags 或存档内任何字段；
- 禁止让插件功能、联系人、设置或状态依赖某份存档被修改；
- 插件自有状态只能使用独立目录、配置文件或进程内状态，且不得接管/替换用户存档文件；
- Strangers 保持独立 `people.txt` 与照片文件，不写入 VISE/game save；
- 如未来功能必须持久化，先以“不触碰游戏存档”为前提重新设计；不得为方便实现破坏该原则。

## 1.2 VISE 资源生命周期原则

任何由 VISF native plugin 通过 VISE Game UI 注册的 Prompt、Group、Page、Phone App 或 Contact 都必须满足：

1. 仅在 VISE script thread 注册、轮询、移除；
2. VISF 按进程驻留插件设计，不承诺热重载/热卸载；Game UI 资源随游戏进程退出由 VISE 收回；
3. 禁止在 worker-thread `vise_plugin_shutdown` 中假定 Game UI remove 能成功，进程退出时不依赖该 cleanup；
4. 功能 gate 变化时，下一次 script tick 必须重试 cleanup，transient `UNAVAILABLE` 不得丢失 handle；
5. VISF、Phone Home App、Contacts 与 Strangers 固定启用，不提供运行时全局禁用/再启用设置。

## 1.3 不修改游戏数据文件原则

VISF 的发行与运行不得修改、替换或生成对原游戏数据文件的覆盖包。

- 禁止 patch、copy-on-write、VFS overlay 或 DirectStorage substitution 修改 `ttdb_ui.ttpf`、`ttdb_peds_*.ttpf` 或其他游戏数据；
- UI 图标、人物照片和动态联系人照片必须通过 VISE `picture_rgba` / `picture_bind` 注入；
- Pester patcher、VISF texture installer 和基于 `mods/` 的 TTPF replacement 均不是目标安装方式；
- 读取用户目录下的 VISF 独立配置/照片文件是允许的；读取游戏文件仅可作为只读兼容导入，不得写回或生成运行时覆盖文件；
- Game UI picture capacity 有限，因此人物照片采用“当前 profile / current Strangers card”懒加载和复用 slot，不一次性注册全部照片；
- VISE Game UI 无法覆盖的 Ped/skin 纹理必须另建 VISE core-level texture API；在该 API 未完成前不得把 `Mandy areola patcher` 算作 VISE 兼容迁移。

这不是临时兼容层，而是本分支主动删除独立加载器兼容负担，只保留 VISE 运行模型。

---

## 2. 当前冲突风险分类

### 高风险：多个 mod 容易共享同一入口

| 当前实现 | 风险原因 |
|---|---|
| `CUiPrompt` 对象直接分配、注册和修改 | 共享游戏 Prompt Manager；其他 mod 也可能注册相同 control bucket |
| 直接 Hook `UIEventBus::Dispatch` | 模态事件总线是共享入口 |
| 直接 Hook `UIScriptEventMgr::PushEvent` | 所有手机事件经过同一入口 |
| 直接 Hook UI DataModel 的刷新、路径标准化和属性写入 | 其他手机/菜单 mod 可能同时修改相同树 |
| 原生 Home Grid / 手机联系人索引直接注入 | 共享手机列表、索引和容量 |
| 直接写 `FeedsRoot.ModalDialogFeed` | 共享 Feed/Modal 生命周期 |

### 中风险：已通过 VISE 风格控制但仍直接调用游戏 ABI

| 当前实现 | 说明 |
|---|---|
| Native Blip / Route | 当前已控制创建、更新、删除生命周期，但仍直接调用 `CBlipManager/CGpsManager` |
| Native objective | 当前使用原生 objective data provider，但 VISE Game UI API 尚无对应入口 |
| 原生目标解析 | 当前读取游戏 interaction target；其他 mod 通常不会直接写该系统，但仍应复用统一查询 |

### 相对隔离：不应优先迁移

| 当前实现 | 原因 |
|---|---|
| 骨骼、表情、动画阶段 | VISE Game UI 标准桥接不覆盖这些系统 |
| 任务暂停/恢复、Script Thread Pump | VISE 没有对应的通用任务语义 API |
| 服装 item catalog / 脱衣 / 照片纹理写入 | 依赖 VISF 专用数据布局 |
| DualSense haptics / adaptive triggers | VISE 当前公开 Game UI API 不覆盖设备效果 |
| 场景相机、位置校正、碰撞/冻结 | 属于 VISF 动画场景底层能力 |
| Raw Input mouse capture | VISF 场景相机专用连续输入，现有实现已采取宿主共享检测 |

---

## 3. 推荐迁移优先级

### P0：增加 VISE Game UI 适配层

**状态：已完成，VISE-only。**

实现：

- `mods/intimacy/src/ui/vise_bridge.rs`
- 仅在 `vise_core.dll` 已加载时读取 `vise_core_get_gameui_api`；
- 校验前缀大小、version、available、context 和 notice 函数；
- 只缓存成功获取的 bridge；VISE Core 或 Game UI 尚未发布时后续 Toast 会重试，符合 C ABI 的“返回 0 表示尚未就绪”约定；
- `vise_plugin_init` 初始化前强制调用 bridge；缺失 Game UI bridge 时插件启动失败。
- VISF VISE 插件声明当前 `VISE Host ABI 1.10`；Game UI 表继续使用 append-only `VISE_GAMEUI_API_VERSION=1`，通过 table `size` 和字段非空验证 `prompt_show_for`、`page_*` 等追加 API。

Toast 已接入验证：

- `notice_show` 显示 Toast；
- `notice_cancel` 处理替换 Toast；
- 已删除 VISF 私有 `FeedPostType1` Toast RVA、post/dismiss 函数和 Hook preflight 项；
- VISE notice 调用失败时显式报错并丢弃本次通知，不再尝试旧实现。

新增统一桥接模块，例如：

```text
src/ui/vise_bridge.rs
```

职责：

- 动态读取 `vise_core.dll`；
- 调用 `vise_core_get_gameui_api`；
- 验证 `size`、`version`、`available`；
- 每个功能按 `offsetof` 检查函数是否存在；
- 所有调用返回明确的 `Unsupported/Unavailable/Found` 状态；
- 不在缺失 VISE 时静默失败；
- VISE 关键能力不可用时插件拒绝启动。

### P1：Toast / Tip / Banner

当前：

- `people/undress.rs::request_toast`
- `ui/vise_bridge.rs::show_toast`

目标：

- 使用 `vise_gameui_api_v1::notice_show`
- 使用 `notice_cancel`
- 类型映射到 `TOAST/TIP/BANNER/BIG/CARD`
- 文本和本地化仍由 VISF 负责

收益：

- 旧 Toast Feed RVA 已移除，场景通知不再直接依赖 `FeedsRoot`；
- VISE 统一 Toast/Feed 生命周期、容量和错误处理；
- 不影响深层场景逻辑。

优先级：**已完成**。

### P1：普通原生 Prompt

已迁移首个单控制 Prompt：

- Fappages/Pester phone-book prompt；
- 使用 VISE `prompt_show_for(INPUT_CELLPHONE_SELECT)`；
- `prompt_pressed` 在 VISE script-thread pump 中轮询；
- `prompt_hide` 在脚本线程释放；
- 已删除 VISF private prompt slot 2。

已迁移人物目标入口：

- Flirt 与 Lucia 夜店邀请共用 VISE `prompt_show_for(INPUT_CONTEXT_Y)`；
- `prompt_pressed` / `prompt_hide` 仅在 VISE script-thread pump 调用；
- 插件级 Target Owner 仲裁保留；
- 已删除 VISF Targeted private slot 9；
- 已删除目标 Prompt 的私有 bucket 诊断；
- 仅当 VISE target prompt 存活时，在 control hook 上屏蔽底层 enter/pickup；保留 prompt 自身的
  context action 可读，避免 `prompt_pressed()` 丢失按键边沿。

默认路径已迁移：

- `ui/prompt.rs` 直接创建 `CUiPrompt`
- Companion、Furniture、Car、Escort 默认提示使用 VISE managed prompts

可优先迁移到 VISE：

- `prompt_show_for(text, control_action, &id)`
- `prompt_pressed(id, &edge)`
- `prompt_hide(id)`
- `prompt_shown(id, &shown)`
- `prompt_stack_snapshot(...)`

建议分阶段：

1. 先迁移只有单一 control action 的普通提示；
2. 再迁移 Targeted Person 入口；
3. 只有 VISE API 无法表达时才保留 VISF 内部实现处理：
   - 自定义组合键；
   - 同一物理按钮并行提示；
   - 显式 control slot / sort order；
   - `ignore disabled control`；
   - 需要完整原生内存状态诊断的场景。

私有 Prompt 仅在手柄自定义组合键需要时初始化。

优先级：**已完成（自定义组合键保留专用实现）**。

### P1：三选项/多选项菜单

已迁移：

- `ui/native_ui.rs` 使用 `ModalDialogFeed`
- Hook `UIEventBus::Dispatch` 获取选择

迁移结果：

- 所有非 Mandy mission 的三选菜单改用 VISE `page_show/page_poll/page_close`；
- 仅 Mandy mission choice 保留 `ModalDialogFeed`；
- `UIEventBus::Dispatch` Hook 只处理 `MODAL_KIND_MISSION`。

VISE 标准可选：

- 3 个固定选项：`page_show/page_poll/page_close`
- 最多 4 个底部选项：`group_show/group_poll/group_close`
- 更复杂分页：现有 `TargetedInteraction` 分页逻辑可直接驱动 VISE group

建议：

- 新增人物选项优先使用 VISE `group_show`；
- 所有一般确认框使用 VISE `page_show`；
- `ModalDialogFeed` 仅保留给任务剧情暂停；
- `TargetedInteraction` 后续动作菜单接 VISE Group。

人物锁定后的 Flirt / Flirt Chat 动作选择已迁到 VISE `group_show/group_poll/group_close`：

- Group 只在 VISE script thread 打开、轮询和关闭；
- 四个选项以内直接映射到 1-based stable choice；
- Group 选择或关闭都会清理独占状态，不再经过 `ModalDialogFeed`；
- Story/Mandy 的剧情暂停选择仍保留原生 Modal。

优先级：**已完成（剧情选择例外，Targeted Group 已接入）**。

### P2：手机 Home App 注册和启动

当前：

- `ui/fappages.rs`
- `ui/pester.rs`
- 通过 UIDataModel/phone grid/path redirect 注入应用并处理 Launch 事件

VISE 标准接口：

- `phone_app_add`
- `phone_app_add_clone`
- `phone_app_poll`
- `phone_app_lock`
- `phone_home_apps`
- `phone_open_app`

建议：

1. Home tile 注册和启动事件优先迁到 VISE；
2. `Fappages` / `Pester` 的应用内丰富页面可暂时保留现有 DataModel Hook；
3. VISE tile 与内部 stock screen 之间只传递“已选应用 ID”，不直接重写 Home Grid。

收益：

- Home Grid 是其他 mod 最容易冲突的区域；
- 先迁移 tile 注册即可显著降低同类 mod 冲突。

已迁移：

- Fappages、Pester、Strangers 由 VISE `phone_app_add/remove/poll` 管理；
- 只在 VISE script thread 注册、移除和消费 launch edge；
- tile label 通过统一本地化边界传入 VISE；
- 已删除 `UIItemCreator::OnFullRefresh` Home Grid 追加路径；
- 已删除 Home focus/banner 的 `UIDataModel::PushPropertyToTarget` Hook；
- `News` / `Dating` 应用内页面和 stock screen redirect 保持不变。

优先级：**已完成，应用内 DataModel 页面保留**。

### P2：联系人注册、选择与呼叫

当前：

- `ui/phone.rs`
- 直接向 WhatUp/Contacts DataModel 插入自定义行；
- Hook `UIScriptEventMgr::PushEvent`。

VISE 标准接口：

- `phone_contact_add`
- `phone_contact_remove`
- `phone_contact_poll`
- `phone_contact_callable_choose`
- `phone_message_send`
- `phone_feed_post`
- `phone_call_show/update/end/state`

建议迁移：

- 可迁到 VISE 的联系人新增/更新/删除；
- 联系人选择、Call/Select 事件迁到 VISE contact event poll；
- 普通消息/提醒迁到 VISE phone message/feed；
- 当前复杂自定义聊天界面暂保留现有 DataModel 适配器。

不要一次迁移整个聊天页面。

已迁移：

- Lucia 的 6 位 story contact 通过 VISE `phone_contact_callable_add/remove/poll` 注册与清理；
- contact 名称、预览、头像由同一 VISE contact row 承载；
- VISE Select/Call 事件直接进入现有 WhatUp! chat 状态机；
- 旧 Contacts `UIItemCreator` 注入和 story contact parStructure 已删除；
- 自定义 WhatUp! conversation、chatroom、消息、照片继续保留专用 DataModel Hook。

优先级：**已完成；聊天页面保留现有实现**。

### P2：保存数据

当前：

- Strangers 使用工作目录外部 `people.txt`；
- VISF 其他状态多数为进程内状态或文件配置。

VISE 提供：

- `save_data_get`
- `save_data_set`

结论：**不得使用**。即使 VISE 提供 story save blob，也不允许 VISF 将联系人、设置、进度或其他状态写入游戏存档。Strangers 只使用独立 `people.txt` 与照片文件。

优先级：**明确禁止；维持现有外部数据存储**。

### P2：图片与纹理

VISE 提供：

- `picture_load`
- `picture_rgba`
- `picture_bind`
- `texture_set_request/release`

已迁移 Home App 图标：

- Fappages、Pester、Strangers Home tile 图标由 VISE `picture_rgba` 注册；
- 图标像素来自 VISF 独立 assets，不读取或写入 `ttdb_ui.ttpf` 的 App Icon slot；
- Strangers 不再安装 DirectStorage patch；31 张人物照片和空卡只在 VISF 独立目录/进程内存在。

已迁移人物 UI 图：

- Pester 50 张人物 PNG 通过 VISE `picture_rgba` 懒加载到可复用 profile picture slot，启动时不读取 `ttdb_ui.ttpf`；
- Strangers 本地照片继续保存在 VISF 独立目录，DirectStorage/TTPF substitution 已删除，CPU 解码后通过 VISE `picture_rgba` 注入；
- Pester/Strangers 当前 DataModel 字段直接写 VISE picture key；旧 texture hash 仅作为联系人稳定 ID，不再由游戏纹理库解析；
- 删除 Pester UI patcher、`pester_ui_pack.bin` 和 `vise-texture-installer` 的 UI TTPF 生成路径。

暂不迁移：

- Fappages 使用的 stock 角色头像：仅引用游戏已有 key，不修改数据；
- VISF 动画/角色纹理管线；
- Mandy areola Ped skin：当前 `picture_bind` 只覆盖 UI picture lookup，必须由 VISE core 增加 Ped material/texture alias API，不能伪装成 Game UI 资源完成；在支持前 VISF 不启用该效果，也不发布 patcher/VFS 覆盖包。

优先级：**高；人物 UI 图在进入下一阶段前必须全部脱离 TTPF patcher/VFS。**

发行物验收：

- 发布包不得包含 `Pester-UI-Patcher.exe`、`Generate-VISF-Textures.exe` 或 `mods/g/data/ttdb` 覆盖包；
- UI 运行时不得打开 `ttdb_ui.ttpf` 或注册 DirectStorage factory/file/queue hook；
- Pester 50 人像与三项 App icon 必须只由 VISE picture API 注册；
- Pester/Strangers 复用一个 VISE profile picture slot，不一次占用 64-slot pool；
- Mandy Ped skin 当前按 stock 运行；后续只能通过 VISE core Ped texture alias/override 恢复，而不是 patcher/VFS copy。

Mandy Ped texture API 设计要求：

1. 输入是稳定 material/texture key 与 patch RGBA，不接受完整 TTPF replacement；
2. VISE core 在资源解析处对该 key 做 per-process alias，不修改磁盘；
3. 进程卸载时自动清理并恢复 stock material；
4. 不借用 UI `picture_bind`；Ped material 属于独立 surface；
5. 只有 API 实机验证后，才考虑恢复 Mandy areola。

### P3：Blip 样式和 Map UI

当前：

- `runtime/rva.rs` 直接管理 `CBlipManager`；
- Escort/Bootycall 需要创建、移动、删除和设置 GPS route。

VISE 提供：

- `map_style_add/remove`
- `map_sprite_add/remove/swap`
- map row/filter API

建议：

- 视觉样式、Sprite、Map Filter 迁到 VISE；
- 现有 blip 创建/移动/route 暂保留，直到 VISE API 提供或确认完整生命周期封装；
- 不要只替换样式而丢失实体 blip 的更新语义。

优先级：**中**。

当前迁移阻塞：

1. 下一步先完成完整重启游戏、transition failure 和 transient `UNAVAILABLE` 的运行验证；
2. 确认 News/Dating DataModel 注册只发生在 UI-thread Home refresh；
3. 上述运行验证通过后，继续迁移 Map Style/Sprite；
4. VISF 及其 VISE UI 功能固定启用；Hot reload/热卸载不属于当前支持范围，不作为验收项。

### P3：文本服务

VISE 提供：

- `text_key`
- `text_key_release`

可迁移：

- 新建的 VISF 独占文本；
- 动态生成的 Page/Prompt/Phone 文本。

暂保留：

- 通过固定 hash 替换游戏 stock label；
- 需要精确拦截已有 stock hash 的手机 UI 文本。

优先级：**中低，需区分“新文本”与“stock text replacement”**。

---

## 4. 应保留内部实现的能力

以下功能当前没有足够完整的 VISE 公共语义，优先保留：

1. 角色/骨骼 pose、face、animation pack；
2. 场景任务、冻结、解冻、位置锁；
3. 服装和 genital/skin/body patch；
4. 场景相机与 Raw Input orbit；
5. XInput/DualSense 状态、haptics、adaptive trigger；
6. native outfit item/catalog 直接操作；
7. objective data provider，因为 Game UI API 当前未暴露；
8. mission choice 的脚本暂停/恢复和 conversation deadline；
9. custom stock phone screen 深度 DataModel 改造。

这些区域的首要兼容策略应是：

- 使用可验证的 Hook prologue；
- 保持 detour chaining；
- 尽可能使用 VISE/host 提供的 detour install、资源注册、文本注册；
- 不在 VISE 缺少对应语义 API 时盲目绕过到不完整的替代面。

---

## 5. 推荐实施顺序

1. **VISE Bridge**：作为插件启动强依赖，建立 capability/probe。
2. **Toast**：已完成并删除旧 Feed Toast。
3. **Prompt**：Phone Book、Targeted Person、Companion、Furniture、Car、Escort 已迁移；仅自定义组合键保留专用实现。
4. **Targeted Interaction Group**：已完成；人物锁定入口和 Flirt 动作选择分别由 VISE Prompt/Group 托管。
5. **通用 Page/Modal**：非任务剧情选择已迁 `page_show`；仅 Mandy mission 保留 Modal。
6. **Phone Home Tile**：已完成；Fappages/Pester/Strangers 的 Home 注册、移除和 Launch 由 VISE 管理。
7. **Phone Contact API**：已完成；Lucia story contacts 的注册、移除、Select/Call 轮询由 VISE 管理。
8. **Picture/Text**：UI App icon、Pester 50 人像和 Strangers 当前人物照片已走 VISE；stock text replacement 保留；Save Data 明确禁止。
9. **Map Style**：替换视觉注册，不替换现有 blip 生命周期。
10. **保留深层系统**：动画、任务、服装、相机、触觉继续使用专用兼容 Hook。

---

## 6. 兼容性验收标准

每个迁移点必须满足：

- VISE 未加载时插件拒绝初始化，不进入旧加载器路径；
- VISE API 返回 `NOT_SUPPORTED/UNAVAILABLE/NOT_FOUND` 时有日志和可观察状态；
- 不重复注册或重复 Hook 同一入口；
- UI 生命周期卸载时关闭/释放资源；
- 其它 mod 可以同时显示 prompt、notice、phone app 和 map style；
- Game UI 调用只发生在 VISE 要求的 script/game thread；
- 不通过轮询物理键补偿 VISE 原生事件；
- 不存在与 VISE 等价的 VISF 私有 fallback；能力缺失必须导致功能禁用或插件初始化失败。

---

## 7. 结论

当前最值得接入 VISE 标准桥接的功能，按收益排序为：

1. Notice / Toast；
2. Prompt 与 Prompt Stack 观察；
3. Interaction Group / Page；
4. Phone Home App / Contact / Message / Call；
5. Picture / Text（Save Data 永久排除）；
6. Map Style / Sprite。

当前不应强行迁移的功能为：

1. 动画骨骼与任务；
2. 服装和角色改造；
3. 场景相机、碰撞、冻结；
4. DualSense Haptics；
5. Objective provider；
6. 自定义 stock phone screen 的深层 DataModel 结构。

`vise_bridge.rs` 已作为 VISE-only 启动依赖完成，Toast、Prompt、Page、Targeted Group、Phone Home Tile、Contact、Home icon、Pester 50 人像与 Strangers 当前照片均已接入。Save Data 因不得影响用户存档而永久排除。下一阶段迁移 Map Style/Sprite；Ped material override 单独等待 VISE core API。

---

## 8. 待删除的旧加载与兼容代码

| 旧实现 | 当前用途 | 删除时机 |
|---|---|---|
| `loader/` xinput proxy | VODKA/LARP 独立加载 | VISE-only 安装链完成后删除 |
| `payload/` standalone DLL | 独立 loader/self-bootstrap | `vise-plugin` 接管全部初始化后删除 |
| `payload/src/self_bootstrap.rs` | 原生 mods loader 注入 | 删除 `payload/` 时同步删除 |
| `payload/src/larp_loader.rs` | 非 VISE detour trampoline | Hook 全部由 Host `register_hook` 管理后删除 |
| `bbc_mods::host` 的 standalone detour 路径 | 支持非 VISE 主机 | 只保留 VISE Host adapter，删除本地写入 trampoline |
| README 中 VODKA/LARP/xinput 安装说明 | 旧发行方式 | 下一轮安装/打包迁移时删除 |
| 私有 Feed Toast RVA | Toast 旧实现 | **已删除** |
| Pester UI patcher / TTPF replacement | 50 Pester 人像与 App icon | **已删除，改用 VISE picture** |
| Strangers DirectStorage/TTPF hook | 动态联系人照片 | **已删除，改用本地 BC1 + VISE picture_rgba** |
| `vise-texture-installer` / VFS texture bundle | UI 与 Mandy 修改的完整 TTPF copy | **已删除；不再生成游戏数据覆盖包** |
| Mandy Areola Patcher | Ped chest material | **已删除；当前 stock，等待 VISE Ped material API** |

删除原则：

1. 每轮迁移一个 VISE 能力并验证测试；
2. 旧路径无调用方后立即删除代码、常量和 preflight 项；
3. 先删运行时代码，再删打包脚本和文档；
4. 不保留“万一以后需要”的双栈开关。
