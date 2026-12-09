"use strict";
/* P5b6 R-MOVE-1 运动内核验收工具（独立复算，不经任何机器运行时：只读 dd2-trace/v3 golden）。
 *
 * 内核口径全部由 ROM 字节逐条实读（tools/disph.js 09e38-09f98，2026-12-09）：
 *   入口 $9E38：LDY $19(槽号)；d=$0316,槽==0 → 立即 RTS（不查表不派发）。
 *   θ=$030F,槽；φ=θ&$3F；$1A=T[φ]、$1B=T[64−φ]（$9E4D LDA#$40/SEC/SBC ⇒ 64−φ 非 63−φ）；
 *   **θ bit6==0 才对调 $1A/$1B**（$9E5D BNE 跳过交换块）。
 *   双路 8 轮移位乘($9E7E-$9EAA)：$1A×d→$2B:$2C、$1B×d→$2F:$30；尾 $9EAB-$9EB1 各 LSR/ROR ⇒ >>1。
 *   ⇒ compY=(d×$1A)>>1（Y 通道 $2B:$2C，$2B 为低）、compX=(d×$1B)>>1（X 通道 $2F:$30，$2F 为低）。
 *   派发 $9EB3：θ 经 **5×LSR** + AND #$0E（θ>>5≤7 ⇒ 等价 2×(θ>>6)，象限=θ 高 2 位；
 *   旧 idiom 注「>>4」错，P5b6 勘正）；表 $9EE7=9ECB/9ED2/9ED9/9EE0 →
 *   (X,Y) 符号 (+,+)/(+,−)/(−,−)/(−,+)。
 *   坐标 24 位：X=$80:$77:$A4（LSB $A4）、Y=$9B:$92:$89（LSB $89），
 *   $9F30/9F64=X±compX、$9F4A/9F7E=Y±compY（三字节 ADC/SBC 进位链）。
 * 表 T=$9EEF..$9F2F(65 项) 为领域常量：下方字面量 + 启动比对 ROM（可读则比，漂移即炸）。
 *
 * --mode events(默认)：
 *   ① 数值：每个 T 事件 |Δ| 是否 = 内核分量、comp>0 时符号是否 = 象限表；
 *   ② 配对：每个 K(d>0) 是否恰配到 2 个同 θ/d 的 T（X 先 Y 后，跨帧=vblank 切割，单独计数）；
 *      K(d==0) 是否 0 个 T；
 *   ③ 外部写手：该帧该槽坐标变了却无 T 事件 → 列入 R-MOVE-2/3 待归因清单。
 * --mode state：P5b6 当初的帧末差分诊断（保留：它正是「帧末差分不足以验内核」的证据）。
 * 用法: node tools/motion_verify.js tapes/trace_play1_v3.jsonl [--mode events|state] [--slots 0,2,3]
 */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const T=[0x00,0x07,0x0d,0x13,0x19,0x20,0x25,0x2b,0x32,0x38,0x3e,0x44,0x4a,0x50,0x56,0x5c,
  0x62,0x67,0x6d,0x73,0x79,0x7e,0x83,0x89,0x8e,0x93,0x98,0x9d,0xa1,0xa6,0xab,0xb0,0xb5,0xb9,
  0xbd,0xc1,0xc6,0xc9,0xcd,0xd1,0xd4,0xd8,0xdb,0xde,0xe1,0xe4,0xe7,0xea,0xec,0xee,0xf0,0xf3,
  0xf4,0xf6,0xf8,0xf9,0xfc,0xfc,0xfd,0xfd,0xfe,0xfe,0xfe,0xfe,0xff];
try{ const prg=require("./rom_image.js").readRom([]).subarray(16);
  const t=[...prg.subarray(0x9eef,0x9eef+65)];
  if(t.some((v,i)=>v!==T[i])) throw new Error("T 表与 ROM 不一致"); }
catch(e){ if(!/readRom|ENOENT|not found/i.test(String(e.message))) throw e;
  console.error("warn: ROM 不可读，跳过 T 表比对"); }
const kernel=(th,d)=>{ if(d===0) return [0,0];
  const phi=th&0x3f; let a=T[phi], b=T[0x40-phi];
  if((th&0x40)===0){ const t=a; a=b; b=t; }
  const q=th>>6, SX=[1,1,-1,-1], SY=[1,-1,-1,1];    // $9EE7 四臂 (+,+)/(+,−)/(−,−)/(−,+)
  const sx=SX[q], sy=SY[q];
  return [sx*(((b*d)>>1)&0xffff), sy*(((a*d)>>1)&0xffff)]; };
const hb=(h,i)=>parseInt(h.substr(i*2,2),16);
const file=argv.find(a=>!a.startsWith("--"))||"tapes/trace_play1_v3.jsonl";
const rows=fs.readFileSync(file,"utf8").trim().split("\n").map(JSON.parse);
if(rows.some(r=>r.mev===undefined||r.xfrac===undefined))
  throw new Error("需 dd2-trace/v3 契约（domain_trace.js --contract v3）");
const SLOTS=(arg("--slots","0,1,2,3,4,5,6")).split(",").map(Number);
const X=(r,s)=>hb(r.xhi,s)*65536+hb(r.xlo,s)*256+hb(r.xfrac,s);
const Y=(r,s)=>hb(r.y3,s)*65536+hb(r.yhi,s)*256+hb(r.ylo,s);
const EV=/^T(\d+):([XY])([+-]):([0-9a-f]{2})([0-9a-f]{2}):(-?\d+)$/;
const Kev=/^K(\d+):([0-9a-f]{2})([0-9a-f]{2})$/;
const FROM=parseInt(arg("--from","0"),10);   // 外部写手扫描起点（在戏窗口=R-PAD-1 口径 3227）
const mode=arg("--mode","events");
if(mode==="events"){
  let K=0,Kd0=0,Tn=0,okNum=0,badNum=[],okSign=0,badSign=[],straddle=0,pairOk=0,pairBad=[];
  const pending=[],ext=[],orphan=[];
  // 配对口径（P5b6 勘正）：一个 K(d>0) 的 T 归属 = 该槽**最早仍未收口**且 θ/d 相符的 K；
  //   同槽再来一个 K ⇒ 上一个必已跑完（派发每槽每遍至多一次，实测间隔 1-3 帧），就地收口，
  //   不再让旧 K 去"偷"后一次调用的 T（旧实现让未收口者长期挂着 → 一次缺失会级联成多个假异常）。
  //   年龄 ≥3 帧也收口（跨帧只允许一帧 vblank 切割，两帧即视为异常）。
  const close=(p,why)=>{ const tot=p.got.length, same=p.got.filter(g=>g.f===p.f).length;
    if(tot===2&&same===2) pairOk++;
    else if(tot===2) straddle++;
    else pairBad.push(`f${p.f} s${p.s} θ=${p.th.toString(16)} d=${p.d} 只配到 ${tot} 个 T（${why}）`);
    pending.splice(pending.indexOf(p),1); };
  rows.forEach((r,f)=>{
    const list=r.mev?r.mev.split(";"):[];
    const Tslot=new Set();
    for(const e of list){
      let m=e.match(Kev);
      if(m){ const s=+m[1],th=parseInt(m[2],16),d=parseInt(m[3],16); K++;
        if(d===0){Kd0++;continue;}
        for(const p of pending.slice()) if(p.s===s) close(p,"同槽新 K 已到");
        pending.push({f,s,th,d,got:[]}); continue; }
      m=e.match(EV);
      if(!m) throw new Error("无法解析事件 "+e+" @f"+f);
      const s=+m[1],axis=m[2],sign=m[3]==="+"?1:-1,th=parseInt(m[4],16),d=parseInt(m[5],16),dl=+m[6];
      Tn++; Tslot.add(s);
      const [px,py]=kernel(th,d), exp=axis==="X"?px:py;
      if(Math.abs(dl)===Math.abs(exp)) okNum++; else badNum.push(`f${f} s${s} ${axis}${sign} θ=${th.toString(16)} d=${d} Δ=${dl} 预测=${exp}`);
      if(exp===0||dl===exp) okSign++; else badSign.push(`f${f} s${s} ${axis}${sign} θ=${th.toString(16)} d=${d} Δ=${dl} 预测=${exp}`);
      const host=pending.find(p=>p.s===s&&p.th===th&&p.d===d&&p.got.length<2);
      if(host) host.got.push({f,axis});
      else orphan.push(`f${f} ${e}`);      // 无 K 可归：θ/d 在内核执行中被改写，或 T 丢失（R-MOVE-2 线索）
    }
    for(const p of pending.slice()) if(f-p.f>=3) close(p,"年龄 ≥3 帧");
    if(f>0&&f>=FROM) for(const s of SLOTS){
      if(Tslot.has(s)) continue;
      if(X(rows[f-1],s)!==X(r,s)||Y(rows[f-1],s)!==Y(r,s))
        ext.push(`f${f} s${s} Δx=${X(r,s)-X(rows[f-1],s)} Δy=${Y(r,s)-Y(rows[f-1],s)}`);
    }
  });
  console.log(`v3 帧=${rows.length}  内核调用 K=${K}(其中 d==0 早返 ${Kd0})  变换件 T=${Tn}`);
  console.log(`① 数值复算：分量幅值命中 ${okNum}/${Tn}  符号命中 ${okSign}/${Tn}（失配即内核模型不闭合）`);
  for(const x of badNum.slice(0,8)) console.log("   幅值失配:",x);
  for(const x of badSign.slice(0,8)) console.log("   符号失配:",x);
  console.log(`② 派发配对：K(d>0)→同帧 X+Y 齐全 ${pairOk}  vblank 跨帧 ${straddle}  异常 ${pairBad.length}`
    +`  d==0 零 T ${Kd0}（口径：d==0 必不派发）  孤 T ${orphan.length}`);
  for(const x of pairBad.slice(0,6)) console.log("   配对异常:",x);
  for(const x of orphan.slice(0,6)) console.log("   孤 T:",x);
  console.log(`③ 外部写手（f>=${FROM} 该帧坐标变了却无 T 事件，归 R-MOVE-2/3）：${ext.length} 处`);
  for(const x of ext.slice(0,10)) console.log("   ",x);
  const closed=pairOk+straddle+pairBad.length;
  if(badNum.length||badSign.length||pairBad.length||orphan.length)
    { console.log("结论：内核模型未闭合 ✗"); process.exitCode=1; }
  else console.log("结论：内核数值规则+象限派发+ d==0 不派发 全部闭合 ✓（K(d>0) "+closed
    +" 全部配到 2 个 T；外部写手不影响本规则，另行归因）");
}else if(mode==="state"){
  const sgn=v=>((v&0xffffff)>=0x800000?(v&0xffffff)-0x1000000:(v&0xffffff));
  const st={}; for(const s of SLOTS) st[s]={match:0,idle:0,mismatch:0};
  for(let f=1;f<rows.length;f++) for(const s of SLOTS){
    const p=rows[f-1],c=rows[f], th=hb(p.ang,s), d=hb(p.dist,s);
    const ox=sgn(X(c,s)-X(p,s)), oy=sgn(Y(c,s)-Y(p,s)), [px,py]=kernel(th,d);
    if(ox===0&&oy===0){ if(d>0||hb(c.dist,s)>0) st[s].idle++; continue; }
    if(ox===px&&oy===py) st[s].match++; else st[s].mismatch++;
  }
  console.log("帧末差分口径（P5b6 诊断，已被事件流取代）：");
  for(const s of SLOTS) console.log(`  slot${s}: 复算命中=${st[s].match} 静止但 d>0=${st[s].idle}`
    +` 失配=${st[s].mismatch}  ← 失配含 vblank 切割与非内核写手，不可作内核规则口径`);
}else throw new Error("--mode events|state");
