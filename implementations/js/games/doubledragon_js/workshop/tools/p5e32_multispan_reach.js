"use strict";
/* P5e32 · 多区间外壳 **busy 重入卫兵**的静态可达性闸门（issue #2 第 4 条审核余项的最后一名 BLIND）
 *
 * 背景：`tools/p5e2_game_xcheck_neg.js --route idiom-multispan-busy` 在四条带子上都读 `BLIND`
 * （`tape_script`/`tape_2p`/`tape_fuzz_long`，逐腿读数见 evidence/p5e32_multispan_busy_blind.md），
 * 插计数探针的实测也读到 `reentry_same=0`（同一枚外壳闭包从未被重入）。但"这条带子读数为 0"
 * 只覆盖这几条带子（`evidence/p5e14_idiom_shapes.md:153` 自己就这么写的）。本工具把那句话换成
 * **不依赖带子的静态不可达证明**：把"外壳只能被谁调进来"四件事逐条对源码核验，全部成立时
 * 多区间外壳的 `if(busy[0]) return;` 在**任何输入**下都不可达 ⇒ 那枚突变改的是死代码，
 * `BLIND` 不是带子覆盖缺口，改分类（`BLIND`→`EQUIVALENT`）的依据是"不可达"而不是"没跑到"。
 *
 * 四道前提（任一不成立 ⇒ 本工具红，不可达结论作废，`BLIND` 保持）：
 *  C1 截获先于派发：两个外壳里 `if(ph===entry){…gen(c); continue;}` 都在 `const fn=c.compiled[ph];`
 *     **之前**（idiom/shell.js 单区间 :39 vs :40、多区间 :58 vs :59）⇒ 外壳在自己的循环里永远
 *     不会把"自己那枚 entry"当普通格子派发，自我重入的唯一入口被截走交给 `gen`。
 *  C2 外壳只装在 entry 上：boards/dd2/machine.js 的 applyIdioms 只做一次 `M[rt.entryPhys]=fn;`
 *     ⇒ 想从别的外壳里调进"外壳 A"，必须 entry_A ∈ spans_B（B 的循环里 ph 会走到 entry_A）。
 *  C3 编译函数不派发：gen/dd2.prg.gen.js 里 `compiled[` 与 `.step(` 各 0 次（逐指令函数既不查编译表
 *     也不回调解释器）⇒ 除了外壳循环自己，没有任何路径能在外壳栈上还压着 A 时重新进入 A。
 *     另核验 mos6502.js：外层派发只有一处 `fn(this); return;`，且 `pc>=0x8000` 而编译表缺项时
 *     是 **throw** 而不是回退解释器（所以外壳循环里的 `else c.step();` 也不可能变成第二处派发口）。
 *  C4 名册事实：对 919 枚登记例程算全部"entry_A ∈ spans_B（A≠B）"候选边，**没有任何一条的靶子
 *     是多区间外壳** ⇒ C1+C2+C3 之下多区间外壳的重入卫兵不可达。
 *
 * ★C4 是**活**的：以后往 idiom/ 里新增/改写多区间例程，只要让某枚多区间入口落进别人 span，
 *   本工具立刻红，"不可达"作废 ⇒ 那时 `idiom-multispan-busy` 要么被咬住（分类来改），
 *   要么真的成了带子覆盖缺口（那时开项②"加带子/poke NMI stub"才有意义）。
 *
 * 用法：node tools/p5e32_multispan_reach.js [--json F]
 * 退出码：0＝四道前提全过且 C4 无多区间靶子边（不可达结论成立）；
 *         1＝前提过了但 C4 出现多区间靶子边（不可达作废，须回到 neg 腿重判）；
 *         2＝配方漂了（源码锚点/名册读不到＝本工具或上游形状变了，不作任何结论）。*/
const fs=require("fs"), path=require("path"), crypto=require("crypto");
const W=path.join(__dirname,"..");            // workshop 根
const DD=path.join(W,"..");                   // doubledragon_js 根
const JSONOUT=(()=>{const i=process.argv.indexOf("--json");return i>=0?process.argv[i+1]:"";})();
const FAILS=[]; const NOTES={};
function die(msg){ console.log("== p5e32_multispan_reach CONFIG_RC2 rc=2 ==");
  console.error("p5e32_multispan_reach CONFIG_RC2："+msg); process.exit(2); }
const read=(p)=>{ try{ return fs.readFileSync(p,"utf8"); }catch(e){ die("读不到 "+p+"："+e.message); } };
const hex=(x)=>"$"+x.toString(16);
const sha16=(s)=>crypto.createHash("sha256").update(s).digest("hex").slice(0,16);

/* ── C1：idiom/shell.js 两个外壳的"截获先于派发" ───────────────────────────── */
const shellSrc=read(path.join(DD,"idiom/shell.js"));
if(sha16(shellSrc)!=="e69b8dc14e2d8926") die("idiom/shell.js 指纹漂了 sha16="+sha16(shellSrc)+"（want e69b8dc14e2d8926 ⇒ 本工具的形状锚点须重读）");
{
  const nIntercept=(shellSrc.match(/if\(ph===entry\)\{/g)||[]).length;
  const nDispatch=(shellSrc.match(/const fn=c\.compiled\[ph\];/g)||[]).length;
  if(nIntercept!==2||nDispatch!==2) die("shell.js 锚点数不对 intercept="+nIntercept+" dispatch="+nDispatch+"（want 2/2）");
  // 逐外壳核验次序：切成两段（单区间 / 多区间）
  const parts=shellSrc.split(/shellMulti\s*=/);
  if(parts.length!==2) die("shell.js 切不出单/多区间两段");
  for(const [i,seg] of parts.entries()){
    const a=seg.indexOf("if(ph===entry){"), b=seg.indexOf("const fn=c.compiled[ph];");
    if(a<0||b<0||a>b) FAILS.push("C1 第"+(i+1)+"段截获(:"+a+")未先于派发(:"+b+")");
  }
  NOTES.C1="ok（两枚外壳都核验：entry 截获在 c.compiled[ph] 派发之前）";
}

/* ── C2：外壳只装在 entryPhys 上 ─────────────────────────────────────────── */
{
  const mj=read(path.join(W,"boards/dd2/machine.js"));
  const n=(mj.match(/M\[rt\.entryPhys\]=fn;/g)||[]).length;
  if(n!==1) die("applyIdioms 的 M[rt.entryPhys]=fn; 出现 "+n+" 次（want 1）");
  if(!/applyIdioms\(mods\)/.test(mj)) die("找不到 applyIdioms 定义");
  NOTES.C2="ok（applyIdioms 只做一次 M[rt.entryPhys]=fn ⇒ 表上的外壳只站在入口）";
}

/* ── C3：逐指令编译函数不派发；外层派发只有一处；pc>=0x8000 缺项是 throw ──── */
{
  const gen=read(path.join(DD,"gen/dd2.prg.gen.js"));
  const nComp=(gen.match(/compiled\[/g)||[]).length;
  const nStep=(gen.match(/\.step\(/g)||[]).length;
  if(nComp!==0||nStep!==0) FAILS.push("C3 gen 里 compiled[="+nComp+" .step(="+nStep+"（want 0/0）");
  // C3b：boards/ 与 core/ 里 `cpu.step()` 的调用口必须唯一（机器帧环）⇒ 没有第二处"外层派发"能
  // 在外壳栈还压着 A 时重新进入 A。注释行（` * `／`//`）不计。
  {
    const hits=[]; let total=0;
    const walk=(d)=>{ for(const e of fs.readdirSync(d,{withFileTypes:true})){
      const p2=path.join(d,e.name);
      if(e.isDirectory()) walk(p2);
      else if(e.name.endsWith(".js")){ const src=read(p2);
        const code=src.split("\n").filter(l=>!/\s*(\/\/|\*)/.test(l)).join("\n");
        const n=(code.match(/\.step\(/g)||[]).length; total+=n; if(n) hits.push(path.relative(W,p2)+":"+n); } } };
    walk(path.join(W,"boards")); walk(path.join(W,"core"));
    if(total!==1||hits.length!==1||hits[0]!=="boards/dd2/machine.js:1")
      FAILS.push("C3b cpu.step() 调用口不唯一："+hits.join(" ")+" total="+total+"（want boards/dd2/machine.js:1）");
  }
  const cpu=read(path.join(W,"core/cpu/mos6502.js"));
  const nDisp=(cpu.match(/fn\(this\); return;/g)||[]).length;
  if(nDisp!==1) FAILS.push("C3 mos6502 外层派发口 fn(this); return; 出现 "+nDisp+" 次（want 1）");
  if(!/compiled mode: pc\$/.test(cpu)) FAILS.push("C3 mos6502 缺项不再是 throw（找不到 'compiled mode: pc$' 报错串）");
  if(FAILS.some(f=>f.startsWith("C3"))) NOTES.C3="red"; else NOTES.C3="ok（gen 0 处派发/0 次 step 回调；boards+core 里 cpu.step() 调用口唯一＝machine.js 帧环；外层派发口唯一；缺项 throw）";
}

/* ── C4：名册可达性 ──────────────────────────────────────────────────────── */
let mods;
try{ mods=require(path.join(DD,"idiom/index.js")); }catch(e){ die("require idiom/index.js 失败："+e.message); }
const all=[];
for(const m of mods) for(const rt of (m.routines||[]))
  all.push({domain:m.domain,name:rt.name,entry:rt.entryPhys,spans:rt.spans||[]});
if(all.length<100) die("名册例程数 "+all.length+" 明显不对");
const multi=all.filter(r=>r.spans.length>1);
const byEntry={}; const dup=[];
for(const r of all){ (byEntry[r.entry]=byEntry[r.entry]||[]).push(r.domain+"/"+r.name); }
for(const k of Object.keys(byEntry)) if(byEntry[k].length>1) dup.push({entry:hex(Number(k)),mods:byEntry[k]});
const edges=[];
for(const A of all) for(const B of all){
  if(A===B) continue;
  for(const s of B.spans) if(A.entry>=s[0]&&A.entry<s[1])
    edges.push({from:B.domain+"/"+B.name, from_entry:hex(B.entry), to:A.domain+"/"+A.name,
      to_entry:hex(A.entry), to_spans:A.spans.length, to_is_multi:A.spans.length>1,
      same_entry:A.entry===B.entry});   // dup-entry（同入口两 mod）＝退化边：:58 按 B 自己的 entry 截给 gen
}
// 真候选边＝入口互不相同的那些；同入口退化边单列（C1 的截获用的是 B 自己的 entry，够不到另一枚闭包）
const cross=edges.filter(e=>!e.same_entry);
const degenerate=edges.filter(e=>e.same_entry);
const bad=cross.filter(e=>e.to_is_multi);
const multiInMulti=cross.filter(e=>e.to_is_multi && e.from_spans>1);
if(bad.length===0) NOTES.C4="ok（"+cross.length+" 条真候选边＋"+degenerate.length+" 条同入口退化边，靶子全是单区间外壳；多区间外壳入口无一落进别人 span）";
else NOTES.C4="red（"+bad.length+" 条边的靶子是多区间外壳 ⇒ 重入卫兵可达）";

const verdict=FAILS.length?"PRECONDITION_RC2":(bad.length?"REACHABLE":"STATICALLY_UNREACHABLE");
const rc=FAILS.length?2:(bad.length?1:0);
const out={route:"idiom-multispan-busy", verdict, rc,
  anchors:{shell_sha16:sha16(shellSrc), shell_bytes:Buffer.byteLength(shellSrc)},
  roster:{domains:mods.length, routines:all.length, multi_span:multi.length,
    single_span:all.length-multi.length, dup_entry:dup,
    multi_list:multi.map(r=>r.domain+"/"+r.name+"@"+hex(r.entry)+" n="+r.spans.length)},
  candidate_edges_total:edges.length, cross_entry_edges:cross.length,
  same_entry_degenerate:degenerate.map(e=>e.from+"("+e.from_entry+") ~ "+e.to),
  candidate_edges:cross.map(e=>e.from+"("+e.from_entry+") -> "+e.to+"("+e.to_entry+")"),
  edges_targeting_multi:bad, multi_in_multi:multiInMulti,
  checks:NOTES, fails:FAILS};
if(JSONOUT) fs.writeFileSync(JSONOUT,JSON.stringify(out,null,1)+"\n");
console.log("== p5e32_multispan_reach "+verdict+" rc="+rc+" ==");
for(const k of ["C1","C2","C3","C4"]) console.log("  "+k+": "+NOTES[k]);
console.log("  roster: domains="+out.roster.domains+" routines="+out.roster.routines+
  " multi="+out.roster.multi_span+" single="+out.roster.single_span+
  " dup_entry="+dup.length+" candidate_edges="+edges.length+" targeting_multi="+bad.length);
for(const e of edges) console.log("    edge "+e.from+"("+e.from_entry+") -> "+e.to+"("+e.to_entry+") to_is_multi="+e.to_is_multi);
for(const f of FAILS) console.error("  FAIL "+f);
process.exit(rc);
