/* P5b20 附录生成器：按物理址区间反汇编（含分支目标），用来核对臂结构与分支环现场。
 * 用法：node p5b20_dis_range.js <lo-hex> <hi-hex> [...]  */
const SS=require('/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop/tools/selector_static.js');
for(const spec of process.argv.slice(2)){ const [lo,hi]=spec.split('-').map(v=>parseInt(v,16));
  console.log('--- ph$'+lo.toString(16)+'..ph$'+hi.toString(16));
  let ph=lo; while(ph<=hi){ const r=SS.routineAt(ph); const d=SS.dec(ph);
    console.log('ph$'+ph.toString(16).padStart(5,'0')+'  '+(d.text||'?').padEnd(18)+
      ' tgt='+(d.target?('ph$'+d.target.toString(16)):'')+'  '+(r?r.name:'(未归属)'));
    if(!(d.len>0)) break; ph+=d.len; } }
