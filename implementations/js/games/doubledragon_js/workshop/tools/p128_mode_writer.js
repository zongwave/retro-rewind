"use strict";
/* P5b128 量具：`$0422`（门的模式格）与 `$0379`（臂的比较基准）的**总线级写观测**——任意寻址都抓得住。
 * 为什么要总线级：P5b127 的"只两读两写"只覆盖**直接寻址形式**；索引形式与间址形式静态排不掉（见 p128_mode_static.js）。
 * 三条腿：①`m.bus.write` 包裹＝每次落入观察格的总线写（RMW 一次执行发两条，天然可见）；
 *        ②反解写指令（在 phys 文件序空间回溯：pc 停在指令后沿，候选须满足 起点+l==pc 且 解出长度==l；
 *          解不出＝NA，NA 必须为 0。跨 phys 窗边界的指令在文件序里不连续 ⇒ 只会落成 NA，不会落成假站点）；
 *        ③读侧对照＝在 ph$10507 门入口挂钩现读 ram[$0422]，与②维护的"当前值"逐笔比——
 *          漏记一次写，这条腿立刻红（不是靠事后统计）。
 * 观测边界（写死在账本）：tape 的 poke 直接改 ram，不经 bus.write ⇒ 不算机器写、不进站点/episode；
 *   但要把 LASTVAL 同步掉并计数（poke_touch_watch），否则③会拿 poke 当漏记报假红。
 * 真窗口口径（承 P5b127 v3-B）：只在 [from,from+frames) 内计数；预热段只推进机器。
 * 用法: node tools/p128_mode_writer.js --tape=... [--from=] [--frames=] [--mode=idle] [--mutate=] [--out=]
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
const MUT=arg("mutate","");
const MUTS=["none","no_rmw_first","skip_absx","value_from_post_only","entry_cross_off","episodes_ignore_boot"];
if(MUT&&!MUTS.includes(MUT)) throw new Error("未知 --mutate="+MUT);
/* 观察格 */
const WATCH=new Map([[0x0422,"$0422"],[0x0379,"$0379"]]);
const GATE_ENT=0x10507;
/* 写指令反解表：md a=绝对，aX/aY=绝对变址，izY=(zp),Y，iz=($zp) 一条间接；len=指令字节数 */
const WOP={0x8d:{mn:"sta",md:"a",len:3},0x8e:{mn:"stx",md:"a",len:3},0x8c:{mn:"sty",md:"a",len:3},
  0x9d:{mn:"sta",md:"aX",len:3,idx:"X"},0x99:{mn:"sta",md:"aY",len:3,idx:"Y"},
  0x9c:{mn:"sty",md:"aX_ud",len:3,idx:"X"},0x9e:{mn:"stx",md:"aX_ud",len:3,idx:"X"},
  0x9b:{mn:"sts",md:"aY_ud",len:3,idx:"Y"},
  0x11:{mn:"sta",md:"izY",len:2,idx:"Y"},0x91:{mn:"sta",md:"izY",len:2,idx:"Y"},
  0x92:{mn:"sta",md:"iz",len:2},0x82:{mn:"stim",md:"imm",len:2},0x80:{mn:"stim",md:"imm",len:2},
  0x0e:{mn:"asl",md:"a",len:3,rmw:1},0x2e:{mn:"rol",md:"a",len:3,rmw:1},
  0x4e:{mn:"lsr",md:"a",len:3,rmw:1},0x6e:{mn:"ror",md:"a",len:3,rmw:1},
  0xee:{mn:"inc",md:"a",len:3,rmw:1},0xce:{mn:"dec",md:"a",len:3,rmw:1},
  0x1e:{mn:"asl",md:"aX",len:3,idx:"X",rmw:1},0x3e:{mn:"rol",md:"aX",len:3,idx:"X",rmw:1},
  0x5e:{mn:"lsr",md:"aX",len:3,idx:"X",rmw:1},0x7e:{mn:"ror",md:"aX",len:3,idx:"X",rmw:1},
  0xfe:{mn:"inc",md:"aX",len:3,idx:"X",rmw:1},0xde:{mn:"dec",md:"aX",len:3,idx:"X",rmw:1}};
function resolve(ip){
  const op=SS.P[ip],c=WOP[op]; if(!c) return null;
  if(c.md==="a") return {ip,txt:c.mn+" $"+h4(SS.P[ip+1]|(SS.P[ip+2]<<8)).slice(1),rmw:!!c.rmw,len:3,
    ea:(SS.P[ip+1]|(SS.P[ip+2]<<8))};
  if(c.md==="aX"||c.md==="aX_ud"||c.md==="aY"||c.md==="aY_ud"){
    const b=SS.P[ip+1]|(SS.P[ip+2]<<8);
    const off=(c.idx==="X"?cpu.x:cpu.y)&0xff;
    return {ip,txt:c.mn+" $"+h4(b).slice(1)+","+c.idx,rmw:!!c.rmw,len:3,ea:(b+off)&0xffff}; }
  if(c.md==="izY"||c.md==="iz"){ const z=SS.P[ip+1]; const b=ram[z]|(ram[(z+1)&0xff]<<8);
    const off=c.md==="izY"?((cpu.y)&0xff):0;
    return {ip,txt:c.mn+" ($"+h2(z)+")"+(c.md==="izY"?",Y":""),rmw:false,len:2,ea:(b+off)&0xffff}; }
  return null;
}
/* 写发生时 pc 已越过指令 ⇒ 在 phys 空间回溯 1..4；要求 起点+l==pc 且 反解长度==l，
 * 短巧合解码（操作数字节拼出的假 store）因长度不符被排除。解不出＝NA。 */
function findWriter(addr){
  const ph=cpu.physOf(cpu.pc); if(ph<0) return null;
  for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) break; const r=resolve(ip);
    if(r&&r.ea===addr&&r.len===l) return Object.assign(r,{l}); }
  return null;
}
let ram=null,cpu=null,m=null,CUR=0,boots=0,ACTIVE=false;
const TOT={};const T=k=>{if(ACTIVE)TOT[k]=(TOT[k]||0)+1;};
const HIST={};const bump=(g,k)=>{if(!ACTIVE)return;const o=HIST[g]=HIST[g]||{};o[k]=(o[k]||0)+1;};
const histSorted=(g,n)=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>o[b]-o[a]||a.localeCompare(b)).slice(0,n||14).reduce((mm,k)=>(mm[k]=o[k],mm),{});};
const DQ={},DUMPS=[],dump=(why,o)=>{if(!ACTIVE)return;DQ[why]=(DQ[why]||0)+1;if(DQ[why]<=6)DUMPS.push(Object.assign({why,f:CUR,boot:boots,dq:DQ[why]},o));};
/* 状态 */
const LASTVAL=new Map();      // addr → 当前值（由②维护；boot/poke 同步，不算写）
const SITE={};                // ip → 站点读数
const ROWS=[]; const RCAP=400;
let SEQ=0,NA=0,ROWS_N=0,POKE_SYNC=0;
const EPISODES=[]; let OPEN=new Map();   // addr → {from,...}
let epSeq=0;
const isTargetV=(addr,v)=>(addr===0x0422)?(v===6):(v!==0);
/* RMW 配对腿：一次 RMW 发两条总线写——第一条必须 pre==post（原值写回）。
 * no_rmw_first 丢掉写回后，同一站剩余笔会被当成"写回"配对，pre!=post ⇒ I8 红。 */
const RMWST=new Map();         // addr → {wb_same,ip}
function rmwPair(addr,r,pre,post){
  if(!r||!r.rmw){ if(RMWST.has(addr)){RMWST.delete(addr);} return; }  // 非 RMW 写/NA：拆断未配对态，不当违例
  const st=RMWST.get(addr);
  if(!st){ RMWST.set(addr,{wb_same:pre===post,ip:r.ip}); return; }
  RMWST.delete(addr);
  if(!st.wb_same){T("i8_pair_wb_not_same");dump("i8_pair_wb_not_same",{site:r.ip,pre:h2(pre),post:h2(post)});}
}
function noteWrite(addr,post,pre,r){
  if(!ACTIVE){ LASTVAL.set(addr,post); return; }
  if(MUT==="value_from_post_only")pre=post;   // 突变：把"写前值"取成写后值 ⇒ 值链/episode 都会错位
  ROWS_N++; SEQ++;
  const row={i:SEQ,f:CUR,boot:boots,cell:WATCH.get(addr),pre:h2(pre),post:h2(post),same:pre===post,
    rmw:r?!!r.rmw:null,ip:r?h5(r.ip):null,txt:r?r.txt:null,back:r?r.l:null,
    rout:r?(SS.routineAt(r.ip)||{}).name||"(未在册)":null,
    pc:h4(cpu.pc),ph:cpu.physOf(cpu.pc)<0?"ram":h5(cpu.physOf(cpu.pc)),
    x:h2(cpu.x),y:h2(cpu.y),a:h2(cpu.a)};
  if(ROWS.length<RCAP) ROWS.push(row);
  bump("cell_post_"+row.cell,h2(post)); bump("cell_pre_"+row.cell,h2(pre));
  if(!r){NA++;T("na_unresolved");dump("na_unresolved",row);}
  else{ const s=SITE[r.ip]||(SITE[r.ip]={ip:h5(r.ip),txt:r.txt,rout:row.rout,n:0,same:0,rmw:0,vals:{},pre:{}});
    s.n++; if(pre===post)s.same++; if(r.rmw)s.rmw++;
    s.vals[h2(post)]=(s.vals[h2(post)]||0)+1; s.pre[h2(pre)]=(s.pre[h2(pre)]||0)+1;
    bump("site_post_"+row.cell+"@"+h5(r.ip),h2(post)); }
  rmwPair(addr,r,pre,post);
  const prev=LASTVAL.has(addr)?LASTVAL.get(addr):null;
  if(prev!==null&&pre!==prev) dump("pre_ne_lastval",{cell:row.cell,pre:h2(pre),lastval:h2(prev),post:h2(post)}),T("pre_ne_lastval");
  LASTVAL.set(addr,post);
  /* episode：$0422 看"值==6"段；$0379 看"值非零"段。开/收只由**机器写**驱动；boot/poke 另走 seed。 */
  const isTarget=isTargetV(addr,post), wasTarget=isTargetV(addr,pre);
  if(isTarget&&!wasTarget){ const e={e:++epSeq,cell:row.cell,from:CUR,to:null,boot:boots,init:"write",
    init_ip:r?h5(r.ip):null,init_txt:r?r.txt:null,init_pre:h2(pre),init_post:h2(post)};
    EPISODES.push(e); OPEN.set(addr,e); T("ep_open_"+row.cell); }
  else if(!isTarget&&wasTarget){ const e=OPEN.get(addr); if(e){e.to=CUR;OPEN.delete(addr);T("ep_close_"+row.cell);}
    else {T("ep_close_without_open_"+row.cell);dump("ep_close_without_open",{cell:row.cell,pre:h2(pre),post:h2(post)});} }
}
/* 把"值已是目标态但没有开段"的格开一段（起点标注来源，不当写开的段） */
function seedOpen(label,f){ for(const a of WATCH.keys()){ if(isTargetV(a,ram[a]&0xff)&&!OPEN.has(a)){
  const e={e:++epSeq,cell:WATCH.get(a),from:f,to:null,boot:boots,init:label,init_post:h2(ram[a]&0xff)};
  EPISODES.push(e); OPEN.set(a,e); T("ep_seeded_"+WATCH.get(a)); } } }
let prevFrameVal=new Map();
const BOOT_F=[];               // 真窗口内的 reset 帧（I9 用）
/* P5b132：编译表共享表防叠层（见下方勘正注释） */
const CO_ORIG=new Map(),CO_OWN=new Map();
function boot(){
  m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem; cpu=m.cpu; boots++;
  RMWST.clear();               // 跨 boot 的两条总线写不是一对
  for(const a of WATCH.keys()){ LASTVAL.set(a,ram[a]&0xff); prevFrameVal.set(a,ram[a]&0xff); }
  const owr=m.bus.write.bind(m.bus);
  m.bus.write=function(addr,value){ const v=value&0xff;
    if(WATCH.has(addr)){ const pre=ram[addr]&0xff;
      // ★RMW 的第一条总线写＝把原值写回去（pre==post）；突变 no_rmw_first 把这条丢掉，看是否被钉住
      if(!(MUT==="no_rmw_first"&&pre===v)){
        const r=findWriter(addr);
        if(MUT==="skip_absx"&&r&&/,(X|Y)$/.test(r.txt)){ /* 突变：把变址族写当作没看见（写本身照发生） */ }
        else noteWrite(addr,v,pre,r);
      }
    }
    return owr(addr,value); };
  // ③ 读侧对照：门入口现读 $0422，与②维护的当前值比。cpu.compiled[ph] 是**函数**（mos6502 直接调用），
  //   钩法＝换成"先记一笔再调原函数"的新函数。
  //   P5b132 勘正（P5b131 §④B 同形缺陷）：cpu.compiled 跨 Machine 共享，wrap 必须防重复——
  //   原件只记一份（模块级 Map），重装＝在原件上重包；本站点属 orig 类（见 p5b132_compiletable_class.json），
  //   旧写法在此不虚增，但登记照改。
  if(!CO_ORIG.has(GATE_ENT)){
    if(typeof cpu.compiled[GATE_ENT]!=="function") throw new Error("编译表里没有 ph$"+GATE_ENT.toString(16)+"（无法挂钩门入口）");
    CO_ORIG.set(GATE_ENT,cpu.compiled[GATE_ENT]);
  } else if(cpu.compiled[GATE_ENT]!==CO_ORIG.get(GATE_ENT)&&cpu.compiled[GATE_ENT]!==CO_OWN.get(GATE_ENT)) TOT.hook_nested=(TOT.hook_nested||0)+1;
  const base=CO_ORIG.get(GATE_ENT);
  const w=(c)=>{ const v=ram[0x422]&0xff; const lv=LASTVAL.get(0x0422);
    T("gate_ent"); bump("gate_ent_mode",h2(v));
    if(MUT!=="entry_cross_off"){
      if(lv===undefined||lv===null){T("gate_ent_no_lastval");}
      else if(v!==lv){T("gate_ent_cross_mismatch");dump("gate_ent_cross_mismatch",{at_gate:h2(v),from_writer:h2(lv)});}
      else T("gate_ent_cross_ok"); }
    return base(c); };
  CO_OWN.set(GATE_ENT,w);cpu.compiled[GATE_ENT]=w;
}
const resolveTape=t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)])if(fs.existsSync(c))return path.resolve(c);
  throw new Error("找不到 tape："+t);};
const TAPEP=resolveTape(arg("tape","tapes/tape_play1.json"));
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
const from=parseInt(arg("from","0"),10),frames=parseInt(arg("frames","6000"),10);
boot();
for(let f=0;f<from+frames;f++){
  CUR=f;
  if(RESETS.has(f)){
    if(ACTIVE){ BOOT_F.push(f);
      if(MUT!=="episodes_ignore_boot")for(const [a,e] of OPEN){ e.to=f;e.closed_by="reset";OPEN.delete(a);T("ep_closed_by_reset_"+WATCH.get(a)); } }
    boot();
    if(ACTIVE&&MUT!=="episodes_ignore_boot") seedOpen("boot",f);
    T("boots_in_window");
  }
  if(f===from){ ACTIVE=true; seedOpen("pre_existing",f); }
  m.setButtons(1,(f>=from&&arg("mode","passthrough")==="idle")?0:(FR[f]|0));
  m.frame();
  const pk=POKES.has(f)?POKES.get(f):null;
  if(pk)for(const w of pk){ ram[w[0]]=w[1];
    if(WATCH.has(w[0])){ LASTVAL.set(w[0],ram[w[0]]&0xff); POKE_SYNC++; T("poke_touch_watch"); } }
  for(const a of WATCH.keys()){ const v=ram[a]&0xff; bump("frame_end_"+WATCH.get(a),h2(v));
    if(v!==prevFrameVal.get(a)){ T("frame_end_change_"+WATCH.get(a)); prevFrameVal.set(a,v); } }
}
for(const [a,e] of OPEN){ T("ep_open_at_band_end_"+WATCH.get(a)); }
for(const [a,st] of RMWST){ T("i8_pair_unterminated");dump("i8_pair_unterminated",{cell:WATCH.get(a),site:st.ip}); }
/* ── 恒等式 ──────────────────────────────────────────────────────── */
const n=k=>TOT[k]||0;
const FAIL=[];const chk=(id,ok,d)=>{if(!ok)FAIL.push({id,d:d||{}});};
const siteSum=Object.values(SITE).reduce((a,s)=>a+s.n,0);
chk("I0_hook_nested",(TOT.hook_nested||0)===0,{nested:TOT.hook_nested||0});
chk("I1_site_sum",siteSum+NA===ROWS_N,{siteSum,NA,rows:ROWS_N});
chk("I2_no_na",NA===0,{NA});
chk("I3_gate_cross",n("gate_ent_cross_mismatch")===0&&n("gate_ent")===n("gate_ent_cross_ok")+n("gate_ent_no_lastval"),
  {ent:n("gate_ent"),ok:n("gate_ent_cross_ok"),bad:n("gate_ent_cross_mismatch"),nolv:n("gate_ent_no_lastval")});
chk("I4_pre_chain",n("pre_ne_lastval")===0,{bad:n("pre_ne_lastval")});
/* I5 事件守恒（勘正：原式"开段数<=1"是错的——一格一段是合法态；OPEN 以格为键本来就≤1，原式近乎空转）：
 * 每段的产生与终结都必须有事件记账：EPISODES 数 == 开段事件数（write/seed） == 收段事件数（write/reset/带尾）。 */
const openEv=(TOT["ep_open_$0422"]||0)+(TOT["ep_open_$0379"]||0)+(TOT["ep_seeded_$0422"]||0)+(TOT["ep_seeded_$0379"]||0);
const closeEv=(TOT["ep_close_$0422"]||0)+(TOT["ep_close_$0379"]||0)+(TOT["ep_closed_by_reset_$0422"]||0)+(TOT["ep_closed_by_reset_$0379"]||0)
  +(TOT["ep_open_at_band_end_$0422"]||0)+(TOT["ep_open_at_band_end_$0379"]||0);
chk("I5_episode_parity",openEv===EPISODES.length&&closeEv===EPISODES.length,{episodes:EPISODES.length,openEv,closeEv});
chk("I6_close_without_open",n("ep_close_without_open_$0422")+n("ep_close_without_open_$0379")===0,{});
const fe=(HIST.frame_end_$0422||{});
chk("I7_frame_end_domain",Object.keys(fe).every(k=>/^[0-9a-f]{2}$/.test(k)),{keys:Object.keys(fe)});
chk("I8_rmw_pair",n("i8_pair_wb_not_same")+n("i8_pair_unterminated")===0,
  {not_same:n("i8_pair_wb_not_same"),unterminated:n("i8_pair_unterminated")});
const spanning=EPISODES.filter(e=>e.init!=="boot"&&BOOT_F.some(bf=>e.from<bf&&(e.to===null||e.to>bf)));
chk("I9_episode_not_spanning_reset",spanning.length===0,{spanning:spanning.slice(0,4),bootsInWindow:BOOT_F});
const OUT={schema:"dd2-p128-mode-writer/v1",mutate:MUT||null,tape:path.basename(TAPEP),
  srcSha:crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex"),
  from,frames,window:[from,from+frames],mode:arg("mode","passthrough"),boots,bootsInWindow:BOOT_F,rowsFullN:ROWS_N,
  pokeSync:POKE_SYNC,
  watch:[...WATCH.values()],totals:TOT,
  episodes:EPISODES.filter(e=>e.cell==="$0422"),episodes0379:EPISODES.filter(e=>e.cell==="$0379"),
  sites:Object.values(SITE).sort((a,b)=>b.n-a.n),rows:ROWS,
  hist:{cell_post_$0422:histSorted("cell_post_$0422"),cell_pre_$0422:histSorted("cell_pre_$0422"),
    cell_post_$0379:histSorted("cell_post_$0379"),cell_pre_$0379:histSorted("cell_pre_$0379"),
    frame_end_$0422:histSorted("frame_end_$0422"),frame_end_$0379:histSorted("frame_end_$0379"),
    gate_ent_mode:histSorted("gate_ent_mode")},
  identities_fail:FAIL,dumps:DUMPS};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({tape:OUT.tape,window:OUT.window,rows:ROWS_N,na:NA,sites:Object.keys(SITE).length,
  ep422:OUT.episodes.length,ep379:OUT.episodes0379.length,pokeSync:POKE_SYNC,
  ent:n("gate_ent"),cross_ok:n("gate_ent_cross_ok"),cross_bad:n("gate_ent_cross_mismatch"),
  fail:FAIL.map(f=>f.id)},null,1));
