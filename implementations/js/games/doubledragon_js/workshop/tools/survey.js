"use strict";
// 勘察工具：把编译产物里的反汇编注释按 phys 区间打印出来，供地道层选区/画控制流。
// 用法: node tools/survey.js <physHexStart> <physHexEnd> [--grep 子串]
const fs=require("fs"),path=require("path");
const GEN=path.join(__dirname,"../game/gen/dd2.prg.gen.js");
const re=/^\/\/ — (\S+) @\$([0-9A-Fa-f]+) \(phys \$([0-9A-Fa-f]+)\) — (.*)$/;
const byPhys=new Map();
{
  const lines=fs.readFileSync(GEN,"utf8").split("\n");
  for(let i=0;i<lines.length;i++){
    const m=lines[i].match(re); if(!m) continue;
    const ph=parseInt(m[3],16);
    if(!byPhys.has(ph)) byPhys.set(ph,{tag:m[1],log:m[2],text:m[4].trim(),code:[]});
    // 收集随后的 JS 体直到下一个注释标签（截断显示用）
    const e=[]; for(let j=i+1;j<lines.length && e.length<12;j++){
      if(/^\/\/ — /.test(lines[j])) break; e.push(lines[j]); }
    byPhys.get(ph).code=e;
  }
}
if(process.argv[2]==="--grep"){
  const needle=process.argv[3].toUpperCase(); let n=0;
  for(const [ph,v] of byPhys) if(v.tag.toUpperCase().includes(needle)||v.text.toUpperCase().includes(needle)){
    console.log("phys$"+ph.toString(16)+" "+v.tag+" @$"+v.log+"  "+v.text); if(++n>60) {console.log("…");break;} }
  process.exit(0);
}
const a=parseInt(process.argv[2],16), b=parseInt(process.argv[3],16);
for(const ph of [...byPhys.keys()].sort((x,y)=>x-y)){
  if(ph<a||ph>b) continue; const v=byPhys.get(ph);
  console.log("phys$"+ph.toString(16)+"  @$"+v.log+"  ["+v.tag+"]  "+v.text);
}
