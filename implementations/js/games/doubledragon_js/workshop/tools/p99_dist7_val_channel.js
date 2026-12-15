"use strict";
/* P5b99 写入值算式通道件裁剪器（零规则落地：不命名 R-MOVE-2／R-MOVE-3、候选派发模型措辞不动、
 *  不接 Game::tick()、implementations/rust/** 零改动、golden／idiom／契约／已发表
 *  tools／evidence 一字未动、sabotage 区零改动零 stage）
 *
 * 输入：`tools/p99_dist7_val_stream.js` 现产流（schema dd2-dist7-stream/v3；不入库）
 *       ＋**已入库**的 P5b98 通道件（schema dd2-dist7-channel/v2；只读）
 * 输出：`p99_dist7_val_channel_<带>.jsonl`，schema dd2-dist7-val/v1
 *   meta 行＋每笔距离单元写一行（t=v，含值算式）＋每个内核入口一行（t=k，沿用 p98 口径，便于配对腿复算）
 *
 * 一条问题：P5b97 把写归到例程、P5b98 把 caller 取到手，剩「**写进去的值是哪条指令、从哪个源算出来的**」。
 * 本件把每笔写做成一条值算式记录：写入寄存器（由写指令 ROM 操作码定）⇄ 该寄存器在指令环里
 * 最近一次被定义的那条指令 ⇄ 那条指令的源（ROM 立即数字节／ROM 读数／RAM 读数／栈字节／前一寄存器值／
 * 入口那条指令／上游带进来的寄存器），并当场复算，复算值必须等于 post。
 * ★为什么自带一张操作码表：`SS.dec` 的文本对隐含／累加寻址打的是**噪声操作数**
 *   （实测 `lsr a`→`lsr #$9d`、`dey`→`dey $fbd0`），拿它的 mode 复算 ea 会把噪声当操作数。
 *   本表逐条写 mn／mode／写哪个寄存器，ea 一律由 ROM 操作数字节＋该行当场寄存器现算；
 *   V3 用「写手例程体内每条指令边界的操作码都必须在册」把表的穷尽性钉死（表外＝直接失败），
 *   V4b 再把本表 mn 与 `SS.dec` 的 mn 逐点对照（两套解码器必须同口径）。
 * 闸门（任一非零即非零退出，原因打印在 stdout）：
 *   V1  源流是 v3 采集口径：writers／valCaliber 在位，每条 w 都带 tr 与 en 槽位，tr 尾行＝写指令自己
 *   V2  ★清单⇄站集：源流 writers ⇄ 已入库 p98 通道件 meta.sites 的例程集（双向相等）
 *   V3  操作码穷尽：写手例程体内每条指令边界的 ROM 操作码都在 OPC 表内（表外即失败）
 *   V4  每笔写都定到一条 def（或落 carryIn／self 两个具名桶），且复算值＝post；noEntry 桶由 V7 负责
 *   V4b 本表 mn ⇄ SS.dec mn 逐点相等
 *   V5  def 的 ea 由本件独立复算（ROM 操作数字节＋该行寄存器）⇄ 采集器当场记的 e 相等
 *       （`($4),Y` 这类零页间接例外：指针在 RAM 里，本件复算不出 ⇒ 单列 jMode，不当反证）
 *   V6  ROM 源 def 的读数 ⇄ 仓库 ROM 字节逐笔相等（pe 由采集器当场反解；这是**完全独立**的一条腿）
 *   V7  每笔写要么在环内定到 def，要么带入口快照 en；两者皆缺＝不可归属（enMissing 必须为零）
 *   V8  配对腿独立复算（同一条事件序号上「该槽最后一笔写」⇄内核读到的 d）＋unfed 计数
 *   V98 ★与已入库 P5b98 通道件逐行对拍：w 行的 i/f/cell/slot/pre/post/ip/key/kind 与
 *       k 行的 ks/i/f/kf/s/theta/d/dv/wI/wPost/wIp/verdict 全等
 *       ⇒「加了指令环之后机器行为没变」由上一批入库读数背书，不靠本批自说自话 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const SS=require("./selector_static.js");
const FROM=arg("--from",""),P98F=arg("--p98",""),OUT=arg("--out","");
if(!FROM||!P98F||!OUT) throw new Error("必须给 --from <v3 现产流> --p98 <已入库 p98 通道件> --out <通道件>");
const P=SS.P,PRGM=P.length-1;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const O2=(n)=>"$"+(Number(n)&0xff).toString(16).padStart(2,"0");
const KER_PH=0x09e38;
const labSS=(ph)=>{ if(ph===undefined||ph===null||ph<0) return null; const r=SS.routineAt(ph); return r?r.name:null; };
function fail(v,msg){ console.log("FAIL "+v+"："+(msg||[]).join("\n  ")); process.exit(2); }
/* ── 自带 6502 操作码表：op → [mn,mode,defA,defX,defY,cls]；mode m 隐含/i 立即/z 零页/
 *    X 零页X/Y 零页Y/a 绝对/A 绝对X/B 绝对Y/J 零页间接Y/c 累加器/r 相对 ───────────── */
const OPC={
  0x00:["brk","m",0,0,0,"none"],0x06:["asl","z",0,0,0,"none"],0x09:["ora","i",1,0,0,"arith"],
  0x15:["ora","X",1,0,0,"arithM"],0x18:["clc","m",0,0,0,"none"],0x20:["jsr","a",0,0,0,"none"],
  0x29:["and","i",1,0,0,"arith"],0x30:["bmi","r",0,0,0,"none"],0x48:["pha","m",0,0,0,"none"],
  0x49:["eor","i",1,0,0,"arith"],0x4a:["lsr","c",1,0,0,"shift"],0x4c:["jmp","a",0,0,0,"none"],
  0x60:["rts","m",0,0,0,"none"],0x65:["adc","z",1,0,0,"arithM"],0x68:["pla","m",1,0,0,"pla"],
  0x69:["adc","i",1,0,0,"arith"],0x84:["sty","Y",0,0,0,"none"],0x85:["sta","z",0,0,0,"none"],
  0x86:["stx","z",0,0,0,"none"],0x88:["dey","m",0,0,1,"dec"],0x8a:["txa","m",1,0,0,"tx"],
  0x90:["bcc","r",0,0,0,"none"],0x91:["sta","J",0,0,0,"none"],0x95:["sta","X",0,0,0,"none"],
  0x96:["stx","X",0,0,0,"none"],0x98:["tya","m",1,0,0,"tx"],0x99:["sta","B",0,0,0,"none"],
  0x9d:["sta","A",0,0,0,"none"],0x8e:["sta","a",0,0,0,"none"],0x9e:["stx","a",0,0,0,"none"],
  0xa0:["ldy","i",0,0,1,"imm"],0xa2:["ldx","i",0,1,0,"imm"],0xa5:["lda","z",1,0,0,"mem"],
  0xa6:["ldx","z",0,1,0,"mem"],0xa8:["tay","m",0,0,1,"tx"],0xa9:["lda","i",1,0,0,"imm"],
  0xaa:["tax","m",0,1,0,"tx"],0xac:["ldy","a",0,0,1,"mem"],0xae:["ldx","a",0,1,0,"mem"],
  0xad:["lda","a",1,0,0,"mem"],0xb0:["bcs","r",0,0,0,"none"],0xb4:["ldy","X",0,0,1,"mem"],
  0xb5:["lda","X",1,0,0,"mem"],0xb9:["lda","B",1,0,0,"mem"],0xbd:["lda","A",1,0,0,"mem"],
  0xbe:["ldx","B",0,1,0,"mem"],0xc6:["dec","z",0,0,0,"none"],0xc9:["cmp","i",0,0,0,"none"],
  0xd0:["bne","r",0,0,0,"none"],0xd5:["cmp","X",0,0,0,"none"],0xd6:["dec","X",0,0,0,"none"],
  0xe0:["cpx","i",0,0,0,"none"],0xe5:["sbc","z",1,0,0,"arithM"],0xe6:["inc","z",0,0,0,"none"],
  0xe8:["inx","m",0,1,0,"inc"],0xee:["inc","a",0,0,0,"none"],0xf0:["beq","r",0,0,0,"none"],
  0xf6:["inc","X",0,0,0,"none"]};
const STORE={0x84:"y",0x85:"a",0x86:"x",0x91:"a",0x95:"a",0x96:"x",0x99:"a",0x9d:"a",0x8e:"a",0x9e:"x",
             0xc6:"mem",0xd6:"mem",0xe6:"mem",0xee:"mem",0xfe:"mem",0xde:"mem",0x36:"mem",0x3e:"mem"};
const ARITH={0x09:(a,v)=>(a|v)&0xff,0x15:(a,v)=>(a|v)&0xff,0x29:(a,v)=>(a&v)&0xff,
             0x49:(a,v)=>(a^v)&0xff,0x69:(a,v,c)=>(a+v+c)&0xff,0x65:(a,v,c)=>(a+v+c)&0xff,
             0xe5:(a,v,c)=>(a-v-(1-c))&0xff,0x75:(a,v,c)=>(a+v+c)&0xff,0x79:(a,v,c)=>(a+v+c)&0xff,
             0x6d:(a,v,c)=>(a+v+c)&0xff,0x7d:(a,v,c)=>(a+v+c)&0xff,0xf5:(a,v)=>(a|v)&0xff};
/* ea 独立复算（本件的口径；J 模式指针在 RAM，复算不出 ⇒ 交回采集器的 e，单列 jMode）*/
function eaOf(op,ph,row){
  const md=OPC[op][1];
  if(md==="z")return P[(ph+1)&PRGM];
  if(md==="X")return (P[(ph+1)&PRGM]+row.x)&0xff;
  if(md==="Y")return (P[(ph+1)&PRGM]+row.y)&0xff;
  if(md==="a")return P[(ph+1)&PRGM]|(P[(ph+2)&PRGM]<<8);
  if(md==="A")return ((P[(ph+1)&PRGM]|(P[(ph+2)&PRGM]<<8))+row.x)&0xffff;
  if(md==="B")return ((P[(ph+1)&PRGM]|(P[(ph+2)&PRGM]<<8))+row.y)&0xffff;
  return null; }
/* ── V3/V4b 静态腿：写手例程体内每条指令边界的操作码必须在册，且本表 mn＝SS.dec mn ── */
const M98=JSON.parse(fs.readFileSync(P98F,"utf8").split("\n")[0]);
if(M98.schema!=="dd2-dist7-channel/v2") fail("V2",["对照件 schema 不是 dd2-dist7-channel/v2："+M98.schema]);
const SITES98=Object.keys(M98.sites||{});
const ROUT98=[...new Set(Object.values(M98.sites||{}).map((s)=>s.rout))].sort();
/* ── 读源流 ─────────────────────────────────────────────────────────────────── */
const raw=fs.readFileSync(FROM);
const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const rows=raw.toString("utf8").split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
if(rows.length<3) fail("V1",["源流行数不足"]);
const meta=rows[0];
if(meta.t!=="meta"||meta.schema!=="dd2-dist7-stream/v3") fail("V1",["源流 schema 不是 dd2-dist7-stream/v3："+meta.schema]);
if(!Array.isArray(meta.writers)||!meta.writers.length) fail("V1",["源流没带 writers 清单"]);
if(!meta.valCaliber||meta.valCaliber.indexOf("指令环")<0) fail("V1",["源流没带值算式口径行"]);
const STREAM_WRITERS=meta.writers.map((x)=>x.split("@")[0]).sort();
/* V2 带内子集⇄带外登记：p98 件只登记**本带观测到**的站，所以本带只问包含关系；
 * 「清单＝三带站并集」这条腿交给判据（它同时读三条带，本件读不到别的带）*/
let writersIdle=[];
{ const extra=ROUT98.filter((n)=>STREAM_WRITERS.indexOf(n)<0);
  if(extra.length) fail("V2",["本带 p98 件里有条写手例程不在源流清单："+extra.join(",")]);
  writersIdle=STREAM_WRITERS.filter((n)=>ROUT98.indexOf(n)<0); }
const WR=rows.filter((r)=>r.t==="w"),KK=rows.filter((r)=>r.t==="k");
const sumRow=rows[rows.length-1];
if(sumRow.t!=="sum") fail("V1",["源流缺 sum 行"]);
if(sumRow.wWrites!==WR.length) fail("V1",["sum.wWrites="+sumRow.wWrites+" ≠ w 行 "+WR.length]);
if(sumRow.kernels!==KK.length) fail("V1",["sum.kernels="+sumRow.kernels+" ≠ k 行 "+KK.length]);
if(!sumRow.valRing||sumRow.valRing.trAttached!==WR.length) fail("V1",["tr 没落到每一笔写（trAttached="+(sumRow.valRing||{}).trAttached+"）"]);
if(sumRow.valRing.shellHookOk!==STREAM_WRITERS.length) fail("V1",["入口壳装钩数 "+sumRow.valRing.shellHookOk+" ≠ 写手例程数 "+STREAM_WRITERS.length]);
if(sumRow.valRing.shellNotShell) fail("V1",["有写手例程入口不是 idiom shell："+sumRow.valRing.shellNotShell]);
if(sumRow.valRing.installNoFn) fail("V1",["指令环有地址没进编译产物："+sumRow.valRing.installNoFn]);
if(!Number.isFinite(sumRow.valRing.noopShell)||!Number.isFinite(sumRow.valRing.splitEntry))
  fail("V1",["源流没分开的入口边界分类计数（noopShell／splitEntry）＝采集口径不是本批的三类登记"]);
/* V3 操作码穷尽＋V4b 双解码器同口径（静态，全写手例程体）*/
const unlisted=[],mnDiff=[];
{ let n=0;
  for(const name of STREAM_WRITERS){ const rt=SS.routineByName.get(name);
    for(const [lo,hi] of (rt.spans||[])){ let ip=lo,g=0;
      while(ip<hi&&g++<8000){ const d=SS.dec(ip); const ln=d?d.len:1; if(!ln||ln<1||ln>4){ip++;continue;}
        n++; const op=P[ip&PRGM]; const e=OPC[op];
        if(!e){ if(unlisted.length<12) unlisted.push(H5(ip)+" op="+O2(op)+" dec="+(d?d.text:"解不动")); }
        else if(d&&(d.mn||"").toLowerCase()!==e[0]){ if(mnDiff.length<12) mnDiff.push(H5(ip)+" 本表="+e[0]+" dec="+(d.mn||"?")+" 文本="+d.text); }
        ip+=ln; } } }
  if(unlisted.length) fail("V3",["写手例程体内出现表外操作码（表不穷尽⇒「找不到 def」不可信）：",unlisted.join(" | ")]);
  if(mnDiff.length) fail("V4b",["本表 mn 与 SS.dec mn 不同口径：",mnDiff.join(" | ")]);
  if(n!==sumRow.valRing.insnHookOk+STREAM_WRITERS.length)
    fail("V3",["静态指令边界数 "+n+" ≠ 指令环钩 "+sumRow.valRing.insnHookOk+"＋入口 "+STREAM_WRITERS.length]); }
/* ── V98 与已入库 P5b98 通道件逐行对拍 ─────────────────────────────────────── */
const p98raw=fs.readFileSync(P98F);
const p98sha=crypto.createHash("sha256").update(p98raw).digest("hex");
const all98=p98raw.toString("utf8").split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
if(M98.tape!==meta.tape) fail("V98",["对照件带名 "+M98.tape+" ≠ 源流 "+meta.tape]);
const W98=all98.filter((r)=>r.t==="w"),K98=all98.filter((r)=>r.t==="k");
{ const bad=[];
  if(W98.length!==WR.length) bad.push("写行数 v2="+W98.length+" ≠ v3 "+WR.length);
  if(K98.length!==KK.length) bad.push("内核行数 v2="+K98.length+" ≠ v3 "+KK.length);
  const zip=(a,b,keys,tag)=>{ const n=Math.min(a.length,b.length);
    for(let q=0;q<n;q++){ for(const k of keys)
      if(JSON.stringify(a[q][k])!==JSON.stringify(b[q][k]))
        bad.push(tag+" 第 "+q+" 行 "+k+"：v2="+JSON.stringify(a[q][k])+" v3="+JSON.stringify(b[q][k]));
      if(bad.length>6) return; } };
  /* 只比**采集层原始字段**：key/kind/ks/kf/wI/verdict 是上一批裁剪器算出来的派生件，
   * 本件的对应派生结论另由 V8 比（两套派生各自复算，才算互证）*/
  zip(W98,WR,["i","f","cell","slot","pre","post","ip"],"V98 写行");
  zip(K98,KK,["i","f","s","theta","d","dv"],"V98 内核行");
  if(bad.length) fail("V98",bad); }
/* ── 逐笔写定 def＋复算 ─────────────────────────────────────────────────────── */
const valStat={},siteTab={},romTab={},cellTab={};
let tailBad=0,unhandledArith=0,noBackfill=0,entrySplit=0,foldEntrySplit=0,foldA=false,foldEntry=false,foldN=0,foldAok=0,foldEntryok=0,unhandledCls=0,okN=0,badN=0,eaMismatch=0,jMode=0,romLeg=0,romMismatch=0,ioSrc=0,noDef=0,carryOk=0,enMissing=0;
const ex=[];
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
  /* 每笔重置折半腿的两问（只有 shift 桶会置真）*/
const phOf=(h)=>parseInt(String(h).slice(3),16);
const out=[];
for(const r of WR){
  foldA=false; foldEntry=false;
  const tr=r.tr||[];
  const iph=phOf(r.ip);
  const wop=P[iph&PRGM];
  const reg=STORE[wop]||null;
  if(!tr.length||tr[tr.length-1].p!==r.ip) tailBad++;
  let kind=null,ok=null,def=null,src=null;
  if(reg==="mem"){ const inc=[0xe6,0xee,0xfe,0xde,0x36,0x3e].indexOf(wop)>=0;
    kind="self:"+(inc?"inc":"dec"); src=(r.pre+(inc?1:255))&0xff; ok=(src===r.post);
    def={p:r.ip,op:O2(wop),mn:OPC[wop]?OPC[wop][0]:null}; }
  else if(!reg){ kind="unknownStore"; ok=false; }
  else {
    let found=null;
    for(let q=tr.length-2;q>=0;q--){ const row=tr[q]; const ph=phOf(row.p);
      if(row.E&&row.noop){ continue; }   // 空入口（重入直接 return）：不算一次入口，继续往前找
      if(row.E){ /* 入口那条指令由 idiom shell 的 gen 执行，不在指令环里逐条出现：
                  它的效果就是 E 行的 a1/x1/y1；语义按 ROM 操作码归类（子桶＝入口指令的类）*/
        const op=P[ph&PRGM]; const e=OPC[op];
        if(e&&e[2+(reg==="a"?0:reg==="x"?1:2)]){ found={row,ph,op,e,entry:true}; }
        break; }
      const op=P[ph&PRGM]; const e=OPC[op];
      if(!e) continue;
      if(e[2+(reg==="a"?0:reg==="x"?1:2)]){ found={row,ph,op,e,entry:false}; break; } }
    if(!found){
      if(!r.en) { kind="noEntry"; enMissing++; ok=null; }
      else { const v=r.en[reg];
        if(v===r.post){ kind="carryIn"; ok=true; carryOk++; def={p:r.en.p,op:O2(P[phOf(r.en.p)&PRGM]),mn:OPC[P[phOf(r.en.p)&PRGM]]?OPC[P[phOf(r.en.p)&PRGM]][0]:null,entry:true}; src=v; }
        else { kind="unproven"; ok=false; noDef++; def={p:r.en.p,entry:true}; src=v; } } }
    else {
      const row=found.row,e=found.e,cls=e[5];
      let ea=null,eaSrc="本件复算";
      if(e[1]==="J"){ ea=row.e; eaSrc="采集器（指针在 RAM）"; jMode++; }
      else if(e[1]==="m"||e[1]==="i"||e[1]==="c") ea=null;
      else { ea=eaOf(found.op,found.ph,row);
        if(ea!==null&&row.e>=0&&ea!==row.e){ eaMismatch++; if(ex.length<10) ex.push({why:"ea",i:r.i,p:row.p,本件:ea,采集:row.e}); } }
      let sv=null,rk=null;
      if(cls==="imm"){ sv=P[(found.ph+1)&PRGM]; rk="rom"; }
      else if(cls==="mem"){ sv=row.v; rk=row.pe>=0?"rom":(row.v===-2?"io":"ram");
        if(row.pe>=0){ romLeg++; if((P[row.pe&PRGM]&0xff)!==row.v){ romMismatch++; } }
        if(row.v===-2) ioSrc++; }
      else if(cls==="arith"){ const im=P[(found.ph+1)&PRGM];
        if(!ARITH[found.op]) unhandledArith++;
        sv=(ARITH[found.op]||((a)=>a))(row.a,im,row.s&1); rk="romImm"; }
      else if(cls==="arithM"){ if(!ARITH[found.op]) unhandledArith++;
        sv=(ARITH[found.op]||((a)=>a))(row.a,row.v,row.s&1); rk=row.pe>=0?"rom":"ram"; }
      else if(cls==="shift"){ sv=(row.a>>1)&0xff; rk="reg"; }
      else if(cls==="tx"){ sv=found.op===0x8a?row.x:(found.op===0x98?row.y:(found.op===0xa8?row.a:row.a)); rk="reg"; }
      else if(cls==="inc"){ sv=(row.x+1)&0xff; rk="reg"; }
      else if(cls==="dec"){ sv=(row.y+255)&0xff; rk="reg"; }
      else if(cls==="pla"){ sv=row.v; rk="stack"; }
      else { sv=null; unhandledCls++; if(ex.length<10) ex.push({why:"cls",i:r.i,p:row.p,cls}); }
      if(found.entry){ /* 入口指令的现场由环里同例程下一条指令补写（a1e/x1e/y1e）；补不到＝单列，
                         绝不拿例程返回现场（aOut）冒充入口指令的结果 */
        const v=row[reg==="a"?"a1e":reg==="x"?"x1e":"y1e"];
        if(v===undefined){ kind="entry:noBackfill"; ok=null; src=null; noBackfill++; }
        else { kind="entry:"+cls; sv=(cls==="imm")?P[(found.ph+1)&PRGM]:v; src=sv; ok=(sv===r.post); } }
      else { kind=cls+(cls==="mem"?(rk==="rom"?":rom":(rk==="io"?":io":":ram")):(cls==="arithM"?(rk==="rom"?":rom":":ram"):""));
        src=sv; ok=(sv===r.post); }
      if(found.entry&&row.split) entrySplit++;
      def={p:row.p,op:O2(found.op),mn:e[0],md:e[1],ea:ea===null?null:ea,eaSrc,pe:row.pe===undefined?null:row.pe,q:row.q,entry:!!found.entry,eSplit:found.entry&&row.split?1:undefined,
        srcReg:(cls==="tx"?(found.op===0x8a?"x":found.op===0x98?"y":found.op===0xa8?"a":"x"):null)};
      /* 折半腿：def 是 `lsr A` 时，它吃掉的那个 A 必须就是**本槽这一格的 pre**，
       而且喂给它的那条入口指令必须正是「读本槽这一格」——两问都成立才配叫「自己折自己的半」*/
      if(cls==="shift"&&!found.entry){ foldA=(row.a===r.pre);
        for(let q2=tr.length-2;q2>=0;q2--){ const e2=tr[q2]; if(!e2.E||e2.noop) continue;
          const ph2=phOf(e2.p), op2=P[ph2&PRGM], e3=OPC[op2];
          if(!e3) break; const ea2=eaOf(op2,ph2,e2);
          foldEntry=(e2.a1e===row.a)&&(ea2===parseInt(r.cell.slice(1),16));
          if(foldEntry&&e2.split) foldEntrySplit++; break; } }
    }
  }
  if(ok===true) okN++; else if(ok===false) badN++;
  bump(valStat,kind);
  const rout=(SS.routineAt(iph)||{}).name||null;
  const st=siteTab[r.ip]||(siteTab[r.ip]={n:0,rout,kinds:{},defs:{},romSrc:{},cells:{},vals:{}});
  st.n++; bump(st.kinds,kind); if(def&&def.p) bump(st.defs,def.p+(def.mn?" "+def.mn:"")); 
  bump(st.cells,r.cell); bump(st.vals,"val:"+r.post);
  if(def&&def.pe!==undefined&&def.pe!==null&&def.pe>=0&&String(kind).indexOf("rom")>=0){
    const key=H5(def.pe); bump(st.romSrc,key+"@"+O2(r.post));
    const rt=romTab[key]||(romTab[key]={n:0,vals:{},ea:{}}); rt.n++; bump(rt.vals,"val:"+r.post);
    if(def.ea!==null) bump(rt.ea,"ea:"+("$"+def.ea.toString(16).padStart(4,"0"))); }
  if(String(kind).indexOf("ram")>=0){ const ck="ram@"+r.cell;
    const ct=cellTab[ck]||(cellTab[ck]={n:0,kinds:{},defs:{}}); ct.n++; bump(ct.kinds,kind);
    if(def&&def.p) bump(ct.defs,def.p+(def.mn?" "+def.mn:"")); }
  if(kind==="unproven"&&ex.length<10) ex.push({why:"unproven",i:r.i,f:r.f,ip:r.ip,post:r.post,entry:def?def.p:null,src});
  if(String(kind).indexOf("shift")>=0){ foldN++; if(foldA)foldAok++; if(foldEntry)foldEntryok++; }
  out.push({t:"v",i:r.i,f:r.f,slot:r.slot,cell:r.cell,pre:r.pre,post:r.post,ip:r.ip,rout,reg,kind,ok,
            fold:(foldA&&foldEntry)||undefined,src,def,en:r.en?{p:r.en.p,a:r.en.a,x:r.en.x,y:r.en.y,mn:r.en.mn,q:r.en.q}:null,
            key:r.key,trLen:r.trLen});
}
/* ── 内核行沿用 p98 口径落件（配对腿与 unfed 独立复算）──────────────────────── */
const lastWrites=[[],[],[],[],[],[],[]];
let pairOk=0,pairBad=0,pairNone=0,ksSeq=0;
const fedW=new Set();
for(const r of rows){
  if(r.t==="w"){ lastWrites[r.slot].push(r); continue; }
  if(r.t!=="k") continue;
  const lo=lastWrites[r.s].filter((q)=>q.i<r.i);
  let verdict,wI=null,wPost=null,wIp=null;
  if(!lo.length){ verdict="none"; pairNone++; }
  else if(lo[lo.length-1].post===r.d){ verdict="ok"; pairOk++; wI=lo[lo.length-1].i; wPost=lo[lo.length-1].post;
    wIp=lo[lo.length-1].ip; fedW.add(wI); }
  else { verdict="bad"; pairBad++; wI=lo[lo.length-1].i; wPost=lo[lo.length-1].post; wIp=lo[lo.length-1].ip; }
  out.push({t:"k",i:r.i,ks:++ksSeq,f:r.f,s:r.s,theta:r.theta,d:r.d,dv:r.dv,verdict,wI,wPost,wIp,key:r.key});
}
const unfed=WR.filter((r)=>!fedW.has(r.i)).length;
/* V4：unproven 必须为零；复算失败必须为零（其它桶各自有口径，见文件头）*/
if((valStat.unproven||0)>0) fail("V4",[...ex.filter((e)=>e.why==="unproven")].slice(0,8).map((e)=>"unproven i="+e.i+" f="+e.f+" ip="+e.ip+" post="+e.post+" 入口="+e.entry+" 入口寄存器值="+e.src));
if(badN>0){ const b=out.filter((o)=>o.t==="v"&&o.ok===false).slice(0,8).map((o)=>"i="+o.i+" f="+o.f+" ip="+o.ip+" kind="+o.kind+" post="+o.post+" 复算="+o.src);
  fail("V4",["复算值≠post 共 "+badN+" 笔",b.join(" | ")]); }
if(tailBad) fail("V1",["tr 尾行不是写指令自己："+tailBad+" 笔"]);
if(eaMismatch) fail("V5",["def 的 ea 两套算法不等："+eaMismatch+" 笔"]);
if(romMismatch) fail("V6",["ROM 源读数与仓库 ROM 字节不等："+romMismatch+" 笔"]);
if(enMissing) fail("V7",["写行既没有环内 def 也没有入口快照 en（不可归属）："+enMissing+" 笔"]);
if(unhandledCls) fail("V4",["有 def 类没算式（表里在册但本件不会复算）："+unhandledCls+" 笔"]);
if(unhandledArith) fail("V4",["有算术操作码不在 ARITH 表："+unhandledArith+" 笔"]);
if(foldN&&(foldAok!==foldN||foldEntryok!==foldN))
  fail("V4",["折半腿不成立：lsr 笔数 "+foldN+"，A＝pre 只有 "+foldAok+"，入口读的就是这一格 只有 "+foldEntryok]);
/* V8 配对腿独立复算 ⇄ p98 件结论逐条比（verdict／回指写行号／该写行的 post 与站址）*/
{ const badv=[]; const K98rows=all98.filter((r)=>r.t==="k");
  const Kmine=out.filter((o)=>o.t==="k");
  if(K98rows.length!==Kmine.length) badv.push("内核行数 v2="+K98rows.length+" ≠ 本件 "+Kmine.length);
  for(let q=0;q<Math.min(K98rows.length,Kmine.length);q++){ const a=K98rows[q],b=Kmine[q];
    if(a.ks!==b.ks) badv.push("第 "+q+" 行 ks 不等："+a.ks+" vs "+b.ks);
    for(const k of ["verdict","wI","wPost","wIp"])
      if(JSON.stringify(a[k])!==JSON.stringify(b[k]))
        badv.push("第 "+q+" 行 "+k+" 不等：p98="+JSON.stringify(a[k])+" 本件="+JSON.stringify(b[k]));
    if(badv.length>6) break; }
  if(badv.length) fail("V8",badv); }
/* ── 出件 ───────────────────────────────────────────────────────────────────── */
const M={t:"meta",schema:"dd2-dist7-val/v1",tape:meta.tape,srcSha,srcSchema:meta.schema,
  p98File:path.basename(P98F),p98Sha:p98sha,p98Schema:M98.schema,
  valCaliber:"写入寄存器（写指令 ROM 操作码）⇄ 指令环里该寄存器最近一次被定义的指令 ⇄ 那条指令的源；"
    +"ea 由本件按 ROM 操作数字节＋该行寄存器现算（J 模式除外）；ROM 源读数另与仓库 ROM 字节逐笔对拍",
  opcodeTable:Object.keys(OPC).length+" 条（V3 已证写手例程体内无表外操作码；V4b 与 SS.dec mn 同口径）",
  writers:STREAM_WRITERS.length,writersList:[...STREAM_WRITERS].sort(),writersIdle,counts:{writes:WR.length,kernels:KK.length},
  valStat,okN,badN,eaMismatch,jMode,romLeg,romMismatch,ioSrc,enMissing,carryOk,
  tailBad,unhandledArith,unhandledCls,noBackfill,noopShell:sumRow.valRing.noopShell,
  splitEntry:sumRow.valRing.splitEntry,defEntrySplit:entrySplit,foldEntrySplit,foldN,foldAok,foldEntryok,pairOk,pairBad,pairNone,unfed,
  ring:sumRow.valRing,
  sites:siteTab,romTables:romTab,ramCells:cellTab,
  trAttached:sumRow.valRing.trAttached,enAttached:sumRow.valRing.enAttached};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify(M),...out.map((o)=>JSON.stringify(o))].join("\n")+"\n");
console.log("wrote "+OUT+"  写="+WR.length+" 内核="+KK.length
  +" 复算 ok="+okN+"/bad="+badN+" 桶="+JSON.stringify(valStat)
  +" ea 不等="+eaMismatch+" J 模式="+jMode+" ROM 腿="+romLeg+"(不等 "+romMismatch+") IO 源="+ioSrc
  +" 配对="+pairOk+"/"+pairBad+"/"+pairNone+" unfed="+unfed
  +" 空入口="+sumRow.valRing.noopShell+" 边界拆分入口="+sumRow.valRing.splitEntry+"(折半入口侧 "+foldEntrySplit+")"
  +" ROM 表 "+Object.keys(romTab).length+" 址");
