"use strict";
/* G2 地道层选区工具④（批量收编候选生成器）：
 * 在指定 phys 区间里，用"热址播种 + 种子线性扫描(跟随分支/跳转/JSR 回落)"
 * 把未证热代码切成"例程候选块"，并为每块产出可直接落盘的登记素材：
 *   entryPhys / spans(按指令边界合并的连续区间，可与已证 span 让位) /
 *   证据摘要（zp 读写集、JSR 出口、出块方式 RTS/JMP/落穿、静态调用者） /
 *   机械候选名（评审时必须人工改成真实用途名，禁止原样入账）。
 * 本工具只生成素材，不改任何 idiom 文件——登记三处与闸门仍由人执行。
 * 用法: node tools/idiom_bulk.js <hist1.bin> [hist2...] --range loHi --seedheat 50 [--top 12] [--verbose]
 */
const fs=require("fs"),path=require("path");
const GEN=path.join(__dirname,"../game/gen/dd2.prg.gen.js");
const MODS=require(path.join(__dirname,"../../idiom/index.js"));
const {buildRom}=require("./rom_image.js");
const N=1<<17;
const args=process.argv.slice(2);
function opt(n,d){const i=args.indexOf(n);return i>=0?args[i+1]:d;}
const rI=args.indexOf("--range");
if(rI<0) throw new Error("需要 --range <physLo> <physHi>");
const LO=parseInt(args[rI+1],16), HI=parseInt(args[rI+2],16);
const SEEDHEAT=parseInt(opt("--seedheat","50"),10);
const TOP=parseInt(opt("--top","12"),10);
const VERBOSE=args.includes("--verbose");
const skip=new Set([rI+1,rI+2]);
for(const o of ["--seedheat","--top"]){const i=args.indexOf(o); if(i>=0) skip.add(i+1);}
const files=args.filter((a,i)=>!a.startsWith("--")&&!skip.has(i));
if(!files.length) throw new Error("需要至少一个 hotmap .bin");
const f64=p=>{const b=fs.readFileSync(p);return new Float64Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));};
const h=f64(files[0]); for(let k=1;k<files.length;k++){const g=f64(files[k]);for(let i=0;i<N;i++)h[i]+=g[i];}
// —— ROM 与已证 span ——
const img=buildRom(); const off=16+((img[6]&4)?16:0); const P=img.subarray(off,off+img[4]*16384);
const ID=new Uint8Array(N);
for(const m of MODS) for(const rt of m.routines) for(const [a,b] of rt.spans) ID.fill(1,a,Math.min(b,N));
const logOf=ph=>ph>=0x1C000?ph-0x10000:0x8000+(ph%0x4000);
// —— 指令长度表（标准 6502；非法/未定义按 1 计，遇到即断链） ——
const LEN=new Uint8Array(256);
{const t=[3,1,3,3,2,2,3,2,1,0,3,0,4,4,4,2,3,1,3,3,2,2,3,2,1,4,3,4,4,4,4,2,
           3,1,3,3,2,2,3,2,1,3,3,3,2,2,3,2,3,1,3,3,4,2,4,2,1,4,3,4,2,2,3,2,
           3,1,3,3,2,2,3,2,1,3,3,3,2,2,3,2,3,1,3,3,2,2,3,2,1,3,3,3,2,2,3,2,
           3,1,3,3,2,2,3,2,1,3,3,3,2,2,3,2,3,1,3,3,2,2,3,2,1,3,3,3,2,2,3,2,
           2,1,2,2,2,2,2,2,1,3,2,3,2,3,2,2,2,1,2,2,2,2,2,2,1,4,2,4,2,3,2,2,
           2,1,3,3,2,2,3,2,1,3,2,3,2,3,3,2,2,1,2,2,2,2,2,2,1,4,2,4,3,4,3,2,
           2,1,2,2,2,2,2,2,1,3,2,2,2,2,2,2,2,1,2,2,2,2,2,2,1,3,2,2,2,2,2,2,
           2,1,2,2,2,2,2,2,1,3,2,2,2,2,2,2,2,1,2,2,2,2,2,2,1,3,2,2,2,2,2,2];
 for(let i=0;i<256;i++) LEN[i]=t[i]||1;}
const TERM=new Set([0x40,0x60,0x00]);          // RTI RTS BRK
const JAM=new Set([0x02,0x12,0x22,0x32,0x42,0x52,0x72,0x92,0xB2,0xD2,0xF2]); // 非法 opcode(执行即死机)
const ABSJMP=new Set([0x4C,0x6C]);
function physTarget(op,addr,len){ // 绝对/相对目标（逻辑→物理按 log→phys 同 bank 假定，跨 bank 则返回 -1）
  const log=logOf(addr);
  if(op===0x4C||op===0x6C){ const t=P[addr+1]|(P[addr+2]<<8); return logToPhys(t,addr); }
  if([0x10,0x30,0x50,0x70,0x90,0xB0,0xD0,0xF0,0x20,0x80].includes(op)){
    let d=P[addr+1]; if(d>127) d-=256; return addr+len+d; }
  return -1;
}
const PWIN=[[0x8000,0x0000],[0xA000,0x4000],[0xC000,0x8000],[0xE000,0xC000],
            [0x8000,0x10000],[0xA000,0x14000],[0x8000,0x18000],[0xC000,0x1C000]];
function logToPhys(log,likePhys){ // 按"同窗口类"近似：选与 likePhys 逻辑窗口同址的物理窗
  const wantLog=logOf(likePhys)&0xF000;
  for(const [wl,wp] of PWIN) if(wl===wantLog && (wp>>14)===(likePhys>>14)-((likePhys>>14)>=4?0:0)){}
  for(const [wl,wp] of PWIN) if(wl===wantLog && (likePhys>=0x1C000)===(wp>=0x1C000)) return wp+(log-wl);
  for(const [wl,wp] of PWIN) if(wl===wantLog) return wp+(log-wl);
  return -1;
}
// —— 播种：区间内热且未证的址 ——
const seeds=[]; for(let p=LO;p<=HI;p++) if(h[p]>=SEEDHEAT && !ID[p]) seeds.push(p);
seeds.sort((a,b)=>h[b]-h[a]);
const seen=new Uint8Array(N); const blobs=[];
for(const s0 of seeds){
  if(ID[s0]||seen[s0]) continue;
  const stack=[s0]; const visited=[];
  while(stack.length){
    const a=stack.pop(); if(a<LO||a>HI||seen[a]||ID[a]) continue;
    const op=P[a]; const len=LEN[op]; if(JAM.has(op)) break;   // 只断在非法 opcode（1 字节隐含指令要正常续走）
    seen[a]=1; visited.push(a);
    if(TERM.has(op)) continue;
    // 只跟进"确曾被执行"的目标/续址（h>0）：避免将分支误析出的伪指令混进块
    const hot=(x)=>x>=0&&x<N&&h[x]>0;
    if(op===0x4C||op===0x6C){ const t=physTarget(op,a,len); if(hot(t)) stack.push(t); continue; }
    const isBr=[0x10,0x30,0x50,0x70,0x90,0xB0,0xD0,0xF0].includes(op);
    if(isBr){ const t=physTarget(op,a,len); if(hot(t)) stack.push(t); if(hot(a+len)) stack.push(a+len); continue; }
    if(hot(a+len)) stack.push(a+len);
  }
  if(visited.length) blobs.push(visited.sort((a,b)=>a-b));
}
// —— 块素材：区间合并 + 证据摘要 ——
function mergeIspans(vs){ const out=[]; let s=-1,e=-1;
  for(const a of vs){ const len=LEN[P[a]];
    if(s<0){ s=a; e=a+len; continue; }
    if(a>e){ out.push([s,e]); s=a; e=a+len; continue; }
    if(a+len>e) e=a+len; }
  if(s>=0) out.push([s,e]); return out; }
function callersOf(logTarget){ const lo=logTarget&0xFF,hi=logTarget>>8; const r=[];
  for(let p=0;p+2<P.length;p++) if(P[p+1]===lo&&P[p+2]===hi&&(P[p]===0x20||P[p]===0x4C)) r.push((P[p]===0x20?"JSR$":"JMP$")+logOf(p).toString(16));
  return r; }
const report=blobs.map(vs=>{
  const heat=vs.reduce((a,v)=>a+h[v],0);
  const spans=mergeIspans(vs);
  const rd=new Set(),wr=new Set(),jsr=new Set(); let exits=new Set();
  for(const a of vs){ const op=P[a],len=LEN[op];
    const zp=(v)=>v<0x100?v:(v>=0x1C00&&v<=0x1FF)?v:null;
    if(len>=2){ const m=op&0x1F; let ad=-1;
      if([2,6,0x0E,0x1E,0x1A].includes(op)) ad=-1;
      if(len===2&&op!==0x20&&op!==0x4C&&op!==0x6C&&!TERM.has(op)&&![0x10,0x30,0x50,0x70,0x90,0xB0,0xD0,0xF0,0x80].includes(op)) ad=P[a+1];
      if(len===3&&m<0x1D&&!(op&0x20)===false){}
      if(len===3&&![0x20,0x4C,0x6C].includes(op)){ ad=P[a+1]|(P[a+2]<<8); }
      if(ad>=0){ const z=zp(ad); if(z!=null){ const isW=(op&0x0F)===0x0C||[0x80,0x81,0x82,0x83,0x84,0x85,0x86,0x87,0x8E,0x8F,0x9C,0x9D].includes(op)||[0xE6,0xEE,0xC6,0xCE,0xFE,0xDE,0x76,0x56,0x16,0x36,0xD6,0xF6].includes(op);
        (isW?wr:rd).add("$"+z.toString(16).padStart(2,"0")); } }
      if(op===0x20) jsr.add("$"+(logToPhys(P[a+1]|(P[a+2]<<8),a)>=0?logOf(logToPhys(P[a+1]|(P[a+2]<<8),a)):(P[a+1]|(P[a+2]<<8))).toString(16));
    }
    if(TERM.has(op)) exits.add(op===0x60?"RTS":op===0x40?"RTI":"TERM");
    if(op===0x4C) exits.add("JMP出块");
  }
  for(const a of vs){ const nx=a+LEN[P[a]]; if(nx<0||nx>=N) continue;
    if((nx<LO||nx>HI)||ID[nx]){
      const nxt = (nx<LO||nx>HI) ? (nx>=0&&nx<N&&h[nx]>0?"落穿$"+logOf(nx).toString(16):(nx<LO||nx>HI?"落穿出区$"+logOf(nx).toString(16):"落穿$"+logOf(nx).toString(16)))
                                 : "落穿已证$"+logOf(nx).toString(16);
      exits.add(nxt); } }
  for(const a of vs){ const op=P[a]; if(op===0x4C){ const t=logToPhys(P[a+1]|(P[a+2]<<8),a);
      if(t>=0&&(t<LO||t>HI||ID[t])) exits.add("JMP"+(ID[t]?"已证":"")+"$"+logOf(t).toString(16)); } }
  return {entry:vs[0],heat,n:vs.length,spans,rd,wr,jsr,exits};
}).sort((a,b)=>b.heat-a.heat);
console.log("# 候选块 "+report.length+" 个（区间 phys$"+LO.toString(16)+"-$"+HI.toString(16)+"，播种热阈 "+SEEDHEAT+"）");
for(const r of report.slice(0,TOP)){
  const e=r.entry;
  console.log("\n== phys$"+e.toString(16)+" log$"+logOf(e).toString(16)+" instr"+r.n+" heat"+Math.round(r.heat));
  console.log("   spans: "+r.spans.map(s=>"[0x"+s[0].toString(16)+",0x"+s[1].toString(16)+")").join(", "));
  console.log("   callers: "+callersOf(logOf(e)).slice(0,8).join(" ")||"(无静态点)");
  console.log("   wr:"+[...r.wr].slice(0,14).join(",")+"  rd:"+[...r.rd].slice(0,14).join(","));
  console.log("   jsr:"+[...r.jsr].slice(0,10).join(",")+"  exits:"+[...r.exits].slice(0,8).join(","));
  if(VERBOSE) for(const a of r.spans) console.log("   ["+a[0].toString(16)+","+a[1].toString(16)+")");
}
if(args.includes("--emit")){
  console.log("\n// ——— 可粘贴骨架（NAME/DOC 必须人工改成真实用途名，禁止原样入账）———");
  for(const r of report.slice(0,TOP)){
    const sp=r.spans.map(x=>"[0x"+x[0].toString(16)+", 0x"+x[1].toString(16)+"]").join(", ");
    const doc="写 "+[...r.wr].slice(0,6).join("/")+" 读 "+[...r.rd].slice(0,6).join("/")
      +" 汇 "+[...r.exits].slice(0,3).join("/")+(r.jsr.size?"; JSR "+[...r.jsr].slice(0,4).join("/"):"");
    const q=String.fromCharCode(34);
    console.log(["const NAME = {",
      "  name: "+q+"NAME"+q+",",
      "  entryPhys: 0x"+r.entry.toString(16)+",",
      "  spans: ["+sp+"],",
      "  doc: "+q+doc+q+",",
      "};",
      "    0x"+r.entry.toString(16)+": makeShell(()=>X.gen[0x"+r.entry.toString(16)+"], 0x"+r.entry.toString(16)+", NAME.spans, "+q+"__idio_XXXX"+q+"),"].join("\n"));
  }
}
