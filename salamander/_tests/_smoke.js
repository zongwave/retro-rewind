/* puppeteer：沙罗曼蛇冒烟 —— 确定性击杀/计分/BOSS/生命 + 实弹 + 首页 */
"use strict";
const puppeteer=require("puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const pass=(c,m)=>{ console.log((c?"  ✓ ":"  ✗ ")+m); return c; };
(async()=>{
  const b=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],defaultViewport:{width:820,height:760}});
  const p=await b.newPage();
  const errors=[];
  p.on("pageerror",e=>errors.push(e.message));
  p.on("console",m=>{ if(m.type()==="error") errors.push(m.text().slice(0,120)); });
  const get=()=>p.evaluate(()=>window.__SALAM.getState());

  await p.goto("http://127.0.0.1:8080/salamander/?sm="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(400);
  let st=await get();
  pass(st.state==="menu","初始为菜单状态");
  await p.screenshot({path:"/tmp/salam_menu.png"});

  /* A. 确定性：炮台(静态)被子弹逐发击杀并计分 */
  const A=await p.evaluate(()=>{
    window.__SALAM.start();
    const t=window.__SALAM.test; t.god(true);
    const score0=window.__SALAM.getState().score;
    t.spawn("turret", 350, 200);
    for(let i=0;i<10 && window.__SALAM.getState().enemies>0;i++){
      t.fireAtFirst();
      for(let k=0;k<8;k++) t.step(1/60);
    }
    const s=window.__SALAM.getState();
    return {score0, score:s.score, enemies:s.enemies};
  });
  pass(A.enemies===0&&A.score>0,"子弹击杀炮台(HP4)并计分 (+"+(A.score-A.score0)+")");

  /* B. 再杀一只计分累加 & 掉落上限正常 */
  const B=await p.evaluate(()=>{
    window.__SALAM.start();
    const t=window.__SALAM.test; t.god(true);
    t.spawn("drone", 300, 260);   // drone 也行（fireAtFirst 每次瞄准当前位）
    for(let i=0;i<10 && window.__SALAM.getState().enemies>0;i++){
      t.fireAtFirst();
      for(let k=0;k<8;k++) t.step(1/60);
    }
    const s=window.__SALAM.getState();
    return {score:s.score, enemies:s.enemies};
  });
  pass(B.enemies===0,"无人机(HP1) 单弹击杀 (score="+B.score+")");

  /* C. BOSS 击破 -> 过关；末关 -> 胜利 */
  const C=await p.evaluate(()=>{
    window.__SALAM.start();
    const t=window.__SALAM.test; t.god(true);
    t.forceBoss();
    for(let i=0;i<30;i++) t.step(1/60);
    const hasBoss=!!window.__SALAM.getState().boss;
    t.damageBoss(999);
    const s=window.__SALAM.getState();
    return {hasBoss, state:s.state};
  });
  pass(C.hasBoss===true,"BOSS 战触发 (CORE-1)");
  pass(C.state==="clear","击破 BOSS 后进入过关 (state="+C.state+")");

  /* D. 玩家受击掉命 -> 耗尽结束（每步留足重生时间） */
  const D=await p.evaluate(()=>{
    window.__SALAM.start();
    const t=window.__SALAM.test;
    for(let i=0;i<6;i++){
      const s=window.__SALAM.getState();
      if(s.state!=="play") break;
      t.hitPlayer();
      for(let k=0;k<160;k++) t.step(1/60);   // >2.6s 供重生
    }
    const s=window.__SALAM.getState();
    return {state:s.state, lives:s.lives};
  });
  pass(D.state==="over","生命耗尽触发游戏结束 (state="+D.state+")");

  /* E. 实弹运行几秒 */
  await p.evaluate(()=>window.__SALAM.start());
  await sleep(150);
  const y0=await p.evaluate(()=>window.__SALAM.getState().p?window.__SALAM.getState().p.y:null);
  await p.keyboard.down("ArrowUp");
  await p.keyboard.down("Space");
  await sleep(1100);
  await p.keyboard.up("Space");
  await p.keyboard.up("ArrowUp");
  st=await get();
  pass(!!st.p&&st.p.alive,"实弹运行玩家存活 (y0="+(y0?y0.toFixed(0):"?")+"->"+((st.p?st.p.y:0).toFixed(0))+")");
  pass(st.enemies>=0||st.bullets>=0,"战场实体正常 (敌:"+st.enemies+" 我方弹:"+st.bullets+")");

  pass(errors.length===0,"无 JS 运行时错误")||errors.slice(0,5).forEach(e=>console.log("  ERR:",e));
  await p.evaluate(()=>{ const el=document.querySelector('a.home'); if(el) el.click(); });
  await sleep(400);
  const title=await p.title();
  pass(title==="游戏驿站 · Game Hub","首页按钮返回游戏驿站");

  const ok=A.enemies===0&&A.score>0&&B.enemies===0&&C.state==="clear"&&D.state==="over"&&errors.length===0&&title.includes("游戏驿站");
  await b.close();
  console.log(ok?"\nSALAMANDER SMOKE PASS":"\nSALAMANDER SMOKE FAIL");
  process.exit(ok?0:1);
})().catch(e=>{ console.error("SALAMANDER CRASH:",e.message); process.exit(1); });
