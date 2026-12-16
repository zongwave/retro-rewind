# P34 盘系溯源对拍（2026-12-16）

**一句话**：`docs/ANALYSIS.md §3` 的"外部溯源——本环境未能完成"在 **provenance（盘系身份）部分收口**：
通过本环境**实测可达**的 `mirrors.apple2.org.za`（Apple II 标准软件归档 Asimov 的完整镜像站），
把本仓库的母盘、破解盘、`.po` 逐一钉到公开归档中的**具名变体**，并找到原始 `.nib` 与 "clean rip" 候选引导盘。
盘系亲缘已逐字节对拍（可复现，`node p34_provenance.js /tmp/a2fetch` exit 0）。

## 发现路径（2026-12-16，本环境实测）
1. 旧 §3 表只测过 archive.org / IFCC / DDG / apple2.org / planetemu / github 等，**从未纳入 `mirrors.apple2.org.za`**；
   本会话对一批"新增"Apple II 归档端点做 7s 超时探活 → **`https://mirrors.apple2.org.za/` = 200（20KB）**。
2. 镜像根含 `ftp.apple.asimov.net/`（Apple II 标准软件归档）与 `Collection_4am/`（4am 破解记录）。
3. 导航 `…/ftp.apple.asimov.net/images/games/action/`（537KB 列表页）→ 命中 **6 份 Swashbuckler 变体 + 源盘**。

## 变体清单与身份钉值
URL 前缀 = `https://mirrors.apple2.org.za/ftp.apple.asimov.net/images/games/action/`

| 归档文件 | sha256(前12) | 身份结论（与本仓库登记逐位全等） |
|---|---|---|
| `swashbuckler.dsk` | `8f75b435a986` | **= 本仓库母盘 `workshop/Swashbuckler.dsk`**（IMAGES.md `8F75B435…` 全等；也 = 归档 `(1982)(Datamost).do`） |
| `Swashbuckler (4am crack).zip`→`…dsk` | `852198e466ab` | **= 本仓库破解盘 `/tmp/swashld/Swashbuckler_crack.dsk`**（`852198e4…` 全等）；包内含 4am 读取文件 |
| `swashbuckler.po` | `d4757ec76086` | **= 本仓库 `Swashbuckler.po` == `[m instructions Sledge Hammer].do`**（IMAGES.md `D4757EC7…` 全等） |
| `Swashbuckler (clean rip from original disk).dsk` | `c5e145fdf036` | 与母盘仅差 **472B**（全在引导/目录/加载轨）——"clean rip"候选引导盘 |
| `swashbuckler+.dsk` | `90912822485b` | 另一来源转储（与母盘差 ~77%） |
| `SWASHBUCKLER SOURCE PANASONIC.DSK` | `82dd146c67be` | "PANASONIC source" 标签版；系统区重排（T17/S00 头 `0xc4`） |
| `Swashbuckler.nib` | `b3f3750b4640` | **原始 nibble 盘（232,960B）——§3 待办 #5「找到原始 .nib」达成** |

## 4am 读取文件铁证（`Swashbuckler (4am crack).zip` 内 `.txt`，2018-10-06，Passport 自动破解、未改原盘字节）
- 名称 `Swashbuckler`；类别 action；年份 **1982**；作者 **Paul Stephenson**；发行商 **Datamost**；平台 **Apple ][+ 及更新**；介质 5.25″ 单面；OS **DOS 3.3**；卷号 `DISK VOLUME 254`。
- Passport 转述："The disk was copied successfully, but Passport did not apply any patches … This disk is protected, but the RWTS can also read unprotected disks" —— 保护形态=自定 RWTS/系统区，**与我们既定结论吻合**（T00/S00 自定引导、无标准 DOS 3.3 boot、T13/T25 逐字节重复、目录 bit7 被剥/碎片左移）。

## 盘系亲缘结论（逐字节，全 143,360B；`node p34_provenance.js /tmp/a2fetch` 复核）
| 对比 | 差分 | 判读 |
|---|---|---|
| master ↔ clean | 472B | **同一次物理转储的后代** |
| master ↔ crack | 518B | 同上（4am Passport 修整量级） |
| clean ↔ crack | 169B | 两者最接近 |
| master ↔ .po | 79,181B（~55%） | 与旧 `.po` 半破差异记录一致 |
| master ↔ `+.dsk` | 109,733B（~77%） | 另一来源转储 |
- master↔clean 的 472B **全部位于** `T00=255,T01=16,T02=10,T03=1,T17=108,T18=82`：**游戏数据轨 T04–T16 / T19–T35 逐字节相同**，差异只集中在自定引导、VTOC/目录（T17）与加载器文本（T18）⇒ "clean rip" = **同一游戏数据 + 被重新整理/修补的 DOS 系统区**。
- 六 `.dsk` 的 `T00/S00` 前 24 字节全等 = `01a527c909d018a52b4a4a4a4a09c0853fa95c853e18adfe`（`LDA $27;CMP #$09…` 自定引导，非标准 DOS boot），与旧分析"无 DOS 3.3 卷标志"逐字吻合；`T17/S00` VTOC 头在 5 个 `.dsk` 上 = `04 11 0f 03`（catT=17 catS=15 vol=3），source 版 = `c4`（系统区重排）。

## 对本仓库任务的意义
1. **§3 溯源由"阻塞"转"provenance 收口"**：母盘=Asimov `swashbuckler.dsk`（Datamost **1982**, Paul Stephenson）；破解盘=**4am Passport crack**（2018-10-06，未打补丁）；`.po`=**Sledge Hammer** 变体（呼应 §3 关键词 "SMASHING SLEDGEHAMMER"）。
2. **IMAGES.md「`(1982)(Datamost).do` == 母盘」获得外部归档侧独立确认**（母盘身份一致）。
3. **路由 (c)（字节级/仿真 golden）首次获得物证基础**：`Swashbuckler.nib`（原始 nibble）与 `(clean rip).dsk` 可作为 Apple II 仿真挂载候选（apple2js 动态取证栈，P8 已用）。**本环境未做 boot 评估**——属新大块工作（另会话），此处只钉住"材料可及 + 精确 URL/哈希"。
4. **版权卫生**：磁盘镜像一律**不入库**；本目录只存哈希、URL、diff 统计与结论；文件本体在 `/tmp/a2fetch`（可按下方命令重拉、逐字节复现）。

## 复现命令
```bash
cd /tmp && mkdir -p a2fetch && cd a2fetch
base=https://mirrors.apple2.org.za/ftp.apple.asimov.net/images/games/action
for f in \
  "swashbuckler.dsk|swashbuckler.dsk" \
  "swashbuckler%2B.dsk|swashbuckler+.dsk" \
  "Swashbuckler%20%28clean%20rip%20from%20original%20disk%29.dsk|Swashbuckler (clean rip).dsk" \
  "Swashbuckler%20%284am%20crack%29.zip|Swashbuckler (4am crack).zip" \
  "swashbuckler.po|swashbuckler.po" \
  "SWASHBUCKLER%20SOURCE%20PANASONIC.DSK|SWASHBUCKLER SOURCE PANASONIC.DSK" \
  "Swashbuckler.nib|Swashbuckler.nib" ; do
  u="${f%%|*}"; n="${f##*|}"; [ -f "$n" ] || curl -s -o "$n" "$base/$u"
done
[ -d "4am/Swashbuckler (4am crack)" ] || unzip -o -q "Swashbuckler (4am crack).zip" -d 4am
node <repo>/implementations/js/games/swashbuckler_js/workshop/evidence/p34_provenance_1216/p34_provenance.js /tmp/a2fetch
# 预期: PASS（20+ 断言全中）
```

## 关联更新
- `docs/ANALYSIS.md §3` —— 追加「2026-12-16 溯源突破」块（见其文末）。
- `HANDOFF-Swashbuckler.md §24` —— 本 P 记录。
- 本目录 = `p34_provenance.js`（对拍脚本，可复跑）+ `README.md` + `SHA256SUMS.txt`。
