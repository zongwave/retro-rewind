# notes-pZ2：原版 Billy 逐帧重建（OAM 枚→实体槽的**逐枚盖章**归属）

批次 P-Z2（本目录写域）。目标＝README §四 阶段① 未竟的那半句：**从 ROM 字节＋运行时重放，逐帧完整重建原版 Billy（槽 0）的动作序列**，并给出皮肤预算真数。
级别标注：〔实测〕＝本目录量具现算，给复算命令；〔入库〕＝仓库路径；〔公开资料〕＝显式标注。
异常、工具缺陷、被自己推翻的口径一律照登（§6）。

## 0. 一分钟版

1. **归属口径 C-ATTR（验收③的答案）**：每次 `object_delta_from_record`（`idiom/entities.js:33`，entryPhys `$EA7B`）调用**入口处** `零页 $1A ＝ 本枚所属实体槽号`、`游标 $04A7>>2 ＝ 本枚的 OAM 条目号` ⇒ **逐枚当场盖章**，与 OAM 顺序无关，因此不受 `mirror_sort_oam_y`（`idiom/sprites.js:47`，`$D0B7` 每帧 32 轮×4 对交换轮转条目号）影响。
2. **帧内管线时序（本批新测，直接决定快照取在哪）**：装载帧 `[DMA → hide 全页清空 → stage+delta 写新一批 → 帧末]`；非装载帧 `[DMA → mirror_sort 轮转条目号 → 帧末]`。⇒ 本帧盖章的条目号只在**本帧帧末**有效；`hide` 之前的影子是**上一批**内容。取错快照＝第一版全盘错配（§6-①）。
3. **牙（反证）**：九种错归变异里 `none` 不红、`M3/M5/M6/M7` 全红、`M1/M2` 大部红、`M1b/M4` 有盲区（盲区照登 §4）。因果反证：把槽 0 的屏号在视口换算那一次调用内挪出视口 ⇒ 归给槽 0 的枚集合**整体消失**，其它六槽的枚多重集一字不动。
4. **皮肤预算（验收④）**：l4 关一整段（4054 装载帧）里 Billy **常规五相（站立/行走/攻击/跳/倒地）共 87 枚不同 8×8，全部落在常驻半（`tile<$80`），切换半 0 枚**；单帧 6~14 枚。⇒ 常驻半 128 枚预算实测占 68%，余 41 枚。特殊段另算（§5）。
5. **O-4（P2 是否＝同图块集＋调色板移位）**：图块集一侧已闭合——槽 1 用到的 62 枚**全部**是槽 0 用过的（子集），槽 0 另有 8 枚槽 1 未用；调色板移位读数见 §7。

## 1. 量具（本目录，全部只读，零仓库写入）

| 脚本 | 用途 |
|---|---|
| `billy_attr.js` | 主力。模式 `order / attrtrace / check / ablate / seq / tl / teeth`；口径见文件头注释 |
| `phase_report.js` | 把 `tl` 日志压成相位段表＋按相位的皮肤预算（观测级启发式，不建行为规则） |
| `o4_2p.js` | O-4 五条判据 A 图块集／B 调色板槽差／C 单槽内一 tile 两 pal／D 朝向／E 逐槽调色板全量直方 |
| `probe_oam_writers.js` | 谁在写影子页 `$0200-$02FF`（按 PC 归类，写侧独立验证） |
| `billy_survey.js` | 选窗前的全带侦察（槽态/路由/坐标/枚数逐帧 jsonl；不参与任何已发表读数） |
| `checksums.txt` | 本目录脚本＋读数＋文档的 sha256＋字节数（`sha256sum -c checksums.txt` 可验） |

通用调用（在本目录内）：

```bash
T=../../workshop/tapes/tape_play_l4.json
node billy_attr.js --mode=tl   --tape=$T --lo=7009 --hi=15193 --slots=0 --out=/tmp/tl.txt --quiet
node phase_report.js --in=/tmp/tl.txt --slot=0
node billy_attr.js --mode=seq  --tape=$T --lo=7600 --hi=8000 --slots=0 --png=/tmp/s.png --out=/tmp/seq.txt --quiet
node billy_attr.js --mode=teeth --tape=$T --lo=7600 --hi=8000 --slots=0 --min=10 --bw=44 --bh=44
node billy_attr.js --mode=ablate --abmode=dh --aslot=0 --tape=$T --lo=7600 --hi=8000
node billy_attr.js --mode=order --tape=../../workshop/tapes/tape_play1.json --lo=3990 --hi=3999
```

### 1.1 运行环境一致性（共享工作区陈旧检出下的前置校验）〔实测〕

共享工作区的 main 检出停在旧提交、且有其它线的未提交改动 ⇒ 本批**逐个 blob 对过 `origin/main`**，全部 SAME（sha256 前 12）：
`workshop/boards/dd2/machine.js 6b33ed72be53`／`boards/dd2/video.js dec210a178fc`／`workshop/tools/rom_image.js e3076c8268ae`／`idiom/entities.js c97baee4b9c8`／`idiom/sprites.js 5708c224b757`／`idiom/ppu.js 881c2d3f00e6`／`gen/dd2.prg.gen.js 541c864b56c9`／`gen/dd2.codeconst.gen.js 022fa7dd07ed`／`gen/dd2.code.ranges.json c5b7623dea8a`；
带：`tape_play_l4.json 88f9de826422`／`tape_play1.json 6919a6187a25`／`tape_2p.json 4f5aaf258013`（`workshop/game/gen` 是指向 `gen/` 的符号链接，故按真身路径比）。
ROM 自检：`node -e 'const R=require("./workshop/tools/rom_image.js");const c=require("crypto");const r=R.readRom([]);console.log(r.length,c.createHash("md5").update(r).digest("hex"))'`（在 `implementations/js/games/doubledragon_js/` 下）⇒ `262160 b83eaf48d6047101ad604c830ba44e3a`＝`dd2-sprites.md` §0 记录的 meta。

## 2. 帧内管线时序〔实测〕

复算：`node billy_attr.js --mode=order --tape=../../workshop/tapes/tape_play1.json --lo=3990 --hi=3999`
（日志入库 `dumps/pipeline_order_play1_3990-3999.txt`）

| 观测 | 读数 |
|---|---|
| 装载帧帧内次序 | `DMA($FE62 写 $4014) → hide($D83E 全页 Y←$F0) → stage($EA4D)+delta($EA7B) 写新一批` |
| 非装载帧帧内次序 | `DMA → mirror_sort($D0B7 轮转条目号)`，无 stage/delta |
| 装载节拍 | 每两帧一批 ⇒ 30Hz；同批内容被连续两个装载周期各 DMA 一次（第二次条目号已轮转） |
| 后果 | 快照必须取**帧末**；取 `preHide`（hide 之前）＝上一批内容，条目号与内容都错一位 |
| 写侧独立证人 | `probe_oam_writers.js`（按写 PC 归类）给出同一结论的另一侧：非装载帧＝`$d0f4/$d0f8/$d104/$d108/$d114/$d118` 各 32 次交换写（影子写 256）；装载帧＝`$d845` 全页 64 次（hide）＋`$ea57/$ea5e/$eabd/$eb15` 各 31 次（stage 写字段）＝影子写 188，**无 sort**（`dumps/oam_writers_l4_7600-7700.txt`） |

⇒ **重建的相位单位＝装载帧**（30Hz），不是 60Hz 显示帧。PNG 拼版一格＝一个装载帧。

## 3. 归属口径与自检〔实测〕

`check` 模式四条自检（任一不为 0 就说明口径漏了，不是"数据缺失"）：

| 检查 | play1 f3980-4030（25 装载帧） | l4 W1 f7600-8000（200 装载帧） |
|---|---|---|
| `$1A` 越界（≥7）的换算调用 | 0/704 | 0/6203 |
| 入口游标条目 == 该调用实改条目 | 704/704 | 6203/6203 |
| 同帧同枚多槽冲突 | 0 | 0 |
| 帧末可见但未盖章的枚 | 0 | 0 |

* 勘正 idiom 头注：`idiom/entities.js` 的 `object_delta_from_record` 头注写「输入: X=对象槽」——入口处 `X` 实为影子字节游标 `$04A7`，**槽号在 `$1A`**（`check`/`attrtrace` 可复算）。
* OAM 条目号漂移的直接计数：槽 0 在 l4 W1 的 200 个装载帧里条目集合改变 19 次（play1 25 帧里 1~2 次）⇒ **按序号归属必错**，这条计数本身就是反证。
* 未闭合口径缺口照登：个别帧「枚 X 相对槽 `$77` 的 ΔX」达到 127/128（p50=19）⇒ `$77` 与 OAM `X` 在个别情形不是同一坐标域（回卷/屏幕外）。**本批判据不用原点相对量**，改用集合自身 bbox（J1）。

## 4. 判据与牙（验收③）

判据 J（三条同时成立才算绿）：
* **J0 守恒**：帧末可见的每一枚都必须有章（跑在**变异后**的章图上）。
* **J1 容纳**：归给槽 s 的枚集合 bbox ≤ `--bw/--bh`（阈值由 `check` 的跨度分位定标，不拍脑袋）。
* **J2 下限**：槽 s 有章时枚数 ≥ `--min`（＝该窗实测最小值，站立 11／倒地 6）。

play1 f3980-4030（`--slots=0 --min=8 --bw=48 --bh=48`，25 个装载帧；下表分数＝**红帧数/判定帧数**，一帧可同时中多条判定⇒"变红条数"可大于帧数，如 M3＝44 条/25 帧；原始输出入库 `dumps/play1_teeth_3980-4030.txt`）：

| 变异 | 含义 | 变红 |
|---|---|---|
| none | 正确口径 | **0**（判据不为假红） |
| M1 | 从别槽偷**最远**一枚并入 | 17/25 |
| M1b | 从别槽偷**最近**一枚并入 | **0/25（盲区）** |
| M2 | 漏归首枚（少一枚） | 19/25（J2） |
| M3 | 盖章条目号整体 +1（＝按 OAM 序号归属） | 25/25（J0+J2） |
| M4 | 章滞后一个装载帧 | 2/25（**盲区**） |
| M5 | 朴素口径：OAM 顺序前 11 枚当玩家 | **25/25** |
| M6 | 全场枚一律归槽 0 | 25/25 |
| M7 | 抹掉槽 0 的章 | 25/25（J0） |

l4 W1 f7600-8000（`--min=10 --bw=44 --bh=44`）：见 `dumps/l4_W1_teeth.txt`。

**盲区照登**：
* M1b（把紧贴的敌枚并入主角）几何判据无牙——主角与敌贴身时坐标本就重叠，任何纯几何判据都分不开。⇒ 该情形由**因果反证**承重（下一段），不由 bbox 承重。
* M4（章滞后一帧）只在条目号集合真变化的帧有牙（相邻装载帧的条目区间高度重叠）。⇒ 抗漂移真正的证据是「章在**当场调用**里取」＋J0 守恒，不是事后校验。

## 5. 皮肤预算（验收④）〔实测〕

带＝`workshop/tapes/tape_play_l4.json`（关卡段 `$0422=3`，帧 7014..15193）；装载帧 4054；数据 `dumps/l4_phase_slot0.txt`。

| 相位（观测级分类，见 `phase_report.js` 头注） | 装载帧 | 单帧枚数 min/均值/max | 不同 tile | 半区 | 调色板槽 |
|---|---|---|---|---|---|
| STAND 站立 | 2139 | 10/10.61/14 | 43 | 全 R0 | 0,1 |
| WALK 行走 | 555 | 10/10.96/11 | 24 | 全 R0 | 0,1 |
| WIDE 宽幅（拳/踢/受击姿态） | 644 | 9/9.75/13 | 59 | 全 R0 | 0,1 |
| AIR 离地（跳） | 18 | 10/10.39/11 | 20 | 全 R0 | 0,1 |
| FLAT 横陈（倒地） | 639 | 6/6.06/8 | 8 | 全 R0 | 0,1 |
| **五相并集** | 3995 | — | **87** | **R0 87 / R1 0** | 0,1 |
| SPEC 高枚数段（含义未归属） | 38 | 18/19.89/22 | 44 | **R0 25＋R1 19** | 0,1,3 |
| SPEC2 段尾过关序列 `$43=a7` | 21 | 4/6.43/10 | 9 | **全 R1** | 1 |

* 结论（可直接替换 README §三.3 那句"数据管道已就绪"）：**Billy 常规动作实测占常驻半 87/128 枚（68%），切换半 0 枚**；余量 41 枚。
* 逐带钉不并集：以上只是 l4 这一条带这一个关卡段；其它带/其它关卡的常规相位可能引入新 tile ⇒ 未观测≠不需要更多枚。
* SPEC 段（f8521-8557 与 f9361-9397，`$43` ∈ `ce d7 cf 57 d0 50`，18~22 枚/帧，bbox 达 45×43）**用了切换半 19 枚**（该段 44 枚＝**R0 25＋R1 19**）＝"每角色素材只住常驻半"不成立的第一反例；含义未归属（本批不解 `$43`→动作语义）。
* 同窗敌槽（槽 2/槽 3）逐枚归属下 **10/10、10/10 枚全是 `>=$80` 切换半** ⇒ P-Z1 从 ROM 写站侧得到的"玩家半常驻／敌人半切换"在运行时逐枚侧再次成立（不同侧证据，同一结论）。

## 6. 工具缺陷与勘正清单（一律照登，含被自己推翻的口径）

| # | 现象 | 真因／修法 | 状态 |
|---|---|---|---|
| ① | 第一版逐帧清单 **704/704 全错配**（每一枚都对不上槽表） | 快照取在 `hide`(`$D83E`) 之前＝上一批内容；`order` 模式实测帧内次序后才改取**帧末** `S.atEnd`（§2） | 已修 |
| ② | `seq`／`attrtrace` 崩 | 归属口径从"成组"改成"逐枚盖章"后这两个模式仍引用旧 `g.slots` | 已修 |
| ③ | `ablate` 因果闭合率偏低 | 分母重复扣减：发散帧已在 `both` 里剔除，旧式再减一次 `both-diverge` | 已修（现 148/148） |
| ④ | `teeth` 的 M4 出现**假牙** | J0 守恒在非装载帧上被空清空误判；现只在装载帧判定 | 已修 |
| ⑤ | M3/M4/M7 一度**假绿** | J0 跑在了**未变异**的章图上；判据必须跑变异后的章图 | 已修（现 25/25、200/200 红） |
| ⑥ | `phase_report.js` 崩（`need is not defined`） | 常量在使用之后才声明 | 已修 |
| ⑦ | "五相并集 87 枚"最初是**手算**，工具不产出 | 已在 `phase_report.js` 落 `★五相并集(常规)`／`★非常规段` 两行；`dumps/l4_phase_slot0.txt` 现由工具直接产出 | 已修 |
| ⑧ | `billy_survey.js` 有一段无操作占位循环 | 删除（不影响任何读数，该循环未参与统计） | 已修 |
| ⑨ | 早期 `billy_frames.js`（"按帧簇＋排序多重集"口径） | 被 C-ATTR 逐枚盖章取代；未入库即从本目录删除，其结论不进本文 | 已删（勘正登记在此） |
| ⑩ | 本文早期草稿把带 `tape_play_l4.json` 的 sha 写成 `42c633e4…` | 那是**另一条带**（取证线的 `tape_advL4.json`）的前缀＝从隔壁线的散文里继承了字段值。现算 l4＝`88f9de82…`；教训＝**跨线引用 sha 必须本目录现算，别从散文继承**（§8 已改） | 已勘正 |

对**别人写域**的勘正（只登记，不修改文件）：

* `idiom/entities.js:33 object_delta_from_record` 头注写「输入: X=对象槽」——**不实**。入口处 `X`＝影子字节游标 `$04A7`，**槽号在零页 `$1A`**（复算：`--mode=attrtrace` / `--mode=check`）。
* `$77,x`（像元 X）与 OAM 的 `X` 在个别情形不是同一坐标域：个别帧「归给槽 s 的枚相对 `$77` 的 |ΔX|」p50 达 127/128（2p 检查窗 f6000-6060 槽 0 的 |dY| p50＝104）⇒ **本批判据不使用"相对槽原点"的量**，只用集合自身 bbox（J1）。
* `tape_2p` 检查窗 f6000-6060 出现**同帧同枚被两个槽先后盖章**：20/30 装载帧的条目 38 先槽 0 后槽 3 ⇒ 归属语义＝**后写覆盖**（`stamps.set`），被覆盖的那枚不计入前一槽（该窗槽 0 枚数因此只有 4~9）。O-4 用的窗（f2000-10900，7727 行）只有 **1 行**涉冲突 ⇒ O-4 读数不受它影响。

## 7. O-4：`tape_2p` 里 P2（槽 1）是否＝「同图块集 ＋ 调色板槽移位」（验收⑤）〔实测〕

输入＝`tape_2p.json`，帧 `2000..10900`，`--slots=0,1`；解析 7727 行（＝两槽各一条/装载帧）。日志 `dumps/2p_o4_slots01.txt`；口径自检另见 `dumps/2p_check_6000-6060_allslots.txt`。

| 判据 | 读数 | 判定 |
|---|---|---|
| A 图块集 | 槽 0 用了 70 枚不同 tile，槽 1 用了 62 枚，**槽 1 ⊆ 槽 0**；只在槽 0 的 8 枚＝`$8 $9 $4f $5e $5f $6f $75 $76`；只在槽 1 的＝无 | **「同图块集」一侧成立**（P2 是 P1 图块集的子集） |
| B 调色板移位 | 同帧同 tile 配对 11117 次，Δ=(pal<sub>槽1</sub>−pal<sub>槽0</sub>) mod 4 只有两值：**Δ0＝70.5%、Δ3＝29.5%** | **恒定移位不成立**（若成立，Δ 应恒为一个值） |
| B' 分槽直方 | 槽 1 全部 33861 枚**只用 pal0**；槽 0 的 34399 枚＝pal0 23951 + pal1 10448 | 差异是"槽 0 内部本来就有两套 pal"，不是整体平移 |
| C 单槽内一 tile 两 pal | 0 例 | 「每 tile 在给定槽内调色板槽唯一」本窗未遇反例 |
| D 朝向 | 同帧同 tile 的 H 翻转集合不同＝1547（帧,tile） | 朝向差异，与槽号无关，不计入"移位"证据 |
| 同帧枚多重集 | 完全相同 859/3808 帧＝22.6% | 同一相位时两槽形状一致（受击/倒地等时刻两槽动作本就不同） |

**结论（可直接引用）**：`tape_2p` 里 P2 的图块集是 P1 的**子集**（已证）；**「调色板槽整体移位」这一严格形式被否证**——真实关系是「逐 tile 的调色板槽表随玩家不同（P2 全 pal0；P1 混用 pal0/pal1）」。
**未闭合照登**：① 槽 0＝1P、槽 1＝2P 的**身份对应**仍只是观察（本批不做输入侧确证，无输入→槽的读数）；② 只一条带一个时间窗；③ 其它关卡/换色兵是否同结论未观测≠不可能。

## 8. 选窗理由（验收①）

带＝`workshop/tapes/tape_play_l4.json`（sha256 前缀 `88f9de8264222003`，本目录现算；★勘正：本批早期草稿误写成取证线 `tape_advL4.json` 的前缀 `42c633e4d96260e2`＝**另一条带**，已改）。选它的理由：`$0422=3` 的关卡段长（帧 7014..15193，装载帧 4054），且经逐帧相位统计（`dumps/l4_phase_slot0.txt`）确实含**全部五相**＋一段"非常规高枚数段"。其它三条带本批未做同表 ⇒ 不主张"l4 最优"，只主张"l4 足够覆盖验收①要求的相位"。

单窗不够：`phase_report.js` 的覆盖行给出「**无单窗含全部 5 相**」，且跳跃只出现在 `f15111-15145`（18 个装载帧，紧贴段尾过关序列）⇒ 拆三窗：

| 窗 | 帧范围 | 覆盖相位 | 选它的理由（观测） |
|---|---|---|---|
| **W1** | `7600..8000`（装载帧 200） | 站立＋行走＋拳/踢（WIDE 段） | 该窗内 `WALK 7629-7691`（26 装载帧）与多个 4~5 帧的 WIDE 短段（`$43` 观测值 `b3`/`ad` 族）交错＝同一窗里既有位移也有伸展姿态，且槽 2/3 敌人同时在画内＝归属判据的**最难场景**，牙在这里最有意义 |
| **W2** | `8500..8700`（装载帧 101） | SPEC 段＋受击＋倒地＋起身 | `8521-8557` SPEC（18~22 枚/帧）→`8599-8623` 受击族（`$43` `9b→99`，bbox 37×33）→`8625-8663` 倒地（bbox 32×17）→`8665-8691` 起身（bbox 高升回 48）＝一条完整的"被打倒再起来"序列，覆盖 bbox 的两端 |
| **W3** | `15090..15193` | 跳跃＋段尾过关 | 全带唯一的 AIR 段 `15111-15145`（`py` 80→54，`$43` `81→87→27/a7`）＋ `15153-15193` SPEC2（`$43=a7`，**9 枚全在切换半**）＝"切换半被玩家用到"的唯一现场 |

* 转身（朝向）不在选窗里单列：本带槽 0 的朝向由 `attr` bit7 水平翻转承载——`$43` 的 37 个观测值里有 21 个同时出现"带 H"和"不带 H"的帧（计数见 §9 命令），两支共用同一批 tile ⇒ **皮肤只需画一侧朝向**〔实测，未观测≠不可能〕。
* **相位名（STAND/WALK/WIDE/AIR/FLAT/SPEC）是观测级启发式分类**（bbox 高宽＋`py` 基线＋`px` 位移，见 `phase_report.js` 头注），**不是行为规则、不是状态机解码**；`$43` 一律只列值不解释。

## 9. O-2 侧的字节证据登记（找到／没找到）

* **没找到**：`$43,x`→图形帧的**解码表**仍未定位；本批不碰路由/派发（取证线地盘），只登记运行时事实。
* **找到的反向证据**（说明"为什么必须找表"）：槽 0 的**枚集合不是 `$43` 的单值函数**——4054 装载帧里 `$43` 有 37 个观测值，其中只有 **10** 个值对应唯一 tile 多重集（其余 2~7 个不同集合）；
  `($43, 朝向)` 58 组中唯一 18 组；`($43, $6C)` 109 组中唯一 43 组；`($43, 朝向, bbox)` 142 组中唯一 **135** 组（剩 7 组仍多重）。
  ⇒ 帧选择还依赖至少一个未被本批观测的相位量；"照 `$43` 查表贴图集"的做法不成立。（复算见下）
* 翻转/前景直方（槽 0，装载帧）：无翻转 2098／仅 H 1816／H+V 131／仅 V 9。

```bash
# 上述三条读数的复算（纯本地解析 dumps 同源的 tl 日志，零仓库写入）
node billy_attr.js --mode=tl --tape=../../workshop/tapes/tape_play_l4.json --lo=7009 --hi=15193 --slots=0 --out=/tmp/tl.txt --quiet
node - <<'JS'
const fs=require("fs");const P=/^\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)x(\d+).*?\$43=([0-9a-f]+)\s+\$6C=([0-9a-f]+)\s+scr=\d+\s+bits=[0-9a-f]+.*?t\[([0-9a-f,]*)\](?:\s+a\[[\d,]*\])?(?:\s+e\[([^\]]*)\])?/;
const rows=[];for(const l of fs.readFileSync("/tmp/tl.txt","utf8").split("\n")){const m=l.match(P);if(!m||+m[2]!==0)continue;
const e=(m[9]||"");rows.push({rt:m[6],st:m[7],H:/H/.test(e),wh:m[4]+"x"+m[5],ms:m[8].split(",").filter(x=>x).sort().join(",")});}
const d=k=>{const g=new Map();for(const r of rows){const key=k(r);if(!g.has(key))g.set(key,new Set());g.get(key).add(r.ms);}
const one=[...g.values()].filter(s=>s.size===1).length;console.log(`组=${g.size} 唯一多重集=${one} 多重=${g.size-one}`)};
d(r=>r.rt);d(r=>r.rt+(r.H?"H":"-"));d(r=>r.rt+","+r.st);d(r=>r.rt+(r.H?"H":"-")+r.wh);
JS
```

## 10. 复算命令（本批全部读数的入口）

```bash
cd implementations/js/games/doubledragon_js/_research/zelda-skin   # 写域内
T4=../../workshop/tapes/tape_play_l4.json; T1=../../workshop/tapes/tape_play1.json; T2=../../workshop/tapes/tape_2p.json

# §2 帧内时序（→ dumps/pipeline_order_play1_3990-3999.txt）
node billy_attr.js --mode=order --tape=$T1 --lo=3990 --hi=3999
# §3 口径自检（→ dumps/attrtrace_play1_3990-3992.txt；check 同口径换 --mode=check）
node billy_attr.js --mode=attrtrace --tape=$T1 --lo=3990 --hi=3992
# 验收①②：相位表＋三窗逐帧清单＋PNG（→ dumps/l4_*_seq.txt、png/l4_W*.png）
node billy_attr.js --mode=tl  --tape=$T4 --lo=7009 --hi=15193 --slots=0 --out=/tmp/tl5.txt --quiet
node phase_report.js --in=/tmp/tl5.txt --slot=0                      # → dumps/l4_phase_slot0.txt
node billy_attr.js --mode=seq --tape=$T4 --lo=7600  --hi=8000  --slots=0 --png=png/l4_W1_walk_attack_slot0.png --out=dumps/l4_W1_7600-8000_slot0_seq.txt --quiet
node billy_attr.js --mode=seq --tape=$T4 --lo=8500  --hi=8700  --slots=0 --png=png/l4_W2_spec_hit_down_getup_slot0.png --out=dumps/l4_W2_8500-8700_slot0_seq.txt --quiet
node billy_attr.js --mode=seq --tape=$T4 --lo=15090 --hi=15193 --slots=0 --png=png/l4_W3_jump_slot0.png --out=dumps/l4_W3_jump_15090-15193_slot0_seq.txt --quiet
# 验收③：判据牙＋因果反证（→ dumps/l4_W1_teeth.txt、dumps/l4_W1_7600-8000_ablate_slot0.txt）
node billy_attr.js --mode=teeth  --tape=$T4 --lo=7600 --hi=8000 --slots=0 --min=10 --bw=44 --bh=44
node billy_attr.js --mode=teeth  --tape=$T1 --lo=3980 --hi=4030 --slots=0 --min=8  --bw=48 --bh=48
node billy_attr.js --mode=ablate --abmode=dh --aslot=0 --tape=$T4 --lo=7600 --hi=8000
# 验收⑤ O-4（→ dumps/2p_o4_slots01.txt；自检 → dumps/2p_check_6000-6060_allslots.txt）
node billy_attr.js --mode=tl --tape=$T2 --lo=2000 --hi=10900 --slots=0,1 --out=/tmp/tl2p.txt --quiet
node o4_2p.js --in=/tmp/tl2p.txt --a=0 --b=1
node billy_attr.js --mode=check --tape=$T2 --lo=6000 --hi=6060 --slots=0,1,2,3
# 写侧独立验证（谁在写影子页 $0200-$02FF；→ dumps/oam_writers_l4_7600-7700.txt 为该输出的前 12 帧节选）
node probe_oam_writers.js --tape=$T4 --lo=7600 --hi=7700
```

## 11. 本批射程（不主张的部分）

1. 不建行为规则：`$43`/`$6C` 只列观测值；相位名是图形侧启发式。不解 `$43`→handler 路由、不解调度（取证线地盘，只引用其入库结论）。
2. 预算数字只覆盖 **l4 这一条带、关卡段 7014..15193**：逐带钉不并集 ⇒ 其它带可能引入新 tile（未观测≠不需要更多枚）。
3. 槽 0＝1P 的身份对应仍是观察级（无输入侧读数承重）；O-4 的否证只到"这条带这个窗"。
4. PNG 只作人眼初筛（黑屏/明显错位），**不是正确性证据**；正确性证据＝§3 四条自检为 0 ＋ §4 的牙 ＋ §4 的因果反证。
5. 未改任何 CHR 字节、未生成补丁、未动 `golden`／`tapes`／`idiom`／游戏逻辑；`workshop/**` 全程只读。
