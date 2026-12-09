/* P5b20 附录生成器：修好 taken 判定之后，「多臂定臂」还剩多少不可判，剩余属于哪一类。
 * 用法：node p5b20_arm_residual.js <sl_*.jsonl> [写站phys(hex，逐例打印分支环)]
 * 分类口径：
 *   resolved     = 分支环里存在「taken 且目标==写站」的记录（现规则唯一能表达的形状）
 *   noTarget     = 环里根本没有「目标==写站」的记录 ⇒ 该臂靠 fall-through 进入写站，或环深 16 不够
 *   allNotTaken  = 有此目标记录但全为 not taken
 * 勘误（本批）：resolved 也不等于可靠——环未按「本次例程调用」截断，同帧上一次访问留下的
 * taken 记录会被当成本次的臂证据（见 p5b20_station_rings.js 在 ph$1037e 上抓到的那一条）。*/
const fs=require('fs');
const SS=require('/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop/tools/selector_static.js');
const rows=fs.readFileSync(process.argv[2],'utf8').split('\n').filter(s=>s.length).map(s=>JSON.parse(s));
const only=process.argv[3]?parseInt(process.argv[3],16):null;
const SEL=rows.filter(e=>e.t==="W"&&e.selSlot!==null&&e.selSlot!==undefined);
const bySite=new Map();
for(const e of SEL){
  if(e.fk!=='CONST') continue;
  if(only!==null&&e.ip!==only) continue;
  const k='ph$'+e.ip.toString(16);
  const b=bySite.get(k)||{k,n:0,resolved:0,noTarget:0,allNotTaken:0,arm:new Map(),depths:[]};
  b.n++;
  const hit=(e.br||[]).filter(([ph])=>{ try{ return SS.dec(ph).target===e.ip; }catch(x){ return false; } });
  if(hit.length===0) b.noTarget++;
  else if(hit.some(([,t])=>t)){ b.resolved++; b.arm.set(e.arm||'(未定臂)',(b.arm.get(e.arm||'(未定臂)')||0)+1); }
  else b.allNotTaken++;
  b.depths.push((e.br||[]).length);
  bySite.set(k,b);
}
let T={n:0,resolved:0,noTarget:0,allNotTaken:0};
for(const b of [...bySite.values()].sort((a,c)=>c.n-a.n)){
  T.n+=b.n;T.resolved+=b.resolved;T.noTarget+=b.noTarget;T.allNotTaken+=b.allNotTaken;
  const d=b.depths.sort((x,y)=>x-y);
  console.log('  '+b.k.padEnd(11)+' n='+String(b.n).padEnd(4)+'定臂='+String(b.resolved).padEnd(4)+
    '无目标记录='+String(b.noTarget).padEnd(4)+'全not-taken='+String(b.allNotTaken).padEnd(4)+
    '环深中位='+d[d.length>>1]+' 臂:'+[...b.arm.entries()].map(([a,c])=>a+'×'+c).join(';'));
}
console.log('  合计 CONST='+T.n+' 定臂='+T.resolved+' 无目标记录='+T.noTarget+' 全not-taken='+T.allNotTaken);
