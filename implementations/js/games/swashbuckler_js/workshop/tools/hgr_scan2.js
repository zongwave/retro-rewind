'use strict';
// P4-a: 全扇区窗口扫描（bit0=左 正确口径），联系表输出，找实机美术页。
const fs=require("fs"), path=require("path"), zlib=require("zlib");
const ROOT="C:/Zong/Code/retro-rewind/implementations/js";
const HGR=require(ROOT+"/machines/systems/apple2/hgr.js");
const IMG=process.argv[2], OUT=process.argv[3]||"gallery_scan2";
const disk=fs.readFileSync(IMG);
function crc32of(b){const t=new Uint32Array(256);for(var n=0;n<256;n++){var c=n;for(var k=0;k<8;k++)c=(c&1)?(0xedb88320^(c>>>1)):(c>>>1);t[n]=c>>>0;}let x=0xffffffff;for(const v of b)x=t[(x^v)&255]^(x>>>8);return (x^0xffffffff)>>>0;}
function chk(ty,d){const l=Buffer.alloc(4);l.writeUInt32BE(d.length);const cr=Buffer.alloc(4);cr.writeUInt32BE(crc32of(Buffer.concat([Buffer.from(ty),d])));return Buffer.concat([l,Buffer.from(ty),d,cr]);}
function writePng(file,rgb,w,h,scale){
  const sw=w*scale,sh=h*scale,raw=Buffer.alloc((sw*3+1)*sh);
  for(let yy=0;yy<sh;yy++){raw[yy*(sw*3+1)]=0;for(let xx=0;xx<sw;xx++){const sx=(xx/scale)|0,sy=(yy/scale)|0;const o=yy*(sw*3+1)+1+xx*3;
    rgb? (raw[o]=rgb[(sy*w+sx)*3],raw[o+1]=rgb[(sy*w+sx)*3+1],raw[o+2]=rgb[(sy*w+sx)*3+2]):(raw[o]=raw[o+1]=raw[o+2]=255);}}
  const ih=Buffer.alloc(13);ih.writeUInt32BE(sw,0);ih.writeUInt32BE(sh,4);ih[8]=8;ih[9]=2;
  fs.writeFileSync(file,Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chk("IHDR",ih),chk("IDAT",zlib.deflateSync(raw,{level:9})),chk("IEND",Buffer.alloc(0))]));
}
const out=path.join(path.dirname(IMG),OUT);
fs.mkdirSync(out,{recursive:true});
const res=[];
for(let s=0;s+8192<=disk.length;s+=256){
  const sec=s/256;
  if(sec>=110&&sec<=114) continue; // 已知标题页窗口附近
  const pg=disk.subarray(s,s+8192);
  const mono=HGR.renderHiresMono(pg);
  let on=0,e=0;
  for(let y=0;y<192;y++)for(let x=0;x<280;x++){const v=mono[y*280+x];on+=v;
    if(x>0&&mono[y*280+x-1]!==v)e++; if(y>0&&mono[(y-1)*280+x]!==v)e++;}
  const pct=on/(280*192);
  if(pct<0.04||pct>0.92)continue;
  res.push({sec,pct,e,q:on-e});
}
res.sort((a,b)=>b.q-a.q);
console.log(res.slice(0,24).map(r=>`s${r.sec} pct=${(r.pct*100).toFixed(1)} e=${r.e} q=${r.q}`).join("\n"));
// 联系表：top24 各渲彩色 140x96 拼 6x4
const TW=140,TH=96,cols=6,rows=4;
const sheet=new Uint8Array(TW*cols*TH*rows*3);
for(let i=0;i<Math.min(24,res.length);i++){
  const pg=disk.subarray(res[i].sec*256,res[i].sec*256+8192);
  const rgb=HGR.renderHires(pg);
  const ox=(i%cols)*TW,oy=((i/cols)|0)*TH;
  for(let y=0;y<TH;y++)for(let x=0;x<TW;x++){
    const sxx=x*2,syy=y*2,d=((oy+y)*TW*cols+(ox+x))*3;
    sheet[d]=rgb[(syy*280+sxx)*3];sheet[d+1]=rgb[(syy*280+sxx)*3+1];sheet[d+2]=rgb[(syy*280+sxx)*3+2];
  }
}
writePng(path.join(out,"sheet_top24.png"),sheet,TW*cols,TH*rows,2);
fs.writeFileSync(path.join(out,"top.json"),JSON.stringify(res.slice(0,24),null,1));
console.log("sheet ->",out);
