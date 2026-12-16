"use strict";
/* P5b113 取证量具（只读＋注入档，两档各自独立立证人）：
 *
 * 档 A --walk：静态走查 15 关脚本指针表，逐关打印 op 序列与每条记录的 rec[$0B]，
 *   并标出 op $14（cmd_boss_init_91f2）与 rec[$0B]==$11（advance_findings 里那条
 *   "实体类型 $11"）出现的位置。bank 解析＝按一级表签名的**全 ROM 唯一命中点**锚定
 *   （签名 4b 99 7b 99 …，命中 phys$1992d），故 logical $8000/$A000 两窗分别落
 *   phys$18000/phys$1a000；不靠"当前映射"猜，也不按"$A000 窗＝bank5"硬算。
 *   证人只到"哪个字节在哪一关脚本第几条"，不声称它在玩法上是什么。
 *
 * 档 B --tape=<注入带>：重放带子，从 --from= 帧起按 --mode= 覆盖 P1 输入
 *   （idle＝双手柄全负／rt＝按住右／ltrt＝左右交替／keep＝不改输入），
 *   逐帧记挂位门字段（$D0:$D1、$039B、$0435、$065F、$F5、$F9、$0423/$0424、
 *   $042A、槽占用签名）。poke 在 frame() 之后注入（machine_xcheck 同语义）。
 *   只观测不 poke 除带内自带注入之外的一切。
 *
 * 用法：
 *   node tools/p113_boss_gate.js --walk
 *   node tools/p113_boss_gate.js --tape=evidence/p5b113_tape_bossinj_s3.json \
 *        --from=23850 --frames=4000 --mode=idle --out=/tmp/p5b113_channel.jsonl
 */
const fs=require("fs"),path=require("path");
const W=path.join(__dirname,"..");
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const has=k=>process.argv.some(a=>a===("--"+k));
const readRom=require(path.join(__dirname,"rom_image.js")).readRom;

if(has("walk")){
  const P0=readRom([]).slice(16);
  const sig=[0x4b,0x99,0x7b,0x99,0xad,0x99,0xbf,0x99,0xe9,0x99,0xf3,0x99,0x25,0x9a,0x37,0x9a];
  const hits=[];
  outer: for(let i=0;i+sig.length<=P0.length;i++){
    for(let k=0;k<sig.length;k++) if(P0[i+k]!==sig[k]) continue outer; hits.push(i);
  }
  console.log("一级表签名 $992d 全 ROM 命中",hits.map(h=>"ph$"+h.toString(16)).join(",")||"无");
  if(hits.length!==1){ console.log("★命中不唯一＝本档锚点失效，请回退到运行时 physOf 口径"); process.exit(1); }
  const lo=hits[0]-(0x992d-0x8000);           // logical $8000 窗起点在文件里的偏移
  const rd=a=>{ if(a>=0x8000&&a<=0x9fff) return P0[lo+(a-0x8000)];
                if(a>=0xa000&&a<=0xbfff) return P0[lo+0x2000+(a-0xa000)]; return -1; };
  const rw=a=>{const l=rd(a),h=rd(a+1);return (l<0||h<0)?-1:l|(h<<8);};
  for(let st=0;st<15;st++){
    const b0=rw(0x992d+2*st), b1=rw(0x992d+2*(st+1));
    if(!(b0>=0x8000&&b1>b0&&b1-b0<600)){ console.log("stage",st,"base $"+b0.toString(16),"BADSPAN"); continue; }
    const len=(b1-b0)/2, ops=[], types=new Set(), hits14=[], hits11=[];
    for(let i=0;i<len;i++){
      const p=rw(b0+2*i); if(p<0x8000){ops.push("??");continue;}
      const op=rd(p), t=rd(p+0x0b); ops.push(op.toString(16));
      if(op===0x14) hits14.push(i+"@$"+p.toString(16));
      if(t>=0) types.add(t);
      if(t===0x11) hits11.push(i+"@$"+p.toString(16));
    }
    console.log("stage",String(st).padStart(2),"len",String(len).padStart(2),"ops",ops.join(" "));
    console.log("        rec[$0B] 值域",[...types].sort((a,b)=>a-b).map(x=>x.toString(16)).join(" "),
                "| op$14:",hits14.join(",")||"-","| rec[$0B]==$11:",hits11.join(",")||"-");
  }
  process.exit(0);
}

const TAPE=arg("tape","");
if(!TAPE){ console.log("需要 --walk 或 --tape="); process.exit(2); }
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const MODS=require(path.join(W,"idiom/index.js"));
const GEN=path.join(W,"game/gen/dd2.prg.gen.js");
const MODE=arg("mode","idle"), F0=parseInt(arg("from","23850"),10),
      NF=parseInt(arg("frames","4000"),10), OUT=arg("out","");
let m,ram;
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem; }
boot();
const doc=JSON.parse(fs.readFileSync(path.isAbsolute(TAPE)?TAPE:path.join(W,TAPE),"utf8"));
const frames=doc.frames||[], pokes=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),
      resets=new Set(doc.resets||[]);
const A={d0:0xd0,d1:0xd1,c39b:0x039b,c435:0x0435,v65f:0x065f,f5:0xf5,f9:0xf9,c422:0x0422,
  c423:0x0423,c424:0x0424,c42a:0x042a,c420:0x0420,c425:0x0425,c480:0x0480,c481:0x0481,
  x16:0x0077,x24:0x0080};
const rows=[]; let first39b=null, maxd1=0, max39b=0;
for(let f=0;f<F0+NF;f++){
  if(resets.has(f)) boot();
  let b=frames[f]|0;
  if(f>=F0) b = MODE==="idle"?0 : MODE==="rt"?3 : MODE==="ltrt"?(((f>>4)&1)?3:4) : b;
  m.setButtons(1,b); m.frame();
  if(pokes.has(f)) for(const [a,v] of pokes.get(f)) ram[a]=v;
  if(f>=F0){
    const r={f}; for(const k in A) r[k]=ram[A[k]];
    r.slots=[]; for(let s=0;s<7;s++) if(ram[0x3c+s]&0x80) r.slots.push([s,ram[0xbf+s],ram[0x43+s],ram[0x77+s]]);
    if(first39b===null&&ram[0x039b]>0) first39b=f;
    if(ram[0x039b]>max39b) max39b=ram[0x039b];
    if(ram[0xd1]>maxd1) maxd1=ram[0xd1];
    rows.push(r);
  }
}
if(OUT) fs.writeFileSync(OUT,rows.map(r=>JSON.stringify(r)).join("\n")+"\n");
const last=rows[rows.length-1];
const sig={}; for(const r of rows) for(const s of r.slots){const k="s"+s[0]+"/bf"+s[1].toString(16)+"/i"+s[2].toString(16);sig[k]=(sig[k]||0)+1;}
console.log(JSON.stringify({tape:TAPE,mode:MODE,n:rows.length,first39b,max39b,maxd1,
  end:{f:last.f,d1:last.d1,c39b:last.c39b,c435:last.c435,v65f:last.v65f,step:last.c423,op:last.c424,
       f5:last.f5,c42a:last.c42a,c425:last.c425,c480:last.c480},
  slotSignatures:sig},null,1));
