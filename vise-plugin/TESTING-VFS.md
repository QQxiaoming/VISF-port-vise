# VISE 纹理覆盖无损测试

## 目的与状态

验证两份 `.ttpf` 的补丁副本能否通过 VISE VFS 的 `mods/g/` 加载，同时保持游戏原始文件不变。
2026-12-17 用户反馈已在游戏中实测确认两份纹理库的 `mods/g/` 重定向正常。
此次反馈未提供具体测试版本、日志或两项视觉效果的详细结果；其他游戏内功能仍需分别验证。

## 当前方案与限制

目前 VISE 版继续由用户从原版游戏文件生成两份完整的纹理库补丁副本，
通过 `mods/g/` 重定向加载，不修改游戏原文件。这是当前已验证重定向可用的方案，
不是声称其他方案不可能实现。

- 这两份 `.ttpf` 是 RDS5/ETPF 纹理库；VISE 的 `mods/stream/<模组名>/`
  面向独立流送资源。尚未证明库内纹理可以直接转成或映射到可用的流送资源，
  不能仅移动文件或修改扩展名就替代当前方案。
- VISE 的动态图片接口适用于手机图标等界面图片，但图片槽总数为 16，无法直接
  同时容纳 VISF 的 52 张 UI 图片；角色纹理能否使用此接口也尚未验证。
- `mods/g/` 以完整路径替换文件，不会自动合并其他模组对同一纹理库的修改。
  安装时遇到同名文件应停止覆盖，卸载时也须确认文件归属。

依据 VISE 的 [VFS 指南](https://github.com/letilav0/VISE/blob/6f359b376706222300a758f69dd1b8b9cd391483/docs/vfs-modding-guide.md)
和[图片接口文档](https://github.com/letilav0/VISE/blob/6f359b376706222300a758f69dd1b8b9cd391483/docs/ui/pictures.md)；
是否存在适合 VISF 的其他加载或合并机制仍需进一步研究和游戏内验证。

## 静态分析结果

对 `early_xmas.rar` 内的 `game_scarlett_master.exe`（SHA-256
`e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993`）
进行静态分析，地址均为相对映像基址的 RVA：

- `0x00968480` 的入口字节与 VISE VFS 的 `fiDevice::GetDevice` Hook 签名一致；
  原函数在 `0x0096860C` 比较 `g:`，在 `0x0096866A` 初始化并返回
  DirectStorage 文件设备。
- `0x01D4C87A` 将该 DirectStorage 设备直接传给 `0x028CB210`；
  后者只在传入设备为空时才调用 `GetDevice`（`0x028CB269`）。因此不能
  假定所有使用该设备的路径都会经过 VISE 的 `GetDevice` Hook。
- VISE 的路径索引确实将 `mods/g/data/...` 映射为 `g:/data/...`，
  但仅当游戏实际以匹配的完整路径调用被 Hook 的入口时才能命中。命中时
  VISE 使用 `fiDeviceLocal` 包装设备，并非原来的 DirectStorage 设备；
  对纹理库的读取行为是否等价尚未证明。
- LARP 的 DirectStorage `open_file` 调用其自身的 `CreateFileW` 路径转换，
  不是调用游戏的 `fiDevice::GetDevice`。
- 两份纹理库均以 `RDS5` 开头。EXE 的 `0x028C8BE0` 会调用 DirectStorage
  factory 打开路径，再将结果传给 `0x00F435F0`，后者读取并识别 `RDS5`
  文件头。这证明存在 DirectStorage 的 RDS5 读取路径，但尚未证明这两个
  特定纹理库一定通过该调用点。

EXE 中未找到这两个 `.ttpf` 文件名或扩展名的明文；提供 EXE 的压缩包不含
资源清单。因此仅凭以上静态证据不能确定这两个纹理库具体走哪条读取链，也不能证明
`mods/g/` 可用、加载时机足够早，或游戏效果与原版一致。用户后续已实测确认两份
纹理库的 `mods/g/` 重定向正常，但具体读取链仍未确定。

## 副本补丁离线验证

使用提供的两份纹理库副本运行两个工具的 `--patch-copy`，输出到独立目录：

- 工具检查输出均为 `Patched`；补丁前后输入副本的 SHA-256 不变。
- 逐块比较 RDS5 数据：Mandy 的 21,986 块中只有 3 块变化，分别为
  3403、3404、3405；Pester 的 11,912 块中有 52 块变化。其余数据块和
  文件尾部相同；块表中的偏移和补丁元数据会随补丁变化。

这项离线比较验证了副本生成和数据差异，单凭它不能证明重定向或游戏内效果；
实际重定向状态见上方用户实测反馈。

## 安装 VISE 覆盖副本

测试需要 Windows、游戏 `1.0.2.1`、VISE runner 和 `plugins\vise-vfs.asi`。
测试前退出游戏和 runner，确保便携包所在 NTFS 磁盘有至少约 1.8 GB 可用空间。
从 GitHub Actions 下载 `VISF-VISE-Portable` artifact，解压到独立目录并运行
`Generate-VISF-Textures.exe`，依次选择游戏目录和解压后的便携包目录。
生成器只接受补丁工具可识别的 stock 输入；如果输出 `mods` 已存在，不会覆盖。
它会生成并验证两份副本、核对源文件哈希，将文件放到便携包的 `mods` 内：
`mods\g\data\ttdb\peds\ttdb_peds_1_3.ttpf` 和
`mods\g\data\ttdb\ui\ttdb_ui.ttpf`。

随后将便携包的 `plugins` 和 `mods` 合并复制到 VISE runner 目录。如果
`vise-vfs.ini` 使用自定义 `mods_dir`，将生成的 `mods` 内容复制到该目录。
复制时不要覆盖现有同名文件，需先确认其他模组是否使用同一纹理库。目标路径为：
`<mods_dir>\g\data\ttdb\peds\ttdb_peds_1_3.ttpf` 和
`<mods_dir>\g\data\ttdb\ui\ttdb_ui.ttpf`。**不要对 VISE 游戏目录运行 patcher
的 `--patch` 或图形界面原地修改操作。**

## 游戏内验证

1. 启动游戏，确认 VISE VFS 启用并成功加载；如果原始资源已缓存，重启游戏后再测。
2. 进入相关场景和手机页面，分别记录两项视觉效果是否出现，并留意读取错误或崩溃。
3. 退出游戏，打开 runner 目录中的 `vise.log`，查找 `vise-vfs`、`ttdb`、
   `redirect`、`skipped` 和 `failed`。

4. 记录两项效果、重定向命中日志、任何错误以及使用的 VISE 版本。分享日志前可移除
   私人路径；无需上传原始游戏文件。

`redirect` 命中只能说明路径被重定向，仍需确认游戏内效果正常；没有命中也不一定
证明 VFS 完全不支持：可能是映射路径不同、插件加载过晚、日志设置或其他读取路径。
不要仅凭副本生成成功就宣布适配完成。

## 卸载覆盖副本

关闭游戏和 runner 后，在实际的 VFS `mods_dir` 下检查上述两个文件，将其与保留的
生成副本比较，确认属于 VISF 且未被其他模组替换或共用后再删除。不要删除整个
`mods` 目录、游戏原始纹理或其他模组文件。插件和动画包按 README 卸载。
