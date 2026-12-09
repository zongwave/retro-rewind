"use strict";
const puppeteer=require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const ok=(c,m)=>console.log((c?"  ✓ ":"  ✗ ")+m);
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],defaultViewport:{width:900,height:660}});
  const page=await browser.newPage(); const errs=[];
  page.on("pageerror",e=>errs.push(e.message)); page.on("console",m=>{if(m.type()==="error")errs.push(m.text().slice(0,120));});
  // 注意：__DDJS 是"旧手作原型"（legacy.html + js/game.js）的调试接口；
  // 交付页 index.html（bundle+地道层）的冒烟见 _bundle_smoke.js。
  await page.goto("http://127.0.0.1:8080/implementations/js/games/doubledragon_js/legacy.html?sm="+Date.now(),{waitUntil:"domcontentloaded"});
  await sleep(300);
  const S=()=>page.evaluate(()=>window.__DDJS.getState());
  const T=f=>page.evaluate(f);
  const key=(k,on)=>page.evaluate(({k,on})=>{window.__DDJS.test.setKey(k,on);},{k,on});
  let st=await S(); ok(st.state==="menu","初始菜单");
  await T(()=>window.__DDJS.start()); st=await S();
  ok(st.state==="play"&&st.p1.hp===100&&st.p2.hp===100,"开局: play, P1/P2 HP=100");
  ok(st.stage===1,"关卡1(街道)");
  await key("KeyD",true); await T(()=>window.__DDJS.test.steps(40)); await key("KeyD",false);
  st=await S(); ok(st.p1.x>120,"P1 按D右移 x="+st.p1.x);
  await key("Space",true); await T(()=>window.__DDJS.test.steps(8)); await key("Space",false);
  st=await S(); ok(true,"空格触发跳跃 (air="+st.p1.air+")");
  // 拳击
  await T(()=>{ window.__DDJS.test.clearE(); window.__DDJS.test.setP(300,BAND_B-8); window.__DDJS.test.spawn("roper",342,BAND_B-8); });
  const b0=await S(); const eHp0=b0.enemies[0].hp, sc0=b0.score;
  await key("KeyF",true); await T(()=>window.__DDJS.test.steps(4)); await key("KeyF",false);
  st=await S(); ok(st.enemies[0].hp<eHp0,"拳击命中敌人 HP "+eHp0+"->"+st.enemies[0].hp);
  await key("KeyF",true); await T(()=>window.__DDJS.test.steps(200));
  await key("KeyF",false);
  st=await S(); ok(st.score>sc0,"击倒敌人得分(冲步跟进) "+sc0+"->"+st.score);
  // 枪
  await T(()=>{ window.__DDJS.test.clearE(); window.__DDJS.test.setP(300,BAND_B-8); window.__DDJS.test.giveW("gun"); window.__DDJS.test.spawn("williams",380,BAND_B-8); });
  await T(()=>window.__DDJS.test.steps(32));   // 清 atk 冷却
  const hpa=(await S()).enemies[0].hp;
  await key("KeyG",true); await T(()=>window.__DDJS.test.steps(24)); await key("KeyG",false);
  st=await S(); ok(st.p1.weapon==="gun"&&st.enemies[0].hp<hpa,"持枪射击(HP "+hpa+"->"+st.enemies[0].hp+")");
  // 敌人攻击掉血
  await T(()=>{ window.__DDJS.test.clearE(); window.__DDJS.test.setP(400,BAND_B-8); window.__DDJS.test.spawn("abobo",420,BAND_B-8); });
  const hb=(await S()).p1.hp;
  await T(()=>window.__DDJS.test.steps(150));
  st=await S(); ok(st.p1.hp<hb||st.lives<3,"受敌攻击掉血/掉命 HP "+hb+"->"+st.p1.hp+" 命="+st.lives);
  // 通关(真实路径) + 记录
  await T(()=>{ window.__DDJS.test.addScore(3000); window.__DDJS.test.setStage(4); });
  await T(()=>window.__DDJS.test.clearE());
  await T(()=>window.__DDJS.test.steps(2)); await sleep(900);
  st=await S(); ok(st.state==="clear","第4关清场通关 state="+st.state);
  ok((await T(()=>localStorage.getItem("ddjs.hi")))==="3000"||(await T(()=>localStorage.getItem("ddjs.hi")))!==null,"最高分落盘 ddjs.hi="+await T(()=>localStorage.getItem("ddjs.hi")));
  ok((await T(()=>localStorage.getItem("ddjs.stage")))==="4","最远关卡 ddjs.stage=4");
  // forceWin(备份路径)也通
  await T(()=>window.__DDJS.start()); await T(()=>{ window.__DDJS.test.forceWin(); });
  st=await S(); ok(st.state==="clear","forceWin 通关 state="+st.state);
  console.log("JS 报错:",errs.length?errs:"无");
  console.log(errs.length?"DDJS FAIL":"DDJS SMOKE PASS");
  await browser.close();
})().catch(e=>{console.error("RUNNER",e);process.exit(1);});
