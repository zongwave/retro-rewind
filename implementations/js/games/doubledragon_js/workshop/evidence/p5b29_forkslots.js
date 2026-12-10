/* P5b29 附录：把 §9 的「首分叉只落被干预槽」做成可复算的两项数字。
 * 输入＝/tmp/p5b29 下的基线与干预 jsonl（**不入库**，只登记 sha256）；本脚本只读不改。
 * 口径：剥 s/ic/lap/iv 后按帧末七槽快照 q43/q55/q316/q6c 逐位比较 ⇒
 *   分叉帧数、每个槽参与分叉的次数、以及**从首个分叉帧起连续多少个分叉帧只含同一个槽**。
 * 归因纪律：只有「连续同槽前缀」内的分叉可以归到被干预槽；其后属合法级联，不参与归因。 */
const fs=require("fs");
const rd=(p)=>fs.readFileSync(p,"utf8").trim().split("\n").map(JSON.parse);
const KEYS=["q43","q55","q316","q6c"];
function cmp(base,iv,label){
  const A=rd(base),B=rd(iv);
  const fa=new Map(),fb=new Map();
  for(const e of A) if(e.t==="F") fa.set(e.f,e);
  for(const e of B) if(e.t==="F") fb.set(e.f,e);
  let forks=0; const slotCnt=new Map(); let prefix=0; let prefixBroken=false;
  for(const f of [...fa.keys()].sort((a,b)=>a-b)){
    const a=fa.get(f), b=fb.get(f); if(!b){forks++; continue;}
    const bad=[];
    for(const k of KEYS){const va=a[k]||[],vb=b[k]||[];
      for(let i=0;i<va.length;i++) if(va[i]!==vb[i]) bad.push(i);}
    if(bad.length===0) continue;
    forks++;
    for(const i of bad) slotCnt.set(i,(slotCnt.get(i)||0)+1);
    if(!prefixBroken){ if(bad.every((x)=>x===bad[0])) prefix++; else prefixBroken=true; }
  }
  console.log(label,"forks="+forks,"分叉槽计数="+JSON.stringify([...slotCnt.entries()].sort((a,b)=>a[0]-b[0])),"连续同槽前缀="+prefix);
}
cmp("/tmp/p5b29/d_play1_p1.jsonl","/tmp/p5b29/i_play1_mov0.jsonl","mov0      ");
cmp("/tmp/p5b29/d_play1_p1.jsonl","/tmp/p5b29/i_play1_mov13.jsonl","mov13     ");
cmp("/tmp/p5b29/d_play1_p1.jsonl","/tmp/p5b29/i_play1_decay_gone.jsonl","decay_gone");
cmp("/tmp/p5b29/d_advl3_p1.jsonl","/tmp/p5b29/i_advl3_55to1.jsonl","55to1     ");
cmp("/tmp/p5b29/d_advl3_p1.jsonl","/tmp/p5b29/i_advl3_mov65.jsonl","mov65     ");
