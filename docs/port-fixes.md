# 移植分支修复与实机验证记录

本文档统一记录 VISF 移植期间发现的问题、代码修复状态和实机验证结果。

## 状态说明

- `[ ]` 待实机验证，或本轮补丁尚未在实机覆盖
- `[x]` 既有实现已实机验证通过；不代表后续补丁自动复测通过
- `[?]` 结果不稳定，或仍需复现
- **代码已修复**表示已完成本轮实现与静态检查，不代表已经实机通过
- **待技术确认**表示实现路线、ABI 或原生 UI 生命周期仍未完全确认

更新方式：实机完成后反馈题目编号及结果，例如“1、5 通过，3 不稳定”。对应子项会更新为 `[x]` 或 `[?]`。

## Pester 约会人物不可见

- [ ] 待实机验证：外观未驻留时，通过 VISE 脚本 tick 请求并等待模型外观加载，保留请求至客人退出；不再在 1.5 秒后创建空外观人物。加载失败或超时会取消邀请并提示，不调用可能造成帧回调死锁的底层加载函数。
- 实测请关注 `intimacy[outfit]` 请求/加载日志和 `intimacy/bootycall` 生成日志，并确认 Mateo 在跟随和场景中均可见。

## 总体验证结论

当前文档共 9 个验证主题：

1. 杰森锁定目标搭讪与跟随
2. 露西娅街头热舞入口
3. 街头热舞顾客下车与协商
4. 取消交易后退出状态
5. 取消交易后战斗结束
6. 场景镜头鼠标控制
7. 公寓钢管交互键冲突
8. 手机约会照片
9. 手机 Ctrl / 原生返回

| 类别 | 当前结论 |
| --- | --- |
| 已实机通过 | 搭讪锁定与 direct-nav 跟随、键鼠街头热舞入口、顾客下车/协商/取消后退出、战斗结束、公寓钢管 `X/G`、Pester 照片 TXD/TXN、Ctrl/原生返回 |
| 本轮新增待测 | 跟随进入安全屋/长期稳定性、照片 modal 复测 |
| 既有未解决/待诊断 | 场景鼠标镜头输入、`vise-menu.asi` 独立崩溃 |

> `[x]` 表示 2026-12-18 当前版本已有实机结论；`[ ]` 和 `[?]` 表示尚未通过或仍不稳定。
> 2026-12-18 10:05–10:07 的实机日志已验证两次街头搭讪 direct-nav 跟随、车辆恢复和墙面场景；夜店与安全屋仍待测。

## 实机验证清单

### 1. 杰森锁定目标搭讪与跟随

**状态：旧版 `CPedGroup` follower-intelligence 曾在接受后 42ms 崩溃。当前街头 live NPC 改为 direct-nav 后，两次实机均完成跟随、上车/下车和场景启动，未再复现该崩溃；夜店与安全屋仍待测。预约生成 NPC 保持原生群组逻辑。**

冷启动补充：09:47 Jason 已就绪后原生 interaction target 连续约 9 分钟为空，原生人物选项与搭讪提示均消失；切换 Lucia 后再切回 Jason 才恢复。当前增加仅在“按住锁定键 + 原生 target 连续缺失 5 秒 + 人物位于前方 3.2m 锥内”时启用的冷启动回退；原生 target 一旦出现即优先使用并关闭回退。

2026-12-18 新反馈：Jason 和 Lucia 均有概率出现右键锁人及原版人物选项一起失效，旧回退不能恢复原版功能。已消除鼠标监听器启动时长期抢占进程 Raw Input 注册的风险；是否为此次故障的根因仍待实机确认。无法共享宿主 Raw Input 时，监听器只在场景相机采集期间临时注册，结束后仅在仍持有注册时恢复原状态；此模式下场景外鼠标滚轮自定义绑定不可用。

- [x] 多次冷启动分别使用两个主角，按住右键锁定不同人物，确认原版互动选项及相应新增提示正常。
- [x] 场景相机开始、结束后再次检查右键锁定；切换主角前后及手柄 LT 也需复测。

- [x] 只锁定人物时显示搭讪提示；没有锁定目标时不显示。
- [x] 切换锁定、解除锁定、目标离开、目标失效或距离过远时，提示及时消失。
- [x] 独立搭讪提示与游戏原有的人物交互选项共存时不冲突。
- [x] 选择搭讪后针对当前锁定人物，不会搭讪到附近其他 NPC。
- [x] 搭讪接受后，街头目标持续跟随杰森，不恢复原路径。
- [?] 夜店目标接受后也持续跟随，不恢复原路径。
- [x] 跟随期间进入车辆、下车后能够恢复跟随。
- [x] 进入安全屋后能够恢复跟随。
- [x] 拒绝、走开和距离中止后，目标恢复原行为且提示清除。

实现位置：`mods/intimacy/src/interaction/flirt.rs`、`interaction/targeted_interaction.rs`、`interaction/bootycall.rs`、`ui/prompt.rs`、`runtime/rva.rs`。

输入路径已分批迁到游戏原生系统：人物锁定读取 `CControlInputMap::INPUT_AIM`，Flirt/夜店邀请/街头热舞入口使用原生 `CUiPrompt`，手机页面使用 `UIScriptEvent` 和 VISE 选择页；仅 VISF 专属的场景控制及用户自定义无原生语义组合键继续使用可配置输入层。

手机提示更新不再持有 VISF 提示状态锁调用 VISE，避免 VISE 原生调用重入解锁钩子时死锁。此前 Fappages 广告详情与 Pester 配对提示由 VISE 脚本 tick 请求和轮询；该独立提示方案在下述实测后已改为选择页。

2026-12-22 实机日志：Fappages 详情提示注册成功，但用户报告画面只有返回按钮，日志未见确认事件或提示按下；注册成功不等于提示可见。新增 `intimacy[phone-prompt-diag]`，通过 VISE 查询提示句柄有效性和最近的原生提示栈；句柄有效不代表可见，栈内 hash 也不能直接对应此文字提示。未加入键盘监听或设备后备，确认按钮问题尚待定位及实机验证。现有手机事件链仍使用 VISF 旧 Hook，本次未新增 Hook。

同次日志中红心杰克选用 `0x57a6e00000000001` 的舞者位置回退，离场后检测到的物理候选 `0x57a6e00000000002` 中心与之相距约 0.20 米；这不能单独证明哪一个是视觉钢管轴。私人舞蹈一次 `Front Tease Flourish` 的男性 clip 在提交后一秒未被检测到，其他采样多为双方播放；尚不能认定具体原因或所有顾客都已修复。

针对这次记录，钢管物理探测围绕舞台候选点增加密集射线，减少原 10° 扫描漏掉细杆的机会；物理探测失败时仍会使用原回退。私人舞蹈在明确检测到一方未播放时先停止双方并重试一次，重试仍失败则停止双方并提示；无法读取播放状态时仅告警，不将未知当成失败。两项仍需实机验证。

最新实测：用户反馈钢管偏差已修复，红心杰克其中一次演出使用物理探测杆轴 `0x57a6e00000000002`；另一根杆的一次演出仍使用舞者位置回退，不能据此认定所有杆均已物理定位。一次私人舞蹈的三个片段在提交后一秒均检测到双方播放；本次未触发重试，其他顾客及场景仍需验证。Fappages 详情页多次提示句柄有效，但未记录到提示按下；`prompt_stack_snapshot` 返回 `3`（`VISE_ERR_NOT_SUPPORTED`），没有可用提示栈数据，空数组不代表空栈。确认按钮问题仍未解决，不能仅凭日志判定 VISE 或 VISF 的根因。

此前独立提示方案每约 5 秒记录提示轮询及手机状态；首页 focus 状态不代表详情页确认按钮的显示状态。新版选择页改为记录排队、打开、选择和失败事件。

新版改为在 Fappages 详情和 Pester 配对后打开 VISE 原生选择页，以页面按钮确认或返回，不再依赖手机页外的独立 Prompt。页面关闭失败时保留句柄重试，打开失败时返回列表并提示重试；现有手机 Hook 未增加。此路径须在 VISE 0.9.8 实机验证，包括确认、返回、收起手机和连续打开。

当前试验版改为从 Fappages 列表或 Pester 喜欢操作进入手机内的原生 WhatUp! 会话，在回复选择之前显示资料正文和图片；实际预约仍需选择会话回复。Fappages VIP 会说明正文中的标准费率，并在回复中显示当前 VIP 费率。Pester 图片尚未加载时保留当前卡片并提示重试。未新增游戏 Hook；跳转、图片显示、确认与返回均需实机验证。

从 Fappages / Pester 的会话返回时，若本次尚未发送接受消息，先退出 WhatUp! 到手机首页，再采用延迟原生跳转打开对应来源应用，不再等待 VISE 的首页焦点；Pester 卡片图片未就绪时继续重试。若已发送接受消息，则退出到手机首页，不再重新打开来源应用；等待回复期间或之后请求照片不改变这一判断。两个应用的新跳转画面及可靠性尚需实机验证。

Lucia 在 Fappages 中选择自己的广告进入费率管理，手机首页不增加独立图标，也不切换到 Pester。新闻列表替换为广告预览、标准、VIP 和暂停四项；预览显示当前广告正文，返回费率列表；选择费率后返回广告列表，直接返回或收起手机不改变费率。费率选项使用 VISE 加载的专用图标。先前三选项列表已实机显示；四项、预览转场、图标、文字长度和返回流程**尚需实机验证**，记录 `intimacy[listing-rates]` 日志；未新增游戏 Hook。

选择 Lucia 自己的广告时，临时启用 180 秒 `intimacy[listing-settings-diag]` 日志，通过 VISE 读取手机首页状态及焦点图标的 ID、标签和资源 key，不读取消息内容。

仍待技术确认：当前使用原生人物互动目标并显示独立提示；若要求把“搭讪”直接追加到原生人物交互组内部，仍需本地 native trace 确认原生菜单组 ABI、追加方式和生命周期。

### 2. 露西娅街头热舞入口

**状态：键鼠入口及既有舞蹈操作已有实机通过；手柄入口仍待验证，本轮未改动入口逻辑。**

- 锁定期间暂时隐藏的 VISE 操作提示保留原始请求，松开锁定后会重新同步；开始热舞后切换、脱衣和停止提示需再次实机验证。
- 本次改动待实机验证：保留 `RMB + F` / `LT + Y` 开始，热舞和客户流程进行时持有锁定键不触发后续操作；松开后使用原有提示操作，停止热舞使用 `Stop Twerking`。
- 所有同伴的后续互动也采用同样保护，锁定期间暂时隐藏对应提示并忽略操作（包括自定义同伴组合键）；原生选择对话框和场景内操作不受该保护影响。
- [x] 键鼠按住 `RMB + F` 可在没有 NPC 锁定目标时开始街头热舞。
- [x] 室外才显示“开始街头热舞”并接受入口键；室内提示隐藏且 `RMB + F` / `LT + Y` 不触发。
- [x] 手柄按住 `LT + Y` 可在没有 NPC 锁定目标时开始街头热舞。
- [x] 按住目标锁定键时显示“开始街头热舞”提示。
- [x] 松开目标锁定键后不会重复触发。
- [x] 游戏原有瞄准、人物互动和车辆交互不受影响。
- [x] 热舞中的下一动作、脱衣、停止操作保持正常。

### 场景入口互斥

- 任何 VISF 场景启动后，同伴直接互动、家具/床、车辆/墙面入口提示都必须隐藏；场景期间不可重新打开第二个场景。
- 与 Jason/Lucia 直接互动也加入同伴场景生命周期：场景退出前不会重新扫描或显示“共度时光/使用床”等入口。
- `CUiPrompt` 管理层同时执行场景硬闸：场景活动时所有 VISF 提示的显示请求都强制转为隐藏，按键轮询强制返回未触发，避免任何脚本泵的延迟请求重新点亮入口。
- 原生人物右键锁定保护：仅当游戏实际已有活跃原生上下文提示时，隐藏与 F/Y 同键位的 VISF 独占提示并禁用触发轮询；仅存在原生 interaction target 但没有占用 F 的情况下，街头热舞、搭讪和同伴互动继续与原生锁定共存。
- 搭讪显示不主动被原生上下文状态隐藏，由游戏提示仲裁决定当前可显示项；原生 F 真正占用时仍仅阻止搭讪输入，避免破坏原生互动。
- VISE 初始化兼容：text lookup 已被其他插件占用时仅记录警告并继续启动已注册的 gameplay hooks，不再因可选文本 Hook 冲突撤销全部右键、搭讪、热舞和场景功能。

### 3. 街头热舞顾客下车与协商

**状态：当前版本日志确认离车任务 `0x35` 为 `1` 时仅执行一次，完成后进入走近、协商、上车和场景；未再出现连续上下车。**

- [x] 锁定的有效顾客会完整下车。
- [x] 顾客下车后走到露西亚面前，不会立刻返回车内。
- [x] 顾客在靠边后完成下车；离车任务 active 时不会重复提交。
- [x] 顾客到达露西亚身边后可保持步行并进入协商。
- [x] 客人回车一次后只执行单次离车流程，不出现连续上下车动画。
- [x] 顾客到达后可正常进入交易协商。
- [x] 顾客因超距、超时、车辆失效或被替换而离开时，回收行为仍正常。

判定口径：已锁定且有效的顾客必须完成下车和协商；无效、超时或被替换的顾客短暂下车后离开属于设计内回收。

### 4. 取消交易后退出状态

**状态：实机已确认顾客能回车；本轮“回车后退出状态”复测通过。**

- [x] 露西亚取消交易后，顾客返回自己的车。
- [x] 顾客回到车内约 1 秒后，交易目标、提示和取消选项全部消失。
- [x] 顾客落座后不会因为入车任务状态 pending 而卡住。
- [x] 可以再次开始热舞并招揽下一位顾客。

### 5. 取消交易后顾客战斗结束

**状态：实机已确认可进入愤怒战斗；本轮“死亡/超时后退出状态”复测通过。**

- [x] 顾客愤怒时正常开始攻击。
- [x] 顾客死亡后立即退出交易状态。
- [x] 顾客失效或距离超过阈值后退出交易状态。
- [x] 战斗超时后退出交易状态。
- [x] 战斗结束后不再显示交易目标、提示或“取消交易”。

### 6. 场景镜头鼠标控制

**状态：已有诊断日志，待实机定位。**

- [ ] 场景自由环绕镜头下，移动鼠标可改变镜头。
- [ ] 滚轮可缩放镜头。
- [ ] `F6` 切换环绕、`O` 拉近、`U` 拉远仍正常。
- [ ] 结束场景后游戏原生鼠标镜头控制恢复。

诊断方法：进入“场景自由环绕”，持续移动鼠标并滚轮，检查日志中每两秒输出的原始位移、滚轮和有效帧数。

- 若总量与有效帧数为 0：继续检查 Raw Input / VISE 接管链路。
- 若输入非 0 但镜头不动：检查镜头更新链路。
- `cam_zoom_in`、`cam_zoom_out` 可在 `intimacy-keys.ini` 中自定义。

### 7. 公寓钢管交互键冲突

**状态：公寓实机已确认 `X/G` 命中钢管 key `0x3224D25286500794`，入口、下一动作、脱衣和停止均通过；夜店入口仍待复测。**

- [x] 公寓钢管入口显示并响应 `X/G`。
- [x] 不触发公寓原生家具或物品交互。
- [x] 开始钢管舞后，下一动作仍为 `Y/E`。
- [x] 钢管舞中的脱衣仍为 `X/G`。
- [x] 停止钢管舞仍为 `B`。
- [x] 夜店上班和舞台钢管入口保持原有行为，不受影响。

### 8. 手机约会照片

**状态：Imani 实机日志确认 Pester mod 资源绑定正确：`tiled=txd=0xE420B45DECA66029`、`txn=0xCDBA1E30`。消息模板、请求隔离和 modal 返回均通过；modal 资源视觉仍建议复测。**

- [x] 已启用照片的联系人显示“请求照片”回复。
- [x] 不具备正式照片资源的联系人不显示该回复。
- [x] 请求照片后，对方发送一张 `Card_Image_Large` 图片消息。
- [?] Imani 代码绑定到 mod TXD/TXN；视觉内容仍需确认 VFS/runner 实际读取 patched `ttdb_ui.ttpf`。
- [x] 点击图片可打开原生 media modal。
- [x] 点击后或按返回键退出 modal 只返回聊天会话。
- [x] 请求照片不触发约会、召唤、`BOOTYCALL_INVITE_PENDING` 或邀请状态。
- [x] 收到照片后可再次请求照片，也可发起约会。
- [x] 切换聊天或退出后，旧请求不会把照片落到新联系人。
- [x] 露西亚与曼迪各自打开聊天时，只有当前联系人发送照片，不出现双方同时发图。

当前启用照片的联系人：

- Pester 女性 50 人：使用各自 Pester profile 图片。
- Fappages 女性 10 人：使用各自广告 portrait。

当前不显示“请求照片”：

- Mandy
- Lucia
- 6 位 Story Male
- Pester 男性 12 人
- Fappages 男性 10 人

### 9. 手机返回控制

**状态：Ctrl 返回、原生返回回退和手柄 B 均已实机复测通过。**

- [x] WhatUp! 聊天内按 Ctrl 返回会话列表。
- [x] 从联系人进入聊天时，按 Ctrl 返回联系人列表。
- [x] 图片预览内按 Ctrl 只返回聊天。
- [x] 原生返回事件仍可正常返回。
- [x] 手柄 B 返回仍正常。
- [x] Ctrl 按住不重复返回多层界面。

## 本轮修复的实机复测目标

- **1**：夜店搭讪与进入安全屋后的 direct-nav 恢复。
- **3**：多地点重复验证顾客离车和等待期间不回车。
- **4**：顾客回车后是否立即清除交易状态和提示。
- **5**：顾客死亡、失效、超距或超时后是否退出战斗状态。
- **7**：钢管 `X/G` 是否消除公寓交互冲突。
- **8**：照片不会串联系人；消息卡片与 modal 都显示 mod 资源而不是原版卡背；退出 modal 只返回聊天。
- **9**：Ctrl、原生返回和手柄 B。
- **6**：继续诊断场景鼠标镜头，不属于本轮已修复项。

### 2026-12-18 最新实机日志结论

- 搭讪第一次 direct-nav：距离约 1.6–8.3m 连续移动，进入车辆后 `enter_task=1`，落座后恢复；随后可启动墙面场景并干净退出。
- 搭讪第二次同样完成 direct-nav、车辆、下车、墙面场景和送回家；没有再次出现 `CPedGroup` 崩溃。
- 公寓钢管 `X/G` 命中 `0x3224d25286500794`，下一动作、脱衣与停止控制全部触发正确。
- Pester Imani 图片日志确认代码绑定为 `tiled=txd=0xE420B45DECA66029`、`txn=0xCDBA1E30`；这只证明请求的 key 正确，不证明运行器加载了 patched texture payload。
- 本地 `game-data/ttdb_ui.ttpf` 经 patcher `--status` 检查仍为 Stock（52-Slot SHA `2f2f83...`），而最新 `play.log/visf.log` 没有任何 `vise-vfs` / `ttdb_ui` redirect 命中。因此当前实机“错误图片”首先应判定为资源安装/加载链问题，而不是 TXD/TXN hash 错误。
- 场景相机使用 `share-host-IAT`；IAT hook 收到 Raw Input 包，但 `orbit_packets=0`。下一版日志进一步拆分 relative、absolute、button、wheel 包类型。
- 人物名称出现但原生互动按钮有时消失，Jason 和 Lucia 均会遇到；原因尚未确认。Flirt 和 Lucia 的 `Start Street Twerk` 均可能在锁定时显示使用 `INPUT_CONTEXT_Y` 的 `CUiPrompt`，存在提示控制桶竞争的可能，但现有日志不能证明故障发生时的提示状态或因果关系，需实机对照验证。
- 诊断版记录 `intimacy[prompt-diag]` 的 VISF 提示显示、文本变化和隐藏，以及 `intimacy[lock-diag]` 中的 `visf_prompt_slots` 快照（`None` 表示当时互斥锁忙，并非没有提示）。复现时分别记录 Jason/Lucia 的人物、时间、原生按钮和 VISF 提示是否可见，并对照正常与异常情况；日志只反映 VISF 自身状态，不能直接证明原生提示是否显示或受其影响。
- 理发师等原生 F 操作与模组入口可能同时触发，即使模组提示未显示。诊断版在锁定时和按 F/Y 时额外记录街头热舞与搭讪槽位的 `entry_arbitration`（依次为槽位 6、9）：`requested` 仅代表模组请求显示；`rejection` 是游戏提示仲裁的原始拒绝码，`runtime_flags` 是原始运行标志。静态反汇编显示控制桶冲突可写入拒绝码 3，但这些字段与实际 HUD 显示和原生操作是否可用的关系仍需实机对照，不能单独作为原生 F 优先的判据。
- 2026-12-19 对照日志：露西亚正常启动时热舞提示拒绝码为 0；复现冲突时连续为 3，按 F 仍启动了热舞。现仅在入口提示已申请显示、标签正确且拒绝码为 0 时允许街头热舞或搭讪触发；非 0 或状态不可读时不触发。此修复待实机验证，不能证明原生提示在被模组抢占时也一定优先；杰森与手柄尚缺对照日志。
- `play.log.err` 包含 2842 次 `live_*.dll+0x2d1b3d` first-chance exception，栈一致经过 `modmee.asi -> vise_core.dll`，运行期间被处理；另有一次 fatal `vise-menu.asi+0xc664e`（读取 `0x18`），需要 VISE `vise-menu.asi` 对应 PDB/源码版本进一步符号化。
- NVIDIA shader heap 已确认实际为 2048MiB，本次无 `0x887A0005`。

## 已完成的技术调查与实现归档

### 原生搭讪目标

- 搭讪候选来自 `PLAYER::GET_PLAYER_INTERACTION_TARGET_ENTITY` 对应的原生人物互动目标。
- 不再使用“最近人物 + 朝向”兜底逻辑。
- 目标读取 ABI 已由本地 `game_scarlett_master.exe` 反汇编验证。
- 尚未验证原生人物交互组追加 API；当前需求与“直接追加进原生菜单”属于不同层面的验证。

### 原生下车与跟随 ABI 复核

- 已直接反汇编 `game_scarlett_master.exe`：
  - `TASK_LEAVE_VEHICLE` 实现 `0x1444E1EA0 -> 0x1444E1F00`；
  - flags 参数会由 `0x145803C00` 展开到 32 位任务选项，不会被忽略；
  - 普通 `0` 下车重试失败后使用强制位 `0x10`。
- 已复核 `PED::SET_PED_AS_GROUP_MEMBER` `0x144BE21E0`：
  - 先检查成员容量、已存在成员/群组关系和 2D separation；
  - separation 由 `CPedGroup + 0x101C` 控制，当前设置为 `250m`；
  - 若加入失败，VISF 不再只改状态，而是执行导航或车辆进入/离车回退任务。

### 原生照片消息

- 原版 WhatUp! 消息模板支持 `BodyText`、`Card_Default`、`Card_Contact`、`Card_Image`、`Card_Image_Large`、`Card_TextOnly`、`Card_Voice_Note`。
- 照片使用 `phone/app_text_messenger/controls/list_item_message_content_card_image_large`：
  - CI template：`0x3F7C8B46`
  - CS template：`0x47CD726B`
  - 图片区域：`640 x 640`
- 使用的 DataModel 字段：

| 字段 | Hash | 类型 | 用途 |
| --- | --- | --- | --- |
| `_primaryTiledTextureId` | `0x00DF46EB` | `u64` | 非卡片消息的 tiled 图片纹理 |
| `_primaryTxd` | `0xC762890A` | `u64` | UGC 字典 |
| `_primaryTxn` | `0x90481AD2` | `u32` | UGC 纹理 |

- VISF 沿用 `IncomingMessage -> _dynamicContentList`，将指定消息子模板从 `BodyText` 切换为 `Card_Image_Large`。
- `Card_Image_Large` 必须同时提供 `_primaryTxd` 字典键和 `_primaryTxn` 纹理名哈希；只写 `_primaryTiledTextureId` 会显示游戏原版卡片。
- media modal 的 portrait 与 texture dictionary/texture 字段需同步到同一资源。
- 原生 media modal 字段通过路径重定向映射到 `IntimacyMandyRoot._media`。
- `MISC::_GET_TEXT_MESSAGE_DATA` 与 `VISE::_ADD_TEXT_MESSAGE` 不能动态附加图片，因此未采用存档消息重放方式。
- `VISE::phone.message_send` 和 `phone.picture_set` 仍返回 `VISE_ERR_NOT_SUPPORTED`。

### 新增实机诊断日志

以下日志只在状态变化或每 1–5 秒输出，便于区分“没有输入”“任务未启动”和“任务已启动但被游戏覆盖”：

- `intimacy[lock-diag]`
  - 按住右键或 LT 时记录主角、检测到的输入、场景/暂停/床边提示状态及修饰键；
  - Raw Input 采集模式、临时接管状态和累计鼠标按钮包数；此日志不代表原生 interaction target 已成功锁定。
- `intimacy[flirt-diag]`
  - 原生 interaction target 是否存在；
  - 被拒绝候选的距离、Z 差、车内状态、性别、冷却、dismiss 状态；
  - 候选变化、接受动画时长与中止原因。
- `intimacy[follow-diag]`
  - 直接导航、原生群组或回退模式；
  - 玩家/目标距离、移动任务、`0x30` 入车任务、`0x35` 离车任务；
  - 双方车辆、手机/modal、场景和安全屋状态。
- `intimacy[escort-diag]`
  - 顾客阶段、人物/车辆距离、当前车辆；
  - 入车/离车/移动任务状态、阶段耗时、5 分钟 hold deadline、最近任务命令时间。
- `intimacy[camera-diag]`
  - Raw Input 来源（host IAT / listener / VISE takeover）；
  - capture 是否启用、host registration 是否被接管；
  - 原始鼠标包数、有效 orbit 包数、2 秒位移和滚轮累计。
- `intimacy[pole-diag]`
  - `X/G` 按下时附近钢管、车辆、solicit、club prompt 所有权和 companion 状态；
  - 钢管入口是否被接受及具体实体/模型 key。
- `intimacy[photo-diag]`
  - 当前联系人 slot、可用资源数；
  - 实际 tiled texture、`_primaryTxd` 字典 key、`_primaryTxn` 纹理 hash；
  - modal 转场结果。

采集这些类别时可在 `visf.log` 搜索 `-diag]`，无需保留全部逐帧诊断。

### 2026-12-18 日志调查补充

- 08:50:25 搭讪崩溃的直接原因已确认：接受后将街头 live NPC 加入原生 `CPedGroup`，42ms 后 follower-intelligence 更新读取无效指针 `0x64156488`。该类 NPC 已改为 VISF 独立导航/车辆任务。
- 08:42–08:43 顾客一次离车后仍反复执行 `TASK_LEAVE_VEHICLE`；旧版本没有检查脚本任务 `0x35`，当前补丁只在任务结束或不存在时重发。
- 08:43 客人行走阶段被玩家位置变化持续改写目标并在 32s 后超时；当前不再把靠边离车阶段同时纳入“等待/协商防回车”约束。
- 2026-12-22 06:43:17 和 06:43:33，等待中的顾客两次回车，但脚本入车状态 `0x30` 的采样均为 7。反汇编确认 `TASK_ENTER_VEHICLE` 构造的原生任务类型是 `0x9D`，不同于脚本状态编号；`CLEAR_PED_TASKS` 的主任务树包含 6 个槽。等待和协商阶段现同时检查这 6 个槽中的 `0x9D` 并请求中止，成功交易后的正常上车不受此限制。`native_enter` 和 `aborting unwanted vehicle entry` 日志用于实机验证；现有日志不足以证明该原生任务一定是回车原因。
- 同一日志中露西亚先进入驾驶位时，旧逻辑在 12 秒后即使顾客仍在车外也进入驾车阶段。现在要求双方完成上车；露西亚驾驶时顾客尝试坐空闲副驾驶，并在露西亚上车或占据驾驶位时取消冲突的顾客驾驶位入车任务。不会强制把顾客放进已占用的座位；此流程仍需实机验证。
- 08:44–08:47 两段场景相机日志共 40 个采样均为 `dx=0 dy=0 wheel=0 active_frames=0`，说明鼠标/滚轮未进入 VISF 镜头输入链，与镜头更新无关。
- `play.log` 启动时 5 次 `live_34189625.dll` first-chance exception 都来自 `modmee.asi -> vise_core.dll` 初始化探测并被处理；未伴随退出。
- `play.log` 的 shader heap 512MiB、缺少 `controls.ini` / `SDL3.dll` 是宿主配置警告；本次 fatal 堆栈不涉及 GPU 或 `Device Lost`。
- 04:27 的 Lucia 照片记录来自更早的运行版本；该版本仍允许 avatar-only 联系人请求照片，不能代表 07:17 或最新提交的资源门控结果。

### 2026-12-22 俱乐部舞蹈问题

- 私人舞蹈原先只做温和任务清理，并在位置锁未完成时也可能超时播放；顾客的原有场景任务可能因此干扰配对动作。现在顾客定位前在 `tid == 0` 使用原生立即清理，并等待双方位置锁，锁定失败时提示取消重试。该调整尚未实机验证，不能断定它覆盖所有顾客模型。
- 动画提交不等于成功播放。提交一秒后 `intimacy[club-lap-diag]` 分别记录双方是否正在播放指定字典和 clip；采样为假只表示采样时未检测到该 clip。异常时保留同次 `visf.log`，并记录俱乐部、顾客模型、动作和录屏。
- 红心杰克钢管偏差的原因尚未确定：实体、物理探测和舞者位置回退都可能提供候选锚点，不能无依据修改坐标。俱乐部钢管启动日志现在包含选中实体、key、中心及地板高度；复测时记录出现偏差的具体舞台和动作，并保留 `intimacy[pole]`、`intimacy[pole-align]` 日志及显示实体与钢管相对位置的录屏。

### 2026-12-24 俱乐部舞台原有舞女清理（自适应识别）

代码机制审查（`mods/intimacy/src/interaction/strip_club.rs`）：

- 清理只在 `clock-in` 与在班期间每 2.5s 的 `pending_stage_sweep` 触发，统一在 `pump_script_thread_locked`（`tid == 0` + `RVA_NATIVES_LOCK`）里由 `clear_stage_strippers_and_block_locked` 执行：筛出同 interior、44m 内的女性 ped，用 `is_stage_dancer_pos` 判定，`dismiss_ambient_ped_native`（`StopCurrentPlayingSpeech` + `SafeDestroyPed_Core`）删除，20s 去重，单轮上限 8 人；随后把未覆盖的舞女位置按 7.5m 聚类注册紧致 `CScenarioBlockingAreas` AABB（上限 4）阻止重生。`dismiss_ambient_ped_native` 本身不区分俱乐部，问题在**识别**。
- `is_stage_dancer_pos` 三条静态判据：① 命中 `venue.stage_zones` 的已验证盒子；② `is_elevated_stage_z`（`dz = ped_z - club_floor_z ∈ 0.36..1.75`）且该场地有 `stage_zones`；③ `cz_hash != 0` 且 `stage_zones` 为空且 `dz ∈ 0.32..1.75`。
- 三家俱乐部配置差异是根因：`CLUB_VENUES[0]` 红心杰克有 `main_floor_ped_z=Some(3.38)`、2 个已验证 `stage_zones`、3 个 `stage_poles`，所以判据 ①② 稳定命中；`CLUB_VENUES[1]` 快感歌舞 `stage_zones`/`stage_poles`/`main_floor_ped_z` 全空，只能走判据 ③，完全依赖 `CControlledZone` 员工名册哈希，脚本生成的舞女拿不到 `cz_hash` 就一个都删不掉；`CLUB_VENUES[2]` 919 只有 1 个 `stage_zone` 且 `main_floor_ped_z=None`，`club_floor_z` 由 clock-in 时 28m 内、`ppos.z ±1.5m` 的男性顾客中位数估算，若从 2 楼 VIP 或高处入口打卡，估算值被楼上顾客带偏，舞女 `dz` 掉出高度带。

本轮修复（**代码已修复，待实机验证**）：

- 新增纯函数 `classify_stage_dancers`：第一遍保留原 `is_stage_dancer_pos` 静态逻辑（红心杰克行为不变）；第二遍把剩余 `dz ∈ 0.32..1.80` 的高位女性按 7.5m 做 XY 聚类，簇满足「≥2 人 / 距已捕获杆位或已确认舞女位 <1.25m / 单人但 `dz ≥ 0.55`」之一即判为舞女。锚点来自 `CAPTURED_STAGE_POLES`（clock-in 由 `venue.stage_poles` 播种，各轮 sweep 学习增长）与 `venue.stage_poles`。
- `clear_stage_strippers_and_block_locked` 改为「先收集全部候选 → 统一分类 → 排序截断」两阶段；允许舞台作为独立 interior proxy 的 ped 进入候选，但必须有 `cz_hash != 0` 或靠近锚点等硬证据（`ped_int != 0`、距离 ≤30m），避免误删街道/邻近室内 NPC。
- `clock-in` 时对没有 `main_floor_ped_z` 的场地把男性采样放宽到 36m / `dz ∈ -4.00..1.50`，使从 2 楼打卡也能采到主地面顾客，中位数不再被楼上样本毒化。
- 新增汇总日志 `intimacy[club]: stage sweep '场地' floor_z=... anchors=... indoor_female=... elevated=... targets=... foreign_interior=... rejected(dist=..., interior=...)`，并把首次打卡诊断女性上限从 8 提到 16、半径从 34m 提到 44m；下轮实测可直接读出候选数、高度带人数与 interior 拒绝数，定位剩余偏差。
- 新增 3 个单元测试覆盖「快感歌舞无 staff 名册的脚本舞女」「919 `floor_z` 被毒化」「红心杰克三种 `floor_z` 下不退化」。

### 2026-12-24 快感歌舞笼子舞台改为舞台舞蹈（非钢管舞）

用户反馈：快感歌舞的笼子舞台应让露西亚选择「舞台舞蹈」那套动作，而不是钢管舞。原先 `ClubPhase::OnShiftFloor` 的 `Dance on Stage` 分支写死 `venue.id == "nine1nine"` + `NINE1NINE_STAGE_DANCE_POS`；快感歌舞只能走 `near_pole` 的 `Perform on Stage Pole`（`DanceMode::Pole` / `POLE_ROUTINES`）。

本轮修复：

- 新增 `ClubStageDanceSpec` / `club_stage_dance_spec(venue)`：919 仍用已验证静态平台坐标与 yaw；快感歌舞最初用 `fixed_pos: None` + 运行时学习的笼中舞女站位定位，随后按用户要求简化为**静态坐标区域**（见下节）。规格带提示标签（`Dance in Cage Stage`）、开场 toast 标题（`DELIGHTS CAGE STAGE`）与起始风格（`Delights Cage Dancers Set`）。
- 初版纯函数 `learned_cage_stage_spot(ppos, anchors, radius)` 从 `CAPTURED_STAGE_POLES` 挑 ≤3.20m、`dz ∈ 0.30..1.80` 的高位站位作为 fade 目的地；用户指出笼子区域**正常就能走进去**，无需锚点学习与 fade 传送，已删除该函数与相关依赖。
- 提示决策把 `near_nine1nine_stage_ground` 泛化为 `near_stage_dance_ground`，且**先于 `near_pole` 判定**，保证笼子舞台不会被当成钢管舞台。`EnteringNine1NineStage` / `OnNine1NineStage` / `LeavingNine1NineStage` 状态机与 fade 传送复用，新增 `StripClubState.stage_dance_dest/title/start_idx` 保存每次入场的目的地与起始风格；离场与 clock-out 时复位。
- `escort.rs` 把 `request_start_nine1nine_stage_twerk` 泛化为 `request_start_club_stage_dance(player, title, start_idx)`，仍启动 `DanceMode::Nine1NineStage`（10 套非钢管舞台风格）；新增 `stage_dance_style_index(label)` 让笼子舞台直接开局在 `Delights Cage Dancers Set`（索引 9），按 `~INPUT_CONTEXT_Y~` 可切换其余舞台风格，绝不会进入 `POLE_ROUTINES`。
- `locales/zh-CN.json` 新增 `Dance in Cage Stage`「在笼中舞台跳舞」与 `DELIGHTS CAGE STAGE`「快感歌舞笼中舞台」；开场提示复用已有「切换 10 套动作」文案。新增 3 个单测（规格归属、锚点筛选、cage set 索引确实落在舞台段且钢管段不可达）。

实测关注点（初版，已废弃）：clock-in 后 `stage sweep` 的 `targets` 需 >0 才会学到笼子锚点；入场日志 `intimacy[club]: entering 'DELIGHTS CAGE STAGE' stage dance dest=... style_idx=9` 与 `intimacy[dance]: started 'DELIGHTS CAGE STAGE' stage dance with 'Delights Cage Dancers Set' (10/10)`。

### 2026-12-24 笼子舞台简化为坐标区域 + 原位开舞

用户反馈：笼子区域正常就可以进入，不需要「学习锚点 + fade 传送」这套复杂机制，人物位于区域及周边附近就弹选项即可。

- 新增 `DELIGHTS_CAGE_STAGE_POS = (-6375.15, 3575.80, 7.55)`（已验证的两个快感歌舞 POI：`Delights Cabaret Bar` -6378.70/3579.20/7.60 与 `Pool - Delights` -6371.60/3572.40/7.50 的中点）、`DELIGHTS_CAGE_STAGE_PROMPT_RADIUS_M = 9.0`、`DELIGHTS_CAGE_STAGE_Z_TOLERANCE_M = 2.5`。半径刻意覆盖笼子及周边，走进区域即出现「在笼中舞台跳舞」，不再依赖 `stage sweep` 是否清到舞女。
- `ClubStageDanceSpec` 的 `fixed_pos` 改为必填 `Vec3`，新增 `walk_in: bool` / `z_tolerance_m`；纯函数 `near_club_stage_dance(ppos, spec)` 统一判定：walk-in 舞台只查水平半径 + Z 容差，919 传送舞台仍要求玩家在平台**下方**。
- 按主提示时，`walk_in` 分支直接 `set_owns_prompts(false)` → `reset_escort_latches()` → `request_start_club_stage_dance(player, title, start_idx)`，**原地**开始 `DanceMode::Nine1NineStage`（开局为 `Delights Cage Dancers Set`，10/10）；不改 `ClubPhase`、不设 `pre_stage_return`、不进入 `EnteringNine1NineStage`、不 fade、不传送。919 的 fade 状态机与返回值分支完全保留。
- 删除 `learned_cage_stage_spot` 与提示决策中的 `cage_spot` / `CAPTURED_STAGE_POLES` 读取（该全局表仅由舞台舞女清理写入，不再参与提示判定）；新增日志 `started walk-in 'DELIGHTS CAGE STAGE' stage dance at (...) style_idx=9 ok=...`。
- 单测：规格断言改为固定坐标 + `walk_in`，新增 `walk_in_cage_stage_prompt_covers_the_area_and_its_surroundings`（覆盖两个 POI、抬高笼台、远处/异层不触发、919 平台上下判定），删除锚点筛选测试。

实测关注点：进入快感歌舞笼子区域及周边应出现「在笼中舞台跳舞」；按键后日志 `started walk-in 'DELIGHTS CAGE STAGE' ... style_idx=9 ok=true`，露西亚原地开始 10/10 舞台舞蹈，不出现淡入淡出或位移。若提示位置偏移，按 `stage` 日志里的玩家坐标微调 `DELIGHTS_CAGE_STAGE_POS` 与半径。

### 2026-12-24 919 登台默认舞蹈改从第 5 个开始

用户要求：登台后默认舞蹈从「第 5 个」开始（即切换提示里的 5/10），不是替换或交换舞蹈列表条目。919 与街头舞蹈共用 `TWERK_MOVES + NINE1NINE_STAGE_MOVES + CLUB_DANCE_SEQUENCES` 这 10 项银行，因此只改 919 的开局索引，不动列表顺序，街头舞蹈不受影响。

- `escort.rs::stage_dance_style_index(label)` 从只在 `CLUB_DANCE_SEQUENCES`（8/10~10/10）里查，泛化到整个舞台银行：`TWERK_MOVES`（1~4/10）→ `NINE1NINE_STAGE_MOVES`（5~7/10）→ `CLUB_DANCE_SEQUENCES`（8~10/10）；仍然查不到任何 `POLE_ROUTINES` 标签。
- `strip_club.rs` 的 `NINE1NINE_STAGE_DANCE_SPEC.start_style` 由 `None`（开局 1/10 `Standing Twerk`）改为 `Some("Delights Private Dance")`，解析为索引 4 = 5/10；fade 登台完成后的 `OnNine1NineStage` 分支照旧用 `st.stage_dance_start_idx` 启动 `request_start_club_stage_dance`。快感歌舞笼子舞台仍是 10/10 `Delights Cage Dancers Set`。
- 单测：新增 `nine1nine_stage_opens_on_the_fifth_style`（索引 4、名称、按 Y 到 6/10、街头 1/10 未变）与规格断言 `start_style`/索引；测试 340 passed / 2 ignored。

### 2026-12-24 笼子舞台坐标按实测日志校正 + 搭讪 NPC 脱衣恢复修复

- 用户反馈笼子舞台坐标「完全错」，且杰森搭讪的 NPC 要求脱衣后衣服无法恢复（手动「重新穿好衣服」与遣散自动恢复两条路径都不生效）。
- 坐标：`DELIGHTS_CAGE_STAGE_POS` 由 POI 推测中点 `(-6375.15, 3575.80, 7.55)` 改为日志实测触发点 `(-6371.50, 3580.39, 7.63)`（`started walk-in 'DELIGHTS CAGE STAGE' ... at ...`），半径 `9.0 → 4.5m`，Z 容差仍 2.5m。RPF9 世界归档 TOC 加密、离线无 `cage_dancers` 场景点坐标（`levels.rpf` 全盘扫描无 `delights`/arch_key 明文，`common.rpf`/`data.rpf` 的 zlib 流只有 `cage_dancers` 字典名与 XML/Perschars 清单），故以实测日志为准。吧台 POI 在西侧 7.3m、Pool POI 在南侧 8.0m、三个已验证杆舞台均 ≥8m，新半径只覆盖笼子本身，不再抢 `Perform on Stage Pole`。
- 新增节流诊断 `intimacy[club]: cage stage area ppos=... center=... dist=...m radius=...m`（每 2s 一次），便于下次实测继续微调中心/半径。
- 脱衣恢复根因：`undress::request_restore_ped` 原本只发一次 `label="restore"` 原子批次，且先把 `saved`/`added_nude` 从 `STATE` 里移除；日志显示该批次被 `holding restore ... 1 vital worn piece(s) still unloaded` 阻塞 8s（`DRESS_RESTORE_WAIT_MAX_MS`）后提交一次，之后没有任何重试/校验，NPC（adopted world ped，边走边流式加载 look）一旦首批未落地就永久保持裸体。
- 修复：`request_restore_ped` 改为与 `request_restore_all_inner` 一致的 `restore_targets` 快照路径 —— `original_outfit_snapshot(current, saved, added)` + `snapshot_restore_steps`，push `restore_targets` 并首发 `label="restore_snapshot"` 批次；`enforce_keep_stripped` 每 450ms 比对 current 与 snapshot，缺件会 `queue_female_preload` 并重试直到 `steps.is_empty()` 打印 `outfit restore completed`。手动第三次提示（`cycle_flirt_companion_outfit` stage 0）与遣散（`cleanup_all_locked`）两条调用链同时覆盖。新增 `#[allow(dead_code)]` 移除与单测 `single_ped_restore_snapshot_rebuilds_an_adopted_npc_outfit`。
- 单测 343 passed / 2 ignored。

### 2026-12-24 所有约会同伴补齐脱衣（服装循环）选项

- 用户反馈：杰森除了搭讪采纳的 NPC 外，其他约会目标（Mandy、剧情男性、Fappages 舞女、Pester 约会、付费客户）都没有脱衣选项。
- 根因：`bootycall::active_flirt_companion_ped()` 用 `st.adopted_world_ped` 做了硬门槛，只有 `request_adopt_live_companion`（搭讪成功）设过该标记；`flirt.rs` 的 `eligible_now` 在有同伴且 `active_flirt_companion_ped()` 为 None 时直接整段退出 StreetFlirt 定向提示，于是服装循环 `Strip Top → Strip Naked → Put Outfit Back On` 只存在于搭讪目标。
- 修复：
  - 新增 `active_outfit_companion_ped()`（直接复用 `active_companion_ped()` 的 atomic + generation 校验），替代 `active_flirt_companion_ped()` 的所有调用点；`flirt_companion_outfit_action_label()` / `cycle_flirt_companion_outfit()` 不再检查 `adopted_world_ped`，纯函数 `companion_outfit_action_label_for(stage)` 提供三态标签。
  - `cycle_flirt_companion_outfit()` 的 `request_strip(..., is_female)` 从硬编码 `true` 改为 `!st.active_spec.is_male()`，剧情男性同伴走 `MaleNudeProfile`/`mr1` 而非女性身体件。
  - `cleanup_all_locked` 的遣散恢复条件去掉 `st.adopted_world_ped &&`，任何被循环过服装的同伴都走 `request_restore_ped`（上一轮已修好的 `restore_targets` 快照重试路径）。
  - `flirt.rs` 提示判定改为纯函数 `outfit_entry_visible(...)`：有同伴时只有该同伴的服装标签能显示，绝不会在陌生人身上残留 `Flirt`；`pump_script_thread_locked` 的 native target / 冷启动扫描也放行同伴（`female || outfit_companion_target`），并新增「按住目标锁定 + 同伴在 3.2m 内」的直接兜底，避免 spawned companion 不被原生交互目标报告时漏掉提示。
- 单测：`outfit_cycle_labels_cover_every_date_companion_and_are_localized`、`active_date_companion_only_shows_the_outfit_cycle_entry`；345 passed / 2 ignored。

### 2026-12-24 服装循环限定为女性同伴（男性不提供该功能）

- 用户反馈：上一轮把服装循环泛化到「所有约会目标」时把剧情男性（`mr1`/`MaleNudeProfile`）同伴也带进来了，男性不应提供脱衣/换装循环选项。
- 修复：新增纯门禁 `bootycall::companion_outfit_enabled(is_male)`，`active_outfit_companion_ped()` 在复用 `active_companion_ped()` 的 atomic + generation 校验后，再用 `st.active_spec.is_male()` 过滤；男性同伴返回 `None`，因此 `flirt.rs` 的 `eligible_now`、native target、冷启动扫描、锁定兜底与 `outfit_entry_visible` 全部不会给男性同伴产生 `Strip Top / Strip Naked / Put Outfit Back On`，StreetFlirt 在有男性同伴期间保持关闭（与上游「有同伴时不搭讪」语义一致）。
- `cycle_flirt_companion_outfit()` 的 `request_strip(..., is_female)` 恢复恒为 `true`（门禁已保证女性），并去掉上一轮为男性准备的 `MaleNudeProfile`/`mr1` 分支；`cleanup_all_locked` 的遣散恢复也加上同一门禁，男性永不走女性服装快照路径。
- 女性同伴范围不变：Mandy、Fappages 舞女、Pester 约会、付费客户、杰森搭讪采纳的路人；上一轮修好的 `restore_targets` 快照重试恢复仍对这些同伴生效。
- 单测 `male_companions_never_get_the_outfit_cycle_entry`（含男性 spec 构造与 `is_male()` 校验）；346 passed / 2 ignored。

### 2026-12-24 街头舞蹈结束提示补中文翻译

- 用户反馈街头舞蹈结束时有一句英文提示未翻译。定位到 `escort.rs` 按 `~INPUT_CONTEXT_B~` 停止舞蹈且存在「未确认客户」分支的 toast：`"STREET CLIENT"` / `"Dance stopped. The client is returning to his car."`（`release_client_inner` 之后弹出）。标题 `STREET CLIENT → 街头顾客` 早已存在，正文漏了键。
- 修复：`locales/zh-CN.json` 新增 `"Dance stopped. The client is returning to his car.": "舞蹈已停止，顾客正返回他的车。"`；新增单测 `street_dance_stop_toast_is_localized` 锁定正文与标题的中文映射。
- 用脚本扫描 `request_toast` / `set_desired_objective` / `set_desired_prompts` 附近的字符串字面量比对 locale 键：生效代码段（escort.rs 1~8603，`#[cfg(any())]` 上游段除外）舞蹈相关文案均已翻译，仅此一句缺失；`cfg(any())` 段的 `[Y/E]` 旧文案不参与编译，无需补键。

### 2026-12-24 所有「送 XX 回家」选项改为锁定目标才显示

- 用户要求：所有「把 xx 送回家」这类选项都改成需要锁定目标才显示，和搭讪提示一致。
- 现状：`Send {name} Home`（中文「送 {name} 回家」）由 `bootycall.rs` 的 `DISMISS_PROMPT_VISIBLE` 与 `prompt.rs::ManagedPrompt::SendHome` 槽位控制，在「家具/墙面/车内提示的 dismiss 副槽」「室内 crib 基础提示的 secondary」「户外/步行 near 分支」三处无条件显示。搭讪（StreetFlirt）和俱乐部定向邀约则复用 `targeted_interaction::entry_visible(target_lock_held, target_valid)`，输入源是 `lib.rs::tick_frame` 的 `twerk_aim_held = !active && !game_paused && aim_held`。
- 修复：
  - `bootycall.rs` 新增 `DISMISS_TARGET_LOCK_HELD: AtomicBool`（帧线程写、脚本线程读）与纯门禁 `send_home_prompt_visible(target_lock_held, target_valid)`，直接转发 `targeted_interaction::entry_visible`，与搭讪共用同一套锁定语义，不另造一套判定。
  - `bootycall::tick_frame` 新增 `target_lock_held` 参数；`lib.rs` 把 `twerk_aim_held` 的定义提前到该调用之前并传入。
  - `pump_guest_locked` 三处显示分支的 `DISMISS_PROMPT_VISIBLE` 以及 `set_furniture_prompts(dismiss_opt)` / `set_prompts_with_binds(secondary)` 的参数全部走 `send_home_prompt_visible`；未按住锁定时传 `None`，彻底隐藏该槽位，不再残留「送 XX 回家」。
  - 触发端 `2b` 的 `secondary_pressed` 分支额外要求 `DISMISS_TARGET_LOCK_HELD`，避免脚本线程 100ms 节流窗口里松开锁定键后误触发（与 flirt 的 `prompt_visible && target_lock_held` 双重门控一致）。
  - 自定义组合键 `dismiss_hotkey` 与「遣散全部跟随者」设置项不是屏幕选项，行为不变（README 明确快捷键随时可用）；`Spend Time` 等其它提示也未受影响。
- 单测 `send_home_prompt_requires_target_lock_like_flirt`；348+11+4 测试通过、25 包。实测关注点：不按瞄准/锁定键时任何场景下都不出现「送 XX 回家」；按住锁定键对准同伴后出现，松开即消失。

### 2026-12-24 露西亚钢管舞表演右摇杆无法转动镜头

- 用户反馈：钢管舞表演时右摇杆不能转动镜头。功能本身是存在的（`CHANGELOG.md` v0.1.15-wip「Native `camScriptDirector` Third-Person Pole Orbit Camera」、`docs/input-controls.md`「钢管相机 | Right Stick + LT/RT」），属于通道失效而非未实现。
- 原因链：
  1. 上杆后 `escort.rs::pump_script_thread_locked` 创建并渲染原生 `DEFAULT_SCRIPTED_CAMERA`（`script_cam_render_locked(true, true, 250)`），每帧由 `script_cam_configure_locked` 用 `pole_cam_yaw/pitch/dist` 重设位姿。游戏原生 `INPUT_LOOK_LR/UD`（右摇杆）只作用于 gameplay camera，对这台脚本相机无效；画面必须靠 `adjust_pole_cam_orbit` 驱动的自定义 orbit 才会转。
  2. 自定义 orbit 的门禁过严：`lib.rs::tick_frame` 的 `pole_cam_orbit` 要求 `!native_ui::is_modal_open()`，之后 `if !active` 段内 `if native_ui::is_modal_open() { return; }` 会直接跳过整段输入；`is_modal_open()` 包含 `vise_bridge::choice_busy()`（含 `CHOICE_CLOSE_PENDING` / `CHOICE_SELECTED_SLOT`），舞台选择面板状态残留即可冻结镜头。且 orbit 分支排在「RB+摇杆移动舞者」之后，还要求 `!binds.any_action_mod_held(&pad)`，其掩码是 `scene_used_pad_modifiers()`（含 LB），按住 LB 等场景修饰键也会被误屏蔽。
  3. `adjust_pole_cam_orbit` 用 `STATE.try_lock()` 写 delta，而脚本线程 pump 每帧持有 `STATE` 锁跑完整 tick（钢管舞时 `HAS_SCRIPT_WORK` 恒为 true），`try_lock` 失败就静默丢掉该帧输入，表现为镜头迟钝或完全不动。
- 修复：
  - `escort.rs` 新增独立的 `POLE_CAM_ORBIT_INPUT: Mutex<(f32,f32,f32)>` 与 `accumulate_pole_cam_orbit` / `take_pole_cam_orbit_input`；`adjust_pole_cam_orbit` 不再碰 `STATE`，脚本线程 pump 开始时 drain，在 4c 段初始化之后、消费 delta 之前喂给 `st.pole_cam_delta_*`，输入零丢弃。
  - `lib.rs`：orbit 处理移到 `if !active` 段最前（`native_ui::is_modal_open()` 的 return 之前），`pole_cam_orbit` 去掉 modal 条件；`want_mouse` 仍避开 modal，避免抢占 UI 鼠标。手柄侧只保留 `!pad.held(binds.move_mod_mask())`（仅 RB 保留摇杆做舞者微调），LB 等修饰键不再屏蔽镜头。
  - 新增每 2s 节流诊断 `intimacy[pole-cam-diag]`（`orbit / scene / paused / modal / cam_active / pad / stick / move_mod_held / capture`），便于复测时区分「门禁挡住」与「输入到达但相机没动」。
  - 单测 `pole_cam_orbit_spool_accumulates_every_frame_and_rejects_non_finite`。
- 349+11+4（本次 351）测试通过、25 包；部署 SHA256 `7EABAA516C9A4B4C31A1D3ABA7713E6A476BC4032294AC585E0A85B7B91D94F5`。实测关注点：不按 RB 时右摇杆 + LT/RT 可 360° 环绕/俯仰/缩放；按住 RB 仍是舞者位置微调；舞台选择面板关闭后镜头不再冻结。

### 2026-12-24 补：键盘 IJKL 无法环绕钢管舞镜头

- 用户复测反馈：「无法环绕旋转，正常键盘映射是 ijkl，我没测手柄只测键盘」。上一轮只修了手柄右摇杆/鼠标通道，键盘从未接进钢管相机。
- 根因：`keybinds.rs::for_preset` 默认相机键是 `J/L`（yaw）、`I/K`（pitch）、`O`（zoom in）、`U`（zoom out，`camera.rs` 注释里的 `OP` 是旧文案）。`lib.rs::tick_frame` 把这些键喂给 `camera::adjust_view` → `camera::adjust_orbit` → `ORBIT_YAW/PITCH/DIST`，那是 **mod 自定义 scene camera**；钢管舞时 `camera::ACTIVE=false`（`set_scene(false, ...)`），`propagate_frame` 不再写相机帧，画面由 `escort.rs` 的原生脚本相机 `pole_cam_yaw/pitch/dist` 决定。所以按键改了状态但画面不动，还会把下一次 scene 的初始 orbit 角度带偏。
- 修复（`lib.rs`）：
  - 新增纯函数 `pole_cam_orbit_keys(keys, binds, dt) -> (dyaw, dpitch, ddist)`，复用同一套 `Action::Cam*` 绑定与速度（1.6 / 1.2 / 1.5 × dt），`bindings.ini` 自定义键同样生效。
  - 在 `if !active` 段最前的 `if pole_cam_orbit` 分支（modal return 之前）把键盘 delta 并入 `dyaw/dpitch/ddist`，统一交给 `escort::adjust_pole_cam_orbit`，与鼠标/手柄共用上次修好的独立 spool，不受 `STATE` 锁竞争与残留 modal 影响。
  - 一致性：`!kb_move_held && !pole_cam_orbit` 才处理 scene camera 键位，避免双份累加；`mouse::take_deltas()` 与 `orbit_mouse_capture` 诊断都排除 `pole_cam_orbit`，避免二次 drain 与误导性诊断。
  - `intimacy[pole-cam-diag]` 增加 `key_orbit=(dyaw,dpitch,ddist)`，可直接判断键是否到达 orbit 通道。
  - 单测 `pole_cam_orbit_keys_route_ijkl_and_zoom_to_the_script_camera`（默认绑定六个方向 + 无关键不干扰）。
- 350+2 ignored 测试通过、25 包；部署 SHA256 `0D267BC5B13B90B7128A0424530AF1DF9FE02780E9B9CB60BF38E65580C57F11`。实测关注点：J/L 环绕、I/K 俯仰、O/U 缩放；若无效，看 `intimacy[pole-cam-diag]` 的 `key_orbit` 是否非零、`cam_active` 是否为 true。

### 2026-12-24 用原本舞台人物采集点重新定位快感歌舞笼中舞台

- 用户反馈「笼中舞舞台还是不对」，并重新采集了原本舞台人物到 `captured-persons.log`。上一轮的 `(-6371.50,3580.39,7.63)` 取自 `started walk-in ... at ...` 日志，那其实是**玩家按下（当时位置错误的）提示时的位置**，不是舞台本身。
- 三份独立证据互相吻合，锁定真实笼子舞台：
  1. `captured-persons.log`（21:48 采集）两个原舞台舞者：`(-6369.794,3586.2627,8.026789)`、`(-6371.033,3589.9944,8.002817)`，model_key 相同；`active_anim` 的 `dict_hash=0x19a0c51f` 正是 `Delights Cage Dancers Set` 的 `scripted@businesses@strip_club@delights@cage_dancers@dancer_a`。
  2. `visf.log` 的 `cleared stage stripper`：`(-6369.53,3586.30,8.03)`、`(-6371.05,3589.45,8.00)`，多次 sweep 重复出现。
  3. `registered stage-only scenario blocking AABB #2 (2 dancers) min=(-6373.45,3583.91,7.59) max=(-6367.13,3591.85,10.43)` —— 笼子舞台的场景阻挡范围，中心到角 5.05m。
- 修复（`strip_club.rs`）：`DELIGHTS_CAGE_STAGE_POS` 改为两舞者中点 `(-6370.29, 3587.88, 7.63)`，`DELIGHTS_CAGE_STAGE_PROMPT_RADIUS_M` 由 4.5 调为 5.5（覆盖整个 AABB #2 及周边），Z 容差仍 2.5m；注释改为记录采集来源，并说明旧值被刻意排除。`classify_stage_dancers` / `stage sweep` 不引用该常量，清理机制不受影响。
- 单测 `walk_in_cage_stage_prompt_covers_the_area_and_its_surroundings` 用采集到的两个舞者、AABB #2 角点重写：真实舞台内为 true，旧中心 `(-6371.50,3580.39,7.63)`（南边 7.6m）明确断言 false，吧台/泳池 POI 与三个杆舞台仍为 false。
- 350+11+4 测试通过、25 包；部署 SHA256 `ECB21AF48DB345F5C4AF6FDADC6FC41BCABFD0B1A6FC0F695CDBBA005C1CB4D1`。实测关注点：走到笼子舞台（两个原舞女所在处）才出现「在笼中舞台跳舞」，南侧走道不再出现；`intimacy[club]: cage stage area ... center=(-6370.29,3587.88,7.63)` 可用于复核。

### 2026-12-24 原生长按按键与街头搭讪冲突时改为「原生优先、隐藏搭讪」

- 用户反馈：杰森街头搭讪按键与原生长按按键冲突时，原生按键无法长按，搭讪也不显示；要求保证原生按键可用并隐藏搭讪。
- 冲突来源：搭讪的 targeted prompt 注册在 `INPUT_CONTEXT_Y`（VODKA 默认 `bindings.ini` 键帽 `BTN_Y = F`），而 `controls.ini` 的 `enter_vehicle = F, E`，`INPUT_ENTER`（长按上车/拾取）与 `INPUT_PICKUP` 共用物理键。
  1. `mandy_sink::hook_control_update` 在 `targeted_prompt_active()` 时装 `ControlLockMode::TargetedPerson`，把 `INPUT_ENTER` / `INPUT_PICKUP` 一起按帧禁用 → 原生长按永远无法累积进度。
  2. `prompt::refresh_native_context_prompt_occupied` 原本只在 `hook_unlock` 里当 `player_interaction_target_ped_locked().is_some()` 时才扫描 `CPromptSystem`；长按进入车辆 / 拾取没有 ped 交互目标 → 原生提示占用信号始终为 false，让位逻辑完全不触发。
  3. VISE 的 `prompt_show_for(INPUT_CONTEXT_Y)` 与原生 hold prompt 在同一原生 prompt manager 上争同一键 → 两边互相挤掉，搭讪也不显示。
- 修复（原生优先）：
  - `prompt.rs`：`refresh_native_context_prompt_occupied(base)` 去掉 `has_native_target` 门槛，每个脚本 tick 直接读 `CPromptSystem` active prompt 文本判定占用；`owned` 判定新增 `vise_bridge::vise_prompt_label_matches`，把 VISF 自己注册的 targeted / managed / phone VISE 提示排除，避免自我误判；变化日志补 `yielding INPUT_CONTEXT_Y to the vanilla prompt`。
  - `undress.rs::hook_unlock`：删掉 `has_native_interaction_target` 计算，改为无条件扫描（仅在有 script work 时）。
  - `vise_bridge.rs`：新增纯函数 `targeted_prompt_hidden(choice_owns_context_keys, native_context_occupied)`；`pump_targeted_prompt` 在原生提示占用时直接隐藏 targeted prompt（同时清 `TARGETED_PROMPT_ACTIVE`，即解除输入锁的门禁）。
  - `mandy_sink.rs`：仅当 `targeted_prompt_active() && !native_context_prompt_occupied()` 才装 `TargetedPerson` 锁。
  - `rva.rs`：`CribModifiers` 的 KB 抑制表在原生提示占用时跳过 `INPUT_ENTER` / `INPUT_PICKUP` 两项，作为额外保险。
  - `flirt.rs::outfit_entry_visible` 与 `strip_club.rs::should_show_private_dance_invite` 增加 `native_prompt_occupied` 参数，占用时不再 `show_entry`，避免每帧 claim/hide 抖动和 owner 残留。
  - `lib.rs` 的 `intimacy[lock-diag]` 增加 `native_prompt={}`，可直接核对占用状态。
- 单测：`flirt::vanilla_hold_prompt_hides_the_street_flirt_entry`、`vise_bridge::native_hold_prompt_and_choice_both_hide_the_targeted_entry`，并更新俱乐部/服装两处原有断言。
- 352 passed + 2 ignored（脚本 354）、25 包；部署 SHA256 `1A43EC9350C8C8EE3A54470F85ACDA3DEF9C98EC293CDED7735C9A3F14AB2682`。实测关注点：长按 F 上车/拾取能正常完成、期间不显示「搭讪」提示；松开且原生提示消失后按住锁定键搭讪提示恢复；`intimacy[flirt-input]: native active prompt changed occupied=true ...` 与 `lock-diag` 的 `native_prompt=true` 可用于复核。

### 2026-12-24 「送 XX 回家」手柄按键由 X 改为 B

- 用户要求：只把手柄的 `[X]` 改成 `[B]`，不要改动其他逻辑（键盘、锁定目标门禁、提示路径全部保持原样）。
- `keybinds.rs::pad_defaults`：`pad[PadAction::SendHome]` 从 `PadBind::NONE`（原生 `[X]` CUiPrompt）改为 `PadBind::single(gamepad::BTN_B)`。`bootycall.rs` 取 `kb.get_pad(PadAction::SendHome)` 作为 `secondary_bind`，非 `NONE` 时由 `prompt.rs` 的 `sync_slot_controls` 把原生 `CUiPrompt` 槽位 1 的键帽重写为 B / Circle；`set_furniture_prompts` 的 dismiss 分支同样支持。
- `pad_choice_options_for(PadAction::SendHome)` 加入 `PadBind::single(BTN_B)`，Pause Menu 能正确显示当前值；`NONE`（Game Prompt / X）仍保留可改回。
- 单测 `send_home_pad_default_is_b_instead_of_the_native_x`；353 passed + 2 ignored、25 包。部署脚本每次会重建 `plugins/visf` 数据目录，游戏下次启动由 `to_ini()` 自动写出 `pad_send_home = B`。
- 部署 SHA256 `FB114CD8E1183EAFBF373BDDC8D4FFC19E58A377FD156D607F8CC9F02678FE41`。

### 2026-12-24 23:00 锁定目标时「送 XX 回家」提示始终不显示

- 实测场景：露西亚接受德文（Devon，male，paying incall client）预约来家里，VIP 场景结束后按住锁定键选中德文，无任何「送德文回家」选项。
- 日志证据（`bin/plugins/visf/visf.log`）：`14:59:10` 场景结束（`apartment VIP Happy Ending ... -> OffShift`）；`14:59:15`/`14:59:16` 的 `intimacy[lock-diag]` 为 `character=Lucia native_aim=true rmb=true scene=false paused=false crib_prompts=false native_prompt=false visf_prompt_slots=Some([]) kbm=true`，即锁定键确实按住、无场景/暂停/原生长按占用，但所有提示槽位为空；全程无 `Send Devon Home` 记录。
- 根因：`lib.rs` 的 `followup_blocked = !active && followup_lock_input_blocked(aim_held, aim_prev)`，而 `followup_lock_input_blocked = current || previous`，即**按住瞄准/锁定键期间 `FOLLOWUP_LOCK_BLOCKED` 恒为 true**。上一轮把「送 XX 回家」改成需要 `twerk_aim_held` 才显示时未处理该联动，四处同时把它挡掉：`bootycall.rs::can_scan_context` 要求 `!followup_lock_blocked()`（走 else `hide_all()`）；`vise_bridge.rs::effective_managed_label` 对 `allow_during_lock=false` 的 `ManagedPrompt::SendHome` 返回空；`prompt.rs::apply_slot → scene_safe_slot_text` 隐藏原生槽位；`lib.rs` 的 `prompt::poll_triggered` 也在 `!followup_blocked` 时才调用。结果：按锁定键→提示被全局屏蔽，不按锁定键→新门禁不允许显示，永远不可见。
- 修复（保持 followup lock 其它语义不变，只给 SendHome 开豁免）：`bootycall.rs` 新增 `send_home_target_lock_held()`，把 `dismiss_target_locked` 提前，`can_scan_context` 的 followup 条件改为 `(!followup_lock_blocked() || dismiss_target_locked)`；`vise_bridge.rs::managed_prompt_allows_lock` 加入 `ManagedPrompt::SendHome => true`；`lib.rs` 把 `twerk_aim_held` 提前并把 `poll_triggered` 条件改为 `crib_vis && (!followup_blocked || twerk_aim_held)`；`prompt.rs` 新增纯函数 `followup_lock_hides_slot`，使槽位 1（Send Home）在目标锁定按住时不被 followup lock 隐藏。
- 单测：`send_home_slot_survives_the_followup_block_while_target_locked`、`send_home_managed_prompt_is_allowed_during_the_target_lock_followup_block`；355 passed + 2 ignored、25 包。部署 SHA256 `87BB68C1E1480DF65C069F12406A47F5880DF137515EF04490B3CA4369BA43F2`。
- 语义复核（用户明确）：锁定键做的是「锁定到具体人物的按键功能」，屏蔽的是「非人物正常场景感知」。据此收紧实现：`bootycall.rs` 引入 `world_prompts_allowed = actions_allowed && !dismiss_target_locked`，锁定时不跑 `furniture::scan_context_targets`、`show_base_crib_prompts` 为 false 且清除残留 active target；泵仍存活但只走 `on_foot_near` 的纯人物定向分支（`set_prompts_with_binds(None, ..., SendHome, ...)` 顺带清掉 Furniture/Car 提示）。家具/墙/车内/Spend Time 等非人物提示在锁定期间一律不显示，松开后自然恢复。
- 待实测：按住锁定键出现「送德文回家」（键鼠为原生 X/Space 图标、手柄为 B 键帽），按提示键可遣散；锁定期间不出现家具/Spend Time 提示，松开后恢复。
- 部署状态：本轮收紧后 release 编译与 355 项测试通过，但 `local-build-deploy.ps1` 被 `Assert-GameStopped` 拦截（`larp.exe(8616)` 仍在运行），需关闭游戏后重跑脚本；上一轮 SHA256 `87BB68C1...` 的 ASI 已含主要修复。

## 验证结果回填模板

```text
编号：
结果：通过 / 部分通过 / 不通过 / 不稳定
角色与地点：
键盘或手柄：
复现步骤：
实际结果：
预期结果：
日志/录屏：
```

### Upstream multi-guest integration

The upstream multi-guest and compatible pair/trio changes have been rebased onto the VISE port. The guest chooser uses a VISE page, and clothing preload requests are queued per guest. Invitations, guest selection, multi-actor scenes, and clothing streaming still require in-game verification.

## 公寓上门顾客贴身舞动画乱动（对照俱乐部顾客 `d464fee`）

- 实测场景：露西亚接待上门顾客 Omar，先完成 Private Twerk & Strip Show，再在沙发完成 Private Lap Dance；顾客动画不断被重置/乱动。
- 日志证据（`visf.log` 15:34~15:36Z）：`15:34:47` 与 `15:35:21` 进入公寓钢管/地板秀，`strip_club.rs` 按 `d464fee` 的做法用 `remove_ped_from_group_locked` + `clear_ped_tasks_real_locked` 让顾客脱离 `CPedGroup` 并播放 `makeitrain` 观众动画；但 `15:34:50`、`15:35:25` 各出现一次 `bootycall: rejoin_follow: companion joined native CPedGroup`，把顾客重新加回群组并调用 `CLEAR_PED_TASKS`，导致 `idle_prop/idle_g` 被重置为 `base/base`。`15:35:35` 沙发贴身舞开始后 `clear_ped_tasks_primary_locked` 又与 `LockLapCustomer` 的坐姿 `1m_1f` 片段互斥，`15:35:40`、`15:35:55` 两次 `rejoin_follow` 直接打断坐姿动画。
- 根因：俱乐部顾客此前通过「脱离 CPedGroup + 清任务」修复（`d464fee`），但 `bootycall.rs` 的 5 秒 `rejoin_follow` 自愈与 `pending_rejoin_after_apt_activity` 只看 `apt_activity_busy`（仅覆盖俱乐部/街上钢管舞），不认识公寓钢管观众与公寓沙发贴身舞的脱离/位置锁状态。
- 修复：`strip_club.rs` 新增 `is_apt_pole_audience_detached(ped)`；`bootycall.rs` 新增 `should_defer_group_rejoin(ped)`，在 `join_player_group_locked`、`pending_rejoin_after_apt_activity` 和 `rejoin_follow` 三处统一延期——只要顾客处于 `undress::is_ped_pos_locked(ped)`（沙发贴身舞 `LockLapCustomer`）或 `is_apt_pole_audience_detached(ped)`（公寓钢管/地板秀已脱离群组）就不重新加回 `CPedGroup`、不调用 `CLEAR_PED_TASKS`，待舞蹈结束清理解锁后自然恢复跟随。
- 校验：358 + 11 + 4 项测试全部通过；增量部署 SHA256 `7D17E2A55AFAB2C3684FD66080A8947102D90354B12D75EA141FD254847ECBF6`。

## 锁定同伴按 A 脱衣后卡死并被 watchdog 杀进程

- 实测场景：杰森公寓锁定女性同伴 Malena，同时显示「送马莱娜回家」(Y) 与「脱去上衣」(A)；按 A 后画面卡死，20 s 后 `larp_gpu::stall: no frame begun for 20 s`，30 s 被标题 watchdog 以 `0xc0000005 at larp-image+0x2215c35 (write 0x0)` 结束。
- 日志证据（`visf.log`）：最后一条为 `16:32:35.939 intimacy[flirt-input]: VISE prompt trigger prompt_visible=true modal=false candidate=0x26268d5c0 live=true`，此后无任何插件日志；`play.log` 显示 watchdog 主动 kill（`known cause: ... main loop stood still`），并非显卡/原生提示冲突或插件越界访问。
- 根因：`bootycall.rs::cycle_flirt_companion_outfit()` 先 `STATE.lock()` 持有 `Mutex<Guests>`，随后调用 `active_outfit_companion_ped()`，而该函数内部又执行 `STATE.lock()`。`std::sync::Mutex` 不可重入，同一线程自锁导致帧线程永久阻塞。
- 修复：`cycle_flirt_companion_outfit()` 持锁时改用不锁 `STATE` 的 `active_companion_ped()` + `companion_outfit_enabled(st.active_spec.is_male())`；`active_outfit_companion_ped()` 的 `STATE.lock()` 改为 `try_lock()` 防回归；新增单测 `outfit_companion_helpers_never_reenter_state_mutex` 在持锁状态下调用两个 helper，验证不再死锁。
- 校验：359 + 13 + 4 项测试全部通过；增量部署 SHA256 `CB27EDC15693F82C8F82AA443B90E808AE1212B666ED4E0A655516AE48FF4701`。

## 补齐剩余未翻译的玩家可见文本

- 用户反馈仍有英文文本。系统扫描生效代码（`#[cfg(any())]` 上游备用段与 `#[cfg(test)]` 除外）中的 `request_toast` / `set_desired_objective` / `set_desired_prompts` / `render_settings` 与 choice 文案，对照 `locales/zh-CN.json` 逐条比对，发现 83 条漏翻：
  - VISE 菜单设置项 label/help/选项值（36 条设置文案 + 3 个分区标题 + 7 个选项值，如 `Booty Jiggle Strength`、`Vocal Intensity`、`DualSense HD Haptics`、`Free Scene Movement`、`Soft (moans only)`、`Standard (L1/LB Actions / R1/RB Move)` 等）；
  - 俱乐部小费与结算 toast 标题（`DANCE TIP` / `POLE TIP` / `PRIVATE DANCE PAYOUT` / `POLE SHOW PAYOUT`）、街头邀约 toast（`AMBIENT OFFER` / `SHE'S INTERESTED` 与正文）、提示与 blip（`Quiet Spot` / `Park Here` / `Next Dance Style` / `Finish Show` / `Dance on Pole for Client` / `Apartment Couch` / `Restore Outfit` / `Send Home` 等）；
  - Strangers 联系人错误与聊天文本（`Could not read contacts...`、`Your list is full...`、`Hey, good meeting you!...` 等）。
- `locales/zh-CN.json` 1887 → 1970 条；新增单测 `settings_and_club_payout_toast_text_is_translated` 锁定代表性条目；复查设置项与 UI 调用剩余缺口为 0（仅剩日志字符串与 `WhatUp!` 品牌名）。
- 另注：`vise.log` 中 Kerosene 自身 `text.2AD69ECB6F5A9693`（室内冲刺速度曲线调试信息）因占位符格式不符被跳过显示英文，属 Kerosene 内置文本，未改动其 `zh-CN.ini`。
- 校验：359 + 14 + 4 项测试全部通过；增量部署 SHA256 `CC88BA18A6A2EEEDA599B20151FAAB1892E91FE06CC7C59169D579704A3469BB`。

## 同时约会多人时「送 XX 回家」与锁定目标对齐

- 用户反馈：同时约会 2 人，锁定任一人时「送 XX 回家」显示的是另一位（后加入者），送走她之后才出现锁定目标的名字；两人与提示不对应。
- 日志证据（`visf.log` 23:56:57~23:57:05Z）：`flirt-diag: native target rejected ped=0x26268ccc0 handle=0x460047`，随后 `send-home-diag: desired="送曼迪回家"`、`player selected 'Send Mandy Home'` 送走 `0x26268dfc0`；送走后 `candidate changed old=0x26268dfc0 new=0x26268ccc0 handle=0x460047`，才显示 `送蒙娜丽$莎回家`。
- 根因：`bootycall::Guests` 虽支持多个 `BootycallState`，但设计上只有 focused guest（`current`）写共享提示与送回家动作，且 `ACTIVE_MANDY_PED` 只同步 focused guest；`focus` 仅在 `promote()`（当前 guest 变 Idle/Dismissing）时切换，不随玩家锁定目标切换。`flirt.rs` 也把 `active_outfit_companion_ped()` 当作唯一目标，导致脱衣 A 同样错位。
- 修复：`Guests::focus_guest(index)` 抽象焦点切换并复用至 `promote()`；新增 `focus_locked_target_guest()`，在 `tick_frame` 持锁期间只要 `resolve_native_target_locked()` 指向 `others` 中的某位活跃 guest（排除 Dismissing）就将其提升为 focused，立即同步 `ACTIVE_MANDY_*` 全局并清空旧提示待重建；抽出 `sync_active_globals_locked()` 与脚本泵共用；新增单测 `focus_guest_switches_shared_prompt_owner_without_losing_either_guest`。
- 校验：363 + 14 + 4 项测试全部通过；增量部署 SHA256 `3FC95F89E37A3A308277BFBEB8A8DFFEB6B61758069C7210C9C7C554E84FA10D`。需重启游戏生效。
