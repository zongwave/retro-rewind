// P5b46 基线冻结件：已发表 decayreach_static.census() 的写形态表 F 在回改**之前**的字面量
// 来路＝commit 393d7a8 的 implementations/js/games/doubledragon_js/workshop/tools/decayreach_static.js
//   （git show 393d7a8:…/decayreach_static.js 里的 const F 块，逐字节搬来，未作任何修改）
// 为什么要冻结：回改之后 HEAD 里那份就是新表，旧表再从 git show HEAD 取会取到错的字节；
//   tools/censusdiff_static.js 的 --baseline-src 只吃这个文件里的字面量，解析方式＝正则取 const F 块。
// 整文件 sha256（冻结来源）＝7be183da9b0fa74a9b5d247840e18202b36a967962e5ec45a7ca966ae4d57704

const F={0x8d:["STA","abs"],0x85:["STA","zp"],0x9d:["STA","absX"],0x95:["STA","zpX"],
  0x99:["STA","absY"],0x9c:["STY","absX"],0x94:["STY","zpX"],0x9e:["STX","absX"],0x96:["STX","zpY"],
  0x1e:["ASL","absX"],0x5e:["LSR","absX"],0x3e:["ROL","absX"],0x7e:["ROR","absX"],
  0xfe:["INC","absX"],0xde:["DEC","absX"],0x16:["ASL","zpX"],0x56:["LSR","zpX"],
  0x36:["ROL","zpX"],0x76:["ROR","zpX"],0xf6:["INC","zpX"],0xd6:["DEC","zpX"],
  0x81:["STA","(zp,X)"],0x91:["STA","(zp),Y"],0x06:["ASL","zp"],0x0a:["ASL","acc"],
  0x1a:["INC","acc"],0x3a:["DEC","acc"],0x0e:["ASL","abs"],0x1c:["INC","absX"]};
