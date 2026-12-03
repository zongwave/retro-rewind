
"use strict";
const cv=document.getElementById("game"),ctx=cv.getContext("2d");
const $=id=>document.getElementById(id);
const el={score:$("sScore"),hi:$("sHi"),len:$("sLen"),mnHi:$("mnHi"),mnBest:$("mnBest"),ovScore:$("ovScore"),ovHi:$("ovHi"),ovBest:$("ovBest")};
const N=20,CELL=20;
const G={state:"menu",score:0,hi:+(localStorage.getItem("sn.hi")||0),best:+(localStorage.getItem("sn.best")||3), // 最长身
  snake:[{x:9,y:10},{x:8,y:10},{x:7,y:10}],dir:{x:1,y:0},next:{x:1,y:0},food:null,fx:0,acc:0,spd:8,t:0,keys:{},paused:false};
function spawnFood(){ G.food=null; let tries=0;
  while(G.food==null&&tries++<300){ const x=(Math.random()*N)|0, y=(Math.random()*N)|0;
    if(G.snake.every(s=>s.x!==x||s.y!==y)) G.food={x,y}; } }
function startGame(){ G.score=0; G.snake=[{x:9,y:10},{x:8,y:10},{x:7,y:10}]; G.dir={x:1,y:0}; G.next={x:1,y:0}; G.acc=0; G.spd=8; spawnFood(); setState("play"); updateHUD(); }
function step(){
  const d=G.dir;
  const nx=G.snake[0].x+d.x, ny=G.snake[0].y+d.y;
  // 撞墙/咬尾
  if(nx<0||ny<0||nx>=N||ny>=N||G.snake.some(s=>s.x===nx&&s.y===ny)){ gameOver(); return; }
  G.snake.unshift({x:nx,y:ny});
  if(nx===G.food.x&&ny===G.food.y){ G.score++; snd.pick(); spawnFood(); G.spd=Math.min(16,8+G.score*0.5); }
  else G.snake.pop();
  updateHUD();
}
function gameOver(){ 
  if(G.score>G.hi){ G.hi=G.score; localStorage.setItem("sn.hi",String(G.hi)); }
  if(G.snake.length>G.best){ G.best=G.snake.length; localStorage.setItem("sn.best",String(G.best)); }
  el.ovScore.textContent=G.score; el.ovHi.textContent=G.hi; el.ovBest.textContent=G.best;
  setState("over");
}
function update(dt){
  G.t+=dt; if(G.state!=="play"||G.paused) return;
  G.acc+=G.spd*dt;
  while(G.acc>=1){ G.acc-=1; if(G.state!=="play")return; step(); }
}
function render(){
  ctx.fillStyle="#0c1310"; ctx.fillRect(0,0,400,400);
  // 网格
  ctx.strokeStyle="rgba(70,110,90,.15)"; for(let i=1;i<N;i++){ ctx.beginPath(); ctx.moveTo(i*CELL,0); ctx.lineTo(i*CELL,400); ctx.stroke(); ctx.beginPath(); ctx.moveTo(0,i*CELL); ctx.lineTo(400,i*CELL); ctx.stroke(); }
  // 蛇
  for(let i=G.snake.length-1;i>=0;i--){ const s=G.snake[i];
    const c=i===0?"#a3e635":"#4ade80"; ctx.fillStyle=c; ctx.fillRect(s.x*CELL+1,s.y*CELL+1,CELL-2,CELL-2);
    if(i===0){ ctx.fillStyle="#fff"; ctx.fillRect(s.x*CELL+CELL/2-3,s.y*CELL+3,3,3); ctx.fillRect(s.x*CELL+CELL/2+2,s.y*CELL+3,3,3); }
    else if(i%3===0){ ctx.fillStyle="rgba(30,80,50,.4)"; ctx.fillRect(s.x*CELL+3,s.y*CELL+3,CELL-6,CELL-6); }
  }
  // 食物
  if(G.food){ ctx.fillStyle="#fbbf24"; ctx.beginPath(); ctx.arc(G.food.x*CELL+CELL/2,G.food.y*CELL+CELL/2,7,0,7); ctx.fill(); ctx.fillStyle="#fff"; ctx.beginPath(); ctx.arc(G.food.x*CELL+CELL/2-2,G.food.y*CELL+CELL/2-2,2,0,7); ctx.fill(); }
  // HUD
  ctx.fillStyle="#0b1612"; ctx.globalAlpha=.55; ctx.fillRect(0,0,400,24); ctx.globalAlpha=1;
  ctx.fillStyle="#fff"; ctx.font="bold 13px sans-serif"; ctx.textAlign="left"; ctx.textBaseline="top";
  ctx.fillText("SCORE "+G.score,6,5); ctx.fillStyle="#fbbf24"; ctx.fillText("HI "+G.hi,130,5);
  ctx.textAlign="right"; ctx.fillStyle="#4ade80"; ctx.fillText("LEN "+G.snake.length,394,5);
}
function updateHUD(){ el.score.textContent=G.score; el.hi.textContent=G.hi; el.len.textContent=G.snake.length; }
function setState(s){
  G.state=s; G.paused=false;
  for(const id of ["ovlMenu","ovlPause","ovlOver"]) $(id).classList.add("hidden");
  if(s==="menu"){ el.mnHi.textContent=G.hi; el.mnBest.textContent=G.best; $("ovlMenu").classList.remove("hidden"); }
  else if(s==="pause"){ $("ovlPause").classList.remove("hidden"); G.paused=true; }
  else if(s==="over"){ $("ovlOver").classList.remove("hidden"); }
  updateHUD();
}
function togglePause(){ if(G.state!=="play"&&G.state!=="pause")return; setState(G.state==="play"?"pause":"play"); }

/* 声音 */
let AC=null,muted=localStorage.getItem("sn.mute")==="1";
const snd={ ensure(){ if(!AC){try{AC=new (window.AudioContext||window.webkitAudioContext)();}catch(e){}} if(AC&&AC.state==="suspended")AC.resume(); },
  tone(f,d){ if(muted)return; const a=AC; if(!a)return; const o=a.createOscillator(),g=a.createGain(); o.type="square"; o.frequency.setValueAtTime(f,a.currentTime); g.gain.setValueAtTime(0.04,a.currentTime); g.gain.exponentialRampToValueAtTime(0.0001,a.currentTime+d); o.connect(g); g.connect(a.destination); o.start(); o.stop(a.currentTime+d+0.02); },
  pick(){ this.tone(660,0.09); setTimeout(()=>this.tone(880,0.08),70); }, die(){ this.tone(240,0.4); } };

document.addEventListener("keydown",e=>{
  if(["ArrowLeft","ArrowRight","ArrowUp","ArrowDown","Space"].includes(e.code)) e.preventDefault();
  G.keys[e.code]=true;
  const d=(["ArrowRight","KeyD","ArrowLeft","KeyA","ArrowUp","KeyW","ArrowDown","KeyS"]);
  if(d.includes(e.code)){
    const nd= e.code==="ArrowRight"||e.code==="KeyD"?{x:1,y:0}:e.code==="ArrowLeft"||e.code==="KeyA"?{x:-1,y:0}:e.code==="ArrowUp"||e.code==="KeyW"?{x:0,y:-1}:{x:0,y:1};
    if(!(nd.x===-G.dir.x&&nd.y===-G.dir.y)) G.dir=nd;
  }
  if(e.code==="KeyP") togglePause();
  if(e.code==="Enter"&&G.state==="menu") startGame();
});
document.addEventListener("keyup",e=>{ G.keys[e.code]=false; });
$("btnStart").addEventListener("click",startGame);
$("btnResume").addEventListener("click",()=>togglePause());
$("btnPause").addEventListener("click",()=>togglePause());
$("btnAgain").addEventListener("click",startGame);
$("btnOverMenu").addEventListener("click",()=>setState("menu"));
$("btnMute").addEventListener("click",()=>{ muted=!muted; localStorage.setItem("sn.mute",muted?"1":"0"); $("btnMute").textContent=muted?"🔇":"🔊"; });
$("btnMute").textContent=muted?"🔇":"🔊";

let _last=0;
function frame(ts){ const dt=Math.min(0.05,(ts-_last)/1000||0.016); _last=ts; update(dt); render(); requestAnimationFrame(frame); }

/* 测试钩子 */
window.__SN={
  getState:()=>({state:G.state,score:G.score,hi:G.hi,best:G.best,len:G.snake.length,head:G.snake[0],dir:{...G.dir},food:G.food}),
  start:startGame,
  test:{ step:dt=>{const d=dt||1/60;G.t+=d;G.acc+=G.spd*d;while(G.acc>=1){G.acc-=1;step();}}, steps:n=>{for(let i=0;i<n;i++){window.__SN.test.step(1/8);}}, setDir:nd=>{G.dir=nd;}, addScore:n=>{G.score+=n;}, setBest:n=>{G.best=n;}, setFood:(x,y)=>G.food={x,y}, },
};
el.mnHi.textContent=G.hi; el.mnBest.textContent=G.best;
updateHUD(); setState("menu"); requestAnimationFrame(frame);

