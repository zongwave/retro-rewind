# P49 —— $1A78 级联 n=4/3/2 深档 golden 全档实证（等值 poke 法，2026-12-18）✅

## 目的
§39/§41 登记的覆盖边界收口：p47e/p48_k5 自然轨迹只达 n=6(k=6,7)/n=5(k=8)，
n=4($0C..$0F)/n=3($10..$13)/n=2(≥$14) 档"同段代码仅成对数不同"未实证。
"能续命"长跑带需 ~0.6s/tick×10万拍≈20h 实机不可行 ⇒ 改**等值 poke 法**。

## 方法（红线自证）
红线管的是素材/行为必须出自原盘、禁手绘。本法的 poke 是**实验条件**：
在两侧同刻（gd[i]↔js[i-1] 全等时刻＝tick 记录边界：真机 $0C16 命中 ticks.push 后 iter==1；
JS 侧 JS_T.push 后 length==1）把 **$09C5=0x0C 同一值**写入真机与 JS 状态。
golden 页面/字段/tick 仍全部由原盘原生 6502 级联代码（$1A78→$1A92/$1A98/$1A9E/$1AAA→$1ABC jsr $0B43）
跑出来，JS 必须跟随——这是对原盘行为的验证，不是编造。$09C5 写者仅 $1120 INC/$19D5 里程碑++/$0ADF 清零，
注入点在记录边界=两次迭代之间，不切指令中段；两侧由同一 gd[i]↔js[i-1] 等价关系定位，结构零错位。
之后靠原生击杀链升档：C..F→n=4、10..13→n=3、≥14→n=2，一条带覆盖全部缺口。

## 复跑（三命令，golden 落 /tmp 不入库）
1. 带子（bot 驱动+注入同刻语义，JS 侧秒级）：
   `node gen_tape_p49.js /tmp/p49_tape.json 470`
2. 实机采集（**P48b 修复后纯采集仅 ~9s**——旧"5-6 分钟"口径系 park 空转+墙钟虚高）：
   `node ../../../../../machines/apple2-golden/build-run.js capture_kill4.ts --out /tmp/p49_poke --dsk /tmp/swashld/Swashbuckler_crack.dsk --tape /tmp/p49_tape.json --tail 40 --wall 1800 --poke 1:9c5=c`
3. 对拍：`node p49_cmp.js`（默认 GOLD=/tmp/p49_poke TAPE=/tmp/p49_tape.json POKE=1:c）

## 实测（p49_cmp_out.txt 可复跑）
- 三域全等：字段 **1888/1888**；双页 **1886/1886**（b1/b2 各 8192B 零字节差，头两帧无背景残留按既定口径跳过）；
  tick **528/528**（gd[i]↔js[i-1-0]）。采集 done=true ticks=529 blits=1888 ms=9040。
- 档位覆盖（JS instrument r1A78 记 n，全等⇒真机同现场）：**n=4×2**（K5=14,15）、**n=3×4**（16..19）、**n=2×1**（20）。
- 三态判据：全程无 255 ⇒ 尾 `jsr $0B43` 恒在（P26 宇宙继续排除）。
- 结论：**$1A78 五档（6/5/4/3/2）全档 golden 实证**（6/5=p48 自然轨迹、4/3/2=本 P）；R08 $1E 上限钳位在
  深档现场（R0=30 级联越界→出帧 R08=$1E）复验。§41 "下一步候选②"结案。

## 输入指纹（/tmp，重建即校验）
- p49_tape.json `320ba5ad…`；p49_poke.json `06755e5a…`；p49_poke.ticks.json `840199e3…`
- 双页拼接 `cat p49_poke.b1_f*.bin`（shell glob 序 f0,f1,f10,…）`7842e31e…`；b2 `7d155b5f…`（1888+1888=3776 文件）

## 工具坑（本 P 踩过，登记）
mkdtemp 做 game.js 探针副本必须拷**整个 gen/**：game.js 对 sprites/hires_bg 是双路径 try/catch 静默 fallback，
缺 hires_bg.gen.js ⇒ 背景空白，症状极具迷惑性＝**字段域/tick 域全等 + 页面域每帧恒定 ~3671B 差**。
gen_tape_p49.js/p49_cmp.js 已按 readdirSync 全拷修正（gen_tape_k5.js 系旧法但从不渲染 hires，未受影响）。
