# RPF9 坐标校准记录

> 工具：`vicerpf 0.15.0`（`D:\BaiduNetdiskDownload\GTA6.Xbox.v1.0.2.1-CYBERLEEK\vicerpf-v0.15.0-windows-x64\vicerpf.exe`，MIT，对应 GTA VI Xbox Series 1.0.2.1）
> 名称索引：`%LOCALAPPDATA%\vicerpf\names.txt`（878,998 条，levels.rpf 命名率 85.9%）
> 地图索引：`%LOCALAPPDATA%\vicerpf\map.bin`（157,050 个地图文件、2,628,003 个实体）
> 导出表：`D:\BaiduNetdiskDownload\GTA6.Xbox.v1.0.2.1-CYBERLEEK\vicerpf-calibration\placements.csv`

## 1. 复现命令

```powershell
$V = "D:\BaiduNetdiskDownload\GTA6.Xbox.v1.0.2.1-CYBERLEEK\vicerpf-v0.15.0-windows-x64\vicerpf.exe"
$G = "D:\BaiduNetdiskDownload\GTA6.Xbox.v1.0.2.1-CYBERLEEK\GTA6.Xbox.v1.0.2.1-CYBERLEEK"

& $V names build $G          # 一次性：从 exe + 包内数据重建名称表
& $V index $G                # 一次性：加速 find
& $V map build $G            # 一次性：解析全部 157,050 个 zmap，生成 map.bin
& $V map export $G --out "D:\BaiduNetdiskDownload\GTA6.Xbox.v1.0.2.1-CYBERLEEK\vicerpf-calibration\placements.csv"
& $V convert "$G/levels.rpf/.../xxx.zmap" -o "vicerpf-calibration/xml"
```

`placements.csv` 列：`x,y,z,model,model_hash,layer,map_file`，其中 `z` 为模型/实体原点高度。要拿旋转四元数与实例矩阵（`_0x7EE6CC43`），用 `convert` 导出对应 `.zmap.xml`。

## 2. 关键语义（本轮根因）

`CScenarioPoint` / 实机抓取的 **seated position z** 是**坐姿 ped 中心**（约 `地板 + 0.93 m`），**不是坐垫表面**（`地板 + 0.42 m`）。

`strip_club.rs` 中 `ClubVipBoothSpec` 的语义：

- `seat_pos.z` 与 `surface_z`：坐垫表面高度（`≈ floor_z + 0.42`）
- `floor_z`：真实地板表面（`≈ 站立 ped 中心 - 0.965`）
- `build_verified_club_booth_anchor()` 据此算 `anchor_z = floor_z + 0.965 + clamp(seat_h - 0.46, -0.12, 0.18)`

若把「坐垫」填进 `floor_z`、把「坐姿 ped 中心」填进 `surface_z`，`anchor_z` 会整体抬高约 `0.50 m`，表现为**特殊服务场景中人物浮在沙发上方**。

## 3. 已校准常量（`mods/intimacy/src/interaction/strip_club.rs`）

### 3.1 NINE1NINE 2F VIP Booth

RPF9 证据（`dn_metadata.rpf/5606d537c2b9bbe6.zmap` + `dn_03b_hd_3_60_60.zmap`）：

| 实体 | 世界坐标 | 说明 |
|---|---|---|
| `prop_am_sofa_21a_2s_batchlod` | `(-671.5278, 499.46335, 6.63248)` | 二楼沙发，实例矩阵平移 `(-671.6692, 501.08112, 6.63248)` |
| `mint_door_39a_1m1_xx_b_batchlod` | `(-674.6029, 504.85596, 6.632487)` | 二楼门，同一楼板 |
| `prop_am_chair_club_01a_batchlod` | `(-680.044, 490.492, 6.632)` | 二楼椅，同一楼板 |
| `prop_am_walllight_18a` ×3 | `(-670.388, 499.674, 6.855)` / `(-670.735, 503.651, 6.855)` / `(-671.096, 507.770, 6.855)` | 东墙壁灯沿 y 排布，确认包厢在 y≈499–508 |
| `prop_am_door_nine1nine_01a_l` | `(-671.036, 469.578, 2.630)` | 一楼门，对应主楼层 ped z≈3.60 |

结论：二楼真实地板 `z = 6.63248`，坐垫 `≈ 7.05`，实机坐姿中心 `z = 7.56`。

| 字段 | 校准前 | 校准后 |
|---|---|---|
| `seat_pos` | `(-671.88, 506.68, 7.56)` | `(-671.88, 506.68, 7.05)` |
| `floor_z` | `7.06` | `6.632` |
| `surface_z` | `7.56` | `7.05` |
| `heading_rad` | `0.0` | `0.0`（未改动） |

结果 `anchor_z`：`8.07 → 7.555`（下降 `0.515 m`）。

### 3.2 Delights Cabaret Private VIP Room

RPF9 证据（`tw10_metadata.rpf/868bea10f7b55504.zmap`）：

- 室内全部家具原点位于 `z = 6.68853`（真实楼板）
- `prop_am_sofa_18a_2s_batchlod` 原点 `(-6381.6113, 3558.2107, 6.68853)`，其右座实例矩阵平移 `(-6380.5664, 3557.4238, 6.68853)`，与实机坐姿 XY `(-6380.75, 3557.48)` 吻合
- 坐垫 `≈ 6.68853 + 0.42 = 7.11`，实机坐姿中心 `z = 7.62`

| 字段 | 校准前 | 校准后 |
|---|---|---|
| `seat_pos` | `(-6380.75, 3557.48, 7.62)` | `(-6380.75, 3557.48, 7.11)` |
| `floor_z` | `7.12` | `6.689` |
| `surface_z` | `7.62` | `7.11` |
| `heading_rad` | `0.0` | `0.0`（未改动） |

结果 `anchor_z`：`8.125 → 7.615`（下降 `0.51 m`）。

## 4. 保留未改动的坐标

- `JACK_OF_HEARTS_VIP_BOOTHS` / `JACK_OF_HEARTS_STAGE_ZONES` / `JACK_OF_HEARTS_STAGE_POLES`：已有 `levels.rpf` 实测与实机交叉验证，不改动。
- `NINE_ONE_NINE_STAGE_ZONES` / `NINE1NINE_STAGE_DANCE_POS` / `DELIGHTS_CAGE_STAGE_POS`：来自实机舞者坐标与 scenario-blocking AABB 交叉验证；919 一楼门 `z=2.630` → 站立中心 `3.595` 与日志 `3.63` 一致，舞台 ped `5.74` 属 elevated platform，不改动。
- `heading_rad`：Delights `0.0` 已由实例矩阵与实机坐姿交叉确认；919 原 `0.0` 经实机确认朝向异常，已按 `_0x7EE6CC43` 实例矩阵法线校准为 `-3.054 rad`（见 §6.2）。

## 5. 实机验收

重启游戏后进入 919 包厢并触发「特殊服务」Couch 场景，`visf.log` 应出现：

```
intimacy[club]: patron ... accepted 'Lap Dance ($300)' -> EnteringVipBooth booth='VIP Booth' kind=Couch anchor=(-671.88,506.68,7.555) floor_z=6.63 surf_z=7.05
intimacy[escort]: launching Couch scene (... anchor=(-671.88,506.68,7.555), ..., floor_z=6.63, surf_z=7.05, ...)
```

人物应贴合沙发而非悬空，且朝向沙发正面（919 `heading=-3.054`，朝南偏东 5°，不再背对沙发）；Delights 私人包厢同理 `floor_z=6.69 surf_z=7.11 heading=0.0`。

## 6. 项目其余设计坐标 / 常量审计（2026-12-26）

对 `mods/intimacy/src` 全部世界坐标常量与 `placements.csv`（2,628,003 实体 / 157,050 地图文件）逐区比对，结论如下。

### 6.1 已由 RPF9 或实机证实，无需改动

| 项目 | 代码值 | RPF9 / 实机证据 | 结论 |
|---|---|---|---|
| `JACK_OF_HEARTS_VIP_BOOTHS` 楼板 | `floor_z=5.62` | `nm2_metadata.rpf/6de90ffb2d03c9e2.zmap` 中 35 个二楼家具原点 `z=5.619~5.628`（含 `mint_door_36a`，与沙发/椅同层） | 语义正确（地板而非坐垫）；`seat_pos.z=6.12/6.08` 为地板 +0.50/+0.46，与 919/Delights 的 +0.42 同级 |
| JOH VIP 朝向 | `heading_rad=2.79 / 2.74` | 源自 `nm_19_jack_of_hearts_vip_purchase_antigrief` 的 `CScenarioPoint` + 购买区多边形，已有单测 `jack_of_hearts_verified_vip_booths_align_lap_dance_visf_and_privacy_zone` 锁定 | 已标定，不动 |
| Delights VIP 朝向 | `heading_rad=0.0` | `868bea10f7b55504.zmap.xml` 中 `prop_am_sofa_18a_2s_batchlod` 右座矩阵 `(-0.999876,-0.015778; 0.015778,-0.999876)`，按与 Delights 实机一致的「局部 -Y 为前向」得 `forward=(+0.0158,+0.9999)` → `heading=+0.0158 rad`（0.9°） | 与 0.0 仅差 0.9°，可视为已确认 |
| Delights 楼板 / 坐垫 | `6.689 / 7.11` | `868bea10f7b55504.zmap` 室内家具原点 `6.68853`，沙发 AABB `mIn.z=6.846 / maX.z=7.461` | 与 §3.2 一致 |
| 919 楼板 / 坐垫 | `6.632 / 7.05` | `5606d537c2b9bbe6.zmap` 沙发、门、椅、壁灯同源 `6.63248` | 与 §3.1 一致 |
| 919 / Delights 舞台、JOH 舞台钢管与区域 | `NINE1NINE_STAGE_DANCE_POS`、`DELIGHTS_CAGE_STAGE_POS`、`JACK_OF_HEARTS_STAGE_POLES` 等 | 属于 MLO 内嵌抬高平台 / 脚本动态生成物，`placements.csv` 不含对应实体；均来自实机舞者坐标、scenario-blocking AABB 与 `story000_script.rpf` 交叉验证 | 无反向证据，不动 |
| `PLAYER_SAFEHOUSE_ZONES`（16 处） | 含 Crosstown `(-475.00,1232.06,11.10)` 等 | Crosstown 点与 `nm16_apt_1_gfa_bespoke` 室内入口原点 `(-475.00,1232.06,11.10)` 完全一致；其余为实机抓取 | 区域判定用 2D 半径 + `±16 m` Z 容差，抗楼层偏差，无需精修 |
| `MANDY_HOUSE_PICKUP_POS` / `MANDY_BLOCK_CENTER` / `is_in_mandy_block` | `(-2207.06,-5453.07,3.82)`、`(-2217,-5457,4)`、Z `1.5..8.0` | `ky_34_trailer_05_details` 附近地面 `2.54~2.65`，站立 ped 中心 `≈3.5~3.6` | 落在允许区间内 |
| `JASON_CRIB_*` / `SHORE_CLUB_CENTER` | `(-2350.6,-5530.5,7.9)` 等 | Jason 屋内楼板 `5.98~5.99`，地面 `2.0~2.8`；夜店周边 `2.17~5.70` | 均为粗粒度区域/出生点锚点，无冲突 |

### 6.2 919 VIP Booth 朝向：已实测确认并校准（XY 保留实机值）

RPF9 中 919 二楼 VIP 区唯一的长沙发是 `prop_am_sofa_21a_2s_batchlod`（`dn_metadata.rpf/5606d537c2b9bbe6.zmap`）：

- 原点 `(-671.5278, 499.46335, 6.63248)`，包围盒 `mIn=(-672.7891, 493.98294, 6.63248)`、`maX=(-670.2668, 504.94196, 7.482777)`；
- 4 个座垫实例矩阵平移 `(-671.0962, 494.53644)`、`(-671.3819, 497.8113)`、`(-671.6692, 501.08112)`、`(-671.95984, 504.39017)`（均 `z=6.63248`），旋转矩阵 `(0.996189, 0.087222; -0.087222, 0.996189)`，即绕 Z 旋转 `+5.004°`；
- 按「局部 -Y 为前向」（与 Delights 实机一致）得 `forward=(+0.0872, -0.9962)`，对应 `heading_rad = atan2(-0.0872, -0.9962) ≈ -3.054 rad`（≈ `-175°`，朝南偏东 5°）。

原代码 `NINE_ONE_NINE_VIP_BOOTHS[0]` 为 `seat_pos=(-671.88, 506.68, 7.05)`、`heading_rad=0.0`（朝北 +Y），与沙发前向差约 `175°`。**用户实测确认朝向确实异常**，因此已把 `heading_rad` 校准为 `-3.054`，并由单测 `nine_one_nine_vip_booth_heading_matches_rpf9_sofa_normal` 锁定其 `outward`、`anchor_yaw` 与 `anchor_z=7.555`。

`seat_pos` XY 仍保持实机抓取的 `(-671.88, 506.68)`：它比沙发包围盒北端 `504.94` 偏北 `1.74 m`，可能是 MLO 内嵌落座点或场景点延长线，静态 `.zmap` 不足以推翻实机抓取。若下次实测人物未贴合沙发，再考虑将其改到最北座垫 `(-671.96, 503.8, 7.05)`。

### 6.3 非坐标类待校准信息

- **YCD clip 明文名**：`0xE97B711D` / `0xF7BF8DA5`（`dancers_solicit_patron` 的两条 clip）仍未反查到明文；`names.txt` 是资源名字表，不含 YCD clip 名，需从 `anim.rpf` 的 zlib 名表块专项反查。
- **未编组舞蹈字典**：以 `names.txt` 全量校验，俱乐部/场景/剧情共 284 条主字典中已用 29、未编组 255 条，详见 [`club-dancer-animations.md`](./club-dancer-animations.md) §10；校验脚本 `tools/intimacy/verify_dance_dicts.py` 可重复复核全部 77 个 `(dict, clip)` 编组步与 20 个可派发字典。
- **RVA / Hook 偏移**：`runtime/rva.rs` 地址绑定 `GTA6.Xbox.v1.0.2.1-CYBERLEEK/game_scarlett_master.exe`，与 RPF9 地图数据无关，游戏版本更新时需重新扫描校验字节。

### 6.4 校准数据边界

`placements.csv` 由 `vicerpf map build` 解析 157,050 个 `.zmap` 得到，覆盖世界静态实体（含 `_batchlod` / imposter），但**不含** MLO 内嵌几何、剧情脚本运行时生成的道具与 `CScenarioPoint` 朝向。因此：抬高舞台、动态沙发、场景点仍需结合 `.zmap.xml` 的 `_0x7EE6CC43` 实例矩阵、`vicerpf script` 反编译与实机日志三方交叉确认。
