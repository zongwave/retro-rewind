"use strict";
/* P5b45 表索引 $0434/$0435 的写入谱系与值域（纯取证，零规则落地：不命名 R-MOVE-2、候选派发模型措辞不动、
 * 不接 Game::tick()、Rust 领域 crate 零改动、golden／idiom／契约／通道四件一字未动；不动任何已发表工具）。
 *
 * 本批答的问题（P5b43 留下的开放项）：R1 的判定输入 $0034 bit4 有两个候选来源，P5b43 只关掉了其中一个
 * （自置支 ph$1949d 从未执行），另一个是 `ph$1f444 ora $f47d,X` 里 `X=$0434`。要回答的不是"本带 X 是不是 0"，
 * 而是 **$0434 能被谁写成什么值**——这是与带无关的静态问题，加上"本带真写过什么"的动态一半。
 *   [S1] 写站**完整形态**名册（含 abs 形式的 INC/DEC 与 STX/STY 等，见口径①），逐站给例程归属＋对齐证明
 *   [S2] 与已发表 `decayreach_static.census()` 的**逐地址差集**（★本批的口径级发现，见结论段）
 *   [S3] `$f47d` 表：极大长度定界（不是"读满 32 字节"）＋逐槽值＋哪些槽含 bit4
 *   [S4] 钳位门声明的静态核对（inc 站之前必须有 `cpx #$2/bcs`，dec 站之前必须有 `beq`；声明漂移即抛）
 *   [D1] 逐笔写入史（帧／写手／写前写后值／间址标记）＋写手必须落在 [S1] 名册内
 *   [D2] 值域恒等：带内每次写入后的值必须落在 [0,2]
 *   [D3] **读表时刻**证人：ph$1f43d `ldx $0434`／ph$1f444 `ora $f47d,X` 执行当下的 X、表字节、$34 写后值
 *   [D4] 钳位支走向计数 ＋「inc/dec 站点写入笔数 ≤ 对应门的放行次数」包含关系
 *
 * 已知口径（沿用已发表结论，不重做）：
 *   ① 写形态必须穷举：`decayreach_static` 的 F 表缺 abs 形式的 INC($ee)/DEC($ce)/LSR($4e)/ROL($2e)/ROR($6e)、
 *      zp 形式的 INC($e6)/DEC($c6)/LSR($46)/ROL($26)/ROR($66) 与 STX/STY 的 abs/zp 形式($8e/$86/$8c/$84)。
 *      ★本批实测后果：`census($0434)` 只报 1 站，完整形态名册报 3 站——差的正是 `ph$1f4e6 inc $0434`
 *      与 `ph$1f4f9 dec $0434`。P5b43 的 C8 钉值（census 口径）因此**不完整**，登记为开放项，本批不改已发表工具。
 *   ② `cpu.pc` 是逻辑 PC，`cpu.compiled[]`／`SS.dec()` 走物理址；表字节走 `cpu.physOf` 当下的 ROM 镜像。
 *   ③ 静态清单≠运行清单：名册给"谁有资格写"，只有动态层能答"谁真写了"。
 *   ④ 表定界不可靠时不得臆测值域：可信上界＝min(基址所在 span 末, 基址之后第一条已证例程入口)。
 *
 * 用法：node tools/idx434_forensics.js --tape tape_long --frames 6000 [--dump-pin] [--mv-*]
 *   --mv-censusonly 名册换成已发表 census 口径（验"完整形态"这条腿真有牙）
 *   --mv-noroster   摘「写手必须在名册内」判据 ／ --mv-nowatch 摘逐笔写入史
 *   --mv-novalue    摘值域判据 ／ --mv-valoff 值域上界 2 改 255
 *   --mv-lateidx    读表证人的索引取样时刻从「决策当下」搬到「运行末」（★应能被抓：读表时刻证人≠事后读数）
 *   --mv-clampoff   钳位声明核对改成只看 opcode（首版那种弱核对）
 *   --mv-dironly    走向计数把 fall 也记成 taken（★C6 的包含关系必须因此变红＝这条腿有牙）
 *   --mv-valoff     值域上界 2 改成 255（放宽判据，只登记）
 *   --mv-vcorrupt   记录仪把写入值或上 0x80（只脏读数不脏机器：★C4 必须变红＝值域判据有牙）
 *   --mv-badopcode  从差集 opcode 登记表里删掉 INC abs 一项（★C1/C2 必须变红）
 *   --mv-badclamp   把钳位比较的期望立即数写成 #$3（★C1 必须变红＝S4 核对有牙）
 *   --mv-badvalue   把取值来源声明里的常量整体上移（★C9 必须变红＝S6 逐站核对有牙）
 *   --mv-tbl32      表定界改成「读满 32 字节」（★C8 必须变红＝可信长度这条腿有牙；越界读到的代码字节会带进 bit4）
 * ★开关勘正记录：本工具首版有 --mv-xlate（"决策之后再取一次 X"）。`ora $f47d,X` 不改 X ⇒
 *   事后取的 X 恒等于决策当下，这个开关与基线逐字节相同＝构造性空变异，指向的东西根本不存在。
 *   已删除，换成 --mv-lateidx（换的是**取样时刻**而不是"同一时刻再读一次"），见证据文 §6。
 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const MV=(n)=>argv.includes(n);
const N=parseInt(arg("--frames","6000"),10);
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const DR=require("./decayreach_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus, P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const srt=(o)=>JSON.stringify(Object.keys(o).sort().reduce((k,v)=>{k[v]=o[v];return k;},{}));
const A={a432:0x0432,a433:0x0433,a434:0x0434,a435:0x0435};
const KEYS=[A.a432,A.a433,A.a434,A.a435];
const ORA=0x1f444, ORA_TBL=0xf47d, ORA_TBL_PH=0x1f47d, LDX434=0x1f43d;
/* 钳位声明（S4）：inc 站前必须是 cpx #2 + bcs（X≥2 走开），dec 站前必须是 beq（X==0 走开）*/
const CLAMPS=[
 {addr:A.a434,inc:0x1f4e6,dec:0x1f4f9,ldx:0x1f4da,ldx2:0x1f4ef,cpx:0x1f4dd,bcs:0x1f4df,beq:0x1f4f2,wrapCmp:null,wrapBr:null,sta:null,inc2:null,inc2Gate:null},
 /* inc2＝第三条 $0435 装载站 ph$1f50a：静态看它**没有**前置钳位（放行点 ph$1f503 之后直接 inc），
    其后紧跟 cmp #$3/bcc→写回 #$00 的回绕。⇒ 走到该支路时会先写出 3 再写回 0。*/
 {addr:A.a435,inc:0x1f4ba,dec:0x1f4d1,ldx:0x1f4ae,ldx2:0x1f4c7,cpx:0x1f4b1,bcs:0x1f4b3,beq:0x1f4ca,wrapCmp:0x1f510,wrapBr:0x1f512,sta:0x1f516,inc2:0x1f50a,inc2Gate:0x1f503}];
/* ── S1 写形态全表（★含 census 缺的那些，见头部口径①）────────────────────── */
const WF={0x8d:["STA","abs"],0x85:["STA","zp"],0x9d:["STA","absX"],0x95:["STA","zpX"],0x99:["STA","absY"],
  0x9c:["STY","absX"],0x94:["STY","zpX"],0x8c:["STY","abs"],0x84:["STY","zp"],
  0x9e:["STX","absX"],0x96:["STX","zpY"],0x8e:["STX","abs"],0x86:["STX","zp"],
  0x81:["STA","(zp,X)"],0x91:["STA","(zp),Y"],
  0xee:["INC","abs"],0xf6:["INC","zpX"],0xe6:["INC","zp"],0xfe:["INC","absX"],
  0xce:["DEC","abs"],0xd6:["DEC","zpX"],0xc6:["DEC","zp"],0xde:["DEC","absX"],
  0x06:["ASL","zp"],0x16:["ASL","zpX"],0x0e:["ASL","abs"],0x1e:["ASL","absX"],
  0x46:["LSR","zp"],0x56:["LSR","zpX"],0x4e:["LSR","abs"],0x5e:["LSR","absX"],
  0x26:["ROL","zp"],0x36:["ROL","zpX"],0x2e:["ROL","abs"],0x3e:["ROL","absX"],
  0x66:["ROR","zp"],0x76:["ROR","zpX"],0x6e:["ROR","abs"],0x7e:["ROR","absX"]};
const alignedOf=(r)=>{ const s=new Set(); for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi){ const d=SS.dec(p); if(!(d&&d.len>0)) break; s.add(p); p+=d.len; } } return s; };
function fullRoster(base){ const out=[];
  for(let i=0;i+2<P.length;i++){ const f=WF[P[i]]; if(!f) continue;
    const md=f[1]; const b=(md==="abs"||md==="absX"||md==="absY")?(P[i+1]|(P[i+2]<<8)):P[i+1];
    if(b!==base) continue;
    const r=SS.routineAt(i); const inP=!!r&&r.spans.some(([lo,hi])=>i>=lo&&i<hi);
    const al=inP&&alignedOf(r).has(i);
    out.push({ph:i,mn:f[0],md,routine:inP?r.name:null,inProven:inP,aligned:al,
      txt:inP&&al?SS.dec(i).text:"(不可反解/未对齐)"}); }
  return out.sort((x,y)=>x.ph-y.ph); }
const SELFERR=[];
const ROSTER={}, PROV={}, CENSUS={}, DIFF={};
for(const a of KEYS){ const fr=fullRoster(a);
  ROSTER[hex4(a)]=fr.filter((s)=>s.inProven&&s.aligned);
  PROV[hex4(a)]=fr.length-ROSTER[hex4(a)].length;
  for(const s of ROSTER[hex4(a)]) if(!/^(STA|STX|STY|INC|DEC|ASL|LSR|ROL|ROR)$/.test(s.mn))
    SELFERR.push("名册词表外 "+hex4(a)+" "+hex5(s.ph)+" "+s.mn);
  const cs=DR.census(a).filter((s)=>s.inProven&&s.aligned&&/^(STA|STX|STY|INC|DEC|ASL|LSR|ROL|ROR)$/.test(s.mn));
  CENSUS[hex4(a)]=cs;
  const cset=new Set(cs.map((s)=>s.ph));
  DIFF[hex4(a)]=ROSTER[hex4(a)].filter((s)=>!cset.has(s.ph));
  for(const s of DIFF[hex4(a)]) if(!(s.inProven&&s.aligned)) SELFERR.push("差集项未对齐 "+hex4(a)+" "+hex5(s.ph)); }
/* S5 口径缺陷的**影响范围**：把同一套完整形态表套到 P5b43 钉过的那组门控字节上，
   看差集到底波及哪些地址。★这一步是自我约束——不先说"census 漏写手所以旧结论都不算"，
   而是逐地址量出漏了多少。比较两侧同口径（已证∧对齐∧写 mnemonic）。*/
const EXTRA=[0x0034,0x0035,0x003c,0x003d,0x063f];
const EDIFF={};
for(const a of EXTRA){ const fr=fullRoster(a).filter((x)=>x.inProven&&x.aligned);
  const cs=DR.census(a).filter((x)=>x.inProven&&x.aligned&&/^(STA|STX|STY|INC|DEC|ASL|LSR|ROL|ROR)$/.test(x.mn));
  const cset=new Set(cs.map((x)=>x.ph));
  EDIFF[hex4(a)]={full:fr.length,census:cs.length,
    diff:fr.filter((x)=>!cset.has(x.ph)).map((x)=>hex5(x.ph)+" "+x.txt+" @"+x.routine)}; }
/* 差集必须逐条给出 opcode 名，否则"S1 比 census 全"这句无法核对 */
const DIFFOP={0xee:"INC abs",0xce:"DEC abs",0xe6:"INC zp",0xc6:"DEC zp",0x8e:"STX abs",0x8c:"STY abs",
  0x86:"STX zp",0x84:"STY zp",0x4e:"LSR abs",0x2e:"ROL abs",0x6e:"ROR abs",0x46:"LSR zp",0x26:"ROL zp",0x66:"ROR zp"};
if(MV("--mv-badopcode")) delete DIFFOP[0xee]; /* 变异：删掉一条 opcode 登记 ⇒ C1/C2 必须红 */
for(const k of Object.keys(DIFF)) for(const s of DIFF[k]){ const op=P[s.ph];
  if(!DIFFOP[op]) SELFERR.push("差集站 opcode 未登记 "+k+" "+hex5(s.ph)+" op="+hex2(op)); }
/* ── S3 $f47d 定界（可信上界＝基址之后第一条已证例程入口）────────────────── */
const starts=[]; for(const r of SS.routines) for(const [lo] of r.spans) starts.push(lo);
starts.sort((x,y)=>x-y);
const nextEntry=starts.find((v)=>v>ORA_TBL_PH);
const TBLLEN_RAW=nextEntry===undefined?null:(nextEntry-ORA_TBL_PH);
/* ★可信长度的口径：min(基址所在 span 末, 基址之后第一条已证例程入口)。
   值域上界（钳位声明 X≤2）要求长度至少覆盖 0..2，否则"合法索引内不含 bit4"这句话根本没有样本。*/
const CLAMPMAX=2;
const TBLLEN=MV("--mv-tbl32")?32:TBLLEN_RAW;
const TBL=[]; for(let i=0;i<(TBLLEN===null?3:TBLLEN);i++) TBL.push({x:i,b:P[ORA_TBL_PH+i],bit4:(P[ORA_TBL_PH+i]&0x10)!==0});
/* 越界后果（只登记，不当值域）：越过可信长度之后读到的是下一条例程的代码字节 */
const OOB=[]; for(let i=(TBLLEN_RAW===null?3:TBLLEN_RAW);i<(TBLLEN_RAW===null?3:TBLLEN_RAW)+12;i++)
  if((P[ORA_TBL_PH+i]&0x10)!==0) OOB.push("X="+i+"→"+hex2(P[ORA_TBL_PH+i]));
const TBL_Host=nextEntry===undefined?"?":((SS.routineAt(nextEntry)||{}).name||"?");
/* ── S4 钳位声明逐条核对（声明漂移＝抛错，不留到读数里猜）───────────────── */
function decAt(ph){ const d=SS.dec(ph); if(!d||d.len<=0) throw new Error("声明点不可反解 "+hex5(ph)); return d; }
const CMPV=MV("--mv-clampoff");
const CMPIMM=MV("--mv-badclamp")?3:2; /* 变异：期望写成 #$3 ⇒ C1 必须红 */
for(const c of CLAMPS){
  const di=decAt(c.inc), dd=decAt(c.dec);
  if(di.mn!=="inc"||dd.mn!=="dec") SELFERR.push("inc/dec 站 opcode 漂移 "+hex5(c.inc)+" "+di.mn+" / "+hex5(c.dec)+" "+dd.mn);
  const dc=decAt(c.cpx);
  if(!CMPV){ if(dc.mn!=="cpx"||dc.imm!==CMPIMM) SELFERR.push("钳位比较漂移 "+hex5(c.cpx)+" 期望 #"+hex2(CMPIMM)+" text="+dc.text);
    const db=decAt(c.bcs); if(db.mn!=="bcs") SELFERR.push("钳位分支漂移 "+hex5(c.bcs)+" mn="+db.mn);
    const dl=decAt(c.ldx); if(dl.mn!=="ldx"||dl.abs!==c.addr&&dl.zp!==c.addr) SELFERR.push("索引装载漂移 "+hex5(c.ldx)+" text="+dl.text);
    const dl2=decAt(c.ldx2); if(dl2.mn!=="ldx") SELFERR.push("索引装载2漂移 "+hex5(c.ldx2));
    const dbq=decAt(c.beq); if(dbq.mn!=="beq") SELFERR.push("dec 前置门漂移 "+hex5(c.beq)+" mn="+dbq.mn);
    if(c.wrapCmp!==null){ const dw=decAt(c.wrapCmp); if(dw.mn!=="cmp"||dw.imm!==3) SELFERR.push("回绕比较漂移 "+hex5(c.wrapCmp)+" text="+dw.text);
      const db2=decAt(c.wrapBr); if(db2.mn!=="bcc") SELFERR.push("回绕分支漂移 "+hex5(c.wrapBr)+" mn="+db2.mn);
      const ds=decAt(c.sta); if(ds.mn!=="sta") SELFERR.push("回绕清零漂移 "+hex5(c.sta)+" mn="+ds.mn); } }
  else { if(di.mn!=="inc") SELFERR.push("x"); } }
/* 回绕装载站的独立核对（放在主循环之外，避免与 --mv-clampoff 的 if/else 缠在一起）：
   站本身必须是 inc，放行门必须是 beq，并且"站前没有前置钳位"这条**声明**本身要被核对。*/
for(const c of CLAMPS){ if(CMPV||c.inc2===null) continue;
  const dg=decAt(c.inc2Gate); if(dg.mn!=="beq") SELFERR.push("回绕装载放行门漂移 "+hex5(c.inc2Gate)+" mn="+dg.mn);
  const di2=decAt(c.inc2); if(di2.mn!=="inc") SELFERR.push("回绕装载站 opcode 漂移 "+hex5(c.inc2)+" mn="+di2.mn);
  let saw=""; for(let q=(c.inc2Gate+dg.len);q<c.inc2;){ const dq=decAt(q);
    if(!dq||dq.len<=0){ SELFERR.push("回绕装载支路不可反解 "+hex5(q)); break; }
    if((dq.mn==="ldx"||dq.mn==="cpx")&&(dq.abs===c.addr||dq.zp===c.addr))
      SELFERR.push("回绕装载站已有前置钳位，声明需勘正 "+hex5(q)+" "+dq.text);
    saw+=dq.mn+" "; q+=dq.len; }
  c.inc2Between=saw; }

/* ── S6 每个常量装载站的取值来源声明（值域这条腿里与带无关的那一半）───────
   口径：名册穷举只回答「谁能写」，不回答「写成什么」。所以逐站声明取值来源，并逐条反汇编核对：
   生产者指令存在且立即数相符、常量落在声明值域内、生产者与装载站之间不得出现可能改写累加器的指令。
   inc/dec 站的取值由 S4 的前置门保证（≤1 才 inc、≥1 才 dec），回绕站 ph$1f50a 由紧随的 cmp #$3/bcc 归零。*/
const VSRC=[
 {addr:A.a434,station:0x1ed60,producer:0x1ed5a,mn:'lda',imm:0x00},
 {addr:A.a435,station:0x1ed47,producer:0x1ed45,mn:'lda',imm:0x01},
 {addr:A.a435,station:0x1ed68,producer:0x1ed66,mn:'lda',imm:0x01},
 {addr:A.a435,station:0x1f516,producer:0x1f514,mn:'lda',imm:0x00}];
const VSBAD=[];
const NOWRITE_A=new Set(['sta','stx','sty']);
const VIMM_BUMP=MV('--mv-badvalue')?5:0; /* 变异：把声明里的常量整体上移 ⇒ C9 必须红 */
for(const v of VSRC){ const dp=decAt(v.producer), ds=decAt(v.station);
  const wantImm=(v.imm+VIMM_BUMP)&0xff;
  if(dp.mn!==v.mn) VSBAD.push('取值来源助记符漂移 '+hex5(v.producer)+' 期望 '+v.mn+' 实得 '+dp.text);
  if(dp.imm!==wantImm) VSBAD.push('取值来源立即数漂移 '+hex5(v.producer)+' 期望 #'+hex2(wantImm)+' 实得 '+dp.text);
  if(ds.mn!=='sta') VSBAD.push('装载站 opcode 漂移 '+hex5(v.station)+' mn='+ds.mn);
  if(wantImm>CLAMPMAX) VSBAD.push('装载常量越出声明值域 '+hex5(v.producer)+' '+hex2(wantImm)+' > '+CLAMPMAX);
  v.between=[];
  for(let q=v.producer+dp.len;q<v.station;){ const dq=decAt(q);
    if(!NOWRITE_A.has(dq.mn)){ VSBAD.push('生产者与装载站之间出现可能改写累加器的指令 '+hex5(q)+' '+dq.text); break; }
    v.between.push(dq.text); q+=dq.len; } }
/* 名册里的每个直接装载站都必须有取值来源声明，反过来也是（两侧对不上就是名册或声明有一侧过期了）*/
for(const k of ['$0434','$0435']) for(const st of ROSTER[k]) if(/^(STA|STX|STY)$/.test(st.mn)
  && !VSRC.some((v)=>v.station===st.ph)) VSBAD.push('名册装载站没有取值来源声明 '+k+' '+hex5(st.ph));
for(const v of VSRC) if(!ROSTER[hex4(v.addr)].some((st)=>st.ph===v.station))
  VSBAD.push('声明的装载站不在名册内 '+hex4(v.addr)+' '+hex5(v.station));
/* 读侧消费面（只登记，不判等）：谁拿这两个字节当索引/操作数 */
const RF={0xad:"LDA abs",0xbd:"LDA absX",0xa6:"LDX zp",0xae:"LDX abs",0xbe:"LDX absY",0xac:"LDY abs",
  0xbc:"LDY absX",0xcd:"CMP abs",0xdd:"CMP absX",0x2d:"AND abs",0x1d:"ORA abs",0x0d:"ORA abs",0x6d:"ADC abs",
  0xed:"SBC abs",0x4d:"EOR abs",0x2c:"BIT abs",0xa5:"LDA zp",0x35:"AND zpX",0x25:"AND zp",0xc5:"CMP zp"};
function readRoster(base){ const out=[];
  for(let i=0;i+2<P.length;i++){ const mn=RF[P[i]]; if(!mn) continue;
    const md=mn.split(" ")[1]; const b=(md==="abs"||md==="absX"||md==="absY")?(P[i+1]|(P[i+2]<<8)):P[i+1];
    if(b!==base) continue; const r=SS.routineAt(i); out.push(hex5(i)+" "+mn+" @"+((r&&r.name)||"?")); }
  return out; }
/* ── 动态层 ── */
const WRDYN=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const IND=new Set(["J","K"]);
function resolveAt(ph,addr,x,y){ const scan=(ip)=>{ const d=SS.dec(ip); let ind=false;
    if(!d||d.len<=0||!d.mn||!WRDYN.has(d.mn)) return null; let ea=null;
    if(d.md==="z") ea=d.zp; else if(d.md==="X"||d.md==="Z") ea=(d.zp+x)&0xff;
    else if(d.md==="Y") ea=(d.zp+y)&0xff; else if(d.md==="a") ea=d.abs;
    else if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    else if(IND.has(d.md)){ const lo=m[d.zp], hi=m[(d.zp+1)&0xff]; const ptr=(lo|(hi<<8))&0xffff;
      ea=d.md==="J"?((ptr+y)&0xffff):((ptr+x)&0xffff); ind=true; }
    if(ea===null||((ea&0xffff)!==addr)) return null;
    return {ip,txt:d.text,mn:d.mn,md:d.md,ind:!!ind}; };
  for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue; const r=scan(ip); if(r) return r; }
  return null; }
const VUP=MV("--mv-valoff")?255:2;
/* 间址写手许可表：静态名册只覆盖「指令里直接出现该地址」的形态，($4),Y 这一类别名不在名册里，
   必须**逐个声明**才允许出现；出现未声明的间址写手＝红。★许可表不是判据的漏洞，是把它写成可读的清单。*/
const IND_OK={"ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":"page4_fill_shift 整页清零（P5b42 已证的别名形态）"};
const gw={},gwSite={},gwUnres={},gwOut={},vBad={},gwInd={},indBad={},indVal={},rawW={},pendIdx={};
const wlog=[]; let rmwExtra=0;
/* ★口径（本批实测）：一次 `inc $0434` 在总线上留下**两笔写**——先把读回的原值写回去，
   再写新值。所以"总线写笔数"不等于"逻辑写入次数"：拿它去和分支放行次数比会凭空多一倍。
   这里按 (帧, ic, 写手) 合并同一指令执行的多笔总线写，**取最后一笔为逻辑写入值**；
   rawW 保留原始笔数，rmwExtra 登记合并掉了多少笔——合并本身必须有读数，不能悄悄发生。*/
if(!MV("--mv-nowatch")){ const ow=bus.write.bind(bus);
  bus.write=function(addr,value){ if(KEYS.indexOf(addr)>=0){
      rawW[addr]=(rawW[addr]||0)+1;
      const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
      const ip=r?r.ip:null; const kk=(ip===null?hex5(ph):hex5(ip));
      const wk=frame+"|"+ic+"|"+hex4(addr)+"|"+kk;
      const vrec=MV("--mv-vcorrupt")?(value|0x80):value; /* 变异：只脏记录仪，不脏机器 */
      if(pendIdx[wk]!==undefined){ const rec=wlog[pendIdx[wk]]; rec.v=vrec; rec.bus++; rmwExtra++; }
      else { pendIdx[wk]=wlog.length;
        wlog.push({f:frame,ic,addr:hex4(addr),ip:kk,txt:r?r.txt:"(未反解)",
          ind:!!(r&&r.ind),unres:!r,routine:r?((SS.routineAt(ip)||{}).name||null):null,
          pre:m[addr],v:vrec,bus:1}); } }
    return ow(addr,value); }; }
let frame=0,ic=0; const oeBase=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(oeBase) oeBase(); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig) throw new Error("挂点没有编译壳 "+hex5(ph));
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; };
const exec={},dir={},rdMom=[],momBad=[];let xChg=0;
const ENTRY49F=0x1f49f;
const BRP=[0x1f49f,0x1f4a3,0x1f4b3,0x1f4df,0x1f4ca,0x1f4f2,0x1f503,0x1f512];
for(const ph of BRP){ const d=decAt(ph);
  if(ph!==ENTRY49F&&d.mn!=="beq"&&d.mn!=="bcs"&&d.mn!=="bcc") throw new Error("走向挂点不是分支 "+hex5(ph)+" mn="+d.mn);
  hook(ph,(cv,orig)=>{ bump(exec,hex5(ph)); const lpc=cv.pc; orig(cv);
    const tk=d.target&0xffff, fl=(lpc+d.len)&0xffff;
    if(ph===ENTRY49F){ orig(cv); return; }
    const k=(cv.pc===tk)?"taken":(cv.pc===fl?"fall":"OTHER:$"+cv.pc.toString(16));
    bump(dir,hex5(ph)+(MV("--mv-dironly")?" → taken":" → "+k)); }); }
const ORAPH0=cpu.physOf(ORA_TBL); /* 决策当下的 ROM 窗口映射（表基址物理址）*/
if(!(ORAPH0>=0)) throw new Error("表基址未映射 "+hex5(ORA_TBL_PH));
const STA34=0x1f447;
const ro=decAt(ORA); decAt(STA34);
let pend=null; const pendBad=[];
const LATE=MV("--mv-lateidx");
/* 挂点只**采集**（决策当下的原始现场），判等全部搬到运行后的复算趟——
   这样"取样时刻"本身可以整体搬动（--mv-lateidx），而不是在同一时刻再读一次。*/
hook(ORA,(cv,orig)=>{ bump(exec,hex5(ORA));
  const preX=cv.x, i434=m[A.a434], pre34=m[0x34];
  const phNow=cpu.physOf(ORA_TBL);
  if(phNow!==ORAPH0) throw new Error("表基址映射在带内漂移 "+hex5(ORA)+" "+ORAPH0+"→"+phNow);
  orig(cv);
  /* 机械证人：opcode 0x3d 是纯读指令 ⇒ 执行前后 X 的变化次数必须为 0。
     这条读数同时是"已删除开关 --mv-xlate 属构造性空变异"的证人（见证据文 §6）。*/
  if(cv.x!==preX) xChg++;
  const accA=(cv.a!==undefined?cv.a:cpu.a);
  rdMom.push({f:frame,ic,preX,i434,pre34,a:accA,post34:m[0x34],phT0:phNow,tbl:null});
  if(pend!==null) pendBad.push("pend 未消费就被覆盖 f"+frame);
  pend={f:frame,preX,i434,pre34,a:accA}; });
hook(STA34,(cv,orig)=>{ bump(exec,hex5(STA34)); const pre=m[0x34]; orig(cv);
  /* 写回腿：$34 的新值必须等于上一条 ora 的 A；pend 缺失＝这两条指令不再成对出现 */
  if(pend===null){ pendBad.push("sta $34 没有配对的 ora f"+frame); return; }
  if(m[0x34]!==(pend.a&0xff)) momBad.push("写回 $34 复算不符 f"+frame+" 期望 "+hex2(pend.a)+" 实得 "+hex2(m[0x34]));
  if(pre!==pend.pre34) momBad.push("两条指令之间 $34 被改写 f"+frame);
  pend=null; });
hook(LDX434,(cv,orig)=>{ bump(exec,hex5(LDX434)); const pre=m[A.a434]; orig(cv);
  if(cv.x!==pre) momBad.push("ldx 现场不符 "+hex5(LDX434)); });
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }
  ours.frame(); }
/* ── 派生计数（全部来自合并后的逻辑写入记录；总线原始笔数另记 rawW）─────── */
for(const rec of wlog){ const addr=parseInt(rec.addr.slice(1),16); /* ★rec.addr 带 "$" 前缀，parseInt 直接解析＝NaN */
  bump(gw,addr);
  bump(gwSite,rec.addr+" | "+rec.ip+" "+rec.txt+" @"+(rec.routine||"?")+(rec.ind?"[间接]":""));
  if(rec.unres){ gwUnres[addr]=(gwUnres[addr]||0)+1; continue; }
  /* 值域判据覆盖直接形态**与**间址别名，所以放在间址分支之前 */
  if((addr===A.a434||addr===A.a435)&&!(rec.v<=VUP)) bump(vBad,rec.addr+"←"+rec.ip+(rec.ind?"[间接]":"")+" 写 "+hex2(rec.v));
  if(rec.ind){ const kk=rec.ip+" "+rec.txt+" @"+(rec.routine||"?")+"[间接]";
    bump(gwInd,rec.addr+" | "+kk);
    if(!IND_OK[kk]) bump(indBad,rec.addr+" | "+kk);
    bump(indVal,rec.addr+" 写 "+hex2(rec.v)); continue; }
  if(!MV("--mv-noroster")){
    /* 名册口径可切换：完整形态（缺省）／已发表 census（--mv-censusonly，用来验这条腿真有牙）*/
    const list=(MV("--mv-censusonly")?CENSUS:ROSTER)[rec.addr];
    if(!list.some((x)=>x.ph===parseInt(rec.ip.slice(3),16))) bump(gwOut,rec.addr+"|"+rec.ip+" "+rec.txt.split(" ")[0]); } }
/* ── 读表时刻证人的复算趟：索引取"决策当下"还是"运行末"，整条腿一起搬 ──────
   首版把判等写在挂点里，于是"换个取样时刻"只能变成"同一时刻再读一次"（构造性空变异）。*/
const end434=m[A.a434];
for(const r of rdMom){ const idx=LATE?end434:r.i434; r.idx=idx;
  if(!LATE&&r.preX!==r.i434) momBad.push("X≠$0434（决策当下）f"+r.f+" X="+r.preX+" m="+hex2(r.i434));
  if(LATE&&idx!==r.preX) momBad.push("取样时刻：事后读到的索引 "+idx+" ≠ 决策当下的 X "+r.preX+" f"+r.f);
  const phT=r.phT0+idx; r.tbl=(phT>=0&&phT<P.length)?P[phT]:null;
  /* ora 只改累加器：A 必须等于 (旧 $34 ∧ $3f) | ROM[$f47d+索引]。"表项确实进了 $34"的中间证人。*/
  if(r.tbl!==null&&(((r.pre34&0x3f)|r.tbl)!==(r.a&0xff)))
    momBad.push("A 复算不符 f"+r.f+" 索引="+idx+" 期望 "+hex2((r.pre34&0x3f)|r.tbl)+" 实得 "+hex2(r.a)); }
/* ── 报告 ── */
const PIN={"tape_play1|400":{"roster":{"$0432":["ph$08a94 STA absY","ph$08a97 DEC absX","ph$08a9e STA absX","ph$08b6d DEC absX","ph$08b74 STA absX","ph$18427 DEC absX","ph$18de7 STA absX","ph$1ee59 STY abs"],"$0433":["ph$1ee3f STA abs","ph$1ee6e STY abs"],"$0434":["ph$1ed60 STA abs","ph$1f4e6 INC abs","ph$1f4f9 DEC abs"],"$0435":["ph$1ed47 STA abs","ph$1ed68 STA abs","ph$1f4ba INC abs","ph$1f4d1 DEC abs","ph$1f50a INC abs","ph$1f516 STA abs"]},"censusCnt":{"$0432":7,"$0433":1,"$0434":1,"$0435":3},"diff":{"$0432":["ph$1ee59 STY abs"],"$0433":["ph$1ee6e STY abs"],"$0434":["ph$1f4e6 INC abs","ph$1f4f9 DEC abs"],"$0435":["ph$1f4ba INC abs","ph$1f4d1 DEC abs","ph$1f50a INC abs"]},"writes":{"$0432":1,"$0433":1,"$0434":2,"$0435":3},"unres":{"$0432":0,"$0433":0,"$0434":0,"$0435":0},"out":{},"vBad":{},"ind":{"$0435 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0434 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0433 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0432 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1},"indBad":{},"indVal":{"$0435 写 0x00":1,"$0434 写 0x00":1,"$0433 写 0x00":1,"$0432 写 0x00":1},"ediff":{"$0034":{"full":18,"census":18,"diff":[]},"$0035":{"full":20,"census":20,"diff":[]},"$003c":{"full":26,"census":26,"diff":[]},"$003d":{"full":2,"census":1,"diff":["ph$19612 sty $3d @player_spawn_init_95ad"]},"$063f":{"full":15,"census":14,"diff":["ph$1f5be stx $063f @pump_park3_f5bc"]}},"dir":{"ph$1f49f":[0,0],"ph$1f4a3":[0,0],"ph$1f4b3":[0,0],"ph$1f4df":[0,0],"ph$1f4ca":[0,0],"ph$1f4f2":[0,0],"ph$1f503":[0,0],"ph$1f512":[0,0]},"mom":[0,0],"rmw":{"raw":{"$0432":1,"$0433":1,"$0434":2,"$0435":3},"extra":0},"tbl":["0x00","0x80","0xc0"],"end":{"a434":"0x00","a435":"0x01"}},"tape_long|6000":{"roster":{"$0432":["ph$08a94 STA absY","ph$08a97 DEC absX","ph$08a9e STA absX","ph$08b6d DEC absX","ph$08b74 STA absX","ph$18427 DEC absX","ph$18de7 STA absX","ph$1ee59 STY abs"],"$0433":["ph$1ee3f STA abs","ph$1ee6e STY abs"],"$0434":["ph$1ed60 STA abs","ph$1f4e6 INC abs","ph$1f4f9 DEC abs"],"$0435":["ph$1ed47 STA abs","ph$1ed68 STA abs","ph$1f4ba INC abs","ph$1f4d1 DEC abs","ph$1f50a INC abs","ph$1f516 STA abs"]},"censusCnt":{"$0432":7,"$0433":1,"$0434":1,"$0435":3},"diff":{"$0432":["ph$1ee59 STY abs"],"$0433":["ph$1ee6e STY abs"],"$0434":["ph$1f4e6 INC abs","ph$1f4f9 DEC abs"],"$0435":["ph$1f4ba INC abs","ph$1f4d1 DEC abs","ph$1f50a INC abs"]},"writes":{"$0432":2,"$0433":3,"$0434":3,"$0435":3},"unres":{"$0432":0,"$0433":0,"$0434":0,"$0435":0},"out":{},"vBad":{},"ind":{"$0435 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0434 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0433 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0432 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1},"indBad":{},"indVal":{"$0435 写 0x00":1,"$0434 写 0x00":1,"$0433 写 0x00":1,"$0432 写 0x00":1},"ediff":{"$0034":{"full":18,"census":18,"diff":[]},"$0035":{"full":20,"census":20,"diff":[]},"$003c":{"full":26,"census":26,"diff":[]},"$003d":{"full":2,"census":1,"diff":["ph$19612 sty $3d @player_spawn_init_95ad"]},"$063f":{"full":15,"census":14,"diff":["ph$1f5be stx $063f @pump_park3_f5bc"]}},"dir":{"ph$1f49f":[0,0],"ph$1f4a3":[0,106],"ph$1f4b3":[0,0],"ph$1f4df":[0,1],"ph$1f4ca":[0,0],"ph$1f4f2":[1,0],"ph$1f503":[104,0],"ph$1f512":[0,0]},"mom":[106,0],"rmw":{"raw":{"$0432":2,"$0433":3,"$0434":4,"$0435":3},"extra":1},"tbl":["0x00","0x80","0xc0"],"end":{"a434":"0x01","a435":"0x01"}},"tape_long|60000":{"roster":{"$0432":["ph$08a94 STA absY","ph$08a97 DEC absX","ph$08a9e STA absX","ph$08b6d DEC absX","ph$08b74 STA absX","ph$18427 DEC absX","ph$18de7 STA absX","ph$1ee59 STY abs"],"$0433":["ph$1ee3f STA abs","ph$1ee6e STY abs"],"$0434":["ph$1ed60 STA abs","ph$1f4e6 INC abs","ph$1f4f9 DEC abs"],"$0435":["ph$1ed47 STA abs","ph$1ed68 STA abs","ph$1f4ba INC abs","ph$1f4d1 DEC abs","ph$1f50a INC abs","ph$1f516 STA abs"]},"censusCnt":{"$0432":7,"$0433":1,"$0434":1,"$0435":3},"diff":{"$0432":["ph$1ee59 STY abs"],"$0433":["ph$1ee6e STY abs"],"$0434":["ph$1f4e6 INC abs","ph$1f4f9 DEC abs"],"$0435":["ph$1f4ba INC abs","ph$1f4d1 DEC abs","ph$1f50a INC abs"]},"writes":{"$0432":2,"$0433":3,"$0434":3,"$0435":3},"unres":{"$0432":0,"$0433":0,"$0434":0,"$0435":0},"out":{},"vBad":{},"ind":{"$0435 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0434 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0433 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0432 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1},"indBad":{},"indVal":{"$0435 写 0x00":1,"$0434 写 0x00":1,"$0433 写 0x00":1,"$0432 写 0x00":1},"ediff":{"$0034":{"full":18,"census":18,"diff":[]},"$0035":{"full":20,"census":20,"diff":[]},"$003c":{"full":26,"census":26,"diff":[]},"$003d":{"full":2,"census":1,"diff":["ph$19612 sty $3d @player_spawn_init_95ad"]},"$063f":{"full":15,"census":14,"diff":["ph$1f5be stx $063f @pump_park3_f5bc"]}},"dir":{"ph$1f49f":[0,0],"ph$1f4a3":[0,106],"ph$1f4b3":[0,0],"ph$1f4df":[0,1],"ph$1f4ca":[0,0],"ph$1f4f2":[1,0],"ph$1f503":[104,0],"ph$1f512":[0,0]},"mom":[106,0],"rmw":{"raw":{"$0432":2,"$0433":3,"$0434":4,"$0435":3},"extra":1},"tbl":["0x00","0x80","0xc0"],"end":{"a434":"0x01","a435":"0x01"}},"tape_advance_p1|12000":{"roster":{"$0432":["ph$08a94 STA absY","ph$08a97 DEC absX","ph$08a9e STA absX","ph$08b6d DEC absX","ph$08b74 STA absX","ph$18427 DEC absX","ph$18de7 STA absX","ph$1ee59 STY abs"],"$0433":["ph$1ee3f STA abs","ph$1ee6e STY abs"],"$0434":["ph$1ed60 STA abs","ph$1f4e6 INC abs","ph$1f4f9 DEC abs"],"$0435":["ph$1ed47 STA abs","ph$1ed68 STA abs","ph$1f4ba INC abs","ph$1f4d1 DEC abs","ph$1f50a INC abs","ph$1f516 STA abs"]},"censusCnt":{"$0432":7,"$0433":1,"$0434":1,"$0435":3},"diff":{"$0432":["ph$1ee59 STY abs"],"$0433":["ph$1ee6e STY abs"],"$0434":["ph$1f4e6 INC abs","ph$1f4f9 DEC abs"],"$0435":["ph$1f4ba INC abs","ph$1f4d1 DEC abs","ph$1f50a INC abs"]},"writes":{"$0432":7,"$0433":3,"$0434":2,"$0435":3},"unres":{"$0432":0,"$0433":0,"$0434":0,"$0435":0},"out":{},"vBad":{},"ind":{"$0435 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0434 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0433 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0432 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1},"indBad":{},"indVal":{"$0435 写 0x00":1,"$0434 写 0x00":1,"$0433 写 0x00":1,"$0432 写 0x00":1},"ediff":{"$0034":{"full":18,"census":18,"diff":[]},"$0035":{"full":20,"census":20,"diff":[]},"$003c":{"full":26,"census":26,"diff":[]},"$003d":{"full":2,"census":1,"diff":["ph$19612 sty $3d @player_spawn_init_95ad"]},"$063f":{"full":15,"census":14,"diff":["ph$1f5be stx $063f @pump_park3_f5bc"]}},"dir":{"ph$1f49f":[0,0],"ph$1f4a3":[288,1287],"ph$1f4b3":[0,0],"ph$1f4df":[0,0],"ph$1f4ca":[0,0],"ph$1f4f2":[0,0],"ph$1f503":[1287,0],"ph$1f512":[0,0]},"mom":[1287,0],"rmw":{"raw":{"$0432":11,"$0433":3,"$0434":2,"$0435":3},"extra":4},"tbl":["0x00","0x80","0xc0"],"end":{"a434":"0x00","a435":"0x01"}},"tape_bot9|12000":{"roster":{"$0432":["ph$08a94 STA absY","ph$08a97 DEC absX","ph$08a9e STA absX","ph$08b6d DEC absX","ph$08b74 STA absX","ph$18427 DEC absX","ph$18de7 STA absX","ph$1ee59 STY abs"],"$0433":["ph$1ee3f STA abs","ph$1ee6e STY abs"],"$0434":["ph$1ed60 STA abs","ph$1f4e6 INC abs","ph$1f4f9 DEC abs"],"$0435":["ph$1ed47 STA abs","ph$1ed68 STA abs","ph$1f4ba INC abs","ph$1f4d1 DEC abs","ph$1f50a INC abs","ph$1f516 STA abs"]},"censusCnt":{"$0432":7,"$0433":1,"$0434":1,"$0435":3},"diff":{"$0432":["ph$1ee59 STY abs"],"$0433":["ph$1ee6e STY abs"],"$0434":["ph$1f4e6 INC abs","ph$1f4f9 DEC abs"],"$0435":["ph$1f4ba INC abs","ph$1f4d1 DEC abs","ph$1f50a INC abs"]},"writes":{"$0432":2,"$0433":2,"$0434":2,"$0435":3},"unres":{"$0432":0,"$0433":0,"$0434":0,"$0435":0},"out":{},"vBad":{},"ind":{"$0435 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0434 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0433 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1,"$0432 | ph$1fd7b sta ($4),Y @page4_fill_shift[间接]":1},"indBad":{},"indVal":{"$0435 写 0x00":1,"$0434 写 0x00":1,"$0433 写 0x00":1,"$0432 写 0x00":1},"ediff":{"$0034":{"full":18,"census":18,"diff":[]},"$0035":{"full":20,"census":20,"diff":[]},"$003c":{"full":26,"census":26,"diff":[]},"$003d":{"full":2,"census":1,"diff":["ph$19612 sty $3d @player_spawn_init_95ad"]},"$063f":{"full":15,"census":14,"diff":["ph$1f5be stx $063f @pump_park3_f5bc"]}},"dir":{"ph$1f49f":[0,0],"ph$1f4a3":[0,866],"ph$1f4b3":[0,0],"ph$1f4df":[0,0],"ph$1f4ca":[0,0],"ph$1f4f2":[0,0],"ph$1f503":[866,0],"ph$1f512":[0,0]},"mom":[866,0],"rmw":{"raw":{"$0432":2,"$0433":2,"$0434":2,"$0435":3},"extra":0},"tbl":["0x00","0x80","0xc0"],"end":{"a434":"0x00","a435":"0x01"}}};
const win=TAPE+"|"+N;
const DUMP=MV("--dump-pin");
const incDec={};
for(const c of CLAMPS){ for(const [kind,ph] of [["inc",c.inc],["dec",c.dec],["inc2",c.inc2]]){ if(ph===null) continue;
  const key=hex4(c.addr)+" | "+hex5(ph)+" "; let n=0;
  for(const k of Object.keys(gwSite)) if(k.indexOf(hex4(c.addr)+" | "+hex5(ph)+" ")===0) n+=gwSite[k];
  incDec[hex4(c.addr)+" "+kind+"@"+hex5(ph)]=n; } }
const obsPin={roster:Object.keys(ROSTER).sort().reduce((o,k)=>{o[k]=ROSTER[k].map((s)=>hex5(s.ph)+" "+s.mn+" "+s.md);return o;},{}),
  censusCnt:Object.keys(CENSUS).sort().reduce((o,k)=>{o[k]=CENSUS[k].length;return o;},{}),
  diff:Object.keys(DIFF).sort().reduce((o,k)=>{o[k]=DIFF[k].map((s)=>hex5(s.ph)+" "+DIFFOP[P[s.ph]]);return o;},{}),
  writes:Object.keys(gw).sort().reduce((o,k)=>{o[hex4(k)]=gw[k];return o;},{}),
  unres:KEYS.reduce((o,a)=>{o[hex4(a)]=gwUnres[a]||0;return o;},{}),
  out:gwOut,vBad:vBad,ind:gwInd,indBad:indBad,indVal:indVal,ediff:EDIFF,
  dir:BRP.reduce((o,ph)=>{o[hex5(ph)]=[(dir[hex5(ph)+" → taken"]||0),(dir[hex5(ph)+" → fall"]||0)];return o;},{}),
  mom:[rdMom.length,momBad.length],rmw:{raw:rawW,extra:rmwExtra},tbl:TBL.map((t)=>hex2(t.b)+(t.bit4?"*":"")),
  end:{a434:hex2(m[A.a434]),a435:hex2(m[A.a435])}};
console.log("== P5b45 表索引 $0434/$0435 的写入谱系（tape="+TAPE+" 帧 0.."+(N-1)+"）==");
console.log("[S1 完整形态名册]（逐站＝物理址＋opcode＋寻址形态＋例程归属；未归属/未对齐者另计，不混入名册）");
for(const k of Object.keys(ROSTER).sort()) console.log("   "+k+" 名册 "+ROSTER[k].length+" 站（未归属/未对齐 "+PROV[k]+"）  "
  +ROSTER[k].map((s)=>hex5(s.ph)+" "+s.mn+" "+s.md+" @"+s.routine).join(" ; "));
console.log("[S2 与已发表 census 的差集] census 计数="+JSON.stringify(obsPin.censusCnt)
  +"　差集="+JSON.stringify(obsPin.diff));
console.log("[S5 口径缺陷的影响范围（P5b43 钉过的门控字节，同口径比较）]");
for(const k of Object.keys(EDIFF).sort()) console.log("   "+k+" 完整形态="+EDIFF[k].full+" census="+EDIFF[k].census
  +" 差集="+EDIFF[k].diff.length+(EDIFF[k].diff.length?"  ["+EDIFF[k].diff.join(" ] [ ")+"]":""));
console.log("[S3 $f47d 定界] 基址 phys$1f47d　可信长度="+(TBLLEN_RAW===null?"无证（找不到后续例程入口）":TBLLEN_RAW)
  +" 项（下一条已证例程入口="+hex5(nextEntry===undefined?0:nextEntry)+" @"+TBL_Host+"）"
  +(TBLLEN===TBLLEN_RAW?"":"　★本档把参与判定的项数强改成 "+TBLLEN+"（--mv-tbl32）")
  +"　钳位值域上界="+CLAMPMAX+"（要求长度至少覆盖 0.."+CLAMPMAX+"）");
console.log("   逐槽="+TBL.map((t)=>"X="+t.x+"→"+hex2(t.b)+(t.bit4?"★bit4":"")).join("  ")
  +"　★不含 bit4 的槽数="+(TBL.length-TBL.filter((t)=>t.bit4).length)+"/"+TBL.length);
console.log("   越界后果（只登记，不当值域）：越过可信长度读到的是下一条例程的代码字节，含 bit4 的="
  +OOB.length+" 项"+(OOB.length?"  ["+OOB.join(" ] [ ")+"]":""));
console.log("[S4 钳位声明核对] "+(CMPV?"★已降级为只看 opcode（--mv-clampoff）":"cpx #2/bcs＋beq＋回绕 cmp #3 逐条核对")
  +"　自检异常="+SELFERR.length+(SELFERR.length?" ★"+SELFERR.slice(0,4).join(" | "):""));
for(const c of CLAMPS){ console.log("   "+hex4(c.addr)+" inc@"+hex5(c.inc)+" dec@"+hex5(c.dec)
  +" 门="+hex5(c.cpx)+"/"+hex5(c.bcs)+"（放行=fall） dec 前置门="+hex5(c.beq)+"（放行=fall）"
  +(c.wrapCmp===null?"":" 回绕="+hex5(c.wrapCmp)+"/"+hex5(c.wrapBr)+"→"+hex5(c.sta)));
  if(c.inc2!==null) console.log("      第三条装载站="+hex5(c.inc2)+"（放行门="+hex5(c.inc2Gate)+" beq）"
    +"　★站前无前置钳位（声明已核对：放行点到站之间的指令＝"+(c.inc2Between||"?")+"）"); }
console.log("[S6 常量装载站的取值来源]（名册内的直接装载站逐站声明＋逐条反汇编核对；inc/dec 站的取值见 [S4] 前置门）"
  +"　异常="+VSBAD.length+(VSBAD.length?" ★"+VSBAD.slice(0,3).join(" | "):""));
for(const v of VSRC) console.log("   "+hex4(v.addr)+" ←"+hex5(v.station)+"　取值来源="+hex5(v.producer)+" "
  +decAt(v.producer).text+(v.between.length?"（中间指令："+v.between.join(" / ")+"，均为不改累加器的存储）":"（紧邻）"));
console.log("[D1 逐笔写入史] 逻辑笔数="+JSON.stringify(obsPin.writes)+" 反解不出="+JSON.stringify(obsPin.unres)
  +"　名册外（直接形态）写手="+JSON.stringify(gwOut));
const rawHex=Object.keys(rawW).sort((a,b)=>a-b).reduce((o,k)=>{o[hex4(+k)]=rawW[k];return o;},{});
obsPin.rmw.raw=rawHex; /* ★rawW 以数值地址为键，直接 stringify 会印成十进制（1074＝$0432），钉值与打印都用 hex4 */
console.log("[D1 RMW 口径] 总线原始笔数="+JSON.stringify(rawHex)+"　合并掉的读-改-写笔数="+rmwExtra
  +"　（逻辑笔数＝总线笔数−合并笔数；★这条读数是「合并不是悄悄发生」的证人，光写在注释里不算）");
console.log("[D1 间址别名写手] "+JSON.stringify(gwInd)+"　未声明的间址写手="+JSON.stringify(indBad)
  +"　间址写入值分布="+JSON.stringify(indVal)
  +"　许可表="+JSON.stringify(Object.keys(IND_OK)));
console.log("[D4 钳位家族入口] ph$1f49f scroll_dir_service_f49f 执行="+(exec[hex5(ENTRY49F)]||0)+" 次"
  +"（0 次＝本带只见到初始化与整页清零，钳位装载路径没有动态证人）");
Object.keys(gwSite).sort().forEach((k)=>console.log("   "+k+" ×"+gwSite[k]));
wlog.slice(0,12).forEach((r)=>console.log("   f"+r.f+" "+r.addr+" ←"+r.ip+" "+r.txt+(r.ind?"[间接]":"")
  +" "+hex2(r.pre)+"→"+hex2(r.v)+(r.bus>1?"（RMW "+r.bus+" 笔总线写合并成 1 笔逻辑写入）":"")));
console.log("[D2 值域] 带内 $0434/$0435 写后值越界（>2）笔数="+Object.keys(vBad).reduce((a,k)=>a+vBad[k],0)
  +(Object.keys(vBad).length?" ★"+JSON.stringify(vBad):"")
  +"　运行末读数 $0434="+hex2(m[A.a434])+" $0435="+hex2(m[A.a435]));
console.log("   ★口径预告（静态已见、本带未必走到）：ph$1f50a `inc $0435` 站前无钳位，其后紧跟 "
  +"cmp #$3/bcc→sta #$00 回绕 ⇒ 走到该支路时先写出 3 再写回 0，本条严格判据会因那个中间值变红。"
  +"本带 ph$1f512 执行="+(exec[hex5(0x1f512)]||0)+" 次＝没有反例，不代表不存在"
  +"（见证据文\"动态口径\"一节；不写节号，节号会随文档改版漂移）");
console.log("[D3 读表时刻证人] ph$1f43d 执行="+(exec[hex5(LDX434)]||0)+" 次　ph$1f444 ora 执行="+(exec[hex5(ORA)]||0)
  +" 次　ph$1f447 sta 执行="+(exec[hex5(STA34)]||0)+" 次　失配="+momBad.length+(momBad.length?" ★"+momBad.slice(0,3).join(" | "):"")
  +"　配对异常="+pendBad.length+(pendBad.length?" ★"+pendBad.slice(0,2).join(" | "):"")
  +"　ph$1f444 执行前后 X 变化次数="+xChg+"/"+(exec[hex5(ORA)]||0)
  +"（为 0 ⇒「决策之后再取一次 X」恒等于决策当下＝构造性空变异，故本工具删掉了那个开关）");
rdMom.slice(0,4).forEach((r)=>console.log("   f"+r.f+" X="+r.preX+(LATE?"（复算用索引="+r.idx+"＝运行末）":"")+" $0434="+hex2(r.i434)+" 表字节="+(r.tbl===null?"无证":hex2(r.tbl))
  +"　A="+hex2(r.a)+"　$34 "+hex2(r.pre34)+"→"+hex2(r.post34)+"（bit4="+((r.post34&0x10)!==0?"1":"0")+"）"));
if(rdMom.length){ const badX=rdMom.filter((r)=>r.preX>2).length;
  const b4=rdMom.filter((r)=>r.tbl!==null&&(r.tbl&0x10)!==0).length;
  console.log("   汇总：X>2 的读数="+badX+"　表字节含 bit4 的读数="+b4+"／"+rdMom.length); }
console.log("[D4 钳位支走向]");
for(const ph of BRP) console.log("   "+hex5(ph)+" "+decAt(ph).text.padEnd(16)+" x="+(exec[hex5(ph)]||0)
  +" taken="+(dir[hex5(ph)+" → taken"]||0)+" fall="+(dir[hex5(ph)+" → fall"]||0)
  +" OTHER="+Object.keys(dir).filter((k)=>k.indexOf(hex5(ph)+" → OTHER")===0).reduce((a,k)=>a+dir[k],0));
console.log("[D4 inc/dec 站点写入笔数（来自动态写手归属）] "+JSON.stringify(incDec));
if(MV("--dump-pin")) { console.log("── PIN（键="+win+"）──"); console.log(JSON.stringify(obsPin)); }
/* ── 判据 ── */
const A2=[],OBS=[]; const chk=(id,ok,msg)=>{ A2.push({id,ok:!!ok,msg}); };
chk("C1 静态自检：名册词表／opcode 登记／差集项对齐证明／钳位声明逐条核对 全通过",
  SELFERR.length===0,"异常="+SELFERR.length+(SELFERR.length?" "+SELFERR.slice(0,3).join(" | "):""));
if(SELFERR.length===0) console.log("[PASS] C1 静态自检：名册词表＋opcode 登记＋差集对齐＋钳位声明核对　异常=0");
else console.log("[FAIL] C1 静态自检　异常="+SELFERR.length);
const c2ok=Object.keys(DIFF).every((k)=>DIFF[k].every((s)=>!!DIFFOP[P[s.ph]]));
chk("C2 名册口径差集必须逐条给 opcode（否则「完整形态比 census 全」这句不可核对）",
  c2ok,
  "差集条目="+Object.keys(DIFF).reduce((a,k)=>a+DIFF[k].length,0)+" 全部有 opcode 名");
/* ★勘正（本批电池 MB04 抓出来的）：这两行原先无论 chk 结果如何一律印 [PASS]，
   于是 C2 判据变红时 stdout 上看不出来——只盯 stdout 的读者（含变异电池）会被误导。
   现在打印一律跟随判定结果。基线通过时输出与改前逐字节相同。*/
if(c2ok){ if(Object.keys(DIFF).reduce((a,k)=>a+DIFF[k].length,0))
    console.log("[PASS] C2 差集逐条有 opcode 名（差集非空＝完整形态名册确实比 census 多，见上 [S2]）");
  else console.log("[PASS] C2 差集为空（本批四个地址 census 没漏）"); }
else console.log("[FAIL] C2 差集里存在没有 opcode 名的条目（「完整形态比 census 全」这句不可核对）");
if(MV("--mv-nowatch")||MV("--mv-noroster")) OBS.push("C3 OBS：本档摘掉写入史／名册判据，不参与 PASS/FAIL");
else { const un=Object.keys(gwUnres).reduce((a,k)=>a+gwUnres[k],0);
  const oo=Object.keys(gwOut).reduce((a,k)=>a+gwOut[k],0), ib=Object.keys(indBad).reduce((a,k)=>a+indBad[k],0);
  chk("C3 每笔写入都能反解出写手；直接形态必须落在名册内（★--mv-censusonly 换成 census 名册），间址别名必须落在许可表内",
    un===0&&oo===0&&ib===0,"反解不出="+un+" 名册外="+JSON.stringify(gwOut)+" 未声明间址="+JSON.stringify(indBad));
  console.log("["+(un===0&&oo===0&&ib===0?"PASS":"FAIL")+"] C3 写手全归属（名册口径="
    +(MV("--mv-censusonly")?"★已发表 census":"完整形态")+"）　反解不出="+un+" 名册外="+JSON.stringify(gwOut)
    +" 未声明间址="+ib); }
const nb=Object.keys(vBad).reduce((a,k)=>a+vBad[k],0);
if(MV("--mv-novalue")) OBS.push("C4 OBS：本档摘掉值域判据（--mv-novalue）");
else if((gw[A.a434]||0)+(gw[A.a435]||0)===0) OBS.push("C4 OBS：本档 $0434/$0435 零写入＝无可核样本，不记 PASS");
else { chk("C4 值域恒等：带内每次写入（含间址别名）$0434/$0435 后的值必须 ≤"+VUP, nb===0,
    "越界笔数="+nb+(nb?" "+JSON.stringify(vBad):""));
  console.log("["+(nb===0?"PASS":"FAIL")+"] C4 值域恒等 ≤"+VUP+"　越界笔数="+nb); }
if((exec[hex5(ORA)]||0)===0) OBS.push("C5 OBS：本档 ph$1f444 未执行＝读表时刻证人没有样本（exec ph$1f43d="
  +(exec[hex5(LDX434)]||0)+"）");
else { chk("C5 读表时刻证人：X≡写入当下的 $0434、表字节≡ROM[$f47d+X]、$34 写后值≡(旧值∧$3f)|表字节",
    momBad.length===0,"失配="+momBad.length+(momBad.length?" "+momBad.slice(0,2).join(" | "):"")
    +"　样本="+rdMom.length);
  console.log("["+(momBad.length===0?"PASS":"FAIL")+"] C5 读表时刻证人　样本="+rdMom.length+" 失配="+momBad.length); }
/* 每个装载站各自配一个放行门：inc↔cpx/bcs、dec↔beq、回绕装载↔beq ph$1f503。
   站点笔数超过对应门的 fall 次数＝这条路之外还有别的入口，名册/归属就得重查。*/
const contain=[]; for(const c of CLAMPS){ const pairs=[["inc",c.inc,c.bcs,"bcs fall"],["dec",c.dec,c.beq,"beq fall"]];
  if(c.inc2!==null) pairs.push(["inc2",c.inc2,c.inc2Gate,"回绕 beq fall"]);
  for(const [kind,ph,gate,gname] of pairs){ const g=dir[hex5(gate)+" → fall"]||0;
    const n=incDec[hex4(c.addr)+" "+kind+"@"+hex5(ph)]||0;
    if(n>g) contain.push(hex4(c.addr)+" "+kind+"="+n+">"+gname+"="+g); } }
const C6EMPTY=Object.keys(incDec).reduce((a,k)=>a+incDec[k],0)===0
  &&Object.keys(dir).reduce((a,k)=>a+dir[k],0)===0;
if(C6EMPTY) OBS.push("C6 OBS：本档 inc/dec 站点零写入且钳位分支零执行＝无可核样本，不记 PASS"
  +"（inc 站点写入笔数="+JSON.stringify(incDec)+"）");
else { chk("C6 包含关系：inc/dec/回绕装载三类的站点写入笔数各自不超过其放行门的 fall 次数"
    +(MV("--mv-dironly")?"［本档走向被人为改成全 taken］":""),
    contain.length===0,contain.join(" | ")||"全部装载站均成立");
  console.log("["+(contain.length===0?"PASS":"FAIL")+"] C6 包含关系 站点笔数≤各自门 fall　"+(contain.join(" | ")||"成立")); }
const pin=PIN[win]===undefined?null:PIN[win];
if(pin===null) OBS.push("C7 OBS：本档（"+win+"）未钉值＝"+JSON.stringify(obsPin));
else { const mine=JSON.stringify(obsPin), want=JSON.stringify(pin);
  chk("C7 钉值对拍（键="+win+"）",mine===want,"本跑与钉值"+(mine===want?"一致":"不符"));
  console.log("["+(mine===want?"PASS":"FAIL")+"] C7 钉值对拍（键="+win+"）"); }
const b4in=TBL.filter((t)=>t.bit4).length;
const c8ok=(TBLLEN_RAW!==null)&&(TBLLEN_RAW>=CLAMPMAX+1)&&(TBL.length>=CLAMPMAX+1)&&b4in===0;
chk("C8 定界×值域：可信长度必须覆盖合法索引 0.."+CLAMPMAX+"，且参与判定的每个表项均不含 bit4"
  +" ⇒ 在钳位值域内 ph$1f444 `ora $f47d,X` 不可能置 $0034 bit4",c8ok,
  "可信长度="+(TBLLEN_RAW===null?"无证":TBLLEN_RAW)+" 参与判定项="+TBL.length+" 含 bit4 的表项="+b4in
  +(OOB.length?"（越界后果登记 "+OOB.length+" 项，不计入判定）":""));
console.log("["+(c8ok?"PASS":"FAIL")+"] C8 定界×值域（合法索引值域内表项无 bit4）　可信长度="
  +(TBLLEN_RAW===null?"无证":TBLLEN_RAW)+" 参与判定项="+TBL.length+" 含 bit4="+b4in);
chk("C9 取值来源名册与写手名册一一对应，且每个常量装载站的常量落在声明值域 0.."+CLAMPMAX+" 内"
  +"（配合 [S4] 的 inc/dec 前置门与回绕归零 ⇒ 直接形态名册内的值域与带无关）",
  VSBAD.length===0,"异常="+VSBAD.length+(VSBAD.length?" "+VSBAD.slice(0,3).join(" | "):"")
  +"　声明站="+VSRC.length+" 名册装载站="
  +["$0434","$0435"].reduce((a,k)=>a+ROSTER[k].filter((st)=>/^(STA|STX|STY)$/.test(st.mn)).length,0));
console.log("["+(VSBAD.length===0?"PASS":"FAIL")+"] C9 装载站取值来源逐条核对　声明站="+VSRC.length
  +" 异常="+VSBAD.length+(VSBAD.length?" ★"+VSBAD.slice(0,2).join(" | "):""));
for(const o of OBS) console.log("[OBS] "+o);
const bad=A2.filter((a)=>!a.ok);
console.log("[总计] "+(A2.length-bad.length)+"/"+A2.length+" PASS（另有 "+OBS.length+" 条 OBS＝无可核样本或被本档开关摘掉，不参与 PASS/FAIL）");
if(bad.length) console.log("　失败="+bad.map((a)=>a.id).join(" | "));
process.exit(bad.length?1:0);
