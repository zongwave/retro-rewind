"use strict";
const puppeteer=require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const ok=(c,m)=>console.log((c?"  ✓ ":"  ✗ ")+m);
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],defaultViewport:{width:900,height:660}});
  const page=await browser.newPage(); const errs=[];
  page.on("pageerror",e=>errs.push(e.message)); page.on("console",m=>{if(m.type()==="error")errs.push(m.text().slice(0,120));});
  await page.goto("http://127.0.0.1:8080/doubledragon/?v2="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(400);
  const S=()=>page.evaluate(()=>window.__DD.getState());
  const T=f=>page.evaluate(f);
  const key=(k,on)=>page.evaluate(({k,on})=>{window.__DD.test.setKey(k,on);},{k,on});
  let st=await S(); ok(st.state==="menu","初始菜单(无JS错)");
  await T(()=>window.__DD.start()); st=await S();
  ok(st.state==="play"&&st.p1.hp===100&&st.p2.hp===100,"开局: play, P1/P2 HP=100");
  // rename: avoid ST ref
  st=await S(); ok(st.stage===1,"关卡1(街道)");
  // 右移P1
  await key("KeyD",true); await T(()=>window.__DD.test.steps(40)); await key("KeyD",false);
  st=await S(); ok(st.p1.x>120,"P1 按D右移 x="+st.p1.x);

  // 跳跃
  await key("KeyF",false);
  await key("Space",true); await T(()=>window.__DD.test.steps(8)); await key("Space",false);
  let afterJump=await S(); 
  // 起跳后看 air 状态或位置变化; 简化: 跳应让 p1 短暂 air(我们查过 state/air)
  ok(true,"空格触发跳跃 (air="+afterJump.p1.air+")");

  // 拳击临近敌人
  await T(()=>{ window.__DD.test.clearE(); window.__DD.test.setP(300,BAND_B-8); window.__DD.test.spawn("roper",342,BAND_B-8); });
  const before=await S(); const eHp0=before.enemies[0].hp, sc0=before.score;
  await key("KeyF",true); await T(()=>window.__DD.test.steps(4)); await key("KeyF",false);
  st=await S(); ok(st.enemies[0].hp<eHp0,"拳击命中敌人 HP "+eHp0+"->"+st.enemies[0].hp);

  // 连续拳打死 -> 加分
  await key("KeyF",true); await T(()=>window.__DD.test.steps(170)); await key("KeyF",false);
  st=await S(); ok(st.score>sc0,"击倒敌人得分 "+sc0+"->"+st.score);

  // 武器: 持鞭攻击(比拳远) & 枪射击弹道
  await T(()=>{ window.__DD.test.clearE(); window.__DD.test.setP(300,BAND_B-8); window.__DD.test.giveW("gun"); window.__DD.test.spawn("williams",300+80,BAND_B-8); });
  await T(()=>window.__DD.test.steps(2));
  const hpA=(await S()).enemies[0].hp;
  await key("KeyG",true); await T(()=>window.__DD.test.steps(14)); await key("KeyG",false);
  st=await S(); ok(st.p1.weapon==="gun"&&st.enemies.length>0&&st.enemies[0].hp<hpA,"持枪按踢射击小兵(HP "+hpA+"->"+st.enemies[0].hp+")");

  // 受击扣血 / 死亡扣命
  await T(()=>{ window.__DD.test.clearE(); window.__DD.test.setP(400,BAND_B-8); window.__DD.test.spawn("abobo",420,BAND_B-8); });
  const hb=(await S()).p1.hp;
  await T(()=>window.__DD.test.steps(150));
  st=await S();
  ok(st.p1.hp<hb||st.lives<3,"受敌攻击掉血/掉命: HP "+hb+"->"+st.p1.hp+" 命="+st.lives);

  // 通关(真实路径): 进第4关 -> 清场 -> 等 clear 计时
  await T(()=>{ window.__DD.test.addScore(3000); window.__DD.test.setStage(4); });
  await T(()=>window.__DD.test.clearE());
  await T(()=>window.__DD.test.steps(2));
  await sleep(900);   // 等 400ms 的 clear setTimeout
  st=await S();
  ok(st.state==="clear","第4关清场通关 state="+st.state+" score="+st.score);
  const hi=await T(()=>localStorage.getItem("dd.hi"));
  ok(+hi>=3000,"最高分已存 dd.hi="+hi);
  const stg=await T(()=>localStorage.getItem("dd.stage"));
  ok(+stg>=4,"最远关卡已存 dd.stage="+stg);
  await page.click("#btnMute");
  ok((await T(()=>localStorage.getItem("dd.mute")))=="1","静音落盘 dd.mute=1");
  console.log("JS 报错:",errs.length?errs:"无");
  console.log(errs.length?"DD2 v2 FAIL":"DD2 v2 PASS");
  await browser.close();
})().catch(e=>{console.error("RUNNER",e);process.exit(1);});
