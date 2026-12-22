// P-Z5 menu-window digest gate: V-a control leg + V-d readiness, with teeth battery.
// usage: node pz5_menu_gate.js role=collect rom=<file> out=<jsonl> [maxf=900] [root=<dd2 dir>]
//        node pz5_menu_gate.js role=compare a=<jsonl> b=<jsonl>
//        node pz5_menu_gate.js role=battery [root=..] [rom0=..] [ctrl=..] [interp=1]
"use strict";
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const a=(k,d)=>{const s=process.argv.find(x=>x.startsWith(k+"="));return s?s.slice(k.length+1):d;};
const ROOT=a("root",path.join(__dirname,"../.."));
const ROLE=a("role"), MAXF=+a("maxf","900");
const ROM0=a("rom0","/tmp/fc_roms/ROM/0763/Double Dragon II (U) (PRG0) [!].nes");
const sha1=b=>crypto.createHash("sha1").update(b).digest("hex").slice(0,12);
const RI=require(ROOT+"/workshop/tools/rom_image.js");
function replay(rom,out,maxf,interp){
  // rom: null=gen 重建原图（md5 校验）; 文件路径=派生/突变件
  const buf=rom?Buffer.from(fs.readFileSync(rom)):RI.buildRom();
  const m=new (require(ROOT+"/workshop/boards/dd2/machine.js").Machine)(buf);
  if(!interp) m.enableCompiled(ROOT+"/gen/dd2.prg.gen.js",{codeConst:ROOT+"/gen/dd2.codeconst.gen.js",ranges:ROOT+"/gen/dd2.code.ranges.json",erase:true,idiom:require(ROOT+"/idiom/index.js")});
  const doc=JSON.parse(fs.readFileSync(path.join(ROOT,"workshop/tapes","tape_play_l4.json"),"utf8"));
  const keys=doc.frames.map((v,f)=>(v&&f<=210)?(v|0):0); // keep the f205 Start that enters the menu
  const lines=[];
  for(let f=0;f<=maxf;f++){
    m.setButtons(1,keys[f]|0); m.frame();
    const v=m.ppu.vramMem;
    lines.push(JSON.stringify({f,oam:sha1(m.bus.mem.subarray(0x200,0x300)),nt0:sha1(v.subarray(0x2000,0x23C0)),
      attr:sha1(v.subarray(0x23C0,0x2400)),pal:sha1(v.subarray(0x3F00,0x3F20)),win:m.mmc3.chr.join(",")}));
  }
  fs.writeFileSync(out,lines.join("\n")+"\n");
}
function load(p){return fs.readFileSync(p,"utf8").trim().split("\n").map(JSON.parse);}
function cmp(A,B,label){
  let first=null,n=0;const per={oam:0,nt0:0,attr:0,pal:0,win:0};
  const nmax=Math.max(A.length,B.length);
  for(let i=0;i<nmax;i++){const x=A[i],y=B[i];
    if(!x||!y||x.oam!==y.oam||x.nt0!==y.nt0||x.attr!==y.attr||x.pal!==y.pal||x.win!==y.win){
      n++;for(const k of Object.keys(per))if(!x||!y||x[k]!==y[k])per[k]++;
      if(!first)first=`f${i} `+(x&&y?Object.keys(per).filter(k=>x[k]!==y[k]).join("+"):"len");}}
  console.log(label+": frames="+nmax+" diffFrames="+n+(first?" first="+first:"")+" per="+JSON.stringify(per));
  return n;
}
if(ROLE==="collect"){ replay(a("rom"),a("out"),MAXF,a("interp")=="1"); console.log("collected",a("out"),"maxf",MAXF,"rom",a("rom")); }
else if(ROLE==="compare"){ cmp(load(a("a")),load(a("b")),"compare"); }
else if(ROLE==="battery"){
  const INTERP=(a("interp")=="1");
  const os=require("os");const dir=fs.mkdtempSync(path.join(os.tmpdir(),"pz5b-"));
  const J=(n)=>path.join(dir,n);
  // GREEN control: header-only derived ROM must equal original in menu window
  replay(null,J("orig.jsonl"),MAXF,INTERP);
  replay(a("ctrl",path.join(__dirname,"out/dd2_link_ext_ctrl.nes")),J("ctrl.jsonl"),MAXF,INTERP);
  // RED1: mutate menu string "1P PLAY"->"1Q PLAY" (ph$1f740 'P' 0x50->0x51: fileOff=16+0x1f741... see notes; use search)
  const base=RI.buildRom(); // = 原 ROM 逐位（md5 已校验）
  // 字符串有两份拷贝（attract 组 ph$1f73d / menu 组 ph$1f79a）——各做一个突变件
  const idxs=[];const pat=Buffer.from("1P PLAY");
  for(let i=16+0x1f700;i<16+0x1f800;i++) if(base.subarray(i,i+7).equals(pat))idxs.push(i);
  if(idxs.length<2)throw "expect >=2 copies of 1P PLAY, got "+idxs.length;
  const buf=Buffer.from(base); buf[idxs[0]+1]^=0x01; fs.writeFileSync(J("mut1.nes"),buf);  // copy A 'P'->'Q'
  const buf1b=Buffer.from(base); buf1b[idxs[1]+1]^=0x01; fs.writeFileSync(J("mut1b.nes"),buf1b); // copy B
  // RED2: cursor table entry lo byte ph$1f568 +1 (fileOff=16+ph)
  const buf2=Buffer.from(base); buf2[16+0x1f568]+=1; fs.writeFileSync(J("mut2.nes"),buf2);
  replay(J("mut1.nes"),J("m1.jsonl"),MAXF,INTERP);
  replay(J("mut1b.nes"),J("m1b.jsonl"),MAXF,INTERP);
  replay(J("mut2.nes"),J("m2.jsonl"),MAXF,INTERP);
  const g=cmp(load(J("orig.jsonl")),load(J("ctrl.jsonl")),"B1 GREEN orig-vs-ctrl(expect 0)");
  const r1=cmp(load(J("orig.jsonl")),load(J("m1.jsonl")),"B2 "+(INTERP?"RED":"??  ")+"  string-copyA");
  const r1b=cmp(load(J("orig.jsonl")),load(J("m1b.jsonl")),"B2b "+(INTERP?"RED":"??  ")+" string-copyB(menu组)");
  const r2=cmp(load(J("orig.jsonl")),load(J("m2.jsonl")),"B3 RED   cursorTable-mut(expect >0)");
  // 机理（notes-pZ5 §坑账）：字符串字节被 gen 编译扫描吞进 codeconst 冻结常数表
  // （gen/dd2.codeconst.gen.js 在 0x1f796..0x1f7ba 段镜像 "1P PLAY" 等字节；cc[ph]=十进制字节值≠-1），
  // 编译档执行读 JS 立即数、不读 RAM ⇒ ROM 缓冲改字符串在编译档必然不可见＝REGISTER（按 gen 版本成立，
  // 非量具缺陷）；解释档（interp=1，不 enableCompiled）同一突变应红＝本电池 B2/B2b 的牙只在那儿生效。
  // copy0(attract 组)在 f<=900 窗内本就没有读者（interp 实测 0 差＝负面读数，不是漏检；读者在未跑到窗口，未观测≠不可能）
  const strTeeth=INTERP?(r1b>0&&r1===0):(r1===0&&r1b===0);
  const ok=(g===0&&r2>0&&strTeeth);
  console.log("BATTERY("+(INTERP?"interp":"compiled")+"):",ok?(INTERP?"CAUGHT3(1G+2R)+REGISTER1(copy0 窗内无读者=负面) PASS":"CAUGHT2(1G+1R)+REGISTER2(编译档字符串冻结=机理预期) PASS"):"FAIL","dir",dir);
  if(!INTERP){ // 承重件=出厂编译档；interp 件只进电池日志不落 dumps
    fs.copyFileSync(J("orig.jsonl"),path.join(__dirname,"dumps/pz5_gate_orig.jsonl"));
    fs.copyFileSync(J("ctrl.jsonl"),path.join(__dirname,"dumps/pz5_gate_ctrl.jsonl"));
  }
}else console.log("role?");
