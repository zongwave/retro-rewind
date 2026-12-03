"use strict";
const puppeteer=require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const ok=(c,m)=>console.log((c?"  ✓ ":"  ✗ ")+m);
(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],defaultViewport:{width:600,height:760}});
  const page=await browser.newPage(); const errs=[];
  page.on("pageerror",e=>errs.push(e.message)); page.on("console",m=>{if(m.type()==="error")errs.push(m.text().slice(0,120));});
  await page.goto("http://127.0.0.1:8080/bubblefighter/?t="+Date.now(),{waitUntil:"networkidle0"});
  const S=()=>page.evaluate(()=>window.__BF.getState());
  const T=f=>page.evaluate(f);
  const key=(k,on)=>page.evaluate(({k,on})=>{window.__BF.test.setKey(k,on);},{k,on});
  let st=await S(); ok(st.state==="menu","初始菜单");
  await T(()=>window.__BF.start()); st=await S();
  ok(st.state==="play"&&st.player.gx===1&&st.player.gy===1,"开局: 玩家@(1,1), 敌人="+st.bots.length);
  // 无输入稳定
  await T(()=>window.__BF.test.steps(30)); st=await S();
  ok(!st.player.dead,"1s 无输入存活");
  // 右移一格
  await key("KeyD",true); await T(()=>window.__BF.test.steps(60)); await key("KeyD",false); st=await S();
  ok(st.player.gx===2||st.player.x>CELL+10,"按 D 向右移动 gx="+st.player.gx+" x="+st.player.x.toFixed(0));
  // 放泡泡并爆炸
  await key("Space",false);
  const b0=(await S()).bombs.length;
  await key("Space",true); await T(()=>window.__BF.test.steps(4)); await key("Space",false);
  let st2=await S(); ok(st2.bombs.length===b0+1,"按空格放泡泡 (bombs="+st2.bombs.length+")");
  // 推进到爆炸(2.6s)
  await T(()=>window.__BF.test.steps(180));
  st=await S(); ok(st.bombs.length===0 && st.score>=0,"泡泡 2.6s 后爆炸清除 (score="+st.score+")");
  // 清敌通关: 记录最远关卡
  await T(()=>window.__BF.start());
  await T(()=>{ window.__BF.test.bombAll(); window.__BF.test.addScore(999); });
  await T(()=>window.__BF.test.steps(120)); // 清场 setTimeout 600ms 需要真实时间, 直接读 clearT? 用真实等待
  await new Promise(r=>setTimeout(r,900));
  st=await S();
  ok(st.state==="clear","清场通关 state="+st.state);
  ok(st.bestStage>=1 && (await T(()=>localStorage.getItem("bf.stage")))===String(st.bestStage),"最远关卡已存 bf.stage="+await T(()=>localStorage.getItem("bf.stage")));
  // 最高分落盘
  await T(()=>{ window.__BF.start(); window.__BF.test.addScore(1234); window.__BF.test.bombAll(); });
  await new Promise(r=>setTimeout(r,900));
  st=await S();
  const hi=await T(()=>localStorage.getItem("bf.hi"));
  ok(st.state==="clear"&&(+hi)>=1234,"最高分落盘 bf.hi="+hi+" (>=1234)");
  // 静音
  await page.click("#btnMute"); const mu=await T(()=>localStorage.getItem("bf.mute"));
  ok(mu==="1","静音落盘 bf.mute="+mu);
  console.log("JS 报错:",errs.length?errs:"无");
  console.log(errs.length?"BF SMOKE FAIL":"BF SMOKE PASS");
  await browser.close();
})().catch(e=>{console.error("RUNNER",e);process.exit(1);});
