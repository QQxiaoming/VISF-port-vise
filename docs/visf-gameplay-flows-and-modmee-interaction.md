# VISF 玩法流程与 Modmee 交互梳理

> 更新时间：2026-12-26 · 对应栈式服装事务重构版本（`visf-vise.asi`，见 git log）
> 适用环境：LarpCity v1.3.1 / VISE 0.9.8 (Host ABI 1.10) / Modmee Character Editor 0.42.8
> 配套文档：[输入按键总表](input-controls.md)、[Modmee 共存报告](modmee-character-editor-coexistence.md)、[VISE 原生兼容审计](vise-native-compatibility-audit.md)

本文把 `mods/intimacy` 的全部玩法流程画成流程图，并在**每个环节**标出与 Modmee Character Editor 共存时必须重点考虑的位置（编号 `M1`–`M13`）。所有标记均对应当前代码的实际锚点，而非历史设计稿。

---

## 0. 全局边界模型与标记图例

### 0.1 服装所有权事务（所有流程共用）

Modmee 与 VISF 是**两个独立的服装控制器**，对同一个 `CPed` 没有天然不动点。当前采用单方避让 + 显式流程事务模型：

1. **流程外**：Modmee 自由编辑角色体型 / 脸 / 头发 / 衣服，我方只在其 `APPLY_OUTFIT` 成功时记录 `Look12` + 8 参调用快照（`modmee_outfit::note_foreign_apply`），不拦截。
2. **流程进入点（未进入 → 首次进入）**：`outfit_scope::enter(ped, kind)` 向该 ped 的 LIFO 栈压入一帧；仅当栈从空变为 1 层时捕获不可变基线 `worn_pieces(ped)` + `modmee_outfit::current_look(ped)`，加入 `OUTFIT_LOCKED_PEDS` 并刷新该 ped 的服装心跳。
3. **流程内**：`hook_apply_outfit` 以 `is_scoped(ped)` 否决一切外部 `APPLY_OUTFIT`；三态切换、街头切换、工作切换的中间态都归我方独占，不采纳 Modmee 的收缩 wardrobe 快照。
4. **流程最终退出点**：`outfit_scope::exit(ped, kind)` 从栈顶向下 LIFO 弹出到匹配帧；仅当栈清空（回到未进入状态）时消费基线，执行 `arm_look_replay(baseline.look)` + `request_restore_outfit_snapshot(ped, &baseline.pieces)`，经实时 `APPLY_OUTFIT` 入口重放 Modmee 精确 Look（含 `REQ_ADD` 无法重建的自定义分层衣物），确认完整基线后交还所有权。
5. **嵌套与自愈**：栈帧与基线同处一把 `Mutex`，不会分叉；嵌套只压栈、保留外层基线；`exit_all_of_kind` 按流程类型退栈（主角切换场景），`reap_stale_scopes` 每帧清理 dead ped 并对 10 分钟无本 ped 服装请求的孤儿按 LIFO 退栈恢复基线；`reset_for_install()` 在 hook 安装前清空全部状态，保证启动不干扰 Modmee 加载。

### 0.2 五类服装 scope

| Scope | 进入点 | 最终退出点 | 覆盖对象 |
|---|---|---|---|
| `SoloCycle` | `escort.rs::cycle_solo_outfit` Clothed→TopOff | →Clothed / `stop_dance_inner` | Lucia 本地玩家 |
| `CompanionCycle` | `companion.rs::cycle_flirt_companion_outfit` stage 0→1 | →0 / `cleanup_all_locked` | 女性约会/搭讪同伴 |
| `StreetEscort` | `escort.rs::tick_frame` 场景 launch 前 | `release_client_inner` | Lucia + 男性街头客户（双人） |
| `ClubShift` | `strip_club.rs` 上班确认 / `reapply_shift_outfit` | `clock_out_inner` | Lucia 本地玩家 |
| `ProtagonistScene` | `lib.rs::start_scene` 双主角配对 | `lib.rs::stop_scene` | Lucia + Jason（双人对称） |

### 0.3 Modmee 关注点编号

| 标记 | 关注点 | 核心判据 / 机制 | 代码位置 |
|---|---|---|---|
| **M1** | Hook 链与初始化顺序 | C1 `0x02778520` `APPLY_OUTFIT`、C4 `0x04DA5740` `PoseAndUpdateFused`；C3 `0x04DA4DB0` 保持原生；`hook_chain=1` + `pose_front=1`；安装前 `outfit_scope::reset_for_install()` 清空所有锁/栈 | `runtime/hook_policy.rs`, `lib.rs::install` |
| **M2** | 输入 / UI 避让 | `OpenModal` F5→F11；`pad_open=RB+RIGHT` 默认不冲突；vise-menu 独立页 | `input/keybinds.rs`, `lib.rs::register_switches` |
| **M3** | 流程外 Modmee 外观编辑 | 版型 / 脸 / 发 / 衣服自由；仅记录 Look12，不外拦 | `people/modmee_outfit.rs::note_foreign_apply` |
| **M4** | 服装 scope 进入点 | 首次脱衣前捕获 `worn_pieces` + `current_look`，`add_outfit_locked_ped` | `people/outfit_scope.rs::enter` |
| **M5** | 流程内中间态独占 | `(locked \|\| scoped) && !ours` 否决外部 apply；不采纳收缩 wardrobe | `people/undress.rs::hook_apply_outfit` |
| **M6** | 服装 scope 最终退出点 | `arm_look_replay` + 原子恢复 baseline，释放所有权 | `people/outfit_scope.rs::exit` |
| **M7** | 双主角对称所有权 | `is_protagonist_pair` + 两人各自独立 baseline | `people/outfit_scope.rs`, `lib.rs::start_scene/stop_scene` |
| **M8** | 非 Modmee 管理 NPC | `is_managed_ped(ped)` 为假时禁用 Look 重放与 quarantine 委托 | `people/modmee_outfit.rs::is_managed_ped` |
| **M9** | 切主角 / 孤儿 scope 回收 | `exit_all_of_kind` + per-ped 心跳 `reap_stale_scopes`（dead ped 丢弃 / 10min 静默按 LIFO 退栈恢复基线）；`StreetEscort` 额外记住进入时的 player ped | `people/outfit_scope.rs`, `escort.rs`, `lib.rs::tick_frame` |
| **M10** | 骨骼 / 身体形变合并 | 先执行 `ORIG_POSE_UPDATE` 到 Modmee `st_hook_build`，再 `capture_live_base_for_actor` 叠加场景姿态 | `animation/skeleton.rs::hook_pose_update` |
| **M11** | 模型 / Look12 流加载 | `request_load_look` / `find_model_look_by_outfit`，避免生成不可见 ped 或原生 fallback 衣着 | `escort.rs`, `companion.rs`, `people/undress.rs` |
| **M12** | POV 上身隐藏与头发 / 布料抑制 | 仅隐藏场景需要的骨骼/组件，恢复时同步还原，不覆盖 Modmee 外观设定 | `undress.rs::sync_pov_hide_upper`, `skeleton.rs` |
| **M13** | 场景恢复与解锁顺序 | `request_restore_all` 对 scoped ped 自动 defer → scope exit → `request_unlock_all` | `lib.rs::stop_scene` |

---

## 1. 全局总览

```mermaid
flowchart TD
    BOOT["游戏启动 / VISE Host 加载 visf-vise.asi"] --> INIT["install(): 分级 Hook 注册<br/>M1 让出 C1/C4 链式入口, C3 保持原生<br/>M2 默认 F11 避开 Modmee F5"]
    INIT --> LOOP["lib.rs::tick_frame 每帧调度"]
    LOOP --> OUTSIDE["自由漫游态<br/>M3 Modmee 可自由改外观/衣服<br/>我方仅记录 Look12"]

    OUTSIDE --> JASON["Jason 侧入口"]
    OUTSIDE --> LUCIA["Lucia 侧入口"]
    OUTSIDE --> PHONE["手机生态入口"]
    OUTSIDE --> PAIR["双主角入口"]

    JASON --> F["B 搭讪 Rizz / 自动搭讪"]
    JASON --> MANDY["D Mandy Pipework / Bootycall"]
    F --> COMP["同伴收编 + CompanionCycle 三态"]
    MANDY --> COMP
    PHONE --> COMP
    COMP --> FURN["安全屋家具 / 墙 / 车辆 / 车头车尾"]

    LUCIA --> SOLO["F 街头热舞 / 钢管舞 / SoloCycle 三态"]
    SOLO --> G["G 街头客户交易链路"]
    LUCIA --> CLUB["H Jack of Hearts 上班"]
    CLUB --> VIP["VIP 私人舞 / Happy Ending"]
    PHONE --> INCALL["I 公寓客户 Incall 表演"]
    INCALL --> VIP

    PAIR --> E["E Lucia ↔ Jason 互亲密"]
    FURN --> SCENE["J 公共场景引擎 start_scene"]
    G --> SCENE
    VIP --> SCENE
    E --> SCENE

    SCENE --> INSCENE["场景内: 动画/相机/微调/服装切换<br/>M10 骨骼合并, M12 POV 上身隐藏"]
    INSCENE --> STOP["stop_scene<br/>M13 先恢复后解锁<br/>M4/M6/M7/M9 各 scope 退出"]
    STOP --> OUTSIDE
```

**总览要点**：所有玩法最终都汇聚到 `lib.rs::start_scene` / `stop_scene`，但**服装所有权的进入点和退出点分散在各流程模块**；只要某个流程漏了 `enter` 或 `exit`，就会出现「Modmee 外观生效但衣服不生效」或「退出后衣服回不去」。

---

## 2. 流程 A：初始化、主角切换与常驻仲裁

```mermaid
flowchart TD
    A0["vise-plugin 初始化"] --> A1["install(): 47 个 Hook 分级注册"]
    A1 --> A2["M1 C1 APPLY_OUTFIT 让出/链入<br/>C4 PoseAndUpdateFused 链入<br/>C3 CR_SKELETON_UPDATE 保持原生"]
    A2 --> A3["M2 keybinds 默认 F11<br/>ViSE Game UI / Group / Page 注册"]
    A3 --> A4["常驻 pump: 脚本屏障 + 模型/UI 泵"]
    A4 --> A5["M3 观察 Modmee 外部 APPLY_OUTFIT<br/>记录 Look12 + 8 参描述符"]
    A5 --> A6["M9 每帧 reap_stale_scopes(active)"]
    A6 --> A7{"主角切换?"}
    A7 -- 是 --> A8["M9 stop_dance_inner:<br/>exit_all_of_kind(SoloCycle)<br/>按 kind 释放而非当前 ped"]
    A7 -- 否 --> A9["继续自由漫游"]
    A8 --> A9
```

| 环节 | 标记 | Modmee 重点考虑 | 代码位置 | 风险与正确行为 |
|---|---|---|---|---|
| Hook 注册 | **M1** | 三个精确同址入口；VISE `register_hook` 不支持原生 chaining，`Coexist` 层失败只降级对应特性，不中止插件 | `runtime/hook_policy.rs::tier_for_rva`, `lib.rs::install` | Modmee 先装时必须在 C1/C4 让出或前链；`hook_chain=1` + `pose_front=1` 是双插件前提 |
| 原生函数签名 | **M1** | `APPLY_OUTFIT` 真实为 **8 参 Win64**：`rcx=ped, rdx=Look12*, r8=mode, r9=a4, stack a5=token, a6=change_list, a7/a8=32B descriptor*`；描述符 `+0x10` 允许 `0`（无回调），仅拒绝 `-1`/非规范地址 | `people/undress.rs::hook_apply_outfit`, `people/modmee_outfit.rs::foreign_apply_args_sane` | 误判 12 参会脱衣无效；误拒 0 回调会让 Modmee 也失效；放行 `-1` 会在 `0x01B8817E` 崩溃并被 VISE 隔离 |
| 输入避让 | **M2** | `F5` 是 Modmee `editor_key`，VISF `OpenModal` 改为 `F11`；手柄 `OpenModal=NONE` 避开 `RB+RIGHT` | `input/keybinds.rs` | 改回 F5 会与 Modmee 编辑器开关键冲突 |
| 流程外观察 | **M3** | Modmee 的 dress gate 每 ~250ms 轮换 wardrobe；我方只在成功时记录完整 Look，流程外不拦截 | `people/modmee_outfit.rs::note_foreign_apply` | `LOOK_MAX_AGE_MS=600s`，`MAX_LOOKS=8`；token 校验失败不采纳 |
| 孤儿回收 | **M9** | 切主角后 `local_player_ped()` 已变，旧主角 scope 残留会永久否决 Modmee 的 `APPLY_OUTFIT` → **外观是 Modmee 的、衣服是原生的** | `people/outfit_scope.rs::reap_stale_scopes`, `escort.rs::stop_dance_inner` | 正确行为：`exited SoloCycle ... -> restoring N baseline piece(s)` 或 `dropped orphaned scope ... restoring entry baseline`；不再出现 `blocked unauthorized APPLY_OUTFIT` |

---

## 3. 流程 B：Jason 搭讪（Rizz）→ 同伴收编 → 三态换装 → 遣散

```mermaid
flowchart TD
    B0["Jason 锁定女性 NPC<br/>INPUT_AIM + 统一目标入口"] --> B1["FlirtPhase::Idle"]
    B1 --> B2["自动搭讪调度 (ambient)<br/>或 [Y/F] 手动搭讪"]
    B2 --> B3["FlirtPhase::Approaching<br/>可选主动走近"]
    B3 --> B4["FlirtPhase::Choosing<br/>VISE 三选项: 委婉 / 邀请回家 / 离开"]
    B4 --> B5["FlirtPhase::Reacting<br/>动画 + 原生语音 + 接受率判定"]
    B5 -- 拒绝 --> B6["CooldownList 记录 handle<br/>返回 Idle"]
    B5 -- 接受 --> B7["request_adopt_live_companion<br/>收编为 CPedGroup 伴侣<br/>M11 皮肤色调匹配 + Look12 就绪"]
    B7 --> B8["bootycall::Phase::Following"]
    B8 --> B9["M4 首次按 A 换装 stage 0→1<br/>enter CompanionCycle 捕获基线"]
    B9 --> B10["M5 stage 1 TopOff / stage 2 FullNude<br/>仅我方 REQ_ADD/REMOVE"]
    B10 --> B11{"再次按 A"}
    B11 -- "→ stage 0" --> B12["M6 exit CompanionCycle<br/>request_restore_ped 恢复进入基线"]
    B11 -- "1↔2" --> B10
    B8 --> B13["安全屋家具 / 墙 / 车辆提示<br/>→ 流程 J 公共场景"]
    B8 --> B14["M6 遣散 cleanup_all_locked<br/>若 stage != 0 先恢复再 exit"]
    B13 --> B15["bootycall::on_scene_stopped"]
    B15 --> B8
```

| 环节 | 标记 | Modmee 重点考虑 | 代码位置 | 风险与正确行为 |
|---|---|---|---|---|
| 搭讪目标与收编 | **M11** | 街搭 NPC 无 Modmee Look12；若要复用其原衣着，只在 `CPedGroup` 收编后通过模型 Look 加载，不触发 Modmee quarantine | `interaction/flirt.rs`, `companion.rs::request_adopt_live_companion` | 误把街头 NPC 委托给 dress gate 会导致衣服永久丢失（`is_managed_ped=false`） |
| `CompanionCycle` 进入 | **M4** | `stage 0→1` 时 `enter(ped, CompanionCycle)`，必须在任何 `request_strip` 之前 | `companion.rs::cycle_flirt_companion_outfit` | 若漏 enter，首次脱衣基线不含 Modmee 完整 Look |
| 中间态 | **M5** | TopOff ↔ FullNude 不更新基线，外部 `APPLY_OUTFIT` 被否决 | `people/undress.rs::hook_apply_outfit` | Modmee dress gate 会把收缩 wardrobe 当新 outfit，需要在 scope 内屏蔽 |
| 恢复 / 遣散 | **M6** | `stage 2→0` 与 `cleanup_all_locked()` 都需 exit；后者保证「送回家」时女性同伴不裸体 | `companion.rs::cycle_flirt_companion_outfit`, `cleanup_all_locked` | 男性同伴不开放三态选项（`companion_outfit_enabled(is_male)` 为假） |

---

## 4. 流程 C：手机生态与约啪 / 约会

```mermaid
flowchart TD
    C0["手机主屏<br/>VISE Game UI 注入原生 tile"] --> C1["Fappages (app_news)"]
    C0 --> C2["Pester (app_dating)"]
    C0 --> C3["Strangers"]
    C0 --> C4["Contacts / WhatUp! (app_text_messenger)"]

    C1 --> C1A{"本地玩家"}
    C1A -- Jason --> C1B["10 位女性 escort 分类广告<br/>Text to Book → WhatUp! 预订<br/>扣真实 Wallet 现金"]
    C1A -- Lucia --> C1C["反向 Fappages 广告<br/>Standard $250-450 / VIP $400-750 / Paused<br/>9 位男性付费客户 → WhatUp! → 流程 I"]

    C2 --> C2A["50 位女性卡片 Like/Dislike<br/>MATCH → Message on WhatUp!<br/>免费 $0 约见"]
    C3 --> C3A["已搭讪对象 31 槽位<br/>model + outfit + 本地照片<br/>重复邀请按保存衣着生成"]
    C4 --> C4A["Mandy / Lucia 故事联系人<br/>聊天室确认邀请"]

    C1B --> C5["M11 生成/流式加载 NPC<br/>model_outfit::request + request_load_look"]
    C2A --> C5
    C3A --> C5
    C4A --> C5
    C1C --> C5

    C5 --> C6["bootycall::Phase::Following<br/>CPedGroup 跟随 / 乘车 / 到家"]
    C6 --> C7["流程 B 三态换装 或 流程 J 公共场景"]
    C7 --> C8["Send Home / Dismiss<br/>M6 恢复基线 + M8 结清现金"]
```

| 环节 | 标记 | Modmee 重点考虑 | 代码位置 | 风险与正确行为 |
|---|---|---|---|---|
| 手机 UI / tile | **M2** | 通过 VISE Game UI 扩展注册，与 Modmee 的 `Modmee: Look` 页不同页；共用扩展槽池上限 | `ui/vise_bridge.rs`, `ui/phone/fappages.rs`, `ui/phone/pester.rs`, `ui/phone/mod.rs` | 输入事件全走原生 `UIScriptEvent`，不读物理键，避免与 Modmee 编辑器按键冲突 |
| 反向 Fappages 男性客户 | **M8** | 男性 incall 客户不是 Modmee 管理对象，流程结束后只能由 `StreetEscort` / `CompanionCycle` 基线恢复，不可 `delegated ... to Modmee dress gate` | `ui/phone/fappages.rs`, `interaction/companion.rs` | 历史故障：把男性客户原有 `TOP_SLOTS` 衣物误当注入件 quarantine，导致 4 件衣服永久丢失 |
| Strangers 保存衣着 | **M11** | 保存的是 `model_key` + `Piece { item, variant, slot }`；重新召唤时若 Modmee 已改主角外观，不受影响（NPC 独立 ped） | `people/strangers/mod.rs`, `people/person_capture.rs` | 采集调试默认关闭，开启后才写 `captured-persons.log` |
| 到家后的服装 | **M4/M6** | 女性约啪对象进入三态或场景时遵循 `CompanionCycle` / `ProtagonistScene` 事务 | `companion.rs::cycle_flirt_companion_outfit` | 遣散时必须 `exit` 并恢复进入基线 |

---

## 5. 流程 D：Mandy Pipework 任务挂钩与 Bootycall

```mermaid
flowchart TD
    D0["任务 COM_KBOS_NEIGHB Pipework<br/>修好 Mandy 水槽"] --> D1["mandy_sink 钩子<br/>抑制原生拒绝台词<br/>M13 场景内暂停任务脚本"]
    D1 --> D2["原生三选项<br/>亲密互动(比基尼/她的装束) / 不穿衣 / 暂时不要"]
    D2 --> D3["start_scene(from_mandy_sink=true)<br/>M7 若同场为 Lucia+Jason 则双主角 scope"]
    D3 --> D4["交还任务控制<br/>mandy_sink::mark_completed_mission_scene"]
    D4 --> D5["Post-Pipework 解锁 Mandy 联系人<br/>仅 Jason + 自由漫游态"]
    D5 --> D6{"WhatUp! 邀请 Mandy"}
    D6 --> D7["Mode A: >80m 到她 Key Lento 家<br/>GPS + 120m 内流式生成"]
    D6 --> D8["Mode B: ≤80m 到家门口<br/>~5s navmesh 走上楼梯"]
    D7 --> D9["Phase::Following<br/>CPedGroup / 上下车 / 多层救援"]
    D8 --> D9
    D9 --> D10["M4/M6 CompanionCycle 三态<br/>或 流程 J 公共场景"]
    D10 --> D11["Send Home → Dismissing<br/>清理关系组 + 恢复基线"]
```

| 环节 | 标记 | Modmee 重点考虑 | 代码位置 | 风险与正确行为 |
|---|---|---|---|---|
| Pipework 场景 | **M7/M13** | Mandy 是 `cs_mandy` 专用模型，非 Modmee 主角；但 Jason 在场且由 Modmee 管理时，场景退出需保护 Jason 基线 | `runtime/mission/mandy_sink.rs`, `lib.rs::start_scene` | 任务场景交还时 `arm_post_resume_warp_watch` 防止位置回弹 |
| 任务输入抑制 | **M2** | 原生模态框打开时 VISF 自定义输入不处理；Modmee 编辑器焦点与任务场景重叠时可能丢一次按键 | `lib.rs::tick_frame`, `ui/native_ui.rs` | 与 Modmee 编辑器不同键位（F11 vs F5） |
| Mandy Bootycall | **M4/M6/M8** | Mandy 有自己的 Pipework Look12，属于 `is_managed_ped` 判定的候选；三态循环复用 `CompanionCycle` | `interaction/companion.rs::CompanionSpec::mandy` | 遣散时 `adopted_flirt_outfit_stage != 0` 必须恢复并 exit |

---

## 6. 流程 E：Lucia ↔ Jason 主角互亲密（双主角对称场景）

```mermaid
flowchart TD
    E0["Jason 走近 live Lucia<br/>或 Lucia 走近 live Jason<br/>或 live_partner_protag_ped 收编"] --> E1["安全屋家具 / 车 / 墙 原生提示<br/>Spend Time / Use with Name"]
    E1 --> E2["start_scene(actor0, actor1)"]
    E2 --> E3{"M7 is_protagonist_pair(actor0, actor1)?"}
    E3 -- 是 --> E4["M4 两人分别 enter(ProtagonistScene)<br/>各捕获 worn_pieces + Modmee Look12<br/>两人加入 OUTFIT_LOCKED_PEDS"]
    E3 -- 否 --> E5["单人/普通 NPC 路径<br/>仅覆盖本地玩家或女性同伴"]
    E4 --> E6["M5 request_strip 两人<br/>Modmee 对两人 APPLY_OUTFIT 均被否决"]
    E5 --> E6
    E6 --> E7["流程 J 场景内"]
    E7 --> E8["stop_scene: M13 request_restore_all 自动 defer scoped ped"]
    E8 --> E9["M6 两人分别 exit(ProtagonistScene)<br/>各自重放 Modmee Look 并恢复基线"]
    E9 --> E10["request_unlock_all<br/>交还 Modmee 对双主角的所有权"]
```

| 环节 | 标记 | Modmee 重点考虑 | 代码位置 | 风险与正确行为 |
|---|---|---|---|---|
| 双主角识别 | **M7** | Modmee 0.42.8 同时管理 **Lucia 与 Jason**（`modmee.log` 中 `Jason's outfit (37 pieces) is kept ready`）；`is_protagonist_pair` 按 `is_lucia_ped`/`is_jason_ped` 顺序无关判定 | `people/outfit_scope.rs::is_protagonist_pair`, `lib.rs::start_scene` | 此前只覆盖本地玩家，另一主角被当普通「对方」，结束时回不到 Modmee 衣服 |
| 嵌套 baseline | **M4/M6** | Lucia 若已在 `ClubShift` 中，则 `ProtagonistScene` 为嵌套层，保留外层 `ClubShift` baseline；Jason 的 `ProtagonistScene` 为最外层 | `outfit_scope.rs::should_capture_baseline_on_enter` / `should_restore_after_exit` | `visf.log` 应出现 `nested ProtagonistScene ... keeping outer baseline` |
| 恢复顺序 | **M13** | `request_restore_all()` 先排队并 defer scoped ped，再 `exit` 两人，最后 `unlock_all`；否则旧 `saved` 快照会先剥离未脱衣物 | `lib.rs::stop_scene` | 两人各出现一次 `exited ProtagonistScene ... -> restoring N baseline piece(s), modmee_look=true` |

---

## 7. 流程 F：Lucia 街头热舞 / 钢管舞 / SoloCycle 三态

```mermaid
flowchart TD
    F0["Lucia 户外步行 + 附近车流/停放车辆<br/>T 或 LB+D-Pad Down"] --> F1["DanceMode::StreetTwerk<br/>SolicitPhase::Soliciting"]
    F0A["Lucia 靠近真实钢管<br/>公寓 / Jack of Hearts 舞台"] --> F1A["DanceMode::Pole<br/>NINE1NINE 舞台为 Nine1NineStage"]
    F1 --> F2["[Y/E] 切舞蹈风格 · [B] 停止"]
    F1A --> F2A["[Y/E] 切钢管动作 · [B] 停止<br/>M10 钢管脚本相机 + 姿态合并"]
    F2 --> F3["[X/G] 服装三态 cycle_solo_outfit"]
    F2A --> F3
    F3 --> F4{"SoloOutfitStage"}
    F4 -- "Clothed→TopOff" --> F5["M4 enter(SoloCycle)<br/>捕获 Modmee 基线 + 加服装锁"]
    F4 -- "TopOff→FullNude" --> F6["M5 request_strip(Full)<br/>基线不变"]
    F4 -- "FullNude→Clothed" --> F7["M6 request_restore_all / reapply_shift_outfit<br/>exit(SoloCycle)"]
    F5 --> F8["M5 通知 SolicitPhase 招揽客户 → 流程 G"]
    F6 --> F8
    F7 --> F9["恢复完成"]
    F8 --> F10["停舞 stop_dance_inner<br/>M9 exit_all_of_kind(SoloCycle)<br/>按 kind 回收而非当前 ped"]
```

| 环节 | 标记 | Modmee 重点考虑 | 代码位置 | 风险与正确行为 |
|---|---|---|---|---|
| 钢管 / 热舞姿态 | **M10** | `hook_pose_update` 先让 RAGE + Modmee `st_hook_build` 写完 body/bounce 偏移，再叠加我方 60 体骨 + 6 阴茎骨姿态 | `animation/skeleton.rs::hook_pose_update` | `hook_chain=1` + `pose_front=1` 关闭时场景姿态降级，可能出现抖动或回弹 |
| 服装三态进入 | **M4** | Clothed→TopOff 之前 `enter(SoloCycle)`；上班期间进入时 `ClubShift` 已是外层基线 | `escort.rs::cycle_solo_outfit` | 若服装转换中（`outfit_transition_busy`）忽略重复按键 |
| Clothed 回退 | **M6** | 上班态走 `reapply_shift_outfit`（重进 `ClubShift` + `StageLingerie`），非上班态走 `request_restore_all` | `escort.rs::cycle_solo_outfit`, `strip_club.rs::reapply_shift_outfit` | Modmee 的 wardobe 需在 scope 退出时通过 Look 重放恢复 |
| 切主角 / 停舞 | **M9** | `stop_dance_inner` 必须 `exit_all_of_kind(SoloCycle)`；主角切换时当前 `local_player_ped()` 已是另一人 | `escort.rs::stop_dance_inner` | 这是「游戏重启后 Modmee 外观对了但衣服不是」的直接根因，已修复 |

---

## 8. 流程 G：街头客户完整交易链路

```mermaid
flowchart TD
    G0["SolicitPhase::Idle"] --> G1["Soliciting<br/>M11 扫描真实来车 / 停放车辆"]
    G1 --> G2["SpawningClient<br/>POPTYPE_MISSION 男性客户<br/>find_model_look_by_outfit + request_load_look"]
    G2 --> G3["ClientApproaching → ClientWalkingToPlayer<br/>M11 下车到 FollowToCar 全链路压制原生进车任务<br/>180ms abort 节流 + clear_ped_tasks_real_locked"]
    G3 --> G4["ClientWaiting<br/>[Y/E] 议价 / [X/G] 挥手拒绝"]
    G4 --> G5["Negotiating<br/>VISE 三选项: $200 保持装束 / $350 裸体 / 让他离开"]
    G5 -- 拒绝 --> G6["ClientReactingToCancel / ClientAttacking<br/>→ release_client_inner"]
    G5 -- 接受 --> G7["FollowToCar<br/>[Y] 坐上副驾驶 / [X] 取消交易 / [B] 邀请顾客跟随<br/>Lucia 未入车前持续清除原生 drive 并 park"]
    G7 -- "[B] 邀请跟随" --> G9A["AtSecludedSpot (client_invited_to_follow)<br/>客户下车并加入 Lucia CPedGroup 步行跟随<br/>不再出现进对方车里的选项; 仍按约定价结算"]
    G7 -- "[Y] 上车" --> G8["DrivingToSpot → Parking<br/>双方落座静待 1s 后才允许起程; 可 Park Here"]
    G8 --> G9["AtSecludedSpot<br/>车内前/后排、皮卡斗<br/>或下车步行: 车头/后备箱/车侧/墙/街道"]
    G9A --> G10
    G9 --> G10["M4 场景 launch 前<br/>enter(StreetEscort) 对 Lucia + 客户双人"]
    G10 --> G11["start_escort_scene<br/>成功 → InScene<br/>失败 → M6 回滚 exit 双人"]
    G11 --> G12["流程 J 公共场景引擎"]
    G12 --> G13["on_scene_stopped → PayoutAndDismiss<br/>发放 +$200/$350 Wallet 现金"]
    G13 --> G14["release_client_inner<br/>M6 双人 exit(StreetEscort)<br/>恢复进入基线并交还 Modmee"]
    G14 --> G0
```

| 环节 | 标记 | Modmee 重点考虑 | 代码位置 | 风险与正确行为 |
|---|---|---|---|---|
| 客户生成 | **M11** | 必须先 `request_load_look` 流式加载精确 Look12，否则 `CreatePedDirect` 回退未加载的 `mode=0x06` 导致**客户不可见** | `escort.rs::tick_frame` (`spawn_look_request_id`) | `visf.log` 可见 `preloaded look` 后才进入后续阶段 |
| 客户下车 / 进车 | **M11** | 客户步行接近时压制 taxi 脚本重挂的 `TASK_ENTER_VEHICLE`；与 `is_managed_ped` 解耦，避免为了外观仲裁牺牲可见性 | `escort.rs::native_entry_premature_in_follow_to_car`, `client_on_foot_guard_active` | 不应出现客户下车后又被拉回车 |
| `StreetEscort` 双人进入 | **M4** | 在 `start_escort_scene` 之前对 `local_player_ped()` 和 `c_ped` 分别 enter；男性客户通常 `is_managed_ped=false`，但**仍需 baseline 保护其原生衣物** | `escort.rs::tick_frame` | 漏 enter 会导致客户原有 `TOP_SLOTS` 衣物被旧快照误剥离 |
| 启动失败回滚 | **M6** | `start_escort_scene` 返回 false 时立即双人 `exit`，避免悬挂 scope | `escort.rs::tick_frame` | 留在 `AtSecludedSpot` 可重新发起 |
| 最终释放 | **M6/M8** | `release_client_inner` 双人 exit；`enforce_keep_stripped` 的 Modmee Look 重放/quarantine 仅对 `is_managed_ped(ped)` 生效 | `escort.rs::release_client_inner`, `undress.rs::enforce_keep_stripped`, `lib.rs::request_restore_all_inner` | 不得出现 `delegated N external-editor garment item(s)`（男性客户无 Modmee 可委托） |

---

## 9. 流程 H：Jack of Hearts 俱乐部上班

```mermaid
flowchart TD
    H0["ClubPhase::OffShift<br/>走进 Jack of Hearts / Delights / NINE1NINE"] --> H1["ClockInModal<br/>舞台装 / 保持当前装 / 暂时不要"]
    H1 -- 舞台装 --> H2["M4 enter(ClubShift)<br/>捕获 Modmee 基线<br/>request_strip(StageLingerie)"]
    H1 -- 保持装束 --> H3["M4 enter(ClubShift)<br/>不换装, 仅建立所有权"]
    H1 -- 取消 --> H0
    H2 --> H4["OnShiftFloor<br/>清空环境钢管舞者, 舞台可站立/跳跃"]
    H3 --> H4
    H4 --> H5["舞台钢管舞 (escort::DanceMode::Pole)<br/>[X/G] 脱上衣 → 全裸 → 恢复舞台装<br/>M5 中间态由 SoloCycle/ClubShift 保护"]
    H4 --> H6["OfferModal 邀请顾客私人舞"]
    H5 --> H6
    H6 --> H7["EnteringVipBooth<br/>淡出传送到 2F VIP 包厢"]
    H7 --> H8["LapDancing<br/>LapStripStage: ShiftOutfit / TopOff / FullNude<br/>M5 request_strip 或 restore_private_dance_outfit"]
    H8 --> H9["UpsellModal<br/>Happy Ending / 脱一层 / 继续跳舞"]
    H9 -- "Happy Ending" --> H10["InVisfVipScene<br/>流程 J 场景引擎"]
    H9 -- "继续" --> H8
    H10 --> H11["on_scene_stopped<br/>发放 VIP 现金 + 恢复私人舞衣着"]
    H11 --> H12["InVipBoothIdle → LeavingVipBooth<br/>淡入返回原站位"]
    H12 --> H4
    H4 --> H13["下班 / 离开场地<br/>M6 exit(ClubShift) + request_restore_all"]
    H13 --> H0
```

| 环节 | 标记 | Modmee 重点考虑 | 代码位置 | 风险与正确行为 |
|---|---|---|---|---|
| 上班确认 | **M4** | 三选项一经确认（无论舞台装或保持装束）即 `enter(ClubShift)`，在任何 `request_strip` 之前捕获 Lucia 的 Modmee 基线 | `strip_club.rs::tick_frame` (`ON_SHIFT_FLAG`) | 若先 strip 再 enter，基线会变成残缺状态 |
| 舞台装重申 | **M4** | `reapply_shift_outfit` 与舞台装重申路径幂等调用 `enter(ClubShift)`，不覆盖已有外层基线 | `strip_club.rs::reapply_shift_outfit` | 属于 `nested` / 幂等保护，不应重建 baseline |
| 舞台 / 私人舞中间态 | **M5** | `LapStripStage` 三态与 `SoloCycle` 三态均不得采纳 Modmee 收缩 wardrobe；私人舞使用独立 `private_dance_outfit` 快照 | `strip_club.rs::tick_frame` (`LapStripStage`), `restore_private_dance_outfit_inner` | 下班时恢复的必须是上班前的 Modmee 衣服，而非原生舞台装 |
| VIP Happy Ending | **M7/M13** | 进入 `InVisfVipScene` 时 `ClubShift` 已在外层；若客户为另一主角则 `ProtagonistScene` 嵌套；`scene_stop_preserve_player_outfit()` 避免提前重置玩家基线 | `strip_club.rs::on_scene_stopped`, `lib.rs::stop_scene` | 私人舞结束后淡出 / 淡入返回，不能丢失 Modmee 外观 |
| 下班 | **M6** | `request_restore_all()` 后 `exit(ClubShift)`，重放上班时记录的 Modmee Look12 | `strip_club.rs::clock_out_inner` | 历史故障：下班后仍穿舞台内衣，已由基线重放修复 |

---

## 10. 流程 I：公寓客户（Incall）表演与 VIP

```mermaid
flowchart TD
    I0["Lucia 反向 Fappages 接单<br/>WhatUp! 确认 → 男性付费客户到家"] --> I1["客户进入 bootycall 跟随状态<br/>M8 非 Modmee 管理 ped"]
    I1 --> I2{"公寓内交互点"}
    I2 -- "公寓钢管 + 站立客户" --> I3["Dance on Pole for Client<br/>makeitrain + 3D anm_paper 小费 $25-75<br/>M4/M6 表演期间服装锁"]
    I2 -- "沙发/椅子" --> I4["VISE 三选项<br/>跳私人贴身舞 / VISF 全套 VIP / 暂时不要"]
    I2 -- "站立客户" --> I5["VISE 三选项<br/>私人街头舞与脱衣表演 / VISF 全套 VIP / 暂时不要"]
    I4 --> I6["strip_club::start_apartment_lap_dance<br/>原生配对 1m_1f 贴身舞<br/>LapStripStage 三态 + M5"]
    I5 --> I7["街头热舞与脱衣表演<br/>M4/M6 SoloCycle"]
    I6 --> I8["[X/G] VIP Happy Ending +$250<br/>apt_lap_mode = true"]
    I8 --> I9["流程 J 公共场景引擎"]
    I9 --> I10["on_scene_stopped<br/>bootycall 结算 rate + $250<br/>strip_club 清 apt_lap_mode"]
    I10 --> I11["M6 exit scope + 恢复基线<br/>客户重新加入 CPedGroup 或送离"]
```

| 环节 | 标记 | Modmee 重点考虑 | 代码位置 | 风险与正确行为 |
|---|---|---|---|---|
| 付费客户身份 | **M8** | 男性付费客户没有 Modmee Look12；所有服装恢复必须来自我方进入基线 | `interaction/companion.rs::active_paying_client`, `people/modmee_outfit.rs::is_managed_ped` | 不应对其执行 `arm_look_replay` 或 quarantine 委托 |
| 公寓钢管舞 / 沙发舞 | **M4/M5** | 表演期间对 Lucia 的服装所有权由 `SoloCycle` / 私人舞快照管理；Modmee 不得在表演中途改写 | `strip_club.rs::start_apartment_lap_dance`, `escort.rs::cycle_solo_outfit` | 客户观看与 3D 小费特效不影响 Modmee dress gate |
| VIP upsell 场景 | **M6/M13** | `apt_lap_mode` 场景下 `strip_club::on_scene_stopped` 不重复结算，交由 `bootycall::on_scene_stopped` 记账；恢复后 `pending_rejoin_after_apt_activity` 让客户回到 followers | `strip_club.rs::on_scene_stopped`, `companion.rs::finish_guest` | `visf.log` 出现 `apartment VIP Happy Ending VISF scene finished` |

---

## 11. 流程 J：公共场景引擎（所有玩法的汇聚点）

```mermaid
flowchart TD
    J0["start_scene(guests, actor0, actor1, outfit_choice, anchor, ...)"] --> J1["校验 anchor_filter / roster / 3 人退出点"]
    J1 --> J2["skeleton::set_stage 绑定骨骼<br/>M10 此后每帧 hook_pose_update 合并 Modmee 体形"]
    J2 --> J3["undress::request_lock_actors<br/>清任务 / 关碰撞 / 锁位置 / 记录退出点"]
    J3 --> J4["camera::set_scene + mandy_sink 暂停"]
    J4 --> J5["M9 exit_all_of_kind(SoloCycle)<br/>避免残留三态污染场景基线"]
    J5 --> J6{"M7 is_protagonist_pair?"}
    J6 -- 是 --> J7["M4 actor0 + actor1 分别 enter(ProtagonistScene)"]
    J6 -- 否 --> J8["沿用外层 Scope 或普通锁"]
    J7 --> J9["M5 按 OutfitChoice 执行 request_strip<br/>Auto / MandyBikini / FullNude"]
    J8 --> J9
    J9 --> J10["场景内循环<br/>stage/pack/速度/相机/微调<br/>M12 POV 上身隐藏 sync_pov_hide_upper<br/>F9 服装三态 → request_strip / restore_all"]
    J10 --> J10F["End Scene → finisher<br/>蓄力/抖动/高潮拍点播放 assets/climax 匹配 clip<br/>播完融合回循环 + recovery; 再按跳过"]
    J10F --> J11{"用户退出 / actor despawn / 伴侣遣散?"}
    J11 -- 否 --> J10
    J11 -- 是 --> J11L["queue_after_scene_anims<br/>TASK_KNOCKED_OUT limp (车内/车头跳过, native ID 校验)"]
    J11L --> J12["stop_scene: skeleton/face/audio/camera 清理"]
    J12 --> J13["M13 request_restore_all 或 restore_all_preserving_baseline<br/>对 scoped ped 自动 defer"]
    J13 --> J14["M6 exit(ProtagonistScene) ×2<br/>M9 exit_all_of_kind(SoloCycle)"]
    J14 --> J15["request_unlock_all<br/>延迟解锁直到衣物恢复完成"]
    J15 --> J16["bootycall / escort / strip_club on_scene_stopped<br/>现金结算 + 后续遣散"]
```

| 环节 | 标记 | Modmee 重点考虑 | 代码位置 | 风险与正确行为 |
|---|---|---|---|---|
| 场景绑定 | **M10** | `capture_live_base_for_actor` 在 Modmee `st_hook_build` 之后读取实时体形，避免覆盖 Modmee 的 sculpt/fit/bounce | `animation/skeleton.rs::hook_pose_update` | 依赖 `hook_chain=1` + `pose_front=1`；C3 `0x04DA4DB0` 保持原生供 Modmee 签名校验 |
| 进入前的收束 | **M9** | `exit_all_of_kind(SoloCycle)` 必须在捕获场景 baseline 之前，防止旧主角遗留 scope 遮蔽新基线 | `lib.rs::start_scene` | 否则会 `entered ProtagonistScene` 但 `modmee_look=false` |
| `OutfitChoice` 脱衣 | **M5** | `MandyBikini`：Lucia+男伴保留外衣只脱下装（BottomsOnly）；`FullNude`：双方 Full；`Auto`：按包配置；三人场景对第三位 guest 单独处理 | `lib.rs::start_scene` | 这些都只是**中间态**，不改变 scope 基线 |
| 场景内 F9 换装 | **M5/M6** | `cycle_outfit`（`lib.rs` tick_frame）直接调用 `request_strip` / `request_restore_all`，自身**不 enter/exit scope**；依赖外层 `ProtagonistScene` / `StreetEscort` / `CompanionCycle` / `ClubShift` 提供所有权 | `lib.rs::tick_frame` (`OutfitChoice` 分支) | 若任一入口漏建 scope，F9 换装会与 Modmee dress gate 互相覆盖 |
| POV 上身隐藏 | **M12** | `sync_pov_hide_upper` 按相机模式隐藏 `BODYUPPERS` + 胸毛，退出场景时随 `restore_hidden_props` 恢复 | `lib.rs::tick_frame`, `people/undress.rs::sync_pov_hide_upper` | 不能把 Modmee 的自定义上身衣物当成永久隐藏项 |
| Finisher / 收尾 | **M11/M13** | 高潮 clip 只切 `skeleton::set_stage`，不改衣物 scope；`limp` 在场景解锁后由 `tid == 0` native 锁驱动 | `animation/finisher.rs`, `lib.rs::finisher_scene_frame`, `people/undress.rs::pump_under_natives_lock` | 车内/车头跳过 limp；5 个 native 的 embedded ID 校验失败时安全跳过，不崩游戏 |
| 退出恢复顺序 | **M13/M6** | `request_restore_all` → `exit(ProtagonistScene)` → `exit_all_of_kind(SoloCycle)` → `request_unlock_all`；`request_unlock_all` 会等待 pending restore 完成，避免 `CEventShockingSeenNaked` 逃跑 | `lib.rs::stop_scene`, `people/undress.rs::request_unlock_all` | 顺序颠倒会触发男性顾客衣物丢失或主角裸体解锁 |

---

## 12. 全环节 Modmee 风险速查表

| 流程 | 环节 | 标记 | 关键判据 / 日志 |
|---|---|---|---|
| A 初始化 | Hook 注册 | M1 | `CONFLICT_RVAS`, `modmee.ini hook_chain=1 / pose_front=1`；`APPLY_OUTFIT` 8 参、desc+0x10 允许 0 |
| A 初始化 | 流程外外观编辑 | M3 | `modmee.log` dress gate 正常写；`visf.log` 记录 Look12，不出现 `blocked unauthorized APPLY_OUTFIT` |
| A 初始化 | 主角切换 | M9 | `exited SoloCycle ... -> restoring N baseline piece(s)` / `dropped orphaned scope` |
| B 搭讪 | 收编 + 三态 | M4/M5/M6 | `entered CompanionCycle` / `exited CompanionCycle` 成对；`modmee_look` 按 ped 判断 |
| C 手机 | 生成 NPC / 遣散 | M8/M11 | `request_load_look` 成功；无 `delegated ... external-editor garment item(s)` |
| D Mandy | Pipework + Bootycall | M7/M13 | `arm_post_resume_warp_watch`；Mandy Bootycall 遣散时 `exit(CompanionCycle)` |
| E 双主角 | 对称 scope | M7/M13 | `entered ProtagonistScene` 成对且 `modmee_look=true`；结束时各一次 `exited ProtagonistScene` |
| F 街头舞 | 三态 / 停舞 | M4/M9 | `exit_all_of_kind(SoloCycle)`；切主角后不再残留孤儿 scope |
| G 街头客户 | 生成 / 下车 / 场景 | M4/M6/M8/M11 | `enter/exit StreetEscort` 双人成对；客户可见且不回车；基线完整恢复 |
| H 俱乐部 | 上班 / 私人舞 / 下班 | M4/M5/M6 | `entered ClubShift` → `nested` 中间态 → `exited ClubShift ... restoring N baseline piece(s)` |
| I 公寓客户 | 钢管 / 沙发 / VIP | M4/M5/M6/M8 | `apt_lap_mode` 结算唯一；客户原生衣物不 quarantine |
| J 场景引擎 | 骨骼 / POV / 恢复 | M10/M12/M13 | `hook_pose_update` 链序；`deferring global restore for scoped ped`；先恢复后解锁 |

---

## 13. 实机验证与日志检查清单

按顺序排查时，以 `plugins/visf/visf.log` 为主、`plugins/modmee.log` 为辅：

1. **启动第一帧**：确认 `modmee.log` 的 dress gate 应用成功，且 `visf.log` **没有** `blocked unauthorized APPLY_OUTFIT`。若出现外观正确、衣服是原生的，优先检查 `ACTIVE_SCOPES` 是否残留（M9）。
2. **每次进入服装流程**：`intimacy[outfit-scope]: entered <Kind> for ped=...: N baseline piece(s), modmee_look=<true/false>`。双主角场景应成对出现且均为 `modmee_look=true`（M7）。
3. **流程进行中**：`visf.log` 不应出现 `adopted Modmee look as restore snapshot` 或反复 `replayed Modmee look token`；`modmee.log` 不应改写我方已剥离衣物（M5）。
4. **每次退出服装流程**：`intimacy[outfit-scope]: exited <Kind> ... -> restoring N baseline piece(s), modmee_look=<...>`，随后 `replayed Modmee look token for ped=...`（M6）。
5. **男性顾客 / 非 Modmee NPC**：不应出现 `delegated N external-editor garment item(s)` 或 `holding restore ... vital worn piece(s) still unloaded`（M8）。
6. **主角切换**：`stop_dance_inner` 应输出 `exited SoloCycle` 或 `dropped orphaned scope`；切回后 Modmee 可自由给 Lucia/Jason 换衣（M9）。
7. **骨骼与外观**：场景期间 Modmee 体型/脸/发型与 VISF 动画叠加，无抖动或姿态回弹；退出场景后上身隐藏项与头发/布料抑制全部还原（M10/M12）。

> **尚未实机确认**：0.42.8 下的完整流程回归（README 实测表仍保留 0.42.7）。本轮栈式服装事务部署后需重启游戏，重点验证第 1、4、6 项：启动无 `blocked unauthorized APPLY_OUTFIT`、嵌套流程退出有 `restoring N baseline piece(s)`、流程外 Modmee 可再次自由换装。
