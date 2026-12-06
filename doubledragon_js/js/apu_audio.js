"use strict";
/* DD2 复刻音频层 —— 寄存器跟随合成（register-tap synthesis）。
 * 机器层 apu.js 只建模 CPU 可观测状态（长度计数/IRQ/DMC 时序），波形/包络/扫频
 * 被有意省略（golden 对拍以 emulateSound:false 跑 oracle，不需要声音）。本层是
 * 纯播放端：
 *   ① 包裹 machine.apu.writeReg，抄 $4000-$4017 寄存器影子（旁路 tap，零机器侵入）；
 *   ② 自带轻量 长度/包络/扫频/线性计数器 近似模型，按 60Hz 帧泵入 WebAudio；
 *   ③ DMC 直接从机器内存视图读 PCM 位流（$C000+ 属数据字节，非代码区）。
 * headless/无 AudioContext 时自动休眠；任何音频异常都被吞掉，绝不影响画面与逻辑。
 * 音色定位：可辨认的旋律与音效（音符时序/音高/时长来自 ROM 音序器的真实寄存器写），
 * 非样本级 2A03 仿真。 */
(function(global){
const CPU=1789773;
const LENGTH_LOOKUP=[0x0a,0xfe,0x14,0x02,0x28,0x04,0x50,0x06,0xa0,0x08,0x3c,0x0a,0x0e,0x0c,0x1a,0x0e,
  0x0c,0x10,0x18,0x12,0x30,0x14,0x60,0x16,0xc0,0x18,0x48,0x1a,0x10,0x1c,0x20,0x1e];
const DMC_FREQ=[0xd60,0xbe0,0xaa0,0xa00,0x8f0,0x7f0,0x710,0x6b0,0x5f0,0x500,0x470,0x400,0x350,0x2a0,0x240,0x1b0];
function dutyWave(ac,d){ // 32 次谐波的占空比方波
  const n=32,re=new Float32Array(n+1),im=new Float32Array(n+1);
  for(let k=1;k<=n;k++) im[k]=(2/(k*Math.PI))*Math.sin(2*Math.PI*k*d);
  return ac.createPeriodicWave(re,im,{disableNormalization:true});
}
function noiseBuf(ac,periodic){
  const n=periodic?93:4096, b=ac.createBuffer(1,n,ac.sampleRate), d=b.getChannelData(0);
  let reg=1;
  for(let i=0;i<n;i++){ d[i]=(reg&1)?0.85:-0.85;
    const fb=periodic?(reg^(reg>>1))&1:(reg^(reg>>14))&1; reg=(reg>>1)|(fb<<14); }
  return b;
}
class DD2Audio{
constructor(m){
  this.m=m; this.ac=null; this.ok=false; this.dead=false;
  this.r=new Uint8Array(0x18); this.g4015=0;
  this.p=[this._mkPulse(),this._mkPulse()];
  this.tri={len:0,lenEn:false,per:0,lin:0,linHalt:false,reload:0};
  this.nz={len:0,per:0,mode:0,envVol:0,envDec:true,envLoop:false,envConst:false,envPer:1,envT:1};
  this.dmc={src:null,level:0};
  this.muted=typeof localStorage!=="undefined"&&localStorage.getItem("dd2.mute")==="1";
  const apu=m.apu, self=this, ow=apu.writeReg.bind(apu);
  apu.writeReg=function(a,v){ ow(a,v); try{self._reg(a,v);}catch(e){} };
}
_mkPulse(){ return {len:0,lenEn:false,per:0,duty:0,vol:0,envVol:0,envDec:true,envLoop:false,envConst:false,
  envPer:1,envT:1,sweepEn:false,sweepPer:1,sweepShift:0,sweepNeg:false,sweepT:1,sweepOn:false,sweepBad:false}; }
start(){ if(this.dead)return;
  if(this.ac){ if(this.ac.state==="suspended")this.ac.resume().catch(()=>{}); return; }
  const ACx=global.AudioContext||global.webkitAudioContext; if(!ACx){this.dead=true;return;}
  try{
    const ac=this.ac=new ACx();
    this.master=ac.createGain(); this.master.gain.value=this.muted?0:0.5; this.master.connect(ac.destination);
    this.pw=[dutyWave(ac,0.125),dutyWave(ac,0.25),dutyWave(ac,0.5),dutyWave(ac,0.75)];
    this.nzBufs=[noiseBuf(ac,false),noiseBuf(ac,true)];
    this.ch=[];
    for(let i=0;i<2;i++){ const o=ac.createOscillator(),g=ac.createGain();
      o.setPeriodicWave(this.pw[2]); g.gain.value=0; o.connect(g); g.connect(this.master); o.start();
      this.ch.push({o,g}); }
    { const o=ac.createOscillator(),g=ac.createGain(); o.type="triangle"; g.gain.value=0;
      o.connect(g); g.connect(this.master); o.start(); this.ch.push({o,g}); }
    { const s=ac.createBufferSource(),g=ac.createGain(); s.buffer=this.nzBufs[0]; s.loop=true; g.gain.value=0;
      s.connect(g); g.connect(this.master); s.start(); this.ch.push({o:s,g}); }
    this.dmcGain=ac.createGain(); this.dmcGain.gain.value=0.28; this.dmcGain.connect(this.master);
    this.ok=true;
  }catch(e){ this.dead=true; this.ac=null; }
}
setMuted(v){ this.muted=v;
  if(typeof localStorage!=="undefined")localStorage.setItem("dd2.mute",v?"1":"0");
  if(this.master)this.master.gain.setTargetAtTime(v?0:0.5,this.ac.currentTime,0.01); }
// ---- 寄存器影子与事件语义 ----
_reg(a,v){ const i=a-0x4000; if(i<0||i>0x17)return; this.r[i]=v;
  if(i===0x00||i===0x04){ const p=this.p[i>>2];
    p.duty=(v>>6)&3; p.envConst=(v&0x10)!==0; p.vol=v&0x0f; p.envPer=(v&0x0f)+1;
    p.envDec=!(v&0x20); p.envLoop=(v&0x20)!==0; }
  else if(i===0x01||i===0x05){ const p=this.p[i>>2];
    p.sweepEn=(v&0x80)!==0; p.sweepPer=((v>>4)&7)+1; p.sweepNeg=(v&0x08)!==0; p.sweepShift=v&7;
    p.sweepT=p.sweepPer; p.sweepOn=p.sweepEn&&p.sweepShift>0; if(!p.sweepEn)p.sweepBad=false; }
  else if(i===0x02||i===0x06){ const p=this.p[i>>2]; p.per=(p.per&0xf00)|v; }
  else if(i===0x03||i===0x07){ const p=this.p[i>>2];
    p.per=(p.per&0x0ff)|((v&7)<<8);
    p.len=LENGTH_LOOKUP[(v>>3)&31]; p.envVol=15; p.envT=p.envPer;
    p.sweepT=p.sweepPer; p.sweepOn=p.sweepEn&&p.sweepShift>0; p.sweepBad=false; }
  else if(i===0x08){ const t=this.tri; t.lenEn=(v&0x80)===0; t.reload=v&0x7f; t.linReloadPending=(v&0x80)!==0; }
  else if(i===0x09){}
  else if(i===0x0a){ this.tri.per=(this.tri.per&0xf00)|v; }
  else if(i===0x0b){ const t=this.tri;
    t.per=(t.per&0x0ff)|((v&7)<<8); t.len=LENGTH_LOOKUP[(v>>3)&31];
    t.linHalt=(v&0x80)!==0; if(t.linHalt)t.lin=t.reload; }
  else if(i===0x0c){ const n=this.nz;
    n.envConst=(v&0x10)!==0; n.vol=v&0x0f; n.envPer=(v&0x0f)+1; n.envDec=!(v&0x20); n.envLoop=(v&0x20)!==0; }
  else if(i===0x0e){ this.nz.per=v; }
  else if(i===0x0f){ const n=this.nz; n.mode=(v>>7)&1; n.len=LENGTH_LOOKUP[(v>>3)&31]; n.envVol=15; n.envT=n.envPer; }
  else if(i===0x10){ if(this.dmc.src){ this._dmcStop(); this._dmcStart(); } }
  else if(i===0x12){}
  else if(i===0x14){ this._dmcStart(); }
  else if(i===0x15){ this.g4015=v; if(!(v&0x10))this._dmcStop(); }
}
_vol(e){ return e.envConst?e.vol:e.envVol; }
// ---- 逐帧泵：tick 近似(4 quarter + 2 half / 帧) + 混音 ----
pump(){ if(!this.ok||this.dead)return; if(this.ac.state!=="running")return;
  const t=this.ac.currentTime, en=this.g4015;
  for(let q=0;q<4;q++){
    for(const p of this.p){
      if(p.sweepOn&&p.sweepT>0&&--p.sweepT===0){ p.sweepT=p.sweepPer;
        if(p.sweepShift>0){ const d=p.per>>p.sweepShift;
          if(d>0&&p.per>0){ const np=p.per+(p.sweepNeg?-d:d);
            if(np>2047||(p.sweepNeg&&np<0))p.sweepBad=true; else p.per=np&0x7ff; } } }
      if(--p.envT<=0){ p.envT=p.envPer;
        if(p.envDec&&p.envVol>0)p.envVol--; else if(p.envLoop)p.envVol=15; } }
    const tr=this.tri; if(tr.lin>0)tr.lin--; else if(tr.linHalt)tr.lin=tr.reload;
    const n=this.nz; if(--n.envT<=0){ n.envT=n.envPer;
      if(n.envDec&&n.envVol>0)n.envVol--; else if(n.envLoop)n.envVol=15; } }
  for(let h=0;h<2;h++){
    for(const p of this.p) if(p.lenEn&&p.len>0)p.len--;
    if(this.tri.lenEn&&this.tri.len>0)this.tri.len--;
    if(this.nz.len>0)this.nz.len--; }
  for(let i=0;i<2;i++){ const p=this.p[i];
    const on=(en&(1<<i))&&p.len>0&&p.per>0&&!p.sweepBad;
    const c=this.ch[i];
    if(on){ c.o.setPeriodicWave(this.pw[p.duty]);
      c.o.frequency.setTargetAtTime(CPU/(16*(p.per+1)),t,0.003);
      c.g.gain.setTargetAtTime(this._vol(p)/15*0.17,t,0.008); }
    else c.g.gain.setTargetAtTime(0,t,0.01); }
  { const tr=this.tri, on=(en&4)&&tr.len>0&&tr.per>0&&(tr.lin>0||(tr.linHalt&&tr.reload>0));
    if(on)this.ch[2].o.frequency.setTargetAtTime(CPU/(32*(tr.per+1)),t,0.003);
    this.ch[2].g.gain.setTargetAtTime(on?0.22:0,t,0.008); }
  { const n=this.nz, on=(en&8)&&n.len>0&&n.per>0, c=this.ch[3];
    if(on){ if(c.o.buffer!==this.nzBufs[n.mode])try{c.o.buffer=this.nzBufs[n.mode];}catch(e){}
      c.o.playbackRate.setTargetAtTime(Math.min(6,CPU/16/n.per/44100*16),t,0.004);
      c.g.gain.setTargetAtTime(this._vol(n)/15*0.15,t,0.008); }
    else c.g.gain.setTargetAtTime(0,t,0.01); }
  if((en&0x10)===0&&this.dmc.src)this._dmcStop();
}
// ---- DMC：位流 delta PCM，真实样本字节 ----
_dmcStart(){ if(!this.ok)return; const r=this.r;
  const idx=r[0x10]&0x0f, loop=(r[0x10]&0x40)!==0;
  const addr=0xc000|(r[0x12]<<6), len=(r[0x14]<<4)+1;
  const mem=this.m.bus.mem; if(!mem)return;
  const ac=this.ac, n8=len*8; if(n8>32768)return;
  const buf=ac.createBuffer(1,n8,ac.sampleRate), d=buf.getChannelData(0);
  let lv=this.dmc.level;
  for(let i=0;i<len;i++){
    const a=addr+i<=0xffff?addr+i:0xc000+(addr+i-0x10000);
    const byte=mem[a]&0xff;
    for(let b=0;b<8;b++){ lv+=((byte>>b)&1)?2:-2; if(lv<0)lv=0;else if(lv>127)lv=127; d[i*8+b]=lv/64-1; } }
  this.dmc.level=lv;
  this._dmcStop();
  const s=ac.createBufferSource(); s.buffer=buf; s.loop=loop;
  s.connect(this.dmcGain); s.playbackRate.value=CPU/DMC_FREQ[idx]/44100;
  try{s.start();}catch(e){return;} this.dmc.src=s; }
_dmcStop(){ const s=this.dmc.src; if(s){ try{s.stop();}catch(e){} this.dmc.src=null; } }
}
global.DD2Audio=DD2Audio;
})(typeof window!=="undefined"?window:globalThis);
