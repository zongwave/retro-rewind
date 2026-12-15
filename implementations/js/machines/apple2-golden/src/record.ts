// record.ts — 共享 golden 录制框架（apple2-golden）
// 给定已装配主机 sys + 确定性输入带 tape（每帧一个按键字符串，''=无键），在帧界 PC 逐帧：
//   1) 注入 tape[f] 对应键；2) 调 readers(f) 收集该帧语义快照；3) hires 哈希并入。
// 输出 trace 数组（可 JSON 落盘，作 golden 或与重制实现对拍）。
//
// 帧界默认 $0C16（Swashbuckler 主循环每帧一次键轮询；一帧只认最后一个键 —— 注入要在帧界做）。
// ps：apple2js 的 stepCyclesDebug 每指令回调很稳但慢；帧数几百内都够快。
import type { Apple2Sys } from "./userver.ts";

export interface RecordOpts {
  sys: Apple2Sys;
  frames: number;                       // 要录的帧数
  tape: string[];                       // tape[f] = 该帧注入的键（''=无）
  boundaryPC?: number;                  // 帧界（默认 $0C16）
  parkPC?: number;                      // 载入停驻点（如 $1B49 PRESS ANY KEY）：在它上面注入 parkKey 以离开 title
  parkKey?: string;                     // 在 parkPC 注入的键（默认 'N'）
  verbose?: boolean;                    // 每 5 帧打印一行
  hiresEvery?: number;                  // 每 N 帧带 hires 哈希（0=不带）
  onFrame?: (f: number) => void;        // 每帧回调（hires 落盘等旁路）
}

const KEY: Record<string, number> = {
  A: 0xc1, D: 0xc4, S: 0xd3, L: 0xcc, M: 0xcd, I: 0xc9, J: 0xca, K: 0xcb, N: 0xce, SP: 0xa0, RET: 0x8d,
};

export function keyCode(k: string): number {
  const v = KEY[k];
  if (v === undefined) throw new Error("unmapped key: " + k);
  return v;
}

/** 录 N 帧。返回快照数组 [{f, ...readers 的输出, h?}]。 */
export function recordFrames(opts: RecordOpts): Record<string, any>[] {
  const { sys, frames, tape, boundaryPC = 0x0c16, parkPC = 0x1b49, parkKey = "N", verbose = false } = opts;
  const snaps: any[] = [];
  let frame = 0, guard = 0, parked = false;
  const onInstr = (c: any) => {
    if (parkPC && c.getPC() === parkPC && !parked) {
      // 载入停驻：喂一个键离开 title（后续帧界=游戏实战）
      sys.io.keyUp(); sys.io.keyDown(keyCode(parkKey)); parked = true;
      return;
    }
    if (c.getPC() !== boundaryPC) return;
    const k = tape[frame]; if (k) { sys.io.keyUp(); sys.io.keyDown(keyCode(k)); }
    const s: any = { f: frame };
    if (opts.hiresEvery && frame % opts.hiresEvery === 0) s.h = sys.hiresHash();
    snaps.push(s);
    if (opts.onFrame) opts.onFrame(frame);
    if (verbose && frame % 5 === 0) console.log(JSON.stringify({ ...s, _state: "frame" + frame }));
    frame++;
    return frame >= frames;
  };
  while (snaps.length < frames && guard++ < 400_000) {
    sys.cpu.stepCyclesDebug(1_500_000, onInstr);
  }
  return snaps;
}
