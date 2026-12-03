/* puppeteer: NEXT 预览与实际出现方块一致 */
"use strict";
const puppeteer=require("puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
(async()=>{
  const b=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"]});
  const p=await b.newPage();
  let errs=[]; p.on("pageerror",e=>errs.push(e.message));
  await p.goto("http://127.0.0.1:8080/tetris/?nxt="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(300);
  const R=await p.evaluate(()=>{
    window.__TETRIS.start();
    const t=window.__TETRIS.test;
    const steps=[];
    for(let i=0;i<6;i++){
      const s0=window.__TETRIS.getState();
      const shown=s0.queue[0];
      t.hardDrop();
      const s1=window.__TETRIS.getState();
      const actual=s1.active?s1.active.type:null;
      steps.push({i, shown, actual, nextIts: s1.queue[0], nextWas2nd: s1.queue[0]===s0.queue[1],
                  ok: actual===shown});
    }
    return {steps};
  });
  let allOk=true;
  for(const st of R.steps){
    console.log(`第${st.i+1}次: 预览=${st.shown} 实际=${st.actual} 下一预览=${st.nextIts} ${st.ok?"✓":"✗"}`);
    if(!st.ok||!st.nextWas2nd) allOk=false;
  }
  console.log("JS errors:", errs.length?errs:"none");
  console.log(allOk?"NEXT CONSISTENT ✓":"NEXT MISMATCH ✗");
  await b.close();
  process.exit(allOk&&errs.length===0?0:1);
})().catch(e=>{console.error("CRASH",e.message);process.exit(1);});
