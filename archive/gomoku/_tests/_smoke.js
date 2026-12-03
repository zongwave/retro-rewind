/* puppeteer：五子棋冒烟
   A) 确定性：五连逻辑（横/斜）、胜利判定
   B) 真实点击下一整局并触胜、悔棋、人机 AI 应手
   C) 首页返回、无 JS 报错 */
"use strict";
const puppeteer=require("puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const pass=(c,m)=>{ console.log((c?"  ✓ ":"  ✗ ")+m); return c; };
const N=15, CELL=34, M=25, CV=560;

(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",
    args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],
    defaultViewport:{width:720,height:840}});
  const page=await browser.newPage();
  const errors=[];
  page.on("pageerror",e=>errors.push("pageerror: "+e.message));
  page.on("console",m=>{ if(m.type()==="error") errors.push("console.error:"+m.text().slice(0,120)); });
  const get=()=>page.evaluate(()=>window.__GOMOKU.getState());
  async function clk(r,c){
    const pt=await page.evaluate(({r,c})=>{
      const cv2=document.getElementById("game"), rect=cv2.getBoundingClientRect();
      return {x:rect.left+(M+c*CELL)*rect.width/CV, y:rect.top+(M+r*CELL)*rect.height/CV};
    },{r,c});
    await page.mouse.click(pt.x,pt.y);
  }

  await page.goto("http://127.0.0.1:8080/gomoku/?sm="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(500);
  let st=await get();
  pass(st.state==="menu","初始为菜单状态");
  await page.screenshot({path:"/tmp/gomoku_menu.png"});

  /* A. 确定性胜负逻辑 */
  const A=await page.evaluate(()=>{
    const t=window.__GOMOKU.test; t.check; 
    window.__GOMOKU.start("2p");
    // 横向黑五连
    [[7,7],[7,8],[7,9],[7,10],[7,11]].forEach(([r,c])=>t.set(r,c,1));
    [[8,7],[8,8],[8,9]].forEach(([r,c])=>t.set(r,c,2));
    const h=window.__GOMOKU.test.check();
    return {hWin:h?h.winner:null, hLen:h?h.line.length:0};
  });
  pass(A.hWin===1&&A.hLen===5,"横线黑五连判定 (winner=黑, 连子5)");
  const A2=await page.evaluate(()=>{
    const t=window.__GOMOKU.test;
    window.__GOMOKU.start("2p");
    // 斜向白五连
    [[4,4],[5,5],[6,6],[7,7],[8,8]].forEach(([r,c])=>t.set(r,c,2));
    const w=window.__GOMOKU.test.check();
    return {wWin:w?w.winner:null, wLen:w?w.line.length:0};
  });
  pass(A2.wWin===2&&A2.wLen===5,"斜向白五连判定 (winner=白, 连子5)");

  /* B1. 点击实战：黑先手水平五连获胜 */
  await page.evaluate(()=>window.__GOMOKU.start("2p"));
  const moves=[[7,7],[9,0],[7,8],[9,1],[7,9],[9,2],[7,10],[9,3],[7,11]];
  for(const [r,c] of moves){ await clk(r,c); await sleep(40); }
  await sleep(200);
  st=await get();
  pass(st.state==="win"&&st.winner===1,"点击落子后黑棋连五获胜 (state="+st.state+", winner="+st.winner+")");
  pass(st.winLine.length===5,"获胜连线高亮 5 子");
  pass(st.games===1&&st.black>=1,"战绩已记 (黑胜 +=1)");
  await page.screenshot({path:"/tmp/gomoku_win.png"});
  await page.click("#btnAgain");
  await sleep(200); st=await get();
  pass(st.state==="play"&&st.hist===0,"再来一局已清空棋盘");

  /* B2. 悔棋 */
  for(let i=0;i<3;i++) await clk(7, 5+i);
  // 黑 7,5 ; 白 7,6 ; 黑 7,7
  const before=await get();
  await page.evaluate(()=>window.__GOMOKU.undo());
  const after=await get();
  pass(after.hist===before.hist-1,"悔棋回退一步 (hist "+(before.hist)+"->"+(after.hist)+")");

  /* B3. 人机模式：黑先，AI 执白应手 */
  await page.evaluate(()=>window.__GOMOKU.start("ai"));
  await clk(7,7);                 // 黑第一手
  await sleep(900);               // 等 AI(白) 应手
  st=await get();
  const stones=st.board.filter(v=>v>0).length;
  pass(st.mode==="ai"&&stones>=2&&st.turn===1,"人机模式 AI 已应手 (盘面棋子="+stones+", 轮回到黑)");

  pass(errors.length===0,"无 JS 运行时错误") || errors.slice(0,5).forEach(e=>console.log("  ERR:",e));

  // 首页返回
  await page.evaluate(()=>{ const el=document.querySelector('a.home'); if(el) el.click(); });
  await sleep(500);
  const title=await page.title();
  pass(title==="游戏驿站 · Game Hub","首页按钮返回游戏驿站");

  const ok=A.hWin===1&&A2.wWin===2&&st.winner===0&&st.state==="play"&&errors.length===0&&title.includes("游戏驿站");
  await browser.close();
  console.log(ok? "\nGOMOKU SMOKE PASS":"\nGOMOKU SMOKE FAIL");
  process.exit(ok?0:1);
})().catch(e=>{ console.error("GOMOKU CRASH:",e.message); process.exit(1); });
