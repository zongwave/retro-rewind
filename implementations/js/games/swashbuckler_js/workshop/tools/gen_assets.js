'use strict';
// P4 build-time: .dsk 标题页(扇112起8KB) -> 派生资产 gen/assets.gen.js
// 版权卫生：只入库派生像素索引表（6+dim 色板 4bit/像素），不入库盘镜像原始字节。
// 用法: node gen_assets.js <dsk路径> <game根目录>
const fs=require("fs"), path=require("path");
const HGR=require("../../../../machines/systems/apple2/hgr.js");
const IMG=process.argv[2], ROOT=process.argv[3];
const disk=fs.readFileSync(IMG);
const page=disk.subarray(112*256,112*256+8192);
const rgb=HGR.renderHires(page);
const PAL=[
 ["black",0,0,0],["white",255,255,255],["violet",255,68,253],["green",20,245,60],
 ["blue",20,207,253],["orange",255,106,60],
 ["dimViolet",191,51,189],["dimGreen",15,183,45],["dimBlue",15,155,189],["dimOrange",191,79,45]
];
const idx=new Uint8Array(280*192);
let hist=new Array(PAL.length).fill(0);
for(let i=0;i<280*192;i++){
  const r=rgb[i*3],g=rgb[i*3+1],b=rgb[i*3+2];
  let best=0,bd=1e9;
  for(let p=0;p<PAL.length;p++){const dr=r-PAL[p][1],dg=g-PAL[p][2],db=b-PAL[p][3];const d=dr*dr+dg*dg+db*db;if(d<bd){bd=d;best=p;}}
  idx[i]=best; hist[best]++;
}
// 4bit 打包：低 nibble=偶像素 高 nibble=奇像素
const packed=Buffer.alloc(idx.length/2);
for(let i=0;i<idx.length;i+=2) packed[i>>1]=idx[i]|(idx[i+1]<<4);
const b64=packed.toString("base64");
fs.mkdirSync(path.join(ROOT,"gen"),{recursive:true});
const out=`"use strict";
/* Swashbuckler 标题页派生资产（构建期由 workshop/tools/gen_assets.js 从 .dsk
 * 扇区 112–143 的 HGR 页渲染后量化生成；成品注记：仅像素色板索引，无原始盘字节）。
 * 编码: 280x192 每像素 4bit 色板索引，2 像素/字节（低 nibble 在前），base64。
 * palette 顺序即索引顺序。 */
var SWASH_ASSETS = {
  W: 280, H: 192,
  palette: ${JSON.stringify(PAL.map(p=>({name:p[0],rgb:[p[1],p[2],p[3]]})))},
  title: "${b64}"
};
if (typeof module !== "undefined" && module.exports) module.exports = SWASH_ASSETS;
`;
fs.writeFileSync(path.join(ROOT,"gen","assets.gen.js"),out);
console.log("wrote gen/assets.gen.js bytes="+out.length+" hist="+JSON.stringify(hist));
