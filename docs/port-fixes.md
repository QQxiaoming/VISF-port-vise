# 移植分支修复与实机验证记录

本文档统一记录 VISF 移植期间发现的问题、代码修复状态和实机验证结果。

## 状态说明

- `[ ]` 待实机验证，或本轮补丁尚未在实机覆盖
- `[x]` 既有实现已实机验证通过；不代表后续补丁自动复测通过
- `[?]` 结果不稳定，或仍需复现
- **代码已修复**表示已完成本轮实现与静态检查，不代表已经实机通过
- **待技术确认**表示实现路线、ABI 或原生 UI 生命周期仍未完全确认

更新方式：实机完成后反馈题目编号及结果，例如“1、5 通过，3 不稳定”。对应子项会更新为 `[x]` 或 `[?]`。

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

- [x] 只锁定人物时显示搭讪提示；没有锁定目标时不显示。
- [x] 切换锁定、解除锁定、目标离开、目标失效或距离过远时，提示及时消失。
- [x] 独立搭讪提示与游戏原有的人物交互选项共存时不冲突。
- [x] 选择搭讪后针对当前锁定人物，不会搭讪到附近其他 NPC。
- [x] 搭讪接受后，街头目标持续跟随杰森，不恢复原路径。
- [?] 夜店目标接受后也持续跟随，不恢复原路径。
- [x] 跟随期间进入车辆、下车后能够恢复跟随。
- [ ] 进入安全屋后能够恢复跟随。
- [ ] 拒绝、走开和距离中止后，目标恢复原行为且提示清除。

实现位置：`mods/intimacy/src/flirt.rs`、`bootycall.rs`、`prompt.rs`、`rva.rs`。

仍待技术确认：当前使用原生人物互动目标并显示独立提示；若要求把“搭讪”直接追加到原生人物交互组内部，仍需本地 native trace 确认原生菜单组 ABI、追加方式和生命周期。

### 2. 露西娅街头热舞入口

**状态：键鼠入口及既有舞蹈操作已有实机通过；手柄入口仍待验证，本轮未改动入口逻辑。**

- [x] 键鼠按住 `RMB + F` 可在没有 NPC 锁定目标时开始街头热舞。
- [ ] 手柄按住 `LT + Y` 可在没有 NPC 锁定目标时开始街头热舞。
- [x] 按住目标锁定键时显示“开始街头热舞”提示。
- [x] 松开目标锁定键后不会重复触发。
- [x] 游戏原有瞄准、人物互动和车辆交互不受影响。
- [x] 热舞中的下一动作、脱衣、停止操作保持正常。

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
- [ ] 夜店上班和舞台钢管入口保持原有行为，不受影响。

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
- 08:44–08:47 两段场景相机日志共 40 个采样均为 `dx=0 dy=0 wheel=0 active_frames=0`，说明鼠标/滚轮未进入 VISF 镜头输入链，与镜头更新无关。
- `play.log` 启动时 5 次 `live_34189625.dll` first-chance exception 都来自 `modmee.asi -> vise_core.dll` 初始化探测并被处理；未伴随退出。
- `play.log` 的 shader heap 512MiB、缺少 `controls.ini` / `SDL3.dll` 是宿主配置警告；本次 fatal 堆栈不涉及 GPU 或 `Device Lost`。
- 04:27 的 Lucia 照片记录来自更早的运行版本；该版本仍允许 avatar-only 联系人请求照片，不能代表 07:17 或最新提交的资源门控结果。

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
