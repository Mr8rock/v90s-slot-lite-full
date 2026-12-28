# 验证清单

## 阶段 0：键码与中文

- [x] 交叉编译通过：`cargo +1.96-x86_64-pc-windows-gnu build --locked --profile device -p slot --no-default-features --features device,panel-4x3 --target aarch64-unknown-linux-gnu`（zig 作 aarch64 链接器，1m56s）
- [x] 产物 `target/aarch64-unknown-linux-gnu/device/slot`：41,153,424 B，ELF64 AArch64 (machine=183)，SHA256 `622ffafb1f8307916a8f93779e650f71e6139c877bd00e945e560e0398fb4dab`
- [x] 三套 CJK 字体均内嵌：`SlotSimplifiedChinese.otf`、`HYPixel11pxU-2.ttf`、`FZY4JW.ttf`
- [x] 产物含 `SLOT_KEYMAP` 与 `v90s` 字符串
- [x] 自动核对：`v90s_code_to_btn` 11 个 code 与 KNULLI V90S DTB `/adc_joystick` `linux,code` 逐项完全一致（0x010/0x011 为方向键 EV_ABS，由 `Hat` 处理）
- [x] 真机设 `SLOT_KEYMAP=v90s`、`SLOT_TRACE_INPUT=1` 启动（`slot-v90s.log` 确认 `keymap=v90s panel=4x3`、`1.9.0-zh-CN-r31-4x3`）
- [x] `Logs/input-trace.log` 中 11 项逐键映射全部正确、**unmapped = 0**：
  - 0x130→A、0x131→B、0x133→X、0x134→Y、0x136→L1、0x137→R1、
    0x138→L2、0x139→R2、0x13a→Select、0x13b→Start、0x13c→Menu
- [x] 方向键 hat0x(0x10)/hat0y(0x11) 四向正常
- [x] 中文 ROM 名、菜单、设置、指南正常：628 个中文 ROM 扫描 0 错误，
  `slot-library.log` 拼音首字母索引完整，`label cache: 627 new labels`
- [ ] 货架：短按 A 进游戏、L1/R1 切平台、Menu 开设置、Start 选核心
- [ ] 游戏中：Select+R1 存档、Select+L1 读档、长按 Menu 退卡、L2/R2 快进倒带

## 阶段 1：启动链

- [x] 实现 1+2+4：`scripts/slot-v90s.sh`（停 triggerhappy + boot_target 配置）、
  `tools/v90s-exit-watch.c`（EVIOCGKEY 检测 Start+L1 长按 2s，静态 aarch64 二进制）、
  `scripts/slot-manual.sh` / `boot-to-slot.sh` / `boot-to-knulli.sh`
- [ ] 真机验证：电源键熄屏/亮屏变快（不再触发 knulli-suspend）
- [ ] 真机验证：Start+L1 长按 2s 退出回 ES
- [ ] 真机验证：ES Ports 手动进 slot
- [ ] 真机验证：boot-target.conf 切 knulli 后开机进 ES
- [ ] 正常关机流程不写坏 F 盘

## 阶段 2：可靠性与发布

- [ ] 连续 5 次开关机无花屏
- [ ] 精简部署包（去除 Windows/安卓运行环境与未用核心）
- [ ] 换卡一键重建脚本验证
- [ ] 上游溯源与许可证声明齐备，可供 GitHub 公开
