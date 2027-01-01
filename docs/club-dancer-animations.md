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
- `0x953C842F` = `joaat32("scripted@non_interactive_events@club@dancers_solicit_patron")`（2026-12-26 用完整解码名表 `names.txt` 反查并校验），是**俱乐部舞女招揽顾客字典**，同样不是 NINE1NINE 舞台字典；代码中两项已按字典族改名为 `Dancers Solicit Patron 1/2`（舞女招揽顾客 1/2）。两条 clip `0xE97B711D` / `0xF7BF8DA5` 仍未反查到明文名：**解码名表只含字典名，不含 YCD clip 名**，所以 clip 仍只能当数值使用，不要当作已解析名称。
- 同一轮反查还解出了 5 条实采 joh 钢管舞 pose clip 名：`d_low_idle_o1_ped_00` (`0x792628C4`)、`d_low_base_ped_00` (`0xD045DEC3`)、`e_low_idle_02_ped_00` (`0x41C3B50A`)、`e_low_base_ped_00` (`0x881888B0`)、`f_low_idle_02_ped_00` (`0x53E5C9FA`)，均已写入 [`POLE_MOVES`](../mods/intimacy/src/interaction/escort.rs#L278)。

| 现有标签 | 字典 hash `u32` | clip hash `u32` | 明文反查 | VISF 循环 |
|---|---|---|---|---|
| Delights Private Dance | `0xCDF58064` | `0x643BD9CC` | 字典已解析 | 是 |
| Dancers Solicit Patron 1 | `0x953C842F` | `0xE97B711D` | 字典已解析 / clip 数值 | 是 |
| Dancers Solicit Patron 2 | `0x953C842F` | `0xF7BF8DA5` | 字典已解析 / clip 数值 | 是 |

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

> 注：本节记录 2026-12-24 的历史编组（11 段 / 65 步、18 条可派发锚点）。2026-12-26 的握杆全量校准、原生 VIP 与 Delights/JOH 闭环重建、`Stripper Pole Twerk Set` 迁入与 16 段 / 96 步最新状态见 §12、§13、§14。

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

## 9. 基于解码名表的编组规范（2026-12-26 校准）

### 9.1 数据源与校验结果

本次以 1.0.2.1 的完整解码资源名表 `C:\Users\Quard\AppData\Local\vicerpf\names.txt`（878,998 条明文名；同目录 `index/ee930fde4e65a9d1.tsv` 为 RPF 文件索引）为标准，用与 [`util/math.rs`](../mods/intimacy/src/util/math.rs#L213) 一致的小写 `joaat32` 逐项复核：

| 校验范围 | 数量 | 结果 |
|---|---|---|
| `POLE_MOVES` + `TWERK_MOVES` 的字典 | 14 | 全部命中名表 |
| `CLUB_DANCE_SEQUENCES` + `POLE_ROUTINES` 的 `(dict, clip)` 步 | 77 | `dict_hash` / `clip_hash` 与 `joaat32` 全部一致；字典全部命中名表 |
| `DELIGHTS_DANCE_DICT_ANCHORS`、`NINE1NINE_STAGE_MOVES` 字典 | 3 + 2 | 全部命中名表；`0x953C842F` 本次新解析 |
| `LAP_DANCE_MOVES` + `CROWD_RAIN_CLIPS` 字典 | 6 | 全部命中名表 |

**边界**：`names.txt` 是跨归档的全局资源名表，包含动画字典名，但**不包含 YCD clip 名**。因此 §7/§8 中 clip 名的正确性来自此前 `anim.rpf` zlib 名表块的专项反查（生成脚本与 `reverse-lookup/*.tsv` 不在当前工作树中），而本次校准只保证字典名/字典 hash 层面的完备性；`0xE97B711D` / `0xF7BF8DA5` 仍保留数值。

复核脚本：[`tools/panim/verify_dance_dicts.py`](../tools/panim/verify_dance_dicts.py)，传入 `--names <names.txt>` 可重复校验全部 77 个编组步与 20 个可派发字典；`--resolve 0x...` 可直接反查任意 `joaat32` 字典哈希。

### 9.2 字典命名语法（编组的依据）

1. `scripted@businesses@strip_club@{club}@{venue}@{role}[@{pose}]`：`club` 为 `joh`、`delights`、`n1n`；`venue` 为 `big_stage`、`small_stage`、`cage_dancers`、`vip` 等；`pose` 为 `pose_a_and_b`、`pose_c_and_d`、`pose_e_and_f`、`pose_x`、`low_a/b/d`、`high_b/c` 等。
2. `scripted@non_interactive_events@club@{venue}@{role}[@{pose}]`：如 `delights@pole_dancer@counterclockwise`、`delights@pole_dancer@transitions_and_positionloops`、`floor_dancer@pose_h_and_g`、`dancers_solicit_patron`。
3. `ambient@scenarios@{interaction}@{surface}@dance@{style}[@{prop|intensity}]@{gender}@{build}@{slot}`：如 `lean@stage@dance@twerk@female_a@average@base`。
4. **关键区分**：`ambient@scenarios` 家族中的 `@base`、`@base@lod`、`@idles@idle_lo`、`@idles@idle_med`、`@react_look@active_look(@loop)`、`@active_look`、`@stand_enter*`、`@stand_exit*`、`@trans` 都是**独立字典名，不是 clip 名**；`@base` 字典内的 clip 名才是 `base`（`0x44E21C90`）。编组时不得把 `@idles@idle_lo` 当作 clip 拼到 `@base` 字典的 `clip_hash` 上。

### 9.3 编组规则

1. **同家族成段**：一段 `DanceSequence` 只串同一 pose 家族或同一场地家族的字典；允许跨字典的例外是作者共享的过渡家族（`@transitions_and_positionloops`、`@club_joh_vip_pole_dancer@low_a/b/d/high_c` 旋转转场、`@floor_to_private_trans@*`），且必须用 `*_to_*` / `*_trans_*` clip 衔接。
2. **按 clip 角色决定循环**：`base` / `idle` / `loop_pN_*` 为循环步（`looping: true`，`hold_ms` 控制停留）；`*_to_*` / `*_trans_*` / `*_flourish_*` / `*_react_*` 为非循环步（`looping: false`，`hold_ms` 仅作任务结束的安全上限）。整段循环，`~INPUT_CONTEXT_Y~` 只切段。
3. **场地与角色隔离**：JOH 与 Delights 的钢管字典不混排；`Lucia Apartment Pole Practice` 带 `scene_pole_local` 房间原点偏移、`Stripper Pole Front Twerk` 为杆前道具动画，二者各自单段；多杆 `delights@big_stage` 仅用 `clip_pole_grips` 逐 clip 对齐，不套用单杆握持参数。
4. **定位校准随步携带**：钢管段每步的 `pole_move` 指向 `POLE_MOVES` 中同 pose 家族的校准条目；高位倒挂（`a_high_*`）用 `POLE_MOVES[19]` 的 `origin_z_offset = +1.30m`，落地步保持 `0.0`。
5. **功能分类先行，避免误标**：`dancers_solicit_patron`、`delights@dance_interactions@high/mid/low`、`delights@dancer_solicit@cage_dance`、`joh@solicit_private_dance@*`、`player_private_dance@*`、`dance_table_interaction`、`table_interaction` 属**招揽/交互字典**；`dancer_private_dance`、`cage_dancers@dancer_a/b`、`floor_dancer@pose_h_and_g`、`pole_dancer@pose_*`、`big_stage`、`small_stage@pole_dancer` 才是**可循环表演字典**。`0x953C842F` 与 `0xCDF58064` 的旧标签误写成 NINE1NINE 舞台舞，现已按字典族改名。

### 9.4 已校准字典家族速查（hash 均为 `joaat32(字典名)`）

| 分类 | 字典名 | hash | 当前归属 |
|---|---|---|---|
| JOH 杆舞姿态 | `scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b` | `0xF606B268` | §8 段 1、段 2、段 8 |
| JOH 杆舞姿态 | `scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d` | `0x3DD61ED6` | §8 段 2、段 3、段 8 |
| JOH 杆舞姿态 | `scripted@businesses@strip_club@joh@pole_dancer@pose_e_and_f` | `0x66B95C0B` | §8 段 4 |
| JOH 杆舞姿态 | `scripted@businesses@strip_club@joh@club_joh_pole_dancer_pose_b` | `0x54FE6837` | 候选，未编组 |
| JOH 杆舞转场 | `scripted@businesses@strip_club@joh@pole_dancer@club_joh_pole_dancer_enters_exits` | `0xC9CBA566` | 进出场，不进循环段 |
| JOH VIP 杆舞 | `...joh@club_joh_vip_pole_dancer@pose_x` | `0xC0C1305C` | §8 段 2、段 9 |
| JOH VIP 杆舞 | `...joh@club_joh_vip_pole_dancer@low_a` / `low_b` / `low_d` / `high_c` | `0x4A231C56` / `0xB7D0F7B0` / `0x2A95DD1C` / `0x90AA7C4` | §8 段 2 |
| JOH VIP 杆舞 | `...joh@club_joh_vip_pole_dancer@high_b` | `0xF6D50359` | 候选，未编组 |
| Delights 大/小舞台 | `scripted@businesses@strip_club@delights@big_stage` | `0xDD9C7F84` | §8 段 10（逐 clip 握杆） |
| Delights 大/小舞台 | `scripted@businesses@strip_club@delights@small_stage@pole_dancer` | `0x883AD28C` | §8 段 11 |
| Delights 杆舞 | `scripted@non_interactive_events@club@delights@pole_dancer@counterclockwise` | `0x8F7878EE` | §8 段 5、`POLE_MOVES[7]` |
| Delights 杆舞 | `scripted@non_interactive_events@club@delights@pole_dancer@clockwise` | `0xB59F6205` | 候选，未编组 |
| Delights 杆舞 | `scripted@non_interactive_events@club@delights@pole_dancer@transitions_and_positionloops` | `0x12A9760F` | §8 段 5、段 11 共享过渡 |
| Delights 杆舞 | `scripted@non_interactive_events@club@delights@single_pole_dancer` | `0x99DD5953` | 候选，未编组 |
| Delights 笼中/地面 | `scripted@businesses@strip_club@delights@cage_dancers@dancer_a` / `dancer_b` | `0x19A0C51F` / `0x0B56A88B` | §7 段 3 |
| 通用地面舞 | `scripted@non_interactive_events@club@floor_dancer@pose_h_and_g` | `0x4C4B0DE0` | §7 段 2 |
| 通用地面舞 | `scripted@businesses@strip_club@joh@floor_dancers@floor` | `0x8154292` | 候选，未编组 |
| 通用 Twerk 场景 | `ambient@scenarios@lean@stage/booth/railing@dance@twerk@female_a@average@base` | `0xAB3118E5` / `0xCDD5D05C` / `0x73E909B8` 等 | §7 段 1（stage/booth）；railing 候选 |
| 通用 Twerk 场景 | `ambient@scenarios@stand@dance@twerk@female_a@average@base` / `female_b@average@base` | `0x2BAB5202` / `0x6E5A327A` | `TWERK_MOVES[2..3]` |
| 杆前道具 Twerk | `ambient@scenarios@prop@stripperpole@front@dance@twerk@dancer@female_a@average@base` | `0x1AF750EA` | §8 段 7；`@onback` (`0x9E467F4B`) 候选 |
| 交互 / 私人舞 | `scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance` | `0xCDF58064` | §2 + `LAP_DANCE_MOVES` |
| 交互 / 招揽 | `scripted@non_interactive_events@club@dancers_solicit_patron` | `0x953C842F` | §2（本次新解析） |
| 交互 / 招揽 | `...delights@dance_interactions@high/mid/low` | `0xB8C64FBC` / `0x60CDEBF1` / `0xDFDF1B54` | 候选，仅交互 |
| 交互 / 招揽 | `scripted@businesses@strip_club@delights@dancer_solicit@cage_dance` | `0x3089E764` | 候选，仅交互 |
| VIP 双人 | `scripted@non_interactive_events@club@vip@hangout@handsy` | `0x64987784` | `LAP_DANCE_MOVES[6]` |
| 公寓练习 | `scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction` | `0x30595318` | §8 段 6（单独定位） |

上表中 `...` 为同前缀省略；`@high/mid/low` 等未编组字典只有**字典级确证**，加入 `POLE_ROUTINES` / `CLUB_DANCE_SEQUENCES` 前仍需先取得其 clip 名并实机验证骨架、握杆与演出位置。

## 10. 基于 `names.txt` 的未编组舞蹈差距清单（2026-12-26）

把 `names.txt` 里的舞蹈相关字典与 `mods/**/*.rs` 中实际引用的全部字典字面量做差集：

| 分组 | 字典范围 | 总数 | 已引用 | 未编组 |
|---|---|---:|---:|---:|
| 俱乐部业务 | `scripted@businesses@strip_club@*` | 67 | 12 | **55** |
| 俱乐部事件 | `scripted@non_interactive_events@club@*` / `ped_twerk@*` | 24 | 7 | **17** |
| 剧情 / 任务 | `scripted@story@*` / `interactive_events@*` / `safehouse@*` / `open_world@*` | 45 | 1 | **44** |
| 场景舞蹈主字典 | `ambient@scenarios@*` / `scenario@*` 中以 `@base` 结尾者 | 148 | 9 | **139** |
| **合计** | | **284** | **29** | **255** |

口径说明：
- 排除 `@clusters@`（DJ 喊麦 / 配送语音群集，非舞蹈）与 `cin@` / `cine@` / `recordings@`（过场镜头名，非动画字典）。
- 场景家族只统计 `@base` 主循环字典；`@base@lod`、`@idles@*`、`@react_look@*`、`@stand_enter*` / `@stand_exit*` 是独立附属字典（见 §9.2），全量约 1,240 条，加 `--all-variants` 可列出。

### 10.1 高优先级缺口（与现有编组同场地、同家族）

| 类别 | 未编组字典（`@` 前缀省略时同 `scripted@businesses@strip_club@`） | hash |
|---|---|---|
| 杆舞姿态 | `joh@club_joh_pole_dancer_pose_b` | `0x54FE6837` |
| 杆舞姿态 | `joh@club_joh_vip_pole_dancer@high_b` | `0xF6D50359` |
| 杆舞主字典 | `joh@club_joh_vip_pole_dancer@club_joh_vip_pole_dancer` | `0x27627F73` |
| 杆舞进出场 | `joh@pole_dancer@club_joh_pole_dancer_enters_exits` | `0xC9CBA566` |
| 小舞台进出场 | `delights@small_stage@pole_dancer@club_del_pole_dancer_small_stage_enters` | `0xAAE57D1B` |
| 地面舞 | `joh@floor_dancers@floor` | `0x08154292` |
| 旋转杆舞 | `scripted@non_interactive_events@club@delights@pole_dancer@clockwise` | `0xB59F6205` |
| 单杆舞 | `scripted@non_interactive_events@club@delights@single_pole_dancer` | `0x99DD5953` |
| 舞台→地面转场 | `joh@club_joh_vip_stage_to_floor_trans` | `0xEBBF7992` |
| 舞台→私人舞转场 | `joh@club_joh_vip_floor_to_private_trans@{jason,lucia}@*`（14 条：`a_high` / `a_low` / `b_low` / `bottle` / `c_low` / `front` / `rear`） | `0x56F24F5D` … `0x27302003` |
| 私人舞 | `joh@club_joh_vip_player_private_dance@{jason,lucia}` | `0x1293EDAE` / `0x428B7E58` |
| 私人舞 | `n1n@player_private_dance` | `0xAC17001B` |
| 私人舞姿势 | `player_private_dance@delights@{jason,lucia}@pose_{stand,straddle,twerk,sit}` 等 | `0xDB490A65` … `0xA062BAB1` |
| 特殊 NPC 表演 | `delights@big_stage@vikki` / `delights@big_stage@clothing_removal` | `0x1D84F778` / `0x0D3D1582` |
| 双人 / 群组电臀 | `scripted@non_interactive_events@ped_twerk@showoff_twerk_duo` / `_group` | `0xA3C4C1F3` / `0x9BADEE4E` |
| 舞女待机 / 招揽 | `scripted@non_interactive_events@club@dancers_hangout@stand`、`delights@dancer_solicit@cage_dance`、`joh@solicit_private_dance@{jason,lucia}@*` | `0xE22F888E` / `0x3089E764` 等 |

### 10.2 场景与剧情扩展缺口

- **场景 `@base` 主字典（139 条未用）**：`ambient@scenarios@stand@dance@{techno,rock,hiphop,latin,sexy,drunk,twerk}` 共 88 条（含 `@sexy@high/med/low/max`、`@sexy@waiting@dancer@female_a/b/c`），以及 `lean@{stage,booth,railing}@dance@twerk`、`prop@stripperpole@onback@dance@twerk`、`lite@stand@joh@makeitrain@far/near`。其中 `lean@railing@dance@twerk@female_a/b`（`0x73E909B8` 等）与 `prop@stripperpole@onback`（`0x9E467F4B`）已在 §9.4 标为候选；其余多为夜店舞客通用动作，非舞女专属。
- **剧情 / 任务编舞（44 条未用）**：`scripted@story@mtl_cont@ig10_choreographed_dance@*`（含 `p1bl1..4`、`mario_and_audience`）、`ig12_lap_dance`、`ig14_backup_performer_dance`、`ig15_bachelorette_dance`、`ig16_dance_on_stage@*`、`ig2_stripper_moves`、`ig8_start_show@choreographed_dance_p1bl1..4`、`scripted@story@bil_fun@ig15_club_dj_and_gogo_dancers`、`clb_video@ig3_group_dance` 等。多数为剧本绑定演出，需裁剪为独立循环段并补齐 clip 名才能复用。

完整逐条清单（含每条 `joaat32` hash）由工具生成：
```bash
# 字典级覆盖缺口（含仅作采集锚点的字典）
python tools/panim/verify_dance_dicts.py --names "C:/Users/Quard/AppData/Local/vicerpf/names.txt" --missing
# 只看真正编入可播放序列的字典（忽略采集锚点）
python tools/panim/verify_dance_dicts.py --names <names.txt> --missing --strict
# 仅看核心俱乐部；加 --all-variants 列出 ambient 附属字典
python tools/panim/verify_dance_dicts.py --names <names.txt> --missing --group club_business club_events
```

### 10.3 本轮扩充适配结果（2026-12-26）

上表为**扩充前**差距快照。随后用 `anim.rpf` 的 16 对齐 zlib 名表块（含 `pack:/<clip>.clip` 条目）反查了这 255 个字典：命中 157 个字典、1,417 组经 `joaat32` 校验的 `(dict, clip)`（完整映射见 [`tools/panim/expanded-clip-names.tsv`](../tools/panim/expanded-clip-names.tsv)），据此完成三层适配：

1. **新增可播放序列（6 段 / 37 步）**，全部进入 `~INPUT_CONTEXT_Y~` 轮换与 `capture_dance_candidates()`：

| 序列 | 字典家族 | 步数 | 归属 |
|---|---|---:|---|
| `Dancers Hangout Stand Set` | `dancers_hangout@stand` (`0xE22F888E`) | 6 | `CLUB_DANCE_SEQUENCES` |
| `Sexy Waiting Dancer Set` | `stand@dance@sexy@waiting@dancer@female_a/b/c` | 3 | `CLUB_DANCE_SEQUENCES` |
| `Showoff Twerk Duo Loop` | `ped_twerk@showoff_twerk_duo` (`0xA3C4C1F3`) | 5 | `CLUB_DANCE_SEQUENCES` |
| `Stripper Pole Twerk Set` | `prop@stripperpole@front/onback` + `stand@dance@twerk` | 3 | `CLUB_DANCE_SEQUENCES`（§12.2 后迁入 `POLE_ROUTINES`） |
| `Delights Single Pole Dancer Flow` | `delights@single_pole_dancer` (`0x99DD5953`) + `transitions_and_positionloops` | 10 | `POLE_ROUTINES`，`pole_move = POLE_MOVES[7]` |
| `JOH VIP Pole High-B Circuit` | `joh@club_joh_vip_pole_dancer@high_b` (`0xF6D50359`) + `pose_x` | 10 | `POLE_ROUTINES`，`pole_move = POLE_MOVES[8]`（高位 +1.30m） |

2. **新增 `EXPANDED_CLUB_DANCE_DICT_ANCHORS`（255 条）**：全部缺失字典以 `clip_hash = 0` 的字典级锚点接入 `capture_dance_candidates()`，使实机采集能通过 `findclip_candidates()` 自动发现其余字典的真实 clip 名，形成「反查 → 编组 → 采集」闭环。
3. **本地化与校验**：`locales/zh-CN.json` 补入 6 条中文标签；`tools/panim/verify_dance_dicts.py` 支持 `--strict` 与 255 条锚点的逐项校验；`cargo test --manifest-path mods/intimacy/Cargo.toml --lib` 399 passed / 0 failed。

**当前状态**：`--missing` 字典级覆盖为 0（255 条已全部有锚点）；`--missing --strict` 显示仍有 248 条未进入可播放序列（俱乐部业务 54、俱乐部事件 14、剧情 44、场景 136）。这些条目要么只有字典名确证但 clip 名表未命中（如 `clockwise`、`single_pole_dancer_player_interaction` 的 `pack:/` 块未解出），要么属招揽/交互/剧情绑定字典，需按 §9.3 的功能分类另行适配。所有新编组步的 `dict_hash` / `clip_hash` 已通过 `joaat32` 校验，但握杆点与演出位置仍需实机复核。

## 11. 基于 RPF 解析数据的握杆点校准（2026-12-26）

**结论：可以。** `vicerpf 0.15.0` 已能完整解出 `.zcd` 的骨骼关键帧（含 `moverabsolutetranslation`），配合项目已有的 fr1 绑定骨架，可直接计算每个 clip 的握杆手局部坐标，无需依赖 `visf.log` 的 `intimacy[pole-align]` 逐轮实测。实机交叉验证表明，**base/idle 锚点的解析值与实机校准值误差约 2～4 cm**。

### 11.1 离线数据源与复现命令

```powershell
$V = "D:\BaiduNetdiskDownload\GTA6.Xbox.v1.0.2.1-CYBERLEEK\vicerpf-v0.15.0-windows-x64\vicerpf.exe"
$G = "D:\BaiduNetdiskDownload\GTA6.Xbox.v1.0.2.1-CYBERLEEK\GTA6.Xbox.v1.0.2.1-CYBERLEEK"
$Z = "$G\anim.rpf\anim\ingame\scripted\clip_businesses.rpf\scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d.zcd"

& $V convert "$G\packs.rpf\packs\base\models\metaped_fragments.rpf\ambient_femalebody_head.zft" --clip $Z -o glb_out   # 598 节点 fr1 骨架 + 逐帧动画
& $V convert $Z -o json_out                                                                                          # <dict>.zcd.json：每帧骨骼轨道 + mover
& $V cat $Z > pose_c_and_d.zcd                                                                                       # RSC8 原始体：clip 名桶 + playback 窗口 [start,end]
```

- `.zcd.json` 的 `bone` 是 `joaat32(骨骼名)`（也接受明文名），`kind` 含 `bonerotation` / `bonetranslation` / `moverabsolutetranslation`，时间轴 30 fps。
- `vicerpf convert --clip` 导出 glTF 时**刻意跳过** `SKEL_ROOT` 与 `OH_Mover`（见 vicerpf `src/clip.rs`），所以 mover 必须从 `.zcd.json` 取，不能从 glb 取。
- `tools/panim/rigs/target_fr1_bind.json` 给出 fr1 的 78 根核心骨骼 hash、父子关系与 bind TRS，坐标系与 zcd 一致（**游戏 Z-up**），无需 glb 的 Y-up 转换。
- RSC8 体 `+0x48` buckets / `+0x50` 桶数 / `+0x58` 节点数解析出 `pack:/<clip>.clip`；clip 对象 `+0x28` 名称、`+0x78` 时长，playback 对象 `+0x28` 起始秒、`+0x2C` 结束秒；用「`seconds >= end` 的最小 animation」定位目标动画，起始帧 `round(start × (frames-1)/seconds)`。

### 11.2 坐标语义

`SKEL_R_Hand` 在 clip 起始帧的世界 XY（相对 `SKEL_ROOT`）就是 `compute_pole_move_anchor` 所需的 `(grip_right, grip_fwd)`；手 Z 反映握杆高度，可用于判定高挂/低位与 `origin_z_offset`。对逐 clip 握杆表 `clip_pole_grips`，实机反推的 `g = hand - clip_init` 对应 `R_hand(frame) - mover(frame)` 的 XY（mover 取自 `.zcd.json`）。

### 11.3 与实机 `POLE_MOVES` 的交叉验证

| clip | RPF 解析 `(grip_right, grip_fwd)` | 实机值 | 偏差 | 结论 |
|---|---|---|---|---|
| `a_high_base_ped_00` | `(+0.2220, -0.0905)` | `(+0.21, -0.07)` | ≈0.025 m | 高挂锚点吻合 |
| `c_low_base_ped_00` | `(+0.2297, -0.1063)` | `(+0.21, -0.10)` | ≈0.021 m | 低位锚点吻合 |
| `b_low_base_ped_00` | `(+0.0505, +0.3417)` | `(+0.01, +0.33)` | ≈0.043 m | 吻合 |
| `b_high_base_ped_00` | `(+0.0543, -0.0707)` | `(0.00, +0.36)` | ≈0.43 m | 需确认握杆手/帧 |
| `a_low_base_ped_00` | `(+0.1488, +0.2641)` | `(+0.05, -0.06)` | ≈0.33 m | 需确认握杆手/帧 |
| `d_low_base_ped_00` / `d_low_idle_o1_ped_00` | `(+0.0042, +0.3900)` | 复用 `(+0.21, -0.10)` | ≈0.55 m | 复用近似值非逐 clip 最优 |

### 11.4 工具与落地边界

```bash
# 对照 POLE_MOVES 输出某个字典全部已用 clip 的 RPF 握杆值
python tools/panim/pole_grip_from_rpf.py \
    --bind tools/panim/rigs/target_fr1_bind.json \
    --json <json_out>/.../<dict>.zcd.json \
    --zcd <cat_out>/<dict>.zcd \
    --compare mods/intimacy/src/interaction/escort.rs
# --clip <stem> 单条；--all 输出该字典全部 clip（流式解析，支持 478 MB 的 big_stage）
```

**边界**：
1. 仅当 clip 的起始帧即握杆姿态（base / idle / 低高位 base）时，`grip_right/grip_fwd = R_hand(frame0)` 可直接采用；转场 / flourish 类 clip 的握杆手随时间变化（如 `polea_flourish_1_ped_00` 起始帧双手对称在腰高 `z≈0.046`），需按手高 `≈floor+1.50 m` 筛选握杆帧后再取 `g`，不能盲取首帧。
2. 部分 clip 由左手握杆或存在双手换握；工具同时输出 `L_hand (x,y,z)` 以便判定。
3. §11 记录的是**首轮交叉验证**（未改写既有锚点）。随后按实机反馈对偏差较大的锚点完成了全量 RPF 校准，并新增逐 clip 覆盖表 `NATIVE_CLIP_GRIPS`，详见 §12。

## 12. 握杆全量校准与原生连段重建（2026-12-26）

实机反馈：露西亚公寓练习杆位准确、部分锚点准确，但其余多处握杆偏差明显；现有连段「太不连贯」。本轮据此做了握杆全量校准、逐 clip 覆盖表与原生 VIP 连段重建（全部通过 `cargo test --manifest-path mods/intimacy/Cargo.toml --lib` 399 passed / 0 failed 与 `verify_dance_dicts.py` 102 步 / 19 字典 / 255 锚点校验）。

### 12.1 逐 clip RPF 握杆对比（全部 20 个 `POLE_MOVES`）

数据源：`vicerpf convert <dict.zcd>` 生成的 `.zcd.json` 30 fps 骨骼轨道 + `tools/panim/rigs/target_fr1_bind.json` 的 game Z-up fr1 骨架，配合 `vicerpf cat <dict.zcd>` 的 RSC8 playback 窗口定位 clip 起始帧。下表 `RPF` 为起始帧握杆手 `SKEL_R_Hand` / `SKEL_L_Hand` 相对 `SKEL_ROOT` 的 XY（取手 Z 更高者），「落盘」为本轮 `escort.rs` 实际值。

| # | 标签 | clip | RPF `(right, fwd)` / 手 Z | 校准前 | 本轮落盘 | 处理 |
|---:|---|---|---|---|---|---|
| 0 | `Pole Pose B (High)` | `b_high_base_ped_00` | `(+0.054, -0.071)` / +0.537 | `(0.000, +0.360)` | `(+0.054, -0.071)` | 改为 RPF 右手 |
| 1 | `Lucia Pole Practice` | `pole_dance_practice_lucia` | `(+0.229, +0.051)` / -0.065 | `(0.000, +0.350)` | **保持原值** | 实机 1mm 验证的 `scene_pole_local = [-0.863, 2.846, -1.753]`；`.zas` 场景矩阵一致，不受 grip 影响 |
| 2 | `Pole Spin CW (Low)` | `low_a_pole_main_trans_low_b_pole_cw_ped_00` | `(+0.059, -0.058)` / +1.011 | `(0.000, +0.350)` | `(+0.059, -0.058)` | 改为 RPF 右手 |
| 3 | `Pole Pose B (Low)` | `b_low_base_ped_00` | `(-0.020, +0.362)` / +0.899 | `(+0.010, +0.330)` | 保持 | 实机误差 ≈4.4 cm |
| 4 | `Pole Spin CCW (Low)` | `low_b_pole_main_trans_low_d_pole_ccw_ped_00` | `(-0.022, +0.371)` / +0.899 | `(0.000, +0.350)` | 保持 | 实机误差 ≈2.2 cm |
| 5 | `Pole Pose A (Low)` | `a_low_base_ped_00` | `(+0.149, +0.264)` / +0.665 | `(+0.050, -0.060)` | `(+0.149, +0.264)` | 改为 RPF 右手 |
| 6 | `Pole Spin 180 (Low)` | `low_a_pole_main_trans_low_b_pole_180_long_ped_00` | `(+0.059, -0.058)` / +1.011 | `(0.000, +0.350)` | `(+0.059, -0.058)` | 同 `low_a` 起始姿态 |
| 7 | `Delights Pole Spin` | `cc_idle_00_ped_00` | `(+0.306, -0.108)` / -0.033 | `(-0.090, +0.350)` | `(+0.306, -0.108)` | 改为 RPF 右手 |
| 8 | `Pole Spin CW (High)` | `high_c_pole_main_trans_high_b_pole_cw_ped_00` | `(+0.032, +0.395)` / -0.093 | `(0.000, +0.350)` | 保持 | 实机误差 ≈2.6 cm |
| 9 | `Pole Pose C (Low)` | `c_low_base_ped_00` | `(+0.230, -0.106)` / +0.903 | `(+0.210, -0.100)` | 保持 | 实机误差 ≈2.1 cm |
| 10 | `Pole Spin CW (Low D)` | `low_d_pole_main_trans_low_a_pole_cw_ped_00` | `(-0.105, +0.427)` / +0.169 | `(0.000, +0.350)` | `(-0.105, +0.427)` | 改为 RPF 左手 |
| 11 | `Pole Twerk (Front)` | `base` | `R/L = (±0.516, -0.161)` / +0.046 | `(0.000, +0.380)` | 保持原值 | 起始帧双手腰高对称，非握杆帧，不盲取 |
| 12 | `Pole Pose A (High)` | `a_high_base_ped_00` | `(+0.222, -0.091)` / -0.281 | `(+0.210, -0.070)` | 保持 | 实机误差 ≈2.5 cm |
| 13 | `Captured Pole Dance 1` | `d_low_idle_o1_ped_00` | `(-0.105, +0.427)` / +0.168 | `(+0.210, -0.100)` | `(-0.105, +0.427)` | 改用 `low_d` 家族左手握杆 |
| 14 | `Captured Pole Dance 2` | `d_low_base_ped_00` | `(-0.105, +0.427)` / +0.168 | `(+0.210, -0.100)` | `(-0.105, +0.427)` | 同上 |
| 15 | `Jack of Hearts Stripper Dance 1` | `e_low_idle_02_ped_00` | 双手低位（非握杆帧） | `(+0.210, -0.100)` | `(-0.003, +0.184)` | 复用 `e_low_base_ped_00` 双手握杆 |
| 16 | `Jack of Hearts Stripper Dance 2` | `e_low_base_ped_00` | `(-0.003, +0.184)` / +0.908 | `(+0.210, -0.100)` | `(-0.003, +0.184)` | 改为 RPF 左手 |
| 17 | `Jack of Hearts Stripper Dance 3` | `f_low_idle_02_ped_00` | 双手低位（非握杆帧） | `(+0.210, -0.100)` | `(-0.003, +0.184)` | 与 `e_low` 家族同握手 |
| 18 | `Delights Big Stage Pole Anchor` | `polea_flourish_1_ped_00` | `R/L = (±0.516, -0.161)` / +0.046 | `(-0.090, +0.350)` | 保持 | 仅作 `clip_pole_grips` 场景原点锚点，起始帧非握杆帧 |
| 19 | `Pole Pose A (High, Raised)` | `a_high_base_ped_00` | `(+0.222, -0.091)` / -0.281 | `(+0.210, -0.070)` | 保持 | 高位悬挂锚点 |

### 12.2 街头模式末项迁入钢管舞

先误将 `NINE1NINE_STAGE_MOVES` 的 `Dancers Solicit Patron 2`（`0x953C_842F` / `0xF7BF_8DA5` = `base_friday_1_ped_00`）当作「末项」迁至 `POLE_MOVES[20]`；用户确认判断有误后已**完整还原**（`NINE1NINE_STAGE_MOVES` 3 项、`POLE_MOVES` 20 项与断言全部复原）。

真正的「整条街头模式末项」是 `CLUB_DANCE_SEQUENCES` 的最后一段 **`Stripper Pole Twerk Set`**（原街头/舞台 bank 第 14 项）：3 步依次为 `prop@stripperpole@front@dance@twerk@dancer@female_a@average@base`、`...onback@...`、`stand@dance@twerk@female_a@average@base`，全部 `clip_name = "base"`。现已整段从 `CLUB_DANCE_SEQUENCES` 移至 `POLE_ROUTINES` 末尾（第 14 段），并为 3 步补上 `pole_move: Some(POLE_MOVES[11])`（`Pole Twerk (Front)`，grip `(0.00, +0.38)`，与第一步字典/clip 完全一致）。

| bank | 迁移前 | 迁移后 |
|---|---:|---:|
| `CLUB_DANCE_SEQUENCES` | 7 段 / 29 步 | 6 段 / 26 步 |
| `POLE_ROUTINES` | 13 段 / 73 步 | 14 段 / 76 步（§13 后 15 段 / 79 步，§14 后为 16 段 / 96 步、45 个非循环过渡） |
| `NINE1NINE_STAGE_MOVES` | 3 项 | 3 项（未动） |
| `POLE_MOVES` | 20 项 | 20 项（未动） |

中文标签「钢管前后扭臀组合」已在 `locales/zh-CN.json` 中存在，无需新增本地化。

### 12.3 反汇编 `game_scarlett_master.exe` 与原生 `.zas` 状态机

对 115 MB PE32+ x64 主程序（`.text` VA `0x140001000` Raw `0x00000400`，`.rdata` VA `0x145f41000` Raw `0x5f3fe00`）做了字符串与 joaat32 扫描（Capstone 5.0.7 反汇编抽样）：

- `strip_club`、`pole_dancer`、`crClipDict`、`FindClip` 明文命中均为 0；字符串/哈希高度混淆或运行期构造。
- 用 `names.txt` 全部 878,913 个 hash 单遍扫描 `.text`，得到 57,211 次随机分布命中，不具备序列判别力；典型命中函数（如 `0x423cfc0` 附近 `0xC000F020`）仅为小型数学函数，不是舞蹈序列表。
- **结论：exe 不适合直接抽取原生舞蹈序列**，改以 RPF 原生动画资源为准。

原生序列来源：`anim.rpf/anim/animscenes/scripted@businesses.rpf/scripted@businesses@joh@club_joh_vip_pole_dancer@club_joh_vip_pole_dancer.zas`（转 XML 13.3 MB，117 个 `_0x32C69AAE` 状态、2,047 个 `_0xE71BD32A` clip 引用）。其中 `{dict, clip}` 的 `_0x25DE16DF` / `_0x24FC8F24` 解出 6 个原生字典（`low_a/b/d`、`high_b/c`、`pose_x`）与 14 条 authored `_trans_` clip。原生循环为 `low_a -> low_b -> low_d -> low_a` 与 `high_b -> high_c / pose_x -> high_b`。

据此初步重写两条杆舞连段（不再交错无关 base/idle/pose 家族）；**该 6 步 / 7 步版本经 `.zcd` 端点复核仍存在 0.30～1.58 m 手位跳变，已在 §13 以精确端点闭环取代**：

- `JOH VIP Pole Spin Circuit`（6 步）：`low_a→low_b` CW → `low_b→low_d` CCW → `low_d→low_a` CW → `low_a→low_b` 180_long → `low_b→low_d` CW → `low_d→low_a` main_long。
- `JOH VIP Pole High-B Circuit`（7 步）：`high_b→high_c` main_long → `high_c→high_b` CW → `high_b→pose_x` short → `pose_x→high_b` short → `high_b→high_c` CW_long → `high_c→pose_x` → `pose_x→high_b` CW。

`POLE_ROUTINES` 总步数由 85 调整为 73（非循环过渡 37 步），同步更新单元测试断言。

### 12.4 `NATIVE_CLIP_GRIPS` 与不切断过渡的推进语义

新增 `NATIVE_CLIP_GRIPS`（16 条）按 clip 名精确覆盖 `pole_move` 的 `(grip_right, grip_fwd)`，在 `dance_request_for_step()` 中通过 `native_grip_for_clip()` 应用；数值全部由对应 VIP `.zcd` 起始帧握杆手计算，保证相邻 `_trans_` clip 的手位连续。

连段推进原先统一以 `hold_ms`（2..6 s）强制切断，会把原生 10..30 s 过渡动画截断，是「不连贯」的主因之一。现改为：

```rust
let limit_ms = if step.looping { req.hold_ms } else { 60_000 };
if elapsed >= limit_ms || task_finished {
    advance_sequence_step(&mut st, now_ms, task_finished, limit_ms);
}
```

即循环步仍按 `hold_ms` 轮换；非循环 authored 过渡等待 `TASK_SCRIPTED_ANIMATION` 自然结束（`is_script_task_active_locked` 变 false，且仅在派发后 ≥500 ms 才判定，避免误触发），60 s 仅作安全上限。

### 12.5 复现与实机复验

```bash
# 1) 提取 .zcd / .zcd.json，计算全部 POLE_MOVES 与 VIP 原生过渡握杆点
python tools/panim/pole_grip_from_rpf.py --bind tools/panim/rigs/target_fr1_bind.json \
    --json <dict>.zcd.json --zcd <dict>.zcd --all --compare mods/intimacy/src/interaction/escort.rs
# 2) 校验字典 / clip / 哈希
python tools/panim/verify_dance_dicts.py --names "C:/Users/Quard/AppData/Local/vicerpf/names.txt"
# 3) 单元测试
cargo test --manifest-path mods/intimacy/Cargo.toml --lib
```

实机建议优先复验：`Pole Pose B (High)`、`Pole Pose A (Low)`、`Delights Pole Spin`、`Captured Pole Dance 1/2`、`Jack of Hearts Stripper Dance 1/2/3`、`JOH VIP Pole Spin Circuit` 与 `JOH VIP Pole High-B Circuit` 的杆位贴合与过渡衔接；`Lucia Pole Practice` 未改动。

## 13. 原生 `.zas` 状态机复核与精确端点闭环（2026-12-26）

用户实机反馈：「握杆都很准确了，部分舞蹈高度不准确，另外感觉还是连贯性不对，你确定编组是这样的吗？是不是存在错误的编组，查看原生设计」。据此对 `club_joh_vip_pole_dancer.zas` 与 6 个 VIP `.zcd` 做了原生状态集、端点连续性与高度复核，确认 §12.3 的初步连段确实存在错误编组与高度断崖。

### 13.1 原生 `.zas` 状态集与高度/旋转变体矩阵

`anim.rpf/anim/animscenes/scripted@businesses.rpf/scripted@businesses@joh@club_joh_vip_pole_dancer@club_joh_vip_pole_dancer.zas`（转 XML 13.3 MB，根 `_0x1EBDDB5B`）：

- 117 个 `_0x32C69AAE` 状态、2,047 个 `_0xE71BD32A` clip 引用、117 组唯一 `(dict, clip)`；`_0x25DE16DF` = dict hash，`_0x24FC8F24` = clip hash。
- 6 个原生 VIP 字典：`...joh@club_joh_vip_pole_dancer@low_a` / `low_b` / `low_d` / `high_b` / `high_c` / `pose_x`；对应 `.zcd` 共 125 个 clip。
- `_0xCCAB9307` 含 9 组 `_0x59CA5626` 矩阵（`0x2D8D664D` Z `1.174012`、`0xFCCBB39E` Z `2.024012`、`0x51C115E1` Z `0.326636`、`0x4CA00368` Z `-0.100988`、`0xC9C93538` Z `1.029863`、`0xD67F9817` Z `0.338218`、`0x66D93DD6` Z `-0.2224`、`0x190109D2` Z `1.736922`、`0xD37E20B8` Z `-0.31789`），定义高度 / 旋转 / 杆位变体。
- `_0x9F361A6C` 目标主要是 `0x52172826` / `0x80EFD5F5`，不直接等同 `_0x32C69AAE` 状态键，因此状态转移图未完全解码；最终判据采用「原生 `.zas` 状态集 + `.zcd` 双手/mover 端点精确匹配」重建真实可播放闭环。

### 13.2 端点连续性判据与闭环搜索

对 6 个 VIP 字典 125 个 clip 的 `.zcd` 逐帧重建 fr1 骨架（`tools/panim/rigs/target_fr1_bind.json`，game Z-up），按 RSC8 playback `[start, end]` 取首尾帧：

- 手位误差：前一条 clip 的 `SKEL_R_Hand` / `SKEL_L_Hand` 末端，与后一条起始双手的**最小配对距离**（允许左右手互换，4 种配对取 min）。
- 位移误差：`moverabsolutetranslation` 末端与下一条起始的 3D 距离；同时核对 `mover.z ≈ 0.90` 与 `SKEL_L_Toe0.z ≈ -0.84..-1.00` 是否保持同一高度层。

在 125 个节点上得到 93 个精确后继、554 条边、263 个闭环；筛选无高度跨越、时长与动作语义匹配的最长闭环替换原有编组。

### 13.3 三条原生精确闭环

| 连段 | 步数 / 时长 | 手位最大 gap | mover 最大 gap | 高度层 | 说明 |
|---|---:|---:|---:|---|---|
| `JOH VIP Pole Spin Circuit` | 10 步 / 64.8 s | 0.021 m | 0.014 m | `mover.z≈0.90`，`toe0≈-0.84..-0.87` | 跨 `low_a/low_b/low_d/pose_x` 的原生 LOW 闭环 |
| `JOH VIP Pole High-B Circuit` | 6 步 / 44.6 s | 0.000 m | 0.000 m | `mover.z≈0.90`，`toe0≈-0.86..-1.00` | `high_b/high_c/pose_x` 原生 HIGH 闭环，含 `180` 转体 |
| `JOH VIP Pose X Routine` | 4 步 / 54.8 s | 0.006 m | 0.000 m | `mover.z≈0.90`，`toe0≈-0.17..-0.85` | `pose_x` 家族闭环（base / long / flourish 02 / flourish 01） |

LOW 闭环 10 步依次为：`low_a_pole_main_trans_pose_x_pole_main_short_ped_00` → `pose_x_pole_main_trans_low_b_pole_cw_ped_00` → `low_b_pole_cw_trans_pose_x_pole_main_ped_00` → `pose_x_pole_main_trans_low_a_pole_ccw_ped_00` → `low_a_pole_ccw_trans_low_d_pole_main_ped_00` → `low_d_pole_main_trans_low_a_pole_cw_ped_00` → `low_a_pole_cw_trans_pose_x_pole_main_ped_00` → `pose_x_no_contact_04_ped_00` → `pose_x_pole_main_trans_low_d_pole_cw_ped_00` → `low_d_pole_cw_trans_low_a_pole_main_ped_00`（wrap 0.014 m）。

HIGH 闭环 6 步依次为：`high_b_pole_ccw_trans_pose_x_pole_main_ped_00` → `pose_x_pole_main_trans_high_b_pole_ccw_ped_00` → `high_b_pole_ccw_trans_high_c_pole_main_ped_00` → `high_c_pole_180_trans_high_b_pole_main_ped_00` → `high_b_pole_180_trans_high_c_pole_main_ped_00` → `high_c_pole_main_trans_high_b_pole_ccw_ped_00`（wrap 0.000 m）。

### 13.4 高度断崖修复：高位倒挂独立成段

`a_high_base_ped_00` 原生为头下脚上的倒挂姿态（起点 `head z≈-0.72`、`toe z≈-0.24`、`R_hand z≈-0.28`，而地面姿态 `toe z≈-0.84`），需要 `POLE_MOVES[19]` 的 `origin_z_offset = 1.30` 才能离地。原先把它放在 `JOH Pole Pose Flow` 前两步，第 3 步回落到地面时产生约 1.30 m 的高度断崖，即用户所见「部分舞蹈高度不准确」。

- `compute_native_pole_origin` 按 `clip_init_mover.z` 决定 `origin_z` 取 `floor_z` 还是 `floor_z + PED_STANDING_HALF_HEIGHT`，再叠加 `mv.origin_z_offset`。
- 从 `JOH Pole Pose Flow` 移除 `a_high_base_ped_00` 与 `a_high_trans_a_low_ped_00`，新增独立单步循环段 `JOH A-High Inverted Hang`（`locales/zh-CN.json`：「红心杰克 A 高位倒挂」），避免同一 routine 内跨高度层。
- 单元测试 `pole_origin_calibrations_align_big_stage_pole_and_lift_high_hang` 改为断言独立 `JOH A-High Inverted Hang` 不复存在于 grounded `JOH Pole Pose Flow`。

### 13.5 `NATIVE_CLIP_GRIPS` 扩充

`NATIVE_CLIP_GRIPS` 由 16 条扩充至 **34 条**，逐 clip 覆盖 `dance_request_for_step()` 的 `(grip_right, grip_fwd)`，确保同一 dip 家族的 `_trans_` clip 共享一致的握杆 XY（如 `low_a` 家族 `(+0.059, -0.058)`、`low_d` 家族 `(-0.105, +0.427)`、`pose_x` 家族 `(-0.045, +0.616)`、`high_b` 家族 `(-0.068, +0.408)`、`high_c` 家族 `(+0.140, +0.333)`）。

### 13.6 遗留段落与后续

用同一端点判据初扫时，Delights / JOH 遗留段落存在 0.25～4.25 m 跳变；根因是**多 `.anim` 动画组的 clip 绑定歧义 + 跨字典/跨高度层混编**。逐条绑定分析与重编结果见 **§14**。

### 13.7 验证结果（§13 完成时快照）

```bash
cargo test --manifest-path mods/intimacy/Cargo.toml --lib
# 399 passed / 0 failed / 2 ignored

python tools/panim/verify_dance_dicts.py --names "C:/Users/Quard/AppData/Local/vicerpf/names.txt"
# Checked 105 (dict, clip) steps, 18 NativeDanceMove/PairedLapMove/CrowdRain dicts,
# and 255 expanded capture anchors — OK
```

§13 完成时规模：`POLE_ROUTINES` 15 段 / 79 步（38 个非循环过渡）；§14 重编后为 16 段 / 96 步（45 个非循环过渡）。

## 14. Delights / JOH 逐 clip 动画组绑定与原生闭环重编（2026-12-26）

### 14.1 精确 clip → `.anim` 绑定（消除多动画组歧义）

`vicerpf convert <dict.zcd>` 输出的 `.zcd.json` 含多条 `.anim` 时间线（如 `counterclockwise` 有 4 条、`single_pole_dancer` 有 30 条），每条时间线上排布多个带 `[start, end]` 播放窗口的 clip，且窗口在不同动画组间重叠。此前按「最短覆盖动画 `min(seconds)`」选取动画组的启发式会把 clip 错配到另一条时间线，是 §13.6 大 gap 的**主要测量误差源**。

从 `vicerpf cat <dict.zcd>` 的 RSC8 原始体可无损解出真实绑定链：

```text
clip_obj            -> ptr(obj+0x28) = "pack:/<clip>.clip" 名
                    -> ptr(obj+0x68) = ap (播放窗口容器)
ap                  -> ptr(ap)       = aobj (start=f32(+0x28), end=f32(+0x2C), rate=f32(+0x30))
aobj+0x00           -> anim_obj      (clip 数 u32(+0x10), 时长 f32(+0x28), .anim 名 ptr(+0x30))
```

对 8 个字典（5 个 Delights + 3 个 JOH Pose）共 **519 个 clip** 全部解出 `.anim` 名与时长，与 `.zcd.json` 的 `animations[].name` / `seconds` 逐一 1:1 校验，零错配。重算后确认：

- `single_pole_dancer` 是 Delights 单杆舞者的**完整超集**（199 clip，统一 `mover.z≈0.98`、`toe0≈-0.54..-0.85`），包含 `base_*`、`cc_*`、`loop_p0..p6_{a|b}`、`pX_*_to_pY_*`、flourish 与服装 clip，全池共享规范端点（精确后继 2,383 条）。
- `small_stage@pole_dancer`（107 clip，统一 `mover.z≈0.98`）是小舞台版本，不含 `loop_*`，由转场 clip 直接首尾相接。
- `counterclockwise`（20 clip）+ `transitions_and_positionloops`（50 clip）构成另一套**逆时针多杆位状态机**：`loop_pX_*` 的 `mover.z` 在 `0.96 / 1.41` 两档交替（对应不同杆位高度层），且没有回基座路径，因此不能与前两者混编。
- `pose_a_and_b` / `pose_c_and_d` / `pose_e_and_f` 均为规范端点池，但 `a_low` 与 `b_low` 手位差 0.442 m、`e_low` 与 `f_low` 差 0.328 m，且 `a_high_*` 倒挂层 `toe0≈-0.24`、`b_low_base` 等少数 clip 属于零 mover 动画组（`m0=(0,0,0)`）——同一固定 Z 的 routine 内不得混用不同家族或高度层。

### 14.2 重编结果（全部 0.000 m 端点闭环）

| 连段 | 步数 / 时长 | 使用字典（单一原生坐标系） | 最大手位 / mover gap | wrap gap |
|---|---:|---|---:|---:|
| `JOH Pole Pose Flow` | 7 / 78.5 s | `pose_a_and_b`（A_low 家族） | 0.000 / 0.000 m | 0.004 m |
| `JOH Pole Pose Idle Set` | 5 / 48.6 s | `pose_a_and_b`（B_low 家族，排除零 mover clip） | 0.000 / 0.000 m | 0.000 m |
| `JOH Pose C/D Idle Set` | 4 / 35.3 s | `pose_c_and_d`（D_low 家族） | 0.000 / 0.000 m | 0.000 m |
| `JOH Pose E/F Idle Set` | 5 / 45.5 s | `pose_e_and_f`（E_low 家族） | 0.000 / 0.000 m | 0.000 m |
| `JOH Pose F Low Idle Set`（新增） | 3 / 28.8 s | `pose_e_and_f`（F_low 家族） | 0.000 / 0.000 m | 0.000 m |
| `Delights CCW Pole Flow` | 14 / 114.7 s | `single_pole_dancer` | 0.000 / 0.000 m | 0.000 m |
| `Delights Small Stage Pole Routine` | 13 / 162.0 s | `delights@small_stage@pole_dancer` | 0.000 / 0.000 m | 0.000 m |
| `Delights Single Pole Dancer Flow` | 13 / 108.2 s | `single_pole_dancer` | 0.000 / 0.000 m | 0.000 m |

关键改动：

- 三条 Delights 段不再把 `transitions_and_positionloops` 的 `loop_pN_*` 混入 `small_stage` / `single_pole_dancer`（这些同名 clip 在不同字典中是**不同作者版本**，如 `transitions_and_positionloops.loop_p0_a` 的 `mover.z=1.41 / toe0=-0.97`，而 `single_pole_dancer.loop_p0_a` 是 `0.98 / -0.54`）。
- `Delights CCW Pole Flow` 把原先错放在末尾的入口 clip `cc_base_enter_ped_00`（无前驱，属离场/入场段）改为 `base_idle_00` → `base_c_to_cc` → `cc_idle_00` → `cc_base_to_p0_a` 的标准 CCW 进场，末尾以 `base_to_p4_exit_a` 回基座闭环；原 4.25 m 跳变归零。
- `Delights Small Stage Pole Routine` 去除 `p3_b_flourish_0_ped_00`（零 mover 组，进出各 1.60 m 跳变），改为 12 条连续转场 + `base_to_p0_exit_a` 闭环。
- `JOH Pole Pose Flow` 改为纯 A_low 规范闭环，不再跨 `a_low → b_high → b_low` 高度/握杆家族；B_low 留在 `JOH Pole Pose Idle Set`；`a_high_base_ped_00` 仍在独立 `JOH A-High Inverted Hang`。
- 新增 `JOH Pose F Low Idle Set`（zh-CN「红心杰克 F 低位轮播」），保证采集锚点 `f_low_idle_02_ped_00` 仍可作为可播放步派发，同时不把 E/F 两个不同握杆姿态混在同一 routine。

握杆锚点未改（用户已实机确认准确）；新增步仍使用对应 `POLE_MOVES` 锚点，并由 `compute_native_pole_origin` 按 `clip_init_mover` 走原生场景原点路径。

### 14.3 最终验证

```bash
cargo test --manifest-path mods/intimacy/Cargo.toml --lib
# 399 passed / 0 failed / 2 ignored

python tools/panim/verify_dance_dicts.py --names "C:/Users/Quard/AppData/Local/vicerpf/names.txt"
# Checked 122 (dict, clip) steps, 18 NativeDanceMove/PairedLapMove/CrowdRain dicts,
# and 255 expanded capture anchors — OK
```

当前规模：`POLE_ROUTINES` **16 段 / 96 步**（45 个非循环过渡），`CLUB_DANCE_SEQUENCES` 6 段 / 26 步，`NINE1NINE_STAGE_MOVES` 3 项，`POLE_MOVES` 20 项。按精确动画组绑定重算，全部重编段落逐边及 wrap gap 均为 0.000 m（仅 A_low wrap 0.004 m，浮点量化）。

剩余未做逐 clip 闭环核验的仅 `Delights Big Stage Pole Routine`（6 步，见 §15）与单步/三步独立段（`Lucia Apartment Pole Practice`、`Stripper Pole Front Twerk`、`Stripper Pole Twerk Set`、`JOH A-High Inverted Hang`）。

## 15. Delights Big Stage 逐 clip 绑定与闭环核验（2026-12-26）

### 15.1 精确 clip → `.anim` 绑定

`scripted@businesses@strip_club@delights@big_stage.zcd`（20.6 MB RSC8 体，`dict_hash=0xDD9C7F84`）导出约 500 MB `.zcd.json`。用 §14.1 的 RSC8 绑定链解析（本字典的 `ap` 为 `0x18` 字节步长数组：`ap + 0x18*w → aobj(start=f32(+0x28), end=f32(+0x2C), anim_obj=ptr(+0x00))`，`anim_obj(+0x28 时长, +0x30 ".anim" 名)`）：

- **264 个 clip → 71 个 `.anim` 动画组**，每个 clip 恰好 1 个播放窗口；
- 与 `.zcd.json` 的 `animations[].name` / `seconds` 逐一 1:1 校验：**264/264、71/71、0 时长错配、0 缺失**。

按精确绑定计算每 clip 首末帧 `SKEL_R_Hand` / `SKEL_L_Hand` / `SKEL_L_Toe0` / `SKEL_Head` 与 `moverabsolutetranslation`，得到 264 节点 / 1,908 条精确后继（tol=0.02 m）的原生端点图。

### 15.2 当前 6 步闭环核验结论：编组正确，无需改动

| 步 | clip | 原生时长 | `hold_ms`（已按原生调高） | `mover` XY, Z | `R0.z`（相对 root） | `toe0` | 入边手位 / mover gap |
|---|---|---:|---:|---|---:|---:|---:|
| 1 | `polea_flourish_1_ped_00` | 26.3333 s | 26333 | `(-2.34, +1.82), 1.03` | `+0.671` | `-0.886` | —（wrap 0.0001 / 0.0001 m） |
| 2 | `polea_to_poleb_ped_00` | 6.5667 s | 6567 | `(-2.34,+1.82) → (+0.23,-0.13), 1.03` | `+0.671 → +0.477` | `-0.874` | 0.0001 / 0.0000 m |
| 3 | `poleb_flourish_1_ped_00` | 15.7333 s | 15733 | `(+0.23, -0.13), 1.03` | `+0.477` | `-0.874` | 0.0002 / 0.0001 m |
| 4 | `poleb_to_poled1_ped_00` | 15.1333 s | 15133 | `(+0.23,-0.13) → (-1.86,+0.05), 1.03` | `+0.477 → -1.015` | `-1.016` | 0.0002 / 0.0000 m |
| 5 | `poled1_flourish_1_ped_00` | 12.9333 s | 12933 | `(-1.86, +0.05), 1.03` | `-1.015` | `-1.016` | 0.0001 / 0.0001 m |
| 6 | `poled1_to_polea_ped_00` | 18.1333 s | 18133 | `(-1.86,+0.05) → (-2.34,+1.82), 1.03` | `-1.015 → +0.671` | `-0.886` | 0.0001 / 0.0001 m |

逐边及 wrap 的双手最小配对距离与 mover 3D 距离**最差仅 0.0002 m（亚毫米级，30 fps 帧量化）**，是一条原生精确闭环；且 6 步与 `POLE_MOVES[18].clip_pole_grips` 的 6 条实机反解握杆偏移 1:1 对应（误差 <0.02 m），故**不改编组、不改握杆锚点**。每步 `hold_ms` 由 RSC8 `clip_obj(+0x78)` 原生时长（30 fps，与 `[start,end]` 播放窗口完全一致）四舍五入到毫秒，`hold_ms - dur_ms = 0` 全 6 步成立，闭环总时长 94.832 s；`escort.rs` 新增 `big_stage_hold_ms_match_authored_clip_durations` 单元测试防止回归。

### 15.3 原生五杆位图与高度层解释

Big Stage 原生是五杆位完全连通图（无独立 `.zas` 状态机，`runtime_clip_sets.zmt` 也不含 `0xDD9C7F84`，由游戏脚本调度）：

| 杆位 | `mover` XY | 握杆手 `R0.z` | 高度层 |
|---|---|---:|---|
| `polea` | `(-2.34, +1.82)` | `+0.671` | 高位站立握杆 |
| `poleb` | `(+0.23, -0.13)` | `+0.477` | 高位站立握杆 |
| `polec` | `(-1.81, -2.37)` | `+0.471` | 高位站立握杆 |
| `poled1` | `(-1.86, +0.05)` | `-1.015` | 低位俯身 / 地面杆 |
| `poled2` | `(-1.71, +0.13)` | `-0.958` | 低位俯身 / 地面杆 |

- 高↔高转场（`polea↔poleb↔polec`）仅 4.50～10.00 s；高↔低转场（到 `poled1`/`poled2`）为 15.13～21.90 s，手部从 +0.47…+0.67 连续过渡到约 -1.0 m。
- 全部 264 个 clip 的 `mover.z = 1.03` 恒定，故 `pole_grip_scene_local` 生成的 `pz = m.z - PED_STANDING_HALF_HEIGHT` 与 `compute_native_pole_origin` 的 `origin_z = floor_z - pz` 在 6 步中**完全一致**，不存在高度断崖或场景原点跳变。
- `poled1_flourish_1` 相对 `polea`/`poleb` 的手高下降 1.49～1.69 m、脚尖 `toe0` 下降 0.13～0.14 m，是**原生低位杆动作**的真实高度差，不是错误编组。在单杆模型下表现为同一根杆上的俯身低位段；若实机认为该段过低，属于需要单步 `clip_pole_grips` / `origin_z_offset` 实机再标定，而非端点闭环问题。

### 15.4 可选扩展与播放时长说明

1. **播放时长（已按原生时长修正）**：原先 3 个 flourish 为 `looping: true, hold_ms: 3600`，只演完原生 26.33 / 15.73 / 12.93 s 的约 14% / 23% / 28% 即被切走。现已把 6 步 `hold_ms` 全部按 RSC8 原生时长调高（26333 / 6567 / 15733 / 15133 / 12933 / 18133 ms），looping 步不再提前打断；非循环转场步仍由 `TASK_SCRIPTED_ANIMATION` 自然完成推进（60 s 安全上限），`hold_ms` 与其原生时长一致。其余杆舞连段仍保持 2..6 s 的短循环停留约定。
2. **纯高杆位闭环**：原生存在 `polea_flourish_1 → polea_flourish_2 → polea_to_poleb → poleb_flourish_1 → poleb_flourish_2 → poleb_to_polea`（6 步，所有 `R0.z ∈ [0.48, 0.67]`）及扩展到 `polec` 的 7 步闭环，均无 1.5 m 低位落差；也可纳入 `poled2` / `polec_flourish_2`。但这些 clip 尚无实机反解的 `clip_pole_grips` 条目，扩展前需先在实机标定握杆偏移，不能仅凭端点闭环推断。

## 16. 播放引擎切步卡顿诊断与首轮消除（2026-12-26）

动作编组与握杆已收敛到亚厘米级后，实机仍会在 clip 切换瞬间感到「顿一下」。逐帧核对 `escort.rs` 的调度链后，定位到两层与动作数据无关的结构性原因：

### 16.1 根因

1. **每步至少 1 帧空档（确定性）**：`pump_script_thread_locked` 先执行 streaming 段（7600 行附近），再执行推进段 `advance_sequence_step`（7661 行附近）；而 `advance_sequence_step` 构造的新 `AnimRequest` 恒为 `dict_requested=false, dict_loaded=false`。于是同一帧的 `pump_tid0_locked` 虽然执行了 `STOP_ANIM_TASK(dict, clip, -4.0)`，却因 `filter(|r| !r.dispatched && r.dict_loaded)` 为假而**跳过新 clip 派发**。直到下一帧 streaming 段把 `dict_loaded` 置真，新 clip 才开始播——中间至少 1 帧处于「旧 clip 已淡出、新 clip 未启动」的空档。
2. **跨字典同步流式加载**：字典只在当前步尚未派发时才 `REQUEST_ANIM_DICT`，播放期间不会预取后续步。VIP / Delights / JOH 连段跨 6 / 5 / 3 个字典，切到新家族时若字典未常驻，游戏在主线程加载大字典（如 `delights@big_stage` RSC8 20.6 MB）会产生明显 hitch，超过 2.5 s 还会直接跳步。字典加载后本引擎从不调用 `REMOVE_ANIM_DICT`，因此预热一次即可常驻。
3. **跨步 `STOP_ANIM_TASK` 的姿态凹坑（待实机 A/B）**：即使消除空档，`advance_sequence_step` 仍设置 `pending_stop_anim`，`pump_tid0_locked` 在派发新 clip 前用 `STOP_ANIM_TASK(..., -4.0)` 快速把旧 clip 淡出到 idle，随后新 clip 以 `blend_in_sec=0.30` 从 idle 淡入。端点已对齐的情况下，这个「先淡出再淡入」反而制造一次可见的姿态回弹。是否改为直接 clip→clip crossfade 需结合 `ANIM_FLAG_NOT_INTERRUPTABLE` 做实机 A/B，未在本次改动。

### 16.2 已落盘修复

- `EscortState` 新增 `dict_prefetch_ms`，`prefetch_upcoming_dicts_locked` 在当前 clip 播放期间以 200 ms 节流预取当前连段后续 3 步的 `dict_hash`（`REQUEST_ANIM_DICT` 幂等，需在 `has_current_script_handler_locked()` 下调用）。
- `advance_sequence_step` 构造新 `AnimRequest` 后，若目标字典已 `has_anim_dict_loaded_locked`，立即置 `dict_requested = true; dict_loaded = true`，使 `pump_tid0_locked` 在**同一帧**的 `tid == 0` 屏障里直接派发新 clip，消除 1 帧空档。

### 16.3 验证与后续

- `cargo test --manifest-path mods/intimacy/Cargo.toml --lib` → 400 passed / 0 failed / 2 ignored。
- `verify_dance_dicts.py --names ".../names.txt"` → 122 个 `(dict, clip)` 步、18 个派发字典、255 条捕获锚点 OK。
- 若实机在切步处仍感到轻微回弹，下一层是让 `advance_sequence_step` 不再写 `pending_stop_anim`（仅 `stop_dance_inner` 结束舞蹈时保留），改由 `TASK_SCRIPTED_ANIMATION` 以 `blend_in_sec≈0.15..0.30` 直接接管旧 clip；需实机确认 `ANIM_FLAG_NOT_INTERRUPTABLE` 下新任务能稳定替换旧任务，并保留一键回退开关。

## 17. 单杆拆分与 Delights 大舞台三杆连贯舞（2026-12-31）

- **根因**：`POLE_ROUTINES` 中的 `Delights Big Stage Pole Routine`（6 步跨杆闭环）在每步派发时都由 `compute_native_pole_origin` 把当前 clip 的作者杆心 `P_local = clip_init + grip` 映射到进入时选中的**同一根** `pole_pos`。`polea_to_poleb` 让角色沿动画走到 poleb 后，下一步 `poleb_flourish_1` 又把作者杆心拉回原杆，实机表现为「从一个杆走到另一个杆后瞬间瞬移回原来的杆」（`visf.log` 中 step 3 的 `origin` 重算可证）。
- **单杆拆分**：常规 `POLE_ROUTINES` 里将该 6 步段替换为 3 个单步原地循环段（`Delights Big Stage Pole A/B/D`，分别对应 `polea_flourish_1` / `poleb_flourish_1` / `poled1_flourish_1`），全部不含 `_to_` 跨杆转场；单杆按 Y 在这 3 段间轮换，全程贴住当前杆无瞬移。
- **大舞台三杆检测**：`DELIGHTS_BIG_STAGE_POLES` 记录 2026-12-31 实机物理探测的 Delights 大舞台三根黄铜杆 `(-6376.690,3560.371,8.490)` / `(-6372.631,3560.550,8.490)` / `(-6374.579,3558.523,8.490)`（`floor_z=7.09`），三角形与原生 `polea/poleb/poled1` 杆心布局同形，边长比约 1.53。`delights_big_stage_start_step` 在进入杆舞时匹配这三根（2D ≤0.90 m、Z ≤1.0 m），分别把 `DELIGHTS_BIG_STAGE_ROUTINE`（原 6 步 94.832 s 闭环）的起始步设为 `0/2/4`；其它杆（含 JOH 主舞台与 Delights 小舞台）走单杆轮换。
- **固定场景原点**：`DanceMode::Pole::big_stage` 在首个 clip 派发时计算并锁定 `(origin_pos, scene_yaw)`，后续 5 步全部复用同一原点与朝向，让动画原生 `mover` 位移在三杆间自然过渡，彻底消除逐步重算造成的瞬移；该模式下 Y 键切段与「Next Pole Move」提示均停用，只保留换装/停止。
- **已知尺度差**：原生三杆边长 2.686 / 1.805 / 1.833 m，实机三杆 4.063 / 2.812 / 2.806 m（约 1.53×）。固定原点优先保证起始杆亚厘米握持与全程零瞬移，其余两杆的转动半径小于真实杆距；若实机希望三杆全部贴手，需要后续做过渡步原点平滑或逐杆标定。

### 17.1 三杆贴手与尾部原点漂移、Y 切其他杆舞（2026-12-31）
- **三杆贴手**：`BIG_STAGE_MOVERS` / `BIG_STAGE_FLOURISH_CLIPS` 记录三段原地 flourish 的作者 `mover` 与 clip，`delights_big_stage_scene` 在共享 `scene_yaw` 下分别计算 `origin = W_pole - R(scene_yaw) * P_local`，把每段作者杆心精确映射到 polea / poleb / poled1 三根实机黄铜杆，手均贴杆（<0.001 m）。
- **弃用原生 `_to_` 转场**：原生 3 个 `_to_` clip 的作者根运动三角形（3.23 / 2.10 / 1.83 m）与实机三根黄铜杆三角形（4.06 / 2.81 / 2.81 m）不同形，无法同时贴住起止两杆；实机表现为「从一杆走到另一杆后瞬移到第三杆」。`DELIGHTS_BIG_STAGE_ROUTINE` 改为 3 个原地 flourish（A→B→D→A，55.0 s），在每段末尾 `BIG_STAGE_DRIFT_MS = 1400` ms 内由 `smooth_big_stage_origin_locked` 以 smoothstep 把活动 `CTaskScriptedAnimation` 的场景原点从当前杆漂移到下一杆，再派发下一段 flourish，全程无瞬移。
- **原点字段自校准**：`rva::find_active_scripted_anim_origin_fields_locked` 在 `[task + 0x400 .. 0xA00]`（原生 `initial_pos` 位于 `task + 0x520`，对应 `params.raw[0x58]`）内按已派发原点匹配字段地址，每段派发后重校准以适配新任务；定位失败则安全退化，不写内存。
- **入口顺序修复**：`request_start_nearby_pole_dance`（club Y/E 提示入口）原先硬编码 `st.seq_step = 0`，导致从 D 杆进入却被拉到 A 杆；现与 VISE 入口一致使用 `big_stage_start.unwrap_or(0)`，从进入杆对应的 flourish 起播。
- **Y 切其他杆舞**：大舞台专属组合期间恢复「Next Pole Move」提示与 Y 切段；按下 Y 时退出专属循环，按玩家当前 2D 位置取三杆中最近的一根作为新锚点（`delights_big_stage_nearest_pole`），重算 `stand/yaw/exit` 后从 `resume_move_idx + 1` 进入常规 `POLE_ROUTINES` 中的其他杆舞。

### 17.2 D 段低位杆垂直补偿与实测对齐诊断（2026-12-31）
- **问题**：`poled1_flourish_1_ped_00` 是原生低位地面杆动作，手线比 `polea`/`poleb` 低 1.49～1.69 m、`toe0` 低约 0.13～0.14 m。首轮 `BIG_STAGE_D_Z_LIFT = 0.14` m 只补了脚线，实机遥测显示双手仍在舞台地板（`floor_z=7.09`）以下约 0.12 m（`rhand_d.z=-1.520`），人物视觉上陷进地板。
- **修复**：`BIG_STAGE_D_Z_LIFT` 提高到 **0.36 m**，同步作用于 `POLE_MOVES[20]`（`Delights Big Stage Pole D (Grounded)`，与 `POLE_MOVES[18]` 共享 `DELIGHTS_BIG_STAGE_GRIPS`）和专属 D 段 `delights_big_stage_scene` 的 `origins[2]`，使手、脚、脚尖均高于舞台甲板（原生 Foot-IK 负责落地）；D→A 尾部漂移连同 Z 一起 smoothstep 回到 A 杆高度。
- **诊断**：`intimacy[pole-align]` 在专属模式按当前步实际物理杆心（`DELIGHTS_BIG_STAGE_POLES[step]`）测量 `pelvis/lhand/rhand/toe/foot`，Normal 等级每步输出 1 行 `big stage step=... clip=...`，供后续按实测微调三段握杆偏移。

### 17.3 大舞台镜头随人物位置跟随
- `pump_pole_orbit_camera` 原先以**进入时的杆**作为焦点锚点，人物在三杆间移动时镜头几乎不动。现大舞台模式按当前 `seq_step` 取 `DELIGHTS_BIG_STAGE_POLES[step]` 作为 `active_pole`（同时用于天花板/墙面探测），并把焦点混合权重从 0.40 提高到 0.75（以人物 `SKEL_Spine2` 为主），由既有 0.22 平滑系数连续跟随人物在三杆之间的位移。

## 18. 原生 `.zas` 反编译定论与三杆原生闭环（2026-12-31）

用 `vicerpf refs 0xDD9C7F84` 定位到权威动画场景 `anim.rpf/anim/animscenes/scripted@businesses.rpf/16830c8aa8e08d0b.zas`（XML 12.2 MB），并把 `big_stage.zcd`（20.6 MB）导出为 `.zcd.json` 与原始 RSC8 体逐帧复核，纠正了 §17 系列的几处误判：

- **唯一根变换**：`<_0x31E3AD46> = 0,-1,0, 0,1,0, 0,0,1, 0, -6374.585, 3558.525, 7.09, 0`，即 `origin = (-6374.585, 3558.525, 7.09)`（舞台甲板高度）、`yaw = -90°`（`wx = ox + local.y`, `wy = oy - local.x`）。所有 clip 共用这一个场景原点，没有逐杆原点变化，也不需要写 `CTaskScriptedAnimation` 内存字段。
- **三根实体黄铜杆的真实身份**：由 `.zas` `<_0x59CA5626>` 四层杆标记（`z = -0.022 / 0.4056 / 1.253 / 2.103`）与 mover 锚点反查得到：
  - `polea` mover `(-2.342, +1.818)` → 杆 `(-2.0254, +1.9552)` → 实机 `pole[1] (-6372.631, 3560.550)`；
  - `poleb` mover `(+0.232, -0.134)` → 杆 `(0.0002, -0.0010)` → 实机 `pole[2] (-6374.579, 3558.523)`；
  - `polec` mover `(-1.813, -2.368)` → 杆 `(-1.8473, -2.1100)` → 实机 `pole[0] (-6376.690, 3560.371)`。
  而 `poled1` / `poled2` 的 `mover = (-1.859, +0.049)` / `(-1.708, +0.126)` 是**低位地面舞点**（双手 `z≈-1.015` 即世界 `7.10 m`，贴近甲板），并非竖杆。§17 把 `poled1` 当成第三根杆、把人工 `BIG_STAGE_D_Z_LIFT` 抬到 0.36 m，是人物陷地且第三杆不连贯的根因。
- **原生三杆闭环（6 步，78.633 s）**：`polea_flourish_1` (26.333s) → `polea_to_poleb` (6.567s) → `poleb_flourish_1` (15.733s) → `poleb_to_polec` (4.500s) → `polec_flourish_2` (25.500s) → `polec_to_polea` (10.000s)。所有 6 步 `mover.z = 1.0256`，相邻 `_0x904F2ADF` / `_0xEA5FAD61` 端点误差 <0.3 mm；双手在各自 flourish 中距杆约 0.04–0.5 m，均为原生作者握杆位，无需人工偏移。
- **落地修复**：`DELIGHTS_BIG_STAGE_ROUTINE` 恢复为上述 6 步原生闭环、`BIG_STAGE_D_Z_LIFT = 0.0`、专属模式固定 `origin/yaw` 派发并启用 `ANIM_FLAG_EXTRACT_INITIAL_OFFSET`；入口按三杆映射到起始步 `[4, 0, 2]`（polec→polec_flourish_2、polea→polea_flourish_1、poleb→poleb_flourish_1）；`pole-align` 与镜头按 6 步 `DELIGHTS_BIG_STAGE_STEP_POLES` / 原生 mover 轨迹跟随；删除 `find_active_scripted_anim_origin_fields_locked` / `update_scripted_anim_origin_fields_locked` 等自校准代码。Y 退出专属组合后仍按最近三杆重锚进入其他杆舞。

### 18.1 F 循环切回与专属边界（2026-12-31）
- 专属 6 步闭环现在作为 `F`（`INPUT_CONTEXT_Y`）杆舞循环的最后一档（`DELIGHTS_BIG_STAGE_MOVE_IDX = POLE_ROUTINES.len()`，共 20 档）；进入任一三根大舞台杆时 `move_idx` 即为该档且 `big_stage.resume_move_idx` 记为同一档。
- 在大舞台按 F 切到普通单杆编组（从档 0 开始）后，再按 F 轮满一圈会落到专属档：`resolve_pole_f_cycle` 用 `delights_big_stage_start_step(pole_pos)` 校验当前舞确实锚在大舞台三杆上，才恢复 `big_stage` 并按人物当前位置重锚最近杆的 flourish 起始步，实现「下一轮切回」。
- **专属边界**：只有三根实机黄铜杆坐标（±0.90 m、Z ±1.0 m）匹配时才允许进入/切回专属闭环；公寓杆、Delights 小舞台或其他任何杆都会跳过该档，保持原有单杆编组循环。`request_next_dance_move` 与非循环 clip 自动前进同样跳过该档。

## 19. 全杆舞原生 `.zas` 高度核验与 D 段陷地根因（2026-12-31）

用 `vicerpf refs <dict_hash>` 定位并反编译了目录内**全部 12 个原生杆舞动画场景**（`tools/vicerpf/out_zas_all`），与 `catalog.rs` 的 102 个 clip（其中 83 个杆舞 clip 命中原生 `.zas`）逐一交叉核对：

| 原生 `.zas` | 字典 / 舞种 | 根 origin (x, y, z) | yaw | clip `mover.z` |
|---|---|---|---|---|
| `16830c8aa8e08d0b` | `delights@big_stage`（三杆闭环 6 步 + D 段） | `-6374.585, 3558.525, 7.090` | -90° | 全 7 个 `1.0256` |
| `96dbaeb976ed1289` | `delights@big_stage` 变体 | `-6373.717, 3561.769, 8.116` | +2.25° | `0.0..1.0` |
| `a6bec0c8275b1dfc` | `delights@small_stage@pole_dancer` | `-6365.288, 3573.411, 7.107` | -90° | `0.9819` |
| `10a93a2d7ddc689c` | `delights@small_stage@pole_dancer` | `-6364.252, 3571.813, 8.071` | -177.92° | `0.0 / 1.0` |
| `10c3cabaaea95cc1` | `delights@pole_dancer@counterclockwise` | `-6365.294, 3573.380, 7.089` | -90° | `0.961..1.425` |
| `6d135d04424f300c` | `delights@single_pole_dancer` | `-6365.294, 3573.410, 7.089` | -90° | `0.9819` |
| `club_joh_vip_pole_dancer` | JOH VIP `low_a/b/d, high_b/c, pose_x` | `-684.387, 1228.702, 5.925` | 0° | `0.890..0.915` |
| `8810513a86e84404` | `joh@pole_dancer@pose_a_and_b` | `-684.387, 1228.702, 5.925` | 0° | `0.8829` |
| `90378cbefcb96105` | `joh@pole_dancer@pose_c_and_d` | `-684.387, 1228.702, 5.925` | 0° | `0.9104` |
| `4bce2c3688066485` | JOH `pose_x` | `-684.387, 1228.702, 5.925` | 0° | `0.8999` |
| `455fc85ff223dd5f` | `joh@pole_dancer@pose_e_and_f` | `-684.571, 1220.100, 2.882` | 0° | `0.9751 / 0.9785` |
| `ig1_stripper_pole_interaction` | 公寓 `pole_dance_practice_lucia` | `-468.140, 1237.740, 8.850` | 0° | `-0.8088`（杆底局部 `z = -1.753`） |

**统一规律**：场景根 z 就是舞台甲板高度；`mover.z ≈ 0.88..1.03`（高阶换杆姿态到 `1.425`）是 ped 中心相对甲板的高度，脚底在 `mover.z - ~1.016 ≈ 0.01`，**不是杆底在场景中的 z**。

**D 段陷地根因**：`pole_grip_scene_local` 曾把 `m.z - PED_STANDING_HALF_HEIGHT = 1.0256 - 0.965 = 0.0606` 当作杆底局部 z 传给 `compute_native_pole_origin`，令 `origin_z = floor_z - 0.0606`，比原生 `.zas` 根 `7.09` 低约 6 cm。这使单杆编组 `Delights Big Stage Pole D`（`poled1_flourish_1_ped_00`）实机 `foot_above` 落到 `-0.0215..-0.0012`；而 6 步原生闭环的其余 7 个 clip 全为 `+0.070..+0.073`。

**修复**：`pole_grip_scene_local` 的 `P_local.z` 改为 `0.0`，于是 A/B/D 单杆编组的 `origin_z = floor_z`，与原生 `.zas` 根及 6 步闭环一致；`BIG_STAGE_D_Z_LIFT` 保持 `0.0`。公寓硬编码 `scene_pole_local = [-0.863, 2.846, -1.753]` 的 1mm 校准不受影响。其他 10 个场景的普通杆舞走 `origin_z = floor_z`（`m.z >= 0.45` 分支），与原生「根=甲板」规律一致，无需改动。

### 19.1 直接解析角色模型网格修正 D 单杆陷地（2026-12-31）
仅把 `toe0`/`foot` 骨骼与 `.zas` 根对齐仍不足以消除 D 段陷地；本轮改为**直接解析模型文件**定标：

- 模型源：`packs.rpf/packs/base/models/metaped_fragments.rpf/ambient_femalebody_head.zft`（fr1 598 骨绑定骨架）+ `cs_lucia_legacypedcs_fr1_000_fullbody_ws00_full.zdd`（874 顶点蒙皮网格）+ `scripted@businesses@strip_club@delights@big_stage.zcd`（RSC8 精确 clip→`.anim` 绑定，30 fps）。以 `target_fr1_bind.json` 的 `world_pos/world_rot` 求逆绑定矩阵，按 `JOINTS_0/WEIGHTS_0` 逐帧蒙皮；静态绑定姿态复算与原始网格最低点 `-1.01671` 完全一致。
- 结论（相对原生 `.zas` 根 `z=7.09`，即甲板）：
  - `polea_flourish_1` / `poleb_flourish_1` / `polec_flourish_2`：网格鞋底 `+0.071..+0.093 m`；
  - `poled1_flourish_1_ped_00`：网格鞋底在**全部 388 帧均低于甲板**，`-0.0907..-0.0137 m`（中位 `-0.0339 m`），握杆手 `+0.0099..+0.0193 m`。根因是低位俯身时脚掌旋转使鞋底比 `toe0 ≈ -1.016` 骨骼再低约 7 cm，仅看骨骼 Z 会低估穿透。
  - 字典内全部 47 条 `poled*` 低位 clip 均呈同一系统性偏差（鞋底 `-0.09..-0.11 m`、手 `+0.00..+0.019 m`）。
- **首轮修复（不足）**：仅对 `POLE_MOVES[20]`（`Delights Big Stage Pole D (Grounded)`）设 `BIG_STAGE_D_Z_LIFT = 0.10 m`；6 步原生闭环的 D 步（step 2）未应用，且 `+0.10 m` 只把单杆 D 段鞋底抬到 `+0.009..+0.086 m`（贴地边缘），实机仍偏低。

### 19.2 三舞台地板高度核验与 6 步闭环 D 段同步抬升（2027-01-01）
直接从模型/地图/原生 `.zas` 与实机遥测交叉核对三处舞台高度，确认**舞台地板确实是抬高的，此前错在只补 D 单杆而漏掉 6 步闭环**：

| 场地 | 主地板面 | 舞台甲板面 | 台上舞女 ped 中心 | 依据 |
|---|---|---|---|---|
| 红心杰克 1F 主舞台 | `2.619`（`nm19_clb_1_bespoke` 放置） | `3.087`（`levels.rpf@0xfbabd7000 #76` 杆底，与 `JACK_OF_HEARTS_STAGE_POLES` 一致；`455fc85f.zas` 根 `2.882`） | `4.052` | `venues.rs` 实机校准、`joh@pole_dancer@pose_e_and_f` 场景 |
| 红心杰克 2F VIP 舞台 | `5.62`（`DELIGHTS/JOH VIP` 楼层） | `5.62..5.925`（`8810513a/90378cbe/4bce2c36` 根 `5.925`） | `≈6.59` | `club_joh_vip_pole_dancer` 场景原点 |
| 快感大舞台（三杆） | `6.688`（`tw10_04_strpclb_01.zdr` 模型水平面 / `placements.csv` 门垫） | `7.090`（实机 `probe_stage_deck_floor_z` 与 `16830c8a.zas` 根一致；`96dbaeb9.zas` 根 `8.116 = 7.090 + mover.z 1.0256` 是 ped 中心变体） | `8.080`（`CAPTURED_DANCERS` 4 名舞女） | 模型 glTF 顶点、`visf.log` `floor_z=7.090`、实机 `floor_z=7.44` male ped 中心 |
| 快感小舞台 | `6.688` | `7.107`（`a6bec0c8.zas` 根；`10c3caba` `7.0886`；`10a93a2d` 变体 `8.071 = 7.107 + 0.9819`） | `8.080` | 原生 `.zas` 与 `CAPTURED_DANCERS` #3 |

- 舞台普遍比主地板抬高 `0.40..0.47 m`；`8.071/8.080/8.116` 全都是**站在甲板上的 ped 中心**，不是甲板高度。
- **实机为何 0.10 无效**：`visf.log` 2027-01-01T01:25:12 显示 `POLE_MOVES[20]` 的 `above_floor` 从 `0.968` 变为 `1.068`（+0.10），但 `pelvis_d.z=-1.482`、`toe_above=-0.00835`、`foot_above=-0.02150` 与抬升前**逐位相同**——开启 `ANIM_FLAG_EXTRACT_INITIAL_OFFSET` 时骨骼根被 clip 自身的 mover 高度锁定，`origin_pos.z` 只抬了 ped 缓存，不动骨骼。
- **首次 direct-root 尝试（失败，见 §19.3）**：`BIG_STAGE_D_Z_LIFT` 提到 `0.14 m`，并通过 `big_stage_d_needs_direct_root` 对 `poled1_flourish_1_ped_00` 关闭 `EXTRACT_INITIAL_OFFSET`，但未补偿帧 0 mover，导致实机反而更低（`foot_above -0.0215 → -0.9521`）。正确补偿见 §19.3。

### 19.3 direct-root 的帧 0 mover 补偿（2027-01-01，实机日志定论）
- 失败现场：`visf.log` 2027-01-01T01:56:21（仅关闭 extraction + `origin.z = 7.09 + 0.14 = 7.23`）：`ent_d` 从 `(-0.385, 0.273)` 漂到 `(1.526, -0.081)`，`above_floor` 从 `1.068` 掉到 `0.082`，`pelvis_d.z` 从 `-1.4823` 掉到 `-2.3264`，`foot_above` 从 `-0.0215` 掉到 `-0.9521`。
- 根因：关闭 `ANIM_FLAG_EXTRACT_INITIAL_OFFSET` 后，native 不再把 `poled1_flourish_1_ped_00` 的帧 0 mover `m = (-1.858856, 0.048776, 1.0256)` 提取进角色根，而是把 ped 直接钉在 `origin`。`P_local = m + grip` 已是场景空间中的杆心，所以角色根少了 `R(scene_yaw) * m`（XY 漂移约 1.9 m、Z 下沉 `m.z = 1.0256 m`）。
- 实机逐帧诊断还证伪了两个错误补偿方向：`origin = pole - R*(P_local + m)`（把 `m` 减两次）令 `ent_d` 漂到 `(1.876, -2.801)` 约 3.37 m；而 `origin = pole - R*P_local` 只把 XY 留在 `ent_vs_pole=(1.072, -1.090) = -R*m`、离杆 1.53 m。
- **最终解**：`compute_native_pole_origin` 的 `scene_pole_local` 分支在 `big_stage_d_needs_direct_root(mv.clip)` 时，XY 取 `origin = pole - R(scene_yaw) * (P_local - m) = pole - R * grip`（即 `ox = px - m.x, oy = py - m.y`），Z 加回 `m.z`、返回 `use_extract = false`。于是 `origin.z = 7.09 + 1.0256 = 8.1156`，与 extraction 模式的 ped 高度一致；实机 `ent_vs_pole=(0.241, 0.407)`、距杆 0.473 m，XY 归位。
- 作用范围严格限定 `poled1_flourish_1_ped_00`（`POLE_MOVES[20]` 与杰森侧 `lucia_stage` 共享）；6 步原生闭环（不含 D clip）、A/B 单杆与其他舞台的 `P_local.z = 0.0` 与 extraction 均不变。单测 `big_stage_grip_origins_match_native_scene_deck` 增加 direct-root 的 XY/Z mover 补偿断言。

### 19.4 pose-time 骨骼刚性抬升定稿（2027-01-01，实机确认）
- **为什么 `origin.z` 无效**：`visf.log` 07:38 与 07:44 显示 `origin.z` 从 `8.2552` 提到 `8.4552` 只把 ped 缓存从 `ent.z=8.197` 抬到 `8.397`（+0.20），而 `pelv_z=-0.0755`、`lhand_z=-0.1966`、`lfoot_z=0.081` 逐位不变；脚本骨骼根由 native 锁定在甲板，场景根 Z 到不了骨骼。直接抬 `origin.z` 还会让角色悬空，故 `BIG_STAGE_D_Z_LIFT` 最终归 `0.0`。
- **可用的骨骼入口**：插件已挂钩 `crSkeleton::PoseAndUpdateFused`（`animation/skeleton/mod.rs::hook_pose_update`）。原生完成 pose 与骨骼矩阵合成后，active bone object 位于 `pose_buf + n*0x30 + 0x30`，每个 0x30 字节 slot 为 `{ quat[4], trans[4], scale[4] }`，平移 Z 在 `obj + 0x18`（见 `rebuild_object_matrices_range`）。
- **最终实现**：仅当 `BIG_STAGE_D_LIFT_PED` 绑定的 ped 正在播 `poled1_flourish_1_ped_00` 时，在 pose hook 末尾给每个有效 slot 的 `trans.z` 加 `BIG_STAGE_D_BONE_LIFT = 0.20 m`。因为 native 已把父子层级合成为各骨骼的对象矩阵，对所有 slot 加同一 Z 偏移是**刚性整体上移**：旋转、缩放与骨骼相对位置逐位不变，姿态/蒙皮不失真；原生下一帧重算覆盖，不累积，实体坐标、碰撞和 `origin` 均不动。
- **安全守卫**：仅当原生 `SKEL_Pelvis` 世界 Z 落在 `6.0..9.0`（Delights 大舞台甲板附近）才执行；跳过四元数未归一化（`0.9..1.1` 之外）或非有限/异常平移的 slot；任何非 D clip 通过每帧 `escort::handle_in_dance_controls` 与 `lucia_stage::step_move` 自动清除绑定。
- **排错记录**：写 `+0x38`（非平移字段）曾污染四元数/缩放导致身体变形并已彻底回退；只改根对象 `root_obj_ptr + 0x18` 被校验拦下（根 Z 恒 `0.0`），均未进入最终代码。临时 `[pole-dbg]` / `[pole-dbg-hook]` 日志与 `debug_scripted_anim_origin_locked` 已清理。
- 实机确认 D 段不再陷入 `7.09` 甲板且身体形态正常；6 步原生闭环、A/B 单杆、其他舞台及杰森视角原路径不受影响。

## 20. 杰森视角「要求上班 / 换班」接入三杆原生闭环（2026-12-31）
- 此前 `ambient/npc/lucia_stage.rs` 与 `escort` 完全独立，只走 `POLE_MOVES` 单杆循环；`keep_on_stage` 的 1.9 m 单杆 leash 会打断大舞台原生跨杆 root motion。
- `escort/mod.rs` 导出权威三杆参数与查询：`DELIGHTS_BIG_STAGE_POLES`、`DELIGHTS_BIG_STAGE_POLE_MATCH_M`、`DELIGHTS_BIG_STAGE_NATIVE_ORIGIN`、`DELIGHTS_BIG_STAGE_NATIVE_YAW`、`DELIGHTS_BIG_STAGE_START_STEPS`、`DELIGHTS_BIG_STAGE_MOVE_IDX`、`delights_big_stage_start_step` / `nearest_pole` / `contains` / `step_clip` / `scene`、`big_stage_step_mover_world`。
- `Show.big_stage: Option<usize>`：`begin_stage_show`（杰森要求露西亚打卡上台）与 `begin_shift_swap_show`（换班目标在三杆区域）均按 `delights_big_stage_start_step` 设置入口 flourish 步；`step_big_stage_move` 用与 `escort` 完全一致的固定 `.zas` origin/yaw、flags 与 6 步无间隙衔接派发；`walk_target` / `walk_to_spot` 入场走到入口步的原生 mover 点；`keep_on_stage` 在闭环中用 `delights_big_stage_contains` 替代单杆 leash，重锚取当前步 mover 中点。
- 杰森侧 `Next Pole Move` 末档同样设为专属闭环：从闭环切出时按最近实机杆重锚为普通 move 0，普通轮转回到末档且当前杆命中三杆时进入闭环，其他舞台直接跳过。
- `escort::rescan_nearby_pole` 新增大舞台三杆兜底：换班目标落在 polea/poleb 但只捕捉到 polec 槽位时，仍解析到权威实机杆与正确起始步。
