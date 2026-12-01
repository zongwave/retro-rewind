"use strict";
/* 双截龙 II（NES ROM 模拟）冒烟：jsnes 加载、渲染、输入切屏、触屏路由、无 JS 错误 */
const puppeteer=require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const ok=(c,m)=>console.log((c?"  ✓ ":"  ✗ ")+m);
(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu","--autoplay-policy=no-user-gesture-required"],defaultViewport:{width:760,height:760}});
  const page=await browser.newPage(); const errs=[];
  page.on("pageerror",e=>errs.push(e.message));
  page.on("console",m=>{if(m.type()==="error"&&!/Failed to load resource/.test(m.text()))errs.push(m.text().slice(0,120));});
  await page.goto("http://127.0.0.1:8080/doubledragon/?sm="+Date.now(),{waitUntil:"networkidle0"});
  ok(await page.evaluate(()=>typeof jsnes)==="object","jsnes 已加载");
  await page.click("#btnStart"); await sleep(3200);
  const mk=()=>page.evaluate(()=>{ const cv=document.querySelector("#nes canvas"); if(!cv)return null;
    const g=cv.getContext("2d"); const d=g.getImageData(0,0,cv.width,cv.height).data;
    let nb=0,sum=0; for(let i=0;i<d.length;i+=4){ sum+=d[i]+d[i+1]+d[i+2]; if(d[i]+d[i+1]+d[i+2]>30)nb++; }
    return {w:cv.width,h:cv.height,nb,sum}; });
  const a=await mk();
  ok(a&&a.w===256&&a.h===240,"Canvas 256x240");
  ok(a.nb>1000,"标题屏有渲染(non-black="+a.nb+")");
  const s0=await mk(); const uniq=[s0.sum];
  for(let i=0;i<5;i++){ await page.keyboard.press("Enter"); await sleep(350); uniq.push((await mk()).sum); }
  ok(new Set(uniq).size>=2,"输入 Start 触发画面切换(和="+[...new Set(uniq)].join("/")+")");
  const route=await page.evaluate(()=>{ const nes=window.__nes; if(!nes)return "no-nes";
    window.__calls=[]; const od=nes.buttonDown.bind(nes), ou=nes.buttonUp.bind(nes);
    nes.buttonDown=function(p,b){window.__calls.push("D"+p+":"+b); return od(p,b);};
    nes.buttonUp=function(p,b){window.__calls.push("U"+p+":"+b); return ou(p,b);};
    const pr=s=>{ const el=document.querySelector(s); el.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true})); el.dispatchEvent(new PointerEvent("pointerup",{bubbles:true})); };
    pr('.pad1 .dpad .k-right'); pr('.pad1 .fa button[data-k="A"]'); pr('.pad2 .fa button[data-k="B"]');
    return window.__calls.join(","); });
  ok(/D1:7.*D1:0.*D2:1/.test(route),"触屏手柄路由到双手柄("+route+")");
  console.log("JS 报错:",errs.length?errs:"无");
  console.log(errs.length?"DD2-NES SMOKE FAIL":"DD2-NES SMOKE PASS");
  await browser.close();
})().catch(e=>{console.error("RUNNER",e);process.exit(1);});
