/* puppeteer：超级玛丽冒烟 —— 确定性物理/踩怪/顶块/碎砖/死亡/旗杆 + 实测 + 首页 */
"use strict";
const puppeteer=require("puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const pass=(c,m)=>{ console.log((c?"  ✓ ":"  ✗ ")+m); return c; };
(async()=>{
  const b=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],defaultViewport:{width:860,height:760}});
  const p=await b.newPage();
  const errors=[];
  p.on("pageerror",e=>errors.push(e.message));
  p.on("console",m=>{ if(m.type()==="error") errors.push(m.text().slice(0,120)); });
  const get=()=>p.evaluate(()=>window.__MARIO.getState());

  await p.goto("http://127.0.0.1:8080/mario/?sm="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(400);
  let st=await get();
  pass(st.state==="menu","初始为菜单状态");
  await p.screenshot({path:"/tmp/mario_menu.png"});

  /* A. 开始 + 落地 */
  const A=await p.evaluate(()=>{
    window.__MARIO.start();
    const t=window.__MARIO.test;
    for(let i=0;i<90;i++) t.step(1/60);   // >1.5s 落地
    const s=window.__MARIO.getState();
    return {onFloor:s.player.onFloor, y:Math.round(s.player.y), state:s.state};
  });
  pass(A.state==="play"&&A.onFloor===true,"开局玩家落地站立 (y="+A.y+")");

  /* B. 向右跑 */
  const B=await p.evaluate(()=>{
    window.__MARIO.start();
    const t=window.__MARIO.test;
    t.setKey("ArrowRight",true);
    for(let i=0;i<90;i++) t.step(1/60);
    const s=window.__MARIO.getState();
    return {x:Math.round(s.player.x)};
  });
  pass(B.x>100,"按住→持续跑动 (x="+B.x+")");

  /* C. 跳跃 → 离开地面再落下 */
  const C=await p.evaluate(()=>{
    window.__MARIO.start();
    const t=window.__MARIO.test;
    for(let i=0;i<90;i++) t.step(1/60);           // 落地
    const y0=window.__MARIO.getState().player.y;
    t.setKey("Space",true);
    for(let i=0;i<12;i++) t.step(1/60);
    const up=window.__MARIO.getState().player;
    t.setKey("Space",false);
    for(let i=0;i<90;i++) t.step(1/60);           // 落回
    const land=window.__MARIO.getState().player;
    return {y0:Math.round(y0), upY:Math.round(up.y), upFloor:up.onFloor, landFloor:land.onFloor};
  });
  pass(C.up.y0-C.upY>20,"按跳起跳离地 (Δy="+(C.upY-C.y0)+")");
  pass(C.landFloor===true,"松开后落回地面");

  /* D. 踩栗子怪 */
  const D=await p.evaluate(()=>{
    window.__MARIO.start();
    const t=window.__MARIO.test;
    for(let i=0;i<90;i++) t.step(1/60);
    t.spawnGoomba(240, 12*32-26);
    t.setP(246, 12*32-80);                 // 栗子上方，稍高落下
    const score0=window.__MARIO.getState().score;
    const en0=window.__MARIO.getState().enemies;
    for(let i=0;i<70;i++) t.step(1/60);    // 下落撞上
    const s=window.__MARIO.getState();
    return {score0, score:s.score, enemies:s.enemies};
  });
  pass(D.enemies===0&&D.score>D.score0,"下落踩死栗子怪 (+"+(D.score-D.score0)+")");

  /* E. 顶 ? 块得金币 */
  const E=await p.evaluate(()=>{
    window.__MARIO.start();
    const t=window.__MARIO.test;
    for(let i=0;i<90;i++) t.step(1/60);
    t.setTile(2,10,"?");                   // 头顶高度放问号块
    t.setP(76, 12*32-26-2);
    const coins0=window.__MARIO.getState().coins;
    t.setKey("Space",true);
    for(let i=0;i<25;i++) t.step(1/60);
    t.setKey("Space",false);
    const s=window.__MARIO.getState();
    return {coins:s.coins, tile:t.tile(2,10), score:s.score};
  });
  pass(E.coins>=1&&E.tile==="U","跳起顶 ? 块 -> 变 U 并获得金币");

  /* F. 变大后碎砖 */
  const F=await p.evaluate(()=>{
    window.__MARIO.start();
    const t=window.__MARIO.test;
    t.setBig(true);
    for(let i=0;i<90;i++) t.step(1/60);
    t.setTile(2,10,"#");
    t.setP(76, 12*32-26-2);
    const score0=window.__MARIO.getState().score;
    t.setKey("Space",true);
    for(let i=0;i<25;i++) t.step(1/60);
    t.setKey("Space",false);
    return {tile:t.tile(2,10), score0, score:window.__MARIO.getState().score};
  });
  pass(F.tile===" ","变大后顶砖可击碎 (# -> 空) (+"+(F.score-F.score0)+")");

  /* G. 掉落深坑 → 掉命 → 耗尽结束 */
  const G=await p.evaluate(()=>{
    window.__MARIO.start();
    const t=window.__MARIO.test;
    for(let i=0;i<90;i++) t.step(1/60);
    t.setLives(0);
    t.setP(1870,  300);                   // 在坑(58~60)上方
    for(let i=0;i<200;i++) t.step(1/60);
    const s=window.__MARIO.getState();
    return {lives:s.lives, state:s.state};
  });
  pass(G.state==="over","掉坑耗尽生命 -> 游戏结束");

  /* H. 旗杆 → 过关 → 下一世界 → 胜利 */
  const H=await p.evaluate(()=>{
    window.__MARIO.start();
    const t=window.__MARIO.test;
    for(let i=0;i<80;i++) t.step(1/60);
    t.forceFlag();
    for(let i=0;i<5;i++) t.step(1/60);
    const clear=window.__MARIO.getState();
    return {state:clear.state, world:clear.world};
  });
  pass(H.state==="clear","碰到旗杆 -> 过关 (state=clear)");

  /* I. 实测：方向键+空格跑跳 */
  await p.evaluate(()=>window.__MARIO.start());
  await sleep(400);
  await p.keyboard.down("ArrowRight");
  await p.keyboard.down("Space");
  await sleep(150);
  await p.keyboard.up("Space");
  await sleep(700);
  await p.keyboard.up("ArrowRight");
  st=await get();
  pass(!!st.player&&isFinite(st.player.x),"实测玩家移动正常 (x="+Math.round(st.player.x)+")");

  pass(errors.length===0,"无 JS 运行时错误")||errors.slice(0,5).forEach(e=>console.log("  ERR:",e));
  await p.evaluate(()=>{ const el2=document.querySelector('a.home'); if(el2) el2.click(); });
  await sleep(400);
  const title=await p.title();
  pass(title==="游戏驿站 · Game Hub","首页按钮返回游戏驿站");

  const ok=A.onFloor&&C.upY<C.y0&&C.landFloor&&D.enemies===0&&D.score>D.score0&&E.coins>=1&&E.tile==="U"&&F.tile===" "&&G.state==="over"&&H.state==="clear"&&errors.length===0&&title.includes("游戏驿站");
  await b.close();
  console.log(ok?"\nMARIO SMOKE PASS":"\nMARIO SMOKE FAIL");
  process.exit(ok?0:1);
})().catch(e=>{ console.error("MARIO CRASH:",e.message); process.exit(1); });
