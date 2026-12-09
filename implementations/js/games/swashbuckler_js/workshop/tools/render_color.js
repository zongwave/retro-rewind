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
const COL={K:[4,2,4],W:[252,254,252],B:[4,2,252],O:[252,130,4],G:[4,254,4],M:[252,2,252]};
function renderColor(startSec){
  const page=Buffer.alloc(8192);
  for(let i=0;i<32;i++)disk.copy(page,i*256,(startSec+i)*256,(startSec+i)*256+256);
  const rgb=new Uint8Array(280*192*3);
  for(let y=0;y<192;y++){
    const base=hiresIndex(y);
    for(let x=0;x<280;x+=2){
      const i1=(x/7)|0,i2=((x+1)/7)|0;
      const b1=page[base+i1],b2=page[base+i2];
      const on1=(b1>>(x-7*i1))&1,on2=(b2>>(x+1-7*i2))&1;
      const fl=(b1>>7)&1,fr=(b2>>7)&1;
      const ph=(x%4)===0?0:2;
      let h1=[COL.K,COL.K],
          // pair color assignment:
          c1=COL.K,c2=COL.K;
      if(fl&&!fr){ c1= ph===0?COL.B:COL.O; }
      else if(!fl&&fr){ c2= ph===0?COL.G:COL.M; }
      else if(fl&&fr){ if(ph===0){c1=COL.W;c2=COL.W;}else{c1=COL.G;c2=COL.M;} }
      else { c1=COL.W;c2=COL.W; } // flags 00: mono white
      if(!on1)c1=COL.K; if(!on2)c2=COL.K;
      rgb[(y*280+x)*3]=c1[0];rgb[(y*280+x)*3+1]=c1[1];rgb[(y*280+x)*3+2]=c1[2];
      rgb[(y*280+x+1)*3]=c2[0];rgb[(y*280+x+1)*3+1]=c2[1];rgb[(y*280+x+1)*3+2]=c2[2];
    }
  }
  return rgb;
}
fs.mkdirSync(W+"/gallery_color",{recursive:true});
const rgb=renderColor(112);
writePng(W+"/gallery_color/title_color.png",rgb,280,192,3);
console.log("wrote gallery_color/title_color.png");
