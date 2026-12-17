#!/usr/bin/env node
"use strict";
/* P5b131 汇总件：把六带读数＋静态件＋电池收成账本要用的 markdown 表（纯读件现算，零判断）。
 * 用法: node tools/p131_summarize.js <run目录> <电池目录> <静态件json>
 */
const fs=require("fs"),path=require("path");
const [RD,BD,SP]=process.argv.slice(2);
if(!RD||!BD||!SP) throw new Error("用法: node tools/p131_summarize.js <run目录> <电池目录> <静态件json>");
const J=p=>JSON.parse(fs.readFileSync(p,"utf8"));
const out=[];const P=s=>out.push(s);
const BANDS=["play1","advL4","play_l12","L06","bossinj","fuzz_long"];
const st=J(SP);
P("## 静态件（`"+path.basename(SP)+"`）");
P("");
P("- prg sha256 `"+st.prgSha+"`；断言 "+st.assertions.length+" 条，红 "+st.identities_fail.length+" 条。");
P("- `e8 a0` 词面站 "+st.e8a0.n+" 个："+Object.entries(st.e8a0.sites.reduce((o,x)=>(o[x.cls]=(o[x.cls]||0)+1,o),{})).map(([k,v])=>k+"="+v).join("、")+"。");
P("- `$0435` 写手：abs "+st.w0435.map(x=>x.ph+":"+x.rout).join(" / ")+"；`9d 35 04` 索引写站 "+st.w0435x.length+" 个。");
P("- `$0435` abs 读者 `ad 35 04` "+st.r0435.length+" 站；尾 `$A0E1` 的 JMP/JSR 字面入边 "+st.tail_edges.length+" 个。");
P("");
P("### `e8 a0` 逐站分类");
P("");
P("| 站点 | 类 | 例程归属 |");
P("|---|---|---|");
for(const x of st.e8a0.sites) P("| "+x.ph+" | "+x.cls+" | "+x.rout+" |");
P("");
P("## 六带读数（`p131_a1f9_gate.js`，窗与 p5b128/129/130 同）");
P("");
P("| 带 | 窗 | boots | 门(lda) | 门(外壳) | 尾 | JMP$A1F9 | 家族 | JSR$A1A3 | A20F/jsr | 门值普查 | 写 | 读 | 尾窗口 | 红 |");
P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
for(const b of BANDS){
  const d=J(path.join(RD,"p5b131_g_"+b+".json"));const t=d.totals||{};const n=k=>t[k]||0;
  const gh=Object.entries((d.hist&&d.hist.gate_0435)||{}).map(([k,v])=>"$"+k+":"+v).join(" ");
  const lw=Object.entries((d.hist2&&d.hist2.tail_logpc)||{}).map(([k,v])=>k+":"+v).join(" ");
  P("| "+b+" | "+d.window[0]+".."+d.window[1]+" | "+d.boots+"/"+n("boots_in_window")+" | "+n("gate_lda")+" | "+n("gate_shellcall")
   +" | "+n("tail_hits")+" | "+n("jmp_a1f9")+" | "+n("fam_entries")+" | "+n("fam_jsr_a1a3")+" | "+n("a20f_visits")+"/"+n("a20f_via_jsr")
   +" | "+(gh||"—")+" | "+(d.sites||[]).reduce((a,x)=>a+x.n,0)
   +" | "+n("r_role_data")+"/"+n("r_role_dummy")+"/"+n("r_role_phantom")+"/"+n("r_role_dyn")+" | "+(lw||"—")
   +" | "+(d.identities_fail.length?d.identities_fail.map(f=>f.id).join(","):"0")+" |");
}
P("");
P("（读列＝data/dummy 哑读/phantom 页跨幻读/dyn 间接；单列 dyn 者不入静态字面名册，见账本口径。）");
P("");
const bt=J(path.join(RD,"p5b131_g_play_l12.json"));
P("### 读通道细分（play_l12）");
P("");
P("- 读者站点 "+bt.rsites.length+" 个；歧义簇 "+(bt.ambClusters||[]).length+" 个、打点站点 "+bt.markedSites+" 个、经打点归位 "+(bt.totals.r_bymark||0)+" 笔。");
P("- dyn 站点："+(bt.dynSites||[]).map(x=>x.site+"("+x.n+")").join("、")+"。");
P("");
const md=path.join(BD,"p5b131_battery.md");
if(fs.existsSync(md)){P("## 电池");P("");P("```");P(fs.readFileSync(md,"utf8").trim());P("```");P("");}
const txt=out.join("\n")+"\n";
process.stdout.write(txt);
if(process.env.OUT)fs.writeFileSync(process.env.OUT,txt);
