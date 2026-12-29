# VISF 使用的游戏原版资源清单

更新日期：2026-12-22

代码基线：VISF `59a2501`，VISE `v0.9.7`；目标游戏 `game_scarlett_master.exe` 1.0.2.1。

## 1. 范围和标记

本文按当前代码中**能定位到名称或标识**的游戏资源整理，供查找和添加同类资源时参考；不是游戏全部文件的清单，也不保证每条资源都已在本次审计中实机验证。完整的角色、家具和动画配置以各节链接的源码表为准。

本文将 VISE 和 Kerosene 作为名称参考来源。VISE 的[角色目录](../../VISE/plugins/vise-menu/src/ped_catalog_data.hpp)注明其数据源自 [Kerosene `data/peds.txt`](https://github.com/ACDevkit/Kerosene/blob/main/data/peds.txt)，并预计算模型 hash；下文标为“VISE / Kerosene”的名称是通过 VISE 目录核对的，并非本次另行核对 Kerosene 原始文件。模型内部名、游戏界面显示名和人物简介是不同信息，不能互相代替。

| 标记 | 含义 |
|---|---|
| 运行时引用 | VISF 请求游戏资源、使用现有 key，或复用游戏 UI/场景；不等于 VISF 直接打开归档文件 |
| 离线来源 | 源码注明用于提取、比对或测量的归档/条目；运行时一般使用已记录的 hash、坐标或内存对象 |
| 源码注记 | 名称、位置或验证结论来自源码注释；本清单未重新解析游戏文件，不应直接视作本次实测结果 |
| VISE / Kerosene | VISE 角色目录给出的内部名称；精确匹配模型 key 与仅按名字寻找候选分别注明 |
| 待定位 | 缺少归档内完整路径、物理偏移或校验信息，后续需补充 |

### 地址与标识不能混用

- **RVA**：相对游戏映像基址的地址；实际进程地址 = 加载基址 + RVA。仅适用于上述游戏构建。源码中的 `0x14...` 是以 `0x140000000` 为基址展示的反汇编地址，不保证等于进程当前绝对地址。
- **归档定位**：例如源码注记 `packs.rpf@0x3a60010`。它是原有调查的定位信息，未在本次重新验证其是否为物理文件偏移；不能加到 EXE 基址上。
- **hash/key**：模型、纹理、文本、动画、事件等资源标识，不是内存地址或文件偏移。`u32` / `u64` 和 hash 算法按各资源原有定义记录，不能假定相同名称的不同类型 hash 可以互换。
- **对象字段偏移**：例如 `[CBaseModelInfo + 0x60]`，只相对于该对象，不是 EXE RVA。

本清单不要求修改、复制覆盖或生成原版游戏数据文件；新增资源优先记录只读来源和运行时 key。独立的 VISF 动画包、图标、Pester 照片及 Strangers 用户照片不是原版游戏文件。相关约束见[兼容性审计](vise-native-compatibility-audit.md)。

三个俱乐部的 VISF 舞者名单及 Kerosene 可追溯服装部件，另见[舞者服装资源整理](club-dancer-wardrobe.md)。

## 2. 原版归档和文件总览

| 分类 | 文件 / 源码中的定位 | 当前用途 | 引用方式与状态 |
|---|---|---|---|
| 可执行映像 | `game_scarlett_master.exe` | 游戏函数、全局对象、UI 和场景 Hook | 运行时按映像基址 + RVA；版本与入口字节需校验。见[地址表](../mods/intimacy/src/runtime/rva.rs) |
| UI 纹理 | `data/ttdb/ui/ttdb_ui.ttpf` | 原版联系人头像、舞者卡片 | 运行时使用游戏已有 tiled texture key；VISF 不再 patch 文件。详见第 3 节 |
| UI 定义 | `data.rpf/7586dd004de05e68.rpf` | News、Dating、WhatUp、手机页面及属性 | 离线来源；具体 `.zmt` 见第 4 节 |
| UI 模板 | `11f05000_bin.dat` | Mandy 任务原生 `modal_dialogue_template` | 运行时复用游戏 Modal；完整归档路径待定位。[native_ui.rs](../mods/intimacy/src/ui/native_ui.rs#L1) |
| 本地化 | `american.rpf` | 原版 Mandy 名称等文本 hash | 离线来源 / 运行时文本查找；完整父路径待定位。[phone/mod.rs](../mods/intimacy/src/ui/phone/mod.rs#L43) |
| 地图配置 | `data.rpf/2e55b32423e42a7f.zmt` | 安全屋区域、`map_interiors_attr` | 离线来源；运行时使用代码中的区域与坐标。[companion.rs](../mods/intimacy/src/interaction/companion.rs#L122) |
| 地点配置 | `common.rpf/7a4b597030b89851.xml` | 夜店、健身房和海滩接人位置 | 源码注记；运行时使用常量坐标。[phone/fappages.rs](../mods/intimacy/src/ui/phone/fappages.rs#L42)、[phone/pester.rs](../mods/intimacy/src/ui/phone/pester.rs#L39) |
| 场景 / 家具 | `levels.rpf` | 室内 archetype、家具、钢管和舞台区域 | 离线来源；运行时扫描实体与已记录 key。详见第 7 节 |
| 角色 / 衣物 | `packs.rpf` | 角色模型、外观、衣物、骨骼及肤色匹配表 | 离线来源 + 运行时通过模型/item key 请求；源码中的归档定位见第 6 节 |
| 人物模型 | `core_restofworld.rpf` | 身体 drawable 和局部骨骼测量 | 离线来源；源码注记 `@0xb01010`、`@0xb23010`。[skeleton.rs](../mods/intimacy/src/animation/skeleton.rs#L288) |
| 动画 | `anim.rpf` | 搭讪手势、表情、钢管舞、双人舞等 | 游戏按动画字典和 clip 加载；各字典所在的具体归档内文件位置待定位。第 5 节列出代码使用的名称 |
| 剧情场景 | `story000.rpf`、`story000_script.rpf` | Mandy 任务、场景脚本和 Lucia 公寓舞蹈定位 | 离线来源 / 运行时识别剧情状态；具体条目见第 8 节 |
| 音频 | `audio.rpf/sfx/core.speech.vofx.rpf/` | Jason / Lucia 的原版语音 bank | 运行时请求 bank 和 speech context；`.awc` 文件名及 hash 见第 8 节 |
| 剧情音频 | `story000.speech.scripted.ac.rpf`、`com_kbos_nbr_ig7_crash1.awc` | Mandy 剧情语音线索与时序 | 源码注记 / 离线来源；完整父路径及文件位置待定位。[mission/mandy_sink.rs](../mods/intimacy/src/runtime/mission/mandy_sink.rs#L1) |
| 地图图标 | `6d1cc0f2d54799bb.ztd` | 原版 blip style、partner sprite | 离线来源；其父归档路径待定位。[companion.rs](../mods/intimacy/src/interaction/companion.rs#L248) |
| 粒子 | `data.rpf@0xb07000`、`fxlists.rpf` 第 30 行 | `anm_paper` 纸币特效 | 源码注记为离线定位；运行时按 PTFX hash 请求。[strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L349) |

## 3. 原版 UI 图片

以下是游戏已有的 `ttdb_ui.ttpf` tiled texture key，均为 `u64`，不是文件偏移。[Fappages 原版图片](../mods/intimacy/src/ui/phone/fappages.rs#L103)、[Pester 原版图片](../mods/intimacy/src/ui/phone/pester.rs#L60)、[联系人图片](../mods/intimacy/src/ui/phone/mod.rs#L232)。

关于生成方式，Fappages 源码注记 `MurmurHash3_x64 ns=2`，Pester 和联系人头像注记 `mm3_64 seed=0`；两种描述的关系尚待验证，新增 key 时应以实际调用和对应资源类型核对。

### 3.1 联系人头像

| 原版资源名 | Key | 使用场景 |
|---|---|---|
| `CONTACT_JASON` | `0x5D6BEE33AE681F21` | Pester 配对及聊天头像 |
| `CONTACT_LUCIA` | `0x36EE9397EF89C669` | Fappages / Pester / 聊天头像；源码注记 chunk 2559 |
| `CONTACT_VICKI` | `0x9FA96A3465343C0D` | Fappages |
| `CONTACT_NICOLE` | `0xB6F57F0160FD16FC` | Fappages |
| `CONTACT_RAUL` | `0x3FC3CFB1629F4537` | 故事联系人 |
| `CONTACT_BOOBIE` | `0xE02F129FC333E4E6` | 故事联系人 |
| `CONTACT_DREQUAN` | `0x4D3BB9A7594ADA64` | 故事联系人 |
| `CONTACT_BRIAN` | `0x52C5868145F289AF` | 故事联系人 |
| `CONTACT_DEFAULT` | `0x54632661C87478B8` | 默认联系人头像 |

VISE 的[联系人分析](../../VISE/docs/re-deep/phone-contacts-1.0.2.1.md)也将 `0x54632661C87478B8` 记为原版联系人行的默认头像 key。

Lucia 的 Fappages / Pester 名单还复用下列原版联系人头像。“名称线索”是从 `contact_` 后缀整理出的候选名，大小写按常见写法展示；仅凭资源名不能确认游戏内显示拼写、全名或对应模型。VISF 显示名是使用该头像的角色名，并不一定是头像原人物。

| 原版资源名 | Key | 头像名称线索 | VISF 显示名示例 |
|---|---|---|---|
| `contact_andres` | `0x8718D2E7FC0D5072` | Andres | Mario |
| `contact_kevin` | `0x14CEC0E243D2E6FF` | Kevin | Lance |
| `contact_diego` | `0xD3E41DD551E7BFAD` | Diego | Lucky |
| `contact_kai` | `0x7E4237A6EA01B407` | Kai | Andre / Kenji |
| `contact_kyle` | `0xDF3CA0BC2BB47F9F` | Kyle | John |
| `contact_giorgio` | `0x5C26749D6E6E4E7F` | Giorgio | Giorgio |
| `contact_karim` | `0x23B6670BCC4484D0` | Karim | Omar / Tariq |
| `contact_jalen` | `0x835475D246C0D639` | Jalen | Juicy / Marcus |
| `contact_tyrone` | `0x9C0525B916693BEA` | Tyrone | TipDollaz / Darius |
| `contact_vinny` | `0xAAE0F49672252FDD` | Vinny | Rocco |
| `contact_cesar` | `0xC19C356A95CFB8EC` | Cesar | Mateo |
| `contact_kordell` | `0x8A7EBB31A66F5013` | Kordell | Devon |
| `contact_danny` | `0x0D993CE68188A297` | Danny | Luke |
| `contact_yago` | `0xD182B8F6821FBE9B` | Yago | Rafa |
| `contact_zach` | `0x4A8E76C17338CF83` | Zach | Cole |
| `contact_santino` | `0x6A5947F1F51D2737` | Santino | Santi |
| `contact_mattia` | `0xA626B4445A9476A5` | Mattia | Nico |
| `contact_levi` | `0xD5D146310BE1155C` | Levi | Dylan |

例如 Mario 的头像是 `contact_andres`，但生成的模型是 `cs_mario_the_dancer`；Pester 的 Mateo 使用 `contact_cesar`，但模型是通用路人 `a_m_x_aa_local_swim_mixed_high_00`。因此仅把显示名改成头像名称会造成名字与生成模型身份不一致；需要另外核对原人物模型后才能安全地一并对齐。见 [phone/fappages.rs](../mods/intimacy/src/ui/phone/fappages.rs#L425) 和 [phone/pester.rs](../mods/intimacy/src/ui/phone/pester.rs#L1210)。

#### VISE / Kerosene 同名模型线索

下列名称来自 [VISE 角色目录](../../VISE/plugins/vise-menu/src/ped_catalog_data.hpp)，仅按头像名称后缀与模型名匹配，**不是头像 key 与模型 key 的直接关联**；不能据此认定头像人物、游戏内显示全名或 VISF 所生成角色的身份。模型 key 可在该目录按名称查阅。

| 头像名称线索 | VISE / Kerosene 同名模型候选 |
|---|---|
| Andres | `cs_andres_deleon` |
| Kevin | `cs_kevin_kueh` |
| Diego | `cs_diego_lamora` |
| Kai | `cs_kai` |
| Kyle | `cs_kyle`、`cs_kyle_monster` |
| Giorgio | `cs_giorgio_gallo` |
| Karim | `cs_karim` |
| Jalen | `cs_jalen_wang` |
| Tyrone | `cs_tyrone_havenall`、`cs_tyrone_russo` |
| Vinny | `cs_vinny_capsik` |
| Cesar | `cs_cesar_navarro` |
| Kordell | `cs_kordell_grant` |
| Danny | `cs_danny` |
| Yago | `cs_yago_jimenez` |
| Zach | `cs_zach` |
| Santino | `cs_santino` |
| Mattia | `cs_mattia` |
| Levi | `cs_levi` |

### 3.2 Fappages 舞者卡片

| 原版纹理名 `GRID_SML_P_CARD_...` | Key | VISF 显示名 |
|---|---|---|
| `DANCE_J_C11_V01` | `0xB7098AE73F56FB6C` | Pricilla |
| `DANCE_J_C08_V01` | `0x9CFFD019BA19BEF0` | MonaLisa |
| `DANCE_D_C01_V01` | `0x4A07524D4663AD30` | Vicki |
| `DANCE_J_C09_V01` | `0xC0717576C9A76A75` | Lexy |
| `DANCE_J_C07_V01` | `0xE697537522C8CF9C` | Zaria |
| `DANCE_J_C10_V01` | `0xF25DF05BBA8100D7` | Vanessa |
| `DANCE_J_C12_V01` | `0x03C66C116EC78520` | Jada |
| `DANCE_J_C05_V01` | `0x33D704974970EB74` | Malena |
| `DANCE_D_C02_V01` | `0x4463C1C0394EF267` | Nicole |
| `DANCE_N_C10_V01` | `0xFA7F8EFC38EA66C0` | Serena |

**不要误记为原版图片：**三个 App icon 和 Pester 50 张人物照片来自 VISF assets，通过 VISE `picture_rgba` 注册；Strangers 照片来自用户独立目录。`PHOTO_*` 旧常量仍用于部分身份标识，源码中有关“patch slots”的旧注释不表示当前会修改 TTPF。Pester 自带图和 Strangers 图使用 `visf.phone.profile.0/.1` 两个 VISE 名称交替加载，原版头像则直接使用已有 key。[phone/pester.rs](../mods/intimacy/src/ui/phone/pester.rs#L2380)、[vise_bridge.rs](../mods/intimacy/src/ui/vise_bridge.rs#L1367)。

## 4. 手机 UI 和原版文本

以下 `.zmt` 名称与关联来自源码注记；除明确写出 `data.rpf/7586dd004de05e68.rpf` 的条目外，完整父路径仍待核实。

| 资源 / 条目 | 作用 | 关键 hash（`u32`） |
|---|---|---|
| `f1a2138fa194fa06.zmt` | `UiHomeScreenApp` / app tile 定义；当前 tile 由 VISE 注册 | `UiHomeScreenApp` `0x5AF9E133` |
| `5d58d8dc34965439.zmt` | `app_news_article` 返回映射 | `back` `0x37418674` |
| `3e82adb79cb1e9d6.zmt`、`28ae7611505eb49f.zmt` | Dating DataModel | `UiDatingApp` `0x22B1C328`、`_profileTiledTextureId` `0xFD5B009D` |
| `d24831fcada6f813.zmt`、`3e82adb79cb1e9d6.zmt` | Dating 事件及转场 | `to_app_dating` `0xC1B3C5BE`、`to_dating_app_match` `0x25405B31` |
| `9645f8a2a96c09f2.zmt` | `phone_launcher`；News / Dating 返回 Home | `exit_app` `0xF3D4D121` |
| News DataModel，具体条目待定位 | 原版新闻列表、详情与卡片 | `UiNewsApp` `0x004B2A23`、`_itemSourceArticlesList` `0x7D3D3FE8`、`to_app_news` `0xC2B1577A`、`to_news_article_screen` `0xA7AF70D9` |
| WhatUp DataModel，具体条目待定位 | 消息列表、会话和媒体字段 | `UiTextMessengerApp` `0xFACE6FBE`、`_conversationsDataList` `0xB00A3B5E`、`_conversationViewDataList` `0x6914D740` |
| `american.rpf`，具体条目待定位 | 原版 Mandy 显示名称 | `0x2CF61041` |
| 原版文本，具体文件待定位 | Fappages 打开时覆盖 News 标题和返回路径 | `BREAKING_NEWS` `0xFFAF9F30`、`CAF_GOBACK` `0xE82BA0B6` |

字段 hash、大小写处理及更多事件见 [phone/fappages.rs](../mods/intimacy/src/ui/phone/fappages.rs#L1023)、[phone/pester.rs](../mods/intimacy/src/ui/phone/pester.rs#L1524)、[phone/mod.rs](../mods/intimacy/src/ui/phone/mod.rs#L43)。`FappagesRoot`、`PesterRoot` 和 `0xBEBE....` 等为 VISF 自定义标识，不应列作原版资源。

VISE 将同一标识的提取资源记为 `000878_f1a2138fa194fa06.#mt`，页面名称为 `SCRN_HomeScreen`，并记录其应用网格绑定；这是提取资源的记法，不单独证明上表的原始扩展名或完整归档路径。[VISE 手机分析](../../VISE/docs/re-deep/phone-3d-apps-1.0.2.1.md)

## 5. 动画字典、片段与表情

文件来源为源码注明的 `anim.rpf` / `story000.rpf`；**字典名和 clip 名是游戏资源标识，不是文件路径**。同名字典仍需核对具体游戏版本与 actor 骨架。

| 用途 | 动画字典 / 片段 | 来源 |
|---|---|---|
| Jason 搭讪 | `gameplay@gestures@amb@jason@standing`；如 `j_pos_greet_fronthigh_r_001`、`j_pos_nod_002` | [flirt.rs](../mods/intimacy/src/interaction/flirt.rs#L65) |
| 女性回应 / 拒绝 | `gameplay@gestures@amb@female@common@standing`、`gameplay@gestures@amb@female@neutral@shouter@reacts@dismissive` | [flirt.rs](../mods/intimacy/src/interaction/flirt.rs#L78) |
| 女性待机 | `ambient@scenarios@stand@flirty@female_a@average@idles@idle_lo` / `idle_b` | [flirt.rs](../mods/intimacy/src/interaction/flirt.rs#L80) |
| Jack of Hearts 钢管姿势 | `scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b` / `b_high_base_ped_00` 等 | [escort.rs](../mods/intimacy/src/interaction/escort.rs#L221) |
| Lucia 公寓练习 | `scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction` / `pole_dance_practice_lucia` | [escort.rs](../mods/intimacy/src/interaction/escort.rs#L239) |
| Jack of Hearts 钢管旋转 | `scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a`、`low_b`、`low_d`、`high_c` | [escort.rs](../mods/intimacy/src/interaction/escort.rs#L252) |
| Delights 钢管 | `scripted@non_interactive_events@club@delights@pole_dancer@counterclockwise` / `cc_idle_00_ped_00` | [escort.rs](../mods/intimacy/src/interaction/escort.rs#L307) |
| 原版站立 / 地面舞蹈 | `scripted@non_interactive_events@ped_twerk@showoff_twerk`；`ambient@scenarios@stand@dance@twerk@female_a@average@base` / `female_b@average@base` | [escort.rs](../mods/intimacy/src/interaction/escort.rs#L373) |
| 双人私人舞蹈 | `scripted@non_interactive_events@club@delights@private_dance@dancer_private_dance`；如 `loop_front_1m_1f_ped_00` / `_ped_01` | [strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L383) |
| 舞女招揽顾客（交互，非舞台舞） | `scripted@non_interactive_events@club@dancers_solicit_patron`（`0x953C842F`）；两条 clip 仍为数值 | [escort.rs](../mods/intimacy/src/interaction/escort.rs#L816) |
| VIP 双人动作 | `scripted@non_interactive_events@club@vip@hangout@handsy` / `handsy_sitting_loop_ped_00`、`_ped_01` | [strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L445) |
| 表情字典来源 | `gen_female@moods@base`、`gen_female@moods@layering`、`gen_male@blinks`、`gen_male@moods@layering`、`jason@moods@layering`、`lucia@moods@layering` | 离线提取 DOF；运行时写 FaceEngine。[face.rs](../mods/intimacy/src/animation/face.rs#L1) |

完整钢管 / 地面片段表、双人动作表和观众动作表分别见 [escort.rs](../mods/intimacy/src/interaction/escort.rs#L221)、[strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L383)；新增双人动作时还需记录两个 clip 的相对位置、朝向及同步方式。VISF 的 `packs/*/pack.json` 和 `.panim` 是插件动画包，不是上述原版归档。

三个俱乐部的片段、NINE1NINE 哈希及 Kerosene 场景候选详见[舞者动作资源](club-dancer-animations.md)。

## 6. 角色模型、衣物与骨骼

### 6.1 核心模型 key

`model_key` 为 `u64`，不是文件偏移。更多 Fappages、Pester 与故事联系人模型和 outfit ID 分别在 [phone/fappages.rs](../mods/intimacy/src/ui/phone/fappages.rs#L200)、[phone/pester.rs](../mods/intimacy/src/ui/phone/pester.rs#L247)、[phone/mod.rs](../mods/intimacy/src/ui/phone/mod.rs#L245) 的各自名单中。

| 模型 / 用途 | Model key | VISE / Kerosene 内部名或 VISE 标记 | `packs.rpf` 定位 |
|---|---|---|---|
| Mandy | `0x95460BFDB3907738` | `cs_mandy` | 待定位 |
| Vicki | `0x63073D1EE4A0783A` | `cs_vicki` | 待定位 |
| Jason | `0xFBF1DAE41545B75D` | `protagonist_model_b`（VISE 描述性标记，内部名未解析） | 待定位 |
| Lucia | `0x6B13B6B43F959856` | `player_story000_00`；VISE 另标记为 `protagonist_model_a` | 待定位 |
| Pricilla / Mandy 同色身体部件来源 | `0x60C2ED33168CA0AB` | `cs_pricilla_pace` | `@0x3a60010` |
| 通用 `fr1` 多肤色部件来源 | `0x0C336006DF2628F4` | `a_f_y_aa_nudist_nude_mixed_mid_00` | `@0x123e010` |
| Vicki 同色部件来源 | `0x701B45ECE9EEF895` | `ex_discowmls_f_00` | `@0x42a1010` |
| `cs_naked_john` | `0x2A48446C69F9D5FA` | `cs_naked_john` | `@0x3947010` |
| `cs_boobie_ike` | `0x1AC332332A7E7C3F` | `cs_boobie_ike` | `@0x3231010` |
| `cs_omar_dawoud` | `0x81379303F4ECADD1` | `cs_omar_dawoud` | `@0x39b3010` |
| `cs_bert` | `0x2B7C732FAAC1D224` | `cs_bert` | `@0x31e0010` |

来源：[runtime/rva.rs](../mods/intimacy/src/runtime/rva.rs#L1384)、按 key 匹配的 [VISE / Kerosene 角色目录](../../VISE/plugins/vise-menu/src/ped_catalog_data.hpp)及 [VISE 主角分析](../../VISE/docs/re-deep/player-swap-and-mods-1.0.2.1.md)。`@...` 为 VISF 源码调查定位，未重新确认物理偏移。VISE 主角分析将 `protagonist_model_a/b` 用作描述性标记；其 `player_jason` / `player_lucia` PersChar key 不等同于此表的模型 key。

### 6.2 已对齐的具名角色

| VISF 原名称 | 现名称 | 模型标识 | 说明 |
|---|---|---|---|
| Lexi Campbell | Lexy Campbell | `cs_lexy_campbell` / `0xEF81C48F4BD40ADD` | 模型名与人物名拼写对齐 |
| Nicky | Nicole Park | `cs_nicole` / `0x2D01873C887F0976` | 姓氏依据 [Nicole Park 人物资料](https://leonidapedia.wiki/characters/nicole-park)，并与另一名 Nicole 区分 |
| Giselle | Camila Fuentes | `cs_camila_fuentes` / `0xEBC26226A6AC6C9E` | 使用模型标识中的人物名 |

这三项只对齐名字；VISF 的个人简介、职业、年龄、对话和照片仍是插件自定义内容，不代表原版设定。三个模型名称和 key 均与 [VISE / Kerosene 角色目录](../../VISE/plugins/vise-menu/src/ped_catalog_data.hpp)一致；`cs_nicole` 本身不包含 Park，姓氏仍来自上表所列人物资料。本次未重新解析游戏文件；通用路人模型或借用头像不能证明其显示人物身份。

### 6.3 原版衣物 / 外观条目

| 归档定位 | 作用 | 部分 item / variant hash（`u32`） |
|---|---|---|
| `packs.rpf@0x387e010` | Mandy 舞台服装 | 上装 `0x662D9BF7`、下装 `0x191C995C`、鞋 `0x9690A6D0`、项链 `0xBCB9EEF9` |
| `packs.rpf@0x3c74010` | Vicki / Lucia 舞台服装 | 上装 `0x4A3A9B7B`、下装 `0xD4EB5470`、靴 `0xFB74931B` |
| `packs.rpf@0x3a60010` | Mandy 同肤色身体部件 | `0x768F20FB`、`0x1EE1EFB2` |
| `packs.rpf@0x63b7010` | Lucia `fr1` 身体部件 | `0x5BA5864B` |
| `packs.rpf@0x63fe010` | Jason `mr1` 身体部件 | `0x7D49E472` |
| `packs.rpf@0x123e010`、`@0x42a1010` | 其他 `fr1` 肤色身体部件 | 详细 item 与肤色对应见源码 |
| `packs.rpf@0x45417010` | `fr1` / `mr1` 主骨架、手足和辅助骨 | 骨骼 tag / 映射见 [skeleton.rs](../mods/intimacy/src/animation/skeleton.rs#L257) |
| 通用 variant | `Base` | `0x44E21C90`；其他 variant 见源码 |

衣物 slot、item 和完整男女性配置见 [undress.rs](../mods/intimacy/src/people/undress.rs#L740)；613 个女性头部条目的肤色映射见 [female_skin_table.rs](../mods/intimacy/src/people/female_skin_table.rs)。旧注释中涉及的 Mandy 纹理 patcher 已删除，当前不应据此修改游戏纹理文件。

VISE 的[外观集合实机记录](../../VISE/docs/re-deep/outfits-and-peds-tasks-1.0.2.1.md)也将 `0x44E21C90` 标为状态 `base`；这不为上表其他 item hash 提供具体服装名称。

## 7. 地图、家具与粒子资源

### 7.1 世界对象

| 原版名称 / 位置 | 类型和标识 | 源码 |
|---|---|---|
| `nm16_apt1b_lounge_pole_tidy` | archetype key `0x3224D25286500794` | [escort.rs](../mods/intimacy/src/interaction/escort.rs#L171) |
| `nm16_apt1b_lounge_pole` | archetype key `0x3A9201157BB483B5` | 同上 |
| `prop_am_stripper_pole_01a` | archetype key `0xCCDBE5B7CA57D115` | 同上 |
| `prop_am_strip_pole_01a` | archetype key `0x643F62833B9FC25D` | 同上 |
| `prop_strip_pole_01` | archetype key `0xDADD9F561770556B` | 同上 |
| Jack of Hearts 室内 | `CInteriorProxy` key `0xA75952776FFEDEE3` | [strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L157) |
| Delights 室内 | live key `0x86D10D9D9B90027C`；metadata key `0xCB58FA304711DF48` | [strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L159) |
| NINE1NINE 室内 | `CInteriorProxy` key `0x502E30B42CAB728D` | [strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L161) |
| Jack of Hearts 舞台 | `levels.rpf@0xf8648000`，源码注记 row 571 | [strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L169) |
| Jack of Hearts 舞台钢管 | `levels.rpf@0xfbabd7000` 条目 76；`story000_script.rpf@0x3127000` 条目 727 | [strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L195) |

家具分类是从 `levels.rpf` 的 13 个 `am_*` 家具 `.ityp` 库及 `ky_interiors` 整理的运行时 key 表；具体库名和每项原始归档定位待补充，完整已用 key 见 [furniture_catalog.rs](../mods/intimacy/src/world/furniture_catalog.rs)。安全屋 key / 坐标见 [companion.rs](../mods/intimacy/src/interaction/companion.rs#L169)，其他夜店 key 见 [flirt.rs](../mods/intimacy/src/interaction/flirt.rs#L43)。

VISE [地点目录](../../VISE/plugins/vise-menu/src/world_poi_catalog.hpp)另记录 `Jack of Hearts`、`Delights Cabaret` 和 `NINE1NINE` 等名称；地点目录的 POI key 与上表室内 key 属于不同标识，不能互换。

### 7.2 地图标记和粒子

| 资源名 | 类型 / hash | 作用 |
|---|---|---|
| `BLIP_STYLE_OBJECTIVE` | CI-JOAAT，运行时由名称计算 | 原版地图标记样式 |
| `blip_ambient_partner` | CI-JOAAT，运行时由名称计算 | 同伴 sprite |
| GPS waypoint modifier | `0x17A664B2` | 同伴标记导航 |
| `anm_paper` | JOAAT `0x2F7E8980` | 纸币 PTFX asset |
| `anm_paper_cash_thrown` / `anm_paper_cash_falling` | `0xE5F43F86` / `0x90BCB53C` | 抛出 / 下落特效 |
| `anm_paper_cash_make_it_rain` / `_v2` / `_v3` | `0x154F21C6` / `0xD46339FA` / `0xC0B01294` | 撒钱特效 |

见 [companion.rs](../mods/intimacy/src/interaction/companion.rs#L248)、[strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L349)。

## 8. 语音与剧情资源

### 8.1 Jason / Lucia VOFX bank

源码注明文件位于 `audio.rpf/sfx/core.speech.vofx.rpf/`；下面为运行时 voice bank `u32` hash，而不是 AWC 文件偏移。[audio.rs](../mods/intimacy/src/animation/audio.rs#L86) 特别区分普通 `jason` / `lucia` 对话 voice 与对应 `_01..04` VOFX bank。

| 文件名 | Voice bank hash | 文件名 | Voice bank hash |
|---|---|---|---|
| `lucia_01.awc` | `0xACC5032E` | `jason_01.awc` | `0x6A3D6867` |
| `lucia_02.awc` | `0x2CB18305` | `jason_02.awc` | `0x3B9F8B2C` |
| `lucia_03.awc` | `0xA2F06F81` | `jason_03.awc` | `0x1582BEF3` |
| `lucia_04.awc` | `0x9094CACA` | `jason_04.awc` | `0xE7E063B3` |

| Speech context | Partial hash（实际传入） | Final hash（源码注记） |
|---|---|---|
| `moan_intimate` | `0x273A9A3C` | `0x07FBCDF1` |
| `kiss` | `0xB7920F83` | `0x7C110FCA` |
| `laugh_intimate` | `0xBFAF2EE6` | `0x3EC00302` |
| `sigh_low` | `0xA253938A` | `0x0DD631DF` |
| `sigh_high` | `0xCFAB0C82` | `0xB588D0FC` |

其他原版 ambient speech 和 pain/scream partial hash 见 [audio.rs](../mods/intimacy/src/animation/audio.rs#L38)；源码明确指出不能仅凭离线信息确认所有角色 bank 都包含这些 context。

### 8.2 Mandy 剧情

| 资源 / 定位 | 作用 |
|---|---|
| `data.rpf/bb07e51b07f62c2d.zmt` | 源码注记的 `com_kbos_neighb` 任务标识来源；任务 hash `0xC8513199` |
| `story000.rpf/data/lang/american_story000.rpf/com_kbos_nbrau.json` | 剧情对白/线索的离线来源，路径为源码注记，实际封装形式待核实 |
| `story000_script.rpf`，源码注记 stream `0x3FE4000..0x3FF0000` | Mandy 房屋 / 剧情场景调查定位 |
| `story000.speech.scripted.ac.rpf`、`com_kbos_nbr_ig7_crash1.awc` | 剧情语音与时序调查；完整父路径待定位 |
| `story000.rpf`，源码注记 `sub=371 #24` / `0x30595318` | Lucia 公寓钢管场景 origin 调查定位；`0x30595318` 的具体类型待确认 |

见 [mission/mandy_sink.rs](../mods/intimacy/src/runtime/mission/mandy_sink.rs#L1)、[runtime/rva.rs](../mods/intimacy/src/runtime/rva.rs#L502)、[escort.rs](../mods/intimacy/src/interaction/escort.rs#L239)。

## 9. 相关二进制入口索引

这些是资源请求或消费关联的**游戏 EXE RVA**，不是归档内地址。用途和完整签名、入口字节以 [runtime/rva.rs](../mods/intimacy/src/runtime/rva.rs) 为准；当前不应绕过已有 build/prologue 检查。

| 分类 | 入口 / 全局 | RVA | 用途 |
|---|---|---|---|
| 文本 | VISF text lookup Hook | `0x0375D280` | 自定义标签；与 VISE native items 同入口 |
| UI | `UIItemCreator::OnFullRefresh` | `0x0100C570` | 消息等页面列表刷新 Hook |
| UI | `UIDataModelPath::Canonicalize` | `0x01911CB0` | 手机 DataModel 路由 Hook |
| UI | `UIScriptEventMgr::PushEvent` | `0x01B96760` | 手机事件 Hook |
| UI | `UIEventBus::Dispatch` | `0x0224CD60` | Mandy 原生 Modal 事件 Hook |
| UI | `parStructure::RegisterStatic` | `0x00C884B0` | 注册 DataModel 结构 |
| UI | `CreateParDataModelNode` / `CParDataModelNode::Bind` | `0x014E7310` / `0x01B18240` | 创建 / 绑定 DataModel |
| UI | `UIDataModelMgr::RegisterRoot` / `NotifyProp` | `0x01B18260` / `0x00787A70` | 注册根节点 / 通知属性 |
| UI | `RequestUIAppTransition` | `0x044D0A50` | 手机页面转场 |
| UI | `PlaySoundFrontend` | `0x043DD870` | 原版手机提示音 |
| 动画 | `crSkeleton::Update` / `PoseAndUpdateFused` | `0x04DA4DB0` / `0x04DA5740` | 骨骼 Hook；后者与 VISE pose FK 同入口 |
| 动画 | `crExpressions::ProcessAll` | `0x0011B580` | FaceEngine 表情 Hook |
| 动画 | `DoesAnimDictExist` / `RequestAnimDict` | `0x0446D550` / `0x0446BE10` | 判断 / 请求动画字典 |
| 动画 | `HasAnimDictLoaded` / `RemoveAnimDict` | `0x0446CCC0` / `0x0446C130` | 查询 / 释放动画字典 |
| 动画 | `GetAnimClip` / `TASK_SCRIPTED_ANIMATION` | `0x01396220` / `0x044F2930` | 获取 / 播放 clip |
| 角色 | `ModelReq::Request` / `HasLoaded` / `Release` | `0x016F74F0` / `0x02078B00` / `0x01611D80` | 模型请求生命周期 |
| 衣物 | `PutPiece` / `ReqApply` / `APPLY_OUTFIT` | `0x03850C10` / `0x027782F0` / `0x02778520` | 外观与服装应用 |
| 地图 | `BlipManager::Create` / `Destroy` / `SetSprite` | `0x00C1C150` / `0x001F13D0` / `0x00C1BA00` | 原版标记生命周期 |
| 地图 | `SetBlipCoords` / `GpsManager::SetBlip` / `ClearRoute` | `0x044EF2D0` / `0x022DDFD0` / `0x02A78F40` | 标记更新及 GPS |
| 世界 | `CObjectPool` / `CBuildingPool` | `0x0ABBE2E8` / `0x0A9EC938` | 全局池指针位置，不是函数 |
| 粒子 | `RequestNamedPtfx` / `HasNamedPtfx` | `0x0446BB40` / `0x0446CA30` | 请求 / 查询 PTFX |
| 粒子 | `UsePtfxAsset` / `StartPtfxNonLoopedAtCoord` | `0x03C21790` / `0x03C222E0` | 选择 / 播放 PTFX |
| 音频 | `SpeechInitParams::ctor` / `SetSpeechParams` | `0x007D1E30` / `0x02A9E610` | 语音参数 |
| 音频 | `PlayPedSpeech` / `SpeechHandle::Resolve` | `0x01799F00` / `0x051DC190` | 播放 / 查询语音 |
| 音频 | `SpeechRequestBank` / `SpeechLoadBank` / `SpeechReleaseBank` | `0x0582DFC0` / `0x0585F530` / `0x0068AE90` | 音频 bank 生命周期 |
| 剧情 | `MissionUnlockEval` / `aud_speech_line_play_q` | `0x0238E4C0` / `0x01AA9BB0` | 剧情解锁判断 / 语音线索 Hook |
| 线程 | `RVA_UNLOCK` / `RVA_NATIVES_LOCK` | `0x04D9DAB0` / `0x0AAD44E0` | 脚本线程 pump Hook / 锁对象地址 |

`CBaseModelInfo + 0x60` 为模型 archetype key 的**对象字段偏移**，`CInteriorProxy + 0x00` 为室内 key 字段；详见 [runtime/rva.rs](../mods/intimacy/src/runtime/rva.rs#L1425) 和 [strip_club.rs](../mods/intimacy/src/interaction/strip_club.rs#L135)。VISE Game UI 自己的内部入口另属 VISE 实现，不应记作 VISF 私有 Hook。

## 10. 新增同类资源记录模板

复制到对应分类；不知道的字段写“待定位 / 待验证”，不要根据 hash 猜文件偏移。

```text
资源类别：
原版名称 / 内部名称：
游戏版本 / 平台：
原版归档 / 完整内部路径：
归档定位及其含义（物理偏移、逻辑条目、索引或未知）：
资源 key / hash（位宽、算法、大小写规则）：
对应 EXE RVA / 对象字段偏移（分别填写）：
VISF 使用位置 / 关联功能：
使用方式（运行时引用 / 离线来源）：
依赖（字典、clip、骨架、贴图、音频 bank 等）：
验证方式与结果（源码注记 / 离线验证 / 实机验证，记录版本）：
限制与待确认：
```

新增后同时核对名称、hash、资源归属、使用条件和当前游戏构建；只更新文档不代表资源已接入 VISF。
