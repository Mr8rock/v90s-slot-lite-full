# 更新记录

## v0.2.1 (2026-12-28)

- 修复 Ports 中 `Boot into Slot Lite / KNULLI ES by Default` 写入失败（旧脚本 `$CFG=` 多了 `$` 导致路径为空）；新增 `v90s-set-boot-target.sh`，支持直接写 + 原子写、回读校验与失败诊断。
- 修复 MENU 键只能用一次：防抖锁移到待机判断之后，`v90s-ensure-triggers.sh` 覆盖全部 triggerhappy 配置变体，退出 Slot 时重挂 `thd`。
- 中英 README / MANUAL / HARDWARE 全部明确**单卡模式**（TF1 一张卡即可，无需第二张卡）。
- 其余辅助脚本统一 LF。

## v0.2 (2026-12-28)

本版为整机实测后的集中修复版，覆盖中英文两套源码树、运行包与适配脚本。所有改动均同步到中文版与英文版，署名 **Mr8rock**。

### 一、开机与启动稳定性

- **根治开机 logo 花屏**：`G:\boot-custom.sh` 曾因 CRLF 行尾导致 `#!/bin/sh\r` 执行失败，`S65values4boot` 的 bind mount 从未生效，每次重启改写 `/boot/knulli-boot.conf` 并破坏 FAT32 上的 `bootlogo.bmp`。现全链路 `.sh` 统一 LF，并在部署脚本中固化 LF 规范化。
- 使用 `fsck.fat` 修复损坏的簇链，从 `bootlogo.baseos.bmp` 恢复官方原版 logo，使 `/boot/bootlogo.bmp`、`bootlogo.baseos.bmp`、`Config/bootlogo.bmp` 三处 MD5 一致（`0f845bb5...`）。
- 新增 `fix-boot.sh` 设备端一键恢复脚本，并固化 `S65values4boot` 屏蔽与 triggerhappy 绑定。
- `slot-bootgame.sh` 增加启动前系统音量同步与退出后 ES 音量恢复。

### 二、EmulationStation 路径持久化与 gamelist

- 改用 userdata 覆盖文件 `/userdata/system/configs/emulationstation/es_systems.cfg`，5 个系统（GBA/GBC/GB/FC/SFC）永久指向 `/userdata/slot/Games/*`，重启不再被 rootfs 模板重置。
- 新增 `v90s-es-paths.py`，支持 `slot` / `es` 双向切换并重建对应 gamelist：`slot` 模式从 `/userdata/slot/Labels/<平台>/<游戏名>.png` 取封面（1453 游戏 / 1453 封面），`es` 模式指回 `/userdata/roms/*`。
- `gen_gamelists.py` 改为 Labels 绝对路径 + 临时文件原子替换，避免中断留下坏 XML。
- `patch_es_paths.py` 修正全部 5 个系统路径（此前只改了 nes/snes，gba/gbc/gb 仍指向 `/userdata/roms/*`）。

### 三、Ports 蓝白 framebuffer 交互界面

- 新增 `v90s-fbui.py`：PIL 直接写 `/dev/fb0`（使用 `mmap` 与 `FBIOGET_VSCREENINFO` 动态读取双缓冲尺寸，因该 fbdev 拒绝 `write(2)`）。
- 因 ES 启动 Ports 脚本后独占 evdev，脚本层无法可靠读取 A/B 键，改为**菜单选择即确认**；脚本只显示蓝白 `Executing...` / 进度条 / `Done` / `Failed` 反馈页，零按键依赖、零卡死。
- `Launch Slot Lite` 单独使用 `enter` 子命令，仅显示「正在进入 Slot Lite」蓝色提示，无无关文案。
- Ports 5 个入口均带英文名称与右侧功能说明：Launch Slot Lite / Boot into Slot Lite by Default / Boot into KNULLI ES by Default / Refresh Gamelists / Restore ES ROM Paths。
- 备份工具脚本 `v90s-tui.sh`、`v90s-tui-a.sh`、`v90s-tui-b.sh`、`v90s-tui-answer.sh` 与 triggerhappy 桥接配置。

### 四、MENU 键与音量 / 时区同步

- `BTN_MODE`（MENU 键）绑定 `v90s-menu-key.sh`：仅在 ES 待机菜单状态一键进入 Slot Lite；检测 ES 冻结态与模拟器进程，游戏中静默不干预；5 秒防抖避免退出瞬间重复触发。绑定固化进 `boot-custom.sh`。
- **音量双向同步**：新增 `v90s-sync-volume.sh`，以 `knulli.conf` 的 `audio.volume` 为真源，先 `pactl suspend-sink @DEFAULT_SINK@ 0` 解除 PipeWire 挂起（挂起时 `set-sink-volume` 静默失败），再写 `audio.volume` 与 `pactl set-sink-volume`；Slot 源码 `app.rs` 在音量变更时调用，进/出 Slot 由 `slot-bootgame.sh` 同步。
- **时区统一**：`knulli.conf` 的 `system.timezone`、`/etc/localtime` 与 `slot.state` 的 `zone` 统一为 `Asia/Shanghai`，解决 Slot 走 UTC、ES 走 `Europe/Paris` 相差 1 小时的问题。

### 五、电量显示同步

- `slot-power/src/device.rs`（中英文）优先读取 KNULLI `batteryplus` 的 `/tmp/battery.percent`，不存在时回退 sysfs `capacity`，消除 ES 与 Slot 电量差 1% 的问题。

### 六、自带内容清理（保留模拟器）

- `v90s-clean-roms.sh` 采用白名单模式：全保留 `emulators/`（PPSSPP、ScummVM 及其 gamelist/images）、`tools/`、`ports/`、各系统 `_info.txt`、`.keep` 占位与许可证；清除 KNULLI 自带测试样本 ROM、配套素材与各系统 gamelist。
- 从 `/usr/share/knulli/datainit/roms/emulators/` 恢复曾被误删的 `emulators/gamelist.xml` 与 4 张图标。
- 授权依据：KNULLI `COPYING` 为 **GPL-2.0-or-later**，允许修改与再分发；删除第三方测试 ROM 降低分发风险。

### 七、英文版 UI 与文案优化

- Wallpaper 中文文件名映射为短英文名（Obsidian / Emerald / Ruby / Ice Blue / DMG Green / SFC Classic / Silver / Retro Beige）。
- Date & Time 改为 `MM.DD HH:MM`，避免 `DECEMBER Day 28` 与标签重叠。
- Interface Font 的 `Rounded Font` 改为 `HD Font`。
- `quick_menu.rs` 增加标签与值碰撞检测，超长值自动落到本行下一层；动画选项值缩短为 `Hide` / `No Autoload` / `Always`。
- About 贴纸 CREDITS 精简为 10 行短行、`BODY_PX` 8.5→10.5，补全核心列表（mGBA / gpSP / FCEUmm / Snes9x），修正底座（KNULLI）与产地（`S/LOT-V90S`），header 精简。
- 条码固定为 `R31V90S`（中文）/ `V90SEN1`（英文），取代无 `.git` 环境下生成的 `CUSTOM`，英文版版本号改为 `1.9.0-en`。
- 498 个 `.cht` 文件的 `cheatN_desc` 词典化英文化（只改描述，不动作弊码），通用作弊项已英文化，专有名词保留原文；附 `translate-cheats.py`。
- 双语表同步 `HD Font` 与路径说明。

### 八、目录规范化

```
D:/V90S/v90s-slot-lite/
├── source-zh/      中文版源码树
├── source-en/      英文版源码树
├── dist-zh-v0.1/   中文版可部署包
├── dist-en-v0.1/   英文版可部署包
├── repo-overlay/   GitHub overlay 仓库
└── repo-full/      GitHub 完整源码仓库
```

---

## v0.1 (2026-12-27)

- 首个完整源码发布，含中英文源码树、778 条双语表、V90S 键码适配、overlay 脚本与运行包。
- 授权：B 站 `仲冬临沧November` 于 2026-12-27 授权 Mr8rock 发布与再分发；整体 GPL-3.0-or-later，自研脚本/文档另标 MIT。
