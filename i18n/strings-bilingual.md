# Slot Lite R31 — 中英文文案对照表 / Bilingual UI String Table

版本 / Version: **v0.1 (English Edition)** · 日期 / Date: 2026-12-27

来源 / Source: Slot Lite 1.9.0-R31 中文版（B 站 `仲冬临沧November`，[BV1hNCtzREEL](https://www.bilibili.com/video/BV1hNCtzREEL)），基于 [slot-cfw/slot](https://github.com/slot-cfw/slot)（GPL-3.0-or-later）。

统计 / Stats: **778 条去重文案**（UI 文案 729 条 + 时区城市 49 条），覆盖 40 个 Rust 源文件。

配套文件 / Companion files: `i18n/zh-CN.json`（中文原表）、`i18n/en-US.json`（英文译文）。本表按上游 GPL-3.0-or-later 发布，英文源码见 `D:/V90S/v90s-slot-lite/source-en/`。

V90S 适配、英文翻译与整理 / V90S adaptation, English translation & curation: **Mr8rock**
项目 / Project: https://github.com/Mr8rock/v90s-slot-lite-overlay

---

## 1. 时区城市 / Timezone Cities (49)

| 中文 | English | IANA Timezone |
|---|---|---|
| 约翰内斯堡 | Johannesburg | `Africa/Johannesburg` |
| 拉各斯 | Lagos | `Africa/Lagos` |
| 内罗毕 | Nairobi | `Africa/Nairobi` |
| 安克雷奇 | Anchorage | `America/Anchorage` |
| 布宜诺斯艾利斯 | Buenos Aires | `America/Argentina/Buenos_Aires` |
| 波哥大 | Bogota | `America/Bogota` |
| 加拉加斯 | Caracas | `America/Caracas` |
| 芝加哥 | Chicago | `America/Chicago` |
| 丹佛 | Denver | `America/Denver` |
| 哈利法克斯 | Halifax | `America/Halifax` |
| 洛杉矶 | Los Angeles | `America/Los_Angeles` |
| 墨西哥城 | Mexico City | `America/Mexico_City` |
| 纽约 | New York | `America/New_York` |
| 凤凰城 | Phoenix | `America/Phoenix` |
| 圣保罗 | Sao Paulo | `America/Sao_Paulo` |
| 圣约翰斯 | St. John's | `America/St_Johns` |
| 曼谷 | Bangkok | `Asia/Bangkok` |
| 达卡 | Dhaka | `Asia/Dhaka` |
| 迪拜 | Dubai | `Asia/Dubai` |
| 香港 | Hong Kong, China | `Asia/Hong_Kong` |
| 雅加达 | Jakarta | `Asia/Jakarta` |
| 喀布尔 | Kabul | `Asia/Kabul` |
| 卡拉奇 | Karachi | `Asia/Karachi` |
| 加德满都 | Kathmandu | `Asia/Kathmandu` |
| 新德里 | New Delhi | `Asia/Kolkata` |
| 首尔 | Seoul | `Asia/Seoul` |
| 北京 | Beijing | `Asia/Shanghai` |
| 新加坡 | Singapore | `Asia/Singapore` |
| 德黑兰 | Tehran | `Asia/Tehran` |
| 东京 | Tokyo | `Asia/Tokyo` |
| 仰光 | Yangon | `Asia/Yangon` |
| 亚速尔群岛 | Azores | `Atlantic/Azores` |
| 雷克雅未克 | Reykjavik | `Atlantic/Reykjavik` |
| 阿德莱德 | Adelaide | `Australia/Adelaide` |
| 布里斯班 | Brisbane | `Australia/Brisbane` |
| 达尔文 | Darwin | `Australia/Darwin` |
| 珀斯 | Perth | `Australia/Perth` |
| 悉尼 | Sydney | `Australia/Sydney` |
| 雅典 | Athens | `Europe/Athens` |
| 柏林 | Berlin | `Europe/Berlin` |
| 伊斯坦布尔 | Istanbul | `Europe/Istanbul` |
| 伦敦 | London | `Europe/London` |
| 莫斯科 | Moscow | `Europe/Moscow` |
| 巴黎 | Paris | `Europe/Paris` |
| 奥克兰 | Auckland | `Pacific/Auckland` |
| 檀香山 | Honolulu | `Pacific/Honolulu` |
| 基里蒂马蒂 | Kiritimati | `Pacific/Kiritimati` |
| 帕果帕果 | Pago Pago | `Pacific/Pago_Pago` |
| 汤加 | Tonga | `Pacific/Tongatapu` |

---

## 2. 界面文案 / UI Strings (729)

### 2.1 `slot-ui\src\quick_menu.rs` (75)

| 中文 | English |
|---|---|
| 10分钟 | 10 min |
| 15分钟 | 15 min |
| 1分钟 | 1 min |
| 30分钟 | 30 min |
| 3分钟 | 3 min |
| 5分钟 | 5 min |
| PG 绿色 | PG Green |
| PG 黑白 | PG Monochrome |
| 不显示 | Hide |
| 不载入即时存档时显示 | Show when not loading a save state |
| 主页按键 | Shelf Buttons |
| 主题 | Theme |
| 交换 | Swap |
| 保留 | Keep |
| 修复 | Repair |
| 全部重置 | Reset All |
| 关于 | About |
| 关闭拉伸 | Disable Stretch |
| 功能快捷键 | Shortcuts |
| 反射屏 | Reflective Screen |
| 合盖自动关机 | Lid Auto Power-Off |
| 四级 LCD | 4-Level LCD |
| 壁纸 | Wallpaper |
| 壁纸暗化 | Wallpaper Dimming |
| 屏幕亮度 | Screen Brightness |
| 屏幕边框 | Screen Bezel |
| 左摇杆作为方向键 | Left Stick as D-pad |
| 帧混合 | Frame Blending |
| 开启拉伸 | Enable Stretch |
| 开始游戏动画 | Game Start Animation |
| 快进声音 | Fast Forward Sound |
| 总是显示 | Always Show |
| 截图相册 | Screenshot Gallery |
| 按键设置 | Controls |
| 整数倍 | Integer Scale |
| 日期与时间 | Date & Time |
| 显示 | Display |
| 显示SFC与FC游戏 | Show SFC & FC games |
| 显示设置 | Display Settings |
| 暂不 | Not Now |
| 柔和CRT | Soft CRT |
| 柔和纹理 | Soft Texture |
| 模式 | Mode |
| 永不 | Never |
| 浅色 | Light |
| 液晶拖影 | LCD Ghosting |
| 深色 | Dark |
| 混合 | Blend |
| 清除 | Clear |
| 游戏按键 | Game Buttons |
| 游戏标题 | Game Titles |
| 游戏设置 | Game Settings |
| 点阵 | Dot Matrix |
| 画面缩放 | Screen Scale |
| 着色器 | Shader |
| 确定 | OK |
| 等比放大 | Aspect Scale |
| 结束联机 | End Link |
| 网格 | Grid |
| 联机 | Link Play |
| 蓝光过滤 | Blue Light Filter |
| 设置 | Settings |
| 调整 | Adjust |
| 调色板 | Palette |
| 进入 | Enter |
| 进入游戏载入即时存档 | Auto-load Save State |
| 连发按键 | Turbo |
| 退出到萤火虫 ES | Exit to KNULLI ES |
| 退出游戏 | Exit Game |
| 退出游戏保存即时存档 | Save State on Exit |
| 选择 | Select |
| 通用设置 | General |
| 重新开始 | Start Over |
| 隐藏 | Hide |
| 震动 | Rumble |

### 2.2 `slot\src\controls_ui.rs` (53)

| 中文 | English |
|---|---|
| A 查看快捷键变化说明  B 返回 | A View shortcut changes  B Back |
| A 确认  B 返回 | A Confirm  B Back |
| GB 调色板需先在设置中开启，GBC/GBA 不适用 | Enable GB palettes in Settings first; not for GBC/GBA |
| GB/GBC 的拉伸与原始比例快捷键已移除 | GB/GBC stretch shortcut removed |
| GBA 反射屏期间不允许开启额外色彩校正 | Extra color correction unavailable with GBA reflective screen |
| L2/R2 可用于游戏映射，X/Y 不再自动连发 | L2/R2 available for game mapping; X/Y no longer auto-turbo |
| M + START：快捷键一览 | M + START: Shortcuts |
| M + X：即时存档相册；M + Y：金手指 | M + X: Save States; M + Y: Cheats |
| M + 右：切换静音；音量键仍调整音量 | M + Right: Mute toggle; volume keys still adjust volume |
| M 组合：先按住 M，再按对应实体按键 | M chords: hold M, then press the corresponding button |
| SELECT + A / B → M + A / B：下一 / 上一着色器 | SELECT + A / B → M + A / B: Next / Previous shader |
| SELECT + L2 / R2 → M + 上 / 下：GB 调色板 | SELECT + L2 / R2 → M + Up / Down: GB palette |
| SELECT + M → M + SELECT：联机菜单 | SELECT + M → M + SELECT: Link menu |
| SELECT + R1 / L1 → M + R1 / L1：存档 / 读档 | SELECT + R1 / L1 → M + R1 / L1: Save / Load |
| SELECT + Y → M + 左：开关色彩校正 | SELECT + Y → M + Left: Toggle color correction |
| SELECT + 上 / 下调亮度，左 / 右调蓝光不变 | SELECT + Up / Down adjusts brightness; Left / Right blue light unchanged |
| ※开启游戏自定义按键后快捷键说明 | * Shortcuts when per-game custom buttons are enabled |
| 上下选择  A 进入 / 确认  B 返回 | Up/Down Select  A Enter / Confirm  B Back |
| 上下选择  左右翻页  A 确认  B 取消 | Up/Down Select  L/R Page  A Confirm  B Cancel |
| 上下选择  左右翻页  B 返回 | Up/Down Select  L/R Page  B Back |
| 上下选择  左右调整  A 选择  B 返回 | Up/Down Select  L/R Adjust  A Choose  B Back |
| 以下变化仅在开启游戏内自定义按键后生效 | The following changes apply only when per-game custom buttons are enabled |
| 倒带 / 快进按住生效，松开对应肩键结束 | Rewind / Fast Forward while held; release shoulder to stop |
| 倒带需先在游戏设置中开启；连发已关闭 | Enable Rewind in Game Settings first; turbo disabled |
| 倒带须先在游戏设置中开启；联机功能需游戏支持 | Enable Rewind in Game Settings first; Link requires game support |
| 关闭 | Off |
| 关闭自定义后恢复普通快捷键，保留已编辑映射 | Disabling custom buttons restores standard shortcuts; edited mappings kept |
| 功能操作使用下列固定组合键，不提供自定义 | These functions use fixed chords and cannot be remapped |
| 单击 M 打开菜单，长按 M 返回主页不变 | Tap M for menu; hold M to return home (unchanged) |
| 单独 L2 / R2 → M + L2 / R2：倒带 / 快进 | L2 / R2 alone → M + L2 / R2: Rewind / Fast Forward |
| 启用自定义按键：{} | Custom buttons enabled: {} |
| 固定：单击 M 菜单，长按 M 退出游戏 | Fixed: tap M for menu, hold M to exit game |
| 实体 {} → {} | {} → {} |
| 实体 {} 映射为 | Physical {} maps to |
| 左右切换按键预设  A 下一档  B 返回 | L/R Switch preset   A Next level   B Back |
| 已保存 | Saved |
| 已保存；左右切换按键预设 | Saved; L/R switch button presets |
| 开启 | On |
| 当前按键说明 | Current Button Guide |
| 恢复默认映射并关闭 | Restore default mapping and disable |
| 恢复默认游戏按键 | Reset default game buttons |
| 按键与快捷键 | Buttons & Shortcuts |
| 按键预设已启用，自定义按键已关闭 | Button preset enabled; custom buttons disabled |
| 按键预设：{} | Button Preset: {} |
| 提示 | Notice |
| 无 | None |
| 无法保存配置，请检查存储卡 | Cannot save settings; check memory card |
| 游戏内自定义按键 | Per-Game Custom Buttons |
| 游戏内自定义按键已开启，按键预设为无 | Custom buttons enabled; button preset is None |
| 游戏内自定义按键：{} | Per-game custom buttons: {} |
| 组合键使用实体按键，不随游戏映射改变 | Chords use physical buttons and ignore game mappings |
| 菜单仍用实体方向键、A 确认、B 返回 | Menu still uses physical D-pad, A Confirm, B Back |
| 菜单固定：方向键选择、A 确认、B 返回 | Menu fixed: D-pad Select, A Confirm, B Back |

### 2.3 `slot\src\app.rs` (51)

| 中文 | English |
|---|---|
| B 返回 | B Back |
| 下载标签 · 联网方法 | Download Labels · Network |
| 主机 | Host |
| 保存并加入 | Save & Add |
| 保留当前游戏 | Keep current game |
| 关 | Off |
| 写入失败，进度仍在内存中，请检查存储卡后重试 | Write failed; progress still in memory, check card and retry |
| 创建或加入联机 | Create or Join Link |
| 创建联机 | Create Link |
| 删除后无法恢复。 | Cannot be restored after deletion. |
| 删除这 {n} 张截图？ | Delete these {n} screenshots? |
| 删除这张截图？ | Delete this screenshot? |
| 副机 | Client |
| 加入主机游戏《{}》？ | Join host's game "{}"? |
| 加入联机 | Join Link |
| 单击 M：游戏菜单；长按 M：保存并退出 | Tap M: Game Menu; Hold M: Save & Exit |
| 即时存档相册 | Save State Gallery |
| 双人联机 | Two-Player Link |
| 可在卡带标签中设置 Wi-Fi | Wi-Fi can be configured in Cart Labels |
| 同一 Wi-Fi | Same Wi-Fi |
| 在按键设置中选择项目，按 A 后输入按键或双键组合 | Select an item in Controls, press A, then enter a button or chord |
| 已连接 | Connected |
| 开 | On |
| 快捷键一览 | Shortcuts |
| 按 B 返回 | Press B to go back |
| 掌机下载标签可使用有线网络 | Handheld label download can use wired network |
| 撤销存档 | Undo Save |
| 撤销读档 | Undo Load |
| 收藏夹 | Favorites |
| 断开联机 | Disconnect Link |
| 方向键选字符　A 输入　X 删除　Y 换页　START 连接　B 返回 | D-pad Pick   A Enter   X Delete   Y Page   START Connect   B Back |
| 最近游玩 | Recents |
| 此游戏和核心暂无匹配金手指 | No cheats for this game and core |
| 游戏合集 | Collections |
| 游戏菜单 | Game Menu |
| 灰阶 | Grayscale |
| 热点直连 | Direct Hotspot |
| 热点频段 · {} | Hotspot Band · {} |
| 电脑版使用电脑当前网络 | Desktop version uses PC's current network |
| 确定断开联机？ | Disconnect Link? |
| 继续联机 | Continue Link |
| 联机时不可使用金手指 | Cheats disabled during Link Play |
| 请按键… | Press a button… |
| 返回 | Back |
| 返回游戏 | Resume Game |
| 连接或更换 Wi-Fi | Connect / Change Wi-Fi |
| 连接方式 · {} | Connection Mode · {} |
| 邀请更换游戏 | Invite to swap game |
| 金手指 | Cheats |
| 金手指 · {}{} | Cheats · {}{} |
| （最多20项） | (max 20) |

### 2.4 `slot\src\museum_job.rs` (44)

| 中文 | English |
|---|---|
| AYASpace → Slot，备份后替换本机进度 | AYASpace → Slot: back up then replace local progress |
| Slot → AYASpace，替换对端进度 | Slot → AYASpace: replace peer progress |
| {} 的游戏存档不可读取：{e} | Save for {} cannot be read: {e} |
| 一致后按 A 确认 | Press A once they match |
| 传输服务回应异常 | Transfer service responded abnormally |
| 勾选游戏读取中断 | Reading selected games interrupted |
| 勾选的卡带包含重复 ROM，请每个版本只选一份 | Selected carts contain duplicate ROMs; pick one per version |
| 同步 · 本机 → AYASpace | Sync · Local → AYASpace |
| 和AYASpace传输存档 | Transfer saves with AYASpace |
| 在 AYASpace 返回设备同步，再连接 | Sync back to device in AYASpace, then connect |
| 在 AYASpace 选择「手动输入地址」 | Choose "Enter address manually" in AYASpace |
| 塞尔达 | Zelda |
| 宝可梦 | Pokemon |
| 已保留勾选及方向 | Selection and direction kept |
| 已勾选 {count} 款 · 选择方向 | {count} selected · Choose direction |
| 已勾选 {} 款 | {} selected |
| 已选 {count} · A 勾选 · START 配对 | {count} selected · A Select · START Pair |
| 接收 · AYASpace → 本机 | Receive · AYASpace → Local |
| 无效游戏序号 | Invalid game index |
| 无法建立临时目录 | Cannot create temp directory |
| 星之卡比 | Kirby |
| 服务已停止，请查看 Logs/ayaspace.log | Service stopped; see Logs/ayaspace.log |
| 未找到可区分的 GBA 游戏 | No distinguishable GBA games found |
| 本机存档已写入，等待对端完成 | Local save written; waiting for peer |
| 核对方向和游戏后按 A 确认 | Check direction and game, then press A |
| 正在启动传输服务… | Starting transfer service… |
| 正在开启配对… | Starting pairing… |
| 正在核对勾选的游戏… | Checking selected games… |
| 正在读取勾选的 ROM… | Reading selected ROMs… |
| 正在读取勾选的存档… | Reading selected saves… |
| 此次批量核对已停止 | Batch check stopped |
| 波斯王子 | Prince of Persia |
| 游戏不在勾选范围内 | Game not in selection |
| 等待 AYASpace 确认… | Waiting for AYASpace… |
| 等待连接（90 秒） | Waiting for connection (90 s) |
| 缺少 ROM 指纹 | Missing ROM fingerprint |
| 请先选择电脑的局域网 IP | Select the PC's LAN IP first |
| 请完整解压电脑版的 vendor 目录 | Fully extract the desktop vendor directory |
| 请核对两台设备的配对码 | Verify the pairing code on both devices |
| 连接已关闭 | Connection closed |
| 配对测试 | Pairing Test |
| 银河战士 | Metroid |
| 阿拉丁 | Aladdin |
| 马里奥 | Mario |

### 2.5 `slot-ui\src\navigation.rs` (42)

| 中文 | English |
|---|---|
| SELECT + A / B：下一个 / 上一个着色器 | SELECT + A / B: Next / Previous shader |
| SELECT + L2 / R2：上一个 / 下一个 GB 调色板 | SELECT + L2 / R2: Previous / Next GB palette |
| SELECT + M：联机菜单（需要游戏支持） | SELECT + M: Link menu (game support required) |
| SELECT + R1 即时存档；SELECT + L1 读最新档 | SELECT + R1 Save State; SELECT + L1 Load latest |
| SELECT + Y：开关色彩校正 | SELECT + Y: Toggle color correction |
| SELECT + 上 / 下：提高 / 降低亮度 | SELECT + Up / Down: Increase / Decrease brightness |
| SELECT + 左 / 右：降低 / 提高蓝光过滤 | SELECT + Left / Right: Decrease / Increase blue light filter |
| SELECT + 音量加或减：切换静音 | SELECT + Vol+ / Vol-: Toggle mute |
| SELECT 组合：按住后在0.6秒内按另一键 | SELECT chords: hold SELECT, then press another key within 0.6 s |
| X / Y：A / B 连发（需开启连发） | X / Y: A / B Turbo (when turbo enabled) |
| XY替代LR：X=L，Y=R；自动关闭连发 | XY as LR: X=L, Y=R; turbo disabled automatically |
| 上下选择   A 确认 / 开关   B 返回 | Up/Down Select   A Confirm / Toggle   B Back |
| 主界面：L2 收藏夹；R2 最近游玩 | Main: L2 Favorites; R2 Recents |
| 主界面：M 设置；L1 / R1 切换 GBA / GB / GBC | Main: M Settings; L1 / R1 switch GBA / GB / GBC |
| 主界面：START 选择模拟核心 | Main: START Select core |
| 主界面：X 字母检索；A 启动游戏 | Main: X Letter search; A Start game |
| 主界面：Y 收藏 / 取消收藏当前游戏 | Main: Y Favorite / Unfavorite current game |
| 主界面：左右选游戏，上下跳字母组 | Main: L/R Pick game, U/D Jump letter group |
| 主界面：长按 A 半秒，从游戏开头启动 | Main: Hold A for 0.5 s to start from the beginning |
| 交换肩键：上述 L1/R1 与 L2/R2 一并互换 | Swap shoulders: L1/R1 and L2/R2 above are swapped together |
| 合盖休眠，开盖唤醒；超时按设置关机 | Close lid to sleep, open to wake; timeout powers off per settings |
| 同时启用：L2或X=L，R2或Y=R；L1/R1倒带快进 | Both enabled: L2 or X = L, R2 or Y = R; L1/R1 Rewind/Fast Forward |
| 存档相册：Y 删除，X 撤销删除（30秒内） | Save Gallery: Y Delete, X Undo (within 30 s) |
| 存档相册：左右选择，A 读档，B 返回 | Save Gallery: L/R Select, A Load, B Back |
| 按住 L2 倒带（需先在设置开启） | Hold L2 to Rewind (enable in Settings first) |
| 按住 R2 快进；双击锁定，再按解除 | Hold R2 to Fast Forward; double-tap to latch, tap to release |
| 按键设置：M → 按键与快捷键 | Controls: M → Buttons & Shortcuts |
| 按首字母跳转 | Jump to Letter |
| 方向键选择   A 跳转   B / X 返回 | D-pad Select   A Jump   B / X Back |
| 暂无即时存档 | No save states yet |
| 最近游玩：M → 通用设置 → 最近游玩 | Recents: M → General → Recents |
| 游戏中：M → 即时存档相册 → A | In-game: M → Save States → A |
| 游戏中：M 打开菜单（相册、金手指、快捷键） | In-game: M opens menu (States, Cheats, Shortcuts) |
| 游戏中：长按 M 一秒退出游戏 | In-game: hold M for 1 s to exit |
| 电源菜单：上下选重启 / 关机，A 确认，B 返回 | Power Menu: U/D Reboot / Power Off, A Confirm, B Back |
| 短按电源：休眠 / 唤醒；长按一秒打开电源菜单 | Tap Power: Sleep / Wake; hold 1 s for Power Menu |
| 第 {} / {} 页 | Page {} / {} |
| 第 {} / {} 页 · 左右翻页 | Page {} / {} · L/R Page |
| 该字母暂无游戏   B / X 返回 | No games for this letter   B / X Back |
| 金手指默认关闭；重进游戏需开启；gpSP最多20项 | Cheats off by default; re-enable on relaunch; gpSP max 20 |
| 金手指：上下选择，A 开关，左右翻页，B 返回 | Cheats: U/D Select, A Toggle, L/R Page, B Back |
| 音量加 / 减调音量；同时按切换静音 | Vol+ / Vol- adjust volume; press both to mute |

### 2.6 `slot\src\controls.rs` (41)

| 中文 | English |
|---|---|
| GB/GBC 原始比例 | GB/GBC Original Aspect |
| GB/GBC 拉伸显示 | GB/GBC Stretched |
| 上 | Up |
| 上个平台 | Previous Platform |
| 上个着色器 | Previous Shader |
| 上个调色板 | Previous Palette |
| 下 | Down |
| 下个平台 | Next Platform |
| 下个着色器 | Next Shader |
| 下个调色板 | Next Palette |
| 不映射 | Unmapped |
| 主界面 | Main Menu |
| 保留键 | Keep Key |
| 倒带 | Rewind |
| 减少蓝光过滤 | Decrease Blue Light Filter |
| 即时存档 | Save State |
| 右 | Right |
| 增加蓝光过滤 | Increase Blue Light Filter |
| 字母检索 | Letter Search |
| 左 | Left |
| 开关值无效 | Invalid toggle value |
| 快进 | Fast Forward |
| 按键映射格式错误 | Invalid button mapping format |
| 提高亮度 | Increase Brightness |
| 收藏游戏 | Favorite Game |
| 无法保存输入配置：{e} | Cannot save input config: {e} |
| 游戏 | Game |
| 游戏 L | Game L |
| 游戏 R | Game R |
| 游戏目标按键无效 | Invalid target button |
| 联机菜单 | Link Menu |
| 色彩校正 | Color Correction |
| 请将按键预设设置为无 | Set the button preset to None |
| 读取最新档 | Load Latest |
| 输入配置版本不支持 | Unsupported input config version |
| 选择核心 | Select Core |
| 通用 | General |
| 配置格式错误 | Invalid config format |
| 重复的配置项：{k} | Duplicate config key: {k} |
| 降低亮度 | Decrease Brightness |
| 静音 | Mute |

### 2.7 `slot-ui\src\toast.rs` (36)

| 中文 | English |
|---|---|
| BIOS 不匹配 | BIOS mismatch |
| 与{}相同 | Same as {} |
| 与游戏 {}相同 | Same as game {} |
| 即时存档已保存 | Save state saved |
| 即时存档已载入 | Save state loaded |
| 存储卡修复失败 | Memory card repair failed |
| 存储卡修复完成 | Memory card repair complete |
| 对方结束了联机 | Peer ended the link |
| 当前游戏不支持联机 | This game does not support Link Play |
| 当前进度未能保存 | Current progress could not be saved |
| 截图保存失败 | Failed to save screenshot |
| 截图已保存 | Screenshot saved |
| 按 SELECT + START 进入修复确认 | Press SELECT + START for repair confirmation |
| 按键配置有冲突 | Button configuration conflict |
| 无法写入存储卡 | Cannot write to memory card |
| 暂无收藏，按 Y 收藏游戏 | No favorites; press Y to favorite a game |
| 暂无最近游玩记录 | No recently played games |
| 着色器加载失败，请查看日志 | Shader load failed; see log |
| 着色器：CRT | Shader: CRT |
| 着色器：Dot | Shader: Dot |
| 着色器：LCD | Shader: LCD |
| 着色器：LCD3x | Shader: LCD3x |
| 着色器：PG 绿色 | Shader: PG Green |
| 着色器：PG 黑白 | Shader: PG Monochrome |
| 着色器：关闭 | Shader: Off |
| 着色器：反射屏 | Shader: Reflective |
| 着色器：四级 LCD | Shader: 4-Level LCD |
| 着色器：柔和CRT | Shader: Soft CRT |
| 着色器：柔和纹理 | Shader: Soft Texture |
| 着色器：点阵 | Shader: Dot Matrix |
| 着色器：网格 | Shader: Grid |
| 联机已结束 | Link ended |
| 色彩校正已关闭 | Color Correction Off |
| 色彩校正已开启 | Color Correction On |
| 请先充电再修复 | Charge before repairing |
| 请切换至 gpSP 核心 | Switch to the gpSP core |

### 2.8 `slot\src\phone_menu.rs` (35)

| 中文 | English |
|---|---|
| A 返回 | A Back |
| Slot → 天马G | Slot → SkyGarden |
| Slot 暂无游戏内存档 | No in-game save in Slot yet |
| 与AYASpace传输存档 | Transfer saves with AYASpace |
| 与各类Slot前端同步 | Sync with other Slot frontends |
| 与安卓天马G传输存档 | Transfer saves with SkyGarden (Android) |
| 备份旧文件并导出 | Back up old file and export |
| 备份现有进度并导入 | Back up existing progress and import |
| 天马G → Slot | SkyGarden → Slot |
| 存储卡文件互传 | Memory Card File Transfer |
| 存在同名 GBA 卡带，请先区分游戏名 | Duplicate GBA cart names; distinguish game names first |
| 存档传输 · Wi-Fi：{} | Save Transfer · Wi-Fi: {} |
| 存档同步 | Save Sync |
| 导入后将从游戏内读档 | Load the save in-game after importing |
| 导入手机游戏存档 | Import phone save |
| 导出将替换互传文件 | Export will replace the transfer file |
| 导出掌机游戏存档 | Export handheld save |
| 手机存档导入 | Import Saves from Phone |
| 无法开始传输：{e} | Cannot start transfer: {e} |
| 无法监听 Wi-Fi：{e} | Cannot monitor Wi-Fi: {e} |
| 无法读取电脑局域网地址：{error} | Cannot read PC LAN address: {error} |
| 未找到存储卡 | No memory card found |
| 未找到游戏内存档或存储卡 | No in-game save or memory card found |
| 未找到配对存档或存储卡 | No paired save or memory card found |
| 正在下载卡带标签，请稍后再连接 Wi-Fi | Downloading cart labels; connect Wi-Fi later |
| 此功能仅支持 GBA 卡带 | This feature supports GBA carts only |
| 请保持两台设备连接同一 Wi-Fi | Keep both devices on the same Wi-Fi |
| 请先在主页选中 GBA 游戏 | Select a GBA game on the shelf first |
| 请先连接局域网，或开启 Windows 移动热点 | Connect to LAN first, or enable Windows Mobile Hotspot |
| 请先退出游戏和联机 | Exit game and Link Play first |
| 请先退出游戏联机 | Exit game link first |
| 读写失败，请检查存储卡后重试 | Read/write failed; check memory card and retry |
| 连接 Wi-Fi / 更换网络 | Connect Wi-Fi / Change Network |
| 选择与安卓设备同网段的电脑 IP | Select PC IP on same subnet as Android device |
| 选择发送的游戏 | Select game to send |

### 2.9 `slot\src\linksave_menu.rs` (34)

| 中文 | English |
|---|---|
| 上次同步需要恢复，请检查存储卡 | Last sync needs recovery; check memory card |
| 中文测试 | Test |
| 云端同步 · 选择游戏 | Cloud Sync · Select Game |
| 云端拒绝登录，请检查账号 | Cloud login rejected; check your account |
| 云端版本已变化，请重新同步 | Cloud version changed; sync again |
| 保留云端进度并下载 | Keep cloud progress & download |
| 保留本机进度并上传 | Keep local progress & upload |
| 取消，保留两份进度 | Cancel, keep both saves |
| 同步中断，请重试 | Sync interrupted; please retry |
| 同步失败，详见 Logs/linksave.log | Sync failed; see Logs/linksave.log |
| 同步完成 | Sync complete |
| 存储卡无法写入 | Memory card is not writable |
| 存档同步记录尚未整理，请检查存储卡 | Save sync records not tidy; check memory card |
| 已上传本机存档 | Local save uploaded |
| 已下载云端存档，请在游戏内读档 | Cloud save downloaded; load it in-game |
| 无法创建 LinkSave 运行目录 | Cannot create LinkSave runtime dir |
| 无法创建同步记录 | Cannot create sync record |
| 无法启动 LinkSave | Cannot start LinkSave |
| 无法启动同步任务 | Cannot start sync task |
| 无法记录同步状态 | Cannot record sync status |
| 无法读取本机存档 | Cannot read local save |
| 无法迁移旧 .srm 存档 | Cannot migrate legacy .srm save |
| 无法连接云端，请检查网络和服务 | Cannot reach cloud; check network and service |
| 无需同步，或两端尚无存档 | Nothing to sync, or neither side has a save |
| 暂无游戏 | No games |
| 有同名 ROM，请先区分本机游戏名 | Duplicate ROM names; distinguish local game names first |
| 正在同步游戏内存档… | Syncing in-game save… |
| 此游戏的存档同步正在进行 | Save sync in progress for this game |
| 请先配置 LinkSave 云端 | Configure LinkSave cloud first |
| 请检查 LinkSave 云端配置 | Check LinkSave cloud settings |
| 请检查掌机时钟或云端证书 | Check handheld clock or cloud certificate |
| 请配置 linksave/Config/config.toml | Configure linksave/Config/config.toml |
| 请重新复制 System/linksave | Copy System/linksave again |
| 读取 ROM 失败 | Failed to read ROM |

### 2.10 `slot\src\collection_ui.rs` (30)

| 中文 | English |
|---|---|
| A 勾选  左右翻页  选首行保存  B 取消 | A Select  L/R Page  Top row Save  B Cancel |
| A 打开  X 上移合集  Y 下移合集  B 返回 | A Open  X Move Up  Y Move Down  B Back |
| A 选择  下次启动生效  B 返回 | A Select (applies on next launch)  B Back |
| {}像素风格 | {} Pixel Style |
| {}方正圆体 | {} Rounded Font |
| 上下选字  左右翻页  A 输入  B 返回 | Up/Down Pick  L/R Page  A Enter  B Back |
| 上下选择  A 打开  B 返回 | Up/Down Select  A Open  B Back |
| 上下选择  左右移动  X 移除  B 返回 | Up/Down Select  L/R Move  X Remove  B Back |
| 保存合集顺序失败 · {e} | Failed to save collection order · {e} |
| 保存失败 · {e} | Save failed · {e} |
| 保存选择（{}） | Save Selection ({}) |
| 关闭前端（重开后应用） | Disable frontend (applies on restart) |
| 写入合集失败 · {e} | Failed to write collection · {e} |
| 删除末字 | Backspace |
| 合集{n} | Collection {n} |
| 合集名 · {} | Collection Name · {} |
| 合集里还没有可玩的游戏 | No playable games in this collection yet |
| 名称无效或已被使用 | Name invalid or already in use |
| 完成 | Done |
| 宝可梦口袋妖怪马里奥塞尔达星之卡比恶魔城火焰纹章我的游戏合集精选动作冒险角色扮演休闲经典系列汉化改版ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 - | ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 - |
| 已加入 {added} 款游戏 | Added {added} games |
| 批量添加游戏 | Batch Add Games |
| 浏览卡带 | Browse Carts |
| 清空 | Clear |
| 界面字体 | Interface Font |
| 立即重启并应用 | Restart Now & Apply |
| 调整顺序或移除游戏 | Reorder or remove games |
| 返回合集 | Back to Collection |
| 选择已保存，可立即重启或下次启动生效 | Selection saved; restart now or applies next launch |
| ＋ 新建合集 | + New Collection |

### 2.11 `slot\src\wifi_menu.rs` (24)

| 中文 | English |
|---|---|
| Wi-Fi 已改变，请重新确认网络和传输状态 | Wi-Fi changed; recheck network and transfer status |
| 不支持 | Unsupported |
| 使用已记住的密码 | Use remembered password |
| 删除 | Delete |
| 密码需 8–63 位或 64 位十六进制 | Password must be 8–63 chars or 64-digit hex |
| 已记住 | Remembered |
| 开放 | Open |
| 换页 | Page |
| 未找到网络，请重新搜索 | No network found; scan again |
| 未连接 | Not connected |
| 正在处理… | Processing… |
| 正在开启 Wi-Fi… | Enabling Wi-Fi… |
| 正在搜索… | Scanning… |
| 此网络认证方式暂不支持 | Authentication method not supported |
| 测试 | Test |
| 输入密码 · 已输入 {} 位 | Enter password · {} chars |
| 输入密码连接 | Enter password to connect |
| 连接 | Connect |
| 连接 Wi-Fi · {} | Connect Wi-Fi · {} |
| 连接失败 | Connection failed |
| 连接此开放网络 | Connect to this open network |
| 重新搜索附近网络 | Rescan nearby networks |
| 重新输入密码 | Re-enter password |
| 需要密码 | Password Required |

### 2.12 `slot\src\lan_saves.rs` (21)

| 中文 | English |
|---|---|
| 两台掌机需要选择相反的传输方向 | Both handhelds must choose opposite transfer directions |
| 存档已转入，请在游戏内读档 | Save imported; load it in-game |
| 存档已转出 | Save exported |
| 存档校验失败 | Save verification failed |
| 对方取消了传输 | Peer cancelled the transfer |
| 对方未确认写入 | Peer did not confirm write |
| 对方的局域网同步协议不同 | Peer uses a different LAN sync protocol |
| 接收已取消 | Transfer cancelled |
| 接收端改名 | Rename receiver |
| 操作已取消或超时 | Operation cancelled or timed out |
| 未找到主机，请确认在同一网络 | Host not found; ensure same network |
| 未找到另一台掌机 | No other handheld found |
| 未找到所选游戏 | Selected game not found |
| 本机有同名游戏，请先区分名称 | Local duplicate game names; distinguish them first |
| 本机没有内容相同的 ROM | No identical ROM on this device |
| 此游戏没有可传输的游戏内存档 | No transferable in-game save for this game |
| 游戏校验信息无效 | Invalid game checksum |
| 请先选择方向 | Choose a direction first |
| 请先选择游戏 | Select a game first |
| 连接已取消 | Connection cancelled |
| 连接状态已中断 | Link status interrupted |

### 2.13 `slot-ui\src\sticker.rs` (20)

| 中文 | English |
|---|---|
| BASEOS。中文字体：思源黑体 | BASEOS. Chinese font: Source Han Sans |
| GIGAHERZ 的 LCD3X。 | GIGAHERZ's LCD3X. |
| V90S 适配：Mr8rock | V90S adaptation: Mr8rock |
| V90S 适配：Mr8rock | V90S adaptation: Mr8rock |
| 伊萨卡制造 | Made by Ithaca |
| 作者：RYAN L MCINTYRE | Author: RYAN L MCINTYRE |
| 卡带音效来自作者童年的 | Cart sound effects come from the author's childhood |
| 原版屏幕效果改编自 | Original screen effects adapted from |
| 参阅使用说明。 | See the user guide. |
| 图标字体：NERD FONTS | Icon font: NERD FONTS |
| 型号：AGS-102 | Model: AGS-102 |
| 底层系统：PVAIBHAV 开发的 | Base OS: developed by PVAIBHAV |
| 底座：KNULLI 团队 | Base: KNULLI Team |
| 拟物美术：MARKUS | Skeuomorphic Art: MARKUS |
| 改版作者:@Bilibil仲冬临沧Novem | Chinese edition by: 仲冬临沧November (Bilibili) |
| 标题字体：汉仪像素11PX | Title font: HanYi Pixel 11PX |
| 模拟核心：MGBA 与 GPSP | Cores: mGBA & gpSP |
| 输入：5V{DC}1.5A | Input: 5V{DC}1.5A |
| 锂电池 | Li-ion Battery |
| 锂电池（{p}%） | Li-ion Battery ({p}%) |

### 2.14 `slot\src\pegasus.rs` (20)

| 中文 | English |
|---|---|
| Slot 有多个同名游戏 | Slot has multiple games with the same name |
| Slot 未找到同平台同名游戏 | Slot found no matching game on the same platform |
| 传输失败：{e} | Transfer failed: {e} |
| 名称编码错误 | Name encoding error |
| 在安卓助手输入此 IP | Enter this IP in the Android helper |
| 存档为空 | Save is empty |
| 存档传输完成 | Save transfer complete |
| 存档大小不同，已保留原进度 | Save sizes differ; kept original progress |
| 存档大小异常 | Unexpected save size |
| 尚未连接 | Not connected |
| 已连接天马助手 | Connected to SkyGarden helper |
| 数据超出范围 | Data out of range |
| 校验失败 | Verification failed |
| 正在发送存档 | Sending save |
| 正在连接 {} | Connecting to {} |
| 此游戏没有存档 | No save for this game |
| 测试卡 | Test Card |
| 请在安卓助手中选择存档 | Select a save in the Android helper |
| 请在安卓助手重新连接 | Reconnect in the Android helper |
| 连接已结束 | Connection ended |

### 2.15 `slot-ui\src\clock.rs` (19)

| 中文 | English |
|---|---|
| 10月 | October |
| 11月 | November |
| 12小时 | 12 hours |
| 12月 | December |
| 1月 | January |
| 24小时 | 24 hours |
| 2月 | February |
| 3月 | March |
| 4月 | April |
| 5月 | May |
| 6月 | June |
| 7月 | July |
| 8月 | August |
| 9月 | September |
| {name}{day}日 {} | {name} Day {day} {} |
| 上午 | AM |
| 下午 | PM |
| 协调世界时 | UTC |
| 设置时间 | Set Time |

### 2.16 `slot\src\frontend.rs` (18)

| 中文 | English |
|---|---|
| 修复存储卡？ | Repair memory card? |
| 全部主页按键恢复默认设置 | Reset all shelf buttons to defaults |
| 全部功能快捷键恢复默认设置 | Reset all shortcuts to defaults |
| 全部游戏按键恢复默认设置 | Reset all game buttons to defaults |
| 删除后无法撤销 | Cannot be undone |
| 删除此即时存档？ | Delete this save state? |
| 取消 | Cancel |
| 将重启，未保存的内存进度会丢失 | Will reboot; unsaved in-memory progress will be lost |
| 支持单键和双键组合 | Single buttons and two-button chords supported |
| 支持单键或 M + 按键组合 | Single button or M + button chords supported |
| 正在修复存储卡 | Repairing memory card |
| 正在关机 | Powering off |
| 正在缓存新标签 | Caching new labels |
| 正在重新启动 | Restarting |
| 重置 | Reset |
| 重置全部主页按键？ | Reset all shelf buttons? |
| 重置全部功能快捷键？ | Reset all shortcuts? |
| 重置全部游戏按键？ | Reset all game buttons? |

### 2.17 `slot-store\src\bindings.rs` (17)

| 中文 | English |
|---|---|
| A 键 | A Button |
| B 键 | B Button |
| L 键 | L Button |
| R 键 | R Button |
| 上一游戏列表 | Previous Shelf |
| 上一着色器 | Previous Shader |
| 上一调色板 | Previous Palette |
| 下一游戏列表 | Next Shelf |
| 下一着色器 | Next Shader |
| 下一调色板 | Next Palette |
| 保存即时存档 | Save State |
| 单击切换快进 | Tap to toggle Fast Forward |
| 增加亮度 | Increase Brightness |
| 截图 | Screenshot |
| 载入即时存档 | Load Save State |
| 连发 A | Turbo A |
| 连发 B | Turbo B |

### 2.18 `slot\src\lan_menu.rs` (17)

| 中文 | English |
|---|---|
| 云端同步 | Cloud Sync |
| 创建连接 | Create Connection |
| 加入连接 | Join Connection |
| 同步失败 · {error} | Sync failed · {error} |
| 备份本机进度并接收 | Back up local progress and receive |
| 对端 · {} | Peer · {} |
| 局域网同步 | LAN Sync |
| 已连接 {ip} | Connected to {ip} |
| 更换 Wi-Fi | Change Wi-Fi |
| 本机转出 | Export from Local |
| 本机还没有可转出的存档 | No local save available to export |
| 正在同步… | Syncing… |
| 正在寻找另一台掌机… | Looking for another handheld… |
| 等待对方选择游戏 | Waiting for peer to choose a game |
| 转入本机 | Import to Local |
| 连接已中断 | Connection interrupted |
| 选择转出的游戏 | Select game to export |

### 2.19 `slot\src\save_ui.rs` (17)

| 中文 | English |
|---|---|
| 写入失败，请检查存储卡后重试 | Write failed; check memory card and retry |
| 只读，请关机后在电脑检查存储卡 | Read-only; power off and check the card on a PC |
| 存储卡与存档 | Memory Card & Saves |
| 已恢复备份，下次进入游戏时载入 | Backup restored; loads next time you enter the game |
| 恢复上一份备份？ | Restore previous backup? |
| 恢复失败，未找到有效备份或存储卡不可写 | Restore failed; no valid backup or card not writable |
| 恢复所选游戏上一份备份 | Restore previous backup for selected game |
| 拔卡或重置后，未写入的内存进度无法找回 | Removing the card or resetting loses unsaved in-memory progress |
| 未发现写入错误 | No write errors found |
| 检测失败，请关机后在电脑检查存储卡 | Check failed; power off and inspect card on PC |
| 检测通过；请进入游戏后重试保存 | Check passed; enter game and retry saving |
| 此游戏和核心暂无有效的上一份备份 | No valid previous backup for this game and core |
| 状态：{status} | Status: {status} |
| 确认恢复所选游戏的存档 | Confirm restoring the save for the selected game |
| 请先返回主页，选中游戏后恢复备份 | Return to shelf, select a game, then restore backup |
| 重新检测并重试保存 | Recheck and retry saving |
| 重试失败，进度仍在内存中，请检查存储卡 | Retry failed; progress in memory, check card |

### 2.20 `slot\src\wifi_radio.rs` (17)

| 中文 | English |
|---|---|
| 保存的网络信息无效，请重新输入密码 | Saved network info invalid; re-enter password |
| 密码应为 8–63 个字符或 64 位十六进制密钥 | Password must be 8–63 characters or a 64-digit hex key |
| 已退出联网设置 | Exited network settings |
| 找不到无线服务 | Wireless service not found |
| 搜索失败，请重新搜索 | Search failed; please scan again |
| 无法开启 wlan0，请重新搜索 | Cannot bring up wlan0; scan again |
| 无法添加无线网络 | Cannot add wireless network |
| 无法监听扫描结果 | Cannot listen to scan results |
| 无线扫描失败，请重试 | Wi-Fi scan failed; please retry |
| 无线服务未能应用网络设置 | Wireless service could not apply network settings |
| 未能获取 IP 地址 | Could not obtain IP address |
| 正在搜索附近的 Wi-Fi… | Scanning nearby Wi-Fi… |
| 此网络的认证方式暂不支持 | Authentication method not supported |
| 网络已变化，请重新选择 | Network changed; select again |
| 获取 IP 地址已取消或超时 | IP address request cancelled or timed out |
| 请先输入 Wi-Fi 密码 | Enter the Wi-Fi password first |
| 连接失败，请检查密码或信号后重试 | Connection failed; check password or signal and retry |

### 2.21 `slot-store\src\gb_palette.rs` (16)

| 中文 | English |
|---|---|
| DMG 经典绿 | DMG Classic Green |
| GB 口袋版 | GB Pocket |
| GB 背光版 | GB Backlit |
| GBC 反色 →B | GBC Invert →B |
| GBC 棕色 ↑ | GBC Brown ↑ |
| GBC 橙色 ↓A | GBC Orange ↓A |
| GBC 淡黄 ↓ | GBC Pale Yellow ↓ |
| GBC 深棕 ↑B | GBC Dark Brown ↑B |
| GBC 深绿 →A | GBC Dark Green →A |
| GBC 深蓝 ←A | GBC Dark Blue ←A |
| GBC 灰色 ←B | GBC Gray ←B |
| GBC 红色 ↑A | GBC Red ↑A |
| GBC 绿色 → | GBC Green → |
| GBC 蓝色 ← | GBC Blue ← |
| GBC 黄色 ↓B | GBC Yellow ↓B |
| 自动 | Auto |

### 2.22 `slot\src\phone_transfer.rs` (14)

| 中文 | English |
|---|---|
| 互传文件已与掌机一致 | Transferred files match the handheld |
| 互传记录与此游戏不符 | Transfer record does not match this game |
| 互传记录损坏 | Transfer record corrupted |
| 仅支持标准 GBA 电池存档容量 | Only standard GBA battery save sizes are supported |
| 存档写入校验失败 | Save write verification failed |
| 存档大小不同，已保留掌机进度 | Save sizes differ; kept handheld progress |
| 导入完成，下次从游戏内读档 | Import complete; load it in-game next time |
| 已完成上次中断的导入 | Resumed the interrupted import |
| 已导出到 Transfer/GBA | Exported to Transfer/GBA |
| 待导入的存档校验失败 | Pending save failed verification |
| 手机存档导入未完成，请在互传菜单重试 | Phone save import incomplete; retry in Transfer menu |
| 文件超出支持大小 | File exceeds supported size |
| 无法建立备份目录 | Cannot create backup directory |
| 游戏文件为空 | Game file is empty |

### 2.23 `slot\src\link_start.rs` (10)

| 中文 | English |
|---|---|
| 双方的游戏版本或平台不同 | Game versions or platforms differ |
| 双方需要选择相同的模拟核心 | Both players must select the same core |
| 对方已断开连接 | Peer disconnected |
| 已取消 | Cancelled |
| 无法读取本机游戏，请检查存储卡 | Cannot read local games; check memory card |
| 无线网络启动失败 | Failed to start wireless network |
| 未找到其他玩家 | No other player found |
| 未收到游戏信息，请确认双方联机版本 | No game info received; check both Link versions |
| 正在启动无线网络 | Starting wireless network |
| 正在寻找另一位玩家 | Looking for another player |

### 2.24 `slot\src\label_menu.rs` (9)

| 中文 | English |
|---|---|
| 下载已中断，请重试 | Download interrupted; please retry |
| 下载当前卡带标签 | Download current cart label |
| 卡带标签 | Cart Labels |
| 批量补齐缺失标签 | Batch Fill Missing Labels |
| 无法启动下载 | Cannot start download |
| 正在停止下载… | Stopping download… |
| 正在连接图库…　B 停止 | Connecting to art library…   B Stop |
| 请先退出联机 | Exit Link Play first |
| 连接 Wi-Fi | Connect Wi-Fi |

### 2.25 `slot\src\lan_linkslot.rs` (9)

| 中文 | English |
|---|---|
| linkSlot 封包长度无效 | Invalid linkSlot packet length |
| 传输封包太大 | Transfer packet too large |
| 存档封包长度或顺序无效 | Invalid save packet length or order |
| 对方已取消 | Peer cancelled |
| 对方未接受存档 | Peer did not accept the save |
| 未收到 linkSlot 存档传输协议 | No linkSlot save transfer protocol received |
| 没有收到完整的游戏内存档 | Incomplete in-game save received |
| 游戏名称太长 | Game name too long |
| 请在 linkSlot 选择含有游戏内存档的传输 | Choose a transfer with an in-game save in linkSlot |

### 2.26 `slot-ui\src\shot_viewer.rs` (7)

| 中文 | English |
|---|---|
| 多选 | Multi-select |
| 已选 {} 张 | {} selected |
| 放大 | Zoom In |
| 查看 | View |
| 移动 | Move |
| 缩小 | Zoom Out |
| 选中 | Selected |

### 2.27 `slot\src\label_downloads.rs` (7)

| 中文 | English |
|---|---|
| {e} · 已下载 {added} 张 | {e} · {added} downloaded |
| 已下载 {added} 张，未匹配 {missed} 款 | Downloaded {added}, unmatched {missed} |
| 已停止，已下载 {added} 张 | Stopped; {added} downloaded |
| 无法启动封面下载工具 | Cannot start cover download tool |
| 无法建立下载工具运行目录 | Cannot create download tool runtime dir |
| 没有需要下载的标签 | No labels to download |
| 请重新复制 System/slot-art | Copy System/slot-art again |

### 2.28 `slot-store\src\slot_state.rs` (4)

| 中文 | English |
|---|---|
| 无壁纸 | No Wallpaper |
| 随机 | Random |
| 默认 | Default |
| 默认模糊 | Default Blur |

### 2.29 `slot-ui\src\polaroids.rs` (4)

| 中文 | English |
|---|---|
| {} 分钟前 | {} min ago |
| {} 小时前 | {} hours ago |
| 刚刚 | Just now |
| 读取 | Load |

### 2.30 `slot\src\link_room.rs` (4)

| 中文 | English |
|---|---|
| 对方拒绝了切换 | Peer rejected the swap |
| 对方没有这张卡 | Peer does not have this cart |
| 对方现在无法切换 | Peer cannot swap right now |
| 此平台不支持联机 | Link Play unsupported on this platform |

### 2.31 `slot-ui\src\power_menu.rs` (3)

| 中文 | English |
|---|---|
| 修复存储卡 | Repair Memory Card |
| 关机 | Power Off |
| 重新启动 | Restart |

### 2.32 `slot\src\museum_grid.rs` (3)

| 中文 | English |
|---|---|
| A 勾选　 L/R 跳字母　 START 配对　 B 返回 | A Select   L/R Jump   START Pair   B Back |
| {}   {}/{}   已选 {} | {}   {}/{}   {} selected |
| 勾选配对游戏 | Select paired games |

### 2.33 `slot\src\museum_wifi.rs` (2)

| 中文 | English |
|---|---|
| 家 | Home |
| 此功能需要 RGSP 无线网卡 | Requires RGSP wireless adapter |

### 2.34 `slot\src\wlan_power.rs` (2)

| 中文 | English |
|---|---|
| 无法开启无线网卡 | Cannot enable wireless adapter |
| 联网已取消 | Network cancelled |

### 2.35 `slot-store\src\progress_dir.rs` (1)

| 中文 | English |
|---|---|
| 长标题..  | Long title..  |

### 2.36 `slot\src\desktop_network.rs` (1)

| 中文 | English |
|---|---|
| 网卡地址列表无效 | Invalid MAC address list |

### 2.37 `slot\src\link_wifi.rs` (1)

| 中文 | English |
|---|---|
| 测试卡带 | Test Cartridge |

### 2.38 `slot\src\session.rs` (1)

| 中文 | English |
|---|---|
| LinkSave 存档导入 | LinkSave Import |
