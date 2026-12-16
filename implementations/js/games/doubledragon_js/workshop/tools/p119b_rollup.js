"use strict";
/* P5b119b 汇总件（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *   implementations/rust/** 与 specs/gamediff 零改动零 stage、golden／idiom／契约／已发表 tools 零改动）
 * 吃 p119_state_next_domain.js 的若干份产物（不同 --want），加三条控制，写成一份证据件：
 *  C1 正对照（与已入库 P5b118 闭包对账）：除"另有实测种子"的 m01/m04/m0b 外，逐 mode 的 state-0 闭包
 *     状态集与 rec+4 并集应与 P5b118 完全相同 ⇒ 本件与已发表闭包互相独立却同解。
 *  C2 定位对照：--want 1d 的命中在 mode 00..04 上必须为 0（否则说明命中不是局部现象）。
 *  C3 选择性对照：--want 77 必须 0 命中（否则说明扫描把任何字节都当记录）。
 * 用法: node tools/p119b_rollup.js --sweeps a.json,b.json,... --want1d a.json --wantSelect 77文件
 *        [--p118 evidence/p5b118_closure.json] [--out 文件]
 */
const fs=require("fs");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const h=(n)=>n.toString(16).padStart(2,"0");
const S=(arg("--sweeps","").split(",").filter(Boolean)).map(f=>JSON.parse(fs.readFileSync(f,"utf8")));
const p118=JSON.parse(fs.readFileSync(arg("--p118","evidence/p5b118_closure.json"),"utf8"));
const EXTRA_SEEDS={m01:["01"],m04:["04","05","09"],m0b:["02"]};
const sw1d=S.find(x=>x.want==="1d"&&x.states[1]===31)||null;
/* C1 */
const c1={compared:[],mismatch:[]};
if(sw1d) for(let m=0;m<=0x0e;m++){const k="m"+h(m); if(EXTRA_SEEDS[k]) continue;
  const st118=p118.perMode[k].states.slice().sort().join(" ");
  const st119=sw1d.seedClosure[k].map(x=>h(x)).sort().join(" ");
  const u=new Set(); for(const s of sw1d.seedClosure[k]){const r=sw1d.perState[k+"|st"+h(s)]; if(r) r.nextDomain.forEach(x=>u.add(x));}
  const nx118=p118.perMode[k].nextDomain.slice().sort().join(" ");
  const nx119=[...u].sort().join(" ");
  c1.compared.push({mode:k,statesSame:st118===st119,nextSame:nx118===nx119});
  if(st118!==st119||nx118!==nx119) c1.mismatch.push({mode:k,st118,st119,nx118,nx119}); }
/* C2/C3 */
const c2=sw1d?sw1d.hits.filter(x=>parseInt(x.mode.slice(1),16)<=4).length:null;
const sel=S.find(x=>arg("--wantSelect","")===x.want);
const c3=sel?{want:sel.want,hits:sel.hits.length}:null;
const graph={};
for(const k of ["m05","m06"]){ if(!sw1d) break; const rows=[];
  for(let s=0;s<0x20;s++){const r=sw1d.perState[k+"|st"+h(s)]; if(!r) continue;
    rows.push({state:h(s),inSeedClosure:sw1d.seedClosure[k].includes(s),alias:r.alias,unresolvedStream:r.unresolvedStream,
      nextDomain:r.nextDomain}); }
  graph[k]={P:sw1d.perState[k+"|st00"].P,room:sw1d.perState[k+"|st00"].room,seedClosure:sw1d.seedClosure[k].map(h),rows}; }
const OUT={schema:"dd2-p5b119-state-sweep/v1",batch:"P5b119",tool:"tools/p119_state_next_domain.js",
  note:"逐状态 rec+4 域全域扫描（mode 00..0e × state 00..1f＝480 格，纯 ROM 文件序，无带子）",
  controls:{C1_vs_p5b118_closure:c1,C2_1d_hits_in_modes_00_04:c2,C3_selectivity:c3,
    positiveHitsWant00:(S.find(x=>x.want==="00")||{hits:null}).hits},
  sweeps:S.map(x=>({want:x.want,modes:x.modes,states:x.states,statesScanned:Object.keys(x.perState).length,hits:x.hits.length,
    hitKeys:x.hits.map(y=>y.mode+"/"+y.state+"@"+y.block+"#"+y.j),
    hitStates:x.hits.map(y=>y.mode+"/"+y.state),
    inSeedClosure:x.hitStatesInSeedClosure.filter(y=>y.inClosure).length,
    aliasStates:Object.keys(x.perState).filter(k=>x.perState[k].alias).length,
    unresolvedStreamStates:Object.keys(x.perState).filter(k=>x.perState[k].unresolvedStream).length})),
  hits1d:sw1d?sw1d.hits:null,graph1d:graph};
const o=arg("--out",null); if(o) fs.writeFileSync(o,JSON.stringify(OUT));
console.log(JSON.stringify({written:o,C1compared:c1.compared.length,C1mismatch:c1.mismatch.length,
  C2:c2,C3:c3,hits1d:sw1d?sw1d.hits.length:null,
  hitStatesInClosure:(sw1d?sw1d.hitStatesInSeedClosure:[]).filter(x=>x.inClosure).length},null,1));
