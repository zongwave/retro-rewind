const fs=require("fs"),zlib=require("zlib");
const W="C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js/workshop";
const disk=fs.readFileSync(W+"/_unzip_probe/Swashbuckler (19xx)(-).dsk");
function hiresIndex(y){return (y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28;}
function writePng(file,bmp,scale,colored){
  const w=280,h=192,sw=w*scale,sh=h*scale;
  const raw=Buffer.alloc((sw*3+1)*sh);
  for(let yy=0;yy<sh;yy++){const sy=yy/scale|0;raw[yy*(sw*3+1)]=0;
    for(let xx=0;xx<sw;xx++){const sx=xx/scale|0;const o=yy*(sw*3+1)+1+xx*3;
      let r=0,g=0,b=0;
      if(colored){const v=bmp[(sy*w+sx)*3];r=v;g=bmp[(sy*w+sx)*3+1];b=bmp[(sy*w+sx)*3+2];}
      else{const v=bmp[sy*w+sx]?255:0;r=g=b=v;}
      raw[o]=r;raw[o+1]=g;raw[o+2]=b;}}
  const crct=(function(){var t=new Uint32Array(256);for(var n=0;n<256;n++){var c=n;for(var k=0;k<8;k++){c=(c&1)?(0xedb88320^(c>>>1)):(c>>>1);}t[n]=c>>>0;}return t;})();
  const crc32=bb=>{let c=0xffffffff;for(const x of bb)c=crct[(c^x)&255]^(c>>>8);return (c^0xffffffff)>>>0;};
  const chk=(ty,d)=>{const l=Buffer.alloc(4);l.writeUInt32BE(d.length);const cr=Buffer.alloc(4);cr.writeUInt32BE(crc32(Buffer.concat([Buffer.from(ty),d])));return Buffer.concat([l,Buffer.from(ty),d,cr]);};
  const ih=Buffer.alloc(13);ih.writeUInt32BE(sw,0);ih.writeUInt32BE(sh,4);ih[8]=8;ih[9]=2;
  fs.writeFileSync(file,Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chk("IHDR",ih),chk("IDAT",zlib.deflateSync(raw,{level:9})),chk("IEND",Buffer.alloc(0))]));
}
function render(startSec,lsbFirst,mode,bit7mask){
  const page=Buffer.alloc(8192);
  for(let i=0;i<32;i++){const src=(startSec+i)*256;disk.copy(page,i*256,src,src+256);}
  const bmp=new Uint8Array(mode==="color"?280*192*3:280*192);
  for(let y=0;y<192;y++){const base=hiresIndex(y);
    for(let c=0;c<40;c++){const byte=page[base+c]&~bit7mask;
      for(let k=0;k<7;k++){const on=(byte>>(lsbFirst?k:6-k))&1;
        if(mode==="color")bmp[(y*280+c*7+k)*3]=on?255:0;else bmp[y*280+c*7+k]=on;}}}
  return {bmp,page};
}
fs.mkdirSync(W+"/gallery_bitorder",{recursive:true});
for(const sec of [112]){
  for(const lsb of [true,false]){
    const r=render(sec,lsb,"gray",0);
    writePng(W+"/gallery_bitorder/s"+sec+"_"+(lsb?"lsb":"msb")+".png",r.bmp,3,false);
    const r2=render(sec,lsb,"gray",0x80);
    writePng(W+"/gallery_bitorder/s"+sec+"_"+(lsb?"lsb":"msb")+"_noflag.png",r2.bmp,3,false);
  }
}
console.log("done");
