"use strict";
/* P5b132 量具：纯"复位之后"窗口里的多站点执行探针——专门回答一类问题：
 *   某个编译表钩在带内 reset 之后还在不在岗？
 * 为什么要它：带内复位后某站读数为 0，有两种可能——(a) 机器真的不再执行它；(b) 钩在重 boot 时丢了。
 *   只看那一站的 0 分不出来。本工具同一次跑里挂一组站点：
 *     对照组＝调度链/跳板/扫描环（复位后必然执行，见 P5b10/P5b11）；
 *     被查组＝门与内核。
 *   对照组 > 0 且被查组 == 0 ⇒ "复位后不执行"是机器事实；对照组也 == 0 ⇒ 观测通道本身失效，读数作废。
 * 钩法＝P5b132 修正形（原件只记一份，重 boot 即在原件上重包），深度>1 即抛。
 * 计数口径＝只记真窗口 [from,from+frames) 内的执行；pre/post 以 --split 分界（缺省＝窗口内第一次 reset 帧）。
 * 用法: node tools/p132_postwindow_probe.js --tape=... [--from=] [--frames=] [--split=] [--out=]
 */
const path=require("path"),fs=require("fs");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const POS=process.argv.slice(2).filter(a=>!a.startsWith("--"));
if(POS.length) throw new Error("未识别的位置参数（本工具只收 --k=v）："+POS.join(" "));
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const SITES=[
  ["ctl:tb43",0x1fc43],["ctl:pf34",0x1fc34],["ctl:entry0800e",0x0800e],["ctl:scan08058",0x08058],
  ["q:gate0422",0x10507],["q:gate0435",0x0a0d7],["q:kern9E38",0x09e38],["q:tail0A0E1",0x0a0e1]];
const resolveTape=t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)])if(fs.existsSync(c))return path.resolve(c);
  throw new Error("找不到 tape："+t);};
const TAPEP=resolveTape(arg("tape","tapes/tape_play1.json"));
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],RESETS=new Set(doc.resets||[]),POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes]));
const from=parseInt(arg("from","0"),10),frames=parseInt(arg("frames","6000"),10);
const splitArg=arg("split","")?parseInt(arg("split"),10):null;
let m,cpu,ram,boots=0,CUR=0,split=splitArg,FROM=from;
const CNT={},ORIG=new Map(),OWN=new Map();
function bump(k){ if(CUR<FROM)return;                      // 只记真窗口内
  const o=CNT[k]=CNT[k]||{pre:0,post:0};
  if(split===null) o.pre++; else if(CUR<split) o.pre++; else o.post++; }
function boot(){
  m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem;cpu=m.cpu;boots++;
  for(const [tag,ph] of SITES){
    const cur=cpu.compiled[ph];
    if(!ORIG.has(ph)){
      if(typeof cur!=="function") throw new Error("编译表里没有 ph$"+ph.toString(16)+"（钩 "+tag+" 装不上）");
      ORIG.set(ph,cur);
    } else if(cur!==ORIG.get(ph)&&cur!==OWN.get(ph)) throw new Error("第三方叠层钩："+tag);
    const base=ORIG.get(ph);
    const w=(c)=>{bump(tag);return base(c);};
    w.__dd2depth=(base.__dd2depth||0)+1;
    if(w.__dd2depth>1) throw new Error("钩叠层（深度>1）："+tag);
    OWN.set(ph,w);cpu.compiled[ph]=w;
  }
}
boot();
const bootsWin=[];
for(let f=0;f<from+frames;f++){ CUR=f;
  if(RESETS.has(f)){ if(split===null&&f>=from) split=f; if(f>=from) bootsWin.push(f); boot(); }
  m.setButtons(1,(f>=from&&arg("mode","passthrough")==="idle")?0:(FR[f]|0)); m.frame();
  const pk=POKES.get(f); if(pk)for(const w of pk) ram[w[0]]=w[1];
}
const ctlZero=SITES.filter(([t])=>t.startsWith("ctl:")).filter(([t])=>!CNT[t]||CNT[t].pre+CNT[t].post===0).map(([t])=>t);
const OUT={schema:"dd2-p132-postwindow-probe/v1",tape:path.basename(TAPEP),
  srcSha:require("crypto").createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex"),
  from,frames,window:[from,from+frames],mode:arg("mode","passthrough"),split,bootsInWindow:bootsWin,boots,
  cnt:CNT,ctlZero,channel_live:ctlZero.length===0};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({window:OUT.window,split,bootsInWindow:bootsWin,channel_live:OUT.channel_live,
  ctlZero,cnt:CNT},null,1));
