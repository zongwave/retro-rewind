"use strict";
/* P5e32 · `p5e32_multispan_reach.js` 的负对照（"这道静态闸有没有牙"）
 * 四腿：L0 正本＝STATICALLY_UNREACHABLE／rc=0；L1 把一枚**候选边的靶子**从单区间改成两区间
 * （span 逐字节覆盖同一段，语义不变，只是变成多区间）⇒ 该边靶子变多区间 ⇒ rc=1；
 * L2 把 shell.js 的派发口挪到 entry 截获之前（破坏 C1）⇒ rc=2；
 * L3 往 gen 里塞一处 `compiled[` 派发（破坏 C3）⇒ rc=2；
 * L4 让机器里多出第二处 `cpu.step()` 调用口（破坏 C3b）⇒ rc=2。
 * 用法：node tools/p5e32_multispan_reach_selftest.js --sb DIR [--keep]
 * 退出码：0＝四腿读数全对；1＝任腿读数不对（闸门钝了）；2＝沙箱/配方坏。*/
const fs=require("fs"), path=require("path"), cp=require("child_process");
const W=path.join(__dirname,"..");            // workshop 根
const DD=path.join(W,"..");
function arg(n,d){ const i=process.argv.indexOf(n); return i>=0?process.argv[i+1]:d; }
const SB=path.resolve(arg("--sb",""));
const KEEP=process.argv.includes("--keep");
const TOOL=path.join(__dirname,"p5e32_multispan_reach.js");
if(!SB||!fs.existsSync(TOOL)) { console.error("用法错：--sb DIR 必填且 tools/p5e32_multispan_reach.js 存在"); process.exit(2); }
const WABS=path.resolve(W);
if(SB===WABS||SB.startsWith(WABS+path.sep)||SB==="/"||SB===path.parse(SB).root)
  { console.error("用法错：--sb 不能在仓库内/根目录"); process.exit(2); }
function build(root){
  fs.mkdirSync(path.join(root,"workshop/tools"),{recursive:true});
  fs.mkdirSync(path.join(root,"workshop/boards/dd2"),{recursive:true});
  fs.mkdirSync(path.join(root,"workshop/core/cpu"),{recursive:true});
  fs.mkdirSync(path.join(root,"gen"),{recursive:true});
  fs.cpSync(path.join(DD,"idiom"), path.join(root,"idiom"), {recursive:true});
  fs.copyFileSync(path.join(W,"tools/p5e32_multispan_reach.js"), path.join(root,"workshop/tools/p5e32_multispan_reach.js"));
  fs.copyFileSync(path.join(W,"boards/dd2/machine.js"), path.join(root,"workshop/boards/dd2/machine.js"));
  fs.writeFileSync(path.join(root,"workshop/core/cpu/mos6502.js"),
    fs.readFileSync(path.join(W,"core/cpu/mos6502.js"),"utf8"));   // 跟跑符号链接，落成实体
  const g=path.join(root,"gen/dd2.prg.gen.js");
  try{ fs.linkSync(path.join(DD,"gen/dd2.prg.gen.js"), g); }        // 26 MB：硬链接，只在突变腿 unlink
  catch(e){ fs.copyFileSync(path.join(DD,"gen/dd2.prg.gen.js"), g); }
  return g;
}
function run(root){
  const r=cp.spawnSync(process.execPath,[path.join(root,"workshop/tools/p5e32_multispan_reach.js")],
    {encoding:"utf8"});
  return {rc:r.status, out:(r.stdout||"")+(r.stderr||"")};
}
const LEGS=[];
function leg(name,root,wantRc,wantMark){
  const r=run(root);
  const okRc=(r.rc===wantRc), okMark=!wantMark||r.out.includes(wantMark);
  LEGS.push({leg:name,rc:r.rc,want_rc:wantRc,ok:okRc&&okMark,
    first:(r.out.split("\n").find(l=>l.startsWith("=="))||r.out.split("\n")[0]||"").slice(0,110)});
  return okRc&&okMark;
}
let allOk=true;
try{
  fs.rmSync(SB,{recursive:true,force:true});
  // L0 正本
  let root=path.join(SB,"L0"); build(root);
  allOk=leg("L0 pristine",root,0,"STATICALLY_UNREACHABLE")&&allOk;
  // L1 候选边靶子变多区间
  root=path.join(SB,"L1"); build(root);
  { const f=path.join(root,"idiom/entities.js"); let s=fs.readFileSync(f,"utf8");
    const from="spans: [[0x1eb19, 0x1eb23]],";
    if(s.split(from).length!==2) throw new Error("L1 配方漂：negate_a_if_flag_set 的 spans 锚点不唯一");
    s=s.replace(from,"spans: [[0x1eb19, 0x1eb1e],[0x1eb1e, 0x1eb23]],");
    fs.writeFileSync(f,s); }
  allOk=leg("L1 target->multi",root,1,"REACHABLE")&&allOk;
  // L2 破坏 C1（派发口挪到 entry 截获之前）
  root=path.join(SB,"L2"); build(root);
  { const f=path.join(root,"idiom/shell.js"); let s=fs.readFileSync(f,"utf8");
    s=s.replace("const shellMulti=function shell_multi(c){",
      "const shellMulti=function shell_multi(c){ let _d=c; void _d;");
    s=s.replace("if(ph===entry){ if(gen===null) gen=genGetter(); gen(c); continue; }\n        const fn=c.compiled[ph];",
      "const fn=c.compiled[ph];\n        if(ph===entry){ if(gen===null) gen=genGetter(); gen(c); continue; }");
    fs.writeFileSync(f,s); }
  allOk=leg("L2 break C1",root,2,"CONFIG_RC2 rc=2")&&allOk;
  // L3 破坏 C3（gen 里出现派发）
  root=path.join(SB,"L3"); const g=build(root);
  fs.unlinkSync(g); fs.writeFileSync(g,"// mutant\nconst M={}; M[1]=function(c){ c.compiled[0](c); c.step(); };\n");
  allOk=leg("L3 break C3",root,2,"PRECONDITION_RC2 rc=2")&&allOk;
  // L4 破坏 C3b（机器里多出第二处 cpu.step() 调用口）
  root=path.join(SB,"L4"); build(root);
  { const f=path.join(root,"workshop/boards/dd2/machine.js"); let s=fs.readFileSync(f,"utf8");
    const A="\n      cpu.step();\n";
    if(s.split(A).length!==2) throw new Error("L4 配方漂：帧环 cpu.step(); 调用行锚点不唯一");
    s=s.replace(A,"\n      cpu.step();\n      cpu.step();\n");
    fs.writeFileSync(f,s); }
  allOk=leg("L4 break C3b",root,2,"PRECONDITION_RC2 rc=2")&&allOk;
}catch(e){ console.error("自校验坏："+e.message); process.exit(2); }
for(const l of LEGS) console.log((l.ok?"  ok  ":"  RED ")+l.leg+" rc="+l.rc+" want="+l.want_rc+" | "+l.first);
if(!KEEP) fs.rmSync(SB,{recursive:true,force:true});
console.log("== p5e32_multispan_reach_selftest "+(allOk?"ok":"RED")+" legs="+LEGS.length+" ==");
process.exit(allOk?0:1);
