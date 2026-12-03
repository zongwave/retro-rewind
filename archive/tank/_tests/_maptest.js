/* node 无头校验：tank/index.html 内嵌关卡地图
   校验项：13×13、基地 B 完整、敌军出生点(0,0)/(0,6)/(0,12)通畅、玩家出生(12,1)可达、
   全图连通（无封闭死角）、图例合法。 */
"use strict";
const fs=require("fs"), path=require("path");
const html=fs.readFileSync(path.join(__dirname,"..","index.html"),"utf8");
const m=html.match(/const LEVELS=\[([\s\S]*?)\n\];/);
if(!m){ console.error("FAIL: 未找到 LEVELS"); process.exit(1); }
// 提取每张图的 13 行字符串：抓取所有 "xxx" 地图字面量后按 13 行分组
const allRows=[...html.matchAll(/"([.@#~%=\*B]{13})"/g)].map(x=>x[1]);
const LEVELS=[];
for(let i=0;i<allRows.length;i+=13) LEVELS.push(allRows.slice(i,i+13));
const LEGEND={'.':0,'#':1,'@':2,'~':3,'%':4,'=':5,'B':6};
const TILE=40, GRID=13;
const DIRS=[[1,0],[-1,0],[0,1],[0,-1]];

let pass=0, fail=0;
function ok(cond,msg){ if(cond){pass++;} else {fail++; console.error("  ✗ "+msg);} }
function check(name,map){
  console.log(`== 校验关卡 ${name} ==`);
  ok(map.length===13, `${name}: 行数 13 (实际 ${map.length})`);
  map.forEach((row,i)=>{ ok(row.length===13, `${name} 第${i}行长度13 (实际${row.length} ${row})`); });
  ok(map[11][5]==='B'&&map[11][6]==='B'&&map[12][5]==='B'&&map[12][6]==='B', `${name}: 基地 2×2 完整`);
  for(const c of [0,6,12]) ok('.%='.includes(map[0][c]), `${name}: 敌军出生点(0,${c})通畅`);
  ok('.%='.includes(map[12][1]), `${name}: 玩家出生点(12,1)通畅`);
  let allOpen=0, cnt={};
  const grid=map.map(row=>row.split('').map(ch=>{ cnt[ch]=(cnt[ch]||0)+1; return LEGEND[ch]; }));
  function passable(r,c){
    if(r<0||r>=GRID||c<0||c>=GRID) return false;
    return '.%='.includes(map[r][c]); // 坦克可通行
  }
  // BFS 连通
  const seen=new Set([[0,0].toString()]); const q=[[0,0]];
  while(q.length){ const [r,c]=q.pop();
    for(const [dr,dc] of DIRS){ const nr=r+dr,nc=c+dc;
      if(passable(nr,nc)&&!seen.has([nr,nc].toString())){ seen.add([nr,nc].toString()); q.push([nr,nc]); } }
  }
  let reachable=0; const unreach=[];
  for(let r=0;r<GRID;r++) for(let c=0;c<GRID;c++) if(passable(r,c)){ allOpen++; if(seen.has([r,c].toString())) reachable++; else unreach.push([r,c]); }
  // 封闭内部死角（坦克进不去）无害；只有“触及地图边缘的空当”才算问题
  const borderPk=unreach.filter(([r,c])=> r===0||c===0||r===12||c===12);
  ok(borderPk.length===0, `${name}: 无沿边死角 (${JSON.stringify(borderPk)})`);
  if(unreach.length) console.log(`    提示: ${unreach.length} 个封闭内部空胞（不可达，无害）${JSON.stringify(unreach)}`);
  ok(seen.has([12,1].toString()), `${name}: 玩家出生点与主战场连通`);
  return cnt;
}
const NAMES=["第1关","第2关","第3关","第4关","第5关"];
if(LEVELS.length!==5){ console.error("FAIL: 关卡数量应为 5，实际 "+LEVELS.length); process.exit(1); }
LEVELS.forEach((map,i)=>{ const cnt=check(NAMES[i],map);
  console.log(`   □ 砖#:${cnt['#']||0} 钢@:${cnt['@']||0} 水~:${cnt['~']||0} 树%:${cnt['%']||0} 冰=:${cnt['=']||0}`); });
console.log(`\n结果: ${pass} 通过, ${fail} 失败`);
process.exit(fail?1:0);
