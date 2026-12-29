# Tools

辅助开发与资源构建工具。它们不参与插件构建，按需运行。

## panim/

`.panim` 动画包编译、展开与校验工具链，说明见 [panim/README.md](panim/README.md)。

- `compile_pack.py`：把 Blender `.glb` 动画编译为 `.panim`
- `hkx_to_panim.py`：将 Skyrim OStim `.hkx` 包转换为 `.panim`
- `expand.py`、`foot_alignment.py`、`mff_alignment.py`：批量展开与接触对齐
- `audit_expansion.py`、`verify_dance_dicts.py`、`pole_grip_from_rpf.py`：审计与校验
- `rigs/`：骨骼绑定与重定向预设数据

## packs/

批量构建动画包：

- `build_lucia_packs.py`：构建 Lucia 系列包
- `build_furniture_packs.py`：构建家具锚点包

默认输出到仓库的 `assets/packs/`。外部 Skyrim 归档与骨骼目录通过 `--skyrim-packs` / `--skyrim-rigs` 或环境变量 `VISF_SKYRIM_PACKS` / `VISF_SKYRIM_RIGS` 指定。

## 运行环境

- Python 3.10+
- `numpy`（审计/对齐脚本）
- `Pillow`（`audit_expansion.py` 生成预览图）

示例：

```powershell
python tools\panim\compile_pack.py --glb my_position.glb --out assets\packs\my_pack\stage1.panim --fps 30
python tools\panim\verify_dance_dicts.py --names <names.txt>
```
