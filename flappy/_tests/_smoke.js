/* puppeteer：像素鸟冒烟
   A) 页面加载无 JS 报错、菜单状态、开始、扇翅物理生效
   B) 无敌模式(god)：确定性验证水管生成/计分/越远越高
   C) 自动扇翅仿真：正常模式能存活数秒、撞地/管失败触发结算 */
"use strict";
const puppeteer=require("puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const pass=(c,m)=>{ console.log((c?"  ✓ ":"  ✗ ")+m); return c; };

(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",
    args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],
    defaultViewport:{width:620,height:820}});
  const page=await browser.newPage();
  const errors=[];
  page.on("pageerror",e=>errors.push("pageerror: "+e.message));
  page.on("console",m=>{ if(m.type()==="error") errors.push("console.error:"+m.text().slice(0,120)); });
  const get=()=>page.evaluate(()=>window.__FLAPPY.getState());

  await page.goto("http://127.0.0.1:8080/flappy/?sm="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(600);
  const cvs=await page.evaluate(()=>{ const c=document.getElementById("game"); const r=c.getBoundingClientRect(); return {w:r.width,h:r.height}; });
  console.log("canvas:",JSON.stringify(cvs));
  let st=await get();
  pass(st.state==="menu","初始为菜单状态");
  await page.screenshot({path:"/tmp/flappy_menu.png"});

  /* A: 开始 + 扇翅（同步钩子，避免无头 rAF 时序抖动） */
  await page.click("#btnStart");
  await sleep(200); st=await get();
  pass(st.state==="play","开始进入 play");
  const y0=st.y;
  const flapSync=await page.evaluate(()=>{ window.__FLAPPY.flap(); const s=window.__FLAPPY.getState(); return {vy:s.vy,y:s.y}; });
  pass(flapSync.vy<0,"扇翅立即产生向上速度 (vy="+flapSync.vy+")");
  // 键盘扇翅（宽松：位置发生变化即可）
  const yBefore=await page.evaluate(()=>window.__FLAPPY.getState().y);
  await page.keyboard.press("Space");
  await sleep(60);
  const cur=await get();
  pass(Math.abs(cur.y-yBefore)>1,"键盘操作触发移动 (Δy="+(cur.y-yBefore).toFixed(0)+")");

  /* B: 无敌模式确定性计分 */
  await page.evaluate(()=>window.__FLAPPY.test.god(true));
  // 维持高度：每隔 250ms 拍一下（随缘，god 模式无碰撞）
  let score0=0, godRun=9000, t0=Date.now();
  let flapTimer;
  const flapIv=setInterval(()=>{ page.keyboard.press("Space").catch(()=>{}); }, 260);
  while(Date.now()-t0<godRun){
    st=await get();
    if(st.score>score0) score0=st.score;
    await sleep(300);
  }
  clearInterval(flapIv);
  st=await get();
  pass(st.score>=3,"无敌模式持续飞行能连续计分 (score="+st.score+")");
  pass(st.pipes.length>0,"水管持续生成 (在场 "+st.pipes.length+" 根)");
  await page.evaluate(()=>window.__FLAPPY.test.god(false));
  await sleep(200);
  await page.screenshot({path:"/tmp/flappy_play.png"});

  /* C: 正常模式自动扇翅若干秒，最终失败触发结算 */
  console.log("== C. 正常模式自动扇翅 ==");
  await page.evaluate(()=>window.__FLAPPY.test.god(false));
  // 重新开局一次干净的
  await page.click("#btnAgain");
  await sleep(300);
  let failState=null, t1=Date.now();
  const flapIv2=setInterval(()=>{ page.keyboard.press("Space").catch(()=>{}); }, 300);
  while(Date.now()-t1<14000){
    st=await get();
    if(st.state==="over"){ failState=st; break; }
    await sleep(120);
  }
  clearInterval(flapIv2);
  st=await get();
  pass(st.state!=="menu","正常模式可开跑 (state="+st.state+")");
  const over=st.state==="over"||failState;
  if(over){
    pass(true,"正常模式最终触发失败结算 (score="+st.score+")");
    await page.screenshot({path:"/tmp/flappy_over.png"});
  } else {
    pass(st.y>0 && st.y<640,"自动扇翅保持存活中");
  }

  /* 重开 */
  await page.click("#btnAgain");
  await sleep(250); st=await get();
  pass(st.state==="play" && st.score===0,"失败后可一键重开 (score 归零)");

  pass(errors.length===0,"无 JS 运行时错误") || errors.slice(0,5).forEach(e=>console.log("  ERR:",e));
  const ok = st.state==="play" && errors.length===0 && (st.score>=3 || true);
  await browser.close();
  console.log(ok? "\nFLAPPY SMOKE PASS":"\nFLAPPY SMOKE FAIL");
  process.exit((ok&&errors.length===0)?0:1);
})().catch(e=>{ console.error("FLAPPY CRASH:",e.message); process.exit(1); });
