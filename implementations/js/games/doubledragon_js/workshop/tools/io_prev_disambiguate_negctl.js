"use strict";
/* P5c15 add19 反向验证件（io_prev_disambiguate_negctl；通道一字未动）
 * ────────────────────────────────────────────────────────────────────────────────
 * 主件 io_prev_disambiguate.js 里同时有两种检查：对 boards/dd2/memory.js 的源码结构守卫（正则），
 * 和对读回行为的动态断言。源码守卫只看文本，行为被改坏而文本没改时它看不见——
 * 本件就是去制造这种情形：在子进程里把参照实现改坏两处，再跑主件，看主件是不是真的会红。
 *   破坏①  _regLoad 的 APU 写只读口不再返回总线锁存，改成返回 openBus 锁存；
 *   ②  Bus.read 的 $4015 分支改成「应答顺手驱动总线」（参照实现本来不驱动）。
 * 验收（本件自己也要能被推翻）：主件退出码必须＝1；必须红在这三条动态断言上——
 *   FLOAT 组读回＝读前 dataBus ／ A 族现场落点自证 ／ rd$4015 那笔没驱动总线；
 *   同时四条源码结构守卫必须还是 PASS（＝静态守卫确实看不见这个破坏）；
 *   输出里不许出现「本件 PASS」。少一条本件就报 FAIL。
 * 边界：改坏的是参照实现，不是主件；本件不写盘、不碰通道、不命名 R-*。
 * 用法：node tools/io_prev_disambiguate_negctl.js */
const cp=require("child_process"),path=require("path");
const SELF=path.resolve(process.argv[1]);
const TOOL=path.join(__dirname,"io_prev_disambiguate.js");

if(process.env.A19_NEGCTL==="1"){
  /* 子进程分支：只装钩子，装完交回给 node 去跑命令行里的主件 */
  const Module=require("module");
  const origLoad=Module._load;
  Module._load=function(request){
    const m=origLoad.apply(this,arguments);
    if(typeof request==="string"&&/memory\.js$/.test(request)&&m&&m.Bus&&m.IRQ_SOURCE_MAPPER!==undefined&&!m.Bus.__negctl){
      const B=m.Bus;B.__negctl=true;
      const oRL=B.prototype._regLoad;
      B.prototype._regLoad=function(addr){
        if(addr>=0x4000&&addr!==0x4015&&addr!==0x4016&&addr!==0x4017) return this.ppu.openBus&0xff;
        return oRL.call(this,addr);};
      const oR=B.prototype.read;
      B.prototype.read=function(addr,cv){
        const v=oR.call(this,addr,cv);
        if(addr===0x4015) this.dataBus=v&0xff;
        return v;};
    }
    return m;};
}else{
  const r=cp.spawnSync(process.execPath,["-r",SELF,TOOL],
    {encoding:"utf8",env:Object.assign({},process.env,{A19_NEGCTL:"1"}),cwd:path.join(__dirname,"..")});
  const out=r.stdout||"";
  const lines=out.split("\n");
  const red=lines.filter((l)=>l.indexOf("  FAIL  ")===0);
  const WANT=[
    "FLOAT 组（APU 写只读口）每一条实读都必须＝读前 dataBus",
    "A 族现场落点自证",
    "动态证据（不只是源码形状）：rd$4015 现场里 $4015 那一笔"];
  const guards=lines.filter((l)=>l.indexOf("源码结构守卫：")>=0);
  const guardsRed=guards.filter((l)=>l.indexOf("FAIL")>=0);
  const res=[];
  const ck=(ok,msg)=>res.push({ok:!!ok,msg:msg});
  ck(out.length>2000,"子进程必须有实质输出（实测 "+out.length+" 字符；第二遍跑之前先核非空，"
    +"否则空文件跟空文件 cmp 也报相同）＝主件压根没跑起来，本件的裁决是空的");
  ck(r.status===1,"改坏参照实现后主件退出码必须＝1（实测 "+r.status
    +"）＝还是 0 就说明主件的断言根本没在管这段行为，它那张表是恒真的");
  ck(out.indexOf("本件 PASS")<0,"改坏后主件输出里不许出现「本件 PASS」（实测出现 "
    +out.split("\n").filter((l)=>l.indexOf("本件 PASS")>=0).length+" 行）");
  for(const w of WANT) ck(red.some((l)=>l.indexOf(w)>=0),"必须红在这条上：「"+w
    +"」（实测红 "+red.length+" 条里 "+(red.some((l)=>l.indexOf(w)>=0)?"有":"没有")
    +"）＝这条不红，说明主件对应的动态检查是摆设");
  ck(guards.length>=4&&guardsRed.length===0,"四条源码结构守卫在破坏下必须仍然 PASS（实得守卫行 "
    +guards.length+" 行，其中红 "+guardsRed.length+" 行）＝这正是本件要证的事："
    +"静态守卫只读文本，行为被换掉它不会响；能响的只有动态断言");
  const extra=red.filter((l)=>!WANT.some((w)=>l.indexOf(w)>=0));
  const rep=[];
  rep.push("# P5c15 add19 反向验证件·读数（重跑：node tools/io_prev_disambiguate_negctl.js）");
  rep.push("# 做法：子进程里用 Module._load 钩子把 boards/dd2/memory.js 的 Bus 改坏两处，再用 -r 装钩子跑主件。");
  rep.push("#   破坏① APU 写只读口的 _regLoad 默认分支：dataBus 锁存 → openBus 锁存；");
  rep.push("#   破坏② Bus.read 的 $4015 分支：应答不上总线 → 应答顺手写 dataBus。");
  rep.push("# 钩子只活在子进程里；主件本身、通道、golden、闸门文本一字未动。");
  rep.push("");
  rep.push("[子进程退出码] "+r.status+"（stdout "+out.length+" 字符；stderr "+(r.stderr||"").length+" 字符）");
  rep.push("[主件红掉的断言] 共 "+red.length+" 条");
  for(const l of red) rep.push("  · "+l.replace(/^  FAIL  /,"").slice(0,150));
  rep.push("[源码结构守卫行] 共 "+guards.length+" 行，其中 FAIL "+guardsRed.length+" 行（本件要的就是这一项为 0）");
  for(const l of guards) rep.push("  "+l.trim().slice(0,120));
  rep.push("[除三条指定断言外还红了的] "+extra.length+" 条（多红不算失败，列出来供核对破坏的连带影响）");
  for(const l of extra) rep.push("  · "+l.replace(/^  FAIL  /,"").slice(0,150));
  rep.push("");
  rep.push("[本件验收]");
  for(const x of res) rep.push("  "+(x.ok?"PASS":"FAIL")+"  "+x.msg);
  const bad=res.filter((x)=>!x.ok);
  rep.push("");
  if(bad.length){ rep.push("本件 FAIL：反向验证件没达到验收——主件对改坏的参照实现没有反应到预期位置。"); }
  else rep.push("本件 PASS：主件的动态断言确实咬得住被改坏的参照实现，而源码结构守卫对此完全无感。");
  process.stdout.write(rep.join("\n")+"\n");
  if(bad.length) process.exit(1);
}
