# 上游溯源与许可证

本项目不是从零编写，而是对上游中文改版的板级适配。对外共享前必须保留以下溯源信息。

## 上游谱系

1. **slot**（BrandonKowalski / slot-cfw）
   - https://github.com/slot-cfw/slot
   - 许可：GPL-3.0-or-later（见 `LICENSE`）
   - Rust 前端、拟物美术（MarkusMaribu）、libretro 集成

2. **Slot Lite 1.9.0-R31 中文版**（2026-12-11 发布包，B 站 UP 主 `仲冬临沧November`，https://www.bilibili.com/video/BV1hNCtzREEL ）
   - 本地来源：`D:\Slot Lite\2026年12月11日更新\源码.zip` 与 `Slot-Lite-4x3-640x480.zip`
   - 包含中文 UI、CJK 字体、FC/SFC、LinkSave、联机、存档同步等
   - 内含 `UPGRADE-PROVENANCE.json`、`CHANGES-ZH-CN.md`、`R31-发布说明.md`
   - 字体许可见 `crates/slot-ui/assets/*.txt` 与 `licenses/`

3. **KNULLI Scarab 20260511（powkiddy-v90s）**
   - https://github.com/knulli-cfw/knulli-linux
   - V90S 内核、驱动、DTB 来源；本项目仅读取其 DTB 键码定义，未复制其代码

## 本项目的改动

相对 Slot Lite R31 上游的最小改动：

- `crates/slot/src/input/evdev.rs`：新增 `Keymap` 枚举与 `Keymap::V90s` 映射表，
  由 `SLOT_KEYMAP=v90s` 在运行时选择；上游默认行为完全不变
- `crates/slot/tests/evdev.rs`：新增两个键码映射回归测试
- `docs/`、`README.md`、`PROVENANCE.md`、`scripts/`：项目文档与构建适配

可审阅补丁见 `patches/`。

## 对外共享注意事项

- 保留上游 `LICENSE`、`UPGRADE-PROVENANCE.json`、`CHANGES-ZH-CN.md` 及字体许可文件
- 遵守上游 slot 的 fork 命名政策：仅做硬件约束适配时可沿用 slot 名称，
  但须明确标注非官方、不暗示与上游有关联
- 不要打包任何 ROM、BIOS、版权封面或上游预编译二进制
- 发布前确认字体子集授权范围（`SlotSimplifiedChinese.otf`、`HYPixel11pxU-2.ttf`、`FZY4JW.ttf`）
