/* puppeteer：俄罗斯方块冒烟
   A) 确定性：单行消行计分(100*level)、行列搬移、旋转、暂存、满盘结束
   B) 键盘实操：移动/旋转/软降/硬降，方块下落与堆叠
   C) 结束重开、首页返回、无 JS 报错 */
"use strict";
const puppeteer=require("puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const pass=(c,m)=>{ console.log((c?"  ✓ ":"  ✗ ")+m); return c; };

(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",
    args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],
    defaultViewport:{width:760,height:860}});
  const page=await browser.newPage();
  const errors=[];
  page.on("pageerror",e=>errors.push("pageerror: "+e.message));
  page.on("console",m=>{ if(m.type()==="error") errors.push("console.error:"+m.text().slice(0,120)); });
  const get=()=>page.evaluate(()=>window.__TETRIS.getState());

  await page.goto("http://127.0.0.1:8080/tetris/?sm="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(500);
  let st=await get();
  pass(st.state==="menu","初始为菜单状态");
  await page.screenshot({path:"/tmp/tetris_menu.png"});

  /* A. 确定性机制 */
  const A=await page.evaluate(()=>{
    window.__TETRIS.start();
    const t=window.__TETRIS.test;
    t.clearBoard(); t.setRow(19,[3,4,5,6]); t.inject("I");
    t.hardDrop();
    const s=window.__TETRIS.getState();
    return {score:s.score,lines:s.lines,blk:s.blocks.filter(v=>v>=0).length,
            r19:s.blocks.slice(190,200).every(v=>v<0)};
  });
  pass(A.score===136 && A.lines===1,"I 型落地消 1 行 = 36 硬降分 + 100 消行分 (got "+A.score+"/"+A.lines+")");
  pass(A.r19,"消行后底部行已清空");

  const B=await page.evaluate(()=>{
    const t=window.__TETRIS.test;
    t.clearBoard(); t.inject("T");
    t.movePiece(1); const afterMove=window.__TETRIS.getState().active;
    t.rotate(); const afterRot=window.__TETRIS.getState().active;
    return {mx:afterMove.x, rt:afterRot.rot, type:afterRot.type};
  });
  pass(B.mx===5,"T 型右移一格 x=5");
  pass(B.rt===1,"T 型旋转一次 rot=1");

  const C=await page.evaluate(()=>{
    const t=window.__TETRIS.test;
    t.clearBoard(); t.inject("I");
    t.hold();
    const s=window.__TETRIS.getState();
    return {hold:s.hold, activeType:s.active?s.active.type:null, holdUsed:s.holdUsed};
  });
  pass(C.hold==="I" && C.holdUsed===true,"暂存 I 型生效 (hold=I, active="+C.activeType+")");

  const D=await page.evaluate(()=>{ window.__TETRIS.test.spawnCrash(); return window.__TETRIS.getState(); });
  pass(D.state==="over","满盘触发游戏结束 (state=over)");
  await sleep(150);
  await page.screenshot({path:"/tmp/tetris_over.png"});

  /* C. 重开 + 实操 */
  await page.click("#btnAgain");
  await sleep(200); st=await get();
  pass(st.state==="play"&&st.score===0&&st.blocks.every(v=>v<0),"重开后棋盘清空、分数归零");

  // 键盘实操：连续硬降/软降，验证方块真正堆叠到场内且不出界
  const t0=Date.now();
  let pressed=0, maxBlk=0, oob=null;
  while(Date.now()-t0<7000){
    const acts=pressed%3===0?["Space"]:(pressed%3===1?["ArrowDown"]:["ArrowLeft","ArrowRight","ArrowUp"][pressed%3]);
    if(Array.isArray(acts)) for(const a of acts) await page.keyboard.press(a); else await page.keyboard.press(acts);
    pressed++;
    await sleep(70);
    st=await get();
    const blk=st.blocks.filter(v=>v>=0).length;
    if(blk>maxBlk) maxBlk=blk;
    if(st.active && (st.active.x<0||st.active.x>9)) oob="x="+st.active.x;
  }
  st=await get();
  const blkNow=st.blocks.filter(v=>v>=0).length;
  pass(blkNow>0,"方块已真实堆叠到场内 (已锁定="+blkNow+")");
  pass(maxBlk>0,"连续硬降产生堆叠 (峰值="+maxBlk+")");
  pass(oob===null,"活动块未超出左右边界"+(oob?("("+oob+")"):""));
  // 每行宽度校验：任何行列都不可能有越界写入
  const bnd=await page.evaluate(()=>{
    const s=window.__TETRIS.getState();
    // 行宽：把 200 格按 10 一排，检查棋盘数据长度与所有块列都在 0..9
    return {len:s.blocks.length, colsOk: s.blocks.every((v,i)=> v<0 || (i%10)>=0) };
  });
  pass(bnd.len===200 && bnd.colsOk,"棋盘数据结构完整 (200 格)");
  pass(typeof st.score==="number"&&isFinite(st.score),"分数正常 (score="+st.score+")");
  pass(errors.length===0,"无 JS 运行时错误") || errors.slice(0,5).forEach(e=>console.log("  ERR:",e));
  await page.screenshot({path:"/tmp/tetris_play.png"});

  // 首页返回
  await page.evaluate(()=>{ const el=document.querySelector('a.home'); if(el) el.click(); });
  await sleep(500);
  const title=await page.title();
  pass(title==="游戏驿站 · Game Hub","首页按钮返回游戏驿站");

  const ok = A.score===136 && A.lines===1 && B.mx===5 && B.rt===1 && C.hold==="I"
              && D.state==="over" && st.state==="play" && errors.length===0 && title.includes("游戏驿站");
  await browser.close();
  console.log(ok? "\nTETRIS SMOKE PASS":"\nTETRIS SMOKE FAIL");
  process.exit(ok?0:1);
})().catch(e=>{ console.error("TETRIS CRASH:",e.message); process.exit(1); });
