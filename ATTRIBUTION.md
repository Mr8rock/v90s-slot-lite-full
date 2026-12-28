# Attribution & Third-Party Licenses

English | [简体中文](ATTRIBUTION-ZH-CN.md)

## Upstream Projects

| Project | Author / Maintainer | Source | Version | License |
|---|---|---|---|---|
| slot | Brandon T. Kowalski | https://github.com/slot-cfw/slot | v1.16.x baseline | GPL-3.0-or-later |
| Slot Lite R31 Chinese edition | Bilibili `仲冬临沧November` ([BV1hNCtzREEL](https://www.bilibili.com/video/BV1hNCtzREEL)) | `源码.zip` / `Slot-Lite-4x3-640x480.zip`, 2026-12-11; authorised redistribution 2026-12-27 | Slot 1.9.0-R31 | GPL-3.0-or-later + upstream font licenses |
| KNULLI | KNULLI CFW team | https://github.com/knulli-cfw/knulli-linux | `20260511` (`knulli-a133-powkiddy-v90s-scarab-20260511.img.gz`) | GPL-3.0-or-later (referenced, not bundled) |
| mGBA | endrift | https://github.com/mgba-emu/mgba | bundled by upstream | MPL-2.0 |
| gpSP | Exophase / upstream integration | — | bundled by upstream | GPL-2.0-or-later |
| FCEUmm / Snes9x / libretro | Libretro contributors | https://github.com/libretro | bundled by upstream | GPL-2.0-or-later |
| Cart Studio / art library | slot-cfw | https://studio.slot-cfw.fyi , https://art.slot-cfw.fyi | online lookup only | upstream terms |
| CJK fonts | Original font authors | bundled in Slot Lite R31 | see upstream `System/licenses/` | OFL / upstream font licenses |

## Adaptation Work

- V90S keymap (`SLOT_KEYMAP=v90s`), boot-logo protection, ES/ROM sharing, launcher,
  watchdog, bilingual string table, English translation, documentation: **Mr8rock**
  (https://github.com/Mr8rock/v90s-slot-lite-overlay)

## Trademarks

Powkiddy, KNULLI, slot, Nintendo, Game Boy, Game Boy Color, Game Boy Advance,
Anbernic, and all game titles are trademarks of their respective owners. No
trademarked logo or cover artwork is included in this repository.

## DTB-derived Facts

V90S key codes in `docs/HARDWARE-V90S*.md` and `patches/` are factual observations
of the public `/adc_joystick` `linux,code` values in the KNULLI V90S DTB. No
upstream kernel source is copied here.
