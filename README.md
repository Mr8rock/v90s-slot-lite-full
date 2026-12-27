# Slot Lite R31 V90S Full Source Repository

English | [简体中文](README-ZH-CN.md)

**Version v0.1** ｜ Authorization date **2026-12-27** ｜ Adaptation credit **Mr8rock** ｜ License **GPL-3.0-or-later**

This repository combines the authorised **Slot Lite R31 Chinese edition source**,
V90S board adaptation, a separate English edition source tree with a 778-entry
bilingual string table, and supporting scripts and documentation, targeting the
official **KNULLI V90S firmware (20260511)**.

## Authorization & Credits

- Chinese edition creator: **`仲冬临沧November`** ([BV1hNCtzREEL](https://www.bilibili.com/video/BV1hNCtzREEL)),
  who on **2026-12-27** authorised **Mr8rock** to publish the source with credit preserved.
- Upstream frontend: [slot-cfw/slot](https://github.com/slot-cfw/slot) (GPL-3.0-or-later).
- Upstream base: [KNULLI 20260511](https://github.com/knulli-cfw/knulli-linux/releases/tag/20260511) (referenced only; image not bundled).
- V90S adaptation, keymap patch, English translation and bilingual table: **Mr8rock**
  (https://github.com/Mr8rock/v90s-slot-lite-overlay).
- See [AUTHORIZATION.md](AUTHORIZATION.md) and [ATTRIBUTION.md](ATTRIBUTION.md).

## Layout

```
LICENSE                     GPL-3.0-or-later full text
AUTHORIZATION*.md           Chinese author's permission & license compatibility
ATTRIBUTION*.md             Upstream credits, versions & third-party licenses
README*.md                  This document (EN / ZH-CN)
source-cn/                  Slot Lite R31 Chinese source + V90S keymap (About credit: Mr8rock)
source-en/                  English source tree (778-entry table applied + V90S keymap)
patches/                    V90S keymap source & test patches
scripts/                    V90S adaptation scripts (boot, launcher, watchdog, ES sharing)
src/                        One-shot static progress bar C source
i18n/                       zh-CN.json / en-US.json / strings-bilingual.md
docs/                       Bilingual manuals, hardware notes, license policy
```

## Building

Requires Rust 1.96 with the `aarch64-unknown-linux-gnu` target and a cross-linker.

```sh
# Chinese edition
cd source-cn
cargo build --locked --profile device -p slot \
    --no-default-features --features device,panel-4x3 \
    --target aarch64-unknown-linux-gnu
# English edition
cd ../source-en
cargo build --locked --profile device -p slot \
    --no-default-features --features device,panel-4x3 \
    --target aarch64-unknown-linux-gnu
```

Place the resulting `slot` into `System/slot` of the official 4:3 runtime package
and deploy with the scripts in `scripts/` onto a card flashed with the official
KNULLI image. See `docs/MANUAL.md` for the full procedure.

## Excluded Content

This repository contains **no ROMs, BIOSes, personal saves, personal cover art,
cartridge labels, trademarked logos or KNULLI firmware images**, and no upstream
prebuilt binaries or fonts (obtain those from their official sources).
See `docs/COPYING-POLICY.md`.
