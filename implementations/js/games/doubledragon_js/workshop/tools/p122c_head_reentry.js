"use strict";
/* P5b122c 诊断量具（P5b122 长带 C2/C7/C11/C12 跑红之后的追因）
 *   起因：六带拉宽后 play_l12 全带（10 万帧）出现 205 笔"细判取数之前没走过体首"的孤儿，
 *   另在 fuzz_long/advL4 各 1 笔细判入边落在静态四站之外（ph$1ec26）。
 *   本量具只用**逐条指令边**（cpu.onEnd；编译模式每条 ROM 指令一次 c.edge()）作真值，
 *   把"体首到底执行了几次"与"L5 挂钩命中了几次"分开数，再对每次细判取数四分类：
 *     both      边侧与挂钩侧都看到"本槽在上一次细判之后走过体首 ph$10318"
 *     bypass    边侧看到、挂钩侧没看到   ⇒ 挂钩被 idiom shell 的 `if(ph===entry) gen(c)` 直调旁路
 *     hookonly  挂钩侧看到、边侧没看到   ⇒ 边侧口径漏（出现即本量具有 bug）
 *     true_orph 两边都没看到             ⇒ 真·第三条入边
 *   顺带：细判入边按"退休指令是不是 rti"归类（NMI/IRQ 抢占会把入边记成 handler 的 rti）。
 *   零规则：不命名 R-MOVE-2/3、不接 Game::tick()、不新增 Rust 事实；只读带子与 ROM。
 * 用法: node tools/p122c_head_reentry.js --tape=tapes/tape_play_l12.json --from=48584 --frames=3300 [--dump=3] [--out=文件]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const POS=process.argv.slice(2).filter(a=>!a.startsWith("--"));
if(POS.length) throw new Error("未识别的位置参数（本工具只收 --k=v）："+POS.join(" "));
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const h2=n=>(n&0xff).toString(16).padStart(2,"0");
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const HEAD=0x8318,FINE=0x8332;
const FINE_IN=["ph$1031d","ph$10324","ph$1032a","ph$10330"];   // 静态四条合法入边（P5b122 §1b）
let ram=null,cpu=null,m=null,CUR=0,boots=0;
const TOT={};const T=k=>TOT[k]=(TOT[k]||0)+1;
const HIST={};const bump=(g,k)=>{const o=HIST[g]=HIST[g]||{};o[k]=(o[k]||0)+1;};
const histSorted=g=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>o[b]-o[a]||a.localeCompare(b)).reduce((m,k)=>(m[k]=o[k],m),{});};
const DC=new Map();
function decOf(ph){ if(ph===null||ph===undefined||ph<0) return null; let d=DC.get(ph);
  if(d===undefined){ d=SS.dec(ph)||null; DC.set(ph,d); } return d; }
/* ── 边侧真值 ─────────────────────────────────────────────────────────────── */
let prevPost=null,prevPh=-1,SEQ=0,HSEQ=0;
const RCAP=512,RING=new Int32Array(RCAP*2); let RP=0,RFILL=0;
function ringSnap(){ const out=[],n=Math.min(RFILL,RCAP);
  for(let k=0;k<n;k++){ const i=((RP-n+k+RCAP)%RCAP)*2; const pc=RING[i],ph=RING[i+1];
    out.push({pc:h4(pc),ph:ph<0?"ram":h5(ph),t:(decOf(ph)||{}).text||null}); } return out; }
const EHEAD=new Array(4096).fill(0),HHEAD=new Array(4096).fill(0);
const ELAST=new Array(4096).fill(0),HLAST=new Array(4096).fill(0);
const CLS={both:0,bypass:0,hookonly:0,true_orph:0};
const DUMPS=[],NDUMP=parseInt(arg("dump","3"),10);
function installEdge(){ const prev=cpu.onEnd;
  cpu.onEnd=function(){ const p=cpu.pc;
    if(prevPost===HEAD){
      if(prevPh===0x10318){ T("head_edge"); bump("head_edge_x",h2(cpu.x)); EHEAD[cpu.x&0xff]=++SEQ; }
      else { T("head_edge_otherph"); bump("head_edge_otherph",prevPh<0?"ram":h5(prevPh)); bump("head_edge_otherph_x",h2(cpu.x)); } }
    else if(prevPost>=0){
      const ph=prevPh, d=decOf(ph);
      if(p===FINE&&ph===0x10332){
        const key=h5(ph);
        const cls=(d&&d.mn==="rti")?"rti":(FINE_IN.indexOf(key)>=0?"body_legit":"body_other");
        T("fine_edge"); bump("fine_predclass",cls); bump("fine_pred",key+"→"+h4(prevPost));
        if(cls==="rti"){ T("fine_pred_rti"); const r=SS.routineAt(ph)||{}; bump("rti_rout",r.name||"?"); }
        if(cls==="body_other"){ T("fine_pred_other"); if(DUMPS.length<NDUMP) DUMPS.push({why:"pred_other",f:CUR,ring:ringSnap()}); }
      }
    }
    RING[RP*2]=p; RING[RP*2+1]=prevPh; RP=(RP+1)%RCAP; if(RFILL<RCAP) RFILL++;
    prevPost=p; prevPh=cpu.physOf(p);
    if(prev) prev(); }; }
/* ── 挂钩侧（与 p122 同口径：替换 cpu.compiled[ph]）───────────────────────── */
/* ★v5f 同款勘正（P5b122 的 205 真因）：cpu.compiled 是跨 Machine 共享的 require 缓存表，
 *   codeConst 普通格不随 boot 重建⇒旧包装滞留，再 boot 再包一层＝嵌套计数。
 *   修法＝幂等挂钩：WeakSet 认自家包装，重挂时重绑到首次抓的干净原件。 */
const MYWRAP=new WeakSet(),CLEANF=new Map();
function wrap(ph,key,cb){ let orig=cpu.compiled[ph];
  if(MYWRAP.has(orig)){ if(!CLEANF.has(ph)) throw new Error("wrap: wrapper without clean memo @"+h5(ph)); orig=CLEANF.get(ph); }
  if(!orig){ T("hook_not_installed_"+key); return false; }
  const w=(c)=>{ T(key); if(cb)cb(c); return orig(c); };
  MYWRAP.add(w); if(!CLEANF.has(ph)) CLEANF.set(ph,orig);
  cpu.compiled[ph]=w; return true; }
function hookAll(){
  wrap(0x10318,"head_hook",(c)=>{ HHEAD[c.x&0xff]=++HSEQ; });
  wrap(0x10330,"l6_hook",null);
  wrap(0x10332,"fine_hook",(c)=>{ const x=c.x&0xff;
    const e=EHEAD[x]>ELAST[x],h=HHEAD[x]>HLAST[x];
    ELAST[x]=EHEAD[x]; HLAST[x]=HHEAD[x];
    const k=(!e&&!h)?"true_orph":(e&&h)?"both":(e&&!h)?"bypass":"hookonly";
    CLS[k]++; T("cls_"+k); bump("cls_x_"+k,h2(x));
    if(k!=="both"&&DUMPS.length<NDUMP) DUMPS.push({why:k,f:CUR,x:h2(x),ehead:EHEAD[x],hhead:HHEAD[x],ring:ringSnap()}); });
  wrap(0x10339,"l7_hook",null); }
/* idiom 入口一览：挂在这些格上的挂钩＝旁路易感点（shell 内部循环对 entry 直调 gen） */
function idiomEntries(){ const out=[];
  for(const mod of (Array.isArray(MODS)?MODS:Object.values(MODS))) for(const rt of (mod.routines||[])){
    const f=cpu.compiled[rt.entryPhys];
    out.push({ph:h5(rt.entryPhys),name:rt.name,fn:f?(f.name||"anon"):"(none)",bypass_prone:!!(f&&f.name==="shell")}); }
  return out; }
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem; cpu=m.cpu; boots++; prevPost=null; prevPh=-1; RP=0; RFILL=0; SEQ=0; HSEQ=0; EHEAD.fill(0);HHEAD.fill(0);ELAST.fill(0);HLAST.fill(0); /* v5e 勘正：boot 不清旧值⇒复位后 ELAST 陈旧吞 e，假 orph */
  if(boots===1) RESULT.idiom=idiomEntries(); hookAll(); installEdge(); }
const resolveTape=t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)]) if(fs.existsSync(c)) return path.resolve(c); throw new Error("找不到 tape："+t);};
const TAPEP=resolveTape(arg("tape","tapes/tape_play1.json"));
const RESULT={schema:"dd2-p5b122c-head-reentry/v1",tape:path.relative(WS,TAPEP),
  srcSha:crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex"),
  from:parseInt(arg("from","0"),10),frames:parseInt(arg("frames","6000"),10),mode:arg("mode","passthrough")};
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
boot();
for(let f=0;f<RESULT.from+RESULT.frames;f++){ if(RESETS.has(f)){ boot(); T("boots"); }
  CUR=f; m.setButtons(1,(f>=RESULT.from&&RESULT.mode==="idle")?0:(FR[f]|0)); m.frame();
  const pk=POKES.has(f)?POKES.get(f):null; if(pk) for(const [a,v] of pk) ram[a]=v; }
RESULT.boots=boots; RESULT.totals=TOT; RESULT.classify=CLS;
RESULT.hist={head_edge_x:histSorted("head_edge_x"),head_edge_otherph:histSorted("head_edge_otherph"),
  head_edge_otherph_x:histSorted("head_edge_otherph_x"),fine_predclass:histSorted("fine_predclass"),
  fine_pred:histSorted("fine_pred"),rti_rout:histSorted("rti_rout"),
  cls_x_bypass:histSorted("cls_x_bypass"),cls_x_true_orph:histSorted("cls_x_true_orph")};
RESULT.hook_vs_edge={head_edge:TOT.head_edge||0,head_hook:TOT.head_hook||0,fine_edge:TOT.fine_edge||0,
  fine_hook:TOT.fine_hook||0,delta_head:(TOT.head_edge||0)-(TOT.head_hook||0)};
RESULT.idiom_shell_entries=(RESULT.idiom||[]).filter(e=>e.bypass_prone).length;
RESULT.idiom_of_interest=(RESULT.idiom||[]).filter(e=>/8318|830a|8395|8399|839f|89b3/.test(e.name)).map(e=>e.name+"@"+e.ph+" fn="+(e.fn));
RESULT.dumps=DUMPS;
const OUTF=arg("out",""); const txt=JSON.stringify(RESULT,null,1);
if(OUTF){ fs.mkdirSync(path.dirname(OUTF),{recursive:true}); fs.writeFileSync(OUTF,txt); }
console.log(JSON.stringify({totals:RESULT.totals,classify:RESULT.classify,hook_vs_edge:RESULT.hook_vs_edge,
  predclass:RESULT.hist.fine_predclass,rti_rout:RESULT.hist.rti_rout,idiom_of_interest:RESULT.idiom_of_interest,
  idiom_shell_entries:RESULT.idiom_shell_entries},null,1));
if(DUMPS.length) console.log("DUMP0 ring tail:",JSON.stringify(DUMPS[0],null,1).slice(0,2600));
