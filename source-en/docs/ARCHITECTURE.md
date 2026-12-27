# 架构决策

## 为什么是「KNULLI 底座 + Slot Lite 前端」

V90S（A133 Plus）社区固件极少：原厂 V90S-V1.6-MOD 是 Batocera/KNULLI 拼接包且
env 残留 NAND 启动配置（`sunxi_flash read`），TF 卡启动必然卡 logo；PlumOS 简陋。
KNULLI 官方 20260511 Scarab 有 `powkiddy-v90s` 专属构建，A133 Plus + PowerVR GE8300 +
640×480 4:3 + 并排四肩键 + 震动 + 翻盖 + 双 TF 全部现成适配。

Slot 官方只支持 H700（设备枚举仅 `H700`，发布包仅 `slot-vX-h700.zip`），
没有 A133 BaseOS。但 slot 用户态二进制是通用 aarch64，可在 KNULLI 内核上跑。

因此最合理的分层：

| 层 | 职责 | 来源 |
|---|---|---|
| boot0 / U-Boot / 内核 / 驱动 / 显示 / 电源 | 硬件抽象 | KNULLI 官方 V90S |
| 前台与游戏库 | GBA/GBC/GB 体验、中文 UI、存档、金手指 | Slot Lite R31 中文版 |
| 适配层 | 键码契约、启动链、F 盘写保护 | 本项目 |

KNULLI 从用户视角隐形，但保留 SSH、Ports、文件管理等开放性能力。

## 为什么键码是核心问题

slot 的 `code_to_btn()` 原本是 H700 BaseOS 的紧凑自定义编码，
KNULLI 的 V90S DTB 按 Linux 标准 `BTN_*` 语义上报。
两者在同一码域 `0x130–0x13c` 上仅 A/B/X 三个巧合一致，其余 8 键全错位。
详见 [HARDWARE-V90S.md](HARDWARE-V90S.md)。

解决方式是在 `evdev.rs` 增加 `Keymap::V90s`，由运行时 `SLOT_KEYMAP=v90s` 选择，
不修改上游默认行为，一份二进制两用。

## 中文方案

上游 Slot Lite R31 已编译期嵌入三套 CJK 字体：
`SlotSimplifiedChinese.otf`、`HYPixel11pxU-2.ttf`（像素风）、`FZY4JW.ttf`（方正圆体），
并提供 `translations-zh-CN.json`、拼音检索、中文金手指。
无需自行子集化字体或重编译中文资源。

## 启动链（阶段 1 待实施）

KNULLI 的 `S00bootcustom` 在启动最早期执行 `/boot/boot-custom.sh`（ES 之前）。
阶段 1 将评估用它接管前台，替代此前的 `global.bootgame` + 后台 watcher 叠加方案，
消除 ES / triggerhappy / 双进程抢 framebuffer 的干扰源。

## F 盘可靠性（阶段 2 待实施）

F 盘（boot-resource FAT32）反复损坏导致开机花屏，根因是 `S65values4boot`
在关机时 remount rw `/boot` 写回配置。阶段 2 将固化 `autoresize=false`、
预同步启动配置项，并评估 `/boot` 只读方案。
