# VISF / VISE 原生兼容性审计

审计日期：2026-12-21

## 1. 总结

当前分支目标调整为 **VISF 只作为 VISE 插件运行**。不再维持 VODKA/LARP/独立 xinput loader 等非 VISE 加载路径，也不再设计“双栈 fallback”。VISF 已大量使用游戏原生 UI、输入和事件，后续目标是：

1. 通过 `vise_core.dll` 的 `vise_core_get_gameui_api` 获取 `vise_gameui_api_v1`；
2. VISE Host 提供基础能力时通过 `HostApi` 注册 Tick、Hook 和查询能力；
3. VISE Game UI 提供的能力必须走标准桥接，不再保留等价的 VISF 私有实现；
4. VISE Game UI 缺失关键能力时插件拒绝启动、明确报错，不伪装成功；
5. 深层动画、骨骼、服装、任务、摄像机、DualSense 等没有公开 VISE API 的功能继续由 VISF 专用实现负责，但 Hook 仍通过 VISE Host 注册。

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

优先级：**已完成（剧情选择例外）**。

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

优先级：**高，但应用内页面仍需分阶段**。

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

优先级：**高；先迁联系人注册与事件消费**。

### P2：保存数据

当前：

- Strangers 使用工作目录外部 `people.txt`；
- VISF 其他状态多数为进程内状态或文件配置。

VISE 提供：

- `save_data_get`
- `save_data_set`

可评估将 Stranger 联系人元数据迁入 story save blob：

- 最大 16 个名称；
- 每个 blob 4096 bytes；
- 需要保持现有 `people.txt` 的导入兼容；
- 大量照片/纹理仍不应进入 save blob。

优先级：**中高；提升存档和其他 mod 的兼容性，但需版本迁移设计**。

### P2：图片与纹理

VISE 提供：

- `picture_load`
- `picture_rgba`
- `picture_bind`
- `texture_set_request/release`

可迁移：

- Pester/Fappages 头像加载；
- 自定义 UI 图标；
- 新增模组独立图片。

暂保留：

- Strangers 固定 slot 的 `ttdb_ui.ttpf` 写入；
- 对现有 stock data model 要求特定 texture ID 的图片；
- VISF 动画/角色纹理管线。

优先级：**中；先用于新资产，旧 slot 需兼容验证**。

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
4. **Targeted Interaction Group**：人物锁定入口已由 VISE Prompt 托管，下一步接 `group_show/poll/close`。
5. **通用 Page/Modal**：非任务剧情选择已迁 `page_show`；仅 Mandy mission 保留 Modal。
6. **Phone Home Tile**：Fappages/Pester/Strangers 只迁 Home 注册和 Launch。
7. **Phone Contact API**：联系人增加/删除和事件轮询。
8. **Picture/Text/Save**：按增量方式迁移。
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
5. Picture / Text / Save Data；
6. Map Style / Sprite。

当前不应强行迁移的功能为：

1. 动画骨骼与任务；
2. 服装和角色改造；
3. 场景相机、碰撞、冻结；
4. DualSense Haptics；
5. Objective provider；
6. 自定义 stock phone screen 的深层 DataModel 结构。

`vise_bridge.rs` 已作为 VISE-only 启动依赖完成，Toast 已验证桥接生命周期。下一阶段从普通 Prompt 的单槽迁移继续。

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

删除原则：

1. 每轮迁移一个 VISE 能力并验证测试；
2. 旧路径无调用方后立即删除代码、常量和 preflight 项；
3. 先删运行时代码，再删打包脚本和文档；
4. 不保留“万一以后需要”的双栈开关。
