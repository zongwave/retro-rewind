"use strict";
/* P5b133 量具：evidence/*.json 的「带 × 窗口 × 复位」审计（叠层暴露判定的第二味药）。
 * 判定式沿用 p132：虚增 ⇔ 站点∈own ∧ 窗内有 reset ∧ 该站复位后有执行笔数。
 * 本工具只回答中间一问：每件历史产物的窗口里有没有 reset（第三味药另查）。
 * 手法：递归扫 JSON——
 *   带引用：键名以 tape 开头（不区分大小写）且值为字符串 ⇒ 按 basename 在 tapes/ 与 evidence/ 解析；
 *   窗口：任意层级的 dict，含数值 from 且含数值 frames|to|budget 之一 ⇒ 窗 [from,from+len) 或 [from,to)；
 *     另收 window/range 形态。所有窗口带 json 路径，供账本引用。
 * 射程：只做文本级字段解析，不理解语义；键名不合上述形态的窗口会漏（漏了记 unknown，不猜）。
 * 用法: node tools/p133_reset_window_audit.js [--out=] [--dir=evidence]
 */
const path=require("path"),fs=require("fs");
const WS=path.join(__dirname,"..");
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const DIR=path.join(WS,arg("dir","evidence"));
/* tape 索引：basename → 绝对路径（tapes/ 优先，其余取 evidence/） */
const TAPE_INDEX=new Map();
for(const dir of ["tapes",path.basename(DIR)]){
  for(const f of fs.readdirSync(path.join(WS,dir))){
    if(!f.endsWith(".json"))continue;
    const fp=path.join(WS,dir,f);
    let doc;try{doc=JSON.parse(fs.readFileSync(fp,"utf8"));}catch(e){continue;}
    if(Array.isArray(doc.frames)) if(!TAPE_INDEX.has(f))TAPE_INDEX.set(f,{fp,doc});
  }
}
const RESETS_CACHE=new Map();
/* sha 引用腿：p115 一族用 tape 文件内容的 sha256（或其前缀）作带名——按内容哈希解析 */
const crypto=require("crypto"),SHA_INDEX=new Map();
for(const {fp} of TAPE_INDEX.values()){
  SHA_INDEX.set(crypto.createHash("sha256").update(fs.readFileSync(fp)).digest("hex"),fp);}
function tapeInfo(name){
  const base=path.basename(String(name));
  let hit=TAPE_INDEX.get(base)||TAPE_INDEX.get(base.endsWith(".json")?base:base+".json");
  if(!hit&&/^[0-9a-f]{8,64}$/i.test(base)){
    const fp=[...SHA_INDEX.keys()].filter(h=>h.startsWith(base)||base.startsWith(h)).map(h=>SHA_INDEX.get(h));
    if(fp.length===1)hit={fp:fp[0],doc:JSON.parse(fs.readFileSync(fp[0],"utf8"))};}
  if(!hit)return{name,base,resolved:null,resets:null};
  if(!RESETS_CACHE.has(hit.fp))RESETS_CACHE.set(hit.fp,hit.doc.resets||[]);
  return{name,base,resolved:path.relative(WS,hit.fp),resets:RESETS_CACHE.get(hit.fp)};
}
const isNum=(v)=>typeof v==="number"&&Number.isFinite(v);
function walk(node,p,out,keys){
  if(Array.isArray(node)){node.forEach((v,i)=>walk(v,p+"["+i+"]",out,keys));return;}
  if(!node||typeof node!=="object")return;
  for(const[k,v]of Object.entries(node)){
    if(/^tape/i.test(k)&&typeof v==="string")keys.push({path:p+"."+k,value:v});
    if(isNum(node.from)){
      const from=node.from;
      if(isNum(node.to))out.push({path:p,from,to:node.to,src:"from/to"});
      else for(const len of["frames","budget","framesRun"])if(isNum(node[len]))
        {out.push({path:p,from,to:from+node[len],src:"from/"+len});break;}
    }
    if(node.window&&typeof node.window==="object"&&isNum(node.window.from)&&isNum(node.window.to))
      out.push({path:p+".window",from:node.window.from,to:node.window.to,src:"window{}"});
    walk(v,p+"."+k,out,keys);
  }
}
const files=fs.readdirSync(DIR).filter(f=>f.endsWith(".json")).sort();
const records=[];let noTapeNoWin=0;
for(const f of files){
  let doc;try{doc=JSON.parse(fs.readFileSync(path.join(DIR,f),"utf8"));}catch(e){continue;}
  if(doc&&doc.schema&&/tape\/v|tape\/|reset-window-audit\/v1|compiletable-class2\/v1/.test(doc.schema))continue; // tape 本体与审计件自身不审
  if(Array.isArray(doc))continue; // 行式件无窗口语义
  const wins=[],keys=[];
  walk(doc,"$",wins,keys);
  const tapes=[...new Set(keys.map(k=>k.value))].map(tapeInfo);
  if(!tapes.length&&!wins.length){noTapeNoWin++;continue;}
  const merged=[];const seenW=new Set();
  for(const w of wins){const key=w.from+".."+w.to;if(seenW.has(key))continue;seenW.add(key);
    const rs=[];for(const t of tapes)if(t.resets)for(const r of t.resets)if(w.from<=r&&r<w.to)rs.push(r);
    merged.push({from:w.from,to:w.to,src:w.src,resetFrames:[...new Set(rs)].sort((a,b)=>a-b),
      nPaths:wins.filter(x=>x.from===w.from&&x.to===w.to).map(x=>x.path)});}
  records.push({file:f,tapes:tapes.map(t=>({name:t.name,resolved:t.resolved,resets:t.resets})),
    windows:merged,anyResetInWindow:merged.some(w=>w.resetFrames.length>0),
    windowUnknown:tapes.length>0&&wins.length===0});
}
const sum={files:files.length,recorded:records.length,skippedStatic:noTapeNoWin,
  withTape:records.filter(r=>r.tapes.length).length,
  withReset:records.filter(r=>r.anyResetInWindow).length,
  unresolvedTape:[...new Set(records.flatMap(r=>r.tapes.filter(t=>!t.resolved).map(t=>t.name)))],
  windowUnknown:records.filter(r=>r.windowUnknown).map(r=>r.file)};
const OUT={schema:"dd2-p133-reset-window-audit/v1",dir:path.relative(WS,DIR),summary:sum,records};
if(arg("out"))fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify(sum,null,1));
