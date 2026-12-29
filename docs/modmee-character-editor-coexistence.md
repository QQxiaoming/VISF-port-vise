# Modmee Character Editor 与 VISF-VISE 插件共存分析报告

日期：2026-12-25  
对象：`modmee-character-editor`（源码 `../modmee-character-editor`，HEAD `2dc53cf`，Release 0.42.6）  
本方：`VISF-port-vise`（`visf-vise.asi`，VISE 0.9.8 / ABI 1.10）  
前提：**我方可以修改源码，对方（Modmee 二进制/源码）不可修改**；允许使用对方公开的 `modmee.ini` 开关，但不视为修改对方程序。

---

## 1. 结论摘要

| 判定 | 说明 |
|---|---|
| 当前**仍不能直接共存** | 已让出 `0x04D9DAB0`（C2）并改掉 F5 默认键；剩余 3 处精确同址 Hook（`0x02778520`、`0x04DA4DB0`、`0x04DA5740`），其中 C1/C4 仍是硬阻塞，另有服装语义竞争。 |
| 默认加载顺序对我不利 | VISE 插件名按字典序加载，`modmee.asi` 排在 `visf-vise.asi` 之前。Modmee 先写入跳板后，我方 `register_hook` 的 `expected` 字节校验必然失败，导致我方必需 Hook 注册失败并中止初始化。 |
| 已单方消除（2026-12-25） | **F5 默认键冲突**（我方默认 `OpenModal` 改为 F11）、**`0x04D9DAB0` 脚本泵硬阻塞**（我方移除该 Hook，全部脚本泵统一迁至已安装的 `scrThread::UpdateAll` 屏障）。 |
| 待单方消除 | **`0x02778520` 与 `0x04DA5740` 同址占用**（需让出/迁至共享 pose 服务）；`0x04DA4DB0` 在对方 `hook_chain=1` 下可暂留。 |
| 我方无法单方消除 | 双方对**同一玩家角色外观/服装/骨骼**的写入语义竞争（Modmee 的 look / dress gate / pose 偏移 vs 我方脱衣 / 场景换装 / 骨骼冻结）。只能降低触发面，无法在单方做到完全无冲突；若对方以 `dress_gate=0` 运行可大幅缓解。 |
| 版本差异 | 备份中的 `ModmeeCharacterEditor-0.38.5` **没有** `hook_chain` 链式兼容（0.42.3 才引入），与上述 4 处重叠全部是硬冲突；0.42.6 默认 `hook_chain=1`、`pose_front=1`、`dress_gate=1`、`lock_leave_front=0`。 |

---

## 2. 对方画像

### 2.1 加载与 VISE 集成

- `modmee.asi` 只是 VISE loader（`source/src/loader.cpp:415` `VISE_PLUGIN_ENTRY`），要求 ABI 1.1+ 与 `register_tick`/`invoke_native`；导入角色能力要求 ABI 1.6+ 与 hooks capability。VISE 0.9.8 / ABI 1.10 满足。
- 只调用 `api.register_tick(on_tick, ...)`（`loader.cpp:461`），不使用我方使用的 `prompt/group/page/phone_app/picture/text_override/pause_entry`。
- 通过 `vise-menu.asi` 的 extension entry 注册一页 `Modmee: Look`（`plugin.cpp:5388,6416`），与我的 `Intimacy` 设置页属于不同扩展页。
- 导入角色时通过 `g_host.register_hook` 注册 4 个额外 VISE Hook：`0x293C10`（`characters/atlas_session.inc:50,68`）、`0x257FE90`、`0x27BDA40`、`0x257FFC0`（`characters/single.inc:416-425`）。与我的 47 个 RVA 均不重叠；VISE 共享 128 Hook 槽，合计约 51/128，容量不是瓶颈。
- 其余大量 Hook 由 Modmee 自写 stub 直接改游戏代码（`entry.inc` / `hooks_start.inc` / `st_patch_all`），**不经过 VISE Host Hook registry**，因此不受 VISE 128 槽管理，也不能被 VISE 链式调度。

### 2.2 默认配置（`plugin.cpp:2002-2240`、`plugin.cpp:2577-2764`）

| 开关 | 默认 | 含义 |
|---|---|---|
| `dress_gate` | 1 | 在 `0x02778520` 挂钩游戏换装，把 Modmee 的 look 与 wardrobe 先套上 |
| `hook_chain` | 1 | 允许在第三方跳板前插自己的 stub（0.42.3 引入，源码标注 GUESS，未在真实 mod 组合下充分验证） |
| `pose_front` | 1 | pose hook 也允许插在第三方跳板前（源码标注 GUESS） |
| `lock_leave_front` | 0 | 不接受第三方改动 `0x04D9DAB0` 后启动 |
| `editor_key` | F5 | 编辑器开关键 |
| `pad` / `pad_open` | 1 / `RB+RIGHT` | 手柄打开编辑器组合 |
| `pad_lock` / `f5_thread_release` | 1 / 1 | 编辑器打开时用游戏原生 `CCL_KEY`/`CCL_REASON` 锁玩家输入 |
| `hair_hit` | 1 | 头发碰撞 Hook（`0x04EE4640`、`0x04EE49C0`） |

### 2.3 对方 Hook 站点统计

`source/src` 中共 86 处 `Site{...}` 定义（含只读签名检查与直接调用），实际写入的起点由 `hooks_start.inc`、`dressgate.inc`、`posehook.inc`、`hairhit.inc`、`entry.inc` 等按配置安装。与我方 47 个 Hook + `0x0375D280` 文本 Hook 交叉比对，**精确重叠 4 处**（见下节）。

---

## 3. 精确同址冲突矩阵

我方 47 个 Hook 全部经 VISE `register_hook` 安装（`vise-plugin/src/lib.rs:573`）。VISE `Core::add_hook`（`VISE/core/src/offline_core.cpp:906`）与 `JumpHook::install`（`VISE/core/src/jump_hook.cpp:60-90`）会校验 `expected_prologue` 全部字节，并用 5 字节 `0xE9 rel32` 覆盖入口；**同一 RVA 已被占用时直接返回 `VISE_ERR_NOT_FOUND` / `VISE_ERR_ALREADY_REGISTERED`，不支持 chaining**。

| # | RVA | 我方用途与文件 | Modmee 用途与文件 | 后果 |
|---|---|---|---|---|
| **C1** | `0x02778520` | `rva::RVA_APPLY_OUTFIT`：`undress::hook_apply_outfit`，防止裸体/脱衣场景演员被游戏重穿（`lib.rs:3560`、`undress.rs:3852`） | `dressgate.inc:31` `S_APPLY_OUTFIT`，dress gate 核心，`dress_gate=1` 默认必装 | **硬阻塞**。Modmee 先装→我方 Hook 注册失败、整包初始化中止；我方先装→0.42.6 `hook_chain=1` 可能链式插入，但双方换装语义仍冲突（见 §4.2） |
| **C2（已解除）** | `0x04D9DAB0` | 原 `RVA_UNLOCK`：`undress::hook_unlock`；**已移除该 Hook**，所有脚本线程泵统一迁至 `scrThread::UpdateAll` 屏障的 `undress::pump_under_natives_lock()`，仅保留 `RVA_UNLOCK` 常量用于调用原始解锁函数 | `plugin.cpp:186` `S_LOCK_LEAVE`，**不写 Hook**，但 `editor_pool_ok()` / `pool_sites_at()` 对它做强制签名校验（`plugin.cpp:662-714`） | 原为**硬阻塞且无法通过对方 ini 解决**（`lock_leave_front=1` 要求 `now[5]==0xCC`，VISE 5 字节 `E9` 不满足）。我方不再写入该入口，Modmee 签名校验可通过 |
| **C3** | `0x04DA4DB0` | `RVA_CR_SKELETON_UPDATE`：`skeleton::hook_skel_update`（骨骼顺序与场景冻结） | `posehook.inc:10` `S_SKEL_UPDATE`，**不写 Hook**，仅作为安装 `S_SKEL_POSE` 的前置签名检查；`call_fronted()` 在 `hook_chain=1` 时识别 5~12 字节 `E9`（`plugin.cpp:590-600`） | **条件兼容**。我方 5 字节 `E9` 可被 0.42.6 `hook_chain=1` 识别；若对方 0.38.5 或 `hook_chain=0`，Modmee posehook 直接报 "the pose routine is not what this build expects" |
| **C4** | `0x04DA5740` | `RVA_CR_SKELETON_POSE_UPDATE`：`skeleton::hook_pose_update`（场景骨骼冻结） | `posehook.inc:11` `S_SKEL_POSE`：`pose_front=1` + `hook_chain=1` 时插入 stub，承载面部滑块、身体高度、bounce、衣服贴合 | **硬阻塞（三方同址）**。这是审计文档 §8.3 已记录的 P0 入口，同时被 VISE `AnimPoseBridge` 与 Kerosene 使用。任一方先装都会让后装者失败；三方即使链式成功，pose 写入顺序与语义也互相覆盖 |

---

## 4. 非同址冲突

### 4.1 输入与 UI

| 冲突点 | 我方 | Modmee | 评估与避让 |
|---|---|---|---|
| **F5 默认同键（已解除）** | 原 `keybinds.rs:520` `Action::OpenModal = 0x74 (F5)`；**已改为 `0x7A (F11)`**，旧默认 F5 / 更早 F7+F10 布局在 `parse_ini` 时自动迁移到 F11 | `editor_key=F5`，同样 `GetAsyncKeyState(VK_F5)`（`creator.inc:3412`） | 已单方避让：F11 同时避开 Modmee F5、LARP/VODKA 模拟器 F5–F10、Kerosene F4 与 VODKA-Safe 禁用键 F7/F10；默认 `controller_swap_modifiers=false` 且 `PadAction::OpenModal=NONE`，不与 `pad_open=RB+RIGHT` 冲突 |
| `RB+RIGHT` 手柄组合 | `PadAction::OpenModal = NONE`；`PadAction::NextStage` 默认 `LB+DpadRight`，仅当 `controller_swap_modifiers=true` 才变 `RB+DpadRight`（`keybinds.rs:592-596`） | `pad_open=RB+RIGHT` 默认开编辑器 | 默认**不冲突**；仅在我方开启 modifier swap 时精确冲突。兼容模式锁定 `controller_swap_modifiers=false` 或把 NextStage 改键即可 |
| 输入锁 | `CControl::Update`（`0x0085EA30`）做场景内控制锁 | `cc_lock()` 用游戏原生 `CCL_KEY` / `CCL_REASON_ADD/REMOVE` 锁玩家 reason 0/2（`creator.inc:14020-14050`） | 中低风险：双方使用不同 reason 记录，一般不会互清；但 F5 打开瞬间与场景切换重叠时可能出现一次输入丢失 |
| DualSense vtable / Raw Input | `input/dualsense.rs` 写 `ioPad::Update`/`ApplyEffects`；`input/mouse.rs` tap `GetRawInputData` IAT | 不写 DualSense vtable、不 tap Raw Input，只读 `GetAsyncKeyState` 与手柄状态 | **无直接冲突** |
| vise-menu 扩展 | `Intimacy` 设置分组（`lib.rs:2667`） | `Modmee: Look` 扩展页（`plugin.cpp:6416`） | 不同页，可共存；共用同一 vise-menu 扩展槽池，扩展数偏多时需注意上限 |

### 4.2 外观 / 服装 / 骨骼语义竞争

即使 C1/C4 通过链式 hook 让两方都装入，仍有**语义层竞争**，且这是单方无法彻底消除的：

1. **玩家换装**：Modmee `dress_gate=1` 在 `0x02778520` 拦截游戏的换装请求，把 Modmee look / wardrobe 应用到玩家；我方 `undress.rs` 通过 `ReqApply`（`0x027782F0`，不重叠）和 `APPLY_OUTFIT` guard 管理玩家与同伴的脱衣、裸体、场景服装恢复。玩家穿着 Modmee 自定义角色时，我方脱衣/恢复服装可能被 dress gate 重新覆盖，或反之。
2. **骨骼 / 物理**：Modmee posehook 在 `0x04DA5740` 写入面部/身体/抖动/衣服贴合偏移；`hairhit.inc` / `jiggle.inc` / `skin.inc` / `haircol_game.inc` 改头发碰撞与身体物理。我方 `skeleton.rs` 在场景期间对同一批骨骼做冻结与头发/布料抑制（`0x04ED_DD90`、`0x051F_C540`、`0x02BA_5D80` 等）。同一角色同时被两方写骨骼时，谁在链尾谁生效，可能出现抖动或姿态回弹。
3. **实体可见性 / 销毁**：Modmee 的隐藏副本用 `SET_ENTITY_AS_MISSION_ENTITY` + `SET_ENTITY_VISIBLE`（按 script-key 列表）管理；我方换班暂存用 `SetIsVisibleForModule` bit15，despawn guard 只保护我方场景中的特定 ped。**两者机制隔离，基本无冲突**。

---

## 5. 加载顺序推演

| 顺序 | 结果 |
|---|---|
| **Modmee 先（默认，`m` < `v`）** | Modmee 写入 `0x02778520` / `0x04DA5740` 跳板并校验 `0x04D9DAB0`（现已通过）。我方随后 `register_hook` 在 C1/C4 处 `expected` 字节不匹配 → 必需 Hook 失败 → `abort_plugin_init()`，**我方整包不启动**。 |
| **我方先（需改文件名/加载顺序）** | 我方剩余 46 个 Hook 全部成功。Modmee 0.42.6 `hook_chain=1` 尝试在 C1/C4 前插 stub（实验性），语义竞争仍在。 |

结论：C2 已让出、F5 已避让；**仅靠调整加载顺序仍无法达成完整共存**，还需我方让出 C1/C4 入口。

---

## 6. 我方避让方案（按优先级）

### P0-1：让出 `0x04D9DAB0` 脚本泵入口（解除 C2 硬阻塞）— ✅ 已落地

- 原状：`undress::hook_unlock` 是我方所有脚本线程原生调用的唯一安全点（持 `RVA_NATIVES_LOCK`、脚本线程）。
- 已实施：利用已安装的 `scrThread::UpdateAll`（`RVA_SCR_UPDATE_ALL`, `tid == 0`）屏障，把 `undress::pump_under_natives_lock()` 扩展为统一脚本泵（undress / bootycall / escort + tid0 / flirt / strip_club / strangers / person_capture + `refresh_native_context_prompt_occupied`），由 `mandy_sink::hook_scr_update_all` 每帧调用；移除 `RVA_UNLOCK` Hook 与 `ORIG_UNLOCK`，仅保留 `RVA_UNLOCK` 常量用于调用原始解锁函数。
- 附带收益：`pump_one_locked(now, true)` 在 `tid == 0` 直接执行 entity freeze/unlock 命令，不再需要延迟一帧。
- 待实机验证：确认无 Modmee 时所有既有脚本泵时机与行为一致，以及同时加载 Modmee 时无 `leave mismatch`。

### P0-2：让出 `0x02778520` 与 `0x04DA5740`（解除 C1/C4 硬阻塞）

- `0x02778520`：我方 `hook_apply_outfit` 的「防重穿」逻辑改为不依赖同址 Hook——例如通过 `ReqApply`（`0x027782F0`，不重叠）与 `undress` 状态队列主动维持脱衣状态，或改用 VISE/只读事件观察。让出后 Modmee dress gate 可独占该入口。
- `0x04DA5740`：与既有 P0 计划一致，迁至 VISE 共享 pose 服务（owner/分段调度）或完全放弃骨骼 pose Hook；同时能一并消除与 `vise-luau` / Kerosene 的三方冲突。
- `0x04DA4DB0`（C3）：我方 5 字节 `E9` 可被 Modmee `hook_chain=1` 识别，暂不需让出；若希望兼容 0.38.5 或 `hook_chain=0`，需同步让出。

### P1：改我方默认 F5 键位 — ✅ 已落地

- `mods/intimacy/src/input/keybinds.rs` 把 `Action::OpenModal` 默认从 `0x74 (F5)` 改为 `0x7A (F11)`；`parse_ini` 会把旧默认 F5 与更早 F7 + Backspace/F10 布局自动迁移到 F11 + Backspace。F11 同时避开 Modmee F5、LARP/VODKA 模拟器 F5–F10、Kerosene F4 与 VODKA-Safe 禁用键 F7/F10。
- 同步更新 `OPEN_MODAL` 兼容候选顺序、`docs/input-controls.md` 与单测 `default_modal_key_avoids_modmee_and_runner_hotkeys`。
- 原有手柄约束保持不变：`controller_swap_modifiers=false`，`PadAction::OpenModal=NONE`，不与 `pad_open=RB+RIGHT` 冲突。

### P2：降低服装与骨骼语义竞争

- 在 Modmee F5 编辑器打开期间（可检测其窗口/进程状态或 `CCL_KEY` 锁），我方暂停对玩家角色的外观/服装写入，仅保留场景 NPC 逻辑。
- 场景中若玩家启用 Modmee 自定义 look，我方脱衣/恢复服装改为通过游戏服装队列请求，不做强制覆盖，并在退出场景后让 Modmee dress gate 自行恢复 look。
- 该部分无法做到完全无冲突，需以实机组合测试为准。

---

## 7. 对方公开 ini 开关（不改二进制，仅配置）

以下开关可作为部署侧配套，但**不能替代我方对 C1/C4 的代码避让**：

| 开关 | 建议值 | 作用 |
|---|---|---|
| `dress_gate` | `0` | 彻底关闭 `0x02778520` dress gate，避免与我方换装语义互抢（代价：Modmee look 不再随游戏换装自动套用） |
| `hook_chain` | `1` | 保持默认，允许 Modmee 链式插入第三方跳板 |
| `pose_front` | `1` | 保持默认，允许 pose hook 链式 |
| `pad` / `pad_open` | `1` / `RB+RIGHT` | 我方默认不冲突，可不改；若手柄组合冲突可设 `pad_open=off` |
| `editor_key` | `F5` | 我方已改为 F11，无需改对方键位 |
| `lock_leave_front` | 任意 | 我方已不再写入 `0x04D9DAB0`，Modmee 对该入口的签名校验可直接通过 |

---

## 8. 验收清单

1. 同时加载 `modmee.asi`（0.42.6）与 `visf-vise.asi`：`modmee.log` 不再出现 `leave mismatch`（C2 已解除）；C1/C4 让出前，`visf.log` 仍会在 `0x02778520` / `0x04DA5740` 处报 `entry-byte check failed` 并 `abort_plugin_init()`。
2. 仅加载我方插件：`visf.log` 显示 `46/46 hooks placed + ...`，无 `abort_plugin_init`；脚本泵经 `scrThread::UpdateAll` 正常驱动脱衣/约会/俱乐部/提示。
3. 按 F5 只打开 Modmee 编辑器，按 F11 只打开我方 Intimacy 菜单；按 F4 扩展菜单正常。
4. 打开 Modmee F5 修改身体/服装并关闭，随后进入我方俱乐部/约会场景，验证脱衣、恢复服装、骨骼冻结、换班暂存/恢复均无异常。
5. 反向验证：先进入我方场景再打开 Modmee F5，确认双方不互相清锁、不崩溃。
6. 若使用 0.38.5 备份，需先升级到 0.42.6；0.38.5 无链式兼容，不适用本报告方案。

---

## 9. 证据索引

- 我方：`mods/intimacy/src/lib.rs`（Hook 表）、`mods/intimacy/src/runtime/rva.rs`（RVA 常量）、`mods/intimacy/src/people/undress.rs`（`hook_apply_outfit` / `pump_under_natives_lock` / `with_natives_lock`）、`mods/intimacy/src/runtime/mission/mandy_sink.rs`（`hook_scr_update_all`）、`mods/intimacy/src/input/keybinds.rs`（`for_preset` / `migrate_legacy_conflicting_defaults` / `OPEN_MODAL`）、`vise-plugin/src/lib.rs:573`、`docs/vise-native-compatibility-audit.md` §4/§8。
- 对方：`source/src/loader.cpp:415,461`、`source/src/plugin.cpp:185-186,555-600,662-760,2002-2240,2577-2764,5388,6416`、`source/src/hooks_start.inc`、`source/src/entry.inc:1-20,159-235`、`source/src/dressgate.inc:31,110-160`、`source/src/posehook.inc:10-11,425-465`、`source/src/creator.inc:3412,14020-14050`、`source/src/characters/single.inc:416-425`、`source/src/characters/atlas_session.inc:50,68`。
- VISE：`core/src/offline_core.cpp:906-965`、`core/src/jump_hook.cpp:60-90,97`、`core/include/vise/offline_core.hpp:224,238`。

---

## 10. 本轮已落地改动（2026-12-25）

| 项 | 文件 | 改动 |
|---|---|---|
| P0-1（C2） | `mods/intimacy/src/people/undress.rs`、`runtime/mission/mandy_sink.rs`、`lib.rs` | 移除 `RVA_UNLOCK` Hook 与 `ORIG_UNLOCK`；`pump_under_natives_lock()` 扩展为全部脚本线程泵的唯一入口，由 `hook_scr_update_all` 每帧调用；保留 `RVA_UNLOCK` 常量供解锁函数调用；清理 `has_work` 死代码与过期注释 |
| P1（F5） | `mods/intimacy/src/input/keybinds.rs`、`docs/input-controls.md` | `OpenModal` 默认 F5 → F11；`parse_ini` 自动迁移旧默认 F5 / 更早 F7+F10 到 F11+Backspace；`OPEN_MODAL` 候选顺序调整；新增单测 `default_modal_key_avoids_modmee_and_runner_hotkeys` |
| 构建链 | `local-build-deploy.ps1` | `Invoke-Cargo` 改用 `Start-Process -Wait -PassThru`，避免 cargo 进度输出在 `$ErrorActionPreference = 'Stop'` 下被误判为终止错误 |

验证：`372 + 12 + 4` 单测全部通过，release 0 警告；部署 `visf-vise.asi` SHA256 `7B4A7775BB3E00D1B65FD3E6B996B057C2A695AB9511E468B6FB4C407A0BDE2E`（25 个动画包，SHA256SUMS 校验通过）。

仍待处理：C1（`0x02778520`）、C4（`0x04DA5740`）、C3 在 `hook_chain=0` / 0.38.5 下的兼容性，以及 §4.2 外观/骨骼语义竞争。

---

## 11. 其他插件的共存做法与本生态调研

### 11.1 四类实际做法

| 做法 | 代表实现 | 机制 | 对我方的适用性 |
|---|---|---|---|
| **A. 跳板前置链（hook in front）** | Villain Wear `mods/villain-wear/windows/src/hook.rs`（`hook_entry_chainable` / `hook_entry_after_chainable`）；Modmee 0.42.3 `source/src/entry.inc` + `core/steady.hpp::jump_at`；VISE 内核 `core/src/inline_hook.cpp:326` `InlineHook::install_lmb_relay` | 检测到入口已有 5 字节 `E9 rel32`（VISE）或 14 字节 `FF25 abs64`（Kerosene/Villain Wear/Modmee）纯跳板时，只覆盖对方跳板占用的字节，把跳板目标当作"原函数"调用；非跳板改动仍拒绝 | 可用于 C1/C4，但 Modmee 自标 `GUESS / Experimental: not tried in the game beside those mods yet`，且只解决装机、不解决语义竞争 |
| **B. 内核共享服务 + owner 仲裁** | VISE `core_dll.cpp` 的 `AnimPoseBridge`（`vise_anim_pose_api_v1`：`set_override` / `clear_ped` / `clear_owner` / `is_hook_active`）、`ShopCatalogBridge`、`ItemCatalogBridge`、`WeaponRegisterBridge`、`clothing_inventory` / `model_outfits` / `outfit_collections` / `native_items`；`compat/vicehook` 的 `get_anim_pose_api`、`compat/scripthookvi` 的 `register_script`/`register_tick`/`register_key` | 内核独占一处游戏 Hook，插件按 owner 注册/清除，不再各自写同一入口 | **C4 的官方出路**：`AnimPoseBridge` 独占 `vise::kPoseFkRva` 并向 `vise-luau.asi` 与 ViceHook 插件（Kerosene）提供共享 API；我方退出 `0x04DA5740` 三方争夺即可兼容三者（需评估 FK 覆盖能否替代场景骨骼冻结） |
| **C. 特性级故障隔离 / 降级** | Villain Wear `guard.rs` / `vise_link_logic.rs` / `script_host.rs`；Modmee `core/fault.hpp` / `steady.hpp` / `steady.inc` 与 `dress_gate` / `hook_chain` / `pose_front` / `lookup_front` 开关；`home-makeup` `home_makeup.c:1534` 逐个 `install_one` 仅记日志 | 单个 Hook 或特性失败只在本地捕获并停该特性，其余功能继续 | 我方当前 `entry-byte check failed → 0/N hooks placed` 整包 `abort_plugin_init()` 是冲突被放大的主因；应把 46 个 Hook 分必需/可选两级 |
| **D. 配置避让 + 明确诊断** | Modmee `modmee.ini`：`editor_key` / `pad_open` / `dress_gate` / `lock_leave_front` / `off_note=1`（冲突时按 F5 屏幕提示原因与修复建议）、`pool_hint()`；`lookup_front` 绕过 ExtendedShops 纹理查找 Hook | 不写冲突入口，或只在已知跳板形状上放行，并给出可执行的 ini 建议 | 与上一轮已做的 P0-1（让出 `0x04D9DAB0`）+ P1（F11）一致 |

### 11.2 与本插件（Modmee）已兼容 / 有兼容路径的插件

- **Villain Wear**（GPL，双向致谢）：Modmee 0.42.3 的两项安全设计（故障隔离、前置链）直接来自其公开源码；`lock_leave_front=1` 的 `e9 + cc` 形状即针对此类普通跳板。
- **Kerosene**：`entry.inc:6` 明确提到 "Kerosene hooks it and the two routines the hair and the lashes need as well"（#127）。Kerosene 走 VISE 的 `AnimPoseBridge` 共享 API（`vicehook_options.get_anim_pose_api`），与 vise-luau 共享内核 pose 服务；同址 `0x04DA5740` 仅靠 `hook_chain=1` 实验性兼容。
- **ExtendedShops**：#124 的 `lookup_front=1` 让 Modmee 绕过对方纹理查找 Hook；导入角色仍需关闭 ExtendedShops 1.2（第二处 Hook 无法绕过）。
- **LMB / VIctory Suspect / ViceHook 0.27**：#127 之前的 `outfit pool MISMATCH` 由 `vise_target_image` + `pool_code_at`（校验可执行内存而非只看字节）解决；`lock_leave_front=1` 已有一名玩家同时运行两个 mod 的实机报告，作者自称未亲自复现。
- **home-makeup**：11 个 `register_hook` 独立安装、失败仅记日志，不与 Modmee 争用本报告列出的 4 处 RVA。

### 11.3 关键结论

1. VISE `JumpHook::install`（`core/src/jump_hook.cpp:25-64`）要求 `expected_prologue` 全字节匹配，插件间 `register_hook` 不支持 chaining；因此**同址冲突只能靠「让出入口」「跳板前置链」或「迁到内核共享服务」三选一**。
2. `lock_leave_front=1` 只认 `e9 + cc`（6 字节跳板 + 第 6 字节 `0xCC`），VISE 5 字节 `E9` 不满足，这正是我方 C2 必须让出而不能靠对方 ini 解决的原因；上一轮让出 `0x04D9DAB0` 与生态做法一致。
3. Modmee 的链式兼容均标为实验性，且作者明确说明"未在真实 mod 组合下实机验证"；**单方让出入口仍是可靠性最高的方案**。
4. 我方后续优先级：C4 迁至 VISE `AnimPoseBridge`（或放弃 pose Hook）＞ C1 在部署侧 `dress_gate=0` 配合 `ReqApply` 维持脱衣状态并让出 `0x02778520` ＞ 最后才考虑自写前置链式 stub；同时把 Hook 安装改为分级降级，避免单点冲突拖垮整包。

### 11.4 证据索引（补充）

- Villain Wear 致谢与思路：`modmee-character-editor/NOTICE-villain-wear.md`（`hook_entry_chainable` / `hook_entry_after_chainable`、`guard.rs` / `vise_link_logic.rs` / `script_host.rs`）、`README.md:72,1531-1532`。
- Modmee 链式实现：`entry.inc:1-40`、`core/steady.hpp:160`、`plugin.cpp:575-625`、`dressgate.inc:114-123`、`posehook.inc:425-465`、`hairhit.inc:98-105`、`README.md:102-103,1221,1236,1293,1301`。
- VISE 内核：`core/src/jump_hook.cpp:25-105`、`core/src/inline_hook.cpp:326-420`、`core/src/core_dll.cpp:2767-3045,8540-8558,9429-9495`、`core/include/vise/anim_pose.hpp`、`compat/vicehook/include/vise/compat/vicehook_bridge.h:96-98`。
- 其它插件：`home-makeup/home_makeup.c:1534-1595`。

---

## 12. 分支 `refactor/modmee-coexistence` 大重构实现（2026-12-25）

基线提交 `c3b790f`（已含 C2 让出与 F11 默认键）。本分支采用生态中的 **B（前置链）+ C（特性级故障隔离）** 组合，把「任一同址 Hook 失败 → 整包 abort」改为「分级安装 → 纯跳板前置链 → 特性降级」。

### 12.1 架构改动

| 层 | 文件 | 实现 |
|---|---|---|
| 策略 | `mods/intimacy/src/runtime/hook_policy.rs`（新增） | `HookTier::{Required, Coexist}`、`Feature`（7 类外观/骨骼特性）、`CONFLICT_RVAS`（9 处）、`FEATURE_DEGRADED` 位掩码、`remediation_hint()`、`feature_active()` |
| 预检 | `mods/intimacy/src/runtime/rva.rs` | `verify_all_entries_excluding(base, excluded)`：跳过 `CONFLICT_RVAS`，其余 227 处游戏构建签名照常全量校验；冲突入口改由逐 Hook 校验 |
| 安装 | `mods/intimacy/src/lib.rs` | `install_hook()`：先常规 `detour_rip`，若 `Coexist` 且入口已被占用则 `detour_chainable`；仍失败时 `Required` 进 `failures`（abort），`Coexist` 标记特性降级并只记录 `degraded`；`InstallReport` 扩展 `chained`/`degraded` |
| 链头 | `vise-plugin/src/lib.rs` | `vise_detour_chainable()`：识别 `E9 rel32`（VISE，5B，兼容 `0xCC` 热补丁填充）、`FF25 abs64`（Modmee/Villain Wear/Kerosene，14B）、`48 B8 abs64 FF E0`（12B）；分配 28B 可执行 trampoline 重现对方跳板并回跳 `target+len`，`ORIG_*` 指向该 trampoline，使双方串行执行；拒绝非纯跳板、镜像外目标与链环；`restore_chained_hooks()` 在卸载/abort 时恢复原字节并释放内存 |
| 宿主接口 | `src/host.rs` | `set_chainable_detour` / `detour_chainable` / `chainable_detour_available`，由 `vise-plugin` 注入 |
| C1 降级 | `mods/intimacy/src/people/undress.rs` | `OutfitGuard` 降级时 `enforce_keep_stripped` 轮询 450ms → 150ms，解除 `nude_retries` 上限，走既有 `ReqApply` 原子批次主动维持脱衣状态 |
| C3/C4 降级 | `mods/intimacy/src/animation/skeleton.rs` | `SkeletonPose` 降级时 `hook_skel_update` 跳过我方半套骨骼写入与物理重建，直接执行原函数，避免姿态/头发物理不一致 |
| 诊断 | `vise-plugin/src/lib.rs`、`mods/intimacy/src/lib.rs` | 输出 `front-chained N hook(s)`、`degraded N feature hook(s)` 与逐特性修复建议；`visf.log` 记录 `placed/total (chained, degraded=[...])` |

### 12.2 分级清单

- **Coexist（9 处，可链式/可降级）**：`0x02778520` `APPLY_OUTFIT`、`0x027782F0` `ReqApply`、`0x04DA4DB0` `crSkeleton::Update`、`0x04DA5740` `crSkeleton::PoseAndUpdateFused`、`0x0011B580` `crExpressions::ProcessAll`、`0x04EDDD90` `smhGroomInstance::UpdateBBox`、`0x051FC540` `smhGroomInstance::BuildSimDispatch`、`0x02BA5D80` `SecMo::SyncNodeFlags`、`0x02BA64C0` `SecMo::InitNodeFlags`。
- **Required（其余全部）**：`scrThread::UpdateAll` 脚本泵、`CControl::Update`、相机 tick、提示/UI/电话、despawn guard、俱乐部舞台解锁等；任一失败仍拒绝部分初始化，避免带病运行。

### 12.3 验收要点（需实机确认）

1. **同时加载 Modmee 0.42.6（`hook_chain=1`、`pose_front=1`）与我方**：`visf.log` 不再出现 `abort_plugin_init()`，而是显示 `front-chained N hook(s)` 或 `degraded N feature hook(s)`；`modmee.log` 无 `leave mismatch`。
2. **链式顺序**：Modmee 先装跳板 → 我方在链头写入 5 字节 `E9` → `ORIG_*` 重现 Modmee 跳板。调用顺序为「我方 → Modmee → 原函数」；需实机确认外观/服装语义竞争是否可接受（若出现服装回弹或骨骼抖动，部署侧设 `dress_gate=0` / `pose_front=0`）。
3. **降级路径**：把入口人为改成非纯跳板字节（或 Modmee `hook_chain=0`）应触发 `Coexist` 降级而非 abort，且脱衣/约会/俱乐部主流程仍可用。
4. **无 Modmee 基线**：`visf.log` 显示 `46/46 hooks placed (0 front-chained, 0 coexist-degraded)`，行为与重构前一致。

### 12.4 已知边界

- 前置链只解决**装机层**冲突，不消除 §4.2 的服装/骨骼语义竞争；链尾写入顺序仍决定最终外观。
- 若 Modmee 0.38.5（无 `hook_chain`）先加载，C1/C4 入口不是纯跳板，会走降级而非链式；核心玩法保留，但对应外观特性关闭。
- VISE `AnimPoseBridge` 按需安装（首次 `set_override` 时写 `0x04DA5740`）；若在我方装完后才激活，可能改写我方链头。此时需实机验证谁在链头以及是否需要我方让出 C4 并改走共享 pose API。

### 12.5 泵迁移后的回归修复（实机日志驱动）

无 Modmee 基线（`46/46 hooks placed, 0 degraded`）实机日志暴露两类回归，均已修正：

1. **穿衣恢复长延迟**：`restore_blocked_by_unloaded` 等待 vital piece 的 item def 流送（8 s 上限）期间，每帧 2 次 `pump_one_locked` 共打出 400+ 条 `holding restore` WARN；且 `enforce_keep_stripped` 每 450 ms 无条件再 push 一份相同的 `restore_snapshot` 原子批次，导致等待结束后连续 20 次重复全量重建（实测 05:00:34→05:00:52，18.7 s）。修复：WARN 节流至 1 Hz；同一 ped 只保留一份待处理 `restore_snapshot`，仅在 steps 变化时更新。
2. **约会目标室内不跟随**：VISE `register_tick` 依赖「带资源容器的 rich script」派发（`vise.log` 显示大量 `game script contexts passed over`），仅由 `on_vise_tick` 驱动的 `bootycall` 跟随状态机在进卧室等上下文切换时停滞；且原生 `CPedGroup` 在 `in_group=true` 时不走既有 navmesh 补发分支，`is_companion_fleeing_away` 又要求目标移动 >= 1.5 m，静止掉队无法自救。修复：`pump_under_natives_lock`（`tid == 0` UpdateAll 屏障，100% 帧覆盖）同时驱动 `bootycall::pump_script_thread_locked`；新增 `in_group` 掉队追赶（安全屋内 > 5.5 m / 室外 > 8 m，2 s 节流）直接下发 `TASK_FOLLOW_NAV_MESH_TO_COORD`，不调用 `CLEAR_PED_TASKS`。

---

## 13. Modmee 0.42.7 装机与完全重构（2026-12-25）

### 13.1 安装状态

- 线上最新发布版 **v0.42.7**（2026-12-25 03:42 UTC），官方包 `ModmeeCharacterEditor-0.42.7-Universal.zip`，SHA256 `7654b96d65889da805b17e10ae5a103f6bc6a19eafb371a83de3d701642ca25b`（与 GitHub release `digest` 一致）。
- 已按 `payload/files.sha256` 逐文件校验并安装 11 个文件到 `Larp/bin/plugins/`：`modmee.asi`、`modmee_core/modmee_core.dll`、`modmee_core/modmee_garment.exe`、`modmee_core/additem-hosts.txt`、`modmee_controls_default*.txt`、`modmee_language*.tsv`、`modmee_people.txt`、`modmee_src_shape.txt`。
- 0.42.7 默认配置：`hook_chain=1`、`pose_front=1`、`dress_gate=1`、`editor_key=F5`；我方默认 `OpenModal=F11`，F4 扩展菜单归属不同插件，互不占用。
- 0.42.7 相对 0.42.6 未改动 `entry.inc` / `plugin.cpp` 中 `call_fronted` / `site_fronted` / `entry_plan` 的链式判定，本报告关于跳板形状的结论继续适用。

### 13.2 装机层：解除镜像边界限制

- 原 `vise_detour_chainable` 要求对方跳板目标落在游戏镜像内；而 Modmee 0.42.3+ 将 stub 用 `VirtualAlloc` 分配在游戏镜像外，入口写 `FF25 abs64`。在默认加载顺序（`m` < `v`）下，我方 C1/C4 链式必然失败并降级。
- 改为 `is_executable_code(dest)`：用 `VirtualQuery` 确认目标在已提交且具 `PAGE_EXECUTE*` 权限的页内，仍保留 `target` 必须在游戏镜像内、链环检测、纯跳板形状识别；新增单测 `external_stub_page_is_executable_code`。
- 结果：Modmee 先装 → 我方在 C1/C4 入口前置链成功，不再因「跳板目标在游戏镜像外」降级。

### 13.3 骨骼合并：Modmee 体型 + 我方场景动画

- 依据 Modmee `posehook.inc::st_hook_build`：pose stub 先 `call [tramp]` 执行游戏原 pose 函数，再 `call cb` 写入 sculpt/fit/bounce 骨偏移，最后 `ret`。因此链式调用顺序为「我方 chain head → `ORIG_POSE_UPDATE` → Modmee stub（游戏原函数 + Modmee 骨偏移）→ 我方 `capture_live_base_for_actor` + `apply_pose_to_skeleton(true)` + `rebuild_skeleton_with_physics`」。
- 我方 `PRESERVE_BODY_MORPHS` 与 `capture_external_body_scales` 会保留外部体型骨骼缩放；场景姿态在 Modmee 写完之后叠加，双方按序合并而非互相覆盖。
- 仅当 C4 完全无法链式（0.38.5 / `hook_chain=0` / AnimPoseBridge 抢先写入非纯跳板）时，`hook_skel_update` 仍降级到游戏自身骨架更新，避免半套骨骼与 groom 物理不一致。

### 13.4 服装仲裁：复用 Modmee 外观作为脱衣与恢复基线

- 新增 `hook_policy::COEXIST_ACTIVE`：仅当任一 `Coexist` 入口检测到第三方占用（链式或降级）时置位；单插件基线保持 `false`。
- `hook_apply_outfit` 在共存模式下对脱衣中的 actor **放行**外部 `APPLY_OUTFIT`（Modmee dress gate 的 look / body / skin 得以落地），并在成功后置 `COEXIST_REDRESS_PED`，由 `enforce_keep_stripped` 立即重断言脱衣状态（只脱衣物，不覆盖 Modmee 体型/肤色）；单插件模式仍直接返回 0，零闪烁。
- 场景开始时的 `WornBefore` 快照采自 Modmee look，退出场景恢复即回到 Modmee 外观，而不是游戏原生服装。
- 新增单测 `outfit_apply_coexist_allow`、`coexist_mode_tracks_foreign_entry_ownership`。

### 13.5 实机合并验证清单

1. 同时启动游戏与两插件后查 `visf.log`：应出现 `front-chained` 且 `degraded` 中**不含** `scene skeletal pose / physics`；`modmee.log` 不应出现 `leave mismatch` 或 `dress gate: not in place`。
2. 按 **F5** 打开 Modmee 编辑器，调整体型/肤色/服装并关闭；按 **F11** 打开我方 Intimacy 菜单。
3. 进入我方俱乐部/约会场景，确认：Modmee 体型与肤色保留、脱衣后 nude piece 与体型贴合、场景骨骼动画正常播放、头发/布料无异常抖动；退出场景后服装恢复为 Modmee 外观。
4. 反向验证：先进入场景再按 F5 打开 Modmee，确认不互清输入锁、不崩溃。
5. 若出现服装单帧回弹：设 `modmee.ini dress_gate=0`；若出现骨骼抖动：设 `pose_front=0` 并保存 `visf.log` 中的 `chained`/`degraded` 行用于定位。

---

## 14. 首次双插件实机日志定位：让出 C3 `0x04DA4DB0`（2026-12-25）

### 14.1 实机现象与证据

同时加载 `visf-vise.asi` + Modmee 0.42.7 后，Modmee 编辑器可打开但体型/面部/弹性/贴合修改不生效。日志证据：

- `modmee.log`：`hooks: 3 of 5 places written`（只装了 dress gate `0x02778520` + 2 个 hair hit `0x02CC54640`/`0x02CC549C0`），**全程无 `pose hook: in place`**；`writes/min: body controls 0, size 0`，`shape check: ... 0 differ ... just wrote 0`。
- `vise.log`：`[ViceHook] [Kerosene] bodyshape: face, fit, bounce and standing locked: the bytes at RVA 04DA4DB0 don't match`。
- `visf.log`：`46/46 hooks placed (0 front-chained, 0 coexist-degraded=[])` —— 默认加载顺序下我方先于 Modmee 装钩，Modmee 随后以 `hook_chain=1` 前置链到我方 C1：`dress gate: hook in place at 00007FFD9A4E8520 ... in front of VISE's own or another mod's: visf-vise.asi+0xae400`。

### 14.2 根因

Modmee 0.42.7 `posehook.inc::st_hook_plan` 在安装姿态 Hook 前先校验 `site_ok(S_SKEL_UPDATE)`（C3 `0x04DA4DB0` 的 16 字节原始序言 `56 57 48 83 EC 28 8B 81 D4 01 00 00 85 C0 7E 4A`），Kerosene 的 bodyshape 也校验同一位置。我方 C3 `hook_skel_update` 虽是纯直通转发（C4 正常时从不写姿态；C4 降级时因 `pose_ok=false` 也从不写姿态），但它覆盖的 5/14 字节已使该签名不匹配，于是 Modmee 直接返回 `the pose routine is not what this build expects`，**整个 sculpt/fit/bounce/面部滑块姿态 Hook 未安装**；Kerosene 的 bodyshape 也被锁死。

### 14.3 修复

- 从安装列表、预检签名表与 `hook_policy::CONFLICT_RVAS` 中彻底移除 C3 `0x04DA4DB0`，删除 `hook_skel_update` / `ORIG_SKEL_UPDATE`。该入口对第三方完全保持原生字节，Modmee 的 `st_hook_plan` 与 Kerosene bodyshape 可正常安装。
- C4 `0x04DA5740` 仍由我方以 5 字节 `E9` 安装；Modmee 的 `entry.inc::steady::jump_at` 显式识别该形状，在 `hook_chain=1` 下前置链到我方。默认加载顺序下实际调用顺序为「Modmee stub → tramp（我方 chain head → `ORIG_POSE_UPDATE` → 游戏原 pose）→ Modmee cb 写体型/弹性偏移」，即 §13.3 所述的顺序须以此为准；若实机出现 Modmee 偏移覆盖场景姿态，再改为让出 C4 并迁至共享 pose API。
- 同步更新 `hook_policy` 的 `Feature::from_rva` 与单元测试，使 `CONFLICT_RVAS` 与 Coexist 分级严格一一对应。

### 14.4 验证要点

重启后 `modmee.log` 应出现 `pose hook: in place at ... (stub ...)`，且 `vise.log` 不再出现 `bodyshape: ... locked`；F5 调整体型/面部并关闭后 `shape check` 的 `just wrote` 与 `writes/min: body controls` 应非零。随后再按 §13.5 验证与我方场景骨骼动画的合并效果。

---

## 15. 双插件实机第二轮日志审计：贴身舞男方 clip 未确认与根运动放行（2026-12-25）

### 15.1 共存状态确认

- `visf.log`：`45/45 hooks placed (0 front-chained, 0 coexist-degraded=[])`，无 Hook 失败、无降级；C3 `0x04DA4DB0` 已保持原生字节。
- `vise.log`：不再出现 `bodyshape: ... locked`，`[ViceHook] [Kerosene] bodyshape: bound` 正常；`[modmee] ... in front of VISE's own or another mod's: visf-vise.asi+0xae500` 说明 Modmee 0.42.7 dress gate 已成功前置链到我方 C1。
- `modmee.log`：`hooks: 3 of 5 places written`（dress gate + 2 处 hair hit），`writes/min: body controls 6~10`、`0 faults`。Modmee 的 pose hook 属于按需安装（`st_hook_install` 由 F5 体型/面部/弹性/贴合滑块触发），常规轮次只有 3 处常驻钩子；需实机在 F5 拖动体型/弹性滑块并确认出现 `pose hook: in place` 才算走完 §14.4 的pose 合并验收。
- 默认加载顺序下我方先装钩、Modmee 后装钩，因此我方 `COEXIST_ACTIVE` 未置位：脱衣期间 Modmee dress gate 的下发会被 `hook_apply_outfit` 拦截（`blocked unauthorized APPLY_OUTFIT #0 on stripped ped`），实际效果是保住脱衣状态，不回弹。

### 15.2 贴身舞「人物乱动」根因与修复

日志在公寓贴身舞 `Private Lap Dance` 的第三个动作 `Rear Lap Grind` 出现唯一两条 WARN：

- `06:02:10.335` `club-lap-diag`: `female_playing=Some(true) male_playing=Some(false)` → `paired lap animation missing on an actor; stopping both and retrying once`
- 仅 22 ms 后（`06:02:10.357`）重发同一 clip，`06:02:11.362` 仍 `male_playing=Some(false)` → `paired lap animation failed after retry; stopped both actors`

此后双方动画被清空约 3.4 秒，客户脱离动画驱动，表现为「乱动不按动画」。同时 `06:02:07.688–07.720` 有 6 次 `blocked unauthorized CPed::SetMatrix` 拦截，目标位置与锁定位几乎完全一致，属于动画根运动/物理微调而非 snap-back；`CPed::SetMatrix` 拦截可能截断男方 clip 的根运动任务。

修复：
- `strip_club.rs`：失败重试改为 350 ms 延迟（`retry_at_ms`），重试前重新 `request_pole_move` 复位双方位置并清理任务树；单次 clip 重试次数 1→2；重试耗尽不再直接停摆，改为回退到 `lap_last_confirmed_idx`（首次确认动作，最多 2 次回退），并抽 `lap_fallback_move_idx` 加回归测试。
- `undress.rs`：`hook_ped_set_matrix` / `hook_entity_set_position` 在 `LAP_DANCING_FAST` 期间对锁定位 ≤ 0.35 m 的非 warp 矩阵更新放行，保留大幅 snap-back 拦截；场景锁不受影响（场景期间 `LAP_DANCING_FAST=false`）。

### 15.3 其余观察（非回归）

- `vise.log` 的 `severe 38.5ms / 28.9ms / 26.8ms perf hitch` 出现在 Modmee 编辑器/核心初始化阶段，属一次性加载尖峰。
- `vise.log` 的 `i18n: zh-CN text.2AD69ECB6F5A9693: format doesn't match` 来自 Kerosene 20547 条翻译中的 1 条，非我方文本。
- 全程 0 崩溃、0 异常退出，场景 `pose_hits=166 / upd_hits=0`、`smh_mismatch=0`，服装 `atomic restore` 全部完成。

---

## 16. 第三轮双插件实机验收与修复：贴身舞连续性、Modmee 外观恢复、男性站立（2026-12-25）

### 16.1 已确认通过

- 骨骼合并：Modmee 体型/弹性/面部调整与我方场景骨骼动画适配良好（用户实测确认），`visf.log` 45/45 hooks placed、`0 coexist-degraded`、`0 faults`，`vise.log` 无 bodyshape locked。§14 的 C3 让出修复生效。

### 16.2 脱衣与 Modmee 外观冲突（闪烁 + 未恢复）

日志证据（06:25:42–06:26:41，ped=0x2626886c0）：
- `06:26:02.802` / `06:26:13.029` / `06:26:23.189` 三次 `WARN outfit restore pending ... missing=[0xe067789f:0x6df76a12(var=0x44e21c90,def=true)]`；其间每 ~460 ms 提交一次 `atomic outfit 'restore_snapshot'`，持续约 40 s，即肉眼看到的「不停闪烁」。
- `modmee.log` 证实 `6df76a12` 是 Modmee 导入的自定义分层服装：`Garment any: slot 17 item 6df76a12 place e067789f layered, ...`；由 `modmee_core.dll` 直接写入游戏 comp 池，我方 `REQ_ADD` 路径无法创建该 item，因此逐件快照恢复必然永远失败。
- 同期 `blocked unauthorized APPLY_OUTFIT #0~#3` 为我方拦截 Modmee dress gate 下发的 look，保住脱衣状态；但闪烁的根源是 `restore_snapshot` 反复重建 clothing request。

修复：
- `undress.rs` 新增 `modmee_loaded()`（运行时检测 `modmee.asi`，兼容默认加载顺序）与 `RESTORE_STUCK` 卡住检测：同一 `restore_snapshot` add-item 集合连续 3 s 无法附着时，判定为外部编辑器自定义 garment，从快照与 `WORN_BEFORE` 中剔除，停止重复提交，交由 Modmee dress gate 恢复其完整 look（日志已证实场景结束时 Modmee 会重新装回 35 件含 `6df76a12` 的 look）。
- 共存模式下 `hook_apply_outfit` 放行 Modmee look 时调用 `refresh_restore_snapshot_from_look()`，把恢复目标刷新为 Modmee 修改后的衣服，避免退回脱衣前的游戏原服装。

### 16.3 顾客脱离贴身舞动画

日志中 06:26:27.875 首次 `Front Lap Dance` 已确认 `female_playing=Some(true) male_playing=Some(true)`，之后没有 clip 失败 WARN，但 06:26:28–06:26:41 期间 `restore_snapshot` 每 460 ms 持续提交 clothing request，并出现两次 `ignored outfit transition while clothing request is pending`。原实现只在下发后 1 s 检查一次回放，确认后直到下一个动作前不再监控，因此顾客一旦被外部 clothing request 打断就一直脱舞。

修复：
- 上述 16.2 的卡住剔除直接消除 40 s 服装请求干扰。
- `strip_club.rs` 的 `PairedAnimReq` 新增 `confirmed` 标志；首次确认后把 `playback_check_at_ms` 变成 700 ms 周期看门狗（`lap_watchdog_ok`），任一 actor 脱离即静默停止双方并 350 ms 后重发当前 clip，不再等到下一个动作。

### 16.4 男性结束后未恢复站立

`EntityCmd::Unlock`（`clear_tasks=true`）使用 legacy `RVA_CLEAR_PED_TASKS_IMM` 包装，未强制 `MOTIONSTATE_IDLE`；`STOP_ANIM_TASK` 只 blend out 动画，可能把男性留在最后一次坐姿姿势。

修复：
- `EntityCmd::Unlock` 改用 `clear_ped_tasks_immediately_real_locked(ped, true)`（`force_idle_motion=1` → `MOTIONSTATE_IDLE`）。
- 新增 `EntityCmd::ForceIdleMotion` / `undress::request_force_idle_motion()`，在 `strip_club::stop_lap_dance_locks_inner` 退出贴身舞时于 `tid==0` 屏障对男性客户强制恢复站立 idle。

### 16.5 验证要点

重启后重跑「脱衣 → 贴身舞 → 结束」：
1. `visf.log` 不应再出现连续 `atomic outfit 'restore_snapshot'`，而应出现一次 `delegated ... external-editor garment item(s) ... to Modmee dress gate` 后接 `outfit restore completed`；
2. `club-lap-diag` 若出现 `mid-dance animation dropout ... re-dispatching`，应随即恢复 `male_playing=Some(true)`，不再长时间脱舞；
3. `unlocked ped=...` 附近应出现 `forced standing idle motion on ped=... ok=true`，男性客户回到站立。

---

## 17. 第四轮验收：脱衣三选项与 Modmee 外观循环抢占的服装仲裁重构（2026-12-25）

### 17.1 实测结论与日志证据

`c848608` 实机验证：贴身舞顾客脱离动画、男性结束后未恢复站立两项已修复；仅剩第三选项「Put Outfit Back On」（`FullNude -> Clothed`）与 Modmee 循环抢占外观。

15:25:23–15:26:18 双日志确定性乒乓（UTC 07:25:23–07:26:18，ped=`0x2626886c0`）：

- `visf.log`：第三选项触发后 `atomic restore queued: 7 saved piece(s)` 已包含 Modmee 自定义分层 garment `0xe067789f:0x6df76a12`，随后每 ~460 ms 提交一次 `atomic outfit 'restore_snapshot'`，交替 1/2 步，持续约 47 s；每 10 s 打印 `WARN outfit restore pending ... missing=[0xe067789f:0x6df76a12(var=0x44e21c90,def=true)]`。
- `modmee.log`：每 ~250 ms 一次 `dress gate: wheel: d058819f verified ... pieces=36 changes: -6df76a12 +a285e721 +dfbf3156` ↔ `pieces=35 changes: -a285e721 -dfbf3156 +6df76a12`，并伴随 `the game dresses Lucia (37 pieces...) - as the mod would: left as it is`。
- `16.2` 的整批签名 3 秒卡住检测从未触发：Modmee wheel 每轮改变其他 item，`steps` 的 add 签名随之改变，计时器被不断重置。

### 17.2 架构根因

1. **调用链顺序**：我方先于 Modmee 安装，`0x02778520` 经 `vise_detour_chainable` 变成 Modmee stub 在前、我方 `hook_apply_outfit` 在后。因此 Modmee 的 `gt_body_safe` / `wheel_sample` / `wheel_answer` 先于我方 veto 执行；我方 `blocked unauthorized APPLY_OUTFIT` 只能拦住最终游戏调用，无法阻止 Modmee 内部状态机采样我方 `REQ_ADD` 结果并反复 compose。
2. **恢复语义不兼容**：Modmee 自定义分层 garment `6df76a12` 由 `modmee_core.dll` 直接写入 comp 池，游戏 `REQ_ADD` 无法创建；我方 `restore_snapshot` 逐件重建必然失败，而 `restore_targets` 只在 `steps.is_empty()` 时清除，导致永不收敛的 2 Hz 轮询。
3. **对手有现成恢复能力**：15:26:18.938 `modmee.log` 显示 `dress gate: Lucia's outfit (37 pieces) is kept ready for the game's next re-dress`；15:26:23.373 我方停止请求后 Modmee `wheel` 自动装回 `6df76a12` 与其余 35 件并收敛（`0 faults`）。因此正确做法是记录并交还 Modmee 的外观，而非逐件重建。

### 17.3 重构设计（提交 `0c54ccc`）

新增 `mods/intimacy/src/people/modmee_outfit.rs`，把 Modmee 共存服装仲裁从 `undress.rs` 的临时启发式升级为独立模块：

- **记录对方 look**：`hook_apply_outfit` 在 `result != 0 && !ours` 时调用 `note_foreign_apply()`，记录 Modmee `gt_hand` 下发的 12 字节 Look12 令牌（3×u32）及 `mode`/`a4..a8`，按 ped 缓存最近一次成功外观；我方脱衣期间的 `ALLOW_OUTFIT_APPLY` 请求不会被误记。
- **一次性重放**：`try_replay_modmee_look()` 在 `enforce_keep_stripped` 的恢复轮询中（仅 VISE tick 的活跃脚本处理器上下文）执行，经 `ORIG_APPLY_OUTFIT` 用 `ALLOW_OUTFIT_APPLY` 原子重放记录的令牌；若快照全部到位则立即清除 `restore_targets` / `atomic_batches` / `WORN_BEFORE` 并结束恢复，零 `restore_snapshot` 冲突。每个恢复周期最多重放一次（`take_look_replay`），新 look 或 ped 死亡时重新武装。
- **按 item 隔离兜底**：`observe_restore_poll()` 以 `(ped, item)` 为键追踪「连续 2 次轮询仍缺失（≥700 ms）」或「6 s 内 worn↔missing 翻转 ≥3 次」，命中即隔离该 item、从 `restore_targets` 与 `WORN_BEFORE` 剔除并委托 Modmee dress gate 恢复；由于不依赖整批签名，Modmee 改变其他 item 无法重置计数。
- **单插件基线不变**：`modmee_loaded()` 为 false 时整条仲裁路径不执行，原 `APPLY_OUTFIT` 直接拦截与逐件恢复逻辑保持不变。

新增 2 个回归单测：`oscillation_quarantines_item_even_when_batch_signature_changes`、`stable_unrestorable_item_quarantines_after_two_polls`。382 + 12 + 7 单测通过、release 0 警告；部署 `visf-vise.asi` SHA256 `EE283CD4EF8C4AE49E6CDC13AC5A52722C4F02E407C3A1F89FB1FA6FD7AFEBE4`（25 包，需重启游戏生效）。

### 17.4 验证要点

重启后重跑「脱衣三选项（Strip Top → Strip Naked → Put Outfit Back On）」：
1. `visf.log` 第三选项后应出现 `replayed Modmee look token for ped=...: N snapshot piece(s), 0 still missing`；不再出现连续 `atomic outfit 'restore_snapshot'` 与 `outfit restore pending ... missing=[0xe067789f:0x6df76a12]`。
2. 若令牌不可用而走兜底，应出现 `delegated 1 external-editor garment item(s) on ped=... to Modmee dress gate (oscillating / unrestorable via REQ_ADD)`，随后 `outfit restore completed ... 1 delegated to Modmee dress gate`，且 `modmee.log` 的 `wheel` 乒乓在数秒内停止。
3. 恢复后外观应与脱衣前 Modmee 修改后的 35–37 件 look 完全一致（含 `6df76a12`），且 Modmee 骨骼/体型调整与贴身舞、男性站立恢复仍正常。

## 18. 第五轮实测：崩溃、脱上衣原衣服闪现、俱乐部下班未恢复 Modmee 衣服

### 18.1 日志证据

2026-12-25 18:47–18:48（UTC 10:47–10:48，ped `0x2626886c0`）：

- `vise.log`：`[ERROR] plugin tick faulted: EXCEPTION_ACCESS_VIOLATION (0xC0000005) reading 0xFFFFFFFFFFFFFFFF at larp-image-...+0x1B8817E`，紧接 `[WARN] 2 hook(s) of a stopped plugin could not be removed`；VISE 将我方插件隔离并卸载其 45 个 Hook，31 秒后游戏在 `larp-image+0x29E0880` 向 `0x0` 写入崩溃（`crash.log` / `play.log`）。崩溃rip不在我方 Hook 列表，是插件被隔离后的次生游戏崩溃。
- `visf.log`：整个场景 `blocked unauthorized APPLY_OUTFIT #0..#6 ... look id=0x89ce1453 filed=0x386f2923 ... mode=2`，与 `modmee.log` 同刻 `given ours 89ce1453:386f2923 instead (30 pieces, kept ready)` 一一对应——我方拦掉的正是 Modmee dress gate 的下发。
- `modmee.log`：18:47:15.240 `wheel ... pieces=32 changes: -e6756d72 -6df76a12 -92d3d2bd +191c995c +9690a6d0`，18:47:19.667 `given ours 89ce1453:386f2923 ... -768f20fb -1ee1efb2`；即游戏原衣服先落地、Modmee wheel 随后才部分转换，形成「脱上衣一瞬间显示原始衣服」。
- 18:42:44.490 俱乐部下班：`atomic restore queued ... 7 saved piece(s)` → `delegated 2 external-editor garment item(s) ... 0xdfbf3156, 0xa285e721`；`modmee.log` 18:42:47.054 `outfit check (#103): Lucia does NOT wear the outfit the game asked for (7 garments, 5 are worn)` 并持续 wheel 乒乓，未回到 Modmee 完整 look。

### 18.2 两个确定性根因

1. **`APPLY_OUTFIT` 少读第 9 个栈参数（token）**：`modmee-character-editor/source/src/dressgate.inc:3173` 明确从 `entry_rsp + 0x28` 读取调用者的 outfit-record token 并用 `gt_fits_raw()` 与 `record_of(look12)+0x3D8` 比对。VISE `EntryHook::install` 的 stub 是栈中性的直接跳转，因此 `hook_apply_outfit` / `ORIG_APPLY_OUTFIT` 原声明的 8 个 Win64 参数漏掉了第 9 个 token；`mode` 还被截成 `u8`。其后果有二：
   - 转发 Modmee dress gate 时 `gt_fits_raw` 永远见到栈上垃圾 token → `token` 校验失败，Modmee 外观无法干净落地；
   - `try_replay_modmee_look()` 重放时第 9 参数为未初始栈值（可为 `-1`），游戏在 dress routine 内解引用 `0xFFFFFFFFFFFFFFFF`，触发 VISE tick fault 并隔离整插件。
2. **共存放行门误用安装期标志**：`hook_apply_outfit` 用 `hook_policy::coexist_mode_active()`（仅当安装时检测到他人跳板才置位），而 Modmee 是延迟前置链、默认加载顺序下我方先装钩，导致该标志全程为 `false`（`45/45 hooks placed (0 front-chained, 0 coexist-degraded=[])`）。于是我方把所有 Modmee dress gate 的 `APPLY_OUTFIT` 当作「未授权重穿」拦掉，游戏原衣服闪现、脱衣快照记录成原衣服、下班也无法恢复 Modmee look。

### 18.3 修复

- `undress.rs` / `modmee_outfit.rs`：`hook_apply_outfit`、`ORIG_APPLY_OUTFIT`、`ModmeeLook`、`note_foreign_apply`、`try_replay_modmee_look` 全部补齐第 9 个 Win64 参数 `a9` (token)，`mode` 改为 `usize` 完整透传；新增 `replay_token_valid()` 拒绝 `a9 == 0 || a9 == usize::MAX` 的重放。
- `undress.rs::hook_apply_outfit`：`coexist_apply` 改用运行时 `modmee_loaded()`，Modmee dress gate 下发在脱衣演员上放行，由 `COEXIST_REDRESS_PED` + `enforce_keep_stripped` 立即重断言脱衣状态；`refresh_restore_snapshot_from_look()` 采纳 Modmee look 作为恢复快照；单插件模式（`modmee_loaded()==false`）仍直接拦截，行为不变。
- `hook_policy.rs`：`coexist_mode_active()` 保留为安装期诊断，不再参与服装语义仲裁（标注不再使用原因）。
- 新增回归单测 `replay_requires_a_valid_ninth_token_argument`。383 + 12 + 10 单测通过、release 0 警告；部署 `visf-vise.asi` SHA256 `EFA2741AC2B4CB75ED4A37E00F14023AF3ED132F3B82CB034D92BED2B9F83BDD`（25 包，需重启游戏生效）。

### 18.4 验证要点

重启后重测「俱乐部脱上衣 / 脱衣三选项 / 俱乐部下班」，重点核对：
1. `vise.log` 不再出现 `plugin tick faulted` 与 `stopped plugin`，游戏不再崩溃退出。
2. `visf.log` 不再刷 `blocked unauthorized APPLY_OUTFIT #0...` 拦 Modmee 的 `89ce1453:386f2923` 等 look；`COEXIST_LOOK_APPLIES` 生效，脱上衣后直接是 Modmee 衣服减去上衣，不出现原衣服一瞬。
3. 下班/恢复后出现 `replayed Modmee look token for ped=...: N snapshot piece(s), 0 still missing` 或 `adopted Modmee look as restore snapshot ...`，且 `modmee.log` 不再出现 `outfit check (#103): ... does NOT wear ... (7 garments, 5 are worn)`，外观回到 Modmee 完整 look。

## 19. Modmee 0.42.8 装机（2026-12-25）

- GitHub 最新发布 `v0.42.8`（`Modmee 0.42.8 · Pick what Lucia and Jason sleep in`，2026-12-25 09:00 UTC）：`ModmeeCharacterEditor-0.42.8-Universal.zip`，SHA256 `2f7b04dafe8cbaa14d52baddd071b9ded8101bdccfa087bec4e1a77587549868`（与 release asset `digest` 一致）。
- 按包内 `payload/files.sha256` 逐文件校验并覆盖安装 11 个文件到 `Larp/bin/plugins/`（含 `modmee.asi` `6e0eb49e55be28c6…`、`modmee_core/modmee_core.dll` `a37eb4f66833d02c…`、中韩语言包）；原 0.42.7 的 11 个文件已备份至 `backup/Modmee-0.42.7-before-0.42.8/`。`modmee.ini` 等用户配置未动。
- 本机源码 `source/modmee-character-editor` 同步到 `0656782`（`Release 0.42.8`）。相对 0.42.7，`entry.inc`、`posehook.inc`、`loader.cpp` 未变，`loader` 仍为 `0.4.4`（默认 `hook_chain=1`、`pose_front=1`、`dress_gate=1`、`editor_key=F5`）；`dressgate.inc` 与 `plugin.cpp` 主要为新增 `sleep_in.inc` / `clock_still.inc` 的睡衣选择与起床换装逻辑。
- **兼容性评估**：0.42.8 保留 `dressgate.inc:3195` 从 `entry_rsp + 0x28` 读取第 9 个 outfit-record token 并调用 `gt_fits_raw()` 的约定，因此 §18 的 9 参 `APPLY_OUTFIT` ABI 修复与运行时 `modmee_loaded()` 放行继续适用；我方 F11 与 Modmee F5 仍不冲突。新增 `sleep_in` 会在睡觉/起床时主动触发换装，需实机确认与脱衣三选项、俱乐部下班恢复无新乒乓。
- 0.42.8 尚未实机验证；README 的「已实测版本表」仍标 0.42.7，待实机通过后再更新。

## 20. 街头客户模型不可见修复（2026-12-25 21:03）

- 日志证据（`visf.log` 13:02:13–13:02:43 UTC = 21:02–21:03 本地）：`started Street Twerk` → `soliciting scan ... has_driver=0` → `spawning persistent companion 'Mateo' into nearby car` → `Stage1 CModelRequest(mm64=0x713815a915db4a0a)` / `Stage2 StrReqModel(idx=2992)` → `WARN exact look remained unloaded for 1.5s; using native stock look` → 客户 ped `0x2626938c0` 正常下车、走向 Lucia、谈判、接受、取消并攻击，即逻辑与 `entity_is_visible` 均为真，但人物渲染不可见。
- 根因：`undress::request_preload_look()` 在 `hook_every_frame_stream` 中**只轮询 `has_look_loaded()`，从不主动提交 `RVA_LOAD_LOOK`**（设计上给 `people/strangers/mod.rs` 扫描 40 个 look 用）。因此 Mateo 的 exact look `0x31979dc0` 永远不会自己变成 resident；1.5 s 超时后 `escort.rs` 把 `spawn_look12` 清空，`spawn_world_ped_stock_locked()` 以 `mode=0x06` 生成裸 stock look，未加载的 drawable 使 ped 不可见。
- 修复：
  - `undress.rs`：预加载队列增加 `active_load` 标志，新增 `request_load_look()`；在 `hook_every_frame_stream` 中对 `active_load && !has_look_loaded` 用已验证的异步 `flag=1` 调用 `rva::load_look_on_stream_thread()` 主动加载并回传 resolved look。`people/strangers/mod.rs` 仍使用被动 `request_preload_look()`，语义不变。
  - `escort.rs`：活跃街舞客户生成路径改用 `request_load_look()`，exact look 等待窗口 1.5 s → 4 s；生成后显式 `set_ped_visible_locked(ped, true)` 清除回收 `CPed` 槽位可能残留的 module-15 隐藏位；`escort-diag` 增加 `client_visible` 诊断字段。
  - 新增回归单测 `active_look_loads_are_queued_with_explicit_flag`。384 + 12 + 10 单测通过、release 0 警告；部署 `visf-vise.asi` SHA256 `E4A1A161E9E5F8E2DE52B1C264F3BDC62EC67888101B8DDAEED13CF5843CEF28`（25 包，需重启游戏生效）。
- 验证要点：重启后重跑街舞，`visf.log` 应出现 `intimacy[stream]: active look load model_idx=2992 look=... -> loaded=true`，不再出现 `exact look remained unloaded ... using native stock look`；`escort-diag` 的 `client_visible=true` 且顾客下车后可见。

## 21. `APPLY_OUTFIT` 12 参 ABI 与同地址复现崩溃（2026-12-25 21:14）

- 日志证据（`vise.log` 21:13:28 / `visf.log` 13:13:25 UTC）：车内亲密场景用户退出后，两条 `atomic outfit 'restore'` 提交，第一条 `outfit restore completed for ped=0x2626a03c0: 6 managed piece(s), 0 delegated to Modmee dress gate`；`modmee.log` 21:13:25.496 `change cover ... on Lucia=1`、21:13:25.748 `dress gate: wheel ... verified ... pieces=33`。随后 `vise.log` 再次出现 `[ERROR] plugin tick faulted: EXCEPTION_ACCESS_VIOLATION reading 0xFFFFFFFFFFFFFFFF at larp-image-...+0x1B8817E` 与 `2 hook(s) of a stopped plugin could not be removed`。本次日志**没有** `replayed Modmee look token`，说明崩溃发生在正常 `APPLY_OUTFIT` 转发路径而非 §18 的 Look12 重放路径。
- 反汇编定位（`larp-image-b99f876b74d4a77f.dll`，镜像基址 `0x140000000`，运行基址 `0x7FFD97D70000`）：
  - `0x01B8817E`（函数 `0x01B880F0` 内）为 `call qword ptr [rax + 0x10]`，`rax = r8`（第一个 32 字节描述符），崩溃于描述符 `+0x10` 的函数指针为 `0xFFFFFFFFFFFFFFFF`。
  - `0x02778520`（`APPLY_OUTFIT`）序言 `push r15..rbx; sub rsp, 0x108`（总 0x148），函数明确读取 `[rsp+0x170]`、`0x178`、`0x180`、`0x188`，即返回地址 `+0x28..+0x40` 的 **4 个栈参数**。结合 `rcx/rdx/r8/r9`，完整 ABI 为 **12 参**（`a9` 为 `entry_rsp+0x28` 的 outfit-record token，`a10` 为可选 change list，`a11`/`a12` 为两个 32 字节 outfit 描述符指针）。`0x027788D7` 将两者按值 `vmovups` 拷贝到局部栈后调用 `0x01B880F0`。
  - §18 只补齐到第 9 参，仍比游戏少 3 个栈参数；`hook_apply_outfit` 重压缩/重转发时若编译器未做尾调用，会重排栈参数并覆盖 `a10..a12`，使描述符 `+0x10` 读到 `-1`，再次触发同一地址崩溃并被 VISE 隔离。
- 修复：
  - `undress.rs`：`hook_apply_outfit` 与 `ORIG_APPLY_OUTFIT` 的 transmute 类型全部扩展为 12 参并完整透传；转发前用 `foreign_apply_args_sane()` 拒绝 `a9/a10 == usize::MAX` 或 `a11/a12` 非规范指针的调用，避免任何 ABI 破损把整个插件拖入 VISE 隔离。
  - `modmee_outfit.rs`：`ModmeeLook` 增加 `a10` 与两个描述符的**按值快照** `desc_a11`/`desc_a12`（调用时 `rd::<[u64;4]>` 拷贝，不保存调用者栈上的悬垂指针）；`note_foreign_apply()` 记录 12 参；`replay_token_valid()` 校验令牌、change list 与两个描述符 `+0x10` 的函数指针处于用户态合法区间；`try_replay_modmee_look()` 从自身栈上的快照重放 12 参。
  - 新增回归单测 `replay_rejects_sentinel_or_missing_outfit_descriptors`、`forwarding_rejects_sentinel_stack_arguments`。**386 + 12 + 10** 单测通过，release 0 警告。
- 验证要点：重启后复测车内亲密场景退出 / 俱乐部脱衣与下班 / 街舞客户，`vise.log` 不再出现 `plugin tick faulted` / `stopped plugin`；若仍出现，应记录 `intimacy: refused APPLY_OUTFIT with invalid stack args` 的具体 `a9..a12` 值以继续定位调用方。

## 22. 纠正 `APPLY_OUTFIT` ABI 为 8 参：恢复脱衣与顾客可见性（2026-12-25 21:30）

- 日志证据（§21 部署 `347D7545...` 后，`visf.log` 13:25:08–13:25:43 UTC）：每秒数十条 `WARN intimacy: refused APPLY_OUTFIT with invalid stack args on ped=... (a9=0x0 a10=0xdaa6d23000000000 a11=0x31979dc000000014 a12=0xdaa6d23031979dc0)`，我方自己的 `atomic outfit 'keep_stripped'` 也被 `foreign_apply_args_sane()` 拦截，导致脱衣无效、街舞顾客虽 `client_visible=true` 但服装未应用而不可见。其中 `0x31979dc0` 正是同秒 `intimacy[stream]: active look load model_idx=2992 look=0x31979dc0 -> loaded=true` 的 look hash，说明 `a10..a12` 读到的是调用者栈上的残留数据而非真实参数。
- 根因：§21 把 Win64 的 **shadow space** 漏算了。6 个调用点（`0x6E8535` / `0x19E4EC8` / `0x2797E32` / `0x39990B1` / `0x39991E8` / `0x39993C3`）在 `call` 前均只写 `[rsp+0x20]`、`+0x28`、`+0x30`、`+0x38` 四个栈槽；映射入被调函数后分别为 `entry_rsp+0x28..+0x40`。因此 `APPLY_OUTFIT` 真 ABI 是 **8 参**：`rcx=ped`、`rdx=Look12*`、`r8b=mode`、`r9d=a4`、栈 `a5=token`（`entry_rsp+0x28`）、`a6=change_list`（`+0x30`）、`a7`/`a8` 为两个 32 字节描述符指针（`+0x38`/`+0x40`），与 Modmee `dressgate.inc:3195` 的 `rd(entry_rsp + 0x28, token)` 完全一致。§21 误把 `entry_rsp+0x28` 当作第 9 参 `a9`，把不存在的 `a9..a12` 当校验对象，遂拒绝全部合法调用。
- 修复：
  - `undress.rs`：`hook_apply_outfit`、`ORIG_APPLY_OUTFIT` transmute 类型与 `try_replay_modmee_look()` 全部改回 8 参；转发前以真实的 `token(a5)`、`change_list(a6)`、`desc_ptr(a7/a8)` 调用 `foreign_apply_args_sane()`。
  - `modmee_outfit.rs`：`ModmeeLook` 重命名为 `token`/`change_list`/按值快照 `desc_a7`/`desc_a8`；`replay_token_valid()` 允许合法 `token=0`（`0x6E8535` 调用点即传 0），但拒绝 `-1` token 与无效描述符回调；`foreign_apply_args_sane()` 用 `rva::is_committed_read()` 先验证描述符 `+0x10` 可读，再校验回调处于用户态合法区间，从源头封死 `0x01B8817E` 的 `call [rax+0x10]` 读 `-1` 崩溃。
  - `rva.rs`：`is_committed_read()` 提升为 `pub` 供仲裁层复用。
  - 更新 3 个 ABI 回归单测（`replay_accepts_zero_token_but_rejects_sentinel`、`replay_rejects_sentinel_or_missing_outfit_descriptors`、`forwarding_rejects_sentinel_stack_args_and_bad_descriptor_callbacks`）。**386 + 12 + 10** 单测通过、release 0 警告。
- 验证要点：重启后 `visf.log` 不再出现 `refused APPLY_OUTFIT with invalid stack args`；脱衣/穿衣三选项恢复，街舞顾客下车后可见且 `vise.log` 无 `plugin tick faulted`。

## 23. 允许零回调描述符：恢复 Modmee 与全部服装应用（2026-12-25 21:36）

- 日志证据（§22 部署 `4D5BB3BA...` 后，`visf.log` 13:33:10–13:33:25 UTC）：仍持续 `refused APPLY_OUTFIT with invalid stack args`，但参数已全部是合法线程栈地址，例如 `(token=0x0 change_list=0x7f4070ea40 desc_a7=0x7f4070e980 desc_a8=0x7f4070e9a0)`；`modmee.log` 21:32:46 / 21:33:16 出现 `3 tries did not stick`、21:33:05 `dress gate: outfit check (#103): Lucia does NOT wear the outfit the game asked for`，说明 Modmee 的 dress gate 也因我方拒绝 `APPLY_OUTFIT` 而失效。
- 根因：`0x01B88100` 检查 `[r8+8]` / `[r9+8]`、`0x01B88163` 检查 `[rdi]`，多个游戏调用点（如 `0x6E8535`）用 `vmovups ymm0, xmm0` 把两个 32 字节描述符清零，因此描述符 `+0x10` 为 `0` 表示「无回调」，是合法状态。§22 的 `callback_valid()` 要求 `>= 0x10000`，把 `0` 误判为非法，导致全部调用仍被拒。
- 修复：`callback_valid()` 允许 `0` 与用户态合法函数指针，仅拒绝 `-1` / 非规范地址；更新回归单测覆盖零回调描述符。**386 + 12 + 10** 单测通过，release 0 警告。

## 24. 保护脱衣前的完整 Modmee Look，修复脱衣后衣服穿不回（2026-12-25 21:45）

- 日志证据（§23 部署 `0960E2A1...` 后，`vise.log` 无 tick fault，街舞顾客 `client_visible=true`，但脱衣穿衣后服装不回）：
  - `visf.log` 13:36:57.437 `replayed Modmee look token for ped=0x2626886c0: 3 snapshot piece(s), 0 still missing`，随后 13:37:18 / 13:37:32 `outfit restore completed ... 2 managed piece(s), 0 delegated to Modmee dress gate`；13:39:20.877 `post-exit actor1: worn=33 clothing_pieces=0`。
  - `modmee.log` 21:36:54.350 `dress gate: wheel ... pieces=32 changes: -6df76a12`，21:36:56.719 `wheel ... pieces=30 changes: -e6756d72 -92d3d2bd`，21:36:58.832 `outfit check (#103): Lucia does NOT wear the outfit the game asked for (3 garments, 0 are worn) - missing: Strapless Mini Dress - Black Leather, Ankle Strap Stilettos - Black Leather Studded, Bikini Bottoms & Leggings 2 - instead: none`，此后 `want`/`look is in place` 的 33 件均不再包含这 3 件衣服。
- 根因：Modmee 0.42.8 `dress_gate=1` 的 `wheel` 把我方 `request_strip` → `REQ_ADD` 移除服装视为「游戏请求的新 outfit」，随之收缩其 `Lucia's outfit (33 pieces) is kept ready` 记录。我方三处放大了这一收缩：
  1. `hook_apply_outfit` 在脱衣锁期间仍用收缩后的 look 覆盖 `note_foreign_apply()` 记录的脱衣前完整 look；
  2. `refresh_restore_snapshot_from_look()` 把脱衣后的 comp 状态（少 3 件衣服）采纳为新的 restore snapshot；
  3. `try_replay_modmee_look()` 直接调用 `ORIG_APPLY_OUTFIT` 跳过 Modmee front-chain，且立即以 `worn_pieces()` 判定 `0 still missing` 清除 `restore_targets`；1.4 秒后 Modmee 按收缩后的 want 列表又把 3 件衣服脱掉。
- 修复：
  - `modmee_outfit.rs`：`note_foreign_apply()` 增加 `preserve_existing` 参数并抽出 `store_look()`；脱衣锁期间不覆盖已有完整 look，避免第三选项重放缺衣的 look。新增回归单测 `strip_lock_preserves_complete_modmee_look`。
  - `undress.rs`：`try_replay_modmee_look()` 改为调用实时 `APPLY_OUTFIT` 入口 `rva::base() + RVA_APPLY_OUTFIT`（Modmee front-chain 在入口处），让 Modmee 的 dress gate 参与恢复；重放成功后不再提前清除 `restore_targets`，交由下一轮常规 restore poll 确认（若 Modmee 稍后再次脱掉衣服则由 `REQ_ADD` 补加）。
  - `undress.rs`：`refresh_restore_snapshot_from_look()` 拒绝采纳服装件数少于当前 snapshot 的收缩 look，只采纳同等或更完整的 Modmee 换装。
  - **387 + 12 + 10** 单测通过，release 0 警告。
- 验证要点：重启后脱衣三选项循环回到 Clothed 时应恢复 Modmee 的 3 件定制服装（Strapless Mini Dress / Ankle Strap Stilettos / Bikini Bottoms & Leggings 2），`visf.log` 不再出现 `replayed Modmee look token ... 0 still missing` 后紧跟 `2 managed piece(s)` 的收缩恢复，`vise.log` 无 `plugin tick faulted`。

## 25. 压制街舞客户下车后残留的原生进车任务（2026-12-25 21:55）

- 日志证据（§24 部署 `42C35911...` 后，`visf.log` 13:47:49–13:48:52 UTC）：客户 `0x26268b0c0` 13:47:53 `TASK_LEAVE_VEHICLE ok=true` 成功下车，但 13:47:59–13:48:08 期间 `escort-diag` 持续 `native_enter=true`，我方每 ~0.9s 发一次 `aborting unwanted vehicle entry`，客户与玩家距离仍反复在 `1.39m → 7.81m → 1.62m → 0.49m → 8.79m` 间振荡；13:48:09 进入 `FollowToCar` 后停止 abort，客户随即由残留的原生 `TASK_ENTER_VEHICLE` 带回原车（`current_veh=Some(0x262d79140)`，且无我方 `client boarding` 日志）。
- 根因：游戏 taxi 脚本在客户下车后仍持续重挂原生 `TASK_ENTER_VEHICLE`；`client_must_stay_on_foot()` 只覆盖 `ClientWaiting | Negotiating`，`ClientWalkingToPlayer` 下车后处于压制真空；900ms 的 abort 节流又被脚本在两次清理之间重新拉车，且 `FollowToCar` 把 `native_enter` 直接当作客户已开始上车，跳过了我方引导的 `walk slowly to vehicle approach` → `client boarding` 流程。
- 修复（`mods/intimacy/src/interaction/escort.rs`）：
  - 新增 `client_on_foot_guard_active()`：`ClientWalkingToPlayer` 一旦下车（`ped_current_vehicle != Some(c_veh)`）即纳入进车压制，直到我方在 `FollowToCar` 明确下达 boarding 命令。
  - abort 节流从 900ms 降到 180ms，并追加 `clear_ped_tasks_real_locked()`；在 `ClientWaiting | Negotiating` 清理后立即重发 `TASK_TURN_PED_TO_FACE_ENTITY` 占据主任务树，阻止脚本在同一帧重挂进车任务。
  - 新增 `native_entry_premature_in_follow_to_car()`：`FollowToCar` 中若客户尚未进入原车、没有我方 `client_boarding_seat`、却出现原生进车任务，则先 abort 再走我方接近车辆与登车流程。
  - 新增 2 个回归单测，**389 + 12 + 10** 单测通过，release 0 警告。
- 验证要点：重启后街舞客户下车应稳定走到 Lucia 面前（`client_dist < 2.8m` 后不再被拉回 7–9m），谈妥后 `visf.log` 出现 `client walking slowly to vehicle approach` 与 `client boarding`，而非无 boarding 日志直接 `current_veh=Some`。

## 26. 显式流程级服装事务边界（2026-12-26 00:55）

- 需求边界：Modmee 可在 VISF 流程外自由修改角色衣物；每个 VISF 流程的**最初进入点（第一次脱衣）**记录当前衣物与 Modmee Look 作为不可变基线，进入后直到**最后退出点**前完全由 VISF 独占服装所有权（三态切换、街头切换、工作切换的中间态不再受 Modmee 改动），退出时原子恢复进入基线并交还 Modmee。
- 新增 `mods/intimacy/src/people/outfit_scope.rs`：
  - `OutfitScopeKind::{SoloCycle, CompanionCycle, StreetEscort, ClubShift}`；`enter()`/`exit()` 幂等，按 `(ped, kind)` 维护活跃 scope 栈，允许嵌套（例如上班期间的 SoloCycle、VIP 场景期间的 ClubShift）。
  - 仅最外层 scope 进入时捕获 `worn_pieces(ped)` + `modmee_outfit::current_look(ped)` 作为基线并加 `OUTFIT_LOCKED_PEDS`；中间 state 切换与嵌套 scope 不覆盖基线。
  - 仅最后一个 scope 退出时执行 `arm_look_replay(baseline.look)` + `request_restore_outfit_snapshot(ped, &baseline.pieces)`，由既有 restore poll 原子重放 Modmee Look 并确认完整基线。
- 仲裁改动（`undress.rs`）：
  - `hook_apply_outfit` 的共存放行改为 `modmee_loaded() && !outfit_scope::is_scoped(ped)`，拒绝条件改为 `(locked || scoped) && !ours`，确保即使 `OUTFIT_LOCKED_PEDS` 被常规恢复流程清空，只要 scope 未退出仍不让 Modmee 改写衣物。
  - `enforce_keep_stripped` 的 Modmee Look 重放增加 `!outfit_scope::is_scoped(ped)`，避免流程内重放把已剥离的衣物穿回。
  - `modmee_outfit.rs` 新增 `current_look()` 与 `arm_look_replay()`。
- 流程锚点：
  - 三态切换（Lucia）：`escort.rs::cycle_solo_outfit()` Clothed→TopOff 进入、FullNude→Clothed 退出；`stop_dance_inner()` 恢复原衣时退出。
  - 三态切换（女性同伴）：`companion.rs::cycle_flirt_companion_outfit()` stage 0→1 进入、→0 退出；`cleanup_all_locked()` 遣散时退出。
  - 街头客户流程：`escort.rs::tick_frame()` 场景 launch 前对 Lucia/client 进入；`release_client_inner()` 最终退出。
  - 俱乐部工作流程：`strip_club.rs` 上班（`ON_SHIFT_FLAG` / `reapply_shift_outfit` / 舞台装重申）进入；`clock_out_inner()` 下班退出。
- 新增 2 个 scope 转换纯函数单测，**391 + 12 + 10** 单测通过，release 0 警告。
- 验证要点：`visf.log` 的 `intimacy[outfit-scope]: entered` / `exited` 在各流程首末点成对出现；流程内 `modmee.log` 不再出现 `dress gate: wheel ... changes` 改写我方已剥离衣物；退出时出现 `replayed Modmee look token` 与完整基线恢复。

## 27. 男性顾客场景结束后衣物未恢复（2026-12-26 01:15）

- 日志证据（`visf.log` 16:08–16:09 UTC，`ped=0x26268f1c0`）：
  - `start actor0`：6 件 `clothing_pieces`；场景只 `strip` 掉其中 1 件（`0x1d4c528a:0x51a014bc`），其余 5 件全程穿着。
  - `scene STOPPED` 时 `request_restore_all()` 走旧 `original_outfit_snapshot()`：因为 `saved` 只有 1 件，把 `current` 中另外 4 件位于 `TOP_SLOTS` / `FULL_EXTRA_SLOTS` 的**原有衣物**误判为我方注入件并发起 `REQ_REMOVE`；随后 `restore_snapshot` 又尝试 `REQ_ADD` 这 4 件（`def=false`，PRD0 未流式加载 / 不在 REQ_ADD catalog），2 次 poll 后被 `observe_restore_poll()` 永久 quarantine。
  - `16:09:18.715574 intimacy: delegated 4 external-editor garment item(s) on ped=0x26268f1c0 to Modmee dress gate (unrestorable via REQ_ADD)`；`modmee.log` 中没有任何该男性 ped 的记录——Modmee 只管 Lucia，永远不会帮他穿回，于是 4 件衣服永久丢失。
- 修复：
  - `modmee_outfit.rs` 新增 `is_managed_ped(ped)`：仅当该 ped 存在有效 Look12 记录时才参与 Modmee look 重放与 quarantine 仲裁；没有 external-editor Look12 的街头/约会 NPC 不再把衣物"委托"给根本不管他的 dress gate。
  - `undress.rs::enforce_keep_stripped()`：`allow_modmee_look_replay` 与 `coexist` 仲裁开关由 `modmee_loaded()` 收窄为 `modmee_outfit::is_managed_ped(ped)`。
  - `undress.rs::request_restore_all_inner()`：对 `outfit_scope::is_scoped(ped)` 的 ped 跳过基于 `saved` 的旧快照重建，交由流程退出时的完整进入基线独占恢复（避免剥离流程前已穿着的衣物）。
  - `outfit_scope.rs::exit()`：无对应 `enter` 时静默返回，不再输出误导性的 `outer scope still owns baseline`；`escort.rs` 在 `start_escort_scene` 失败时回滚刚进入的 scope。
- 新增 2 个回归单测（完整基线恢复只补回被剥离件、未进入 scope 退出为空操作），**393 + 12 + 10** 单测通过，release 0 警告。
- 验证要点：男性顾客结束场景时 `visf.log` 出现 `intimacy[outfit-scope]: deferring global restore` 与 `exited StreetEscort ... -> restoring N baseline piece(s)`，不再出现 `delegated ... external-editor garment item(s)` 或 `holding restore ... vital worn piece(s) still unloaded`。

## 28. Lucia + Jason 双主角场景的对称服装所有权（2026-12-26 10:15）

- 背景：Modmee 0.42.8 的 dress gate 同时管理 Lucia 与 Jason（`modmee.log` 中 `Jason's outfit (37 pieces) is kept ready` / `native clothing now for Jason (34 pieces)`，并保存 `modmee_original_jason.txt`）。在 Lucia 与 Jason 同场的场景（实时伴侣主角 `LIVE_PARTNER_PED` 或主角被收编为同伴 `adopted_protag`）里，两人都是 Modmee 管理对象；此前 §26 的流程级 scope 只覆盖本地玩家或女性同伴，另一主角被当作普通"对方"，既没有进入 baseline，也没有在场景结束时恢复完整 Modmee 外观。
- 修复：
  - `outfit_scope.rs` 新增 `OutfitScopeKind::ProtagonistScene` 与 `is_protagonist_pair(a, b)`（按 `is_lucia_ped` / `is_jason_ped` 模型记录判定，顺序无关）。
  - `lib.rs::start_scene` 在所有失败早退之后、任何 `request_strip` 之前，对 `is_protagonist_pair(actor0, actor1)` 的两名演员分别 `enter(..., ProtagonistScene)`；嵌套在既有 `ClubShift` / `SoloCycle` / `CompanionCycle` 内时保留外层 baseline。
  - `lib.rs::stop_scene` 在 `request_restore_all()`（对 scoped ped 自动 defer）之后、`request_unlock_all()` 之前对 `a0` / `a1` 分别 `exit(..., ProtagonistScene)`：仅最后一个 scope 退出时重放进入时的 Modmee Look12 并原子恢复完整基线。
  - `modmee_outfit.rs::is_managed_ped` 注释更正为同时覆盖 Lucia 与 Jason，不再假定只有 Lucia 受 Modmee 管理。
- 新增 1 个双主角 scope 嵌套/独立回归单测；验证要点：Lucia+Jason 场景开始时 `intimacy[outfit-scope]: entered ProtagonistScene` 成对出现且 `modmee_look=true`，场景内 `modmee.log` 不再改写任一主角，结束时对两名 ped 各出现一次 `exited ProtagonistScene ... -> restoring N baseline piece(s)`。

## 29. 孤儿 SoloCycle 导致 Modmee 外观生效但衣服不生效（2026-12-26 10:30）

- 日志证据（`visf.log` 23:57:05–00:21:07 UTC）：
  - `23:57:05 intimacy[outfit-scope]: entered SoloCycle for ped=0x2626886c0: 34 baseline piece(s)`（按 A 进入 TopOff），此后直至 `00:23` 没有任何 `exited SoloCycle`，期间三次 `deferring global restore for scoped ped=0x2626886c0`。
  - `00:01:55`、`00:13:54`、`00:20:08–00:21:07` 共 16 次 `blocked unauthorized APPLY_OUTFIT ... on stripped ped=0x2626886c0`；同时 `modmee.log` 仍在写 body/face/hair 与 `dress gate` 记录，于是角色呈现 Modmee 的体型/脸/发型，衣服却不是 Modmee 设置的。
- 根因：`escort.rs::stop_dance_inner()` 在退出 `SoloCycle` 时用 `local_player_ped()` 作为 key。主角由 Lucia 切到 Jason 时触发 `request_abort("not playing as Lucia/female cast or ped dead")`，此时 `local_player_ped()` 已是 Jason，`exit(Jason, SoloCycle)` 找不到 `ACTIVE_SCOPES` 里 `(Lucia, SoloCycle)`，于是该 scope 与 `OUTFIT_LOCKED_PEDS` 永久残留；切回 Lucia 后其 ped 地址仍为 `0x2626886c0`，Modmee 的每一次 `APPLY_OUTFIT` 都被 `is_scoped` 拒绝。
- 修复：
  - `outfit_scope.rs` 新增 `exit_all_of_kind(kind)`：按流程类型退出所有归属 ped 的 scope，不再依赖切换后的当前玩家地址。
  - `outfit_scope.rs` 新增 `note_outfit_activity()` / `reap_stale_scopes(scene_active)` / `should_reap_stale_scopes()`：我方 `APPLY_OUTFIT` 成功时刷新心跳；每帧清理非 live ped 的 scope，并在非场景态连续 10 分钟无我方服装请求时回收孤儿 scope、释放 `OUTFIT_LOCKED_PEDS` 交还 Modmee。`is_scoped()` 也会顺带清理已失效 ped。
  - `escort.rs::stop_dance_inner()` 改用 `exit_all_of_kind(SoloCycle)`。
  - `lib.rs::start_scene()` 在捕获场景 baseline 前、`stop_scene()` 在恢复后均调用 `exit_all_of_kind(SoloCycle)`，避免残留三态 scope 污染场景进入基线；`tick_frame()` 每帧调用 `reap_stale_scopes(active)`。
- 新增 `stale_scopes_reap_only_outside_a_scene_after_quiet_period` 单测；验证要点：切主角后 `visf.log` 出现 `exited SoloCycle for ped=... -> restoring N baseline piece(s)` 或 `dropped orphaned scope`，切回 Lucia 后不再出现 `blocked unauthorized APPLY_OUTFIT`，`modmee.log` 的 dress gate 能正常给 Lucia 换上 Modmee 衣服。

## 30. 栈式服装事务与初始化干净状态（2026-12-26 10:45）

- 目标：初始化阶段完全不干扰 Modmee 加载；每个 ped 的服装/外观从「流程未进入」状态进入时保存完整基线，嵌套流程压入栈帧，最终退出时按 LIFO 配对退栈并恢复，回到与初始化一致的干净状态。
- 初始化审计：`install()` 安装 `APPLY_OUTFIT` front-chain 时 `ACTIVE_SCOPES` / `OUTFIT_LOCKED_PEDS` 全为空，`hook_apply_outfit` 仅在 `(locked || scoped) && !ours && !coexist_apply` 时否决，因此 Modmee 启动阶段所有合法 `APPLY_OUTFIT` 均放行并仅记录为外部 look；唯一拒绝的是 `token == -1` 等 ABI 非法参数（防 `0x01B8817E` 崩溃）。新增 `outfit_scope::reset_for_install()` 在 hook 安装前显式清空全部栈帧、基线与服装锁，确保热重载/重启也从干净状态起跑。
- 栈式重构（`outfit_scope.rs`）：
  - 用单一 `Mutex<Vec<PedScope>>` 取代原先分离的 `ACTIVE_SCOPES` 与 `BASELINES`：每个 ped 持有 `frames: Vec<ScopeFrame>`（LIFO 栈）、`baseline: Option<ScopeBaseline>`（仅在 0→1 转换时捕获 `worn_pieces` + `current_look`，仅在 1→0 转换时消费）、`last_activity_ms`（per-ped 心跳，避免其他 ped 的活动掩盖孤儿 scope）。
  - `enter()`：同一 `(ped, kind)` 幂等；空栈时捕获基线并加 `OUTFIT_LOCKED_PEDS`，否则只压栈并保留外层基线。
  - `exit()`：`unwind_target()` 从栈顶向下定位最近的匹配帧，LIFO 弹出到该帧（含）；若更内层帧尚未按序退出则记录 `unwound N inner scope(s) ... in LIFO order`，确保不会残留孤儿帧。仅当栈清空时调用 `finish_restore()`：重放进入时的 Modmee Look12、原子恢复完整基线、交还服装锁。
  - `reap_stale_scopes()`：dead ped 直接丢弃栈与 Modmee 单 ped 仲裁状态；活 ped 的孤儿超时不再直接丢弃基线，而是 `reap_orphaned_ped()` 按 LIFO 退栈并恢复进入基线，保证「恢复完成」而非「强行放弃」。
- 流程配对审计与补强：
  - `SoloCycle`：进入 `cycle_solo_outfit` 首次脱衣；退出回 Clothed / `stop_dance_inner` / `start_scene` 前 / `stop_scene` 后。
  - `CompanionCycle`：进入 `cycle_flirt_companion_outfit` stage 1；退出回 stage 0 / `cleanup_all_locked`。
  - `StreetEscort`：进入 `start_escort_scene` 前成对 (player, client)；失败回滚与最终 `release_client_inner` 配对退出。新增 `STREET_ESCORT_SCOPE_PLAYER` 记录进入时的 player ped，避免切主角后退出错 ped。
  - `ClubShift`：打卡 / `reapply_shift_outfit` / 场景后重应用时幂等压栈；唯一退出点为下班 `exit(ClubShift)`。
  - `ProtagonistScene`：`start_scene` 先 `exit_all_of_kind(SoloCycle)` 再对双主角 enter；`stop_scene` 在 `request_restore_all()` 之后对 a0/a1 exit，再 `exit_all_of_kind(SoloCycle)`。
- 新增栈式嵌套/乱序 unwind/多 ped 独立/陈旧回收回归单测；验证要点：启动日志无 `blocked unauthorized APPLY_OUTFIT`；任意嵌套流程结束后 `visf.log` 出现 `exited ... -> restoring N baseline piece(s)`，且之后 Modmee 的 dress gate 可正常再次改写衣物。
