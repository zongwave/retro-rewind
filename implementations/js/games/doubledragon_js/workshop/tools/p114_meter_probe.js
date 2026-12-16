"use strict";
/* P5b114 一问：boss_meter_8c5b（TBL-884D idx20）到底有没有被派发？派发了走哪一支？
 * 手法：注入带重放到 f23850，之后 idle（双手柄全负），只挂钩计数＋逐帧读字段，不改状态。 */
const fs=require("fs"),path=require("path");
const path0=require("path");
const WS=path0.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const CNT={}; const INC=k=>CNT[k]=(CNT[k]||0)+1;
const entryFrames=[]; let CUR=0;
const hooksDone=[]; let hooked=false;
let cpu;
function hook(ph,key){const orig=cpu.compiled[ph]; if(!orig){hooksDone.push("0x"+ph.toString(16)+":NOHIT");return;}
  cpu.compiled[ph]=(c)=>{INC(key);return orig(c);};}
function hookAll(){ if(hooked)return; hooked=true;
  hook(0x18c5b,"e_8c5b_entry");
  { const orig=cpu.compiled[0x18c5b]; cpu.compiled[0x18c5b]=(c)=>{entryFrames.push(CUR);return orig(c);}; }
  hook(0x18c60,"s_8c60_scan");     // 逐槽扫描（含 bit7 清的槽）
  hook(0x18c64,"s_8c64_bit7set");  // 槽激活，去读 $0359,x
  hook(0x18c6b,"s_8c6b_nextslot"); // 本槽不命中→下一槽
  hook(0x18cbd,"p_8cbd_fast");     // 快路：$0359==#$1D 命中→INC $f5
  hook(0x18ccb,"p_8ccb_fin");      // $f5==$f0 收尾：hint #$FB＋INC $0423
  hook(0x18c70,"p_8c70_cam");      // 镜头/计量机（未命中快路）
  hook(0x18c91,"p_8c91_fwd");      // $065f 负→前进 INC $f5
  hook(0x18cac,"p_8cac_back");     // $065f 正→回退 DEC $f5
  hook(0x18c9e,"p_8c9e_done");     // 到位收尾（清 $065f/$04a5＋hint #$FB）
  hook(0x18cb9,"p_8cb9_jsr_bbac"); // 未到位→JSR $BBAC
  hook(0x1bbac,"b_bbac_body");     // 挂位体
  hook(0x1bbb7,"g_1bbb7_mode5");   // $0422==5 已过，去读 $D1
  hook(0x1bbbd,"g_1bbbd_d1ge3");   // 两门都过
  hook(0x1bbd2,"g_1bbd2_thr_set"); // STY $19 阈值落定
  hook(0x1bbd4,"w_1bbd4_inc_39b"); // INC $039B（门后无条件）
  hook(0x1bbde,"p_1bbde_arm");     // $039B>=阈值 → 挂位臂
  hook(0x1bc08,"x_1bc08_early");   // 早退
  hook(0x1bc0d,"x_1bc0d_tail");    // 共享尾 JMP $BCC9
  hook(0x18ce4,"e_8ce4_wave");     // 邻位服务（对照：同表 idx21）
  hook(0x18c50,"e_8c50_probe");    // 邻位服务（idx18）
}
let m,ram;
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem; cpu=m.cpu; hookAll(); }
boot();
const TAPE=arg("tape","/tmp/pboss2/k_s3.json");
const doc=JSON.parse(fs.readFileSync(TAPE,"utf8"));
const frames=doc.frames||[], pokes=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])), resets=new Set(doc.resets||[]);
const F0=parseInt(arg("from","23850"),10), N=parseInt(arg("frames","2000"),10), MODE=arg("mode","idle");
const rows=[]; let maxd1=0,max39b=0,rows_d1ge3=0,rows_39b_nz=0;
for(let f=0;f<F0+N;f++){
  if(resets.has(f)) boot();
  CUR=f;
  m.setButtons(1,(f>=F0&&MODE==="idle")?0:(frames[f]|0)); m.frame();
  if(pokes.has(f)) for(const [a,v] of pokes.get(f)) ram[a]=v;
  if(f>=F0){ const r={f,f5:ram[0xf5],v65f:ram[0x065f],step:ram[0x0423],op:ram[0x0424],
      c39b:ram[0x039b],d0:ram[0xd0],d1:ram[0xd1],f9:ram[0xf9],c4a5:ram[0x04a5],st:[]};
    for(let s=0;s<7;s++) r.st.push([ram[0x3c+s],ram[0x0359+s],ram[0xbf+s],ram[0x43+s]]);
    if(r.d1>maxd1)maxd1=r.d1; if(r.c39b>max39b)max39b=r.c39b;
    if(r.d1>=3)rows_d1ge3++; if(r.c39b)rows_39b_nz++;
    rows.push(r); }
}
const seen1D=rows.filter(r=>r.st.some(x=>(x[0]&0x80)&&x[1]===0x1d)).length;
const seen1Dany=rows.filter(r=>r.st.some(x=>x[1]===0x1d)).length;
const dom=v=>{const o={};for(const r of rows)o[v(r)]=(o[v(r)]||0)+1;return o;};
console.log(JSON.stringify({tape:TAPE,F0,N,counts:CNT,hooksNoHit:hooksDone,
  st1d_rows_slot01_active:seen1D, st1d_rows_any:seen1Dany,
  entry_first_frame:entryFrames.length?entryFrames[0]:null,
  entry_last_frame:entryFrames.length?entryFrames[entryFrames.length-1]:null,
  entry_per_500:(()=>{const o={};for(const fr of entryFrames){const b=Math.floor((fr-F0)/500);o["b"+b]=(o["b"+b]||0)+1;}return o;})(),
  max_d1_frameend:maxd1, max_39b_frameend:max39b,
  rows_d1ge3_frameend:rows_d1ge3, rows_39b_nonzero_frameend:rows_39b_nz,
  f5_hist:dom(r=>r.f5.toString(16)), v65f_hist:dom(r=>r.v65f.toString(16)),
  step_hist:dom(r=>r.step), st359_slot0:dom(r=>r.st[0][1].toString(16)), st359_slot1:dom(r=>r.st[1][1].toString(16)),
  last:rows[rows.length-1]},null,1));
