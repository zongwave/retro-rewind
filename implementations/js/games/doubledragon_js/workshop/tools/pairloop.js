"use strict";
/* P5b37 `($19,$1A)` 槽对枚举与扫描漏斗 动态层采集器（纯取证，零规则落地；
 * 不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom；
 * 不改 tools/awrite.js／hitgate.js／loadsite.js，本文件独立）。
 *
 * 本量具只**记现场、不复算**：闸门判定式的独立复算在 evidence/p5b37_recompute.py。
 * 记账口径：
 *   · 每条闸门只钩**紧跟其后的那条判定分支**（钩子在指令边界执行，此刻的标志位正是
 *     被调例程留下的判定依据）——记录 该分支的标志（c/z/n/v），
 *     "这一对在哪一层被拦"由复算层按分支条件与事件顺序裁决，JS 侧不做归属推断。
 *   · 每条闸门把**它自己读到的输入字节**一起带出去（谓词六个状态字节、绝对差的四个坐标
 *     字节、类别表两字节），复算层据此独立重算判定式并与标志比对。
 *   · 钩点全部落在 object_scan_driver 的 span 内（idiom 外壳逐指令过 c.compiled[ph]，
 *     P5b36 已用 ph$0ad3d 证过可行）；驱动入口 ph$0ad20 是 idiom 入口址，一次钩＝整条双环
 *     跑完一次（pre/post 两端口径），故 [D] 的 post 字段是双环结束后的现场。
 *   · $19/$1A/$1B/$1C 不逐条记写入，改为在 O/O2/A/X 四类事件里带出现场值，由复算层按
 *     环的推进规则预测下一个值（预测失配＝存在链外第三方写手），这就是写手闭合判据。
 * 量具自我纠错（v1→v2）：v1 的十道闸门钩只带标志与输入字节，不带 lap 也不带 $19/$1A，
 *   于是「闸门时刻的槽对」只能由复算层的环模型**推导**，跨批互校也缺 lap 硬键
 *   （P5b36 [K7] 已证明帧戳不可当硬键）。v2 给每条闸门事件补 lap 与现场 $19/$1A，
 *   使复算层的环推进预测与**直接观测**逐闸门对拍，跨批互校也升级为 (lap,$19,$1A) 硬键。
 * 挂点（全部来自 tools/pairloop_static.js [Q1]/[Q2]）：
 *   [T]  ph$0ad00 timer_clear_if_flag34_8 入口（驱动的落穿上游）      [D]  ph$0ad20 双环入口
 *   [O]  ph$0ad24 外环头（$19 已写）        [O2] ph$0ad2b 内环起点就绪（$1A=$19+1 已写）
 *   [B1] ph$0ad2e  [B2] ph$0ad3b                                   ← 外环两道
 *   [A]  ph$0ad40 内环每对现场（含 V 旁路标志）＝迭代计数口径
 *   [B4] ph$0ad46  [B5] ph$0ad52  [B6] ph$0ad5b  [B7] ph$0ad60  [B8] ph$0ad69
 *   [B9] ph$0ad6e  [B10] ph$0ad76  [P] ph$0ad78（走完全部门→装载臂）  [B11] ph$0ad80
 *   [X]  ph$0ad8a 外环推进（三种来路：外环门落点／bpl 截断／内环耗尽）
 *   [R]  ph$0ad92 唯一出口 rts（[Q1q] 已证 span 内只有这一条 rts ⇒ 双环结束口径＋$19 出场恒 4）
 *   [INT] interruptSequence 唯一入口
 * 用法: node tools/pairloop.js --tape tape_advL4 --frames 11200 --win 0-11200 --json /tmp/pl.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>typeof v==="number"?v:parseInt(v,10);
const N=NUM(arg("--frames","11200"));
const [S0,S1]=arg("--win","0-"+N).split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_advL4");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
/* 无副作用读（P5b36 量具自我纠错：bus.read() 会注入幽灵总线周期，使本采集与
 * proxsite/hitgate/awrite 不在同一条时间轴上）。这里复刻 ROM 分支但不记周期。 */
const readPlain=(a)=>{ if(a>=0x8000){ const mmc3=bus.mmc3, n8=mmc3.mm.prg8k.length;
    const cc=bus.codeConst[(mmc3.prg[(a-0x8000)>>13]%n8)*0x2000+(a&0x1FFF)];
    return ((cc>=0?cc:m[a])&0xff); } return m[a]&0xff; };
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const CAT=(s)=>readPlain(0xad93+s);                 // 类别表 $AD93（驱动与它同窗，执行期可读）
const pred=(s)=>[m[0x3c+s]&0xff,m[0x3f5+s]&0xff,m[0x43+s]&0xff,m[0x4a+s]&0xff,m[0xc7+s]&0xff,m[0xbf+s]&0xff];
const YC=(s)=>[m[0x92+s]&0xff,m[0x9b+s]&0xff];
/* ── 挂钩自检（址↔指令，防"钩在数据上"）────────────────────────────────────── */
const WANT={0x0ad00:"jsr",0x0ad20:"lda",0x0ad24:"ldx",0x0ad2b:"jsr",0x0ad2e:"bcs",0x0ad3b:"bcs",
  0x0ad40:"bvs",0x0ad46:"beq",0x0ad52:"beq",0x0ad5b:"bcs",0x0ad60:"bcs",0x0ad69:"bcs",
  0x0ad6e:"bcs",0x0ad76:"bcs",0x0ad78:"jsr",0x0ad80:"bpl",0x0ad8a:"inc",0x0ad92:"rts"};
for(const k of Object.keys(WANT).map(Number)){ const d=SS.dec(k);
  if(!(d&&d.mn===WANT[k])) throw new Error("挂点自检失败 "+hex5(k)+" 应="+WANT[k]+" 实="+(d&&d.text)); }
const logs=[],miss=[]; let seq=0, frame=0, lap=-1, icnt=0;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
const iseqProto=Object.getPrototypeOf(cpu).interruptSequence;
Object.getPrototypeOf(cpu).interruptSequence=function(vector){ icnt++;
  if(inWin(frame)) logs.push({s:seq++,t:"INT",f:frame,lap,vec:vector.toString(16),pc:hex5(cpu.physOf(cpu.pc))});
  return iseqProto.call(this,vector); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push(hex5(ph)); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const st=(c)=>({c:c.c,z:c.z,n:c.n,v:c.v});

/* ── [T] 落穿上游 ＋ [D] 双环入口（idiom 外壳口径：pre/post 跨整条双环）──────── */
hook(0x0ad00,(c,orig)=>{ const q={s34:m[0x34],bit3:(m[0x34]>>3)&1,v19:m[0x19]};
  orig(c); if(inWin(frame)) logs.push({s:seq++,t:"T",f:frame,lap,...q,s34p:m[0x34]}); });
/* 注意：idiom **入口址**钩子的 orig(c) 在**块边界**就返回（P5b36 已把这件事记成
 * 「外壳在 ph$0b40e/0b410/0b412/0b413 处块边界返回」），所以 [D] 的 p* 字段是**首块返回**口径
 * （本例程首块止于 ph$0ad2b 的 jsr ⇒ p19 恒 0），**不是**双环结束口径。双环结束口径改由
 * [R]（唯一出口 ph$0ad92 的 rts 钩）给——静态 [Q1q] 证明那是 span 内唯一 rts。 */
hook(0x0ad20,(c,orig)=>{ const q={v19:m[0x19],v1a:m[0x1a],v1b:m[0x1b],v1c:m[0x1c],v04:m[0x04],v05:m[0x05],s34:m[0x34]};
  orig(c); if(inWin(frame)) logs.push({s:seq++,t:"D",f:frame,lap,...q,b19:m[0x19],b1a:m[0x1a]}); });
hook(0x0ad92,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"R",f:frame,lap,o:m[0x19],a:m[0x1a],b:m[0x1b],c1:m[0x1c]});
  orig(c); });
/* ── 外环头与内环起点就绪 ─────────────────────────────────────────────────── */
hook(0x0ad24,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"O",f:frame,lap,o:m[0x19],s34:m[0x34],h43:m[0x43+m[0x19]]});
  orig(c); });
hook(0x0ad2b,(c,orig)=>{ const o=m[0x19]; if(inWin(frame))
    logs.push({s:seq++,t:"O2",f:frame,lap,o,a:m[0x1a],b:m[0x1b],p:pred(o)});
  orig(c); });
/* ── 外环两道 ─────────────────────────────────────────────────────────────── */
hook(0x0ad2e,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"B1",f:frame,lap,o:m[0x19],a:m[0x1a],...st(c)}); orig(c); });
hook(0x0ad3b,(c,orig)=>{ const o=m[0x19]; if(inWin(frame))
    logs.push({s:seq++,t:"B2",f:frame,lap,o,a:m[0x1a],...st(c),bf:m[0xbf+o],c7:m[0xc7+o],p29:m[0x29],p2a:m[0x2a],p2b:m[0x2b],p2c:m[0x2c]});
  orig(c); });
/* ── 内环每对现场（V 旁路位一并带上）──────────────────────────────────────── */
hook(0x0ad40,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"A",f:frame,lap,o:m[0x19],a:m[0x1a],b:m[0x1b],c1:m[0x1c],s34:m[0x34],v:c.v});
  orig(c); });
/* ── 内环六道（＋档尾截断）────────────────────────────────────────────────── */
hook(0x0ad46,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"B4",f:frame,lap,o:m[0x19],a:m[0x1a],z:c.z}); orig(c); });
hook(0x0ad52,(c,orig)=>{ const o=m[0x19],a=m[0x1a]; if(inWin(frame)) logs.push({s:seq++,t:"B5",f:frame,lap,o,a,z:c.z,k1:CAT(o),k2:CAT(a)}); orig(c); });
hook(0x0ad5b,(c,orig)=>{ const a=m[0x1a],b=m[0x1b]; if(inWin(frame)) logs.push({s:seq++,t:"B6",f:frame,lap,o:m[0x19],a,b,c:c.c,p:pred(a),pf:pred(b)}); orig(c); });
hook(0x0ad60,(c,orig)=>{ const o=m[0x19],a=m[0x1a];
  if(inWin(frame)) logs.push({s:seq++,t:"B7",f:frame,lap,o,a,c:c.c,y1:YC(o),y2:YC(a),d29:m[0x29],d2a:m[0x2a]}); orig(c); });
hook(0x0ad69,(c,orig)=>{ const a=m[0x1a]; if(inWin(frame)) logs.push({s:seq++,t:"B8",f:frame,lap,o:m[0x19],a,c:c.c,b:m[0x1b],c1:m[0x1c],bf:m[0xbf+a],c7:m[0xc7+a],p2b:m[0x2b],p2c:m[0x2c]}); orig(c); });
hook(0x0ad6e,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"B9",f:frame,lap,o:m[0x19],a:m[0x1a],c:c.c,v04:m[0x04]}); orig(c); });
hook(0x0ad76,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"B10",f:frame,lap,o:m[0x19],a:m[0x1a],c:c.c,v05:m[0x05]}); orig(c); });
hook(0x0ad78,(c,orig)=>{ const o=m[0x19],a=m[0x1a]; if(inWin(frame))
    logs.push({s:seq++,t:"P",f:frame,lap,o,a,b:m[0x1b],c1:m[0x1c],v04:m[0x04],v05:m[0x05],h43:m[0x43+o]});
  orig(c); });
hook(0x0ad80,(c,orig)=>{ const o=m[0x19]; if(inWin(frame)) logs.push({s:seq++,t:"B11",f:frame,lap,o,a:m[0x1a],n:c.n,h43:m[0x43+o]}); orig(c); });
/* ── 外环推进（三来路）────────────────────────────────────────────────────── */
hook(0x0ad8a,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"X",f:frame,lap,o:m[0x19],a:m[0x1a],b:m[0x1b],c1:m[0x1c]});
  orig(c); });
const nk=Object.keys(WANT).length;
/* ── 主循环（磁带口径同 P5b33–P5b36：手柄＋pokes 都必须喂）─────────────────── */
for(;frame<N;frame++){
  if(frame<tape.length) ours.bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
}
fs.writeFileSync(arg("--json","/tmp/pairloop.jsonl"),
  logs.sort((a,b)=>a.s-b.s).map((l)=>JSON.stringify(l)).join("\n")+"\n");
/* ── 汇总 ───────────────────────────────────────────────────────────────────── */
const L=(s="")=>console.log(s), cnt=(t)=>logs.filter((l)=>l.t===t).length, by=(t)=>logs.filter((l)=>l.t===t);
L("# P5b37 槽对枚举与扫描漏斗 动态层  tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"  挂钩缺失="+miss.length+"（挂钩点 "+nk+" 个）");
L("");
L("## [Q0] 逐层计数自检（任何一层为 0 ⇒ 先区分「采集失效」与「本带真无样本」：看上游站计数）");
for(const [n,v] of [["T timer 上游",cnt("T")],["D 双环入口",cnt("D")],["R 唯一出口 rts",cnt("R")],["O 外环头",cnt("O")],["O2 内环起点就绪",cnt("O2")],
  ["B1 外谓词",cnt("B1")],["B2 外指针门",cnt("B2")],["A 内环对",cnt("A")],["B4 $1A==1",cnt("B4")],
  ["B5 类别",cnt("B5")],["B6 候选谓词",cnt("B6")],["B7 绝对差阈",cnt("B7")],["B8 候选指针门",cnt("B8")],
  ["B9 命中目标门",cnt("B9")],["B10 距离闸门",cnt("B10")],["P 走完全部门",cnt("P")],["B11 档尾截断",cnt("B11")],
  ["X 外环推进",cnt("X")],["INT",cnt("INT")]]) L("  ["+n+"] ＝ "+v);
L("");
L("## [Q1] 漏斗（逐闸门：到达数／放行数）");
const pass=(t)=>by(t).filter((l)=>l.c===0||l.z===0||l.n===1).length;   // 仅示意，裁决在复算层
const funnel=[["B1","c=0 放行"],["B2","c=0 放行"],["B4","z=0 放行（$1A≠1）"],["B5","z=0 放行（异类）"],
  ["B6","c=0 放行"],["B7","c=0 放行"],["B8","c=0 放行"],["B9","c=0 放行"],["B10","c=0 放行"],["B11","n=1 留内环"]];
for(const [t,note] of funnel){ const arr=by(t); if(!arr.length){ L("  "+t+" 到达 0（"+note+"）"); continue; }
  const ok=arr.filter((l)=>(t==="B4"||t==="B5")?l.z===0:(t==="B11"?l.n===1:l.c===0)).length;
  L("  "+t.padEnd(4)+" 到达 "+String(arr.length).padStart(7)+"  放行 "+String(ok).padStart(7)+"  拦 "+String(arr.length-ok).padStart(7)+
    "  （"+note+"）"); }
L("  [P] 走完全部门（＝P5b33 的 CL 口径）＝"+cnt("P"));
L("");
L("## [Q2] 配对定义域（到达内环的对／放行到各层的对）");
const dm=(arr,key)=>{ const o={}; for(const l of arr){ const k=l.o+"→"+l.a; o[k]=(o[k]||0)+1; } return o; };
L("  到达内环 [A] 的槽对＝"+JSON.stringify(dm(by("A"))));
L("  走到装载臂 [P] 的槽对＝"+JSON.stringify(dm(by("P"))));
const o19={},a1a={}; for(const l of by("A")){ o19[l.o]=(o19[l.o]||0)+1; a1a[l.a]=(a1a[l.a]||0)+1; }
L("  [A] 的 $19 分布＝"+JSON.stringify(o19)+" ｜ $1A 分布＝"+JSON.stringify(a1a));
L("");
L("## [Q3] 遍历顺序与外环出场自检");
L("  [R] 出口处的 $19 分布（静态预测恒＝4：外环 inc $19/cmp #$4 落穿到唯一 rts）＝"+
  JSON.stringify(by("R").reduce((o,l)=>{o[l.o]=(o[l.o]||0)+1;return o;},{}))+
  "  ｜ [R]/[D]＝"+cnt("R")+"/"+cnt("D"));
L("  [D] 首块返回处 $19 分布（首块止于 ph$0ad2b 的 jsr ⇒ 静态预测恒＝0）＝"+
  JSON.stringify(by("D").reduce((o,l)=>{o[l.b19]=(o[l.b19]||0)+1;return o;},{})));
L("  [O2] 的 $1A==$19+1 比例＝"+by("O2").filter((l)=>l.a===l.o+1).length+"/"+cnt("O2"));
{ const A=by("A"), D=by("D"); let k=0; const hist={};
  for(let di=0;di<D.length;di++){ const s0=D[di].s, s1=(di+1<D.length)?D[di+1].s:Infinity;
    const n=A.filter((l)=>l.s>s0&&l.s<s1).length; hist[n]=(hist[n]||0)+1; }
  L("  每次双环入口到达内环的对数分布（静态上界 22＝上三角）＝"+JSON.stringify(hist)); }
L("");
L("## [Q4] 两道旁路/截断的实际作用");
L("  [A] 处 V=1（$0034 bit6 置位，旁路 $1A==1 与类别两道）次数＝"+by("A").filter((l)=>l.v===1).length+"/"+cnt("A")+
  " ；$0034 值分布＝"+JSON.stringify(by("A").reduce((o,l)=>{o["0x"+l.s34.toString(16)]=(o["0x"+l.s34.toString(16)]||0)+1;return o;},{})));
L("  [B11] n=1（留内环）＝"+by("B11").filter((l)=>l.n===1).length+" ／ n=0（出内环）＝"+by("B11").filter((l)=>l.n===0).length);
L("  [X] 来路构成（三来路：外环门落点／bpl 截断／内环耗尽）＝按事件流在复算层裁决，本层只给计数＝"+cnt("X")+
  "（外环推进次数应＝[D] 次数×4 减去外环头之前的落穿；见 evidence/p5b37_recompute.py [K3]）");
L("");
L("## [Q5] 与既有批次的口径互校（本层只给原始计数，恒等式在复算层）");
L("  [B2]+[B8] 指针门调用＝"+(cnt("B2")+cnt("B8"))+"（外环侧 X=0＝"+cnt("B2")+"，内环侧 X=6＝"+cnt("B8")+
  "；P5b36 [K7] 的 PC1/PC2 应逐项相同，另加第三站 ph$0bf1c）");
L("  [B10] 距离闸门到达＝"+cnt("B10")+"（P5b34 的 [GT]/P5b36 的 [G] 口径＝jsr $b210 前的站，应逐项相同）");
L("  [P] ＝ P5b33 的 CL（三盘合计 306）＝"+cnt("P"));
L("  [A] ＝ P5b36 的 IT（内环 ph$0ad3d 计数）＝"+cnt("A"));
if(miss.length) L("\n## ⚠ 挂钩缺失清单＝"+JSON.stringify(miss));
