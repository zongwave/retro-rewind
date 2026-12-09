
"use strict";
/* ============ 双截龙 II · JS 精细复刻（数据驱动 + 表现层增强） ============ */
const cv=document.getElementById("game"),ctx=cv.getContext("2d");
const $=id=>document.getElementById(id);
const el={score:$("sScore"),lives:$("sLives"),stage:$("sStage"),hi:$("sHi")};
const W=800,H=480,BAND_T=200,BAND_B=332,WORLD=3600;
const WALK=185,JUMPV=-470,GRAV=1500,DT=1/60;

const G={state:"menu",score:0,hi:+(localStorage.getItem("ddjs.hi")||0),stage:1,bestStage:+(localStorage.getItem("ddjs.stage")||0),
  lives:3,cam:0,t:0,keys:{},paused:false,p1:null,p2:null,enemies:[],items:[],crates:[],fx:[],txt:[],parts:[],wave:0,cleared:false,boss:null,
  hitstop:0,shake:0,flash:0};

/* ===== 数据表 ===== */
const ENEMY={
  williams:{hp:42,spd:92,dmg:8,score:200,color:"#e11d48",skin:"#d9a066",band:"#7f1d1d",big:0,knife:0,whip:0,gun:0},
  roper:{hp:38,spd:112,dmg:9,score:220,color:"#9333ea",skin:"#d9a066",band:"#581c87",big:0,knife:0,whip:0,gun:0},
  linda:{hp:34,spd:96,dmg:7,score:250,color:"#0ea5e9",skin:"#f0c48d",band:"#0c4a6e",big:0,knife:1,whip:0,gun:0},
  abobo:{hp:130,spd:58,dmg:16,score:500,color:"#7c2d12",skin:"#c9875b",band:"#3b1a09",big:1,whip:1,gun:0},
  captain:{hp:80,spd:82,dmg:12,score:400,color:"#475569",skin:"#e3b58f",band:"#111827",big:0,knife:0,whip:0,gun:1},
  willy:{hp:220,spd:88,dmg:18,score:2000,color:"#dc2626",skin:"#e3b58f",band:"#7f1d1d",big:1,knife:0,whip:0,gun:0},
};
const STAGES=[
  {name:"街道",theme:"city",waves:[["williams","roper","roper","williams"],["williams","linda","roper"],["linda","roper","roper"]],boss:null},
  {name:"大桥",theme:"bridge",waves:[["roper","roper","williams","linda"],["williams","linda","roper"],["abobo"]],boss:null},
  {name:"仓库",theme:"warehouse",waves:[["roper","captain","williams"],["captain","linda","captain"],["abobo","linda"]],boss:null},
  {name:"大本营",theme:"base",waves:[["captain","captain","abobo","linda"],["williams","roper","captain"],["willy"]],boss:"willy"},
];
const WEAP={ knife:{name:"刀",dmg:20,dura:8}, whip:{name:"鞭",dmg:13,dura:14}, gun:{name:"枪",dmg:15,ammo:6} };

function mkW(x,y,cols){ return {cols,cx:x,cy:y,baseY:y,air:false,hp:100,maxHp:100,face:1,vx:0,vy:0,state:"idle",t:0,atk:0,hurt:0,inv:0,
  weapon:null,dura:0,ammo:0,dead:false,combo:0,combot:0,punchN:0}; }
function mkE(type,cx,cy){ const m=ENEMY[type];
  return {type,cx,cy,hp:m.hp,maxHp:m.hp,spd:m.spd,dmg:m.dmg,score:m.score,color:m.color,skin:m.skin,band:m.band,big:m.big,
    knife:!!m.knife,whip:!!m.whip,gun:!!m.gun,face:-1,state:"walk",t:0,atk:0,ko:0,dead:false,pushX:0,downT:0,flash:0}; }

/* ===== 关卡/波次 ===== */
function enterStage(stg){
  G.stage=stg; G.wave=0; G.cleared=false; G.enemies=[]; G.items=[]; G.crates=[]; G.fx=[]; G.txt=[]; G.parts=[]; G.boss=null; G.cam=0; G.hitstop=0; G.shake=0;
  G.p1.cx=W*0.15; G.p1.cy=BAND_B; G.p1.baseY=BAND_B; G.p1.hp=G.p1.maxHp; G.p1.dead=false; G.p1.weapon=null; G.p1.air=false;
  G.p2.cx=W*0.15+62; G.p2.cy=BAND_B; G.p2.baseY=BAND_B; G.p2.hp=G.p2.maxHp; G.p2.dead=false; G.p2.weapon=null; G.p2.air=false;
  buildCrates(stg); spawnWave(0);
}
function buildCrates(stg){ const spots=[[420,300],[790,318],[1180,300],[1580,318],[2000,300],[2400,318],[2840,300]];
  const n=2+((stg-1)*2); for(let i=0;i<n&&i<spots.length;i++){ const [x,y]=spots[i]; G.crates.push({x,y,w:34,h:30,hp:stg>=3?3:2}); } }
function crateKind(){ const r=Math.random(); if(r<0.24)return "knife"; if(r<0.46)return "whip"; if(r<0.64)return "gun"; return "heart"; }
function spawnWave(w){
  G.wave=w; const cfg=STAGES[G.stage-1].waves[w];
  if(w>=STAGES[G.stage-1].waves.length-1 && STAGES[G.stage-1].boss){ const t=STAGES[G.stage-1].boss; G.boss=mkE(t,G.cam+W*0.86,BAND_T+30); return; }
  const sx=G.cam+W*0.9;
  for(let i=0;i<cfg.length;i++) G.enemies.push(mkE(cfg[i], sx+i*96+((Math.random()*40)|0), BAND_B-8-((Math.random()*56)|0)));
}

/* ===== 战斗 ===== */
function meleeAtk(w,range,dmg){
  const bx=w.cx + w.face*(range*0.66); let hit=false;
  for(const e of [...G.enemies,G.boss].filter(Boolean)){ if(e.hp<=0) continue;
    if(Math.abs(e.cx-bx)<range+6 && Math.abs(e.cy-w.cy)<52){
      hit=true; e.flash=0.18;                                    // 受击闪白
      G.parts.push({kind:"spark",x:bx,y:Math.min(e.cy,w.cy)-30,vx:w.face*120,vy:-60,t:0}); // 火花
      hurtEnemy(e,dmg,w,range);
      G.hitstop=Math.max(G.hitstop,5); // 命中顿帧
      if(dmg>=10) G.shake=Math.max(G.shake,4);
      if(!w.weapon){
        addTxt(bx-G.cam,e.cy-58,w.punchN>=2?"KICK! ":"PUNCH!","#ffe08a");
      }
      break; }
  }
  if(!hit) snd.swing();
}
function useWeapon(w){
  if(w.weapon==="knife"){ w.state="throw"; G.fx.push({kind:"proj",x:w.cx+4,y:w.cy-26,vx:w.face*430,vy:-60,t:0,dmg:22}); w.dura--; if(w.dura<=0)w.weapon=null; }
  else if(w.weapon==="whip"){ w.state="whip"; meleeAtk(w,74,13); w.dura--; if(w.dura<=0)w.weapon=null; }
  else if(w.weapon==="gun"){ w.state="shot"; G.fx.push({kind:"proj",x:w.cx+4,y:w.cy-26,vx:w.face*780,vy:0,t:0,dmg:15}); w.ammo--; if(w.ammo<=0)w.weapon=null; }
}
function hurtEnemy(e,dmg,w,range){
  if(e.hp<=0)return;
  e.hp-=dmg; e.face=Math.sign(e.cx-(w?w.cx:0))||-1;
  const kb = (e.big?10: dmg>=14?18:8);
  e.pushX=(w?w.face:-1)*kb;                          // 击退
  if(dmg>=12&&!e.big) e.downT=0.35;                  // 重击短暂倒地预判
  addTxt(e.cx-G.cam,e.cy-52,"-"+dmg,"#f87171");
  snd.hit();
  if(e.hp<=0) koEnemy(e);
}
function koEnemy(e){ e.hp=0; e.ko=0.95; e.dead=true;
  const pts=e.type==="willy"?2000:e.score; G.score+=pts;
  addTxt(e.cx-G.cam,e.cy-74,pts,"#fde047"); G.shake=Math.max(G.shake,7);
  snd.ko();
  // 击倒粒子
  if(e.big) for(let i=0;i<10;i++) G.parts.push({kind:"dust",x:e.cx+((Math.random()*20-10)|0),y:e.cy-8,vx:(Math.random()*120-60),vy:-Math.random()*80-20,t:0});
  if(Math.random()<0.22) G.items.push({kind:crateKind(),x:e.cx,y:e.cy-20});
}
function hurtPlayer(w,e){ if(w.hp<=0||w.inv>0)return;
  w.hp-=e.dmg; w.inv=0.8; w.hurt=0.3; w.vx=(w.cx<e.cx?-1:1)*95; w.flash=0.3;
  G.flash=0.12; snd.hurt();
  if(w.hp<=0){ w.hp=0; w.dead=true; G.lives--; snd.die(); G.shake=Math.max(G.shake,8);
    setTimeout(()=>{ if(G.state!=="play")return;
      if(G.lives<=0){ saveHi(); setState("over"); return; }
      w.dead=false; w.hp=w.maxHp; w.cx=G.cam+60; w.cy=BAND_B; w.baseY=BAND_B; w.vx=0; w.weapon=null; w.air=false; w.inv=1.5; },1100);
  }
}

/* ===== 玩家 ===== */
const C1={up:"KeyW",down:"KeyS",left:"KeyA",right:"KeyD",jump:"Space",punch:"KeyF",kick:"KeyG"};
const C2={up:"ArrowUp",down:"ArrowDown",left:"ArrowLeft",right:"ArrowRight",jump:"Enter",punch:"KeyJ",kick:"KeyK"};
function inpOf(m){ return {x:(G.keys[m.right]?1:0)-(G.keys[m.left]?1:0),y:(G.keys[m.down]?1:0)-(G.keys[m.up]?1:0),
  jump:!!G.keys[m.jump],punch:!!G.keys[m.punch],kick:!!G.keys[m.kick]}; }
function updPlayer(w,inp){
  if(!w||w.dead)return; w.inv=Math.max(0,w.inv-DT); w.atk=Math.max(0,w.atk-DT); w.hurt=Math.max(0,w.hurt-DT);
  w.flash=Math.max(0,(w.flash||0)-DT); if(w.combo)w.combot=(w.combot||0)+DT; if(w.combot>0.55){w.combo=0;w.punchN=0;w.combot=0;}
  if(w.atk<=0){ w.punchN=0; }
  if(w.hurt>0) w.cx+=w.vx*DT;
  if(w.atk<=0){
    if(inp.punch&&inp.kick){ if(w.weapon){w.state=w.weapon==="whip"?"whip":"throw"; useWeapon(w);} else { w.state="elbow"; w.atk=0.42; meleeAtk(w,46,11); w.cx+=w.face*5; } }
    else if(inp.punch){ if(w.weapon){ w.atk=0.3; useWeapon(w); } else {
      w.combo=(w.combo||0)+1; if(w.combo>3)w.combo=1; w.punchN=w.combo; w.combot=0;
      const c=[["punch",36,8],["punch2",42,10],["backfist",54,14]][w.combo-1];
      w.state=c[0]; w.atk=0.28; meleeAtk(w,c[1],c[2]);
      if(!w.weapon) w.cx+=w.face*6; } }
    else if(inp.kick){ if(w.weapon){ w.atk=0.3; useWeapon(w); } else { w.state=w.air?"flykick":"kick"; w.atk=0.34; w.combo=0; meleeAtk(w,w.air?56:46,w.air?24:12); if(!w.weapon) w.cx+=w.face*(w.air?8:6); } }
    else {
      if(inp.jump&&!w.air){ w.baseY=w.cy; w.air=true; w.vy=JUMPV; w.state="flykick"; snd.jump(); }
      const len=Math.hypot(inp.x,inp.y)||1;
      w.cx+=(inp.x/len)*WALK*DT; w.cy+=(inp.y/len)*WALK*0.42*DT;
      if(inp.x!==0)w.face=inp.x;
      w.cy=Math.max(BAND_T+16,Math.min(BAND_B,w.cy));
      w.cx=Math.max(G.cam+18,Math.min(G.cam+W-28,w.cx));
      w.state=(inp.x||inp.y)?"walk":"idle";
    }
  }
  if(w.air){ w.vy=Math.min(w.vy+GRAV*DT,700); w.cy+=w.vy*DT; if(w.cy>=w.baseY){ w.cy=w.baseY; w.air=false; w.vy=0; if(w.state==="flykick")w.state="idle"; } }
  w.cx+=w.vx*DT; w.vx*=Math.max(0,1-0.08);
}
/* ===== 敌人 ===== */
function updEnemies(){
  const tgt=[G.p1,G.p2].filter(p=>p&&!p.dead);
  for(let i=G.enemies.length-1;i>=0;i--){
    const e=G.enemies[i];
    if(e.dead){ e.ko-=DT; e.pushX=Math.max(0,(e.pushX||0)-Math.sign(e.pushX||0)*4); e.cx+=(e.pushX||0)*DT*30; if(e.ko<=0)G.enemies.splice(i,1); continue; }
    e.atk=Math.max(0,e.atk-DT); e.t+=DT; e.flash=Math.max(0,(e.flash||0)-DT);
    e.pushX=(e.pushX||0)*Math.max(0,1-6*DT);
    e.cx+=(e.pushX||0)*DT;
    let best=null,bd=1e9; for(const p of tgt){ const d=Math.abs(p.cx-e.cx)+Math.abs(p.cy-e.cy)*0.6; if(d<bd){bd=d;best=p;} }
    if(!best) continue;
    const dx=best.cx-e.cx;
    if(Math.abs(dx)>50){
      e.cx+=Math.sign(dx)*e.spd*DT; e.face=Math.sign(dx)||-1;
      e.cy+=Math.sign(best.cy-e.cy)*e.spd*0.4*DT;
      e.cy=Math.max(BAND_T+16,Math.min(BAND_B,e.cy));
      e.state="walk";
      if(e.knife&&e.atk<=0){ e.atk=1.8; e.state="throw"; G.fx.push({kind:"proj",x:e.cx+6,y:e.cy-24,vx:Math.sign(dx)*320,vy:-70,t:0,dmg:10,enemy:true}); }
    } else {
      if(e.atk<=0){ e.atk=e.type==="willy"?0.95:(e.type==="abobo"?1.1:0.75); e.state="attack"; e.t=0;
        if(e.gun){ e.state="shoot"; G.fx.push({kind:"proj",x:e.cx-6,y:e.cy-24,vx:-e.face*440,vy:0,t:0,dmg:10,enemy:true}); } }
      if(e.state==="attack"){ if(e.t>0.14&&e.t<0.3){ for(const p of tgt){ if(Math.abs(p.cx-e.cx)<64&&Math.abs(p.cy-e.cy)<42) if(!(p.atk>0&&e.type!=="willy"&&e.type!=="abobo")) hurtPlayer(p,e); } } else if(e.t>0.5) e.state="idle"; }
    }
  }
  if(G.boss){ const e=G.boss; if(e.hp<=0)return; e.t+=DT; e.atk=Math.max(0,e.atk-DT); e.flash=Math.max(0,(e.flash||0)-DT);
    const p=tgt[0]||G.p1, dx=p.cx-e.cx;
    if(Math.abs(dx)>60){ e.cx+=Math.sign(dx)*e.spd*DT; e.face=Math.sign(dx)||-1; }
    e.cy=BAND_T+26+Math.sin(e.t*1.2)*6;
    if(e.atk<=0){ e.atk=1.15; e.state="attack"; G.fx.push({kind:"proj",x:e.cx+(e.face*10),y:e.cy-26,vx:e.face*330,vy:0,t:0,dmg:14,enemy:true});
      for(const p of tgt) if(Math.abs(p.cx-e.cx)<56&&Math.abs(p.cy-e.cy)<44) if(!(p.atk>0)) hurtPlayer(p,e); }
  }
  for(let i=G.fx.length-1;i>=0;i--){ const f=G.fx[i];
    if(f.kind!=="proj") continue;
    f.x+=f.vx*DT; f.y+=f.vy*DT; f.t+=DT;
    if(f.enemy){ for(const p of tgt){ if(Math.abs(f.x-p.cx)<20&&Math.abs(f.y-(p.cy-26))<30){ hurtPlayer(p,{dmg:f.dmg||10}); G.fx.splice(i,1); break; } } }
    else { for(const e of [...G.enemies,G.boss].filter(Boolean)){ if(e.hp>0&&Math.abs(f.x-e.cx)<16&&Math.abs(f.y-(e.cy-26))<30){ hurtEnemy(e,f.dmg||22,{cx:f.x-f.vx}); G.fx.splice(i,1); break; } } }
    if(f.x<0||f.x>G.cam+W+40) G.fx.splice(i,1);
  }
}
/* ===== 道具/木箱 ===== */
function updItems(){
  for(let i=G.items.length-1;i>=0;i--){ const it=G.items[i];
    for(const w of [G.p1,G.p2]){ if(w.dead)continue;
      if(Math.abs(it.x-w.cx)<36&&Math.abs(it.y-w.cy)<48){
        if(it.kind==="heart") w.hp=Math.min(w.maxHp,w.hp+35);
        else if(it.kind==="knife"){ w.weapon="knife"; w.dura=8; }
        else if(it.kind==="whip"){ w.weapon="whip"; w.dura=14; }
        else if(it.kind==="gun"){ w.weapon="gun"; w.ammo=6; }
        addTxt(w.cx-G.cam,w.cy-70,it.kind==="heart"?"+HP":"+武器","#a78bfa"); snd.pick();
        G.items.splice(i,1); break; }
    } }
  for(let i=G.crates.length-1;i>=0;i--){ const c=G.crates[i];
    for(const w of [G.p1,G.p2]){ if(w.dead)continue;
      if(c.hp>0&&Math.abs(c.x-w.cx)<44&&Math.abs(c.y-w.cy)<46){ c.hp--; for(let k=0;k<5;k++) G.parts.push({kind:"dust",x:c.x, y:c.y-6, vx:(Math.random()*80-40), vy:-Math.random()*70-10, t:0}); snd.hit();
        if(c.hp<=0){ const k=crateKind(); G.items.push({kind:k,x:c.x,y:c.y-16}); G.crates.splice(i,1); } break; }
    } }
}
/* ===== 波次/胜负 ===== */
function alive(){ return G.enemies.some(e=>!e.dead)||(G.boss&&G.boss.hp>0); }
function update(dt){
  G.t+=dt;
  if(G.hitstop>0){ G.hitstop-=1; return; }        // 命中顿帧
  const n=Math.max(1,Math.round(dt/DT));
  for(let k=0;k<n;k++){
    if(G.state!=="play"||G.paused) break;
    updPlayer(G.p1,inpOf(C1)); updPlayer(G.p2,inpOf(C2));
    updEnemies(); updItems();
    const px=(G.p1.cx+G.p2.cx)/2; G.cam+=(Math.max(0,Math.min(WORLD-W, px-W*0.4))-G.cam)*Math.min(1,dt*12); // 软跟随
    for(let i=G.fx.length-1;i>=0;i--){ const f=G.fx[i]; if(f.kind!=="proj"){ f.t+=DT; if(f.t>0.4)G.fx.splice(i,1); } }
    for(let i=G.txt.length-1;i>=0;i--){ const t=G.txt[i]; t.t+=DT; if(t.t>0.8)G.txt.splice(i,1); }
    for(let i=G.parts.length-1;i>=0;i--){ const p=G.parts[i]; p.x+=p.vx*DT; p.y+=p.vy*DT; p.vy+=400*DT; p.t+=DT; if(p.t>0.5||p.y>BAND_B)G.parts.splice(i,1); }
    G.shake=Math.max(0,G.shake-8*DT); G.flash=Math.max(0,G.flash-DT);
    updateHUD();
    if(!alive()&&!G.cleared){ G.cleared=true;
      if(G.bestStage<G.stage){ G.bestStage=G.stage; localStorage.setItem("ddjs.stage",String(G.bestStage)); }
      if(G.stage>=STAGES.length){ setTimeout(()=>{ if(G.state==="play"){ setState("clear"); saveHi(); } },400); }
      else setTimeout(()=>{ if(G.state==="play"){ enterStage(G.stage+1); } },600); }
  }
}
function updateHUD(){ el.score.textContent=G.score; el.lives.textContent=G.lives; el.stage.textContent=STAGES[G.stage-1].name; el.hi.textContent=G.hi; }

/* ===== 渲染 ===== */
function render(){
  const th=STAGES[G.stage-1]?STAGES[G.stage-1].theme:"city", cam=G.cam;
  ctx.save();
  if(G.shake>0){ ctx.translate((Math.random()-0.5)*G.shake,(Math.random()-0.5)*G.shake); }
  drawSky(th);                      // 天/暮色
  drawParallax(th,cam);             // 远-中-近 三层视差
  ctx.fillStyle="rgba(0,0,0,.18)"; ctx.fillRect(0,BAND_T,W,BAND_B-BAND_T); // 景深带
  for(const c of G.crates) drawCrate(c,cam);
  for(const it of G.items) drawItem(it,cam);
  const ents=[...G.enemies.filter(e=>!e.dead), G.boss&&G.boss.hp>0?G.boss:null, G.p1, G.p2].filter(Boolean).filter(x=>!x.dead);
  ents.sort((a,b)=>(a.cy-b.cy)||(a.cx-b.cx));
  for(const e of ents){ if(e.type) drawEnemy(e,cam); else drawFighter(e,cam); }
  for(const f of G.fx){ const x=f.x-cam;
    if(f.kind==="proj"){ ctx.save(); ctx.fillStyle=f.enemy?"#f87171":"#7dd3fc"; ctx.translate(x,f.y); ctx.rotate(Math.atan2(f.vy,f.vx)); ctx.fillRect(-8,-2,16,4); ctx.restore(); }
    else if(f.kind==="spark"){ ctx.globalAlpha=1-f.t/.25; ctx.fillStyle="#ffe08a"; ctx.beginPath(); ctx.arc(x,f.y,4,0,7); ctx.fill(); ctx.globalAlpha=1; } }
  for(const p of G.parts){
    ctx.globalAlpha=Math.max(0,1-p.t/.5);
    if(p.kind==="dust"){ ctx.fillStyle=G.stage===2?"#9ec3d4":"#8a7a5a"; ctx.fillRect(p.x-cam-2,p.y-2,4,4); }
    else { ctx.fillStyle="#ffe08a"; ctx.beginPath(); ctx.arc(p.x-cam,p.y,3,0,7); ctx.fill(); }
    ctx.globalAlpha=1; }
  for(const t of G.txt){ ctx.globalAlpha=Math.max(0,1-t.t/0.8); ctx.fillStyle=t.c; ctx.font="bold 14px sans-serif"; ctx.textAlign="center"; ctx.fillText(t.txt,t.x,t.y-t.t*40); ctx.globalAlpha=1; }
  if(G.flash>0){ ctx.fillStyle="rgba(255,255,255,"+(G.flash/0.12*0.35)+")"; ctx.fillRect(0,0,W,H); }
  drawHUD();
  ctx.restore();
}
function drawSky(th){
  const g=ctx.createLinearGradient(0,0,0,H);
  const sky={city:["#2a2350","#5a3a5e","#1e1b16"],bridge:["#0b2546","#155e75","#0b2a3a"],warehouse:["#2a2233","#3b2f40","#16121c"],base:["#1a2028","#2b3544","#0d1117"]}[th]||["#241d38","#4a3546","#1e1b16"];
  g.addColorStop(0,sky[0]);g.addColorStop(.6,sky[1]);g.addColorStop(1,sky[2]);
  ctx.fillStyle=g; ctx.fillRect(0,0,W,H);
}
function drawParallax(th,cam){
  // 远景 0.15x（可滚动）
  ctx.fillStyle="rgba(30,26,52,.85)";
  for(let k=-1;k<WORLD*.15/W+2;k++){ const x=k*W-(cam*.15)%W; ctx.fillRect(x,90,150,190); ctx.fillStyle="rgba(60,40,70,.7)"; ctx.fillRect(x+12,100,120,70); ctx.fillStyle="rgba(38,30,60,.9)"; ctx.fillRect(x+12,175,120,105); ctx.fillStyle="rgba(255,220,120,.7)"; for(let c=0;c<3;c++)for(let r=0;r<2;r++){ctx.fillRect(x+24+c*40,110+r*30,12,16);} }
  // 中景 0.4x
  ctx.fillStyle=th==="bridge"?"rgba(70,120,150,.5)":th==="base"?"rgba(120,140,160,.25)":"rgba(80,60,70,.55)";
  for(let k=-1;k<WORLD*.4/W+2;k++){ const x=k*W-(cam*.4)%W; ctx.fillRect(x-10,230,90,140); ctx.fillRect(x+120,250,70,120); }
  // 地面车道 + 近景道具(路灯/柱子) 1.0x
  ctx.fillStyle="#3b3b44"; ctx.fillRect(0,BAND_B-28,W,H);
  ctx.fillStyle="#4a4a52"; ctx.fillRect(0,BAND_B-6,W,6);
  ctx.fillStyle="#6a5a3a"; ctx.fillRect(0,BAND_B,W,10);
  for(let k=-1;k<WORLD/W+2;k++){ const x=k*W*1-(cam%W)+80;
    ctx.fillStyle="#222"; ctx.fillRect(x-3,120,6,180);
    ctx.fillStyle="#333"; ctx.fillRect(x-18,BAND_B-20,36,10);
    ctx.fillStyle="#f6c945"; ctx.beginPath(); ctx.arc(x,118,7,0,7); ctx.fill(); }
  if(th==="bridge"){ ctx.fillStyle="rgba(165,210,235,.28)"; for(let k=0;k<W;k+=40){ ctx.fillRect(k,300,4,H); } }
}
function drawCrate(c,cam){ ctx.fillStyle="#8a5a2b"; ctx.fillRect(c.x-cam,c.y,34,30);
  ctx.fillStyle="#6b3d17"; ctx.fillRect(c.x-cam+3,c.y+3,28,24); ctx.fillStyle="#a06b35"; ctx.fillRect(c.x-cam+5,c.y+8,10,8);
  ctx.fillStyle="#b8863d"; ctx.fillRect(c.x-cam+19,c.y+12,8,10); }
function drawItem(it,cam){ const x=it.x-cam,y=it.y+Math.sin(G.t*3)*3;
  if(it.kind==="knife"){ ctx.fillStyle="#c084fc"; ctx.fillRect(x-2,y-14,5,20); ctx.fillStyle="#e9d5ff"; ctx.fillRect(x-2,y-6,5,4); }
  else if(it.kind==="whip"){ ctx.save(); ctx.fillStyle="#fbbf24"; ctx.translate(x,y-6); ctx.rotate(.6); ctx.fillRect(-4,-16,8,30); ctx.restore(); }
  else if(it.kind==="gun"){ ctx.fillStyle="#38bdf8"; ctx.fillRect(x-12,y-6,24,10); ctx.fillStyle="#0ea5e9"; ctx.fillRect(x-16,y-5,6,8); }
  else { ctx.fillStyle="#f87171"; ctx.beginPath(); ctx.arc(x,y-8,8,0,7); ctx.fill(); ctx.fillStyle="#fecaca"; ctx.beginPath(); ctx.arc(x,y-8,4,0,7); ctx.fill(); } }

/* ===== 真机精灵（原版 ROM 图块，OAM+CHR+运行时调色板）===== */
const HERO_SCALE = 2.4;            // 真机精灵缩放：源图 40px 高 → 画布约 62px（与老参数化小人高度相当）
// 帧表来源说明（如实）：
//  - idle: ROM 实测(300 帧) OAM 姿态近乎恒定 → 用单帧,不再用自写 11fps 呼吸
//  - walk/punch/kick: 帧序列来自真机 OAM 采样, 但子相位帧时长仍为近似(未逐帧对拍 ROM 内部计数器)
const HERO_FRAME = { idle:[0], walk:[4,5,6,7], punch:[8], kick:[9] };
let _atlasReady=false, _atlasImg=null;
function heroFrameIdx(state, t){
  let list;
  if(state==="walk") list=HERO_FRAME.walk;
  else if(state==="punch"||state==="punch2"||state==="backfist"||state==="elbow"||state==="whip"||state==="shot") list=HERO_FRAME.punch;
  else if(state==="kick"||state==="flykick") list=HERO_FRAME.kick;
  else list=HERO_FRAME.idle;
  const k=Math.floor(t*11)%list.length;
  return list[k];
}
function drawHeroROM(w,cam,img){
  const st=w.state;
  // 明确标注：这些状态无真机帧，是“非像素级回退”（画参数化小人）
  if(st==="throw"||st==="hurt"||st==="jump"||w.dead||(w.air&&st!=="flykick")) return false;
  const idx=heroFrameIdx(st,w.t);
  const m=HERO_ATLAS_META[idx]; if(!m) return false;
  const x=w.cx-cam, y=w.cy;
  if(w.inv>0&&Math.floor(G.t*24)%2===0) ctx.globalAlpha=0.45;
  ctx.save();
  ctx.imageSmoothingEnabled=false;
  ctx.translate(x,y);
  if(w.face<0) ctx.scale(-1,1);
  // 脚底锚定：图集每帧已按“脚底对齐同一行”摆放（footRel = 脚底距内容顶的高度 = fh）。
  // 绘制时让脚底点落在 w.cy：将内容顶置于 -footRel*S，则脚底 = w.cy，帧间不同高度不再抖动。
  const S=HERO_SCALE;
  const footRel=(m.footRel||m.fh||m.h)*1;   // 脚底距内容顶(内容坐标系)
  const feetScale=Math.round(footRel*S);
  const Hpx=Math.round((m.fh||m.h)*S);
  const Wpx=Math.round((m.fw||m.w)*S);
  const sx=m.cx-m.x, sy=m.cy-m.y;
  ctx.drawImage(img, m.x+sx, m.y+sy, m.fw, m.fh, -Wpx/2, -feetScale, Wpx, Hpx);
  ctx.restore(); ctx.globalAlpha=1;
  return true;
}


/* ===== 真机敌人精灵（原版 ROM 图块）===== */
const ENEMY_SCALE = HERO_SCALE;
function drawEnemyROM(e,cam){
  // 真机敌人帧目前只覆盖 idle/走姿；attack/shoot 无采集帧 → 回退参数化（不拿 idle 顶替）
  if(e.type!=="williams" && e.type!=="roper") return false;
  if(e.state==="attack"||e.state==="shoot"||e.state==="throw") return false;
  const img=_enemyImg||enemyAtlasImage();
  if(!img||!img.complete||img.naturalWidth<1) return false;
  const phi=(e.t*8|0);
  const m=ENEMY_ATLAS_META[phi%ENEMY_ATLAS_META.length]; if(!m) return false;
  const x=e.cx-cam, y=e.cy;
  ctx.save(); ctx.imageSmoothingEnabled=false;
  ctx.translate(x,y); if(e.face<0) ctx.scale(-1,1);
  const S=ENEMY_SCALE;
  const footRel2=(m.footRel||m.fh||m.h)*1;
  const feetScale2=Math.round(footRel2*S);
  const Hpx=Math.round((m.fh||m.h)*S);
  const Wpx=Math.round((m.fw||m.w)*S);
  const sx2=m.cx-m.x, sy2=m.cy-m.y;
  ctx.drawImage(img,m.x+sx2,m.y+sy2,m.fw,m.fh,-Wpx/2,-feetScale2,Wpx,Hpx);
  ctx.restore(); ctx.globalAlpha=1;
  return true;
}

/* ---- 像素小人(参数化姿态) ---- */
function fighterPose(w){
  const st=w.state,t=w.t,atk=w.atk;
  const p={lean:0,leg0:{x:8,y:-12},leg1:{x:20,y:-12},arm0:{x:8,y:-34},arm1:{x:24,y:-34},headY:-52,mode:"idle",spin:0,down:false};
  if(w.dead){ p.down=true; return p; }
  if(st==="walk"){ const s=Math.sin(G.t*11); p.leg0={x:8,y:-12+s*4}; p.leg1={x:20,y:-12-s*4}; p.arm0={x:8,y:-32+s*3}; p.arm1={x:24,y:-34-s*3}; p.mode="walk"; }
  else if(st==="punch"){ p.arm1={x:34,y:-34}; p.arm0={x:8,y:-33}; p.lean=3; p.mode="punch"; }
  else if(st==="punch2"){ p.arm1={x:30,y:-32}; p.arm0={x:10,y:-32}; p.lean=2; p.mode="punch"; }
  else if(st==="backfist"){ p.arm1={x:36,y:-31}; p.arm0={x:8,y:-31}; p.lean=1; p.mode="backfist"; }
  else if(st==="kick"){ p.leg1={x:38,y:-16}; p.leg0={x:8,y:-14}; p.lean=-2; p.mode="kick"; }
  else if(st==="flykick"){ p.leg1={x:30,y:-18}; p.mode="fly"; p.headY=-44; }
  else if(st==="elbow"){ p.arm1={x:20,y:-34}; p.arm0={x:16,y:-32}; p.lean=4; p.mode="punch"; }
  else if(st==="whip"){ p.arm1={x:40,y:-26}; p.mode="punch"; }
  else if(st==="shot"){ p.arm1={x:40,y:-34}; p.mode="punch"; }
  else if(st==="hurt"){ p.lean=-6; p.arm0={x:12,y:-34}; p.mode="hurt"; }
  else if(st==="jump"){ p.leg0={x:8,y:-10}; p.leg1={x:20,y:-12}; p.mode="jump"; }
  else { const s=Math.sin(G.t*3.2)*1.4; p.headY=-52+s; p.mode="idle"; }
  return p;
}
function drawFighter(w,cam){
  const img=_atlasImg||heroAtlasImage();
  if(img&&img.complete&&img.naturalWidth>0&&_atlasReady){
    if(drawHeroROM(w,cam,img)) return;
  }
  const x=w.cx-cam, y=w.cy-(w.air?34:0), c=w.cols, F=w.face;
  const p=fighterPose(w);
  if(w.inv>0&&Math.floor(G.t*24)%2===0) ctx.globalAlpha=0.42;
  if(w.flash>0) ctx.globalAlpha=1;
  ctx.save(); if(F<0){ctx.translate(x,0);ctx.scale(-1,1);ctx.translate(-x,0);}
  ctx.translate(x,y+p.lean);
  // 腿
  ctx.fillStyle=c.pants;
  rr(p.leg0.x,p.leg0.y,9,15); rr(p.leg1.x,p.leg1.y,9,15);
  // 鞋
  ctx.fillStyle="#15181c"; rr(p.leg0.x-1,p.leg0.y+13,11,4); rr(p.leg1.x-1,p.leg1.y+13,11,4);
  // 上身(带受击/站姿倾斜)
  ctx.fillStyle=c.shirt; ctx.fillRect(4,-38,26,26);
  ctx.fillStyle="#222"; ctx.fillRect(4,-16,26,3);
  ctx.fillStyle="rgba(255,255,255,.18)"; ctx.fillRect(6,-36,8,4); // 高光
  // 手臂
  ctx.fillStyle=c.skin;
  rr(p.arm0.x,p.arm0.y,8,12); rr(p.arm1.x,p.arm1.y,8,12);
  // 拳套
  ctx.fillStyle=c.shirt; rr(p.arm1.x-2,p.arm1.y-2,12,5);
  // 头
  ctx.fillStyle=c.skin; rr(7,p.headY,16,18);
  const eyes=F>0?15:5; // 朝向
  ctx.fillStyle="#111"; ctx.fillRect(eyes+6,p.headY+8,3,3); ctx.fillRect(eyes+11,p.headY+8,3,3);
  // 头带
  ctx.fillStyle=c.band; rr(7,p.headY-3,16,5);
  ctx.fillStyle=c.band; ctx.fillRect(22,p.headY-1,6,3);
  // 武器
  drawWeaponInHand(w,p);
  ctx.restore(); ctx.globalAlpha=1;
}
function drawWeaponInHand(w,p){
  if(w.weapon==="knife"){ ctx.fillStyle="#c084fc"; ctx.fillRect(p.arm1.x+6,p.arm1.y-8,5,18); ctx.fillStyle="#e9d5ff"; ctx.fillRect(p.arm1.x+6,p.arm1.y+6,5,4); }
  else if(w.weapon==="whip"){ ctx.fillStyle="#fbbf24"; ctx.fillRect(p.arm1.x+2,p.arm1.y-6,16,4); ctx.fillStyle="#b45309"; ctx.fillRect(p.arm1.x+2,p.arm1.y-3,16,2); }
  else if(w.weapon==="gun"){ ctx.fillStyle="#38bdf8"; ctx.fillRect(p.arm1.x+4,p.arm1.y-4,18,7); ctx.fillStyle="#0ea5e9"; ctx.fillRect(p.arm1.x+22,p.arm1.y-2,5,3); }
}
function rr(x,y,w,h){ ctx.fillRect(x,y,w,h); }
function drawEnemy(e,cam){
  const x=e.cx-cam, y=e.cy+(e.dead?26:0), c=ENEMY[e.type], big=e.big?1.35:1;
  if(!e.dead && drawEnemyROM(e,cam)) { return; }
  const st=e.state,t=e.t;
  if(e.flash>0){ ctx.globalAlpha=1; } // 白闪 via overlay
  ctx.save(); if(e.face<0){ctx.translate(x,0);ctx.scale(-1,1);ctx.translate(-x,0);}
  ctx.translate(x,y); ctx.scale(big,big);
  const lean = st==="walk"?Math.sin(t*9)*3 : 0;
  // 腿
  ctx.fillStyle="#222"; rr(6,-16+lean,9,16); rr(17,-16-lean,9,16);
  // 上身
  ctx.fillStyle=c.color; rr(4,-34,24,24);
  ctx.fillStyle="rgba(255,255,255,.12)"; rr(6,-32,8,4);
  ctx.fillStyle="#000"; rr(4,-14,24,3);
  // 头(Abobo 光头/帽子)
  ctx.fillStyle=c.skin; rr(7,-48,16,17);
  if(e.type==="abobo"){ ctx.fillStyle=c.color; rr(6,-51,18,5); }
  else { ctx.fillStyle=c.band; rr(7,-51,16,5); ctx.fillRect(23,-49,5,3); }
  ctx.fillStyle="#111"; ctx.fillRect(17,-40,3,3); ctx.fillRect(22,-40,3,3);
  // 武器/招式
  if(e.knife){ ctx.fillStyle="#c084fc"; ctx.fillRect(24,-28,6,16); }
  if(e.whip){ ctx.fillStyle="#fbbf24"; ctx.fillRect(22,-32,16,4); }
  if(e.gun){ ctx.fillStyle="#38bdf8"; ctx.fillRect(24,-26,16,6); }
  if(st==="attack"){ ctx.fillStyle=c.skin; ctx.fillRect(30,-34,12,8); }  // 挥拳
  ctx.restore();
  if(e.flash>0){ ctx.globalAlpha=.6; ctx.globalCompositeOperation="lighter";
    ctx.fillStyle="#fff"; ctx.fillRect(e.cx-cam-20,e.cy-56,(e.big?54:44),(e.big?70:58)); ctx.globalCompositeOperation="source-over"; ctx.globalAlpha=1; }
  // 血条
  if(e.hp<e.maxHp){ const bw=big?50:34; ctx.fillStyle="rgba(0,0,0,.55)"; ctx.fillRect(x-bw/2,y-62,bw,5);
    ctx.fillStyle=e.hp<e.maxHp*.3?"#ef4444":"#4ade80"; ctx.fillRect(x-bw/2,y-62,bw*e.hp/e.maxHp,5); }
}
function drawHUD(){
  ctx.fillStyle="rgba(8,12,16,.66)"; ctx.fillRect(0,0,W,30);
  ctx.fillStyle="#fff"; ctx.font="bold 14px 'Courier New',monospace"; ctx.textAlign="left"; ctx.textBaseline="top";
  ctx.fillText("SCORE "+G.score,8,6); ctx.fillStyle="#fbbf24"; ctx.fillText("HI "+G.hi,156,6);
  ctx.textAlign="center"; ctx.fillStyle="#fff"; ctx.fillText("STAGE "+STAGES[G.stage-1].name,W/2,6);
  if(G.p1){ bar(W-218,22,102,9,G.p1.hp/G.p1.maxHp,"#38bdf8","P1"); }
  if(G.p2){ bar(W-112,22,102,9,G.p2.hp/G.p2.maxHp,"#f87171","P2"); }
}
function bar(x,y,w,h,f,c,label){
  ctx.fillStyle="rgba(0,0,0,.5)"; ctx.fillRect(x,y,w,h);
  const grd=ctx.createLinearGradient(x,y,x,y+h); grd.addColorStop(0,"#fff"); grd.addColorStop(.4,c); grd.addColorStop(1,c);
  ctx.fillStyle=grd; ctx.fillRect(x,y,w*Math.max(0,Math.min(1,f)),h);
  ctx.fillStyle="#fff"; ctx.font="bold 10px sans-serif"; ctx.textAlign="right"; ctx.fillText(label+" "+(G[label==="P1"?"p1":"p2"]&&G[label==="P1"?"p1":"p2"].weapon?G[label==="P1"?"p1":"p2"].weapon:""),W-(label==="P1"?114:8),24);
}
function addTxt(x,y,txt,c){ G.txt.push({x,y,txt,c,t:0}); }


_atlasImg=heroAtlasImage();
if(_atlasImg){ _atlasImg.onload=function(){ _atlasReady=true; }; if(_atlasImg.complete&&_atlasImg.naturalWidth>0) _atlasReady=true; }
_enemyImg=enemyAtlasImage();
// 真机背景图（素材层来自 ROM 多帧中位合成）

/* ===== 音频 ===== */
let AC=null,muted=localStorage.getItem("ddjs.mute")==="1";
const snd={ ensure(){ if(!AC){try{AC=new (window.AudioContext||window.webkitAudioContext)();}catch(e){}} if(AC&&AC.state==="suspended")AC.resume(); },
  tone(f,d,ty,v,sl){ if(muted)return; const a=AC; if(!a)return; const o=a.createOscillator(),g=a.createGain();
    o.type=ty||"square"; o.frequency.setValueAtTime(f,a.currentTime); if(sl)o.frequency.exponentialRampToValueAtTime(Math.max(40,f*sl),a.currentTime+d);
    g.gain.setValueAtTime(v||0.04,a.currentTime); g.gain.exponentialRampToValueAtTime(0.0001,a.currentTime+d);
    o.connect(g); g.connect(a.destination); o.start(); o.stop(a.currentTime+d+0.02); },
  swing(){ this.tone(680,0.05,"sine",0.02,0.9); }, jump(){ this.tone(340,0.1,"square",0.03,1.7); },
  hit(){ this.tone(150,0.07,"square",0.055,1.5); }, ko(){ this.tone(110,0.16,"sawtooth",0.06,0.5); },
  hurt(){ this.tone(230,0.15,"sawtooth",0.05,1.4); }, die(){ this.tone(300,0.4,"sawtooth",0.05,0.4); },
  pick(){ this.tone(660,0.09,"square",0.04,1.6); setTimeout(()=>this.tone(880,0.08,"square",0.04),70); },
  clear(){ [523,659,784,1046].forEach((f,i)=>setTimeout(()=>this.tone(f,0.16,"triangle",0.07),i*120)); } };

/* ===== 状态机 ===== */
function setState(s){ G.state=s; G.paused=false;
  if(s==="pause") G.paused=true;
  else if(s==="over"||s==="clear") saveHi();
  updateHUD();
}
function startGame(){ snd.ensure(); G.score=0; G.lives=3; G.cam=0;
  G.p1=mkW(120,BAND_B,{skin:"#f2c48d",shirt:"#d9f7ff",pants:"#2b3b5f",band:"#f97316"});
  G.p2=mkW(190,BAND_B,{skin:"#f2c48d",shirt:"#ffe0b3",pants:"#2b6f4e",band:"#38bdf8"});
  enterStage(1); setState("play");
}
function saveHi(){ if(G.score>G.hi){ G.hi=G.score; localStorage.setItem("ddjs.hi",String(G.hi)); } }
function togglePause(){ if(G.state!=="play"&&G.state!=="pause")return; setState(G.state==="play"?"pause":"play"); }

/* ===== 输入 ===== */
document.addEventListener("keydown",e=>{
  if(["ArrowLeft","ArrowRight","ArrowUp","ArrowDown","Space"].includes(e.code)) e.preventDefault();
  if(["Space","Enter"].includes(e.code)&&document.activeElement&&document.activeElement.blur) document.activeElement.blur();
  G.keys[e.code]=true;
  if(e.code==="KeyP") togglePause();
});
document.addEventListener("keyup",e=>{ G.keys[e.code]=false; });

/* ===== 触屏 ===== */
var TP_MAP={Up:"ArrowUp",Left:"ArrowLeft",Right:"ArrowRight",Down:"ArrowDown",F:"KeyF",G:"KeyG",Jump:"Space",
  Up2:"ArrowUp",Left2:"ArrowLeft",Right2:"ArrowRight",Down2:"ArrowDown",J:"KeyJ",K:"KeyK",Jump2:"Enter"};
document.getElementById("btnPad").addEventListener("click",function(){ var pads=document.getElementById("pads");
  var on=pads.classList.toggle("show"); this.classList.toggle("on",on); });
document.querySelectorAll(".pads button").forEach(function(b){
  var code=TP_MAP[b.dataset.k];
  function dn(e){ e.preventDefault(); G.keys[code]=true; b.classList.add("press"); }
  function up(e){ e.preventDefault(); G.keys[code]=false; b.classList.remove("press"); }
  b.addEventListener("pointerdown",dn); b.addEventListener("pointerup",up); b.addEventListener("pointercancel",up);
  b.addEventListener("touchstart",function(e){e.preventDefault();dn(e);},{passive:false});
  b.addEventListener("touchend",function(e){e.preventDefault();up(e);},{passive:false});
  b.addEventListener("touchcancel",function(e){e.preventDefault();up(e);},{passive:false});
});

/* ===== 主循环 ===== */
let _last=0;
function frame(ts){ const dt=Math.min(0.05,(ts-_last)/1000||DT); _last=ts; update(dt); render(); requestAnimationFrame(frame); }

$("btnStart").addEventListener("click",startGame);
$("btnPause").addEventListener("click",togglePause);

/* ===== 测试钩子 ===== */
window.__DDJS={
  getState:()=>({state:G.state,score:G.score,hi:G.hi,bestStage:G.bestStage,stage:G.stage,lives:G.lives,
    p1:G.p1?{x:+G.p1.cx.toFixed(0),y:+G.p1.cy.toFixed(0),hp:G.p1.hp,state:G.p1.state,weapon:G.p1.weapon,face:G.p1.face,air:G.p1.air,atk:+G.p1.atk.toFixed(2)}:null,
    keys:Object.keys(G.keys).filter(k=>G.keys[k]),
    p2:G.p2?{x:+G.p2.cx.toFixed(0),y:+G.p2.cy.toFixed(0),hp:G.p2.hp,state:G.p2.state}:null,
    enemies:G.enemies.filter(e=>!e.dead).map(e=>({type:e.type,x:+e.cx.toFixed(0),hp:e.hp})),
    boss:G.boss&&G.boss.hp>0?{type:G.boss.type,hp:G.boss.hp}:null,
    crates:G.crates.length,items:G.items.length,alive:alive()}),
  start:startGame,
  test:{
    setKey:(k,on)=>{ G.keys[k]=on; },
    step:()=>update(DT), steps:n=>{ for(let i=0;i<n;i++) update(DT); },
    setP:(x,y)=>{ G.p1.cx=x; G.p1.cy=y; G.p1.baseY=y; }, setP2:(x,y)=>{ G.p2.cx=x; G.p2.cy=y; G.p2.baseY=y; },
    setHP:n=>{ G.p1.hp=n; G.p2.hp=n; },
    addScore:n=>{ G.score+=n; },
    clearE:()=>{ G.enemies=[]; if(G.boss)G.boss.hp=0; G.boss=null; },
    setStage:n=>{ enterStage(n); },
    forceWin:()=>{ if(G.state==="play"){ G.enemies=[]; G.boss=null; G.stage=STAGES.length; G.cleared=true;
        if(G.bestStage<G.stage){ G.bestStage=G.stage; localStorage.setItem("ddjs.stage",String(G.bestStage)); }
        setState("clear"); saveHi(); } },
    spawn:(t,x,y)=>{ G.enemies.push(mkE(t,x,y)); },
    giveW:k=>{ G.p1.weapon=k; if(k==="knife")G.p1.dura=8; if(k==="whip")G.p1.dura=14; if(k==="gun")G.p1.ammo=6; },
  },
};

updateHUD(); requestAnimationFrame(frame);

