"use strict";
/* P5b69 取证（辅助件）：把 ROM 上任意 phys 区间现算反汇编出来，以及按字节序列全 ROM 枚举。
 * 用途＝核对证据文里的反汇编列表（§6 第 19 条：反汇编必须现算，不能手抄），
 * 以及自证「某个 JSR 立即数全库唯一」这类静态唯一性。
 * 只读：不挂钩、不改机器、不写文件。
 * 显示瑕疵：本核 dec 对隐含寻址单字节指令会把随后两字节当操作数打印（如 `tya $2048`），
 * 不影响 len；引用时只取助记符。
 * 用法：
 *   node tools/dis_span.js 0x08058-0x0806e 0x18081-0x180a4
 *   node tools/dis_span.js --scan 20 ad 80            # 全 ROM 字节型枚举 */
const path=require("path");
const W=path.join(__dirname,"..");
const SS=require(path.join(__dirname,"selector_static.js"));
const argv=process.argv.slice(2);
if(!argv.length){ console.log("用法见文件头注释"); process.exit(2); }
if(argv[0]==="--scan"){
  const rom=require(path.join(__dirname,"rom_image.js")).readRom([]).subarray(16);
  const pat=argv.slice(1).map(t=>parseInt(t,16));
  if(!pat.length||pat.some(v=>Number.isNaN(v))) throw new Error("--scan 需要十六进制字节");
  const hits=[];
  for(let i=0;i+pat.length<=rom.length;i++){
    let ok=true; for(let k=0;k<pat.length;k++) if(rom[i+k]!==pat[k]){ ok=false; break; }
    if(ok) hits.push(i);
  }
  console.log("SCAN "+pat.map(v=>v.toString(16).padStart(2,"0")).join(" ")+" ROM 长度 "+rom.length
    +" 命中 "+hits.length+" 处："+hits.map(p=>"ph$"+p.toString(16).padStart(5,"0")).join(" "));
  process.exit(0);
}
for(const spec of argv){
  const [loS,hiS]=spec.split("-");
  if(!loS||!hiS) throw new Error("区间写法 0xLO-0xHI："+spec);
  let a=parseInt(loS,16); const hi=parseInt(hiS,16);
  console.log("=== ph$"+a.toString(16).padStart(5,"0")+"–ph$"+hi.toString(16).padStart(5,"0")+" ===");
  let guard=0;
  while(a<hi && guard++<20000){
    let d; try{ d=SS.dec(a); }catch(e){ console.log("ph$"+a.toString(16).padStart(5,"0")+"  (dec 失败)"); a++; continue; }
    const len=d.len||1;
    console.log("ph$"+a.toString(16).padStart(5,"0")+"  "+d.text+"   len="+len);
    a+=Math.max(1,len);
  }
}
