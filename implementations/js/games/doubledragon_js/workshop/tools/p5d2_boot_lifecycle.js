"use strict";
/* P5d2 · 多重置 boot 生命周期取证（issue #2 的 P0-a＋P0-b＋P1-a＋P1-b 同一趟取证）
 * 四档（**同一份仪器字节**，只是 mode 不同）：
 *   control      零 instrumentation（每 boot 只做表/名册审计）＝行为指纹对照组
 *   teardown     新路径：boot 开头 installer.install（存原件→unwrap→单层→装后 depth 自证）
 *                boot 收尾 verifyInstalled→auditTable→auditIdiom→**uninstall**→复扫
 *                期望：跨 boot 表残留 0／idiom 侧污染 0／repair 动作 0 次／逐门链长恒 1／逐门到站层数恒 1
 *   no-teardown  旧口径（p167/p168 那种"钩留着跨 boot＋事后修"）＝对照档
 *                期望：boot≥2 起表审看见自家遗留；applyIdioms 把钩件当原件写进 mod.gen / shell.__idioOrig；
 *                repair 真发生且修完归零 ⇒ 证明"污染是真的"，不是 teardown 档的空断言
 *   doublewrap   负对照：装机走新路径，装完**再故意套一层** ⇒ 审计必须当场看见 2 层／嵌套／hooked
 *                （这一档是给"审计有牙"用的，不是给结论用的）
 * 门族（P0-a 的"所有 gate"取两层口径＝门集合逐门 ⇄ 整张共享表全扫）：
 *   std  ＝p166 发布门族 8 枚（逐门字节自检）
 *   wide ＝std ＋ 6 枚 idiom 入口门（名册里 entryPhys 最小者）＋ 6 枚非 idiom 编译表门（表键最小者）
 *   auditTable 每次扫**整张** cpu.compiled ⇒ "别处没留钩"是实测，不是声明
 * reset 路径（P1-b）：resets 全部来自带子自己；本批实跑 bossinj(2)/play_l4(3)/play_l6(4)/pause(1)/gameover(1)
 * 用法：node p5d2_boot_lifecycle.js --tape t --band b --frames N --mode control|teardown|no-teardown|doublewrap \
 *          --json out.jsonl [--gates std|wide] */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const TAPE=arg("--tape",""), BAND=arg("--band",""), N=parseInt(arg("--frames","0"),10);
const JOUT=arg("--json",""), MODE=arg("--mode",""), GSET=arg("--gates","wide");
if(!(TAPE&&BAND&&N&&JOUT)) throw new Error("需要 --tape/--band/--frames/--json");
if(["control","teardown","no-teardown","doublewrap"].indexOf(MODE)<0) throw new Error("--mode 不认："+MODE);
if(["std","wide"].indexOf(GSET)<0) throw new Error("--gates 只认 std|wide");
const sha256=b=>crypto.createHash("sha256").update(b).digest("hex");
const sha=p=>sha256(fs.readFileSync(p));
const hex2=b=>(b&0xff).toString(16).padStart(2,"0"), hex5=b=>"ph$"+b.toString(16), hex4=b=>b.toString(16).padStart(4,"0");
const ST=require("./paramlife_static.js"); const prg=ST.prg;
const tapeDoc=JSON.parse(fs.readFileSync(path.isAbsolute(TAPE)?TAPE:path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames, RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
const TAPEP=path.isAbsolute(TAPE)?TAPE:path.join(W,TAPE);
const FD=fs.openSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT),"w");
let WBUF=""; const out=o=>{ const s=JSON.stringify(o)+"\n"; if(WBUF.length>65536){fs.writeSync(FD,WBUF);WBUF="";} WBUF+=s; };
const flush=()=>{ if(WBUF.length){fs.writeSync(FD,WBUF);WBUF="";} };
const IDIOM=require(path.join(W,"..","idiom","index.js"));
const GI=require("./gate_installer.js"); const {createInstaller,HOOK:GIHOOK}=GI;
const IDIOM_AT={}; for(const mod of IDIOM) for(const rt of (mod.routines||[])) IDIOM_AT[rt.entryPhys]=true;
function chk(ph,bytes){ for(let k=0;k<bytes.length;k++) if(prg[ph+k]!==bytes[k])
  throw new Error(hex5(ph)+" 字节自检失败 +"+k+"="+prg[ph+k].toString(16)+"≠"+bytes[k].toString(16)); }
const STD=[{n:"g245",ph:0x14245,bytes:[0xbd,0x30,0x07]},{n:"g263",ph:0x14263,bytes:[0xb1,0x00,0xc9]},
  {n:"g26d",ph:0x1426d,bytes:[0x4c,0x17,0x83]},{n:"g317",ph:0x14317,bytes:[0x29,0x3f,0xaa]},
  {n:"g503",ph:0x14503,bytes:[0xa9,0x80,0x9d]},{n:"g110",ph:0x14110,bytes:[0xb1,0x00,0x10]},
  {n:"g116",ph:0x14116,bytes:[0xb1,0x00,0x30]},{n:"gnmi",ph:0x1ec26,bytes:[0x40,0x00,0xb8]}];
for(const g of STD) chk(g.ph,g.bytes);
const GATES=STD.map(g=>({n:g.n,ph:g.ph,kind:"std",idiomEntry:!!IDIOM_AT[g.ph]}));
/* 扩门（wide）＝p166 八门之外再加两类样本，让 P0-a 的"所有 gate"不只落在同一批门上。
 * 选点依据＝一次性热区实测（整张编译表挂计数钩＋tape_play_l4 前 4000 帧，distinct 入口 8894 枚）
 * 取"到站多且分散在不同 bank/不同例程"的入口，字节冻结成字面 ⇒ 运行时逐门自检。
 * 6 枚 idiom 入口门（名册在册）＋6 枚非 idiom 编译表门（名册不在册），boot1 逐门验三件事：
 *   字节⇄冻结字面 / 在册性⇄声明 / 表项是函数。 */
const EXTRA_IDIOM=[{n:"i1ff2d",ph:0x1ff2d,bytes:[72,138,72]},{n:"i1ea7b",ph:0x1ea7b,bytes:[164,12,177]},
  {n:"i1eb19",ph:0x1eb19,bytes:[36,27,80]},{n:"i1077b",ph:0x1077b,bytes:[177,47,48]},
  {n:"i145a6",ph:0x145a6,bytes:[189,40,7]},{n:"ib394",ph:0xb394,bytes:[164,27,185]}];
const EXTRA_NATIVE=[{n:"n1ee25",ph:0x1ee25,bytes:[240,252,96]},{n:"n1fb41",ph:0x1fb41,bytes:[5,225,41]},
  {n:"n1eddb",ph:0x1eddb,bytes:[201,2,144]},{n:"n1fe72",ph:0x1fe72,bytes:[202,208,252]},
  {n:"n148e8",ph:0x148e8,bytes:[70,2,144]},{n:"n1d842",ph:0x1d842,bytes:[157,0,2]}];
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
let machine=null,bus=null,cpu=null,frame=0,boots=0,prevTable;
let CNT={},NEST={},RAW={},ORIG={},ACT={}; const TOT={};
function resetCounters(){ CNT={}; NEST={}; RAW={}; ORIG={}; ACT={};
  for(const g of GATES){ CNT[g.n]=0; NEST[g.n]=0; RAW[g.n]={}; ORIG[g.n]={}; ACT[g.n]=0; TOT[g.n]=(TOT[g.n]||0); } }
/* 钩件本体：到站先自增在途层数再跨 orig() —— 内层包装只有这样才能看见"自己还挂在栈上"（p168 在册口径） */
function mkBody(g){ return function body(c,orig){ CNT[g.n]++; TOT[g.n]++; ACT[g.n]++; const d=ACT[g.n];
  RAW[g.n][d]=(RAW[g.n][d]||0)+1; if(d>1) NEST[g.n]++;
  const kind=(orig&&orig[GIHOOK])?"hooked":"pristine"; ORIG[g.n][kind]=(ORIG[g.n][kind]||0)+1;
  try{ return orig(c); } finally{ ACT[g.n]--; } }; }
const installer=createInstaller({gates:GATES,idiom:IDIOM,tag:"p5d2-"+MODE,makeHook:mkBody});
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),idiom:IDIOM,erase:true});
  bus=machine.bus; cpu=machine.cpu; boots++;
  const M=cpu.compiled;
  if(boots===1&&GSET==="wide"){
    for(const g of EXTRA_IDIOM){ chk(g.ph,g.bytes);
      if(!IDIOM_AT[g.ph]) throw new Error("扩门自称 idiom 入口但名册里没有："+hex5(g.ph));
      if(typeof M[g.ph]!=="function") throw new Error("扩门不在编译表上："+hex5(g.ph));
      GATES.push({n:g.n,ph:g.ph,kind:"idiom-extra",idiomEntry:true}); }
    for(const g of EXTRA_NATIVE){ chk(g.ph,g.bytes);
      if(IDIOM_AT[g.ph]) throw new Error("扩门自称非 idiom 但名册里有："+hex5(g.ph));
      if(typeof M[g.ph]!=="function") throw new Error("扩门不在编译表上："+hex5(g.ph));
      GATES.push({n:g.n,ph:g.ph,kind:"native-extra",idiomEntry:false}); } }
  resetCounters();
  const row={t:"boot",b:boots,f:frame,resetsSeen:RESETS.filter(x=>x<=frame).length,gateSet:GATES.length,
    sameTable:prevTable===undefined?null:(M===prevTable)};
  prevTable=M;
  row.startAudit={table:installer.auditTable(M),idiom:installer.auditIdiom(),repaired:[]};
  if(MODE!=="control"){
    if(MODE==="no-teardown"){ row.startAudit.repaired=installer.repairIdiom();
      row.startAudit.idiomAfterRepair=installer.auditIdiom(); }
    const ins=installer.install(machine);
    row.install={rows:ins.rows,table:ins.table};
    if(MODE==="doublewrap"){ for(const g of GATES){ const cur=M[g.ph], o=cur, body=mkBody(g);
      const w=(c)=>body(c,o); w[GIHOOK]="p5d2-doublewrap"; w[GI.BASE]=o; M[g.ph]=w; }
      row.doublewrap=installer.verifyInstalled(machine); }
  }
  out(row);
}
function fingerprint(){
  const vb=machine.video(), vbBuf=Buffer.from(vb.buffer,vb.byteOffset,vb.byteLength);
  const h=crypto.createHash("sha256"); h.update(Buffer.from(bus.mem.buffer,0,0x800)); h.update(vbBuf);
  return {ramFbSha:h.digest("hex"),frameBufSha:sha256(vbBuf),cyc:bus.cycles,pc:hex5(cpu.pc&0xffff),
    sp:hex2(cpu.sp),a:hex2(cpu.a),x:hex2(cpu.x),y:hex2(cpu.y),st:hex2(cpu.status),
    v:hex4(machine.ppu.v),line:machine.ppu.line,dot:machine.ppu.dot,odd:machine.ppu.oddFrame};
}
function bootEnd(){
  const M=cpu.compiled;
  const row={t:"bootend",b:boots,f:frame,
    counters:Object.fromEntries(GATES.map(g=>[g.n,{arrivals:CNT[g.n],nested:NEST[g.n],
      rawDepth:RAW[g.n],origKind:ORIG[g.n]}]))};
  if(MODE!=="control"){ row.verifyInstalled=installer.verifyInstalled(machine);
    row.tableAfterRun=installer.auditTable(M); row.idiomAfterRun=installer.auditIdiom(); }
  if(MODE==="teardown"){ row.uninstall=installer.uninstall(machine);
    row.tableAfterUninstall=installer.auditTable(M); row.idiomAfterUninstall=installer.auditIdiom(); }
  row.fp=fingerprint();
  out(row);
}
boot();
let ri=0;
for(frame=0;frame<N;frame++){
  if(RESETS[ri]===frame){ ri++; bootEnd(); boot(); }
  if(frame<tape.length) bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) bus.mem[a]=v;
  machine.frame();
}
bootEnd(); flush();
out({t:"tail",mode:MODE,band:BAND,gates:GSET,tape:TAPE,tapeSha:sha(TAPEP),frames:N,boots,
  resetFrames:RESETS,gateNames:GATES.map(g=>({n:g.n,ph:hex5(g.ph),kind:g.kind,idiomEntry:g.idiomEntry})),
  totalArrivals:Object.fromEntries(GATES.map(g=>[g.n,TOT[g.n]||0])),
  producer:"tools/p5d2_boot_lifecycle.js",producerSha:sha(__filename),
  installerSha:sha(path.join(__dirname,"gate_installer.js")),
  staticSha:sha(path.join(__dirname,"paramlife_static.js"))});
flush();
const sz=fs.statSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT)).size;
if(sz<200) throw new Error("产物只有 "+sz+" 字节，不算跑完");
const depthBad=[]; for(const g of GATES) for(const k in RAW[g.n]||{}) if(Number(k)!==1) depthBad.push(g.n+"@"+k);
console.log("PASS mode="+MODE+" band="+BAND+" boots="+boots+" gates="+GATES.length+
  " arrivals="+JSON.stringify(tail_arr())+" depthHistKeys="+JSON.stringify(depthBad.length?depthBad:"all-1"));
function tail_arr(){ const o={}; for(const g of GATES) o[g.n]=TOT[g.n]||0; return o; }
