"use strict";
/* P5b104 $bf 数组读者现产流（纯取证·零规则：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表件一字未动、sabotage 零改动零阶段）
 *
 * 一条问题：p5b101 闭合了 $BF..$C5 的写手名册（42 笔全归到指令）。本批问反面——
 *   **谁在读这些格**：每一笔窗口内数据通道读由哪条指令发起、算哪种读、读的哪个槽、值多少。
 *   读者决定写入值 {0,1,2,3,30} 的领域语义（p5b101 只答了值从哪来，没答值被谁消费）。
 *
 * 通道＝bus.read 封装（透传，不改机器）：
 *   - 取指/助读常量周期带 constVal（编译产物常量替换通道）⇒ cv!==undefined 者跳过。
 *   - 归属＝post-PC 回看 1..4 字节取可解码＋带操作数形态的指令，再按**本机地址段的读序列**
 *     逐笔对号（不是只看 ea==addr——v1 那样得 na=5073，全数落在 zp,X 的无效读上）。
 *   - 读序列取自机器层源码，两条执行路径同构、逐行引证：
 *       core/cpu/mos6502.js ea() 第 84-104 行；tools/compile_prg.js eaCode() 第 43-64 行
 *       + opndCode()/jmpi 第 140 行。二者对同一指令发出同一串总线读：
 *         z   : [zp]data
 *         X   : [zp]dummy → [(zp+x)&FF]data      （zp,X 的无效读落在**未变址**的 zp 上）
 *         Y   : [zp]dummy → [(zp+y)&FF]data
 *         a   : [abs]data
 *         A/B : (跨界或写模式)[(base&FF00)|(ea&FF)]dummy → [ea]data
 *         I   : [z]dummy → [(z+x)&FF]ptr → [+1]ptr → [ea]data
 *         J   : [z]ptr → [(z+1)&FF]ptr → (跨界或写模式)dummy → [ea]data
 *         jmpi: [abs]ptr → [(abs&FF00)|((abs+1)&FF)]ptr
 *     角色三名：data＝值进寄存器/参与运算（消费者）；ptr＝该格被当指针字节消费；
 *     dummy＝机器层无效读（真 6502 变址寻址同有，值丢弃，**不是消费者**）。
 *   - 同一指令实例的多笔窗口读按序列序对号（键 f|ip|pc|x|y；序列头对不上则重开一轮，
 *     变址=0 时 dummy 与 data 同址也能分成两笔）。
 *   - rmw 的读周期同样入册；pokes 走 m[a]=v 不经本通道；无静态名册——观察完备＝bus.read。
 * 用法: node tools/p104_bf_read_stream.js --selfcheck
 *       node tools/p104_bf_read_stream.js --tape tape_play1 --frames 6000 --out /tmp/p104/A.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const SELF=HAS("--selfcheck");
if(SELF&&HAS("--tape")) throw new Error("--selfcheck 与 --tape 互斥");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N");
const TAPE=arg("--tape"), FRAMES=SELF?1:parseInt(arg("--frames"),10), OUT=arg("--out","");
if(!SELF&&!OUT) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数");
/* 写/读写助记符（决定 A/B/J 是否多发一次助读：ea(md,true) 的 w 支／eaCode 的 store 支）*/
const ST_WR=new Set(["sta","stx","sty","sax","sha","slo","sre","rla","rre","inc","dec",
  "asl","lsr","rol","ror","arr","alr"]);
/* 纯存助记符：本机只发地址段助读，不发数据读（mos6502.js 265-270 行 sta 支／compile_prg.js 116-120 行）*/
const ST_ONLY=new Set(["sta","stx","sty","sax","sha"]);
/* 一条指令在窗口外也要列全的读序列：[{a,role}] */
const readSeq=(d,x,y,m)=>{
  const store=ST_WR.has(d.mn);
  const zp=d.zp!==undefined?d.zp&0xff:0, abs=d.abs!==undefined?d.abs&0xffff:0;
  const ptrR=(p)=>[{a:p&0xffff,role:"ptr"},{a:(p&0xff00)|((p+1)&0xff),role:"ptr"}];
  const D=(a)=>store&&ST_ONLY.has(d.mn)?[]:[{a,role:"data"}];
  switch(d.md){
    case "z": return D(zp);
    case "X": return [{a:zp,role:"dummy"}].concat(D((zp+x)&0xff));
    case "Y": return [{a:zp,role:"dummy"}].concat(D((zp+y)&0xff));
    case "a": return d.mn==="jmpi"? ptrR(abs) : D(abs);
    case "A": case "B": { const base=abs, ea=(base+(d.md==="A"?x:y))&0xffff;
      const cross=(ea&0xff00)!==(base&0xff00);
      const L=[]; if(cross||store)L.push({a:(base&0xff00)|(ea&0xff),role:"dummy"});
      L.push(...D(ea)); return L; }
    case "I": { const ep=(zp+x)&0xff, ea=m[ep]|(m[(ep+1)&0xff]<<8);
      return [{a:zp,role:"dummy"},{a:ep,role:"ptr"},{a:(ep+1)&0xff,role:"ptr"}].concat(D(ea)); }
    case "J": { const base=m[zp]|(m[(zp+1)&0xff]<<8), ea=(base+y)&0xffff;
      const cross=(ea&0xff00)!==(base&0xff00);
      const L=[{a:zp,role:"ptr"},{a:(zp+1)&0xff,role:"ptr"}];
      if(cross||store)L.push({a:(base&0xff00)|(ea&0xff),role:"dummy"});
      L.push(...D(ea)); return L; }
    default: return []; }
};
const MEM_MD=new Set(["z","X","Y","a","A","B","I","J"]);
const resolveAt=(ph,addr,x,y,m)=>{ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0)continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!MEM_MD.has(d.md))continue;
    const L=readSeq(d,x,y,m);
    let k=0; for(const e of L){ if(e.a!==addr)continue;
      return {ip,txt:d.text,mn:d.mn,md:d.md,role:e.role,k}; k++; }
    return null; } return null; };
/* 静态自检：RD 排除表（p5b101 ldy $bf,X 读数站）仍解码；且 zp,X 序列首笔落未变址 zp */
const RD_ADDR=[0x04a65,0x081ff,0x0afc4,0x0b01b,0x0d963,0x1e923];
if(SELF){ for(const a of RD_ADDR){ const d=SS.dec(a);
    if(!d||d.mn!=="ldy") throw new Error("RD 址 ph$"+a.toString(16)+" 实为 "+(d?d.mn:"解不动")); }
  const dummy=new Uint8Array(0x10000); dummy[0xc0]=0x00; dummy[0xc1]=0x12;
  const s1=readSeq(SS.dec(0x1e923),2,0,dummy);
  if(!(s1[0].a===0xbf&&s1[0].role==="dummy"&&s1[1].a===0xc1)) throw new Error("zp,X 序列口径漂移");
  const pm=new Uint8Array(0x10000); pm[0x29]=0x00; pm[0x2a]=0x12;
  const s2=readSeq({mn:"lda",md:"I",zp:0x29},0,0,pm);
  if(!(s2[0].role==="dummy"&&s2[0].a===0x29&&s2[1].a===0x29&&s2[3].role==="data"&&s2[3].a===0x1200))
    throw new Error("(zp,X) 序列口径漂移");
  const s3=readSeq({mn:"jmpi",md:"a",abs:0x00bf},0,0,dummy);
  if(!(s3.length===2&&s3[0].role==="ptr"&&s3[1].a===0x00c0)) throw new Error("jmpi 序列口径漂移");
  console.log("PASS 静态自检：RD 排除表 "+RD_ADDR.length+" 址仍解码为 ldy；zp,X／(zp,X)／jmpi 读序列口径与机器层源码一致（本机不入库名册，闭合靠 bus.read 观察＋na=0）");
  process.exit(0); }
/* ── 机器（驱动口径抄 p101/p102，一字未动）────────────────────────────────── */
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
const WLO=0x00bf, WHI=0x00c5;
let frame=0,seq=0,rN=0,rNa=0,fetchSkip=0;
const nRole={data:0,dummy:0,ptr:0};
const PROG=new Map();     /* 指令实例（本帧内 ip|pc|x|y）→ 读序列已消费笔数 */
const EV=[];
{ const orr=bus.read.bind(bus);
  bus.read=function(addr,cv){ const v=orr(addr,cv);
    if(addr>=WLO&&addr<=WHI){
      if(cv!==undefined){ fetchSkip++; return v; }        /* 取指/助读常量通道＝非数据读 */
      const ph=cpu.physOf(cpu.pc);
      let hit=null;
      for(let l=1;l<=4&&!hit;l++){ const ip=ph-l; if(ip<0)continue;
        const d=SS.dec(ip); if(!d||d.len!==l||!MEM_MD.has(d.md))continue;
        const L=readSeq(d,cpu.x,cpu.y,m); if(!L.length)continue;
        const key=f+"|"+ip+"|"+cpu.pc+"|"+cpu.x+"|"+cpu.y;
        let k=PROG.get(key)||0;
        if(k<L.length&&L[k].a===addr){ /* 续上一轮 */ }
        else { k=0; if(!(L[0].a===addr)) continue; }
        PROG.set(key,k+1);
        hit={ip,txt:d.text,mn:d.mn,md:d.md,role:L[k].role,seqPos:k,seqLen:L.length}; }
      rN++; if(!hit)rNa++; seq++;
      EV.push({t:"r",i:seq,f:frame,cell:hex4(addr),slot:addr-WLO,val:v&0xff,
        role:hit?hit.role:null,ip:hit?hex5(hit.ip):null,mn:hit?hit.mn:null,
        md:hit?hit.md:null,txt:hit?hit.txt:null,k:hit?hit.seqPos:null,kl:hit?hit.seqLen:null,
        pc:hex4(cpu.pc),ph:hex5(ph),a:cpu.a&0xff,x:cpu.x&0xff,y:cpu.y&0xff});
      if(hit)nRole[hit.role]++; }
    return v; }; }
let f=0;
for(;f<budget;f++){ frame=f; PROG.clear();   /* 实例键是帧内现场：跨帧不续 */
  if(f<doc.frames.length) bus.setButtons(1,doc.frames[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
frame=f;
/* ── 汇总＋出件 ── */
const sum={t:"sum",budget,framesRun:frame,rReads:rN,rNa,fetchSkip,nRole,
  byCell:Array.from({length:7},(_,q)=>EV.filter((e)=>e.slot===q).length),
  byRoleCell:Array.from({length:7},(_,q)=>({
    data:EV.filter((e)=>e.slot===q&&e.role==="data").length,
    dummy:EV.filter((e)=>e.slot===q&&e.role==="dummy").length,
    ptr:EV.filter((e)=>e.slot===q&&e.role==="ptr").length})),
  finalCells:Array.from({length:7},(_,q)=>m[WLO+q]&0xff),
  byIp:EV.reduce((o,e)=>{ o[(e.ip||"na")+"/"+(e.role||"-")]=(o[e.ip||"na"]||0)+1; return o; },{})};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify({t:"meta",schema:"dd2-bfread-stream/v2",tape:TAPE,srcSha,
  budget,fullFrames:full,wRange:[hex4(WLO),hex4(WHI)],
  roleCaliber:"data＝值进寄存器/参与运算（消费者）；ptr＝该格被当指针字节消费；"
    +"dummy＝机器层变址/写模式无效读（真 6502 同有，值丢弃，不是消费者）。读序列逐笔对号，"
    +"序列取自 core/cpu/mos6502.js ea() 84-104 行与 tools/compile_prg.js eaCode() 43-64 行（两路同构）",
  rCaliber:"读通道＝bus.read 观察 $00BF..$00C5，cv!==undefined（取指/助读常量通道）跳过；"
    +"发起指令＝post-PC 回看 1..4 字节可解码＋内存操作数形态＋该指令读序列逐笔对号（不限助记符）；"
    +"rmw 读周期同样入册；pokes 走 m[a]=v 不经本通道；无静态名册——观察完备＝bus.read"}),
  ...EV.map((e)=>JSON.stringify(e)),JSON.stringify(sum)].join("\n")+"\n");
console.log("wrote "+OUT+"  帧="+frame+" 读="+rN+"(na="+rNa+") data="+nRole.data
  +" dummy="+nRole.dummy+" ptr="+nRole.ptr+" 取指跳过="+fetchSkip
  +" 单元直方="+JSON.stringify(sum.byCell));
