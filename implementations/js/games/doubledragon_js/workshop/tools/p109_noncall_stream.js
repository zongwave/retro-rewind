"use strict";
/* P5b110 非调用现场站第 0 层残值现产流（纯取证·零规则：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表件一字未动、sabotage 区零改动零 stage）
 *
 * 一条问题（＝p108 台账⑤第二条）：两个站 ph$121e5（main_slot_scan_a1d3，第 0 层三带全 stkwin）与
 *   ph$1e923（cmd_sprite_delta，三带全 below8k）在 p108 口径下没有 JSR 调用现场。本件对这两个站
 *   改抓 SP＋栈页 16 字节原始窗口＋零页现场＋门计数增量，把「栈顶到底是什么」交给通道与独立复算。
 * 口径边界（照抄 p108 在册陷阱）：
 *   ① 钩只在编译块入口生效（P5b12 派发口径）；pokes 不经通道（同 p101/p104/p107/p108）。
 *   ② $E000-$FFFF 运行时字节读不出真码；跳板/上游归属只走静态例程段表，本流不做归属判断。
 *   ③ 门钩只计数，不改状态；两站现场快照全部只读。
 * 用法: node tools/p109_noncall_stream.js --tape tape_play1 --frames 6000 --out /tmp/p109/A.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const ROMMD5="b83eaf48d6047101ad604c830ba44e3a";
const SS=require("./selector_static.js");
if(!HAS("--tape")||!HAS("--frames")||!HAS("--out")) throw new Error("必须给 --tape --frames --out（现产流不入库，落 /tmp）");
const TAPE=arg("--tape",""),FRAMES=parseInt(arg("--frames"),10),OUT=arg("--out","");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数");
const ROMBUF=require("./rom_image.js").readRom([]);
const md5rom=crypto.createHash("md5").update(ROMBUF).digest("hex");
if(md5rom!==ROMMD5) throw new Error("ROM md5="+md5rom+" ≠ 钉 "+ROMMD5);
const P=Buffer.from(ROMBUF).subarray(16);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
/* 两站定义：装载站 ip ⇄ 钩点（装载＋消费笔的块入口，同 p108 挂 cmpPh）；字节自检防漂移 */
function chk(ph,mn,bytes){ for(let k=0;k<bytes.length;k++) if(P[ph+k]!==bytes[k])
  throw new Error(hex5(ph)+" 字节自检失败：+"+k+" = "+P[ph+k].toString(16)+" ≠ "+bytes[k].toString(16)); }
const ST=[
  {ip:0x121e5,hook:0x121e7,rout:"main_slot_scan_a1d3",
   bytes:[0xb5,0xc1,0xc9,0x1e,0xf0]},   // lda $c1,X｜cmp #$1e｜beq（装载＋消费＋分支前奏）
  {ip:0x1e923,hook:0x1e925,rout:"cmd_sprite_delta",
   bytes:[0xb4,0xbf,0xc0,0x02,0x90]}];  // ldy $bf,X｜cpy #$02｜bcc
for(const s of ST) chk(s.ip,s.rout,s.bytes);
/* 门（全静态自检：字节必须如反汇编所引） */
const GATES=[
  {n:"stub",  ph:0x10003,bytes:[0x4c,0xc8,0xa1]},          // jmp $a1c8（bank4 跳板）
  {n:"gate",  ph:0x121c8,bytes:[0x8a,0x48,0x98,0x48]},     // txa pha tya pha（X/Y 保存门）
  {n:"sweep", ph:0x18048,bytes:[0x20,0x52,0xfc]},          // jsr $fc52（bank6 扫尾前导）
  {n:"shim",  ph:0x1fc52,bytes:[0xad,0xff,0xbf,0x48]},     // lda $bfff pha（远跳垫片）
  {n:"rec",   ph:0x1e7a2,bytes:[0xad,0xff,0xbf,0x48]},     // lda $bfff pha（screenoff_records_e7a2 前言）
  {n:"jsr108",ph:0x1e85c,bytes:[0x20,0x6c,0xe8]},          // jsr $e86c（collect_sort_entities 环消费）
  {n:"ring",  ph:0x1e871,bytes:[0xa0,0x00]},               // ldy #$00（cmd_fetch_dispatch）
  {n:"delta", ph:0x1e90b,bytes:[0xb1,0x29]},               // lda ($29),Y（cmd_sprite_delta 入口）
  {n:"nestA", ph:0x1e8fd,bytes:[0x20,0x6c,0xe8]},          // jsr $e86c（cmd_nested_stream）
  {n:"nestD", ph:0x1e96b,bytes:[0x20,0x6c,0xe8]}];         // jsr $e86c（cmd_sprite_delta 嵌套）
for(const g of GATES) chk(g.ph,g.n,g.bytes);
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(W,"../idiom/index.js")),erase:true});
const m=ours.bus.mem,cpu=ours.cpu,bus=ours.bus;
const hooksAt={},installed=[],missing=[];
const hookAt=(ph,fn)=>{(hooksAt[ph]=hooksAt[ph]||[]).push(fn);};
const install=(ph)=>{const base=cpu.compiled[ph];if(typeof base!=="function"){missing.push(hex5(ph));return false;}
  let cur=base;for(const f of (hooksAt[ph]||[])){const orig=cur;cur=(c)=>f(c,orig);}
  cpu.compiled[ph]=cur;installed.push(ph);return true;};
let frame=0,seq=0;
const GC={};for(const g of GATES)GC[g.n]=0;
const EV=[];
for(const g of GATES) hookAt(g.ph,(c,orig)=>{GC[g.n]++;return orig(c);});
const snapG={};
for(const s of ST){ const last={};
  hookAt(s.hook,(c,orig)=>{const sp=c.sp&0xff;
    const stk=[];for(let k=0;k<16;k++)stk.push(m[0x0100+((sp+k)&0xff)]);
    const d={};for(const g of GATES){d[g.n]=GC[g.n]-(last[g.n]||0);last[g.n]=GC[g.n];}
    EV.push({t:"c",i:++seq,f:frame,ip:hex5(s.ip),sp,a:c.a&0xff,x:c.x&0xff,y:c.y&0xff,pc:c.pc&0xffff,
      stk,z1a:m[0x1a],z1d:m[0x1d],z1e:m[0x1e],z29:m[0x29],z2a:m[0x2a],z2b:m[0x2b],z2c:m[0x2c],
      z3b:m[0x3b],q4a7:m[0x4a7]|(m[0x4a8]<<8),g:d});
    for(const g of GATES) (snapG[hex5(s.ip)]=snapG[hex5(s.ip)]||{})[g.n]=GC[g.n];
    return orig(c);});}
for(const ph of Object.keys(hooksAt).map(Number)) install(ph);
if(missing.length) throw new Error("钩装不上："+missing.join(","));
const tp=path.join(W,"tapes/"+TAPE+".json");
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(tp)).digest("hex");
const doc=JSON.parse(fs.readFileSync(tp,"utf8"));
const full=(doc.frames||[]).length, budget=Math.min(full,FRAMES);
const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
let pokeN=0;
for(;frame<budget;frame++){
  if(frame<doc.frames.length) bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk){ pokeN++; for(const [a,v] of pk) m[a]=v; }
  ours.frame(); }
const evSha=crypto.createHash("sha256").update(EV.map((e)=>JSON.stringify(e)).join("\n")).digest("hex");
const IDDIR=path.join(W,"..","idiom");
const ih=crypto.createHash("sha256");
for(const f of fs.readdirSync(IDDIR).filter((f)=>/\.js$/.test(f)).sort()){ih.update(f+"\0");ih.update(fs.readFileSync(path.join(IDDIR,f)));}
const L=[JSON.stringify({t:"meta",schema:"dd2-noncall/v1",tape:TAPE,srcSha,romMd5:ROMMD5,
  budget,framesFull:full,hooks:installed.length,missing,pokeN,stations:ST.map(s=>hex5(s.ip)),
  gates:GATES.map(g=>({n:g.n,ph:hex5(g.ph)})),gateTot:GC,srcShaTool:"p109",
  idiomSrcSha:ih.digest("hex")})];
for(const e of EV) L.push(JSON.stringify(e));
const tail={};for(const ip in snapG){tail[ip]={};for(const g in snapG[ip])tail[ip][g]=GC[g]-snapG[ip][g];}
L.push(JSON.stringify({t:"sum",ev:EV.length,evSha,tail}));
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,L.join("\n")+"\n");
console.log("wrote "+OUT+" 帧="+budget+" 挂上="+installed.length+" C="+EV.length+
  " pokes="+pokeN+" gates="+JSON.stringify(GC)+" evSha="+evSha.slice(0,16));
