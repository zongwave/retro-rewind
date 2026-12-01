"use strict";
const puppeteer=require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const ok=(c,m)=>console.log((c?"  ✓ ":"  ✗ ")+m);
(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],defaultViewport:{width:500,height:560}});
  const page=await browser.newPage(); const errs=[];
  page.on("pageerror",e=>errs.push(e.message)); page.on("console",m=>{if(m.type()==="error")errs.push(m.text().slice(0,120));});
  await page.goto("http://127.0.0.1:8080/snake/?t="+Date.now(),{waitUntil:"networkidle0"});
  const S=()=>page.evaluate(()=>window.__SN.getState());
  const T=f=>page.evaluate(f);
  let st=await S(); ok(st.state==="menu","初始菜单");
  await T(()=>window.__SN.start()); st=await S();
  ok(st.state==="play"&&st.len===3,"开局 play, 身长3");
  // A) 确定性吃食物: 前方一格放食物, 右走一步 → 得分
  await T(()=>window.__SN.test.setDir({x:1,y:0}));
  await T(()=>window.__SN.test.setFood(10,10));
  await T(()=>window.__SN.test.steps(2));
  st=await S(); ok(st.score===1&&st.len===4,"吃食物: score="+st.score+" len="+st.len);
  // B) 连续吃5个变长, 然后撞墙 → 结束 → 最高分/最长身落盘
  await T(()=>window.__SN.start());
  await T(()=>window.__SN.test.setDir({x:1,y:0}));
  await T(()=>{ for(let i=0;i<5;i++){ const h=window.__SN.getState().head; window.__SN.test.setFood(h.x+1,h.y); window.__SN.test.steps(2); } });
  st=await S(); ok(st.score===5,"连续吃5个 score="+st.score+" len="+st.len);
  await T(()=>window.__SN.test.setDir({x:1,y:0}));
  await T(()=>window.__SN.test.steps(40)); // 撞右墙
  st=await S(); ok(st.state==="over","撞墙判负 state="+st.state);
  const hi=await T(()=>localStorage.getItem("sn.hi"));
  ok(hi==="5","最高分落盘 sn.hi="+hi);
  const best=await T(()=>localStorage.getItem("sn.best"));
  ok(+best>=8,"最长身落盘 sn.best="+best+" (>=8)");
  // 菜单显示最长身(回菜单后刷新)
  await page.click("#btnOverMenu"); await new Promise(r=>setTimeout(r,200));
  const mn=await T(()=>document.getElementById("mnBest").textContent);
  ok(+mn>=8,"菜单显示最长身 mnBest="+mn+" (存档="+await T(()=>localStorage.getItem("sn.best"))+")");
  await page.click("#btnMute");
  ok((await T(()=>localStorage.getItem("sn.mute")))=="1","静音落盘 sn.mute=1");
  console.log("JS 报错:",errs.length?errs:"无");
  console.log(errs.length?"SN SMOKE FAIL":"SN SMOKE PASS");
  await browser.close();
})().catch(e=>{console.error("RUNNER",e);process.exit(1);});
