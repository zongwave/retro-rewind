"use strict";
/* P5b90 观测带地图（纯取证·不判定：零规则落地——不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 * implementations/rust/** 零改动、golden／idiom／契约／已发表 tools／evidence 一字未动、
 * sabotage 区零改动零 stage）。
 *
 * 这批只做一件事：把 tapes/ 里每条回放带都在**同一组玩法条件**上扫一遍，出一张「条件 ↔ 带」覆盖表，
 * 让后面每一批能指名道姓地挑带，而不是继续在「本带没样本」上打转。条件＝已发表批次反复登记为
 * 「带内零样本／需要新带」的那几条：
 *   B5     扫描门 `$003C,x` 的 **bit5** 正反对照（P5b10／P5b12／P5b69／P5b76 四批遗留）
 *   L2S    θ 装载站 `ph$181bd` 是否服务**槽 2..6**（P5b89：三带可归因到装载站的 K 只落槽 0）
 *   K2S    运动内核在**槽 2..6** 是否有 d>0 的入口
 *   E2H    `$E2,x` 高四位的读者与取值域（P5b85 静态 13 站；P5b89 电池登记「高四位无证人」）
 *   A84    `anim_tag_848d` 在哪条带上可达（P5b66 开放项：需要一条能真正走到它的带）
 *   DSLOT  距离族 `$0316..$031C` 的**写槽域**（P5b88 只采了 `$0316`＝槽 0 一格）
 *   THL    θ 族 `$030F..$0315` 的写手族别（ang／obj／整页填充）× 落点（P5b87：cell≠槽）
 *   KDOM   内核入口的槽域与 d>0 槽域（P5b72 量过索引域，本图按带重量并与装载侧并列）
 *
 * ★五条口径，都是已发表批次踩过的坑：
 *  ① **逻辑址不区分 bank 拷贝**（P5b12⑤「同名异体 ph$100b7 虚高 +2133」／P5b79④「全 PRG 16 份副本」）。
 *     做法：以 8 字节 ROM 图＋首指令字节为签名，把 `cpu.compiled` 里每个址**只挂一次**，
 *     归属＝同签名静态站里地址最小者（自己就是静态站则归自己），归到别人名下的 phys 单列 `copies`。
 *     ⇒ 既不会把同一条指令计两次（两个静态站字节全同时尤其容易），也不会因为只挂本体而把
 *       有样本的带读成零样本。字节全同＝签名原理上不可分，这里如实登记，不做推断。
 *  ② 内核入口口径＝`cpu.compiled[ph]` 被派发（P5b12①：`onEnd` 只是「声称」，差 3 例＝NMI 抢占）；
 *     另挂静态枚举的全部 `jsr $9e38` **返回址**当第二通道，与入口计数互校。
 *  ③ 读侧两条通道互校：站点派发口径（逐站钩）⇄ 总线 `bus.read`＋形态反解。总线侧按形态分四档
 *     （纯读／RMW／写指令的读相位／其它），互校只在**纯读档**上做；`na`（反解不出）单列不为零即挂旗。
 *  ④ 「站没编进 compiled」≠「站执行 0 次」：静态站分两栏记账，不许静默当零样本
 *     （P5b12③「拿必然为空的挂点当证人」）——
 *       `folded`＝本站签名字节全同于更小的址，phys 计数已并到那个站名下（计数不丢，只是不单列）；
 *       `nocand`＝本站是归属者但 `cpu.compiled` 里一个候选址都没有＝这条带从没编到它。
 *  ⑤ pokes 走 `m[a]=v` 不经 `bus.write` ⇒ 种植写入天然不进 [W]（同 P5b83）；带里的 `frames2`
 *     只登记笔数**不喂**（P5c15 口径：没有工具声明过它就是端口 2 的按键流，擅自喂＝替磁带发明语义）。
 *
 * 预算：每条带跑 min(带长,12000) 帧；三条已发表带按 P5b89 的发布帧数跑（advL4 11200／
 * play_l12 13200／2p 11000），使内核／装载计数能与发表数逐数对账（`--frames` 可临时压短，会写进输出）。
 * 窗口自检：条件首次出现帧落在窗口最后 10% ⇒ 该带该条断言标 TAIL，不许当「已覆盖」用。
 * 输出：stdout 一行一带的 JSON（键序固定＝逐字节可复现）；计时只走 stderr。
 * 用法: node tools/p90_band_map.js --tape tape_play1[,tape_bot9,...] [--frames N] [--out f]
 *       node tools/p90_band_map.js --all --jobs 8 [--budget 12000] --out /tmp/p90/raw.jsonl
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const BUDGET=parseInt(arg("--budget","12000"),10);
const FR=HAS("--frames")?parseInt(arg("--frames","0"),10):null;
const WITNESS={tape_advL4:11200,tape_play_l12:13200,tape_2p:11000};   // P5b89 发布帧数
const WITNESS_K={tape_advL4:[4990,1935],tape_play_l12:[6808,1454],tape_2p:[9810,1030]};
const tapeNames=HAS("--all")
  ? fs.readdirSync(path.join(W,"tapes")).filter((f)=>/^tape_.*\.json$/.test(f)).sort().map((f)=>f.replace(/\.json$/,""))
  : arg("--tape","tape_play1").split(",").map((s)=>s.trim()).filter(Boolean);
/* ── 静态名册：挂点全部现算，不手抄已发表表 ───────────────────────────────── */
const PUREREAD=new Set(["lda","ldx","ldy","cmp","bit","sbc","adc","and","ora","eor"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
const ANYM=new Set(Object.keys(SS.CAND).filter((k)=>SS.CAND[k]&&SS.CAND[k].mn)
  .map((k)=>SS.CAND[k].mn.toLowerCase()));   /* ★SS.CAND 里是"STA"这种大写，反解比的是小写 */
const IDXM=new Set(["z","X","Y","a","A","B"]);   // 标量与两种变址；间址 I/J 不在读侧名册内
const baseOf=(d)=>((d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp);
/* 名册口径：**只在 idiom 已证例程的 spans 内**按 span 起点线性反汇编取站，
 * 不在全 PRG 上逐字节盲扫（盲扫会把数据段与指令中段字节解成假的读站）。
 * 同一 phys 落在多个重叠 span 里只按第一个见到它的例程解一次。 */
function sitesOf(base){ const out=new Map();
  for(const r of SS.routines) for(const [lo,hi] of r.spans)
    for(let ip=Math.max(lo,0);ip<Math.min(hi,P.length-4);){ const d=SS.dec(ip);
      if(!d||!d.mn||d.mn==="?"){ ip++; continue; }
      if((PUREREAD.has(d.mn)||RMW.has(d.mn))&&IDXM.has(d.md)&&baseOf(d)===base&&!out.has(ip))
        out.set(ip,{ip,md:d.md,mn:d.mn,txt:d.text,routine:r.name});
      ip+=(d.len||1); }
  return [...out.keys()].sort((a,b)=>a-b); }
const META=new Map();
for(const [base,mds] of [[0x003c,null],[0x00e2,null]]) for(const ip of sitesOf(base)){
  const d=SS.dec(ip); META.set(ip,{md:d.md,mn:d.mn,txt:d.text,routine:SS.routineAt(ip)}); }
if(!META.has(0x0805a)) throw new Error("扫描门读站 ph$0805a 不在 $003c 读侧名册内");
const RING=0x0805a;                 // slot_scan_8058：lda $003c,Y（扫描门读站）
const LOAD=0x181bd;                 // typepos_table_81b7：sta $030f,X（θ 装载站）
const KER=SS.MOTION_KERNEL;         // 运动内核 $9E38 入口
const A84=(SS.routineByName.get("anim_tag_848d")||{spans:[]}).spans[0][0];
if(SS.dec(LOAD).text!=="sta $030f,X") throw new Error("装载站字节自检失败");
if(SS.dec(RING).text!=="lda $003c,Y") throw new Error("门读站字节自检失败");
if(SS.dec(KER).text!=="ldy $19") throw new Error("内核入口字节自检失败");
const JSRK=[]; for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip);
  if(d&&d.mn==="jsr"&&d.abs===KER) JSRK.push(ip); }
/* ── 单带采集 ─────────────────────────────────────────────────────────────── */
function runBand(name){
  const tapePath=path.join(W,"tapes/"+name+".json");
  const sha=crypto.createHash("sha256").update(fs.readFileSync(tapePath)).digest("hex");
  const doc=JSON.parse(fs.readFileSync(tapePath,"utf8"));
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
  const m=ours.bus.mem,cpu=ours.cpu,bus=ours.bus;
  /* ① 静态站名册＋签名归属（一个 phys 只归一个站、只挂一次）*/
  const SITES=[];   // {ip,kind,md,mn}
  for(const ip of sitesOf(0x003c)){ const d=SS.dec(ip);
    SITES.push({ip,kind:"gate",md:d.md,mn:d.mn,base:baseOf(d)}); }
  for(const ip of sitesOf(0x00e2)){ const d=SS.dec(ip);
    SITES.push({ip,kind:"e2",md:d.md,mn:d.mn,base:baseOf(d)}); }
  SITES.push({ip:KER,kind:"ker",mn:SS.dec(KER).mn});
  SITES.push({ip:LOAD,kind:"load",mn:SS.dec(LOAD).mn});
  SITES.push({ip:A84,kind:"a84",mn:(SS.dec(A84)||{}).mn});
  const byIp=new Map(SITES.map((s)=>[s.ip,s]));
  const sigOf=(ip)=>{ const d=SS.dec(ip); if(!d) return null;
    const parts=[]; for(let i=0;i<8;i++) parts.push(P[ip+i]);
    return parts.join(",")+"|"+d.bytes; };
  const siteOfSig=new Map();
  for(const s of SITES.slice().sort((a,b)=>a.ip-b.ip)){ const sg=sigOf(s.ip);
    if(sg&&!siteOfSig.has(sg)) siteOfSig.set(sg,s.ip); }
  const gate={},e2={},K={n:0,own:0,slot:{},dpos:{},th:{},ph:{}},L={n:0,own:0,slot:{},y:{},ph:{}},
        JSR={n:0,site:{},ph:{},unhooked:[]},A84c={n:0,own:0,ph:{}};
  const first={}, folded=[], nocand=[];
  const objOf=(s)=>{ const key=hex5(s.ip);
    if(s.kind==="gate"){ const o=gate[key]||(gate[key]={n:0,own:0,bit7:{0:0,1:0},bit5:{0:0,1:0},
      slot:{},b5s:{},mn:s.mn,ph:{},copies:[]}); return o; }
    if(s.kind==="e2"){ const o=e2[key]||(e2[key]={n:0,own:0,hi:{},mn:s.mn,ph:{},copies:[]}); return o; }
    if(s.kind==="ker") return K; if(s.kind==="load") return L; return A84c; };
  const bump=(o,k,own)=>{ o.n++; o.ph[hex5(k)]=(o.ph[hex5(k)]||0)+1; o.idx0=o.idx0||0;
    if(own) o.own=(o.own||0)+1; else { o.copies=o.copies||[]; if(!o.copies.includes(hex5(k))) o.copies.push(hex5(k)); } };
  /* 站点侧取值：**按指令自己的寻址形态算有效址**，不按 "槽号=寄存器&7" 猜
   * （`lda $003c,Y` 的 Y 到 8 以上读的是 $44…，掩成 &7 会读错字节）。
   * 槽号标签只在 ea−base 落在 0..6 时给 "s0..s6"，否则记 "sx"（数组外／越界，如实登记）。 */
  const eaOfSite=(s)=>{ const r=(s.md==="A"||s.md==="X")?cpu.x:cpu.y;
    if(s.md==="z"||s.md==="a") return s.base;
    if(s.md==="X") return (s.base+r)&0xff;
    if(s.md==="Y") return (s.base+r)&0xff;
    if(s.md==="A") return (s.base+r)&0xffff;
    if(s.md==="B") return (s.base+r)&0xffff;
    return null; };
  const onFire=(s,k)=>{ const o=objOf(s);
    if(s.kind==="gate"||s.kind==="e2"){ const ea=eaOfSite(s), off=ea===null?null:ea-s.base;
      const slot=(off!==null&&off>=0&&off<=6)?("s"+off):"sx";
      const v=m[ea===null?s.base:ea];
      bump(o,k,k===s.ip);
      /* 变址读可以指到数组外（`lda $3c,X` 的 X=0x80 读 $bc）：那种读**不进** bit5／bit7／高四位
       * 统计，只记 `oob`。否则"某个读者见过 bit5=1"可能是数组外的字节在替数组说话。 */
      if(slot==="sx"){ o.oob=(o.oob||0)+1; }
      else if(s.kind==="gate"){ o.bit7[(v>>7)&1]++; o.bit5[(v>>5)&1]++;
        o.slot[slot]=(o.slot[slot]||0)+1;
        if((v>>5)&1) o.b5s[slot]=(o.b5s[slot]||0)+1; }
      else { const h="h"+(((v>>4)&0x0f).toString(16)); o.hi[h]=(o.hi[h]||0)+1; }
      if(s.md==="X"||s.md==="Y"){ o.zp=(o.zp||0)+1; if((s.md==="X"?cpu.x:cpu.y)===0) o.idx0++; } }
    else if(s.kind==="ker"){ const st=m[0x19]; bump(o,k,k===s.ip);
      K.slot["s"+st]=(K.slot["s"+st]||0)+1;
      if(m[0x0316+(st&7)]>0) K.dpos["s"+st]=(K.dpos["s"+st]||0)+1;
      const ts="$"+m[0x030f+(st&7)].toString(16).padStart(2,"0"); K.th[ts]=(K.th[ts]||0)+1;
      if(first.K===undefined) first.K=frame; }
    else if(s.kind==="load"){ bump(o,k,k===s.ip); L.slot["s"+cpu.x]=(L.slot["s"+cpu.x]||0)+1;
      L.y["y"+cpu.x]=(L.y["y"+cpu.x]||0)+1;
      if(first.L===undefined) first.L=frame; }
    else { bump(o,k,k===s.ip); if(first.A84===undefined) first.A84=frame; } };
  /* ★第二通道＝**直挂**在 27 条静态 `jsr $9e38` 的**返回址**上（不过签名归属）。
   * 上一版把返回址也塞进签名归属名册，于是任何字节图相同的址都会被算成一次 JSR 返回：
   * 两跑读数里 tape_fuzz 多 24、tape_fuzz_long 多 195，正是这个机制造的（同号异体顶名记账），
   * 不是真的多出 219 次返回。直挂之后这条通道只回答一件事：**这条 JSR 返回执行了几次**。 */
  const RT=JSRK.map((ip)=>ip+3), RTSET=new Set(RT);
  const both=RT.filter((ip)=>SITES.some((x)=>x.ip===ip));
  if(both.length) throw new Error("JSR 返回址与其它站点双身份: "+both.map(hex5).join(","));
  const hookedByOwner=new Map();
  for(const ks of Object.keys(cpu.compiled)){ const k=Number(ks);
    if(k<0||k+8>P.length) continue;
    const sg=sigOf(k); if(!sg) continue;
    const owner=siteOfSig.get(sg); if(owner===undefined) continue;
    const s=byIp.get(owner);
    const orig=cpu.compiled[k];
    cpu.compiled[k]=(c)=>{ onFire(s,k); return orig(c); };
    if(!hookedByOwner.has(owner)) hookedByOwner.set(owner,[]);
    hookedByOwner.get(owner).push(k); }
  for(const rt of RT){ if(!Object.prototype.hasOwnProperty.call(cpu.compiled,rt)){
      JSR.unhooked.push(hex5(rt)); continue; }
    const orig=cpu.compiled[rt], from=JSRK[RT.indexOf(rt)];
    cpu.compiled[rt]=(c)=>{ JSR.n++; JSR.site[hex5(from)]=(JSR.site[hex5(from)]||0)+1;
      JSR.ph[hex5(rt)]=(JSR.ph[hex5(rt)]||0)+1; return orig(c); }; }
  for(const s of SITES){ const got=hookedByOwner.get(s.ip)||[], sg=sigOf(s.ip);
    if(siteOfSig.get(sg)!==s.ip) folded.push(hex5(s.ip)+"@"+s.kind+"→"+hex5(siteOfSig.get(sg)));
    else if(!got.length) nocand.push(hex5(s.ip)+"@"+s.kind); }   // 归属者却零候选址＝带内没编到
  /* ② 读侧·总线反解口径（与站点口径互校）*/
  const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
    if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
    if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
    if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
  const resolveAt=(ph,addr,x,y,allow)=>{ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0)continue;
      const d=SS.dec(ip); if(!d||d.len!==l||!allow.has(d.mn))continue;
      const ea=eaOf(d,x,y); if(ea===null||ea===undefined||ea!==addr)continue;
      return {ip,txt:d.txt||d.text,mn:d.mn,base:(d.md==="A"||d.md==="B")?d.abs:d.zp}; }
    return null; };
  /* 读侧分档口径。预筛只是地址区间（`lda $e2,X` 的 X 能指到区间外，反过来也会让与本批无关的读
   * 恰好落进区间），归属看**反解**，两趟：
   *   ① 有效址命中（ea===addr）→ 按助记符分 pure／rmw／wphase／other；
   *   ② **基址多读**（base===addr 且形态是 zp,X／zp,Y）→ `base` 档。
   * ★② 不是异常，是本核的 zp 变址读模型：`lda $3c,X` 在总线上留**两笔**读（先 $3c 一笔、再
   *   $3c+X 一笔）。实测（tools/p90_band_map.js 的 --probe 档可复算）：ph$0a2ab 带内 x 恒 4，
   *   345 次执行 → 345 笔 ea 读＋345 笔基址读；ph$08071 的 x 有 115 次为 0 → x=0 时基址读与
   *   ea 读同址，两笔都算 ea 命中。⇒ **总线读笔数 ≠ 执行次数**，互校必须按形态折算。
   *   这条只对本核成立，不等于真 6502 的 zp,X 假读行为（真机假读在未屏蔽址，不是基址）。
   * 每档再分名册内外：`site`／`baseSite`＝反解到本批名册内的站（与站点派发口径逐站互校的那条腿），
   * `offRoster`＝反解成功但在名册外，`unres`＋`unresAt`＝两趟都反解不出，按读时刻 pc 记账。 */
  const mkRd=()=>({site:{},baseSite:{},pure:0,rmw:0,wphase:0,other:0,base:0,
                   offRoster:{},unres:0,unresAt:{}});
  const rdGate=mkRd(),rdE2=mkRd();
  const WM=new Set(["sta","stx","sty","inc","dec"]);
  const PRM=new Set([...PUREREAD,...RMW,...WM]);
  const ZPIDX=new Set(["X","Y"]);
  const RSET=new Set(SITES.filter((x)=>x.kind==="gate"||x.kind==="e2").map((x)=>x.ip));
  const resolveBaseAt=(ph,addr,x,y)=>{ for(let l=1;l<=3;l++){ const ip=ph-l; if(ip<0)continue;
      const d=SS.dec(ip); if(!d||d.len!==l||!PRM.has(d.mn)||!ZPIDX.has(d.md))continue;
      const base=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
      if(base===addr) return {ip,mn:d.mn,md:d.md}; }
    return null; };
  const orr=bus.read.bind(bus);
  bus.read=function(addr,cv){ const v=orr(addr,cv);
    if((addr>=0x003c&&addr<=0x0042)||(addr>=0x00e2&&addr<=0x00ea)){
      const ph=cpu.physOf(cpu.pc), o=(addr>=0x003c&&addr<=0x0042)?rdGate:rdE2;
      const r=resolveAt(ph,addr,cpu.x,cpu.y,PRM);
      if(r){ const key=hex5(r.ip);
        if(PUREREAD.has(r.mn)) o.pure++;
        else if(RMW.has(r.mn)) o.rmw++;
        else if(WM.has(r.mn)) o.wphase++;
        else { o.other++; o.offRoster["mn#"+r.mn]=(o.offRoster["mn#"+r.mn]||0)+1; }
        if(RSET.has(r.ip)) o.site[key]=(o.site[key]||0)+1;
        else o.offRoster[key+"#"+r.mn]=(o.offRoster[key+"#"+r.mn]||0)+1;
        return v; }
      const rb=resolveBaseAt(ph,addr,cpu.x,cpu.y);
      if(rb){ o.base++; const key=hex5(rb.ip);
        if(RSET.has(rb.ip)) o.baseSite[key]=(o.baseSite[key]||0)+1;
        else o.offRoster[key+"#"+rb.mn+"(base)"]=(o.offRoster[key+"#"+rb.mn+"(base)"]||0)+1;
        return v; }
      o.unres++; const k=hex5(ph); o.unresAt[k]=(o.unresAt[k]||0)+1; }
    return v; };
  /* ③ 写侧（总线口径）：θ 族＋距离族，逐笔按 (ip,base,ix) 记账 */
  const WRM=new Set(["sta","stx","sty","inc","dec"]);
  const th={n:0,na:0,cell:{},leg:{},ip:{},sw:{}},dist={n:0,na:0,cell:{},base:{},ip:{},nz:{}};
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if((addr>=0x030f&&addr<=0x0315)||(addr>=0x0316&&addr<=0x031c)){
      const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y,WRM);
      const isT=addr<=0x0315, o=isT?th:dist;
      o.n++;
      if(!r){ o.na++; return ow(addr,value); }
      const key=hex5(r.ip), ix=addr-r.base;
      o.cell["$"+addr.toString(16)]=(o.cell["$"+addr.toString(16)]||0)+1;
      o.ip[key]=(o.ip[key]||0)+1;
      if(isT){ const leg=(r.base===0x030f?"ang":r.base===0x0311?"obj":"b$"+r.base.toString(16))+"|ix"+ix;
        o.leg[leg]=(o.leg[leg]||0)+1;
        /* θ 族里槽 2..6 的单元（$0311..$0315）单独按 (单元,写手站) 记账：装载站 ph$181bd 只服务
         * 槽 0/1（全库 L2S 0/33），那槽 2..6 的 θ 究竟由谁写要靠这一栏回答，
         * 不能停在「装载站没有样本」。 */
        if(addr>=0x0311&&addr<=0x0315){ const ck="$"+addr.toString(16), sw=o.sw[ck]||(o.sw[ck]={});
          sw[key]=(sw[key]||0)+1; } }
      else { const bk="b$"+r.base.toString(16)+"|ix"+ix; o.base[bk]=(o.base[bk]||0)+1;
        if(value>0) o.nz["ix"+ix]=(o.nz["ix"+ix]||0)+1; } }
    return ow(addr,value); };
  /* ④ 主循环：口径同 P5b83（frames→端口 1；pokes 直写 RAM；frames2 不喂）*/
  let frame=0; const t0=Date.now();
  for(;frame<budget;frame++){
    if(frame<doc.frames.length) ours.bus.setButtons(1,doc.frames[frame]|0);
    const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
    ours.frame(); }
  process.stderr.write(name+" "+budget+" 帧 "+((Date.now()-t0)/1000).toFixed(1)+"s\n");
  /* ⑤ 条件判定（原始计数→条件；判据侧还会独立重算一次）*/
  const srt=(o)=>Object.keys(o).sort().map((k)=>k+"x"+o[k]).join(",");
  const g=gate[hex5(RING)]||{n:0,bit5:{0:0,1:0},bit7:{0:0,1:0},slot:{}};
  const tail=budget-Math.floor(budget*0.1);
  const cond={};
  const b5else=Object.keys(gate).sort().filter((k)=>gate[k].bit5[1]>0)
    .map((k)=>k+":"+gate[k].bit5[1]).join(",");
  cond.B5_ring_bit5=g.bit5[1]>0?"present@"+g.bit5[1]:(b5else?"absent_ring_other@"+b5else:"absent");
  cond.B5_ring_bit7_clear=g.bit7[0]>0?"present@"+g.bit7[0]:"absent";
  const ls=Object.keys(L.slot).sort().filter((k)=>+k.slice(1)>=2);
  cond.L2S_loader_slot2plus=ls.length?"present@"+ls.map((k)=>k+"x"+L.slot[k]).join(","):"absent";
  const ks=Object.keys(K.dpos).sort().filter((k)=>+k.slice(1)>=2);
  cond.K2S_kernel_dpos_slot2plus=ks.length?"present@"+ks.map((k)=>k+"x"+K.dpos[k]).join(","):"absent";
  const hi=Object.keys(e2).sort().filter((k)=>e2[k].n>0&&Object.keys(e2[k].hi).some((h)=>h!=="h0"))
    .map((k)=>k+"["+Object.keys(e2[k].hi).sort().join("")+"]").join(",");
  cond.E2H_high_nibble=hi?"present@"+hi:"absent";
  cond.E2H_readers_executed=srt(Object.fromEntries(Object.keys(e2).sort()
    .filter((k)=>e2[k].n>0).map((k)=>[k,e2[k].n])))||"absent";
  cond.A84_anim_tag=A84c.n?(first.A84>=tail?"TAIL@"+first.A84+"("+A84c.n+")"
    :"present@"+first.A84+"("+A84c.n+")"):"absent";
  cond.DSLOT_dist_write_slot1plus=(()=>{ const d=Object.keys(dist.base).sort()
      .filter((k)=>{ const mm=/ix([0-9]+)$/.exec(k); return mm&&+mm[1]>=1&&+mm[1]<=6&&k.startsWith("b$316"); });
    return d.length?"present@"+d.map((k)=>k+"x"+dist.base[k]).join(","):"absent"; })();
  cond.THL_theta_legs=srt(th.leg)||"absent";
  const swk=Object.keys(th.sw).sort();
  cond.THL_slot2plus_writers=swk.length?"present@"+swk.map((ck)=>ck+"x"+Object.values(th.sw[ck])
    .reduce((a,b)=>a+b,0)+"笔"+Object.keys(th.sw[ck]).length+"站").join(","):"absent";
  cond.K_slot_domain=srt(K.slot)||"absent";
  cond.K_dpos_domain=srt(K.dpos)||"absent";
  cond.K_theta_domain=srt(K.th)||"absent";
  cond.JSR_vs_kernel=JSR.n===K.n?"equal@"+K.n:"delta="+(JSR.n-K.n)+"(jsr "+JSR.n+" vs K "+K.n+")";
  const strip=(o)=>{ if(Array.isArray(o)) return o.map(strip);
    if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort()) r[k]=strip(o[k]); return r; }
    return o; };
  return {t:"band",tape:name,srcSha256:sha,framesFull:full,budget,
    budgetRule:FR!==null?"--frames":(WITNESS[name]!==undefined?"witness":"min(带长,budget)"),
    witness:Object.keys(WITNESS).includes(name),
    src:{pokes:(doc.pokes||[]).length,frames2:(doc.frames2||[]).length,
      resets:Array.isArray(doc.resets)?doc.resets.length:(doc.resets?1:0),
      softlockAt:doc.softlockAt===undefined?null:doc.softlockAt},
    roster:{gate3c:sitesOf(0x003c).length,e2:sitesOf(0x00e2).length,jsr:JSRK.length,
      sites:SITES.length,hooked:[...hookedByOwner.values()].reduce((a,b)=>a+b.length,0)},
    rdGate:strip(rdGate),rdE2:strip(rdE2),cond:strip(cond),
    gate:strip(gate),e2:strip(e2),th:strip(th),dist:strip(dist),
    K:strip(K),L:strip(L),JSR:strip(JSR),A84:strip(A84c),
    first:strip(first),
    folded:folded.sort(),nocand:nocand.sort()};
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
  put(JSON.stringify({t:"meta",schema:"dd2-band-map/v1",
    budgetRule:"min(带长,"+BUDGET+")；三条发表带按 P5b89 发布帧数",witness:WITNESS,
    bands:tapeNames.length}));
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
