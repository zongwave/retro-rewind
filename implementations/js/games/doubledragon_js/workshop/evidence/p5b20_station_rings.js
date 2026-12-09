/* P5b20 附录生成器：某个写站的逐例「最近 16 条分支」现场，用来核对臂归属与写值是否自洽。
 * 用法：node p5b20_station_rings.js <sl_*.jsonl> <写站phys(hex)>
 * 行首 * = 该分支 taken。arm/pred/ok 是采集器现规则（最后一次 taken 且目标==写站 ⇒ 取该分支
 * 之前最近的一条同寄存器立即数装载）给出的定臂与其预测值对实际的判定。*/
const fs=require('fs');
const SS=require('/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop/tools/selector_static.js');
const ip=parseInt(process.argv[3],16);
const rows=fs.readFileSync(process.argv[2],'utf8').split('\n').filter(s=>s.length).map(s=>JSON.parse(s));
const W=rows.filter(e=>e.t==="W"&&e.ip===ip);
console.log('ph$'+ip.toString(16)+' 写入事件数='+W.length);
for(const e of W){
  const brs=(e.br||[]).map(([ph,t])=>{ const d=SS.dec(ph);
    return (t?'*':'')+d.mn+'@'+ph.toString(16)+(d.target?'->'+d.target.toString(16):''); });
  console.log(' f'+e.f+' lap'+e.lap+' slot'+e.selSlot+' pre=$'+e.pre.toString(16)+
    ' post=$'+e.post.toString(16)+' arm='+(e.arm||'-')+' pred='+e.pred+' ok='+e.ok+
    ' 分支环=['+brs.join(' ')+']');
}
