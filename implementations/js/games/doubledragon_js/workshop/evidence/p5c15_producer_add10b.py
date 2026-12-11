#!/usr/bin/env python3
# add10b：G13 重写（镜像点从观察域搬进判定域之后的三条判据）＋ G2 把 LAWBAD.domain 计入条件
#         ＋ G11/notJudged/头注里因 add10 而失效的说法勘正 ＋ 写围栏的机器证人 WSTORE。
# 纪律：两趟式（先验全部锚点，全中才统一替换）；打印改前/改后两个 sha256 并断言不同；
#       改完跑 node --check 语法门。
import hashlib, subprocess, sys, pathlib

TOOL = pathlib.Path("tools/arithgrid.js")

NEW_G13 = r'''/* ── G13 io 域：镜像进判定域之后还剩什么不能判（add10b 重写）────────────────────
 * 本批改的是**处置**不是说法。此前 12 个观察点里 8 个是 $0800/$0a00：它们在参照机里
 * 根本不是外设——read() 的 `if(addr<0x2000) value=this.dataBus=this.mem[addr&0x7ff]`
 * 排在 io 派发**之前**就返回，与 write() 同式 ⇒ 那是同一份 2KB RAM 的镜像。add10 把
 * 读路径按 &$7ff 建模之后这 8 点进了判定域，于是本闸门的判据换成三条：
 *   (a) 观察域里**不许**再有 $0800–$1FFF 的点（读路径的镜像译码若被改回去，这里立刻红）；
 *   (b) 镜像证人条数＝成员数 × P2AV 里落在镜像带的高字节数，且每个 (成员,P) 恰好一条、
 *       种植互撞 clob 必须＝0——镜像目标落在 $0000..$07 与 $0200..$07，离零页和 scratch
 *       只隔几格，撞了格的点不能当"镜像寻址已验证"的证人；
 *   (c) 剩下的观察点必须**全部**是 io-reg（$4000–$7FFF），并逐点公开 P。
 * ★剩下那点属**口径边界**而不是没查：$4000 落在 $2000..$4017，_dispatchLoad() 把它交给
 * _regLoad()＝读 PPU 数据寄存器，值由 PPU 现场决定，而本通道的 82 列里没有任何 PPU 状态。
 * ★纠正一条我差点写进证据的说法：$0800 的读**不触发** _syncPpu——memory.js:86 那句在
 * else 分支里（addr≥$2000 才走得到），镜像分支在它之前就返回了。本通道不建模 PPU/APU
 * 时序，这一点对所有 RAM 读列一视同仁，不是镜像点新引入的盲区。
 * ★写路径的围栏仍留在 RAM_N，但这句话不再靠注释撑着：逐站记账的存写址最大值由 WSTORE
 * 记（站点覆盖全写面由 G8 判）。写一旦进镜像带，参照机照写而模型按围栏抛 IOFENCE ⇒
 * 两份实现的判定域分家（LAWBAD.domain，add10b 起计入 G2 条件），WSTORE 则是正面证人，
 * 不必只能从分家反推。*/
const IOROWS=[]; const MROWS=[]; const IBAD=[];
const MIRROR_P2AV=P2AV.filter((v)=>((v<<8)>=RAM_N)&&((v<<8)<MIRROR_TOP));
const perMirrorP={};
{ const memLines=fs.readFileSync(path.join(W,"boards/dd2/memory.js"),"utf8");
  const seg=(a,b)=>{ const i=memLines.indexOf(a), j=memLines.indexOf(b);
    return (i>=0&&j>i)?memLines.slice(i,j):null; };
  const rd=seg("read(addr,constVal){","write(addr,value){");
  const wr=seg("write(addr,value){","_syncPpu(addr){");
  const dl=seg("_dispatchLoad(addr){","_dispatchWrite(addr,value){");
  if(!rd||!wr||!dl) IBAD.push("memory.js 的总线读/写/派发函数体定位失败＝本闸门的说法没有来源");
  else { if(rd.indexOf("mem[addr&0x7ff]")<0) IBAD.push("总线读路径没有 mem[addr&0x7ff]");
    if(wr.indexOf("mem[addr&0x7ff]")<0) IBAD.push("总线写路径没有 mem[addr&0x7ff]");
    /* 镜像分支必须排在 io 派发**之前**，否则"$0800 是 RAM"在参照机里不成立 */
    const mi=rd.indexOf("if(addr<0x2000){"), di=rd.indexOf("_dispatchLoad");
    if(!(mi>=0&&di>mi)) IBAD.push("读路径的 addr<0x2000 分支不在 _dispatchLoad 之前＝镜像说法不成立");
    /* io-reg 留观察的依据：$2000..$4017 整段交给寄存器读，不是 open bus */
    if(dl.indexOf("return this._regLoad(addr)")<0)
      IBAD.push("_dispatchLoad 里没有 _regLoad＝io-reg 只能留观察这句话没有来源"); } }
{ const perK={}; const byCause={};
  for(const c of IO_CASES){
    if(c.P>=RAM_N&&c.P<MIRROR_TOP) IBAD.push("镜像点又回到观察域（读路径的 &$7ff 译码被改回去了？）"
      +" k"+c.k+" P=$"+hex4(c.P));
    const cz=c.P>=0x4000?"io-reg":"io-other";
    byCause[cz]=(byCause[cz]||0)+1;
    const t=(perK[c.k]=perK[c.k]||{}); t[cz]=(t[cz]||0)+1;
    IOROWS.push({k:c.k,P:hex4(c.P),cls:c.cls,cause:cz});
    if(cz==="io-other") IBAD.push("第三种 io 成因未声明 k"+c.k+" P=$"+hex4(c.P)); }
  /* (c) 观察域剩下的必须全是 io-reg */
  if(IOROWS.length!==(byCause["io-reg"]||0))
    IBAD.push("观察域里除了 io-reg 还有别的成因 "+JSON.stringify(byCause));
  for(const m of MEMBER_SPEC){ const t=perK[m.k]||{};
    if((t["io-reg"]||0)!==1) IBAD.push("k"+m.k+" 观察点分布 "+JSON.stringify(t)+"（应只剩 io-reg 1 个）"); }
  if(IO_CASES.length!==MEMBER_SPEC.length)
    IBAD.push("io 观察点 "+IO_CASES.length+" 个（应＝成员数 "+MEMBER_SPEC.length+"，每员一个 $4000）");
  for(const l of LAYERS){
    if(l.why.io&&/^P2A@/.test(l.id)===false)
      IBAD.push("层 "+l.id+" 冒出 io 观察 "+l.why.io+"（io 只该来自指针高位那一层）");
    if(/^P2A@/.test(l.id)&&l.obs!==1)
      IBAD.push("层 "+l.id+" 观察点 "+l.obs+"（镜像点进判定域后应只剩 $4000 那 1 个）"); }
  /* (b) 镜像证人 */
  const perMK={};
  for(const c of MIRROR_CASES){ const kk="k"+c.k+"@$"+hex4(c.P);
    perMK[kk]=(perMK[kk]||0)+1; perMirrorP[hex4(c.P)]=(perMirrorP[hex4(c.P)]||0)+1;
    if(c.clob) IBAD.push("镜像证人带种植互撞，不能当镜像寻址的证人 "+kk+" clob="+c.clob);
    if(!MIRROR_P2AV.includes(c.P>>8))
      IBAD.push("镜像证人的 P=$"+hex4(c.P)+" 不来自指针高位层（P2AV 落镜像带的是 "
        +MIRROR_P2AV.map((v)=>hex(v)).join(",")+"）");
    if(((c.P&0x7ff)+STREAM_N)>=RAM_N) IBAD.push("镜像目标越出本通道 RAM 窗口 "+kk);
    MROWS.push({k:c.k,P:hex4(c.P),mirror:hex4(c.P&0x7ff),clob:c.clob}); }
  const wantN=MEMBER_SPEC.length*MIRROR_P2AV.length;
  if(MIRROR_CASES.length!==wantN) IBAD.push("镜像证人 "+MIRROR_CASES.length+" 条（应 "+wantN
    +"＝成员 "+MEMBER_SPEC.length+" × P2AV 落在镜像带的高字节 "+MIRROR_P2AV.length+" 个）");
  const want=new Set();
  for(const m of MEMBER_SPEC) for(const v of MIRROR_P2AV) want.add("k"+m.k+"@$"+hex4(v<<8));
  for(const kk of Object.keys(perMK)) if(!want.has(kk)) IBAD.push("多出的镜像证人 "+kk);
  for(const kk of want) if(!perMK[kk]) IBAD.push("缺镜像证人 "+kk);
  if(WSTORE.max>=RAM_N) IBAD.push("存写落进镜像/io 区：全网格逐站存写址最大 $"+hex4(WSTORE.max)
    +" ≥ RAM_N $"+hex4(RAM_N)+" ⇒ 写路径也必须按 &$7ff 译码，围栏不能再留在 RAM_N");
  if(whyBad) IBAD.push("无归属观察 "+whyBad+" 个");
  for(const key of Object.keys(OBS_WHY))
    if(key!=="io") IBAD.push("观察原因 "+key+"="+OBS_WHY[key]+" 未经本闸门归类"); }
gate("G13-io-domain",IBAD.length===0,
  "io 域（add10b：镜像已搬进判定域）：观察点 "+IO_CASES.length+" 个，成因分布 "+JSON.stringify(
    IOROWS.reduce((a,r)=>{ a[r.cause]=(a[r.cause]||0)+1; return a; },{}))
  +"；逐点 "+IOROWS.map((r)=>"k"+r.k+":$"+r.P).join(" ")
  +"＝io-reg：$4000 经 _dispatchLoad→_regLoad 读 PPU 数据寄存器，本通道 82 列不含 PPU"+
  " ⇒ 按口径留观察（不是没查）"
  +"；镜像证人 "+MIRROR_CASES.length+" 条（成员 "+MEMBER_SPEC.length+" × P2AV 落镜像带的高字节 "
  +MIRROR_P2AV.length+" 个＝["+MIRROR_P2AV.map((v)=>hex(v)).join(",")+"]），逐 P 分布 "
  +JSON.stringify(perMirrorP)+"，逐条 "+MROWS.map((r)=>"k"+r.k+":$"+r.P+"→&$7ff=$"+r.mirror
    +"/clob"+r.clob).join(" ")+"（clob 全 0＝镜像目标没撞标量格，才配当证人）"
  +"；写围栏的机器证人＝逐站存写址最大 $"+hex4(WSTORE.max)+"（< RAM_N $"+hex4(RAM_N)
  +" ⇒ 写路径不需要镜像译码；站点覆盖全写面由 G8 判）"
  +"；镜像说法的源码核＝memory.js read() 的 addr<0x2000 分支排在 _dispatchLoad 之前 ＋ "
  +"write() 同式 ＋ _dispatchLoad 里 $2000..$4017 走 _regLoad"
  +"；违例 "+IBAD.length+" "+JSON.stringify(IBAD));'''

EDITS = [
    # 1) 头注：写死的 $051D 换成"由 G13 的机器读数钉住"（fix38 同一课：注释不写死数字）
    (" * 写路径的围栏仍留在 RAM_N（四员存写址上限 $041E,x=$051D 够不到镜像，见 G13 注记）。*/",
     " * 写路径的围栏仍留在 RAM_N——理由不写在注释里，由 G13 的机器证人钉住（全网格逐站\n * 存写址最大值必须 < RAM_N）。*/"),
    # 2) 写围栏证人的累加器
    ("const MIRROR_CASES=[];",
     "const MIRROR_CASES=[];\n/* 存写址的机器证人（add10b）：逐站记账（SITE 站点，站点覆盖全写面由 G8 判）里最大的那个\n * 总线址。写路径的围栏留在 RAM_N 这件事的全部依据就是它。*/\nconst WSTORE={max:0,at:\"0000\",n:0};"),
    # 3) one() 里记账
    ("  for(const c of mm.clob) WIT.clob[c]=(WIT.clob[c]||0)+1;",
     "  for(const c of mm.clob) WIT.clob[c]=(WIT.clob[c]||0)+1;\n  for(const s of mm.stores){ WSTORE.n++;\n    if(s.ea>WSTORE.max){ WSTORE.max=s.ea; WSTORE.at=hex4(s.ea); } }"),
    # 4) G2：此前 LAWBAD.domain 只打印不进条件＝把登记当判据引用；add10 之后镜像带正是\n    #    两份实现围栏必须一致的地方，所以计入条件。
    ('gate("G2-machine-vs-model",fails.length===0,',
     'gate("G2-machine-vs-model",fails.length===0&&LAWBAD.domain===0,'),
    ('"）；两份独立实现连『能不能算』都不一致的点 "+LAWBAD.domain);',
     '"）；两份独立实现连『能不能算』都不一致的点 "+LAWBAD.domain\n  +"（add10b 起这个数计入本闸门条件：此前只打印不判＝把登记当判据引用）");'),
    # 5) G11 的 P2A 读数（镜像点进判定域后，盲区声明覆盖的范围变了，读数要公开）
    ("const G11_ROWS=[],G11_BAD=[]; let G11_FULLMIS=0;",
     'const G11_ROWS=[],G11_BAD=[]; let G11_FULLMIS=0; let P2A_SUM="";'),
    ("  for(const m of MEMBER_SPEC){ const live=[];",
     '  P2A_SUM=Object.keys(by["P2A"]||{}).sort().map((k)=>"k"+k+" pts="+by["P2A"][k].pts\n    +" obs="+by["P2A"][k].obs+" 决策码="+by["P2A"][k].decodes.size).join("；");\n  for(const m of MEMBER_SPEC){ const live=[];'),
    ('"；基准腿读集（律侧）"+JSON.stringify(BASEREAD)+"；阴影盲区声明 "+JSON.stringify(CARRIED));',
     '"；基准腿读集（律侧）"+JSON.stringify(BASEREAD)+"；阴影盲区声明 "+JSON.stringify(CARRIED)\n  +"；P2A 层读数（add10 之后镜像点也进判定域，zp2a 的盲区声明现在连镜像带一起覆盖）"\n  +P2A_SUM+"＝决策码仍 1 种，因为**种植跟着址走**：改 $2A 等于把整块流字节连地址一起搬，"\n  +"改不到律真正看的那格（要判它活不活只有 G9 的阴影种植）");'),
    # 6) notJudged 里那句"下一批候选"已经做完了
    ('    "io 观察点不打分（io-mirror 8 点可按 &$7ff 精确建模＝下一批候选；io-reg 4 点只能留观察）",',
     '    "io 观察点不打分（add10 起 $0800–$1FFF 已按 &$7ff 当 RAM 镜像进判定域；剩下的 io-reg 那点"\n    +"读 PPU 数据寄存器，本通道 82 列不含 PPU 状态＝口径边界）",'),
]

# G13 整块替换：用起止标记定位（各自必须唯一）
G13_START = "/* ── G13 io 观察点：拆两种成因"
G13_END = '；违例 "+IBAD.length+" "+JSON.stringify(IBAD));'

def sha(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()

raw = TOOL.read_bytes()
before = sha(raw)
src = raw.decode("utf8")

# ── pass 1：全部锚点先验一遍
problems = []
i0 = src.find(G13_START)
if i0 < 0:
    problems.append("G13 起始锚点没找到")
    i1 = -1
else:
    if src.count(G13_START) != 1:
        problems.append("G13 起始锚点出现 %d 次" % src.count(G13_START))
    i1 = src.find(G13_END, i0)
    if i1 < 0:
        problems.append("G13 结束锚点没找到")
    elif src.count(G13_END) != 1:
        problems.append("G13 结束锚点出现 %d 次（不唯一，换更长的锚）" % src.count(G13_END))
    else:
        i1 += len(G13_END)
for old, new in EDITS:
    n = src.count(old)
    if n != 1:
        problems.append("锚点出现 %d 次：%s" % (n, old[:60]))
if problems:
    print("PASS1 FAIL"); [print("  ", p) for p in problems]; sys.exit(1)
print("PASS1 ok：G13 块 %d..%d ＋ %d 处小锚点全部唯一命中" % (i0, i1, len(EDITS)))

# ── pass 2：统一替换
src = src[:i0] + NEW_G13 + src[i1:]
for old, new in EDITS:
    src = src.replace(old, new)
out = src.encode("utf8")
after = sha(out)
assert after != before, "改后哈希与改前相同＝空操作"
TOOL.write_bytes(out)
print("sha256 改前", before)
print("sha256 改后", after)

g = subprocess.run(["node", "--check", "tools/arithgrid.js"], capture_output=True, text=True)
print("node --check rc=", g.returncode)
if g.returncode:
    print(g.stderr[:2000]); sys.exit(2)
print("语法门 PASS")
