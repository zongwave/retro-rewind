const fs=require("fs"),zlib=require("zlib");
const W="C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js/workshop";
const disk=fs.readFileSync(W+"/_unzip_probe/Swashbuckler (19xx)(-).dsk");
function hiresIndex(y){return (y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28;}
function crc32of(buf){const t=new Uint32Array(256);for(var n=0;n<256;n++){var c=n;for(var k=0;k<8;k++)c=(c&1)?(0xedb88320^(c>>>1)):(c>>>1);t[n]=c>>>0;}let x=0xffffffff;for(const b of buf)x=t[(x^b)&255]^(x>>>8);return (x^0xffffffff)>>>0;}
function chk(ty,d){const l=Buffer.alloc(4);l.writeUInt32BE(d.length);const cr=Buffer.alloc(4);cr.writeUInt32BE(crc32of(Buffer.concat([Buffer.from(ty),d])));return Buffer.concat([l,Buffer.from(ty),d,cr]);}
function writePng(file,rgb,w,h,scale){
  const sw=w*scale,sh=h*scale,raw=Buffer.alloc((sw*3+1)*sh);
  for(let yy=0;yy<sh;yy++){const sy=(yy/scale)|0;raw[yy*(sw*3+1)]=0;
    for(let xx=0;xx<sw;xx++){const sx=(xx/scale)|0;const o=yy*(sw*3+1)+1+xx*3;
      raw[o]=rgb[(sy*w+sx)*3];raw[o+1]=rgb[(sy*w+sx)*3+1];raw[o+2]=rgb[(sy*w+sx)*3+2];}}
  const ih=Buffer.alloc(13);ih.writeUInt32BE(sw,0);ih.writeUInt32BE(sh,4);ih[8]=8;ih[9]=2;
  fs.writeFileSync(file,Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chk("IHDR",ih),chk("IDAT",zlib.deflateSync(raw,{level:9})),chk("IEND",Buffer.alloc(0))]));
}
const BLK=[0,0,0],WHT=[255,255,255],GRN=[49,210,0],PUR=[206,45,255],ORG=[255,86,0],BLU=[0,169,255];
// cell = 2 pixels (x even, x+1); byte pair g = floor(x/14)
// key=fL*2+fR ; row = g%2 ; variant A: g%2==0 -> {1:PUR? use fL..}
// key 01 => GRN(row0)/ORG(row1) ; key 10 => PUR(row0)/BLU(row1) [orient A]
function renderColor(startSec,orient){
  const page=Buffer.alloc(8192);
  for(let i=0;i<32;i++)disk.copy(page,i*256,(startSec+i)*256,(startSec+i)*256+256);
  const rgb=new Uint8Array(280*192*3);
  for(let y=0;y<192;y++){
    const base=hiresIndex(y);
    for(let x=0;x<280;x+=2){
      const i1=(x/7)|0,i2=((x+1)/7)|0;
      const b1=page[base+i1],b2=page[base+i2];
      const on1=(b1>>(x-7*i1))&1,on2=(b2>>(x+1-7*i2))&1;
      let fL=(b1>>7)&1,fR=(b2>>7)&1;
      if(orient==="B"){const t=fL;fL=fR;fR=t;}
      const g=(x/14)|0, row=g&1;
      const key=fL*2+fR;
      let col;
      if(key===3)col=WHT;
      else if(key===0)col=WHT;      // lit pixel without flags = white (luma)
      else if(key===1)col=row?ORG:GRN;
      else col=row?BLU:PUR;
      const c1=on1?col:BLK, c2=on2?col:BLK;
      rgb[(y*280+x)*3]=c1[0];rgb[(y*280+x)*3+1]=c1[1];rgb[(y*280+x)*3+2]=c1[2];
      rgb[(y*280+x+1)*3]=c2[0];rgb[(y*280+x+1)*3+1]=c2[1];rgb[(y*280+x+1)*3+2]=c2[2];
    }
  }
  return rgb;
}
fs.mkdirSync(W+"/gallery_color",{recursive:true});
writePng(W+"/gallery_color/title_A.png",renderColor(112,"A"),280,192,3);
writePng(W+"/gallery_color/title_B.png",renderColor(112,"B"),280,192,3);
console.log("done");
