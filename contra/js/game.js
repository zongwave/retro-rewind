
"use strict";
var browser=null, paused=false;
var MINI=null; // 备份用
var startBtn=document.getElementById("btnStart");
var pauseBtn=document.getElementById("btnPause");
var shotBtn=document.getElementById("btnShot");

function boot(){
  if(browser) return;
  browser = new jsnes.Browser({
    container: document.getElementById("nes"),
    onError: function(e){ console.error("jsnes:",e); },
  });
  // 给默认键位加别名：J/K/空格/WASD
  try{
    var kb=browser.keyboard;
    var KEYS={
      37:[1,2,"Left"],38:[1,0,"Up"],39:[1,3,"Right"],40:[1,1,"Down"],
      65:[1,1,"A(走)"], // KeyA→Down?? 冲突, 不放 WASD 免得覆盖; 下面用箭头即可
      17:[1,6,"Select"],13:[1,7,"Start"],
      88:[1,4,"A"],  // X 跳
      74:[1,4,"A"],  // J 跳
      90:[1,5,"B"],  // Z 射击
      75:[1,5,"B"],  // K 射击
      32:[1,5,"B"],  // Space 射击
    };
    // 保留默认并追加别名(jsnes 默认在 localStorage 'keys')
    var cur=kb.keys || {};
    cur[74]=[1,4,"J(A)"]; cur[75]=[1,5,"K(B)"]; cur[32]=[1,5,"Space(B)"];
    kb.setKeys(cur);
  }catch(e){ console.warn("keys:",e); }
  jsnes.Browser.loadROMFromURL("contra.nes", function(err,data){
    if(err){ console.error(err); return; }
    try{ browser.loadROM(data); }catch(e){ console.error("loadROM",e); }
    window.__nes=browser.nes;
    startBtn.textContent="🔄 重新开始"; pauseBtn.disabled=false; shotBtn.disabled=false;
    document.title="魂斗罗(运行中)";
  });
}
startBtn.addEventListener("click",function(){ boot(); });
pauseBtn.addEventListener("click",function(){
  if(!browser)return;
  paused=!paused;
  if(paused){ browser.stop(); pauseBtn.textContent="▶ 继续"; }
  else { browser.start(); pauseBtn.textContent="⏸ 暂停"; }
});
shotBtn.addEventListener("click",function(){
  if(!browser)return;
  try{
    var url=browser.screenshot();
    var a=document.createElement("a"); a.href=url; a.download="contra.png"; a.click();
  }catch(e){ console.error(e); }
});

/* ==== 双人触屏手柄(jsnes 双手柄) ==== */
var NESBUTTON={A:0,B:1,Select:2,Start:3,Up:4,Down:5,Left:6,Right:7};
var padBtn=document.getElementById("btnPad");
padBtn.addEventListener("click",function(){ var pads=document.getElementById("pads");
  var on=pads.classList.toggle("show"); padBtn.classList.toggle("on",on);
  padBtn.textContent=on?"🎮 触屏手柄:开":"🎮 触屏手柄"; });
function padPlayer(el){ return el.closest&&el.closest(".pad2")?2:1; }
document.querySelectorAll(".pads button").forEach(function(b){
  function down(ev){ ev.preventDefault(); if(!window.__nes)return;
    var k=b.dataset.k; if(!k)return;
    try{ window.__nes.buttonDown(padPlayer(b), NESBUTTON[k]); }catch(e){}
    b.classList.add("press"); }
  function up(ev){ ev.preventDefault(); if(!window.__nes)return;
    var k=b.dataset.k; if(!k)return;
    try{ window.__nes.buttonUp(padPlayer(b), NESBUTTON[k]); }catch(e){}
    b.classList.remove("press"); }
  b.addEventListener("pointerdown",down); b.addEventListener("pointerup",up);
  b.addEventListener("pointercancel",up); b.addEventListener("pointerleave",up);
  b.addEventListener("touchstart",function(e){e.preventDefault();down(e);},{passive:false});
  b.addEventListener("touchend",function(e){e.preventDefault();up(e);},{passive:false});
  b.addEventListener("touchcancel",function(e){e.preventDefault();up(e);},{passive:false});
});

