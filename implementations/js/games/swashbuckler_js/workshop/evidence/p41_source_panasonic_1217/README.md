# P41 — SWASHBUCKLER SOURCE (PANASONIC) 盘源码提取收口（2026-12-17）

盘：`/tmp/a2fetch/SWASHBUCKLER SOURCE PANASONIC.DSK`
sha256 `82dd146c67beafb62eb4685bec136e733afb9d03a37201f2174b1611daa1df15`（＝P34 溯源登记的同一份，DOS 3.3 镜像 143,360B）。
版权卫生：镜像与提取文件本体**不入库**（逐字节＝盘内容），本目录只存工具、清单、哈希与结论；
提取产物在 `/tmp/swash_src5/`（29 件，逐文件 sha256 见 `source_files_manifest.txt`）。

## 结论
1. **盘内是 Editor Assembler tokenized 源码全套 29 个文件**（非 ASCII 源，含 $87/$88/$8a 等 token 与 2 字节行链指针）。
2. **敌人职业源盘级权威确认**：MASTER.ASM 的 `.IN` 清单串起
   `FENCER.SRC / CLUB.SRC / PEG.SRC / AXE.SRC / STICK.SRC / SPEAR.SRC / ALL.SRC`——
   六个武器职业（剑/棍/钯/斧/棒/矛）各有独立源文件；`.SRC` 内为 `.HS` 十六进制精灵形状串
   （如 AXE.SRC 的 AXE1..AXE7 块），即 P38 精灵库的上游作者源。
3. **该盘数据扇区布局勘破（本包核心发现）**：目录/VTOC/T-S list 均为标准 DOS 3.3，
   但**数据扇区是 raw 256B 纯数据——没有 DOS 3.3 的 3 字节链头（nextT,nextS,used），
   T/S 表序即文件序，每扇区全 256B 都属文件内容**。
4. 旧提取产物 `/tmp/swash_src4`（前会话 extract4，"三处修复"后）**全部 29 件均有损坏**，不可引用：
   它按标准 DOS 3.3 模型每扇区砍掉前 3 字节（例：MASTER.ASM 第 1 段尾 "SWA"+第 2 段头 "SHB"
   被拆掉中间 3 字节，产出 `SWAUCKLER.OBJ` 这种原盘不存在的"拼写错误"）；
   对 byte0==0x00 的数据扇区还会误判为末扇区并按内容字节截断（SWASHBUCKLER VER 3.1 因此少 619B）。

## 判据链（可复核）
- A 缝合连续性：MASTER.ASM 数据扇区 13:e 末 3B=`53 57 41`("SWA")，13:d 首 3B=`53 48 42`("SHB")，
  原样拼接＝`.TF$800 … .TF SWASHBUCKLER.OBJ,D2` 完整指令；砍头模型产出断名 "SWAUCKLER"。
- B 扇区记账：29/29 文件 T/S 条目数 == 目录扇区数-1（含 43 扇区的 VER 3.1＝42 数据扇区，
  raw 拼接 10752B 恰收满；砍头模型只有 10007B）。
- C 结构解析：按 EAC 行记录（2B 行链指针 + token + $00 终止）解析，src5 全文件解析严格不早于
  src4 且 MASTER.ASM/LOADER.TXT/SWASH.MAC 等 16 件一路干净解析到零填充区；src4 记录数全线更少。
- D 损坏刻画：13/29 文件满足 `src4 ≡ src5 每 256B 扇区砍前 3B`（逐字节相等）；
  其余 16 件是"砍 3B＋byte0==0 扇区再截断"的叠加，无一例外皆属 extract4 模型错。

## 工具与复现
```
node dsk_source_extract.js "/tmp/a2fetch/SWASHBUCKLER SOURCE PANASONIC.DSK" /tmp/swash_src5
```
输出 29 文件 + manifest（名称|TS指针|目录扇区数|数据扇区数|字节|尾零|逻辑长|sha256|与src4对照）。
自检：连跑两次产物逐字节相同；438 数据扇区无跨文件重复占用；无扇区越界。

## 边界（本包不证明）
- 不证明 tokenized 源的完整反汇编（下一步工作）；不证明盘上存在第 30 个文件（目录 7×N 项已全枚举，
  VTOC 位图与 438 占用扇区一致性未逐位审计，仅做了文件间碰撞检查）。
- 尾零区（pad0）与"逻辑长"仅为观察值；EAC 自有 EOF 语义，未逐文件核对行链终点。
- `/tmp` 非持久：镜像重拉命令见 `../p34_provenance_1216/README.md`。

## 补充（P44 追加，2026-12-17）
ALL.SRC 声明 8 个低位生物形状含 `SCORPION/SCORPION1/SPIDER/SPIDER1`（各 18-19 行 .HS）——
**蝎子/蜘蛛在作者源里有真实字节**，但 P38 已证出货二进制 $1700 表无蝎子姿、蜘蛛姿(0)未显示。
"源盘有 vs 出货没有"的归因详见 `../p44_source_manual_gap_1217/README.md`。
