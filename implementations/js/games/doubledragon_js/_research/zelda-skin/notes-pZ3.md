# notes-pZ3 — 阶段②：林克皮肤（替换 Billy，1P 槽 0）V1 静态门／V2 派生 ROM／V3 实机对拍

批号 P-Z3（本目录自记，不进 HANDOFF 号段）。承接：P-Z2 逐帧重建（`notes-pZ2.md`）、线主阶段②口径
（六条硬约束＋V1/V2/V3 三条验收＋隔离红线，2026-12-20 转达）、试点裁决（先林克换 Billy，验收＝动作序列
可运行不是静态截图）。**零规则**：`_research/zelda-skin/**` 之外零写入；`tapes/`、`idiom/`、`machines/`、
`workshop/**`、`implementations/rust/**`、`specs/gamediff/**` 只读；原 ROM/CHR 未动；HANDOFF 未动。
级别标注：〔实测〕＝本目录给复算命令；〔入库〕＝给仓库路径；公开资料不在此出现（素材全部自绘）。

## 0. 一页结论

| 验收 | 结论 | 承重读数 |
|---|---|---|
| V1 静态（六相逐枚清单＋位图＋pal 归属，工具产） | **已证**：六相 399 装载帧静态门全 0；六相并集 **58 枚全 R0**（上限 87） | `dumps/v1_gate.txt`；牙 5/5 红 `dumps/v1_teeth.txt` |
| V2 装配（派生 ROM，不写原 CHR） | **已证**：只改 CHR 766 字节（⊆62 枚×16B）；PRG 段逐字节＝原；原 ROM 前后 sha 相等 | `out/DERIVED.md`＋`out/link_chr_patch.json`；派生 sha `a3dcc7f6…` |
| V3 实机（同带重放，枚清单差集为空＝承重） | **已证**：W1 逐字节 diff=0（52203 行）、W2 全槽 OAM 摘要 8185 帧失配 0、W3-W7 全 PASS；PNG 只初筛 | `dumps/v3_report.txt`；牙（含行为突变红）`dumps/v3_teeth.txt` |
| 过关与倒地两处完整 | **已证（图形未动形态）**：过关段 9 枚 R1 逐字节＝原版（W6），其清单两机器全同（W1）；倒地窗 80 装载帧静态门 0 | 同上；★过关段外观仍是 Billy（见 §6 缺口①） |

## 1. 素材与预算〔实测〕

- 素材＝`skin_tiles.js` 逐枚 8×8 字典（**62 枚**＝六相并集 58＋跳跃窗独有 4：`$55 $64 $68 $78`；
  **无一枚 ≥$80**）。不是整幅立绘切片：每枚独立落笔、逐枚有部件注释；格位组合表＝原版实测组合表
  （`dumps/*_seq.txt`），装配器不改它。
- IP 边界（线主 §二）：BotW/Zelda 官方图**不描摹、不取色、不截取**；只取可描述特征（尖顶帽垂向脑后／
  露耳／齐耳长发／束腰长衣／斜挎带／圆盾／短剑），每张枚注释＝我们自己画的依据。
- 落地器两件（画素材的机器骨架，可复算）：`skin_snap.js`＝墨形**只增不退**（R1 补：原版有墨处皮肤必须
  有墨，就近取色；R2 删：原版无墨处默认删掉，白名单 ADD 逐枚列明理由——帽尖/耳朵/盾缘）；
  `skin_edges.js`＝四边着墨 ⊇ 原版（接缝不断）。现值：snap 动过 0/62、edges 退墨 0（幂等已复跑验证）。
- 预算：六相并集 58 枚 ≤ 87（线主预算上限＝原版实测 87/128）且全落常驻半 R0；未触线主"超出/落 R1
  先停手"的触发条件。皮肤相对原版**新增墨格 925**（"增"的量，登记不判——见 §5 G2 定义）。
- 调色板〔实测，P-Z2 读数沿用〕：字典枚在六相里只用 pal0/pal1（G4/W5=0）；**pal1 第 2/3 色是红/粉**
  （`skin_pal.js` 实测 $3F12/$3F13），同一枚在不同相位随 attr 落 pal0/pal1 ⇒ 上衣在蓝/红之间跳色。
  经典绿衣要改 attr 或调色板表＝动 PRG 数据，超试点边界，已按口径登记不做。

## 2. V1：六相窗采集＋静态门〔实测〕

- 相位窗＝`phase_report.js` l4 相位表的 ★PICK 行（工具产，不手挑）：站立 14717-15109／行走 7629-7691／
  攻击A(拳) 13757-13891／攻击B(踢) 8665-8681／受击 7201-7225／倒地 12773-12931；附加：跳跃 15111-15145、
  过关 15153-15193。采集 `bash v1_capture.sh`（八窗并行）→ `dumps/v1_seq_*.txt`（逐帧枚清单＋CHR 偏移）。
- 静态门 `node skin_check.js --mode=gate --seq=<六相>`（每相**每装载帧**全跑，不抽样）：
  - G1 字典完整性=0；G2 墨形不退（逐枚逐像素「原版有墨⇒皮肤有墨」，盘上原版字节）=0；
    G4 调色板槽 ⊆{0,1}=0；G5 字典逐枚（非全空＋≤3 图色＋行法）违例=0；
  - G6 预算门：六相并集=58（R0 58／R1 0）≤87 ⇒ PASS。装载帧合计 399。
  - V1 枚清单（工具产）在 `dumps/v1_gate.txt`：站立 29／行走 18／拳 9／踢 24／受击 10／倒地 6 枚。

## 3. V1 牙（先勘正：旧版三个门是**构造性没牙**，照登）

首版（本批早些时候）的 G1/G2/G3 跑"故意错画"只红 1/4，自查根因：

| 缺陷 | 机理 | 证据 |
|---|---|---|
| 旧 G1「两路渲染清单相等」**恒 0** | 两路渲染吃**同一张**枚清单⇒结构上不可能不等＝空门 | 代码 review＋teeth T4 手改清单才红 |
| 旧 G2「格级墨存在性」盲区 | 抹掉整枚时若同格还有别的枚有墨，格子照样"有墨"；站窗 `$15` **109/109 全重叠** | 旧 teeth T1 实测不红 |
| 旧 G3「交界相接点」盲区 | 抹同格上半行不动交界行（行7/行0） | 旧 teeth T3 实测不红 |

重写后（现版）＝一条真规则「逐枚逐像素墨形不退」（snap R1 的机器化）＋完整性/槽合法/预算。
牙五案例**目标枚从窗数据现选**＋**可达性断言**（突变没落在被检数据上＝案例直接 FAIL，防空变异）：
E1 整枚画空（$01，191 帧用到）／E2 抹上半（半枚）／E3 字典偷换（对调 $01/$40 位图）／E4 注入非法
'4' 色／E5 删字典项 ⇒ **5/5 红**（`dumps/v1_teeth.txt`，含命令）。

## 4. V2：装配派生 ROM〔实测〕

`node skin_asm.js`：字典→2bpp 交错 16B；tile→文件偏移取运行期读数（MMC3 1K 页寄存器，不是
`CHR0+tile*16`）；只写 `out/**`；落盘前后各读一次原 ROM sha 断言未变；断言 PRG 段逐字节＝原、CHR 段≠原。
读数（`out/DERIVED.md`）：原 ROM `0d2d2bd0…`（262160B）→派生 `a3dcc7f6…`；改动字节 766（上限 62×16=992，
差额＝与原版恰好同字节的行）；`out/link_chr_patch.json` 逐枚 old/new 十六进制。
副作用登记（DERIVED.md 照登）：R0 常驻半被改＝凡引用这些 tile 序号的**其它**精灵同样变样；本带实测除槽 0
外谁用了这些号未逐一归属（未观测≠无）。

## 5. V3：同带双机器实机对拍〔实测〕

通道：`billy_attr.js` 加 `--rom=`（把派生 ROM 喂进同一台机器/同一条带）＋ `--dmaout=`（逐帧 256B OAM
摘要：DMA 时＋帧末，覆盖全 8 槽）。两条全跑 l4 带 7009..15193（`node billy_attr.js --mode=seq …
[--rom=out/dd2_link_skin.nes] --out=… --dmaout=…`），再 `node skin_v3.js`：

| 门 | 读数 |
|---|---|
| W1 枚清单差集为空 | 两份 seq 读数件（52203 行，含 tile/attr/H/V/Y/X/CHR偏移/槽表）**逐字节 diff=0** |
| W2 整页 OAM | 8185 帧 × (DMA+帧末) 摘要失配 **0** |
| W3 盘上 CHR＝字典 | 对拍 62 枚，像素差 **0** |
| W4 无空枚/半枚（盘上字节 ⊇ 原版） | 检查 122 枚退墨 **0**；「原版本就无墨」枚次 0；覆盖 38386 枚次 |
| W5 皮肤枚 pal ⊆{0,1} | 字典枚违例 **0**；信息：非字典枚（SPEC 段原版行为）用 pal2/pal3 枚次 188（例 f8521 `$f0` pal3）——皮肤责任外，只登记 |
| W6 改动字节 ⊆ 字典 62×16B | 改动 766 越界 **0** ⇒ 过关段 9 枚 R1（af/be/bf/ce/cf/dd/de/df/ee）逐字节＝原版 |
| W7 朝向 | 字典枚带 H 枚次 **18061**（翻转路径被新素材真实走到；左右共用同一批 tile＝P-Z2 已证）。旧版"镜像自检"是恒等式摆设，已拆 |
| W8 逐相枚数 | 站立 10-11／行走 11／拳 9／踢 9-13／受击 10／倒地 6（两机器相等由 W1 承重） |
| PNG（初筛，非证据） | `png/v3_站立_f14717.png` 等 8 张，盘上派生字节 ×4 渲染，规则＝每相取枚数最多的最早装载帧 |

牙（`dumps/v3_teeth.txt`）：T-A 字典枚退墨⇒W3+W4 双红；T-B 字典枚加墨⇒只 W3 红（W4 绿＝两门独立）；
T-C 非字典字节⇒只 W6 红；T-D **行为突变**（带子 f7640-7690 按右改按左）⇒W1 行数分叉、W2 自 f7645 起
失配＝W1/W2 对行为敏感。突变 ROM 构造脚本（一次性，产物不落库）：

```bash
node - <<'JS'   # 生成 /tmp/v3mut_a|b|c.nes（sha256 登记在 dumps/v3_teeth.txt 头）
const fs=require("fs");const S=require("./skin_sheet.js");const {TILES}=require("./skin_tiles.js");
const DER=fs.readFileSync("out/dd2_link_skin.nes");
const offs=Object.keys(TILES).map(k=>({k,off:S.tileOff(parseInt(k,16))})).sort((a,b)=>a.off-b.off);
let a=Buffer.from(DER);a[offs[0].off]^=DER[offs[0].off];fs.writeFileSync("/tmp/v3mut_a.nes",a);      // T-A 退墨
let b=Buffer.from(DER);const z=offs[offs.length-1];b[z.off]|=1;b[z.off+8]&=~1;fs.writeFileSync("/tmp/v3mut_b.nes",b); // T-B 加墨($79 y0x0)
let c=Buffer.from(DER);c[0x30f10]^=0xff;fs.writeFileSync("/tmp/v3mut_c.nes",c);                       // T-C 越界
JS
node - <<'JS'   # 生成 T-D 突变带（frames[7640..7690]=64）
const fs=require("fs");const t=JSON.parse(fs.readFileSync("../../workshop/tapes/tape_play_l4.json","utf8"));
for(let f=7640;f<=7690;f++)t.frames[f]=64;fs.writeFileSync("/tmp/v3mut_tape4.json",JSON.stringify(t));
JS
```

负读数照登：单帧输入突变（f7205 bit0）两跑全同——受击期输入本就无效（真实行为），不是门没牙；
教训＝牙案例必须选状态可达窗口。

## 6. 已知缺口／射程外（照登）

1. **过关段外观差**：过关序列 `$43=a7` 用 9 枚 R1 切换半枚，皮肤没画（W6 证其逐字节＝原版）⇒ 过关动画
   里林克会瞬间变回 Billy 图形。"完整"＝行为与图形都没坏，不＝也是林克样子。画它要扩 R1 预算＝线主
   触发条件，未擅自做。
2. SPEC 非常规段（f8521-8557/f9361-9397，18~22 枚/帧，pal3）同理未画（P-Z2 已登记含义未归属）。
3. pal1 红槽跳色（§1）＝不改 attr 的已知外观差。
4. 敌人/2P/boss/转身帧表：按裁决排后。O-2 帧表未定位⇒V1 清单按**窗**交付（不是按 `$43` 建索引，
   枚集合非单值函数＝P-Z2 读数）。
5. 渲染器是离线重建（按实测 OAM/attr/调色板表合成），不是跑 PPU；真机像素级核对（PPU 输出对拍）
   不在本批。

## 7. 工具缺陷清单（P-Z3，一律照登）

| # | 现象 | 真因／修法 | 状态 |
|---|---|---|---|
| ⑪ | 静态门首版三门没牙（G1 恒 0／G2 格粒度重叠盲区／G3 交界盲区），teeth 只红 1/4 | 换成逐枚逐像素墨形不退＋完整性；teeth 目标数据驱动＋可达性断言（见 §3） | 已修，5/5 红 |
| ⑫ | `skin_snap.js` 注释引用从未实现的「G7 单连通」 | 空头承诺，删注释并登记 | 已修 |
| ⑬ | `skin_edges.js` 输出行有 `\${''}` 转义残渣 | 模板字符串笔误 | 已修 |
| ⑭ | `--dmaout` 首版帧标签偏移＋重 boot 归零 | 标签错用 `LO+n`；改真实帧号、reset 处续接 | 已修（首版仅影响早期 smoke 跑读数，结论未引用） |
| ⑮ | W5 首版把 SPEC 段 pal3 记到皮肤头上 | 违例按字典枚/非字典枚分账；皮肤枚=0 | 已修 |
| ⑯ | `skin_v3.js` 首版「镜像自检」是恒等式（永不红） | 拆除，翻转发证只留 W7 枚次计数 | 已修 |
| ⑰ | 输入突变牙首版选在受击段（f7205/f7210 窗），两跑全同 | 状态可达性；换行走段 f7640-7690 后红 | 已修（负读数登记 §5） |
| ⑱ | PNG 编码器一行恒真三元残渣（写坏未报错） | 还原成直接 chunk | 已修 |

## 8. 复算命令（全批次）

```bash
cd implementations/js/games/doubledragon_js/_research/zelda-skin
bash v1_capture.sh                                        # V1 八窗采集（只读 tape）→ dumps/v1_seq_*.txt
node skin_snap.js ; node skin_edges.js                    # 骨架落地器现状报告（应 0/62、0）
node skin_check.js --mode=gate  --seq=dumps/v1_seq_stand_14717-15109.txt,dumps/v1_seq_walk_7629-7691.txt,dumps/v1_seq_atkA_13757-13891.txt,dumps/v1_seq_atkB_8665-8681.txt,dumps/v1_seq_hit_7201-7225.txt,dumps/v1_seq_down_12773-12931.txt   # → dumps/v1_gate.txt
node skin_check.js --mode=teeth --seq=dumps/v1_seq_stand_14717-15109.txt                                  # → dumps/v1_teeth.txt
node skin_asm.js                                          # V2 → out/（含 DERIVED.md）
T4=../../workshop/tapes/tape_play_l4.json
node billy_attr.js --mode=seq --slots=0 --tape=$T4 --lo=7009 --hi=15193 --out=/tmp/o.txt --dmaout=/tmp/o_dma.txt --quiet      # 原 ROM
node billy_attr.js --mode=seq --slots=0 --tape=$T4 --lo=7009 --hi=15193 --rom=out/dd2_link_skin.nes --out=/tmp/d.txt --dmaout=/tmp/d_dma.txt --quiet   # 派生
node skin_v3.js --orig=dumps/v3_orig_seq_7009-15193.txt --der=dumps/v3_der_seq_7009-15193.txt --origdma=.. --derdma=.. --lo=7009 --pngdir=png   # → dumps/v3_report.txt
# 牙：dumps/v1_teeth.txt／dumps/v3_teeth.txt（含突变构造脚本）
```

## 9. 本批不主张

不主张 PNG 是正确性证据（承重＝W1/W2/W3/W6 数值门）；不主张皮肤"好看"（审美归人眼）；不主张其它带/
其它关卡预算仍 ≤87（逐带钉不并集）；不主张敌人/2P/boss 未受影响（W6 只证改动字节在字典内＋同窗敌枚
实测未用字典号）；不主张过关段=林克外观（§6.1）；「槽 0＝1P」沿用 P-Z2 口径（观察级）。
