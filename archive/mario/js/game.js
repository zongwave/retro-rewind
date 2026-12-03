
"use strict";
var browser=null,paused=false;
var startBtn=document.getElementById("btnStart"),pauseBtn=document.getElementById("btnPause"),
    shotBtn=document.getElementById("btnShot"),padBtn=document.getElementById("btnPad");
var NESBUTTON={A:0,B:1,Select:2,Start:3,Up:4,Down:5,Left:6,Right:7};
function boot(){
  if(browser)return;
  browser=new jsnes.Browser({container:document.getElementById("nes"),onError:function(e){console.error("jsnes:",e);}});
  window.__nes=browser.nes;
  jsnes.Browser.loadROMFromURL("mario.nes",function(err,data){
    if(err){console.error(err);return;}
    try{browser.loadROM(data);}catch(e){console.error("loadROM",e);}
    window.__nes=browser.nes;
    startBtn.textContent="🔄 重新开始";pauseBtn.disabled=false;shotBtn.disabled=false;
    document.title="超级玛丽(运行中)";
  });
}
startBtn.addEventListener("click",boot);
pauseBtn.addEventListener("click",function(){if(!browser)return;paused=!paused;
  if(paused){browser.stop();pauseBtn.textContent="▶ 继续";}else{browser.start();pauseBtn.textContent="⏸ 暂停";}});
shotBtn.addEventListener("click",function(){if(!browser)return;try{var a=document.createElement("a");a.href=browser.screenshot();a.download="smb.png";a.click();}catch(e){}});
padBtn.addEventListener("click",function(){var pads=document.getElementById("pads");
  var on=pads.classList.toggle("show");padBtn.classList.toggle("on",on);padBtn.textContent=on?"🎮 触屏手柄:开":"🎮 触屏手柄";});
function padPlayer(el){return el.closest&&el.closest(".pad2")?2:1;}
document.querySelectorAll(".pads button").forEach(function(b){
  function down(ev){ev.preventDefault();if(!window.__nes)return;var k=b.dataset.k;if(!k)return;
    try{window.__nes.buttonDown(padPlayer(b),NESBUTTON[k]);}catch(e){}b.classList.add("press");}
  function up(ev){ev.preventDefault();if(!window.__nes)return;var k=b.dataset.k;if(!k)return;
    try{window.__nes.buttonUp(padPlayer(b),NESBUTTON[k]);}catch(e){}b.classList.remove("press");}
  b.addEventListener("pointerdown",down);b.addEventListener("pointerup",up);b.addEventListener("pointercancel",up);b.addEventListener("pointerleave",up);
  b.addEventListener("touchstart",function(e){e.preventDefault();down(e);},{passive:false});
  b.addEventListener("touchend",function(e){e.preventDefault();up(e);},{passive:false});
  b.addEventListener("touchcancel",function(e){e.preventDefault();up(e);},{passive:false});
});

