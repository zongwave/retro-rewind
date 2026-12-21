"use strict";
/* P5b156 汇总 v2（标签勘正＋K4 算术门）：JSR 站到达/相邻跳落/返回址到达 的逻辑窗与相邻性对账。
 * 判据：
 *  L0 带齐＋frames/boots 与 expect 相符；
 *  L1 famhead.n == famAdj.match + ΣfamAdj.other（工具内已 throw，这里复算）；
 *  L2 jsr-post 两站逐带：n ＝ winHist 和；win≠1 的到达单列为别名到达；
 *  L3 相邻恒等：match == ΣjsrExec 中下一跳即族头者（match 已按 prev 计）；登记 JSR 站到达(match+未跳落)；
 *  L4 famhead 的 sigHist 键必须都在 famMid 装载签名∪当帧可达映射内——只登记，最严断言＝sigHist 键数≤mapSigs 键数＋同带 boot 期映射。
 * 用法：node p156_summarize.js <dir> <out.json> */
const fs=require("fs"),path=require("path");
const dir=process.argv[2],OUT=process.argv[3];
if(!dir||!OUT) throw new Error("用法 p156_summarize.js <dir> <out.json>");
const BANDS=(process.env.BANDS||"boss,over,pause,play1").split(",");
const expect={play1:[60000,1],l12:[100000,3],advL4:[60000,1],boss:[60000,2],fuzzL:[20000,1],menu:[17000,1],pause:[3600,1],over:[20300,1],script:[3600,1]};
const per={};
for(const b of BANDS){ const f=path.join(dir,"p156_"+b+".jsonl");
  if(!fs.existsSync(f)) throw new Error("缺带件 "+f);
  const lines=fs.readFileSync(f,"utf8").trim().split("\n");
  const t=JSON.parse(lines[lines.length-1]);
  if(t.t!=="tail"||t.band!==b) throw new Error("tail 错位 "+f);
  if(t.frames!==expect[b][0]||t.boots!==expect[b][1]) throw new Error("L0 frames/boots 不符 "+b);
  const fh=t.famEntry.perPh["famhead_entry_ph$bdfb"]||{n:0,winHist:{},sigHist:{},prevHist:{}};
  const on=Object.values(t.famAdj.other).reduce((a,b2)=>a+b2,0);
  if(fh.n!==t.famAdj.match+on) throw new Error("L1 复算失败 "+b);
  const posts={};
  for(const k of ["jsr_bdfb_post_ph$b085","jsr_bdfb_post_ph$a344"]){
    const e=t.famEntry.perPh[k]||{n:0,winHist:{},prevHist:{},sigHist:{}};
    const ws=Object.values(e.winHist).reduce((a,b2)=>a+b2,0);
    if(ws!==e.n) throw new Error("L2 winHist≠n "+b+" "+k);
    posts[k]={n:e.n,winHist:e.winHist,sigHist:e.sigHist,prevHist:e.prevHist,aliasW2:Object.entries(e.winHist).filter(([w])=>w!=="1").map(([w,n])=>w+":"+n)};
    /* K4a 内容钉：post 到达当刻签名必须 prg[1]===5（$A000 窗装的必是 bank5 ⇒ 到达字节＝bank5 字节，别名排除到内容级） */
    for(const sig of Object.keys(e.sigHist||{})){ if(String(sig).split(",")[1]!=="5") throw new Error("K4a post 签名 slot1≠5 "+b+" "+k+" "+sig); }
    const ssum=Object.values(e.sigHist||{}).reduce((a,z)=>a+z,0); if(ssum!==e.n) throw new Error("K4a sigHist≠n "+b+" "+k);
    /* K4b prev 白名单：$a344 只认族尾 RTS 链（ph$be5d）；$b085 另认 ph$b076＝BCS $b085 旁路（静态 bank5 $b076: B0 0D，见 md） */
    const allow=k.endsWith("b085")?{"ph$be5d":1,"ph$b076":1}:{"ph$be5d":1};
    for(const pk of Object.keys(e.prevHist)) if(!allow[pk]) throw new Error("K4b 未知 prev "+b+" "+k+" "+pk);
  }
  const jsrSites={};
  for(const [k,e] of Object.entries(t.jsrExec.perPh)){
    const ws=Object.values(e.winHist).reduce((a,b2)=>a+b2,0);
    if(ws!==e.n) throw new Error("L3 jsrExec winHist≠n "+b+" "+k);
    /* L3b JSR 站到达：窗必须只有 1、签名 prg[1] 必须 5（bank5 挂 $A000 才有 ph$a341/$b082 这组字节的到达） */
    if(Object.keys(e.winHist).some(w=>w!=="1")) throw new Error("L3b jsrSite 窗≠1 "+b+" "+k);
    for(const sig of Object.keys(e.sigHist)){ if(String(sig).split(",")[1]!=="5") throw new Error("L3b jsrSite 签名 slot1≠5 "+b+" "+k+" "+sig); }
    jsrSites[k]={n:e.n,winHist:e.winHist,sigHist:e.sigHist,prevHist:e.prevHist};
  }
  /* K4c 算术：post$b085.n == jsrSite$b082.n + BCS旁路(prev ph$b076)；post$a344.n == jsrSite$a341.n；be5d 腿分别等于各自 JSR 站到达 */
  const js=(kk)=>((t.jsrExec.perPh[kk]||{n:0}).n); const jp=(kk)=>((t.famEntry.perPh[kk]||{n:0,prevHist:{}}));
  const p85=jp("jsr_bdfb_post_ph$b085"), p44=jp("jsr_bdfb_post_ph$a344");
  const byp85=p85.prevHist["ph$b076"]||0;
  if(p85.n!==js("jsrsite_ph$b082")+byp85) throw new Error("K4c b085 算术 "+b);
  if((p85.prevHist["ph$be5d"]||0)!==js("jsrsite_ph$b082")) throw new Error("K4c b085 be5d 腿 "+b);
  if(p44.n!==js("jsrsite_ph$a341")||(p44.prevHist["ph$be5d"]||0)!==js("jsrsite_ph$a341")) throw new Error("K4c a344 算术 "+b);
  per[b]={bypassBCS:byp85,frames:t.frames,boots:t.boots,
    famhead:{n:fh.n,winHist:fh.winHist,sigHist:fh.sigHist,prevHist:fh.prevHist},
    famAdj:{match:t.famAdj.match,other:t.famAdj.other},posts,jsrSites,
    famMidSigs:t.famMid.mapSigs,jsrRosterLog:t.jsrRosterLog};
}
const doc={schema:"dd2-jsr-attr/v1",generatedBy:"tools/p156_summarize.js",bands:BANDS,perBand:per,
  claims:{
    K1:"famhead 到达＝相邻跳落(match，上一条到达＝JSR 站)+非相邻(other) 之和：逐带工具内 throw＋本件复算",
    K2:"JSR 站到达＝onEnd pc∈{ph$a341,ph$b082}（该到达＝JSR 指令即将执行的前一条结束）；winHist 记逻辑窗，sig 记当刻 mmc3.prg",
    K3:"jsr-post 到达＝physOf(pc)∈{ph$a344,ph$b085}（v2 标签勘正：原件把 post $a344 误标 $a341＝JSR 站本身，地址一直监控的是 $a344）；winHist/sigHist/prevHist 三口径；sigHist 断言 prg[1]===5 ⇒ 到达字节＝bank5 字节，别名排除到内容级",
    K4:"差值归因（本批主发现）：ph$b085 有两条静态入边——族尾 RTS@ph$be5d 的 JSR 返回（prev ph$be5d）与 bank5 $b076: B0 0D＝BCS $b085 的旁路直达（prev ph$b076；静态读法＝LDA $12;CMP #$02;BCS 在 A≥2 时跳过 JSR $BDFB）；恒等 post$b085.n＝jsrSite$b082.n＋旁路笔数、post$a344.n＝jsrSite$a341.n 逐带 throw。⇒ p155 jsr-post 和（boss 128／over 47）含旁路笔，不是族调用数；族调用数＝ΣjsrSite＝match",
    K4scope:"BCS 旁路＝静态解码＋prev 邻接＋计数恒等合证；A≥2 的语义（$12 比较含义）是静态读法，本批不测 $12 的动态语义",
    scope:"match 是相邻性判据（两条相邻 onEnd 到达），不是中断不可入的证明：NMI 若插在 JSR 站与族头之间会落进 other；本件只把差值归到具名类别，不改 p155 的观测数"}};
fs.writeFileSync(OUT,JSON.stringify(doc,null,1)+"\n");
console.log("SUMMARIZE PASS ->",OUT);
for(const b of BANDS){ const p=per[b];
  console.log(b,"famhead="+p.famhead.n,"match="+p.famAdj.match,"other="+JSON.stringify(p.famAdj.other),
    "jsr站="+JSON.stringify(Object.fromEntries(Object.entries(p.jsrSites).map(([k,e])=>[k,e.n+"@w"+Object.keys(e.winHist).join("/")]))),
    "posts="+JSON.stringify(Object.fromEntries(Object.entries(p.posts).map(([k,e])=>[k.replace("jsr_bdfb_post_",""),e.n+"|alias="+JSON.stringify(e.aliasW2)])))); }
