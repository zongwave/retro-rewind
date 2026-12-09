"use strict";
/* P5b11 tick 调度定点干预（因果层第三格；只定机制，不进 golden）。
 * 观测通道同 motion_tick.js：**必须用 cpu.onEnd**，不能用 cpu.compiled[ph]——主循环被编译成一整个
 * JS 块，块内指令不回 step()，compiled 钩在 $ED88/$EDD9/$EBF7 这些站内一次都不触发。
 * 干预沿 P5b10 规范：一进程一 Machine ＋ dump/compare 两步；干预写在**决策时刻**（该分支/该加载
 * 尚未执行时）；还原点放在**被干预决策点之后、下游自更新之前**；clobber 与「干预写入的 post」比
 * 而非 pre；同配置跑两次做可复现性自证。
 * 四个单变量实验（每次只改一个字节的一位/一次，只作用一圈）：
 *   F2  目标圈进等待环($EDD9 LDA $F1 之前)把 $F1 置 2  ⇒ 预测：本圈立刻出环(自旋→0)、
 *       下一圈提前约 1 个视频帧开始，tick 序列本身不乱(每圈仍 $04A5+1)
 *   FM  目标圈的 NMI 在 **$EBF7 INC $F1 之前**减 1（挂点语义=「即将执行 INC」⇒ 净效果是这次 NMI 不记账）
 *       ⇒ 预测：本圈要多等一次 NMI ⇒ 圈跨度 2→3 帧、总圈数 −1
 *   SP  目标慢道圈在 $ED92(LDA $35 之前)把 $35 置 $80 ⇒ 预测：本圈走快道、本圈**没有** jsr_fc43；
 *       下一圈 $ED92 处还原 ⇒ 快/慢只影响这一圈
 *   SM  目标快道圈在 $ED92 清 $35 bit7 ⇒ 预测：本圈出现一次快道块内从未观测过的 jsr_fc43
 * 用法: node tools/motion_tick_iv.js --run baseline|F2|FM|SP|SM --frames 6000 --win 3227-6000 --json /tmp/tiv_base.json
 *       node tools/motion_tick_iv.js --compare /tmp/tiv_base.json /tmp/tiv_F2.json */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
if(arg("--compare","")!==""){ compare(arg("--compare"),argv[argv.indexOf("--compare")+2]); process.exit(0); }
const RUN=arg("--run",null); if(!RUN) throw new Error("需要 --run baseline|F2|FM|SP|SM 或 --compare a.json b.json");
/* 目标圈取自 P5b11 全带每圈表的实际读数（不凭空挑帧）：慢道段 f3227..3999、快道段 f4001..4399 */
const SPEC={
  F2:{f:3300,note:"目标圈等待环入口 $F1←2（模拟「已见过两次 NMI」）"},
  FM:{f:3300,note:"目标圈的 NMI 在 INC $F1 之前把它减 1（净效果=本次 NMI 不记账）"},
  SP:{f:3299,note:"慢道圈 $35←$80 ⇒ 该圈走快道"},
  SM:{f:4099,note:"快道圈 $35←$00 ⇒ 该圈走慢道(本带快道段内从未观测过链入口)"},
  /* E4/E5：P5b11 只证到「5 次翻转全在 STA $35@$EEF8，且判定输入=$E0 bit4 AND $063F bit7，
     与 tape 的 Start 键重合」——那是**高相关**。E4 在判定读取时刻清掉 bit4（必要条件检验），
     E5 在同一时刻、同一长度清掉另一个位 bit5（写入动作本身的对照）。*/
  E4:{f:3999,until:4009,mask:0x10,note:"f3999..4009 每次 $EEE7 读 $E0 之前清 bit4 ⇒ 预测该窗内 $35 不翻转"},
  /* E5 首版写的是「清 bit5」，实测 $E0 在窗口内只有 bit4 一个置位（pre=$10），清 bit5 是空写
     ⇒ 那版退化成第二个 baseline，什么都没对照。改成**置**一个判定不看好的位（bit5），
     才真正对照「在判定时刻写 $E0」这个动作本身。*/
  E5:{f:4001,until:4001,mask:0x20,set:true,note:"对照：同一判定时刻把 bit5 置 1（判定只看 bit4 与 $063F bit7）⇒ 预测翻转照常"},
  /* E6 正向：基线里 $063F=$80 在整个慢道段恒成立（带内取值只有 0/$80），差异全在 $E0 bit4，
     所以单给一个非翻转圈的 $E0 置 bit4 就应当立刻翻转 ⇒ 「bit4 是充分条件」的正向检验。
     窗口只开一帧：多圈连续置位会让 $35 每圈翻转一次（EOR #$80），那是另一个实验。*/
  E6:{f:3299,until:3299,mask:0x10,set:true,note:"正向：f3299 这一圈判定时刻把 $E0 bit4 置 1（基线该圈 e0=$00）⇒ 预测立刻翻转，慢道段提前结束"}};
const spec=RUN==="baseline"?null:SPEC[RUN]; if(!spec&&!RUN.startsWith("baseline")) throw new Error("未知 run "+RUN);
const N=parseInt(arg("--frames","6000"),10);
const [W0,W1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=(f)=>f>=W0&&f<W1;
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/tape_play1.json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(W,"..","idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const prg=require("./rom_image.js").readRom([]).subarray(16);
const TAKEN={bmi:(c)=>c.n===1,bcc:(c)=>c.c===0,beq:(c)=>c.z===1};
/* 挂点表（log 址；phys=0x1E000+(log-$E000)，带内 $C000 窗固定在 8k bank14/15，见证据文档口径节）*/
const T=[[0xed88,0xa9,"head"],[0xed92,0xa5,"lda35"],[0xed94,0x30,"br_fast","bmi"],
  [0xedc0,0x20,"jsr_fc43"],[0xedd9,0xa5,"wait0"],[0xeddd,0x90,"br_spin","bcc"],
  [0xeddf,0xf0,"br_eq2","beq"],[0xede9,0xad,"tickinc"],[0xebf7,0xe6,"nmi_inc"],
  /* E4/E5 用：翻转判定的读取时刻与写入时刻（$EEE4 圈头服务，见证据文档反汇编）
   *   $EEE7 LDA $E0 / $EEE9 AND #$10 / $EEEB BEQ 出口 / $EEED LDA $063F / $EEF0 BPL 出口
   *   $EEF4 LDA $35 / $EEF6 EOR #$80 / $EEF8 STA $35   ⇒ $EEF8 = 翻转真的发生了 */
  [0xeee7,0xa5,"lda_e0"],[0xeef8,0x85,"flip35"]];
for(const e of T){ const ph=0x10000+e[0];
  if(prg[ph]!==e[1]) throw new Error("挂点 opcode 自检失败 log$"+e[0].toString(16)+" 期望 "+e[1].toString(16)
    +" 实为 "+prg[ph].toString(16)); }
const TAG=new Map(T.map(e=>[e[0],e]));
let frame=0, lap=-1, spins=0, epOpen=false;
/* 干预可见性声明：E4/E5 写的是 RAM $E0 本身，同圈内其它读 $E0 的服务看到的也是改后的值；
   这不破坏单变量性（对照 E5 同样写 $E0），但结论的作用域要写成「该判定输入」而非「只有该读者」。*/
const selfWriteNote="（写入对象=RAM $E0，同圈其它读者同样可见）";
const out={run:RUN,frames:N,win:arg("--win"),poke:null,laps:[],snap:[],f1w:[]};
/* 干预窗记账：n=窗内命中判定挂点的次数，writes=其中真的改了 $E0 的次数
 * （两者可以不等——E5 首版清 bit5 时 $E0 只有 bit4 置位，清它属于空写，n>writes=0 就说明
 *   那一版什么都没干预，退化成第二个 baseline；对照必须让 writes>0）*/
const ivStat={n:0,writes:0,last:null};
let cur=null;
const endLap=()=>{ if(cur){ out.laps.push(cur); cur=null; } };
/* 干预与还原（都挂在决策时刻）*/
const pokeLog=(x)=>{ out.poke=Object.assign(out.poke||{run:RUN,case:RUN,note:spec&&spec.note},x); };
const doPoke=(name)=>{
  if(!spec||out.poke&&out.poke.done) return;
  if(spec.f!==frame) return;
  if(name==="wait0"&&RUN==="F2"){ const pre=m[0xf1]; m[0xf1]=2;
    pokeLog({where:"$EDD9 等待环入口",f:frame,lap,addr:"$F1",pre,post:2,done:true}); }
  else if(name==="nmi_inc"&&RUN==="FM"){ const pre=m[0xf1]; m[0xf1]=(pre-1)&0xFF;
    /* 挂点语义=「即将执行 INC $F1」，所以这里减 1 的净效果是**这一次 NMI 不记账**
     * （pre 是 INC 之前的值，post 是 INC 之前被我们改成的值；INC 随后把它加回来）。*/
    pokeLog({where:"$EBF7 INC $F1 之前(净效果=本次 NMI 不记账)",f:frame,lap,addr:"$F1",pre,post:(pre-1)&0xFF,
      selfWritePc:"ph$1ebf9",done:true}); }
  else if(name==="lda35"&&(RUN==="SP"||RUN==="SM")){ const pre=m[0x35],
      post=RUN==="SP"?(pre|0x80)&0xFF:pre&0x7f; m[0x35]=post;
    pokeLog({where:"$ED92 LDA $35 之前",f:frame,lap,addr:"$35",pre,post,done:true,restored:false}); }
};
const oe=cpu.onEnd;
cpu.onEnd=()=>{
  const e=TAG.get(cpu.pc);
  if(e){ const name=e[2];
    if(name==="head"){ endLap(); lap++; cur={f0:frame,lap,a4:m[0x4a5],fast:null,chain:0,spins:0,
        f1wait:null,eq2:null,tick:null,span:0,e0:null,f63f:null,flip:0,s35:null}; spins=0; epOpen=false; }
    else if(name==="lda35"){ doPoke("lda35");
      if(spec&&(RUN==="SP"||RUN==="SM")&&out.poke&&out.poke.done&&!out.poke.restored&&lap>out.poke.lap){
        const cur35=m[0x35]&0xFF;
        out.poke.atRestore={where:"下一圈 $ED92 之前",cur:cur35,
          clobber:(cur35!==out.poke.post)?1:0};   // 与**干预写入的 post** 比，不与 pre 比
        m[0x35]=out.poke.pre; out.poke.restored=true; } }
    else if(name==="nmi_inc") doPoke("nmi_inc");
    else if(name==="wait0"){ doPoke("wait0"); if(cur&&!epOpen){ epOpen=true; cur.f1wait=m[0xf1]; } }
    else if(name==="br_spin"&&cur){ if(TAKEN.bcc(cpu)) cur.spins++; }
    else if(name==="br_fast"&&cur) cur.fast=TAKEN.bmi(cpu)?1:0;
    else if(name==="jsr_fc43"&&cur) cur.chain=1;
    else if(name==="br_eq2"&&cur) cur.eq2=TAKEN.beq(cpu)?1:0;
    else if(name==="tickinc"&&cur) cur.tick=m[0x4a5];
    else if(name==="lda_e0"){
      if(cur){ cur.e0=m[0xe0]; cur.f63f=m[0x063f]; }
      if(spec&&spec.mask&&frame>=spec.f&&frame<=spec.until){
        ivStat.n++;
        const pre=m[0xe0], post=spec.set?(pre|spec.mask)&0xFF:(pre&(~spec.mask))&0xFF;
        if(pre!==post){ m[0xe0]=post; ivStat.writes++; ivStat.last={f:frame,lap,pre,post};
          if(!out.poke) pokeLog({where:"$EEE7 LDA $E0 之前（窗口 "+spec.f+".."+spec.until+"，逐次"
            +(spec.set?"置 ":"清 ")+(spec.mask===0x10?"bit4":"bit5")+"）",f:frame,until:spec.until,lap,addr:"$E0",pre,post,
            note:spec.note+selfWriteNote}); } } }
    else if(name==="flip35"&&cur){ cur.flip=1; cur.s35=m[0x35]; }
  }
  if(oe) oe();
};
const ow=bus.write.bind(bus);
bus.write=function(a,v){   // $F1 被机器自己改写的那一刻：记 pre（用于「干预是否被吸收」检查）
  if(a===0x00f1&&inWin(frame)&&out.poke&&out.poke.done&&out.poke.addr==="$F1"&&!out.poke.absorbed
     &&!("selfWritePc"in out.poke&&"ph$"+cpu.physOf(cpu.pc).toString(16)===out.poke.selfWritePc))
    pokeLog({absorbed:{f:frame,pre:m[0xf1],written:v,pc:"ph$"+cpu.physOf(cpu.pc).toString(16)}});
  return ow(a,v); };
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  if(cur) cur.span=f-cur.f0+1;
  if(inWin(f)){ const row=[]; for(let s=0;s<7;s++) row.push(m[0x77+s]|(m[0x80+s]<<8), m[0x89+s]|(m[0x92+s]<<8));
    out.snap.push([f,row]); } }
endLap();
if(out.poke) Object.assign(out.poke,{n:ivStat.n,writes:ivStat.writes,last:ivStat.last});
const jOut=arg("--json",null); if(jOut) fs.writeFileSync(jOut,JSON.stringify(out));
console.log(RUN+": 圈="+out.laps.length+" 链入口="+out.laps.filter(l=>l.chain).length
  +" 跨度分布="+JSON.stringify(out.laps.reduce((o,l)=>((o[l.span]=(o[l.span]||0)+1),o),{}))
  +(out.poke?"  干预="+JSON.stringify(out.poke):"")+"  -> "+(jOut||"(未存)"));

function compare(pa,pb){
  const A=JSON.parse(fs.readFileSync(pa,"utf8")), B=JSON.parse(fs.readFileSync(pb,"utf8"));
  const base=A.poke?B:A, iv=A.poke?A:B;
  const cnt=(a,k)=>a.reduce((o,l)=>((o[l[k]]=(o[l[k]]||0)+1),o),{});
  console.log("基线 "+base.run+" 圈="+base.laps.length+" 链入口="+base.laps.filter(l=>l.chain).length
    +" 跨度="+JSON.stringify(cnt(base.laps,"span")));
  console.log("对照 "+iv.run+(iv.poke&&iv.poke.note?"("+iv.poke.note+")":"")
    +" 圈="+iv.laps.length+" 链入口="+iv.laps.filter(l=>l.chain).length+" 跨度="+JSON.stringify(cnt(iv.laps,"span")));
  if(!iv.poke){ const same=JSON.stringify(base.laps)===JSON.stringify(iv.laps)
      &&JSON.stringify(base.snap)===JSON.stringify(iv.snap);
    console.log("  同配置可复现性自证：每圈表+7 槽 x16/y16 逐字节相等 = "+same); return; }
  console.log("  干预点 "+JSON.stringify(iv.poke));
  const L0=iv.poke.lap;
  const row=(a,i)=>a.laps.find(l=>l.lap===i);
  console.log("  目标圈(lap="+L0+")  基线 f"+(row(base,L0)||{}).f0+"→对照 f"+(row(iv,L0)||{}).f0
    +"   fast "+(row(base,L0)||{}).fast+"→"+(row(iv,L0)||{}).fast
    +"   chain "+(row(base,L0)||{}).chain+"→"+(row(iv,L0)||{}).chain
    +"   自旋 "+(row(base,L0)||{}).spins+"→"+(row(iv,L0)||{}).spins
    +"   $F1@wait "+(row(base,L0)||{}).f1wait+"→"+(row(iv,L0)||{}).f1wait
    +"   跨度 "+(row(base,L0)||{}).span+"→"+(row(iv,L0)||{}).span);
  /* 干预圈之前必须完全一致（BEFORE 类反例 = 单变量性不成立）*/
  let before=0; for(const l of iv.laps){ if(l.lap>=L0) break;
    const b=row(base,l.lap); if(!b||b.f0!==l.f0||b.chain!==l.chain||b.fast!==l.fast||b.tick!==l.tick){ before++;
      if(before<=3) console.log("    warn BEFORE 差异 lap="+l.lap+" 基线 "+JSON.stringify(b)+" 对照 "+JSON.stringify(l)); } }
  console.log("  干预圈之前的圈有 "+before+" 处差异 ⇒ "+(before?"单变量性被破坏，不可归因":"单变量性成立"));
  /* 之后：逐圈对齐比较（tick 序为轴，不是帧）*/
  let shifted=0, chainDiff=0, tickBad=0, spanDiff=0, firstShift=null;
  for(const l of iv.laps){ if(l.lap<=L0) continue; const b=row(base,l.lap); if(!b) continue;
    const d=l.f0-b.f0; if(d!==0){ shifted++; if(firstShift===null) firstShift=[l.lap,b.f0,l.f0]; }
    if(l.chain!==b.chain) chainDiff++;
    if(l.span!==b.span) spanDiff++;
    if((l.tick-b.tick+256)%256!==1) tickBad++; }
  console.log("  干预圈之后：与基线起始帧不同的圈="+shifted+"（首次差异 lap="
    +(firstShift?("f"+firstShift[1]+"→f"+firstShift[2]):"-")+"）  chain 不同的圈="+chainDiff
    +"  跨度不同的圈="+spanDiff);
  console.log("  $04A5 每圈 +1 违例数（两侧都算，含回绕）：基线="
    +base.laps.slice(1).filter((l,i)=>(l.tick-base.laps[i].tick+256)%256!==1).length
    +"  对照="+iv.laps.slice(1).filter((l,i)=>(l.tick-iv.laps[i].tick+256)%256!==1).length);
  /* 翻转($EEF8 STA $35)发生圈对比：E4/E5 的因果读数就在这里 */
  if(iv.laps.some(l=>l.flip)||base.laps.some(l=>l.flip)){
    const fl=(arr)=>arr.filter(l=>l.flip).map(l=>"lap"+l.lap+"/f"+l.f0+"($35←"+((l.s35^0x80)&0xff).toString(16)+")");
    console.log("  基线翻转圈 = "+(fl(base.laps).join(" ")||"-"));
    console.log("  对照翻转圈 = "+(fl(iv.laps).join(" ")||"-"));
    const w=iv.poke; const inWin=(l)=>l.flip&&l.f0>=w.f&&l.f0<=w.until;
    console.log("  干预窗 f"+w.f+".."+w.until+" 内对照翻转次数="+iv.laps.filter(inWin).length
      +"，基线同窗翻转次数="+base.laps.filter(inWin).length
      +"；对照窗内每圈读数 e0="+iv.laps.filter(l=>l.f0>=w.f&&l.f0<=w.until).map(l=>l.e0===null?"-":l.e0.toString(16)).join(" ")
        +" f63f="+iv.laps.filter(l=>l.f0>=w.f&&l.f0<=w.until).map(l=>l.f63f===null?"-":l.f63f.toString(16)).join(" "));
  }
  let div=-1;
  outer: for(let i=0;i<Math.min(base.snap.length,iv.snap.length);i++)
    for(let c=0;c<14;c++) if(base.snap[i][1][c]!==iv.snap[i][1][c]){ div=base.snap[i][0]; break outer; }
  console.log(div>=0?"  首个 7 槽 x16/y16 帧末读数分叉帧="+div+"（干预后状态分叉是必然；因果判据看上面的每圈即时读数）"
    :"  全程 7 槽 x16/y16 帧末读数无差异");
}
