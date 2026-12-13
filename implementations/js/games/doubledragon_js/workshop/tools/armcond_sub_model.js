"use strict";
/* P5b61 解释器：按静态规格跑四条臂子程序，**只吃入口快照**，不碰真机器。
 * 为什么用"解释 ROM 字节"而不是"把每条例程的语义手写成 JS 函数"：
 *   手写成 10 个 JS 函数＝把 6502 控制流誊抄一遍，誊错一处就等于"模型自己编了一条规则"，
 *   而这条编出来的规则还可能恰好和机器结果一致（收敛到同一个 rts），从此再难发现。
 *   解释器的控制流直接来自 armcond_sub_spec 的可达指令表（ROM 字节），语义表只有 OPS 一份，
 *   且静态层已对可达集做过 opcode 普查：子集之外一条都不认（bad，不猜）。
 * 失败即抛的口径：读到 watch 之外的 RAM、跳到可达集之外的 PC、步数超限
 *   ＝bad 原因入列，分析层把该次调用记成"没有证人"，**不许拿它去凑一致率**。
 * 本文件不 import 机器、不读总线、不推周期：它是一次纯函数复算。
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、不进 implementations/rust/**。 */
const {SPEC,OPS,P,log2ph,FAM}=require("./armcond_sub_spec.js");
const L4=(n)=>"$"+String(n).toString(16).padStart(4,"0");
const HL=(lg)=>"log$"+lg.toString(16);
/* 可达指令表：逻辑址 → 解码条目（唯一来源＝静态层，本文件不自己解码） */
const CODE=new Map();
for(const r of SPEC.reachable){ if(typeof r.op!=="number"||!OPS[r.op]) continue;
  CODE.set(parseInt(r.log.slice(4),16),{op:r.op,mn:r.mn,len:r.len,md:r.md,
    imm:r.imm,zp:r.zp,abs:r.abs,rel:r.rel,wr:r.wr}); }
for(const [lg,rec] of CODE) if(rec.op===undefined) throw new Error("可达条目缺 opcode："+HL(lg));
/* ROM 读：逻辑址 → 物理槽字节（本族只在物理槽 6 的 $8000 窗口，静态层已逐字节验过） */
const romRead=(lg)=>{ const ph=log2ph(lg); return (ph===null||ph<0||ph>=P.length)?null:P[ph]; };
/* 表边界（越界读数要显式登记，不许静默读进代码字节） */
const TBL=SPEC.tables.map((t)=>({name:t.name,lo:t.logBase,hi:t.logBase+t.bytes-1}));
const STEP_CAP=4096;
/* mem：{get(a),set(a,v)}；a 已按机器口径归一到 $0..$7FF（与 boards/dd2/memory.js 的镜像一致） */
function interp(rootLog,mem,opts){
  const st={a:mem.rega(),x:mem.regx(),y:mem.regy(),c:mem.regc(),z:mem.regz(),n:mem.regn(),v:mem.regv()};
  const out={root:HL(rootLog),pc:HL(rootLog),steps:0,rts:null,leaf:[],leafC:[],br:[],writes:[],rom:[],bad:[],
    inTable:0,outTable:0};
  const stack=[]; let pc=rootLog, guard=0, curPcNext=null;
  const rd=(addr,idxReg)=>{               /* 读一个操作数：ROM 或 RAM；越界一律登记 */
    if(addr>=0x8000&&addr<0x10000){ const b=romRead(addr); if(b===null){ out.bad.push("romUnreadable:"+HL(addr)); return 0; }
      const t=TBL.find((t)=>addr>=t.lo&&addr<=t.hi);
      if(t) out.inTable++; else if(addr>=0x851c&&addr<=0x853b+0) out.outTable++;
      out.rom.push({addr:HL(addr),v:b,slot:idxReg||null}); return b; }
    if(addr>=0x2000&&addr<0x4000){ out.bad.push("ppioRead:"+L4(addr)); return 0; }
    const n=addr&0x7ff; const v=mem.get(n);
    if(v===null||v===undefined){ out.bad.push("ramUnwatched:"+L4(addr)); return 0; }
    return v; };
  const wr=(addr,val)=>{ const n=addr&0x7ff; const ok=mem.set(n,val);
    if(!ok) out.bad.push("ramUnwatchedW:"+L4(addr));
    out.writes.push({a:"$"+n.toString(16),v:val&0xff,pc:curPcNext}); };
  const nz=(v)=>{ v&=0xff; st.z=(v===0)?1:0; st.n=(v&0x80)?1:0; };
  while(guard++<STEP_CAP){
    const rec=CODE.get(pc);
    if(!rec){ out.bad.push("pcNotReachable:"+HL(pc)); break; }
    const o=OPS[rec.op]; st.pc=HL(pc); out.steps++;
    /* 写事件登记的是**下一条指令的地址**：本机总线钩发出写时 cpu.pc 已经推进，
     * 两边同口径才比得动（P5b61 首版拿 log$84cd 去对 ph$184cf，差的就是这一条）。*/
    curPcNext=HL((pc+rec.len)&0xffff);
    /* ── 取操作数（按寻址模式；变址只用 X/Y 现值，不模拟跨页加周期＝本批只关语义）── */
    let val=null,ea=null;
    if(o.md==="i") val=rec.imm;
    else if(o.md==="z") { ea=rec.zp; val=rd(ea,null); }
    else if(o.md==="zx"){ ea=(rec.zp+st.x)&0xff; val=rd(ea,"x"); }
    else if(o.md==="zy"){ ea=(rec.zp+st.y)&0xff; val=rd(ea,"y"); }
    else if(o.md==="aa"){ ea=rec.abs; val=rd(ea,null); }
    else if(o.md==="aax"){ ea=(rec.abs+st.x)&0xffff; val=rd(ea,"x"); }
    else if(o.md==="aay"){ ea=(rec.abs+st.y)&0xffff; val=rd(ea,"y"); }
    if(out.bad.length) break;
    switch(o.mn){
      case "lda": st.a=val; nz(st.a); break;
      case "ldx": st.x=val; nz(st.x); break;
      case "ldy": st.y=val; nz(st.y); break;
      case "sta": wr(ea,st.a); break;
      case "sty": wr(ea,st.y); break;
      case "and": st.a&=val; nz(st.a); break;
      case "ora": st.a|=val; nz(st.a); break;
      case "eor": st.a^=val; nz(st.a); break;
      case "bit": st.z=((st.a&val)===0)?1:0; st.n=val&0x80?1:0; break;
      case "cmp": case "cpx": case "cpy":{ const r0=o.mn==="cmp"?st.a:(o.mn==="cpx"?st.x:st.y);
          const t=r0-val; st.c=(t>=0)?1:0; nz(t&0xff); break; }
      case "adc": case "sbc":{ const m=o.mn==="adc"?val:((~val)&0xff);
          const t=st.a+m+st.c; st.v=((((st.a^t)&(m^t))&0x80))?1:0; st.c=(t>255)?1:0; st.a=t&0xff; nz(st.a); break; }
      case "inc": case "dec":{ const t=o.mn==="inc"?val+1:val-1;
          /* RMW 在总线上发**两条**写：先把原值写回、再写新值（机器侧总线钩同样看到两条）*/
          wr(ea,val&0xff); wr(ea,t&0xff); nz(t&0xff); break; }
      case "asl":{ st.c=(st.a>>7)&1; st.a=(st.a<<1)&0xff; nz(st.a); break; }
      case "lsr":{ st.c=st.a&1; st.a>>=1; nz(st.a); break; }
      case "clc": st.c=0; break;
      case "sec": st.c=1; break;
      case "clv": st.v=0; break;
      case "tax": st.x=st.a; nz(st.x); break;
      case "txa": st.a=st.x; nz(st.a); break;
      case "tay": st.y=st.a; nz(st.y); break;
      case "tya": st.a=st.y; nz(st.a); break;
      case "nop": break;
      case "bcc": case "bcs": case "beq": case "bne":
      case "bmi": case "bpl": case "bvc": case "bvs":{
        const cond=({bcc:st.c===0,bcs:st.c===1,beq:st.z===1,bne:st.z===0,
          bmi:st.n===1,bpl:st.n===0,bvc:st.v===0,bvs:st.v===1})[o.mn];
        out.br.push({b:HL(pc),mn:o.mn,side:cond?"taken":"fall"});
        pc=cond?rec.rel:pc+rec.len; continue; }
      case "jsr": if(!CODE.has(rec.abs)){ out.bad.push("jsrTargetOutsideSpec:"+HL(rec.abs)); }
        else { stack.push(pc+rec.len); pc=rec.abs; continue; } break;
      case "jmp": pc=rec.abs; continue;
      case "rts":{ out.leaf.push(HL(pc)); out.leafC.push(st.c);   /* 返回进位＝那次叶子的判定值 */
          if(!stack.length){ out.rts=HL(pc); out.end={a:st.a,x:st.x,y:st.y,c:st.c,z:st.z,n:st.n,v:st.v};
            out.steps=guard-1; if(!out.end) out.end={a:st.a,x:st.x,y:st.y,c:st.c,z:st.z,n:st.n,v:st.v};
            return out; }
          pc=stack.pop(); continue; }
      default: out.bad.push("unimplementedMnemonic:"+o.mn); }
    if(out.bad.length) break;
    pc=(pc+rec.len)&0xffff; }
  if(!out.bad.length) out.bad.push("stepCapExceeded");
  out.end={a:st.a,x:st.x,y:st.y,c:st.c,z:st.z,n:st.n,v:st.v};
  return out; }
/* 快照 → mem 适配器：只认 watch 名册里的地址（越界返回 null＝bad，不是猜一个值） */
function memFromSnapshot(hexOrArr,watchList){
  const m=new Map(); const list=watchList||SPEC.watch.list.map((s)=>parseInt(s.slice(1),16));
  if(typeof hexOrArr==="string"){ for(let i=0;i<list.length;i++)
      m.set(list[i],parseInt(hexOrArr.substr(i*2,2),16)); }
  else { for(let i=0;i<list.length;i++) m.set(list[i],hexOrArr[i]); }
  const dirty=new Map(); let reg={a:0,x:0,y:0,c:0,z:0,n:0,v:0};
  return {setReg:(r)=>{ reg=r; },m,dirty,
    /* ★写后读必须走 dirty（首版先查快照＝把入口快照当恒值，inc $19 之后 lda $19
     *   还是 0，循环永远走不完＝自旋到步数上限。快照是"入口时刻"，不是常量表。）*/
    get:(a)=>(dirty.has(a)?dirty.get(a):(m.has(a)?m.get(a):null)),
    set:(a,v)=>{ if(!m.has(a)&&!dirty.has(a)) return false; dirty.set(a,v&0xff); return true; },
    rega:()=>reg.a,regx:()=>reg.x,regy:()=>reg.y,regc:()=>reg.c,regz:()=>reg.z,regn:()=>reg.n,regv:()=>reg.v,
    final:(a)=>dirty.has(a)?dirty.get(a):(m.has(a)?m.get(a):null),
    touched:()=>dirty}; }
module.exports={interp,memFromSnapshot,CODE,TBL,STEP_CAP};
