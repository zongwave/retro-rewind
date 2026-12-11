#!/usr/bin/env python3
"""P5c15 生产者新增 10 · io-mirror 从观察域搬进判定域（G13 留的那条候选）

参照机 boards/dd2/memory.js 的总线译码（本件按源码结构核，不背结论）：
    read(addr) :62  if(addr<0x2000){ value=this.dataBus=this.mem[addr&0x7ff]; }
    write(addr):93  if(addr<0x2000){ this.mem[addr&0x7ff]=value; }
⇒ $0000–$1FFF 整段都按 **&$7ff** 落到同一份 2KB RAM：$0800/$0a00 不是外设，是镜像。
本工具此前把 RAM_N=$800 以上一律当 io（rdKind／rdRam／rdAbs 三处），于是 P2A 层里
$2A=$08/$0a 的 8 个点整点转观察——那 8 点本来是可以判的。

改哪几处（读路径全套，一处不落）：
  ① rdKind/readAbs ② 律的 rdRam ③ 模型的 rdAbs ④ **plan 的流字节种植**（种到镜像目标，
  否则那 8 点的流值仍是窗纹填充，判了也等于没控制）⑤ **shadowPlant 的流扰动**
  （不跟着镜像走 ⇒ 扰动打在没人读的格上，G9 会报"律说读了却无反应"的假违例，
   或更糟：安静地不反应而没人追问）。④⑤ 是本件最容易漏的两处，也是最有价值两处。
写路径**故意不设镜像**：wr 的围栏仍在 RAM_N，四员的存写址上限是 $041E,x=$051D，
够不到 $800——真出现写进镜像的点是新事实，得先重定"写面按哪个址登记"的口径，
不该由这次改动顺手接受（登记在下面 G13 的注记里）。

新增判据（G13 重写）：
  (a) 观察域里**不许再有** P 落在镜像带的点——把"镜像已进判定域"钉成会红的方向，
      谁把 rdKind 改回去这条立刻炸；
  (b) 镜像判定点数必须＝成员数 × P2AV 里落在镜像带的高字节数（本带＝4×2＝8），
      逐 P 分布公开；这些点的 clob 必须＝0（互撞的点上"这一格的值变了"必然连带别的格，
      那就不算镜像寻址的干净证人）；
  (c) 观察域剩下的必须全是 io-reg（$4000–$7FFF），且逐点 P 公开——与 (a) 合起来
      才是"剩下的观察都有理由"，而不是"还剩 4 个观察点"。
另注（★add10d 勘正）：我第一版在这里写"$0800 读还会顺带 _syncPpu（memory.js:86）"，
是**错的**：memory.js:67 的镜像分支排在 else 之前，addr<$2000 的读根本走不到 :86 那句
_syncPpu。本通道不建模 PPU/APU 时序，这一点对镜像点和其它 RAM 读列一视同仁，不是
镜像带新引入的盲区；真正的 PPU 边界是 $4000（_dispatchLoad→_regLoad 读数据寄存器），
那点仍留观察域，依据写在 G13 的 (c) 与注记里。
"""
import pathlib, hashlib, subprocess
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
EDITS = []
def rep(old, new, n=1): EDITS.append((old, new, n))

# ⓪ 常量
rep('''const RAM_LO=0x0000, RAM_N=0x800;''',
'''const RAM_LO=0x0000, RAM_N=0x800;
/* ★镜像带（add10）：参照机 memory.js:67/102 对 addr<$2000 一律走 mem[addr&$7ff]
 * ⇒ $0800/$0a00…$1FFF 都是同一份 2KB RAM 的镜像，不是外设。读路径按这个译码；
 * 写路径的围栏仍留在 RAM_N（四员存写址上限 $041E,x=$051D 够不到镜像，见 G13 注记）。*/
const MIRROR_TOP=0x2000, MIRROR_MASK=0x7ff;
const mirAddr=(a)=>a<MIRROR_TOP?(a&MIRROR_MASK):a;''')

# ① rdKind／readAbs
rep('''const rdKind=(a)=>a<RAM_N?"ram":(a>=0x8000?"rom":"io");''',
'''/* add10：<$2000 整段都是 RAM（镜像后 &<MIRROR_MASK）；$2000–$7FFF 才是本通道的 io
 * （PPU/APU 寄存器与扩展区 open bus——参照机那边有 _syncPpu／open bus 真语义，
 *   本工具给不出可信值 ⇒ 那部分继续整点转观察）。*/
const rdKind=(a)=>a<MIRROR_TOP?"ram":(a>=0x8000?"rom":"io");''')
rep('''  if(kd==="ram")return ram[a]; if(kd==="rom")return romAt(ctx,a); return 0xcd; };''',
'''  if(kd==="ram")return ram[a&MIRROR_MASK]; if(kd==="rom")return romAt(ctx,a); return 0xcd; };''')

# ② 律的 rdRam
rep('''  const rdRam=(a)=>{ if(a>=RAM_N) throw new Error("IOFENCE 律读到 io 区 $"+hex4(a)); return ram[a]; };''',
'''  const rdRam=(a)=>{ if(a>=MIRROR_TOP) throw new Error("IOFENCE 律读到 io 区 $"+hex4(a));
    return ram[a&MIRROR_MASK]; };   /* add10：镜像带按参照机译码读，不是 io */''')

# ③ 模型的 rdAbs
rep('''  const rdAbs=(at)=>{ if(at>=0x8000) return romAt(ctx,at);
    if(at>=RAM_N) throw new Error("IOFENCE 模型读到 io 区 $"+hex4(at)); return ram[at]; };''',
'''  const rdAbs=(at)=>{ if(at>=0x8000) return romAt(ctx,at);
    if(at>=MIRROR_TOP) throw new Error("IOFENCE 模型读到 io 区 $"+hex4(at));
    return ram[at&MIRROR_MASK]; };   /* add10：与参照机 memory.js:67 同式（&$7ff）*/''')

# ④ plan 的流字节种植走镜像目标
rep('''  if(ctx.flag&FLAG.strm) for(let y=0;y<STREAM_N;y++){ const a=(P+y)&0xffff;
    if(a<RAM_N) put(a,ctx.sb[y],"st"+y); }''',
'''  /* add10：流字节种在**镜像目标**上。只把读路径改成镜像而这里不动，$0800/$0a00 那些点
   * 读到的仍是窗纹填充——那等于"改了口径却没换证人"，判过了也不说明镜像寻址对。
   * 种在目标上还可能与标量格/数组格互撞（本带 P=$0800→$0000..$07、$0a00→$0200..$07，
   * 与 $11/$12/$29/$2A/$2B/$2C 与三个数组格都不撞）；真撞了由 clobbers 记成互撞点，
   * G13 要求镜像证人 clob＝0，不允许拿互撞点充当干净证人。*/
  if(ctx.flag&FLAG.strm) for(let y=0;y<STREAM_N;y++){ const a=mirAddr((P+y)&0xffff);
    if(a<RAM_N) put(a,ctx.sb[y],"st"+y); }''')

# ⑤ shadowPlant 的流扰动跟着镜像走
rep('''      for(let y=0;y<STREAM_N;y++){ const a=(P+y)&0xffff; if(a<RAM_N) ram[a]=base.sb[y]^0xa5; } } }''',
'''      /* add10：扰动必须打在**读路径真正会读的那个格**上（镜像目标），否则打在没人读的
       * $0800 上，G9 会拿"没反应"判成"律读错了"——那是我自己造的假违例。*/
      for(let y=0;y<STREAM_N;y++){ const a=mirAddr((P+y)&0xffff);
        if(a<RAM_N) ram[a]=base.sb[y]^0xa5; } } }''')

# ⑥ 镜像判定点的计数（G13 的证人来源）
rep('''const IO_CASES=[];                /* 每个 io 观察点的 {k,P,cls}：G13 按 P 拆成因 */''',
'''const IO_CASES=[];                /* 每个 io 观察点的 {k,P,cls}：G13 按 P 拆成因 */
/* 镜像证人（add10）：P 落在镜像带且**进了判定域**的点。逐 (P,槽) 记一条，
 * 判定域＝模型与律都没抛 IOFENCE 且参照机出口类是 exit（one() 里只在 md/law 都在时加）。*/
const MIRROR_CASES=[];''')
rep('''  CLDIST[mm.cls]=(CLDIST[mm.cls]||0)+1;
  const cm=codeOf(mm,!!md);''',
'''  CLDIST[mm.cls]=(CLDIST[mm.cls]||0)+1;
  const PFOR=ram[0x29]|(ram[0x2a]<<8);
  if(md&&law&&PFOR>=RAM_N&&PFOR<MIRROR_TOP)
    MIRROR_CASES.push({k:m.k,P:PFOR,clob:mm.clob.length});
  const cm=codeOf(mm,!!md);''')

for old, new, n in EDITS:
    assert src.count(old) == n, ("锚点命中 %d 次（应 %d）：%s" % (src.count(old), n, old[:70]))
for old, new, n in EDITS: src = src.replace(old, new, n)
for need in ["MIRROR_TOP=0x2000", "mirAddr(", "MIRROR_CASES.push", "at&MIRROR_MASK"]:
    assert need in src, "add10 缺要件：" + need

after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
subprocess.run(["node", "--check", "tools/arithgrid.js"], check=True)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
