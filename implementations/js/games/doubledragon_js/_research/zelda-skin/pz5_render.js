// render dumped screen (nt0+attr+chr+pal) to 256x240 PNG
const fs=require("fs"),zlib=require("zlib");
const P=process.argv[2];
const nt=fs.readFileSync(P+"_nt0.bin"), at=fs.readFileSync(P+"_nt0attr.bin"), chr=fs.readFileSync(P+"_chr.bin"), pal=fs.readFileSync(P+"_pal.bin");
const NES=[0x66,66,66, 0,0,188, 0,0,220, 84,0,220, 168,0,168, 192,0,60, 168,40,0, 120,84,0, 40,96,0, 0,112,44, 0,84,40, 0,60,88, 60,60,60, 0,0,0, 0,0,0, 0,0,0,
128,128,128, 0,108,252, 108,68,248, 188,44,248, 232,44,192, 240,68,80, 212,104,28, 160,140,0, 100,168,24, 44,180,72, 48,160,120, 60,128,160, 104,104,104, 0,0,0, 0,0,0, 0,0,0,
172,172,172, 60,148,252, 140,112,252, 212,100,252, 252,96,208, 252,116,104, 244,156,72, 196,188,44, 132,208,84, 92,220,132, 100,200,180, 124,172,208, 168,168,168, 0,0,0, 0,0,0, 0,0,0,
172,172,172, 144,196,252, 196,172,252, 240,160,252, 252,160,228, 252,180,164, 252,208,144, 228,220,132, 184,236,140, 152,244,172, 160,232,212, 176,212,232, 204,204,204, 0,0,0, 0,0,0, 0,0,0];
const W=256,H=240, px=Buffer.alloc(W*H*3);
for(let y=0;y<30;y++)for(let x=0;x<32;x++){
  const t=nt[y*32+x], atb=at[(y>>2)*8+(x>>2)], palIdx=((atb>>((y&2)+(x>>1&1)))&3)*4;
  const flip=(t>=0x40&&t<0x80)?1:0; // pattern select: use $0000 for <0x100 via slot map; approx: page = t<0x10? 0 : (t<0x20?1:...) — just draw by &0xFF low page set
  for(let yy=0;yy<8;yy++)for(let xx=0;xx<8;xx++){
    const off=(t*16)+(flip?(7-yy):yy); const lo=chr[off],hi=chr[off+8];
    let b=((lo>>(7-xx))&1)|(((hi>>(7-xx))&1)<<1); if(flip)b^=3;
    const pc=b===0?pal[0]:pal[palIdx+b];
    const rgb=NES[(pc&0x3f)*3]!==undefined?[NES[(pc&0x3f)*3],NES[(pc&0x3f)*3+1],NES[(pc&0x3f)*3+2]]:[0,0,0];
    const o=(((y*8+yy)*W)+(x*8+xx))*3; px[o]=NES[(pc&0x3f)*3];px[o+1]=NES[(pc&0x3f)*3+1];px[o+2]=NES[(pc&0x3f)*3+2];
  }
}
const raw=Buffer.alloc(H*(W*3+1)); for(let y=0;y<H;y++){ raw[y*(W*3+1)]=0; px.copy(raw,y*(W*3+1)+1,y*W*3,(y+1)*W*3); }
let CRCT=null;function crc32(b){if(!CRCT){CRCT=new Int32Array(256);for(let n=0;n<256;n++){let c=n;for(let k=0;k<8;k++)c=(c&1)?(0xEDB88320^(c>>>1)):(c>>>1);CRCT[n]=c;}}let c=~0;for(const x of b)c=CRCT[(c^x)&0xff]^(c>>>8);return ~c;}
const mk=(t,d)=>{const l=Buffer.alloc(4);l.writeUInt32BE(d.length);const td=Buffer.concat([Buffer.from(t),d]);const c=Buffer.alloc(4);c.writeUInt32BE(crc32(td)>>>0);return Buffer.concat([l,td,c]);};
const ih=Buffer.alloc(13);ih.writeUInt32BE(W,0);ih.writeUInt32BE(H,4);ih[8]=8;ih[9]=2;
fs.writeFileSync(P+".png",Buffer.concat([Buffer.from("89504e470d0a1a0a","hex"),mk("IHDR",ih),mk("IDAT",zlib.deflateSync(raw)),mk("IEND",Buffer.alloc(0))]));
console.log(P+".png");
