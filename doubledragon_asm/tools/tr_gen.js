"use strict";
/* ROM->JS transliteration generator (arcade-js route, step 1).
 * Parses da65 disassembly (bankN.asm) only for CODE/DATA boundaries and
 * entry labels; the block instruction streams themselves are decoded by us
 * walking the real PRG bytes, so bus semantics are faithful by construction.
 * Output: translated/blocks.json  { physOffset: [opcodes...] }
 * A block runs from an entry label until (and including) a control-flow
 * terminator, a data byte, another label, or the end of the bank. */
const fs=require("fs"), path=require("path");
const ASM=path.join(__dirname,"../../../_tools/dd2-1to1/asm");
const src=fs.readFileSync(path.join(__dirname,"../core/cpu/mos6502.js"),"utf8");
const T=src.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
if(T.length!==256) throw new Error("SPEC len "+T.length);
const MN=T.map(e=>e.slice(0,e.indexOf(',')));
const MD=T.map(e=>e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const STOP=new Set(["jmp","jmpi","jsr","rts","rti","brk","kil"]
  .concat(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]));
const romBuf=fs.readFileSync(path.join(__dirname,"../../doubledragon/doubledragon.nes"));
const prg16=romBuf[4], prg=romBuf.subarray(16,16+prg16*16384);
const blocks={}, meta={banks:{}};
let warns=0;
for(let bank=0;bank<prg16;bank++){
  const asm=fs.readFileSync(path.join(ASM,"bank"+bank+".asm"),"utf8").split(/\r?\n/);
  const base=bank*0x4000, rom=prg.subarray(base,base+0x4000);
  const origin=bank===prg16-1?0xC000:0x8000; // bank7 was disassembled at $C000
  const data=new Uint8Array(0x4000), labels=new Set();
  let cur=0, curLine=0;
  const MNS=new Set(MN);
  for(let line of asm){
    line=line.replace(/;.*$/,"").trim();
    if(!line) continue;
    // strip leading label "LXXXX:"
    let mm;
    while((mm=line.match(/^L([0-9A-Fa-f]{4}):\s*(.*)$/))){
      const la=parseInt(mm[1],16)-origin;
      if(la>=0&&la<0x4000){ labels.add(la); if(la!==cur&&warns++<20)console.log(`bank${bank}: label $${(la+0x8000).toString(16)} at cursor $${(cur+0x8000).toString(16)} — resync`),cur=la; }
      line=mm[2].trim();
    }
    if((mm=line.match(/^L([0-9A-Fa-f]{4})\s*:=/))) continue;   // alias defs
    if(!line) continue;
    if((mm=line.match(/^\.byte\s+(.*)$/))){
      const n=mm[1].split(',').filter(x=>x.trim()).length;
      for(let k=0;k<n&&cur<0x4000;k++) data[cur++]=1;
      continue;
    }
    if(line.startsWith(".")) continue;                          // other directives
    const tok=(line.match(/^([A-Za-z][A-Za-z0-9]*)\b/)||[])[1];
    if(!tok||!MNS.has(tok.toLowerCase())){ if(warns++<20)console.log(`bank${bank}@$${(cur+0x8000).toString(16)}: unparsed "${line}"`); continue; }
    const op=rom[cur], len=LEN[MD[op]];
    if(MN[op]!==tok.toLowerCase()){
      if(warns++<20)console.log(`bank${bank}@$${(cur+0x8000).toString(16)}: da65=${tok} rom=${MN[op]} — trust ROM`);
    }
    cur+=len;
  }
  // runtime-discovered entries (from xcheck --dump-entries), keyed by phys offset
let dyn={};
try{ dyn=JSON.parse(fs.readFileSync(path.join(__dirname,"../translated/dyn_entries.json"),"utf8")).entries||{}; }catch(e){}
// build blocks from labels (+ bank start)
  let nb=0,nops=0; const bmeta={};
  const entries=new Set(labels);
  for(const k in dyn){ const p=+k; if(p>=base&&p<base+0x4000) entries.add(p-base); }
  for(const la of [...entries].sort((a,b)=>a-b)){
    if(data[la]||la+1>0x4000) continue;
    const ops=[]; let o=la;
    for(;;){
      if(o>=0x4000) break;
      const op=rom[o];
      ops.push(op); o+=LEN[MD[op]]; nops++;
      if(STOP.has(MN[op])) break;
      if(o>=0x4000||entries.has(o)) break; // data marks don't stop blocks: executed bytes are ROM truth anyway
    }
    if(ops.length){ blocks[base+la]=ops; nb++;
      bmeta[base+la]={name:(labels.has(la)?"L":"E")+(la+origin).toString(16).toUpperCase(),
        cpu:"$"+(la+origin).toString(16).toUpperCase(), n:ops.length}; }
  }
  meta.banks[bank]={labels:labels.size, dyn:entries.size-labels.size, blocks:nb, instrs:nops, blockMeta:bmeta};
}
fs.writeFileSync(path.join(__dirname,"../translated/blocks.json"),JSON.stringify(blocks));
fs.writeFileSync(path.join(__dirname,"../translated/meta.json"),JSON.stringify(meta));
let tot=0; for(const b in meta.banks) tot+=meta.banks[b].instrs;
console.log("blocks:",Object.keys(blocks).length,"translated instrs:",tot,"warns:",warns);
// (meta summary omitted; see translated/meta.json)
