#!/usr/bin/env python3
"""P5c15 生产者新增 9 · 把 golden 与闸门文本真的写出来（--out 此前是个假开关）

症状：OUT 在文件头第 55 行定义（arg("--out", tapes/dd2_arith_grid_v1.jsonl)），
全文**没有第二处引用它**；LAYER_POINTS 在层循环里攒了 14,188 行点记录，也从没落盘。
后果不是"少一个文件"，而是：读者拿不到点，就只能信我的闸门读数——而通道约定里
"golden 可脱离生成脚本重放"这一条（head.raw 自足＋inp 定宽解码）根本没法成立。
这条与前几批"判据没接线"（fix24 空操作驱动／fix32 G17 无 gate）是同一族的**产物侧**版本：
计算做了、证据没出仓，看起来全绿，实际上没交付。

做法照 P5c14 的 tools/nestgrid.js 先例：
  · golden 三行型＝head（自描述口径）＋ raw（ROM 视口）＋ 点行；
  · 闸门文本落在 OUT 同名 .gate.txt，且与 stdout **同一个字符串**（不是两份实现），
    这样"重定向 stdout 得到的文件"与工具自己写的文件必然逐字节相同，可当自检；
  · --out 不以 .jsonl 结尾时直接抛——否则 .gate.txt 的替换会算出同名并把 golden 覆盖掉。

★raw 记**整张 PRG**而不是只 $8000–$FFFF：P29/P2A 层把 $29:$2A 送进 $0000–$7FFF，
  PG 层把窗口 2/3 换成 bank 4/5 或 15，流字节读落在哪由现场决定；只给高位段会让
  某些字节成为读者的盲区，而机器读得到、也照样判了（P5c14 raw 段同一判据、同一措辞）。
闸门失败时设 process.exitCode=1（此前只打印不置码，CI 里"红"与"绿"无法区分）。
"""
import pathlib, hashlib, subprocess
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()

OLD = '''process.stdout.write(G.map((g)=>(g.ok?"PASS ":"FAIL ")+g.id+"  "+g.note).join("\\n")+"\\n"
  +"points="+points+" 判定="+(points-obsOnly)+" 观察="+obsOnly+" fails="+fails.length+"\\n");'''

NEW = r'''/* ── 落盘：golden ＋闸门文本（add9）─────────────────────────────────────────
 * 三行型与 P5c14 tools/nestgrid.js 一致：head（自描述口径）＋ raw（ROM 视口）＋ 点行。
 * 闸门文本与 stdout 用**同一个字符串** GTEXT，不是两份实现——于是"重定向 stdout 得到的
 * 文件"与工具写的 .gate.txt 必然逐字节相同，这句话本身就成了可跑的自检（add9 跑过两遍 cmp）。*/
const GTEXT=G.map((g)=>(g.ok?"PASS ":"FAIL ")+g.id+"  "+g.note).join("\n")+"\n"
  +"points="+points+" 判定="+(points-obsOnly)+" 观察="+obsOnly+" fails="+fails.length+"\n";
const GOUT=OUT.replace(/\.jsonl$/,".gate.txt");
if(GOUT===OUT) throw new Error("--out 必须以 .jsonl 结尾，否则闸门文本会覆盖 golden："+OUT);
const RAW_LINE=JSON.stringify({t:"raw",lo:"0",hi:hex(PRG.length,5),bank:0x2000,
  note:"整张 PRG "+PRG.length+" 字节＝"+(PRG.length/0x2000)+" 个 $2000 bank，按 bank 址列出："
    +"bank b 在 off b*$2000；逻辑址 a 在 pg 下读 PRG[pg[(a-$8000)>>13]*$2000+(a&$1FFF)]"
    +"（与本工具 pgOf 同式；pg="+PG0.join(",")+" 只是其中一种映射）。整张入库而不是只给 "
    +"$8000–$FFFF：P29/P2A 层把 $29:$2A 送进 $0000–$7FFF，PG 层把窗口 2/3 换成 bank 4/5 或 15，"
    +"流字节读落在哪个 bank 由现场决定；只给高位段会让一部分字节成为读者的盲区，而机器读得到、"
    +"也照样判了（P5c14 raw 段同一判据）。读者据此可独立重解派发头 $AE66、$"+hex(TBL,4)
    +" 表 18 项与四员反汇编，不必有 ROM 镜像",
  hex:Buffer.from(PRG).toString("hex")});
const head={t:"head",chan:"dd2-arith-grid/v1",batch:"P5c15",contract:"dd2-arith-grid/v1",
  rom:ROM_MD5,pg0:PG0,bank:0x2000,status0:hex(STATUS0),sp0:hex(SP0),seed0:hex(SEED0,8),
  stepsBudget:STEP_BUDGET,ramWin:hex(RAM_LO,4)+".."+hex(RAM_LO+RAM_N-1,4),
  familyWin:hex4(WIN_LO)+"-"+hex4(WIN_HI),advance:hex4(ADVANCE),streamN:STREAM_N,
  src:"tools/arithgrid.js（本文件）；静态形状前置件 tools/arithshape.js＋evidence/p5c15_shape.txt",
  impl:{reference:"boards/dd2/machine.js（真语义参照机，只跑不改）",
    model:"execModel：受限指令级模型，MODEL_OPS 内自己实现一遍，越界即抛",
    law:"lawRoute：闭式律，不走指令流，从现场直接算腿／写面／adv／出口 A,X,Y",
    compared:"G2 判 参照机⟺模型（"+CODE_W+" 列逐字符）；G3..G8 判 参照机⟺闭式律（与模型不同源）；"
      +"G18 用 one() 里同一份 lawChecks 量九种故意的错法＝判据不另抄"},
  coverDomain:{whitelist_ops:WHITELIST.size,used_ops:OPS_USED_OP.length,
    model_ops:MODEL_OPS.size,
    note:"三个数不是同一张表：whitelist＝静态用到的 op（G0 判用到的必须全在域内）；"
      +"model＝受限模型实现到的 op（超集，多出来的那些在本带没有证人）"},
  members:MEMBER_SPEC.map((m)=>({k:m.k,entry:hex4(m.entry),nodes_static:m.nodeSet.size,
    nodes_machine:MCOV[m.k].size,path_bad:PATHBAD[m.k],branch_sites:BREDGE[m.k].size,
    adv_kind:m.advKind,adv_lit:m.advLit===null?null:hex(m.advLit),
    adv_sites:m.advSites.map((a)=>hex4(a)),clamped:m.clamped,ops:m.ops})),
  tbl:{addr:hex4(TBL),entries:TBL_N,double_read_bad:TBL_DOUBLE_BAD,
    values:TBL_ENTRY.map((v)=>hex4(v)),
    members:Object.fromEntries(MEMBER_SPEC.map((m)=>["k"+m.k,hex4(m.entry)]))},
  memberLaw:{literal_set:MEMBERS_LIT.map((v)=>hex(v)),band:[BAND_LO,BAND_HI],
    band_note:"带＝[3,6) 左闭右开；G18 的 bandIncl／bandLo 两种错法从两侧各钉一次"},
  indexing:{zp_wrap:["$4a,x","$43,x","$bf,x"],abs_no_wrap:["$041e,x","$03e7,x","$0063,x"],
    machine_witness:"G14＝机器侧 cpu.ea() 记账，逐条比正解与两种错解",
    law_witness:"G18＝律侧 absWrap／zpWide 错法必须被抓住",
    unit_warning:"G14 的 over 单位是**执行次数**，ctx 侧 WIT.zpwrap/abswide 单位是**点**，不是同一个量"},
  plant:{order:["① 全 RAM 先铺窗纹 winPat(i)=(3*(i&$55)+7)&$FF（flag.pat 关闭时按 seed 走 mulberry32）",
      "② 标量格 $11 $12 $29 $2A $2B $2C",
      "③ 回读 X11=$11、X12=$12 ⇒ cellsOf 算数组格址 ⇒ 种 bf/s43/s4a/m41/s3e/v6a/v6b",
      "④ 回读 P=$29:$2A ⇒ 种流字节 P+0..P+7（址落 RAM 窗内才种）"],
    address_rule:"址一律由现场回读的 $11/$12/$29:$2A 决定，不由 ctx 决定 ⇒ 机器与本工具算同一个址",
    alias_consequence:"后种覆盖先种 ⇒ $43,x 回绕到 $11/$12、$bf,x 回绕到 $00 页这类自指别名进得了网格"
      +"（G15 负责正例与反例，G11 把这些点从决策码种数里摘出去）"},
  exit_rule:"入口＝本员表项入口址；PC 到 $B139 ⇒ cls=exit 且 adv＝此刻 A；PC 越出本员节点集 ⇒ left；"
    +"步数超 "+STEP_BUDGET+" ⇒ budget；参照机 crash／NMI 介入 ⇒ crash／intr。"
    +"后几类整点转观察（模型与律都不预测，观察归属必须落在 OBS_ALLOWED 里，否则计 whyBad）",
  enc:{inp:INP_FIELDS,inp_w:INP_W,code:CODE_FIELDS,code_w:CODE_W,cls_code:CLS_CODE,
    face_slots:FACE_SLOTS,merged_max:MERGED_MAX,
    face_alpha:"预测点 \"|\"+4×4hex 址（超出 4 格＝抛）；观察点 \"|OBS\"+count4+xor4+\"00000\"，"
      +"两套字母互斥（OBS 只可能来自观察点）",
    sentinel:"ea=ffff＝该槽没有存写（dv 无哨兵：写入值本身可以是 $FF）"},
  probe:{per_member:Object.fromEntries(MEMBER_SPEC.map((m)=>["k"+m.k,PROBES[m.k].map((q)=>q.tag)])),
    status_bits:BITSCAN.map((b)=>BITNAME[b]),blind:BIT_BLIND,
    perturbation:"一格三种（xor $5a／+1／xor $80）——单一扰动判不出『读过』",
    readable_contract:READABLE},
  counts:{points:points,judged:points-obsOnly,obs:obsOnly,mismatch:fails.length,
    exit_class:CLDIST,obs_why:OBS_WHY,law_bad:LAWBAD,layers:LAYERS.length,
    gold_point_lines:LAYER_POINTS.length},
  layer_summary:LAYERS.map((l)=>({id:l.id,pts:l.pts,obs:l.obs,codes_full:l.codes.size,
    codes_decision:l.decodes.size,clobbered:l.clobPts,advs:[...l.advs],obs_why:l.why})),
  notJudged:["只判『给定现场机器怎么算怎么写』，不判『哪些现场真能出现』（可达性属取证带）",
    "四员之外的表项（k0 与 k5..k17）不在本通道；派发头 $AE66 的表读法由 G16 跨通道核对，体不执行",
    "adv 只钉『交给推进尾的值是什么、从哪来』；$B139 之后推进尾做什么不判",
    "status 两位不可观测：bit5 入口恒 1（透传与覆写不可分辨）／bit3＝D 由 G12 在入口拒判",
    "io 观察点不打分（io-mirror 8 点可按 &$7ff 精确建模＝下一批候选；io-reg 4 点只能留观察）",
    "参照机 mos6502.js:122 二进制 sbc 的 V 式未取反＝该 SPEC 既有 quirk，本通道按参照机钉死，"
    +"不『顺手修正』成真 6502",
    "不命名 R-*；Game::tick() 不接线；领域 crate 零改动——本通道是机器级差分，不是领域重建"],
  replay:"点行＝{t:\"p\",layer,k,inp,mcode,rcode,cls,why,leg,steps,wfn,wf,path}；inp 按 head.enc.inp"
    +" 定宽解码 ⇒ 重建 ctx ⇒ 按 head.plant 次序种内存 ⇒ 参照机跑到 head.exit_rule ⇒ 出口码与"
    +" head.enc.code 定宽逐字符相同；rcode 缺＝该点属观察域（why 给归属）。path 是给路径类闸门"
    +"（G1/G10）用的原始轨迹，读者不必信汇总数",
  gates:G,points:points,mismatch:fails.length,obs_only:obsOnly};
fs.writeFileSync(OUT,JSON.stringify(head)+"\n"+RAW_LINE+"\n"+LAYER_POINTS.join("\n")+"\n");
fs.writeFileSync(GOUT,GTEXT);
process.stdout.write(GTEXT);
if(G.some((g)=>!g.ok)) process.exitCode=1;'''

assert src.count(OLD) == 1, "尾部 stdout 块锚点命中 %d 次" % src.count(OLD)
assert src.count('fs.writeFileSync') == 0, "已有写盘语句，锚点前提不成立"
src = src.replace(OLD, NEW, 1)

# 自检：OUT 必须真的被消费了（此前它定义了却没人用＝假开关）
assert src.count("OUT") >= 4, "OUT 仍然没被消费"
for need in ['fs.writeFileSync(OUT,', 'fs.writeFileSync(GOUT,', 'process.stdout.write(GTEXT)',
             'process.exitCode=1']:
    assert need in src, "落盘块缺要件：" + need

after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
subprocess.run(["node", "--check", "tools/arithgrid.js"], check=True)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
