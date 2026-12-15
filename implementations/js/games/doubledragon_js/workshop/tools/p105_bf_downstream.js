"use strict";
/* P5b105 $BF..$C5 data 站下游用法（静态前向消费走查·纯取证）。
 * 输入＝p104 名册件（role=data 站）＋ROM 实字节（md5 钉 b83eaf48d6047101ad604c830ba44e3a）。
 * 口径：站＝机器执行证过的指令边界（p104 流证）；从站的下一条指令起按本机 SPEC 表
 *   线性走查（"a"=绝对 3 字节、"c"=累加器 1 字节——P5b14 勘正过 dec() 的同一条），
 *   跟踪装载值（tax/tay/txa/tya＝换寄存器续跟，不算消费），第一个**直接消费/改写点**＝分类；
 *   消费前被覆写／遇分支·jsr·rts·jmp／预算耗尽／未公开操作码 ⇒ 显式 opaque_*，不猜。
 * 射程：静态直线前缀上的首次直接消费；不是运行期保证——前缀可能被别处跳入，
 *   amb 注记＝本例程 span 内线性解码出的相对分支目标落进走查内点（注记非判据）。
 * 闸门：G0 ROM md5／G1 名册自洽（站计数和⇄sum.nData＋ip 唯一）／G2 解码⇄名册 mn·md／
 *   G3 类别⇄枚举＋走查长度≤budget+2／G4 分类计数和⇄站数／P 答案钉（分类计数＋逐站 sha）。 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const argv={}; for(let i=2;i<process.argv.length;i++){ const a=process.argv[i];
  if(a.startsWith("--")){ const k=a.slice(2),n=process.argv[i+1];
    argv[k]=(n===undefined||n.startsWith("--"))?true:n; i++; } }
function fail(g,msg){ console.log("FAIL "+g+"："+msg); process.exit(1); }
const ROMMD5="b83eaf48d6047101ad604c830ba44e3a";
const BUDGET=argv.budget!==undefined?parseInt(argv.budget,10):10;
const specSrc=fs.readFileSync(path.join(WS,"core","cpu","mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
if(T.length!==256) fail("G0","SPEC 条目 "+T.length+"≠256");
const MN=T.map(e=>e.slice(0,e.indexOf(","))), MD=T.map(e=>e.slice(e.indexOf(",")+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
for(const k of Object.keys(LEN)) if(!Object.values(MD).includes(k)&&!["m"].includes(k))
  fail("G0","LEN 表含 SPEC 未用模式 "+k);
let P=null;
function loadRom(){ const buf=argv.rom?fs.readFileSync(argv.rom):require("./rom_image.js").readRom([]);
  const md5=crypto.createHash("md5").update(buf).digest("hex");
  if(md5!==ROMMD5) fail("G0","ROM md5="+md5+" ≠ 钉 "+ROMMD5);
  P=Buffer.from(buf).subarray(16); }
function dec(ph){ const op=P[ph]; if(op===undefined) fail("G2","越界 ph$"+ph.toString(16));
  const md=MD[op]; if(LEN[md]===undefined) fail("G2","未知模式 "+md+" @ph$"+ph.toString(16));
  const o=P[ph+1]||0, ab=((P[ph+2]||0)<<8)|o;
  const d={ph,op,mn:MN[op],md,len:LEN[md],arg:"",target:null};
  if(md==="i") d.arg="#$"+o.toString(16);
  else if(md==="z") d.arg="$"+o.toString(16);
  else if(md==="X") d.arg="$"+o.toString(16)+",X";
  else if(md==="Y") d.arg="$"+o.toString(16)+",Y";
  else if(md==="I") d.arg="($"+o.toString(16)+",X)";
  else if(md==="J") d.arg="($"+o.toString(16)+"),Y";
  else if(md==="a") d.arg="$"+ab.toString(16).padStart(4,"0");
  else if(md==="A") d.arg="$"+ab.toString(16).padStart(4,"0")+",X";
  else if(md==="B") d.arg="$"+ab.toString(16).padStart(4,"0")+",Y";
  else if(md==="r"){ d.target=ph+2+((o^0x80)-0x80); }
  d.txt=d.mn+(d.arg?" "+d.arg:""); return d; }
/* 已证例程 span＋相对分支目标集（amb 注记用；--norout 跳过） */
let routineAt=null,brTargets=null;
if(!argv.norout){ const SS=require("./selector_static.js"); routineAt=SS.routineAt;
  brTargets=new Map();
  SS.routines.forEach(r=>{ for(const [lo,hi] of (r.spans||[])){ const s=new Set();
    for(let pc=lo;pc<hi;){ let d; try{ d=dec(pc); }catch(e){ break; }
      if(d.md==="r") s.add(d.target); pc+=d.len; }
    brTargets.set(lo+"-"+hi,s); } }); }
function ambOf(ip,addrs){ if(!routineAt) return null; const r=routineAt(ip); if(!r) return null;
  let hit=0;
  for(const [lo,hi] of (r.spans||[])) if(ip>=lo&&ip<hi){ const s=brTargets.get(lo+"-"+hi);
    if(s) for(const a of addrs) if(a!==ip&&s.has(a)) hit++; }
  return hit; }
/* 走查 */
const A_USE={cmp:"cmp",bit:"bit",adc:"alu",sbc:"alu",and:"alu",ora:"alu",eor:"alu",sta:"store",pha:"stack"};
const X_USE={cpx:"cmp",stx:"store",inx:"inc",dex:"inc"};
const Y_USE={cpy:"cmp",sty:"store",iny:"inc",dey:"inc"};
const ACC_SELF={asl:"alu_acc",lsr:"alu_acc",rol:"alu_acc",ror:"alu_acc"};
/* 转移＝src→dst：仅当值在 src 才续跟到 dst；值在 dst＝被覆写（lost）；否则与值无关 */
const XFER={tax:["A","X"],txa:["X","A"],tay:["A","Y"],tya:["Y","A"]};
const WRITES={lda:"A",ldx:"X",ldy:"Y",tax:"X",txa:"A",tay:"Y",tya:"A",pla:"A",plp:"P",tsx:"X",txs:"SP",
  plv:"P",ldy2:null};
const UNDOC=new Set(["slo","rla","sre","rra","lax","sax","xaa","alr","arr","anc","sha","shx","shy","tas"]);
const CLS_OK=new Set(["cmp","bit","alu","alu_acc","inc","store","stack","index",
  "opaque_badload","opaque_lost","opaque_rts","opaque_rti","opaque_jmp","opaque_jsr","opaque_cf",
  "opaque_budget","opaque_undoc","opaque_brk","opaque_kil"]);
function walk(ip){
  const d0=dec(ip); const out=[d0.txt], addrs=[ip];
  if(!["lda","ldx","ldy"].includes(d0.mn)) return {cls:"opaque_badload",walk:out,cons:d0.txt,addrs};
  let live={lda:"A",ldx:"X",ldy:"Y"}[d0.mn], xfer=null, pc=ip+d0.len;
  for(let steps=0;steps<BUDGET;steps++){
    const d=dec(pc); out.push(d.txt); addrs.push(pc);
    if(UNDOC.has(d.mn)) return {cls:"opaque_undoc",walk:out,cons:d.txt,operand:d.arg,addrs,xfer};
    let use=null;
    if(XFER[d.mn]){ const [src,dst]=XFER[d.mn];
      if(live===src){ xfer=(xfer||"")+"/"+d.mn; live=dst; pc+=d.len; continue; }
      if(live===dst) return {cls:"opaque_lost",walk:out,cons:d.txt,addrs,xfer}; }
    else if(live==="A"){ if(A_USE[d.mn]) use={kind:A_USE[d.mn]};
      else if(d.md==="c"&&ACC_SELF[d.mn]) use={kind:ACC_SELF[d.mn]}; }
    else if(live==="X"){ if(X_USE[d.mn]) use={kind:X_USE[d.mn]};
      else if(["X","A","I"].includes(d.md)&&["lda","ldx","ldy","sta","stx","sty","cmp","cpx","cpy","adc","sbc","and","ora","eor","bit","jmp"].includes(d.mn)) use={kind:"index"}; }
    else if(live==="Y"){ if(Y_USE[d.mn]) use={kind:Y_USE[d.mn]};
      else if(["B","J"].includes(d.md)&&["lda","ldx","ldy","sta","stx","sty","cmp","cpx","cpy","adc","sbc","and","ora","eor"].includes(d.mn)) use={kind:"index"}; }
    if(use){ let nb=null;
      if(["cmp","bit","alu","alu_acc","inc"].includes(use.kind)){ const d2=dec(pc+d.len);
        if(d2.md==="r") nb=d2.txt+"→ph$"+d2.target.toString(16); }
      return {cls:use.kind,to:use.to,walk:out,cons:d.txt,operand:d.arg||null,mode:d.md,branch:nb,addrs,xfer}; }
    if(WRITES[d.mn]===live) return {cls:"opaque_lost",walk:out,cons:d.txt,addrs,xfer};
    if(d.mn==="rts") return {cls:"opaque_rts",walk:out,cons:d.txt,addrs,xfer};
    if(d.mn==="rti") return {cls:"opaque_rti",walk:out,cons:d.txt,addrs,xfer};
    if(d.mn==="jmp"||d.mn==="jmpi") return {cls:"opaque_jmp",walk:out,cons:d.txt,addrs,xfer};
    if(d.mn==="jsr") return {cls:"opaque_jsr",walk:out,cons:d.txt,addrs,xfer};
    if(d.mn==="brk"||d.mn==="kil") return {cls:"opaque_"+d.mn,walk:out,cons:d.txt,addrs,xfer};
    if(d.md==="r") return {cls:"opaque_cf",walk:out,cons:d.txt,addrs,xfer};
    pc+=d.len;
  }
  return {cls:"opaque_budget",walk:out,cons:null,addrs,xfer}; }
/* 答案钉（首跑审核后填真值；漂移＝红） */
const PINS={"tape_fuzz_long":{"clsN":{"cmp":26,"index":7,"opaque_cf":1,"alu_acc":5,"alu":1},"sha":"83a45b670fdf601b3c2e2a9fd29e033fc42d20aef7de836263ea0716ff2e7246"},"tape_advL4":{"clsN":{"cmp":28,"index":8,"alu_acc":6,"store":1,"opaque_cf":1,"alu":1},"sha":"40057ea0d1c34fe32ffe7e50697a5596caacd77a5fd4652453cee3f62090a834"},"tape_play1":{"clsN":{"cmp":23,"index":7,"alu_acc":6,"opaque_cf":1,"alu":1},"sha":"c7efbdb1db632f68e1abd0a1b52fda7cc48b267d78c352302a4db0212a98bd90"}};
function main(){
  if(argv.selfcheck){ loadRom();
    console.log("PASS selfcheck：SPEC 256 条／LEN 覆盖 12 模式／ROM md5 钉 "+ROMMD5); return; }
  if(!argv.from||!argv.out){ console.log("用法: --from p104名册件 --out 出件 [--rom 路径] [--budget N] [--norout] [--mut 格名]"); process.exit(2); }
  loadRom();
  const rows=fs.readFileSync(argv.from,"utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
  const meta=rows[0], sum=rows[rows.length-1];
  let st=rows.slice(1,-1).filter(r=>r.t==="st"&&r.role==="data");
  if(argv.mut==="droprow") st=st.slice(1);
  if(argv.mut==="nplus") st[0]=Object.assign({},st[0],{n:st[0].n+1});
  if(argv.mut==="ipfar") st[0]=Object.assign({},st[0],{ip:"ph$0ffff"});
  if(argv.mut==="mn") st[0]=Object.assign({},st[0],{mn:"cmp"});
  if(argv.mut==="md") st[0]=Object.assign({},st[0],{md:"I"});
  if(argv.mut==="vals") st[0]=Object.assign({},st[0],{vals:[[99,1]]});
  if(argv.mut==="sumn") sum.nRole.data=sum.nRole.data+1;
  const tot=st.reduce((a,r)=>a+r.n,0);
  if(tot!==sum.nRole.data) fail("G1","站计数和 "+tot+" ≠ sum.nRole.data "+sum.nRole.data);
  if(st.length!==sum.nData) fail("G1","data 站数 "+st.length+" ≠ sum.nData "+sum.nData);
  const seen=new Set(); for(const r of st){ if(seen.has(r.ip)) fail("G1","站重复 ip "+r.ip); seen.add(r.ip); }
  st.sort((a,b)=>parseInt(a.ip.slice(3),16)-parseInt(b.ip.slice(3),16));
  const o=[{t:"meta",schema:"dd2-bfdown/v1",tape:meta.tape,p104srcSha:meta.srcSha,romMd5:ROMMD5,
    budget:BUDGET,clsEnum:[...CLS_OK],
    caliber:"装载值（tax/tay/txa/tya 续跟）的首个直接消费/改写点；覆写/分支/rts/jsr/预算/未公开⇒opaque_*；amb＝例程 span 内相对分支目标落进走查内点（注记非判据）"}];
  const clsN={},consLine=[];
  for(const r of st){ const ip=parseInt(r.ip.slice(3),16); const d0=dec(ip);
    if(d0.mn!==r.mn||d0.md!==r.md) fail("G2",r.ip+" 解码 "+d0.mn+"/"+d0.md+" ≠ 名册 "+r.mn+"/"+r.md);
    const w=walk(ip);
    if(!CLS_OK.has(w.cls)) fail("G3",r.ip+" 类别越界 "+w.cls);
    if(w.walk.length>BUDGET+2) fail("G3",r.ip+" 走查超长 "+w.walk.length);
    const rout=routineAt?(routineAt(ip)||{}).name||null:null;
    const amb=ambOf(ip,w.addrs.slice(1,-1));
    o.push({t:"st",ip:r.ip,mn:r.mn,md:r.md,n:r.n,fmin:r.fmin,fmax:r.fmax,vals:r.vals,rout,amb,
      cls:w.cls,cons:w.cons,operand:w.operand||null,branch:w.branch||null,xfer:w.xfer||null,walk:w.walk});
    clsN[w.cls]=(clsN[w.cls]||0)+1;
    consLine.push([r.ip,w.cls,w.cons===null?"-":w.cons,JSON.stringify(r.vals)].join("|")); }
  const sCls=Object.values(clsN).reduce((a,b)=>a+b,0);
  if(sCls!==st.length) fail("G4","分类计数和 "+sCls+" ≠ 站数 "+st.length);
  const sha=crypto.createHash("sha256").update(consLine.join("\n")).digest("hex");
  o.push({t:"sum",nSt:st.length,nReads:tot,clsN,clsSha:sha});
  fs.writeFileSync(argv.out,o.map(x=>JSON.stringify(x)).join("\n")+"\n");
  console.log("wrote "+argv.out+" 站="+st.length+" 读="+tot+" 类="+JSON.stringify(clsN)+" sha="+sha.slice(0,16));
  const p=PINS[meta.tape];
  if(p){ if(JSON.stringify(p.clsN)!==JSON.stringify(clsN)) fail("P",meta.tape+" 分类计数漂移 现="+JSON.stringify(clsN));
    if(p.sha!==sha) fail("P",meta.tape+" 分类 sha 漂移 现="+sha);
    console.log("PASS 答案钉 "+meta.tape); }
  else console.log("OBS 答案钉未填："+meta.tape+" clsN="+JSON.stringify(clsN)+" sha="+sha); }
main();
