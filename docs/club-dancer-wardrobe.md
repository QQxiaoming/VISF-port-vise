# 三个俱乐部舞者服装资源

## 范围和可信度

本文按 [VISF Fappages 名单](../mods/intimacy/src/ui/phone/fappages.rs#L208)中的三个俱乐部和 10 个角色整理，并补充一个 NINE1NINE 通用舞者模型。名单、俱乐部归属、Malena / Nicole / Serena 等显示名以及下表的整套造型描述均来自 VISF 的配置或注释，**不能单凭这些配置断言其为游戏原版人物姓名或完整舞者名单**。Nicole 和 Serena 的角色名尤其不能仅凭同名联系人、图片与通用模型的组合确定。

相关的原版舞蹈片段、场景与开发调用线索见[舞者动作资源](club-dancer-animations.md)。

服装明细来自 Kerosene `b7c8893` 的 [NPC kit 部件表](../../Kerosene/tools/re/wardrobe_audit/npc_kit_items.json)；模型名称和 key 另对照 [VISE 角色目录](../../VISE/plugins/vise-menu/src/ped_catalog_data.hpp)和 [Kerosene 模型目录](../../Kerosene/data/peds.txt)。这是源码静态整理，本次没有实机验证。

**这不是游戏中全部舞者或全部服装的完整清单**：

- 下表逐模型列出 Kerosene 部件表 `models` 数组中**明确出现该模型**的所有记录。生成器[最多保留八个模型名](../../Kerosene/tools/re/wardrobe_audit/scripts/npc_kits.py#L522)，未出现不代表不关联。
- 此部件表是 NPC kit 中未被主目录及 Extra Pieces 覆盖的筛选结果，生成过程中还会过滤、合并和挑选记录；因此即使模型未被截断，也不能穷举其 kit 或全部服饰。模型关联可来自服装使用或该模型 kit 的部件定义，不能逐项断言实际穿着。
- 同一通用模型可对应多个造型或人物；其下所有部件不一定属于 VISF 指定的具体角色或指定 look。各部件也不一定同时穿着，更不能据此还原完整套装或颜色。
- `name`、`style N` 是 Kerosene 基于 drawable 整理的描述和序号，不一定是游戏内原名、实际颜色或官方套装名称；表中的中文分类仅用于阅读。`item` 和 `pack` 需一起保留；`drawable_full` 是关联的资源名，`variant` 中的短横表示来源字段为空。

## VISF 人物与造型线索

`outfit` 和服装描述仅照 VISF 源码注释记录；下方 Kerosene 部件并未被证实属于该 outfit。

| 俱乐部 | VISF 显示名 | 模型或模型 key | VISF outfit | VISF 注释中的外观线索 |
|---|---|---|---|---|
| Jack of Hearts | Pricilla Pace | `cs_pricilla_pace` | `0x8E5CB42E` | 比基尼上衣、丁字裤、过膝靴、网袜 |
| Jack of Hearts | MonaLi$a | `cs_monalisa` | `0xCEF174EC` | 胸贴、束身上衣、丁字裤、长袜、高跟鞋 |
| Jack of Hearts | Lexy Campbell | `cs_lexy_campbell` | `0x7D458995` | 比基尼、丁字裤、过膝靴 |
| Jack of Hearts | Zaria | `cs_zaria_luckett` | `0xE3E99158` | 比基尼、丁字裤、高跟鞋 |
| Jack of Hearts | Vanessa | `cs_vanessa` | `0x10429C6D` | 迷你裙、丁字裤、高跟鞋 |
| Jack of Hearts | Jada Watts | `cs_jada_watts` | `0x1E93D4A4` | 三角杯上衣、泳装下装、高跟鞋 |
| Jack of Hearts | Malena | `0x4280DAAFAEE27BD2` | `0xF1A6EE80` | VISF 注释为 JOH 舞台模型池的 look #83；未给出具体服装组合 |
| Delights Cabaret | Vicki | `cs_vicki` | `0x369FD089` | 比基尼、丁字裤、战斗靴 |
| Delights Cabaret | Nicole | `s_f_x_pg_stripclubdancers_00` | `0x893FBE0E` | VISF 注释为 Delights 舞台模型池的 look #20；未给出具体服装组合 |
| NINE1NINE | Serena | `s_f_y_aa_dancernine1ninecuban_00` | `0x9F7CD4AD` | VISF 注释为 NINE1NINE 舞台模型池；未给出具体服装组合 |

Malena 的 64 位 key 在本次查阅的 VISE 模型目录中未定位到名字；Kerosene 部件表中以小写十六进制字符串列出相同 key。Nicole 和 Serena 的模型名由 VISF 的 key 与 VISE 目录精确匹配；这只确认模型，不确认名字或具体 look。

## Kerosene 可直接追溯的部件

每行是一条源记录：中文类别、Kerosene 名称及样式、`item`、`pack`、`drawable_full`。同一记录可能出现在多个模型下，表示来源将它列给多个模型，不表示独占。为保留可核对性，部件名称与 drawable 原样保留。

<!-- BEGIN GENERATED MODEL TABLES -->

### Jack of Hearts

#### Pricilla Pace

模型：`cs_pricilla_pace`；直接列名的源记录：**24 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 比基尼下装 / 紧身裤 | G-String Underwear 4 | style 1 | `0x0A084BEA` | `0x44E21C90` | `undiesgstring_fr1_003_slim_hw_full` |
| 比基尼下装 / 紧身裤 | G-String Underwear 4 | style 2 | `0x5D7B22E7` | `0x44E21C90` | `undiesgstring_fr1_003_slim_hw_full` |
| 比基尼下装 / 紧身裤 | G-String Underwear 6 | style 2 | `0x191C995C` | `0x44E21C90` | `undiesgstring_fr1_005_slim_hw_full` |
| 比基尼下装 / 紧身裤 | Thong Underwear 5 | — | `0xBD1AB9A6` | `0x44E21C90` | `undiesthong_fr1_004_slim_hw_full` |
| 胸衣 / 比基尼上衣 | Balcony Bra 2 | style 3 | `0x9E9E3628` | `0xF8260C6A` | `brabalcony_fr1_001_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 2 | `0xAE78A94B` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 5 | `0xF0B036FD` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bondage Bra 1 | style 1 | `0x28BDAC51` | `0x44E21C90` | `brabondage_fr1_000_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bondage Bra 1 | style 2 | `0x28BDAC51` | `0xF8260C6A` | `brabondage_fr1_000_regular_ws00_full` |
| 其他 | Tape Pasties 3 | style 2 | `0xFE941CCF` | `0x44E21C90` | `tapepasties_fr1_002_chest_ws01_full` |
| 长裤 | Tights Base Layer Bottoms 1 | — | `0x77ACEA82` | `0x44E21C90` | `basebottomstights_fr1_000_stockings_mw_long_full` |
| 长裤 | Tights Base Layer Bottoms 7 | — | `0xE24DBFC2` | `0x44E21C90` | `basebottomstights_fr1_006_stockings_hw_high_full` |
| 鞋靴 | Combat Boots 3 | style 3 | `0x854ED3B9` | `0xB8CCC339` | `bootscombat_fr1_002_calf_sh_full` |
| 鞋靴 | Combat Boots 4 | style 1 | `0xFC8340D7` | `0x44E21C90` | `bootscombat_fr1_003_calf_sh_full` |
| 鞋靴 | Combat Boots 4 | style 2 | `0xFC8340D7` | `0x6FA34840` | `bootscombat_fr1_003_calf_sh_full` |
| 鞋靴 | Combat Boots 4 | style 3 | `0xFC8340D7` | `0xB8CCC339` | `bootscombat_fr1_003_calf_sh_full` |
| 鞋靴 | Long Boots 1 | style 1 | `0x70ABC40C` | `0x44E21C90` | `bootslong_fr1_000_thigh_hh_full` |
| 鞋靴 | Long Boots 1 | style 3 | `0x70ABC40C` | `0x6FA34840` | `bootslong_fr1_000_thigh_hh_full` |
| 鞋靴 | Long Boots 1 | style 4 | `0x70ABC40C` | `0xB8CCC339` | `bootslong_fr1_000_thigh_hh_full` |
| 鞋靴 | Long Boots 2 | style 3 | `0xF9642950` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 7 | `0x40A95AA4` | `0x6FA34840` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 8 | `0x49DB3E69` | `0xB8CCC339` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 1 | `0xF95519DB` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 5 | `0xF95519DB` | `0x6FA34840` | `shoescourts_fr1_021_slider_sh_full` |

#### MonaLi$a

模型：`cs_monalisa`；直接列名的源记录：**45 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 比基尼下装 / 紧身裤 | G-String Underwear 1 | style 1 | `0x25BDFDF7` | `0x44E21C90` | `cs_monalisa_undiesgstring_fr1_000_regular_hw_full` |
| 比基尼下装 / 紧身裤 | G-String Underwear 2 | — | `0xDEFF5243` | `0x44E21C90` | `undiesgstring_fr1_001_slim_mw_full` |
| 比基尼下装 / 紧身裤 | Swimming Underwear 3 | style 1 | `0x6D0BF389` | `0x44E21C90` | `undiesswimming_fr1_002_compression_lw_full` |
| 比基尼下装 / 紧身裤 | Thong Underwear 1 | — | `0x71B986BB` | `0x44E21C90` | `undiesthong_fr1_000_compression_lw_full` |
| 手镯 / 手链 | Diamond Bracelet 2 | — | `0x52627AAA` | `0x44E21C90` | `braceletdiamond_fr1_001_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bustier Bodice 2 | style 1 | `0x26489369` | `0x44E21C90` | `bodicebustier_fr1_001_large_ws00_full` |
| 胸衣 / 比基尼上衣 | Bustier Bodice 7 | style 4 | `0x08413B2C` | `0x3A6B3B19` | `bodicebustier_fr1_006_large_ws00_full` |
| 胸衣 / 比基尼上衣 | Balcony Bra 2 | style 3 | `0x9E9E3628` | `0xF8260C6A` | `brabalcony_fr1_001_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 5 | `0xF0B036FD` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bondage Bra 1 | style 1 | `0x28BDAC51` | `0x44E21C90` | `brabondage_fr1_000_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bondage Bra 1 | style 2 | `0x28BDAC51` | `0xF8260C6A` | `brabondage_fr1_000_regular_ws00_full` |
| 连衣裙 / 连体装 | Cocktail Dress 6 | — | `0xF70BEE88` | `0x44E21C90` | `dresscocktail_fr1_005_slim_mid_full` |
| 项链 | Festoon Necklace 1 | style 1 | `0x6AC6C36B` | `0x44E21C90` | `cs_monalisa_necklacefestoon_fr1_000_regular_ws01_full` |
| 项链 | Festoon Necklace 1 | style 2 | `0xAB24321D` | `0x44E21C90` | `cs_monalisa_necklacefestoon_fr1_000_regular_ws01_full` |
| 其他 | Diamond Anklet 1 | style 1 | `0x02BB8067` | `0x44E21C90` | `ankletsdiamond_fr1_000_large_ws00_full` |
| 其他 | Diamond Anklet 1 | style 2 | `0xB1452070` | `0x44E21C90` | `ankletsdiamond_fr1_000_large_ws00_full` |
| 其他 | Cuff Hair Accessory 1 | style 1 | `0x0F6AC53D` | `0x44E21C90` | `cs_monalisa_hairaccessoriescuff_fr1_000_regular_ws00_full` |
| 其他 | Cuff Hair Accessory 1 | style 2 | `0x694687BD` | `0x44E21C90` | `cs_monalisa_hairaccessoriescuff_fr1_000_regular_ws00_full` |
| 其他 | Tape Pasties 2 | — | `0xB403ED30` | `0x44E21C90` | `tapepasties_fr1_001_chest_ws01_full` |
| 其他 | Tape Pasties 3 | style 2 | `0xFE941CCF` | `0x44E21C90` | `tapepasties_fr1_002_chest_ws01_full` |
| 长裤 | Tights Base Layer Bottoms 1 | — | `0x77ACEA82` | `0x44E21C90` | `basebottomstights_fr1_000_stockings_mw_long_full` |
| 长裤 | Tights Base Layer Bottoms 4 | — | `0x8DB01688` | `0x44E21C90` | `basebottomstights_fr1_003_stockings_lw_long_full` |
| 穿刺饰品 / 耳饰 | Climbers Piercing 1 | style 1 | `0x86840D86` | `0x44E21C90` | `piercingsclimbers_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Climbers Piercing 1 | style 2 | `0x86840D86` | `0x6FA34840` | `piercingsclimbers_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Climbers Piercing 1 | style 3 | `0x86840D86` | `0xB8CCC339` | `piercingsclimbers_fr1_000_ear_c_ws00_full` |
| 鞋靴 | Combat Boots 3 | style 3 | `0x854ED3B9` | `0xB8CCC339` | `bootscombat_fr1_002_calf_sh_full` |
| 鞋靴 | Combat Boots 4 | style 1 | `0xFC8340D7` | `0x44E21C90` | `bootscombat_fr1_003_calf_sh_full` |
| 鞋靴 | Combat Boots 4 | style 2 | `0xFC8340D7` | `0x6FA34840` | `bootscombat_fr1_003_calf_sh_full` |
| 鞋靴 | Combat Boots 4 | style 3 | `0xFC8340D7` | `0xB8CCC339` | `bootscombat_fr1_003_calf_sh_full` |
| 鞋靴 | Knee-High Boots 6 | style 1 | `0x6D9C24F7` | `0x44E21C90` | `bootskneehigh_fr1_005_high_hh_full` |
| 鞋靴 | Knee-High Boots 6 | style 2 | `0x77B4BB77` | `0x44E21C90` | `bootskneehigh_fr1_005_high_hh_full` |
| 鞋靴 | Knee-High Boots 6 | style 3 | `0x4EB70408` | `0x6FA34840` | `bootskneehigh_fr1_005_high_hh_full` |
| 鞋靴 | Knee-High Boots 6 | style 4 | `0x6D9C24F7` | `0xB8CCC339` | `bootskneehigh_fr1_005_high_hh_full` |
| 鞋靴 | Long Boots 1 | style 1 | `0x70ABC40C` | `0x44E21C90` | `bootslong_fr1_000_thigh_hh_full` |
| 鞋靴 | Long Boots 1 | style 3 | `0x70ABC40C` | `0x6FA34840` | `bootslong_fr1_000_thigh_hh_full` |
| 鞋靴 | Long Boots 1 | style 4 | `0x70ABC40C` | `0xB8CCC339` | `bootslong_fr1_000_thigh_hh_full` |
| 鞋靴 | Long Boots 2 | style 7 | `0x40A95AA4` | `0x6FA34840` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Courts Shoes 5 | style 1 | `0x054D3F79` | `0x44E21C90` | `shoescourts_fr1_004_slider_sh_full` |
| 鞋靴 | Courts Shoes 5 | style 3 | `0x054D3F79` | `0x6FA34840` | `shoescourts_fr1_004_slider_sh_full` |
| 鞋靴 | Courts Shoes 5 | style 4 | `0x054D3F79` | `0xB8CCC339` | `shoescourts_fr1_004_slider_sh_full` |
| 短裤 | Jean Shorts 12 | style 6 | `0xC4B9CD4F` | `0x44E21C90` | `shortsjeans_fr1_011_disheveled_mw_high_full` |
| 短裤 | Jean Shorts 12 | style 8 | `0x7CDA8A8C` | `0x3B8F741E` | `shortsjeans_fr1_011_disheveled_mw_high_full` |
| T 恤 / 上衣 | Tights Base Layer Top 2 | — | `0x3CD8E55D` | `0x44E21C90` | `basetopstights_fr1_001_compression_cc_un_long_full` |
| T 恤 / 上衣 | Crop T-Shirt 6 | style 1 | `0x42EF0EC0` | `0x44E21C90` | `tshirtcrop_fr1_005_loose_cc_un_short_full` |
| T 恤 / 上衣 | Crop T-Shirt 6 | style 3 | `0x78188366` | `0x3F016923` | `tshirtcrop_fr1_005_loose_cc_un_short_full` |

#### Lexy Campbell

模型：`cs_lexy_campbell`；直接列名的源记录：**9 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 胸衣 / 比基尼上衣 | Bikini Bra 17 | style 2 | `0x39324880` | `0x44E21C90` | `brabikini_fr1_016_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 18 | style 1 | `0x9516C2F5` | `0x44E21C90` | `brabikini_fr1_017_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 18 | style 3 | `0xF38C0953` | `0x44E21C90` | `brabikini_fr1_017_regular_ws00_full` |
| 鞋靴 | Long Boots 2 | style 2 | `0xF7C8CD2E` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 7 | `0x40A95AA4` | `0x6FA34840` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 8 | `0x49DB3E69` | `0xB8CCC339` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 1 | `0x4DB78BBC` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 短裤 | Hotpants Shorts 6 | style 1 | `0x1C94EE54` | `0x44E21C90` | `shortshotpants_fr1_005_slim_hw_high_full` |
| T 恤 / 上衣 | Tights Base Layer Top 2 | — | `0x3CD8E55D` | `0x44E21C90` | `basetopstights_fr1_001_compression_cc_un_long_full` |

#### Zaria

模型：`cs_zaria_luckett`；直接列名的源记录：**12 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 比基尼下装 / 紧身裤 | Swimming Underwear 14 | style 1 | `0xA420150A` | `0x44E21C90` | `undiesswimming_fr1_013_regular_hw_full` |
| 比基尼下装 / 紧身裤 | Swimming Underwear 14 | style 2 | `0xA420150A` | `0xAF480102` | `undiesswimming_fr1_013_regular_hw_full` |
| 比基尼下装 / 紧身裤 | Tanga Underwear 2 | — | `0x3440ED90` | `0x44E21C90` | `undiestanga_fr1_001_compression_lw_full` |
| 手镯 / 手链 | Bangle Bracelet 6 | style 1 | `0xB14A9322` | `0x44E21C90` | `braceletbangle_fr1_005_regular_ws00_full` |
| 长裤 | Tights Base Layer Bottoms 5 | — | `0xC0627BEC` | `0x44E21C90` | `basebottomstights_fr1_004_stockings_lw_long_full` |
| 鞋靴 | Courts Shoes 5 | style 1 | `0x054D3F79` | `0x44E21C90` | `shoescourts_fr1_004_slider_sh_full` |
| 鞋靴 | Courts Shoes 5 | style 3 | `0x054D3F79` | `0x6FA34840` | `shoescourts_fr1_004_slider_sh_full` |
| 鞋靴 | Courts Shoes 5 | style 4 | `0x054D3F79` | `0xB8CCC339` | `shoescourts_fr1_004_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 1 | `0x4DB78BBC` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 2 | `0xEE231CC2` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 2 | `0xD4216AAC` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 5 | `0xF95519DB` | `0x6FA34840` | `shoescourts_fr1_021_slider_sh_full` |

#### Vanessa

模型：`cs_vanessa`；直接列名的源记录：**5 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 连体衣 / 泳装 | Halter Swimsuit 6 | style 1 | `0x143A92BF` | `0x44E21C90` | `swimsuithalter_fr1_005_slim_ws00_full` |
| 手镯 / 手链 | Bangle Bracelet 8 | style 2 | `0xACF9B543` | `0x9C783318` | `braceletbangle_fr1_007_regular_ws00_full` |
| 连衣裙 / 连体装 | Mini Dress 22 | style 1 | `0xCF3353AE` | `0x44E21C90` | `dressmini_fr1_021_slim_high_full` |
| 鞋靴 | Courts Shoes 3 | style 1 | `0xDAF97791` | `0x44E21C90` | `shoescourts_fr1_002_slider_hh_full` |
| T 恤 / 上衣 | Cropped Tank Top 18 | style 2 | `0xEF32A540` | `0x44E21C90` | `tanktopcropped_fr1_017_slim_un_full` |

#### Jada Watts

模型：`cs_jada_watts`；直接列名的源记录：**27 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 比基尼下装 / 紧身裤 | Swimming Underwear 3 | style 1 | `0x6D0BF389` | `0x44E21C90` | `undiesswimming_fr1_002_compression_lw_full` |
| 连体衣 / 泳装 | Halter Swimsuit 9 | — | `0x0DC9B13E` | `0x44E21C90` | `swimsuithalter_fr1_008_slim_ws00_full` |
| 连体衣 / 泳装 | Plunge Swimsuit 3 | style 1 | `0xC1462887` | `0x44E21C90` | `swimsuitplunge_fr1_002_compression_ws00_full` |
| 胸衣 / 比基尼上衣 | Strapless Bra 1 | style 3 | `0xD14C7119` | `0x3A6B3B19` | `brastrapless_fr1_000_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Strapless Bra 1 | style 4 | `0xD14C7119` | `0xCCD4C5C9` | `brastrapless_fr1_000_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Triangle Bra 2 | style 1 | `0x6BFA5D83` | `0x3A6B3B19` | `bratriangle_fr1_001_small_ws00_alt_00` |
| 胸衣 / 比基尼上衣 | Triangle Bra 2 | style 6 | `0x9BFAB764` | `0x44E21C90` | `bratriangle_fr1_001_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Triangle Bra 2 | style 8 | `0x6BFA5D83` | `0xCCD4C5C9` | `bratriangle_fr1_001_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Triangle Bra 2 | style 9 | `0x6BFA5D83` | `0xD80395A6` | `bratriangle_fr1_001_small_ws00_full` |
| 项链 | Pendant Necklace 27 | — | `0x3A471812` | `0x44E21C90` | `necklacependant_fr1_026_regular_ws03_full` |
| 鞋靴 | Ankle Boots 4 | style 9 | `0x470B3668` | `0x1E2F0834` | `bootsankle_fr1_003_mid_hh_full` |
| 鞋靴 | Ankle Boots 4 | style 10 | `0x470B3668` | `0x294E4825` | `bootsankle_fr1_003_mid_hh_full` |
| 鞋靴 | Cowboy Boots 3 | style 3 | `0x6D594A8F` | `0xB8CCC339` | `bootscowboy_fr1_002_calf_mh_full` |
| 鞋靴 | Riding Boots 1 | style 1 | `0x964414FB` | `0x44E21C90` | `bootsriding_fr1_000_high_mh_full` |
| 鞋靴 | Riding Boots 1 | style 2 | `0x964414FB` | `0x6FA34840` | `bootsriding_fr1_000_high_mh_full` |
| 鞋靴 | Riding Boots 1 | style 3 | `0x964414FB` | `0xB8CCC339` | `bootsriding_fr1_000_high_mh_full` |
| 鞋靴 | Work Boots 6 | style 1 | `0x6D859222` | `0x0D64B8DA` | `bootswork_fr1_005_mid_fh_full` |
| 鞋靴 | Work Boots 6 | style 2 | `0x6D859222` | `0x294E4825` | `bootswork_fr1_005_mid_fh_full` |
| 鞋靴 | Work Boots 6 | style 3 | `0x6D859222` | `0x3D26F8C9` | `bootswork_fr1_005_mid_fh_full` |
| 鞋靴 | Work Boots 6 | style 4 | `0x6D859222` | `0x6FA34840` | `bootswork_fr1_005_mid_fh_full` |
| 鞋靴 | Work Boots 6 | style 5 | `0x6D859222` | `0xB8CCC339` | `bootswork_fr1_005_mid_fh_full` |
| 鞋靴 | Work Boots 6 | style 6 | `0x6D859222` | `0xBE6984FF` | `bootswork_fr1_005_mid_fh_full` |
| 鞋靴 | Work Boots 6 | style 7 | `0x6D859222` | `0xC90F7944` | `bootswork_fr1_005_mid_fh_full` |
| 鞋靴 | Courts Shoes 14 | style 1 | `0x4DB78BBC` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 15 | style 1 | `0x0CE0D1E8` | `0x44E21C90` | `shoescourts_fr1_014_low_sh_full` |
| 鞋靴 | Courts Shoes 15 | style 4 | `0x0CE0D1E8` | `0x6FA34840` | `shoescourts_fr1_014_low_sh_full` |
| 鞋靴 | Courts Shoes 15 | style 5 | `0x0CE0D1E8` | `0xB8CCC339` | `shoescourts_fr1_014_low_sh_full` |

#### Malena 所用模型池

模型：`4280daafaee27bd2`；直接列名的源记录：**25 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 比基尼下装 / 紧身裤 | G-String Underwear 1 | style 2 | `0xBF9B7BEB` | `0x44E21C90` | `undiesgstring_fr1_000_compression_lw_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 4 | `0xEA47C581` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 5 | `0xF0B036FD` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 12 | `0x70490878` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 15 | `0xA4894315` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Triangle Bra 2 | style 3 | `0x6BFA5D83` | `0x44E21C90` | `bratriangle_fr1_001_small_ws00_full` |
| 连衣裙 / 连体装 | Mini Dress 12 | style 1 | `0xA76129C8` | `0xA10A5B31` | `dressmini_fr1_011_slim_high_alt_00` |
| 连衣裙 / 连体装 | Mini Dress 12 | style 2 | `0xA76129C8` | `0x44E21C90` | `dressmini_fr1_011_slim_high_full` |
| 连衣裙 / 连体装 | Mini Dress 12 | style 3 | `0xF05984F3` | `0x44E21C90` | `dressmini_fr1_011_slim_high_full` |
| 连衣裙 / 连体装 | Mini Dress 13 | style 1 | `0x31EC6263` | `0x44E21C90` | `dressmini_fr1_012_slim_high_full` |
| 连衣裙 / 连体装 | Mini Dress 13 | style 2 | `0x47373BE2` | `0x44E21C90` | `dressmini_fr1_012_slim_high_full` |
| 其他 | Tape Pasties 2 | — | `0xB403ED30` | `0x44E21C90` | `tapepasties_fr1_001_chest_ws01_full` |
| 其他 | Tape Pasties 3 | style 1 | `0x96B4B292` | `0x44E21C90` | `tapepasties_fr1_002_chest_ws01_full` |
| 长裤 | Tights Base Layer Bottoms 4 | — | `0x8DB01688` | `0x44E21C90` | `basebottomstights_fr1_003_stockings_lw_long_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 20 | style 12 | `0xE8A6AAA0` | `0xF94AB2B3` | `piercingsmulti_fr1_019_combo_c_ws00_full` |
| 鞋靴 | Long Boots 2 | style 3 | `0xF9642950` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 6 | `0xEB7AEE56` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 2 | `0xEE231CC2` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 15 | style 1 | `0x0CE0D1E8` | `0x44E21C90` | `shoescourts_fr1_014_low_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 2 | `0xD4216AAC` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 3 | `0xBDE5CD04` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 4 | `0x9C9CCA53` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 6 | `0xE45CFFC2` | `0xB8CCC339` | `shoescourts_fr1_021_slider_sh_full` |
| 短裤 | Hotpants Shorts 6 | style 1 | `0x1C94EE54` | `0x44E21C90` | `shortshotpants_fr1_005_slim_hw_high_full` |
| T 恤 / 上衣 | Tights Base Layer Top 1 | — | `0x0D8906BE` | `0x5A7040E4` | `basetopstights_fr1_000_compression_cc_un_long_alt_00` |


### Delights Cabaret

#### Vicki

模型：`cs_vicki`；直接列名的源记录：**28 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 比基尼下装 / 紧身裤 | G-String Underwear 1 | style 1 | `0x25BDFDF7` | `0x44E21C90` | `cs_monalisa_undiesgstring_fr1_000_regular_hw_full` |
| 比基尼下装 / 紧身裤 | Swimming Underwear 3 | style 1 | `0x6D0BF389` | `0x44E21C90` | `undiesswimming_fr1_002_compression_lw_full` |
| 手镯 / 手链 | Chain Bracelet 9 | style 1 | `0xEAA1A9AF` | `0x44E21C90` | `braceletchain_fr1_008_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 10 | `0xAA0BC8D2` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 20 | style 1 | `0x1DA8D37C` | `0x44E21C90` | `brabikini_fr1_019_regular_ws00_full` |
| 项链 | Pendant Necklace 15 | style 1 | `0xB25D08AC` | `0x44E21C90` | `necklacependant_fr1_014_regular_ws00_full` |
| 项链 | Pendant Necklace 15 | style 2 | `0xF55C61E5` | `0x44E21C90` | `necklacependant_fr1_014_regular_ws00_full` |
| 长裤 | Sports Base Layer Bottoms 6 | — | `0x2E6C4494` | `0x44E21C90` | `basebottomssports_fr1_005_compression_lw_high_full` |
| 长裤 | Tights Base Layer Bottoms 7 | — | `0xE24DBFC2` | `0x44E21C90` | `basebottomstights_fr1_006_stockings_hw_high_full` |
| 长裤 | Jeans 20 | style 1 | `0x42DF9030` | `0x44E21C90` | `pantsjeans_fr1_019_slim_mw_long_full` |
| 衬衫 | Casual Shirt 1 | style 10 | `0xAECE8040` | `0x52F94BEF` | `shirtcasual_fr1_000_slim_o_oc_un_tied_full` |
| 鞋靴 | Combat Boots 3 | style 1 | `0x153CFCCF` | `0x44E21C90` | `bootscombat_fr1_002_calf_sh_full` |
| 鞋靴 | Combat Boots 3 | style 4 | `0x153CFCCF` | `0x6FA34840` | `bootscombat_fr1_002_calf_sh_full` |
| 鞋靴 | Combat Boots 4 | style 1 | `0xFC8340D7` | `0x44E21C90` | `bootscombat_fr1_003_calf_sh_full` |
| 鞋靴 | Combat Boots 4 | style 2 | `0xFC8340D7` | `0x6FA34840` | `bootscombat_fr1_003_calf_sh_full` |
| 鞋靴 | Combat Boots 4 | style 3 | `0xFC8340D7` | `0xB8CCC339` | `bootscombat_fr1_003_calf_sh_full` |
| 鞋靴 | Sneakers Shoes 32 | style 18 | `0xD0145B07` | `0x1E2F0834` | `shoessneakers_fr1_031_mid_fh_full` |
| 短裤 | Chinos Shorts 1 | — | `0x48BB6D10` | `0x44E21C90` | `shortschinos_fr1_000_slim_lw_high_full` |
| 短裤 | Hotpants Shorts 2 | style 1 | `0x68650993` | `0x44E21C90` | `shortshotpants_fr1_001_slim_mw_high_full` |
| 短裤 | Jean Shorts 10 | style 9 | `0xC05E42C8` | `0x0CA9532A` | `shortsjeans_fr1_009_disheveled_mw_high_full` |
| 短裤 | Jean Shorts 12 | style 8 | `0x7CDA8A8C` | `0x3B8F741E` | `shortsjeans_fr1_011_disheveled_mw_high_full` |
| 短裤 | Jean Shorts 12 | style 11 | `0x25A82663` | `0x3B8F741E` | `shortsjeans_fr1_011_disheveled_mw_high_full` |
| 短裤 | Jean Shorts 19 | style 2 | `0xC679FDE8` | `0x44E21C90` | `shortsjeans_fr1_018_slim_hw_high_full` |
| T 恤 / 上衣 | Casual Tank Top 5 | style 1 | `0x2ED3B3E7` | `0x44E21C90` | `tanktopcasual_fr1_004_regular_un_full` |
| T 恤 / 上衣 | Casual Tank Top 5 | style 4 | `0x1BDF4D8D` | `0xD3D1DBA2` | `tanktopcasual_fr1_004_regular_un_full` |
| T 恤 / 上衣 | Casual Tank Top 11 | style 3 | `0x84E46B10` | `0x44E21C90` | `tanktopcasual_fr1_010_loose_un_full` |
| T 恤 / 上衣 | Casual Tank Top 15 | style 4 | `0x973F40D3` | `0xFB4BEE45` | `tanktopcasual_fr1_014_slim_tu_full` |
| T 恤 / 上衣 | Sports Tank Top 2 | — | `0xE22FAF09` | `0x44E21C90` | `tanktopsports_fr1_001_regular_un_full` |

#### Nicole 所用模型池

模型：`s_f_x_pg_stripclubdancers_00`；直接列名的源记录：**74 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 比基尼下装 / 紧身裤 | G-String Underwear 1 | style 1 | `0x25BDFDF7` | `0x44E21C90` | `cs_monalisa_undiesgstring_fr1_000_regular_hw_full` |
| 比基尼下装 / 紧身裤 | G-String Underwear 1 | style 2 | `0xBF9B7BEB` | `0x44E21C90` | `undiesgstring_fr1_000_compression_lw_full` |
| 比基尼下装 / 紧身裤 | G-String Underwear 6 | style 2 | `0x191C995C` | `0x44E21C90` | `undiesgstring_fr1_005_slim_hw_full` |
| 比基尼下装 / 紧身裤 | Thong Underwear 5 | — | `0xBD1AB9A6` | `0x44E21C90` | `undiesthong_fr1_004_slim_hw_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 4 | `0xEA47C581` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 7 | `0x86FF6CBB` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 11 | `0x0DC37123` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 15 | `0xA4894315` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 11 | style 3 | `0xA33C7A9E` | `0x44E21C90` | `brabikini_fr1_010_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 17 | style 5 | `0xB00806BD` | `0x44E21C90` | `brabikini_fr1_016_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 18 | style 1 | `0x9516C2F5` | `0x44E21C90` | `brabikini_fr1_017_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 18 | style 2 | `0xC0DE8970` | `0x44E21C90` | `brabikini_fr1_017_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Strapless Bra 1 | style 3 | `0xD14C7119` | `0x3A6B3B19` | `brastrapless_fr1_000_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Strapless Bra 1 | style 4 | `0xD14C7119` | `0xCCD4C5C9` | `brastrapless_fr1_000_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Triangle Bra 2 | style 1 | `0x6BFA5D83` | `0x3A6B3B19` | `bratriangle_fr1_001_small_ws00_alt_00` |
| 胸衣 / 比基尼上衣 | Triangle Bra 2 | style 3 | `0x6BFA5D83` | `0x44E21C90` | `bratriangle_fr1_001_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Triangle Bra 2 | style 8 | `0x6BFA5D83` | `0xCCD4C5C9` | `bratriangle_fr1_001_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Triangle Bra 2 | style 9 | `0x6BFA5D83` | `0xD80395A6` | `bratriangle_fr1_001_small_ws00_full` |
| 连衣裙 / 连体装 | Mini Dress 12 | style 1 | `0xA76129C8` | `0xA10A5B31` | `dressmini_fr1_011_slim_high_alt_00` |
| 连衣裙 / 连体装 | Mini Dress 12 | style 2 | `0xA76129C8` | `0x44E21C90` | `dressmini_fr1_011_slim_high_full` |
| 项链 | Choker Necklace 1 | style 1 | `0x162805A4` | `0x44E21C90` | `necklacechoker_fr1_000_regular_ws00_full` |
| 项链 | Choker Necklace 1 | style 2 | `0x478A0965` | `0x44E21C90` | `necklacechoker_fr1_000_regular_ws00_full` |
| 项链 | Choker Necklace 2 | style 1 | `0x31BFE1EA` | `0x44E21C90` | `necklacechoker_fr1_001_regular_ws00_full` |
| 项链 | Choker Necklace 2 | style 2 | `0x754F2349` | `0x44E21C90` | `necklacechoker_fr1_001_regular_ws00_full` |
| 项链 | Woven Necklace 4 | style 1 | `0x6C324DC6` | `0x44E21C90` | `necklacewoven_fr1_003_regular_ws00_full` |
| 项链 | Woven Necklace 4 | style 2 | `0xC3ECE035` | `0x44E21C90` | `necklacewoven_fr1_003_regular_ws00_full` |
| 其他 | Tape Pasties 1 | — | `0xA26149EB` | `0x44E21C90` | `tapepasties_fr1_000_chest_ws01_full` |
| 其他 | Tape Pasties 3 | style 1 | `0x96B4B292` | `0x44E21C90` | `tapepasties_fr1_002_chest_ws01_full` |
| 其他 | Tape Pasties 3 | style 2 | `0xFE941CCF` | `0x44E21C90` | `tapepasties_fr1_002_chest_ws01_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 1 | `0xD76D4A13` | `0x44E21C90` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 4 | `0xD76D4A13` | `0x0AF35604` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 5 | `0xD76D4A13` | `0x0FBCDF8B` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 6 | `0xD76D4A13` | `0x4AE61B28` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 7 | `0xD76D4A13` | `0x7B98FC8D` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 8 | `0xD76D4A13` | `0x9DBBFB97` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 9 | `0xD76D4A13` | `0xAF819F22` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 10 | `0xD76D4A13` | `0xC259C4D2` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 11 | `0xD76D4A13` | `0xD42FE87E` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 12 | `0xD76D4A13` | `0xE6DF8DDD` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 13 | `0xD76D4A13` | `0xF94AB2B3` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 1 | style 14 | `0xD76D4A13` | `0xFD873B20` | `piercingsmulti_fr1_000_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 12 | style 4 | `0x0FE8D022` | `0x7B98FC8D` | `piercingsmulti_fr1_011_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 12 | style 7 | `0x04E93B3B` | `0x0FBCDF8B` | `piercingsmulti_fr1_011_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 13 | style 7 | `0xE2BC39D1` | `0x0AF35604` | `piercingsmulti_fr1_012_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 19 | style 7 | `0x33648DF7` | `0x0FBCDF8B` | `piercingsmulti_fr1_018_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 20 | style 7 | `0xE8A6AAA0` | `0x0AF35604` | `piercingsmulti_fr1_019_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 20 | style 8 | `0xE8A6AAA0` | `0xD42FE87E` | `piercingsmulti_fr1_019_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 22 | style 1 | `0x217796E1` | `0x44E21C90` | `piercingsmulti_fr1_021_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 22 | style 2 | `0x217796E1` | `0x0AF35604` | `piercingsmulti_fr1_021_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 22 | style 3 | `0x217796E1` | `0x0FBCDF8B` | `piercingsmulti_fr1_021_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 22 | style 4 | `0x217796E1` | `0xD42FE87E` | `piercingsmulti_fr1_021_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 22 | style 5 | `0x217796E1` | `0xFD873B20` | `piercingsmulti_fr1_021_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 22 | style 6 | `0x217796E1` | `0x9DBBFB97` | `piercingsmulti_fr1_021_combo_c_ws00_full` |
| 鞋靴 | Long Boots 2 | style 1 | `0x49DB3E69` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 2 | `0xF7C8CD2E` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 3 | `0xF9642950` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 4 | `0x56DD0C59` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 5 | `0x7824761E` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 2 | `0xEE231CC2` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 4 | `0xFC0A410F` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 5 | `0x118FDC27` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 6 | `0x966C0B0F` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 10 | `0xB8D3BAF2` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 11 | `0x304396BE` | `0x6FA34840` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 15 | style 1 | `0x0CE0D1E8` | `0x44E21C90` | `shoescourts_fr1_014_low_sh_full` |
| 鞋靴 | Courts Shoes 15 | style 2 | `0x8A106238` | `0x44E21C90` | `shoescourts_fr1_014_low_sh_full` |
| 鞋靴 | Courts Shoes 15 | style 4 | `0x0CE0D1E8` | `0x6FA34840` | `shoescourts_fr1_014_low_sh_full` |
| 鞋靴 | Courts Shoes 15 | style 5 | `0x0CE0D1E8` | `0xB8CCC339` | `shoescourts_fr1_014_low_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 1 | `0xF95519DB` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 2 | `0xD4216AAC` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 3 | `0xBDE5CD04` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 6 | `0xE45CFFC2` | `0xB8CCC339` | `shoescourts_fr1_021_slider_sh_full` |
| T 恤 / 上衣 | Tights Base Layer Top 3 | style 1 | `0x50E27A8B` | `0x44E21C90` | `basetopstights_fr1_002_compression_cc_un_non_full` |
| T 恤 / 上衣 | Tights Base Layer Top 3 | style 2 | `0xEA1B3FDF` | `0x44E21C90` | `basetopstights_fr1_002_compression_cc_un_non_full` |


### NINE1NINE

#### Serena 所用模型池

模型：`s_f_y_aa_dancernine1ninecuban_00`；直接列名的源记录：**23 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 比基尼下装 / 紧身裤 | G-String Underwear 2 | — | `0xDEFF5243` | `0x44E21C90` | `undiesgstring_fr1_001_slim_mw_full` |
| 比基尼下装 / 紧身裤 | Swimming Underwear 9 | — | `0x788895D6` | `0x44E21C90` | `undiesswimming_fr1_008_compression_hw_full` |
| 比基尼下装 / 紧身裤 | Swimming Underwear 10 | — | `0x05DCD1EE` | `0x44E21C90` | `undiesswimming_fr1_009_compression_hw_full` |
| 胸衣 / 比基尼上衣 | Balcony Bra 4 | style 1 | `0x0CAEA199` | `0x44E21C90` | `brabalcony_fr1_003_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 3 | `0xDF809980` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 7 | `0x86FF6CBB` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 9 | `0x90184550` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 12 | `0x70490878` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 连衣裙 / 连体装 | Mini Dress 12 | style 1 | `0xA76129C8` | `0xA10A5B31` | `dressmini_fr1_011_slim_high_alt_00` |
| 连衣裙 / 连体装 | Mini Dress 12 | style 2 | `0xA76129C8` | `0x44E21C90` | `dressmini_fr1_011_slim_high_full` |
| 其他 | Tape Pasties 3 | style 1 | `0x96B4B292` | `0x44E21C90` | `tapepasties_fr1_002_chest_ws01_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 20 | style 1 | `0xE8A6AAA0` | `0x44E21C90` | `piercingsmulti_fr1_019_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 20 | style 6 | `0xAAF50640` | `0xC259C4D2` | `piercingsmulti_fr1_019_combo_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Multi Piercing 20 | style 9 | `0xE8A6AAA0` | `0xAF819F22` | `piercingsmulti_fr1_019_combo_c_ws00_full` |
| 鞋靴 | Long Boots 2 | style 1 | `0x49DB3E69` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 3 | `0xF9642950` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 2 | `0xEE231CC2` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 3 | `0xD45527F9` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 6 | `0x966C0B0F` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 15 | style 1 | `0x0CE0D1E8` | `0x44E21C90` | `shoescourts_fr1_014_low_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 1 | `0xF95519DB` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 2 | `0xD4216AAC` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 6 | `0xE45CFFC2` | `0xB8CCC339` | `shoescourts_fr1_021_slider_sh_full` |

#### 通用舞者模型（未关联 VISF 人物）

模型：`s_f_y_aa_dancernine1nine_00`；直接列名的源记录：**22 条**。

| 类别 | Kerosene 名称 | variant | item | pack | drawable_full |
|---|---|---|---|---|---|
| 胸衣 / 比基尼上衣 | Balcony Bra 4 | style 1 | `0x0CAEA199` | `0x44E21C90` | `brabalcony_fr1_003_regular_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 3 | style 9 | `0x90184550` | `0x44E21C90` | `brabikini_fr1_002_small_ws00_full` |
| 胸衣 / 比基尼上衣 | Bikini Bra 17 | style 2 | `0x39324880` | `0x44E21C90` | `brabikini_fr1_016_regular_ws00_full` |
| 项链 | Pendant Necklace 37 | style 1 | `0x64916B86` | `0x44E21C90` | `necklacependant_fr1_036_small_ws00_full` |
| 长裤 | Tights Base Layer Bottoms 2 | — | `0x691C4D61` | `0x44E21C90` | `basebottomstights_fr1_001_stockings_mw_long_full` |
| 穿刺饰品 / 耳饰 | Hoop Piercing 4 | style 1 | `0x692AF878` | `0x44E21C90` | `piercingshoop_fr1_003_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Hoop Piercing 4 | style 2 | `0x692AF878` | `0x6FA34840` | `piercingshoop_fr1_003_ear_c_ws00_full` |
| 穿刺饰品 / 耳饰 | Hoop Piercing 4 | style 3 | `0x692AF878` | `0xB8CCC339` | `piercingshoop_fr1_003_ear_c_ws00_full` |
| 鞋靴 | Long Boots 2 | style 1 | `0x49DB3E69` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Long Boots 2 | style 2 | `0xF7C8CD2E` | `0x44E21C90` | `bootslong_fr1_001_thigh_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 2 | `0xEE231CC2` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 3 | `0xD45527F9` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 4 | `0xFC0A410F` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 7 | `0x724E2AE6` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 8 | `0x870D8BF8` | `0x44E21C90` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 11 | `0x304396BE` | `0x6FA34840` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 14 | style 12 | `0xF9C41D9E` | `0xB8CCC339` | `shoescourts_fr1_013_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 1 | `0xF95519DB` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 2 | `0xD4216AAC` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 3 | `0xBDE5CD04` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 4 | `0x9C9CCA53` | `0x44E21C90` | `shoescourts_fr1_021_slider_sh_full` |
| 鞋靴 | Courts Shoes 22 | style 6 | `0xE45CFFC2` | `0xB8CCC339` | `shoescourts_fr1_021_slider_sh_full` |
<!-- END GENERATED MODEL TABLES -->
