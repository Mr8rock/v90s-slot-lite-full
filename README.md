# Slot Lite R31 V90S Full Source Repository

English | [简体中文](README-ZH-CN.md)

**Version v0.2.1** ｜ Authorization date **2026-12-27** ｜ Adaptation credit **Mr8rock** ｜ License **GPL-3.0-or-later**

This repository combines the authorised **Slot Lite R31 Chinese edition source**,
V90S board adaptation, a separate English edition source tree with a 778-entry
bilingual string table, and supporting scripts and documentation, targeting the
official **KNULLI V90S firmware (20260511)**.

## What's new in v0.2 (2026-12-28)

- Boot-logo corruption fix: LF-normalised `boot-custom.sh`, `fsck.fat` recovery, logo alignment
- ES path persistence via `/userdata/system/configs/emulationstation/es_systems.cfg` override
- Blue/white framebuffer Ports TUI (menu-select = confirm, visual progress/result feedback, no key-reading dependency)
- MENU button (`BTN_MODE`) -> one-key Slot Lite launch, only when ES is idle
- Volume & timezone sync between Slot and KNULLI ES (`Asia/Shanghai`, `v90s-sync-volume.sh`)
- Whitelist cleaner preserving `emulators/`, `tools/`, `ports/`; English UI & About/barcode polish; English cheat descriptions

## Background

I'm an open-source handheld enthusiast. On my Anbernic RG SP I installed `slot`
and fell for its clean, Game Boy-focused shelf UI. I later bought a second-hand Powkiddy
V90S — a much less common device with few firmware options, especially in China.
KNULLI ("Firefly") runs well on it, but lacks that instant-shelf simplicity; stock
`slot` is built for BaseOS and does not support V90S.

I first tried combining upstream `slot` with KNULLI, but hit Chinese-localisation
problems. That led me to **Slot Lite**, the Chinese edition by Bilibili creator
`仲冬临沧November`. It keeps slot's clean style while adding Chinese UI, FC/SFC,
save sync and more — and the author was happy to share the source. On
**2026-12-27** he authorised me to publish and redistribute it, so I built the
V90S board adaptation on top of Slot Lite.

The adaptation was not easy: V90S has real hardware quirks (no lid/Hall sensor,
no 3.5 mm jack, ADC gamepad codes differing from BaseOS), and it took many
iterations to stabilise. The goal is to play GBA / GBC / GB / FC / SFC in slot's
clean style while still being able to drop back into KNULLI for everything else,
sharing a single copy of ROMs across both systems and generating ES `gamelist.xml`
automatically. I spent about two days on these details; there may still be issues
I haven't found.

I prepared both Chinese and English ready-to-deploy packages. I hear V90S actually
sells more outside China, so I'd love feedback from users worldwide to help polish
this adaptation.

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

> **Single-card setup:** this firmware runs entirely from one TF card in **TF1** — KNULLI, Slot Lite, ROMs and labels all live on the same card. No second card (TF2) is required.
