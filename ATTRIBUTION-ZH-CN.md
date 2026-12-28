# 署名与第三方许可

[简体中文](ATTRIBUTION-ZH-CN.md) | English

## 上游项目

| 项目 | 作者 / 维护者 | 来源 | 版本 | 许可证 |
|---|---|---|---|---|
| slot | Brandon T. Kowalski | https://github.com/slot-cfw/slot | v1.16.x 基线 | GPL-3.0-or-later |
| Slot Lite R31 中文版 | B 站 `仲冬临沧November`（[BV1hNCtzREEL](https://www.bilibili.com/video/BV1hNCtzREEL)） | `源码.zip` 与 `Slot-Lite-4x3-640x480.zip`，2026-12-11；2026-12-27 授权再分发 | Slot 1.9.0-R31 | GPL-3.0-or-later + 上游字体许可 |
| KNULLI | KNULLI CFW 团队 | https://github.com/knulli-cfw/knulli-linux | `20260511`（`knulli-a133-powkiddy-v90s-scarab-20260511.img.gz`） | GPL-3.0-or-later（仅引用，未打包） |
| mGBA | endrift | https://github.com/mgba-emu/mgba | 由上游内置 | MPL-2.0 |
| gpSP | Exophase / 上游集成 | — | 由上游内置 | GPL-2.0-or-later |
| FCEUmm / Snes9x / libretro | Libretro 贡献者 | https://github.com/libretro | 由上游内置 | GPL-2.0-or-later |
| Cart Studio / 素材库 | slot-cfw | https://studio.slot-cfw.fyi 、https://art.slot-cfw.fyi | 仅在线查询 | 上游条款 |
| 中文字体 | 各字体原作者 | 随 Slot Lite R31 分发 | 见上游 `System/licenses/` | OFL / 上游字体许可 |

## 本适配工作

- V90S 键码（`SLOT_KEYMAP=v90s`）、开机 logo 防损坏、ES/ROM 共享、启动器、看门狗、中英双语表、英文翻译与文档：**Mr8rock**（https://github.com/Mr8rock/v90s-slot-lite-overlay ）

## 商标声明

Powkiddy、KNULLI、slot、Nintendo、Game Boy、Game Boy Color、Game Boy Advance、Anbernic 及全部游戏名称均为各自权利人的商标。本仓库不含任何商标图形或版权封面。

## DTB 事实引用

`docs/HARDWARE-V90S-ZH-CN.md` 与 `patches/` 中的 V90S 键码来自 KNULLI V90S DTB `/adc_joystick` 节点 `linux,code` 的公开事实观测，未复制上游内核源代码。
