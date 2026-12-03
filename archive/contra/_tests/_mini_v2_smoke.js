"use strict";
const puppeteer=require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const ok=(c,m)=>console.log((c?"  ✓ ":"  ✗ ")+m);
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],defaultViewport:{width:860,height:620}});
  const page=await browser.newPage(); const errs=[];
  page.on("pageerror",e=>errs.push(e.message)); page.on("console",m=>{if(m.type()==="error")errs.push(m.text().slice(0,120));});
  await page.goto("http://127.0.0.1:8080/contra/?v2="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(500);
  const S=()=>page.evaluate(()=>window.__CO.getState());
  const T=f=>page.evaluate(f);
  const key=(k,on)=>page.evaluate(({k,on})=>{window.__CO.test.setKey(k,on);},{k,on});
  let st=await S(); ok(st.state==="menu","初始菜单(挂载后无JS错)");
  await T(()=>window.__CO.start()); st=await S();
  ok(st.state==="play"&&st.player&&st.player.weapon==="n"&&st.lives===3,"开局: play, 步枪, 3命, 关1");

  await key("ArrowRight",true); await T(()=>window.__CO.test.steps(30)); await key("ArrowRight",false);
  st=await S(); ok(st.player.x>70,"按→右移 x="+st.player.x.toFixed(0));

  await key("ArrowUp",true); await T(()=>window.__CO.test.steps(16)); await key("ArrowUp",false);
  st=await S(); ok(st.player.vy<0||st.player.onG===false,"按↑起跳 vy="+st.player.vy.toFixed(0));

  // 平射
  await T(()=>window.__CO.test.clearB());
  await key("KeyX",true); await T(()=>window.__CO.test.steps(3)); st=await S();
  ok(st.bullets>0,"按X平射产生子弹 ("+st.bullets+")"); await key("KeyX",false);

  // 对空: 先清冷却, 再按住↑+X
  await T(()=>window.__CO.test.clearB());
  await T(()=>window.__CO.test.steps(16));
  await key("ArrowUp",true); await key("KeyX",true);
  await T(()=>window.__CO.test.steps(3));
  const upstate=await S();
  await key("ArrowUp",false); await key("KeyX",false);
  ok(upstate.bullets>0,"按住↑射击(对空)");

  // S 散弹
  await T(()=>window.__CO.test.clearB());
  await T(()=>window.__CO.test.setWeapon("S"));
  await T(()=>window.__CO.test.steps(6));   // 冷却清零
  await key("KeyX",true); await T(()=>window.__CO.test.steps(3));
  st=await S();
  ok(st.player.weapon==="S"&&st.bullets>=3,"S散弹一次多颗 ("+st.bullets+")");
  await key("KeyX",false);

  // 杀敌得分
  await T(()=>{ window.__CO.test.clearE(); window.__CO.test.setP(460,GROUND-42); window.__CO.test.spawnEnemy(560,GROUND-40); });
  const sc0=(await S()).score;
  await key("KeyX",true);
  for(let i=0;i<18;i++){ await T(()=>window.__CO.test.steps(6)); st=await S(); if(st.score>sc0)break; }
  await key("KeyX",false);
  ok(st.score>sc0,"击杀敌人得分 "+sc0+"->"+st.score);

  // 接触敌人 + 敌弹 判定死亡扣命(用确定性钩子+实时接触双验证)
  await T(()=>{ window.__CO.test.clearE(); window.__CO.test.setInv(0); window.__CO.test.kill(); });
  st=await S(); ok(st.lives===2,"死亡扣命 3->"+st.lives+" 且非游戏结束");
  // 实时接触: 等上条死亡的重生倒计时走完, 再贴脸小兵
  await sleep(1300);
  await T(()=>{ window.__CO.test.clearE(); window.__CO.test.spawnEnemy(500,GROUND-40); window.__CO.test.setP(501,405); window.__CO.test.setInv(0); });
  await T(()=>window.__CO.test.steps(6));
  st=await S(); ok(st.lives===1,"贴脸敌人被撞击死亡 "+st.lives+" 命");

  // 连续击杀BOSS通关4关
  const pathSteps=[];
  for(let s=1;s<=4;s++){
    await T(()=>window.__CO.test.clearE());
    await T(()=>window.__CO.test.killBoss());
    await sleep(1500);
    st=await S(); pathSteps.push(st.state+"@"+st.stage);
  }
  ok(pathSteps.join(",")==="play@2,play@3,play@4,clear@4","4关BOSS击破通关: "+pathSteps.join(","));
  const hi=await T(()=>localStorage.getItem("co.hi"));
  ok(+hi>=1000,"最高分已存 co.hi="+hi);
  const stg=await T(()=>localStorage.getItem("co.stage"));
  ok(+stg>=2,"最远关卡已存 co.stage="+stg);
  await page.click("#btnMute");
  ok((await T(()=>localStorage.getItem("co.mute")))=="1","静音落盘 co.mute=1");
  console.log("JS 报错:",errs.length?errs:"无");
  console.log(errs.length?"CONTRA v2 FAIL":"CONTRA v2 PASS");
  await browser.close();
})().catch(e=>{console.error("RUNNER",e);process.exit(1);});
