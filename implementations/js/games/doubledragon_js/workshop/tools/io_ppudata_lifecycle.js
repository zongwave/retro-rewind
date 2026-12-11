"use strict";
/* P5c15 add21 · $2007 读回值的刷新时机与真实依赖集（io_ppudata_lifecycle；通道一字未动）
 * ────────────────────────────────────────────────────────────────────────────────
 * add20 留下一句话："$2007 共 1846 笔，读回值条条＝读前 ppu.readBuffer ⇒ 要把这组纳入复算只缺
 * 一格缓冲；但本件没验这格缓冲什么时候被刷新"。本件就去验那半句，并把"只缺一格缓冲"这个说法
 * 钉成一份可执行的状态清单——实现②要的不是复现旧值，是**往前推演**下一次读回什么。
 * 三条独立问题分开记：
 *   ① 刷新时机＝readBuffer 这一格到底被谁写。两口径分开记，因为口径自身有代价（见下）：
 *      全带＝检查点法（不装 setter）：每笔总线读写之后、每帧末、每笔 $2007 读之前各看一次这一格
 *        有没有变；再配一条静态枚举＝整个 boards/ 里对 readBuffer 的赋值点只有四处（构造一行＋
 *        readData 体内三行）。"别处没人写它"由这两条一起撑住。
 *      窗口＝另一台新鲜机器上装实例级 setter，跑 --rb-window 帧，把每一次写入按调用栈里的
 *        video.js 行号归属，再回源码核对该行文本（行号与文本双向钉，不靠注释）。
 *      为什么不把 setter 装到全带（实测，别下次再试）：给 ppu 实例 defineProperty 一个访问器，
 *        这台机器立刻掉进 dictionary mode，400 帧从 4.1s 变 20.7s（5 倍）；改装原型再删自有属性
 *        一样慢；窗口只装一帧再拆掉也不恢复——dictionary 是粘的。所以 setter 只配短窗。
 *   ② 链条闭合性＝第 k 笔读回值是不是第 k-1 笔读时"顺带 fetch"的那一格：逐笔比 recorded 值。
 *      同一条事件流上再跑三种错法（读前就刷／从不刷新／名表不查镜像表）与一个反向陷阱，
 *      它们必须大面积不中——否则①②两条没有区分力。
 *   ③ 依赖集＝要把这条链推演下去模型得长出什么：分支归属（CHR／名表／调色板）、镜像表、
 *      v 与它的步进规则、addrInc、渲染行状态、显存本身、以及读 CHR 区时那个（本卡为空的）锁存副作用。
 * ★显存有两个写手，各管一片：$2007 写（io 带内，只碰 ≥$2000）与 mmc3.js reloadChr 的换 bank 拷贝
 *   （io 带外，触发口 $8000/$8001，8 个 0x400 块恰好只覆盖 0..$1FFF）。影子只维护 ≥$2000 那一片，
 *   按 $2007 写的规则跟进（含调色板别名与 canWriteChr 拒写），且只在写后与机器显存比对——
 *   自己那一片还分岔，就说明有第三个写手。
 * ★边界（不许说过头）：量的是参照实现 boards/dd2/{video,memory,mmc3}.js，不是真机硬件；本件不判定、
 *   不进闸门表、不碰通道、不写 tapes/、不命名 R-*。带首影子显存的初值取自机器快照（那是灌初值，
 *   不是推演），这句话写进读数。
 * 用法：node tools/io_ppudata_lifecycle.js [--tape a,b] [--frames 12000] [--rb-window 1000]
 *       > evidence/p5c15_add21_ppudata.txt   （计时与 rss 走 stderr，stdout 逐字节可复现）*/
const fs=require("fs"),path=require("path");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const romBuf=require("./rom_image.js").readRom([]);
const TAPES=arg("--tape",path.join(W,"tapes/tape_bot10.json")+","+path.join(W,"tapes/tape_advL4.json"))
  .split(",").map((x)=>x.trim()).filter((x)=>x);
const N=parseInt(arg("--frames","12000"),10);
const hex=(v,n)=>((("0".repeat(n||2))+((v>>>0).toString(16))).slice(-(n||2)));
const $2=(v)=>"$"+hex(v,2), $4=(v)=>"$"+hex(v,4), $8=(v)=>"$"+hex(v,8);
const ck0=(c,mm)=>{if(!c)throw new Error("自检不过："+mm);};
ck0(hex(0x2007,4)==="2007"&&hex(0x0a,2)==="0a","hex() 位宽自检");

/* ── 结构守卫：复算规则抄自源码，源码一改而守卫不红，本件印的就是旧实现的成绩单 ───── */
const VID=fs.readFileSync(path.join(W,"boards/dd2/video.js"),"utf8");
const MEM=fs.readFileSync(path.join(W,"boards/dd2/memory.js"),"utf8");
const MMC=fs.readFileSync(path.join(W,"boards/dd2/mmc3.js"),"utf8");
const VID_LINES=VID.split("\n");
const RD_START=VID_LINES.findIndex((l)=>/^  readData\(\)\{/.test(l))+1;
const RD_END=RD_START+11;
ck0(RD_START>0&&/this\._incV\(\);return v;/.test(VID_LINES.slice(RD_START-1,RD_END).join("\n")),
  "readData 函数体范围没框住（"+RD_START+"-"+RD_END+"）");
const BODY_OAM=(VID.match(/readOamData\(\)\{[\s\S]*?\n  \}/)||[""])[0];
const GUARDS=[
  ["video.js：readData 先还旧缓冲再刷新",VID,/const a=this\.v&0x3fff;let v;[\s\S]{0,80}v=this\.readBuffer;/],
  ["video.js：CHR 分支＝vramMem[a] 直读＋latchAccess",VID,/if\(a<0x2000\)\{this\.readBuffer=this\.vramMem\[a\];this\.m\.mmap\.latchAccess\(a\);\}/],
  ["video.js：名表分支＝load(a)＝vramMem[mirror[a]]",VID,/else this\.readBuffer=this\.load\(a\);/],
  ["video.js：load 就是查镜像表",VID,/load\(a\)\{return this\.vramMem\[this\.mirror\[a\]\];\}/],
  ["video.js：调色板分支走 vramMem＋openBus 高位",VID,/v=\(this\.vramMem\[0x3f00\+p\]&0x3f\)\|\(this\.openBus&0xc0\);/],
  ["video.js：调色板分支的刷新址要 &0x2fff",VID,/this\.readBuffer=this\.load\(a&0x2fff\);/],
  ["video.js：读罢推进 v",VID,/this\._incV\(\);return v;/],
  ["video.js：非渲染行的 v 步进由 addrInc 决定",VID,/else this\.v=\(this\.v\+\(this\.addrInc===1\?32:1\)\)&0x7fff;/],
  ["video.js：渲染行判定＝renderingOn 且 line<240 或 261",VID,/_isRenderingLine\(\)\{return this\.renderingOn&&\(this\.line<240\|\|this\.line===261\);\}/],
  ["video.js：$2007 写走 mirroredWrite（名表）",VID,/if\(a>=0x2000\)this\.mirroredWrite\(a,v\);/],
  ["video.js：$2007 写 CHR 区先问 canWriteChr",VID,/if\(this\.m\.mmap\.canWriteChr\(a\)\)this\.writeMem\(a,v\);/],
  ["video.js：调色板写有别名（(a&3)===0 时写两格）",VID,/if\(\(a&3\)===0\)\{this\.writeMem\(a&0x3f0f,v\);this\.writeMem\(\(a&0x3f0f\)\|0x10,v\);\}/],
  ["video.js：addrInc 来自 $2000 的 bit2",VID,/this\.addrInc=\(v>>2\)&1;/],
  ["video.js：OAM 口的读不碰 readBuffer（函数体内没有这个词）",BODY_OAM,/^(?![\s\S]*readBuffer)[\s\S]{20,}$/],
  ["memory.js：$2007 的应答站就是 ppu.readData()",MEM,/case 0x7: return ppu\.readData\(\);/],
  ["memory.js：读 $2007 前会先追平 PPU",MEM,/if\(addr<0x8000&&\(addr<0x4000\|\|addr>=0x4020\|\|addr===0x4017\)\) this\._syncPpu\(addr\);/],
  ["mmc3.js：本卡的 latchAccess 是空函数（读 CHR 不改锁存）",MMC,/latchAccess\(\)\{\}/],
  ["mmc3.js：本卡 canWriteChr 恒 false（CHR 写不落显存）",MMC,/canWriteChr\(\)\{return false;\}/],
  ["mmc3.js：reloadChr 往 vramMem 写，范围＝8 个 0x400 块（8*0x400==0x2000，恰是 CHR 区）",MMC,
   /const dst=this\.mm\.ppu\.vramMem[\s\S]{0,80}for\(let i=0;i<8;i\+\+\)\{[\s\S]{0,80}dst\.set\(s,i\*0x400\);/]];
const GR=GUARDS.map((g)=>[g[0],g[2].test(g[1])]);
const GRFAIL=GR.filter((g)=>!g[1]).map((g)=>g[0]);

/* 三个刷新站的行号从源码现找（不写死）：断言里"写入站必须落在 readData 体内"与
 * "本带没走到的刷新站算缺样本"都靠它 */
const REFRESH_SITES=[
  ["CHR 分支刷新",/if\(a<0x2000\)\{this\.readBuffer=this\.vramMem\[a\]/,
    "CHR（$0000-$1FFF，直读 vramMem[a]）"],
  ["名表分支刷新",/else this\.readBuffer=this\.load\(a\);/,
    "名表／图案表（$2000-$3EFF，查镜像表）"],
  ["调色板分支刷新",/this\.readBuffer=this\.load\(a&0x2fff\);/,"调色板区（$3F00-$3FFF）"]]
  .map((x)=>{const i=VID_LINES.findIndex((l)=>x[1].test(l));
    ck0(i>=0,"刷新站「"+x[0]+"」在 video.js 里找不到该行"); return {name:x[0],line:i+1,br:x[2]};});

/* 静态口径（全带用，零运行开销）：整个 boards/ 里对 readBuffer 的赋值点有几个、在哪 */
const RB_ASSIGN=[];
for(const f of fs.readdirSync(path.join(W,"boards/dd2")).filter((x)=>/\.js$/.test(x))){
  const L=fs.readFileSync(path.join(W,"boards/dd2",f),"utf8").split("\n");
  L.forEach((l,i)=>{if(/readBuffer\s*=[^=]/.test(l))RB_ASSIGN.push(f+":"+(i+1));});
}
ck0(new Set(REFRESH_SITES.map((x)=>x.line)).size===3,"三个刷新站的行号必须互不相同");

/* ── 我的复算规则（与源码逐分支同形）────────────────────────────────────────────
 * rules(pre,cell) -> {pred,fetchAddr,fetchVal,addrLogic,branch}
 *   pre＝读前现场 {v,rb,openBus,mirror}；cell(a)＝取显存那一格；pred＝我预测的这笔读回什么；
 *   fetchAddr/fetchVal＝这笔读顺带刷进缓冲的那一格；addrLogic＝未经镜像表的逻辑址（错法用）── */
function rules(pre,cell){
  const a=pre.v&0x3fff;
  if(a<=0x3eff){
    if(a<0x2000) return {pred:pre.rb,branch:"CHR（$0000-$1FFF，直读 vramMem[a]）",
      fetchAddr:a,fetchVal:cell(a),addrLogic:a};
    const pa=pre.mirror[a];
    return {pred:pre.rb,branch:"名表／图案表（$2000-$3EFF，查镜像表）",
      fetchAddr:pa,fetchVal:cell(pa),addrLogic:a};
  }
  let p=a&0x1f; if((p&0x13)===0x10)p&=0x0f;
  const pa=pre.mirror[a&0x2fff];
  return {pred:(cell(0x3f00+p)&0x3f)|(pre.openBus&0xc0),branch:"调色板区（$3F00-$3FFF）",
    fetchAddr:pa,fetchVal:cell(pa),addrLogic:a&0x2fff};
}
function selfCheckRules(){
  const bad=[]; const MEMF=new Uint8Array(0x8000), MIR=new Uint16Array(0x8000);
  for(let i=0;i<0x8000;i++){MEMF[i]=(i*7+13)&0xff;MIR[i]=(i<0x2000)?i:(((i&0x1c00)|((i*3)&0x7ff))&0x7fff);}
  const cell=(x)=>MEMF[x]; let nDisc=0;
  const cases=[[0x0abc,"CHR"],[0x2456,"名表"],[0x3f11,"调色板区"],[0x3f10,"调色板区"]];
  for(const c of cases){
    const pre={v:c[0],rb:0x5a,openBus:0xc3,mirror:MIR};
    const r=rules(pre,cell);
    if(r.branch.indexOf(c[1])<0) bad.push("分支归属错：v="+$4(c[0])+" 判成 "+r.branch);
    const a=c[0]&0x3fff;
    const wantAddr=(c[1]==="CHR")?a:(c[1]==="名表"?MIR[a]:MIR[a&0x2fff]);
    if(r.fetchAddr!==wantAddr) bad.push("fetch 址错："+r.branch+" 我算 "+$4(r.fetchAddr)+" 应为 "+$4(wantAddr));
    if(r.fetchVal!==MEMF[wantAddr]) bad.push("fetch 值错："+r.branch);
    if(c[1]!=="调色板区"&&r.pred!==pre.rb) bad.push("非调色板分支的预测值必须就是读前缓冲");
    if(MIR[a]!==a)nDisc++;
  }
  if(!nDisc) bad.push("自检样本没有区分力（镜像表恒等，查不查表都一样）");
  const pal={v:0x3f11,rb:0x5a,openBus:0xc3,mirror:MIR}, rp=rules(pal,cell);
  let p0=0x3f11&0x1f; if((p0&0x13)===0x10)p0&=0x0f;
  if(rp.pred!==((MEMF[0x3f00+p0]&0x3f)|(0xc3&0xc0))) bad.push("调色板分支的掩码/别名规则没照源码算");
  if(rp.pred===0x5a) bad.push("调色板例正好撞上读前缓冲，等于没检查这一分支");
  const pal2=rules({v:0x3f10,rb:0x5a,openBus:0x00,mirror:MIR},cell);
  if(pal2.fetchAddr!==MIR[0x3f10&0x2fff]) bad.push("调色板分支的刷新址没 &0x2fff");
  if(pal2.pred===rules({v:0x3f10,rb:0x5a,openBus:0x00,mirror:MIR},(x)=>0x5a).pred)
    bad.push("调色板掩码例没有区分力（整片显存同值）");
  return bad;
}
const BADSELF=selfCheckRules();
ck0(BADSELF.length===0,"规则口径自检没通过："+BADSELF.join("；"));
/* 刷新站与 rules() 的分支名必须一一对上——全带的"哪一站被走到"就是从分支分布推的，名字漂了就全错 */
(function(){ const MIR=new Uint16Array(0x8000); for(let i=0;i<0x8000;i++)MIR[i]=i;
  const probe=[0x0abc,0x2456,0x3f11];
  probe.forEach((v,i)=>{const r=rules({v,rb:0,openBus:0,mirror:MIR},()=>0);
    ck0(r.branch===REFRESH_SITES[i].br,"刷新站↔分支映射对不上："+REFRESH_SITES[i].name
      +" 期望「"+REFRESH_SITES[i].br+"」rules() 给的是「"+r.branch+"」");});})();

/* ── 回放探针 ─────────────────────────────────────────────────────────────────── */
const BR_PAL="调色板区（$3F00-$3FFF）";
const BR_NT="名表／图案表（$2000-$3EFF，查镜像表）";
const WT_TXT={1:"$2007 写（io 带内）",2:"CHR 换 bank 拷贝（io 带外）",3:"带首快照原样（本带没人碰）"};
function newAg(){
  const mk=()=>({n:0,h:0});
  return {branch:new Map(),mirrorType:new Map(),lineBucket:new Map(),rbSite:new Map(),rbOther:0,rbN:0,
    lastWriter:new Map(),reloadChr:0,bankWrite:0,mirrorBelowLo:0,shadowSkip:0,
    rbCk:0,rbDrift:0,
    chainN:0,chainHit:0,wFresh:mk(),wNoRefresh:mk(),wNoMirror:mk(),wPalette:mk(),
    fetchRule:mk(),pred:mk(),vStepOk:0,vStepBad:0,vStepN:0,renderLine:0,latchCalls:0,
    chrWrite:0,chrWriteChanged:0,shadowCmp:0,shadowBad:0,shadowBadFrame:-1,shadowBadAddr:-1,
    shadowBadWant:-1,shadowBadGot:-1,samples:[]};
}
/* probe(tapePath,frames,accessor)：accessor＝装 setter（只配短窗，见头注），不装时走检查点口径。
 * 每帧末留一份逐笔签名（S.sigAt/S.rd7At），短窗那趟就能自证"我是全带那条轨迹的前缀" */
function probe(tapePath,frames,accessor){
  const doc=JSON.parse(fs.readFileSync(tapePath,"utf8"));
  const tape=doc.frames||[];
  const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
  if(frames>tape.length) throw new Error("--frames "+frames+" 超过带长 "+tape.length+"（别拿空帧充数）");
  const m=new Machine(Buffer.from(romBuf));
  const bus=m.bus, ppu=bus.ppu, mem=bus.mem;
  /* 影子只管 ≥$2000 那一片：$2007 写的镜像目标不会低于 $2000（逐笔现验＝mirrorBelowLo），
     换 bank 拷贝只碰 0..$1FFF（源码守卫＋下面 8*0x400 现算）——两个写手各管一片，互不重叠。 */
  const SHADOW_LO=0x2000;
  ck0(8*0x400===0x2000,"换 bank 拷贝覆盖 range 现算不是 CHR 区（8*0x400="+(8*0x400)+"）＝守卫那句源码文本已经不代表范围");
  const shadow=Uint8Array.from(ppu.vramMem);     /* 带首灌初值（不是推演），此后只跟 ≥$2000 那一片 */
  const S={read:0,io:0,rd7:0,wr7:0,frames:0,sig:0,sigN:0,sigAt:[],rd7At:[],rd7First:-1,rd7Last:-1};
  const AG=newAg();
  const bump=(mp,k)=>mp.set(k,(mp.get(k)||0)+1);
  /* 显存这一格的内容最后由谁写：1＝$2007 写（io 带内）　2＝CHR 换 bank 拷贝（io 带外）
     3＝带首快照原样（本带没人碰过）。第二写手在 mmc3.js:reloadChr——它把 CHR ROM 整块
     拷进 ppu.vramMem，触发口是 $8000/$8001，不在 [$2000,$4017] 这段 io 带里。 */
  const WTseq=new Int32Array(0x8000); let SEQ=0;  /* 序号法：只有 $2007 写需要逐格记，CHR 区整片归换 bank */
  const mmc=bus.mmc3;
  ck0(typeof mmc.reloadChr==="function"&&mmc.chr.length===8,"换 bank 钩子的前置不成立");
  const oRC=mmc.reloadChr;
  mmc.reloadChr=function(){ oRC.call(this); AG.reloadChr++; };  /* 只计数：它碰不到影子那一片 */
  let prev=null, firstFetch=null, FRAME=-1;
  /* 两种口径共用一个"上次已知值"：装 setter 时由 setter 记账；不装时靠检查点看有没有人偷写 */
  let rbKnown=ppu.readBuffer;
  if(accessor){
    /* readBuffer 实例级 setter：每一次写入都记下 video.js 行号 */
    let rbVal=ppu.readBuffer;
    Object.defineProperty(ppu,"readBuffer",{configurable:true,
      get(){return rbVal;},
      set(v){ let site="其它";
        const st=(new Error().stack||"").split("\n");
        for(let i=1;i<st.length;i++){const mm=st[i].match(/video\.js:(\d+):/); if(mm){site=+mm[1];break;}}
        if(site==="其它")AG.rbOther++; else bump(AG.rbSite,site);
        AG.rbN++; rbVal=v; rbKnown=v;}});
  }
  /* $2007 写：影子显存按源码规则跟进（含调色板别名与 canWriteChr 拒写） */
  const oWD=ppu.writeData;
  let dirty=false;
  const markCell=(pa,vv)=>{ shadow[pa]=vv&0xff; WTseq[pa]=++SEQ;
    if(pa<SHADOW_LO)AG.mirrorBelowLo++; };
  ppu.writeData=function(v){
    const a=this.v&0x3fff;
    if(a>=0x2000){
      if(a>=0x3f00&&a<0x3f20){
        if((a&3)===0){markCell(a&0x3f0f,v);markCell((a&0x3f0f)|0x10,v);}
        else markCell(a,v);
      } else markCell(this.mirror[a],v);
      dirty=true;
    }else{ AG.chrWrite++;
      const before=this.vramMem[a];
      oWD.call(this,v);
      if(this.vramMem[a]!==before)AG.chrWriteChanged++;
      return; }
    oWD.call(this,v);
  };
  const oRD=ppu.readData;
  ppu.readData=function(){
    if(!accessor){ AG.rbCk++; if(this.readBuffer!==rbKnown)AG.rbDrift++; }
    const pre={v:this.v,rb:this.readBuffer,openBus:this.openBus,mirror:this.mirror};
    const renderingOn=this.renderingOn, line=this.line, addrInc=this.addrInc;
    const r=rules(pre,(x)=>ppu.vramMem[x]);
    const v=oRD.call(this);
    const postRb=this.readBuffer, postV=this.v;
    if(!accessor)rbKnown=postRb;
    S.rd7++; AG.pred.n++; if(r.pred===v)AG.pred.h++;
    if(S.rd7First<0)S.rd7First=FRAME;
    S.rd7Last=FRAME; S.sigN++; S.sig=(S.sig*31+v+r.fetchAddr+pre.rb+pre.v)>>>0;
    AG.fetchRule.n++; if(postRb===r.fetchVal)AG.fetchRule.h++;
    bump(AG.branch,r.branch); bump(AG.mirrorType,this.mirrorType);
    bump(AG.lastWriter,r.fetchAddr<0x2000?(AG.reloadChr?2:3):(WTseq[r.fetchAddr]?1:3));
    const lb=(line<240?"line 0-239":(line===240?"line 240":"line 241+"))
      +(renderingOn?"/renderingOn=1":"/renderingOn=0"); bump(AG.lineBucket,lb);
    if(prev){ AG.chainN++;
      if(prev.fetchVal===v)AG.chainHit++;
      AG.wFresh.n++; if(r.fetchVal===v)AG.wFresh.h++;            /* 错法：当成读前就刷 */
      AG.wNoRefresh.n++; if(firstFetch===v)AG.wNoRefresh.h++;      /* 错法：缓冲从不刷新 */
      if(prev.nametable){AG.wNoMirror.n++; if(prev.valNoMirror===v)AG.wNoMirror.h++;} /* 错法：名表不查镜像表 */
      if(r.branch===BR_PAL){AG.wPalette.n++; if(pre.rb===v)AG.wPalette.h++;} /* 错法：不分调色板支 */
    }
    AG.vStepN++;
    if(renderingOn&&(line<240||line===261))AG.renderLine++;
    else{const want=(pre.v+(addrInc===1?32:1))&0x7fff; if(postV===want)AG.vStepOk++; else AG.vStepBad++;}
    if(r.branch.indexOf("CHR")>=0)AG.latchCalls++;
    if(dirty){ AG.shadowCmp++; dirty=false; const vm=ppu.vramMem;
      if(!AG.shadowBad){ for(let i=SHADOW_LO;i<0x8000;i++) if(shadow[i]!==vm[i]){
        AG.shadowBad=1; AG.shadowBadFrame=FRAME; AG.shadowBadAddr=i;
        AG.shadowBadWant=shadow[i]; AG.shadowBadGot=vm[i]; break; } }
      else AG.shadowBad++;
    } else AG.shadowSkip++;
    if(AG.samples.length<4)AG.samples.push("      f="+FRAME+" 读前 v="+$4(pre.v)+" 读前缓冲 "+$2(pre.rb)
      +" 读回 "+$2(v)+" 分支="+r.branch+" 本笔顺带 fetch ["+$4(r.fetchAddr)+"]="+$2(r.fetchVal)
      +" 读后缓冲 "+$2(postRb)+" v→"+$4(postV));
    prev={fetchVal:r.fetchVal,fetchAddr:r.fetchAddr,valNoMirror:ppu.vramMem[r.addrLogic],
          nametable:(r.branch.indexOf("名表")>=0)};
    if(firstFetch===null)firstFetch=r.fetchVal;
    return v;
  };
  const oR=bus.read, oW=bus.write;
  const ckRb=()=>{ AG.rbCk++; if(ppu.readBuffer!==rbKnown)AG.rbDrift++; };
  bus.read=function(a,cv){ S.read++; if(a>=0x2000&&a<=0x4017)S.io++;
    const r=oR.call(this,a,cv); if(!accessor)ckRb(); return r; };
  bus.write=function(a,v){ if(a===0x2007)S.wr7++;
    if(a===0x8000||a===0x8001)AG.bankWrite++;
    const r=oW.call(this,a,v); if(!accessor)ckRb(); return r; };
  const t0=Date.now();
  for(let f=0;f<frames;f++){ FRAME=f;
    if(f<tape.length) bus.setButtons(1,tape[f]|0);
    const pk=pokes.get(f);
    if(pk) for(const w of pk){ if(w.addr>=0&&w.addr<mem.length) mem[w.addr]=w.value; }
    m.frame(); S.frames++; if(!accessor)ckRb();
    S.sigAt.push(S.sig); S.rd7At.push(S.rd7); }
  let shadowTail=0; const vmt=ppu.vramMem;
  for(let i=SHADOW_LO;i<0x8000;i++) if(shadow[i]!==vmt[i])shadowTail++;
  return {tag:path.basename(tapePath),secs:((Date.now()-t0)/1000).toFixed(1),S:S,AG:AG,
          shadowTail:shadowTail,doc:doc};
}
/* 先跑全带（无 setter，快），再另起一台新鲜机器跑短窗（装 setter，慢）——
 * 同一进程里同一个 ppu 掉过 dictionary 就回不来，所以两趟必须各用一台机器。
 * 窗长不拍脑袋定：先看全带里 $2007 读实际落在哪些帧，窗必须盖住最后一笔读（否则窗外那些读的
 * 写入站没有归属），再拿 --rb-cap 兜住代价（setter 那趟实测 52ms/帧，比无 setter 慢 5 倍）。 */
const RBW0=Math.min(parseInt(arg("--rb-window","1200"),10),N);
const RBCAP=Math.min(parseInt(arg("--rb-cap","4000"),10),N);
ck0(RBW0>0&&RBCAP>0,"--rb-window/--rb-cap 必须为正（实测 "+RBW0+"/"+RBCAP+"）");
const RUNS=TAPES.map((t)=>probe(t,N,false));
const LASTREAD=Math.max.apply(null,RUNS.map((R)=>R.S.rd7Last));
ck0(LASTREAD>=0,"全带里一笔 $2007 读都没有，短窗无从对齐（带太短或址段没走到）");
const RBW=Math.max(Math.min(Math.max(RBW0,LASTREAD+1),RBCAP),1);
const WINS=TAPES.map((t)=>probe(t,RBW,true));
/* ── 断言 ─────────────────────────────────────────────────────────────────────── */
const A=[]; const bad=[]; const ck=(c,mm)=>{A.push({ok:!!c,msg:mm}); if(!c)bad.push(mm);};
const SRC_LINE=(n)=>(VID_LINES[n-1]||"").trim();
ck(GRFAIL.length===0,"结构守卫 "+GR.length+" 条必须全部命中源码（实红 "+GRFAIL.length+" 条："
  +GRFAIL.join("，")+"）＝复算规则是照源码抄的，源码一改而守卫不红，本件印的就是旧实现的成绩单");
ck(RUNS.length>1,"必须覆盖不止一盘带（实测 "+RUNS.length+" 盘）＝一盘带的账可以被那盘的运气撑住");
for(const R of RUNS){ const T="["+R.tag+"] ",AG=R.AG,S=R.S;
  ck(S.rd7>0,T+"本带必须有 $2007 读的样本（实测 "+S.rd7+" 笔）＝零样本的话下面每一条都是空的");
  ck(S.wr7>0,T+"本带也要有 $2007 写的样本（实测 "+S.wr7+" 笔）＝没写过就没人往显存里放东西，链条只剩读侧");
  /* ① 刷新时机·全带＝检查点口径 */
  ck(AG.rbCk>0,T+"检查点必须真的跑过（实测 "+AG.rbCk+" 个）＝一个都没有，下面那条\"没被改动\"就是空的");
  ck(AG.rbDrift===0,T+"两次读之间 readBuffer 不许被别人改动（检查点 "+AG.rbCk
    +" 个＝每笔总线读写后＋每帧末＋每笔 $2007 读前，实测变动 "+AG.rbDrift
    +" 次）＝另有写手；口径限制：同一次总线读写内部换进又换回放不出来，那一段由写入站窗负责");
  ck(RB_ASSIGN.length>0,T+"静态口径要有读数：整个 boards/dd2 里对 readBuffer 的赋值点实测 "
    +RB_ASSIGN.length+" 处＝零处说明枚举脚本没在扫源码");
  /* ② 链条、错法与区分力 */
  ck(AG.chainN===S.rd7-1,T+"链条分母必须是\"除第一笔之外每一笔都有一个前驱\"（实测 "+AG.chainN
    +"／读 "+S.rd7+" 笔）＝对不上说明中间有读没进记录链");
  ck(AG.chainHit===AG.chainN,T+"第 k 笔读回值必须＝第 k-1 笔读时顺带 fetch 的那一格（实测 "
    +AG.chainHit+"/"+AG.chainN+"）＝这条不成立，\"读的时候顺带刷下一格\"就不是刷新时机");
  ck(AG.wFresh.h<AG.wFresh.n,T+"错法「当成读前就刷（本笔那一格）」必须大面积不中（实测仍中 "
    +AG.wFresh.h+"/"+AG.wFresh.n+"）＝它也全中，说明上面那条链条没有区分力");
  ck(AG.wNoRefresh.h<AG.wNoRefresh.n,T+"错法「缓冲从不刷新（恒为第一笔那一格）」必须不中（实测仍中 "
    +AG.wNoRefresh.h+"/"+AG.wNoRefresh.n+"）");
  if(AG.wNoMirror.n) ck(AG.wNoMirror.h<AG.wNoMirror.n,T+"错法「名表不查镜像表」必须不中（实测仍中 "
    +AG.wNoMirror.h+"/"+AG.wNoMirror.n+"）＝它也全中，镜像表这一格就是白记的");
  ck(AG.fetchRule.h===S.rd7,T+"我按分支独立算出的 fetch 值必须＝机器读后的 readBuffer（实测 "
    +AG.fetchRule.h+"/"+S.rd7+"）＝对不上说明我的分支规则与源码不同形");
  ck(AG.pred.h===AG.pred.n,T+"我按读前现场独立算出的读回值必须＝机器实读（实测 "+AG.pred.h+"/"+AG.pred.n
    +"）＝add20 那句\"条条＝读前 readBuffer\"在本件口径下也要重跑一遍");
  /* ③ 依赖集 */
  ck(AG.vStepBad===0,T+"非渲染行的 $2007 读，v 的步进必须逐笔＝(addrInc===1?32:1)（实测对 "+AG.vStepOk
    +"／错 "+AG.vStepBad+"／共 "+AG.vStepN+"）＝有错说明推进规则还有一支没抄到");
  ck(AG.shadowCmp>0,T+"影子必须真的比对过（实测写后比对 "+AG.shadowCmp+" 次／无写跳过 "+AG.shadowSkip
    +" 次）＝一次都没比，下面那条逐字节相同就是空的");
  ck(AG.mirrorBelowLo===0,T+"$2007 写 ≥$2000 时源码算出的物理目标必须全部 ≥$2000（实测越界 "+AG.mirrorBelowLo
    +" 次）＝影子只维护 ≥$2000 那一片的前提不成立（越界就得整片跟）");
  ck(AG.shadowBad===0&&R.shadowTail===0,T+"影子显存（只维护 ≥$2000 那一片，只在 $2007 写之后比对）必须与机器显存"
    +"逐字节相同（写后比对 "+AG.shadowCmp+" 次／无写跳过 "+AG.shadowSkip+" 次，首岔第 "
    +(AG.shadowBadFrame>=0?AG.shadowBadFrame:"—")+" 帧，带末差异 "+R.shadowTail
    +" 格）＝两个写手各管一片（$2007 写碰 ≥$2000／换 bank 拷贝只碰 0..$1FFF），影子跟得上自己那一片，"
    +"还分岔就说明另有第三个写手");
  ck(!(AG.chrWrite>0&&AG.chrWriteChanged>0),T+"守卫说本卡 canWriteChr 恒 false：CHR 区的 $2007 写（实测 "
    +AG.chrWrite+" 笔）必须一格都不改动显存（实测改动 "+AG.chrWriteChanged+" 格）＝有改动，空实现那句守卫与实际不符");
  ck(AG.mirrorType.size>=1,T+"镜像模式要有读数落点（实测 mirrorType 分布 "+Array.from(AG.mirrorType.keys()).join(" ")+"）");
  ck(AG.reloadChr>0,T+"本带必须真的有 CHR 换 bank 拷贝（实测 reloadChr "+AG.reloadChr+" 次／触发口 $8000-$8001 写 "
    +AG.bankWrite+" 次）＝没有换 bank，「$2007 的字节内容来自 io 带外」这条就没有证人");
  { const lw=Array.from(AG.lastWriter.entries()).reduce((a,x)=>a+x[1],0);
    ck(lw===S.rd7,T+"每一笔 fetch 的那一格都要有「内容最后由谁写」的归属且合计＝读笔数（实测合计 "+lw
      +"／读 "+S.rd7+" 笔）＝对不上说明有格的归属没记上"); }
}
/* ① 刷新时机·写入站窗（另一台新鲜机器＋setter） */
RUNS.forEach((R,i)=>{ const W=WINS[i],T="[写入站窗 "+W.tag+"（前 "+RBW+" 帧）] ";
  const AG=W.AG,S=W.S;
  const sites=Array.from(AG.rbSite.keys()).sort((x,y)=>x-y);
  ck(S.rd7>0,T+"窗内必须有 $2007 读的样本（实测 "+S.rd7+" 笔）＝窗太短或被测的带没走到这里");
  ck(AG.rbN>=S.rd7,T+"窗内每笔 $2007 读都要留下至少一次缓冲写入（写入 "+AG.rbN+" 次／读 "+S.rd7
    +" 笔）＝少一次就说明有某笔读没走到刷新分支");
  ck(sites.length>0,T+"窗内至少要抓到一次带行号的写入（实测站点 "+sites.join(" ")+"）");
  ck(AG.rbOther===0,T+"窗内 readBuffer 的每一次写入都必须能在调用栈里找到 video.js 帧（实测找不到帧的有 "
    +AG.rbOther+" 次）＝有第三个写手在别处");
  ck(sites.every((sl)=>sl>=RD_START&&sl<=RD_END),T+"readBuffer 的写入行号必须全部落在 readData 函数体（第 "
    +RD_START+"-"+RD_END+" 行）内（实测 "+sites.join(" ")+"）＝出现体外行号，说明缓冲还被别的例程刷新");
  for(const sl of sites) ck(/readBuffer/.test(SRC_LINE(sl)),T+"写入行第 "+sl+" 行的源码文本必须含 readBuffer"
    +"（实测该行是「"+(SRC_LINE(sl).slice(0,56)||"空")+"」）＝行号归属与源码文本没双向钉住");
  ck(R.S.sigAt[RBW-1]===W.S.sig&&R.S.rd7At[RBW-1]===W.S.rd7,
    T+"窗口必须是全带那条轨迹的前缀：全带那趟记的前 "+RBW+" 帧逐笔签名 "+$8(R.S.sigAt[RBW-1])
    +"（"+R.S.rd7At[RBW-1]+" 笔）vs 窗内 "+$8(W.S.sig)+"（"+W.S.rd7
    +" 笔）＝对不上说明窗里的证人根本不是全带那条轨迹上的证人");
  ck(W.S.rd7===R.S.rd7,T+"写入站窗必须盖住本带全部 $2007 读（窗 "+RBW+" 帧抓到 "+W.S.rd7
    +" 笔／全带 "+R.S.rd7+" 笔，最后一笔读在第 "+R.S.rd7Last+" 帧）＝窗外那些读的写入站没有归属，"
    +"要么抬 --rb-cap 重跑，要么把归属结论的范围改窄，不许悄悄缩口径");
});

/* ── 读数 ─────────────────────────────────────────────────────────────────────── */
const missing=[]; const out=[];
out.push("# P5c15 add21 · $2007 读回值的刷新时机与真实依赖集（重跑：node tools/io_ppudata_lifecycle.js --tape "
+TAPES.map((t)=>path.relative(W,t)).join(",")+" --frames "+N+" --rb-window "+RBW+"）");
out.push("# 参照机＝真 ROM 解释执行。量的是 boards/dd2 的 video.js＋memory.js＋mmc3.js 的 $2007 读回路，不是真机硬件。");
out.push("# 带首影子显存的初值直接取自机器快照（那是灌初值，不是推演）；此后影子只按 $2007 写的规则跟进，");
out.push("# 且只维护 ≥$2000 那一片、只在写后比对（换 bank 拷贝碰不到这一片，所以它不需要影子跟进）。");
out.push("# 不判定、不进闸门表、不碰通道、不写 tapes/、不命名 R-*。问题只有一个：\"$2007 只缺一格缓冲\"这句话");
out.push("# 到底缺的是什么——刷新时机（本笔读顺带刷的那一格）与要长出的状态清单。");
out.push("");
out.push("[结构守卫] "+(GR.length-GRFAIL.length)+"/"+GR.length+" 命中源码（readData 函数体＝第 "
  +RD_START+"-"+RD_END+" 行）");
for(const g of GR) out.push("  "+(g[1]?"OK  ":"××× ")+g[0]);
out.push("");
out.push("[规则口径自检]（合成现场：三分支各取自己那一格；镜像表故意非恒等，查不查表必须照得出来）");
out.push(BADSELF.length?"  × "+BADSELF.join("；"):"  四个合成例（CHR／名表／两个调色板）的预测值、fetch 址、fetch 值逐例符合，且样本踩在非恒等镜像上");
out.push("");
for(const R of RUNS){ const AG=R.AG,S=R.S;
  out.push("════ 带 "+R.tag+"　$2007 读 "+S.rd7+" 笔／写 "+S.wr7+" 笔　总线读 "+S.read
    +" 次　io 带 [$2000,$4017] 读 "+S.io+" 次（用时只进 stderr，stdout 要逐字节可复现）");
  out.push("");
  out.push("[① 刷新时机·全带·检查点口径] readBuffer 检查点 "+AG.rbCk+" 个（每笔总线读写之后＋每帧末＋每笔 "
    +"$2007 读之前），检查点之间发生变动 "+AG.rbDrift+" 次（要的就是 0）");
  out.push("  静态口径：整个 boards/dd2 里对 readBuffer 的赋值点共 "+RB_ASSIGN.length+" 处——"
    +RB_ASSIGN.join("、")+"（其中第 "+RD_START+"-"+RD_END+" 行是 readData 函数体，另一处是构造函数置 0）");
  out.push("");
  { const bk=new Map();
    for(let f=0;f<S.rd7At.length;f++){ const c=S.rd7At[f]-(f?S.rd7At[f-1]:0);
      if(c)bk.set(Math.floor(f/1000),(bk.get(Math.floor(f/1000))||0)+c); }
    out.push("  $2007 读的帧分布（每 1000 帧一桶）："
      +Array.from(bk.entries()).map((x)=>"第 "+x[0]+"k 帧 "+x[1]+" 笔").join("　")
      +"；第一笔在第 "+S.rd7First+" 帧，最后一笔在第 "+S.rd7Last+" 帧＝后面那些帧这格缓冲一动不动"); }
  out.push("[② 链条与区分力] 第 k 笔读回值＝第 k-1 笔顺带 fetch 的那一格：吻合 "+AG.chainHit+"/"+AG.chainN);
  out.push("  同一条事件流上的三种错法（各自换掉一条规则再数命中）：");
  out.push("    当成\"读前就刷（本笔那一格）\"中 "+AG.wFresh.h+"/"+AG.wFresh.n
    +"；当成\"缓冲从不刷新（恒第一笔那一格）\"中 "+AG.wNoRefresh.h+"/"+AG.wNoRefresh.n
    +"；当成\"名表不查镜像表\"中 "+AG.wNoMirror.h+"/"+AG.wNoMirror.n
    +(AG.wNoMirror.n?"":"（分母 0：本带没有名表分支的样本，见缺样本清单）")
    +"（正解 "+AG.chainHit+"/"+AG.chainN+"）");
  out.push("  readBuffer 刷新站覆盖：源码三个站"
    +REFRESH_SITES.map((x)=>"第 "+x.line+" 行="+x.name).join("、")
    +"；本带按分支归属走到 "+REFRESH_SITES.map((x)=>x.name+" "+(AG.branch.get(x.br)||0)+" 笔").join("、")
    +"（分支归属＝rules() 从读前现场算；逐站行号由写入站窗独立核）");
  out.push("  这一格的内容最后由谁写（$2007 写在 io 带内，换 bank 拷贝在带外）："
    +Array.from(AG.lastWriter.entries()).sort((x,y)=>x[0]-y[0]).map((x)=>WT_TXT[x[0]]+" "+x[1]+" 笔").join("　"));
  out.push("  第二写手：mmc3.js 的 reloadChr 把 CHR ROM 整块拷进 ppu.vramMem，本带执行 "+AG.reloadChr
    +" 次；它的触发口是 $8000/$8001（实测写 "+AG.bankWrite
    +" 次），不在 io 带 [$2000,$4017] 里＝add20 那张 io 分类账看不见这个写手");
  out.push("  我按读前现场算的读回值＝机器实读 "+AG.pred.h+"/"+AG.pred.n
    +"；我算的 fetch 值＝机器读后 readBuffer "+AG.fetchRule.h+"/"+S.rd7);
  out.push("");
  out.push("[③ 依赖集] 分支分布（这一格从哪一片显存取）：");
  for(const e of Array.from(AG.branch.entries()).sort((x,y)=>y[1]-x[1]))
    out.push("  "+e[0]+"  "+e[1]+"/"+S.rd7);
  if(!AG.branch.get(BR_PAL)) missing.push(R.tag+" ▸ 分支 调色板区（0/"+S.rd7
    +"）：这条分支本带没走到，它的掩码＋openBus 高位规则在这里没有样本（错法对照的分母也是 0）");
  if(!AG.branch.get(BR_NT)) missing.push(R.tag+" ▸ 分支 名表／图案表（0/"+S.rd7
    +"）：本带 $2007 读没有一笔落在 $2000-$3EFF，镜像表这一格在本件里只是源码事实，没有动态样本");
  for(const site of REFRESH_SITES) if(!AG.branch.get(site.br)) missing.push(R.tag+" ▸ readBuffer 刷新站「"
    +site.name+"」（video.js 第 "+site.line+" 行／分支 "+site.br+"，全带 0 样本）：本带没走到这一支，"
    +"「顺带刷下一格」只在走过的分支上验过");
  out.push("  v 的推进：非渲染行步进 (addrInc===1?32:1) 逐笔成立 "+AG.vStepOk+"/"+AG.vStepN
    +"；渲染行内的 $2007 读 "+AG.renderLine+" 笔（另一支走 _incX/_incY）");
  if(!AG.renderLine) missing.push(R.tag+" ▸ 渲染行内读 $2007（0/"+S.rd7
    +"）：_incV 的另一条分支（渲染期内 _incX/_incY）本带无样本，v 的完整推进规则没验全");
  out.push("  读 CHR 区时源码会调 mmap.latchAccess(a) 共 "+AG.latchCalls
    +" 次，但本卡 mmc3.js 的 latchAccess 是空函数（守卫已钉）＝参照实现在这里什么都不做，锁存副作用在参照机上无法验证");
  out.push("  CHR 区的 $2007 写 "+AG.chrWrite+" 笔（canWriteChr 恒 false）：真的改动显存 "+AG.chrWriteChanged+" 格");
  out.push("  镜像模式 mirrorType 分布："+Array.from(AG.mirrorType.entries()).map((x)=>x[0]+"→"+x[1]+"笔").join("　"));
  out.push("  扫描线分布："+Array.from(AG.lineBucket.entries()).map((x)=>x[0]+" "+x[1]+"笔").join("　"));
  out.push("  显存写手：两个写手各管一片——$2007 写在 io 带内（只碰 ≥$2000），换 bank 拷贝在 io 带外"
    +"（8 个 0x400 块恰好只覆盖 0..$1FFF）；影子只维护 ≥$2000 且只在写后比对：写后比对 "+AG.shadowCmp
    +" 次／无写跳过 "+AG.shadowSkip+" 次，首岔第 "+(AG.shadowBadFrame>=0?AG.shadowBadFrame:"—")
    +" 帧（差异格 "+(AG.shadowBadAddr>=0?$4(AG.shadowBadAddr):"—")+"），带末差异 "+R.shadowTail+" 格");
  if(AG.wPalette.n===0) out.push("  错法\"不分调色板支\"的分母 0——见缺样本清单");
  else out.push("  错法\"不分调色板支（仍按读前缓冲预测）\"在调色板样本上中 "+AG.wPalette.h+"/"+AG.wPalette.n);
  out.push("  样本（读前现场→本笔顺带 fetch→读后缓冲）：");
  for(const s of AG.samples) out.push(s);
  out.push("");}
/* 两盘同形检查：$2007 这组的读如果两盘逐笔一样，就不许把它当成"两盘独立性"的证人 */
{ const sg=RUNS.map((R)=>$8(R.S.sig)), same=sg.every((x)=>x===sg[0]);
  out.push("[两盘同形检查] 各盘 $2007 读的逐笔签名 "+RUNS.map((R,i)=>R.tag+" "+$8(R.S.sig)).join("　")
    +"；"+(same?"全部相同＝这一组读在两盘上逐笔同形（都落在两盘输入分岔之前的开场段），"
      +"本件这 "+RUNS[0].S.rd7+" 笔不构成两盘独立性的证人，两盘差异要由 add20 那条 io 事件流断言去照"
      :"各不相同＝两盘各有一本账"));
  out.push("");}
out.push("[① 刷新时机·写入站归属窗] 另起一台新鲜机器、跑前 "+RBW+" 帧、装实例级 setter"
  +"（这台机器慢约 5 倍：ppu 一装访问器就掉进 dictionary mode，所以只配短窗，不配全带）。"
  +"窗长怎么来的：--rb-window "+RBW0+" 与\"最后一笔 $2007 读在第 "+LASTREAD+" 帧\"取大、再由 --rb-cap "
  +RBCAP+" 兜底＝"+RBW+"；窗必须盖住最后一笔读，否则窗外那些读的写入站没归属");
WINS.forEach((Wi,i)=>{ const AG=Wi.AG,S=Wi.S;
  out.push("  ── 带 "+Wi.tag+"　窗内 $2007 读 "+S.rd7+" 笔／readBuffer 写入 "+AG.rbN+" 次");
  for(const e of Array.from(AG.rbSite.entries()).sort((x,y)=>x[0]-y[0]))
    out.push("    第 "+e[0]+" 行  "+e[1]+" 次　该行源码："+SRC_LINE(e[0]).slice(0,74));
  out.push("    调用栈里找不到 video.js 帧的写入 "+AG.rbOther+" 次（要的就是 0）");
  out.push("    同轨迹核验：窗内逐笔签名 "+$8(S.sig)+"（"+S.rd7+" 笔）＝全带那趟前 "+RBW+" 帧的签名 "
    +$8(RUNS[i].S.sigAt[RBW-1])+"（"+RUNS[i].S.rd7At[RBW-1]+" 笔）＝两趟是同一条轨迹，窗里的证人才能给全带说话");
  out.push("    覆盖：窗内 "+S.rd7+" 笔／全带 "+RUNS[i].S.rd7+" 笔（第一笔在第 "+RUNS[i].S.rd7First
    +" 帧，最后一笔在第 "+RUNS[i].S.rd7Last+" 帧）");});
out.push("");
out.push("[缺样本清单]（共 "+missing.length+" 条：这些分支/取值本带没走到，关于它们的任何\"已证\"都不成立）");
if(!missing.length) out.push("  （无）");
for(const s of missing) out.push("  · "+s);
out.push("");
out.push("[断言]");
for(const a of A) out.push("  "+(a.ok?"PASS":"FAIL")+"  "+a.msg);
out.push("");
out.push(bad.length?("本件 FAIL："+bad.length+" 条断言红"):
  "本件 PASS：刷新时机（这笔读顺带刷进下一格）在两盘带上逐笔成立，链条闭合、三种错法与反向陷阱大面积不中、"
  +"readBuffer 在全带检查点上没人偷写且窗内每一次写入都落在 readData 体内、显存两个写手各管一片且影子零分岔；"
  +"还缺的分支样本已列在清单里。");
process.stderr.write("[耗时] 全带 "+RUNS.map((r)=>r.tag+" "+r.secs+"s").join(" / ")
  +"　写入站窗（"+RBW+" 帧×"+TAPES.length+" 盘，装 setter 那趟）"
  +WINS.map((r)=>" "+r.secs+"s").join("／")+"\n");
const TXT=out.join("\n")+"\n";
const BADFMT=TXT.match(/\$\$|undefined|NaN|\[object/g);
if(BADFMT){ process.stdout.write(TXT+"格式自检 FAIL：读数里出现 "+BADFMT.slice(0,6).join(",")+"\n"); process.exit(2); }
process.stdout.write(TXT);
process.exit(bad.length?1:0);
