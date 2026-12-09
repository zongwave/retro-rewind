"use strict";
/* P5b3 运动写手/派发探杆(证据通道固化，/tmp 一次性探杆的合体版)。
 * P5b5 增 mode=bank：$0316,0 写入与 $9E38/四臂调用全带 bank 归属——
 *   每行含 指令尾 PC+1(写事件读数以 PC+1 记录！指令起始址=其前一条，如 W@ph$81d1 的
 *     STA 实在 ph$81ce)、log 址(同 disph p2log)、PRG bank(hex，16KB 口径=phys>>14，
 *     与文档 bank2/bank6 一致)、X 槽号、写前值、栈顶返回址(caller)。
 *   caller 口径：本机 push 先写后减，故栈顶两项=JSR 压入的原始值=JSR 指令末字节址
 *     (ret$81ed ⇔ ph$81eb 的 JSR，RTS 实续 $81ee)；栈顶恒为 ret$8067 表示写入发生在
 *     ph$08065 JSR $80AD(7 槽动画派发循环)链内、经向量尾跳进入 handler(无自身 JSR 帧)。
 * 教训注记: phys 同名逻辑址可为不同物理拷贝(bank6 $181CA≠bank4 $081CA)，
 *   静态 JSR 站点归属必以「调用时代码所在 bank」运行时解析，静态扫描必配本探杆。
 * mode=writer  : 记录 $77,x/$80,x 槽写入(帧/phys PC+1/写值)——PC+1 落站勘定教训。
 * mode=param   : $0316,x(全部 7 槽)写入普查——每行 帧/槽/写前→写后/指令尾 PC+1/指令起始
 *                猜测址/opcode 字节/bank/caller/该槽状态字节 $6C。用于 R-MOVE-2 参数生命周期
 *                「写手是谁+写入参数从哪里来」两条链的分离取证（P5b8）。全带普查用
 *                --win 0-6000；按站聚合 + 逐槽时间线一次出。
 * mode=route    : 派发路由取证(P5b9)——在已证派发链三个决策点(ph$08058 帧级门通过 / ph$08057 被挡 /
 *                :  ph$080b0 handler 路由+此刻 $43,x 选择子)与内核入口 ph$09e38 同帧取样，
 *                :  用于「K 集合 == 路由到运动 handler 集合」的集合恒等断言。
 * mode=dispatch: 在已证 $9E38 定点乘派发壳外记录入参($030F 角/$0316 距/$BF/$6C)
 *                与出参($2B:$2C/$2F:$30 分量、$A4/$AD 亚像素累加、x16 前后)。
 * 用法: node tools/motion_probe.js --mode writer --frames 4000 --win 3210-3300,3950-4000
 *       node tools/motion_probe.js --mode dispatch --frames 4000 --win 3225-3245
 *       node tools/motion_probe.js --mode bank --frames 6000 --win 3100-3400,3900-4400

 *           [--hooks 0x081ca,0x181ca]  ($0316 写事+派发壳/四臂/追加入口的 bank 归属全带)
 * 注: $2B..$30 是瞬态 zp 单元格，dispatch 出参只在紧邻窗口可信(非管线帧可被覆写)。 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const mode=arg("--mode","writer");
const N=parseInt(arg("--frames","4000"),10);
const WIN=arg("--win","3210-3300").split(",").map(s=>s.split("-").map(v=>parseInt(v,10)));
const inWin=f=>WIN.some(([a,b])=>f>=a&&f<b);
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/tape_play1.json"),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require("../../idiom/index.js"),erase:true});
const m=ours.bus.mem;
let frame=0; const logs=[];
if(mode==="writer"){
  const bus=ours.bus, origWrite=bus.write.bind(bus);
  const ADDRS=arg("--addrs","77,80").split(",").map(v=>parseInt(v,16));
  bus.write=function(addr,value){
    if(inWin(frame)&&ADDRS.includes(addr))
      logs.push({f:frame,addr,v:value,phys:ours.cpu.physOf(ours.cpu.pc)});  // PC=指令尾+1
    return origWrite(addr,value);
  };
}else if(mode==="dispatch"){
  // P5b9：派发「谁调用」取证——入口即记 caller(栈顶返回址)+闸门候选现场量($6C 状态/$BF handler
  // 选择/$07C8 节拍/$0730 运动门/$0728 标志)，出参仍留原口径。
  const cpu=ours.cpu;
  const caller=(sp)=>"ret$"+(((m[0x100|((sp+2)&0xFF)]<<8)|m[0x100|((sp+1)&0xFF)]).toString(16));
  const ph=0x09e38, orig=ours.cpu.compiled[ph];
  if(!orig)throw new Error("no shell at $9E38");
  ours.cpu.compiled[ph]=(c)=>{
    const Y=m[0x19];
    const pre=inWin(frame)?{f:frame,Y,st:m[0x6C+Y],bf:m[0xBF+Y],dist:m[0x0316+Y],ang:m[0x030f+Y],
      x:m[0x77+Y]|(m[0x80+Y]<<8),
      beat:m[0x07C8+Y],mflg:m[0x0730+Y],sflg:m[0x0728+Y],step:m[0x07CB+Y],
      x77:m[0x77+Y],x80:m[0x80+Y],
      caller:caller(cpu.sp),sp:cpu.sp,px:cpu.x}:null;
    orig(c);
    if(pre)logs.push({...pre,c2B:m[0x2B]|(m[0x2C]<<8),c2F:m[0x2F]|(m[0x30]<<8),
      a4:m[0xA4+Y],ad:m[0xAD+Y],x1:m[0x77+Y]|(m[0x80+Y]<<8)});
  };
}else if(mode==="param"){
  const cpu=ours.cpu;
  const p2log=ph=>{const b=ph>>13,o=ph&0x1FFF;return (b&1)?0xA000+o:0x8000+o;};
  const bankOf=ph=>(ph>>14).toString(16);
  const caller=()=>"ret$"+(((m[0x100|((cpu.sp+2)&0xFF)]<<8)|m[0x100|((cpu.sp+1)&0xFF)]).toString(16));
  // ROM 字节必须走镜像读取：运行时 RAM 里的 PRG 已被 erase 抹成 $FF（零 ROM 复刻），
  // 用 m[] 取指令字节只会得到 ff——本模式初版就踩了这个坑。
  const prg=require("./rom_image.js").readRom([]).subarray(16);
  const STORE={0x85:2,0x95:2,0x94:2,0x84:2,0x8c:3,0x8e:3,0x86:2,0x96:2,
               0x8d:3,0x9d:3,0x99:3,0x81:2,0x91:2};
  const idiomAll=require("../../idiom/index.js").flatMap(d=>d.routines||[]);
  const routineOf=ph=>{                      // 该 phys 落在哪个已证例程 span 内
    for(const r of idiomAll) if((r.spans||[]).some(([lo,hi])=>ph>=lo&&ph<hi))
      return r.name+"@"+r.entryPhys.toString(16);
    return "UNPROVEN";
  };
  const bus=ours.bus,ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    const slot=addr-0x0316;
    if(inWin(frame)&&slot>=0&&slot<7){
      const ph=cpu.physOf(cpu.pc);                       // = 写指令结束后的 PC（写事件口径）
      let start=null,op=null;
      for(const len of [3,2,1]){ const st=ph-len, o=prg[st];
        if(STORE[o]===len){ start=st; op=o; break; } }
      logs.push({f:frame,slot,pre:m[addr],post:value,ph,log:p2log(ph),bank:bankOf(ph),
        start,op,routine:start===null?"?":routineOf(start),
        x:cpu.x,caller:caller(),st:m[0x6C+slot],y:m[0x19],sp:cpu.sp});
    }
    return ow(addr,value);
  };
}else if(mode==="route"){
  /* P5b9 派发路由取证：把「谁在何帧对哪个槽调用运动内核」归约到已证派发链
   * stage_gate_e8bit_800e → slot_scan_8058 → slot_animator_jmpi_80ad(查表 $80CA[$43,x<<1])。
   * 三个采样点全是「决策时刻」而非帧末：
   *   route = ph$080b0(slot_animator_jmpi_80ad 内 STA $19/TAX 之后)——本帧该槽确实被派发到某
   *           handler，此刻 $43,x 就是选择子、$003C,x 是扫描门读数(bit7 激活/bit5 冻结)。
   *   gate  = ph$08058(slot_scan_8058 循环体入口)——帧级门 $04A5&3==3 已通过。
   *   nohit = ph$08057(该门的 RTS 分支)——帧级门把整轮槽扫描挡掉。
   *   K     = ph$09e38 入口(内核真的被调用)。
   * 断言口径：K 的(帧,槽)集合应等于 route 中 $43,x ∈ 运动 handler 的(帧,槽)集合。 */
  const cpu=ours.cpu;
  const sc=()=>m[0x04A5];
  const per=(ph,tag)=>{ const orig=ours.cpu.compiled[ph];
    if(!orig){logs.push({t:"noshell",ph});return;}
    ours.cpu.compiled[ph]=(c)=>{ const r=m[0x19];
      if(inWin(frame)){ const L={t:tag,f:frame,slot:r,scan:m[0x003C+r],hand:m[0x0043+r],
          d:m[0x0316+r],ang:m[0x030F+r],st:m[0x006C+r],bf:m[0x00BF+r],a4:m[0x00A4+r],
          a5:sc(),pc:"ph$"+ph.toString(16)};
        if(tag==="K"){   // 栈回溯：内核入口可能不来自 ph$080ad 那条扫描环（第二条进入通道），
                        // 记栈顶 4 个返回址定案「谁真的把它叫起来的」。
          // 6502 JSR 压栈：SP+1=返回址低字节、SP+2=高字节 ⇒ 第 k 层帧 = (SP+1+2k, SP+2+2k)。
          // 逻辑址不足以定 bank（同名异体教训）⇒ 每层同时记 physOf(返回址)，
          // phys$08xxx=bank2 与 phys$18xxx=bank6 的拷贝立刻可分。
          L.stk=[]; for(let k=0;k<6;k++){
            const ra=(m[0x100|((cpu.sp+2+2*k)&0xFF)]<<8)|m[0x100|((cpu.sp+1+2*k)&0xFF)];
            const ph=cpu.physOf((ra+1)&0xFFFF);
            L.stk.push("ret$"+ra.toString(16)+(ph>=0?"@ph$"+ph.toString(16):"@ram"));}
          L.kph=cpu.physOf(cpu.pc); }
        logs.push(L); }
      return orig(c);};};
  // route 挂点选 ph$080b7 而不是 ph$080b0：$80B2 的 BMI 在 $43,x bit7 置位时**跳过** $80B0 所在
  // 指令块直落 $80B7，编译链下 $80b0 钩子会漏采（实测漏 28 条）。$80B7 是两条分支的必经合流点
  // （ASL/TAY/查表/JMPI 之前），且 $43,x 尚未被 handler 改写 ⇒ 仍是决策时刻读数。
  per(0x080ad,"enter"); per(0x080b7,"route"); per(0x080b0,"pre");
  per(0x08058,"gate"); per(0x08057,"nohit"); per(0x09e38,"K");
  // 运动 handler 入口(向量表 $80CA 的 7 个运动项)——route 与 K 之间的中间格，
  // 用来定「路由未记到但 handler 确实进了」的那 28 例到底从哪条通道进。
  for(const h of [[0x081ca,"H0"],[0x081f2,"H1"],[0x0825c,"H2"],[0x083ad,"H8"],
                  [0x087bf,"H26"],[0x08803,"H27"],[0x08e4c,"H56"]]) per(h[0],h[1]);
}else if(mode==="bank"){
  const cpu=ours.cpu;
  // 址口径与 tools/disph.js p2log 同源：slot=ph>>13，偶 slot→$8000 窗，奇 slot→$A000 窗。
  // bank 编号用仓库文档口径(16KB PRG bank = ph>>14)：phys$08xxx=bank2、phys$18xxx=bank6。
  const p2log=ph=>{const b=ph>>13,o=ph&0x1FFF;return (b&1)?0xA000+o:0x8000+o;};
  const bankOf=ph=>(ph>>14).toString(16);
  const caller=()=>"ret$"+(((m[0x100|((cpu.sp+2)&0xFF)]<<8)|m[0x100|((cpu.sp+1)&0xFF)]).toString(16));
  const bus=ours.bus,ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(inWin(frame)&&addr===0x0316)
      logs.push(`f${frame} W$0316=${value.toString(16)} PC+=ph$${cpu.physOf(cpu.pc).toString(16)} log$${p2log(cpu.physOf(cpu.pc)).toString(16)} b${bankOf(cpu.physOf(cpu.pc))} X=${cpu.x} pre=${m[0x316].toString(16)} ${caller()}`);
    return ow(addr,value);
  };
  // 默认挂点=已证派发壳与四臂；--hooks <hex[,hex...]> 追加任意 phys 入口(同名异体分 bank 各挂一次)。
  const hooks=[[0x09e38,"D9E38"],[0x09ecb,"armAB"],[0x09ed2,"armAD"],[0x09ed9,"armCD"],[0x09ee0,"armCB"]];
  for(const h of arg("--hooks","").split(",").filter(Boolean)) hooks.push([parseInt(h,16),"h$"+parseInt(h,16).toString(16)]);
  for(const [ph,name] of hooks){
    const orig=ours.cpu.compiled[ph]; if(!orig){logs.push(`no shell ph$${ph.toString(16)}`);continue;}
    ours.cpu.compiled[ph]=(c)=>{
      if(inWin(frame)){const Y=m[0x19];
        logs.push(`f${frame} ${name} Y=${Y} X=${cpu.x} d=${m[0x0316+Y].toString(16)} th=${m[0x030f+Y].toString(16)} ${caller()}`);}
      return orig(c);
    };
  }
}else throw new Error("unknown --mode");
for(let f=0;f<N;f++){frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();}
if(mode==="writer"){
  const bySite=new Map();
  for(const L of logs){const k="ph$"+L.phys.toString(16);
    const e=bySite.get(k)||{n:0,frames:[],vals:[]};e.n++;e.frames.push(L.f);e.vals.push(L.v);bySite.set(k,e);}
  console.log("total writes:",logs.length,"| writer sites:",bySite.size);
  for(const [k,e] of [...bySite.entries()].sort((a,b)=>b[1].n-a[1].n))
    console.log(k,"writes:",e.n,"frames:",e.frames.slice(0,14).join(","),"vals:",e.vals.slice(0,14).map(v=>v.toString(16)).join(","));
}else if(mode==="param"){
  const pad=(v,n=2)=>v.toString(16).padStart(n,"0");
  const jOut=arg("--json",null);
  if(jOut){ fs.writeFileSync(jOut,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
    console.log("param 写事件:",logs.length,"-> "+jOut); }
  const bySite=new Map();
  for(const L of logs){
    const k=`${L.start===null?"?":"ph$"+L.start.toString(16)} op=${pad(L.op)} log$${L.log.toString(16)} b${L.bank} ${L.routine}`;
    const e=bySite.get(k)||{n:0,slots:new Set(),pairs:new Map(),callers:new Set(),frames:[]};
    e.n++;e.slots.add(L.slot);e.callers.add(L.caller);e.frames.push(L.f);
    const pv=`${pad(L.pre)}->${pad(L.post)}`;e.pairs.set(pv,(e.pairs.get(pv)||0)+1);
    bySite.set(k,e);
  }
  console.log("param 写事件:",logs.length,"写站:",bySite.size,
    "槽分布:",JSON.stringify(logs.reduce((a,L)=>{a[L.slot]=(a[L.slot]||0)+1;return a;},{})));
  console.log("(口径：ph$…=写指令**起始**址；事件读数 PC+1 见 --json 的 ph 字段)");
  for(const [k,e] of [...bySite.entries()].sort((a,b)=>b[1].n-a[1].n))
    console.log(k,"n="+e.n,"slots=["+[...e.slots].join(",")+"]",
      "caller=["+[...e.callers].join(",")+"]",
      "值迁移="+[...e.pairs.entries()].sort((a,b)=>b[1]-a[1]).slice(0,6).map(([p,c])=>p+"×"+c).join(" "),
      "帧="+e.frames.slice(0,6).join(","));
  if(!jOut){ console.log("--- 时间线（前 40 条）---");
    for(const L of logs.slice(0,40))
      console.log(`f${L.f} s${L.slot} ${pad(L.pre)}->${pad(L.post)} @ph$${(L.start===null?"?":L.start.toString(16))}`
        +` b${L.bank} ${L.routine} X=${L.x} Y($19)=${L.y} st6C=${pad(L.st)} ${L.caller}`); }
  if([...bySite.keys()].some(k=>/ UNPROVEN|\?$/.test(k)))
    console.log("warn: 有写站不在已证例程 span 内（UNPROVEN/未知），须先归因再谈规则");
}else if(mode==="route"){
  const jOut=arg("--json",null);
  if(jOut){ fs.writeFileSync(jOut,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
    console.log("route 事件:",logs.length,"-> "+jOut); }
  const g=logs.filter(l=>l.t==="gate").length, nh=logs.filter(l=>l.t==="nohit").length;
  const R=logs.filter(l=>l.t==="route"), K=logs.filter(l=>l.t==="K");
  console.log("帧级门：通过(进扫描环)="+g+" 次，被挡(RTS)="+nh+" 次；$04A5 读数="+
    JSON.stringify(R.reduce((a,l)=>{a[l.a5]=(a[l.a5]||0)+1;return a;},{})));
  const handR=new Map(), handK=new Map();
  for(const l of R) handR.set(l.hand,(handR.get(l.hand)||0)+1);
  for(const l of K) handK.set(l.hand,(handK.get(l.hand)||0)+1);
  const fmt=m=>[...m.entries()].sort((a,b)=>b[1]-a[1]).map(([k,v])=>k+":r"+(handR.get(k)||0)+"K"+(handK.get(k)||0)).join(" ");
  console.log("$43,x handler 选择子(派发路由次数:内核调用次数)：");
  console.log("  "+fmt(handK));
  console.log("  其余仅路由不派发：",[...handR.entries()].filter(([k])=>!handK.has(k))
    .sort((a,b)=>b[1]-a[1]).slice(0,10).map(([k,v])=>k+":"+v).join(" "));
  console.log("route 总数="+R.length+"  K 总数="+K.length);
}else if(mode==="bank"){
  console.log("bank-trace lines:",logs.length);
  for(const L of logs) console.log(L);
}else{
  const jOut=arg("--json",null);
  if(jOut){ fs.writeFileSync(jOut,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
    console.log("dispatch 事件:",logs.length,"-> "+jOut); }
  const byCaller=new Map();
  for(const L of logs){ const e=byCaller.get(L.caller)||{n:0,slots:new Set(),st:new Map(),bf:new Set()};
    e.n++; e.slots.add(L.Y); e.st.set(L.st,(e.st.get(L.st)||0)+1); e.bf.add(L.bf); byCaller.set(L.caller,e); }
  console.log("dispatch hits in windows:",logs.length,"| caller 站:",byCaller.size);
  for(const [k,e] of [...byCaller.entries()].sort((a,b)=>b[1].n-a[1].n))
    console.log(" ",k,"n="+e.n,"slots=["+[...e.slots].join(",")+"]","bf=["+[...e.bf].join(",")+"]",
      "st6C="+[...e.st.entries()].sort((a,b)=>b[1]-a[1]).slice(0,6).map(([v,c])=>v.toString(16)+"×"+c).join(" "));
  if(!jOut) for(const L of logs) console.log("f",L.f,"Y",L.Y,"st",L.st.toString(16),"bf",L.bf,"dist",L.dist,"ang",L.ang.toString(16),
    "beat",L.beat,"mflg",L.mflg.toString(16),"sflg",L.sflg.toString(16),L.caller,
    "2B:2C",L.c2B.toString(16),"2F:30",L.c2F.toString(16),"a4",L.a4.toString(16),"ad",L.ad.toString(16),"x",L.x,"->",L.x1);
}
