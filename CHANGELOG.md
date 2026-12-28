# Changelog

## v0.2.1 (2026-12-28)

- Fixed the `Boot into Slot Lite / KNULLI ES by Default` Ports entries (stray `$` made `$CFG` empty); added `v90s-set-boot-target.sh` with direct + atomic write, readback check and failure diagnostics.
- Fixed MENU key only working once: debounce moved after idle check, `v90s-ensure-triggers.sh` covering all triggerhappy config variants, `thd` re-ensured on Slot exit.
- Documented the **single-card setup** (one TF card in TF1, no second card) across README, MANUAL and HARDWARE docs in both languages.
- Normalised remaining helper scripts to LF.

## v0.2 (2026-12-28)

Consolidated fix release after full on-device testing, covering both Chinese and
English source trees, runtime packages and adaptation scripts. All changes are
mirrored across both editions. Adaptation credit: **Mr8rock**.

### 1. Boot Stability & Logo Corruption

- **Root cause of corrupted boot logo**: `G:\boot-custom.sh` had CRLF endings, so
  `#!/bin/sh\r` failed to execute and the `S65values4boot` bind mount never took
  effect. Every reboot rewrote `/boot/knulli-boot.conf` and corrupted
  `bootlogo.bmp` on FAT32. All `.sh` files are now LF and deployment scripts
  enforce LF normalisation.
- Repaired the damaged FAT32 cluster chains with `fsck.fat`, restored the official
  logo from `bootlogo.baseos.bmp`, and aligned all three copies to the same MD5
  (`0f845bb5...`).
- Added `fix-boot.sh` for one-shot on-device recovery; persisted both the
  `S65values4boot` guard and triggerhappy bindings in `boot-custom.sh`.
- `slot-bootgame.sh` now syncs system volume before launch and restores ES volume
  on exit.

### 2. ES Path Persistence & Gamelists

- Replaced direct `/etc/emulationstation/es_systems.cfg` edits with the userdata
  override `/userdata/system/configs/emulationstation/es_systems.cfg`, keeping all
  5 systems (GBA/GBC/GB/FC/SFC) pointed at `/userdata/slot/Games/*` across reboots.
- Added `v90s-es-paths.py` with `slot` / `es` bidirectional switching and gamelist
  rebuild: `slot` mode links artwork from
  `/userdata/slot/Labels/<PLATFORM>/<stem>.png` (1453 games / 1453 covers);
  `es` mode restores paths to `/userdata/roms/*`.
- `gen_gamelists.py` uses absolute Labels paths plus atomic temp-file replacement.
- `patch_es_paths.py` now fixes all 5 systems (previously only nes/snes; gba/gbc/gb
  still pointed at `/userdata/roms/*`).

### 3. Blue/White Framebuffer Ports TUI

- Added `v90s-fbui.py`: PIL drawing directly onto `/dev/fb0` via `mmap` with
  `FBIOGET_VSCREENINFO`-derived dual-buffer size (this fbdev rejects `write(2)`).
- Because ES grabs evdev while a Ports script runs, A/B keys cannot be read
  reliably from script space. Menu selection is now the confirmation, and scripts
  only display blue/white `Executing...` / progress / `Done` / `Failed` feedback
  pages — zero key dependency, no hangs.
- `Launch Slot Lite` uses a dedicated `enter` command showing only an "Entering
  Slot Lite" blue splash, with no unrelated text.
- All 5 Ports entries ship English names and right-hand descriptions: Launch Slot
  Lite / Boot into Slot Lite by Default / Boot into KNULLI ES by Default / Refresh
  Gamelists / Restore ES ROM Paths.
- Retained helper scripts `v90s-tui.sh`, `v90s-tui-a.sh`, `v90s-tui-b.sh`,
  `v90s-tui-answer.sh` and triggerhappy bridge rules.

### 4. MENU Key, Volume & Timezone Sync

- `BTN_MODE` (MENU) bound to `v90s-menu-key.sh`: one-key Slot Lite launch **only**
  when ES is idle in its menu; detects frozen ES and emulator processes so
  gameplay is never disturbed; 5-second debounce prevents repeats on exit.
  Binding persisted in `boot-custom.sh`.
- **Bidirectional volume sync**: added `v90s-sync-volume.sh` using `knulli.conf`'s
  `audio.volume` as the single source of truth. It calls
  `pactl suspend-sink @DEFAULT_SINK@ 0` first (PipeWire silently ignores volume
  writes while suspended), then writes `audio.volume` and `pactl set-sink-volume`.
  Slot's `app.rs` calls it on volume changes; `slot-bootgame.sh` syncs on entry/exit.
- **Timezone unified**: `system.timezone` in `knulli.conf`, `/etc/localtime` and
  `slot.state`'s `zone` all set to `Asia/Shanghai`, fixing the 1-hour drift between
  Slot (UTC) and ES (`Europe/Paris`).

### 5. Battery Indicator Sync

- `slot-power/src/device.rs` (both editions) prefers KNULLI `batteryplus`'s
  `/tmp/battery.percent`, falling back to sysfs `capacity`, eliminating the 1%
  difference between ES and Slot.

### 6. Bundled Content Cleanup (Emulators Preserved)

- `v90s-clean-roms.sh` uses a whitelist: fully preserves `emulators/` (PPSSPP,
  ScummVM, their gamelist and images), `tools/`, `ports/`, all `_info.txt`, `.keep`
  placeholders and license notes; removes KNULLI's bundled sample ROMs, artwork
  and per-system gamelists.
- Restored `emulators/gamelist.xml` and 4 images from
  `/usr/share/knulli/datainit/roms/emulators/` after an earlier over-broad delete.
- Authorization basis: KNULLI `COPYING` is **GPL-2.0-or-later**, permitting
  modification and redistribution; removing third-party sample ROMs reduces
  redistribution risk.

### 7. English Edition UI & Copy Polish

- Wallpaper Chinese filenames mapped to short English names (Obsidian, Emerald,
  Ruby, Ice Blue, DMG Green, SFC Classic, Silver, Retro Beige).
- Date & Time changed to `MM.DD HH:MM` to avoid overlap with `DECEMBER Day 28`.
- `Rounded Font` renamed to **`HD Font`**.
- `quick_menu.rs` gained label/value collision detection, dropping long values
  onto a second line inside the same 52px row; intro values shortened to
  `Hide` / `No Autoload` / `Always`.
- About sticker CREDITS condensed to 10 short lines, `BODY_PX` 8.5 → 10.5,
  core list completed (mGBA / gpSP / FCEUmm / Snes9x), base corrected to KNULLI
  and origin to `S/LOT-V90S`; header simplified.
- Barcode serial fixed to `R31V90S` (ZH) / `V90SEN1` (EN) instead of `CUSTOM`
  produced in a `.git`-less tree; English version string set to `1.9.0-en`.
- Dictionary-based English translation of `cheatN_desc` across 498 `.cht` files
  (descriptions only, codes untouched); generic cheat terms translated, proper
  names preserved; `translate-cheats.py` included.
- Bilingual table updated with `HD Font` and path notes.

### 8. Directory Layout Standardisation

```
D:/V90S/v90s-slot-lite/
├── source-zh/      Chinese source tree
├── source-en/      English source tree
├── dist-zh-v0.1/   Chinese deployable package
├── dist-en-v0.1/   English deployable package
├── repo-overlay/   GitHub overlay repository
└── repo-full/      GitHub full source repository
```

---

## v0.1 (2026-12-27)

- Initial full source release: bilingual source trees, 778-entry string table,
  V90S keymap adaptation, overlay scripts and runtime packages.
- Authorization: Bilibili `仲冬临沧November` granted Mr8rock permission on
  2026-12-27 to publish and redistribute; repository GPL-3.0-or-later, original
  adaptation scripts/docs additionally MIT.
