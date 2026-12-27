# Slot Lite R31 V90S 完整源码仓库

[English](README.md) | 简体中文

**版本 v0.1** ｜ 授权日期 **2026-12-27** ｜ 适配与维护署名 **Mr8rock** ｜ 许可证 **GPL-3.0-or-later**

本仓库在 **KNULLI 官方 V90S 固件（20260511）**之上，整合了经中文版作者授权的 **Slot Lite R31 中文版源码**、V90S 板级适配、独立英文版源码与 778 条中英双语表，以及配套文档与脚本。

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
