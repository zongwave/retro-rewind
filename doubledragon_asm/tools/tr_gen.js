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
const romBuf=require("./rom_image.js").readRom(process.argv.slice(2)); // gen 重建(默认) / --rom 文件 / --allow-bootstrap 引导(默认关)
const prg16=romBuf[4], prg=romBuf.subarray(16,16+prg16*16384);
const blocks={}, meta={banks:{}}, staticCheck={banks:{}};
let warns=0;
for(let bank=0;bank<prg16;bank++){
  const asm=fs.readFileSync(path.join(ASM,"bank"+bank+".asm"),"utf8").split(/\r?\n/);
  const base=bank*0x4000, rom=prg.subarray(base,base+0x4000);
  const origin=bank===prg16-1?0xC000:0x8000; // bank7 was disassembled at $C000
  const data=new Uint8Array(0x4000), labels=new Set();
  const st={codeBytes:0,mnCompared:0,mnAgree:0,resync:0,unparsed:0,mismatch:{}};
  let cur=0, curLine=0;
  const MNS=new Set(MN);
  for(let line of asm){
    line=line.replace(/;.*$/,"").trim();
    if(!line) continue;
    // strip leading label "LXXXX:"
    let mm;
    while((mm=line.match(/^L([0-9A-Fa-f]{4}):\s*(.*)$/))){
      const la=parseInt(mm[1],16)-origin;
      if(la>=0&&la<0x4000){ labels.add(la); if(la!==cur){ st.resync++; if(warns++<20)console.log(`bank${bank}: label $${(la+0x8000).toString(16)} at cursor $${(cur+0x8000).toString(16)} — resync`);cur=la; } }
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
    if(!tok||!MNS.has(tok.toLowerCase())){ st.unparsed++; if(warns++<20)console.log(`bank${bank}@$${(cur+0x8000).toString(16)}: unparsed "${line}"`); continue; }
    const op=rom[cur], len=LEN[MD[op]];
    // static cross-check against the da65 disassembly: same opcode *class*?
    st.mnCompared++;
    if(MN[op]===tok.toLowerCase()) st.mnAgree++;
    else { const key=tok.toLowerCase()+"/"+MN[op];
      st.mismatch[key]=(st.mismatch[key]||0)+1;
      if(warns++<20) console.log(`bank${bank}@$${(cur+0x8000).toString(16)}: da65=${tok} rom=${MN[op]} — trust ROM`);
    }
    st.codeBytes+=len;
    cur+=len;
  }
  // runtime-discovered entries (from xcheck --dump-entries), keyed by phys offset
let dyn={};
try{ dyn=JSON.parse(fs.readFileSync(path.join(__dirname,"../translated/dyn_entries.json"),"utf8")).entries||{}; }catch(e){}
// build blocks from labels (+ bank start)
  let nb=0,nops=0,builtFromData=0; const bmeta={};
  const entries=new Set(labels);
  // 运行时证明执行过的入口（machine_xcheck --dump-entries 采集）。其中一部分
  // 落在 da65 判成 .byte 的数据区里（反汇编误判），但 ROM 字节+真跑过就是事实：
  // 这些入口照样建块，把翻译执行覆盖从 99.9% 推向 100%。
  const dynSet=new Set();
  for(const k in dyn){ const p=+k; if(p>=base&&p<base+0x4000){ dynSet.add(p-base); entries.add(p-base); } }
  for(const la of [...entries].sort((a,b)=>a-b)){
    if(la+1>0x4000) continue;
    if(data[la]&&!dynSet.has(la)) continue;   // 数据区里的标签不建块；运行时跑过的例外
    if(data[la]) builtFromData++;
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
  staticCheck.banks[bank]=st;
  meta.banks[bank]={dataEntries:builtFromData, labels:labels.size, dyn:entries.size-labels.size, blocks:nb, instrs:nops, blockMeta:bmeta};
}
fs.writeFileSync(path.join(__dirname,"../translated/blocks.json"),JSON.stringify(blocks));
meta.static=staticCheck;
fs.writeFileSync(path.join(__dirname,"../translated/meta.json"),JSON.stringify(meta));
let tot=0; for(const b in meta.banks) tot+=meta.banks[b].instrs;
let totWarn={compared:0,agree:0,resync:0,unparsed:0}, mis={};
for(const b in staticCheck.banks){ const st=staticCheck.banks[b];
  totWarn.compared+=st.mnCompared; totWarn.agree+=st.mnAgree;
  totWarn.resync+=st.resync; totWarn.unparsed+=st.unparsed;
  for(const k in st.mismatch) mis[k]=(mis[k]||0)+st.mismatch[k]; }
const top=Object.entries(mis).sort((a,b)=>b[1]-a[1]).slice(0,8);
console.log("blocks:",Object.keys(blocks).length,"translated instrs:",tot,"warns:",warns);
console.log(`da65 静态比对: 可比指令条数 ${totWarn.compared}, 助记符同名 ${totWarn.agree}, 差异分类 ${Object.keys(mis).length}`,
  top.map(([k,v])=>`${k}x${v}`).join(" "));
console.log(`label 游标 resync ${totWarn.resync}, 无法解析的行 ${totWarn.unparsed}`);
// (meta summary omitted; see translated/meta.json)
