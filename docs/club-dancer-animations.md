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

复核脚本：[`tools/intimacy/verify_dance_dicts.py`](../tools/intimacy/verify_dance_dicts.py)，传入 `--names <names.txt>` 可重复校验全部 77 个编组步与 20 个可派发字典；`--resolve 0x...` 可直接反查任意 `joaat32` 字典哈希。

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
python tools/intimacy/verify_dance_dicts.py --names "C:/Users/Quard/AppData/Local/vicerpf/names.txt" --missing
# 只看真正编入可播放序列的字典（忽略采集锚点）
python tools/intimacy/verify_dance_dicts.py --names <names.txt> --missing --strict
# 仅看核心俱乐部；加 --all-variants 列出 ambient 附属字典
python tools/intimacy/verify_dance_dicts.py --names <names.txt> --missing --group club_business club_events
```

### 10.3 本轮扩充适配结果（2026-12-26）

上表为**扩充前**差距快照。随后用 `anim.rpf` 的 16 对齐 zlib 名表块（含 `pack:/<clip>.clip` 条目）反查了这 255 个字典：命中 157 个字典、1,417 组经 `joaat32` 校验的 `(dict, clip)`（完整映射见 [`tools/intimacy/expanded-clip-names.tsv`](../tools/intimacy/expanded-clip-names.tsv)），据此完成三层适配：

1. **新增可播放序列（6 段 / 37 步）**，全部进入 `~INPUT_CONTEXT_Y~` 轮换与 `capture_dance_candidates()`：

| 序列 | 字典家族 | 步数 | 归属 |
|---|---|---:|---|
| `Dancers Hangout Stand Set` | `dancers_hangout@stand` (`0xE22F888E`) | 6 | `CLUB_DANCE_SEQUENCES` |
| `Sexy Waiting Dancer Set` | `stand@dance@sexy@waiting@dancer@female_a/b/c` | 3 | `CLUB_DANCE_SEQUENCES` |
| `Showoff Twerk Duo Loop` | `ped_twerk@showoff_twerk_duo` (`0xA3C4C1F3`) | 5 | `CLUB_DANCE_SEQUENCES` |
| `Stripper Pole Twerk Set` | `prop@stripperpole@front/onback` + `stand@dance@twerk` | 3 | `CLUB_DANCE_SEQUENCES` |
| `Delights Single Pole Dancer Flow` | `delights@single_pole_dancer` (`0x99DD5953`) + `transitions_and_positionloops` | 10 | `POLE_ROUTINES`，`pole_move = POLE_MOVES[7]` |
| `JOH VIP Pole High-B Circuit` | `joh@club_joh_vip_pole_dancer@high_b` (`0xF6D50359`) + `pose_x` | 10 | `POLE_ROUTINES`，`pole_move = POLE_MOVES[8]`（高位 +1.30m） |

2. **新增 `EXPANDED_CLUB_DANCE_DICT_ANCHORS`（255 条）**：全部缺失字典以 `clip_hash = 0` 的字典级锚点接入 `capture_dance_candidates()`，使实机采集能通过 `findclip_candidates()` 自动发现其余字典的真实 clip 名，形成「反查 → 编组 → 采集」闭环。
3. **本地化与校验**：`locales/zh-CN.json` 补入 6 条中文标签；`tools/intimacy/verify_dance_dicts.py` 支持 `--strict` 与 255 条锚点的逐项校验；`cargo test --manifest-path mods/intimacy/Cargo.toml --lib` 399 passed / 0 failed。

**当前状态**：`--missing` 字典级覆盖为 0（255 条已全部有锚点）；`--missing --strict` 显示仍有 248 条未进入可播放序列（俱乐部业务 54、俱乐部事件 14、剧情 44、场景 136）。这些条目要么只有字典名确证但 clip 名表未命中（如 `clockwise`、`single_pole_dancer_player_interaction` 的 `pack:/` 块未解出），要么属招揽/交互/剧情绑定字典，需按 §9.3 的功能分类另行适配。所有新编组步的 `dict_hash` / `clip_hash` 已通过 `joaat32` 校验，但握杆点与演出位置仍需实机复核。
