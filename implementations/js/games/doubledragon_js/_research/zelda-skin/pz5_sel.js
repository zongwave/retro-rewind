// P-Z5: dump select-screen state at frame F (default l4 f1500)
// usage: node pz5_sel.js [tape] [F] [outprefix]
const fs=require("fs"),crypto=require("crypto"),path=require("path"),zlib=require("zlib");
const G=(()=>{const s=process.argv.find(x=>x.startsWith("root="));return s?s.slice(5):require("path").join(__dirname,"../..");})();
const a=(i,d)=>process.argv[i]!==undefined?process.argv[i]:d;
const TAPE=a(2,"tape_play_l4.json"), F=+a(3,1500), OUTP=a(4,"/tmp/pz5/sel");
const ROM=require(G+"/workshop/tools/rom_image.js").readRom([]);
const m=new (require(G+"/workshop/boards/dd2/machine.js").Machine)(ROM);
m.enableCompiled(G+"/gen/dd2.prg.gen.js",{codeConst:G+"/gen/dd2.codeconst.gen.js",ranges:G+"/gen/dd2.code.ranges.json",erase:true,idiom:require(G+"/idiom/index.js")});
const doc=JSON.parse(fs.readFileSync(path.join(G,"workshop/tapes",TAPE),"utf8"));
const pokes=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes]));
for(let f=0;f<=F;f++){ m.setButtons(1,doc.frames[f]|0); if(doc.frames2) m.setButtons(2,doc.frames2[f]|0); m.frame();
  if(pokes.has(f)) for(const [x,v] of pokes.get(f)) m.bus.mem[x]=v; }
const v=m.ppu.vramMem, mem=m.bus.mem;
const put=(n,b)=>fs.writeFileSync(OUTP+n,Buffer.from(b));
put("_nt0.bin",v.subarray(0x2000,0x2400)); put("_nt0attr.bin",v.subarray(0x23C0,0x2400));
put("_nt1.bin",v.subarray(0x2800,0x2C00));
put("_pal.bin",v.subarray(0x3F00,0x3F20));
put("_oam.bin",mem.subarray(0x200,0x300));
put("_chr.bin",v.subarray(0,0x2000));
put("_zp.bin",mem.subarray(0,0x100)); put("_pg0.bin",mem.subarray(0x400,0x800));
fs.writeFileSync(OUTP+"_meta.txt",`tape=${TAPE} F=${F} chr=${m.mmc3.chr.join(".")} prg=${Array.from(m.mmc3.prg).join(".")}\n`);
// nametable tile grid, 32 cols
let rows=[];
for(let y=0;y<30;y++){ let s=""; for(let x=0;x<32;x++) s+=(v[0x2000+y*32+x]<16?"0":"")+v[0x2000+y*32+x].toString(16)+" "; rows.push(String(y).padStart(2)+" "+s); }
fs.writeFileSync(OUTP+"_nt0.txt",rows.join("\n")+"\n");
// PNG contact sheet of pattern $0000-$1FFF (256 tiles 16x16 grid) with palettes
const pal=[]; for(let i=0;i<32;i++){ const idx=v[0x3f00+i]&0x3f; const r=[0,203,33,206,66,98,98,68][0]; pal.push(null); }
const NES=[[0x66,66,66],[0,0,188],[0,0,220],[84,0,220],[168,0,168],[192,0,60],[168,40,0],[120,84,0],[40,96,0],[0,112,44],[0,84,40],[0,60,88],[60,60,60],[0,0,0],[0,0,0],[0,0,0],
[128,128,128],[0,108,252],[108,68,248],[188,44,248],[232,44,192],[240,68,80],[212,104,28],[160,140,0],[100,168,24],[44,180,72],[48,160,120],[60,128,160],[104,104,104],[0,0,0],[0,0,0],[0,0,0],
[172,172,172],[60,148,252],[140,112,252],[212,100,252],[252,96,208],[252,116,104],[244,156,72],[196,188,44],[132,208,84],[92,220,132],[100,200,180],[124,172,208],[168,168,168],[0,0,0],[0,0,0],[0,0,0],
[172,172,172],[144,196,252],[196,172,252],[240,160,252],[252,160,228],[252,180,164],[252,208,144],[228,220,132],[184,236,140],[152,244,172],[160,232,212],[176,212,232],[204,204,204],[0,0,0],[0,0,0],[0,0,0]];
const W=128,H=128; const px=Buffer.alloc(W*H*3);
for(let t=0;t<256;t++){ const tx=(t%16)*8, ty=((t/16)|0)*8;
  const col=(t>>4)&3; // row-of-grid = palette index
  for(let yy=0;yy<8;yy++){ const lo=v[t*16+yy],hi=v[t*16+8+yy];
    for(let xx=0;xx<8;xx++){ const b=((lo>>(7-xx))&1)|(((hi>>(7-xx))&1)<<1);
      const pc=(b===0)?0x0f:(col*4+b); const rgb=NES[pal2rgb(pc)];
      function pal2rgb(pc){ return pc; }
      const o=((ty+yy)*W+tx+xx)*3; px[o]=rgb[0];px[o+1]=rgb[1];px[o+2]=rgb[2]; } } }
function NESpx(pc){ return NES[pc&0x3f]; }
// redo with NESpx
for(let t=0;t<256;t++){ const tx=(t%16)*8, ty=((t/16)|0)*8; const col=(t>>4)&3;
  for(let yy=0;yy<8;yy++){ const lo=v[t*16+yy],hi=v[t*16+8+yy];
    for(let xx=0;xx<8;xx++){ const b=((lo>>(7-xx))&1)|(((hi>>(7-xx))&1)<<1);
      const pc=(b===0)?0x0f:(col*4+b); const rgb=NES[pc&0x3f];
      const o=((ty+yy)*W+tx+xx)*3; px[o]=rgb[0];px[o+1]=rgb[1];px[o+2]=rgb[2]; } } }
// png encode
const raw=Buffer.alloc(H*(W*3+1)); for(let y=0;y<H;y++){ raw[y*(W*3+1)]=0; px.copy(raw,y*(W*3+1)+1,y*W*3,(y+1)*W*3); }
const chunks=[Buffer.from("89504e470d0a1a0a","hex")];
const mk=(type,data)=>{ const len=Buffer.alloc(4); len.writeUInt32BE(data.length);
  const td=Buffer.concat([Buffer.from(type),data]); const crc=Buffer.alloc(4);
  crc.writeUInt32BE(crc32(td)>>>0); return Buffer.concat([len,td,crc]); };
let CRCT=null; function crc32(buf){ if(!CRCT){ CRCT=new Int32Array(256);
  for(let n=0;n<256;n++){ let c=n; for(let k=0;k<8;k++) c=(c&1)?(0xEDB88320^(c>>>1)):(c>>>1); CRCT[n]=c; } }
  let c=~0; for(const b of buf) c=CRCT[(c^b)&0xff]^(c>>>8); return ~c; }
const ihdr=Buffer.alloc(13); ihdr.writeUInt32BE(W,0); ihdr.writeUInt32BE(H,4); ihdr[8]=8; ihdr[9]=2;
chunks.push(mk("IHDR",ihdr),mk("IDAT",zlib.deflateSync(raw)),mk("IEND",Buffer.alloc(0)));
fs.writeFileSync(OUTP+"_pat.png",Buffer.concat(chunks));
console.log(OUTP+" dumped F="+F+" chr="+m.mmc3.chr.join("."));
