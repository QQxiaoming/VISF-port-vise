# VISF Intimacy 功能按键总表

更新时间：2026-12-21

## 说明

本文列出 `mods/intimacy` 当前实际使用的输入入口。

状态定义：

- **原生 CUiPrompt**：显示和触发都通过游戏原生 `CUiPrompt/CStandardPromptMode`，自动适配游戏改键及键鼠/手柄图标。
- **原生 UI Event**：通过手机、菜单或模态窗口的原生 `UIScriptEvent/UIEventBus` 触发。
- **原生 Control**：直接读取游戏 `CControlInputMap` 中的原生 control。
- **VISF 自定义**：VISF 自有功能，没有对应的原生游戏动作，支持 `intimacy-keys.ini`。
- **状态/连续输入**：瞄准、摇杆、鼠标移动、滚轮等持续输入。

控制器名称同时以 Xbox / DualSense 说明；键盘显示的是默认预设，实际自定义配置优先。

---

## 1. 原生人物锁定与人物交互

### 1.1 锁定人物

| 功能 | 输入 | 实现状态 | 说明 |
|---|---|---|---|
| 锁定/瞄准人物 | RMB / LT | 原生 `INPUT_AIM` | 不再用设备物理键决定业务状态 |
| 目标来源 | 游戏原生 interaction target | 原生目标 API | 不是 VISF 自行最近 NPC 扫描 |
| 人物资源采集（调试） | 手柄 B（`INPUT_CONTEXT_B`） | VISE 提示 | 默认关闭。在菜单启用 `Intimacy: Debug: Capture Person Resources` 后，Lucia 锁定人物时可选择“采集人物资源”，追加写入 `<VISF data dir>/captured-persons.log` |

采集调试开关默认关闭，关闭时不显示提示、不写采集日志，也不维护动画指针映射。
采集日志单独写入 `captured-persons.log`，不混入 `visf.log`；每条记录以 `id=...` 分组，包含位置、弧度朝向、`model_key`
和 `Piece { item, variant, slot }`；`pieces_status=incomplete` 表示服装读取不完整，
无法读取的字段留空。动作会检测已知的钢管舞、街舞和私人舞片段，从目标人物主任务树读取
`CTaskScriptedAnimation`，并在目标锁定期间观察 `aiTaskTree::UpdateTask`，追加记录其出现过的
任务类型和脚本动画 dict / clip hash。任务类型仅记录游戏中的数值 ID，尚未识别的类型不会被误当作可直接重播的动画；
场景任务、动作场景以及 locomotion/clip-set 的具体动画片段仍需进一步反汇编和实机采样。
`no_known_match` 只表示没有匹配已知候选动作。目标切换或消失时取消采集，不使用附近人物代替。

### 1.2 统一目标入口

| 场景 | 提示 | 原生槽位 | 当前动作 |
|---|---|---|---|
| Jason 锁定女性 NPC | 搭讪 / 搭讪（<俱乐部>） | Y/F 类原生输入 | 打开搭讪三选项 |
| Jason 锁定已跟随对象 | 动态换装标签 | A（`INPUT_CONTEXT_A`） | 切换跟随对象服装；原生 HUD 占用 X/B，A 与「送回家」固定的 Y/F（`INPUT_CONTEXT_Y`）分开，避免按键重复 |
| Lucia 夜店值班锁定男性顾客 | 邀请私人舞蹈 | Y/F 类原生输入 | 打开私人舞报价 |

实现特性：

- 插件全局同一时间只有一个人物交互入口所有者。
- 只在 `INPUT_AIM` 为按下状态时显示。
- 提示获得原生 control bucket 后，同一帧屏蔽底层 `ENTER/CONTEXT_Y/PICKUP`，避免同时进车、拾取或触发原操作。
- 释放锁定后提示自动隐藏并释放输入。
- 入口按原生 rising edge 触发，不以硬编码 `F/Y` 判断。

---

## 2. 伴侣、家具、车辆等原生提示

以下均使用游戏原生 `CUiPrompt`。

### 2.1 伴侣基础操作

| 提示 | 默认键鼠 | 默认手柄 | 来源 |
|---|---|---|---|
| 与 <姓名> 共度时光 | F/Y 语义位置 | Y / Triangle | 原生 CUiPrompt |
| 送 <姓名> 回家 | Space/X 语义位置 | B / Circle | 原生 CUiPrompt |
| 与 <姓名> 使用<家具> | F/Y 语义位置 | Y / Triangle | 原生 CUiPrompt |
| 汽车 Front/Backscene 主操作 | G/X 语义位置 | X / Square | 原生 CUiPrompt |
| 汽车次操作/退出 | B 语义位置 | B / Circle | 原生 CUiPrompt |

备注：

- `SpendTime` 默认键盘和手柄绑定为 `None`，表示完全使用原生按钮图标；`SendHome` 键盘仍为 `None`，手柄默认改为 `pad_send_home = B`（B / Circle），避开常用的原生 `[X]` 键。
- 键鼠模式下若走 VISE 托管提示：「送 <姓名> 回家」固定使用 `INPUT_CONTEXT_Y`（Y/F）；锁定人物时的脱衣/换装使用 `INPUT_CONTEXT_A`，与原生 HUD 占用的 X/B 分开。
- 若用户在 `intimacy-keys.ini` 明确配置了 `spend_time`、`send_home`、`pad_spend_time`、`pad_send_home`，VISF 会额外接受该自定义入口。
- 组合键场景使用原生提示图标重写，并保持独占/并行仲裁。

### 2.2 Escort / 舞蹈统一三槽

陪伴服务与夜店功能共用三个原生提示槽：

| 槽位 | 默认语义 | Xbox | DualSense | 典型动作 |
|---|---|---|---|---|
| 主要操作 | Y/F | Y | Triangle | 下一动作、开始、谈判、进入 |
| 次要操作 | X/G | X | Square | 换装、报价、让顾客离开、停车 |
| 返回/取消 | B | B | Circle | 停止、取消、离开、结束工作 |

动态动作包括：

#### Lucia 街头 / Escort

- 开始街头热舞
- 脱去上衣
- 脱去衣服
- 重新穿好衣服
- 切换舞蹈动作
- 停止舞蹈
- 跳钢管舞
- 下一个钢管舞动作
- 停止跳舞
- 与顾客议价
- 让顾客离开
- 坐上副驾驶
- 取消交易
- 让顾客在此停车
- 与顾客使用前座
- 与顾客使用皮卡车斗
- 与顾客使用后座
- 与顾客使用车头/后备箱/皮卡车斗/车侧/墙壁
- 与顾客使用床/沙发/椅子/桌子/柜台
- 与顾客开始
- 取消并让顾客离开

#### 夜店 / VIP

- 在 <场地> 开始工作
- 跳钢管舞
- 开始工作（俱乐部）
- 登台跳舞
- 在舞台表演钢管舞
- 结束工作
- 返回大厅
- 离开私人包厢
- 再跳一次私人舞蹈
- 下一个贴身舞动作
- VIP 特别服务 / 脱衣
- 结束舞蹈
- 结束舞蹈并收款

---

## 3. 原生三选项模态框

所有三选项弹窗使用 VISE `group_show` 的原生 A/X/Y/B 提示行，键帽由游戏按 LARP `controls.ini` 绘制。槽位固定为 `[取消, 选项, 接受]`，**取消一律在 Space**：

| 槽位 | 1（取消） | 2（选项） | 3（接受） |
|---|---|---|---|
| 键鼠 | Space（`sprint`） | B（`jump`，即 `INPUT_CONTEXT_X`） | F（`enter_vehicle`） |
| Xbox | A | X | Y |
| DualSense | Cross | Square | Triangle |

手机应用动作弹窗只有两个按钮：`Space` = Back、`B` = 确认。以下各节按语义顺序（接受 / 选项 / 取消）列出文案，显示时按上表槽位排列。

### 3.1 Mandy / 伴侣场景

| 选项 | 选项 | 返回 |
|---|---|---|
| 亲密互动（比基尼）或 亲密互动（她的装束） | 亲密互动（不穿衣服） | 暂时不要 |

男性伴侣时主选项为：

- 亲密互动（保持装束）

### 3.2 街头客户

- 车内互动（保持装束）- $200
- 车内互动（不穿衣服）- $350
- 让他离开

### 3.3 搭讪

- 委婉搭讪（较安全）/ 自然称赞或请她喝一杯
- 大胆邀请回家（风险较高）/ 直接邀请她回家
- 离开

拒绝后的聊天轮次同样使用：

- F（接受）：当前动态正确/左侧回答
- B（选项）：当前动态另一回答
- Space（取消）：离开聊天

### 3.4 夜店上班

- 开始工作（舞台服装）
- 开始工作（保持当前服装）
- 暂时不要

### 3.5 邀请私人舞

- 标准私人舞蹈 - <价格>
- VIP 特别服务 - <价格>
- 算了

### 3.6 VIP 舞中追加

- 提供亲密服务（+<金额>）
- 脱去一层衣服（当前层级文案动态变化）
- 继续跳舞

### 3.7 Lucia 的约啪上线设置

- 上线 — 标准价格
- 上线 — VIP 价格
- 暂停我的广告（下线）

### 3.8 公寓客户

沙发/椅子：

- 跳私人贴身舞
- VISF 全套 VIP 服务
- 暂时不要

站立客户：

- 私人街头舞与脱衣表演
- VISF 全套 VIP 服务
- 暂时不要

---

## 4. 手机、约啪、Pester、联系人

全部使用原生 `UIScriptEvent` / 手机画面输入。

| 功能 | 原生操作 |
|---|---|
| 打开约啪 / Pester / 陌生人应用 | 原生手机焦点 + 启动/选择 |
| 打开广告详情 / 人物卡片 | 接受/选择 |
| 返回上一层 / 退出应用 | 返回/退出 |
| 约啪接受广告 / 管理报价 | 屏幕原生接受提示 |
| Pester 喜欢 | 喜欢事件 |
| Pester 不喜欢 / 下一张 | 不喜欢事件 |
| 删除当前陌生人 | 第一次选择“喜欢”时确认，4 秒内第二次选择“喜欢”完成删除 |
| Pester 发 WhatUp 消息 | 匹配页原生手机提示 |
| 联系人打开 | 聚焦 + 选择/接受 |
| 联系人呼叫/打开聊天 | OPEN_WHATUP / CALL 原生事件 |
| 聊天室确认邀请 | 接受 |
| 照片模态框返回聊天 | 原生退出事件 |

已移除：

- 硬编码 `Enter / Space / E / F / A / Y` 预约判断。
- 硬编码 `Ctrl` 返回。
- 硬编码 `Delete` 删除陌生人。

---

## 5. VISF 自定义：场景外入口

这些是 VISF 自有动作，没有一一对应的原生 gameplay action。

| INI Action | 默认键鼠 | 默认手柄 | 功能 |
|---|---|---|---|
| `open_modal` | F11 | 未绑定 | 附近伙伴打开选择框/开发入口（避开 Modmee 的 F5 与 LARP/VODKA 的 F5–F10） |
| `quick_start` | F8 | LB + D-Pad Up | 附近伙伴直接开始/重放场景 |
| `spend_time` | 未绑定（原生 Y/F） | 未绑定（原生 Y） | 自定义覆盖/补充原生提示 |
| `send_home` | 未绑定（原生 X/Space） | B / Circle | 自定义覆盖/补充原生提示；组合键可随时送走 |
| `pad_open_modal` | — | 未绑定 | 手柄打开选择框 |

“组合键随时送走”仅在 `send_home` 为组合键时启用；单键在伴侣提示显示时才生效，以免与换弹/跳跃等游戏操作冲突。

---

## 6. VISF 自定义：场景内离散操作

### Full KB 默认预设

| INI Action | 默认键 | 功能 |
|---|---|---|
| `end_scene` | Backspace | 退出场景（内部有 500ms 延迟） |
| `next_stage` | `]` / PageUp | 下一动画阶段 |
| `prev_stage` | `[` / PageDown | 上一动画阶段 |
| `next_pack` | `\` / Insert | 下一个动画包 |
| `prev_pack` | Delete | 上一个动画包 |
| `speed_up` | `+` / Numpad+ | 提高速度 |
| `speed_down` | `-` / Numpad- | 降低速度 |
| `cycle_camera` | F6 | 切换游戏视角 / 环绕 / 第一人称 / 特写 |
| `cycle_outfit` | F9 | 切换服装/脱衣层级 |
| `erect_down` | Numpad 1 | 减少生殖角度 |
| `erect_up` | Numpad 3 | 增加生殖角度 |
| `nudge_target` | Numpad 0 | 切换对齐目标 |
| `nudge_left` | Numpad 4 | X 负方向 |
| `nudge_right` | Numpad 6 | X 正方向 |
| `nudge_forward` | Numpad 8 | Y 正方向 |
| `nudge_back` | Numpad 2 | Y 负方向 |
| `nudge_down` | Numpad 7 | Z 负方向 |
| `nudge_up` | Numpad 9 | Z 正方向 |
| `nudge_rot_left` | Numpad `/` | 左旋 15° |
| `nudge_rot_right` | Numpad `*` | 右旋 15° |
| `nudge_reset` | Numpad 5 | 重置当前目标 |

### TKL / 60% 预设替换

仅列与 Full KB 不同项：

| 功能 | TKL 默认键 |
|---|---|
| 下一动画包 | Insert |
| 加速 | `+` |
| 减速 | `-` |
| 生殖角度向下/向上 | `;` / `'` |
| 切换对齐目标 | `\` |
| X-/X+ | Left / Right |
| Y+/Y- | Up / Down |
| Z-/Z+ | End / Home |
| 左旋/右旋 | `,` / `.` |
| 重置 | `/` |

`VODKA-Safe` / `VODKA + TKL` 与对应基础预设键位当前相同，仅用于自动兼容/预设标识。

---

## 7. VISF 自定义：手柄场景操作

默认 `Action Modifier = LB`，`Move Modifier = RB`。切换 Controller Modifier 后二者互换。

| INI Action | 默认手柄 | 功能 |
|---|---|---|
| `pad_quick_start` | LB + D-Pad Up | 快速开始 |
| `pad_end_scene` | LB + B | 退出场景 |
| `pad_next_stage` | LB + D-Pad Right | 下一阶段 |
| `pad_prev_stage` | LB + D-Pad Left | 上一阶段 |
| `pad_next_pack` | LB + X | 下一动画包 |
| `pad_prev_pack` | LB + A | 上一动画包 |
| `pad_speed_up` | LB + D-Pad Up | 加速 |
| `pad_speed_down` | LB + D-Pad Down | 减速 |
| `pad_cycle_camera` | LB + RB | 切换相机 |
| `pad_cycle_outfit` | LB + Y | 切换服装 |
| `pad_move_mod` | RB | 移动/微调修饰键 |
| `pad_reset_pos` | RB + L3 | 重置当前对齐目标 |
| `pad_erect_up` | 未绑定 | 可自定义 |
| `pad_erect_down` | 未绑定 | 可自定义 |

手柄连续输入：

| 状态 | 输入 | 功能 |
|---|---|---|
| 相机非游戏视角模式 | Right Stick | 旋转/俯仰 |
| 相机非游戏视角模式 | LT / RT | 缩放 |
| 钢管相机 | Right Stick + LT/RT | 环绕、俯仰、距离 |
| 场景微调 | 按住 RB + Left Stick | 场景/演员 XY 移动 |
| 场景微调 | 按住 RB + Right Stick | Z / Yaw |
| 场景微调 | 按住 RB + D-Pad | Z/Yaw 备用输入 |
| 切换微调目标 | RB + R3 | 整个场景 / 演员 1 / 演员 0 循环 |
| 钢管/贴身舞微调 | 按住 RB + 摇杆/D-Pad | 调整舞蹈锚点 |
| 钢管/贴身舞重置 | RB + L3 | 恢复舞蹈锚点 |

---

## 8. VISF 专属：键鼠连续输入

| 状态 | 输入 | 功能 |
|---|---|---|
| 场景相机非游戏视角 | Mouse Move | 相机旋转/俯仰 |
| 场景相机非游戏视角 | Mouse Wheel | 相机缩放 |
| 钢管相机 | Mouse + Wheel | 脚本相机环绕 |
| 场景整体移动 | 按住 `kb_move_mod` + WASD | 场景 XY |
| 场景整体移动 | 按住 `kb_move_mod` + E/Space | 上移 |
| 场景整体移动 | 按住 `kb_move_mod` + Q/C | 下移 |
| 场景整体移动 | 按住 `kb_move_mod` + Mouse X | 旋转 |
| 单演员微调 | Shift + 单演员方向键 | 强制操作整个场景 |

`kb_move_mod` 当前默认未绑定，用户需在 `intimacy-keys.ini` 配置；例如可设为 RMB。

---

## 9. 当前冲突保护

1. 原生模态框打开时，VISF 普通自定义输入不处理。
2. Pause Menu / Mod Settings 打开时，场景控制暂停。
3. 目标锁定期间，部分自由 roam 后续提示隐藏，避免与人物菜单冲突。
4. 场景激活时全局游戏输入通过原生 Control Map 锁定，只保留 Pause。
5. 原生人物入口获得输入桶后，仅屏蔽该帧底层 gameplay action。
6. 手机与夜店/Pester/约啪各自使用原生 UI 事件，不再读取硬编码物理键。
7. 自定义组合键在非聚焦场景不应绕过提示可见性；单键 `send_home` 仅提示存在时生效。

---

## 10. 原生输入迁移状态

1. “共度时光 / 送回家”默认只走原生提示；显式自定义键仅作为可选补充，原生 Prompt 未成功接管的情况才使用手柄兜底。
2. 自定义原生 `CUiPrompt` 已统一为数据配置表 `NativePromptSpec`，由公共提示管理器注册与仲裁。
3. 场景内离散操作已统一通过 `SceneActionMap` 采样；业务逻辑只消费语义动作。
4. 电话类操作全部维持 `UIScriptEvent`，不再添加设备级兜底。
5. 相机、骨骼、姿态微调保留鼠标/摇杆连续输入，因为游戏原生系统没有对应动作。
