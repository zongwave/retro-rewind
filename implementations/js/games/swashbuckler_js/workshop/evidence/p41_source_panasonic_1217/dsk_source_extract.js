'use strict';
// PANASONIC SOURCE 盘提取器 v5：raw 扇区布局（无 3 字节链头，T/S 表序=文件序，每扇区全 256B）
// 判据出处：S0 尾 3B "SWA" + S1 首 3B "SHB" = "SWASHB..." 缝合连续（见 evidence README）
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const d = fs.readFileSync(process.argv[2] || '/tmp/a2fetch/SWASHBUCKLER SOURCE PANASONIC.DSK');
const sec = (t,s) => (t*16+s)*256;
function catalog(){
  const v=sec(17,0);
  const out=[]; const seen=new Set();
  let t=d[v+1], s=d[v+2], guard=0;
  while((t!==0||s!==0)&&guard++<64){
    if(seen.has(t*16+s)) throw new Error('catalog loop');
    seen.add(t*16+s);
    const base=sec(t,s);
    for(let i=0;i<7;i++){
      const e=base+11+i*35;
      if(d[e]===0) continue;
      const name=Array.from(d.slice(e+3,e+33)).map(b=>String.fromCharCode(b&0x7f)).join('').replace(/[^\x20-\x7e]/g,'').trimEnd();
      out.push({tsT:d[e], tsS:d[e+1]&0x7f, name, sectors:d[e+33]|(d[e+34]<<8)});
    }
    t=d[base+1]; s=d[base+2];
  }
  return out;
}
function rawFile(t,s,maxSec){
  const chunks=[], map=[];
  let tsT=t, tsS=s, guard=0;
  while(tsT!==0 && guard++<40){
    if(tsT>34||tsS>15) throw new Error('bad TS ptr '+tsT+'/'+tsS);
    const tb=sec(tsT,tsS);
    for(let eo=12; eo+1<256; eo+=2){
      const et=d[tb+eo]&0x7f, es=d[tb+eo+1]&0x7f;
      if(et===0&&es===0) break;          // 本 list 扇区条目结束（末 list 扇区才有 00 00 终止）
      if(et>34||es>15) throw new Error('bad data ptr '+et+'/'+es);
      map.push([et,es]);
      chunks.push(d.slice(sec(et,es), sec(et,es)+256));
    }
    const nxT=d[tb]&0x7f, nxS=d[tb+1]&0x7f; // 满 122 项的 list 扇区无终止，靠头 2 字节续链
    if(nxT===0){ tsT=0; break; }
    tsT=nxT; tsS=nxS;
  }
  const buf=Buffer.concat(chunks);
  return {buf, map, listSectors:guard};
}
const dir=process.argv[3] || '/tmp/swash_src5';
fs.rmSync(dir,{recursive:true,force:true});
fs.mkdirSync(dir,{recursive:true});
const used=new Map(); const rows=[]; let diffFrom4=0;
for(const e of catalog()){
  const {buf,map}=rawFile(e.tsT,e.tsS);
  for(const [t,s] of map){
    const k=t*16+s;
    if(used.has(k)) throw new Error(`sector collision ${t}/${s}: ${used.get(k)} vs ${e.name}`);
    used.set(k,e.name);
  }
  if(map.length!==e.sectors-1) console.log(`WARN ${e.name}: TS entries=${map.length} catalog sectors-1=${e.sectors-1}`);
  let pad=0; while(pad<buf.length && buf[buf.length-1-pad]===0) pad++;
  const sha=crypto.createHash('sha256').update(buf).digest('hex');
  const safe=e.name.replace(/[^A-Za-z0-9_.-]/g,'_');
  fs.writeFileSync(path.join(dir,safe),buf);
  const old=path.join('/tmp/swash_src4',safe);
  let cmp='';
  if(fs.existsSync(old)){
    const o=fs.readFileSync(old);
    if(o.equals(buf)) cmp='src4==src5';
    else{ cmp=`src4 差异(len ${o.length} vs ${buf.length})`; diffFrom4++; }
  } else cmp='(src4 缺)';
  rows.push(`${e.name}|T${e.tsT}/S${e.tsS}|cat=${e.sectors}|data=${map.length}|bytes=${buf.length}|pad0=${pad}|logical=${buf.length-pad}|sha256=${sha}|${cmp}`);
}
console.log(rows.join('\n'));
console.log(`\nfiles=${rows.length} 与src4不同=${diffFrom4} 占用扇区=${used.size}`);
fs.writeFileSync('/tmp/swash_src5_manifest.txt',rows.join('\n')+'\n');
