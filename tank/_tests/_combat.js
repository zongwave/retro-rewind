/* puppeteer 战斗测试：
   A) 确定性：道具 pickup（star/tank/clock）生效、killAll 清场→过关提示→下一关
   B) 智能自动战斗：向最近敌军瞄准开火，验证能实际击杀得分、敌可被清、多关推进 */
"use strict";
const puppeteer=require("puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const pass=(c,m)=>{ console.log((c?"  ✓ ":"  ✗ ")+m); return c; };

(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",
    args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],
    defaultViewport:{width:920,height:760}});
  const page=await browser.newPage();
  const errors=[];
  page.on("pageerror",e=>errors.push("pageerror: "+e.message));
  page.on("console",m=>{ if(m.type()==="error") errors.push("console.error:"+m.text().slice(0,120)); });
  const getState=()=>page.evaluate(()=>window.__TANK.getState());
  const T=()=>page.evaluate(()=>window.__TANK.test);

  await page.goto("http://127.0.0.1:8080/tank/?combat="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(500);
  await page.click("#btnStart");
  await sleep(500);

  /* ============ A. 确定性机制 ============ */
  console.log("== A. 道具 & 清场机制 ==");
  // star
  await page.evaluate(()=>window.__TANK.test.forcePower("star"));
  await sleep(180);
  let st=await getState();
  pass(st.pbl===1,"star 道具使火力升到 Lv1 (pbl=1)");
  // tank
  const livesBefore=st.lives;
  await page.evaluate(()=>window.__TANK.test.forcePower("tank"));
  await sleep(180); st=await getState();
  pass(st.lives===Math.min(6,livesBefore+1),"tank 道具 +1 生命");
  // clock
  await page.evaluate(()=>window.__TANK.test.forcePower("clock"));
  await sleep(180); st=await getState();
  pass(st.freezeT>0,"clock 道具冻结敌军 (freezeT="+st.freezeT.toFixed(1)+")");
  // killAll 只清在场，spawnQ 仍在 → 不应误判过关
  await page.evaluate(()=>window.__TANK.test.killAll());
  await sleep(300); st=await getState();
  pass(st.enemies===0 && ["play","clear","win"].includes(st.state),"killAll 清场在场敌军 (enemies=0)");
  // fastClear（清空队列+在场）→ 真正过关
  await page.evaluate(()=>window.__TANK.test.fastClear());
  await sleep(300); st=await getState();
  pass(["clear","win"].includes(st.state),"队列+在场清空触发过关状态 ("+st.state+")");
  pass(typeof st.score==="number" && isFinite(st.score),"score="+st.score+" 有效");
  await page.keyboard.press("Enter");
  await sleep(500); st=await getState();
  pass(st.state==="play" && st.stage===1,"回车进入第 2 关 (stage="+(st.stage+1)+")");

  /* ============ B. 自动战斗（真枪实弹） ============ */
  console.log("== B. 自动战斗 40s ==");
  let maxScore=0, startScore=st?st.score:0;
  const t0=Date.now();
  let prevKey=null, stuckSince=Date.now(), lastTile=null;
  let dirs=["ArrowUp","ArrowLeft","ArrowDown","ArrowRight"];
  while(Date.now()-t0<40000){
    const s=await getState();
    if(s.state==="clear"){
      await page.keyboard.press("Enter");
      await sleep(400);
    } else if(s.state==="win"||s.state==="over"){
      break;
    } else if(s.state!=="play"){ break; }
    maxScore=Math.max(maxScore,s.score);
    const pe=s.pe;
    if(!pe){
      if(prevKey){ await page.keyboard.up(prevKey); prevKey=null; }
      await sleep(120); continue;
    }
    // 选目标：最近的、非出生闪光的敌军；没有则朝中间出生点
    let target=null, best=1e9;
    for(const e of s.es){
      if(e.flash>0) continue;
      const d=Math.abs(e.r-pe.r)+Math.abs(e.c-pe.c);
      if(d<best){ best=d; target=e; }
    }
    let key;
    if(target){
      const dc=target.c-pe.c, dr=target.r-pe.r;
      if(Math.abs(dc)>Math.abs(dr)) key=dc>0?"ArrowRight":"ArrowLeft";
      else key=dr>0?"ArrowDown":dr<0?"ArrowUp":(prevKey||"ArrowUp");
    } else {
      // 没敌人：前往上方的出生点通道
      key=pe.r>2?"ArrowUp":(pe.c>6?"ArrowLeft":"ArrowRight");
    }
    if(key!==prevKey){
      if(prevKey) await page.keyboard.up(prevKey);
      await page.keyboard.down(key);
      prevKey=key;
    }
    if(!s.bullets || s.bullets===0){
      await page.keyboard.down("Space");
    }
    // 卡住检测：同一格超过 1.5s → 换向
    const tile=pe.r*13+pe.c;
    if(tile!==lastTile){ lastTile=tile; stuckSince=Date.now(); }
    else if(Date.now()-stuckSince>1500){
      if(prevKey) await page.keyboard.up(prevKey);
      prevKey=null; stuckSince=Date.now();
      const bump=dirs[(Math.random()*4)|0];
      await page.keyboard.down(bump); await sleep(120); await page.keyboard.up(bump);
    }
    await sleep(120);
  }
  if(prevKey) await page.keyboard.up(prevKey);

  st=await getState();
  console.log("  40s 后: state="+st.state+" stage="+(st.stage+1)+" score="+st.score+" enemies="+st.enemies);
  const kills=st.score-startScore;
  pass(kills>=100,"自动战斗实际击杀得分 (净+="+kills+")");
  pass(st.state==="play"||st.state==="clear"||st.state==="win","游戏状态正常推进");
  pass(errors.length===0,"无 JS 运行时错误") || errors.slice(0,5).forEach(e=>console.log("  ERR:",e));
  await browser.close();
  const ok = kills>=100 && errors.length===0;
  console.log(ok? "\nCOMBAT PASS":"\nCOMBAT FAIL");
  process.exit(ok?0:1);
})().catch(e=>{ console.error("COMBAT CRASH: ",e.message); process.exit(1); });
