"use strict";
const { makeShell, makeImpl, doRts, zpRead, zpWrite, zpInc, absRead, absWrite, absXRead, absYRead, indYRead, indYWrite, makeDomain } = require("./shell.js");

/* $4624-$469C: XOR-erase the old gun sprite and XOR-draw the new angle's
 * sprite.  The sprite is 12 rows x 4 bytes; each row is XORed into the
 * HIRES page at byte offsets $11-$14.  Hand-written semantic version. */
function redrawGunImpl(c) {
  c.fetchConst(0xAE);                       // ldx old_gun_angle
  { const v = absRead(c, 0x42E9); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xEC);                       // cpx cur_gun_angle
  { const v = absRead(c, 0x42EA); c.cmp(c.x, v); }
  c.edge();
  c.fetchConst(0xF0);                       // beq @Return
  c.fetchConst(0x70);
  const same = c.z === 1;
  if (same) {
    if (c.onTakenBranch) c.onTakenBranch();
    c.readConst(c.pc, 0xBC);
    const t = (c.pc + 0x70) & 0xFFFF;
    if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
    c.pc = t;
  }
  c.edge();
  if (same) { doRts(c, 0x60); return; }

  c.fetchConst(0xBC);                       // ldy gun_row_off,x (old)
  { const v = absXRead(c, 0x469D); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xB9);                       // lda gun_addrs,y
  { const v = absYRead(c, 0x46D5); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta ]old_ptr
  zpWrite(c, 0x78, c.a);
  c.edge();
  c.fetchConst(0xB9);                       // lda gun_addrs+1,y
  { const v = absYRead(c, 0x46D6); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta ]old_ptr+1
  zpWrite(c, 0x79, c.a);
  c.edge();

  c.fetchConst(0xAE);                       // ldx cur_gun_angle
  { const v = absRead(c, 0x42EA); c.x = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xBC);                       // ldy gun_row_off,x (new)
  { const v = absXRead(c, 0x469D); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0xB9);                       // lda gun_addrs,y
  { const v = absYRead(c, 0x46D5); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta ]new_ptr
  zpWrite(c, 0x7A, c.a);
  c.edge();
  c.fetchConst(0xB9);                       // lda gun_addrs+1,y
  { const v = absYRead(c, 0x46D6); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x85);                       // sta ]new_ptr+1
  zpWrite(c, 0x7B, c.a);
  c.edge();

  c.fetchConst(0xA0);                       // ldy #0
  { const v = c.fetchConst(0x00); c.y = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x84);                       // sty ]sprite_off
  zpWrite(c, 0x7C, c.y);
  c.edge();
  c.fetchConst(0xA2);                       // ldx #$9D (first screen row)
  { const v = c.fetchConst(0x9D); c.x = v; c.nz(v); }
  c.edge();

  for (;;) {                                // @DrawLoop
    c.fetchConst(0xBD);                     // lda hires_addr_hi,x
    { const v = absXRead(c, 0x4D5E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta ]hires_ptr+1
    zpWrite(c, 0x77, c.a);
    c.edge();
    c.fetchConst(0xBD);                     // lda hires_addr_lo,x
    { const v = absXRead(c, 0x4E1E); c.a = v; c.nz(v); }
    c.edge();
    c.fetchConst(0x85);                     // sta ]hires_ptr
    zpWrite(c, 0x76, c.a);
    c.edge();

    for (let k = 0; k < 4; k++) {           // four bytes per row
      c.fetchConst(0xA4);                   // ldy ]sprite_off
      { const v = zpRead(c, 0x7C); c.y = v; c.nz(v); }
      c.edge();
      c.fetchConst(0xB1);                   // lda (]old_ptr),y
      { const v = indYRead(c, 0x78); c.a = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x51);                   // eor (]new_ptr),y
      { const v = indYRead(c, 0x7A); c.a ^= v; c.nz(c.a); }
      c.edge();
      c.fetchConst(0xE6);                   // inc ]sprite_off
      zpInc(c, 0x7C);
      c.edge();
      c.fetchConst(0xA0);                   // ldy #$11+k
      { const v = c.fetchConst(0x11 + k); c.y = v; c.nz(v); }
      c.edge();
      c.fetchConst(0x51);                   // eor (]hires_ptr),y
      { const v = indYRead(c, 0x76); c.a ^= v; c.nz(c.a); }
      c.edge();
      c.fetchConst(0x91);                   // sta (]hires_ptr),y
      indYWrite(c, 0x76, c.a);
      c.edge();
    }

    c.fetchConst(0xE8);                     // inx
    { c.readConst(c.pc, 0xE0); c.x = (c.x + 1) & 0xFF; c.nz(c.x); }
    c.edge();
    c.fetchConst(0xE0);                     // cpx #$A9
    { const v = c.fetchConst(0xA9); c.cmp(c.x, v); }
    c.edge();
    c.fetchConst(0x90);                     // bcc @DrawLoop
    c.fetchConst(0xB9);
    const loop = c.c === 0;
    if (loop) {
      if (c.onTakenBranch) c.onTakenBranch();
      c.readConst(c.pc, 0xAD);
      const t = (c.pc + 0xFFB9) & 0xFFFF;
      if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
      c.pc = t;
    }
    c.edge();
    if (!loop) break;
  }

  c.fetchConst(0xAD);                       // lda cur_gun_angle
  { const v = absRead(c, 0x42EA); c.a = v; c.nz(v); }
  c.edge();
  c.fetchConst(0x8D);                       // sta old_gun_angle
  absWrite(c, 0x42E9, c.a);
  c.edge();
  doRts(c, 0x60);
}

const routines = [
  { name: "redraw_gun", entry: 0x4624, spans: [[0x4624, 0x469d]], impl: redrawGunImpl,
    doc: "XOR-erase old gun sprite and draw the new angle's sprite (hand-written JS)." },
];

const functions = {};
const gen = {};
for (const rt of routines) functions[rt.entry] = rt.impl ? makeImpl(rt.entry, rt.impl) : makeShell(rt.entry, rt.spans, gen);
module.exports = makeDomain("gun", routines, functions, gen);
