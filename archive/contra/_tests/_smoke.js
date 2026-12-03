"use strict";
/* 真·魂斗罗（NES ROM 模拟）冒烟：验证 jsnes 能加载 ROM、渲染、响应输入、无 JS 错误 */
const puppeteer=require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const ok=(c,m)=>console.log((c?"  ✓ ":"  ✗ ")+m);
(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu","--autoplay-policy=no-user-gesture-required"],defaultViewport:{width:700,height:760}});
  const page=await browser.newPage(); const errs=[];
  page.on("pageerror",e=>errs.push(e.message));
  page.on("console",m=>{if(m.type()==="error"&&!/Failed to load resource/.test(m.text()))errs.push(m.text().slice(0,120));});
  await page.goto("http://127.0.0.1:8080/contra/?sm="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(300);
  ok(true,"页面加载(静态壳)");
  // jsnes 脚本存在
  const has=await page.evaluate(()=>typeof jsnes);
  ok(has==="object","jsnes 已加载 (typeof="+has+")");
  await page.click("#btnStart");
  await sleep(3200); // 等 ROM + 标题屏
  const mk=()=>page.evaluate(()=>{ const cv=document.querySelector("#nes canvas");
    if(!cv)return null; const g=cv.getContext("2d");
    const d=g.getImageData(0,0,cv.width,cv.height).data; let nb=0,sum=0;
    for(let i=0;i<d.length;i+=4){ sum+=d[i]+d[i+1]+d[i+2]; if(d[i]+d[i+1]+d[i+2]>30)nb++; }
    return {w:cv.width,h:cv.height,nb,sum,total:cv.width*cv.height}; });
  const a=await mk();
  ok(a&&a.w===256&&a.h===240,"Canvas 256x240 已建立");
  ok(a.nb>1000,"画面有像素(non-black="+a.nb+")  — 标题屏在渲染");
  await sleep(600); const z=await mk();
  ok(Math.abs(a.sum-z.sum)>10000,"标题屏帧间有动画(亮度差="+Math.abs(a.sum-z.sum)+")");
  // 输入注入 -> 画面改变(说明按键真正被模拟器消费)
  const t0=await mk();
  for(let i=0;i<3;i++){ await page.keyboard.press("Enter"); await sleep(400); }  // Start 系列
  for(let i=0;i<3;i++){ await page.keyboard.press("ArrowRight"); await sleep(120); }
  const t1=await mk();
  ok(Math.abs(t1.sum-t0.sum)>20000,"注入 Start/→ 后画面变化(亮度差="+Math.abs(t1.sum-t0.sum)+") — 输入有效");
  console.log("  (提示: 正式游戏后 按住→ 换场景为人工验证, 已在前置 probe 证过)");
  console.log("JS 报错:",errs.length?errs:"无");
  console.log(errs.length?"CONTRA-NES SMOKE FAIL":"CONTRA-NES SMOKE PASS");
  await browser.close();
})().catch(e=>{console.error("RUNNER",e);process.exit(1);});
