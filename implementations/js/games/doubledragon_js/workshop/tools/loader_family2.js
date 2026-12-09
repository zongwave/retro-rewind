"use strict";
/* P5b21 装载站家族「选择条件」分析器（离带；只读 jsonl，不碰机器）。
 * 三个预测层各自独立，每层都同时给「覆盖率／反例／未闭合」，不拿上层的正确替下层背书：
 *   [L0] 量具自证：事件计数、57 条分支站覆盖、家族入口的 caller 归属是否落在静态候选集内
 *   [L1] 家族级：tick 入口四条件合取 → script_cmd_8236 是否被调用
 *   [L2] 成员内部门：cmd/neg/flag 的支路预测 + gate/switch/clrgate/partner 的臂预测
 *        （臂模型逐条来自反汇编，地址写在注释里；预测的是「本调用内该写哪个常数」）
 * 用法: node tools/loader_family2.js /tmp/lf.jsonl
 *      node tools/loader_family2.js --base 基线.jsonl --iv 干预.jsonl   （L3 定点干预对照）*/
const fs=require("fs");
const argv=process.argv.slice(2);
const load=(p)=>fs.readFileSync(p,"utf8").trim().split("\n").filter(Boolean).map((l)=>JSON.parse(l));
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HEX=(v)=>"$"+(v===null?"-":v.toString(16));
const p2=(v)=>String(v).padStart(2," ");
const pct=(a,b)=>b?(" "+a+"/"+b+"="+(100*a/b).toFixed(1)+"%"):"";

/* ── 家族静态清单（采集器同源，写死在这里做交叉核对）──────────────────────────── */
/* partner_load_a22b 的静态 JSR 站点＝操作数为 log $a22b 的全部 13 站（同窗 1＋跨窗 12）。
 * MMC3 把 $8000/$A000 各自独立换 bank ⇒ 跨窗站点落到哪个副本取决于当时映射，只能动态裁决；
 * 这里保留静态候选集做**子集校验**：动态观测到的 caller 若不在候选集内，静态 recon 就有漏。*/
const PARTNER_SITES=["ph$a334","ph$87c6","ph$880a","ph$883f","ph$8874","ph$88a4","ph$8906","ph$8939",
  "ph$8973","ph$89ad","ph$89e7","ph$96e6","ph$97d2"];
const OBJGATE_SITES=["ph$86c4","ph$86e7","ph$870a","ph$872d","ph$8750"];

/* ── 门阶梯漏斗（slot_state_tick_806e 的 7 条分支，反汇编 ph$1006e-$100c6）─────── */
const LADDER=[["ph$10072","bpl→退出","$43,X bit7=0 ⇒ 整条脚本家族不跑"],
  ["ph$10078","beq→退出","$43,X 低 7 位==#$27(39) ⇒ 排除"],
  ["ph$1008c","beq→跳过","$4A,X&$40==0 ⇒ 不清 $0369,X（不清零距离影子）"],
  ["ph$1009a","bne→退出","$4A,X&$4 != 0 ⇒ 抑制位"],
  ["ph$1009e","bmi→家族","$4A,X bit7 != 0 ⇒ 走 jsr $8236/$846f/$82ed 支路"],
  ["ph$100a4","bne→他路","$3C,X&$2 != 0 ⇒ 走 jsr $c00c 支路"],
  ["ph$100a9","bpl→他路","$0369,X bit7==0 ⇒ 走 jsr $c00c 支路"]];

/* ── [L1] 四条件合取（全部取 tick **入口**现场，不用判定时刻现场——判定时刻现场会把
 *      「$85ab 在调用内改了 $4A,X」这种真实机制读成平凡正确）─────────────────── */
const condNames=["C1 $43,X bit7 置位","C2 $43,X 低7位 != 39","C3 $4A,X&$4 == 0","C4 $4A,X bit7 置位"];
const conds=(t)=>[!!(t.v43&0x80),(t.v43&0x7f)!==0x27,!(t.v4a&0x04),!!(t.v4a&0x80)];
const predictFam=(t)=>conds(t).every(Boolean);

/* ── [L2] 成员内部门与臂（逐条对应反汇编址）─────────────────────────────────────── */
/* script_state_gate_8279：k=$3C,X&$3
 *   k==0 → ph$102a4：$0361,X bit7==0 → 退出；($0361,X&$7f)==1 → 退出；否则 sta $0316,X←0（距离清零）
 *   k==2 → ph$1029e：lda #$6c/sta $43,X（写 108）→ ph$102b6 角度取反 eor #$80
 *   其余 → ph$10283：$00BF,X==#$f → 跳到 ph$102b6（只翻角度）；($0361,X&$7f)==1 → 退出；
 *                    ($4A,X&$40)==0 → 退出；否则 lda #$1a/sta $43,X（写 26）→ 翻角度 */
function gateArm(E){ const k=E.v3c&3;
  if(k===0) return ((E.v361&0x80)===0)?"none":(((E.v361&0x7f)===1)?"none":"clearDist");
  if(k===2) return "w$6c+flip";
  if(E.vbf===0x0f) return "flip";
  if((E.v361&0x7f)===1) return "none";
  if((E.v4a&0x40)===0) return "none";
  return "w$1a+flip"; }
/* script_state_switch_8318：
 *  ph$10318 $0422==5 且 $0359,X==#$0a 且 $3C,X&1 且 $D1<2 → jmp ph$1039f（clrgate）
 *  ph$10332 ($0361,X&$7f)==5 → ph$10395（jsr $89b3，不写 $43）
 *  ph$1033b $3C,X&$2 != 0 → ph$10368 三值轮换机（$6a→$6b／$6b→$65／其余→$6a）
 *  ph$10341 v=$00BD,X&$7f：3→jsr $8aac/jmp $835c（不写）；7→ph$10399 清 $041e,X；
 *      6→ph$1039f（$4A,X&$40 ? 25 : 27）；1→写 39；其余 $4A,X&$40 ? 25 : 18 */
function switchArm(E){
  if(E.v422===5&&E.v359===0x0a&&(E.v3c&1)!==0&&E.vd1<2) return "clrgate:w$"+((E.v4a&0x40)?"19":"1b");
  if((E.v361&0x7f)===5) return "tail9b3";
  if((E.v3c&2)!==0){ const c=E.v43&0x7f;
    return "rot:"+HEX(c===0x6a?0x6b:(c===0x6b?0x65:0x6a)); }
  /* 勘误（本批）：阶梯判别字节是 $0361,X 不是 $00BD,X——早先按 ph$10340 反汇编错位，
   * 把 ph$10341 的 lda $0361,X 读成了 lda $bd,X。逐条见 evidence 附录 [X1]。 */
  const v=E.v361&0x7f;
  if(v===3) return "jsr$8aac(不写$43)";
  if(v===7) return "clrctr";
  if(v===6) return "clrgate:w$"+((E.v4a&0x40)?"19":"1b");
  if(v===1) return "w$27";
  return (E.v4a&0x40)?"w$19":"w$12"; }
/* partner_load_a22b：ph$0a280 cmp #$12 → C=0（<）留在 26，否则 ph$0a286 改写 108。
 * 比较对象是 ph$0a27d lda $00bf,Y 的读数＝装载站层观察值（不用 X 索引的 vbf，槽号是 Y）。*/
function partnerArm(bfY){ return bfY<0x12?"w$1a":"w$1a→w$6c"; }

/* 勘误（本批）：本层原先把「成员代号」与「例程名」当成同一把钥匙（own2member 的键是例程名，
 * 取值处却传进 l.m="switch" 这种代号），于是 [L2b] 的 keys 全空、整段静默输出 0 行。
 * 现在两把钥匙分开写：MEM2NM 由代号查例程名，NM2MEM 由例程名查代号（W.own 是例程名）。 */
const MEM2NM={gate:"script_state_gate_8279",switch:"script_state_switch_8318",
clrgate:"script_clear_ctr_gated_839f",clrctr:"script_clear_ctr_8399",
tail9b3:"script_tail_jsr89b3_8395",partner:"partner_load_a22b"};
const NM2MEM=Object.fromEntries(Object.entries(MEM2NM).map(([a,b])=>[b,a]));
const own2member=NM2MEM;

function analyze(L,tagLabel){
  L.sort((a,b)=>a.s-b.s);
  const by=(t)=>L.filter((l)=>l.t===t);
  const E=by("E"), B=by("B"), D=by("D"), W=by("W");
  const cnt={}; for(const l of L) cnt[l.t]=(cnt[l.t]||0)+1;
  console.log("== ["+tagLabel+"] 事件计数="+JSON.stringify(cnt)
    +" 帧跨度="+(by("frame")[0]||{}).f+"…"+(by("frame").slice(-1)[0]||{}).f);
  /* ── [L0] ───────────────────────────────────────────────────────────────── */
  console.log("\n── [L0] 量具自证 ──");
  const dbad=D.filter((l)=>l.cls==="strong"&&!l.ok);
  console.log("  D 装载站：执行="+D.length+" 强证据="+D.filter((l)=>l.cls==="strong").length
    +" 弱="+D.filter((l)=>l.cls==="weak").length+" **强证据自检失配="+dbad.length+"**（预测器本身错了才算，须 0）");
  if(dbad.length) console.log("    失配样本="+JSON.stringify(dbad.slice(0,3)));
  const bs=new Map(); for(const b of B) bs.set(b.ph,(bs.get(b.ph)||0)+1);
  const taken=new Map(); for(const b of B) if(b.tk) taken.set(b.ph,(taken.get(b.ph)||0)+1);
  console.log("  B 分支站点：出现="+bs.size+" 个（家族 spans 内静态 57 条）；"
    +"带内零执行的站点数="+(57-bs.size)+"（负面证据，不是量具缺陷）");
  const ec={}; for(const e of E) ec[e.m]=(ec[e.m]||0)+1;
  console.log("  E 家族入口计数="+JSON.stringify(ec));
  for(const [nm,sites] of [["partner",PARTNER_SITES],["objgate",OBJGATE_SITES]]){
    const cs=new Set(E.filter((e)=>e.m===nm).map((e)=>e.c0?e.c0.ph:null));
    const bad=[...cs].filter((x)=>x&&!sites.includes(x));
    console.log("  "+nm+" 动态 caller="+cs.size+" 种；不在静态候选("
      +sites.length+" 站)内的="+bad.length+(bad.length?" **"+JSON.stringify(bad)+"**":"")
      +"；未归属 caller="+[...cs].filter((x)=>!x).length); }
  /* ── [L0e] W 写入面普查：按「例程名＋写指令起点」列全带计数，并标出**不在本批家族内**的站
   * W 层挂的是总线，不受家族 spans 限制 ⇒ 这一节答的是「参数数组 $43..$49 与 $0316..$031c
   * 在本带分别被谁写」，用来对照「装载站家族」是否就是参数的全部来源。
   * RMW 口径（机器事实）：编译核把 inc/dec/asl/lsr/rol/ror 展开成「读→写回原值→写回结果」
   * 两次 bus.write（见 gen/dd2.prg.gen.js 里 LSR $0316,x 的展开），故这类站**每次执行产两条 W**；
   * 语义写入次数＝事件数/2，且第一条恒 vpre==v。分析层按 (f,ip,addr) 分组折叠。 */
  console.log("\n── [L0e] W 写入面普查（总线口径，家族内外一起列）──");
  const RMWMN=new Set(["inc","dec","asl","lsr","rol","ror"]);
  const collapse=(arr)=>{ const g=new Map();
    for(const w of arr){ const k=(w.f||0)+"|"+(w.ip||w.after)+"|"+w.addr;
      const a=g.get(k)||[]; a.push(w); g.set(k,a); }
    const out=[]; for(const a of g.values()){ const rmw=RMWMN.has(((a[0].txt||"").split(" ")[0]));
      out.push(rmw?a[a.length-1]:a[0]); } return out; };
  const groups={};
  for(const w of W){ const rng=(w.addr>=0x43&&w.addr<=0x49)?"sel$43..$49"
      :((w.addr>=0x0316&&w.addr<=0x031c)?"dist$0316..$031c":(w.addr>=0x030f&&w.addr<=0x0315?"ang$030f..$0315":null));
    if(!rng) continue; const k=rng+" | "+(w.own||"(未反解)")+" "+(w.ip||"?")+" "+(w.txt||"");
    groups[k]=groups[k]||[]; groups[k].push(w); }
  for(const k of Object.keys(groups).sort()){ const a=groups[k];
    const fam=own2member[(a[0].own||"")]?"[家族内]":"[家族外]";
    console.log("    "+fam+" "+k+" 事件="+a.length+" 语义写入="+collapse(a).length); }
  /* ── [L1] 家族选择 ───────────────────────────────────────────────────────── */
  console.log("\n── [L1] 家族选择：tick 入口四条件合取 → script_cmd_8236 是否被调用 ──");
  const tick=E.filter((e)=>e.m==="tick");
  const cmdTk=new Set(E.filter((e)=>e.m==="cmd").map((e)=>e.tk));
  const negTk=new Set(E.filter((e)=>e.m==="neg").map((e)=>e.tk));
  let tp=0,fp=0,fn=0,tn=0; const fps=[],fns=[];
  /* 勘误（本批）：原先把「派发样本里条件成立」与「非派发样本里条件成立」挤进同一个 covN，
   * 于是「覆盖率」既不是敏感性也不是特异性。改成分桶各算一次，并另给「只用这一条条件
   * 当预测器」的 TP/FP/FN——这才是相关性→条件性之间需要的那一步。 */
  const yesN=[0,0,0,0],yesHit=[0,0,0,0],noN=[0,0,0,0],noHit=[0,0,0,0],sTp=[0,0,0,0],sFp=[0,0,0,0],sFn=[0,0,0,0];
  const cell=new Map();   // (低7位, X) → [走家族, 不走]
  for(const t of tick){ const cs=conds(t), p=cs.every(Boolean), o=cmdTk.has(t.tk);
    for(let i=0;i<4;i++){ if(o){ yesN[i]++; if(cs[i]) yesHit[i]++; } else { noN[i]++; if(cs[i]) noHit[i]++; }
      if(cs[i]&&o) sTp[i]++; else if(cs[i]&&!o) sFp[i]++; else if(!cs[i]&&o) sFn[i]++; }
    if(p&&o)tp++; else if(p&&!o){fp++; if(fps.length<6)fps.push({tk:t.tk,f:t.f,X:t.X,v43:t.v43,v4a:t.v4a});}
    else if(!p&&o){fn++; if(fns.length<6)fns.push({tk:t.tk,f:t.f,X:t.X,v43:t.v43,v4a:t.v4a});}
    else tn++;
    const k=(t.v43&0x7f)+"|"+t.X, c=cell.get(k)||[0,0]; c[o?0:1]++; cell.set(k,c); }
  console.log("  tick 调用="+tick.length+" 预测走家族="+(tp+fp)+" 实际走家族="+(tp+fn));
  console.log("  TP="+tp+" TN="+tn+" **误报="+fp+" 漏报="+fn+"**"+(fp+fns.length?"  反例样本=":"")
    +(fps.length?JSON.stringify(fps):"")+(fns.length?JSON.stringify(fns):""));
  for(let i=0;i<4;i++){
    console.log("    "+condNames[i]+"：派发样本内成立"+pct(yesHit[i],yesN[i])
      +" 非派发样本内成立"+pct(noHit[i],noN[i])
      +" ⇒ 单独用它当预测器 TP="+sTp[i]+" 误报="+sFp[i]+" 漏报="+sFn[i]); }
  console.log("  第二观测路径（分支层，与字段层独立）：bmi@ph$1009e taken="
    +(taken.get("ph$1009e")||0)+"  not="+((bs.get("ph$1009e")||0)-(taken.get("ph$1009e")||0))
    +"；到站次数="+(bs.get("ph$1009e")||0));
  console.log("  门阶梯漏斗（到站次数／其中 taken）：");
  for(const [ph,txt,note] of LADDER) console.log("    "+ph+" "+txt+" = "
    +p2(bs.get(ph)||0)+"／"+p2(taken.get(ph)||0)+"   "+note);
  const both=[...cell.entries()].filter(([,c])=>c[0]>0&&c[1]>0);
  console.log("  同（$43 低7位, X）格子里**既走过又没走过**家族的="+both.length+" 个"
    +"（>0 ⇒ 四条件之外还有变量参与，或该格样本里 $4A,X 不同）"
    +(both.length?"  例="+JSON.stringify(both.slice(0,5)):""));
  const negT=tick.filter((t)=>negTk.has(t.tk)).length;
  console.log("  走家族(=cmd 入口)的 tick 里同时进入 script_neg_delta_82ed 的="+negT
    +"／"+(tp+fn)+"（$4A,X bit7 一支会同时跑 cmd 与 neg 两条 jsr）");
  /* ── [L2a] cmd 的两支与 neg→flag ─────────────────────────────────────────── */
  console.log("\n── [L2a] 家族成员入口的内部支路（判定现场 vs 分支实际 taken）──");
  const bsites=[["beq","ph$10268","script_cmd_8236","$19==0 → 进 script_state_gate_8279",
      (b)=>b.v19===0],
    ["beq","ph$1026c","script_cmd_8236","$19==1 → 进 script_swap_delta_82c2",(b)=>b.v19===1],
    ["bcc","ph$102df","script_swap_delta_82c2","$2C:$2B < $2A:$29（无符号）→ 进 gate",
      (b)=>((b.z2b|(b.z2c<<8))>>>0)<((b.z29|(b.z2a<<8))>>>0)],
    ["bpl","ph$10307","script_neg_delta_82ed","最后一次 SBC 的高字节 $30 bit7==0 → 进 flagset",
      (b)=>(b.z30&0x80)===0],
    ["bpl","ph$102f0","script_neg_delta_82ed","$0325,X bit7==0 → 直接 RTS（负态门）",
      (b)=>(b.v325&0x80)===0],
    ["bcc","ph$10315","script_flagset_jsr_830a","mode_gate_8507 的 C=0 → 进 switch（**未建模**）",null]];
  for(const [mn,ph,nm,note,fn] of bsites){
    const rows=B.filter((b)=>b.ph===ph); if(!rows.length){console.log("    "+ph+" "+mn+" 带内零执行");continue;}
    let ok=0,n=rows.length,bad=[];
    for(const b of rows){ if(fn===null) continue; const p=fn(b); if(!!b.tk===p) ok++; else if(bad.length<4)
      bad.push({f:b.f,X:b.x,v19:b.v19,v325:b.v325,z29:b.z29,z2a:b.z2a,z2b:b.z2b,z2c:b.z2c,z30:b.z30,tk:b.tk}); }
    console.log("    "+ph+" "+mn+" "+note+"：到站="+n+" taken="+rows.filter((b)=>b.tk).length
      +(fn===null?"  ⇒ 本批不产预测（mode_gate_8507 的进位语义未取）"
        :" 预测命中="+pct(ok,n).trim()+(bad.length?" **反例="+JSON.stringify(bad)+"**":" 反例=0"))); }
  /* ── [L2b] 臂预测：每个 W 归到「序号最近的前一个、且例程名与 W.own 相同」的 E ──────
   * 勘误（本批）：原先归到「最近一次任意家族入口」，而家族成员互相嵌套（cmd 里 jsr gate、
   * switch 的臂里 jsr $89b3），gate 的写入会被记到 cmd 那次调用上；再叠上一行残留的
   * l.m0 死代码 ⇒ 整段输出为空。现在按**例程名**二分归属，缺口的 W 单独计数。 */
  const eByNm=new Map();
  for(const l of L){ if(l.t!=="E"||!NM2MEM[l.nm]) continue;
    const a=eByNm.get(l.nm)||[]; a.push(l); eByNm.set(l.nm,a); }
  const callW=new Map(); const keys=new Map(); const unattrW=[];
  for(const w of W){ if(!w.own||!eByNm.has(w.own)) continue;
    const a=eByNm.get(w.own); let lo=0,hi=a.length-1,best=-1;
    while(lo<=hi){ const mid=(lo+hi)>>1; if(a[mid].s<w.s){best=mid;lo=mid+1;} else hi=mid-1; }
    if(best<0){ unattrW.push(w); continue; }
    const en=a[best], key=w.own+"#"+en.s;
    if(!callW.has(key)){ callW.set(key,[]); keys.set(key,en); }
    callW.get(key).push(w); }
  const sel43=(arr)=>arr.filter((w)=>w.addr>=0x43&&w.addr<=0x49)
    .map((w)=>({v:w.v,ip:w.ip,txt:w.txt,slot:w.slot,pre:w.vpre,s:w.s}));
  const stat={}; const callTot={}; const callNoW={}; const wNoCall={};
  for(const l of E){ const mm=NM2MEM[l.nm]; if(!mm) continue;
    callTot[mm]=(callTot[mm]||0)+1;
    if(!callW.has(l.nm+"#"+l.s)) callNoW[mm]=(callNoW[mm]||0)+1; }
  for(const w of unattrW){ const mm=w.own||"(无own)"; wNoCall[mm]=(wNoCall[mm]||0)+1; }
  /* 覆盖面：不能只统计「有写入的调用」——「预测会写、实际什么都没写」也是反例，
   * 只遍历有 W 的 key 会把它静默吞掉。所以：① switch 按**调用窗口**（到下一次 switch 入口）
   * 收整棵子树的写入（它的臂会 jmp/jsr 进 clrgate/clrctr/tail9b3，写入落在被调例程里）；
   * ② 其余成员仍按例程名归属，但零写入的调用也进统计。 */
  const describe=(own,entry)=>{ const s43=own.filter((w)=>w.addr>=0x43&&w.addr<=0x49);
    const clr=own.filter((w)=>w.addr===0x0316+(entry.X||0)&&w.v===0);
    const flip=own.filter((w)=>w.addr===0x030f+(entry.X||0));
    const ctr=own.filter((w)=>w.addr>=0x041e&&w.addr<=0x0425&&w.v===0);
    const parts=[]; if(s43.length) parts.push("w$"+s43[s43.length-1].v.toString(16));
    if(clr.length) parts.push("clearDist"); if(ctr.length) parts.push("clearCtr");
    if(flip.length) parts.push("flip"); return parts.join("+")||"none"; };
  const swE=E.filter((l)=>l.m==="switch");
  const stat2={};
  for(let i=0;i<swE.length;i++){ const entry=swE[i];
    const hi=(i+1<swE.length)?swE[i+1].s:Infinity;
    /* 自身写入手（按例程名归属，不受窗口串槽影响）*/
    const selfW=callW.get(entry.nm+"#"+entry.s)||[];
    const pred=switchArm(entry);
    const callee=/^(clrctr|clrgate:)/.test(pred)?"clrctr|clrgate":(/^tail9b3/.test(pred)?"tail9b3":
      (/^jsr\$8aac/.test(pred)?"(jsr $8aac 后 jmp，不写)":null));
    const selfPred=callee?("(自身不写，交给 "+callee+")"):pred;
    const selfObs=describe(selfW,entry);
    const kk="switch(自身写入) 预测="+selfPred+" | 实际="+selfObs; stat[kk]=(stat[kk]||0)+1;
    /* 臂→被调成员：窗口内出现了哪个成员入口 */
    const inWin=E.filter((l)=>l.s>entry.s&&l.s<hi&&["clrctr","clrgate","tail9b3","gate","partner"].includes(l.m));
    const seen=[...new Set(inWin.map((l)=>l.m))].sort().join(",")||"(无)";
    const predC=callee||"(无被调)";
    const kk2="switch(臂→窗口内成员入口) 预测臂="+pred+" 预测被调="+predC+" | 实际="+seen;
    stat2[kk2]=(stat2[kk2]||0)+1; }
  for(const [k,entry] of keys){ if(entry.m==="switch") continue; const own=callW.get(k)||[];
    let pred;
    if(entry.m==="gate") pred=gateArm(entry);
    else if(entry.m==="switch") pred=switchArm(entry);
    else if(entry.m==="partner") pred="(见 L2c)";
    else if(entry.m==="clrgate") pred="clrgate:w$"+((entry.v4a&0x40)?"19":"1b");
    else if(entry.m==="clrctr") pred="clearCtr";
    else pred="(不计)";
    const s43=sel43(own); let obs;
    if(entry.m==="gate"){ const clr=own.filter((w)=>w.addr===0x0316+entry.X&&w.v===0);
      const flip=own.filter((w)=>w.addr===0x030f+entry.X);
      obs=(s43.length?"w$"+s43[s43.length-1].v.toString(16):"")+(clr.length?"+clearDist":"")+(flip.length?"+flip":"");
      obs=obs?obs.replace(/^\+/,""):"none"; }
    else if(entry.m==="switch"){ const ctr=own.filter((w)=>w.addr===0x041e+entry.X&&w.v===0);
      obs=(s43.length?"w$"+s43[s43.length-1].v.toString(16):"")+(ctr.length?"+clearCtr":""); obs=obs||"none"; }
    else if(entry.m==="clrgate"){ obs=s43.length?"w$"+s43[s43.length-1].v.toString(16):"none"; }
    else if(entry.m==="clrctr"){ const ctr=own.filter((w)=>w.addr===0x041e+entry.X&&w.v===0);
      obs=ctr.length?"clearCtr":"none"; }
    else if(entry.m==="partner"){ obs=s43.map((x)=>"w$"+x.v.toString(16)).join("→")||"none"; }
    else obs="(不计)";
    const kk=entry.m+" 预测="+pred+" | 实际="+obs; stat[kk]=(stat[kk]||0)+1; }
  console.log("\n── [L2b] 臂预测 vs 本调用内实际写入（key=成员 预测／观测 多重集）──");
  console.log("  按例程名归属：家族入口调用总数="+JSON.stringify(callTot)
    +" 其中「本次调用内零写入」="+JSON.stringify(callNoW)
    +"（零写入是臂模型的合法结果，如不写 $43 的臂；不是归属缺口）"
    +"；找不到所属调用的 W="+JSON.stringify(wNoCall)+"（须 0，否则写手环有未归属）");
  for(const k of Object.keys(stat).sort()) console.log("    "+k+"  ×"+stat[k]);
  console.log("  臂→被调成员（窗口=到下一次 switch 入口；窗口内其它槽的成员入口也算进来，故只作臂形状的第二观测路径，不作归属）：");
  for(const k of Object.keys(stat2).sort()) console.log("    "+k+"  ×"+stat2[k]);
  /* ── [L2c] partner 的 cmp #$12：比较对象取装载站层 ph$a27d lda $00bf,Y 的读数 ─────
   * 勘误（本批）：原先在整条 L 里 find 一条 s>入口 的 D，既没截到本次调用内，
   * 又因下面的 obs 取整条数组而恒空 ⇒ 整段 0 行。现在按「下一次 partner 入口」截断窗口。 */
  console.log("\n── [L2c] partner_load_a22b 的 cmp #$12（26 vs 108）──");
  const pE=eByNm.get("partner_load_a22b")||[];
  let pn=0,pok=0,pbad=[]; const dn={}; const cmpBad={};
  for(let i=0;i<pE.length;i++){ const e=pE[i], hiS=(i+1<pE.length)?pE[i+1].s:Infinity;
    const ws=(callW.get(e.nm+"#"+e.s)||[]).filter((w)=>w.addr>=0x43&&w.addr<=0x49);
    const ds=D.filter((x)=>x.ph==="ph$a27d"&&x.s>e.s&&x.s<hiS);
    dn[ds.length+" 条 $00bf,Y 读场（本调用有 $43 写入="+(ws.length>0)+"）"]
      =(dn[ds.length+" 条 $00bf,Y 读场（本调用有 $43 写入="+(ws.length>0)+"）"]||0)+1;
    if(!ws.length) continue;
    const last=ds.length?ds[ds.length-1]:null;
    pn++; const obs=ws.map((x)=>x.v.toString(16)).join("→");
    const pred=last?partnerArm(last.pred):"(无读场)";
    if((pred==="w$1a"&&obs==="1a")||(pred==="w$1a→w$6c"&&obs==="1a→6c")) pok++;
    else { cmpBad[pred+" | 实际="+obs]=(cmpBad[pred+" | 实际="+obs]||0)+1;
      if(pbad.length<5) pbad.push({f:e.f,Y:e.xr,bfY:last?last.pred:null,pred,obs}); } }
  console.log("  每个 partner 调用内的 ph$a27d 读场分布="+JSON.stringify(dn));
  console.log("  partner 入口门（ph$0a22b lda $044a,X / ph$0a22e bpl 退）：");
  { let g=0,gbad=[];
    for(const e of pE){ const pre=(e.v44a&0x80)===0;
      const b=B.filter((x)=>x.ph==="ph$a22e"&&x.f===e.f);
      const bb=b.filter((x)=>x.x===e.xr).slice(-1)[0]||b[0];
      if(!bb) continue; g++;
      const obsExit=!!bb.tk; if(obsExit!==pre&&gbad.length<5)
        gbad.push({f:e.f,X:e.xr,v44a:e.v44a,tk:bb.tk}); }
    console.log("    字段层（入口 $044A,X bit7）与分支层（bpl taken）对拍="+g+" 例"
      +(gbad.length?" **反例="+JSON.stringify(gbad)+"**":" 反例=0")
      +"；带内 partner 调用="+pE.length+"，其中入口即退="
      +pE.filter((e)=>(e.v44a&0x80)===0).length+"（入口即退＝第二道门与写站都不会执行）"); }
  console.log("\n── [L2e] obj_gate_cond_a329 → partner 的进入门（两判；静态 ph$0a329-$0a337）──");
  { const oE=E.filter((e)=>e.m==="objgate");
    let n1=0,bad1=[],n2=0,bad2=[],call=0,callObs=0;
    const partnerFromA334=E.filter((e)=>e.m==="partner"&&e.c0&&e.c0.ph==="ph$a334").length;
    for(const e of oE){
      const bs=B.filter((x)=>x.f===e.f&&(x.ph==="ph$a32c"||x.ph==="ph$a332")&&x.x===e.xr);
      const b1=bs.filter((x)=>x.ph==="ph$a32c")[0], b2=bs.filter((x)=>x.ph==="ph$a332")[0];
      if(b1){ n1++; if(!!b1.tk!==((e.v44a&0x80)===0)&&bad1.length<5) bad1.push({f:e.f,X:e.xr,v44a:e.v44a,tk:b1.tk}); }
      if(b2){ n2++; if(!!b2.tk!==(((e.v44a&0x7f)>=4))&&bad2.length<5) bad2.push({f:e.f,X:e.xr,v44a:e.v44a,tk:b2.tk}); }
      if(((e.v44a&0x80)!==0)&&((e.v44a&0x7f)<4)) call++; }
    console.log("    objgate 入口="+oE.length+" 第一判(bit7)可对拍="+n1+(bad1.length?" **反例="+JSON.stringify(bad1)+"**":" 反例=0")
      +" 第二判(<4)可对拍="+n2+(bad2.length?" **反例="+JSON.stringify(bad2)+"**":" 反例=0"));
    console.log("    两判预测会 jsr $a22b 的="+call+"；实际由 ph$a334 进入 partner 的="+partnerFromA334
      +"（差值＝两判之后还有第三道门 ph$0a23a lda $a28a,Y/beq 退，本层不建模）"); }
  console.log("  有 $43 写入的 partner 调用="+pn+" 预测命中="+pct(pok,pn).trim()
    +(pbad.length?" **反例分布="+JSON.stringify(cmpBad)+" 样本="+JSON.stringify(pbad)+"**":" 反例=0"));
  /* ── [L2d] 装载站层：写值 vs 紧邻其前的最近一条强装载站 ───────────────────────── */
  console.log("\n── [L2d] 写手站的常数装载（D→W 紧邻配对，直落臂天然可表达）──");
  const Dstrong=D.filter((d)=>d.cls==="strong");
  let dp=0, lastD=null;
  const wSites={};
  for(const w of W){ if(w.addr<0x43||w.addr>0x49) continue;
    if(!w.own||!own2member[w.own]) continue;
    while(dp<Dstrong.length&&Dstrong[dp].s<w.s){ lastD=Dstrong[dp]; dp++; }
    const k=w.own+" "+w.ip+" "+w.txt; const o=wSites[k]||(wSites[k]={n:0,vals:{},src:{},gap:{}});
    o.n++; o.vals[w.v.toString(16)]=(o.vals[w.v.toString(16)]||0)+1;
    /* 勘误（本批）：原先取窗口内**最早**的强 D，于是把判定用的 lda $4a,X 当成了
     * sta $43,X@ph$10364 的装载站；真装载站是紧邻它前一条 lda #$12@ph$10362。
     * 现在取序号最近的强 D，并把 gap（seq 差）分布一起报出来，窗口大小不靠拍脑袋。 */
    const kk=lastD?(lastD.ph+" "+lastD.txt+" → #"+(lastD.pred===null?"?":lastD.pred.toString(16))):"(本写事件之前无任何强装载站)";
    o.src[kk]=(o.src[kk]||0)+1;
    const g=lastD?(w.s-lastD.s):-1; o.gap[g]=(o.gap[g]||0)+1; }
  for(const k of Object.keys(wSites).sort()) console.log("    "+k+" 写"+wSites[k].n+" 次 值="
    +JSON.stringify(wSites[k].vals)+" 装载站="
    +JSON.stringify(Object.entries(wSites[k].src).map(([a,b])=>a+"×"+b))
    +" seq间隔="+JSON.stringify(wSites[k].gap));
}
function ivCompare(basePath,ivPath){
  const B0=load(basePath), V0=load(ivPath);
  const ivs=V0.filter((l)=>l.t==="IV");
  console.log("== [L3] 定点干预对照（基线="+basePath+" 干预="+ivPath+"）");
  if(ivs.length!==1){ console.log("  IV 事件数="+ivs.length+"（须恰好 1，否则干预没落地或落多次）"); return; }
  const iv=ivs[0]; const V=V0.filter((l)=>l.t!=="IV");
  console.log("  干预事件="+JSON.stringify(iv)+"（写在成员 "+iv.member+" 入口、决策之前）"
    +"；比较时摘掉 s（IV 自己占一个序号）与 iv（现场标记）两类字段");
  /* ① 前缀逐行相同：干预之前的每一个事件必须与基线一字不差（量具不扰动的最强形式）*/
  /* IV 事件自己占一个 seq ⇒ 它之后的每一行 s 都整体 +1。比较时把 s 摘掉，
   * 否则「假手术全带不同 3 万多行」这种假结论就是这么来的（本批实测踩过）。 */
  const cA=(l)=>{ if(l===undefined||l===null) return "∅(此侧少一行)";
    const o={}; for(const k of Object.keys(l)) if(k!=="s"&&k!=="iv") o[k]=l[k];
    return JSON.stringify(o); };   // iv：干预现场那一行多打的标记，非机器状态
  const bPre=B0.filter((l)=>l.s<iv.s), vPre=V.filter((l)=>l.s<iv.s);
  let pbad=0; for(let k=0;k<Math.max(bPre.length,vPre.length);k++)
    if(cA(bPre[k])!==cA(vPre[k])){ if(pbad<3)
      console.log("    前缀第 "+k+" 行不同：基线="+JSON.stringify(bPre[k])+"\n                    干预="
        +JSON.stringify(vPre[k])); pbad++; }
  console.log("  ① 干预前前缀比较="+bPre.length+" 行 不同="+pbad+"（须 0）");
  const sham=(iv.pre===iv.post);
  let allbad=0; for(let k=0;k<Math.max(B0.length,V.length);k++)
    if(cA(B0[k])!==cA(V[k])) allbad++;
  console.log("  ② 全带逐行比较 行数 基线="+B0.length+" 干预="+V.length+" 不同="+(allbad)+" 行"+(sham
    ?" ⇒ **假手术**（写入值与原值相同）：此行必须为 0，否则量具本身扰动机器"
    :"（真干预：允许从干预帧起分叉）"));
  /* ③ 模型再预测：拿被干预后的现场重跑 L1 的四条件合取——真干预下仍然全对，
   *    才说明「变量改了行为就跟着模型变」，而不只是「基线上恰好拟合」。 */
  const tk=V.filter((l)=>l.t==="E"&&l.m==="tick");
  const cmdTk=new Set(V.filter((l)=>l.t==="E"&&l.m==="cmd").map((l)=>l.tk));
  let tp=0,fp=0,fn=0,tn=0;
  for(const t of tk){ const p=conds(t).every(Boolean), o=cmdTk.has(t.tk);
    if(p&&o)tp++; else if(p&&!o)fp++; else if(!p&&o)fn++; else tn++; }
  console.log("  ③ 干预带上 L1 再预测：tick="+tk.length+" TP="+tp+" TN="+tn+" **误报="+fp+" 漏报="+fn+"**");
  /* ④ 目标槽：基线 vs 干预的家族入口序列 */
  const W=60, f0=iv.f;
  const ser=(arr,slotFilter)=>arr.filter((l)=>l.t==="E"&&l.f>=f0&&l.f<f0+W&&l.m!=="scroll"
    &&slotFilter(l)).map((l)=>l.f+":"+l.m+":"+l.X).join(" ");
  console.log("  ④ 目标槽 s"+iv.X+" 在 ["+f0+","+(f0+W)+") 家族入口\n      基线="
    +(ser(B0,(l)=>l.X===iv.X)||"(空)")+"\n      干预="+(ser(V,(l)=>l.X===iv.X)||"(空)"));
  /* ⑤ 单变量性：只在**干预帧本身**比其它槽的入口快照（P5b10 规范：比干预之后的现场，
   * 且逐字段而不只是计数）。窗口不能开大——本例删掉的是目标槽的整条脚本派发，
   * 目标槽的位置/动画从此不再更新，几个帧之后全机状态必然分叉，那属合法次生效应。 */
  const KEYS=["v43","v4a","v3c","v316","v30f","v325","v361","v359","v369"];
  const othF=(arr,f)=>arr.filter((l)=>l.t==="E"&&l.f===f&&l.X!==iv.X&&l.m!=="scroll")
    .map((l)=>[l.f,l.m,l.X,...KEYS.map((k)=>l[k])].join("|"));
  const ob0=othF(B0,f0), ov0=othF(V,f0); let odbad=0;
  for(let k=0;k<Math.max(ob0.length,ov0.length);k++) if(ob0[k]!==ov0[k]){ if(odbad<4)
    console.log("      干预帧其它槽第 "+k+" 项不同：\n        基线="+ob0[k]+"\n        干预="+ov0[k]); odbad++; }
  console.log("  ⑤ 干预帧 f"+f0+" 上其它槽（"+ob0.length+" 项入口快照逐字段）不同="+odbad
    +"（>0 ⇒ 该帧已有牵连，必须逐条解释才能归因于单变量）");
  /* 其它槽**连续**保持一致的帧数：给「次生效应多久到达」一个量 */
  let keep=0; for(let f=f0+1;f<f0+W;f++){ if(othF(B0,f).join("#")===othF(V,f).join("#")) keep++; else break; }
  console.log("     干预之后其它槽入口快照继续逐字段一致="+keep+" 帧（其后分叉属次生效应）");
  console.log("  ⑥ 首个分叉帧（按 E 事件 (帧,成员,槽) 多重集）="+
    (()=>{ const key=(a)=>{ const c={}; for(const l of a) if(l.t==="E") c[l.f+" "+l.m+" "+l.X]=(c[l.f+" "+l.m+" "+l.X]||0)+1; return c; };
      const cb=key(B0), cv=key(V); const fs=new Set([...Object.keys(cb),...Object.keys(cv)].map((k)=>+k.split(" ")[0]));
      /* 勘误（本批）：ks 原先只取**基线**的键 ⇒ 只在干预侧出现的事件（正向干预造出来的
       * cmd 入口正是这一类）永远看不见，「首个分叉帧」会被推到别的差异上去。取两侧并集。 */
      for(const f of [...fs].sort((a,b)=>a-b)) { const ks=new Set([...Object.keys(cb),...Object.keys(cv)]
          .filter((k)=>+k.split(" ")[0]===f));
        for(const k of ks) if((cb[k]||0)!==(cv[k]||0)) return f+" 处 "+k+" 基线×"+(cb[k]||0)+" 干预×"+(cv[k]||0); }
      return "无分叉"; })());
}
if(argv.includes("--base")&&argv.includes("--iv")) ivCompare(arg("--base"),arg("--iv"));
else { const f=argv[0]||"/tmp/lf.jsonl"; analyze(load(f),f); }
