"use strict";
/* Browser-only persistence for Sabotage's 4-digit BCD high score.
 *
 * The original game keeps the high score in RAM at $42E6/$42E7 (two BCD
 * bytes) and updates it in warm_init when a game ends.  This module does not
 * touch that logic; the web runtime only seeds those two bytes before
 * warm_init and mirrors the resulting value into localStorage afterwards.
 */

const KEY = "retro-rewind.sabotage.high-score";
const LO = 0x42e6;
const HI = 0x42e7;

function bcdToInt(byte) {
  return ((byte >> 4) & 0x0f) * 10 + (byte & 0x0f);
}

function intToBcd(value) {
  const n = Math.max(0, Math.min(9999, value | 0));
  return {
    lo: ((Math.floor(n / 10) % 10) << 4) | (n % 10),
    hi: ((Math.floor(n / 1000) % 10) << 4) | (Math.floor(n / 100) % 10),
  };
}

function read(m) {
  return bcdToInt(m.ram[HI]) * 100 + bcdToInt(m.ram[LO]);
}

function write(m, value) {
  const bcd = intToBcd(value);
  m.ram[LO] = bcd.lo;
  m.ram[HI] = bcd.hi;
}

function getStorage() {
  try {
    return typeof localStorage !== "undefined" ? localStorage : null;
  } catch (_) {
    return null;
  }
}

function load(store = getStorage()) {
  if (!store) return 0;
  try {
    const raw = store.getItem(KEY);
    if (raw === null) return 0;
    const n = Number(raw);
    return Number.isInteger(n) && n >= 0 ? Math.min(9999, n) : 0;
  } catch (_) {
    return 0;
  }
}

function save(m, store = getStorage()) {
  if (!store) return false;
  const value = read(m);
  try {
    if (value < load(store)) return false;
    store.setItem(KEY, String(value));
    return true;
  } catch (_) {
    return false;
  }
}

function restore(m, store = getStorage()) {
  const value = load(store);
  if (value <= read(m)) return 0;
  write(m, value);
  return value;
}

module.exports = { KEY, LO, HI, bcdToInt, intToBcd, read, write, load, save, restore };
