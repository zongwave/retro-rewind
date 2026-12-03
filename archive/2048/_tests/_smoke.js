/* puppeteer：2048 冒烟 —— 确定性合并/计分/胜负 + 键盘实操 + 首页 */
"use strict";
const puppeteer=require("puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const pass=(c,m)=>{ console.log((c?"  ✓ ":"  ✗ ")+m); return c; };
(async()=>{
  const b=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],defaultViewport:{width:640,height:860}});
  const p=await b.newPage();
  const errors=[];
  p.on("pageerror",e=>errors.push(e.message));
  p.on("console",m=>{ if(m.type()==="error") errors.push(m.text().slice(0,120)); });
  const get=()=>p.evaluate(()=>window.__T2048.getState());

  await p.goto("http://127.0.0.1:8080/2048/?sm="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(400);
  let st=await get();
  pass(st.state==="menu","初始为菜单");
  await p.click("#btnStart");
  await sleep(200); st=await get();
  const initTiles=st.grid.filter(v=>v>0).length;
  pass(st.state==="play"&&initTiles===2,"开局 play 且随机生成 2 个数字块");

  /* A. 确定性合并与计分 */
  const A=await p.evaluate(()=>{
    const t=window.__T2048.test;
    window.__T2048.start();
    t.setLine(0,[2,2,0,0]); window.__T2048.move("left");
    const s=window.__T2048.getState();
    return {row:s.grid.slice(0,4), score:s.score};
  });
  pass(A.row[0]===4&&A.row[1]===0&&A.score===4,"左移合并 [2,2,0,0]->[4,0,0,0] 得4分");

  const A2=await p.evaluate(()=>{
    const t=window.__T2048.test;
    window.__T2048.start();
    t.setLine(1,[2,2,2,0]); window.__T2048.move("left");
    return {row:window.__T2048.getState().grid.slice(4,8)};
  });
  pass(A2.row[0]===4&&A2.row[1]===2,"三连 [2,2,2,0]->[4,2,0,0]（每行只合并一次）");

  const A3=await p.evaluate(()=>{
    const t=window.__T2048.test;
    window.__T2048.start();
    t.set(0,2); t.set(8,2); window.__T2048.move("up");   // 第0列上下
    const s=window.__T2048.getState();
    return {c0:[s.grid[0],s.grid[4],s.grid[8],s.grid[12]]};
  });
  pass(A3.c0[0]===4,"上移纵向合并第0列");

  const A4=await p.evaluate(()=>{
    const t=window.__T2048.test;
    window.__T2048.start();
    t.setLine(2,[0,0,2,2]); window.__T2048.move("right");
    return {row:window.__T2048.getState().grid.slice(8,12)};
  });
  pass(A4.row[3]===4,"右移合并 [0,0,2,2]->[0,0,0,4]");

  /* B. 达成 2048 */
  const B=await p.evaluate(()=>{
    const t=window.__T2048.test;
    window.__T2048.start();
    t.setLine(0,[1024,1024,0,0]); window.__T2048.move("left");
    return {won:window.__T2048.getState().won, state:window.__T2048.getState().state};
  });
  pass(B.won===true&&B.state==="win","两 1024 合并达成 2048 -> 胜利浮层");

  /* C. 无路可走判负 */
  const C=await p.evaluate(()=>{
    const t=window.__T2048.test;
    window.__T2048.start();
    for(let r=0;r<4;r++) for(let c=0;c<4;c++) t.set(r*4+c, ((r+c)%2)?2:4);  // 满盘无同邻
    window.__T2048.move("left");
    return {over:window.__T2048.getState().over, state:window.__T2048.getState().state};
  });
  pass(C.over===true&&C.state==="over","满盘无法合并 -> 游戏结束");

  /* D. 撤销 */
  const D=await p.evaluate(()=>{
    const t=window.__T2048.test;
    window.__T2048.start();
    t.setLine(0,[2,2,0,0]);
    window.__T2048.move("left");
    const afterMove=window.__T2048.getState();
    window.__T2048.undo();
    const afterUndo=window.__T2048.getState();
    return {scoreWas:afterMove.score, scoreUndo:afterUndo.score, gridUndo:afterUndo.grid.slice(0,4)};
  });
  pass(D.scoreWas===4&&D.scoreUndo===0&&D.gridUndo[0]===2&&D.gridUndo[1]===2,"撤销恢复合并前棋盘与分数");

  /* E. 键盘实操一段时间 */
  await p.evaluate(()=>window.__T2048.start());
  await sleep(150);
  const t0=Date.now();
  while(Date.now()-t0<3000){
    await p.keyboard.press(["ArrowRight","ArrowUp","ArrowLeft","ArrowDown"][(Math.random()*4)|0]);
    await sleep(120);
  }
  st=await get();
  const tiles=st.grid.filter(v=>v>0).length;
  pass(isFinite(st.score)&&tiles>=2&&tiles<=16,"随机方向实操后网格/分数正常 (块="+tiles+")");

  pass(errors.length===0,"无 JS 运行时错误")||errors.slice(0,5).forEach(e=>console.log("  ERR:",e));
  await p.evaluate(()=>{ const el=document.querySelector('a.home'); if(el) el.click(); });
  await sleep(400);
  const title=await p.title();
  pass(title==="游戏驿站 · Game Hub","首页按钮返回游戏驿站");

  const ok=A.score===4&&B.won&&C.over&&D.scoreUndo===0&&errors.length===0&&title.includes("游戏驿站");
  await b.close();
  console.log(ok?"\n2048 SMOKE PASS":"\n2048 SMOKE FAIL");
  process.exit(ok?0:1);
})().catch(e=>{ console.error("2048 CRASH:",e.message); process.exit(1); });
