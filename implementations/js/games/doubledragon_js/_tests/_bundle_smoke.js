"use strict";
/* 交付层冒烟：真正给用户玩的那一页（index.html + dd2-bundle.js + 地道层）。
 * 断言：bundle 装载成功、地道层例程数=期望、rAF 真跑若干帧、画面帧号在涨、
 * 无 JS 异常、无"引擎停止"、无 wild 兜底桩命中。
 * 用法: node _tests/_bundle_smoke.js [期望例程数] [秒数=6] */
const puppeteer=require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const wantN=parseInt(process.argv[2]||"0",10), SECS=parseFloat(process.argv[3]||"6");
const ok=(c,m)=>console.log((c?"  ✓ ":"  ✗ ")+m);
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
(async()=>{
  const b=await puppeteer.launch({executablePath:EXE,headless:"new",
    args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],
    defaultViewport:{width:900,height:660}});
  const page=await b.newPage(); const errs=[];
  page.on("pageerror",e=>errs.push("pageerror: "+e.message.slice(0,160)));
  page.on("console",m=>{ if(m.type()==="error" && !/Failed to load resource/.test(m.text()))
    errs.push("console: "+m.text().slice(0,160)); });
  // 资源 404 单独记账：favicon 缺失不算失败（页面本体与本 bundle 必须 200）
  page.on("response",r=>{ const u=r.url();
    if(r.status()>=400 && !/favicon/.test(u)) errs.push("HTTP "+r.status()+" "+u.slice(-60)); });
  await page.goto("http://127.0.0.1:8080/implementations/js/games/doubledragon_js/?smoke="+Date.now(),
    {waitUntil:"domcontentloaded", timeout:60000});
  // 27MB bundle 解析 + 编译层装载在负载下可能十几秒，轮询到就绪
  let ready=false, tries=0;
  for(;tries<120;tries++){ await sleep(500);
    ready=await page.evaluate(()=>!!window.__m); if(ready) break; }
  ok(ready,"bundle 装载 + 编译层就绪（轮询 "+(tries*0.5)+"s）");
  if(!ready){ console.log(errs.join("\n")); console.log("BUNDLE SMOKE FAIL"); await b.close(); process.exit(1); }
  const info=await page.evaluate(()=>{
    const m=window.__m; const r=m.idiomInfo?m.idiomInfo.routines:0;
    const n=m.compiledInfo&&m.compiledInfo.erased!==undefined?m.compiledInfo.erased:null;
    return {routines:r, erased:n};
  });
  ok(wantN<=0||info.routines===wantN,"地道层例程数="+info.routines+(wantN?"（期望 "+wantN+"）":""));
  const f0=await page.evaluate(()=>parseInt(document.getElementById("f").textContent,10)||0);
  // 真实按键：右行 + A + B + Start（走一段玩家动线）
  const press=async(code,ms)=>{ await page.evaluate(c=>window.dispatchEvent(new KeyboardEvent("keydown",{code:c})),code);
    await sleep(ms); await page.evaluate(c=>window.dispatchEvent(new KeyboardEvent("keyup",{code:c})),code); };
  await press("Enter",400); await press("KeyD",1200); await press("KeyZ",600); await press("KeyX",600);
  await sleep(SECS*1000);
  const f1=await page.evaluate(()=>parseInt(document.getElementById("f").textContent,10)||0);
  const deadTxt=await page.evaluate(()=>document.getElementById("f").innerText||"");
  const wild=await page.evaluate(()=>{const d=document.getElementById("wildbox");return d?d.innerText.slice(0,200):null;});
  ok(f1-f0>60,"rAF 帧推进 "+f0+"→"+f1+"（+"+(f1-f0)+"）");
  ok(!/引擎停止/.test(deadTxt),"引擎未停止");
  ok(!wild,"无 wild 兜底桩命中"+(wild?"："+wild:""));
  console.log("JS 报错:",errs.length?errs.slice(0,6):"无");
  const pass=(info.routines>0)&&(f1-f0>60)&&!errs.length&&!wild&&!/引擎停止/.test(deadTxt);
  console.log(pass?"BUNDLE SMOKE PASS":"BUNDLE SMOKE FAIL");
  await b.close(); process.exit(pass?0:1);
})().catch(e=>{console.error("RUNNER",e);process.exit(1);});
