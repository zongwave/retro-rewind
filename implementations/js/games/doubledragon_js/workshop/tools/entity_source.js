"use strict";
/* P5c7 「$00BF / $00C7 的取值来源」取证。
 * 纯取证，零规则落地：不命名 R-*、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom。
 *
 * 批次问题：P5c6 证到「给定 $00BF[$1B] 与 $00C7[$1B] 必然读到哪一行 8 字节、按什么算法改哪几格」；
 * P5c5 证到「这两个索引只在装载期被写、实战期稳定」。剩下唯一缺口＝**写入值从哪张表／哪条流来**。
 * 本批把这个问题拆成三条互相独立的证据链：
 *   ① 写站是谁 —— 静态候选（逐字节扫描全 PRG 的写形）＋ 动态归属（每条窗口内总线写入必落进某个
 *                  挂钩站的执行区间，且 [V]+[PK] 重放必须逐帧复现帧末快照 [F]）；
 *   ② 写入值从哪来 —— 写站之前所有「可能给目的寄存器赋值的指令」都算 def 候选，全部挂钩；
 *                  运行时取**最近真正执行过**的那条为本次写入的值出处，再按形态判定值等式；
 *   ③ 凭什么说这条链没骗人 —— 值等式逐事件判（预测值 vs 实际写进内存的值），新鲜度用全局写序号
 *                  与「源地址最近一次重写」双重量化，跨 NMI 的事件单独登记不入硬判据。
 *
 * 为什么 def 用「多候选＋动态裁决」而不是静态回找一条（v1 的教训，已写进证据文档）：
 *   6502 字节流不自同步——最短对齐窗口会把上一条指令的**立即数字节**当成合法指令
 *   （实锤两处：ph$0877b 的 $0A 是 lda #$0a 的操作数却解成 asl；ph$081e8 的 $02 解成幻影指令，
 *   于是 ph$081e9 的 sta 报出「窗口内找不到赋值」）。静态只能给出候选，不能给出结论。
 *
 * 口径纪律（沿用 P5c5/P5c6 的量具教训）：
 *   - 观测一律在 orig(c) **之前**取（入口址挂钩的 orig() 会一次跑完整条例程，之后读数不安全）；
 *   - idiom 只替换例程**入口**函数，span 内其余地址仍是每指令一个编译函数 ⇒ 逐指令挂钩在 idiom
 *     例程内部依然有效；写站或 def 候选落在 idiom 入口上 ⇒ orig() 吞掉整条例程，记 flag 不预测；
 *   - SS.feederOf 以例程 span 起点为反汇编起点，实测有写站落在登记入口之前 ⇒ 不用它；
 *   - 事件 PC ≠ 写指令起始 PC ⇒ [V] 一律反解写指令起始址；
 *   - 「哪条 def 是本次写入的值出处」用挂钩执行序号 hs 裁决，不用总线写序号 wseq
 *     （读型指令之间 wseq 不变 ⇒ 平局会把值出处错记到更早的装载上，见 §5 自我纠错①）；
 *   - 值等式的累加器入参取「进入 def 指令那一刻的 A」（dfa），不是「最近一条装载的读数」
 *     ——后者遇到 and ⇒ eor ⇒ ora 这类多算子链必然判不闭合（§5 自我纠错②）。
 *   - 同一进程只开一台 Machine（cpu.compiled 是 module-cache 共享表）。
 * 用法:
 *   node tools/entity_source.js --emit-golden tapes/dd2_source_domain_v1.jsonl
 *   node tools/entity_source.js --tape tape_play1 --frames 6000 --json /tmp/p5c7/p1.jsonl [--extra-sites f.json] */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const has=(n)=>argv.indexOf(n)>=0;
const SS=require("./selector_static.js");
const Machine=require(path.join(W,"boards/dd2/machine.js")).Machine;
const P=SS.P;
const LO=0xbf, HI=0xcd, NSLOT=7;
const hex=(n,w)=>String(n.toString(16)).padStart(w,"0");
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const L=(s)=>{ if(s===undefined) console.log(""); else console.log(s); };
const STORE={sta:"a",stx:"x",sty:"y"};
const RMWSET=new Set(["inc","dec","asl","lsr","rol","ror"]);
const ZPMODE=new Set(["z","X","Y"]);
const ABSMODE=new Set(["a","A","B"]);
const LOADMN=new Set(["lda","ldx","ldy"]);
const ALUMN=new Set(["adc","sbc","and","ora","eor"]);
const SHIFTEMN=new Set(["asl","lsr","rol","ror"]);
const TRANSFERMN=new Set(["tax","txa","tay","tya","dex","inx","dey","iny"]);
/* ── [S1] 静态候选写站 ─────────────────────────────────────────────────────────── */
const cands=[];
for(let ph=0;ph+4<P.length;ph++){ const d=SS.dec(ph);
  if(!d||!d.mn) continue;
  const isStore=Object.prototype.hasOwnProperty.call(STORE,d.mn);
  if(!isStore&&!RMWSET.has(d.mn)) continue;
  if(d.md==="I"||d.md==="J") continue;   /* 间接写的基址是指针所在零页，不是目的地址 */
  const base=(ABSMODE.has(d.md))?d.abs:d.zp;
  if(base===undefined||base<LO||base>HI) continue;
  cands.push({ph,d,base,isStore,flag:"",defs:[]});
}
const stC=cands.filter(c=>c.isStore), rmwC=cands.filter(c=>!c.isStore);
L("== [S1] 静态候选写站 ==");
L("  全 PRG 逐字节扫描：写形候选="+cands.length+"（store="+stC.length+"，rmw="+rmwC.length+"）");
const byDir={};
for(const c of cands){ const k=c.d.md+"/"+(c.isStore?"st":"rmw"); byDir[k]=(byDir[k]||0)+1; }
L("  按寻址形态="+Object.keys(byDir).sort().map(k=>k+":"+byDir[k]).join("  "));
/* ── [S2] def 候选集：回看 64 B 内**所有对齐链**上给目的寄存器赋值的指令（并集）───── */
/* 归类按**目的寄存器**而不是助记符像谁：模式字母沿用 selector_static.js 已逐个核过的 SPEC
 * 口径（i=立即数 m=隐含(TXA/TAY/TYA/INX/DEY/PLA…) c=累加器(ASL/LSR/ROL/ROR A) z/X/Y/a/A/B/I/J/r）。
 * ASL/LSR/ROL/ROR 只有 md==="c" 才写 A，内存形态写内存不碰 A；本核没有累加器 INC A/DEC A，
 * 故 inc/dec 一律不是 def；TAX/TAY 写 X/Y 而非 A，TXA/TYA 写 A 而非 X/Y。
 * （selector_static.DEFR 把 tax 记进 A 集、且 A/Y/X 三集各有一处串位，本工具不复用那张表，
 * 差异登记进证据文档而不是顺手改共享模块。） */
const REGW={lda:"a",ldx:"x",ldy:"y",pla:"a",adc:"a",sbc:"a",and:"a",ora:"a",eor:"a",
  tax:"x",txa:"a",tay:"y",tya:"a",dex:"x",inx:"x",dey:"y",iny:"y"};
const ACCSHIFT=new Set(["asl","lsr","rol","ror"]);
const writesReg=(d,reg)=>ACCSHIFT.has(d.mn)?(d.md==="c"&&reg==="a"):REGW[d.mn]===reg;
const MAXDEF=24;
function alignedStarts(ph,back){ const out=[];
  for(let s=ph-1;s>=Math.max(0,ph-back);s--){ let pc=s,ok=false;
    for(let g=0;g<96;g++){ if(pc===ph){ ok=true; break; } if(pc>ph) break;
      const d=SS.dec(pc); if(!d||d.len>4) break; pc+=d.len; }
    if(ok) out.push(s); }
  return out; }
function defKind(d){
  if((d.md==="i"||d.md==="c")&&LOADMN.has(d.mn)) return "imm";
  if(d.md==="z"||d.md==="X"||d.md==="Y"||d.md==="a"||d.md==="A"||d.md==="B"||
     d.md==="J"||d.md==="I") return "mem";
  if(d.mn==="pla") return "stack";
  return "chain";
}
function analyzeStore(c){
  c.reg=STORE[c.d.mn]; c.defs=[];
  const st=alignedStarts(c.ph,64);
  if(!st.length){ c.flag="NO_ALIGN"; return; }
  c.win=st[0]; c.winL=st[st.length-1];
  /* 扫**每条**对齐链取并集，而不是只扫最长那条链（自我纠错③）：对齐起点里既有真指令边界
   * 也有幻影边界，只扫一条链会顺着幻影边界跳过真正的赋值指令。反例＝ph$1881f sta $c7,X：
   * 真码是 lda #$00（ph$1881d）→ sta，但那条链从 ph$18813 落进幻影解码，只收到
   * ph$1881c 的幻影 asl $a9（实为 ldx #$06 的操作数字节），真 def 被漏掉 ⇒ 假 DEF_NOT_EXEC。
   * 真赋值指令自身一定是个对齐起点（CPU 就是按这个边界执行过来的），故并集必然覆盖它。 */
  const seen=new Map();
  for(const st0 of st){ let pc=st0,g=0;
    while(pc<c.ph&&g++<96){ const d=SS.dec(pc);
      if(!d||d.len>4) break;
      if(writesReg(d,c.reg)&&!seen.has(d.ph))
        seen.set(d.ph,{ph:d.ph,len:d.len,text:d.text,mn:d.mn,md:d.md,dk:defKind(d),
          imm:(d.imm===undefined?null:d.imm),abs:(d.abs===undefined?null:d.abs),
          zp:(d.zp===undefined?null:d.zp)});
      pc+=d.len; } }
  const list=[...seen.values()].sort((x,y)=>x.ph-y.ph);
  if(!list.length){ c.flag="NO_DEF_IN_WINDOW"; return; }
  c.defs=list.slice(-MAXDEF);
}
for(const c of stC) analyzeStore(c);
for(const c of rmwC) c.flag="RMW";
const IDIOM=require(path.join(WD,"idiom/index.js"));
const idiomEntries=new Set();
for(const mod of (Array.isArray(IDIOM)?IDIOM:[IDIOM])){ if(!mod||!mod.routines) continue;
  for(const rt of mod.routines) idiomEntries.add(rt.entryPhys); }
for(const c of cands){ if(c.defs.some(x=>idiomEntries.has(x.ph)))
    c.flag=(c.flag+" IDIOM_ENTRY_DEF").trim();
  if(idiomEntries.has(c.ph)) c.flag=(c.flag+" IDIOM_ENTRY_STORE").trim(); }
const withDefs=stC.filter(c=>c.defs.length);
let nHook=0; for(const c of withDefs) nHook+=c.defs.length;
L("  有对齐窗口的 store 站="+stC.filter(c=>c.win!==undefined).length+"/"+stC.length+
  "，其中找到 def 候选="+withDefs.length+"，候选总数="+nHook+
  "（平均每站 "+(nHook/Math.max(1,withDefs.length)).toFixed(1)+" 条，运行时按执行现场裁决）");
const noDefHist={};
for(const c of stC){ if(c.defs.length) continue; noDefHist[c.flag||"?"]=(noDefHist[c.flag||"?"]||0)+1; }
L("  无 def 候选的 store 站分布="+JSON.stringify(noDefHist));
/* ── [G] golden：静态结构＋全物理 PRG 字节，python 侧据此独立复算，不采信本工具结论 ── */
if(has("--emit-golden")){
  const OUT=arg("--emit-golden","");
  if(!OUT){ L("--emit-golden 需要输出路径"); process.exit(2); }
  const romBuf=require("./rom_image.js").readRom([]);
  const romMd5=crypto.createHash("md5").update(romBuf).digest("hex");
  let prgHex=""; for(let i=0;i<P.length;i++) prgHex+=hex(P[i],2);
  const lines=[];
  lines.push(JSON.stringify({t:"head",contract:"dd2-source-domain/v1",romMd5:romMd5,
    prgPhysBytes:P.length,
    prgNote:"t=prg 行＝SS.P（物理 PRG 图像 256 KiB，地址递增，未被 enableCompiled 的 erase 抹零）。"
      +"逻辑址→物理址＝mmc3.prg[(addr-0x8000)>>13]*0x2000+(addr&0x1FFF)，每条 S 事件带当时的 prg[4]。",
    window:{lo:"$00bf",hi:"$00cd",bytes:HI-LO+1},
    arrays:[{name:"$00BF",lo:"$00bf",hi:"$00c5",slot:7,role:"P5c6 组基表索引（记录域装载第一级）"},
            {name:"$00C7",lo:"$00c7",hi:"$00cd",slot:7,role:"P5c6 组内行指针索引（记录域装载第二级）"},
            {name:"$00C6/$00CE",note:"相邻字节，只作溢出对照"}],
    candRule:"逐字节扫描全 PRG：SS.dec(ph) 助记符 ∈ {sta,stx,sty,inc,dec,asl,lsr,rol,ror} 且寻址基址"
      +"（zp 形取零页基址，abs 形取 16 位基址）∈ [$00bf,$00cd]。间接写 (zp),Y/(zp,X) 的基址是指针所在"
      +"零页而非目的地址，故不入候选（若它真的写进本窗，由 [A5] 的未归属清单暴露并补挂）。"
      +"静态允许误检：完备性由动态层 [V]⊆[S] 区间 与 [F] 帧末快照重放两条独立判据保证。",
    defRule:"def 候选＝最长对齐窗口（能恰好落到写站的最小 s，回看 64 字节）内所有给目的寄存器"
      +"（sta→A/stx→X/sty→Y）赋值的指令，**取所有链的并集**（只扫一条链会顺着幻影边界跳过真指令，"
      +"反例 ph$1881f 漏掉 lda #$00），按址排序后保留最近 24 条。**静态只给候选**：6502 字节流不自同步，"
      +"最短窗口会把上一条指令的立即数字节解成合法指令（实锤 ph$0877b／ph$081e8 两处），"
      +"所以「哪条是本次写入的值出处」由运行时最近执行现场裁决。"
      +"「给目的寄存器赋值」按目的寄存器归类（模式字母口径见 selector_static.js 头注）："
      +"ASL/LSR/ROL/ROR 只有 md==c（累加器形）才算 A 的 def，内存形态写内存不碰 A；"
      +"本核无累加器 INC A/DEC A，inc/dec 一律不是 def；TAX/TAY 写 X/Y，TXA/TYA 写 A。"
      +"「最近执行」用**挂钩执行序号 hs**（每次 def 挂钩进入时全局 +1）判定，不用总线写序号"
      +" wseq——wseq 只在写总线时递增，lda $c7,Y 与 and #$7f 之间没有总线写，两者 wseq 相同，"
      +"按 wseq 取大会被更早那条平局抢走（本批自我纠错①）。",
    dkRule:"dk=imm 仅当 (md ∈ {i,c} 且 mn ∈ {lda,ldx,ldy})；dk=mem 当 md ∈ {z,X,Y,a,A,B,J,I}"
      +"（装载形给出被装载字节，ALU 形给出其内存操作数字节）；dk=stack＝pla；其余 dk=chain。",
    idiomNote:"idiom 只替换例程入口编译函数；写站或 def 候选落在入口上时 orig() 跑完整条例程 ⇒ "
      +"记 IDIOM_ENTRY_STORE／IDIOM_ENTRY_DEF，不参与硬判据。",
    counts:{candAll:cands.length,candStore:stC.length,candRmw:rmwC.length,
      withDefs:withDefs.length,defCandidates:nHook,idiomEntries:idiomEntries.size}}));
  for(const c of cands){
    let sb=""; for(let i=0;i<c.d.len;i++) sb+=hex(P[c.ph+i],2);
    const own=SS.routineAt(c.ph);
    lines.push(JSON.stringify({t:"site",ph:c.ph,base:c.base,mn:c.d.mn,md:c.d.md,bytes:sb,
      text:c.d.text,isStore:c.isStore,
      win:(c.win===undefined?null:c.win),winL:(c.winL===undefined?null:c.winL),
      defs:c.defs.map(x=>{ let b=""; for(let i=0;i<x.len;i++) b+=hex(x.ph?P[x.ph+i]:0,2);
        return {ph:x.ph,text:x.text,mn:x.mn,md:x.md,dk:x.dk,imm:x.imm,abs:x.abs,zp:x.zp,
          gap:c.ph-x.ph,bytes:b,own:(function(){ const o=SS.routineAt(x.ph); return o?o.name:null; })()}; }),
      flag:c.flag||"",own:own?own.name:null}));
  }
  lines.push(JSON.stringify({t:"prg",bytes:P.length,hex:prgHex}));
  fs.writeFileSync(OUT,lines.join("\n")+"\n");
  const sha=crypto.createHash("sha256").update(fs.readFileSync(OUT)).digest("hex");
  L("\n== [G] golden 写出 ==");
  L("  "+OUT+"  行数="+lines.length+"  sha256="+sha);
  if(!has("--run")) process.exit(0);
}
/* ── 动态层 ─────────────────────────────────────────────────────────────────────── */
if(!has("--no-run")){
const NUM=(v)=>{ const t=String(v).trim(); return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10); };
const N=NUM(arg("--frames","6000"));
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tapeFrames=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
/* pass2：把动态普查发现的「静态清单外」写站补进挂钩集（值出处仍按同一套候选规则分析）*/
if(has("--extra-sites")){ const ex=JSON.parse(fs.readFileSync(arg("--extra-sites",""),"utf8"));
  for(const item of ex){ const ph=typeof item==="number"?item:item.ph;
    if(cands.some(x=>x.ph===ph)) continue;
    const d=SS.dec(ph); if(!d) continue;
    const rec={ph,d,base:(ABSMODE.has(d.md)?d.abs:d.zp),isStore:!!STORE[d.mn],flag:"EXTRA",defs:[]};
    if(rec.isStore) analyzeStore(rec);
    cands.push(rec); }
  L("  [extra] 补挂静态清单外写站 "+ex.length+" 站"); }
let seq=0, ic=0, frame=0, lap=-1, wseq=0, hseq=0, lastWAddr=-1, lastWVal=-1;
const lastW=new Int32Array(0x10000);      /* 逻辑址（RAM 按 8 页镜像归一）→ 最近一次写入的 wseq */
const watch=new Set();                    /* def 源地址：总线普查对它们也记账，新鲜度独立可查 */
const logs=[], miss=[];
const alias=(a)=>a<0x2000?(a&0x7ff):a;
const inWin=(a)=>a>=LO&&a<=HI;
const peekByte=(ea)=>{ if(ea<0x2000) return m[ea&0x7ff];
  if(ea>=0x8000){ let v=m[ea]; const cc=bus.codeConst;
    if(cc){ const n8=bus.mmc3.mm.prg8k.length;
      const q=cc[(bus.mmc3.prg[(ea-0x8000)>>13]%n8)*0x2000+(ea&0x1FFF)]; if(q>=0) v=q; }
    return v; }
  return -1; };
const eaPhys=(ea)=>ea>=0x8000?cpu.physOf(ea):ea;
function eaOf(d){ const md=d.md;
  if(md==="i"||md==="c") return {ea:-1,imm:d.imm};
  if(md==="z") return {ea:d.zp};
  if(md==="X") return {ea:(d.zp+cpu.x)&0xff};
  if(md==="Y") return {ea:(d.zp+cpu.y)&0xff};
  if(md==="a") return {ea:d.abs};
  if(md==="A") return {ea:(d.abs+cpu.x)&0xffff};
  if(md==="B") return {ea:(d.abs+cpu.y)&0xffff};
  if(md==="J"){ const p=m[d.zp]|(m[(d.zp+1)&0xff]<<8); return {ea:(p+cpu.y)&0xffff,ptr:p}; }
  if(md==="I"){ const q=(d.zp+cpu.x)&0xff; const p=m[q]|(m[(q+1)&0xff]<<8);
    return {ea:(p+cpu.y)&0xffff,ptr:p}; }
  return null; }
const REGV={a:()=>cpu.a,x:()=>cpu.x,y:()=>cpu.y};
/* [V] 全帧总线普查 ＋ 写指令起始址反解 */
const WRMN=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ if(ph<0) return null;
  for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WRMN.has(d.mn)) continue;
    const md=d.md; let ea=null;
    if(md==="z") ea=d.zp; else if(md==="X"||md==="Y") ea=((md==="X"?x:y)+d.zp)&0xff;
    else if(md==="a") ea=d.abs; else if(md==="A") ea=(d.abs+x)&0xffff;
    else if(md==="B") ea=(d.abs+y)&0xffff;
    else if(md==="J") ea=((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff;
    else if(md==="I"){ const q=(d.zp+x)&0xff; ea=((m[q]|(m[(q+1)&0xff]<<8))+y)&0xffff; }
    if(ea===null||ea!==addr) continue;
    return {ip:ip,d:d}; }
  return null; }
const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; const pc=cpu.pc;
  if(pc===0xed88&&cpu.physOf(pc)===0x10000+pc) lap++;
  if(oe) oe(); };
const ow=bus.write.bind(bus);
bus.write=function(addr,value){ wseq++; lastW[alias(addr)]=wseq; lastWAddr=addr; lastWVal=value;
  if(inWin(addr)||watch.has(alias(addr))){ const ph=cpu.physOf(cpu.pc);
    const r=resolveAt(ph,addr,cpu.x,cpu.y);
    logs.push({s:seq,t:"V",f:frame,lap,w:wseq,addr:addr,al:alias(addr),vpre:m[alias(addr)],v:value,
      pc:hex5(ph),ip:r?hex5(r.ip):null,ipTxt:r?r.d.text:null,
      own:r?(SS.routineAt(r.ip)||{}).name||null:null});
    seq++; }
  return ow(addr,value); };
/* [D] def 候选挂钩：记下每条候选最近一次执行的现场 */
const dstate=new Map(), defExec=new Map(), hookedLoad=new Map();
function installLoadAt(dd){ const ph=dd.ph;
  if(hookedLoad.has(ph)) return hookedLoad.get(ph);
  const orig=cpu.compiled[ph];
  if(!orig){ hookedLoad.set(ph,null); return null; }
  const wrapped=(cc)=>{ const e=eaOf(dd); hseq++;
    const n=(defExec.get(ph)||0)+1; defExec.set(ph,n);
    if(e){ const rd=e.ea>=0?peekByte(e.ea):-1;
      if(e.ea>=0&&e.ea<0x8000) watch.add(alias(e.ea));
      dstate.set(ph,{n:n,hs:hseq,w:wseq,lap:lap,f:frame,ea:e.ea,phys:e.ea>=0?eaPhys(e.ea):-1,
        rd:rd,imm:(e.imm===undefined?null:e.imm),ptr:(e.ptr===undefined?null:e.ptr),
        a:cpu.a,x:cpu.x,y:cpu.y,p:cpu.p,ic:ic}); }
    orig(cc); };
  cpu.compiled[ph]=wrapped; hookedLoad.set(ph,wrapped); return wrapped; }
function pickChosen(c){ let best=null,bestDs=null;
  for(const dd of c.defs){ const ds=dstate.get(dd.ph); if(!ds) continue;
    if(!best||ds.hs>bestDs.hs){ best=dd; bestDs=ds; } }
  if(!best) return null; return {dd:best,ds:bestDs}; }
function pickLoadBefore(c,chosenPh,chosenHs){ let best=null,bestDs=null;
  for(const dd of c.defs){ if(dd.ph>=chosenPh||!LOADMN.has(dd.mn)) continue;
    const ds=dstate.get(dd.ph); if(!ds||ds.hs>=chosenHs) continue;
    if(!best||ds.hs>bestDs.hs){ best=dd; bestDs=ds; } }
  if(!best) return null; return {dd:best,ds:bestDs}; }
/* [S] 写站挂钩 */
const hookedStore=new Map(); let phantom=0, idiomEntrySites=0;
for(const c of cands){
  const orig=cpu.compiled[c.ph];
  if(!orig){ c.phantom=true; phantom++; continue; }
  const isEntry=idiomEntries.has(c.ph);
  if(isEntry) idiomEntrySites++;
  let nH=0;
  if(!isEntry) for(const dd of c.defs) if(installLoadAt(dd)) nH++;
  c.nHook=nH;
  const reg=c.reg, d=c.d, isRmw=!c.isStore;
  const wrapped=(cc)=>{ let rec=null; const e=eaOf(d);
    if(e&&e.ea>=LO&&e.ea<=HI){
      const base={s:seq++,t:"S",f:frame,lap,ic,w0:wseq,w1:0,ph:c.ph,txt:d.text,mn:d.mn,md:d.md,
        own:(SS.routineAt(c.ph)||{}).name||null,ea:e.ea,addr:e.ea,vpre:m[e.ea],
        ncand:c.defs.length,nhook:(c.nHook||0)};
      if(isRmw){ base.mode="rmw"; base.k="rmw"; rec=base; }
      else if(isEntry){ base.mode="idiom_entry"; base.k="idiom_entry";
        base.v=reg?REGV[reg]():null; rec=base; }
      else{
        const v=REGV[reg](); base.v=v; base.reg=reg;
        base.a=cpu.a; base.x=cpu.x; base.y=cpu.y;
        const ch=pickChosen(c); let ls=null;
        if(!ch){ base.k=(c.flag.indexOf("NO_ALIGN")>=0?"NO_ALIGN":"DEF_NOT_EXEC"); }
        else{ const dd=ch.dd, ds=ch.ds;
          base.k=dd.dk; base.dph=dd.ph; base.dtext=dd.text; base.dmn=dd.mn; base.dmd=dd.md;
          base.dimm=dd.imm; base.dw=ds.w; base.dn=ds.n; base.dlap=ds.lap; base.dfa=ds.a;
          base.dxa=ds.x; base.dya=ds.y; base.dp=ds.p;
          base.dea=ds.ea; base.dphys=ds.phys; base.drd=ds.rd; base.dptr=ds.ptr;
          base.dfreshG=(ds.w===wseq)?1:0;
          base.dhs=ds.hs; base.gapIc=(ds.ic===undefined?null:ic-ds.ic);
          base.dfreshS=(ds.ea>=0&&lastW[alias(ds.ea)]<=ds.w)?1:0;
          const isLoad=LOADMN.has(dd.mn);
          ls=isLoad?ch:pickLoadBefore(c,dd.ph,ds.hs);
          if(ls){ base.lph=ls.dd.ph; base.ltext=ls.dd.text; base.lmn=ls.dd.mn;
            base.lrd=ls.ds.rd; base.lea=ls.ds.ea; base.lphys=ls.ds.phys; base.lw=ls.ds.w;
            base.llap=ls.ds.lap; base.lfreshS=(ls.ds.ea>=0&&lastW[alias(ls.ds.ea)]<=ls.ds.w)?1:0; }
          base.shape=(ls?ls.dd.text+" ⇒ ":"")+dd.text+" ⇒ "+d.mn;
          base.tag=eqTag(base,ls?ls.ds:null); }
        if(ls&&ls.ds&&ls.ds.ea>=0&&ls.ds.ea<0x8000){ const pg=(ls.ds.ea>>8)&0xff; let o="";
          for(let i=0;i<256;i++) o+=hex(m[(pg<<8)+i],2); base.lpg=o; base.lpgPg=pg; }
        base.rdNow=(base.dea!==undefined&&base.dea>=0)?peekByte(base.dea):-1;
        let p0=""; for(let i=0;i<256;i++) p0+=hex(m[i],2);
        base.p0=p0; base.prg=bus.mmc3.prg.slice(0,4);
        base.v19=m[0x19]; base.v1a=m[0x1a]; base.v1b=m[0x1b]; base.v1c=m[0x1c];
        rec=base; } }
    orig(cc);
    if(rec){ rec.w1=wseq; rec.wA=lastWAddr; rec.wV=lastWVal; logs.push(rec); } };
  cpu.compiled[c.ph]=wrapped; hookedStore.set(c.ph,wrapped); }
/* 值等式：形态内单条规则，判定所需的一切都在事件里（python 侧独立重写同一套）*/
function eqTag(l,lds){
  const C=(l.dp&1)?1:0;
  const acc=(l.dfa===undefined||l.dfa===null)?null:l.dfa;
  const OPN=(l.dmd==="i"||l.dmd==="c")?l.dimm:l.drd;
  const hasOp=(OPN!==null&&OPN!==undefined);
  /* 算术/逻辑形：A 的入参取「进入该 def 指令那一刻的 A」（挂钩在 orig() 之前取样），
   * 操作数取该指令自己在同一时刻读到的字节。这样 def 之前串了几条 ALU 都不影响
   * 等式成立——v2 初版用「最近一条装载的读数」当入参，遇到 and #$80 ⇒ eor #$80 ⇒
   * ora $00c7,Y 这种多算子链必然判不闭合（自我纠错②）。 */
  if(acc!==null&&hasOp){
    if(l.dmn==="and"&&((acc&OPN)&0xff)===l.v) return "alu:and";
    if(l.dmn==="ora"&&((acc|OPN)&0xff)===l.v) return "alu:ora";
    if(l.dmn==="eor"&&((acc^OPN)&0xff)===l.v) return "alu:eor";
    if(l.dmn==="adc"&&((acc+OPN+C)&0xff)===l.v) return "alu:adc";
    if(l.dmn==="sbc"&&((acc-OPN-(1-C))&0xff)===l.v) return "alu:sbc"; }
  if(acc!==null&&l.dmd==="c"){
    if(l.dmn==="asl"&&((acc<<1)&0xff)===l.v) return "shift:asl";
    if(l.dmn==="lsr"&&((acc>>1)&0xff)===l.v) return "shift:lsr";
    if(l.dmn==="rol"&&(((acc<<1)|(C&1))&0xff)===l.v) return "shift:rol";
    if(l.dmn==="ror"&&(((acc>>1)|((C&1)<<7))&0xff)===l.v) return "shift:ror"; }
  if(ALUMN.has(l.dmn)||(ACCSHIFT.has(l.dmn)&&l.dmd==="c")) return null;
  if(l.k==="imm"&&LOADMN.has(l.dmn)) return ((l.dimm&0xff)===(l.v&0xff))?"load:imm":null;
  if(l.k==="mem"&&LOADMN.has(l.dmn)){ if(!l.dfreshS) return "load:mem:STALE";
    return (l.drd===l.v)?"load:mem":null; }
  if(TRANSFERMN.has(l.dmn)&&lds){ const src=(l.dmn==="txa"||l.dmn==="dex"||l.dmn==="inx")?l.dxa:l.dfa;
    if((l.dmn==="txa")&&l.dxa===l.v) return "transfer:txa";
    if((l.dmn==="tay"||l.dmn==="tax")&&l.dfa===l.v) return "transfer:ta";
    if(l.dmn==="tya"&&l.dya===l.v) return "transfer:tya";
    if((l.dmn==="dex"||l.dmn==="inx")&&src!==undefined&&src!==null)
      return (((l.dmn==="dex"?src-1:src+1)&0xff)===l.v)?"transfer:x":"transfer:x?";
    if((l.dmn==="dey"||l.dmn==="iny")&&l.dya!==undefined&&l.dya!==null)
      return (((l.dmn==="dey"?l.dya-1:l.dya+1)&0xff)===l.v)?"transfer:y":"transfer:y?";
    return null; }
  if(l.lrd!==undefined&&l.lrd!==null&&l.lfreshS&&l.lrd===l.v) return "load:direct";
  return null; }
L("\n== [S3] 动态挂钩装配 ==");
L("  挂钩写站="+hookedStore.size+"（静态误检无编译外壳="+phantom+"，落在 idiom 入口="+idiomEntrySites+
  "）  def 候选挂钩地址="+[...hookedLoad.values()].filter(x=>x).length);
/* 帧末快照 [F] ＋ 开机现场 [B0] ＋ 磁带 pokes [PK] ＋ 主循环 */
const snapWin=()=>{ const q=[]; for(let a=LO;a<=HI;a++) q.push(m[a]); return q; };
logs.push({s:seq++,t:"B0",f:-1,lap,q:snapWin()});
for(let f=0;f<N;f++){ frame=f;
  if(f<tapeFrames.length) ours.bus.setButtons(1,tapeFrames[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const item of pk){ const a=item[0],v=item[1];
    if(inWin(a)) logs.push({s:seq++,t:"PK",f,lap,w:null,addr:a,vpre:m[a],v});
    m[a]=v; }
  ours.frame();
  logs.push({s:seq++,t:"F",f,lap,q:snapWin()}); }
logs.sort((x,y)=>x.s-y.s);
const OUT=arg("--json","/tmp/entity_source.jsonl");
fs.writeFileSync(OUT,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
const Ss=logs.filter(l=>l.t==="S"), Vs=logs.filter(l=>l.t==="V"), Fs=logs.filter(l=>l.t==="F");
const Vw=Vs.filter(l=>inWin(l.addr));
const CLOSED=(t)=>!!t&&String(t).indexOf(":STALE")!=0&&t!=="NO_ALIGN"&&t!=="DEF_NOT_EXEC"&&
  t!=="rmw"&&t!=="idiom_entry";
L("\n== [A1] 层计数 ==");
L("  tape="+TAPE+" frames="+N+"  层计数="+JSON.stringify(cs)+"  窗口内总线写入="+Vw.length+
  "  全部总线写入(wseq)="+wseq);
/* ── [A2] 逐站：S 数／槽／值／等式闭合率 ──────────────────────────────────────── */
const bySite=new Map();
for(const l of Ss){ const k=hex5(l.ph)+" "+l.txt+" ["+(l.own||"未归属")+"]";
  if(!bySite.has(k)) bySite.set(k,{n:0,slots:new Set(),vals:new Map(),tags:new Map(),
    shapes:new Map(),dph:new Set(),ncand:0});
  const e=bySite.get(k); e.n++; e.slots.add(l.addr);
  if(l.v!==null&&l.v!==undefined) e.vals.set(hex(l.v,2),(e.vals.get(hex(l.v,2))||0)+1);
  const t=l.k==="rmw"?"rmw":(l.k==="idiom_entry"?"idiom_entry":(l.tag||l.k||"?"));
  e.tags.set(t,(e.tags.get(t)||0)+1);
  if(l.shape) e.shapes.set(l.shape,(e.shapes.get(l.shape)||0)+1);
  if(l.dph) e.dph.add(hex5(l.dph)+" "+l.dtext); }
L("\n== [A2] 写站归属与等式闭合（只列 S>0 的站）==");
for(const [k,e] of [...bySite.entries()].sort((a,b)=>b[1].n-a[1].n)){
  const tg=[...e.tags.entries()].sort((a,b)=>b[1]-a[1]);
  const closed=tg.filter(x=>CLOSED(x[0])).reduce((s,x)=>s+x[1],0);
  const vs=[...e.vals.entries()].sort((a,b)=>b[1]-a[1]).slice(0,8).map(x=>"$"+x[0]+"×"+x[1]);
  L("  "+k+"  S="+e.n+"  槽="+[...e.slots].map(x=>"$"+hex(x,2)).join(",")+
    "  闭合="+closed+"/"+e.n+"  等式="+tg.map(x=>x[0]+":"+x[1]).join(" "));
  L("      值="+vs.join(" ")+(e.vals.size>8?" …("+e.vals.size+" 种)":"")+
    "  裁决 def="+[...e.dph].slice(0,3).join(" / ")+([...e.dph].length>3?" …":"")); }
/* ── [A3] 全局等式分布 ─────────────────────────────────────────────────────────── */
const tagAll=new Map();
for(const l of Ss){ const t=l.k==="rmw"?"rmw":(l.k==="idiom_entry"?"idiom_entry":(l.tag||l.k||"?"));
  tagAll.set(t,(tagAll.get(t)||0)+1); }
L("\n== [A3] 值等式全局分布 ==");
const closedAll=[...tagAll.entries()].filter(x=>CLOSED(x[0])).reduce((s,x)=>s+x[1],0);
for(const [t,n] of [...tagAll.entries()].sort((a,b)=>b[1]-a[1]))
  L("  "+String(t).padEnd(18)+String(n).padStart(7)+(CLOSED(t)?"":"   ← 未闭合/不判定"));
L("  合计 S="+Ss.length+"  等式闭合="+closedAll+"（"+
  (100*closedAll/Math.max(1,Ss.length)).toFixed(1)+"%）");
/* ── [A4] 值出处族：立即数／ROM 表址／RAM 址／流指针 ────────────────────────────── */
const bySrc=new Map();
for(const l of Ss){ if(!CLOSED(l.tag)) continue;
  let src;
  if(l.tag==="load:imm") src="立即数 $"+hex(l.dimm,2)+" @ "+hex5(l.dph);
  else if(l.tag==="load:mem"){ const t=(l.dphys>=0x8000)?"ROM":"RAM";
    src=t+" 源址 $"+hex(l.dea,4)+"（phys "+hex5(l.dphys)+"）via "+l.dmn+" "+l.dmd; }
  else if(l.tag==="load:direct"){ const t=(l.lphys>=0x8000)?"ROM":"RAM";
    src=t+" 装载址 $"+hex(l.lea,4)+"（直通）"; }
  else src=l.tag+" ⇒ "+l.shape;
  if(!bySrc.has(src)) bySrc.set(src,{n:0,sites:new Set(),vals:new Map(),stale:0,cross:0,
    freshG:0,freshS:0,nSrc:0,noSrc:0,ptr:new Set()});
  const e=bySrc.get(src); e.n++; e.sites.add(hex5(l.ph));
  e.vals.set(hex(l.v,2),(e.vals.get(hex(l.v,2))||0)+1);
  if(l.dfreshG) e.freshG++;
  if(l.dea>=0){ e.nSrc++; if(l.dfreshS) e.freshS++; } else e.noSrc++;
  if(l.dlap!==l.lap) e.cross++;
  if(l.dptr!==undefined&&l.dptr!==null) e.ptr.add(hex(l.dptr,4)); }
L("\n== [A4] 值出处族（等式已闭合的事件按出处地址聚合）==");
for(const [k,e] of [...bySrc.entries()].sort((a,b)=>b[1].n-a[1].n)){
  const vs=[...e.vals.keys()].slice(0,6).map(x=>"$"+x);
  L("  "+k.padEnd(46)+" 事件="+String(e.n).padStart(6)+"  def后整机零写入="+String(e.freshG).padStart(6)+
    "  源址零重写="+(e.nSrc?(e.freshS+"/"+e.nSrc):"N/A").padStart(8)+
    (e.noSrc?("（无内存源址="+String(e.noSrc).padStart(6)+"）"):"")+"  跨NMI="+e.cross+
    "  值={"+vs.join(" ")+(e.vals.size>6?" …"+e.vals.size+"种":"")+"}"+
    (e.ptr.size?("  指针={"+[...e.ptr].slice(0,4).join(",")+(e.ptr.size>4?"…":"")+"}"):"")); }
/* ── [A5] 完备性①：窗口内每条总线写入必须落进某个挂钩站的执行区间 ───────────────── */
const cover=new Uint8Array(wseq+2);
for(const l of Ss){ if(l.w1<=l.w0||l.w1>=cover.length) continue;
  for(let w=l.w0+1;w<=l.w1;w++) cover[w]=1; }
const uncovered=Vw.filter(l=>!cover[l.w]);
L("\n== [A5] 完备性① 窗口内总线写入 ⊆ 挂钩站执行区间 ==");
L("  窗口内写入="+Vw.length+"  未归属="+uncovered.length);
const uncSite=new Map(); const uncExtra=[];
for(const l of uncovered){ const k=(l.ip||("事件址 "+l.pc+" 反解失败"))+" "+(l.ipTxt||"?")+
    " ["+(l.own||"未归属")+"]";
  if(!uncSite.has(k)) uncSite.set(k,{n:0,ph:(l.ip||null),addrs:new Set()});
  const e=uncSite.get(k); e.n++; e.addrs.add(hex(l.addr,2)); uncExtra.push(e.ph); }
for(const [k,e] of [...uncSite.entries()].sort((a,b)=>b[1].n-a[1].n))
  L("    未归属 "+k+"  ×"+e.n+"  落点=$"+[...e.addrs].join(",$"));
if(uncSite.size) L("    ⇒ 下一趟用 --extra-sites 补挂：["+[...new Set(uncExtra.filter(x=>x))].map(x=>parseInt(x.replace("ph$",""),16)).join(",")+"]");
/* ── [A6] 完备性②：[V]+[PK] 重放逐帧复现帧末快照 ───────────────────────────────── */
const rep=logs[0].q.slice(); let repMis=0,repCells=0; const repEx=[];
for(const l of logs){ if(l.t==="B0") continue;
  if(l.t==="V"&&inWin(l.addr)) rep[l.addr-LO]=l.v;
  else if(l.t==="PK"&&inWin(l.addr)) rep[l.addr-LO]=l.v;
  else if(l.t==="F"){ for(let i=0;i<rep.length;i++){ repCells++;
      if(rep[i]!==l.q[i]){ repMis++; if(repEx.length<6)
        repEx.push("f"+l.f+" $"+hex(LO+i,2)+" 重放="+hex(rep[i],2)+" 快照="+hex(l.q[i],2)); } } } }
L("  完备性② 重放比对：格子="+repCells+"  失配="+repMis+(repEx.length?("  "+repEx.join(" | ")):""));
/* ── [A7] 新鲜度与跨 NMI ───────────────────────────────────────────────────────── */
let withD=0,fG=0,fS=0,cross=0,stale=0;
for(const l of Ss){ if(l.dw===undefined||l.dw===null) continue; withD++;
  if(l.dfreshG) fG++; if(l.dfreshS) fS++; if(l.dlap!==l.lap) cross++;
  if(l.tag&&String(l.tag).indexOf(":STALE")>=0) stale++; }
{ const gd=new Map();
  for(const l of Ss){ if(l.gapIc===undefined||l.gapIc===null||!CLOSED(l.tag)) continue;
    const b=l.gapIc<=2?"≤2":(l.gapIc<=5?"3-5":(l.gapIc<=10?"6-10":">10"));
    gd.set(b,(gd.get(b)||0)+1); }
  L("  def→写站 指令距离分布（仅等式闭合事件）="+
    ["≤2","3-5","6-10",">10"].map(k=>k+":"+(gd.get(k)||0)).join("  ")); }
L("  新鲜度：有 def 现场="+withD+"  def 后整机零写入="+fG+"  def 源址零重写="+fS+
  "  跨 NMI="+cross+"  因陈旧不判定="+stale);
/* ── [A8] 本批主表：逐槽「值 ← 写站 ← 出处」 ───────────────────────────────────── */
const ARR=[{n:"$00BF[0..6]",lo:0xbf,hi:0xc5},{n:"$00C7[0..6]",lo:0xc7,hi:0xcd},
  {n:"邻居 $00C6",lo:0xc6,hi:0xc6},{n:"邻居 $00CE",lo:0xce,hi:0xce}];
L("\n== [A8] 逐槽：值 ← 写站 ← 出处 ==");
for(const a of ARR){ const rows=Ss.filter(l=>l.addr>=a.lo&&l.addr<=a.hi);
  if(!rows.length){ L("  ### "+a.n+"  带内写入=0"); continue; }
  L("  ### "+a.n+"  S="+rows.length);
  const g=new Map();
  for(const l of rows){ const k=hex5(l.ph)+" "+l.txt+" → $"+hex(l.addr,2)+" ["+(l.own||"未归属")+"]";
    if(!g.has(k)) g.set(k,{n:0,vals:new Map(),tags:new Map(),src:new Map()});
    const e=g.get(k); e.n++;
    const vk=(l.v===null||l.v===undefined)?"-":("$"+hex(l.v,2));
    e.vals.set(vk,(e.vals.get(vk)||0)+1);
    const t=l.k==="rmw"?"rmw":(l.tag||l.k||"?"); e.tags.set(t,(e.tags.get(t)||0)+1);
    let src="(未闭合)";
    if(l.tag==="load:imm") src="立即数 $"+hex(l.dimm,2)+" @ "+hex5(l.dph);
    else if(l.tag==="load:mem") src=(l.dphys>=0x8000?"ROM ":"RAM ")+"$"+hex(l.dea,4)+" @ "+hex5(l.dph);
    else if(l.tag==="load:direct") src="装载直通 $"+hex(l.lea,4)+" @ "+hex5(l.lph);
    else if(l.tag) src=l.tag+" ⇒ "+l.shape;
    e.src.set(src,(e.src.get(src)||0)+1); }
  for(const [k,e] of [...g.entries()].sort((x,y)=>y[1].n-x[1].n)){
    const vs=[...e.vals.entries()].sort((x,y)=>y[1]-x[1]).slice(0,9).map(x=>x[0]+"×"+x[1]);
    L("    "+k+"  ×"+e.n+"  等式="+[...e.tags.entries()].map(x=>x[0]+":"+x[1]).join(" "));
    L("        值="+vs.join(" ")+(e.vals.size>9?" …("+e.vals.size+" 种)":""));
    for(const [s,c] of [...e.src.entries()].sort((x,y)=>y[1]-x[1]).slice(0,4))
      L("        出处 "+s+"  ×"+c); } }
/* ── [A9] 负面证据与未闭合 ─────────────────────────────────────────────────────── */
L("\n== [A9] 负面证据 / 未闭合 ==");
const open=Ss.filter(l=>!CLOSED(l.tag));
const openBy=new Map();
for(const l of open){ const k=(l.tag||l.k||"?")+" @ "+hex5(l.ph)+" "+l.txt+" ["+(l.own||"未归属")+"]";
  openBy.set(k,(openBy.get(k)||0)+1); }
L("  未闭合 S="+open.length+"  形态数="+openBy.size);
for(const [k,n] of [...openBy.entries()].sort((a,b)=>b[1]-a[1]).slice(0,14))
  L("    "+k+"  ×"+n);
const siteHit=new Set(Ss.map(l=>l.ph));
L("  静态候选无编译外壳（误检）="+phantom+"  静态候选总数="+cands.length+
  "  实际写过本窗的站="+siteHit.size+
  "  带内从未执行的站="+cands.filter(c=>!c.phantom&&!siteHit.has(c.ph)).length+
  "（带内没跑到不可外推到带外）");
L("  事件流="+OUT+"  字节="+fs.statSync(OUT).size+
  "  sha256="+crypto.createHash("sha256").update(fs.readFileSync(OUT)).digest("hex"));
L("  watch(def 源地址)="+watch.size+"  def 候选执行总次数="+
  [...defExec.values()].reduce((s,v)=>s+v,0));
}
