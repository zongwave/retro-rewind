"use strict";
/* 开发期一次性抽取后，工具链对 .nes 的读取全部反转到这里：
 * 从 game/gen/dd2.romdata.gen.js（数据镜像：头+CHR+PRG 数据段，代码字节抹 0xFF）
 * + dd2.codeconst.gen.js（代码字节常量表）重建**逐位相同**的完整 ROM 图，
 * 并用抽取期登记的 md5 强制校验——oracle（jsnes）拿到的仍是原 ROM 的每一比特。
 * 读取优先级：--rom <path> 显式文件 > gen 重建。原 ROM 母本已物理删除，
 * gen 表是唯一事实源；重建图仍与抽取期登记 md5 逐位校验，oracle 拿到的
 * 仍是原 ROM 的每一比特。
 * CLI: node tools/rom_image.js            # 校验重建图 md5
 *      node tools/rom_image.js --restore out.nes   # 归档再生（可选） */
const fs=require("fs"), path=require("path"), crypto=require("crypto");
const R=p=>path.join(__dirname,"..",p);
function buildRom(){
  const rd=require(R("game/gen/dd2.romdata.gen.js"));
  const cc=require(R("game/gen/dd2.codeconst.gen.js"));
  const img=Buffer.from(rd.data,"base64");
  const off=16+((img[6]&4)?16:0), prgLen=img[4]*16384;
  for(let p=0;p<prgLen;p++){ const v=cc[p]; if(v>=0) img[off+p]=v; }
  const md5=crypto.createHash("md5").update(img).digest("hex");
  if(rd.meta.md5 && md5!==rd.meta.md5)
    throw new Error("rom_image: 重建 ROM md5 不符! "+md5+" != 抽取期登记 "+rd.meta.md5);
  return img;
}
function readRom(argvRest){
  const i=argvRest.indexOf("--rom");
  if(i>=0) return Buffer.from(fs.readFileSync(argvRest[i+1]));
  try{ return buildRom(); }
  catch(e){
    if(argvRest.includes("--allow-bootstrap")){
      const boot=R("../doubledragon/doubledragon.nes");
      if(fs.existsSync(boot)){ console.log("rom_image: gen 重建不可用("+e.message+")，--allow-bootstrap 生效，用首抽引导文件");
        return Buffer.from(fs.readFileSync(boot)); }
    }
    throw new Error(e.message+"\n[rom_image] gen 重建不可用；引导文件默认禁用（空仓播种请显式 --allow-bootstrap 或 --rom <path>）");
  }
}
if(require.main===module){
  const a=process.argv.slice(2);
  if(a[0]==="--restore"){ const b=buildRom(); fs.writeFileSync(a[1],b);
    console.log("restored",a[1],b.length,"bytes md5",crypto.createHash("md5").update(b).digest("hex")); }
  else console.log("rebuild OK:",buildRom().length,"bytes md5",
    crypto.createHash("md5").update(buildRom()).digest("hex"));
}
module.exports={buildRom,readRom};
