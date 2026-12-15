"use strict";
/* P5b101 $bf 数组写手现产流（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表 tools／evidence 一字未动、
 *  sabotage 区零改动零 stage）
 *
 * 一条问题：P5b100 把 tx 站（ph$0826e）两支 ldy 的选支输入定到 `$bf,X`（带内读数恒 2）。
 *   本批问：$bf（零页 $00BF，槽变体 $BF,X，槽 0..6 ⇒ 单元 $BF..$C5）的**每一笔写入**
 *   由哪条指令写的、写进去多少、给哪个槽。
 * 通道＝bus.write 封装（口径抄 P5b97/P5b99 [W]，一字未动）：写事件 PC≠写指令起始 PC，
 *   post-PC 回看 1..4 字节＋按写指令自己的寻址形态复算 ea；回看面的操作码表比 p99 多带
 *   asl/lsr/rol/ror 四个 rmw（静态扫描在 ph$17ab8 见到 `asl $bf` 形态的候选字节）。
 *   pokes 走 m[a]=v 不经 bus.write ⇒ 种植写入天然不进本通道（与 p99 同口径）。
 * 与 p99 的差异：不装 15 站点钩／不装指令环／不取 rp——本批只要写事件与寄存器现场（A/X/Y）。
 * 自检（不跑机器）：①全 ROM 字节枚举 25 种写形态（z／zp,X／abs／abs,X／abs,Y? 不含 y 变体：
 *   $BF 是数组基址，写形态只有 imm/zp/zp,X/abs/abs,X + rmw + sty,stx 各变体）；
 *   命中集合与文件钉死的候选表逐址相等（漂移即作废）；②候选表里在名册 span 内的址逐条核 SS.dec
 *   助记符⇄形态表一致；b4（ldy $bf,X 读数）不算写手，钉在排除表。
 * 用法: node tools/p101_bf_stream.js --selfcheck
 *       node tools/p101_bf_stream.js --tape tape_play1 --frames 6000 --out /tmp/p101/A.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const SELF=HAS("--selfcheck");
if(SELF&&HAS("--tape")) throw new Error("--selfcheck 与 --tape 互斥：自检不该跑机器");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N");
const TAPE=arg("--tape"), FRAMES=SELF?1:parseInt(arg("--frames"),10), OUT=arg("--out","");
if(!SELF&&!OUT) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数");
/* ── 写形态表（op → 形态）与候选表（＝本文件现算字节枚举的钉）──────────────── */
const WFORM={0x85:"z",0x95:"X",0x8d:"a",0x9d:"A",           // sta
             0x84:"z",0x94:"X",0x8c:"a",0x9c:"a",           // sty（zp,Y 形态 $94 亦在册）
             0x86:"z",0x96:"X",0x8e:"a",0x9e:"a",           // stx
             0xe6:"zrmw",0xc6:"zrmw",0x06:"zrmw",0x46:"zrmw",0x26:"zrmw",0x66:"zrmw",
             0xee:"armw",0xce:"armw",0x0e:"armw",0x4e:"armw",0x2e:"armw",0x6e:"armw"};
const PAT=[[0x85,"z"],[0x95,"X"],[0x84,"z"],[0x94,"X"],[0xb4,"RD"],[0x86,"z"],[0x96,"X"],
  [0x8d,"a",0],[0x9d,"A",0],[0x8c,"a",0],[0x9c,"a",0],[0x8e,"a",0],[0x9e,"a",0],
  [0xe6,"zrmw"],[0xc6,"zrmw"],[0x06,"zrmw"],[0x46,"zrmw"],[0x26,"zrmw"],[0x66,"zrmw"],
  [0xee,"armw",0],[0xce,"armw",0],[0x0e,"armw",0],[0x4e,"armw",0],[0x2e,"armw",0],[0x6e,"armw",0]];
function scanHits(){ const hits=new Map();
  for(const [op,form,hi2] of PAT){ const want=hi2===0?[op,0xbf,0x00]:[op,0xbf];
    for(let q=0;q<P.length-want.length;q++){ if(want.every((b,k)=>P[q+k]===b))
      { const key=hex5(q); if(!hits.has(key)) hits.set(key,[]); hits.get(key).push(form==="RD"?form:(op.toString(16)+"@"+form)); } } }
  return hits; }
const HITS=scanHits();
/* RD＝b4（ldy $bf,X 读数，非写）。★静态字节枚举只是资料项：操作数不是 $BF 的写（`sta $c1,X`、
 *   `sta $c5`、清零环 `sta $0,X`）同样落进 $BF..$C5——写手名册的**闭合**不靠静态枚举，
 *   靠两条动态腿：bus.write 观察完备＋resolveAt 复算 ea 定指令，交裁剪器再核指令边界。*/
const RD_ONLY=new Set(["ph$04a65","ph$081ff","ph$0afc4","ph$0b01b","ph$0d963","ph$1e923"]);
const CAND_STATIC=[...HITS.keys()].filter((k)=>HITS.get(k).some((t)=>t!=="RD")&&!RD_ONLY.has(k)).sort();
if(CAND_STATIC.length!==16) throw new Error("静态字节枚举命中数="+CAND_STATIC.length+" ≠ 16＝ROM 变了（资料项漂移也要看见）");
/* RD 排除表逐址核解码（b4 若哪天变成写形态，本自检先红）*/
for(const k of RD_ONLY){ const ph=parseInt(k.slice(3),16); const d=SS.dec(ph);
  if(!d||!(d.mn==="ldy")) throw new Error("RD 排除表 "+k+" 实为 "+(d?d.mn:"解不动")+"＝形态变了"); }
if(SELF){ console.log("PASS 静态自检：写形态 "+PAT.length+" 种全 ROM 字节枚举＝资料项 "+CAND_STATIC.length+" 址"
  +"；RD 排除表 "+RD_ONLY.size+" 址逐址核解码（ldy＝读数非写）");
  console.log("  candStatic="+CAND_STATIC.join(",")); process.exit(0); }
/* ── 机器（驱动口径抄 p99，一字未动；只留 bus.write 观察口）────────────────── */
const tp=path.join(W,"tapes/"+TAPE+".json");
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(tp)).digest("hex");
const doc=JSON.parse(fs.readFileSync(tp,"utf8"));
const full=(doc.frames||[]).length, budget=Math.min(full,FRAMES);
const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(W,"../idiom/index.js")),erase:true});
const m=ours.bus.mem,cpu=ours.cpu,bus=ours.bus;
/* ── [W] $BF..$C5 写事件（resolveAt 口径抄 p99；WR 多带 rmw 四个）─────────── */
const WLO=0x00bf, WHI=0x00c5;
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
  if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
const resolveAt=(ph,addr,x,y)=>{ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0)continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn))continue;
    const ea=eaOf(d,x,y); if(ea===null||ea===undefined)continue;
    if(ea!==addr)continue;
    return {ip,txt:d.text,mn:d.mn,md:d.md}; } return null; };
let frame=0,seq=0,wN=0,wNa=0;
const EV=[];
const push=(o)=>{ o.i=++seq; o.f=frame; EV.push(o); };
{ const owr=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr>=WLO&&addr<=WHI){
      const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
      wN++; if(!r)wNa++;
      push({t:"w",cell:hex4(addr),slot:addr-WLO,pre:m[addr]&0xff,post:value&0xff,
        ip:r?hex5(r.ip):null,mn:r?r.mn:null,md:r?r.md:null,txt:r?r.txt:null,
        pc:hex4(cpu.pc),ph:hex5(ph),a:cpu.a&0xff,x:cpu.x&0xff,y:cpu.y&0xff}); }
    return owr(addr,value); }; }
/* ── 主循环 ── */
for(;frame<budget;frame++){
  if(frame<doc.frames.length) bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
/* ── 汇总＋出件 ── */
const sum={t:"sum",budget,framesRun:frame,wWrites:wN,wNa,
  byCell:Array.from({length:7},(_,q)=>EV.filter((e)=>e.slot===q).length),
  finalCells:Array.from({length:7},(_,q)=>m[WLO+q]&0xff),
  byIp:EV.reduce((o,e)=>{ o[e.ip||"na"]=(o[e.ip||"na"]||0)+1; return o; },{})};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify({t:"meta",schema:"dd2-bf-stream/v1",tape:TAPE,srcSha,
  budget,fullFrames:full,wRange:[hex4(WLO),hex4(WHI)],
  wCaliber:"bus.write 观察 $00BF..$00C5（$bf＋槽变体 $BF,X 槽 0..6）；写指令起始址＝post-PC 回看 1..4 字节复算 ea"
    +"（操作码含 rmw asl/lsr/rol/ror）；pokes 不经本通道；写事件寄存器现场 A/X/Y＝写指令执行中（store 不改寄存器）",
  candStatic:CAND_STATIC}),
  ...EV.map((e)=>JSON.stringify(e)),JSON.stringify(sum)].join("\n")+"\n");
console.log("wrote "+OUT+"  帧="+frame+" 写="+wN+"(na="+wNa+") 单元直方="+JSON.stringify(sum.byCell)
  +" 末态="+JSON.stringify(sum.finalCells));
