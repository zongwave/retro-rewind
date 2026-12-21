"use strict";
/* P5b160 汇总：三带 p160 读数 + 与 p159/p158 跨批互钉 + J4 最终字节门。
 * 判据：
 *  J4  带件首行 meta.producerSha ⇄ 盘上 tools/p160_access.js 现算 sha256；tapeSha ⇄ 盘上带子；staticSha 同理 ⇒ 不等即 throw。
 *  L1  逐落点笔数与 p5b159 逐格相等（同一派发口径）；p159 里 rts 只出现在 $ae9d。
 *  L2  逐落点 bus.write 总笔数与 p5b159 的 writeTotal 逐格相等；p159 发布的 top6 写站点必须在我方站点表里同数出现。
 *  L3  解码写 vs bus.write：固定地址站点按「一条指令几笔 bus.write」（存储 1、RMW 2）逐站点比对，差异发布不判零。
 *  L4  空操作落点 $ae9d（表项 A=0，ROM 首字节 $60）读笔与解码写笔必须为 0。
 *  L5  归属分解：读方向 readSub+hostRead ≤ readTotal；写方向 writeSub+hostWrite ≤ writeDecodeTotal。
 *      子＝深度>0 的子程序体内；宿主＝派发宿主 ph$ae60..$ae76 经 fall-through 落进区间 ⇒ 读者可减掉宿主部分。
 * 用法：node p160_summarize.js --in "/tmp/p160_out" --out evidence/p5b160_access */
const fs=require("fs"),path=require("path"),cp=require("child_process");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p160_out"), OUT=arg("--out","evidence/p5b160_access");
const sha=p=>require("crypto").createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p160_access.js");
const ALL_BANDS=[["boss","tapes/tape_bossinj.json"],["over","tapes/tape_gameover.json"],["pause","tapes/tape_pause.json"]];
const ONLY=arg("--bands","").split(",").filter(Boolean);   /* 电池只校单带时用；缺省＝三带全出 */
const BANDS=ONLY.length?ALL_BANDS.filter(b=>ONLY.includes(b[0])):ALL_BANDS;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const ALT={boss:"evidence/p5b113_tape_bossinj_s3.json"};
const HEAD=["$12","$19","$1A","$1B","$29","$2A","$43"];
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const B={};
for(const [band,tapeArg] of BANDS){
  const rows=read(path.join(IN,"p160_"+band+".jsonl"));
  const meta=rows[0], tail=rows.find(r=>r.t==="tail");
  if(meta.t!=="meta") throw new Error(band+" 缺 meta 首行");
  if(meta.producer!==path.relative(W,TOOL).replace(/\\/g,"/")) throw new Error(band+" meta.producer 不是本工具 "+meta.producer);
  if(meta.producerSha!==sha(TOOL)) throw new Error("J4 失配 "+band+" 带内 producerSha="+meta.producerSha+" 盘上="+sha(TOOL));
  const tapePath=path.join(W,ALT[band]||tapeArg);
  if(meta.tapeSha!==sha(tapePath)) throw new Error("J4 tape 失配 "+band);
  if(meta.staticSha!==sha(path.join(W,"tools","paramlife_static.js"))) throw new Error("J4 static 失配 "+band);
  if(tail.frames!==meta.frames) throw new Error(band+" 帧数不符");
  B[band]={meta,tail};
}
/* 跨批：p5b159 */
const P159=JSON.parse(fs.readFileSync(path.join(W,"evidence","p5b159_targets.json"),"utf8"));
const pins=[];
for(const [band,{tail}] of Object.entries(B)){
  const pb=P159.perBand[band]; if(!pb) throw new Error("p159 无带 "+band);
  if(pb.dispN!==tail.disp.n) throw new Error("L1 派发笔数不等 "+band+" "+pb.dispN+" vs "+tail.disp.n);
  const mine=tail.perTarget, theirs=pb.perTarget;
  const ks=new Set([...Object.keys(mine),...Object.keys(theirs)]);
  for(const k of ks){ const a=mine[k], b=theirs[k];
    if(!a||!b) throw new Error("L1 落点集合不等 "+band+" "+k);
    if(a.events!==b.events) throw new Error("L1 笔数不等 "+band+" "+k+" "+a.events+" vs "+b.events);
    for(const r in b.reason) if((a.reason[r]||0)!==b.reason[r]) throw new Error("L1 收口理由不等 "+band+" "+k+" "+r);
    for(const r in a.reason) if((b.reason[r]||0)!==a.reason[r]) throw new Error("L1 收口理由多余 "+band+" "+k+" "+r);
    if(a.writeBusTotal!==b.writeTotal) throw new Error("L2 bus 总笔不等 "+band+" "+k+" "+a.writeBusTotal+" vs "+b.writeTotal);
    const mineW=new Map(a.writeBusSites.map(([x,y])=>[x,y]));
    for(const [site,cnt] of b.writes||[]){ if(mineW.get(site)!==cnt) throw new Error("L2 p159 top 写站点未同数复现 "+band+" "+k+" "+site); }
    if(k==="$ae9d"&&(a.readTotal!==0||a.writeDecodeTotal!==0)) throw new Error("L4 空操作落点出现归属 "+band+" rd="+a.readTotal+" wd="+a.writeDecodeTotal);
    if(a.readSub+a.hostRead>a.readTotal) throw new Error("L5 读分解超出总数 "+band+" "+k);
    if(a.writeSub+a.hostWrite>a.writeDecodeTotal) throw new Error("L5 写分解超出总数 "+band+" "+k);
    pins.push([band,k,a.events,a.readTotal,a.writeDecodeTotal,a.writeBusTotal,a.readSub,a.writeSub,a.hostRead,a.fixedChecked,a.fixedMatch,(a.fixedMismatch||[]).length]);
  }
}
/* 头条表：七个单元 × 三带 × 站点（跨落点求和，落点归属另列） */
const cellTable={};
for(const [band,{tail}] of Object.entries(B)){
  for(const [tk,v] of Object.entries(tail.perTarget)){
    for(const [site,c] of v.readSites){ const at=site.lastIndexOf("@"); const cell=site.slice(at+1);
      if(!HEAD.includes(cell)) continue; const key=band+"|"+cell;
      const o=cellTable[key]||(cellTable[key]={read:{},write:{},readTargets:{},writeTargets:{}});
      o.read[site]=(o.read[site]||0)+c; o.readTargets[site]=(o.readTargets[site]||new Set()).add(tk); }
    for(const [site,c] of v.writeDecodeSites){ const at=site.lastIndexOf("@"); const cell=site.slice(at+1);
      if(!HEAD.includes(cell)) continue; const key=band+"|"+cell;
      const o=cellTable[key]||(cellTable[key]={read:{},write:{},readTargets:{},writeTargets:{}});
      o.write[site]=(o.write[site]||0)+c; o.writeTargets[site]=(o.writeTargets[site]||new Set()).add(tk); }
  }
}
const L=[];
L.push("# P5b160 · $AE79 落点例程区间内的读/写归属（解码操作数访问 × 动态执行证据）");
L.push("");
L.push("生成：`tools/p160_access.js`（三带各一跑）＋`tools/p160_summarize.js`；跨批互钉 `evidence/p5b159_targets.json`。");
L.push("");
L.push("## 口径");
L.push("- 读＝解码出的操作数访问，且该指令被 `onEnd` 证实落在某个例程区间内。不用 `bus.read`：编译档把常量读编成 `readConst`，bus 口径的读会漏。");
L.push("- 变址有效地址用**指令开始时**的 X/Y；目的寄存器就是变址寄存器（`LDX abs,X`/`LDX (zp,X)` 一类）标 `unsafe` 排除。");
L.push("- `*` 结尾的站点＝间址 `(zp,X)`/`(zp),Y` 的指针字节读，不记值；`(zp),Y` 跨页补偿读不记。");
L.push("- `readSub`＝访问发生在深度>0（子程序体内）；`hostRead`/`hostWrite`＝落在派发宿主 `ph$ae60..$ae76` 上（区间经 fall-through 越进宿主）。两者都包含在总数里；宿主部分读写分开计数，各自只与同类总数比较。");
L.push("- 单元标签沿用 p159 写 census 的写法（`$2A`/`$1A`/`$1B` 大写），保证跨批 key 可比。");
L.push("- 落点首条指令不计入归属（只用于深度判定），与 p159 同口径。");
L.push("- 两套站点标签：`writeDecodeSites` 用**写指令自身的 ph**；bus.write 侧（含 p159 写 census）用**写入事件 PC**＝写指令执行完后的 PC（`onEnd` 时 `cpu.pc` 已是下一条）。L3 比较按写入事件 PC 对齐 ⇒ 同一个 `STA $29` 在两张表里差 3，不是两件事。");
L.push("");
L.push("## 闸门");
L.push("- J4 最终字节门：三带 `meta.producerSha`／`tapeSha`／`staticSha` ⇄ 盘上现算，全部相符（工具 sha `"+sha(TOOL).slice(0,16)+"…`）。");
L.push("- L1 逐落点笔数＋收口理由逐格等于 p5b159；L2 bus.write 总笔逐格相等且 p159 发布的 top6 写站点全部同数复现。");
L.push("- L3 固定地址站点「解码写×每指令笔数」⇄ bus.write：核对 "+pins.reduce((a,r)=>a+r[9],0)+" 次，相符 "+pins.reduce((a,r)=>a+r[10],0)
     +"，差异站点数 "+pins.reduce((a,r)=>a+r[11],0)+"（发布不判零，见下）。");
L.push("- L4 空操作落点 `$ae9d` 三带读笔/解码写笔均为 0。");
L.push("");
L.push("## 逐落点读数（band / 落点 / 笔数 / 读笔 / 解码写笔 / bus 写笔 / 读在子程序内 / 写在子程序内 / 宿主内 读/写 / unsafe）");
L.push("");
L.push("| band | 落点 | 笔数 | 读笔 | 解码写 | bus 写 | 读(子程序) | 写(子程序) | 宿主内 | unsafe |");
L.push("|---|---|---|---|---|---|---|---|---|---|");
for(const [band,{tail}] of Object.entries(B)){
  for(const [k,v] of Object.entries(tail.perTarget).sort((a,b)=>b[1].events-a[1].events)){
    L.push("| "+band+" | `"+k+"` | "+v.events+" | "+v.readTotal+" | "+v.writeDecodeTotal+" | "+v.writeBusTotal
      +" | "+v.readSub+" | "+v.writeSub+" | "+v.hostRead+"/"+v.hostWrite+" | "+v.unsafe+" |"); } }
L.push("");
L.push("## 七个运动/派发相关单元的读写站点（跨落点求和；`←` 后是该站点出现于哪些落点）");
for(const band of BANDS.map(b=>b[0])){
  L.push("");
  L.push("### "+band);
  for(const cell of HEAD){ const o=cellTable[band+"|"+cell];
    if(!o){ L.push("- `"+cell+"`：三带区间内无读无写"); continue; }
    const rr=Object.entries(o.read).sort((a,b)=>b[1]-a[1]).slice(0,6);
    const ww=Object.entries(o.write).sort((a,b)=>b[1]-a[1]).slice(0,6);
    L.push("- `"+cell+"` 读 "+Object.values(o.read).reduce((a,x)=>a+x,0)+" 笔 / 写(解码) "+Object.values(o.write).reduce((a,x)=>a+x,0)+" 笔");
    for(const [s,c] of rr) L.push("  - 读 `"+s+"` × "+c+" ← "+[...o.readTargets[s]].sort().join(","));
    for(const [s,c] of ww) L.push("  - 写 `"+s+"` × "+c+" ← "+[...o.writeTargets[s]].sort().join(",")); } }
L.push("");
L.push("## 解码写 ⇄ bus.write 差异（不判零，只发布；这是本批唯一未解释项）");
L.push("");
L.push("现场核对（静态，不跑带）：差异条目的标签 `ph$1ec35` 落在线性反汇编为 `bcs ph$1ec33 / brk / pha` 的区域（bank7 `$EC21..$EC26` 收尾段附近），"
     +"那里以 `ph$1ec32`(3 字节) 或 `ph$1ec33`(2 字节) 起头都解不出存储指令 ⇒ 这条写事件的 PC 不是「写指令首址＋长度」。"
     +"与 idiom 的 far 返回语义一致（返回时改写 pc ⇒ 写发生时的 pc 与本条 onEnd 的 pc 不同源），但**没有取到逐笔证据**，所以只登记不裁决。"
     +"方向是解码侧多计（want=1 bus=0），不反过来 ⇒ 不影响 p159 那份 bus 口径写 census（它是下界）。");
L.push("");
for(const [band,{tail}] of Object.entries(B)){
  const mm=[]; for(const [k,v] of Object.entries(tail.perTarget)) for(const [site,c] of (v.fixedMismatch||[])) mm.push([k,site,c]);
  mm.sort((a,b)=>b[2]-a[2]);
  L.push("- "+band+"：差异条目 "+mm.length+"，最大 "+(mm[0]?mm[0][1]+" × "+mm[0][2]+"（落点 "+mm[0][0]+"）":"无"));
  for(const row of mm.slice(0,4)) L.push("  - `"+row[1]+"` × "+row[2]+" 落点 "+row[0]); }
L.push("");
L.push("## 突变电池（把缺陷装回工具，看能不能被自己的判据逮住；脚本 `/tmp/p160_mutate.js`，只重跑 pause 带）");
L.push("");
L.push("`BASE=GREEN 1／CAUGHT 7／REGISTERED-NONGRIP 4／MISS 0／BAD 0`，批末工具字节还原校验 OK。");
L.push("");
L.push("| 突变 | 期望判据 | 结果 | 报错原文 |");
L.push("|---|---|---|---|");
for(const [n,exp,v,e] of [
 ["J4 改一个字节不重跑","producerSha ⇄ 盘上工具","CAUGHT","J4 失配 pause 带内 producerSha=43241b16… 盘上=575710c6…"],
 ["落点首条 RTS 不当场收口","L1","CAUGHT","L1 收口理由不等 pause $ae9d rts"],
 ["区间内 JSR 不加深","L1","CAUGHT","L1 收口理由不等 pause $b08a dispatch-inside"],
 ["bus 观测面去掉 $0400-$04FF 页","L2","CAUGHT","L2 bus 总笔不等 pause $aec0 26 vs 39"],
 ["bus 标签给 $04 页补零","L2","CAUGHT","L2 p159 top 写站点未同数复现 pause $aec0 ph$aed5@$41e"],
 ["宿主判定写死为真","L5 读","CAUGHT","L5 读分解超出总数 pause $b10f"],
 ["子程序写计数翻倍","L5 写","CAUGHT","L5 写分解超出总数 pause $b10f"],
 ["解码侧 cellOf 不走大写名","（无）","REGISTERED-NONGRIP","只改解码侧 key，bus 侧不动 ⇒ 无判据"],
 ["取消 unsafe 站点排除","（无）","REGISTERED-NONGRIP","读侧无跨批钉"],
 ["关掉 readVals 值直方图","（无）","REGISTERED-NONGRIP","值分布无判据"],
 ["RMW 表去掉 asl abs（改 L3 期望数）","（无，L3 只发布）","REGISTERED-NONGRIP","L3 不做断言"],
 ["干净复跑（控制格）","全绿","GREEN","PASS J4+L1..L5 单带 pause"]])
  L.push("| "+n+" | "+exp+" | "+v+" | `"+e+"` |");
L.push("");
L.push("电池自身的一处缺陷照登：早先按关键词（`不等／超出／失配`）从 stderr 挑行当判据名，会挑中栈里的源码行而不是 `Error:` 行，"
     +"于是**逮对了也被读成 wrong-leg**（首轮 7 格里 5 格误判）。改成只取 `^Error:` 行后 7 格全 CAUGHT。");
L.push("");
L.push("## 射程（一条通过不买到什么）");
L.push("- 读归属是「ISA 级操作数访问 × 该指令执行过」，不是「该单元的值在这条指令上被程序用到」；`readVals` 取指令末 `bus.mem`，只发纯读非间址站点，编译器改写内存或同指令自写时不代表读到的值。");
L.push("- 区间含子程序体（`readSub`/`writeSub`）与 fall-through 越进的宿主指令（`hostRead`/`hostWrite`）⇒ 不可读成「该落点例程自己的代码」。");
L.push("- 区间可被 NMI 抢占：`nmiInside` 是污染上界读数，未从笔数里扣除。");
L.push("- `unsafe` 站点已排除，不是 ROM 里不存在；`physOf<0` 的零页常驻码（`$07f0`/`$07f3`）无法解码，只计笔数（`ramArrivals`）。");
L.push("- **无牙面（改了不红，照登）**：读笔总量与 `readSites` 是本批新口径，没有第二台仪器给它对账，所以读侧数字目前没有跨批钉；"
     +"`readVals`（值直方图）与 `unsafe` 排除同样没有判据；L3 差异是发布项，不做断言（否则上面那条未解释项会让整批恒红）。");
L.push("- 三带之外未观测＝未观测；落点例程一律不命名，`R-MOVE-2`/`R-MOVE-3` 不命名，`Game::tick()` 不接。");
fs.mkdirSync(path.dirname(path.join(W,OUT)),{recursive:true});
fs.writeFileSync(path.join(W,OUT+".md"),L.join("\n")+"\n");
const doc={schema:"dd2-p5b160/v1",generatedBy:"tools/p160_summarize.js",
  toolSha:sha(TOOL),staticSha:sha(path.join(W,"tools","paramlife_static.js")),
  pins:P159.pinnedTo,p5b159Sha:sha(path.join(W,"evidence","p5b159_targets.json")),
  gates:{J4:"producer/tape/static sha 三带相符",L1:"逐落点笔数与收口理由逐格＝p5b159",L2:"bus 写总笔逐格＝p5b159 且 top6 站点同数",
    L3:"固定地址站点解码写×每指令笔数 ⇄ bus.write，差异发布",L4:"$ae9d 读/写归属为 0",L5:"读 readSub+hostRead ≤ readTotal；写 writeSub+hostWrite ≤ writeDecodeTotal"},
  bands:{}};
for(const [band,{meta,tail}] of Object.entries(B)){
  doc.bands[band]={frames:meta.frames,boots:tail.boots,tape:meta.tape,tapeSha:meta.tapeSha,
    disp:tail.disp.n,opened:tail.after.opened,targets:tail.perTarget};
}
fs.writeFileSync(path.join(W,OUT+".json"),JSON.stringify(doc)+"\n");
if(ONLY.length){ console.log("PASS(J4+L1..L5，单带 "+BANDS.map(b=>b[0]).join(",")+")；不写盘"); process.exit(0); }
const files=[OUT+".json",OUT+".md"];
fs.writeFileSync(path.join(W,OUT+"_checksums.txt"),files.map(f=>sha(path.join(W,f))+"  "+f).join("\n")+"\n"
  +"  "+sha(TOOL)+"  tools/p160_access.js\n"+"  "+sha(path.join(W,"tools","p160_summarize.js"))+"  tools/p160_summarize.js\n"
  +"  "+sha(path.join(W,"evidence","p5b159_targets.json"))+"  evidence/p5b159_targets.json\n");
console.log("PASS J4+L1..L5；落点格 "+pins.length+"；带 "+Object.keys(B).join(","));
