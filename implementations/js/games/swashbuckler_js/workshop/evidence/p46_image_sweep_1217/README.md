# P46 — Swashbuckler 全网镜像搜索 × 构建一致性判定（2026-12-17）

问题（用户）："是不是这一版镜像的原因，没有别的敌人？"——全网镜像搜证。

## 网络面（如实登记）
本会话出网仅通 `mirrors.apple2.org.za`（聚合 Asimov/Diskware/Collection_4am/A2CAMS(apple.cabi.net)/textfiles/bitsavers）；
archive.org、8bit.figuex.com、a2puresoftware、appletopia、DDG 均连接超时（000）。范围限制照登。

## 站点扫描结果（前缀 `https://mirrors.apple2.org.za/`）
- `ftp.apple.asimov.net/images/games/action/`：7 件——`swashbuckler.dsk`（母盘=1982 Datamost）/
  `Swashbuckler (clean rip from original disk).dsk` / `Swashbuckler (4am crack).zip` / `swashbuckler+.dsk` /
  `swashbuckler.po`（Sledge Hammer）/ `Swashbuckler.nib`（原始 nibble）/ `SWASHBUCKLER SOURCE PANASONIC.DSK`（源码盘）。
  **全部已在本地 `/tmp/a2fetch`，哈希=P34 登记。**
- `ftp.apple.asimov.net/images/games/file_based/`：**2 件新镜像**（本会话下载，哈希见 `new_dsk_hashes.txt`，镜像不入库）：
  `Bilestoad_Swashbuckler.dsk`、`Jouster_BeachHead_Swashbuckler.dsk`。
- `apple.cabi.net/Games/`（A2CAMS 全目录 + Action/8bit/A2GameCracks 子目录）：无 Swashbuckler 条目。
- `Collection_4am/` 顶层、Diskware 顶层：无命中（Diskware 卷索引为 JS 渲染未逐卷下钻——限制照登；
  Diskware 各卷本就是同族母盘的再收录）。
- **`swashbuckler+.dsk` 目录解密**：DOS 目录 4 项 HELLO/SUPERFALCONS/SWASHBUCKLER/DIG DUG——
  是盗版三合一拼盘（各游戏 122/97 扇区内嵌 nibble 图），**不是**"更完整另一版"。

## 构建对拍（`build_poke_out.txt`，判据=母盘 ROM 的 $1700 指针表 112B（36 项+空哨兵）与 $1E00 姿表 80B 原字节窗搜索）
| 镜像 | 姿表窗 | $1700 表窗 |
|---|---|---|
| swashbuckler.dsk（母盘） | @0x4e00 80B 全等 | @0x4700 112B 全等 |
| Swashbuckler (clean rip) | @0x4e00 80B 全等 | @0x4700 112B 全等 |
| swashbuckler.po（Sledge Hammer） | @0x4100 80B 全等 | @0x4800 112B 全等 |
| Bilestoad 合盘（新） | @0x1c607 80B 全等 | @0x1cd07 112B 全等 |
| Jouster+BeachHead 合盘（新） | @0x3807 80B 全等 | @0x3f07 112B 全等 |

（+.dsk 与 .nib 全程密文/位编码，窗口不可见，不参与本判据；+.dsk 已由目录定性为拼盘。）

## 结论
**不是镜像的锅。**可判读的 5 份独立来源镜像（原厂盘×2、两种破解、两种合盘）+ P38 内存镜像 = 6 份，
36 项精灵指针表与姿表**逐字节全等**——公开流通的 Swashbuckler 只有一个构建，
蝎子从未被编入任何一个出货/破解版本。若未来在 archive.org 可达网络里发现新镜像，重跑本判据即可
（`node build_poke.js <dsk...>`，见本目录）。

## 写域
本目录 4 件（README/SHA256SUMS/build_poke_out.txt/new_dsk_hashes.txt，另附复用判据脚本 build_poke.js）＋ HANDOFF §37。
镜像本体不入库（版权卫生）；新下 2 盘在 `/tmp/a2fetch/`。零引擎改动。

## 补充："不限 1982 版本"判定（later_version_probe.txt）
- 作者源码盘即作者最终状态：MASTER.ASM 解码得主程序体 `.IN "SWASHBUCKLER VER 3.1"`（在盘、闭包完整）；
  全树 29 件里 SCORPION/SPIDER 字样只在 ALL.SRC 形状数据声明处出现，**代码从未接线**
  ——蝎子出场逻辑不存在于任何"作者写过的版本"，不是被 .IF 关闭的半成品。
- 可达流通面无 >3.1 版本号痕迹；A2CAMS 无本作条目。
- 不可达面照登：archive.org 集合与苹果以外的移植平台（若存在）本机网络无法证伪，不下"全网绝无"断言。
- 推论：想让手册兑现只能"忠实补完"：蜘蛛图形已在出货 36 姿表内（仅缺接线代码，零新素材）；
  蝎子需解 ALL.SRC .HS（有转义坑，P44 已登记）。均属偏离 1982 原版的扩展层，默认不做，开关控制须用户裁决。
