"use strict";
/* P5b118b 离线对账件（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *   implementations/rust/** 与 specs/gamediff 零改动零 stage、golden／idiom／契约／已发表 tools 零改动）
 * 两件事：
 *  ① 静态闭包 vs 动态包含：每个 (mode,state) 上——动态见过的命中指针 ⊆ 静态"可选记录"（前缀最大值）集，
 *    动态见过的 tag ⊆ 该 mode 闭包 tag 域，动态见过的 state ⊆ 该 mode 闭包 state 集；违例数应为 0。
 *  ② erased 探针审计：p117b 的运行期 12 字节窗口是 bus.mem 读数；逐格核 "静态 ROM 值 ≠ bus.mem 值"
 *    是否 100% 落在已登记代码段内（＝代码段外的格零失配＝正对照）。
 * 用法: node tools/p118b_static_vs_dynamic.js --closure evidence/p5b118_closure.json --events e1.jsonl[,e2,e3]
 */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const W=path.join(__dirname,"..");
const cl=JSON.parse(fs.readFileSync(arg("--closure",path.join(W,"evidence","p5b118_closure.json")),"utf8"));
const h2=n=>(n&0xff).toString(16).padStart(2,"0"), h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const dyn={};
for(const f of (arg("--events","")||"").split(",").filter(Boolean)){
  const L=fs.readFileSync(f,"utf8").trim().split("\n").map(JSON.parse); let pend=null;
  for(const e of L){
    if(e.rg==="REC_LO"&&e.ip==="ph$10764") pend=e;
    else if(e.rg==="REC_HI"&&e.ip==="ph$1076a"&&pend&&pend.i===e.i-1){
      const k="m"+h2(pend.mode)+"|st"+h2(pend.st); const d=dyn[k]=dyn[k]||{ptr:{},n:0,tags:{}};
      d.ptr[h4((pend.post|(e.post<<8))&0xffff)]=1; d.n++; pend=null; }
    else if(e.rg==="TAG"&&e.ip==="ph$1078d"){ const k="m"+h2(e.mode)+"|st"+h2(e.st); const d=dyn[k]=dyn[k]||{ptr:{},n:0,tags:{}};
      d.tags[h2(e.post)]=(d.tags[h2(e.post)]||0)+1; } } }
const combos=[],viol=[];
for(const k of Object.keys(dyn).sort()){
  const [mm,sm]=k.split("|"), mode=parseInt(mm.slice(1),16), st=parseInt(sm.slice(2),16);
  const P=cl.perMode["m"+h2(mode)], sel=P&&P.selByState?P.selByState[h2(st)]:null;
  const dp=Object.keys(dyn[k].ptr).sort(), notIn=sel?dp.filter(p=>!sel.includes(p)):dp.slice();
  const tags=Object.keys(dyn[k].tags||{}).sort(), tagViol=P?tags.filter(t=>!P.tags.includes(t)):tags.slice();
  const stViol=!(P&&P.states.includes(h2(st)));
  combos.push({k,n:dyn[k].n,dynPtrs:dp,staticSel:sel,staticTags:P?P.tags:null,tagViol,ptrViol:notIn,stateOutsideClosure:stViol});
  if(notIn.length||tagViol.length||stViol) viol.push(k);
}
/* ② erased 探针审计 */
const R=require("./rom_image.js").readRom([]).subarray(16);
const rb=(a)=>{a&=0xffff; if(a>=0x8000&&a<0xa000)return R[0x10000+(a-0x8000)];
  if(a>=0xa000&&a<0xc000)return R[0x12000+(a-0xa000)]; return null;};
const ranges=JSON.parse(fs.readFileSync(path.join(W,"game","gen","dd2.code.ranges.json"),"utf8"));
const inR=(ph)=>{for(const [s,e] of ranges) if(ph>=s&&ph<e) return true; return false;};
const win=JSON.parse(fs.readFileSync(arg("--windows",path.join(W,"evidence","p117_record_windows.json")),"utf8"));
let cells=0,sameCells=0,diffCells=0,diffInR=0,diffOutR=[],winSame=0,winDiff=0,winRam=0;
for(const band of Object.keys(win)) for(const grp of ["search","block"]) for(const k of Object.keys(win[band][grp])){
  const v=win[band][grp][k]; if(v.ptr<0x8000||v.ptr>=0xc000){winRam++;continue;}
  const base=(v.ptr>=0xa000?0x12000:0x10000)+(v.ptr-(v.ptr>=0xa000?0xa000:0x8000));
  const cs=v.bytes.split(" "); let d=0;
  for(let i=0;i<cs.length;i++){ const b=rb(v.ptr+i); if(b==null) continue; cells++;
    if(h2(b)===cs[i]) sameCells++; else { d++; diffCells++; if(inR(base+i)) diffInR++; else diffOutR.push(band+"/"+grp+" "+k+" 格"+i); } }
  if(d) winDiff++; else winSame++; }
console.log(JSON.stringify({dynamicCombos:combos.length,violations:viol.length,violationKeys:viol,combos,
  eraseAudit:{windowsTotal:Object.keys(win).reduce((a,b)=>a+Object.keys(win[b].search).length+Object.keys(win[b].block).length,0),
    windowsRom:winSame+winDiff,windowsSame:winSame,windowsDiff:winDiff,windowsRam:winRam,
    cells,sameCells,diffCells,diffInsideCodeRanges:diffInR,diffOutsideCodeRanges:diffOutR}},null,1));
