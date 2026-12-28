# Slot Lite R31 V90S 完整源码仓库

[English](README.md) | 简体中文

**版本 v0.2.1** ｜ 授权日期 **2026-12-27** ｜ 适配与维护署名 **Mr8rock** ｜ 许可证 **GPL-3.0-or-later**

本仓库在 **KNULLI 官方 V90S 固件（20260511）**之上，整合了经中文版作者授权的 **Slot Lite R31 中文版源码**、V90S 板级适配、独立英文版源码与 778 条中英双语表，以及配套文档与脚本。

## v0.2 更新（2026-12-28）

- 开机 logo 花屏根治：`boot-custom.sh` 全 LF、`fsck.fat` 修复、三处 logo 对齐
- ES 系统路径改用 userdata 覆盖文件持久化，重启不再重置
- Ports 蓝白 framebuffer 交互界面（菜单选择即确认，显示执行/完成反馈，不依赖按键读取）
- MENU 键一键进 Slot Lite，仅在 ES 待机菜单生效
- Slot 与 KNULLI 音量、时区双向同步（`Asia/Shanghai`、`v90s-sync-volume.sh`）
- 白名单清理保留 `emulators/`、`tools/`、`ports/`；英文版 UI/About/条码优化；Cheats 描述英文化

## 项目背景

我是开源掌机爱好者，有一台 Anbernic RG SP，装了 slot 之后很喜欢它简洁、专注 Game Boy 系列的前端风格。后来我入手了一台二手的 Powkiddy V90S —— 这台机器在国内用户不多，固件选择有限。KNULLI（萤火虫）在 V90S 上运行稳定，但缺少 slot 那种「开机即货架」的干脆体验；而 slot 原生基于 BaseOS，并不支持 V90S。

我先用原版 slot 尝试与 KNULLI 结合，中文化遇到障碍，随后发现了 B 站 UP 主 `仲冬临沧November` 的 **Slot Lite** 中文版。它保留了 slot 的简洁风格，补齐了中文、FC/SFC、存档同步等功能，作者也很乐意分享源码。2026-12-27 作者授权我发布与再分发其源码，于是我在 Slot Lite 的基础上完成了 V90S 板级适配。

适配过程并不轻松：V90S 有不少先天硬件限制（无合盖传感器、无 3.5mm 耳机孔、ADC 按键键码与 BaseOS 不同等），反复试错后才稳定下来。最终目标是：用 slot 的风格玩 GBA / GBC / GB / FC / SFC，同时能随时回到 KNULLI 玩其他平台；五个平台的 ROM 在两个系统间只存一份、共享读取，并由脚本自动生成 ES 的 `gamelist.xml`。这些细节调试了大约两天，仍可能有未发现的问题。

我准备了中文版和英文版两个可直接部署的包。听说 V90S 在中国以外的销量更大，也希望全世界的朋友试用后多提意见和建议，一起把这个适配打磨好。

## 授权与署名

- 中文版作者：**`仲冬临沧November`**（[BV1hNCtzREEL](https://www.bilibili.com/video/BV1hNCtzREEL)），于 **2026-12-27** 授权 **Mr8rock** 发布其源码，条件为保留署名。
- 上游前端：[slot-cfw/slot](https://github.com/slot-cfw/slot)（GPL-3.0-or-later）。
- 上游底座：[KNULLI 20260511](https://github.com/knulli-cfw/knulli-linux/releases/tag/20260511)（仅引用，未打包镜像）。
- V90S 适配、键码补丁、英文版翻译与双语表：**Mr8rock**（https://github.com/Mr8rock/v90s-slot-lite-overlay ）。
- 详见 [AUTHORIZATION-ZH-CN.md](AUTHORIZATION-ZH-CN.md) 与 [ATTRIBUTION-ZH-CN.md](ATTRIBUTION-ZH-CN.md)。

## 目录结构

```
LICENSE                     GPL-3.0-or-later 全文
AUTHORIZATION*.md           中文版作者授权与许可兼容说明
ATTRIBUTION*.md             上游署名、版本引用与第三方许可清单
README*.md                  本说明（中 / 英）
source-cn/                  Slot Lite R31 中文版源码 + V90S 键码补丁（About 页署名 Mr8rock）
source-en/                  英文版源码（778 条双语表替换 + V90S 键码）
patches/                    V90S 键码源码/测试补丁
scripts/                    V90S 适配脚本（防花屏、启动器、看门狗、ES 共享）
src/                        单次静态进度条 C 源码
i18n/                       zh-CN.json / en-US.json / strings-bilingual.md
docs/                       中英操作手册、硬件文档、许可证边界说明
```

## 编译

需要 Rust 1.96 + `aarch64-unknown-linux-gnu` 目标与交叉链接器。

```sh
# 中文版
cd source-cn
cargo build --locked --profile device -p slot \
    --no-default-features --features device,panel-4x3 \
    --target aarch64-unknown-linux-gnu
# 英文版
cd ../source-en
cargo build --locked --profile device -p slot \
    --no-default-features --features device,panel-4x3 \
    --target aarch64-unknown-linux-gnu
```

将 `target/aarch64-unknown-linux-gnu/device/slot` 放入官方 4:3 运行包的 `System/slot`，配合 `scripts/` 中的适配脚本部署到刷好官方 KNULLI 镜像的 TF 卡。完整步骤见 `docs/MANUAL-ZH-CN.md`。

## 不包含的内容

本仓库**不含**任何 ROM、BIOS、个人存档、个人封面、贴纸图片、商标 logo 或 KNULLI 固件镜像；也不含上游预编译二进制与字体资源（请从各自官方渠道获取）。详见 `docs/COPYING-POLICY-ZH-CN.md`。

> **单卡模式：** 本固件全部运行在 **TF1 的一张 TF 卡**上 —— KNULLI 系统、Slot Lite、ROM 与封面都在同一张卡里，**不需要第二张卡（TF2）**。
