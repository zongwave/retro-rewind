"use strict";
/* 反应式推关 bot（b108 收编，源自 /tmp/v60 bot6-9 迭代）：
 * 编译+地道层下自动开局→战斗→死亡→CONTINUE 重开，纯控制器带（无 poke）。
 * 策略：默认向右推关；只打同行(|dy|<24)敌人；贴脸交替 A/B（永不同帧——
 *   A+B 同帧会触发调试选关屏 SEL 族，教训见 HANDOFF b108）；
 *   跨行敌仅在 |dx|<80 时对齐行。死亡判定=槽0占用标志清0 → 重开模板。
 * 看门狗：全槽坐标冻结>1500f 且仍在局内 ⇒ 升级输入梯(Start→B→方向→全循环)。
 * 用法: node tools/bot_play.js <frames> <out-tape.json> [hotmap.bin] [seed] [level]
 * 输出: tape JSON {frames:[...],pokes:[...]}（可直接进 machine_xcheck / hotmap）
 * level(可选)：跳关到关卡号 $0422=level。b109 实锤=只在**初始化窗口**
 *   (冷启动 f2600-3210，进关初始化链读取之前) poke 才换关；局中 poke 仅改计数不换关。
 *   有效值须实测（$0422=2 曾 KIL 崩，3/5 正常）。tape 落 pokes 字段，machine_xcheck
 *   双侧同帧注入 ⇒ 跳关保真受对拍闸门保护。
 *      + 可选 hotmap.bin（Float64Array phys 直方图，同 hotmap.js 口径）
 * 口径: 输入 bits=标准 NES(A=bit0…Start=bit3)，经 m.setButtons(1,bits)；
 *      槽0=玩家 X=($80,$77),Y=($92,$89)；占用=$3C,x bit7。
 * 已验证: bot8 冒烟带 15000f machine_xcheck state 级 PASS（golden 同冻结=
 *      原版死亡序列行为，非复刻 bug）。*/
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const L=parseInt(process.argv[2],10), OUT=process.argv[3];
const HMT=process.argv[4]||null, SEED=parseInt(process.argv[5]||"11",10);
const LEVEL=process.argv[6]?parseInt(process.argv[6],10):null;
const pokes=[]; // {frame,writes:[[addr,byte]]}
if(!L||!OUT) throw new Error("用法: bot_play.js <frames> <out.json> [hotmap.bin] [seed]");
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};}
const rnd=mulberry32(SEED);
const hist=new Float64Array(1<<17);
let m,ram;
function boot(){
 // 每次 boot 重取净 ROM：enableCompiled(erase) 原地抹共享 buffer，软锁重启用旧 buffer=读表全 0xFF(见 machine_xcheck 同款修复)。
 m=new Machine(require(path.join(WS,"tools/rom_image.js")).readRom([]));
 m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
  codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(WS,"game/gen/dd2.code.ranges.json"), erase:true, idiom:MODS});
 const orig=m.cpu.physOf.bind(m.cpu); m.cpu.physOf=(a)=>{const ph=orig(a);if(ph>=0)hist[ph]++;return ph;};
 ram=m.bus.mem;
}
boot();
/* 软锁脱离：控制器无法复位 NES ⇒ harness 冷重启（帧 F 前重开机器）。
 * tape 落 "resets":[F,...]，machine_xcheck 支持同名注入（双侧同帧重启，lock-step 不变）。*/
const resets=[];
const A=1,B=2,SEL=4,STA=8,UP=16,DN=32,LF=64,RT=128;
const tape=[]; const s8=v=>v<<24>>24;
const PATTERNS=[[["Start"]],[["B"]],[["UP"],["DN"],["RT"],["LF"]],
 [["A"],["B"],["RT"],["LF"],["DN"],["UP"],["Start"],["RT|A"],["LF|B"],["STA|RT"],["DN|Start"]]];
const BTN={Start:STA,A,B:2,RT,DN,LF,UP};
function patInput(f,idx){const g=PATTERNS[idx];const k=g[Math.floor(f/120)%g.length][0];return BTN[k]||0;}
let rt=-1,prevMode=-1,walkT=0,wdir=RT,lastSig="",freezeT=0,watchdog=-1,wStart=0;
let pxStuck=0,lastPxKey="",climbT=-1,climbN=0,cntSame=0,cntCross=0,cntWalk=0,cntClimb=0; // b109: px 卡死探测+爬梯脱困
let lastSameIdx=-1,fightT=0; const blacklist=new Array(7).fill(0); let winX=0,winF=0,noAdvN=0,forceRT=0; // 惰性目标(掉落实体/拾取物)拉黑：f55000 实锤 bot 对脚边物体连打 8k 帧
let deaths=0,entries=0,maxX=0,wdCycles=0,softlock=false,resetBase=0,rt0=null;
function sig(){let s="";for(let i=0;i<7;i++)s+=ram[0x77+i]+","+ram[0x89+i]+";";return s;}
function restartInput(f,t){
  let inp=0;
  if(rt===0||rt===-2){ // 冷启动菜单模板（b97 实证节奏）；rt=-2=reset 后相对时间
    const b=rt===0?0:rt;
    for(const [s,d] of [[1300,4],[1330,4],[1360,4],[1390,4],[1420,4],[2700,6]]) if(f>=b+s&&f<b+s+d) inp|=STA;
    if(f>=b+3000&&f<=b+4600&&(f-b)%400<6) inp|=STA; return inp;}
  if(t>=200&&t<204) inp|=STA;                                  // CONTINUE 尝试
  for(const s of [1200,2500,3800,5100,6400]) if(t>=s&&t<s+4) inp|=STA; // 菜单导航
  if(t>=7500&&t<7506) inp|=STA;                                // 1P PLAY 确认
  if(t>=7800&&t<=9400&&t%400<6) inp|=STA;                      // 剧情页翻页
  return inp;
}
for(let f=0;f<L;f++){
  let inp=0;
  const inGame=(ram[0x3c]&0x80)!==0;
  const m420=ram[0x420];
  if(m420!==prevMode){console.log("f"+f+" mode 0x"+m420.toString(16));prevMode=m420;}
  const s=sig(); if(s!==lastSig){freezeT=0;if(watchdog>=0&&f-wStart>2400){watchdog=-1;}lastSig=s;} else freezeT++;
  if(freezeT>1500&&watchdog<0&&inGame){watchdog=0;wStart=f;wdCycles++;console.log("f"+f+" !!WD mode0x"+m420.toString(16));}
  if(!inGame){
    if(rt<0&&rt!==-2){rt=f;deaths++;if(rt0===null)rt0=f;console.log("f"+f+" out of game (dies="+deaths+")");}
    else if(rt===-2&&f-rt<1300){ /* reset 冷启动等待窗口内不覆盖 */ }
    else if(rt===-2&&f>=rt+6200){rt=f;} // 冷启动模板走完仍未进局 → 当普通重开重来
    watchdog=-1; inp=restartInput(f,f-rt);
    if(rt>=0&&f-rt>10000){rt=f;}
  } else if(watchdog>=0){
    const tier=Math.min(Math.floor((f-wStart)/3600),3);
    inp=(f-wStart)%120<100?patInput(f,tier):0;
    if(f-wStart>28800){wStart=f;} if(wdCycles>2){softlock=true;}
  } else {
    if(rt!==-1){entries++;console.log("f"+f+" ENTER game");rt=-1;pxStuck=0;lastPxKey="";climbT=-1;blacklist.fill(0);fightT=0;lastSameIdx=-1;noAdvN=0;forceRT=0;winX=(ram[0x80]<=3)?((ram[0x80]<<8)|ram[0x77]):-1;winF=f;}
    const px=ram[0x77], py=ram[0x89];
    if(ram[0x80]<=3){ const x16=(ram[0x80]<<8)|px; if(x16>maxX)maxX=x16; } // hi>3=瞬态垃圾(含 0xFF)
    // 推进停滞窗(b109r3)：1800f 内 x16 无右向新高 ⇒ 不分类实体，直接升级脱困
    {const x16=(ram[0x80]<=3)?((ram[0x80]<<8)|px):-1;
     if(x16>winX){winX=x16;winF=f;
       if(blacklist.some((b,i)=>i&&b)){blacklist.fill(0);fightT=0;lastSameIdx=-1;noAdvN=0;forceRT=0;console.log("f"+f+" advanced to x16 "+x16+" -> blacklist cleared, re-engage");}}
     else if(f-winF>1400){noAdvN++;winF=f;
       if(noAdvN===1){blacklist.fill(1,1);console.log("f"+f+" no-advance #1 -> all targets blacklisted @ x16 "+winX+" py "+py);}
       else if(noAdvN===2){forceRT=f;console.log("f"+f+" no-advance #2 -> forced RT 600f");}
       else if(noAdvN===3){watchdog=0;wStart=f;wdCycles++;console.log("f"+f+" no-advance #3 -> WD ladder");}}
     if(forceRT>0){ if(f-forceRT<600){inp|=RT; tape.push(inp);m.setButtons(1,inp);m.frame(); continue;} else forceRT=0; }
     if(noAdvN>=1&&noAdvN<3){ /* 拉黑生效期内只走不战，same/cross 自动失效 */ }
    }
    // px-stuck 全局探测(b109r2)：hi 字节瞬态垃圾(>3)帧保持计数，不重置。
    if(ram[0x80]<=3){const key=ram[0x80]+":"+px; if(key===lastPxKey)pxStuck++; else {pxStuck=0;lastPxKey=key;}}
    let same=null,sameD=1e9,cross=null,crossD=1e9;
    for(let i=1;i<7;i++){
      if(!(ram[0x3c+i]&0x80)||blacklist[i]) continue;
      const dx=s8(ram[0x77+i]-px), dy=s8(ram[0x89+i]-py);
      const ad=Math.abs(dx), ady=Math.abs(dy);
      if(ady<24){ if(ad<sameD){sameD=ad;same={dx,dy,i};} }
      else if(ad<80&&ady<120){ const d=ad+ady; if(d<crossD){crossD=d;cross={dx,dy};} }
    }
    // 惰性目标探测：贴脸(|dx|<=8)连打 600f 双方坐标毫无变化 ⇒ 非活动实体，拉黑
    if(same&&sameD<=16&&same.i===lastSameIdx){
      if(++fightT===600){blacklist[same.i]=1;console.log("f"+f+" inert slot "+same.i+" blacklisted @ x16 "+((ram[0x80]<<8)|px)+" py "+py);fightT=0;lastSameIdx=-1;same=null;sameD=1e9;}
    } else {lastSameIdx=same?same.i:-1;fightT=0;}
    if(climbT<0&&pxStuck>400&&!(same&&sameD<100)){climbT=f;climbN++;pxStuck=0;console.log("f"+f+" px-stuck -> climb probe #"+climbN+" x16 "+((ram[0x80]<<8)|px)+" py "+py);}
    if(climbT>=0){
      if(same&&sameD<=26){climbT=-1;} // 有架可打先打架
      else {
        const t=f-climbT; cntClimb++;
        if(t<1200){ inp|=(t%200<100)?UP:(DN|RT); } // UP/DN 交替 100f，DN 段带 RT 落向下游
        else {climbT=-1; wdir=rnd()<0.5?RT:LF; walkT=f;}
      }
    } else if(same&&sameD<=26){ cntSame++;
      if(same.dx>4) inp|=RT; else if(same.dx<-4) inp|=LF; else if(sameD<=8&&(f%28)>=14) inp|=(same.dx>=0?RT:LF); // 贴身对齐面向
      if(same.dy>8) inp|=DN; else if(same.dy<-8) inp|=UP;
      if(f%28<5) inp|=A; else if((f+14)%28<5) inp|=B; else if((f+21)%28<4) inp|=RT|B; // 拳/脚/前冲踢 循环
    } else if(same&&sameD<100){ cntSame++;
      if(same.dx>4) inp|=RT; else if(same.dx<-4) inp|=LF;
      if(same.dy>8) inp|=DN; else if(same.dy<-8) inp|=UP;
      if(sameD<40&&(f%53)<4) inp|=RT|B;
    } else if(cross){ cntCross++;
      if(cross.dy>8) inp|=DN; else if(cross.dy<-8) inp|=UP;
      if(Math.abs(cross.dx)>10){ if(cross.dx>0) inp|=RT; else inp|=LF; }
    } else { cntWalk++;
      if(f-walkT>60+rnd()*90){ walkT=f; const r=rnd(); wdir=r<0.86?RT:r<0.93?LF:r<0.97?DN:UP; }
      inp|=wdir;
      if((f%233)<4) inp|=A;
      if((f%181)<5) inp|=(RT|B);
      if((f%401)<5) inp|=(RT|UP);
    }
  }
  tape.push(inp); m.setButtons(1,inp); m.frame();
  // 注入口径=machine_xcheck 同：帧 f 步帧完成后注入，帧 f+1 生效
  if(LEVEL!==null && deaths===1 && rt0!==null && f>=rt0+2594 && f<rt0+3205 && ram[0x422]!==LEVEL){
    pokes.push({frame:f,writes:[[0x422,LEVEL]]}); ram[0x422]=LEVEL;
  }
  if(softlock){
    if(resets.length>=3){console.log("f"+f+" SOFTLOCK x"+(resets.length+1)+" - truncating tape");break;}
    resets.push(f+1); boot();
    wdCycles=0; softlock=false; freezeT=0; lastSig=""; watchdog=-1; prevMode=-1;
    resetBase=f+1; rt=-2; deaths++; console.log("f"+f+" SOFTLOCK confirmed -> RESET at f"+(f+1)+" (#"+resets.length+")");
  }
  if(f%10000===0&&f>0) console.log("f"+f,"x16",((ram[0x80]<<8)|ram[0x77]),"py",ram[0x89],"mode0x"+ram[0x420].toString(16),"ig"+(inGame?1:0),"maxX",maxX,"br S/C/W/L="+cntSame+"/"+cntCross+"/"+cntWalk+"/"+cntClimb,watchdog>=0?("WD"+Math.floor((f-wStart)/1500)):"");
}
fs.writeFileSync(OUT,JSON.stringify({frames:tape,pokes:LEVEL!==null?pokes:undefined,resets,softlockAt:softlock?tape.length:null}));
let total=0,prov=0; const ID=new Uint8Array(1<<17);
for(const mod of MODS) for(const r0 of mod.routines) for(const [a,b] of r0.spans) ID.fill(1,a,Math.min(b,ID.length));
for(let i=0;i<hist.length;i++){ if(hist[i]){total+=hist[i];if(ID[i])prov+=hist[i];} }
if(HMT) fs.writeFileSync(HMT, Buffer.from(hist.buffer.slice(hist.byteOffset,hist.byteOffset+hist.byteLength)));
console.log("tape written",OUT,L,"entries",entries,"deaths",deaths,"maxX",maxX,
 "instr",Math.round(total),"idiom_coverage",(100*prov/Math.max(1,total)).toFixed(2)+"%",HMT?("hotmap->"+HMT):"");
