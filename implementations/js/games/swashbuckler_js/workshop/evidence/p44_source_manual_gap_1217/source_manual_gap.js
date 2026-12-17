'use strict';
// P44：源盘完整性 × 手册人物对照（三步判据；依赖 /tmp/a2fetch 盘 + /tmp/swash_src5 提取件，见 p41 README）
const fs=require('fs');
const DSK=process.argv[2]||'/tmp/a2fetch/SWASHBUCKLER SOURCE PANASONIC.DSK';
const SRC=process.argv[3]||'/tmp/swash_src5';
const d=fs.readFileSync(DSK);const sec=(t,s)=>(t*16+s)*256;
// [1] 目录完整性 + MASTER.ASM .IN 引用闭包
const used=new Set();const cat=[];
{const v=sec(17,0);let t=d[v+1],s=d[v+2],g=0;
 while((t!==0||s!==0)&&g++<64){const b=sec(t,s);
  for(let i=0;i<7;i++){const e=b+11+i*35;if(d[e]===0)continue;
   if(d[e]===0xE0){console.log('[1] 已删目录项(数据残留风险):',d.slice(e+3,e+33).map(x=>String.fromCharCode(x&0x7f)).join(''));continue;}
   const nm=Array.from(d.slice(e+3,e+33)).map(x=>String.fromCharCode(x&0x7f)).join('').trimEnd();
   cat.push(nm);
   let tsT=d[e],tsS=d[e+1]&0x7f,h=0;
   while(tsT!==0&&h++<40){const tb=sec(tsT,tsS);used.add(tsT*16+tsS);
    for(let eo=12;eo+1<256;eo+=2){const et=d[tb+eo]&0x7f,es=d[tb+eo+1]&0x7f;if(!et&&!es)break;used.add(et*16+es);}
    const nT=d[tb]&0x7f,nS=d[tb+1]&0x7f;if(!nT)break;tsT=nT;tsS=nS;}}
  t=d[b+1];s=d[b+2];}}
used.add(17*16);
const master=fs.readFileSync(SRC+'/MASTER.ASM');
const refs=[];for(let i=0;i<master.length-3;i++)if(master[i]===0x8a){let s='';for(let k=i+1;k<master.length;k++){const c=master[k]&0x7f;if(c>=0x20&&c<0x7f)s+=String.fromCharCode(c);else break;}if(s.length>3)refs.push(s);}
const CAT=cat.map(c=>c.toUpperCase());
const known={'SWASHBUCKLER.OBJ':'构建输出(.TF)非输入','SWASHBUCKLER':'=「SWASHBUCKLER VER 3.1」名字含空格被 .IN token 截断'};
const missing=refs.map(r=>r.split(',')[0].toUpperCase())
  .filter(n=>/\.(SRC|TXT|MAC|EQU|DAT|ZERO|END)$|^(SWASHD|SOUND|MASTERST|SWASHBUCKLER)$/.test(n))
  .filter(n=>!CAT.includes(n)&&!CAT.includes(n.replace(/ /g,'_'))&&!CAT.some(c=>c.startsWith(n+' ')))
  .filter(n=>!known[n]);
const soft=refs.map(r=>r.split(',')[0].toUpperCase()).filter(n=>known[n]&&!CAT.includes(n));
console.log('[1] 已知豁免引用: '+soft.join(', '));
console.log('[1] 目录文件数='+cat.length+' .IN 引用缺失='+(missing.length?JSON.stringify(missing):'0'));
// [2] 自由扇区残留关键词扫描（DOS3.3 删文件只清目录项）
const KW=/SCORP|RATS?\b|SPIDER|PIRATE|SAMOURAI|ANIMAL|MONKEY|PANTHER/i;let free=0,hit=0;
for(let t=0;t<35;t++)for(let s=0;s<16;s++){if(used.has(t*16+s))continue;free++;
  const b=sec(t,s);let str='';const runs=[];
  for(let i=0;i<256;i++){const c=d[b+i]&0x7f;if(c>=0x20&&c<0x7f)str+=String.fromCharCode(c);else{if(str.length>=6)runs.push(str);str='';}}
  if(str.length>=6)runs.push(str);
  if(runs.some(r=>KW.test(r))){hit++;console.log('[2] 自由扇区残留 T'+t+'/S'+s);}}
console.log('[2] 自由扇区='+free+' 关键词命中='+hit);
// [3] ALL.SRC 低位生物形状声明（token 84 2a 81 <num> 82 <NAME>）+ 数据规模
const b=fs.readFileSync(SRC+'/ALL.SRC');
let recs=[];for(let i=0;i+1<b.length;){if(b[i]===0&&b[i+1]===0)break;const j=b.indexOf(0,i+2);if(j<0){recs.push(b.slice(i+2));break;}recs.push(b.slice(i+2,j));i=j+1;}
const shapes=[];let cur=null;
for(const r of recs){let decl=null;
  for(let k=0;k+4<r.length;k++)if(r[k]===0x84&&r[k+1]===0x2a&&r[k+2]===0x81&&r[k+4]===0x82){
    let nm='';for(let m=k+5;m<r.length;m++){const c=r[m]&0x7f;if(c>=0x41&&c<=0x5a)nm+=String.fromCharCode(c);else break;}
    decl=String.fromCharCode(r[k+3])+':'+nm+(decl?'|'+decl:'');}
  if(decl){cur={name:decl,rows:0};shapes.push(cur);continue;}
  if(cur){for(let k=0;k+2<r.length;k++)if(r[k]===0x2e&&r[k+1]===0x48&&r[k+2]===0x53)cur.rows++;}}
console.log('[3] ALL.SRC 声明 '+shapes.length+' 个形状: '+shapes.map(s=>s.name+'('+s.rows+'行)').join(' '));
