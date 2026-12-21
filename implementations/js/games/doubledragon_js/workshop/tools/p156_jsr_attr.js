"use strict";
/* P5b155 —— bank2 `$BDF8..$BEC1` 例程族（p5b147 别名五站的宿主）Y 装载来源＋入边闭合。
 * 静态判据（任一不成立即 throw）：
 *  S1 例程族边界字节钉（头 jmp $bea8 / 子程头 sta $04;sty $05 / 三支 sta $0486,Y 等）；
 *  S2 线性解码闭合：$BDF8..$BEC1 逐条解码，分支目标全落族内，jmp 仅 $beb2，jsr 仅 $be5e，rts 收尾 $BE5D/$BEC0，子程边界 $BE5E 落指令首；
 *  S3 Y 触及指令全集＝{tay@bdfe/be07/be14/be64, tya@be62（读 Y 写 A）, iny@be08, sty $05@be60（读 Y 写零页）, ldy $05@beba, iny@bebc}（无 ldy# / ldy abs / plp）；
 *  S4 子程站点 bea2 前驱＝bea0、beaf 前驱＝bead（唯一）；
 *  S5 入边小端扫描：JSR/JMP 目标 CPU 址∈族区 ⇒ 族内自跳 5 条＋族外候选 4 条（逐集钉死）；
 *  S6 地标字节段全 PRG 唯一（各 8B）。
 * 动态四通道（九带）：
 *  C1 bus.write $8000/$8001（MMC3 命令/数据寄存器 CPU 存储笔）逐站计数＋值直方＋首 8 笔样本；
 *  C2 bus.write $0486..$0498（主程式站点可达闭包＋16 余量）逐站计数＋Y 直方＋单元直方＋首 8 笔；
 *  C3 cpu.onEnd 到达：bank6 尾跳 ph$1bd52/ph$1be34＋族头/入边候选 ph$bdf8/$bdfb/$a344/$b085/$be5e（口径＝onEnd，
 *     编译模式下 per-instruction 不保证⇒只作旁证，承重＝C5）；
 *  C4 每帧 mmc3.prg 快照（★v3 写成 machine.mmc＝undefined⇒通道结构性失效，九带"0 帧可见"作废）＋
 *     C4b 帧内口径：每次 $8001 写后看 prg 是否含 8K#5，计装载/卸载次数与映射签名直方；
 *  C5 族内写的现场栈顶返回址（JSR 返回址＝调用方＋3）＋SP＋当刻 prg 签名＝调用方归属的承重通道。
 * 反空转闸门：J1 族站写 $04A5＝0；J2 族体写非零而帧内映射通道报 0 ⇒ throw（通道失效探测器）。
 * 用法：node p155_family_y.js [--tape t --band b --frames N --json out.jsonl] */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n);
  if(i<0&&argv.some(a=>a.startsWith(n+"="))) throw new Error("arg 严格化：参数必须空格形");
  return i>=0?argv[i+1]:d;};
const ST=require("./paramlife_static.js"); const prg=ST.prg;
const FAM_LO=0x0bdf8, FAM_HI=0x0bec1, SUB_LO=0x0be5e;
const hex2=(v)=>v.toString(16).padStart(2,"0");
const hex4=(v)=>"$"+v.toString(16).padStart(4,"0");
const bytes=(a,n)=>[...prg.subarray(a,a+n)].map(hex2).join(" ");
const need=(a,pat,msg)=>{ const b=bytes(a,pat.split(" ").length);
  if(b!==pat) throw new Error("S1 字节钉失败 "+msg+" ph$"+a.toString(16)+" 实际["+b+"] 期望["+pat+"]"); };
/* ---- S1 ---- */
need(FAM_LO,"4c a8 be","族头 jmp $bea8");
need(0x0bdfb,"85 1b","头 sta $1b");
need(0x0bdff,"a5 1b","lda $1b");
need(0x0be01,"29 0f","and #$f");
need(0x0be03,"20 5e be","jsr $be5e#1");
need(0x0be06,"8a a8 c8","txa/tay/iny");
need(0x0be09,"a5 1b 4a","lda $1b;lsr");
need(0x0be0f,"20 5e be","jsr $be5e#2");
need(0x0be12,"8a 4a a8","txa/lsr/tay");
need(0x0be15,"b9 88 04","lda $0488,Y");
need(0x0be1c,"a9 99","lda #$99");
need(0x0be1e,"99 86 04","sta $0486,Y#1");
need(0x0be21,"99 87 04","sta $0487,Y");
need(0x0be24,"a9 09","lda #$9");
need(0x0be26,"99 88 04","sta $0488,Y");
need(SUB_LO,"85 04 84 05 98 4a a8","子程头 sta $04;sty $05;tya;lsr;tay");
need(0x0be9b,"b9 86 04","支1 lda $0486,Y");
need(0x0be9e,"29 0f 05 06","and #$f; ora $6");
need(0x0bea2,"99 86 04","sta $0486,Y#2");
need(0x0beab,"29 f0 05 06","and #$f0; ora $6 支2");
need(0x0beaf,"99 86 04","sta $0486,Y#3");
need(0x0beb2,"a5 04 c9 0a","尾 lda $4;cmp #$a");
/* ---- S2 线性解码闭合 ---- */
const decMap=new Map(); { let a=FAM_LO,guard=0;
  while(a<=FAM_HI+1){ if(guard++>400) throw new Error("S2 解码不收敛");
    let d; try{ d=ST.dec(a); }catch(e){ throw new Error("S2 dec 失败 ph$"+a.toString(16)); }
    const len=d.len||1; decMap.set(a,{text:d.text,len}); a+=Math.max(1,len); } }
const rows=[...decMap.keys()]; const lastRow=rows[rows.length-1]; const preRow=rows[rows.length-2];
{ const r=decMap.get(preRow), rl=decMap.get(lastRow);
  if(!(preRow===0x0bec0&&/^rts/.test(r.text)&&lastRow===0x0bec1))
    throw new Error("S2 族尾须 $bec0 rts＋$bec1 越界行，实得 ph$"+preRow.toString(16)+" "+r.text+" / ph$"+lastRow.toString(16)+" "+rl.text); }
{ const r=decMap.get(0x0be5d); if(!r||!/^rts/.test(r.text)) throw new Error("S2 中段 rts@be5d 缺失"); }
if(!decMap.has(SUB_LO)) throw new Error("S2 子程头 $be5e 不落指令首（子程边界不成立）");
for(const [a,d] of decMap){ const t0=d.text;
  const mb=/^b[a-z]{2} ph\$([0-9a-f]+)$/.exec(t0);
  if(mb){ const t=parseInt(mb[1],16); if(t<FAM_LO||t>FAM_HI) throw new Error("S2 分支出族 @ph$"+a.toString(16)+" -> "+mb[1]); }
  const mj=/^jsr ph\$([0-9a-f]+)$/.exec(t0);
  if(mj){ const t=parseInt(mj[1],16); if(t!==SUB_LO) throw new Error("S2 jsr 非子程头 @ph$"+a.toString(16)); }
  const mp=/^jmp ph\$([0-9a-f]+)$/.exec(t0);
  if(mp){ const t=parseInt(mp[1],16); if(t!==0x0beb2) throw new Error("S2 jmp 出格 @ph$"+a.toString(16)); } }
/* ---- S3 Y 触及全集 ---- */
const yTouch=new Map([[0x0bdfe,"tay"],[0x0be07,"tay"],[0x0be14,"tay"],[0x0be64,"tay"],[0x0be62,"tya"],[0x0be08,"iny"],[0x0be60,"sty $05"],[0x0beba,"ldy $05"],[0x0bebc,"iny"]]);
for(const a of [...decMap.keys()]){ const t=decMap.get(a).text; marked_check: {
  const isY=/^(tay|tya|iny|dey|ldy|sty|plp)\b/.test(t);
  const want=yTouch.get(a);
  if(isY&&!want) throw new Error("S3 意外 Y 触及 ph$"+a.toString(16)+" ["+t+"]");
  if(want){ const tok=t.split(" ")[0];
    const ok=(want==="tay"&&tok==="tay")||(want==="iny"&&tok==="iny")||(/^tya/.test(t)&&/^tya/.test(want))||(/^ldy \$5\b/.test(t)&&want==="ldy $05")||(/^sty \$5\b/.test(t)&&want==="sty $05");
    if(!ok) throw new Error("S3 钉位形不符 ph$"+a.toString(16)+" ["+t+"] 期望 "+want); } } }
/* ---- S4 站点前驱唯一 ---- */
{ const p=0x0bea0+decMap.get(0x0bea0).len; if(p!==0x0bea2) throw new Error("S4 bea2 前驱不唯一");
  const q=0x0bead+decMap.get(0x0bead).len; if(q!==0x0beaf) throw new Error("S4 beaf 前驱不唯一"); }
/* ---- S5 入边小端扫描 ---- */
const {buildRom}=require("./rom_image.js");
const img=buildRom(); const off=16+((img[6]&4)?16:0); const prgLen=img[4]*16384;
const P=img.subarray(off,off+prgLen);
const edges=[]; for(let p=0;p+2<prgLen;p++){ if(P[p]===0x20||P[p]===0x4C){ const t=P[p+1]+P[p+2]*256;
  if(t>=0xbdf8&&t<=0xbec1) edges.push({op:P[p]===0x20?"JSR":"JMP",ph:p,target:t}); } }
const inFam=edges.filter(e=>e.ph>=FAM_LO&&e.ph<=FAM_HI).map(e=>"ph$"+e.ph.toString(16)+" "+e.op+" cpu$"+e.target.toString(16)).sort();
const outFam=edges.filter(e=>!(e.ph>=FAM_LO&&e.ph<=FAM_HI)).map(e=>"ph$"+e.ph.toString(16)+" "+e.op+" cpu$"+e.target.toString(16)).sort();
const wantIn=["ph$bdf8 JMP cpu$bea8","ph$be03 JSR cpu$be5e","ph$be0f JSR cpu$be5e","ph$bea5 JMP cpu$beb2","ph$bebd JSR cpu$be5e"].sort();
if(JSON.stringify(inFam)!==JSON.stringify(wantIn)) throw new Error("S5 族内自跳集变化:\n"+inFam.join("\n"));
const wantOut=["ph$1bd50 JMP cpu$be12","ph$1be32 JMP cpu$be42","ph$a341 JSR cpu$bdfb","ph$b082 JSR cpu$bdfb"].sort();
if(JSON.stringify(outFam)!==JSON.stringify(wantOut)) throw new Error("S5 族外入边候选集变化:\n"+outFam.join("\n"));
/* ---- S6 地标唯一 ---- */
const landmarks={head:"4c a8 be 85 1b 8a a8 a5",subhead:"85 04 84 05 98 4a a8 b9",sta486y:"99 86 04 99 87 04 a9 09",tailcmp:"a5 04 c9 0a 90 08 a9 01 a4 05"};
const lmCount={};
for(const [k,h] of Object.entries(landmarks)){ const pat=h.split(" ").map(v=>parseInt(v,16));
  let n=0; for(let i=0;i+pat.length<=prgLen;i++){ let ok=true;
    for(let q=0;q<pat.length;q++) if(P[i+q]!==pat[q]){ok=false;break;} if(ok)n++; }
  lmCount[k]=n; if(n!==1) throw new Error("S6 地标 "+k+" 出现 "+n+" 次（期望 1）"); }
/* 写内存指令清单：助记符取 dec 文案的第一个 token（文案的操作数段不可信，见 decoderTextQuirk），
 * 操作数一律自己从字节重建。6502 存储类指令只有 len2=零页 / len3=绝对 两种带操作数的形状，
 * len1 是累加器形（ASL A/INC A…）不写内存 ⇒ 跳过。寻址后缀 ,X/,Y 不在本清单里重建（以 S1 字节钉为准）。 */
const WRITER_MN=new Set(["sta","stx","sty","sax","asl","lsr","rol","ror","dec","inc",
  "slo","sre","rla","rra","dcp","isb","sha","shx","shy","las"]);
const famSta=[...decMap].filter(([a,d])=>{ const mn=(d.text||"").split(" ")[0], len=d.len||1;
  return WRITER_MN.has(mn)&&len>=2; }).map(([a,d])=>{ const len=d.len||1, mn=d.text.split(" ")[0],
  o=len===3?"$"+(((prg[a+2]<<8)|prg[a+1])>>>0).toString(16):"$"+prg[a+1].toString(16);
  return "ph$"+a.toString(16)+" "+mn+" "+o+" len"+len+" post ph$"+(a+len).toString(16); });
const STATIC_OUT={schema:"dd2-family-y-static/v2",famLo:"ph$bdf8",famHi:"ph$bec1",subLo:"ph$be5e",
  yTouch:[...yTouch].map(([a,t])=>"ph$"+a.toString(16)+" "+t),
  mainYderivation:"真图表：98=TYA、a8=TAY。be02 and #$f 只限 A；be03 jsr $be5e 子程内折半 Y；be06..08 txa/tay/iny ⇒ Y=X+1；be0f jsr（Y 被子程改写）；be12..14 txa/lsr/tay ⇒ 站点 be1e/be21/be26 上 Y=X>>1（X＝调用方 X，静态上界 $7f）⇒ $04A5 别名资格（Y=$1f）⇔ 调用方 X∈{$3e,$3f}；入口 $BDFB 的 bdfe=a8=tay 以原始 arg 置 Y（0..$ff，随即被子程头 >>1）；$BE12 直呼路径 be12 起 Y 无写者至站点",
  subYderivation:"子程头 be5e=sta $04/sty $05/tya/lsr a/tay ⇒ Y=Y0>>1（A 为中间量）；尾 beba..bebd=ldy $05/iny/jsr 递归段以 Y0+1 进入 ⇒ 子程对 Y 的变换集 ⊆ 闭包{Y0>>1,Y0,Y0+1}；站点 bea2/beaf 的 $04A5 资格静态可能，由动态 a45/shadow 通道裁决",
  cellDomainMain:["站点 be1e/be21/be26 可达单元＝$0486..$0505（Y≤$7f，X>>1 上界）","$04A5 静态可能（Y=$1f⇔X∈{$3e,$3f}），带内裁决看 a45/shadow 读数"],
  famStaSites:famSta,
  decoderTextQuirk:"paramlife_static.dec 把 abs 模式操作数打成 A（ph$be4e 字节 8d 8c 04 打 sta A、ph$1f0d7 字节 8d a5 04 打 sta A）；famStaSites 一律走字节表＋手工操作数，不用 text；S1/S5/S6 亦只用字节",
  xBoundNote:"be1e/be21/be26 上 Y=X>>1 的 X 上界未在族内取得（X＝调用方寄存器）；本批不主张 X≤$7f，只主张 $04A5 资格⇔X∈{$3e,$3f}（Y=$1f）⇔Y=$1f，动态看 a45/shadow 的 Y 直方",
  entryRoster:"静态 JSR 名册（栈上原值＝JSR 址＋2）＝族外 ph$a341/ph$b082 ＋ 族内 ph$be03/ph$be0f/ph$bebd；J3 用之裁动态返回址",
  edgesInFamily:inFam, edgesOutsideFamily:outFam, landmarks:lmCount};
/* ---- 动态 ---- */
const TAPE=arg("--tape",""), BAND=arg("--band",""), N=parseInt(arg("--frames","0"),10);
const JOUT=arg("--json","");
if(TAPE&&BAND&&N&&JOUT){
  if(!fs.existsSync(path.join(W,TAPE))) throw new Error("tape 不存在 "+TAPE);
  const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
  const tape=tapeDoc.frames;
  const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
  const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
  for(const [f,ws] of pokes) for(const [a] of ws)
    if((a>=0x0486&&a<=0x04a5)||a===0x8000||a===0x8001) throw new Error("带内 pokes 直写观测面（通道口径失效）f"+f+" $"+a.toString(16));
  const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
  const FDFLG=fs.openSync(JOUT,"w"); let WBUF="";
  const out=(l)=>{ WBUF+=JSON.stringify(l)+"\n"; if(WBUF.length>=1048576){fs.writeSync(FDFLG,WBUF);WBUF="";} };
  const mmcReg={n:0,perPh:{},first:[]}; const shadow={n:0,perPh:{},first:[]};
  const tailJump={perPh:{}}; const famEntry={perPh:{}}; const famVis={frames:0,changes:0,windowsSeen:{}};
  const jsrExec={perPh:{}}; const famAdj={match:0,other:{}};
  const famMid={loads:0,unloads:0,mapSigs:{},framesSeen:new Set()}; const famRet={perPh:{}};
  const a45={n:0,perPh:{},first:[]};
  const TJ=new Map([[0x01bd52,"j_be12_from_ph$1bd50"],[0x01be34,"j_be42_from_ph$1be32"],
    [0x00bdf8,"famhead_ph$bdf8"],[0x00bdfb,"famhead_entry_ph$bdfb"],[0x00be5e,"sub_entry_ph$be5e"],
    [0x00a344,"jsr_bdfb_post_ph$a344"] /* P5b156 v2 标签勘正：JSR@$a341 的 post＝$a344，原标签误写 $a341＝JSR 站本身 */,[0x00b085,"jsr_bdfb_post_ph$b085"]]);
  let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0,lastSig=null,prevHas5=false;
  function boot(){
    machine=new Machine(require("./rom_image.js").readRom([]));
    machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
      codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
      ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
      idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
    m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
    const oe=cpu.onEnd; let lastPh=null;
    cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc); const tj=TJ.get(ph);
      const win=(cpu.pc-0x8000)>>13; const sig=machine.mmc3.prg.join(",");
      if(tj){ const bucket=tj.startsWith("j_")?tailJump:famEntry;
        const e=bucket.perPh[tj]=(bucket.perPh[tj]||{n:0,yHist:{},first:[],winHist:{},sigHist:{},prevHist:{}}); e.n++;
        e.yHist[hex2(cpu.y)]=(e.yHist[hex2(cpu.y)]||0)+1;
        e.winHist[win]=(e.winHist[win]||0)+1;
        e.sigHist[sig]=(e.sigHist[sig]||0)+1;
        const pk=lastPh===null?"none":"ph$"+lastPh.toString(16);
        e.prevHist[pk]=(e.prevHist[pk]||0)+1;
        if(e.first.length<8)e.first.push({f:frame,y:hex2(cpu.y),a:hex2(cpu.a),win,pk}); }
      /* P5b156 通道：JSR 站到达（onEnd pc＝JSR 站址 ⇒ JSR 尚未执行）按逻辑窗直方 */
      if(ph===0x00a341||ph===0x00b082){ const k="jsrsite_ph$"+ph.toString(16);
        const e=jsrExec.perPh[k]=(jsrExec.perPh[k]||{n:0,winHist:{},sigHist:{},prevHist:{}}); e.n++;
        e.winHist[win]=(e.winHist[win]||0)+1; e.sigHist[sig]=(e.sigHist[sig]||0)+1;
        const pk=lastPh===null?"none":"ph$"+lastPh.toString(16); e.prevHist[pk]=(e.prevHist[pk]||0)+1; }
      /* 族头相邻判定：本条到达 ph$bdfb 且上一条到达恰＝JSR 站 ph$a341/ph$b082 ⇒ 同一 JSR 的跳落 */
      if(ph===0x00bdfb){ if(lastPh===0x00a341||lastPh===0x00b082) famAdj.match++;
        else { const pk=lastPh===null?"none":"ph$"+lastPh.toString(16);
          famAdj.other[pk]=(famAdj.other[pk]||0)+1; } }
      lastPh=ph;
      if(oe)oe(); };
    const ow=bus.write.bind(bus);
    bus.write=function(addr,value){ const wph=cpu.physOf(cpu.pc);
      if(addr===0x8000||addr===0x8001){ mmcReg.n++;
        if(addr===0x8001){ const has5=machine.mmc3.prg.indexOf(5)>=0;
          if(has5&&!prevHas5){ famMid.loads++; const sig=machine.mmc3.prg.join(",");
            famMid.mapSigs[sig]=(famMid.mapSigs[sig]||0)+1; famMid.framesSeen.add(frame); }
          if(!has5&&prevHas5)famMid.unloads++;
          prevHas5=has5; }
        const k="ph$"+wph.toString(16);
        const e=mmcReg.perPh[k]=(mmcReg.perPh[k]||{n:0,vals:{}}); e.n++;
        e.vals[hex2(value)]=(e.vals[hex2(value)]||0)+1;
        if(mmcReg.first.length<8) mmcReg.first.push({f:frame,wph:k,addr:hex4(addr),v:hex2(value)}); }
      if(addr>=0x0486&&addr<=0x04a5){ shadow.n++; const k="ph$"+wph.toString(16);
        const e=shadow.perPh[k]=(shadow.perPh[k]||{n:0,yHist:{},cells:{}}); e.n++;
        e.yHist[hex2(cpu.y)]=(e.yHist[hex2(cpu.y)]||0)+1;
        const c="$"+addr.toString(16).padStart(4,"0"); e.cells[c]=(e.cells[c]||0)+1;
        if(shadow.first.length<8) shadow.first.push({f:frame,wph:k,addr:c,y:hex2(cpu.y),v:hex2(value)});
        if(wph>=FAM_LO&&wph<=FAM_HI+3){ const fe=famRet.perPh[k]=(famRet.perPh[k]||{n:0,yHist:{},cells:{},retHist:{},first:[]});
          fe.n++; fe.yHist[hex2(cpu.y)]=(fe.yHist[hex2(cpu.y)]||0)+1; fe.cells[c]=(fe.cells[c]||0)+1;
          const lo=m[0x100|((cpu.sp+1)&0xff)], hi=m[0x100|((cpu.sp+2)&0xff)];
          const raw=(lo|hi<<8)>>>0; const rk="$"+raw.toString(16).padStart(4,"0");
          const jk="$"+((raw-2)>>>0).toString(16).padStart(4,"0");
          fe.retHist[rk]=(fe.retHist[rk]||0)+1; fe.jsrHist=fe.jsrHist||{};
          fe.jsrHist[jk]=(fe.jsrHist[jk]||0)+1;
          if(fe.first.length<8) fe.first.push({f:frame,a:hex2(cpu.a),x:hex2(cpu.x),y:hex2(cpu.y),sp:hex2(cpu.sp),ret:rk,prg:machine.mmc3.prg.join(",")}); } }
      if(addr===0x04a5){ a45.n++; const k="ph$"+wph.toString(16);
        const e=a45.perPh[k]=(a45.perPh[k]||{n:0,yHist:{}}); e.n++;
        e.yHist[hex2(cpu.y)]=(e.yHist[hex2(cpu.y)]||0)+1;
        if(a45.first.length<8) a45.first.push({f:frame,wph:k,y:hex2(cpu.y),v:hex2(value)}); }
      return ow(addr,value); };
    prevHas5=machine.mmc3.prg.indexOf(5)>=0; lastSig=machine.mmc3.prg.join(",");
  }
  boot();
  for(let f=0;f<N;f++){ frame=f;
    if(RESETS.includes(f)){ out({t:"boot",f,b:boots+1}); boot(); }
    if(f<tape.length) bus.setButtons(1,tape[f]|0);
    const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
    machine.frame();
    { const prgNow=machine.mmc3.prg; const vis=prgNow.map((b,i)=>b===5?i:-1).filter(i=>i>=0);
      if(vis.length) famVis.frames++;
      const sig=prgNow.join(",");
      if(sig!==lastSig){ famVis.changes++; lastSig=sig; }
      for(const w of vis){ const k="$"+(0x8000+0x2000*w).toString(16);
        famVis.windowsSeen[k]=(famVis.windowsSeen[k]||0)+1; } }
  }
  const FAM_POST=["ph$be21","ph$be24","ph$be29","ph$bea5","ph$beb2"];
  const famA45=Object.keys(a45.perPh).filter(k=>FAM_POST.includes(k)||/^ph\$0?b[a-e]/.test(k));
  if(famA45.length) throw new Error("J1 族站写 $04A5 "+BAND+" "+famA45.join(","));
  const famWriteN=Object.values(famRet.perPh).reduce((s,e)=>s+e.n,0);
  const jsrRoster=new Set(); for(const line of wantOut.concat(inFam)){ const mm=/^ph\$([0-9a-f]+) JSR/.exec(line);
    if(mm){ const low=parseInt(mm[1],16)&0x1fff; jsrRoster.add("$"+(0xa000+low+2).toString(16).padStart(4,"0"));
      jsrRoster.add("$"+(0x8000+low+2).toString(16).padStart(4,"0")); } }
  const strays=[]; for(const [k,e] of Object.entries(famRet.perPh)) for(const rk of Object.keys(e.retHist))
    if(!jsrRoster.has(rk)) strays.push(k+"→"+rk+"×"+e.retHist[rk]);
  if(strays.length) throw new Error("J3 动态返回址不在静态 JSR 名册（栈上原值＝JSR 址＋2）band="+BAND+" "+strays.join(" "));
  if(famWriteN>0&&famMid.framesSeen.size===0)
    throw new Error("J2 通道失效：族体写入 "+famWriteN+" 笔而帧内映射通道装载次数="+famMid.loads
      +"（physOf＝prg[slot]*0x2000+low13 决定写手 ph，族体写非零在算术上要求 8K#5 曾被映射）band="+BAND);
  /* K1 自洽：famhead 到达数＝相邻(match)＋非相邻(other) 之和 */
  { const fn=famEntry.perPh["famhead_entry_ph$bdfb"]?famEntry.perPh["famhead_entry_ph$bdfb"].n:0;
    const on=Object.values(famAdj.other).reduce((a,b)=>a+b,0);
    if(fn!==famAdj.match+on) throw new Error("K1 famhead≠match+other band="+BAND+" "+fn+" vs "+famAdj.match+"+"+on); }
  /* K2 逻辑窗自洽：每个 TJ 桶 ΣwinHist＝n（防 winHist 漏记）*/
  for(const [k,e] of Object.entries(famEntry.perPh)){ const ws=Object.values(e.winHist).reduce((a,b)=>a+b,0);
    if(ws!==e.n) throw new Error("K2 winHist≠n band="+BAND+" "+k); }
  const tail={t:"tail",band:BAND,frames:N,boots,static:STATIC_OUT,
    mmcReg,shadow,tailJump,famEntry:{perPh:famEntry.perPh},a45,jsrExec,famAdj,
    famVis:{frames:famVis.frames,changes:famVis.changes,windowsSeen:famVis.windowsSeen},
    famMid:{loads:famMid.loads,unloads:famMid.unloads,framesWith:famMid.framesSeen.size,mapSigs:famMid.mapSigs},
    famRet,famSitePostKeys:FAM_POST,famWriteN,jsrRosterLog:[...jsrRoster].filter(k=>parseInt(k.slice(1),16)>=0xa000).sort()};
  out(tail); if(WBUF)fs.writeSync(FDFLG,WBUF); fs.closeSync(FDFLG);
  console.log("PASS static S1-S6; band="+BAND+" mmcReg笔数="+mmcReg.n+" shadow笔数="+shadow.n
    +" 尾跳到站="+Object.values(tailJump.perPh).reduce((s,e)=>s+e.n,0)+" 入边到达="+Object.values(famEntry.perPh).reduce((s,e)=>s+e.n,0)
    +" 族槽#5帧末可见帧="+famVis.frames+"/"+N+" 帧内装载#5="+famMid.loads+"(涉及帧"+famMid.framesSeen.size+") 族体写="+famWriteN+" $04A5写="+a45.n
    +" 族站post写手="+JSON.stringify(FAM_POST.filter(k=>shadow.perPh[k]).map(k=>k+"n"+shadow.perPh[k].n))
    +" JSR站到达="+Object.values(jsrExec.perPh).reduce((s,e)=>s+e.n,0)+" 相邻跳落="+famAdj.match+" 非相邻族头="+JSON.stringify(famAdj.other));
}else{
  console.log("STATIC ONLY PASS");
  console.log(JSON.stringify(STATIC_OUT,null,1));
}
