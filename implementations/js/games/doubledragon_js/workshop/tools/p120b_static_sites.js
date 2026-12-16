"use strict";
/* P5b120b remap 链的静态站点枚举（纯静态·只读 ROM 文件序，不经运行期窗，零改动）
 * 问：$89B3 的入边是否唯一？$8318/$8332/$8339/$8395 是否有 JSR/JMP 直入？$0359,x/$0361,x/$1C 的静态写手有哪些？
 * 口径：全文扫 PRG 裸字节；phys＝blob[16:] 偏移；log＝raw 视口名 (ph>>13 奇?$A000:$8000)+(ph&0x1FFF)。
 *   ★raw 视口名不等于运行期逻辑址（同一 log 形在不同 8KB 段是不同内容 ⇒ 同名异体，见 P5b5/P5b10）。
 *   立即数/表项里的字节巧合无法与真指令区分 ⇒ 本表只作候选站点，动态归属以 p120 挂钩计数为准。
 * 用法: node tools/p120b_static_sites.js
 */
const path=require("path");
const readRom=require(path.join(__dirname,"rom_image.js")).readRom;
const R=readRom([]); const B=R.subarray(16);
const p2log=ph=>(((ph>>13)&1)?0xA000:0x8000)+(ph&0x1FFF);
const h4=n=>"ph$"+n.toString(16).padStart(5,"0"), h4l=n=>"log$"+n.toString(16).padStart(4,"0");
function findAll(pat){ const out=[]; let i=B.indexOf(pat[0]);
  while(i>=0&&i+pat.length<=B.length){ let ok=true;
    for(let j=1;j<pat.length;j++) if(B[i+j]!==pat[j]){ok=false;break;}
    if(ok) out.push(i); i=B.indexOf(pat[0],i+1); }
  return out; }
function sites(name,pat){ const hits=findAll(pat);
  const line=hits.map(i=>h4(i)+"/"+h4l(p2log(i)));
  return {name,bytes:pat.map(x=>x.toString(16).padStart(2,"0")).join(" "),count:hits.length,hits:line}; }
const OP_JSR=0x20, OP_JMP=0x4c;
const tri=(op,lo,hi)=>[op,lo,hi];
const out={schema:"dd2-p5b120b-static-sites/v1",prg_md5_note:"见 tools/rom_image.js",rows:[],writes:[]};
for(const [nm,addr] of [["$89B3",0x89b3],["$8318",0x8318],["$8332",0x8332],["$8339",0x8339],["$8395",0x8395],["$82ED",0x82ed],["$830A",0x830a]]){
  out.rows.push(sites("JSR "+nm,tri(OP_JSR,addr&0xff,addr>>8)));
  out.rows.push(sites("JMP "+nm,tri(OP_JMP,addr&0xff,addr>>8)));
}
for(const [nm,pat] of [
  ["STA $0359,x",[0x9d,0x59,0x03]],["STX $0359,x",[0x9e,0x59,0x03]],["STY $0359,x",[0x9c,0x59,0x03]],
  ["STA $0361,x",[0x9d,0x61,0x03]],["STX $0361,x",[0x9e,0x61,0x03]],["STY $0361,x",[0x9c,0x61,0x03]],
  ["STA $1C",[0x85,0x1c]],["STA $1C,x",[0x95,0x1c]],["STX $1C",[0x86,0x1c]],["STY $1C",[0x84,0x1c]],
  ["LDA $0361,x",[0xbd,0x61,0x03]],["CMP #$05 (29 05|c9 05) 计数",null]]){
  if(pat) out.writes.push(sites(nm,pat));
}
// 同窗相对分支扫描：$8000 窗镜像（本链所在 ph$10000..ph$11FFF）里是否有 Bxx 直入体内五点
const BR=new Set([0x10,0x30,0x50,0x70,0x90,0xb0,0xd0,0xf0]);
const PHANTOM={addr:0x8306,bytes:[B[0x10305],B[0x10306]],disasm_from_entry:"ph$10305=85 30 = STA $30（两字节，自 $82ED 入口正向反汇编）",note:"ph$10305 起 STA $30(85 30) 的操作数字节 0x30 恰是 BMI 操作码 ⇒ 线性扫产生假 BMI@$8306→$8318；正向自 $82ED 入口反汇编 $8305=85 30 两字节指令"};
const TARGETS={"$8318":0x8318,"$8306":0x8306,"$8307":0x8307,"$831f":0x831f,"$8326":0x8326,"$832c":0x832c,"$8332":0x8332,"$8339":0x8339,"$8395":0x8395,"$89B3":0x89b3,"$82EC":0x82ec,"$839F":0x839f};
const brs=[];
for(let a=0x10000;a<=0x11ffe;a++){ const op=B[a]; if(!BR.has(op)) continue;
  const off=B[a+1]<0x80?B[a+1]:B[a+1]-256;
  const base=0x8000+(a-0x10000), target=(base+2+off)&0xffff;
  const nm=Object.keys(TARGETS).find(k=>TARGETS[k]===target); if(!nm) continue;
  brs.push({op:op.toString(16),from:h4(a)+"/"+h4l(base),to:nm}); }
out.branches_into_body=brs; out.phantom_candidate=PHANTOM;
out.abs_into_phantom=[];
for(const [nm,pat] of [["JSR $8306",[0x20,0x06,0x83]],["JMP $8306",[0x4c,0x06,0x83]],["JSR $8307",[0x20,0x07,0x83]],["JMP $8307",[0x4c,0x07,0x83]]])
  { const h=findAll(pat); if(h.length) out.abs_into_phantom.push({nm,hits:h.map(i=>h4(i)+"/"+h4l(p2log(i)))}); }
out.branch_scanned_range="ph$10000..ph$11fff（$8000 窗镜像，log=0x8000+off）";
out.branch_caveat="线性字节扫，数据字节巧合无法排除 ⇒ 候选而非结论；体内五点若无 JSR/JMP/同窗 Bxx 命中，则该窗内进入这些点只能靠 JSR 入口顺落。";
console.log(JSON.stringify(out,null,1));
