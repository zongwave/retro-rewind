"use strict";
/* G2 地道层骨架生成器：从编译产物 dd2.prg.gen.js 抽取指定 CPU 地址区间的
 * 逐指令体（总线忠实微操作，含 edge()），生成 idiom 域模块骨架。
 * 微操作序列不可合并/省略：每条指令边界是中断/帧尾采样点，且周期数与
 * dataBus 必须与解释器逐位一致（routine_equiv stage-2 以整机快照验收）。
 * 人在此骨架上做的合法工作 = 命名、注释、相位分组、局部结构；改动任何
 * 微操作序列都必须重新过闸门。
 * 关键设计约束（骨架只是"总线行为规格书"，绝不能把逐指令体顺序串联交付）：
 *  1) 分支必须重写成真正的 JS 控制流——顺序串联会把 taken/fallthrough
 *     两条路径都执行（首版踩坑实录）；
 *  2) 每条指令的 c.edge() 返回 true（崩溃/中断挂起/帧尾）必须立即 return，
 *     并保持 pc 指向下一条指令操作码——下一个 step 经表回退到原逐指令
 *     编译函数精确续跑（表项永远保留，覆盖只换入口）；
 *  3) 顺序推进段可直接调 c.step()（解释器同款逐指令边界语义，含中断时序），
 *     分支判定之后的代码必须用显式微操作+JS 控制流表达。
 * 用法: node tools/idiom_gen.js --span 0xEA7B-0xEB18 [--phys 0x1EA7B]
 *        [--domain entities] [--name calc_x_delta]  → stdout */
const fs=require("fs"), path=require("path");
const gen=fs.readFileSync(path.join(__dirname,"../game/gen/dd2.prg.gen.js"),"utf8").split("\n");
const entries=new Map();   // phys -> {cpu,tag,dis,body[]}
for(let i=0;i<gen.length;i++){
  const m=gen[i].match(/^\/\/ — (\w+) @\$([0-9A-Fa-f]{4}) \(phys \$([0-9A-Fa-f]+)\) — (.*)$/);
  if(!m) continue;
  const body=[]; let j=i+1;
  while(j<gen.length && gen[j]!=="};"){ body.push(gen[j]); j++; }
  entries.set(parseInt(m[3],16), {cpu:parseInt(m[2],16), tag:m[1], dis:m[4].trim(), body:body.slice(1,j?undefined:undefined)});
  i=j;
}
// body[0] 是 M[..]=function..{ 行；真正的微操作是其后到 c.edge(); 的行
function bodyOf(e){ const b=e.body; const k=b.findIndex(l=>l.trim()==="c.edge();"); return b.slice(0,k); }
function arg(n,d){ const i=process.argv.indexOf(n); return i>0?process.argv[i+1]:d; }
const [sS,sE]=arg("--span","0-0").split("-").map(x=>parseInt(x,16));
const physHint=arg("--phys",null);
const domain=arg("--domain","misc"), name=arg("--name","routine");
let cands=[...entries.entries()].filter(([p,e])=>e.cpu>=sS&&e.cpu<=sE&&p>=(physHint?physHint&~0x1FFF:0)&&(physHint?(p&0x1FFF)>=(physHint&0x1FFF):true));
// 按 CPU 顺序，且物理连续（同一映射段）
cands.sort((a,b)=>a[0]-b[0]);
if(!cands.length){ console.error("no entries in span"); process.exit(1); }
const startP=cands[0][0]; const list=[]; let exp=sS;
for(const [p,e] of cands){ if(p>startP+0x1FFF-(startP&0x1FFF)) break; if(e.cpu!==exp) continue; list.push([p,e]); exp=e.cpu+ (e.body.length?0:0); }
// exp 推进：下一条指令的 cpu = 上一条 cpu + 字节数(dis 的字节数)
list.length=0; exp=sS;
for(const [p,e] of cands){ if(e.cpu!==exp) continue; list.push([p,e]); exp=e.cpu+e.dis.trim().split(/\s+/).filter(t=>/^[0-9A-Fa-f]{2}$/i.test(t)).length; }
const endP=list[list.length-1][0];
console.log(`"use strict";`);
console.log(`/* idiom 域模块（G2 地道层）— 由 tools/idiom_gen.js 骨架 + 人工语义化。`);
console.log(` * 入口函数装在 entryPhys 派发；spans 为微操作覆盖的物理区间。`);
console.log(` * 验收：tools/routine_equiv.js stage-2（解释器 vs 本机，整机快照全等）。*/`);
console.log(`const D = {`);
console.log(`  domain: ${JSON.stringify(domain)},`);
console.log(`  routines: [{`);
console.log(`    name: ${JSON.stringify(name)},`);
console.log(`    entryPhys: 0x${startP.toString(16)},`);
const lastE=list[list.length-1][1];
const lastLen=lastE.dis.trim().split(/\s+/).filter(t=>/^[0-9A-Fa-f]{2}$/i.test(t)).length; // 完整指令字节数(含opcode)
console.log(`    spans: [[0x${startP.toString(16)}, 0x${(startP + (lastE.cpu + lastLen - sS)).toString(16)}]],`);
console.log(`    doc: "TODO 用途说明",`);
console.log(`  }],`);
console.log(`  functions: {`);
console.log(`    0x${startP.toString(16)}: function ${name}(c){`);
for(const [p,e] of list){
  console.log(`      // — $${e.cpu.toString(16).toUpperCase()} ${e.dis} —`);
  for(const l of bodyOf(e)) console.log("      "+l.trim());
  console.log("      c.edge();");
}
console.log(`    },`);
console.log(`  },`);
console.log(`};`);
console.log(`module.exports = D;`);
