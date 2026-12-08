"use strict";
// §DEBT 终局判据复算（b123 固化为工具；b121 会话口径 = "冷区未收编块数"）
// 口径：blocks.json 块起点 ∉ (已证 idiom span ∪ 台账 STATIC-DATA phys$ 窗[剔"剔窗"行])
//       且块体全字节 33-bin hist==0（冷）。
// ADR-003：DEADCODE-DROP 台账行 phys 窗并入覆盖（死码豁免，审计单列）。
// 注 1：win-only 台账行(无 phys$)不做覆盖——其 phys 槽未证实(别名歧义)，按 Preserve
//       Uncertainty 不得抵扣终局判据。
// 注 2：b121 会话脚本未落盘，其存档值 712 与本工具在 b121 时点快照上差 2 块
//       (勘正批缩界行边界粒度)，记录为 712(档)/714(本工具复算)。b123 入账 120 块后
//       预期 ≈594（存档口径 592）。
// 用法：cd workshop && node tools/final_debt.js [--hist-dir /tmp/v60 --hist-dir2 /tmp/v60/sweep]
const fs=require("fs"),path=require("path");
const args=process.argv.slice(2);
const dirs=[];let ledger=path.join(__dirname,"equivalence-debt.txt");for(let i=0;i<args.length;i++)if(args[i]==="--hist-dir")dirs.push(args[++i]);else if(args[i]==="--ledger")ledger=args[++i];
if(!dirs.length)dirs.push("/tmp/v60","/tmp/v60/sweep");
const WS=path.join(__dirname,"..");
const src=fs.readFileSync(path.join(WS,"core/cpu/mos6502.js"),"utf8");
const T=src.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MD=T.map(e=>e.slice(e.indexOf(',')+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,a:3,A:3,B:3,I:2,J:2,Y:2};
const B=JSON.parse(fs.readFileSync(path.join(WS,"translated/blocks.json"),"utf8"));
const N=1<<17;
let files=[];for(const d of dirs)if(fs.existsSync(d))files.push(...fs.readdirSync(d).filter(f=>/^hm_.*\.bin$/.test(f)).map(f=>path.join(d,f)));
if(!files.length){console.error("no hist bins found in",dirs);process.exit(1);}
const h=new Float64Array(N);
for(const f of files){const b=fs.readFileSync(f);const g=new Float64Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));for(let i=0;i<N&&i<g.length;i++)h[i]+=g[i];}
const prov=new Set();const idir=path.join(WS,"..","idiom");
for(const f of fs.readdirSync(idir).filter(f=>f.endsWith(".js"))){
  const s=fs.readFileSync(path.join(idir,f),"utf8");
  for(const m of s.matchAll(/spans:\s*\[([\s\S]*?)\],\s*\n\s*(?:doc|name):/g))
    for(const t of m[1].matchAll(/\[0x([0-9a-fA-F]+),\s*0x([0-9a-fA-F]+)\]/g))
      for(let a=parseInt(t[1],16);a<parseInt(t[2],16);a++)prov.add(a);
}
const sd=new Set();const sfix=new Set();const dead=new Set();const waiver=new Map(); // ADR-004 A：HOLD-WAIVER phys→拦因摘要（预置通道，无台账行=不启用）
for(const l of fs.readFileSync(ledger,"utf8").split("\n")){
  if(/^#[ \t]*STATIC-DATA[ \t]+HOLD-WAIVER[ \t]/.test(l)){const d=l.match(/phys\$([0-9a-f]{1,6})\s+win\$[0-9a-f]+\s+(\d+)B/);if(d){const a=parseInt(d[1],16);waiver.set(a,d[0]);}continue;}
  if(l.includes("DEADCODE-DROP")){const d=l.match(/phys\$([0-9a-f]{1,6})\s+win\$[0-9a-f]+\s+(\d+)B/);if(d){const a=parseInt(d[1],16);for(let x=a;x<a+ +d[2];x++)dead.add(x);}continue;}
  if(!l.includes("STATIC-DATA")||l.includes("剔窗"))continue;
  const m=l.match(/phys\$([0-9a-f]{1,6})\s+win\$[0-9a-f]+\s+(\d+)B/);
  if(m){const a=parseInt(m[1],16);for(let x=a;x<a+ +m[2];x++)sd.add(x);continue;}
  // b126b 车道 3：$E/$F 固定窗(win-only 行)机械导 phys——MMC3 无论模式 $E000-$FFFF
  // 恒=末 bank(b15)，无槽歧义；$C/$D 在 mode1 可换 bank(实测执行期见过 b15@C000)，
  // 维持注 1 不抵扣。注 3(多段 span 正则勘正)同步记录于此。
  const w=l.match(/win\$([0-9a-f]{4})\s+(\d+)B/);
  if(w){const a=parseInt(w[1],16);if(a>=0xE000)for(let x=0x1E000+(a&0x1FFF);x<0x1E000+(a&0x1FFF)+ +w[2];x++)sfix.add(x);}
}
let unc=0,cold=0,waived=0;const coldList=[];const revive=[];
for(const k of Object.keys(B).map(Number)){
  if(prov.has(k)||sd.has(k)||sfix.has(k))continue;unc++;
  let o=k;for(const op of B[k])o+=LEN[MD[op]]||1;
  let isCold=true;for(let a=k;a<o;a++)if(h[a]>0){isCold=false;break;}
  if(isCold){
    if(waiver.has(k)){waived++;continue;} // ADR-004 A 预置：冷+豁免⇒撤账（无台账行=不启用）
    if(dead.has(k))continue; // ADR-003 死码豁免：hist 复热即自动撤账回冲
    cold++;coldList.push(k);continue;}
  // ADR-004 A 预置：持豁免块复热(取指足迹命中 ⇒ 非冷) ⇒ 自动回冲复活入冷单
  if(waiver.has(k)){revive.push(k.toString(16));cold++;coldList.push(k);}
}
if(waiver.size)console.log(`HOLD-WAIVER rows=${waiver.size} waived=${waived} REHEAT-REVIVE=${revive.length}${revive.length?" ["+revive.join(" ")+"] 已自动回冲入冷单":""}`);
console.log(`hist bins=${files.length} blocks=${Object.keys(B).length} uncovered=${unc} COLD-UNCOVERED(终局判据)=${cold}`);
fs.writeFileSync("/tmp/final_debt_cold.txt",coldList.map(a=>a.toString(16)).join("\n")+"\n");
console.log("cold block 清单→/tmp/final_debt_cold.txt");
