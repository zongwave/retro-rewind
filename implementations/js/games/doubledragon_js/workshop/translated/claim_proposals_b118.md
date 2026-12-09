# b118 家族专项裁决物料（Linnaeus 产料+主会话独立复核修订版）
## 0. 背景与口径
散窗搜刮枯竭（b117 §5），b118 转家族专项。目标族：A=banke "死码族"(b117 §4-C)、B=bank7 掩码
ramp 带(b117 §4-D 11 项)。入口 oracle 用加强版（code.ranges 线性解码真边界 1673 站，
/tmp/v60/b116/sites_real.txt）+ 33-bin hist + audit/台账/idiom span 三路去重（主会话
review_b118.py 独立复跑全绿：6 窗全单块、audit 0 mismatch、撞车 0、span 0、hist 全 0、
硬入口 0、宽口径 4 次/3 窗判镜像——EE18×2(bank5 站)/F0AE(bank5)/EE74(bank13)，同窗类
异 bank 镜像，b114 先例+hist=0）。

## A. banke $d652-$dea7"死码族"= 假冷，纠误纠案（0 划账）
- "死码族"定性系 static_reach 盲区误报：gen JSR 注释不全（HANDOFF 既有纪律）+ **jmpi 动态
  跳表不建模**。Linnaeus 独立料给出更强否证：加强版 oracle 抓到 `phys$1c003`（bank14 固定
  窗，code.ranges [0x1c000,0x1c009) 真边界）`4c 52 d6` = **JMP $d652 硬入口直落块首**；
  带内活码站 `1d8af JSR $d640`/`1dcdb JSR $de34`（后者落 1dcd9 块身内部=块界误析实锤）。实测窗区 phys$1d652-$1dea7 块级 33-bin 热图：**570 块被执行 / 36 块冷**——
  整窗是 $D420 motion_dispatch（b102 已证）的 `jmpi ($2F)`+TBL-D446 动态派发**热表区**，
  绝非死码孤岛。b117 §4-C 的 13 项候选个体 hist 均=0（主会话逐址亲验），但邻域语义已证为
  活动派发面——冷≠死码，可能只是未触发的臂。裁决：**整族 0 划账**，挂起理由从"死码族"
  改判为"动态跳表区勿动"，终审随 jmpi 覆盖率反查闭合。
- 教训入库：凡派发窗邻域，静态不可达 ≠ 死码；终审按跳表目标全量反查历史 STATIC-DATA 划账
  （登记 HANDOFF 终审项；注：ledger_audit 执行未证≈0 自证历史划账窗从未被执行，风险面
  主要是"把活臂误判数据"影响 G2 语义覆盖，而非错删）。另 blocks.json 0x1f110 索引字节
  漂移（[a9,f0] vs ROM [a9,80]，REC-1F110 复议中顺带发现）登记终审勘误——blocks.json 由
  gen 解码生成，个别址索引字节与 ROM 现读不一致提示生成时点/解码漂移，终审校验器应全量
  hex 对账 blocks.json vs ROM。

## B. bank7 掩码 ramp 带：裁 5 窗（ramp 字母族整族解除 §4-D 挂起）
ramp 判据：字面等步降序（−$08/−$04/−$01 步进）+ 字母族跨窗一致 + 窗类内 BE 自指指针。
与已入账 TBL-F338(+0x10 ramp)/b113 TBL-164F0(+4 ramp) 同族。窗表见 ledger_lines.txt：
TBL-E7D3(19B)/TBL-EE18(16B)/TBL-EE74(25B 含 $ae91/$ae8d/$ae95 自指)/TBL-F0AE(26B 含 $b07b
自指)/TBL-F19E(15B)。放弃 6 项（e8ff/ea4f 缺族锚/形态不闭合，见放弃清单）。

## C. R2-PERIODIC 周期带：裁 1 窗
TBL-6E0(37B)：`21 22` 严格交替×18 + `23 14 14 05 00` 闭包。R2 判据=b117 TBL-0320 先例
（恒定周期+闭包非操作码分布）。§4-D 中"操作码形"挂起就此解除（仅此项）。

## D. REC 同址同字节上下文裁决（0 划账）
REC-0D65F(bank6) 与已入账 TBL-1F0E7 窗旁字节形似：上下文裁决拒入（该处为文本区游程，
非记录结构；无闭包）。REC-1F110 `a9 80 f0`/TBL-20A4 c9×29/REC-0EAE 维持 b117 原拒不变。

## 合计
**6 窗 6 块/条数见台账行**（37+19+16+25+26+15=138B）。TBL-E278 维持宽口径挂起
（sites_real 无新映射证据）。

## 复核指引
python3 /tmp/v60/b116/review_b118.py（六路）+ 上表加强版 oracle 段；字节串可用
workshop/tools/rom_image.js 直读比对（本会话已逐窗 hex 比对一致）。
