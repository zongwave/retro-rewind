
"use strict";
/* ================= 泡泡堂 mini ================= */
const cv=document.getElementById("game"),ctx=cv.getContext("2d");
const $=id=>document.getElementById(id);
const el={score:$("sScore"),hi:$("sHi"),stage:$("sStage"),mnHi:$("mnHi"),mnStage:$("mnStage"),
          ovScore:$("ovScore"),ovHi:$("ovHi"),ovStage:$("ovStage"),clStage:$("clStage"),clScore:$("clScore")};
const COLS=13,ROWS=12,CELL=40;
const G={state:"menu",score:0,hi:+(localStorage.getItem("bf.hi")||0),stage:1,bestStage:+(localStorage.getItem("bf.stage")||0),
  map:[],soft:[],items:[],explosions:[],bombs:[],player:null,bots:[],keys:{},t:0,paused:false,dead:false,cleared:false,speed:1};
const WALK=CELL*2.3;

/* ---------- 关卡生成 ---------- */
function makeMap(stage){
  const rows=[],soft=[];
  for(let r=0;r<ROWS;r++){ const row=[]; for(let c=0;c<COLS;c++){
    let ch=" ";
    if(c===0||r===0||c===COLS-1||r===ROWS-1) ch="X";
    else if(c%2===0&&r%2===0) ch="X";
    row.push(ch);
  } rows.push(row); }
  // 软块(可炸)
  const softCount=Math.min(46+stage*6,72);
  let placed=0,guard=0;
  while(placed<softCount&&guard++<2000){
    const c=1+((Math.random()*11)|0), r=1+((Math.random()*10)|0);
    if(rows[r][c]===" " && !((c<=2&&r<=2)||(c>=COLS-3&&r<=2)||(c<=2&&r>=ROWS-3)||(c>=COLS-3&&r>=ROWS-3))){
      rows[r][c]="B"; soft.push([c,r]); placed++;
    }
  }
  G.map=rows; G.soft=soft;
}
function cellFree(c,r,ignorePlayer){ const ch=G.map[r]?.[c]; if(ch==="X"||ch==="B") return false;
  for(const b of G.bombs){ if(b.gx===c&&b.gy===r&&(b.t>=0.3||b.owner===ignorePlayer)) return false; }
  return true; }
function makePlayer(){ return {owner:"p",gx:1,gy:1,x:CELL+CELL/2,y:CELL+CELL/2,dir:0,moving:false,rng:2,cnt:1,spd:1,dead:false,inv:0,t:0,placing:0,trappedT:0,points:0}; }
function makeBot(id,gx,gy){ return {owner:"b"+id,gx,gy,x:gx*CELL+CELL/2,y:gy*CELL+CELL/2,dir:0,moving:false,rng:1,cnt:1,spd:1.9,dead:false,inv:0,t:Math.random(),cd:0,atkCd:0,trappedT:0}; }

/* ---------- 输入 ---------- */
const P1MOVE={up:["KeyW","ArrowUp"],down:["KeyS","ArrowDown"],left:["KeyA","ArrowLeft"],right:["KeyD","ArrowRight"]};
function held(k){ return G.keys[k]===true; }
function p1Move(){ const u=held(P1MOVE.up[0])||held(P1MOVE.up[1]),d=held(P1MOVE.down[0])||held(P1MOVE.down[1]),
  l=held(P1MOVE.left[0])||held(P1MOVE.left[1]),r=held(P1MOVE.right[0])||held(P1MOVE.right[1]);
  return {x:(r?1:0)-(l?1:0), y:(d?1:0)-(u?1:0)}; }

/* ---------- 泡泡/爆炸 ---------- */
function placeBomb(e){
  if(e.dead||e.trappedT>0) return;
  if(e.placing>0) return;
  // 当前格已有泡泡
  const gx=Math.round((e.x-CELL/2)/CELL), gy=Math.round((e.y-CELL/2)/CELL);
  let cnt=0; for(const b of G.bombs) if(b.owner===e.owner) cnt++;
  if(cnt>=e.cnt) return;
  G.bombs.push({owner:e.owner,gx,gy,x:gx*CELL,y:gy*CELL,t:0,rng:e.rng});
  e.placing=0.18;
}
function explodeBomb(b){
  const cells=[[b.gx,b.gy]];
  const dirs=[[1,0],[-1,0],[0,1],[0,-1]];
  for(const [dx,dy] of dirs){
    for(let s=1;s<=b.rng;s++){
      const c=b.gx+dx*s, r=b.gy+dy*s;
      if(c<0||r<0||c>=COLS||r>=ROWS) break;
      const ch=G.map[r][c];
      if(ch==="X") break;
      cells.push([c,r]);
      if(ch==="B"){ G.map[r][c]=" "; dropItem(c,r); break; }
      // 泡泡引燃
      const bb=G.bombs.find(x=>x.gx===c&&x.gy===r&&x.t<4.99);
      if(bb){ bb.t=4.9; break; }
    }
  }
  // 引爆递归
  for(const bb of [...G.bombs]) if(bb.t>=4.9&&bb!==b) { G.bombs=[...G.bombs]; }
  G.explosions.push({cells,t:0});
  const dead=G.bombs.filter(x=>x!==b&&x.t>=4.9);
  // 移除 b
  G.bombs=G.bombs.filter(x=>x!==b);
  // 连锁: 立即炸其余被引燃的
  for(const d of dead) explodeBomb(d);
  // 判定命中
  for(const [c,r] of cells){
    if(G.player&&!G.player.dead){
      const pc=Math.round((G.player.x-CELL/2)/CELL), pr=Math.round((G.player.y-CELL/2)/CELL);
      if(pc===c&&pr===r) killPlayer();
    }
    for(const e of G.bots){
      if(e.dead) continue;
      const bc=Math.round((e.x-CELL/2)/CELL), br=Math.round((e.y-CELL/2)/CELL);
      if(bc===c&&br===r){ e.dead=true; snd.ko(); G.score+=200; }
    }
  }
  snd.pop();
}
function killPlayer(){ if(G.player.inv>0) return; G.player.dead=true; G.score=Math.max(0,G.score-50); snd.die(); }
function dropItem(c,r){
  const p=Math.random();
  if(p<0.10){ G.items.push({kind:"spd",c,r}); }
  else if(p<0.20){ G.items.push({kind:"rng",c,r}); }
  else if(p<0.30){ G.items.push({kind:"cnt",c,r}); }
  else if(p<0.38){ G.items.push({kind:"pts",c,r}); }
}

/* ---------- 实体移动(像素, 方向) ---------- */
function moveEntity(e,dt,dirx,diry){
  if(e.trappedT>0||e.dead) return;
  const spd=WALK*e.spd*G.speed*(e.owner==="p"?1:0.85);
  if(dirx!==0&&diry!==0){ dirx=dirx*0.7071; diry=diry*0.7071; }
  // 目标格
  const cur=[Math.round((e.x-CELL/2)/CELL),Math.round((e.y-CELL/2)/CELL)];
  if(e.moving===false){
    // 起步
    const nx=cur[0]+Math.sign(dirx), ny=cur[1]+Math.sign(diry);
    if(dirx!==0&&cellFree(nx,cur[1],e.owner)){ e.target=[nx,cur[1]]; e.dir=dirx>0?1:3; e.moving=true; }
    else if(diry!==0&&cellFree(cur[0],ny,e.owner)){ e.target=[cur[0],ny]; e.dir=diry>0?2:0; e.moving=true; }
    return;
  }
  if(e.moving){
    const tx=e.target[0]*CELL+CELL/2, ty=e.target[1]*CELL+CELL/2;
    const dx=tx-e.x, dy=ty-e.y;
    const len=Math.hypot(dx,dy);
    if(len<4){ e.x=tx; e.y=ty; e.moving=false; e.gx=e.target[0]; e.gy=e.target[1]; return; }
    e.x+=dx/len*spd*dt; e.y+=dy/len*spd*dt;
  }
}

/* ---------- 机器人 AI ---------- */
function botAI(e,dt){
  if(e.dead||e.trappedT>0) return;
  e.t+=dt; e.cd-=dt; e.atkCd-=dt;
  const p=G.player;
  const dx=p?p.gx-e.gx:0, dy=p?p.gy-e.gy:0;
  const dist=Math.abs(dx)+Math.abs(dy);
  // 放炸弹: 靠近玩家且冷却好; 避免贴着自己的炸弹
  if(e.atkCd<=0 && dist<=3 && e.cd<=0 && Math.random()<dt*3){
    placeBomb(e); e.atkCd=0.8; e.cd=2.5+Math.random()*1.5;
  }
  // 优先远离自己刚放的泡泡
  const nearOwn=G.bombs.some(b=>b.owner===e.owner&&b.t<0.9&&Math.abs(b.gx-e.gx)+Math.abs(b.gy-e.gy)<=1);
  if(e.moving===false && e.t>0.25){
    e.t=0;
    let dirx=0,diry=0;
    if(nearOwn){ dirx=Math.sign(e.gx-p.gx)||(Math.random()<0.5?1:-1); diry=Math.sign(e.gy-p.gy)||(Math.random()<0.5?1:-1); }
    else {
      // 偏向玩家走
      if(Math.abs(dx)>Math.abs(dy)) dirx=Math.sign(dx); else diry=Math.sign(dy);
      if(Math.random()<0.35){ const opts=[[1,0],[-1,0],[0,1],[0,-1]]; const o=opts[(Math.random()*4)|0]; dirx=o[0]; diry=o[1]; }
    }
    moveEntity(e,dt,dirx,diry);
  } else if(e.moving) moveEntity(e,dt,1,1);
  else if(e.moving===false) moveEntity(e,dt,1,0);
}

/* ---------- 波次/胜负 ---------- */
function startStage(stage){
  G.stage=stage; G.score=G.score; G.dead=false; G.cleared=false; G.t=0;
  G.bombs=[]; G.explosions=[]; G.items=[];
  makeMap(stage);
  G.player=makePlayer(); G.player.gx=1; G.player.gy=1; G.player.x=CELL+CELL/2; G.player.y=CELL+CELL/2;
  const botCount=Math.min(2+stage,5);
  G.bots=[];
  const spots=[[COLS-2,1],[COLS-2,ROWS-2],[1,ROWS-2],[COLS-2,6],[COLS-2,4]];
  for(let i=0;i<botCount;i++){ const [c,r]=spots[i%spots.length]; G.bots.push(makeBot(i,c,r)); }
  setState("play");
}
function update(dt){
  G.t+=dt;
  if(G.state!=="play"||G.paused) return;
  const p=G.player;
  // 玩家
  if(!p.dead){
    p.placing=Math.max(0,p.placing-dt);
    p.inv=Math.max(0,p.inv-dt);
    if(G.keys.Space||G.keys.Enter){ if(p.placing<=0) placeBomb(p); }
    const m=p1Move();
    moveEntity(p,dt,m.x,m.y);
    // 吃道具
    for(let i=G.items.length-1;i>=0;i--){
      const it=G.items[i];
      if(Math.round((p.x-CELL/2)/CELL)===it.c&&Math.round((p.y-CELL/2)/CELL)===it.r){
        if(it.kind==="spd"){p.spd=Math.min(2.6,p.spd+0.4);} else if(it.kind==="rng"){p.rng=Math.min(6,p.rng+1);}
        else if(it.kind==="cnt"){p.cnt=Math.min(4,p.cnt+1);} else {p.points=0;G.score+=100;}
        snd.pick(); G.items.splice(i,1);
      }
    }
  }
  // 机器人
  for(const e of G.bots) botAI(e,dt);
  // 泡泡演化
  for(let i=G.bombs.length-1;i>=0;i--){
    const b=G.bombs[i];
    b.t+=dt;
    if(b.t>=2.6) explodeBomb(b);
  }
  // 被困判定
  for(const ent of [p,...G.bots]){
    if(ent.dead) continue;
    const c=Math.round((ent.x-CELL/2)/CELL), r=Math.round((ent.y-CELL/2)/CELL);
    const b=G.bombs.find(x=>x.gx===c&&x.gy===r&&x.t>=0.3);
    if(b){ ent.trappedT=Math.min(3,ent.trappedT+dt); }
    else ent.trappedT=Math.max(0,ent.trappedT-dt*2);
  }
  // 被困者在泡泡爆裂时死亡: 由 explodeBomb 处理; 若被困超时也死
  for(const ent of [p,...G.bots]){
    if(ent.dead) continue;
    if(ent.trappedT>=3){ if(ent===p) killPlayer(); else { ent.dead=true; G.score+=100; snd.ko(); } }
  }
  // 或被困者被自己/他人泡泡爆死 —— explodeBomb 已判定
  // 爆炸特效
  for(let i=G.explosions.length-1;i>=0;i--){ const e=G.explosions[i]; e.t+=dt; if(e.t>0.4) G.explosions.splice(i,1); }
  // 胜负
  if(p.dead){ G.dead=true; setTimeout(()=>{ setState("over"); saveHi(); },600); G.paused=true; return; }
  const botsAlive=G.bots.filter(b=>!b.dead).length;
  if(botsAlive===0 && !G.cleared){
    G.cleared=true; G.score+=500;
    if(G.bestStage<G.stage){ G.bestStage=G.stage; localStorage.setItem("bf.stage",String(G.bestStage)); }
    setTimeout(()=>setState("clear"),600); G.paused=true;
    snd.clear();
    return;
  }
  updateHUD();
}
function saveHi(){ if(G.score>G.hi){ G.hi=G.score; localStorage.setItem("bf.hi",String(G.hi)); } }

/* ---------- 渲染 ---------- */
function render(){
  // 背景
  ctx.fillStyle="#101418"; ctx.fillRect(0,0,COLS*CELL,ROWS*CELL);
  // 网格底色
  for(let r=0;r<ROWS;r++)for(let c=0;c<COLS;c++){
    const ch=G.map[r]?.[c];
    if(ch==="X"){ ctx.fillStyle="#3a6ea5"; ctx.fillRect(c*CELL,r*CELL,CELL,CELL); ctx.fillStyle="#487fb8"; ctx.fillRect(c*CELL+3,r*CELL+3,CELL-6,CELL-6); }
    else if(ch==="B"){ ctx.fillStyle="#7a5a34"; ctx.fillRect(c*CELL,r*CELL,CELL,CELL); ctx.fillStyle="#8f6a3d"; ctx.fillRect(c*CELL+2,r*CELL+2,CELL-4,CELL-4); ctx.fillStyle="#6b4c28"; ctx.fillRect(c*CELL+6,r*CELL+6,CELL-12,CELL-12); }
    else { ctx.fillStyle=(c+r)%2?"#16202a":"#131b24"; ctx.fillRect(c*CELL,r*CELL,CELL,CELL); }
  }
  // 道具
  for(const it of G.items){
    const x=it.c*CELL, y=it.r*CELL;
    ctx.fillStyle=it.kind==="spd"?"#38bdf8":it.kind==="rng"?"#a78bfa":it.kind==="cnt"?"#fbbf24":"#4ade80";
    ctx.beginPath(); ctx.arc(x+CELL/2,y+CELL/2,11,0,7); ctx.fill();
    ctx.fillStyle="#0b1026"; ctx.font="bold 13px sans-serif"; ctx.textAlign="center"; ctx.textBaseline="middle";
    ctx.fillText(it.kind==="spd"?"🦿":it.kind==="rng"?"🦾":it.kind==="cnt"?"⚡":"$",x+CELL/2,y+CELL/2+1);
  }
  // 泡泡
  for(const b of G.bombs){
    const grow=Math.min(1,b.t/0.3);
    const x=b.x+CELL/2, y=b.y+CELL/2;
    ctx.globalAlpha=0.9;
    ctx.beginPath(); ctx.arc(x,y,12*grow,0,7); ctx.fillStyle=b.t>=0.3?"#7dd3fc":"rgba(125,211,252,.5)"; ctx.fill();
    ctx.strokeStyle="#0ea5e9"; ctx.lineWidth=2; ctx.stroke();
    if(b.t>1.9){ ctx.globalAlpha=1; ctx.fillStyle="#fff"; ctx.font="bold 12px sans-serif"; ctx.textAlign="center"; ctx.textBaseline="middle"; ctx.fillText("💥",x,y); ctx.globalAlpha=0.9; }
    ctx.globalAlpha=1;
  }
  // 爆炸
  for(const ex of G.explosions){
    ctx.fillStyle="rgba(251,146,60,.9)";
    for(const [c,r] of ex.cells) if(G.map[r]?.[c]!=="X"){ ctx.fillRect(c*CELL+4,r*CELL+4,CELL-8,CELL-8); }
  }
  // 实体(按 y 排序)
  const ents=[G.player,...G.bots].filter(e=>e&&!e.dead);
  for(const e of ents){
    const col=e.owner==="p"?"#fca5a5":"#fbbf24";
    ctx.fillStyle=col; ctx.beginPath(); ctx.arc(e.x,e.y,13,0,7); ctx.fill();
    // 脚/头
    ctx.fillStyle=e.owner==="p"?"#dc2626":"#9333ea"; ctx.fillRect(e.x-9,e.y-9,18,6);
    ctx.fillStyle="#fff"; ctx.beginPath(); ctx.arc(e.x+4,e.y-2,3,0,7); ctx.fill();
    if(e.trappedT>0){ ctx.fillStyle="rgba(56,189,248,.85)"; ctx.beginPath(); ctx.arc(e.x,e.y,15,0,7); ctx.fill(); }
  }
  // HUD 顶部
  ctx.fillStyle="#0b1016"; ctx.globalAlpha=.6; ctx.fillRect(0,0,COLS*CELL,26); ctx.globalAlpha=1;
  ctx.fillStyle="#fff"; ctx.font="bold 13px sans-serif"; ctx.textAlign="left"; ctx.textBaseline="top";
  ctx.fillText("SCORE "+G.score,6,6);
  ctx.fillStyle="#fbbf24"; ctx.fillText("HI "+G.hi,130,6);
  ctx.textAlign="right"; ctx.fillStyle="#7dd3fc";
  ctx.fillText("第"+G.stage+"关 · 剩敌 "+(G.bots.filter(b=>!b.dead).length),COLS*CELL-6,6);
}
function updateHUD(){ el.score.textContent=G.score; el.hi.textContent=G.hi; el.stage.textContent=G.stage; }

/* ============ 音频 ============ */
let AC=null,muted=localStorage.getItem("bf.mute")==="1";
const snd={ ensure(){ if(!AC){try{AC=new (window.AudioContext||window.webkitAudioContext)();}catch(e){}} if(AC&&AC.state==="suspended")AC.resume(); },
  tone(f,d,ty,v,sl){ if(muted)return; const a=AC; if(!a)return; const o=a.createOscillator(),g=a.createGain();
    o.type=ty||"square"; o.frequency.setValueAtTime(f,a.currentTime); if(sl)o.frequency.exponentialRampToValueAtTime(Math.max(40,f*sl),a.currentTime+d);
    g.gain.setValueAtTime(v||0.04,a.currentTime); g.gain.exponentialRampToValueAtTime(0.0001,a.currentTime+d);
    o.connect(g); g.connect(a.destination); o.start(); o.stop(a.currentTime+d+0.02); },
  pop(){ this.tone(160,0.1,"sawtooth",0.05,1.5); }, pick(){ this.tone(660,0.09,"square",0.04,1.6); setTimeout(()=>this.tone(880,0.08,"square",0.04),70); },
  ko(){ this.tone(300,0.2,"sawtooth",0.05,0.5); }, die(){ this.tone(240,0.4,"sawtooth",0.06,0.4); }, clear(){ [523,659,784,1046].forEach((f,i)=>setTimeout(()=>this.tone(f,0.16,"triangle",0.07),i*120)); } };

/* ============ 状态机 ============ */
function setState(s){
  G.state=s; G.paused=false;
  for(const id of ["ovlMenu","ovlPause","ovlOver","ovlClear"]) $(id).classList.add("hidden");
  if(s==="menu"){ el.mnHi.textContent=G.hi; el.mnStage.textContent=G.bestStage?("第"+G.bestStage+"关"):"未通关"; $( "ovlMenu").classList.remove("hidden"); }
  else if(s==="pause"){ $( "ovlPause").classList.remove("hidden"); G.paused=true; }
  else if(s==="over"){ el.ovScore.textContent=G.score; el.ovHi.textContent=G.hi; el.ovStage.textContent=G.bestStage; $( "ovlOver").classList.remove("hidden"); }
  else if(s==="clear"){ el.clScore.textContent=G.score; el.clStage.textContent=G.stage+1; $( "ovlClear").classList.remove("hidden"); }
  updateHUD();
}
function startGame(){ snd.ensure(); G.score=0; saveHi(); G.stage=1; startStage(1); }
function nextStage(){ G.stage++; startStage(G.stage); }

/* ============ 主循环 ============ */
document.addEventListener("keydown",e=>{
  if(["ArrowLeft","ArrowRight","ArrowUp","ArrowDown","Space"].includes(e.code)) e.preventDefault();
  if(["Space","Enter"].includes(e.code)&&document.activeElement&&document.activeElement.blur) document.activeElement.blur();
  G.keys[e.code]=true;
  if(e.code==="KeyP") togglePause();
});
document.addEventListener("keyup",e=>{ G.keys[e.code]=false; });
cv.addEventListener("click",()=>{ snd.ensure(); if(G.state==="play"&&G.player&&!G.player.dead) placeBomb(G.player); });
document.querySelectorAll(".touch button").forEach(b=>{ const k=b.dataset.k;
  b.addEventListener("touchstart",e=>{ e.preventDefault(); snd.ensure(); G.keys[k]=true; },{passive:false});
  b.addEventListener("touchend",e=>{ e.preventDefault(); G.keys[k]=false; },{passive:false}); });
$("btnStart").addEventListener("click",startGame);
$("btnResume").addEventListener("click",()=>togglePause());
$("btnRestart").addEventListener("click",()=>{ startStage(G.stage); });
$("btnPause").addEventListener("click",()=>togglePause());
$("btnAgain").addEventListener("click",startGame);
$("btnOverMenu").addEventListener("click",()=>setState("menu"));
$("btnNext").addEventListener("click",nextStage);
$("btnClMenu").addEventListener("click",()=>setState("menu"));
$("btnMute").addEventListener("click",()=>{ muted=!muted; localStorage.setItem("bf.mute",muted?"1":"0"); $("btnMute").textContent=muted?"🔇":"🔊"; });
$("btnMute").textContent=muted?"🔇":"🔊";
function togglePause(){ if(G.state!=="play"&&G.state!=="pause")return; setState(G.state==="play"?"pause":"play"); }

let _last=0;
function frame(ts){ const dt=Math.min(0.05,(ts-_last)/1000||0.016); _last=ts; update(dt); render(); requestAnimationFrame(frame); }

/* ============ 测试钩子 ============ */
window.__BF={
  getState:()=>({state:G.state,score:G.score,hi:G.hi,bestStage:G.bestStage,stage:G.stage,
    player:G.player?{x:+G.player.x.toFixed(0),y:+G.player.y.toFixed(0),gx:G.player.gx,gy:G.player.gy,dead:G.player.dead,rng:G.player.rng,cnt:G.player.cnt,spd:G.player.spd,trappedT:+G.player.trappedT.toFixed(2)}:null,
    bots:G.bots.map(b=>({x:+b.x.toFixed(0),y:+b.y.toFixed(0),gx:b.gx,gy:b.gy,dead:b.dead})),
    bombs:G.bombs.map(b=>({gx:b.gx,gy:b.gy,t:+b.t.toFixed(2),rng:b.rng})),items:G.items.length}),
  start:startGame,
  dbg:()=>({player:G.player, mapRows:G.map?G.map.length:null, state:G.state}),
  test:{
    setKey:(k,on)=>{ G.keys[k]=on; },
    step:dt=>update(dt||1/60), steps:n=>{ for(let i=0;i<n;i++) update(1/60); },
    setP:(x,y)=>{ const p=G.player; p.gx=x;p.gy=y;p.x=x*CELL+CELL/2;p.y=y*CELL+CELL/2;p.moving=false; },
    placeBombAt:(x,y)=>{ const bb={owner:"t",gx:x,gy:y,x:x*CELL,y:y*CELL,t:2.59,rng:2}; G.bombs.push(bb); },
    bombAll:()=>{ G.bots.forEach(b=>b.dead=true); G.bots=[]; },
    addScore:n=>{ G.score+=n; },
  },
};

/* ---------- 启动 ---------- */
el.mnHi.textContent=G.hi; el.mnStage.textContent=G.bestStage?("第"+G.bestStage+"关"):"未通关";
updateHUD(); setState("menu"); requestAnimationFrame(frame);

