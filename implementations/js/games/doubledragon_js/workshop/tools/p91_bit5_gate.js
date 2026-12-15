"use strict";
/* P5b91 扫描门正反对照（纯取证·不判定规则：零规则落地——不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 * implementations/rust/** 零改动、golden／idiom／契约／已发表 tools／evidence 一字未动、
 * sabotage 区零改动零 stage）。
 *
 * 这批只回答一个问题：**扫描环里 `$003C,x` 的 bit5 到底管不管事**。
 * 静态形状（本文件现算现验，见下面 SITE 自检）：
 *   ph$08058  LDY #$0
 *   ph$0805A  LDA $003C,Y     ← 门读站（Y＝槽号 0..6）
 *   ph$0805D  BPL $806A       ← bit7=0 ⇒ 跳过本槽
 *   ph$0805F  AND #$20        ← 只有 bit7=1 才会走到这里（bit5 的判定支）
 *   ph$08061  BNE $806A       ← bit5=1 ⇒ 跳过本槽
 *   ph$08063  TYA / PHA / JSR $80AD   ← 两个条件都放行才路由
 *   ph$0806A  INY / CPY #$7 / BCC $805A
 * ⇒ 全 PRG 里 `JSR $80AD` **只有 ph$08065 一个 caller**（本文件静态数过），
 *   所以「路由」这件事没有第二条进入通道，gate→route 是闭合的。
 * P5b90 的地图给的是**覆盖**（19/33 条带在门读站见过 bit5=1），覆盖≠因果。本批做的是
 * P5b9②的「同状态／同参数正反对照」：在同一槽、同一 `$43,x` 选择子、同一 d 下，
 * bit5=0 与 bit5=1 两类门读样本的路由结果是否真的不同。
 *
 * ★口径（都是已发表批次踩过的坑）：
 *  ① 站点钩挂**精确 phys**，且先把这六个挂点的 8 字节签名在全 PRG 扫一遍：
 *     副本数＝1 才挂（实测八个挂点签名全库唯一）；副本数 >1 直接启动即抛，
 *     不许拿「逻辑址」当「物理执行址」用（P5b12⑤ 同号异体虚高 +2133）。
 *  ② 路由口径＝`cpu.compiled[ph$080ad]` 被派发（P5b12①：`onEnd` 只是声称，NMI 抢占差 3 例）。
 *     门读／分支腿／路由三条腿互相咬合：
 *       路由数 == 门读中 (bit7=1 且 bit5=0) 的样本数 == ph$08063 执行数
 *       ph$0805F 执行数 == 门读中 bit7=1 的样本数
 *     四条腿任何一条不等就把两侧读数都印出来，不折中、不取 max。
 *  ③ 配对按**执行流顺序**（P5b9：扫描链是跨 VBlank 长链，帧桶配对必出假失配）：
 *     每槽一个 FIFO，门读入队、路由出队；流尾未收口的样本单列 `tailOpen`（预算切断所致），
 *     判据侧核 `passPred == routed + tailOpen`，不许把它算进违例也不算进恒等。
 *  ④ 选择子在两个时刻各采一次：门读时刻 `hGate=$43,slot`、路由时刻 `hRoute`（handler 体可能改写
 *     别的槽的 $43）；两者不等单列 `hMismatch`，对照分组用 hGate。
 *  ⑤ M（含运动尾的 handler 索引）**现算**：向量表项指向的例程 span 里有没有 `jsr $9E38`，
 *     不抄已发表那份七个名字。
 * 预算：缺省 min(带长,--budget)；`--frames` 可临时压短（会写进输出）。计时只走 stderr。
 * 用法: node tools/p91_bit5_gate.js --tape tape_advL4[,tape_bot9,...] [--budget 8000] [--frames N]
 *       node tools/p91_bit5_gate.js --bands @/tmp/p91/bands.txt --jobs 8 --out /tmp/p91/raw.jsonl
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const BUDGET=parseInt(arg("--budget","8000"),10);
const FR=HAS("--frames")?parseInt(arg("--frames","0"),10):null;
const WITNESS={tape_advL4:11200,tape_play_l12:13200,tape_2p:11000};   // P5b89 发布帧数
const WITNESS_K={tape_advL4:[4990,1935],tape_play_l12:[6808,1454],tape_2p:[9810,1030]};
let tapeNames=[];
if(arg("--bands","").startsWith("@")) tapeNames=fs.readFileSync(arg("--bands").slice(1),"utf8")
  .split("\n").map((s)=>s.trim()).filter(Boolean);
else tapeNames=arg("--tape","tape_play1").split(",").map((s)=>s.trim()).filter(Boolean);
/* ── 挂点名册＋签名唯一性自检 ─────────────────────────────────────────────── */
const SITE={gate:0x0805a, and20:0x0805f, tya:0x08063, jsr:0x08065,
            route:0x080ad, hsel:0x080b0, ker:SS.MOTION_KERNEL};
/* 逐挂点**字节形态**自检（不用整条 text：本核反汇编对隐式指令会把后随字节印成假操作数，
 * 例如 ph$08063 的 `tya` 会显示成 "tya $2048"）。要验的是「这条指令还是不是这条指令」。 */
const WANT={gate:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x003c,
            and20:(d)=>d.mn==="and"&&d.md==="i"&&d.imm===0x20,
            tya:(d)=>d.mn==="tya",
            jsr:(d)=>d.mn==="jsr"&&d.abs===0x80ad,
            route:(d)=>d.mn==="sta"&&d.md==="z"&&d.zp===0x19,
            hsel:(d)=>d.mn==="lda"&&d.md==="X"&&d.zp===0x43,
            ker:(d)=>d.mn==="ldy"};
for(const k of Object.keys(SITE)){ const d=SS.dec(SITE[k]);
  if(!d||!d.mn||!WANT[k](d)) throw new Error("挂点 "+k+" "+hex5(SITE[k])
    +" 的字节形态不再是预期指令（实为 "+(d&&d.text)+"）＝ROM 或反汇编表变了，本批读数作废"); }
const sigOf=(ip)=>{ const a=[]; for(let i=0;i<8;i++) a.push(P[ip+i]); return a.join(","); };
const DUP=[];
for(const k of Object.keys(SITE)){ const s=sigOf(SITE[k]); const hits=[];
  for(let q=0;q<P.length-8;q++) if(sigOf(q)===s) hits.push(hex5(q));
  if(hits.length!==1) DUP.push(k+"@"+hex5(SITE[k])+" 副本="+hits.join(",")); }
if(DUP.length) throw new Error("挂点签名不唯一（本批口径禁止逻辑址挂钩）：\n  "+DUP.join("\n  "));
/* 静态：`JSR $80AD` 的 caller 数必须＝1，否则「路由只有扫描环一条通道」不成立 */
const CALLERS=[]; for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip);
  if(d&&d.mn==="jsr"&&d.abs===SITE.route) CALLERS.push(hex5(ip)); }
if(CALLERS.length!==1||CALLERS[0]!==hex5(SITE.jsr))
  throw new Error("JSR $80AD 的静态 caller 不是唯一 ph$08065："+CALLERS.join(","));
/* 观测到的 handler 索引 → (向量,例程名)：本批**不做**静态可达性判定。
 * 曾经试过两种静态 M 口径（按 idiom span 扫 jsr $9E38／线性走到第一个 RTS），
 * 实测分别给出 29 与 69 个索引，都远多于 P5b9 由 K 栈回溯反查出的七个
 * ⇒ span 宽度与线性走查都会越出 handler 本体，静态「含不含运动尾」这条腿在本批不可信，
 *   所以这里只登记「这条带实际路由过哪些索引、对应哪个例程」，
 *   「哪些索引真的会产生内核入口」交给判据侧从 K 的栈回溯反查（动态口径）。 */
const handName=(i)=>{ const v=P[0x080ca+i*2]|(P[0x080ca+i*2+1]<<8);
  const phys=0x08000+(v&0x1fff)+(v>=0xa000?0x2000:0);
  const r=SS.routineAt(phys); return {v:hex4(v),phys:hex5(phys),nm:r?r.name:"UNPROVEN"}; };
const hex4=(n)=>"$"+n.toString(16).padStart(4,"0");
/* ── 单带采集 ─────────────────────────────────────────────────────────────── */
function runBand(name){
  const tp=path.join(W,"tapes/"+name+".json");
  const sha=crypto.createHash("sha256").update(fs.readFileSync(tp)).digest("hex");
  const doc=JSON.parse(fs.readFileSync(tp,"utf8"));
  const full=(doc.frames||[]).length;
  const budget=FR!==null?Math.min(full,FR)
    :(WITNESS[name]!==undefined?WITNESS[name]:Math.min(full,BUDGET));
  const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
  const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
  const ours=new Machine(require("./rom_image.js").readRom([]));
  ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
  const m=ours.bus.mem,cpu=ours.cpu;
  const G={n:0,bit7:{0:0,1:0},bit5:{0:0,1:0},b5:{},bySlot:{},passPred:0,skipB7:0,skipB5:0};
  const MK={and20:0,tya:0};
  const R={n:0,bySlot:{},hMismatch:0,orphan:0,byHand:{},hEx:[]};
  const K={n:0,dpos:0,bySlot:{},ret:{}};
  const TR={};                       // 同槽相邻两次门读的 bit5 迁移
  const GROUPS={};                   // 对照分组：slot|bit7|bit5|handler|d
  const prevB5={}; let seq=0, frame=0;
  const open=new Map();              // slot → 未收口门读 FIFO（路由来收口）
  const gk=(slot,b7,b5,h,d)=>"s"+slot+"|b7="+b7+"|b5="+b5+"|h"+h+"|d"+d;
  const grp=(k,rec)=>{ const g=GROUPS[k]||(GROUPS[k]={n:0,routed:0,kClosed:0,kPos:0,ex:[]});
    g.n++; if(g.ex.length<3) g.ex.push(rec); return g; };
  const hook=(ip,fn)=>{ if(!Object.prototype.hasOwnProperty.call(cpu.compiled,ip))
      throw new Error("挂点 "+hex5(ip)+" 在这条带里没编进 compiled（拿必然为空的挂点当证人）");
    const orig=cpu.compiled[ip]; cpu.compiled[ip]=(c)=>{ fn(); return orig(c); }; };
  hook(SITE.gate,()=>{ const s=cpu.y&0xff; const v=m[0x003c+s];
    const b7=(v>>7)&1, b5=(v>>5)&1, h=m[0x0043+s], d=m[0x0316+(s&7)];
    G.n++; G.bit7[b7]++; if(b7) G.bit5[b5]++;
    G.b5["s"+s+":"+b5]=(G.b5["s"+s+":"+b5]||0)+1;
    G.bySlot[s]=(G.bySlot[s]||0)+1;
    const pv=prevB5[s]; if(pv!==undefined) TR[pv+"->"+b5]=(TR[pv+"->"+b5]||0)+1;
    prevB5[s]=b5;
    const pass=(b7===1&&b5===0)?1:0;
    if(b7===0) G.skipB7++; else if(b5) G.skipB5++;
    /* ex 里存**整字节** v（不是 v&0xE0）：分组键只用 bit7／bit5（门只看这两位），
     * 但同状态对照的证人要能让读者自己核对「这两类样本除 bit5 外余下的位也一样」。 */
    const rec={f:frame,s,seq:seq++,v,h,d,r:0};
    if(pass) G.passPred++;
    const g=grp(gk(s,b7,b5,h&0x7f,d),rec);
    /* ★只有「两判都放行」的样本才进未收口队列：被跳过的样本在门读这一刻就已经裁决完
     * （它不可能等到路由），留在队列里会让下一条路由错收到它头上（首版实测 advL4
     * 未收口里堆了 238 条 pass 样本＝队列错位，不是真尾巴）。 */
    if(!pass) return;   // 裁决完，不入队
    if(!open.has(s)) open.set(s,[]); open.get(s).push({rec,g,pass}); });
  hook(SITE.and20,()=>{ MK.and20++; });
  hook(SITE.tya,()=>{ MK.tya++; });
  hook(SITE.route,()=>{ const s=cpu.y&0xff; const h=m[0x0043+s], d=m[0x0316+(s&7)];
    R.n++; R.bySlot[s]=(R.bySlot[s]||0)+1;
    const idx=h&0x7f; R.byHand[idx]=(R.byHand[idx]||0)+1;
    const q=open.get(s)||[]; const o=q.shift();
    if(!o){ R.orphan++; return; }
    if(o.rec.h!==h){ R.hMismatch++;
      if(R.hEx.length<4) R.hEx.push({f:o.rec.f,s,hGate:o.rec.h,hRoute:h,
        pc:hex5(cpu.physOf(cpu.pc)),v:o.rec.v}); }   // 现场：门读时刻的选择子 vs 路由时刻
    o.rec.r=1; o.g.routed++; o.rec.hR=h&0x7f; o.rec.dK=d; });
  hook(SITE.ker,()=>{ const s=m[0x0019]; const d=m[0x0316+(s&7)];
    K.n++; K.bySlot[s]=(K.bySlot[s]||0)+1; if(d>0) K.dpos++;
    const sp=cpu.sp&0xff;
    const ra=(m[0x0100|((sp+2)&0xff)]<<8)|m[0x0100|((sp+1)&0xff)];
    const rp=cpu.physOf(ra); const r=rp>=0?SS.routineAt(rp):null;
    const key="ret$"+ra.toString(16)+"@"+(rp>=0?hex5(rp):"??")+"/"+(r?r.name:"UNPROVEN");
    K.ret[key]=(K.ret[key]||0)+1; });
  const t0=Date.now();
  for(;frame<budget;frame++){
    if(frame<doc.frames.length) ours.bus.setButtons(1,doc.frames[frame]|0);
    const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
    ours.frame(); }
  process.stderr.write(name+" "+budget+" 帧 "+((Date.now()-t0)/1000).toFixed(1)+"s\n");
  let unclosed=0, unclosedPass=0;
  for(const [s,q] of open){ unclosed+=q.length;
    for(const o of q) if(o.pass) unclosedPass++; }
  const handIdx={}; for(const k of Object.keys(R.byHand)){ const i=Number(k); const v=handName(i);
    handIdx[k]={nm:v.nm,phys:v.phys,v:v.v,routes:R.byHand[k]}; }
  const strip=(o)=>{ if(Array.isArray(o)) return o.map(strip);
    if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort()) r[k]=strip(o[k]); return r; }
    return o; };
  return {t:"band",tape:name,srcSha256:sha,framesFull:full,budget,
    budgetRule:FR!==null?"--frames":(WITNESS[name]!==undefined?"witness":"min(带长,budget)"),
    witness:Object.keys(WITNESS).includes(name),
    src:{pokes:(doc.pokes||[]).length,frames2:(doc.frames2||[]).length,
      resets:Array.isArray(doc.resets)?doc.resets.length:(doc.resets?1:0)},
    sites:Object.keys(SITE).sort().map((k)=>k+"="+hex5(SITE[k])).join(","),
    callers80ad:CALLERS,handIdx:handIdx,
    gate:strip(G),markers:strip(MK),routes:strip(R),kernel:strip(K),trans:strip(TR),
    unclosedPass:unclosedPass,unclosed:unclosed,
    groups:strip(GROUPS)};
}
/* ── 驱动 ─────────────────────────────────────────────────────────────────── */
const OUT=arg("--out","");
if(OUT){ const dir=path.dirname(path.resolve(OUT));
  if(!fs.existsSync(dir)) throw new Error("--out 目录不存在: "+dir); }
if(HAS("--jobs")){
  const {spawn}=require("child_process");
  const J=parseInt(arg("--jobs","8"),10);
  const queue=tapeNames.slice(), results={}, errs=[]; let alive=0, done=0;
  const ws=OUT?fs.createWriteStream(OUT):null;
  const put=(l)=>{ if(ws) ws.write(l+"\n"); else process.stdout.write(l+"\n"); };
  put(JSON.stringify({t:"meta",schema:"dd2-bit5-gate/v1",
    budgetRule:"min(带长,"+BUDGET+")；三条发表带按 P5b89 发布帧数",witness:WITNESS,
    bands:tapeNames.length,sites:Object.keys(SITE).sort().map((k)=>k+"="+hex5(SITE[k])).join(","),
    callers80ad:CALLERS}));
  const finish=()=>{ if(done===tapeNames.length&&!queue.length){
      for(const nm of Object.keys(results).sort()) put(results[nm]);
      if(errs.length) put(JSON.stringify({t:"err",errs:errs.sort()}));
      if(ws) ws.end(); } };
  const launch=()=>{ while(alive<J&&queue.length){ const nm=queue.shift(); alive++;
      const p=spawn(process.execPath,[__filename,"--tape",nm],{stdio:["ignore","pipe","inherit"]});
      let buf=""; p.stdout.on("data",(d)=>{ buf+=d; });
      p.on("close",(rc)=>{ alive--; done++;
        if(rc!==0) errs.push(nm+":rc="+rc); else results[nm]=buf.trim();
        process.stderr.write("["+done+"/"+tapeNames.length+"] "+nm+(rc!==0?" 失败":"")+"\n");
        launch(); finish(); }); } };
  process.stderr.write("带数="+tapeNames.length+" 并发="+J+"\n");
  launch();
}else{
  for(const nm of tapeNames){ const line=JSON.stringify(runBand(nm));
    if(OUT) fs.appendFileSync(OUT,line+"\n"); else process.stdout.write(line+"\n"); }
}
