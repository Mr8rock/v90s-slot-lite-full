# slot-lite-v90s

让 **Slot Lite R31 中文前端** 在 **Powkiddy V90S** 上以原生体验运行的项目。

底座是 KNULLI 官方 V90S 固件（提供 A133 Plus 内核、驱动、显示、震动、电源管理），
前端是 Slot Lite R31（中文 UI、中文游戏名、拼音检索、CJK 字体），
本项目只做两者之间的**最小适配层**。

## 目标

- 开机直接进入 slot，KNULLI 作为纯内核/驱动底座隐形
- 完整中文：UI、ROM 文件名、金手指、存档说明
- GBA / GBC / GB 体验由 slot 提供，KNULLI 的开放性与 Ports 能力保留
- 不重造 boot0 / 内核 / 设备树，不动上游核心逻辑

## 当前状态

| 阶段 | 内容 | 状态 |
|---|---|---|
| 0 | 键码契约适配（V90S DTB 权威映射） | 代码已落地，待交叉编译与真机验证 |
| 0 | 中文支持 | 由 Slot Lite R31 上游提供，已就绪 |
| 1 | 启动链收敛（KNULLI 上直接 exec slot） | 待实施 |
| 2 | F 盘写保护 / 精简固化 / 部署脚本 | 待实施 |

## 快速开始

### 构建（ARM64 Linux 或配置好交叉工具链的环境）

```sh
SLOT_KEYMAP=v90s cargo build --locked --profile device -p slot \
  --no-default-features --features device,panel-4x3
```

`SLOT_KEYMAP` 在**运行时**读取，因此同一份二进制既可用于 V90S（`SLOT_KEYMAP=v90s`），
也可用于上游 RG SP / H700 BaseOS（不设或设为 `baseos`）。

产物：`target/device/slot`，放入运行包的 `System/slot`。

### 运行时环境变量（KNULLI 上）

```sh
export SLOT_ROOT=/userdata/slot
export SLOT_KEYMAP=v90s
export BASEOS_PLATFORM=a133      # 仅用于选择 fbdev 后端
export BASEOS_TARGET=v90s
export SLOT_TRACE_INPUT=1        # 诊断：写 Logs/input-trace.log
```

## 目录结构

```
docs/           V90S 硬件与键码权威依据、架构决策、验证清单
crates/         Slot Lite R31 上游源码（仅 evdev.rs 有 V90S 适配）
patches/        相对上游的可审阅 diff
scripts/        构建与部署脚本
card/           上游运行包资源（壁纸/遮罩/启动脚本模板）
```

## 打包与发布

测试态使用社区 mod 版 KNULLI；最终发布以官方 KNULLI `powkiddy-v90s` 镜像为基础，
所有适配层只在 `/userdata`，迁移零改动。详见 [docs/RELEASE-PLAN.md](docs/RELEASE-PLAN.md)。

## 上游与许可

本项目基于 **Slot Lite 1.9.0-R31** 中文版，遵循 GPL-3.0-or-later。
详见 [PROVENANCE.md](PROVENANCE.md) 与 [LICENSE](LICENSE)。
