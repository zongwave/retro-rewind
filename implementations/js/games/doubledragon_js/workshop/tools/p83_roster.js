#!/usr/bin/env node
/* P5b83 归属名册：把事件流里出现过的写手指令起始址（[W].ip）逐个查交付层 idiom 例程归属。
 * 名字的唯一出处＝idiom 各域 routines[].spans（tools/selector_static.js 的 roster），
 * 判据脚本 p83_attribute.py 只从本工具产的 json 取名字，查不到站＝UNOWNED 红。
 * 用法：node tools/p83_roster.js <srcdir> [band band ...] > evidence/p83_roster.json
 */
const fs=require('fs'),path=require('path');
const SS=require('./selector_static.js');
const src=process.argv[2];
if(!src) throw new Error('缺参数：<srcdir>（放 aw_tape_*.jsonl 的目录）');
const bands=process.argv.slice(3);
const list=bands.length?bands:fs.readdirSync(src).filter(f=>/^aw_tape_.*\.jsonl$/.test(f)).map(f=>f.replace(/^aw_|\.jsonl$/g,''));
const ips=new Set();let n=0;
for(const b of list){
  for(const line of fs.readFileSync(path.join(src,'aw_'+b+'.jsonl'),'utf8').split('\n')){
    if(!line.trim())continue;let e;try{e=JSON.parse(line)}catch(err){throw new Error('事件流解析失败 '+b)}
    n++;
    if(e.t==='W'){ if(typeof e.ip!=='string') throw new Error('na 写手进了名册：'+JSON.stringify(e)); ips.add(e.ip); }
  }
}
const out={};
for(const ip of [...ips].sort()){
  const m=/^ph\$([0-9a-f]+)$/.exec(ip);
  if(!m) throw new Error('ip 形态不合口径：'+ip);
  const ph=parseInt(m[1],16);
  const r=SS.routineAt(ph);
  if(!r) continue;                       // 查不到＝不写进名册，判据脚本会记 UNOWNED 并红
  out[ip]={ph,log:SS.hex4(SS.p2log(ph)),name:r.name,entry:'ph$'+r.entry.toString(16),
           entryLog:SS.hex4(SS.p2log(r.entry)),domain:r.domain,doc:r.doc};
}
process.stderr.write(`事件 ${n} 行／写手站 ${ips.size} 个／名册覆盖 ${Object.keys(out).length} 个／未归属 ${ips.size-Object.keys(out).length} 个\n`);
process.stdout.write(JSON.stringify(out,null,1)+'\n');
