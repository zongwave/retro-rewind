"use strict";
/* P5b142 —— 五格（$003E/$004C/$00C1/$0420/$0643）写形静态全扫描（纯字节口径，无执行）。
 * 动机：p5b139/140 对 $c1 的静态登记只有 `sta $c1,x`/`stx $c1` 两种字节形候选；
 *   RMW（INC/DEC/ASL/LSR/ROL/ROR）与 zp 直写、(zp),Y 类不在扫描面＝「INC $c1 静态盲区」在册
 *   （P5b134 ② 同类：INC $0422 在 bus.write 口径下不可见＋静态候选面本就缺 RMW）。
 * 口径（逐 opcode 扫全 PRG 262144B，文件序＝phys；字节形候选≠代码段断言，数据假命中由名册自辨）：
 *   exact   ＝操作数字面==目标格：zp 直写（85/86/84 + RMW zp）、abs 直写（8D/8E/8C + RMW abs）、
 *              以及基址字面==格 的 abs,X/abs,Y 形（9D/99/9E/9C，寄存器值另计）。
 *   indexed ＝基址+变址窗口静态可及目标格：zp,X/zp,Y（窗口 base..255 不穿越＝base<=cell；穿越者单列 wrap）；
 *              abs,X/abs,Y（cell-255<=base<cell，base==cell 已入 exact；cell<0x100 时页0基址变址可跨页亦入 indexed，P5b142 勘正）。
 *   indirect＝(zp),Y(91)/(zp,X)(81) 写形全站点＋其中 base===$04 的页四指针站数（boot memset 先例 ph$1fd7b）。
 * 行内 postPh＝ph+指令长度＝bus.write 观测口径的写后 PC（p140：STA $c1,x 3 字节⇒期望 ph＝站址+3）。
 * 用法：node tools/p142_static_wshapes.js [--json out.json] */
const fs=require("fs");
const ST=require("./paramlife_static.js");
const prg=ST.prg;
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const CELLS=[0x003e,0x004c,0x00c1,0x0420,0x0643];
const NAME={};for(const c of CELLS)NAME[c]="$"+c.toString(16).padStart(4,"0");
const W={};const put=(op,mn,form,len)=>{W[op]={mn,form,len};};
put(0x85,"STA","zp",2);put(0x95,"STA","zpX",2);put(0x86,"STX","zp",2);put(0x84,"STY","zp",2);
put(0x96,"STX","zpY",2);put(0x94,"STY","zpX",2);put(0x81,"STA","indX",2);put(0x91,"STA","indY",2);
put(0x8D,"STA","abs",3);put(0x9D,"STA","absX",3);put(0x99,"STA","absY",3);
put(0x8E,"STX","abs",3);put(0x9E,"STX","absX",3);put(0x8C,"STY","abs",3);put(0x9C,"STY","absX",3);
for(const [nm,z,zi,a,ax] of [["ASL",0x06,0x16,0x0E,0x1E],["ROL",0x26,0x36,0x2E,0x3E],
  ["LSR",0x46,0x56,0x4E,0x5E],["ROR",0x66,0x76,0x6E,0x7E],["DEC",0xC6,0xD6,0xCE,0xDE],["INC",0xE6,0xF6,0xEE,0xFE]]){
  put(z,nm,"zp",2);put(zi,nm,"zpX",2);put(a,nm,"abs",3);put(ax,nm,"absX",3);}
const exact={},idx={},idxWrap={};
for(const c of CELLS){exact[NAME[c]]=[];idx[NAME[c]]=[];idxWrap[NAME[c]]=[];}
const indY=[],indX=[];
for(let ph=0;ph+2<prg.length;ph++){
  const w=W[prg[ph]]; if(!w) continue;
  const lo=prg[ph+1];
  if(w.form==="indY"){indY.push({ph,base:lo});continue;}
  if(w.form==="indX"){indX.push({ph,base:lo});continue;}
  const opnd=w.len===3?(lo|prg[ph+2]<<8):lo;
  const rec=({ph,mn:w.mn,form:w.form,postPh:ph+w.len});
  for(const c of CELLS){
    if(w.form==="zp"||w.form==="abs"){ if(opnd===c) exact[NAME[c]].push(rec); continue; }
    if(c<0x100&&(w.form==="zpX"||w.form==="zpY")){
      if(opnd===c) exact[NAME[c]].push({...rec,form:w.form+"@"+c.toString(16)});
      else if(opnd<c) idx[NAME[c]].push({...rec,base:opnd});
      else idxWrap[NAME[c]].push({...rec,base:opnd}); /* base>cell：仅环绕窗口可及 */
      continue; }
    if(c<0x100&&(w.form==="absX"||w.form==="absY")){
      if((opnd&0xff)===c&&opnd<=c) exact[NAME[c]].push({...rec,note:"abs,"+(w.form==="absX"?"X":"Y")+" 低页字面"});
      /* 勘正（P5b142）：6502 abs,X/Y 可跨页，页0基址<cell 的变址窗口静态可及 cell
         （例：STA $004A,Y 运行时 Y=2 命中 $4C＝观测站 ph$935a/$93e0/$948b/$94ee/$9575）；
         原规则"页内窗口不跨页"过严，把这类页0基址变址站挡在候选面外＝观测写站报 unlisted。 */
      else if(opnd<c&&c-opnd<=0xff) idx[NAME[c]].push({...rec,base:opnd,note:"页0基址 abs,"+(w.form==="absX"?"X":"Y")});
      continue; }
    if(c>=0x100&&(w.form==="absX"||w.form==="absY")){
      if(opnd===c) exact[NAME[c]].push(rec);
      else if(opnd<c&&c-opnd<=0xff) idx[NAME[c]].push({...rec,base:opnd});
    }
  }
}
const out={t:"p142_static_wshapes",prgBytes:prg.length,
  exact,indexed:idx,indexedWrapOnly:idxWrap,
  indirect:{indYSites:indY.length,indXSites:indX.length,indY_base04:indY.filter(r=>r.base===0x04).map(r=>r.ph),
    note:"(zp),Y/(zp,X) 目标页＝驻留指针，动态定；boot memset ph$1fd7b 已在册（p5b131 §③）"},
  note:"exact/indexed 均为字节形候选，非代码段断言；观测写站核对＝分析器职责（观测 ph ⊆ exact.postPh ∪ 已册间接站）"};
const J=arg("--json","/tmp/p142/static_wshapes.json");
fs.writeFileSync(J,JSON.stringify(out));
for(const c of CELLS){const k=NAME[c];
  console.log(k,"exact="+exact[k].length,"indexed="+idx[k].length,"wrapOnly="+idxWrap[k].length,
    "|",exact[k].slice(0,10).map(r=>"ph$"+r.ph.toString(16)+" "+r.mn+" "+r.form).join(" ; "));}
console.log("indY="+indY.length+"(base04="+out.indirect.indY_base04.length+" @ "+out.indirect.indY_base04.map(x=>"ph$"+x.toString(16)).join(",")+") indX="+indX.length);
console.log("出="+J);
