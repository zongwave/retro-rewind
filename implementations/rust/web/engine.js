/* ★【P204b】Which core the browser host rides, and what the host must say out loud
 * about it.
 *
 * This file is deliberately **pure**: no DOM, no wasm import, no globals. `main.js`
 * is browser-only glue (canvas, rAF, audio, pointer), so the one decision in it that
 * can go wrong in a way a user would silently swallow — "did I actually get the core
 * the URL asked for?" — lives here, where a Node test can import the real file and
 * answer it (see `_tests/engine_test.mjs`).
 *
 * Three cores share the host API (`sabotage-wasm`'s `SabotageWasm`):
 * * `rom`      — the archival core; executes a user-supplied 14,080-byte image. The
 *                only core that can honour a dropped-in ROM, so a loaded image wins
 *                over any `?engine=` request.
 * * `semantic` — ROM-free: the generated instruction stream, executed by the 6502
 *                core. Cycles, program counter and a `$C030` speaker stream are all
 *                real readings.
 * * `domain`   — ★ROM-free **and emulator-free** (【P204a】): behind it sits
 *                `sabotage_domain`'s own session, which decides entity rules, the
 *                HIRES page and the text page frame by frame. What it does **not**
 *                have is exactly what the host has to stop claiming:
 *                `cycles()` is a nominal pacing figure, `step()` does nothing, and
 *                the speaker stream is structurally empty — the session records
 *                *which* frames sound, not where inside a frame the toggle landed.
 *
 * `hasDomain` is a **capability probe**, not a version check: a `pkg/` built before
 * 【P204a】 exports no `domain` constructor at all, and calling a missing constructor
 * would take the whole page down. The host falls back to `semantic` and says so in
 * the status line instead.
 */

export const ROM = "rom";
export const SEMANTIC = "semantic";
export const DOMAIN = "domain";

/** Status-line notes. Kept here (not inline in `main.js`) so the witness can pin the
 * exact wording a user sees when they asked for one core and got another. */
export const NOTICE = {
  domain:
    "domain core · sabotage_domain::Game plays itself (no 6502, no bus, no cycle " +
    "count): cycles() is nominal pacing, and so are the speaker positions — the count " +
    "is what each frame cost, the timing is per frame",
  domainUnsupported:
    "?engine=domain asked, but this pkg has no SabotageWasm.domain — fell back to " +
    "the zero-ROM semantic core (rebuild pkg/ to get the domain core)",
  engineUnknown: "unknown ?engine= value — using the zero-ROM semantic core",
  romOverridesEngine:
    "a ROM image is loaded, so the archival core runs it (?engine= applies only " +
    "without an image)",
};
/** The raw `?engine=` word, lowercased, or `null` when absent. An empty value
 * (`?engine=`) counts as absent — a half-typed URL is not a request. */
export function requestedEngine(search) {
  if (typeof search !== "string" || search === "") return null;
  for (const part of search.replace(/^[?#]/, "").split("&")) {
    const eq = part.indexOf("=");
    const key = eq < 0 ? part : part.slice(0, eq);
    if (key !== "engine") continue;
    const value = eq < 0 ? "" : decodeURIComponent(part.slice(eq + 1)).toLowerCase();
    return value === "" ? null : value;
  }
  return null;
}

/**
 * Decide the core, and say what the host must tell the user.
 *
 * @param {{search?: string, hasDomain?: boolean, hasRom?: boolean}} caps
 *   `hasDomain` — does the loaded module export the domain constructor;
 *   `hasRom`    — did the user supply an image.
 * @returns {{engine: string, notice: string|null}}
 */
export function pickEngine(caps) {
  const { search = "", hasDomain = false, hasRom = false } = caps || {};
  const wanted = requestedEngine(search);
  if (hasRom) {
    return {
      engine: ROM,
      notice: wanted === DOMAIN || wanted === SEMANTIC ? NOTICE.romOverridesEngine : null,
    };
  }
  if (wanted === null || wanted === SEMANTIC) {
    return { engine: SEMANTIC, notice: null };
  }
  if (wanted === DOMAIN) {
    if (hasDomain) return { engine: DOMAIN, notice: NOTICE.domain };
    return { engine: SEMANTIC, notice: NOTICE.domainUnsupported };
  }
  return { engine: SEMANTIC, notice: NOTICE.engineUnknown };
}
