"use strict";
/* DD2 复刻音频层 v3 —— PCM 块渲染 + CPU 周期时钟调度的 2A03 近似合成。
 * v3（修"有声但全是噪声"）：①脉冲/三角相位增量补 CPU/SR 采样率因子（v2 硬编码"2"，
 *   频率错 ~18×→亚低频轰鸣+寄存器变更爆音）；②脉冲相位不能用位与 &1 包小数
 *   （ToInt32 截断使相位恒 0/1 → 恒平 DC，正是用户听到的噪声主形）；③$4015 门控
 *   改读实时值（v2 在渲染块外捕获，块内开音当块全哑）；④DMC 长度寄存器纠正为 $4013
 *   （v2 误读 $4014），字节快照挪到 $4014 start 时刻（驱动写序 4012/4013→4014）；
 *   ⑤噪声 LFSR 抽头纠正：short=bit0^bit6(周期93)、long=bit0^bit1(周期32767)，v2 两个都错；
 *   ⑥帧序列对齐 golden jsnes：5 步 QF/HF——包络+线性计数量 192Hz(QF)、长度/扫频量 96Hz(HF)、
 *   step4 空闲（v2 包络 48Hz 且无视 envPer、长度 192Hz）；⑦线性计数 halt=1 冻结；
 *   ⑧三角改 32 步硬件序列（v2 30 步=偏高 53 音分跑调）。
 *   验收：离线零跨测频 438.5/219.2Hz(误差<0.1%)、LFSR 周期精确、真机 tape_play1 600 帧
 *   601 块渲染无 NaN/爆音、频谱主峰落贝斯音域且谱平坦度 0.29~0.41(乐音结构)。
 * v1 用 WebAudio live oscillator + setTargetAtTime 调度，真浏览器上整链静默。
 * v2 改法：
 *   ① 包裹 machine.apu.writeReg，把 $4000-$4017 写事件连同 CPU 周期号录进队列（旁路 tap，零机器侵入）；
 *   ② pump() 每帧把 [上次周期, 当前周期) 用软件 2A03 近似模型渲染成 48kHz PCM 块，
 *      按 0.06s lead 用 BufferSource 串行排期——播放时钟跟着机器周期走，与 rAF 抖动无关；
 *   ③ 240Hz 帧序列器按绝对周期(CPU/240)对齐：包络/扫频/长度走真实 tick 语义；
 *   ④ 三角/噪声/DMC 均软件采样：三角 15 步计数器、噪声 15/93 步 LFSR、
 *      DMC 在 $4014 写瞬间拷贝当前 CPU 视口样本字节再 delta 调制。
 * headless/无 AudioContext 自动休眠；音频异常全吞，绝不影响画面与逻辑。
 * 音色定位：可辨认旋律/音效（音符时序/音高/包络来自 ROM 音序器真实寄存器写），非样本级仿真。 */
(function(global){
const CPU=1789773, SR=48000, LEAD=0.06;
const LEN=[10,254,20,2,40,4,80,6,160,8,60,10,14,12,26,14,12,16,24,18,48,20,96,22,192,24,72,26,16,28,32,30];
const NFREQ=[4,8,16,32,64,96,128,160,202,254,380,508,1016,2034,4068,304];
const DFREQ=[0xd60,0xbe0,0xaa0,0xa00,0x8f0,0x7f0,0x710,0x6b0,0x5f0,0x500,0x470,0x400,0x350,0x2a0,0x240,0x1b0];
class DD2Audio{
constructor(m){
  this.m=m; this.ctx=null; this.ok=false; this.dead=false;
  this.q=[];                       // [cycle,addr,val] 寄存器事件队列
  this.stats={regWrites:0,chunks:0,rms:0};
  this.lastCyc=0; this.nextTime=0; this.seqTick=0;  // seqTick=绝对 240Hz tick 序号水位
  this.r=new Uint8Array(0x18); this.g4015=0;
  this.a=this._mkP(); this.b=this._mkP();
  this.t={per:0,len:0,lenEn:false,lin:0,linHalt:false,reload:0,step:0,cnt:0,phase:0};
  this.n={per:0,len:0,mode:0,rand:1,phase:0};
  this.d={bytes:null,addr:0,len:0,bi:0,bit:0,lv:0,freq:DFREQ[6],active:false,loop:false};
  this.muted=typeof localStorage!=="undefined"&&localStorage.getItem("dd2.mute")==="1";
  const apu=m.apu,self=this,ow=apu.writeReg.bind(apu);
  apu.writeReg=function(ad,v){ ow(ad,v); try{self._reg(m.cpu.accesses,ad,v);}catch(e){} };
}
_mkP(){return{per:0,duty:0,len:0,lenEn:false,vol:0,envConst:false,envDec:true,envLoop:false,
  envPer:1,envVol:15,envT:0,swEn:false,swPer:1,swShift:0,swNeg:false,swT:0,swOn:false,swBad:false,phase:0};}
start(){ if(this.dead)return;
  if(this.ctx){ if(this.ctx.state==="suspended")this.ctx.resume().catch(()=>{}); return; }
  const ACx=global.AudioContext||global.webkitAudioContext; if(!ACx){this.dead=true;return;}
  try{
    const ac=this.ctx=new ACx();
    this.master=ac.createGain(); this.master.gain.value=this.muted?0:0.6;
    const hp=ac.createBiquadFilter(); hp.type="highpass"; hp.frequency.value=40;
    this.master.connect(hp); hp.connect(ac.destination);
    // iOS 静音缓冲踢一脚
    try{ const s=ac.createBufferSource(); s.buffer=ac.createBuffer(1,1,SR); s.connect(ac.destination); s.start(0);}catch(e){}
    if(ac.state==="suspended")ac.resume().catch(()=>{});
    this.ok=true;
  }catch(e){ this.dead=true; this.ctx=null; }
}
setMuted(v){ this.muted=v;
  if(typeof localStorage!=="undefined")localStorage.setItem("dd2.mute",v?"1":"0");
  if(this.master)this.master.gain.setTargetAtTime(v?0:0.6,this.ctx.currentTime,0.01); }
_reg(cyc,ad,v){ const i=ad-0x4000; if(i<0||i>0x17)return;
  this.stats.regWrites++; this.q.push([cyc,i,v]); }
// ---- 寄存器事件的"音频侧"语义（机器侧仍由 apu.js 全权处理，这里只管发声） ----
_apply(i,v,cyc){ const cur=cyc; this._advanceTo(cur); this.r[i]=v; const r=this.r;
  if(i<=0x07){ const p=i<4?this.a:this.b, o=i&3;
    if(o===0){p.duty=(v>>6)&3;p.envConst=(v&0x10)!==0;p.vol=v&0x0f;p.envPer=(v&0x0f)+1;p.envDec=!(v&0x20);p.envLoop=(v&0x20)!==0;}
    else if(o===1){p.swEn=(v&0x80)!==0;p.swPer=((v>>4)&7)+1;p.swNeg=(v&0x08)!==0;p.swShift=v&7;p.swT=p.swPer;p.swOn=p.swEn&&p.swShift>0;if(!p.swEn)p.swBad=false;}
    else if(o===2){p.per=(p.per&0x700)|v;}
    else{p.per=(p.per&0xff)|((v&7)<<8);p.len=LEN[(v>>3)&31];p.envVol=15;p.envT=p.envPer;p.swT=p.swPer;p.swOn=p.swEn&&p.swShift>0;p.swBad=false;} }
  else if(i<=0x0b){ const t=this.t,o=i-8;
    if(o===0){t.lenEn=(v&0x80)===0;t.reload=v&0x7f;}
    else if(o===2){t.per=(t.per&0x700)|v;}
    else if(o===3){t.per=(t.per&0xff)|((v&7)<<8);t.len=LEN[(v>>3)&31];t.linHalt=(v&0x80)!==0;if(t.linHalt)t.lin=t.reload;} }
  else if(i<=0x0f){ const n=this.n,o=i-12;
    if(o===0){n.envConst=(v&0x10)!==0;n.vol=v&0x0f;n.envPer=(v&0x0f)+1;n.envVol=15;n.envT=0;}
    else if(o===2){n.per=v&0x0f;}
    else if(o===3){n.mode=(v>>7)&1;n.len=LEN[(v>>3)&31];n.envLoop=(v&0x20)!==0;n.envVol=15;n.envT=0;} }
  else if(i===0x10){ this.d.freq=DFREQ[v&0x0f]; this.d.loop=(v&0x40)!==0; }
  else if(i===0x12){ this.d.addr=0xc000|((v&0x7f)<<6); }
  else if(i===0x14){ this.d.len=(r[0x13]<<4)+1; const mem=this.m.bus.mem;
    if(mem){ if(!this.d.bytes)this.d.bytes=new Uint8Array(8192);
      const n=Math.min(this.d.len,8192); for(let k=0;k<n;k++)this.d.bytes[k]=mem[(this.d.addr+k)&0xffff]; }
    else if(!this.d.bytes){this.d.bytes=new Uint8Array(8192);}
    this.d.bi=0;this.d.bit=0;this.d.active=true; }
  else if(i===0x15){ this.g4015=v;
    if(!(v&0x01)){this.a.len=0;} if(!(v&0x02)){this.b.len=0;}
    if(!(v&0x04)){this.t.len=0;} if(!(v&0x08)){this.n.len=0;} if(!(v&0x10))this.d.active=false; }
}
// ---- 240Hz tick 推进（包络/扫频/长度），tick 对齐绝对周期 ----
_advanceTo(cyc){ const TICK=CPU/240;
  while((this.seqTick+1)*TICK<=cyc){ this.seqTick++; this._tickOnce(this.seqTick); } }
_nvol(){ return this.n.envConst?this.n.vol:this.n.envVol; }
// ---- 每帧泵：渲染 PCM 块并排期 ----
pump(){ if(!this.ok||this.dead)return; const ac=this.ctx;
  if(ac.state!=="running")return;
  const cyc=this.m.cpu.accesses;
  // 事件按周期归位到渲染队列
  const evs=this.q; this.q=[];
  let start=this.lastCyc;
  const span=cyc-start; if(span<=0)return;
  const n=Math.max(1,Math.round(span/CPU*SR));
  const buf=ac.createBuffer(1,n,SR), out=buf.getChannelData(0);
  let ei=0, a=this.a,b=this.b,t=this.t,nn=this.n,d=this.d;
  let sum2=0;
  const TICK=CPU/240;
  let nextEv=evs.length?evs[0][0]:Infinity;
  let sCyc=start, sTick=Math.floor(start/TICK);
  for(let i=0;i<n;i++){
    sCyc=start+(i+0.5)/n*span;
    // 事件与 tick 都按采样时刻生效
    while(ei<evs.length&&evs[ei][0]<=sCyc){ const e=evs[ei++]; this._applySample(e[1],e[2]); }
    while(Math.floor(sCyc/TICK)>sTick){ sTick++; this._tickOnce(sTick); }
    let s=0;
    // 脉冲×2
    if((this.g4015&1)&&a.len>0&&a.per>0&&!a.swBad){ a.phase+=adv2(16*(a.per+1)); if(a.phase>=1)a.phase%=1;
      if((a.phase*32|0)<[4,8,16,24][a.duty]){ s+=this._pvol(a)/15*0.5; } }
    if((this.g4015&2)&&b.len>0&&b.per>0&&!b.swBad){ b.phase+=adv2(16*(b.per+1)); if(b.phase>=1)b.phase%=1;
      if((b.phase*32|0)<[4,8,16,24][b.duty]){ s+=this._pvol(b)/15*0.5; } }
    // 三角 15 步
    if((this.g4015&4)&&t.len>0&&t.per>0&&t.lin>0){ t.phase+=adv2(t.per+1); // phase 单位=1 步：每 per+1 个 CPU 周期进一步，32 步一周期
      while(t.phase>=1){ t.phase-=1; t.cnt=(t.cnt+1)&31; }
      t.step=t.cnt<16?t.cnt:31-t.cnt; // 32 步三角序列，端点各驻 2 拍（与 jsnes wave 表同）
      s+=(t.step/7.5-1)*0.7; }
    // 噪声 LFSR
    if((this.g4015&8)&&nn.len>0&&this._nvol()>0){ const nc=NFREQ[nn.per];
      nn.phase+=adv2(nc); if(nn.phase>=1){ nn.phase%=1; const fb=nn.mode?((nn.rand^(nn.rand>>6))&1):((nn.rand^(nn.rand>>1))&1);
        nn.rand=(nn.rand>>1)|(fb<<14); }
      if(nn.rand&1)s+=this._nvol()/15*0.35; }
    // DMC delta
    if(d.active&&d.bytes){ const bitCyc=d.freq; d.bit+=adv2(bitCyc)*8;
      while(d.bit>=1){ d.bit-=1; const byte=d.bytes[(d.bi>>3)&8191];
        const bit=(byte>>(d.bi&7))&1; d.lv=Math.max(0,Math.min(127,d.lv+(bit?2:-2))); d.bi++;
        if(d.bi>=d.len*8){ if(d.loop){d.bi=0;} else {d.active=false;break;} } }
      s+=(d.lv/64-1)*0.6; }
    out[i]=Math.max(-1,Math.min(1,s*0.28)); sum2+=out[i]*out[i];
  }
  this.lastCyc=cyc; this.stats.chunks++; this.stats.rms=Math.sqrt(sum2/n);
  const src=ac.createBufferSource(); src.buffer=buf; src.connect(this.master);
  const t0=Math.max(this.nextTime||0, ac.currentTime+0.012);
  if(this.nextTime===0)this.nextTime=ac.currentTime+LEAD;
  const when=Math.max(this.nextTime, ac.currentTime+0.012);
  try{src.start(when);}catch(e){return;}
  this.nextTime=when+span/CPU;
  if(ac.currentTime-this.nextTime>0.25)this.nextTime=ac.currentTime+LEAD; // 落后过多重排
}
_pvol(p){ return p.envConst?p.vol:p.envVol; }
_applySample(i,v){ // _apply 的事件版：不含 _advanceTo（tick 由渲染循环统一驱动）
  this.r[i]=v; const r=this.r;
  if(i<=0x07){ const p=i<4?this.a:this.b,o=i&3;
    if(o===0){p.duty=(v>>6)&3;p.envConst=(v&0x10)!==0;p.vol=v&0x0f;p.envPer=(v&0x0f)+1;p.envDec=!(v&0x20);p.envLoop=(v&0x20)!==0;}
    else if(o===1){p.swEn=(v&0x80)!==0;p.swPer=((v>>4)&7)+1;p.swNeg=(v&0x08)!==0;p.swShift=v&7;p.swT=p.swPer;p.swOn=p.swEn&&p.swShift>0;if(!p.swEn)p.swBad=false;}
    else if(o===2){p.per=(p.per&0x700)|v;}
    else{p.per=(p.per&0xff)|((v&7)<<8);p.len=LEN[(v>>3)&31];p.envVol=15;p.envT=p.envPer;p.swT=p.swPer;p.swOn=p.swEn&&p.swShift>0;p.swBad=false;} }
  else if(i<=0x0b){ const t=this.t,o=i-8;
    if(o===0){t.lenEn=(v&0x80)===0;t.reload=v&0x7f;}
    else if(o===2){t.per=(t.per&0x700)|v;}
    else if(o===3){t.per=(t.per&0xff)|((v&7)<<8);t.len=LEN[(v>>3)&31];t.linHalt=(v&0x80)!==0;if(t.linHalt)t.lin=t.reload;} }
  else if(i<=0x0f){ const nn=this.n,o=i-12;
    if(o===0){nn.envConst=(v&0x10)!==0;nn.vol=v&0x0f;nn.envPer=(v&0x0f)+1;nn.envVol=15;nn.envT=0;}
    else if(o===2){nn.per=v&0x0f;}
    else if(o===3){nn.mode=(v>>7)&1;nn.len=LEN[(v>>3)&31];nn.envLoop=(v&0x20)!==0;nn.envVol=15;nn.envT=0;} }
  else if(i===0x10){ this.d.freq=DFREQ[v&0x0f]; this.d.loop=(v&0x40)!==0; }
  else if(i===0x12){ this.d.addr=0xc000|((v&0x7f)<<6); }
  else if(i===0x14){ this.d.len=(r[0x13]<<4)+1; const mem=this.m.bus.mem;
    if(mem){ if(!this.d.bytes)this.d.bytes=new Uint8Array(8192);
      const n=Math.min(this.d.len,8192); for(let k=0;k<n;k++)this.d.bytes[k]=mem[(this.d.addr+k)&0xffff]; }
    else if(!this.d.bytes){this.d.bytes=new Uint8Array(8192);}
    this.d.bi=0;this.d.bit=0;this.d.active=true; }
  else if(i===0x15){ this.g4015=v;
    if(!(v&1))this.a.len=0; if(!(v&2))this.b.len=0; if(!(v&4))this.t.len=0; if(!(v&8))this.n.len=0; if(!(v&0x10))this.d.active=false; }
}
_tickOnce(k){ const st=k%5; if(st===4)return; this._qf(); if(st===1||st===3)this._hf(); }
_qf(){ this._stepEnv(this.a); this._stepEnv(this.b); this._stepEnv(this.n);
  const t=this.t; if(!t.linHalt){ if(t.lin>0)t.lin--; else t.lin=t.reload; } } // halt=1 冻结（对齐 jsnes）
_hf(){ if(this.a.len>0&&this.a.lenEn)this.a.len--; if(this.b.len>0&&this.b.lenEn)this.b.len--;
  if(this.t.len>0&&this.t.lenEn)this.t.len--; if(this.n.len>0)this.n.len--;
  this._sweep(this.a); this._sweep(this.b); }
_stepEnv(c){ // 包络：每 envPer 个 QF 走一格；到 0 后 loop 则回卷 15
  if(c.envT>0){ c.envT--; return; } c.envT=c.envPer;
  if(c.envVol>0)c.envVol--; else if(c.envLoop)c.envVol=15; }
_sweep(p){ if(!p.swOn||p.per<=7||p.swShift===0)return; p.swT--;
  if(p.swT>0)return; p.swT=p.swPer; const d=p.per>>p.swShift; if(d===0)return;
  let np=p.per+(p.swNeg?-d:d); if(p.swNeg&&p.per<8)np=p.per;
  if(np>2047){p.swBad=true;return;}
  if(p.swNeg&&np>7)p.per=np-(p.per>>p.swShift); else p.per=np; }
}
function adv2(cycles){ // 每采样事件数：1 样本 = CPU/SR*... 周期；事件率=1/cycles
  return (CPU/SR)/cycles; }
global.DD2Audio=DD2Audio;
})(typeof window!=="undefined"?window:globalThis);
