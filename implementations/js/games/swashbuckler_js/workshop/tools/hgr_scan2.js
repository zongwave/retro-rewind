'use strict';
// P4-a: 全扇区窗口扫描（bit0=左 正确口径），联系表输出，找实机美术页。
// v3: 联系表 = 与标题页(s112)色板直方图重叠>=0.75 的滑窗族 + s112 参考格，按扇区升序、逐格标 sNNN。
//     旧版按 q=on-e 排序的 top24 混入代码噪声页(s263-285)与目录静态(s0-23)，且缩略图只取偶数列砍半色对相位，
//     看起来「行列错位」；实际高占比窗口全是标题页 8KB 的位移视图（HGR 8行组交织 ⇒ 行组旋转+列位移），
//     不是独立精灵。半尺寸采样改 2x2 均值。判定依据直方图重叠而非 on/边缘密度（后者无法区分目录静态）。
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
// —— 扫描统计（证据：全盘窗口排名）——
const res=[];
for(let s=0;s+8192<=disk.length;s+=256){
  const sec=s/256;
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
// —— 色度签名分类（实测标定）——
// 标题页及其位移窗：chroma 中 blue+dimBlue≈0.70、violet 份额<=0.06（图二青底+肤色橙）。
// 随机数据/VTOC/目录/代码页：四色均匀（violet≈orange≈green≈blue≈0.17-0.22）。
// 判据 blueShare>=0.5 && violetShare<=0.12 ⇒ 凡与标题页 8KB 有实质重叠的窗口全部命中，其余全部排除。
const PAL8=["violet","green","blue","orange"].map(k=>HGR.COL[k])
  .concat(["violet","green","blue","orange"].map(k=>HGR.COL[k].map(v=>Math.floor(v*0.75))));
function nearest8(c){let bi=0,bd=1e9;for(let i=0;i<8;i++){const d=(c[0]-PAL8[i][0])**2+(c[1]-PAL8[i][1])**2+(c[2]-PAL8[i][2])**2;if(d<bd){bd=d;bi=i;}}return bi;}
function chromaSig(sec){const rgb=HGR.renderHires(disk.subarray(sec*256,sec*256+8192));const h=new Float64Array(8);let n=0;
  for(let i=0;i<rgb.length;i+=3){const r=rgb[i],g=rgb[i+1],b=rgb[i+2];if(!r&&!g&&!b)continue;if(r===255&&g===255&&b===255)continue;h[nearest8([r,g,b])]++;n++;}
  for(let i=0;i<8;i++)h[i]/=n;return h;} // [vio,grn,blu,org,dvio,dgrn,dblu,dorg]
const sigCache=new Map();
function sigOf(sec){if(!sigCache.has(sec))sigCache.set(sec,chromaSig(sec));return sigCache.get(sec);}
const fam=res.map(r=>{const h=sigOf(r.sec);return {sec:r.sec,pct:+r.pct.toFixed(3),blue:+(h[2]+h[6]).toFixed(2),violet:+(h[0]+h[4]).toFixed(2)};})
  .filter(r=>r.blue>=0.5&&r.violet<=0.12).sort((a,b)=>a.sec-b.sec);
// 联系表：族内每3个扇区取1格 + s112 参考格，升序，最多24格
const tiles=[...new Set(fam.filter((r,i)=>i%3===0).map(r=>r.sec).concat([112]))].sort((a,b)=>a-b).slice(0,24);
console.log("title-family windows ("+fam.length+"):",fam.map(r=>"s"+r.sec).join(" "));
// —— 联系表 ——
const TW=140,TH=96,cols=6,rows=4;
const sheet=new Uint8Array(TW*cols*TH*rows*3);
const F5={"0":["111","101","101","101","111"],"1":["010","110","010","010","111"],"2":["111","001","111","100","111"],"3":["111","001","111","001","111"],"4":["101","101","111","001","001"],"5":["111","100","111","001","111"],"6":["111","100","111","101","111"],"7":["111","001","010","010","010"],"8":["111","101","111","101","111"],"9":["111","101","111","001","111"],"s":["111","100","111","001","111"],"R":["111","101","110","101","101"]};
function drawLabel(x0,y0,text){for(let i=0;i<text.length;i++){const gl=F5[text[i]];if(!gl)continue;for(let gy=0;gy<5;gy++)for(let gx=0;gx<3;gx++){if(gl[gy][gx]!=="1")continue;for(let sy=0;sy<2;sy++)for(let sx=0;sx<2;sx++){const x=x0+i*8+gx*2+sx,y=y0+gy*2+sy;if(x>=TW*cols||y>=TH*rows)continue;const o=(y*TW*cols+x)*3;sheet[o]=255;sheet[o+1]=255;sheet[o+2]=0;}}}}
for(let i=0;i<tiles.length;i++){
  const pg=disk.subarray(tiles[i]*256,tiles[i]*256+8192);
  const rgb=HGR.renderHires(pg);
  const ox=(i%cols)*TW,oy=((i/cols)|0)*TH;
  for(let y=0;y<TH;y++)for(let x=0;x<TW;x++){
    let r=0,g=0,b=0;
    for(let a=0;a<2;a++)for(let c2=0;c2<2;c2++){const q=((y*2+a)*280+x*2+c2)*3;r+=rgb[q];g+=rgb[q+1];b+=rgb[q+2];}
    const d=((oy+y)*TW*cols+(ox+x))*3;
    sheet[d]=r>>2;sheet[d+1]=g>>2;sheet[d+2]=b>>2;
  }
  drawLabel(ox+2,oy+2,"s"+tiles[i]+(tiles[i]===112?"R":""));
}
writePng(path.join(out,"sheet_top24.png"),sheet,TW*cols,TH*rows,2);
fs.writeFileSync(path.join(out,"top.json"),JSON.stringify({ranked:res.slice(0,24),titleFamily:fam,sheetTiles:tiles},null,1));
console.log("sheet ->",out,"tiles:",tiles.join(","));

