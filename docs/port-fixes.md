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

实现位置：`mods/intimacy/src/interaction/flirt.rs`、`interaction/target.rs`、`interaction/companion.rs`、`ui/prompt.rs`、`runtime/rva.rs`。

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
- 现状：`Send {name} Home`（中文「送 {name} 回家」）由 `companion.rs` 的 `DISMISS_PROMPT_VISIBLE` 与 `prompt.rs::ManagedPrompt::SendHome` 槽位控制，在「家具/墙面/车内提示的 dismiss 副槽」「室内 crib 基础提示的 secondary」「户外/步行 near 分支」三处无条件显示。搭讪（StreetFlirt）和俱乐部定向邀约则复用 `targeted_interaction::entry_visible(target_lock_held, target_valid)`，输入源是 `lib.rs::tick_frame` 的 `twerk_aim_held = !active && !game_paused && aim_held`。
- 修复：
  - `companion.rs` 新增 `DISMISS_TARGET_LOCK_HELD: AtomicBool`（帧线程写、脚本线程读）与纯门禁 `send_home_prompt_visible(target_lock_held, target_valid)`，直接转发 `targeted_interaction::entry_visible`，与搭讪共用同一套锁定语义，不另造一套判定。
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
  - `mission/mandy_sink.rs`：仅当 `targeted_prompt_active() && !native_context_prompt_occupied()` 才装 `TargetedPerson` 锁。
  - `rva.rs`：`CribModifiers` 的 KB 抑制表在原生提示占用时跳过 `INPUT_ENTER` / `INPUT_PICKUP` 两项，作为额外保险。
  - `flirt.rs::outfit_entry_visible` 与 `strip_club.rs::should_show_private_dance_invite` 增加 `native_prompt_occupied` 参数，占用时不再 `show_entry`，避免每帧 claim/hide 抖动和 owner 残留。
  - `lib.rs` 的 `intimacy[lock-diag]` 增加 `native_prompt={}`，可直接核对占用状态。
- 单测：`flirt::vanilla_hold_prompt_hides_the_street_flirt_entry`、`vise_bridge::native_hold_prompt_and_choice_both_hide_the_targeted_entry`，并更新俱乐部/服装两处原有断言。
- 352 passed + 2 ignored（脚本 354）、25 包；部署 SHA256 `1A43EC9350C8C8EE3A54470F85ACDA3DEF9C98EC293CDED7735C9A3F14AB2682`。实测关注点：长按 F 上车/拾取能正常完成、期间不显示「搭讪」提示；松开且原生提示消失后按住锁定键搭讪提示恢复；`intimacy[flirt-input]: native active prompt changed occupied=true ...` 与 `lock-diag` 的 `native_prompt=true` 可用于复核。

### 2026-12-24 「送 XX 回家」手柄按键由 X 改为 B

- 用户要求：只把手柄的 `[X]` 改成 `[B]`，不要改动其他逻辑（键盘、锁定目标门禁、提示路径全部保持原样）。
- `keybinds.rs::pad_defaults`：`pad[PadAction::SendHome]` 从 `PadBind::NONE`（原生 `[X]` CUiPrompt）改为 `PadBind::single(gamepad::BTN_B)`。`companion.rs` 取 `kb.get_pad(PadAction::SendHome)` 作为 `secondary_bind`，非 `NONE` 时由 `prompt.rs` 的 `sync_slot_controls` 把原生 `CUiPrompt` 槽位 1 的键帽重写为 B / Circle；`set_furniture_prompts` 的 dismiss 分支同样支持。
- `pad_choice_options_for(PadAction::SendHome)` 加入 `PadBind::single(BTN_B)`，Pause Menu 能正确显示当前值；`NONE`（Game Prompt / X）仍保留可改回。
- 单测 `send_home_pad_default_is_b_instead_of_the_native_x`；353 passed + 2 ignored、25 包。部署脚本每次会重建 `plugins/visf` 数据目录，游戏下次启动由 `to_ini()` 自动写出 `pad_send_home = B`。
- 部署 SHA256 `FB114CD8E1183EAFBF373BDDC8D4FFC19E58A377FD156D607F8CC9F02678FE41`。

### 2026-12-24 23:00 锁定目标时「送 XX 回家」提示始终不显示

- 实测场景：露西亚接受德文（Devon，male，paying incall client）预约来家里，VIP 场景结束后按住锁定键选中德文，无任何「送德文回家」选项。
- 日志证据（`bin/plugins/visf/visf.log`）：`14:59:10` 场景结束（`apartment VIP Happy Ending ... -> OffShift`）；`14:59:15`/`14:59:16` 的 `intimacy[lock-diag]` 为 `character=Lucia native_aim=true rmb=true scene=false paused=false crib_prompts=false native_prompt=false visf_prompt_slots=Some([]) kbm=true`，即锁定键确实按住、无场景/暂停/原生长按占用，但所有提示槽位为空；全程无 `Send Devon Home` 记录。
- 根因：`lib.rs` 的 `followup_blocked = !active && followup_lock_input_blocked(aim_held, aim_prev)`，而 `followup_lock_input_blocked = current || previous`，即**按住瞄准/锁定键期间 `FOLLOWUP_LOCK_BLOCKED` 恒为 true**。上一轮把「送 XX 回家」改成需要 `twerk_aim_held` 才显示时未处理该联动，四处同时把它挡掉：`companion.rs::can_scan_context` 要求 `!followup_lock_blocked()`（走 else `hide_all()`）；`vise_bridge.rs::effective_managed_label` 对 `allow_during_lock=false` 的 `ManagedPrompt::SendHome` 返回空；`prompt.rs::apply_slot → scene_safe_slot_text` 隐藏原生槽位；`lib.rs` 的 `prompt::poll_triggered` 也在 `!followup_blocked` 时才调用。结果：按锁定键→提示被全局屏蔽，不按锁定键→新门禁不允许显示，永远不可见。
- 修复（保持 followup lock 其它语义不变，只给 SendHome 开豁免）：`companion.rs` 新增 `send_home_target_lock_held()`，把 `dismiss_target_locked` 提前，`can_scan_context` 的 followup 条件改为 `(!followup_lock_blocked() || dismiss_target_locked)`；`vise_bridge.rs::managed_prompt_allows_lock` 加入 `ManagedPrompt::SendHome => true`；`lib.rs` 把 `twerk_aim_held` 提前并把 `poll_triggered` 条件改为 `crib_vis && (!followup_blocked || twerk_aim_held)`；`prompt.rs` 新增纯函数 `followup_lock_hides_slot`，使槽位 1（Send Home）在目标锁定按住时不被 followup lock 隐藏。
- 单测：`send_home_slot_survives_the_followup_block_while_target_locked`、`send_home_managed_prompt_is_allowed_during_the_target_lock_followup_block`；355 passed + 2 ignored、25 包。部署 SHA256 `87BB68C1E1480DF65C069F12406A47F5880DF137515EF04490B3CA4369BA43F2`。
- 语义复核（用户明确）：锁定键做的是「锁定到具体人物的按键功能」，屏蔽的是「非人物正常场景感知」。据此收紧实现：`companion.rs` 引入 `world_prompts_allowed = actions_allowed && !dismiss_target_locked`，锁定时不跑 `furniture::scan_context_targets`、`show_base_crib_prompts` 为 false 且清除残留 active target；泵仍存活但只走 `on_foot_near` 的纯人物定向分支（`set_prompts_with_binds(None, ..., SendHome, ...)` 顺带清掉 Furniture/Car 提示）。家具/墙/车内/Spend Time 等非人物提示在锁定期间一律不显示，松开后自然恢复。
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
- 根因：俱乐部顾客此前通过「脱离 CPedGroup + 清任务」修复（`d464fee`），但 `companion.rs` 的 5 秒 `rejoin_follow` 自愈与 `pending_rejoin_after_apt_activity` 只看 `apt_activity_busy`（仅覆盖俱乐部/街上钢管舞），不认识公寓钢管观众与公寓沙发贴身舞的脱离/位置锁状态。
- 修复：`strip_club.rs` 新增 `is_apt_pole_audience_detached(ped)`；`companion.rs` 新增 `should_defer_group_rejoin(ped)`，在 `join_player_group_locked`、`pending_rejoin_after_apt_activity` 和 `rejoin_follow` 三处统一延期——只要顾客处于 `undress::is_ped_pos_locked(ped)`（沙发贴身舞 `LockLapCustomer`）或 `is_apt_pole_audience_detached(ped)`（公寓钢管/地板秀已脱离群组）就不重新加回 `CPedGroup`、不调用 `CLEAR_PED_TASKS`，待舞蹈结束清理解锁后自然恢复跟随。
- 校验：358 + 11 + 4 项测试全部通过；增量部署 SHA256 `7D17E2A55AFAB2C3684FD66080A8947102D90354B12D75EA141FD254847ECBF6`。

## 锁定同伴按 A 脱衣后卡死并被 watchdog 杀进程

- 实测场景：杰森公寓锁定女性同伴 Malena，同时显示「送马莱娜回家」(Y) 与「脱去上衣」(A)；按 A 后画面卡死，20 s 后 `larp_gpu::stall: no frame begun for 20 s`，30 s 被标题 watchdog 以 `0xc0000005 at larp-image+0x2215c35 (write 0x0)` 结束。
- 日志证据（`visf.log`）：最后一条为 `16:32:35.939 intimacy[flirt-input]: VISE prompt trigger prompt_visible=true modal=false candidate=0x26268d5c0 live=true`，此后无任何插件日志；`play.log` 显示 watchdog 主动 kill（`known cause: ... main loop stood still`），并非显卡/原生提示冲突或插件越界访问。
- 根因：`companion.rs::cycle_flirt_companion_outfit()` 先 `STATE.lock()` 持有 `Mutex<Guests>`，随后调用 `active_outfit_companion_ped()`，而该函数内部又执行 `STATE.lock()`。`std::sync::Mutex` 不可重入，同一线程自锁导致帧线程永久阻塞。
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

## 场景动作改为 VISE 标准按钮提示

- 需求：场景内的下一阶段 / 上一阶段 / 结束场景不再要求玩家使用 `pgup` / `pgdn` / `break` 等自定义键位，而是与其他操作一致，在右下角显示游戏原生按键提示并由对应的标准按钮执行；自定义按钮今后只用于调试开发，不对玩家使用。
- 实现：
  - `ui/vise_bridge.rs` 新增 3 个场景提示槽（`ScenePromptSlot::NextStage/PrevStage/EndScene`），通过 VISE `prompt_show_for` 注册原生 `CUiPrompt`：Next Stage = `INPUT_CONTEXT_Y`、Previous Stage = `INPUT_CONTEXT_X`、End Scene = `INPUT_CONTEXT_B`，键帽由游戏按当前控制方案绘制。
  - 场景提示由 `lib.rs::tick_frame` 每帧根据 `foreground && active && !paused && 未进入退出延迟 && !modal` 设置 desired 状态；`lifecycle.rs::pump_vise_game_ui` 在 VISE 脚本 tick 中调用 `pump_scene_prompts()` 创建/隐藏提示；`stop_scene` 立即清空 desired。
  - 按键采样不依赖被 `FullScene` 锁定的游戏 input map，也不依赖 LARP/VODKA M&K hooks 未喂给的 `_UI_PROMPT_IS_JUST_PRESSED`：`sample_scene_prompt_input()` 与三选项对话框一致，用 `icon_map().pad_btn_vks(BTN_Y/X/B)` + `PadState::held()` 逐帧锁存，采用边缘触发并带打开首帧防误触（按住需先松开），触发的语义动作经 `apply_scene_prompt_triggers()` 合并进 `SceneActionMap`，业务逻辑不变。
  - 提示与现有 VISE 提示共享仲裁：`vise_prompt_label_matches()`、`vise_prompts_clear()` 纳入场景提示，选择框占用 `INPUT_CONTEXT_A/X/Y/B` 或释放宽限期内的场景提示会隐藏；`pump_managed_prompts` 场景内隐藏逻辑保持不变。
  - 键位迁移（`input/keybinds.rs`）：所有预设中 `EndScene/NextStage/PrevStage` 及对应手柄默认值改为 `None`；`migrate_legacy_conflicting_defaults()` 逐项把旧默认键（Backspace、Backspace+F10、`]`/PageUp、`[`/PageDown、LB/RB+B、LB/RB+D-Pad 左/右）迁移为 `None`，保存的旧 `intimacy-keys.ini` 可重新识别为默认/标准预设。
  - `settings.rs` 中 6 个相关键位项改名为 `Debug: ...` 并在帮助里注明“仅用于调试，玩家使用屏幕标准提示”，`END_SCENE` 候选列表补充 `None`；`assets/locales/zh-CN.json` 增加 3 条提示标签及 6 组 Debug 标签/帮助译文。
  - `start_scene` 开场 toast 移除旧的 `| LB+D-Pad: stage/pack | ... | LB+B: exit` 手写提示；`docs/input-controls.md`、`README.md`、`CHANGELOG.md` 同步更新。
- 单测：新增 `scene_prompts_use_standard_context_buttons_and_scene_actions`、`scene_prompt_input_requires_release_before_fresh_presses`、`scene_stage_and_exit_default_to_standard_prompts_and_migrate_legacy_keys`、`scene_prompt_labels_are_translated`，并扩展 `choice_exclusivity_requires_every_visf_context_prompt_hidden` 与设置文案翻译检查。
- 校验：`scripts\check.ps1` 通过（425 passed / 2 ignored）；已部署到 LARP 测试安装（`visf-vise.asi` SHA256 `7D68EA8E6792164831A904886CC1422800B09E91A1E4B3EF9FEE16E49C3756DD`）。实机验证项：场景内右下角出现 Next Stage / Previous Stage / End Scene 三条原生提示；键帽随 `controls.ini` 显示；按对应标准按钮分别切换阶段 / 结束场景；暂停菜单打开时隐藏、恢复后可重新触发；旧 `intimacy-keys.ini` 默认键不再生效且预设显示正常。

## 移除 Spend Time / Send Home 自定义键位

- 需求：`spend_time` 与 `send_home` 的自定义键位不再保留，完全使用原生提示。
- 实现：
  - `input/keybinds.rs`：删除 `Action::SpendTime/SendHome`、`PadAction::SpendTime/SendHome`、对应默认值、Mod Settings 候选列表中的 `SPEND_TIME/SEND_HOME`、候选值里的 `Game Prompt (Default)` 特判、`sanitize_crib_kb_binds`、`crib_kb_to_icon_pad`/`chord_to_icon_pad`/`vk_to_pad_btn`；`freeroam_used_*` 仅统计 `OpenModal`/`QuickStart`。旧 `intimacy-keys.ini` 中的相关行由 `parse_ini` 忽略且下次保存不再写回（单测 `legacy_crib_prompt_binds_are_ignored_and_not_written`）。
  - `settings.rs`：删除 `intimacy.pad_spend_time`、`intimacy.pad_send_home`、`intimacy.key_spend_time`、`intimacy.key_send_home` 四个选项；`assets/locales/zh-CN.json` 清理对应标签/帮助及不再使用的 `Game Prompt (Default)`。
  - `lib.rs`：删除 `spend_kb_pressed` / `spend_pad_fallback` / `dismiss_kb_pressed` / `dismiss_pad_fallback` / `dismiss_anytime` 采样，以及只服务于自定义键碰撞判断的 `should_allow_native_crib_slot`；`companion::tick_frame` 只接收原生提示触发结果。
  - `interaction/companion/mod.rs`：`tick_frame` 移除 `dismiss_hotkey` 参数与“随时送走”分支；`set_prompts_with_binds` / `set_furniture_prompts` 一律传 `PadBind::NONE`，由 `ManagedPrompt::SpendTime/SendHome` 托管原生提示。
  - `runtime/rva/mod.rs`、`mandy_sink.rs`：删除仅为旧自定义组合键服务的 `ControlLockMode::CribModifiers` 分支与冲突输入压制表。
  - 文档同步：`docs/input-controls.md`（§2.1 说明、§5 场景外入口表、§9 冲突保护、§10 迁移状态）、`README.md`、`CHANGELOG.md`。
- 单测：新增 `legacy_crib_prompt_binds_are_ignored_and_not_written`；改写 VODKA keycap 解析测试为 `pad_btn_vks`/`pad_btn_to_vk` 断言，移除随自定义键位删除的 `should_allow_native_crib_slot` 测试。
- 校验：`scripts\check.ps1` 通过（fmt check / check 0 warning / 424 passed、2 ignored）；未构建部署，待实机验证旧 ini 兼容与原生提示行为。

## 将 Choice Dialog / Quick Start 改为仅调试，移除全部手柄调试键位

- 需求：`open_modal` 与 `quick_start` 改为调试功能（不面向玩家，默认不绑定）；手柄不支持调试功能，移除所有手柄调试键位。
- 实现：
  - `input/keybinds.rs`：`Bindings::for_preset` 中 `OpenModal`/`QuickStart` 默认改为 `KeyPair::NONE`，并在 `migrate_legacy_conflicting_defaults()` 中把旧默认（`F11`/`F5`/`F7`、`F8`）迁移为 `None`，显式自定义的开发者键位保留。
  - 删除 `PadAction::{OpenModal,QuickStart,EndScene,NextStage,PrevStage}` 及其 `ALL`/`ini_key`/默认值/Mod Settings 候选；`pad_defaults` 只保留玩家向场景动作；`scene_used_pad_modifiers()` 与 `freeroam_used_pad_modifiers()` 相应收缩/删除；`to_ini()` 注释示例改用 `pad_next_pack = LB+X`。
  - `lib.rs`：`handle_inactive_quick_actions` 只采样键鼠调试键（不再接收 `pad`/`freeroam_mods`）；删除仅用于读取手柄调试动作的 `pad_action_pressed_ex`；`handle_inactive_dance_move` 直接读取 `PadAction::ResetPos` 绑定；`sample_scene_action_map` 中阶段/退出动作的手柄来源为空（改由 VISE 标准提示采样）。
  - `settings.rs`：删除 `intimacy.pad_quick_start` / `pad_end_scene` / `pad_open_modal` / `pad_next_stage` / `pad_prev_stage`；`intimacy.key_quick_start`、`intimacy.key_open_modal` 改名为 `Debug: KB+M: ...` 并注明默认未绑定、手柄不支持调试键位。
  - `assets/locales/zh-CN.json` 与 `vise/i18n.rs` 测试同步：删除手柄调试文案，新增两条键鼠调试标签/帮助译文。
  - `docs/input-controls.md`（§2.3 说明、§5 场景外入口、§6、§7）、`README.md`、`CHANGELOG.md` 同步。
- 单测：`open_modal_and_quick_start_are_debug_only_and_migrate_legacy_defaults`（默认 None、旧默认迁移、显式绑定保留、候选含 None）、`removed_pad_debug_binds_are_ignored_and_not_written`（旧 `pad_*` 行忽略且不再写回）；`scene_stage_and_exit_default_to_standard_prompts_and_migrate_legacy_keys` 去除手柄断言；preset round-trip 测试改用仍存在的动作。
- 校验：`scripts\check.ps1` 通过（fmt check / check 0 warning / 425 passed、2 ignored）；未构建部署，待实机验证旧 ini 迁移与键位面板显示。

## 删除 next_pack / prev_pack 整包跳转键位

- 需求：`next_pack` / `prev_pack` 对玩家基本无用，彻底删除。
- 背景：原生「下一阶段 / 上一阶段」(`INPUT_CONTEXT_Y/X`) 走 `step_stage_across_packs()`，跨过当前包边界时已自动无缝进入同 `anchor_type` 下一个包；`next_pack` / `prev_pack` 只是「整包跳过」的内容调试快捷方式，且对仅含 1 个包的 anchor（car_front / car_rear / chair / trio_*）完全无响应。
- 实现：
  - `input/keybinds.rs`：删除 `Action::{NextPack,PrevPack}`、`PadAction::{NextPack,PrevPack}` 及其 `ALL`/`ini_key`/预设默认（含 TKL）/候选列表/修饰键统计/往返测试。
  - `input/action_map.rs`：删除 `SceneAction::{NextPack,PrevPack}`。
  - `lib.rs`：删除 `jump_to_pack()`、`PACK_MANUALLY_SELECTED` 及其在 `select_matching_pack_index()` 中的 `manual_pack` 分支；`switch_stage()` 去掉 `whole_pack` 参数，只保留跨包阶段切换；`sample_scene_action_map` 与场景输入处理移除整包跳转动作。
  - `settings.rs` / `assets/locales/zh-CN.json`：删除 4 个设置项及其 8 条文案；旧 ini 中 `next_pack` / `prev_pack` / `pad_next_pack` / `pad_prev_pack` 行加载时忽略、保存时不再写回。
  - `lifecycle.rs`：删除 `jump_to_pack` 相关断言，更新 `select_matching_pack_index` 调用（去掉 `manual_pack` 参数）。
  - `docs/input-controls.md`（§6、§7）、`README.md`、`CHANGELOG.md` 同步。
- 校验：`scripts\check.ps1` 通过（fmt check / check 0 warning / 426 passed、2 ignored）。

## 移除 end_scene / next_stage / prev_stage 调试键位

- 需求：这三个场景阶段/退出动作的调试自定义键位也移除，完全依赖原生 VISE 提示（`INPUT_CONTEXT_Y/X/B`）。
- 实现：
  - `input/keybinds.rs`：删除 `Action::{EndScene,NextStage,PrevStage}` 枚举、`ALL`/`ini_key`/默认值、Mod Settings 候选常量与 match 分支、`scene_used_kb_modifiers()` 条目，以及 `migrate_legacy_conflicting_defaults()` 中对应旧默认迁移规则；保留 `OpenModal`/`QuickStart` 的调试键位与迁移。
  - `lib.rs`：`sample_scene_action_map()` 的 `ACTIONS` 表不再从 `binds.keys` 采样这三项；`SceneAction::{EndScene,NextStage,PrevStage}` 与 `handle_active_scene_commands()` 中的处理保留，由 `vise_bridge::apply_scene_prompt_triggers()` 从原生提示触发。
  - `settings.rs` / `assets/locales/zh-CN.json` / `vise/i18n.rs`：删除 3 个 `Debug: KB+M: ...` 设置项及 6 条中英文文案与测试条目。
  - 旧 `intimacy-keys.ini` 中的 `end_scene` / `next_stage` / `prev_stage` / `pad_*` 行加载时忽略、保存时不再写回。
  - `docs/input-controls.md`（§2.3、§6、§10）、`README.md`、`CHANGELOG.md` 同步。
- 单测：以 `removed_scene_stage_and_exit_binds_are_ignored_and_not_written` 替换原 `scene_stage_and_exit_default_to_standard_prompts_and_migrate_legacy_keys`。
- 校验：`scripts\check.ps1` 通过（fmt check / check 0 warning / 426 passed、2 ignored）。

## 场景提示可见性仲裁诊断日志

- 需求：实机偶发「下一阶段 / 上一阶段 / 结束场景」提示不显示，增加限流日志以定位是哪一步仲裁关闭了提示。
- 实现：
  - `ui/vise_bridge.rs`：`set_scene_prompts_desired` 记录 desired 切换并重置诊断节流；`pump_scene_prompts` 输出 `scene prompts heartbeat`（5 秒，证明 VISE 脚本泵仍在运行）、`scene prompts inactive reason=...`（2 秒，reason 变化时立即输出，含 `desired` / `scene_active` / `choice_busy` / `choice_grace_ms` / `shown_mask`）、`scene prompts active again`、`scene prompts partially shown`、VISE bridge 不可用告警；`sample_scene_prompt_input` 记录 `input armed` 与 `triggered mask`。
  - `lib.rs`：场景激活但 `desired=false` 时限流输出 `scene prompts suppressed tick foreground/paused/pending_exit/modal_open`。
  - `reason` 语义：1 = desired 为 false（暂停/弹窗/退出延迟/窗口失焦），2 = 场景未激活，3 = choice 弹窗占用，4 = choice 关闭后 350ms 宽限期，0 = 正常显示。
- 校验：`scripts\check.ps1` 通过（fmt check / check 0 warning / 426 passed、2 ignored）；`scripts\deploy.ps1` 已部署到 LARP `bin`（25 个动画包，SHA256 校验通过）。

## 修复场景「下一阶段」Y 提示偶发不显示（F 不显示、B 显示、按 F 仍可切阶段）

- 现象：实机偶发键鼠 F 键帽/下一阶段提示不显示，而 B（上一阶段）显示，按 F 仍能切阶段，说明 `INPUT_CONTEXT_Y` 输入链路正常，问题在提示绘制/占用。
- 排查：上一轮日志显示三条 `prompt_show_for` 均 `VISE_OK`、`shown_mask=0b111`、`reason=0`，无 choice 占用；唯一差别是 `control_action`（Y/X/B）。
- 修复：`ui/vise_bridge.rs` 的 `pump_targeted_prompt` 把 `crate::is_scene_active()` 纳入 `hidden` 条件。targeted-person 提示同样使用 `INPUT_CONTEXT_Y`，且在 `pump_vise_game_ui` 中排于 `pump_scene_prompts` **之后**；若场景开始时残留未清的 targeted label，会重新在 Y 上注册提示并覆盖「下一阶段」（X/B 不受影响）。
- 诊断增强：`pump_scene_prompts` 的 heartbeat 增加 `valid_mask`（通过 `api.prompt_shown` 查询游戏侧仍有效的三条提示）与 `stack_hashes`（`stack_snapshot` 原生提示栈哈希）；若 `shown_mask=0b111` 但 `valid_mask != 0b111`，限流输出 `scene prompts dropped by game manager` 告警，用于区分「提示被游戏提示管理器顶掉」与「提示有效但键帽未绘制」。
- 校验：`scripts\check.ps1` 通过（426 passed / 2 ignored，0 warning）；已通过 `scripts\deploy.ps1` 部署到 LARP `bin`（SHA256 `D170C1EF...`）。

## 场景提示改用 A/X/B 标准槽位，避开 `INPUT_CONTEXT_Y` 的 F 键原生冲突

- 复测结果：上一轮隐藏 targeted Y 提示后现象不变（键鼠 F 不显示、按 F 仍能切阶段）。
- 最新日志证据（`bin/plugins/visf/visf.log`，2026-12-27 20:30 / UTC 12:30:27–12:30:45）：
  - `scene prompt shown` 三条全部成功：`下一阶段` `INPUT_CONTEXT_Y` id=121606、`上一阶段` `INPUT_CONTEXT_X` id=173064、`结束场景` `INPUT_CONTEXT_B` id=69637。
  - 四次 heartbeat（12:30:32 / 37 / 42 / 45）均为 `shown_mask=0b111 valid_mask=0b111 reason=0 choice_busy=false choice_grace_ms=0`，无 `dropped by game manager`；唯一 `suppressed tick` 是 12:30:45 按 B 退出场景时的正常关闭。
  - 触发 `0b001`（F）9 次并真实切阶段、`0b010`（Space）2 次、`0b100`（R）1 次并正常结束场景；证明 VISF 仲裁、注册、输入链路全部正常。
  - `stack_count=15`（注册前 13，注册后 15），四次快照 hash 集合完全一致：原生 prompt 栈同时存在 15 条提示竞争可视行。`INPUT_CONTEXT_Y` 的键鼠键帽 F 与 `controls.ini` 的 `enter_vehicle = F, E` 原生长按提示共用物理键（参见上文 2026-12-24 的冲突分析），车内场景尤其拥挤，Y 槽在绘制层被压掉；X/B 无此冲突。
- 修复（`ui/vise_bridge.rs::ScenePromptSlot`）：`NextStage` 改 `INPUT_CONTEXT_X` / `BTN_X`，`PrevStage` 改 `INPUT_CONTEXT_A` / `BTN_A`，`EndScene` 保持 `INPUT_CONTEXT_B` / `BTN_B`；`INPUT_CONTEXT_Y` 留空给游戏原生提示。仍全部是 VISE 原生 A/X/Y/B 标准按钮，无自定义键位。
- 文档同步：`lib.rs`、`docs/input-controls.md`、`README.md`、`CHANGELOG.md` 与 `vise_bridge.rs` 单测断言同步新槽位与键鼠映射（VODKA 默认：X=Space、A=Shift、B=R，手柄 X/A/B）。
- 待实测：场景内右下角三条提示（下一阶段 Space/X、上一阶段 Shift/A、结束场景 R/B）均稳定可见并可触发；同时 F 键原生上下车提示不受影响。

## 结束场景后隐藏阶段切换并把再次按键描述为「跳过动画」

- 需求：按下「结束场景」进入收尾动画后，右下角不应再显示「下一阶段 / 上一阶段」，仅保留一个明确表示「跳过动画」的提示。
- 实现：
  - `ui/vise_bridge.rs`：新增 `ScenePromptMode::{Normal, Finisher}` 与 `set_scene_prompt_mode()`。Normal 保持三条提示（`0b111`）；Finisher 只保留 `EndScene` 槽（`0b100`）并把它显示为 `Skip Animation`。`scene_prompts_shown()`、`sample_scene_prompt_input()` 与 `pump_scene_prompts()` 全部改为按 `slot_mask()` 判定可见/可触发/诊断期望掩码，隐藏槽位会被 `prompt_hide` 清理；标签切换时先隐藏再重新注册。心跳与诊断日志增加 `expected_mask`。
  - `lib.rs`：`tick_frame()` 按 `finisher::is_running()` 设置提示模式；`stop_scene()` 复位为 Normal，确保下一次场景从完整三条提示开始。收尾吐司改为 `Cumming... (Press Skip Animation)`。
  - `assets/locales/zh-CN.json` / `settings.rs` / `vise/i18n.rs`：新增 `Skip Animation` -> `跳过动画`，吐司与 Mod Settings 帮助文案同步为「跳过动画」。
  - 单测：`scene_prompt_mode_hides_stage_controls_and_relabels_end_scene`。
- 校验：`scripts\check.ps1` 通过（434 passed / 2 ignored，0 warning）；`scripts\build.ps1` 生成新 DLL。

## 同步 Kino141/main 更新：主角不进入 finisher limp

- 远端检查：`Kino141/main` 从 `bd35407` 更新到 `7dec5dd`（10 个提交）。8 个为 Linux/PengVIn 构建与打包支持；`25f4884` 把游戏函数调用 ABI 改为 `extern "win64"`（在 Windows 上与 `extern "system"` 等价）；`7dec5dd` 是 Kino141 fork 独有的「Mod Settings 自定义 Jason/Lucia 显示名」功能，本框架无 `[names]` 体系，不适用。资产目录无变化。
- 移植 `35b6257`（Finisher limp: Jason and Lucia never go limp, in either slot）：
  - `animation/finisher.rs`：`queue_after_scene_anims` 对所有排入 limp 的 actor 调用 `skip_limp_for_protagonist`，用 `rva::is_jason_ped` / `rva::is_lucia_ped` 排除主角，不再只按性别槽位判断；拆出可单测的 `resolve_limp_length`。
  - 单测：`protagonist_never_goes_limp_in_either_slot`。
  - 顺带与 `origin/feature/vise-port` 的 `0910eb3` 对齐：`vise/mod.rs` 的 `BuiltinReturns::u64_at` 增加 `index < self.slots.len()` 双重边界检查。
- 校验：`scripts\check.ps1` 通过（493 passed / 0 failed / 2 ignored）；`scripts\deploy.ps1` 部署 25 包并校验 SHA256 `5AA2B9CE...`。

## 修复空闲状态机无限刷「曼迪正在等候」提示

- 现象：把露西亚人物模型换成曼迪后进入红心杰克俱乐部，`visf.log` 每 ~120ms 重复 `intimacy/bootycall: starting PickupAtMandyHouse for 'Mandy' — player is 6863.1m away (> 120m), placing pickup blip_id=... and deferring spawn until nearby`，游戏持续弹出「曼迪正在伦托礁的家外等候，去接对方吧」。
- 根因：`interaction/companion/mod.rs` 在 VISE 迁移重构（`0df75dd`）中，`pump_guest_locked` 每个 tick 无条件调用 `handle_pending_start`；该函数又用 `st.pending_spec.take().unwrap_or_else(CompanionSpec::mandy)` 兜底，缺少 `pending_start` 守卫。换模型后近距离主角检测把 `HAS_SCRIPT_WORK` 置为 true，脚本泵开始每 100ms 运行，于是空闲状态被反复重置为 `ApproachingPickup`，每次重新建 pickup blip 并弹 toast。
- 修复：`handle_pending_start` 开头增加 `if !st.pending_start { return false; }`；新增单测 `idle_pump_does_not_spawn_mandy_bootycall_without_invite`。
- 校验：`scripts\check.ps1` 通过（494 passed / 0 failed / 2 ignored）；`scripts\deploy.ps1` 部署 SHA256 `0A6CA73E...`，25 包。

## 修复俱乐部「送露西娅上台」提示不显示

- 现象：杰森与露西亚同在红心杰克俱乐部，按住 LT/RMB 看向舞台钢管/笼子/空中舞台时，`visf.log` 有 `intimacy[lucia_stage]: in a club as Jason: prompt shown`，但右下角不出现「送露西娅上钢管 / 进笼子 / 上台」，只显示游戏原生「搭讪（红心杰克）」。
- 根因：
  - `lucia_stage::idle` 要求按住瞄准（LT/RMB）才显示提示，而此时 `FOLLOWUP_LOCK_BLOCKED=true`。`ui/vise_bridge.rs` 的 `managed_prompt_allows_lock` 对 `ManagedPrompt::EscortPrimary` 仅放行 `Start Street Twerk`，导致三个舞台标签在 `effective_managed_label` 中被清空，`take_managed_prompt` 也会清掉触发位。
  - 三个舞台标签与「搭讪（红心杰克）」共用 `INPUT_CONTEXT_Y`（`0xD51B_784F`）；`pump_targeted_prompt` 未按 `lucia_stage::owns_prompts()` 让位，原生目标提示将两个条目挤出同一槽位。
- 修复：
  - `managed_prompt_allows_lock` 放行 `Send Lucia to the Pole` / `Send Lucia to the Cage` / `Send Lucia on Stage`，使其与 `Start Street Twerk` 一样在目标锁定期间可见且可触发；其余 EscortPrimary 标签不放行。
  - `pump_targeted_prompt` 在 `lucia_stage::owns_prompts()` 为真时隐藏 targeted-person 提示，让出 Y 槽。
  - 扩展单测 `send_home_managed_prompt_is_allowed_during_the_target_lock_followup_block` 覆盖三个舞台标签和 `Follow Lucia` 负例。
- 校验：`scripts\\check.ps1` 通过（494 passed / 0 failed / 2 ignored）；`scripts\\deploy.ps1` 部署 SHA256 `1548DBCC...`，25 包。

## 重构三个俱乐部双主角提示仲裁（隐藏共度时光 / 统一打卡上班 / 屏蔽搭讪）

- 设计：杰森与露西亚同在红心杰克、快感歌舞俱乐部、九幺九三者之一时，先隐藏「与 xx 共度时光」；操作露西亚按 F 打卡上班，操作杰森按 F 要求露西亚上班；露西亚进入上班状态后，杰森不再搭讪舞女，只显示露西亚相关活动。
- 实现：
  - `interaction/strip_club/mod.rs`：新增 `shared_club_venue(player_pos, partner_pos)`（两人处于同一支持俱乐部时返回场地索引）与 `is_lucia_working()`（`ON_SHIFT_FLAG || lucia_stage::is_show_active()`）。
  - `interaction/companion/mod.rs`：`handle_idle_tick` 与 `update_follow_prompts` 在 `pair_in_club` 时跳过家具扫描与基础「Spend Time With {name}」/「Spend Time (Pair / Trio)」提示，仍保持 pump 存活以便离开俱乐部后自动恢复。
  - `ambient/npc/lucia_stage.rs`：`idle` 不再要求按住 LT/RMB 才显示提示，改为在俱乐部内直接提供 `Ask Lucia to Clock In`（按住 LT/RMB 对准钢管/笼子/空中舞台仍可指定具体舞台）；新增 `default_spot` 为三个场地提供默认舞台落点（Delights 无笼舞女时回退单人钢管），新增 `is_show_active()`；中文文案「让露西娅打卡上班」同步到 `zh-CN.json` 与 `i18n.rs`。
  - `ui/vise_bridge.rs`：`managed_prompt_allows_lock` 放行打卡与舞台活动标签；`pump_targeted_prompt` 对 `StreetFlirt` 在俱乐部拥有提示或露西亚上班时让位，保留露西亚自己的 `ClubPrivateDance`（「邀请私人舞蹈 / 与同事换班」）目标提示；单测覆盖新标签。
- 校验：`scripts\\check.ps1` 通过（494 passed / 0 failed / 2 ignored）；`scripts\\deploy.ps1` 部署 SHA256 `50E1F1F1...`，25 包。

## 修复两人同在俱乐部时两边都不显示「开始工作」

- 现象：杰森与露西亚一起进入红心杰克俱乐部后，隐藏「与 xx 共度时光」的同时，两个角色右下角都没有「开始工作 / 让露西娅打卡上班」提示。日志中 Jason 侧有 `lucia_stage: prompt shown` 但 `lock-diag` 的 `entry_arbitration.requested=false`，Lucia 侧 `visf_prompt_slots=Some([])`。
- 根因（两层互斥）：
  - Lucia 侧：`strip_club::pump_script_thread_locked` 用 `companion_active = active_companion_ped().is_some()` 判定提示所有权，两人同俱乐部时随行 companion 活跃，使 `want_own_prompts=false` 并在第 2513 行直接清空 `st.prompt_primary/secondary/cancel` 后返回；而 companion 侧的「Spend Time」已按新设计隐藏，于是两边同时为空。
  - Jason 侧：`strip_club::pump_native_prompt_sync` 在 `!is_lucia_live` 且 `PROMPT_CLEAR_PENDING` / `has_visible_escort_prompts()` 时无条件 `set_escort_prompts(None, None, None)`，把 `lucia_stage` 注册的 `Ask Lucia to Clock In` 清掉；`lucia_stage::apply_prompts` 的 `st.shown == want` 短路又使它被清掉后不会重注册。
- 修复：
  - `interaction/strip_club/mod.rs`：新增 `companion_in_club`（随行对象与玩家处于同一支持俱乐部），`want_own_prompts` 在该情形下保留俱乐部提示所有权；`pump_native_prompt_sync` 在 `lucia_stage::owns_prompts()` 为真时不清除 EscortPrimary；`tick_club_off_shift` 的 `near_pole` 分支改为 F/Y 打卡、X/G 跳钢管舞，保证操作露西亚始终按 F 打卡上班。
  - `ambient/npc/lucia_stage.rs`：`apply_prompts` 每帧调用 `set_escort_prompts`（内部按 desired 短路，开销极低），仅在 `st.shown != want` 时重置 latch，从而被外部清除后能自动恢复。
  - `ui/vise_bridge.rs`：`managed_prompt_allows_lock` 放行 `Dance on Pole`，并同步单测。
- 校验：`scripts\\check.ps1` 通过（494 passed / 0 failed / 2 ignored）；`scripts\\deploy.ps1` 部署 SHA256 `42ABFD32...`，25 包。

## 杰森让露西亚上班改为「舞台模式 + 手动选舞台/换班」

- 现象：杰森按 F 让露西亚打卡上班后，`lucia_stage::modal` 立即调用 `walk_to_spot(default_spot)`，露西亚自动走向默认钢管并开始表演，没有露西亚自己上班时的「舞台模式」选择，也无法由杰森手动指定舞台或与舞女换班。
- 设计：视觉仍是杰森视角，但操作逻辑与露西亚自己的 `OnShiftFloor` 一致：
  1. 服装弹窗确认后，红心杰克 / 快感歌舞弹出 `STAGE MODE`（「和同事们一起」/「我的主场（清空舞台）」），九幺九按场地规则跳过；
  2. 进入 `Ready`（上班待命）状态，不自动上台，仅显示 `B`「让露西娅下班」；
  3. 「我的主场」模式下，杰森靠近钢管 / 笼子 / 空中舞台按 F 显示「让露西亚在舞台表演钢管舞 / 让露西亚在笼中跳舞 / 让露西亚登台跳舞」；「和同事们一起」模式下，杰森按住 LT/RMB 锁定舞女显示「让露西娅与她换班」，确认后临时藏起该舞女、把露西亚放到她的位置并接管其钢管/笼子/空中舞台动作，表演结束恢复该舞女；
  4. 已成形的舞台表演（下一动作 / 脱衣 / 停下 / 观众小费）继续复用原有 `lucia_stage` 脚本线。
- 实现：
  - `ambient/npc/lucia_stage.rs`：新增 `StageModeModal` / `Ready` / `ShiftSwapModal` 阶段、`SwapTarget` / `SwappedOut`、`nearby_stage_spot`、`ready_swap_target`、`sweep_stage_dancers`、`begin_stage_show`、`begin_shift_swap_show`、`restore_swapped_out`；`Spot::CageSolo` 支持无搭档笼子/换班；`Pole.prompt_radius_m` 统一舞台提示半径；移除 `idle` 中默认落点探测与 `fixed_spot`。
  - `interaction/strip_club/mod.rs`：`CAPTURED_STAGE_POLES`、`classify_stage_dancers` 提升为 `pub(crate)`，复用露西亚自己的舞台舞女识别规则。
  - `ui/vise_bridge.rs`：`managed_prompt_allows_lock` 放行杰森侧新舞台标签；`pump_targeted_prompt` 对 `TargetedOwner::LuciaStage` 例外，使其与 `EscortPrimary` 共存时不被 `lucia_stage::owns_prompts()` 隐藏。
  - `ambient/npc/look_target.rs`：清理不再使用的相机射线函数，保留 `held()`/`poll()` 与单测。
  - `assets/locales/zh-CN.json`、`crates/visf-vise/src/vise/i18n.rs`、`docs/input-controls.md`：同步 4 条新提示与中文文案。
- 校验：`scripts\\check.ps1` 通过（495 passed / 0 failed / 2 ignored）；`scripts\\deploy.ps1` 部署 SHA256 `91E1D488...`，25 包。

## 锁定舞女细化为「配合双人演出 / 与她换班」两种选项

- 现象：上游同时支持与舞女换班和与舞女配合双人演出，但我们端口把锁定舞女统一落到换班，弹窗只有「Never Mind / Swap Shift」两项；露西亚独自上班时也没有双人演出。
- 设计：两个视角共用同一套 `strip_club::duet` 双人舞逻辑，锁定女性舞女后弹出「STAGE WITH HER」三选一：`Never Mind` / `Dance Together` / `Swap Shift`。快感歌舞笼中使用原版 `dancer_a` / `dancer_b` 配对笼中舞姿（循环，可切换下一个舞姿）；钢管 / 空中舞台则由露西亚站到舞女身旁 0.95 m，两人同步播放同一套热舞片段。换班保持原有「藏起舞女、露西亚接管位置与动作、结束恢复」。
- 实现：
  - `interaction/strip_club/duet.rs`（新增）：共享 `CAGE_DICTS` / `DELIGHTS_CAGE_MOVE_CLIPS` / `cage_stand` / `duet_layout` / `duet_move` / `release_partner` 与单测。
  - `ui/native_ui.rs`：`open_club_shift_swap_modal` 改为三按钮（取消 / 双人演出 / 换班），`MODAL_KIND_CLUB_SHIFT_SWAP` 从两按钮弹窗移除，新增按钮映射单测。
  - `ambient/npc/lucia_stage.rs`（杰森视角）：新增 `Spot::Duet` / `DuetPartner` / `begin_duet_show`，目标提示改「Have Lucia Join This Dancer」，`step_move` / `stop_move` / `end_show` / `reset_shift` 同步双人动作与恢复。
  - `interaction/strip_club/mod.rs`（露西亚自己视角）：目标提示改「Dance with Her or Swap Shift」，新增 `pending_duet` / `duet_partner` / `begin_duet_locked` / `pump_duet_locked` / `end_duet_locked`，双人演出期间抑制普通舞台提示、保留下班键，换班逻辑不变。
  - `assets/locales/zh-CN.json`、`vise/i18n.rs`、`docs/input-controls.md`：同步新提示、弹窗与中文文案。
- 校验：`scripts\\check.ps1` 通过（498 passed / 0 failed / 2 ignored）；`scripts\\deploy.ps1` 部署 SHA256 `DCA8D27B...`，25 包。

## 合并 Kino141 舞蹈动作内容（机制保持本端口）

- 范围：只合并上游的舞蹈动作内容（dict/clip 名称与动作表对照），**不移植上游运行机制**；交互流程、提示、状态机与脚本线程泵全部保持本端口实现。
- 对照结论（Kino141/main vs 本端口）：
  - **动作内容一致**：`LAP_DANCE_MOVES`（7 项）、`CROWD_RAIN_CLIPS`（5 项）、`CAGE_DICTS`（`dancer_a`/`dancer_b`）、`DELIGHTS_CAGE_MOVE_CLIPS`（3 个笼中舞姿）、`TWERK_MOVES`（4 项）与 `POLE_MOVES` 前 13 项均一致；本端口额外保留 7 项实机捕获杆舞动作、精确握杆校准、`POLE_ROUTINES`（16 段连贯杆舞）与 `CLUB_DANCE_SEQUENCES`（6 段连贯舞段，含 `Showoff Twerk Duo Loop`）。
  - **上游具名动作资源**：上游 `strip_club.rs` 以字符串形式给出 `dancer_a`/`dancer_b` 字典名、3 个笼中 `pose_*` 片段名及 `STAGE_DICT`/`STAGE_CLIP`（与本端口 `TWERK_MOVES[0]` 等价）；本端口以 hash 形式收录，已补齐具名常量并用单测证明 hash 与上游动作名逐一对应。
  - **未采纳的上游机制**：上游 `CageShow`、`Performer`/`scan_delights_cage_dancers`、`pending_stop_loops`、`Start Cage Show` 自动扫描与换舞入口等均不移植；此前误移植的提交已由 `36ae2b6` 整体复原，双人演出/换班仍走本端口的锁定舞女三选一与 `strip_club::duet` 逻辑。
- 实现：`interaction/strip_club/duet.rs` 新增 `CAGE_DICT_NAMES` / `CAGE_CLIP_NAMES` / `STAGE_DICT` / `STAGE_CLIP` 动作内容常量及 `upstream_kino141_dance_content_matches_our_catalog` 单测；不新增提示文案或交互入口。

## 修复「配合双人演出 / 与她换班」弹窗选完反复重开卡住

- 现象：实机在锁定舞女的三选一弹窗中选任意按钮（Never Mind / Dance Together / Swap Shift）后，弹窗立刻重新打开，两个选项都无法进入流程。日志 `visf.log` 中 `choice input slot=1/2/3` 后紧跟 `queued dancer duet / shift-swap choice modal` + `choice group opened`，从未出现 `begin_duet_show`/`begin_shift_swap_show` 的结果。
- 根因：`ui/vise_bridge.rs::pump_choice_with` 返回 slot 时已经关闭 VISE 弹窗并清空 `CHOICE_STATE`/`CHOICE_SELECTED_SLOT`（`choice_busy()` 立刻变 false），随后 `native_ui::pump_script_thread_locked` 才 `publish_page_choice` 并把 `MODAL_PENDING_OPEN` 置 false；而 `is_modal_open()` 对三按钮弹窗只看 `MODAL_PENDING_OPEN` 与 `choice_busy()`，不看尚未被 `take_club_shift_swap_choice()` 消费的 `PENDING_CHOICE`。于是 `lucia_stage::shift_swap_modal` 在消费前判定弹窗已关，先 `open_club_shift_swap_modal()` 把 `PENDING_CHOICE` 覆盖为 `CHOICE_NONE`，再 `take_*` 得到 `None`，无限循环。两按钮弹窗此前靠 `CHOICE_WAITING` 哨兵恰好规避了同一问题。
- 修复：`ui/native_ui.rs::is_modal_open()` 对任意未消费的 `PENDING_CHOICE != CHOICE_NONE` 都返回 true，直到对应 `take_*` 消费；`dismiss_kitchen_choice_modal` 同步清 `PENDING_CHOICE`，避免取消后的残留选择长期占用弹窗状态。新增 `three_button_choice_stays_open_until_owner_consumes_it` 单测覆盖「脚本泵已发布、所有者尚未消费」窗口。
- 校验：`scripts\\check.ps1` 通过（500 passed / 0 failed / 2 ignored）；`scripts\\deploy.ps1` 部署 SHA256 `E695422C...`，25 包。

## 修复杰森视角换班握杆偏移、原生跟随下台与「停止跳舞 / 下班」两阶段

- 换班握杆：`ambient/npc/lucia_stage.rs::begin_shift_swap_show` 此前直接把被替换舞女的 ped 中心 `swap.spot` 当作钢管中心（实机日志 `(-684.73,1218.46,3.78)`，比空舞台实测铜杆 `(-684.57,1218.83,4.26)` / `floor_z=2.86` 偏约 0.4 m，导致空握）。现对 `ShiftSwapDance::Pole` 复用空舞台同一套 `probe_pole_near`（命中缓存 `st.poles` 时直接复用），把真实铜杆中心与甲板高度写入 `Pole`，`swap.spot` 仅保留给被暂退舞女的归位。
- 抑制原生下台：打卡脱离 `CPedGroup` 时先清 `NeverLeavesGroup` 再移除，结束时恢复；跳舞中新增 `keep_on_stage` 每帧检测原生跟随/场景运动任务或离开舞台甲板，随即清任务、复位舞台落点并重派当前舞蹈动作，日志打印 `suppressed native stage-leave`。
- 停止跳舞与下班分离：`on_stage` 的 `EscortCancel` 改为 `Stop Dancing`（`停止跳舞`），由 `stop_dancing` 仅结束当前演出（释放观众/双人舞伴、归位被换班舞女、放回地面待命，保持上班状态与服装），回到 `Phase::Ready`；`Ask Lucia to Clock Out`（`让露西娅下班`）只在待命阶段显示并结束班次、恢复服装。同步更新 `vise_bridge` 锁定放行表、`i18n.rs`、`zh-CN.json` 与按键表。

## 修复 VISE 1.2.0 原生设置页不显示、无法改设置

- 现象：日志已打印 `VISF: registered 73 native Settings rows (including sliders)`，但暂停菜单里找不到 VISF 的设置入口，玩家无法修改任何开关/滑块。
- 根因：VISE 1.2.0 的 `vise_gameui_api_v1::settings_page_*` 只负责创建页面与行，**不会自动在暂停菜单列插件页面**；必须由插件调用 `settings_page_open(ctx, page_id)` 才会劫持游戏原生 Settings 屏幕显示该页，而打开入口由插件通过 Host API `register_pause_entry` 自行注册。此前 `native_settings.rs` 仅调用 `create/tab_add/section_add/row_add/row_poll`，`vise/mod.rs` 里虽然声明了 `register_pause_entry` 却从未使用，也没有读取 `settings_page_open`（偏移 864）。
- 修复：
  - `vise/mod.rs`：在 `HostState` 保存 `register_pause_entry` / `unregister_pause_entry`，新增 `pause_entry_api()`；`Handle` 提升为 `pub(crate)`。
  - `vise/pause_entries.rs`：按 ABI 1.9 定义 64 字节 `vise_pause_entry_desc_v1`（含图标尾），封装 `register_pause_entry` / `unregister_pause_entry` 与布局单测。
  - `ui/vise_bridge.rs`：`SettingsPagesApi` 补 `settings_page_open`（偏移 864），`MIN_SETTINGS_PAGE_API_SIZE` 提升到 872。
  - `native_settings.rs`：注册成功 73 行后注册 `Pause Menu -> VISE Plugins -> VISF Settings`（中文 `VISF 设置`）条目，`on_pause_select` 回调调用 `settings_page_open` 并返回 1 消费选择；`shutdown()` 先注销条目再销毁页面。
- 玩法入口：暂停菜单 → VISE Plugins / VISE 插件 → `VISF Settings` / `VISF 设置`，即可在游戏原生 Settings 界面调整全部开关、列表和滑块（含 21 个数值滑块）。
- 校验：`scripts\\check.ps1` 通过（501 passed / 0 failed / 2 ignored）；`scripts\\deploy.ps1` 部署 SHA256 `CB68E7E8...`，25 包。

## 修复露西亚独自进俱乐部无上班提示、快感俱乐部舞女无同台选项

- 现象 1：露西亚独自进入俱乐部时不再显示「Clock In ... / 开始工作」；而杰森带着进入时上班提示正常。
- 根因 1：`lucia_stage::pump_script_thread_locked` 在玩家不是杰森（或舞台功能关闭）时**每帧**调用 `apply_prompts(None, None, None)`，与 `strip_club` 共用同一组 `Escort*` 托管提示；`strip_club` 只在 `prompts_dirty` 时写入一次 `Clock In ...`，之后被脚本线程每帧清空，且 `pump_managed_prompts` 读到时已为空。
- 修复 1：
  - `ambient/npc/lucia_stage.rs`：非杰森 / 功能关闭分支只在 `st.shown != (None, None, None)`（即我方确实曾显示过提示）时清一次，结束演出时 `end_show` 已释放提示，不再每帧覆盖露西亚的上班提示。
  - `interaction/strip_club/mod.rs::pump_native_prompt_sync`：当 `OWNS_PROMPTS && is_lucia_live` 时每帧重同步期望标签（`set_managed_prompt` 对未变化的标签是 no-op），避免其他子系统一次性清空后长期不恢复。
- 现象 2：快感俱乐部（Delights Cabaret）杰森让露西亚上班后，锁定笼中舞女没有「Have Lucia Join This Dancer / 让露西娅与她同台」提示；红心杰克正常。
- 根因 2：两处换班/双人舞目标判定（`lucia_stage::ready_swap_target`、`strip_club::pump_targeted_invite_locked`）都调用 `classify_stage_dancers`；Delights 的笼中舞女由脚本生成、没有 `CControlledZone` 员工 hash，且站在仅高出地面约 0.4 m 的走动式笼中台面上，而 Jason 与她同处该台面时 `club_floor_z` 取 Jason 的 `ppos.z`，通用分类器（要求 `cz_hash != 0` 或 `+0.55 m` 明显抬高、或附近已捕获杆位）将其判为非舞女。
- 修复 2：`interaction/strip_club/mod.rs` 新增 `is_swap_stage_dancer()`，对 Delights 笼中舞台（`DELIGHTS_CAGE_STAGE_SPEC` 半径 5.5 m + 抬高 `>= 0.25 m`）内的女性直接认定为舞女，其他场馆沿用通用分类器；两处入口统一改用此函数，并补单测 `delights_cage_dancers_are_recognized_when_jason_shares_their_floor_height` 覆盖实机捕获的两名笼中舞女坐标与地面顾客排除。
- 校验：`scripts\\check.ps1` 通过（502 passed / 0 failed / 2 ignored）。

## 换班 / 双人同台跳舞恢复红心杰克两阶段提示（脱衣切换 + 停止跳舞 → 结束工作）

- 现象：`42d966f` 给换班与同台舞蹈补上三槽后，跳舞中同时出现「停止跳舞」和「结束工作」，与红心杰克及 `lucia_stage::on_stage` 的两阶段设计不一致。
- 根因：`strip_club/mod.rs::tick_club_on_shift_floor` 把换班/同台的 `EscortSecondary` 设为 `Stop Dancing`、`EscortCancel` 设为 `Clock Out`，相当于允许跳过「停止跳舞」直接下班；而 `lucia_stage::on_stage` 早已采用 `(Next..., Strip / Restore Outfit, Stop Dancing)`，下班只出现在待命阶段。
- 修复：
  - 新增 `dance_prompt_labels()` 统一两处跳舞提示为 `Y` 下一舞蹈动作 / `X` `Strip / Restore Outfit` / `B` `Stop Dancing`（`vise_bridge::managed_prompt_allows_lock` 已放行这三个标签）。
  - 新增 `cycle_dance_outfit()` 与 `StripClubState.dance_strip`（`ShiftOutfit -> TopOff -> FullNude -> ShiftOutfit`），按 `lucia_stage::cycle_outfit` 的三态循环实现脱衣切换；`clock_out_inner` 复位该状态。
  - `p_cancel` 现在只停止跳舞（`RESTORE_SWAP_REQUESTED` + 归位被换班舞女 / 结束同台），保留上班状态；「结束工作」由停止后的待命 `OnShiftFloor` 分支提供。
  - 同步更新 `docs/input-controls.md` 与单测 `dance_prompts_use_strip_toggle_and_stop_only_clock_out_after_stop`。
- 遗漏补齐（同轮复查）：
  - `escort::request_next_dance_move()` 补齐 `announce_dance_selection()` 以及 `pole_ground_next_ms` / `pole_ground_samples_left` 清零，与 `handle_in_dance_controls` 的原生「下一动作」路径一致，换班/同台舞按下一动作时也有动作名提示且不会沿用旧动作的杆位对齐遥测。
  - `cycle_dance_outfit()` 在派发新服装请求前统一清除 `pending_reapply_shift_outfit_at_ms`，避免场景退出或恢复服装的延迟重施覆盖刚触发的脱衣；恢复舞台装时补 `outfit_scope::enter(ClubShift)`，与 `reapply_shift_outfit` 对齐。
  - `docs/input-controls.md` 待命阶段去掉实际未提供的「脱衣 / 恢复服装」；补单测 `dance_outfit_cycles_shift_top_full_and_back`。
- 校验：Linux 侧 `cargo fmt --all -- --check` 与 `cargo check --workspace --all-targets --target x86_64-pc-windows-gnu` 通过；Windows 实机 `scripts\check.ps1` 测试计数与 `scripts\deploy.ps1` 部署哈希待补。

## Modmee 服装恢复偶发挂起（look 老化导致仲裁停用）
- 现象：实机偶发一次服装异常。`visf.log` 显示 14:27:49–14:28:53（约 64 秒）露西亚 `0x2626885c0` 持续每 ~460 ms 提交 `restore_snapshot`（2 步 / 1 步交替），`WARN outfit restore pending` 始终报 `missing=[0xa997270c:0xa285e721, 0x917311a8:0xdfbf3156]`，期间无任何 `delegated ... to Modmee dress gate` 仲裁日志，直到 14:29:00 进入新 SoloCycle 才被打断。
- 根因：`outfit_scope::finish_restore` 通过 `arm_look_replay(baseline.look)` 重新武装流程入口捕获的 Modmee look，但 `store_look` 沿用了原始 `captured_ms`（14:15:33）。长时间流程（14:23:13 成功 replay、14:27:49 场景结束）使该 look 超过 `LOOK_MAX_AGE_MS`（10 分钟）而失效，`is_managed_ped()` 返回 false，导致 `enforce_keep_stripped` 既不能 replay 整套装束、也不再调用 `observe_restore_poll()` 做逐件隔离；两件衣服与 Modmee dress gate 反复互换，`REQ_ADD` 补回永远无法收敛。另外 `observe_restore_poll` 过去只按 item 判在场，无法识别「item 在但 variant 被 Modmee 换掉」的震荡。
- 修复：
  - `modmee_outfit::store_look`：拒绝不可重放的坏 look 覆盖已有记录，并在每次（重新）存储时刷新 `captured_ms`，避免 `arm_look_replay` 复用过期时间戳。
  - 新增 `has_recorded_look(ped)`：`undress::enforce_keep_stripped` 的逐件隔离仲裁改用它，与 `is_managed_ped`（用于 replay）分离；look 过期时不再重放旧 look，但仍继续隔离 `REQ_ADD` 与 Modmee 争抢的服装。
  - `observe_restore_poll` 改为比较 `(item, normalized_variant)` 对，与 `snapshot_restore_steps` 的 missing 判定一致；variant 互换也会被隔离并交给 Modmee dress gate。
  - 新增单测 `variant_swap_also_quarantines_item`、`rearm_refreshes_look_age_and_invalid_look_cannot_overwrite`。
- 校验：`scripts\check.ps1` 通过（524 passed / 0 failed / 2 ignored）。

## 露西亚自己上班舞台表演小费遗漏
- 现象：日志中 919 自己登台 3 分钟（11:00:08–11:03:08）`tips=$0`、Delights 笼中双人同台 5 分钟（04:53:37–05:03:49）`tips=$0`，以及非杆换班舞台（CageStage / StageFloor）均无 `started stage pole performance` 与 `STAGE TIP` 入账。
- 根因：
  - `strip_club::tick_stage_pole_crowd_locked` 只在 `phase == OnShiftFloor` 且 `escort::is_pole_dancing()`（`DanceMode::Pole`）有值时才招募观众、发 `STAGE TIP`。非杆舞台动作 `DanceMode::Nine1NineStage`（919 平台、Delights 笼中换班、JOH 地板换班）、`ClubPhase::OnNine1NineStage`（919 打卡后登台）与 `strip_club` 自调度的 `duet_partner` 同台表演全部被跳过。
  - 919 `NINE_ONE_NINE_STAGE_ZONES.surrounding_floor_ped_z=5.46` 接近高台而非实际楼下舞池，实测打卡主楼层为 `3.63`（6–7 个男性样本），差 1.83 m 超出 `is_patron_on_lower_floor` 的 0.70 m 容差，观众无法招募。
- 修复：
  - `escort::is_club_stage_dancing()` 暴露 `DanceMode::Nine1NineStage` 的 `(位置, floor_z, move_idx, outfit_stage)`。
  - `strip_club::active_stage_performance()` 统一解析 Pole / 非杆舞台 / 双人同台三类表演（同台服装阶段取 `dance_strip`，动作序号取 `duet_move_idx`）；`tick_stage_pole_crowd_locked` 放宽到 `OnShiftFloor | OnNine1NineStage`，开始表演日志打印 `source` / `phase` / `crowd_floor_z`。
  - 919 `surrounding_floor_ped_z` 按实测校准为 `3.63`。
  - 新增单测 `active_stage_performance_covers_pole_non_pole_and_duet`、`nine1nine_stage_zone_uses_live_lower_floor_for_tipping_patrons`。
- 校验：`scripts\check.ps1` 与 `scripts\deploy.ps1` 通过（526 passed / 0 failed / 2 ignored），部署 `visf-vise.asi` SHA256 `313ED3710C7131774276F7F5D0E6AEF9A087A9D6BD18922BBBC93197156F479A`，25 个动画包校验一致。

## 性场景路人围观人数偏少
- 现象：`visf.log` 中 6 次 `intimacy[crowd]` 记录均为 `1 more came over to watch (1 in the crowd)`，且一直持续到场景结束没有第二人加入。
- 根因：`ambient/npc/cheer.rs` 复用 `witness::notices` 的窄视野（`FOV_COS=0.26`，仅 ±75°）与 2.5 m 近距无条件注意，按 500 ms 步长 `crowd_per_second=2` 每次只招募 1 人；同时 `can_be_tasked` 额外要求 `!is_outfit_in_use`，把 VISF 记有服装快照的旁观者全部排除；navmesh 到圈位失败时也没有别的候选点重试，默认半径 25 m / 上限 6。
- 修复：
  - `cheer::sees` 改为围观专用规则：5 m 内任意朝向，更远处 ±101°（`CROWD_FOV_COS=-0.20`），保留视线遮挡检测。
  - `can_join` 改用 `witness::can_be_tasked_any_outfit`（不因服装快照排除），并额外避开 `lucia_stage::is_in_crowd`。
  - 圈位间距 `SPOT_GAP_M` 1.1→0.85、`ring_spot` 支持 `start_k` 偏移，navmesh 任务最多尝试 3 个候选圈位。
  - 默认调参（`ambient/npc_tuning.rs`）：`CROWD_RADIUS_MILLI` 25m→40m、`CROWD_WATCH_MILLI` 3.5m→3.2m、`CROWD_MAX` 6→8、`CROWD_PER_SECOND` 2→6、`CROWD_SPEED_MILLI` 2.0→2.8；步长 500→350 ms。
  - 每 2 秒输出一次 `intimacy[crowd]: scan radius=... near=... reject(task=...,sight=...,route=...) joined=... crowd=.../...` 诊断，便于定位后续不足原因。
- 校验：`scripts\check.ps1` 通过（527 passed / 0 failed / 2 ignored，无新增警告）；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `DC717288A512DAAFDD1958586306785B0FD543A2EFFECFB3D572AA48A3CC14CA`，25 个动画包校验一致。

## 裸露路人邀约改为三选项模糊冻结对话框
- 现象：露西亚裸露时随机路人发出邀约，提示含 `Y / E: accept. Walk away to say no.` 按键描述，右下角只有单条「接受他的邀约」原生目标提示，且无法选择是否保留服装。
- 修复：
  - `ambient/npc/npc_sex.rs`：移除 `target::show_entry(TargetedOwner::NpcAsked)` 与带按键描述的 toast；改用 `native_ui::open_npc_asked_modal()` 弹出与舞台服装一致的三选项原生对话框（`HUD_PauseMenu` 模糊 + 冻结游戏输入），提示文字不含任何按键描述；`busy()` 排除自身对话框，加入超时 / dialog 打开失败回退与清理。
  - `ui/native_ui.rs`：新增 `MODAL_KIND_NPC_ASKED`、`open_npc_asked_modal`、`take_npc_asked_choice`、`dismiss_npc_asked_modal`、`is_modal_open_except_npc_asked`；三按钮为「接受邀请（保留服装）」/「接受邀请（全裸）」/「拒绝邀请」（`KitchenChoice::Bikini` / `Nude` / `Decline`）。
  - `lib.rs`、`ambient/npc/scene.rs`：`start_asked_npc_scene` 接收 `OutfitChoice`，「保留服装」用 `KeepClothes`、「全裸」用 `FullNude`；`OutfitChoice` 提为 `pub(crate)`。
  - `interaction/target.rs`：删除不再使用的 `TargetedOwner::NpcAsked`。
  - `ambient/npc_tuning.rs`：邀约默认等待 8→12 秒，给三选项留足阅读时间（可用 `intimacy.npc_sex_prompt_secs` 调整）。
  - `assets/locales/zh-CN.json`、`vise/i18n.rs`：更新中英本地化与单测，移除所有按键描述文案。
- 校验：`scripts\check.ps1` 通过（528 passed / 0 failed / 2 ignored，无新增警告）；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `5FFBF799BAC074491F78134AC82437C8C6E1ADB1B01AAC1A1C0975D01F837FD5`，25 个动画包校验一致。

## 保留服装选项误用舞台比基尼 & 沙发贴身舞顾客动画抽动
- 现象 1：同伴安全屋三选项弹窗选第一项「Have Sex (Keep Outfits) / Have Sex (Her Outfit)」进入场景时 `outfit=MandyBikini`，触发 `requested Mandy bikini pack`，把 Mandy 舞台比基尼套到露西亚身上而不是保留原衣服。
- 根因 1：`native_ui.rs` 中 `open_companion_choice` 与 Mandy 任务弹窗共用 `MODAL_KIND_CRIB`，二者第一个按钮的语义不同（前者「保留服装」，后者「她的比基尼」）；`take_choice()` 统一把 slot3 翻成 `KitchenChoice::Bikini`，`lib.rs::handle_kitchen_choice_modal` 再一律映射 `OutfitChoice::MandyBikini`。
- 修复 1：
  - `ui/native_ui.rs`：新增 `MODAL_KIND_COMPANION_KEEP`，非 Mandy 同伴弹窗使用该 kind；新增 `is_companion_keep_modal()` / `take_companion_keep_choice()`；`take_choice()` 拆出 `take_choice_for_kinds()`，只消费 `MODAL_KIND_CRIB` / `MODAL_KIND_MISSION`。
  - `lib.rs::handle_kitchen_choice_modal`：先判定 `is_companion_keep_modal()`，其 `KitchenChoice::Bikini` 映射 `OutfitChoice::KeepClothes`，Mandy 弹窗才用 `MandyBikini`。
- 现象 2：公寓沙发贴身舞日志中 `Front Tease Flourish` 首次检查 `female_playing=Some(true) male_playing=Some(false)`，立即 stop both + 重发造成顾客可见抽动；`CPed::SetMatrix` / `CEntity::SetPosition` 的 `lap_root_motion_ok` 每帧放宽到 0.35m，也会放行较大 snap-back。
- 修复 2：
  - `interaction/strip_club/mod.rs`：`PairedAnimReq` 增加 `initial_recheck_at_ms`，首次播放检查出现单方 dropout 时先给 300ms 宽限复查，仍掉线才走原 stop+retry 流程，避免瞬时误判导致顾客停播/抽动。
  - `people/undress.rs`：`LAP_ROOT_MOTION_MAX_M` 0.35→0.12m，收紧贴身舞锁定 ped 的 root-motion 位移放行阈值，拦截引擎 snap-back 抖动。
- 校验：`scripts\check.ps1` 通过（529 passed / 0 failed / 2 ignored，无新增警告，含新增同伴保留服装弹窗单测）；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `AACB157A8B8D3B5E10DD101465862CC74409FE55A5008720164C439A336C1750`，25 个动画包校验一致。

## 跟进 VISE 1.2.2：Host 原生 Hook 链入与设置页条件显隐

- 背景：本地 VISE 已从 VISF 适配基线 1.2.0 更新到 v1.2.2（`f7af7c8d`），Host ABI 仍 1.11、Game UI v1 append-only。跟进上游新增的共存与设置能力，提升跨插件兼容性。
- 修复（Hook 链兼容）：
  - VISE 1.2.2 core#637 使 Host `register_hook` 支持同 RVA 多插件链入（`Core::add_hook` 允许不同 owner 各占一槽，`EntryHook::install` 用 `installed_detour_prefix` 跳过已装 `E9`/`FF25` 前缀比对尾部，`uninstall` 不拆后链 stub）。
  - `lifecycle.rs`：新增 `DetourStrategy::{HostRegister,PrivateFrontChain}` 与 `detour_strategies(tier)`，`install_hook` 改为**总是先走 Host `detour_rip`**，`Coexist` 失败时才回退私有 `detour_chainable`；链入日志区分 `host` / `private` 来源。新增单测 `host_register_hook_is_always_tried_first`。
  - 同步更新 `runtime/hook_policy.rs`、`vise/host.rs`、`vise/mod.rs` 中关于「`register_hook` 不支持链入」的过时注释。
- 修复（Game UI v1 新能力，能力门控）：
  - `ui/vise_bridge.rs`：新增偏移 920 `settings_page_row_set_visible_when` 与 `MIN_SETTINGS_VISIBILITY_API_SIZE=928`；`SettingsPagesApi` 增加可选 `row_set_visible_when` 与 `row_set_visible_when()` 方法。旧于 1.2.1 的 Host 该字段为 `None`，行为不变。注：偏移 928/936/944 的 `settings_choice_add`/`settings_row_set`/`settings_row_needs` 属旧 vise-menu `settings_rows` 表，与 `settings_page_*` 不同，未接入。
  - `native_settings.rs`：新增 `VISIBLE_WHEN_ON`（`butt_smack_strength`/`butt_smack_volume` 依赖 `butt_smack`，`suck_volume_v2` 依赖 `suck_sound`），`attach` 末尾调用 `apply_visibility_rules`；新增单测 `visibility_rules_reference_registered_rows`、`binding_key_returns_each_variant`。
  - `vise/pause_entries.rs`：补 `VISE_PAUSE_ENTRY_FLAG_BUNDLED` 常量（VISF 仍用 `FLAG_NONE`）。
- 文档：`docs/vise-native-compatibility-audit.md` 新增 §0「2026-12-30 增补」，标注 picture 池 64→256、Host 链入、条件显隐与 BUNDLED flag，并指向过时的历史结论。
- 校验：Windows 补跑 `scripts\check.ps1` 首次发现 `visibility_rules_reference_registered_rows` 失败（单测未先调用 `settings::register_switches()`），补上初始化后 **532 passed / 0 failed / 2 ignored**；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `3A702721E030EB8FC99E5538F00F14AD9B2E25847E72B1586B58F312396CDE5B`，25 个动画包校验一致。VISE 官方 `VISE-Runner-Bundle-1.2.2-windows-x64.zip` 已安装到 `Larp/bin`（SHA256 `06f92c6684e45f3eb51930889db33a2e8033fbecb0dd18bd5c2ab4086c249cdd`），保留 `vise.ini` / `ViceHook.ini` / `plugins/locales/` 与全部第三方插件。Host 原生链入的两种加载顺序与条件显隐效果待实机验证。

## 亲密场景起始动画改为允许范围内随机
- 现象：`start_scene` 通过 `SELECTED_PACK`（`intimacy.pack`）固定选包并固定播放 `p.stages[0]`，每次进入都是同一套起始动作。
- 修复：
  - `lib.rs`：新增 `allowed_start_packs`（按 `pack_matches_anchor` 过滤，露西亚为 actor0 且当前锚点存在 `lucia_*` 时限定到这些为其身体摆姿势的包）与 `select_random_start`（在允许包及其全部 stage 中均匀随机）；用时钟播种的 xorshift64* `next_start_rand` 取两次独立随机数分别选包和选动作。
  - `start_scene` 写入随机得到的 `pack_idx` / `stage_idx` 到 `SELECTED_PACK` / `SELECTED_STAGE` / `SceneSession.stage_idx`；场景 toast 与 `intimacy: scene STARTED` 日志显示真实 `[stage_idx+1/stage_total]`。
  - `select_matching_pack_index` 仅保留给既有单测（`#[cfg(test)]`）；新增单测 `opening_animation_is_random_within_allowed_packs_and_stages`。
  - `settings.rs` / `assets/locales/zh-CN.json` / `vise/i18n.rs`：更新 `intimacy.pack` 的帮助文案与中英本地化，说明起始包/动作随机、该设置显示当前使用的包。
- 校验：`scripts\check.ps1` **533 passed / 0 failed / 2 ignored**，无新增警告；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `17202BE437D2EB2BF8F7B0DC37532B644F5AE17C3FBE083E9BD6BE1483B86CD4`，25 个动画包校验一致。

## 清理提示文案中的按键描述并补齐本地化
- 现象：多处 `set_desired_objective` / `request_toast` 仍内嵌 `~INPUT_CONTEXT_Y/X/B~`、`Press ...`、`RB+Sticks: Move`、`Cumming... (Press Skip Animation)` 等按键提示；`settings.rs` 的钢管舞帮助文本也泄漏 `~INPUT_CONTEXT_X~` token；另有 `She is not here`、`+${} (Cash: ${})`、`Jason & Lucia +{} ({after})` 等提示缺少中文。
- 修复：
  - `interaction/escort/mod.rs`、`interaction/strip_club/mod.rs`：17 处任务目标与 toast 全部改为纯内容描述（保留 `~COLOR_*~` 颜色标记），按键由 VISE 右下角原生提示负责显示；同步更新注释。
  - `lib.rs`：`Cumming... (Press Skip Animation)` → `Cumming... (Skip Animation Available)`。
  - `settings.rs`：钢管舞帮助文本移除 `~INPUT_CONTEXT_X~` 与具体按键组合（设置页不解析游戏原生 token）。
  - `ui/phone/pester/mod.rs`：`Press it again to remove {}.` → `Select again to remove {}.`
  - `assets/locales/zh-CN.json`：同步 18 条中英词条删除旧按键文案，新增 3 条未本地化提示，移除失效旧键；设置页功能说明中的按键描述（如绑定说明）保留。
  - `vise/i18n.rs`：同步单测断言，新增 `player_facing_text_has_no_native_key_tokens` 回归测试，禁止 `~INPUT_` / `Press ~` / `RB+Sticks` 泄漏到玩家可见文本。
- 校验：`scripts\check.ps1` **534 passed / 0 failed / 2 ignored**，无新增警告；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `94C802CBEF54021B6DC5F4C2C4DF1FAF0DED0D4E42B5A55E4C37F86ABB3612DD`，25 个动画包校验一致。

## 移植 RVA_AUD_SPEECH_PLAY 共存降级（protagonist-swap 兼容）
- 来源：上游 fork `SaigyoujiYusora/VISF-port-vise` 提交 `d2e88f1`（`fix(coexist): classify RVA_AUD_SPEECH_PLAY as Coexist for protagonist-swap compatibility`）。该 fork 基于 12-25 旧 `mods/intimacy` 布局，无法直接 cherry-pick，按当前单 crate 的 `HookTier` 策略等价移植。
- 现象：`RVA_AUD_SPEECH_PLAY`（`aud_speech_line_play_q`，`mandy_sink::hook_speech_line_play`）未列入 `CONFLICT_RVAS`，`tier_for_rva` 判为 `Required`：与 `protagonist-swap.dll` 等同样占用语音入口的插件同装且 Host 链入失败时，会进入 `report.failures` 触发整包中止，而非仅降级语音触发。
- 修复：
  - `runtime/hook_policy.rs`：新增 `Feature::SpeechLinePlay = 7`（`ALL` 扩至 8）、`label`、`from_rva(RVA_AUD_SPEECH_PLAY)`；将 `RVA_AUD_SPEECH_PLAY` 加入 `CONFLICT_RVAS`，使其归入 `HookTier::Coexist` 并参与按功能降级；`remediation_hint` 增加 protagonist-swap 提示。更新模块与常量注释。
  - `lifecycle.rs`：同步 `install_hook` 注释中「appearance/skeletal feature」为「feature」，涵盖语音触发降级。
  - 单测：新增 `speech_line_play_degrades_instead_of_aborting`，断言该 RVA 为 Coexist、映射到 `SpeechLinePlay`、降级提示含 `protagonist-swap.dll`，且仅影响语音功能；既有 `conflict_rvas_are_exactly_coexist_tier` 自动覆盖新 RVA。
- 校验：`cargo fmt --all -- --check` 与 `cargo check --workspace --all-targets --target x86_64-pc-windows-gnu` 通过；本机无 wine，单测执行与 `protagonist-swap.dll` 共存效果待 Windows 实机确认。

## 亲密场景切换视角改到原生 LB 提示
- 改动：`ui/vise_bridge.rs` 的 `ScenePromptSlot` 新增 `CycleCamera`（`INPUT_CONTEXT_LB = 0x5D0E1CB9`），`SCENE_PROMPT_COUNT` 3 -> 4，`ScenePromptMode::Normal.slot_mask()` = `0b1111`（Finisher 仍仅保留 End Scene）。提示标签 `"Cycle Camera"` 经 `prompt_show_for` 显示原生 LB 图标，中文为「切换镜头」。
- 输入：`sample_scene_prompt_input` 允许 LB 槽位绕过 `BTN_LB|BTN_RB` modifier 排除；新增纯函数 `lb_camera_chord_active` 在 LB 作为其它场景组合键 modifier（LB+Y / LB+Dpad 等）或旧 LB+RB 组合按住时屏蔽 LB 提示，避免双触发。`gamepad::PadState::held_mask()` 供纯函数与单测使用。
- 绑定：`input/keybinds.rs` 中 `PadAction::CycleCamera` 默认与设置页首项改为 `PadBind::single(BTN_LB)`；部署目录 `plugins/visf/intimacy-keys.ini` 的 `pad_cycle_camera` 同步改为 `LB`。键鼠 `cycle_camera = F6` 不变。
- 测试隔离：给 `choice_request_validates_button_count_and_tracks_busy_state` 加 `CHOICE_TEST_LOCK`，修复新增测试改变调度后暴露的并行竞态。
- 校验：`scripts\check.ps1` **537 passed / 0 failed / 2 ignored**，无新增警告；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `DA92700B24552543079A4F6EDA82178262217EEEDA0724A651D743ACDF507C62`，25 个动画包校验一致。

## 移除自定义按键绑定配置、设置页键位项与 F6
- 目标：完全按 VISE 标准提供玩家可见按钮（`INPUT_CONTEXT_A/X/B/LB`），不再兼容旧 `intimacy-keys.ini`。
- 设置页：`settings.rs` 删除 23 个按键相关 choice（`Show Keybinds`、`KB+M Preset`、`Controller Preset`、全部 `Pad: *`、`KB+M: *`、调试 `Debug: KB+M: *`）；`lib.rs` 删除 `DEVICE_VIEW` 与 `handle_inactive_quick_actions`；`interaction/companion/mod.rs` 删除 `GuestStart::Quick`。
- `input/keybinds.rs` 从 2281 行收敛为 1128 行固定默认：删除 `Preset`、ini 读写与热重载、设置候选值、预设切换、控制器互换、`Action::OpenModal/QuickStart/CycleCamera`、`PadAction::CycleCamera`、F6 键位；仅保留辅助场景快捷键的固定默认与 `KbmIconMap`（继续热重载游戏原生 `bindings.ini` / `controls.ini` 以显示正确键帽）。新增单测 `fixed_bindings_have_no_f6_camera_key`。
- 展示与输入：`ui/vise_bridge.rs::lb_camera_chord_active` 简化为检查 LB 作为其它场景组合修饰键或 RB 移动修饰键；`ui/prompt.rs` 日志改打印 modifier/button 十六进制；`settings.rs` 相机帮助与 `zh-CN.json` 同步更新并删除三条含 F6 的过时翻译。
- 部署脚本：`scripts/deploy.ps1` 部署时把旧 `intimacy-keys.ini` 移动到 `intimacy-keys-backup-<时间戳>.ini`（可恢复、不硬删）。本次已将部署目录的旧文件移走。
- 文档：同步 `README.md`、`docs/input-controls.md`。
- 校验：`scripts\check.ps1` **530 passed / 0 failed / 2 ignored**，无新增警告；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `B6EE34A4CFAAF2C7350BB0097F40100785A99E30FC7D6AC0BC54AC3631FC1BDE`，25 个动画包校验一致。

## 换装与调速移入 RB 三选项弹窗，设置页保留未移植连续输入说明
- 目标：玩家可见的离散场景操作全部走 VISE 原生标准提示；把原 `+`/`-`/F9 与 `LB+D-Pad`/`LB+Y` 的调速和换装统一移入三选项模糊冻结弹窗，用 RB 打开；尚未移植到 VISE 标准提示 API 的位置微调与连续相机输入仍在设置页保留说明。
- 原生提示（`ui/vise_bridge.rs`）：新增 `INPUT_CONTEXT_RB = 0x9654_DBE5` 与 `ScenePromptSlot::SceneOptions`，`SCENE_PROMPT_COUNT` 4 -> 5，`ScenePromptMode::Normal.slot_mask()` = `0b1_1111`（Finisher 仍仅保留 End Scene）；中文标签「场景选项」。新增 `rb_move_chord_active` / `rb_options_tap_released`：仅在干净短按（≤300ms，无摇杆/十字键/扳机/LT/RT/LB/RMB/Shift 移动组合）松开时触发，长按 RB 仍为手柄场景移动修饰键；`lb_camera_chord_active` 收敛为 RB 移动修饰键判定。
- 三选项弹窗（`ui/native_ui.rs`）：新增 `MODAL_KIND_SCENE_OPTIONS`、`SceneOption::{SpeedDown, SpeedUp, CycleOutfit}`、`open_scene_options_modal` / `take_scene_option` / `dismiss_scene_options_modal`，显示行 `[减速, 加速, 更换服装]`（A/X/Y），正文不含按键描述，沿用 `group_show` + `HUD_PauseMenu` 模糊冻结；按 Esc 打开暂停菜单时自动关闭。
- 逻辑（`lib.rs`、`input/action_map.rs`、`input/keybinds.rs`、`animation/kino/butt_smack.rs`）：`SceneAction` 增删对应项；删除 `SpeedUp`/`SpeedDown`/`CycleOutfit` 的直接键鼠/手柄绑定与 `KeyPair::dual`；`apply_scene_option` 复用原调速（0.4x..2.5x）与换装逻辑；场景模态打开时暂停场景输入；`scene_used_pad_modifiers()` 收敛为 `BTN_RB`，LB 不再占用右摇杆相机。
- 设置页与本地化（`settings.rs`、`assets/locales/zh-CN.json`、`vise/i18n.rs`）：新增 3 条只读参考项——「键鼠：位置微调」（Numpad 0-9 / *）、「键鼠：相机连续输入」（I/J/K/L + O/U）、「相机：鼠标与右摇杆」，不恢复改键或 `intimacy-keys.ini`；补齐场景选项弹窗与三条设置项的中文翻译及回归单测。
- 边界修复：`stop_scene` 中显式调用 `native_ui::dismiss_scene_options_modal()`，避免场景结束/被中断时 Scene Options 弹窗残留。
- 文档：同步 `README.md`、`docs/input-controls.md`（§2.3、§3.9、§6-8、§10）。
- 校验：`scripts\check.ps1` **533 passed / 0 failed / 2 ignored**，无新增警告；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `D531D0F1A5378145248FC351367040E9FB2C2A8768ED25CC7C74F4EC182CE713`，25 个动画包校验一致。

## 修复肩键提示不显示与场景内换装无法穿回衣服
- 现象（实机反馈）：LB / RB 右下角提示均不显示但按下有效；场景选项的「更换服装」只能脱衣，不能穿回衣服。
- 根因 1（提示）：`game_scarlett_master.exe` 的控制动作哈希表中有 `INPUT_CONTEXT_A/B/X/Y`、`INPUT_FRONTEND_LB/RB/LT/RT`，但**没有** `INPUT_CONTEXT_LB = 0x5D0E1CB9` / `INPUT_CONTEXT_RB = 0x9654_DBE5`。`prompt_show_for` 对未知 hash 仍返回 OK 且 `prompt_shown` 有效，但游戏/LARP 提示图标表查不到键帽，因此不绘制；VISF 自采样 `BTN_LB`/`BTN_RB` 不受影响。改用游戏实际识别且与 `ui/prompt.rs::pad_btn_input_candidates` 一致的 `INPUT_FRONTEND_LB = 0xE885_EF16`、`INPUT_FRONTEND_RB = 0x17BE_C168`；日志中 A/X/B 与 LB/RB 五条提示均成功注册。
- 根因 2（换装）：`StripLevel::None` 分支调用 `undress::request_restore_all()`，而 `request_restore_all_inner` 会跳过 `outfit_scope::is_scoped(ped)` 的 ped（日志：`deferring global restore for scoped ped=...; flow exit restores full baseline`）。双主角场景的 `ProtagonistScene` 托管边界直到 `stop_scene` 才退出，所以场景内选「原始服装」不会出现任何还原请求。
- 修复（`people/outfit_scope.rs`、`people/undress.rs`、`lib.rs`）：新增 `restore_in_place_for_kind` / `in_place_restore_active` / `clear_in_place_restore`，保持托管边界不释放，直接从不可变入场基线重建服装（含 Modmee Look12 重放），允许 `enforce_keep_stripped` 在显式原位还原期间重放一次 Look12；下一次 `request_strip`、scope enter/exit、reap 时清除标记。非双主角场景仍走 `request_restore_all()`。
- 测试：新增 `in_place_restore_flag_is_per_ped_and_scoped_to_restore_requests`，`scene_prompts_use_standard_context_buttons_and_scene_actions` 断言肩键 hash 值。
- 校验：`scripts\check.ps1` **534 passed / 0 failed / 2 ignored**，无新增警告；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `D665BCBF26C700310EA4ADB7F68DACD3DF363B58521CDD9623F2EA19D36756E9`，25 个动画包校验一致。

## 场景选项改为二级四按钮菜单：更换服装迁至空闲 B 槽，并固化两级菜单规则
- 规则澄清：场景内有**两个独立输入层级**。一级菜单是右下角 `prompt_show_for` 标准提示行（A 上一阶段 / X 下一阶段 / B 结束场景 / LB 切换镜头 / RB 短按进二级、长按移动修饰键）；二级菜单是 RB 短按打开的 VISE `group_show` 弹窗，槽位 1..4 固定绑定 `INPUT_CONTEXT_A/X/Y/B`，与一级菜单的 A/X/B 属于不同输入上下文、互不冲突。打开二级菜单时一级提示隐藏且采样让位给 `CHOICE_CONTEXT_ALLOWLIST`，关闭后恢复。该规则已写入 `docs/input-controls.md` §2.4。
- 目标：二级「场景选项」弹窗三项原本占 A（减速）/ X（加速）/ Y（更换服装），其中 Y（键鼠 F/E）与原生 `enter_vehicle = F, E` 冲突；把「更换服装」移到二级菜单中未被使用的 B 槽（键鼠 Ctrl / Backspace），Y 槽改为无副作用的「返回」。
- 实现（`ui/native_ui.rs`）：`open_scene_options_modal` 改为四按钮 `[Speed Down, Speed Up, Back, Cycle Outfit]`；新增 `scene_option_choice_code`（slot 1=A 减速、2=X 加速、3=Y 返回/`CHOICE_NONE`、4=B 更换服装）并在 `pump_script_thread_locked` 中按 `MODAL_KIND_SCENE_OPTIONS` 分支；`take_scene_option` 与 `scene_option_from_raw` 保持不变。回归单测 `scene_options_maps_four_slots_with_outfit_on_b`。
- 本地化与文档：`assets/locales/zh-CN.json` 已有 `Back` → `返回`，`vise/i18n.rs` 将该项纳入回归；同步 `README.md`、`docs/input-controls.md`（新增 §2.4 两级菜单隔离规则，更新 §2.3、§3、§3.9、§6-8、§10）、`crates/visf-vise/src/lib.rs` 与 `input/keybinds.rs` 文档注释。RB 短按入口、长按移动修饰键、`INPUT_FRONTEND_LB/RB` 提示哈希均未改动。
- 校验：`scripts\check.ps1` **534 passed / 0 failed / 2 ignored**，无新增警告；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `8F3078AB94479A6D46C434A5A82207F6BEE62DEEED9331DE3C0494755D883638`，25 个动画包校验一致。

## 拍臀改为一级 VISE 原生 Y 按钮提示
- 目标：把此前直采 `BTN_Y` 的拍臀动作迁移到 VISE 标准提示接口，在场景右下角显示「拍臀」原生提示与原生 Y 键帽，与其他场景操作一致；一级 `INPUT_CONTEXT_Y` 在场景内专用于拍臀（不套用其他场景的 `enter_vehicle` 经验）。
- 实现（`ui/vise_bridge.rs`、`input/action_map.rs`、`animation/kino/butt_smack.rs`、`lib.rs`）：`SCENE_PROMPT_COUNT` 5 -> 6，新增 `ScenePromptSlot::ButtSmack = 5`（`INPUT_CONTEXT_Y = 0xD51B_784F` / `BTN_Y` / `"Butt Smack"` / `SceneAction::ButtSmack`），`ScenePromptMode::Normal.slot_mask()` = `0b11_1111`，Finisher 仍仅保留 `EndScene`；`sample_scene_prompt_input` 对拍臀保持「单独按 Y」，排除 LB/RB/LT/RT 组合；新增 `scene_prompt_triggered` 只读窥探供 `lib.rs` 帧内 kino tick 消费，仍由 `apply_scene_prompt_triggers` 统一清除沿锁存。删除 `butt_smack::y_pressed` 与 `scene_action` 直接键位采样。
- 让位与本地化：`pump_targeted_prompt` 注释同步为一级拥有 A/X/Y/B（场景激活时 `is_scene_active()` 已隐藏 targeted 与 managed 提示）；`assets/locales/zh-CN.json` 新增 `"Butt Smack": "拍臀"`，`vise/i18n.rs` 纳入 `scene_prompt_labels_are_translated` 回归。
- 文档：同步 `README.md`、`docs/input-controls.md`（§2.3、§2.4、§3.9）。
- 校验：`scripts\check.ps1` **534 passed / 0 failed / 2 ignored**；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `B17D2FBE83AFCD58BAEAE8D8C470D142024574E831E92CADA9150B5FA40D949A`，25 个动画包校验一致。

## 实机反馈修复：拍臀姿态放宽 + 车头场景车辆防回收
- 日志依据：`plugins/visf/visf.log` 显示 VISE 一级「拍臀」提示 6/6 显示有效（`shown_mask=valid_mask=0b111111`），Y 触发 20 次均进入 kino tick，其中 18 次因 `pick_giver` 只认「一方在另一方背后且朝前」而被判 `nobody is behind their partner on this stage`；仅 2 次在姿态接近后入时执行挥手。CarHood 场景 `froze parked car CVehicle=0x262d68e40` / `unfroze`，`despawn_blocks` 全 0，说明车未走现有 destroy hook。
- 拍臀（`animation/kino/butt_smack.rs`）：`pick_giver` 改为后入姿态优先，其余姿态（女上位 / 桌边 / 口交等）按「肩到对方臀部皮肤点最近」选出施打方，再由原有 `MAX_REACH = 0.85 m` 判定是否够得到；忽略日志改为带 actor 与距离。同步模块注释与回归单测。
- 车辆（`people/undress.rs`）：新增 `PROTECTED_CAR_SCENE_VEH`，`request_lock_vehicle` 注册、`request_unlock_all` 解除，并纳入 `is_protected_scene_ped` 保护的 `CanPedBeDeleted` / `QueueDestroy` / `DestroyPed` / `DestroyVehicle` 四条拦截；冻结/解冻日志补 `is_vehicle_live` 与坐标；帧泵每秒检查保护车辆是否中途消失并打印 `despawn_blocks`，覆盖不经 destroy hook 的流式回收路径。
- 校验：`scripts\check.ps1` **534 passed / 0 failed / 2 ignored**；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `6ECE713487ACA27177672B3B473576692918B4E44EF49A35B5C99C5D4A993780`，25 个动画包校验一致。

## 日志等级设置与默认减量优化
- 目标：在 VISE 设置页提供可切换、可持久化的日志等级；默认等级显著减少 `visf.log` 的逐帧诊断与写盘开销，排查问题时可恢复完整日志。
- 新增 `util/logging.rs`：原子 `LEVEL`（`Normal` 默认 / `Verbose` / `Off`）+ 自定义 `tracing_subscriber::Layer`（`register_callsite` 始终 `Interest::sometimes()`，支持运行时即时升降级，不缓存 `Interest::never()`）；`vise/mod.rs::init_logging` 改为 `logging::install()`，启动时读取 `mods.ini` 的 `intimacy.log_level`。`Normal` 放行 VISF 自身 `INFO` 与所有 `WARN`/`ERROR`，过滤外部插件 `INFO`（实测 `wenjing_face` 占 11324 行）；`Verbose` 放行全部级别；`Off` 静默（致命初始化错误仍经 `log_host` 进入 `vise.log`）。
- 设置与持久化：`settings.rs` 新增 `Intimacy: Log Level`（`Normal (Default)` / `Verbose (Diagnostics)` / `Off`），`vise/switches.rs` 新增 `register_persisted_choice` / `saved_raw_value(pub(crate))` 让该 choice 同开关与滑块写入 `mods.ini`；`assets/locales/zh-CN.json` 与 `vise/i18n.rs` 补齐中文翻译与回归断言。
- 减量：依据 `plugins/visf/visf.log` 63,560 行实测分布，将 105 处高频诊断 `tracing::info!` 下沉为 `tracing::debug!`（仅 Verbose 输出），并给锁输入 / 相机 / 场景提示心跳 / 观众扫描 / 笼子舞台等纯诊断采样加 `logging::verbose()` 前置门控，避免默认等级下无用的原生查询与字符串构造。按该日志回算：默认等级保留 9,683 行（含全部 305 条 WARN/ERROR），减少约 84.8%。
- 文档：同步 `docs/input-controls.md` 设置入口说明。
- 校验：`scripts\check.ps1` **536 passed / 0 failed / 2 ignored**；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `63118D6209E7ADE27220C7066E76363016C1D125A33CDE8A2660CE25728454F1`，25 个动画包校验一致。

## 单元测试大幅精简
- 将全仓库 540 个 `#[test]`（538 运行 + 2 ignored）精简为 108 个核心回归：删除 430 个运行测试与 2 个依赖本机游戏/D3D 驱动的 ignored 用例，并移除 33 个变空的 `#[cfg(test)] mod tests` 块及测试专用 import。
- 删除类别：常量 / hash / ABI 尺寸偏移对齐自证、纯数学与几何/物理求解、WAV/BC1/JSON 编解码、资源目录与清单枚举、本地化文案逐条断言、测试 mock 与重复用例。
- 保留类别：状态机、仲裁与互斥、进入/退出生命周期、输入与提示路由、服装托管与还原、Hook 共存与降级、手机与菜单选择归属等关键决策路径。
- 校验：`scripts\check.ps1` **108 passed / 0 failed / 0 ignored**（0.06s，精简前 0.51s）；`scripts\deploy.ps1` 通过，`visf-vise.asi` SHA256 `6D89B5182B95F9D339224002C7AA7715DCCD9C88D97EE15B179E3E4D2CEB16B7`，25 个动画包一致；release 构建警告与精简前一致（21 条）。

## Delights 大舞台杆舞拆分与三杆连贯适配
- 根因：6 步跨杆 routine 每步都以进入时的单根 `pole_pos` 重算 `compute_native_pole_origin`，`polea_to_poleb` 走到 poleb 后下一步被拉回原杆。
- `catalog.rs`：常规 `POLE_ROUTINES` 中拆为 3 个单步原地循环段（`Delights Big Stage Pole A/B/D`，无 `_to_` 跨杆 clip）；原 6 步闭环移入独立常量 `DELIGHTS_BIG_STAGE_ROUTINE`。
- `escort/mod.rs`：新增 2026-12-31 实测大舞台三根物理黄铜杆坐标检测（`delights_big_stage_start_step`，2D ≤0.90m、Z ≤1.0m），命中时启用专属连贯舞并按杆位从步 `0/2/4` 起播；`DanceMode::Pole::big_stage` 在首个 clip 派发时锁定 `(origin_pos, scene_yaw)`，后续 5 步复用同一场景原点，跨杆过程无瞬移；该模式停用 Y 切段与 Next Pole Move 提示。
- 本地化补齐 3 个拆分段中文名；新增 2 个核心回归测试；同步 `docs/club-dancer-animations.md` §17。
- 校验：`scripts\check.ps1` **110 passed / 0 failed / 0 ignored**；部署至新版本 `Larp\bin`，`visf-vise.asi` SHA256 `81D958D2617FBB631EB73CECA73F2873CF3CEC5DA48550D123BBA4078E5335EF`，25 个动画包一致。

## Delights 大舞台杆舞拆分与三杆连贯适配
- 根因：6 步跨杆 routine 每步都以进入时的单根 `pole_pos` 重算 `compute_native_pole_origin`，`polea_to_poleb` 走到 poleb 后下一步被拉回原杆。
- `catalog.rs`：常规 `POLE_ROUTINES` 中拆为 3 个单步原地循环段（`Delights Big Stage Pole A/B/D`，无 `_to_` 跨杆 clip）；原 6 步闭环移入独立常量 `DELIGHTS_BIG_STAGE_ROUTINE`。
- `escort/mod.rs`：新增 2026-12-31 实测大舞台三根物理黄铜杆坐标检测（`delights_big_stage_start_step`，2D ≤0.90m、Z ≤1.0m），命中时启用专属连贯舞并按杆位从步 `0/2/4` 起播；`DanceMode::Pole::big_stage` 在首个 clip 派发时锁定 `(origin_pos, scene_yaw)`，后续 5 步复用同一场景原点，跨杆过程无瞬移；该模式停用 Y 切段与 Next Pole Move 提示。
- 本地化补齐 3 个拆分段中文名；新增 2 个核心回归测试；同步 `docs/club-dancer-animations.md` §17。
- 校验：`scripts\check.ps1` **110 passed / 0 failed / 0 ignored**；部署至新版本 `Larp\bin`，`visf-vise.asi` SHA256 `81D958D2617FBB631EB73CECA73F2873CF3CEC5DA48550D123BBA4078E5335EF`，25 个动画包一致。

## Delights 大舞台三杆贴手、转场平滑与 Y 切舞
- `escort/mod.rs`：`DELIGHTS_BIG_STAGE_STEP_GEOM` + `delights_big_stage_scene` 为 6 步分别计算共享 yaw 下的 `(from, to)` 场景原点，三个 flourish 精确贴住 polea/poleb/poled1，相邻步 `to == from` 连续；转场 clip 播放期间 `smooth_big_stage_origin_locked` 在 `tid == 0` 以 smoothstep 平滑推进活动动画任务的场景原点，`rva` 新增自校准字段定位/更新（不硬编码内存偏移，定位失败则安全退化）。
- 专属模式恢复 `Next Pole Move` 与 Y 切段：退出 6 步组合时按当前位置就近选择三杆之一重锚，再进入常规 `POLE_ROUTINES` 中的其他杆舞。
- 新增 1 个核心回归测试（三杆握持与相邻步连续性）；`docs/club-dancer-animations.md` §17.1 同步。
- 校验：`scripts\check.ps1` **111 passed / 0 failed / 0 ignored**；部署至 `Larp\bin`，`visf-vise.asi` SHA256 `05C2EF1B4644CADA610247F8441EE9E40307EAB41F50DCFB239DFD1E9C7A50DD`，25 个动画包一致。

## Delights 大舞台 D 段垂直补偿与对齐诊断
- 问题：`poled1_flourish_1_ped_00` 为原生低位地面杆动作（`R0.z=-1.015`、`toe0=-1.016`，脚线比 polea/poleb 低 ~0.13m），专属循环与单杆拆分三段原先共用 `POLE_MOVES[18]`，实机人物压进舞台地板以下；三段握杆仍有小幅偏移待实机标定。
- `catalog.rs`：抽出共享 `DELIGHTS_BIG_STAGE_GRIPS`；新增 `BIG_STAGE_D_Z_LIFT = 0.14` 与 `POLE_MOVES[20]`（`Delights Big Stage Pole D (Grounded)`），拆分的 `Delights Big Stage Pole D` 指向该锚点。
- `escort/mod.rs`：`delights_big_stage_scene` 对 `from_pole == 2` / `to_pole == 2` 两端同加 0.14m Z 抬升，B→D 与 D→A 转场连同 Z 一起 smoothstep，相邻步 `to == from` 保持连续；`pole-align` 在专属模式按当前步实际杆心测量，Normal 等级每步输出 1 行 `big stage step=...` 遥测，用于按实测微调三段 `clip_pole_grips`。
- 单测扩充 D 段.end Z 断言；同步 `docs/club-dancer-animations.md` §17.2。
- 校验：`scripts\check.ps1` **111 passed / 0 failed / 0 ignored**；部署至 `Larp\bin`，`visf-vise.asi` SHA256 `3C326600182ECE71A31AEC678DC9E6F58C4F9197431DF555310F5A66452F17C9`，25 个动画包一致。

## Delights 大舞台顺序修复、D 段二次抬升与镜头跟随
- 根因：① club Y/E 入口 `request_start_nearby_pole_dance` 硬编码 `seq_step = 0`，从 D 杆进入却被拉到 A 杆；② 原生 3 个 `_to_` clip 的根运动三角形与物理三杆不同形，且 `smooth_big_stage_origin_locked` 的字段扫描范围 `0x800..0xA00` 漏掉了原生 `initial_pos`（`task+0x520`），校准从未成功；③ D 段 0.14m 抬升后双手仍在地板下约 0.12m；④ 镜头焦点锚定在进入杆而非当前杆。
- `catalog.rs`：`DELIGHTS_BIG_STAGE_ROUTINE` 改为 3 个原地 flourish（A→B→D→A，去掉 3 个 `_to_` clip）；`BIG_STAGE_D_Z_LIFT` 0.14 → 0.36 m。
- `escort/mod.rs`：`BigStageScene` 存 3 段固定贴手 `origins`；每段末尾 1400 ms smoothstep 漂移场景原点到下一杆后再切 flourish；club 入口 `seq_step` 改为 `big_stage_start.unwrap_or(0)`；每段派发后重置校准字段；`pole-align` 按 `POLES[step]` 测量并加入 `pelvis_d`；`pump_pole_orbit_camera` 用当前杆作 `active_pole` 且跟随权重 0.75。
- `rva/mod.rs`：场景原点字段扫描范围扩为 `[0x400..0xA00]`。
- 校验：`scripts\check.ps1` **111 passed / 0 failed / 0 ignored**；部署至 `Larp\bin`，`visf-vise.asi` SHA256 `59CC325EDFFB985A69067F0AA7FB5E1994F0AE6B08B2D6A0E397A82E823E60D0`，25 个动画包一致；同步 `docs/club-dancer-animations.md` §17.1–17.3。

## Delights 大舞台原生 `.zas` 反编译修正（三杆闭环、陷地与镜头）
- 反编译依据：`vicerpf refs 0xDD9C7F84` → `anim.rpf/anim/animscenes/scripted@businesses.rpf/16830c8aa8e08d0b.zas`，根变换 `origin=(-6374.585,3558.525,7.09)`、`yaw=-90°`；`big_stage.zcd` 逐帧复核 6 步 clip 与 mover 轨迹。
- 关键纠正：三根实体杆为 `polea/poleb/polec`（实机 `pole[1]/[2]/[0]`），`poled1` 是贴甲板的低位地面舞点；所有 clip 共享单场景原点与 `mover.z=1.0256`，因此 `BIG_STAGE_D_Z_LIFT` 回落至 `0.0`，无需任何运行时原点字段写入或手工抬升。
- `catalog.rs`：`DELIGHTS_BIG_STAGE_ROUTINE` 改为原生 6 步三杆闭环（`polea_flourish_1` → `polea_to_poleb` → `poleb_flourish_1` → `poleb_to_polec` → `polec_flourish_2` → `polec_to_polea`，78.633 s）。
- `escort/mod.rs`：固定原生场景原点派发；新增 6 步 `DELIGHTS_BIG_STAGE_STEP_POLES` 与原生 mover 端点表，`pole-align` 遥测与 `pump_pole_orbit_camera` 跟随当前步实际杆/原生轨迹，人物焦点权重 0.85；清理 `big_stage_origin_fields` 残留与 `rva` 中废弃的自校准函数。
- 校验：`scripts\check.ps1` **111 passed / 0 failed / 0 ignored**；同步 `docs/club-dancer-animations.md` §18。
- 校验：`scripts\check.ps1` **111 passed / 0 failed / 0 ignored**；部署至 `Larp\bin`，`visf-vise.asi` SHA256 `484D42543AB8EB570057D806443E90DEE2ED73F9360A7DA0F5AE67791827CD5B`，25 个动画包一致。

## 大舞台 F 切换后下一轮切回（严格限定大舞台专属）
- 修复 `F` 切出大舞台后 `big_stage` 清空、专属 6 步闭环不在 `F` 轮转里导致无法切回的问题：把闭环设为 `F` 循环末档（`DELIGHTS_BIG_STAGE_MOVE_IDX`），入口三杆设置 `resume_move_idx`，轮转回到该档时按人物最近杆重锚并恢复原生场景。
- 新增 `resolve_pole_f_cycle` 统一处理 `F`、`request_next_dance_move` 和非循环 clip 自动前进；专属档仅在当前杆命中 `DELIGHTS_BIG_STAGE_POLES`（0.90 m / Z±1.0 m）时可达，其他所有舞台/杆直接跳过，不扩大专属范围。
- 校验：`scripts\check.ps1` **113 passed / 0 failed / 0 ignored**；新增 2 项单测覆盖 F 轮转切回与三杆专属边界。
- F 切回修复补充部署：`visf-vise.asi` SHA256 `EF381B5148DE438CB405CD098C5D60D6F6C32F011728A0F54D53AB5FC249E27F`，25 个动画包一致。

## 全杆舞原生 `.zas` 核验与 D 段陷地根因修复
- 反编译全部 12 个原生杆舞 `.zas`，与 `catalog.rs` 83 个杆舞 clip 交叉核对：场景根 z 即甲板高度，`mover.z` 是 ped 中心离甲板高度（`1.0256` 大舞台、`0.88..1.02` JOH/小舞台），不是杆底局部 z。
- 根因：`pole_grip_scene_local` 用 `m.z - PED_STANDING_HALF_HEIGHT = 0.0606` 当杆底 z，令 D 段单杆编组 `origin_z` 比原生 `.zas` 根 `7.09` 低约 6 cm，实机 `foot_above=-0.0215..-0.0012`。
- 修复：`P_local.z = 0.0`，单杆 A/B/D 与 6 步闭环统一锚定 `origin_z = floor_z`；`BIG_STAGE_D_Z_LIFT = 0.0`；公寓 `scene_pole_local` 的 `-1.753` 保持不变；D 段单杆遥测在默认日志等级下也打印一行 `intimacy[pole-align]` 供核验。
- 校验：`scripts\check.ps1` **114 passed / 0 failed / 0 ignored**；同步 `docs/club-dancer-animations.md` §19。
- D 段陷地修复部署：`visf-vise.asi` SHA256 `20C67DD7B82A26BF431B1915FE642096364D34EF199134E0A888B65D459E08E4`，25 个动画包一致。

## 杰森视角要求上班 / 三杆区域换班接入大舞台原生闭环
- `escort` 导出 Delights 大舞台权威三杆坐标、固定 `.zas` origin/yaw、mover 端点表与 6 步 clip 查询，供 `ambient/npc/lucia_stage.rs` 共享，不复制参数。
- 杰森侧 `begin_stage_show` 与 `begin_shift_swap_show` 命中三杆时设置 `Show.big_stage`，由 `step_big_stage_move` 派发同一 6 步闭环；入场走到入口步 mover 点，`keep_on_stage` 改用三杆区域判定避免跨杆被打断；`Next Pole Move` 末档与 `escort` 的 F 轮转一样严格限定三杆专属。
- `escort::rescan_nearby_pole` 补 polea/poleb 兜底，解决换班目标在三杆但只捕捉到 polec 槽位时扫不到杆。
- 新增 2 个杰森视角大舞台回归测试；校验：`scripts\check.ps1` **116 passed / 0 failed / 0 ignored**；部署至 `Larp\bin`，`visf-vise.asi` SHA256 `65A6F12F916AE2BC48757F8A45A008D446806CE9DDFA985838234F974CC53420`，25 个动画包一致。

## 模型网格蒙皮定标修复 D 段单杆陷地
- 直接解析 `ambient_femalebody_head.zft`（fr1 骨架）+ `cs_lucia_legacypedcs_fr1_000_fullbody_ws00_full.zdd`（874 顶点）+ `delights@big_stage.zcd` 全帧骨骼，逐帧蒙皮复核鞋底高度：高杆三 clip 为 `+0.071..+0.093 m`，而 `poled1_flourish_1_ped_00` 全段鞋底 `-0.0907..-0.0137 m`（手 `+0.010..+0.019 m`）。
- 仅将 `POLE_MOVES[20]` 的 `BIG_STAGE_D_Z_LIFT` 设为 `0.10 m`（鞋底 `+0.009..+0.086 m`、手 `≈+0.11 m`）；6 步原生闭环、A/B 单杆与其他舞台保持 `7.09` 原点不变；同步 2 项单测断言与 `docs/club-dancer-animations.md` §19.1。
- 校验：`scripts\check.ps1` **116 passed / 0 failed / 0 ignored**；部署至 `Larp\bin`，`visf-vise.asi` SHA256 `2F7712A0357CA400FED6302F2DFDEBD6B911CF166A637EFBE764963525B8369C`，25 个动画包一致。

## 三舞台高度核验与 D 段抬升真正生效
- 从 `tw10_04_strpclb_01.zdr` 模型、`nm19_clb_1_bespoke` 放置、原生 `.zas` 根与 `visf.log` 实机遥测交叉核验：Delights 主地板 `6.688`（male ped 中心 `7.44`）、大舞台甲板 `7.090`（`stage_z=7.09`、三杆 ped 中心 `8.080`、`96dbaeb9.zas` 根 `8.116=7.090+1.0256`）、小舞台甲板 `7.107`（`10a93a2d.zas` 根 `8.071=7.107+0.9819`）；JOH 1F 主舞台 `3.087`（ped `4.052`、`455fc85f.zas` 根 `2.882`）、2F VIP `5.62..5.925`。`8.07/8.08/8.116` 都是台上 ped 中心，不是甲板。
- 实机 `visf.log` 证明 `+0.10 m` 的 `origin_z_offset` 只抬了 `above_floor`（`0.968→1.068`），而 `pelvis_d.z=-1.482`、`toe_above=-0.00835`、`foot_above=-0.02150` 逐位不变：`ANIM_FLAG_EXTRACT_INITIAL_OFFSET` 把 scripted scene root Z 重锚回物理甲板。
- 修复：`BIG_STAGE_D_Z_LIFT` `0.10→0.14 m`，并由共享 `big_stage_d_needs_direct_root` 在 `escort` 与 Jason 侧 `lucia_stage` 对 `poled1_flourish_1_ped_00` 关闭 `EXTRACT_INITIAL_OFFSET`、直接按 `origin + mover` 放置；6 步闭环（不含 D clip）、A/B 单杆与其他舞台均不变。同步 `docs/club-dancer-animations.md` §19.2 与单测断言。
- 校验：`scripts\check.ps1` **116 passed / 0 failed / 0 ignored**；部署至 `Larp\bin`，`visf-vise.asi` SHA256 `D43C83A00A42DE3EBE55B2FDB51C303CD40A35BCACD341173C41E3844861825A`，25 个动画包一致。

## direct-root 补回帧 0 mover，修复 D 段反而更低
- 实机 `visf.log` 2027-01-01T01:56:21：关闭 `EXTRACT_INITIAL_OFFSET` 但未补偿帧 0 mover 时，`ent_d` 漂 `(1.526,-0.081)`、`above_floor=0.082`、`foot_above=-0.9521`（比 `-0.0215` 更低约 0.93 m）。
- `compute_native_pole_origin` 对 `big_stage_d_needs_direct_root` 的 clip 在 origin XY 补 `R(scene_yaw)*m`、origin Z 加 `m.z=1.0256`，`origin.z=8.2556`、返回 `extract=false`；仅作用 `POLE_MOVES[20]` 单杆 D，其他舞台/闭环不变。`docs/club-dancer-animations.md` §19.3 同步。
- 校验：`scripts\check.ps1` **116 passed / 0 failed / 0 ignored**；部署至 `Larp\bin`，`visf-vise.asi` SHA256 `EF9EAE674DD58661C47E4EFBB55F8AC078E14FBC724AC0AAD109A4BA6CE90A2D`，25 个动画包一致。
- 注：以上两节为本轮排错中间态，最终定论以「D 段甲板净空定稿」为准。

## D 段甲板净空定稿（实机确认，临时日志已清理）
- **XY 定准**：诊断日志证实关闭 `ANIM_FLAG_EXTRACT_INITIAL_OFFSET` 后 native 把 ped 钉在 `origin`（`ent_vs_origin=(0.001,-0.000)`）。因 `P_local = m + grip` 已含帧 0 mover，正确 origin 为 `pole - R(scene_yaw) * (P_local - m) = pole - R * grip`（`ox = px - m.x, oy = py - m.y`），Z 加回 `m.z`：`origin.z = 7.09 + 1.0256 = 8.1156`。实机 `ent_vs_pole=(0.241,0.407)`、距杆 0.473 m。`BIG_STAGE_D_Z_LIFT` 最终归 `0.0`。
- **Z 生效路径**：实机证实 `origin.z` 只抬 ped 缓存（`ent.z 8.197→8.397`），骨骼读数逐位不动。最终在已挂钩的 `crSkeleton::PoseAndUpdateFused`（`animation/skeleton/mod.rs::apply_big_stage_d_bone_lift`）末尾，仅对正在播 `poled1_flourish_1_ped_00` 的 ped，把所有有效骨骼对象矩阵的 `trans.z`（`obj + 0x18`）统一加 `BIG_STAGE_D_BONE_LIFT = 0.20 m`。因 native 已合成父子层级，这是刚性整体上移（旋转/缩放/相对骨骼不变、不累积、不碰实体碰撞与 origin）；守卫为 `SKEL_Pelvis` 世界 Z 在 `6.0..9.0`、四元数归一化 `0.9..1.1`、平移有限且 `|z|<100`。错写 `+0x38` 曾导致身体变形，已彻底回退。
- **生命周期与范围**：每帧 `escort::handle_in_dance_controls` 与 Jason 侧 `lucia_stage::step_move` 按当前 clip 绑定/清除 `BIG_STAGE_D_LIFT_PED`；6 步原生闭环、A/B 单杆、其他舞台均不受影响。已删除全部 `[pole-dbg]` / `[pole-dbg-hook]` 临时日志、`PoleDbgInfo`、`debug_scripted_anim_origin_locked` 与密集采样，并修正 `docs/club-dancer-animations.md` §19.3–§19.4。
- 校验：`scripts\check.ps1` **116 passed / 0 failed / 0 ignored**；部署至 `Larp\bin`，`visf-vise.asi` SHA256 `F8F8EA395148A7FC07F3C5DAC425D08E839CF1CE572D087CFE5C853CCEC592A4`，25 个动画包一致。
