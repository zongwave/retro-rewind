"use strict";
/* P5b124 九格逐格旁路读数（领域线 P5c62③/P5c63① 在盘件请求）。零规则：只读数。
 * 九格＝$9E38 内核 ＋ 四臂 $9ECB/$9ED2/$9ED9/$9EE0 ＋ 四变换尾 $9F30/$9F4A/$9F64/$9F7E。
 * 两把尺（承 p122e 退休环口径，见 p5b122_eq5_window_ledger.md §1c(a)/§1d）：
 *   dispatch＝包 cpu.compiled[ph] 命中（幂等挂钩 P5b122 v5f，多 boot 带免疫）＝从外部进入；
 *   retire  ＝cpu.onEnd 环里"上一拍 post pc"落在该格的退休数＝含 shell 在 span 内部直调原件的重入；
 *   bypass  ＝retire − dispatch＝该格被壳内重入旁路掉挂钩的笔数。
 * bank 意外腿：退休按逻辑格命中但 phys≠预期 ⇒ 单列计数（预期 phys＝0x10000+(log-$8000)＝bank8 窗口）。
 * 用法: node tools/p123c_ninecell_bypass.js --tape=... [--from=] [--frames=] [--mode=idle] [--out=]
 */
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
{ const pos=process.argv.slice(2).filter(a=>!a.startsWith("--"));
  if(pos.length) throw new Error("只收 --k=v 形参，收到位置参数："+pos.join(" ")); }
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
/* phys 直取 idiom 声明的 entryPhys（entities.js 1058..2109：bank4 视图 0x09xxx）。
 * 教训（本批 bank 腿抓出）：逻辑 $9E38 执行瞬间 $8000 窗映射 bank4 ⇒ physOf＝0x09e38，
 *   与 head $8318（bank8 窗，ph$10318）不同 bank——同窗逻辑名≠同一 phys，不能按 bank8 外推。 */
const CELLS=[["k_9e38",0x9e38,0x09e38],["arm_9ecb",0x9ecb,0x09ecb],["arm_9ed2",0x9ed2,0x09ed2],
  ["arm_9ed9",0x9ed9,0x09ed9],["arm_9ee0",0x9ee0,0x09ee0],["xform_9f30",0x9f30,0x09f30],
  ["xform_9f4a",0x9f4a,0x09f4a],["xform_9f64",0x9f64,0x09f64],["xform_9f7e",0x9f7e,0x09f7e]];
const TAPEP=(t=>{for(const c of [t,path.join(WS,t)]) if(fs.existsSync(c)) return path.resolve(c);
  throw new Error("找不到 tape："+t);})(arg("tape","tapes/tape_play1.json"));
const F0=parseInt(arg("from","0"),10),N=parseInt(arg("frames","60000"),10),MODE=arg("mode","passthrough");
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
const DISP={},RET={},SURP={},NOHIT=[];
for(const [k,,] of CELLS){DISP[k]=0;RET[k]=0;SURP[k]={};}
let boots=0,m=null,cpu=null,PCPOST=null,PCPOSTPH=-1,CURF=0;
/* 幂等挂钩（P5b122 v5f 同款）：cpu.compiled 跨 Machine 共享；壳格每 boot 重建免疫，
 * codeConst 格不重建——认得自家包装则重绑首次干净原件，杜绝嵌套计数。 */
const MYWRAP=new WeakSet(),CLEANF=new Map();
function hook(ph,key){ let orig=m.cpu.compiled[ph];
  if(MYWRAP.has(orig)){ if(!CLEANF.has(ph)) throw new Error("hook: wrapper without clean memo @"+h5(ph)); orig=CLEANF.get(ph); }
  if(!orig){ NOHIT.push(key+"@"+h5(ph)); return; }
  const w=(c)=>{ DISP[key]++; return orig(c); };
  MYWRAP.add(w); if(!CLEANF.has(ph)) CLEANF.set(ph,orig);
  m.cpu.compiled[ph]=w; }
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  cpu=m.cpu; boots++; PCPOST=null; PCPOSTPH=-1;
  for(const [k,,ph] of CELLS) hook(ph,k);
  const prevOnEnd=cpu.onEnd;
  cpu.onEnd=function(){ const p=cpu.pc,r=PCPOST,rph=PCPOSTPH;
    for(const [k,a,ph] of CELLS) if(r===a){
      if(rph===ph) RET[k]++; else { SURP[k][h5(rph)]=(SURP[k][h5(rph)]||0)+1; } }
    PCPOST=p; PCPOSTPH=cpu.physOf(p); if(prevOnEnd)prevOnEnd(); }; }
boot();
for(let f=0;f<F0+N;f++){ if(RESETS.has(f)) boot();
  CURF=f; m.setButtons(1,(f>=F0&&MODE==="idle")?0:(FR[f]|0)); m.frame();
  const pk=POKES.has(f)?POKES.get(f):null; if(pk) for(const [a,v] of pk) m.bus.mem[a]=v; }
const cells=CELLS.map(([k,a,ph])=>({name:k,log:h4(a),ph:h5(ph),
  dispatch:DISP[k],retire:RET[k],bypass:RET[k]-DISP[k],ph_surprise:SURP[k]}));
const ID=[];
ID.push(["I1_kernel_dispatch_positive",(DISP.k_9e38>0?1:0),1]);
ID.push(["I2_retire_ge_dispatch",(cells.every(c=>c.retire>=c.dispatch)?1:0),1]);
ID.push(["I3_no_ph_surprise",(cells.reduce((s,c)=>s+Object.values(c.ph_surprise).reduce((x,y)=>x+y,0),0)),0]);
const out={schema:"p5b124-ninecell-bypass/v1",tape:TAPEP.replace(WS+"/",""),from:F0,frames:N,mode:MODE,
  boots,cells,no_hit:NOHIT,identities:ID,identities_fail:ID.filter(r=>r[1]!==r[2]).map(r=>r[0]),
  note:"dispatch=包 cpu.compiled 命中（外部进入）;retire=onEnd 退休环（含壳内直调重入）;bypass=retire-dispatch"};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(out));
console.log(JSON.stringify(out));
