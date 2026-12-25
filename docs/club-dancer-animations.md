# 三个俱乐部舞者动作资源

## 范围和标识

本表整理 VISF 已引用的原版舞台、钢管和双人舞片段，以及 Kerosene 中适合作为候选的舞蹈场景；配套人物、模型与服装见[舞者服装资源](club-dancer-wardrobe.md)。这是源码静态整理，本次没有实机验证。VISF 或 VISE 源码中的“verified”属于其原有注记，不代表本次验证了每个片段、每种模型和场景。

**尚无逐舞者的动作映射**：这些表不能证明 Pricilla、Vicki 等某位人物原版一定使用某个片段，也不能证明列尽三个俱乐部的全部动作。

| 标识 | 用途 | 本文来源 |
|---|---|---|
| 动画字典 + clip | 一个字典中具体的动画片段；VISF 将两者分别转为小写 `joaat32` 调用 | [VISF 播放代码](../mods/intimacy/src/interaction/escort.rs#L625)、[hash 实现](../mods/intimacy/src/util/math.rs#L213) |
| 字典 hash + clip hash | 和上项同属片段标识，但目前只有数值 | [NINE1NINE 舞台表](../mods/intimacy/src/interaction/escort.rs#L482) |
| scenario hash | 游戏场景类型，可能由场景信息和条件动画选择片段；**不能当成 clip hash 或字典 hash 使用** | [Kerosene 动画模块](../../Kerosene/src/animations.cpp#L1) |

字典名是资源标识，不是归档内的完整路径；VISF 注释给出的归档线索为 `anim.rpf` 和 `story000.rpf`。片段展示名、场景分类及中文翻译为工具或本文整理名称，不等于游戏显示名。

## 1. 钢管舞：VISF 单人片段

[来源：`POLE_MOVES`](../mods/intimacy/src/interaction/escort.rs#L278)。按源码顺序列出全部 13 项；“循环”是 VISF 配置，不保证其他播放方式下的行为。握持位置是 VISF 的后备定位参数，单位米，不能代替动画自身的初始 mover。

| 字典代号 | 完整字典名 |
|---|---|
| A | `scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b` |
| B | `scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction` |
| C | `scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a` |
| D | `scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_b` |
| E | `scripted@non_interactive_events@club@delights@pole_dancer@counterclockwise` |
| F | `scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_c` |
| G | `scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d` |
| H | `scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_d` |
| I | `ambient@scenarios@prop@stripperpole@front@dance@twerk@dancer@female_a@average@base` |

| VISF 名称 | 字典 | clip | 循环 | 握持右 / 前 |
|---|---|---|---|---|
| Pole Pose B (High) | A | `b_high_base_ped_00` | 是 | `0.00 / 0.36` |
| Lucia Pole Practice | B | `pole_dance_practice_lucia` | 是 | `0.00 / 0.35` |
| Pole Spin CW (Low) | C | `low_a_pole_main_trans_low_b_pole_cw_ped_00` | 否 | `0.00 / 0.35` |
| Pole Pose B (Low) | A | `b_low_base_ped_00` | 是 | `0.01 / 0.33` |
| Pole Spin CCW (Low) | D | `low_b_pole_main_trans_low_d_pole_ccw_ped_00` | 否 | `0.00 / 0.35` |
| Pole Pose A (Low) | A | `a_low_base_ped_00` | 是 | `0.05 / -0.06` |
| Pole Spin 180 (Low) | C | `low_a_pole_main_trans_low_b_pole_180_long_ped_00` | 否 | `0.00 / 0.35` |
| Delights Pole Spin | E | `cc_idle_00_ped_00` | 是 | `-0.09 / 0.35` |
| Pole Spin CW (High) | F | `high_c_pole_main_trans_high_b_pole_cw_ped_00` | 否 | `0.00 / 0.35` |
| Pole Pose C (Low) | G | `c_low_base_ped_00` | 是 | `0.21 / -0.10` |
| Pole Spin CW (Low D) | H | `low_d_pole_main_trans_low_a_pole_cw_ped_00` | 否 | `0.00 / 0.35` |
| Pole Twerk (Front) | I | `base` | 是 | `0.00 / 0.38` |
| Pole Pose A (High) | A | `a_high_base_ped_00` | 是 | `0.21 / -0.07` |

- A、C、D、F、G、H 的资源路径带 `joh`；E 带 `delights`；B 是 Lucia 公寓练习，不应称作俱乐部专属舞步。I 是通用钢管场景片段。路径只提供来源线索，不证明人物归属。
- 所有表项的 `base_z_offset` 当前都是 `0.0`；Lucia 公寓练习另有场景内钢管局部坐标 `(-0.863, 2.846, -1.753)`，仅适用于该片段的 VISF 对齐方案。
- VISF 检查初始 mover 决定是否使用 `EXTRACT_INITIAL_OFFSET`；无可用杆局部 mover 时使用握持参数计算后备锚点。具体阈值与坐标计算见[钢管原点计算](../mods/intimacy/src/interaction/escort.rs#L1138)。
- 非循环旋转完成后，VISF 会按上表顺序切到下一项；实际播放涉及原点、朝向、碰撞和物理状态，不能仅按名称直接贴到杆上。参见[流送与推进](../mods/intimacy/src/interaction/escort.rs#L4871)和[播放分支](../mods/intimacy/src/interaction/escort.rs#L5890)。

## 2. 地面与 NINE1NINE 舞台

### 地面舞

[来源：`TWERK_MOVES`](../mods/intimacy/src/interaction/escort.rs#L427)，四项均为 VISF 配置循环的通用片段；NINE1NINE 模式也会包含它们，不表示原版专属于该场地。

| VISF 名称 | 字典 | clip |
|---|---|---|
| Standing Twerk | `scripted@non_interactive_events@ped_twerk@showoff_twerk` | `1f_standing_loop_ped_00` |
| Hands-on-Ground Twerk | `scripted@non_interactive_events@ped_twerk@showoff_twerk` | `1f_hands_on_ground_loop_ped_00` |
| Street Twerk (Style A) | `ambient@scenarios@stand@dance@twerk@female_a@average@base` | `base` |
| Street Twerk (Style B) | `ambient@scenarios@stand@dance@twerk@female_b@average@base` | `base` |

### 舞台哈希与已解析名称

[来源：`NINE1NINE_STAGE_MOVES`](../mods/intimacy/src/interaction/escort.rs#L579)。上游 VISF 只给出数值和标签，**场地归属并不准确**。用标准 `joaat32`（与 [`util/math.rs`](../mods/intimacy/src/util/math.rs#L213) 一致）对 `anim.rpf` / `story000.rpf` 的 zlib 名字表做反查后：

- `0xCDF58064` = `joaat32("scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance")`，是**快感歌舞 Delights 私人舞字典**，不是 NINE1NINE 舞台字典；`0x643BD9CC` = `loop_front_2f_ped_00`。该动作在代码中已改名为 `Delights Private Dance`（快感歌舞私人舞）。
- `0x953C842F` 与 `0xE97B711D` / `0xF7BF8DA5` 至今**未在任何本地资源名表中反查到明文名**，仍只能当数值使用，不要当作已解析名称。
- 同一轮反查还解出了 5 条实采 joh 钢管舞 pose clip 名：`d_low_idle_o1_ped_00` (`0x792628C4`)、`d_low_base_ped_00` (`0xD045DEC3`)、`e_low_idle_02_ped_00` (`0x41C3B50A`)、`e_low_base_ped_00` (`0x881888B0`)、`f_low_idle_02_ped_00` (`0x53E5C9FA`)，均已写入 [`POLE_MOVES`](../mods/intimacy/src/interaction/escort.rs#L278)。

| 现有标签 | 字典 hash `u32` | clip hash `u32` | 明文反查 | VISF 循环 |
|---|---|---|---|---|
| Delights Private Dance | `0xCDF58064` | `0x643BD9CC` | 已解析 | 是 |
| NINE1NINE Stripper Dance 2 | `0x953C842F` | `0xE97B711D` | 未解析 | 是 |
| NINE1NINE Stripper Dance 3 | `0x953C842F` | `0xF7BF8DA5` | 未解析 | 是 |

VISF 的 NINE1NINE 模式按顺序组合 4 个通用地面舞和这 3 项。源码舞台参考位置为 `(-679.38, 497.18, 5.74)`，朝向 `-0.79761547` 弧度；是当前版本的场景定位线索，不是动画自身偏移。[模式选择](../mods/intimacy/src/interaction/escort.rs#L612)、[舞台位置](../mods/intimacy/src/interaction/strip_club.rs#L343)。

## 3. 双人舞：角色与相对变换

[来源：`LAP_DANCE_MOVES`](../mods/intimacy/src/interaction/strip_club.rs#L365)。在这张 VISF 表中 `ped_00` 是舞者、`ped_01` 是坐着的顾客；不能将此角色约定泛化到其他动画。`right / fwd / dz` 为舞者相对顾客的局部偏移，单位米；`dyaw` 为相对朝向，单位度。

字典 P：`scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance`  
字典 Q：`scripted@non_interactive_events@club@vip@hangout@handsy`

| VISF 名称 | 字典 | 舞者 clip `ped_00` | 顾客 clip `ped_01` | right / fwd / dz | dyaw |
|---|---|---|---|---|---|
| Front Lap Dance | P | `loop_front_1m_1f_ped_00` | `loop_front_1m_1f_ped_01` | `-0.019 / 0.680 / -0.001` | `179.3` |
| Front Tease Flourish | P | `flourish_front_1_1m_1f_ped_00` | `flourish_front_1_1m_1f_ped_01` | `-0.020 / 0.570 / -0.001` | `179.3` |
| Rear Lap Grind | P | `loop_rear_1m_1f_ped_00` | `loop_rear_1m_1f_ped_01` | `-0.012 / 0.601 / -0.001` | `4.8` |
| Rear Twerk Flourish | P | `flourish_rear_1_1m_1f_ped_00` | `flourish_rear_1_1m_1f_ped_01` | `-0.012 / 0.601 / -0.001` | `4.8` |
| On-Top Straddle | P | `loop_top_1m_1f_ped_00` | `loop_top_1m_1f_ped_01` | `-0.236 / 0.231 / -0.001` | `-127.7` |
| On-Top Flourish | P | `flourish_top_1_1m_1f_ped_00` | `flourish_top_1_1m_1f_ped_01` | `-0.236 / 0.231 / -0.001` | `-127.7` |
| VIP Hands-On Tease | Q | `handsy_sitting_loop_ped_00` | `handsy_sitting_loop_ped_01` | `0.235 / 0.218 / -0.035` | `92.9` |

VISF 以顾客 yaw `θ` 构造 `right=(cos θ, sin θ)`、`fwd=(-sin θ, cos θ)`，计算 `dancer_pos = customer_pos + right × right_offset + fwd × fwd_offset + (0,0,dz)`，朝向为 `θ + dyaw`。座椅锚点还有单独的方向翻转和高度处理；照搬偏移前应使用[座椅与双人变换](../mods/intimacy/src/interaction/strip_club.rs#L1400)。

VISF 等字典加载、确认两个 clip 存在并处理人物定位后，连续向两名 ped 下发播放请求；包括 `flourish` 在内的当前表项都传循环标志。这是两个任务请求，不应据此宣称提供了原生同步场景或严格帧同步。[实际播放](../mods/intimacy/src/interaction/strip_club.rs#L4480)

## 4. 观众伴随动作

[来源：`CROWD_RAIN_CLIPS`](../mods/intimacy/src/interaction/strip_club.rs#L455)，用于 VISF 中 JOH 舞台附近的观众，并非舞者动作；纸币粒子效果是独立资源。

| 字典 | clip |
|---|---|
| `ambient@scenarios@lite@stand@joh@makeitrain@near@male_a@average@idles@idle_prop` | `idle_g` |
| `ambient@scenarios@lite@stand@joh@makeitrain@near@male_a@average@base` | `base` |
| `ambient@scenarios@lite@stand@joh@makeitrain@near@male_a@average@idles@idle_prop` | `idle_h` |
| `ambient@scenarios@lite@stand@joh@makeitrain@near@male_a@average@idles@idle_med` | `idle_e` |
| `ambient@scenarios@lite@stand@joh@makeitrain@near@male_b@average@base` | `base` |

纸币 PTFX 字典和效果的 hash 见[源码](../mods/intimacy/src/interaction/strip_club.rs#L349)；播放观众 clip 本身不等于自动播放纸币效果。

## 5. Kerosene / VISE 的场景候选

以下从 [Kerosene Dance 分类](../../Kerosene/src/animations_data.inc#L299)中筛出名称包含 `Twerk` 或 `Sexy` 且标有女性的全部 28 项，适合试作舞台、候场或环境舞；**不表示它们已关联三个俱乐部的任何特定舞者**。名称是 Kerosene 的场景描述，`Female, Male` 表示目录标注两者，不保证任意骨架或道具兼容。

| Scenario hash `u32` | Kerosene 名称 |
|---|---|
| `0x270C0D05` | Lean Booth Dance Twerk (Female) |
| `0xA7E4AEB4` | Lean Railing Dance Twerk (Female) |
| `0x56F2737A` | Lean Railing Front Dance Sexy (Female) |
| `0xBEB35F78` | Lean Stage Dance Twerk (Female) |
| `0xCB4A4E11` | Stand Dance Hiphop Sexy High (Female) #1 |
| `0x8577605B` | Stand Dance Hiphop Sexy High (Female) #2 |
| `0x07A03705` | Stand Dance Hiphop Sexy Low (Female, Male) |
| `0x1A94DC17` | Stand Dance Hiphop Sexy Max (Female) |
| `0x332BA4D4` | Stand Dance Hiphop Sexy Med (Female) |
| `0xD6B091A2` | Stand Dance Latin Sexy Cellphone High (Female) #1 |
| `0x214E873D` | Stand Dance Latin Sexy Cellphone High (Female) #2 |
| `0x56700DD7` | Stand Dance Latin Sexy Cellphone Low (Female) |
| `0x110F689A` | Stand Dance Latin Sexy Drink Low (Female) |
| `0x53C30AFB` | Stand Dance Latin Sexy Hands in Air High (Female) |
| `0x1A2F6C3C` | Stand Dance Latin Sexy High (Female, Male) #1 |
| `0x92CC5281` | Stand Dance Latin Sexy High (Female, Male) #2 |
| `0xC698A304` | Stand Dance Latin Sexy Low (Female, Male) |
| `0xD5B73992` | Stand Dance Rock Sexy High (Female, Male) |
| `0x183B34EE` | Stand Dance Rock Sexy Low (Female, Male) |
| `0xEF048FFD` | Stand Dance Rock Sexy Max (Female, Male) |
| `0x777E1C7E` | Stand Dance Rock Sexy Med (Female, Male) |
| `0x2C16D55C` | Stand Dance Sexy Waiting Dancer (Female) |
| `0xEB184842` | Stand Dance Techno Sexy High (Female) #1 |
| `0x59CD7CA6` | Stand Dance Techno Sexy High (Female) #2 |
| `0x05FC4868` | Stand Dance Techno Sexy Low (Female, Male) |
| `0xD447AFE4` | Stand Dance Techno Sexy Max (Female) |
| `0x84B11560` | Stand Dance Techno Sexy Med (Female) |
| `0xF9532E23` | Stand Dance Twerk (Female) |

VISE 的[动画预设](../../VISE/plugins/vise-menu/src/anim_player.hpp#L428)也列出 `0xBEB35F78`（`lean_stage_dance_twerk`）和 `0xCB4A4E11`（`stand_dance_hiphop_sexy_high`）。这是相同 scenario hash 的交叉参考，不是上述具体 clip 的逐项对应。Kerosene 通过 `TASK_START_SCENARIO_IN_PLACE_HASH` 或 `TASK_START_SCENARIO_AT_POSITION` 启动场景；它的[功能说明](../../Kerosene/docs/FEATURES.md#L65)注明该版本不直接播放单个 clip。

## 6. 模组开发注意事项

1. **先分 API**：scenario 用场景任务；字典 + clip 用脚本动画任务。VISE 的 [ScriptedAnimParams 布局与选项](../../VISE/plugins/vise-menu/src/anim_player.hpp#L15)注明适用于游戏 1.0.2.1，其他版本需重新核对。
2. **异步加载与失败处理**：VISF 先检查字典存在、请求并等待加载、检查 clip；其舞蹈流送使用 2.5 秒超时并在缺失时尝试下一项。[参考实现](../mods/intimacy/src/interaction/escort.rs#L4871)
3. **选择正确定位**：钢管动作检查 mover 并计算场景原点；双人动作分别定位演员与椅子。不能用一套固定偏移覆盖所有片段或不同身形。
4. **线程和状态清理**：VISF 将脚本动画派发到 `tid == 0` 的屏障，并在停止时清理任务；杆舞还涉及物理、碰撞和退出位置。移植时应对应处理失败、停止和恢复，而不是只复制 clip 名。[参考派发](../mods/intimacy/src/interaction/escort.rs#L5888)
5. **按模型和版本实测**：逐项验证字典、clip、骨架、场地和道具，对双人动作检查相对位置、朝向及同步；日志应包含模型、dict、clip 和失败原因。

## 7. 连贯舞段（`CLUB_DANCE_SEQUENCES`）

把同字典、同 pose 家族的 clip 按作者编排串成一段连续播放的舞蹈，而不是每条 clip 一套独立舞蹈。[实现](../mods/intimacy/src/interaction/escort.rs)中每个 `DanceStep` 是「字典 + clip + 是否循环 + 时长」；循环步（idle / base / loop_pN）按住 `hold_ms` 播放，非循环步是作者写的 `*_to_*` / `*_trans_*` 转场或 `flourish` / `react` 花式，原生脚本动画任务结束即推进（`hold_ms` 为安全上限）。整段循环播放，按 `~INPUT_CONTEXT_Y~` 切到下一段并从第一步重新开始。

`anim.rpf` 的 zlib 名表块解出了每个字典自己的 clip 名（483 条干净名字，见 `reverse-lookup/dict-clip-map.tsv`），据此编成连贯段。实测归类后，**4 段钢管舞连贯段（红心杰克钢管姿态轮播、红心杰克 VIP X 位连贯舞、快感歌舞大舞台／小舞台钢管连贯舞）已移到 §8 的 `POLE_ROUTINES`**，街头／舞台模式保留 3 段、12 步、其中 2 步为转场/花式：

| 段 | 步数 | 字典家族 | 转场来源 |
|---|---|---|---|
| Stage And Booth Twerk Set | 4 | `ambient@scenarios@lean@...@twerk@...` | 舞台/包厢 `base` 轮播 |
| Club Floor Dancer H/G Routine | 4 | `club@floor_dancer@pose_h_and_g` | `pose_h_trans_pose_f_low_ped_00` |
| Delights Cage Dancers Set | 4 | `delights@cage_dancers@dancer_a/b` | `pose_a/b/c_idle_v1_ped_00` 轮播 |

全部 12 个 `(dict, clip)` 对的名字与哈希都用标准 `joaat32` 逐个核对过名表；其中 4 对出现在历次 `FindClip` 采集池里属实证，其余为名表确证但待实测。逐步清单见 `reverse-lookup/club-routines.tsv`，生成脚本 `reverse-lookup/build_sequences.py`，本次归类迁移脚本 `reverse-lookup/apply_move_4_to_pole.py`。

## 8. 钢管舞连贯舞段（`POLE_ROUTINES`）

`DanceMode::Pole` 也采用与 §7 相同的分组方式：18 条可派发的 `POLE_MOVES`（外加 2 条仅供定位校准的内部锚点，见 §8.1）不再是 18 套独立舞蹈，而是编成 **11 段、65 步**（其中 27 步是作者写的转场 / 花式）。`~INPUT_CONTEXT_Y~` 切换的是「段」，段内步骤自动推进，整段循环。其中 8～11 段是用户实测归类后从 §7 迁入的 4 段钢管舞连贯段，迁入时按同字典家族补上了 `pole_move` 握杆参数。

差异在于钢管舞每步都需要校准过的握杆参数：`DanceStep` 增加 `pole_move: Option<NativeDanceMove>`，指向 `POLE_MOVES` 中同 pose 家族的条目；`compute_native_pole_origin` 用当前步的 `grip_right` / `grip_fwd` / `base_z_offset` / `scene_pole_local` / `scene_pole_from_clip_init` / `origin_z_offset` 计算场景原点，因此组内换步时人物仍贴在杆上。`AnimRequest` 携带该 `pole_move`，`tid == 0` 派发时直接取用；`nudge_active_pole_dance` 用 `pole_anchor_for_step(move_idx, seq_step)` 读取当前步而非段首步。`pole_bank_len()` 现在返回段数，`pole_routine_step_total()`（65）作为坏 clip 的重试预算。

`anim.rpf` 名表块新解出（见 `reverse-lookup/pole-dict-clip-blocks.txt`）：`joh@pole_dancer@pose_a_and_b` 48 个 clip（含 `a_high_trans_a_low_ped_00`、`b_low_trans_b_high_ped_00` 等姿态间转场）、`club_joh_vip_pole_dancer@pose_x` 34 个、`@high_b` 25 个、`...delights@pole_dancer@counterclockwise` 29 个、`@transitions_and_positionloops` 50 个。

| 段 | 步数 | 编排 |
|---|---|---|
| JOH Pole Pose Flow | 8 | `pose_a_and_b` 的 A/B 高低位 base，用 4 个 `*_trans_*` 姿态转场串成循环 |
| JOH VIP Pole Spin Circuit | 15 | `pose_x` / `low_a` / `low_b` / `low_d` / `high_c` 的 8 个旋转转场，间插 base / idle 落点，含 `pose_x_flourish_01_ped_00` |
| JOH Pose C/D Idle Set | 4 | `pose_c_and_d` 的 `c_low_base` + 3 个 `d_low_*` 轮播 |
| JOH Pose E/F Idle Set | 3 | `pose_e_and_f` 的 3 条采集 clip 轮播 |
| Delights CCW Pole Flow | 8 | `counterclockwise` 的 `cc_base_to_p0_a` / `cc_base_enter`，跨 `@transitions_and_positionloops` 的 `loop_pN_x_ped_00` 与 `pN_x_to_pM_y_ped_00` |
| Lucia Apartment Pole Practice | 1 | 单独保留：`scene_pole_local` 房间原点偏移，不能与其他字典混排 |
| Stripper Pole Front Twerk | 1 | 单独保留：`ambient@scenarios@prop@stripperpole` 杆前道具动画 |
| JOH Pole Pose Idle Set | 4 | 从 §7 迁入：`pose_c_and_d` / `pose_a_and_b` 同族 idle 轮播 |
| JOH VIP Pose X Routine | 3 | 从 §7 迁入：`club_joh_vip_pole_dancer@pose_x` 的 base → `pole_main_trans_low_d...` 转场 → flourish |
| Delights Big Stage Pole Routine | 6 | 从 §7 迁入：`delights@big_stage` 的 `polea_to_poleb`、`poleb_to_poled1`、`poled1_to_polea` |
| Delights Small Stage Pole Routine | 12 | 从 §7 迁入：`delights@small_stage@pole_dancer` + `@transitions_and_positionloops` 的 `loop_pN_x_ped_00` 与 `pN_x_to_pM_y` 系列 |

18 条可派发 `POLE_MOVES` 全部被覆盖（生成脚本强制断言），65 个 `(dict, clip)` 哈希逐个用标准 `joaat32` 核对；22 步在历次 `FindClip` 采集池中属实证，其余为名表确证但待实测。逐步清单见 `reverse-lookup/pole-routines.tsv`，生成 / 落地脚本为 `reverse-lookup/build_pole_routines.py` 与 `apply_pole_routines.py`。开场提示改为 `Next Routine` / 「下一组连贯舞」。

### 8.1 场景原点校准（`visf.log` 实测定位）

2026-12-24 用户对 11 段整体实测后反馈「第十个握杆位置有偏移、第一个的第一段动作位置过低与地面穿模」。`visf.log` 的 `intimacy[pole]`（dispatch 的 `clip_init` / `origin` / `extract`）与 `intimacy[pole-align]`（骨架与脚的离地高度）给出了定量依据：

- **第 10 段 `Delights Big Stage Pole Routine`（6 步）**：`clip_init=(-2.342, 1.818, 1.026)`，`|xy|=2.96m`，原逻辑把这类「房间尺度」偏移判为不能对齐，回落到 `Delights Pole Spin` 的通用握杆 `(-0.09 / 0.35)`，实测双手离杆约 0.4m。首次修法是把它当作作者杆心映射到世界杆位（`scene_pole_from_clip_init`），6 步统一指向 `POLE_MOVES[18] "Delights Big Stage Pole Anchor"`；**08:30 复测证明该假设错误**，最终方案见下方「二次复测」。
- **第 1 段 `JOH Pole Pose Flow` 前两步**（`a_high_base_ped_00` / `a_high_trans_a_low_ped_00`）：倒挂高位姿，实测骨盆在舞台面下约 1.36m、脚仅离地 0.70m，明显穿地；同段 `a_low_*` 落地步则正常。新增 `origin_z_offset` 对所有定位路径叠加场景原点抬升，前两步指向 `POLE_MOVES[19] "Pole Pose A (High, Raised)"`（`+1.30m`），第 3 步起仍是 `POLE_MOVES[5]` 的 `0.0`，不影响落地步。

这两条锚点位于 `POLE_MOVES` 末尾、不参与 `pole_bank_len()`（段数仍为 11），只在日志 `anchor='...'` 中出现。dispatch 日志新增 `authored_pole` / `z_off` 字段，便于下一轮实测直接读出每步实际使用的校准值；若仍有偏移，只需调 `origin_z_offset` 或把该步指回别的锚点。

#### 二次复测：逐 clip 握杆手对齐（2026-12-24 08:30）

用户复测反馈「第 10 个钢管舞还是存在手没有握杆」。日志 `00:24~00:29Z` 两轮（杆位 A `(-469.003,1240.586)` yaw 143.1°、杆位 B `(-684.569,1218.828)` yaw -41.7°）共 12 组 `intimacy[pole-align]`：

- 旧分支把 `clip_init` 当杆心后，`origin = pole_pos - R(eff_yaw)·clip_init`，`extract=true` 使**人物**落在杆心（`ent_d` 仅 0.00~0.23m），手却绕着杆：`|rhand_d|` = 0.321 / 0.346 / 0.349 / 0.357 / 0.473 / 0.474m，更差。`clip_init` 其实是该 clip 的 frame-0 人物原点，字典里有 polea / poleb / poled1 三根杆、各自独立录制。
- 把 `rhand_d` 用 `R(eff_yaw)^-1` 逆旋转回局部坐标，得到握杆手相对 `clip_init` 的偏移 `g`（右手 z≈地面 +1.50m，符合举手握杆；左手在腰高）。两轮不同 yaw 反推的 `g` 一致到 0.02m 以内，说明模型成立：`hand_d = R(scene_yaw)·(hand_local - m)`。
- 最终方案：`NativeDanceMove` 新增 `clip_pole_grips` 表存 6 个 clip 的 `g`；`pole_grip_scene_local()` 按 live clip 名查表，令 `P_local = m + g`（作者杆心 = 握杆手位置），交给**已验证的** `scene_pole_local` 分支。于是 `rel = -g` 被旋转到开放侧，人物站在杆旁 `|g|` 处，握杆手严格落在世界杆心。删除了错误的 `scene_pole_from_clip_init` 分支，无表匹配时安全回落到 grip 锚点。

| clip | `g = (x, y)` |
| --- | --- |
| `polea_flourish_1_ped_00` | `(0.3181, 0.0730)` |
| `polea_to_poleb_ped_00` | `(0.3291, 0.1081)` |
| `poleb_flourish_1_ped_00` | `(-0.2905, 0.1946)` |
| `poleb_to_poled1_ped_00` | `(-0.3173, 0.1646)` |
| `poled1_flourish_1_ped_00` | `(0.3546, -0.3137)` |
| `poled1_to_polea_ped_00` | `(0.3550, -0.3143)` |

日志新增 `scene_pole=Some((px,py,pz))` 字段；下轮实测若某步仍偏，只需改该 clip 在 `clip_pole_grips` 里的两个数。另注：`poled1_*` 两步 `toe_above≈-0.02m` 属 clip 自身低位姿势，本轮未动垂直参数。
