/* P5b21 装载站家族的**静态入口归属**器（离带、只读 ROM 字节；采集前的第一步）。
 * 用法: node tools/loader_family_static.js [例程名 ...]
 *      不带参数＝跑本批三个装载站家族的全部 13 个成员。
 * 每条例程回答三件事：① 全字节副本有几个（>1 ⇒ 同名异体，动态归属必须分副本）；
 * ② 谁进入它（相对分支目标 / JSR·JMP 绝对址，分同窗与跨窗两类）；③ 前一条会不会直落进来。
 * 勘误（本批）：**6 字节指纹会造假副本**——`lda $0422/cmp #$5` 这个前缀在 ROM 里另有 3 处巧合
 * （ph$12d93/ph$134ce/ph$1bbb0），但它们紧跟的第二、三操作数完全不同 ⇒ 不是同一例程。
 * 正解：按**已证 spans 的全部字节**做指纹（长度与内容都要一致）才叫同名异体。 */
const path=require("path"),SS=require("./selector_static.js");
const bodyOf=(r)=>{ const b=[]; for(const [lo,hi] of r.spans) for(let p=lo;p<hi;p++) b.push(SS.P[p]); return b; };
const winOf=(ph)=>[(ph>>13)<<13,((ph>>13)+1)<<13];
/* 全 ROM 相对分支：站点→目标 */
const rel=[]; for(let ph=0;ph<SS.P.length;){ const d=SS.dec(ph); if(!(d.len>0)){ph++;continue;}
  if(/^(bcc|bcs|beq|bne|bmi|bpl|bvs|bvc)$/.test(d.mn||"")){ const r0=SS.P[ph+1]; rel.push([ph,ph+2+(r0<0x80?r0:r0-0x100),d.text]); }
  ph+=d.len; }
/* 全 ROM JSR/JMP 绝对：按 (窗口, log 目标) 索引 */
const abs=[]; for(let ph=0;ph<SS.P.length;){ const d=SS.dec(ph); if(!(d.len>0)){ph++;continue;}
  if((d.mn==="jsr"||d.mn==="jmp")&&d.abs!==undefined) abs.push([ph,d.abs,d.mn]); ph+=d.len; }
const FAM=["slot_scroll_tick_8020","slot_state_tick_806e","script_cmd_8236",
  "script_state_gate_8279","script_swap_delta_82c2","script_neg_delta_82ed",
  "script_flagset_jsr_830a","script_state_switch_8318","script_tail_jsr89b3_8395",
  "script_clear_ctr_8399","script_clear_ctr_gated_839f","obj_gate_cond_a329","partner_load_a22b"];
const names=process.argv.slice(2).length?process.argv.slice(2):FAM;
for(const nm of names){ const r=SS.routineByName.get(nm); if(!r){ console.log(nm+" 未登记"); continue; }
  const body=bodyOf(r); const list=[];
  outer: for(let ph=0; ph+body.length<=SS.P.length; ph++){
    if(SS.P[ph]!==body[0]) continue;
    for(let i=0;i<body.length;i++) if(SS.P[ph+i]!==body[i]) continue outer;
    list.push(ph); }
  console.log("== "+nm+" 入口 ph$"+r.entry.toString(16)+" spans 字节数="+body.length+" 全字节副本="+list.length+
    "（"+list.map(p=>"ph$"+p.toString(16)).join(",")+"）");
  for(const cp of list){ const [w0,w1]=winOf(cp); const log=SS.p2log(cp);
    /* 勘误（本批）：JSR/JMP 的操作数是 log 址，而 **MMC3 把 $8000 与 $A000 两个窗口各自独立换 bank**
     * ⇒ 调用点在哪个窗口**不能**决定它落到哪个副本。同窗判据只在「调用点与目标同窗口」时充分，
     * 跨窗必须交给动态层（当时映射的是哪个 bank）。所以这里两类都打，标清是否同窗。 */
    const b=rel.filter(t=>t[1]===cp), all=abs.filter(t=>t[1]===log);
    const j=all.filter(t=>t[0]>=w0&&t[0]<w1), jx=all.filter(t=>t[0]<w0||t[0]>=w1);
    /* 直落判定：往前找最近一条指令，看是不是 RTS/JMP/BRK 这类不会掉下来的 */
    let fall="?", last=null; { let s=Math.max(0,cp-32), seq=[];
      while(s<cp){ const d=SS.dec(s); if(!(d.len>0)){s++;continue;} seq.push([s,d]); s+=d.len; }
      if(seq.length){ last=seq[seq.length-1]; fall=/rts|jmp|brk|rti/.test(last[1].mn||"")?"否("+last[1].mn+")":"**可能直落**"; } }
    console.log("  副本 ph$"+cp.toString(16)+" log$"+log.toString(16)+" 归属="+((SS.routineAt(cp)||{}).name||"(未归属)"));
    console.log("    分支进入="+b.length+(b.length?"  "+b.map(t=>"ph$"+t[0].toString(16)+" "+t[2]+" @"+((SS.routineAt(t[0])||{}).name||"?")).join(" ; "):""));
    console.log("    同窗 JSR/JMP="+j.length+(j.length?"  "+j.map(t=>"ph$"+t[0].toString(16)+" "+t[2]+" @"+((SS.routineAt(t[0])||{}).name||"?")).join(" ; "):""));
    console.log("    跨窗 JSR/JMP(落到哪个副本取决于当时映射，交动态层)="+jx.length+
      (jx.length?"  "+jx.slice(0,14).map(t=>"ph$"+t[0].toString(16)+" "+t[2]+" @"+((SS.routineAt(t[0])||{}).name||"?")).join(" ; "):""));
    console.log("    直落="+fall+(last?"（前一条 ph$"+last[0].toString(16)+" "+last[1].text+"）":"")); } }
