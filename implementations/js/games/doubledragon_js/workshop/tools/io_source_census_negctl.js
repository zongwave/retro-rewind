"use strict";
/* P5c15 add20 反向验证件（io_source_census_negctl；通道一字未动）
 * ────────────────────────────────────────────────────────────────────────────────
 * 主件 io_source_census.js 印的是"拿读前现场独立复算 io 读回值，两盘全部 100% 命中"。
 * 这种全中有两种可能：模型真对上了机器状态；或者模型恒真，没在看任何东西。
 * 本件在子进程里用 Module._load 钩子把参照实现改坏，逼主件表态。五个模式分开跑：
 *   〔base〕什么都不改：先量同一带长下主件本来是什么颜色、两盘差异本来有多大。
 *           所有"多红了几条"都拿它作参照——不参照就会把带长变短带来的正常红算成破坏引起的红。
 *   〔st〕  只破坏映射①：Ppu.readStatus 返回值抹掉 overflow 位（bit5）。
 *   〔pad〕 只破坏映射②：Bus._joyRead 不看状态，退化成常数 $12。
 *   〔map〕 两条映射一起破坏（＝st＋pad）。
 *   〔traj〕只破坏状态演化：_joyRead 的移位计数每读一次走两格（映射一字未改）。
 * 期望（nt＝盘数，pairs＝nt−1）：base/traj 红 0 条、退出码 0；st 红 nt 条（状态口复算）；
 *   pad 红 nt＋pairs 条；map 红 2nt＋pairs 条；除这些类别外任何模式都不许多红，
 *   十四条源码结构守卫五个模式一律全绿（守卫只读文本，行为被换掉它不会响）。
 * ★为什么映射类破坏会连"两盘 io 事件流必须不同"一起红（第一版把这条当成缺陷形状）：
 *   主件那条断言的帧签名把"读回的字节"编进了哈希。把手柄读退化成常数，两盘读回的字节就逐笔
 *   相同 ⇒ 差异被抹平是破坏的机械后果，不是那张表定位不了。本件不靠说辞放过它，而是用
 *   st（不抹平）／pad（抹平）两个单破坏模式当场把机理量出来写进读数。
 *   ⇒ 顺带一条新事实：本带两盘的 io 可观测差异，全部经过手柄读回值。
 * 边界：改坏的是参照实现 boards/dd2 的类，不是主件；钩子只活在子进程；不写盘、不碰通道、不命名 R-*。
 * 用法：node tools/io_source_census_negctl.js [--frames 3000] */
const cp=require("child_process"),path=require("path");
const SELF=path.resolve(process.argv[1]);
const TOOL=path.join(__dirname,"io_source_census.js");
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const FRAMES=arg("--frames","3000");
const MODE=process.env.A20_NEGCTL||"";
const BREAKS={base:{st:false,pad:false,traj:false},
              st:{st:true,pad:false,traj:false},
              pad:{st:false,pad:true,traj:false},
              map:{st:true,pad:true,traj:false},
              traj:{st:false,pad:false,traj:true}};
const BR=BREAKS[MODE];

if(BR){
  /* 子进程分支：只装钩子，装完交回给 node 去跑命令行里的主件 */
  const Module=require("module");
  const origLoad=Module._load;
  Module._load=function(request){
    const m=origLoad.apply(this,arguments);
    if(typeof request!=="string") return m;
    if(BR.st&&/video\.js$/.test(request)&&m&&m.Ppu&&!m.Ppu.__a20st){
      const P=m.Ppu; P.__a20st=true;
      const oRS=P.prototype.readStatus;
      P.prototype.readStatus=function(){ const v=oRS.call(this); return v&~0x20; };
    }
    if((BR.pad||BR.traj)&&/memory\.js$/.test(request)&&m&&m.Bus&&m.IRQ_SOURCE_MAPPER!==undefined
       &&!m.Bus.__a20pad&&!m.Bus.__a20traj){
      const B=m.Bus;
      if(BR.pad){ B.__a20pad=true; B.prototype._joyRead=function(){ return 0x12; }; }
      if(BR.traj){ B.__a20traj=true;
        /* 只改状态演化：移位计数每读一次走两格。给定同一个 strobe 值返回哪一位，那条映射一字未改。*/
        B.prototype._joyRead=function(who){
          this._syncJoypadOutput();
          const c=this.controllers[who], is1=(who===1);
          if(this.joypadOutputBit0) return c.state[0];
          const strobe=is1?this.joy1StrobeState:this.joy2StrobeState;
          const ret=strobe<8?c.state[strobe]:1;
          if(strobe<8){ if(is1) this.joy1StrobeState+=2; else this.joy2StrobeState+=2; }
          return ret;};
      }
    }
    return m;};
}else{
  const MODES=["base","st","pad","map","traj"];
  const run=(mode)=>new Promise((done)=>{
    cp.execFile(process.execPath,["-r",SELF,TOOL,"--frames",FRAMES],
      {encoding:"utf8",maxBuffer:1<<28,cwd:path.join(__dirname,".."),
       env:Object.assign({},process.env,{A20_NEGCTL:mode})},
      (err,stdout,stderr)=>done({status:err?(typeof err.code==="number"?err.code:1):0,
                                 stdout:stdout||"",stderr:stderr||""}));});
  Promise.all(MODES.map(run)).then((rs)=>{
    const R={}; MODES.forEach((m,i)=>{R[m]=rs[i];});
    const linesOf=(r)=>r.stdout.split("\n");
    const redOf=(r)=>linesOf(r).filter((l)=>l.indexOf("  FAIL  ")===0);
    const guardOf=(r)=>linesOf(r).filter((l)=>/^  (OK|×××)  /.test(l));
    const nTape=(r)=>(r.stdout.match(/════ 带 /g)||[]).length;
    const passLines=(r)=>linesOf(r).filter((l)=>l.indexOf("本件 PASS")>=0).length;
    const isStatus=(l)=>l.indexOf("PPUSTATUS 组：用答案算出前的机器状态复算")>=0;
    const isPad=(l)=>l.indexOf("PAD 组：用答案算出前的机器状态复算")>=0;
    const isIndep=(l)=>l.indexOf("两盘 io 事件流在带内必须真的不同")>=0;
    const prof=(r)=>{const red=redOf(r); let status=0,pad=0,indep=0,other=0; const otherLines=[];
      for(const l of red){ if(isStatus(l))status++; else if(isPad(l))pad++; else if(isIndep(l))indep++;
        else{other++;otherLines.push(l);} }
      return {red:red,status:status,pad:pad,indep:indep,other:other,otherLines:otherLines};};
    const sigOf=(r)=>{const s=r.stdout.match(/io 事件流不同帧数 ([^\n]*)/); if(!s) return null;
      const c=s[1].match(/共 (\d+) 帧/), f=s[1].match(/首帧 (\d+)/);
      return {cnt:c?+c[1]:null,first:f?+f[1]:null,none:s[1].indexOf("带内无")>=0,
              txt:s[1].replace(/（分母.*/,"").trim()};};
    const xorBits=(r)=>linesOf(r).filter((l)=>l.indexOf("★复算不中")>=0).map((l)=>{
      const m=l.match(/bit0\.\.bit7 ＝ ([0-9 ]+)/); const bits=m?m[1].trim().split(/\s+/).map(Number):null;
      return {line:l.trim(),bits:bits};});
    const onlyBit=(x,b)=>!!x.bits&&x.bits[b]>0&&x.bits.every((v,i)=>i===b?v>0:v===0);
    const guardBad=(r)=>guardOf(r).filter((l)=>l.indexOf("×××")>=0).length;
    const NT=nTape(R.base), PAIRS=NT-1;
    const EXP={base:{status:0,pad:0,indep:0,code:0},
               st:{status:NT,pad:0,indep:0,code:1},
               pad:{status:0,pad:NT,indep:PAIRS,code:1},
               map:{status:NT,pad:NT,indep:PAIRS,code:1},
               traj:{status:0,pad:0,indep:0,code:0}};
    const P={}; MODES.forEach((m)=>{P[m]=prof(R[m]);});
    const sb=sigOf(R.base), ss=sigOf(R.st), sp=sigOf(R.pad), sm=sigOf(R.map), str=sigOf(R.traj);
    const strobe=linesOf(R.traj).filter((l)=>l.indexOf("手柄移位计数>=8")>=0);
    const strobeNonZero=strobe.filter((l)=>!/ 0\//.test(l));
    const res=[]; const ck=(ok,msg)=>res.push({ok:!!ok,msg:msg});
    const fmt=(m)=>P[m].status+"/"+P[m].pad+"/"+P[m].indep+"/"+P[m].other;
    const EXPF=(m)=>EXP[m].status+"/"+EXP[m].pad+"/"+EXP[m].indep+"/0";
    /* ── 总闸：五个模式都真跑起来了 ─────────────────────────────────── */
    ck(NT>=2,"五个模式必须都跑到 "+NT+" 盘（实测 base "+NT+" 段带标题；st "+nTape(R.st)
      +"、pad "+nTape(R.pad)+"、map "+nTape(R.map)+"、traj "+nTape(R.traj)
      +"）＝有的盘没跑，下面的红条数没有意义");
    for(const m of MODES) ck(R[m].stdout.length>4000,"〔"+m+"〕子进程必须有实质输出（实测 "
      +R[m].stdout.length+" 字符）＝主件压根没跑起来，这个模式的裁决是空的");
    /* ── 基线：不带破坏时主件本来就该全绿，且两盘本来确实不同 ─────────── */
    ck(R.base.status===0&&P.base.red.length===0,"〔base〕不带任何破坏时主件必须全绿（实测退出码 "
      +R.base.status+"、红 "+P.base.red.length+" 条）＝基线本身是红的，"
      +"\"破坏多红了几条\"就没有参照，得先把带长或通道修回绿");
    ck(passLines(R.base)>=1,"〔base〕主件基线必须写「本件 PASS」（实测 "+passLines(R.base)+" 行）");
    ck(!!sb&&sb.cnt>0,"〔base〕同一带长下两盘 io 事件流本来就必须有差异（实测 "
      +(sb?sb.txt:"读不到那行")+"）＝基线本来就没差异，映射类破坏\"抹平差异\"这条机理无法判");
    /* ── 每个模式：红条必须恰好落在期望类别里、守卫全绿、退出码符合 ───── */
    for(const m of MODES){
      ck(P[m].status===EXP[m].status&&P[m].pad===EXP[m].pad&&P[m].indep===EXP[m].indep,
        "〔"+m+"〕红条按类别必须＝"+EXPF(m)+"（状态口复算/手柄复算/两盘独立性/其它，实测 "+fmt(m)
        +"，期望 "+EXPF(m)+"）＝类别不对说明破坏没打在我声称的那条回路上");
      ck(P[m].other===0,"〔"+m+"〕除上述类别外不许有别的红（实测其它红 "+P[m].other
        +" 条）＝多红说明一处破坏被扩散成到处报警，那张表没法定位");
      ck(R[m].status===EXP[m].code,"〔"+m+"〕主件退出码必须＝"+EXP[m].code+"（实测 "+R[m].status
        +"）＝期望 0 的模式若红，说明主件把机器的毛病算成模型的错；期望 1 的模式若绿，说明那条复算恒真");
      const gb=guardBad(R[m]);
      ck(guardOf(R[m]).length>=14&&gb===0,"〔"+m+"〕十四条源码结构守卫必须全部命中（实得 "
        +guardOf(R[m]).length+" 行，红 "+gb+" 行）＝守卫只读文本，行为被换掉它不该响");
      if(EXP[m].code===1) ck(passLines(R[m])===0,"〔"+m+"〕破坏下主件不许出现「本件 PASS」（实测 "
        +passLines(R[m])+" 行）");
      else ck(passLines(R[m])>=1,"〔"+m+"〕主件应当仍然写「本件 PASS」（实测 "+passLines(R[m])+" 行）");
    }
    /* ── 单破坏模式：把"红在哪一组"和"抹不抹平两盘差异"分开钉住 ───────── */
    ck(!!ss&&ss.cnt>0&&P.st.indep===0,"〔st〕只抹状态口 bit5 不许抹平两盘差异（实测不同帧 "
      +(ss?ss.txt:"读不到")+"，独立性断言红 "+P.st.indep+" 条）＝连它都抹平，说明两盘差异也走状态口，"
      +"下面对 pad 模式的机理判读就不成立");
    ck(!!sp&&sp.cnt===0,"〔pad〕把手柄读退化成常数后两盘差异必须归零（实测 "
      +(sp?sp.txt:"读不到")+"）＝还有差异说明两盘差异不全由手柄读回值承载，"
      +"那么 map 模式多红的那条独立性断言就得另找机理");
    ck(!!sm&&sm.cnt===0,"〔map〕两条映射一起破坏时两盘差异必须归零（实测 "
      +(sm?sm.txt:"读不到")+"）");
    { const xs=xorBits(R.st);
      ck(xs.some((x)=>onlyBit(x,5)),"〔st〕位分布必须只看到 bit5 单独挨打（抹的就是 overflow 那一位，实测 "
        +xs.length+" 行）＝不是 bit5，我抹的就不是我说的那一位"); }
    { const xp=xorBits(R.pad);
      ck(xp.some((x)=>!!x.bits&&x.bits[1]>0&&x.bits[4]>0),
        "〔pad〕位分布必须指回手柄的 bit1/bit4（常数 $12 恰好这两位置着，实测 "+xp.length
        +" 行）＝指不回去，这条红就说不清是哪一位造成的"); }
    { const xm=xorBits(R.map);
      ck(xm.some((x)=>onlyBit(x,5))&&xm.some((x)=>!!x.bits&&x.bits[1]>0&&x.bits[4]>0),
        "〔map〕两类破坏的位指纹必须同时留在同一份输出里（实测 "+xm.length
        +" 行）＝少一类，就是有一处破坏压根没生效"); }
    /* ── traj：只歪状态演化，主件应当仍然全绿，且这条绿必须有凭据 ─────── */
    ck(!!str&&!!sb&&str.cnt>0&&str.cnt*2>=sb.cnt,"〔traj〕只歪状态演化不许把两盘差异抹平或打塌"
      +"（实测 "+(str?str.txt:"读不到")+"，基线 "+(sb?sb.txt:"读不到")
      +"；这一格只要求非零且与基线同量级）＝塌光说明这个模式其实也动了映射，那就不是\"只歪轨迹\"。"
      +"注意它不许要求等于基线：轨迹一变，读回的字节跟着变，帧签名（址＋值）必然跟着变——"
      +"这两个数的差本身就是读数");
    ck(strobe.length>=NT&&strobeNonZero.length===strobe.length,"〔traj〕这条绿必须有凭据："
      +"两盘的\"移位计数>=8\"桶都要非零（实测 "+strobe.length+" 行，非零 "+strobeNonZero.length
      +" 行；基线两盘都是 0）＝桶还是 0，说明钩子压根没生效，那条绿就成了白给");
    /* ── 读数 ───────────────────────────────────────────────────────── */
    const rep=[];
    rep.push("# P5c15 add20 反向验证件·读数（重跑：node tools/io_source_census_negctl.js --frames "+FRAMES+"）");
    rep.push("# 做法：子进程里用 Module._load 钩子改坏参照实现 boards/dd2，再用 -r 装钩子跑主件；钩子只活在子进程。");
    rep.push("#   〔base〕不破坏（同一带长的颜色与两盘差异作参照）；〔st〕只抹 readStatus 的 bit5；");
    rep.push("#   〔pad〕只把 Bus._joyRead 退化成常数 $12；〔map〕st＋pad；〔traj〕移位计数每读一次走两格（映射未改）。");
    rep.push("# 主件本身、通道、golden、闸门文本一字未动。带长 "+FRAMES+" 帧×"+NT+" 盘，五个模式各跑一次。");
    rep.push("");
    rep.push("[红条类别口径] status＝PPUSTATUS 组复算／pad＝PAD 组复算／indep＝两盘 io 事件流必须真的不同／其它＝不该出现");
    rep.push("[期望对照]（status/pad/indep/其它；nt="+NT+" 盘，pairs="+PAIRS+" 对）");
    rep.push("  模式    期望            实测            退出码 期望/实测  守卫红  两盘 io 不同帧");
    const sigTxt=(s)=>s?(s.none?"带内无（"+s.cnt+"）":(s.first+"起共 "+s.cnt)):"读不到";
    for(const m of MODES) rep.push("  "+(m+"      ").slice(0,7)+"  "+(EXPF(m)+"        ").slice(0,15)
      +"  "+(fmt(m)+"        ").slice(0,15)+"  "+(EXP[m].code+" / "+R[m].status+"        ").slice(0,15)
      +"  "+(guardBad(R[m])+"      ").slice(0,7)+"  "+sigTxt(sigOf(R[m])));
    rep.push("");
    rep.push("[机理：为什么映射类破坏会连\"两盘 io 事件流必须不同\"一起红]");
    rep.push("  主件那条断言的帧签名把读回的字节编进了哈希（址＋值）。所以破坏映射改的不是\"读了哪些口\"，");
    rep.push("  而是\"读回什么\"——两盘读回的字节一旦相同，那条断言就红。这是机械后果，不是那张表定位不了：");
    rep.push("  · 〔st〕  只抹状态口 bit5：两盘差异 "+sigTxt(ss)+"，独立性断言红 "+P.st.indep+" 条（不抹平）");
    rep.push("  · 〔pad〕 只把 _joyRead 变常数：两盘差异 "+sigTxt(sp)+"，独立性断言红 "+P.pad.indep+" 条（抹平）");
    rep.push("  · 〔map〕 两者一起：两盘差异 "+sigTxt(sm)+"，独立性断言红 "+P.map.indep+" 条");
    rep.push("  ⇒ 本带两盘的 io 可观测差异全部经过手柄读回值；本件据此把独立性那一类写进 pad/map 的期望，");
    rep.push("    并要求\"其它\"类红 0 条。带长若短于输入分岔帧，基线自己就会红——所以先跑 〔base〕 作参照。");
    rep.push("");
    for(const m of ["st","pad","map"]){
      rep.push("〔"+m+"〕[主件红掉的断言] 共 "+P[m].red.length+" 条：");
      for(const l of P[m].red) rep.push("  · "+l.replace(/^  FAIL  /,"").slice(0,168));
    }
    { const xm=xorBits(R.map);
      rep.push("〔map〕[复算不中的位分布行] 共 "+xm.length+" 行（bit0..bit7 计数）");
      for(const x of xm) rep.push("  · "+x.line.slice(0,168)); }
    rep.push("");
    rep.push("〔traj〕[子进程退出码] "+R.traj.status+"（stdout "+R.traj.stdout.length+" 字符）——这一模式要的就是仍然为 0");
    rep.push("〔traj〕[主件红掉的断言] 共 "+P.traj.red.length+" 条（要求 0）");
    for(const l of P.traj.red) rep.push("  · "+l.replace(/^  FAIL  /,"").slice(0,168));
    rep.push("〔traj〕[轨迹凭据] 主件自己印出的\"手柄移位计数>=8\"行（基线两盘都是 0/…）：");
    for(const l of strobe) rep.push("  · "+l.trim().slice(0,168));
    rep.push("〔traj〕⇒ 这条绿说明的不是\"机器没坏\"，而是主件这套复算**管不到**机器自己的状态演化：");
    rep.push("        模型读的是机器当时的状态快照，机器把移位计数推到哪它就跟到哪。所以主件能证的只有");
    rep.push("        \"给定这台机器的状态，io 读回值由这些状态决定\"；机器状态演化对不对，归通道 21 条闸门与 golden 管。");
    rep.push("");
    rep.push("[本件验收]");
    for(const x of res) rep.push("  "+(x.ok?"PASS":"FAIL")+"  "+x.msg);
    const badr=res.filter((x)=>!x.ok);
    rep.push("");
    if(badr.length) rep.push("本件 FAIL：反向验证件没达到验收——主件对各处破坏没有分别反应到预期位置。");
    else rep.push("本件 PASS：破坏映射时主件恰好红在对应的复算断言上（并按机理连两盘独立性一起红）；"
      +"只歪状态演化时主件如实全绿——两种反应都是要的。");
    const TXT=rep.join("\n")+"\n";
    const BADFMT=TXT.match(/\$\$|undefined|NaN|\[object/g);
    if(BADFMT){ process.stdout.write(TXT+"格式自检 FAIL：读数里出现 "+BADFMT.slice(0,6).join(",")+"\n"); process.exit(2); }
    process.stdout.write(TXT);
    if(badr.length) process.exit(1);
  });
}
