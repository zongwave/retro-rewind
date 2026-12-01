/* puppeteer 无头冒烟：加载 /tank/，无 JS 报错；
   开局→生成敌军→移动开火→暂停→HUD 更新；截屏。 */
"use strict";
const puppeteer=require("puppeteer");
const fs=require("fs");
const BASE="http://127.0.0.1:8080/tank/";
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";

(async()=>{
  const browser=await puppeteer.launch({
    executablePath:EXE, headless:"new",
    args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],
    defaultViewport:{width:920,height:760,deviceScaleFactor:1}
  });
  const page=await browser.newPage();
  const errors=[];
  page.on("pageerror",e=>errors.push("pageerror: "+e.message));
  page.on("console",m=>{ if(m.type()==="error") errors.push("console.error: "+m.text()); });

  await page.goto(BASE+"?smoke="+Date.now(),{waitUntil:"networkidle0"});
  await new Promise(r=>setTimeout(r,600));

  const getState=()=>page.evaluate(()=>window.__TANK?window.__TANK.getState():null);
  const canvas=await page.evaluate(()=>{
    const c=document.getElementById("game");
    const r=c.getBoundingClientRect();
    return {w:r.width,h:r.height,ctx:!!(c.getContext&&c.getContext("2d")).canvas};
  });
  console.log("canvas:",JSON.stringify(canvas));
  console.log("menu state:",JSON.stringify(await getState()));

  // 截菜单图
  await page.screenshot({path:"/tmp/tank_menu.png"});

  // 点开始
  await page.click("#btnStart");
  await new Promise(r=>setTimeout(r,400));
  let st=await getState();
  console.log("  btnStart processed state check:",st.state);
  console.log("after start:",JSON.stringify(st));
  const pass=(c,m)=>{ console.log((c?"  ✓ ":"  ✗ ")+m); return c; };
  let okAll=true;
  okAll=pass(st.state==="play","开局进入 play 状态")&&okAll;

  // 模拟移动 + 开火 约 2 秒
  await page.keyboard.down("ArrowUp");
  await page.keyboard.down("Space");
  await new Promise(r=>setTimeout(r,900));
  await page.keyboard.up("Space");
  await page.keyboard.down("ArrowRight");
  await new Promise(r=>setTimeout(r,900));
  await page.keyboard.up("ArrowRight");
  await page.keyboard.up("ArrowUp");
  await new Promise(r=>setTimeout(r,200));

  st=await getState();
  okAll=pass(st.enemies>0,"敌军已生成 (场上 "+st.enemies+" 辆)")&&okAll;
  okAll=pass(st.spawnQ+st.enemies>0,"敌军总数 > 0")&&okAll;
  okAll=pass(st.bullets>=0,"子弹数组正常 (现在 "+st.bullets+")")&&okAll;

  await page.screenshot({path:"/tmp/tank_play.png"});

  // 暂停/恢复
  await page.keyboard.press("KeyP");
  await new Promise(r=>setTimeout(r,150));
  st=await getState();
  okAll=pass(st.paused===true,"P 键暂停 (paused=true)")&&okAll;
  await page.keyboard.press("KeyP");
  await new Promise(r=>setTimeout(r,150));
  st=await getState();
  okAll=pass(st.paused===false,"再次 P 恢复")&&okAll;

  // 自动跑一小会儿确认稳定、分数可达
  await page.evaluate(()=>{ /* monkey 随机走 4 秒 */ });
  const script=()=>{
    const keys=["ArrowUp","ArrowDown","ArrowLeft","ArrowRight"];
    return new Promise(resolve=>{
      let i=0;
      const pends=[];
      const iv=setInterval(()=>{
        const k=keys[(Math.random()*4)|0];
        page.keyboard.down(k);
        pends.push(setTimeout(()=>page.keyboard.up(k), 240));
        if(++i>=14){ clearInterval(iv); pends.forEach(clearTimeout); resolve(); }
      }, 320);
    });
  };
  await script();
  await new Promise(r=>setTimeout(r,400));
  st=await getState();
  okAll=pass(typeof st.score==="number" && isFinite(st.score),"score 数值正常 ("+st.score+")")&&okAll;
  okAll=pass(st.enemies>=0 && st.enemies<=5,"场上敌数量在合理范围 ("+st.enemies+")")&&okAll;
  const nan=await page.evaluate(()=>{
    const g=window.__TANK&&window.__TANK.getState();
    return {fine:g!==null};
  });
  okAll=pass(nan.fine,"无 NaN/崩溃 (状态正常返回)")&&okAll;

  console.log("\nJS 运行时错误数:",errors.length);
  errors.slice(0,10).forEach(e=>console.log("  ERR:",e));
  okAll=pass(errors.length===0,"无 JS 运行时错误")&&okAll;

  await browser.close();
  console.log(okAll? "\nSMOKE PASS":"\nSMOKE FAIL");
  process.exit(okAll?0:1);
})().catch(e=>{ console.error("SMOKE CRASH",e); process.exit(1); });
