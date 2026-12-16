"use strict";
/* P5b120 remap 触发面取证（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *   implementations/rust/** 与 specs/gamediff／idiom／tapes／已发表 tools 零改动零 stage）
 *
 * 问：`mode_state_remap_89b3`（ph$109b3）在带内到底跑不跑？若不跑，链上哪一环断？
 *
 * ★控制流勘正（对本工具初稿，也针对 idiom/entities.js script_state_switch_8318 的 doc 措辞）：
 *   $8318 体内不是「四条件全成立才细判」。逐字节：
 *     $8318 LDA $0422 / $831B CMP #$05 / $831D BNE $8332
 *     $831F LDA $0359,X / $8322 CMP #$0A / $8324 BNE $8332
 *     $8326 LDA $3C,X  / $8328 AND #$01 / $832A BEQ $8332
 *     $832C LDA $D1    / $832E CMP #$02 / $8330 BCC $839F
 *     $8332 LDA $0361,X / $8335 AND #$7F / $8337 CMP #$05 / $8339 BEQ $8395（→JSR $89B3）
 *   ⇒ $8332 细判是**公共落点**（三条 BNE/BEQ 都跳它）；上面那一段只是**旁路**：
 *     仅当 mode==5 ∧ $0359,x==$0A ∧ $3C,x&1 ∧ $D1<2 时改道 $839F（不过细判）。
 *   ⇒ 触发 $89B3 = 进入 $8318 ∧ 未被 $8330 改道 ∧ ($0361,x&$7F)==5。
 *   idiom doc「$0422==5∧$0359,x==$0A∧$3C,x&1 且 $D1≥2 才细判」把旁路写成了合取门（本批只登记，不改 idiom）。
 *   另：$0359,x←$1A、$0361,x←$1C 由 ph$102e0 写（$82E3/$82E8），即 P5b117 记录块字段。
 *
 * 手法（承 P5b114/P5b10 口径）：只挂 `cpu.compiled[ph]` 包装计数＋**决策前**现读 RAM/标志，不改任何状态；
 *   分支走向取该分支指令执行前的 cpu.c/cpu.n/cpu.z（前一条 CMP/LDA 已置标志，与 core branch() 同判据），
 *   $D1 一律取站点读数不用帧末（P5b114 §④-4）。观测面 $0359/$0361/$3C/$D1/$0422 全在代码段外 ⇒ bus.mem 可信（P5b118）。
 *   计数/值域全量累计（不受 cap 影响，cap 只限样本数组）；输出后由三条恒等式自校验：
 *   C1 |L6| == |L5 中 mode==5 ∧ st==$0A ∧ bit0|
 *   C2 |L7| == |L5| − |L6 中 c==0（$D1<2 改道）|
 *   C3 |L8 JSR$89B3| == |L7 中 z==1| == |L9 体入口|
 *   C4 |L8| == |L5 现算 pred_jsr 求和|（独立预测 vs 观测）
 *   任一断裂 ⇒ identities_fail 非空，本批不出结论。
 *
 * 用法: node tools/p120_remap_trigger.js --tape=tapes/tape_play1.json --from=0 --frames=6000
 *        [--mode=passthrough|idle] [--out=文件] [--cap=400]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const h8=n=>(n&0xff).toString(16).padStart(2,"0");
const CAP=parseInt(arg("cap","400"),10);
const SCOPE=arg("scope","window");
if(["window","wide"].indexOf(SCOPE)<0) throw new Error("bad --scope");
// 正对照（定点干预·探针专用）：--force361=hh 在每次 L5 体首把 $0361,x 写成 hh，
//   用来证明本量具有牙（预测器/挂钩不是恒零）并首次看到 remap 体的写入。★干预带≠带内行为，
//   预测 pred_* 一律按写入**前**的现场算，C4 因此不空转；写入次数计入 forced_writes。
const FORCE361=arg("force361",null);
const FORCE=FORCE361===null?null:parseInt(FORCE361,16);
if(FORCE!==null&&!(FORCE>=0&&FORCE<=255)) throw new Error("bad --force361");
//   scope=window（缺省，窄口径）：只在 $8332 的 LDA $0361,x 之前写入、决策一出口（$8395 或 $833b）立刻还原
//     ⇒ 干预窗口＝细判这一次取数，写入不外溢到后续读点（$8341 等仍读原值）；
//   scope=wide：体首写入不还原（本批首轮用的口径，实测全局发散：L5 由 12 涨到 722 ⇒ 只能当"有牙"证人，
//     不能当单变量读数，已被窄口径取代，见 ledger §5）。
const CNT={},TOT={},HIST={};
const INC=k=>CNT[k]=(CNT[k]||0)+1;
const T=k=>TOT[k]=(TOT[k]||0)+1;
const bump=(g,k)=>{const o=HIST[g]=HIST[g]||{};o[k]=(o[k]||0)+1;};
const rows={L2:[],L3:[],L4:[],L5:[],L6:[],L7:[],L8:[],L9:[]};
const push=(a,o)=>{ if(a.length<CAP) a.push(o); };
const sortedHist=g=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>(parseInt(a,16)||0)-(parseInt(b,16)||0)||0).reduce((m,k)=>(m[k]=o[k],m),{});};
let cpu,ram,CUR=0,SEQ=0;
const NOHIT=[];
function hook(ph,key,cb){const orig=cpu.compiled[ph]; if(!orig){NOHIT.push("0x"+ph.toString(16));return;}
  cpu.compiled[ph]=(c)=>{INC(key);SEQ++; if(cb)cb(); return orig(c);};}
let lastL9=null,pending=null;
function hookAll(){
  hook(0x100c3,"L1_80c3_jsr_82ed",()=>{T("L1");});
  hook(0x102f0,"L2_82f0_bpl_82ec",()=>{                       // $0325,x 非负→改道 RTS
    T("L2");const x=cpu.x,v=ram[0x0325+x],taken=cpu.n===0;bump("L2_v",h8(v));
    if(taken){T("L2_rts");bump("L2_rts_v",h8(v));}
    push(rows.L2,{f:CUR,seq:SEQ,x,v:h8(v),taken});});
  hook(0x10307,"L3_8307_bpl_830a",()=>{                       // 高字节差 $30 为负→$8309 RTS
    T("L3");const hi=ram[0x30],cont=cpu.n===0;bump("L3_hi",h8(hi));
    if(!cont){T("L3_rts");bump("L3_rts_hi",h8(hi));}
    push(rows.L3,{f:CUR,seq:SEQ,hi:h8(hi),cont});});
  hook(0x10315,"L4_8315_bcc_8318",()=>{                       // JSR $8507 后判；c==1→$8317 RTS
    T("L4");const c=cpu.c;bump("L4_c",String(c));
    if(c)T("L4_rts");
    push(rows.L4,{f:CUR,seq:SEQ,x:cpu.x,c});});
  hook(0x10318,"L5_8318_entry",()=>{                          // 体首：决策前现场＋独立预测
    T("L5");const x=cpu.x,mode=ram[0x0422],st=ram[0x0359+x],c3c=ram[0x3c+x],d1=ram[0xd1],s361=ram[0x0361+x];
    bump("L5_mode",h8(mode));bump("L5_st",h8(st));bump("L5_s361",h8(s361));bump("L5_s361_and7f",h8(s361&0x7f));
    const three=(mode===5&&st===0x0a&&!!(c3c&1));
    const pred_divert=three&&d1<2, pred_fine=!pred_divert, pred_jsr=pred_fine&&((s361&0x7f)===5);
    if(three)T("L5_three"); if(pred_divert)T("L5_pred_divert"); if(pred_fine)T("L5_pred_fine"); if(pred_jsr)T("L5_pred_jsr");
    if(FORCE!==null&&SCOPE==="wide"&&ram[0x0361+x]!==FORCE){ ram[0x0361+x]=FORCE; T("forced_writes"); bump("forced_from",h8(s361)); }
    push(rows.L5,{f:CUR,seq:SEQ,x,mode:h8(mode),st:h8(st),c3c:h8(c3c),d1:h8(d1),s361:h8(s361),
      three,pred_divert,pred_fine,pred_jsr});});
  hook(0x10330,"L6_8330_bcc_839f",()=>{                       // 只可能从三条件成立处到此
    T("L6");const x=cpu.x,d1=ram[0xd1],c=cpu.c;bump("L6_d1",h8(d1));
    if(!c)T("L6_divert");
    push(rows.L6,{f:CUR,seq:SEQ,x,d1:h8(d1),divert:c===0});});
  hook(0x10332,"N0_8332_lda_0361",()=>{                  // 细判取数指令前：窄口径干预写＋登记还原
    if(FORCE===null||SCOPE!=="window") return;
    const x=cpu.x,orig=ram[0x0361+x];
    if(orig===FORCE) return;
    ram[0x0361+x]=FORCE; T("forced_writes"); bump("forced_from",h8(orig));
    pending={x,orig};});
  const restore=()=>{ if(!pending) return;
    if(ram[0x0361+pending.x]===FORCE) T("forced_restores"); else T("forced_body_touched");
    ram[0x0361+pending.x]=pending.orig; pending=null;};
  hook(0x1033b,"M0_8339_not_taken_restore",restore);      // 未命中支：立刻还原
  hook(0x10339,"L7_8339_beq_8395",()=>{                       // 细判现场
    T("L7");const x=cpu.x,s361=ram[0x0361+x],taken=cpu.z===1;bump("L7_and7f",h8(s361&0x7f));
    if(taken)T("L7_taken");
    push(rows.L7,{f:CUR,seq:SEQ,x,s361:h8(s361),and7f:h8(s361&0x7f),to_8395:taken});});
  hook(0x10395,"L8_8395_jsr_89b3",()=>{                       // 全 ROM 唯一 JSR $89B3 站点
    T("L8");const x=cpu.x,mode=ram[0x0422],st=ram[0x0359+x],s361=ram[0x0361+x];
    bump("L8_mode",h8(mode));bump("L8_st",h8(st));bump("L8_s361_and7f",h8(s361&0x7f));
    push(rows.L8,{f:CUR,seq:SEQ,x,mode:h8(mode),st:h8(st),s361:h8(s361)});
    restore();});                                            // JSR 之前还原（体内不读 $0361,x，见 ledger §5）
  hook(0x109b3,"L9_89b3_body_entry",()=>{                     // remap 体：入口现算
    T("L9");const x=cpu.x,mode=ram[0x0422],pre=ram[0x0359+x];
    bump("L9_mode",h8(mode));bump("L9_pre",h8(pre));
    lastL9={f:CUR,seq:SEQ,x,mode:h8(mode),pre:h8(pre)};
    push(rows.L9,lastL9);});
  hook(0x10398,"A0_8398_after_jsr",()=>{                      // JSR 返回处记 post
    T("A0");const x=cpu.x,post=ram[0x0359+x];if(!lastL9)return;
    bump("L9_post",h8(post));
    if(lastL9.pre!==h8(post))T("L9_changed");
    lastL9.post=h8(post);lastL9.changed=lastL9.pre!==h8(post);lastL9=null;});
}
let m;
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem; cpu=m.cpu; hookAll(); }
boot();
const TAPE=arg("tape","tapes/tape_play1.json");
const tape_sha=crypto.createHash("sha256").update(fs.readFileSync(TAPE)).digest("hex");
const doc=JSON.parse(fs.readFileSync(TAPE,"utf8"));
const frames=doc.frames||[], pokes=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])), resets=new Set(doc.resets||[]);
const F0=parseInt(arg("from","0"),10), N=parseInt(arg("frames","6000"),10), MODE=arg("mode","passthrough");
const stDomain=[],st1516=[],st1d=[];
for(let f=0;f<F0+N;f++){
  if(resets.has(f)) boot();
  CUR=f;
  m.setButtons(1,(f>=F0&&MODE==="idle")?0:(frames[f]|0)); m.frame();
  if(pokes.has(f)) for(const [a,v] of pokes.get(f)) ram[a]=v;
  if(f>=F0) for(let s=0;s<7;s++){ const v=ram[0x0359+s];
    (stDomain[s]=stDomain[s]||{})[v]=(stDomain[s][v]||0)+1;
    if(v===0x15||v===0x16) st1516.push({f,s,v:h8(v)});
    if(v===0x1d) st1d.push({f,s}); }
}
const t=k=>TOT[k]||0;
const ID={
  C1_l6_eq_l5three:[t("L6"),t("L5_three")],
  C2_l7_eq_l5_minus_divert:[t("L7"),t("L5")-t("L6_divert")],
  C3_jsr_l7taken_body:[t("L8"),t("L7_taken"),t("L9"),t("A0")],
  C4_jsr_eq_pred:[t("L8"),t("L5_pred_jsr")],
};
const FAIL=Object.entries(ID).filter(([,v])=>new Set(v.map(String)).size!==1).map(([k])=>k);
const OUT={schema:"dd2-p5b120-remap-trigger/v1",tape:TAPE,tape_sha,from:F0,frames:N,mode:MODE,
  forced_361:FORCE===null?null:h8(FORCE),forced_scope:FORCE===null?null:SCOPE,
  forced_writes:TOT.forced_writes||0,forced_restores:TOT.forced_restores||0,
  forced_body_touched:TOT.forced_body_touched||0,forced_from_hist:HIST.forced_from||{},
  totals:TOT,counts:CNT,hooks_no_hit:NOHIT,
  hists:{L2_v:sortedHist("L2_v"),L2_rts_v:sortedHist("L2_rts_v"),L3_hi:sortedHist("L3_hi"),L3_rts_hi:sortedHist("L3_rts_hi"),
    L4_c:HIST.L4_c,L5_mode:sortedHist("L5_mode"),L5_st:sortedHist("L5_st"),L5_s361_and7f:sortedHist("L5_s361_and7f"),
    L6_d1:sortedHist("L6_d1"),L7_and7f:sortedHist("L7_and7f"),L8_mode:sortedHist("L8_mode"),L8_st:sortedHist("L8_st"),
    L9_mode:sortedHist("L9_mode"),L9_pre:sortedHist("L9_pre"),L9_post:sortedHist("L9_post")},
  identities:ID,identities_fail:FAIL,cap:CAP,
  frameend_st7_domain:stDomain.map((o,s)=>"s"+s+" "+Object.keys(o).sort((a,b)=>a-b).map(k=>h8(+k)+":"+o[k]).join(" ")),
  frameend_st_1516:st1516.length,frameend_st_1d:st1d.length,
  samples:{L2:rows.L2.slice(0,25),L3:rows.L3.slice(0,15),L4:rows.L4.slice(0,15),L5:rows.L5.slice(0,25),
    L6:rows.L6.slice(0,25),L7:rows.L7.slice(0,25),L8:rows.L8.slice(0,25),L9:rows.L9.slice(0,25)}};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(OUT));
console.log(JSON.stringify({tape:TAPE,tape_sha:tape_sha.slice(0,16),from:F0,frames:N,mode:MODE,
  forced_361:OUT.forced_361,forced_writes:OUT.forced_writes,L9_pre:OUT.hists.L9_pre,L9_post:OUT.hists.L9_post,
  no_hit:NOHIT,totals:TOT,identities:ID,identities_fail:FAIL,
  L5_s361_and7f:OUT.hists.L5_s361_and7f,L5_mode:OUT.hists.L5_mode,L5_st:OUT.hists.L5_st,
  L6_d1:OUT.hists.L6_d1,L7_and7f:OUT.hists.L7_and7f,L8_mode:OUT.hists.L8_mode,
  L9_mode:OUT.hists.L9_mode,L9_pre:OUT.hists.L9_pre,L9_post:OUT.hists.L9_post,
  L2_rts_v:OUT.hists.L2_rts_v,L3_rts_hi:OUT.hists.L3_rts_hi,L4_c:HIST.L4_c,
  frameend_st_1516:st1516.length,frameend_st_1d:st1d.length},null,1));
