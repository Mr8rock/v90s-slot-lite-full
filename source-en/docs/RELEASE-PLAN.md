# 打包与发布规划

## 测试态 vs 发布态

| | 测试态（当前） | 发布态（目标） |
|---|---|---|
| 底座 | 社区 mod 版 KNULLI `20260511-mod-v2.0a`（无源码） | **官方 KNULLI** `knulli-a133-powkiddy-v90s-scarab-20260511.img.gz` |
| 适配层位置 | 全部在 userdata（H:） | 同样全部在 userdata，零改动迁入 |
| 目标 | 逐键验证中文与键码 | 可复现的 `.img.gz` 刷机包 |

**关键设计原则**：本项目所有改动只落在 `/userdata`（slot 目录、ports 启动器、knulli.conf），
不修改 boot 分区、env、rootfs、内核。因此从社区 mod 迁到官方 KNULLI 时适配层无需重写。

官方 KNULLI V90S 镜像分区（实测）：

| 分区 | 大小 | 说明 |
|---|---|---|
| P1 boot | 15.5 MB | Android boot.img，内核 + ramdisk |
| P2 env / P3 env-redund | 0.1 MB ×2 | U-Boot env |
| P4 boot-resource | 5120 MB | FAT32，U-Boot 读 bootlogo.bmp；G: |
| P5 userdata | 512 MB | 首次开机 autoresize 扩至卡剩余；H: |

## 发布形式（建议双轨）

### A. 完整刷机包 `slot-lite-v90s-<ver>.img.gz`（主推）

以官方 KNULLI V90S 镜像为基底，在 P5 userdata 预置：

```
/userdata/slot/            # Slot Lite R31 精简运行包 + 本项目编译的 aarch64 slot
/userdata/roms/ports/slot.sh
/userdata/roms/ports/gamelist.xml
/userdata/system/knulli.conf   # 仅追加 global.bootgame 自启项
```

重打包为 `.img.gz` 并附 SHA256。用户体验：刷入 → 开机直接进 slot，零手工步骤。

预估体积：官方镜像 gzip 后约 2.53 GB；加入约 68 MB slot 资源后仍约 2.5–2.6 GB
（boot-resource 大部分为空，压缩率高）。

### B. 增量升级包 `slot-lite-v90s-<ver>-overlay.zip`（给已装 KNULLI 的用户）

仅含上述 `/userdata` 内容 + 安装说明，约 70 MB。用户先刷官方 KNULLI，再解压到数据分区。

## 卡容量要求

| 场景 | 最小卡 | 说明 |
|---|---|---|
| 仅运行系统 + 少量测试 ROM | **8 GB** | 镜像约 5.7 GB，8 GB 卡可用约 7.45 GB，余 ~1.7 GB |
| 带完整 GBA/GBC 库（本例 628 个 ROM ≈ 6 GB） | **16 GB** | 余量紧张但可用 |
| 推荐 | **32 GB** | 当前测试卡即 32 GB，余 17.7 GB，宽松 |

**发布说明中写明：最低 8 GB，推荐 16/32 GB 以上，务必使用正品卡。**

## 打包流程（可复现）

1. 下载官方 `knulli-a133-powkiddy-v90s-scarab-20260511.img.gz`，校验 SHA256 `1e8178bb...`
2. 解压为 `.img`，解析 GPT 定位 P5 userdata（ext4）
3. 在 Linux 下 `mount -o loop,offset=<P5_START*512>` 挂载，写入 `/userdata/slot` 与 ports 启动器
4. 写入 `knulli.conf` 的 `global.bootgame.path/cmd`（保持其余配置原样）
5. 处理 `autoresize`：首发保留 `true` 让首次开机扩满卡；扩完后建议固化 `autoresize=false`
   并预同步 `S65values4boot` 涉及的配置项，减少关机写 FAT32 的次数
6. `umount`，`gzip -9` 重打包，计算 SHA256

## 发布包禁止包含

- ROM、BIOS、版权封面 / 盒绘
- 用户自制开机 logo（版权与署名归属个人，不进公开包）
- 任何社区 mod 版 KNULLI 的二进制或源码
- 预编译的 Windows / 安卓运行环境（ayaspace 144 MB 已剔除）

## 可靠性风险（须在发布说明中告知）

F 盘（boot-resource FAT32）在反复异常断电/非安全弹出下会损坏 `bootlogo.bmp` 与
`knulli-boot.conf`，导致开机花屏。根因是 KNULLI `S65values4boot` 关机时 remount rw `/boot`
写回配置。发布态缓解措施：

- 固化 `autoresize=false` + 预同步启动配置项，消除关机写回差异
- 发布说明明确要求「正常关机 + 安全弹出，禁止直接拔电」
- 如后续要彻底根治，可评估在官方 rootfs overlay 中 no-op 化 `S65values4boot`
  （会偏离官方镜像，需单独标注为 mod 版）

## 待办

- [ ] 测试态逐键验证通过（11 键 + 中文 + 启动链）
- [ ] 用官方 KNULLI 镜像跑一遍相同适配层，确认无 mod 依赖
- [ ] 编写打包脚本 `scripts/package-img.py`
- [ ] 生成 A/B 两个发布包并附 SHA256 与说明
