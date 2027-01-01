#!/usr/bin/env node
// Run the browser client in headless Chromium and print what it says (docs/WEB.md 8).
//   node scripts/web-run.mjs --url URL [--seconds N] [--screenshot FILE [--at S]] [--software]
//                            [--chrome BIN] [--size WxH] [--profile DIR] [--cache NAME]
//                            [--login EMAIL --password PW [--register]] [--click-canvas S]
//                            [--mobile [WxH@DPR] [--bars N]] [--touch S] [--throttle N] [--shots DIR]
// --shots DIR takes a picture of the page whenever its UI script says "shot NAME" (the line
// `say shot NAME`, printed as "GM-SAY shot NAME") and writes DIR/NAME.png, then prints
// "web-run: shot NAME". The page does not wait for it: a `sleep` after the line keeps the
// screen still (docs/CLIENT.md 9.1; the desktop client's own `shot` needs none).
// A page's script can also ask for what only a person's hand gives (docs/WEB.md 3.5): the
// browser's own touch events and its keyboard, on a `--mobile` page.
//   say finger tap                and then `where #id`: a finger down and up on that widget
//   say finger hold SECS          and then `where #id`: the same, held
//   say finger type WORDS         the phone's keyboard types into whatever has it
//   say finger stick X Y SECS     the stick on the left, pushed by so many CSS pixels
//   say finger swipe X Y          a drag of the look on the right, by so many CSS pixels
//   say finger press X Y SECS     a finger at a share of the frame (0 to 1)
//   say finger element ID         a tap on an element of the page itself
//   say page upright              the phone turned: its two sides change places
//   say page keyboard N           the phone's keyboard up, N CSS pixels high (0: away)
//   say page elements             where the page's own elements lie, one line each
// And of any page, what a script's own keys cannot do (docs/CLIENT.md 9: a browser's
// scripts have the screens' keys alone):
//   say key CODE [SECS]           a key of the keyboard down and, SECS later (0.1), up, as
//                                 the browser's own events: Digit1, Space, KeyW, Tab ...
//   say page hidden SECS          the tab hidden for so long, then shown again: another tab
//                                 is opened in front of it and closed (the page's
//                                 `visibilityState` goes to "hidden", no frame is drawn and
//                                 no script line runs meanwhile). Prints
//                                 "web-run: page hidden|shown ..." with what the page says.
// --hand reads the same lines from the standard input, without the `say` ("finger press 0.5
// 0.4", "shot NAME"): a hand led by whoever reads the page's reports.
// --cache NAME reads every entry of that Cache API cache back at the end and prints
// "GM-CACHE entries=N bytes=M": what the browser holds, whatever the page believes.
// --login fills the page's own form as a person would (docs/CLIENT.md 4.1): a click into the
// field, the text, Tab, the password, Enter, all as input events of the browser itself.
// --click-canvas S clicks the middle of the game's canvas S seconds in, as a person's first
// click would, and prints "web-run: after a click the pointer is held by: ID" (the element
// the browser gave the pointer to, or "nothing"): the game asks for the pointer on a click.
// --mobile makes the page a phone's (docs/WEB.md 3.5): a touch screen of W by H CSS pixels at
// DPR device pixels each (a Galaxy S23 held sideways by default: 892x412@2.625, which is
// 2340 by 1080 device pixels), with the browser's touch emulation. --bars N: the browser's
// own bars keep N CSS pixels of the height until the page is fullscreen, as on a phone.
// --touch S plays the
// phone's controls, S seconds in and once the client has reported, as fingers: the stick on
// the left pushed forward and held, a swipe across the right over eight frames, the same
// swipe back within one, a tap on the right. All of it is paced by the frames the page
// draws, not by the clock. After each part it waits for a report of the client's that
// began after it, and prints "web-run: stick|swipe|flick GM-STATS ..."; then
// "web-run: touched", and where the page's elements lie before and after a tap on its way
// to fullscreen ("web-run: element beside|fullscreen ID X Y W H"), and the run is over (exit 0): the page needs no `seconds`, and
// --seconds is only the most the run may take.
// --throttle N slows the page's processor N times (the DevTools protocol's own throttling).
// Console lines go to stdout as they come. Exit 0 when the page reported GM-DONE, 1 on
// GM-ERROR, on a timeout, and on anything that goes wrong on the way (the browser is ended
// and its files removed in every case). Needs Node 22+ (its built-in WebSocket) and a Chromium.
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const args = process.argv.slice(2);
const opt = (name, fallback) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : fallback;
};
const url = opt("--url");
if (!url) {
  console.error("web-run: --url is required");
  process.exit(2);
}
const seconds = Number(opt("--seconds", "30"));
const screenshot = opt("--screenshot");
const shotAt = Number(opt("--at", String(Math.max(1, seconds - 2))));
const size = opt("--size", "1280x720").replace("x", ",");
const chrome = opt("--chrome", process.env.CHROME || "chromium");
const software = args.includes("--software");
const mobile = args.includes("--mobile")
  ? (() => {
      const spec = args[args.indexOf("--mobile") + 1];
      const m = /^(\d+)x(\d+)@([\d.]+)$/.exec(spec || "");
      return m ? { width: +m[1], height: +m[2], dpr: +m[3] } : { width: 892, height: 412, dpr: 2.625 };
    })()
  : null;
const bars = Number(opt("--bars", "0"));
const touchAt = opt("--touch");
const shotsDir = opt("--shots");
// What the page asked for and nobody did yet, in its order: pictures, and what a hand does.
const asked = [];

// --profile DIR keeps the browser's storage between runs (the model cache lives there).
const kept = opt("--profile");
const profile = kept || mkdtempSync(join(tmpdir(), "gm-web-"));
// The browser's own temporary files (a directory per run for its singleton socket) go
// where they are removed with the run.
const scratch = mkdtempSync(join(tmpdir(), "gm-web-tmp-"));
const port = 9300 + (process.pid % 600);
const flags = [
  "--headless=new", "--no-first-run", "--no-default-browser-check", `--user-data-dir=${profile}`,
  `--remote-debugging-port=${port}`, `--window-size=${size}`, "--disable-gpu-sandbox",
  // WebGPU in headless Linux Chromium is behind these; with --use-angle=vulkan it is the
  // machine's GPU, without it SwiftShader (what CI has).
  "--enable-unsafe-webgpu", "--enable-features=Vulkan",
  // WebGL2 on SwiftShader has to be asked for since Chrome 159 (GitHub's runners took it on
  // 2026-12-18): without the flag there is no WebGL at all on a machine with no GPU, and the
  // page finds neither build to run (docs/WEB.md 8).
  ...(software ? ["--enable-unsafe-swiftshader"] : ["--use-angle=vulkan"]),
  "about:blank",
];
// The browser's last words are kept for a start that fails (the gates' sound job on
// GitHub, 2026-10-16: no DevTools endpoint in ten seconds, both builds, nothing to read).
const browser = spawn(chrome, flags, {
  stdio: ["ignore", "ignore", "pipe"],
  env: { ...process.env, TMPDIR: scratch },
});
const lastWords = [];
browser.stderr.on("data", (chunk) => {
  for (const line of String(chunk).split("\n")) {
    if (line.trim()) lastWords.push(line.slice(0, 200));
  }
  while (lastWords.length > 30) lastWords.shift();
});
const said = () => (lastWords.length ? "\n  " + lastWords.join("\n  ") : "");
let finished = false;
let gone = false;
const finish = (code) => {
  if (finished) return;
  finished = true;
  const leave = () => {
    for (const dir of kept ? [scratch] : [profile, scratch]) {
      try { rmSync(dir, { recursive: true, force: true }); } catch { /* still held */ }
    }
    process.exit(code);
  };
  if (gone) return leave();
  // The files go when the browser has: it still writes to them while it shuts down.
  browser.once("exit", leave);
  browser.kill("SIGTERM");
  setTimeout(() => { browser.kill("SIGKILL"); leave(); }, 3000);
};
const fail = (why) => {
  console.error("web-run: " + why);
  finish(1);
};
browser.on("error", (e) => { gone = true; fail(`the browser did not start (${chrome}): ${e.message}`); });
browser.on("exit", () => { gone = true; if (!finished) fail("the browser exited" + said()); });
process.on("uncaughtException", (e) => fail(String(e && e.stack ? e.stack : e)));
process.on("unhandledRejection", (e) => fail(String(e && e.stack ? e.stack : e)));
for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => fail(`stopped by ${signal}`));

// A loaded runner (a zone and fifteen bots beside it) takes its time to bring the
// browser up: up to 45 s, and the run's own clock starts once it answers.
async function target() {
  for (let i = 0; i < 450 && !finished; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
      const page = list.find((t) => t.type === "page");
      if (page) return page.webSocketDebuggerUrl;
    } catch { /* not up yet */ }
    await new Promise((r) => setTimeout(r, 100));
  }
  throw new Error("no DevTools endpoint in 45 s" + said());
}

async function main() {
  const ws = new WebSocket(await target());
  // Whatever hangs (a renderer that stops answering, a page that never loads) ends here.
  setTimeout(() => fail(`nothing came of it in ${seconds + 40} s`), (seconds + 40) * 1000);
  let nextId = 1;
  const waiting = new Map();
  // One command of the DevTools protocol; an answer that is an error, or none in 20 s, ends
  // the run.
  const send = (method, params = {}) => new Promise((resolve, reject) => {
    const id = nextId++;
    const timer = setTimeout(() => reject(new Error(`${method}: no answer from the browser`)), 20000);
    waiting.set(id, (msg) => {
      clearTimeout(timer);
      if (msg.error) reject(new Error(`${method}: ${msg.error.message}`));
      else resolve(msg.result || {});
    });
    ws.send(JSON.stringify({ id, method, params }));
  });
  let verdict = null;
  // How many reports of the client's have come, and the last of them (`--report`).
  let reports = 0, lastReport = "";
  ws.addEventListener("message", (ev) => {
    const msg = JSON.parse(ev.data);
    if (msg.id && waiting.has(msg.id)) {
      waiting.get(msg.id)(msg);
      waiting.delete(msg.id);
      return;
    }
    if (msg.method === "Runtime.consoleAPICalled") {
      const line = msg.params.args.map((a) => a.value ?? a.description ?? "").join(" ");
      console.log(line);
      const shot = /^GM-SAY shot ([A-Za-z0-9][A-Za-z0-9._-]{0,79})$/.exec(line);
      if (shot && shotsDir) asked.push(["shot", shot[1]]);
      const hand = /^GM-SAY (finger|page|where) (.*)$/.exec(line);
      const any = /^GM-SAY (key .*|page hidden .*)$/.exec(line);
      if (any) asked.push(["any", ...any[1].split(" ")]);
      else if (hand && mobile) asked.push([hand[1], ...hand[2].split(" ")]);
      if (line.startsWith("GM-STATS")) { reports++; lastReport = line; }
      if (line.startsWith("GM-DONE")) verdict ??= 0;
      if (line.startsWith("GM-ERROR")) verdict ??= 1;
    } else if (msg.method === "Runtime.exceptionThrown") {
      const d = msg.params.exceptionDetails;
      console.log("EXCEPTION " + (d.exception?.description || d.text));
    } else if (msg.method === "Log.entryAdded") {
      // What the browser itself says, beside what the page logs: a WebGPU or WebGL
      // validation error is said here and nowhere else, and the page plays on. Those are
      // printed as errors of the client (the gates fail on a line that begins so); the
      // rest (a favicon that is not there) is printed for whoever reads the log.
      const e = msg.params.entry;
      const text = `${e.source}: ${e.text}`.replace(/\s+/g, " ");
      const graphics = e.source === "rendering" || /WebGL|WebGPU|GPUValidationError|GL_INVALID/.test(e.text);
      if (e.level === "error" && graphics) console.log(`[ERROR] browser ${text}`);
      else if (e.level === "error" || e.level === "warning") console.log(`[BROWSER ${e.level}] ${text}`);
    }
  });
  await new Promise((resolve, reject) => {
    ws.addEventListener("open", resolve, { once: true });
    ws.addEventListener("error", () => reject(new Error("the DevTools socket did not open")), { once: true });
  });
  await send("Runtime.enable");
  await send("Log.enable");
  await send("Page.enable");
  // The phone as it is held: its sides, what the browser's bars and the keyboard leave.
  const phone = mobile && { ...mobile, full: false, keyboard: 0 };
  const holdPhone = async () => {
    const wide = phone.width >= phone.height;
    await send("Emulation.setDeviceMetricsOverride", {
      width: phone.width, height: phone.height - (phone.full ? 0 : bars) - phone.keyboard,
      screenWidth: phone.width, screenHeight: phone.height,
      deviceScaleFactor: phone.dpr, mobile: true,
      screenOrientation: wide ? { type: "landscapePrimary", angle: 90 } : { type: "portraitPrimary", angle: 0 },
    });
  };
  if (mobile) {
    await holdPhone();
    await send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
    console.log(`web-run: a phone of ${mobile.width}x${mobile.height} CSS pixels at ${mobile.dpr}`);
  }
  if (shotsDir && !mobile) {
    // The pictures are of the size asked for: a headless window keeps part of its height
    // to itself (1920x1080 left a page of 1920x937).
    const [width, height] = size.split(",").map(Number);
    await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  }
  if (opt("--throttle")) await send("Emulation.setCPUThrottlingRate", { rate: Number(opt("--throttle")) });
  await send("Page.navigate", { url });
  const started = Date.now();
  // A picture of the page as it is now.
  const picture = async (name) => {
    const png = await send("Page.captureScreenshot", { format: "png" });
    if (!png.data) return;
    mkdirSync(shotsDir, { recursive: true });
    writeFileSync(join(shotsDir, `${name}.png`), Buffer.from(png.data, "base64"));
    console.log(`web-run: shot ${name}`);
  };

  const evaluate = async (expression) =>
    (await send("Runtime.evaluate", { expression, returnByValue: true })).result?.value;
  // The browser's bars go when the page is fullscreen, and come back when it is not.
  const barsGo = async () => {
    if (!phone || !bars) return;
    const full = await evaluate("!!document.fullscreenElement");
    if (full === phone.full) return;
    phone.full = full;
    await holdPhone();
    console.log(`web-run: the page is ${full ? "" : "not "}fullscreen`);
  };
  const middle = (id) => evaluate(`(() => {
    const r = document.getElementById(${JSON.stringify(id)}).getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  })()`);
  const tap = async (x, y, ms = 60) => {
    await send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y, id: 1, radiusX: 4, radiusY: 4, force: 1 }] });
    await new Promise((r) => setTimeout(r, ms));
    await send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
  };

  // So many frames of the page, which are the client's: it draws once in each.
  const frames = async (n) => {
    for (let i = 0; i < n; i++) {
      await send("Runtime.evaluate", {
        expression: "new Promise((r) => requestAnimationFrame(() => r(0)))", awaitPromise: true,
      });
    }
  };
  // Fingers, as the browser's touch events: a finger down, moved along a line a step a
  // frame, held for some frames, lifted. The browser answers a touch event some three
  // frames after it was sent, so nothing waits for the answers until the finger is up:
  // waiting for each made the gestures' length the frame rate's (a push of 14 events took
  // 9.4 s at 4 frames a second, and the run was over before the swipe: 2026-12-24).
  // `steps` 0 sends all of it at once, eight moves between two frames.
  const finger = async (id, from, to, steps, hold = 0, holdMs = 0) => {
    const point = (x, y) => ({ x, y, id, radiusX: 4, radiusY: 4, force: 1 });
    const sent = [];
    const touch = (type, touchPoints) => sent.push(send("Input.dispatchTouchEvent", { type, touchPoints }));
    touch("touchStart", [point(from[0], from[1])]);
    if (steps) await frames(1);
    const moves = steps || 8;
    for (let i = 1; i <= moves; i++) {
      const t = i / moves;
      touch("touchMove", [point(from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t)]);
      if (steps) await frames(1);
    }
    await Promise.all([frames(hold), new Promise((r) => setTimeout(r, holdMs))]);
    touch("touchEnd", []);
    await Promise.all(sent);
    await frames(1);
  };
  // The client's word on what a gesture did: the first report made wholly after it (one
  // may have been on its way while the finger lifted).
  const reported = async (what) => {
    const from = reports;
    while (reports < from + 2 && !finished) await new Promise((r) => setTimeout(r, 50));
    console.log(`web-run: ${what} ${lastReport}`);
  };
  // Where the page's own elements lie, in CSS pixels, and what is on top of each one's
  // middle: what the page shows over the game.
  const elements = async (when) => {
    const lines = await evaluate(`[...document.querySelectorAll("#stage button, #stage input, #stage p, #stage h1, #status, #panel, #gm-canvas")]
      .filter((el) => el.offsetParent !== null || el === document.fullscreenElement)
      .map((el) => { const r = el.getBoundingClientRect(); return [el.id || el.dataset.w || el.tagName, r.left, r.top, r.width, r.height]
        .map((v) => typeof v === "number" ? Math.round(v) : v).join(" ") + " " + JSON.stringify((el.innerText || "").slice(0, 60)); })
      .concat("view 0 0 " + innerWidth + " " + innerHeight + " " + JSON.stringify(document.fullscreenElement ? "fullscreen" : "not fullscreen"))
      .join("\\n")`);
    for (const line of String(lines).split("\n")) console.log(`web-run: element ${when} ${line}`);
  };
  // What a script asked of the keyboard or of the tab (`say key ...`, `say page hidden`).
  const VKEYS = { Space: 32, Tab: 9, Enter: 13, Escape: 27 };
  const anyPage = async (rest) => {
    if (rest[0] === "key") {
      const code = rest[1];
      const letter = /^Key([A-Z])$/.exec(code), digit = /^Digit([0-9])$/.exec(code);
      const key = letter ? letter[1].toLowerCase() : digit ? digit[1] : code === "Space" ? " " : code;
      const vk = letter ? letter[1].charCodeAt(0) : digit ? 48 + Number(digit[1]) : VKEYS[code] || 0;
      const base = { key, code, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk };
      await send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...base });
      await new Promise((r) => setTimeout(r, (Number(rest[2]) || 0.1) * 1000));
      await send("Input.dispatchKeyEvent", { type: "keyUp", ...base });
      return;
    }
    // page hidden SECS: another tab in front of this one, for so long.
    const secs = Number(rest[2]) || 1;
    const says = async () => evaluate("document.visibilityState + ' frame ' + (window.gmFramesSeen ?? '?')");
    await evaluate(`(() => { if (window.gmFramesSeen === undefined) { window.gmFramesSeen = 0;
      const count = () => { window.gmFramesSeen++; requestAnimationFrame(count); }; requestAnimationFrame(count); } })()`);
    const other = await send("Target.createTarget", { url: "about:blank" });
    await new Promise((r) => setTimeout(r, 300));
    console.log(`web-run: page hidden for ${secs} s: ${await says()}`);
    await new Promise((r) => setTimeout(r, secs * 1000));
    console.log(`web-run: page still hidden: ${await says()}`);
    await send("Page.bringToFront");
    await send("Target.closeTarget", { targetId: other.targetId });
    await new Promise((r) => setTimeout(r, 100));
    console.log(`web-run: page shown: ${await says()}`);
  };
  // What a script asked of the hand or of the phone (`say finger ...`, `say page ...`).
  let pending = null;
  const handed = async (what, rest) => {
    const n = rest.map(Number);
    if (what === "where") {
      // The place a `finger tap` or `finger hold` before it was for, in device pixels.
      if (pending === null) return;
      const ms = pending;
      pending = null;
      // (The picture is moved up over a keyboard, docs/WEB.md 3.6.)
      const [left, top0] = JSON.parse(await evaluate(`(() => { const r = document.getElementById("gm-canvas").getBoundingClientRect(); return JSON.stringify([r.left, r.top]); })()`));
      const [x, y] = [n[0] / phone.dpr + left, n[1] / phone.dpr + top0];
      // (What the game draws there may lie under something of the page's.)
      const top = await evaluate(`document.elementFromPoint(${x}, ${y})?.id || ""`);
      if (top !== "gm-canvas") console.log(`web-run: over ${rest.slice(2).join(" ")} at ${Math.round(x)} ${Math.round(y)} lies the page's #${top}`);
      return tap(x, y, ms);
    }
    if (what === "page") {
      if (rest[0] === "upright") [phone.width, phone.height] = [phone.height, phone.width];
      else if (rest[0] === "keyboard") phone.keyboard = n[1];
      else if (rest[0] === "elements") return elements(rest[1] || "page");
      return holdPhone();
    }
    const [w, h] = [phone.width, phone.height - (phone.full ? 0 : bars)];
    if (rest[0] === "tap") pending = 60;
    else if (rest[0] === "hold") pending = n[1] * 1000;
    else if (rest[0] === "type") await send("Input.insertText", { text: rest.slice(1).join(" ") });
    else if (rest[0] === "stick") await finger(1, [w * 0.2, h * 0.6], [w * 0.2 + n[1], h * 0.6 + n[2]], 4, 0, n[3] * 1000);
    else if (rest[0] === "swipe") await finger(2, [w * 0.6, h * 0.45], [w * 0.6 + n[1], h * 0.45 + n[2]], 8);
    else if (rest[0] === "press") await tap(w * n[1], h * n[2], (n[3] || 0.06) * 1000);
    else if (rest[0] === "element") await tap(...(await middle(rest[1])));
    else console.log(`web-run: no such thing for a finger: ${rest.join(" ")}`);
  };
  // The page's form, filled by input the browser cannot tell from a person's.
  const login = opt("--login");
  if (login) {
    const click = async (id) => {
      const [x, y] = await middle(id);
      if (mobile) return tap(x, y);
      for (const type of ["mousePressed", "mouseReleased"]) {
        await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
      }
    };
    const key = async (name, code, text) => {
      const base = { key: name, code: name, windowsVirtualKeyCode: code, nativeVirtualKeyCode: code };
      await send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", ...base, ...(text ? { text } : {}) });
      await send("Input.dispatchKeyEvent", { type: "keyUp", ...base });
    };
    let shown = false;
    for (let i = 0; i < 300 && !shown && verdict === null; i++) {
      shown = await evaluate(`(() => {
        const front = document.getElementById("front"), account = document.getElementById("login.account");
        return !!front && !front.hidden && !!account && !account.disabled;
      })()`);
      if (!shown) await new Promise((r) => setTimeout(r, 100));
    }
    if (!shown) {
      fail("the page never showed its login form");
    } else {
      const password = opt("--password", "");
      const register = args.includes("--register");
      // On a phone the form has its pictures too: as it comes, with the keyboard up, filled.
      const seen = async (name) => {
        if (!mobile || !shotsDir) return;
        await new Promise((r) => setTimeout(r, 400));
        await picture(name);
        await elements(name);
      };
      await seen("phone-01-form");
      // A new account takes its tab first: the form then asks for the password twice.
      // (The ids are the native login's, docs/WEB.md 5.)
      if (register) await click("login.tab.new_account");
      if (register) await seen("phone-02-new-account");
      await click("login.account");
      await send("Input.insertText", { text: login });
      await key("Tab", 9);
      await send("Input.insertText", { text: password });
      if (register) {
        await key("Tab", 9);
        await send("Input.insertText", { text: password });
      }
      await seen("phone-03-form-filled");
      if (mobile) {
        // A finger has the button, not the Enter key; and one tap has to do.
        let taps = 0;
        const waits = () => evaluate(`document.getElementById("login.submit").disabled || document.getElementById("front").hidden`);
        while (taps < 4 && !(await waits())) {
          await click("login.submit");
          taps++;
          await new Promise((r) => setTimeout(r, 300));
          await barsGo();
          await new Promise((r) => setTimeout(r, 300));
        }
        console.log(`web-run: the form's button took ${taps} tap${taps === 1 ? "" : "s"}`);
      } else {
        await key("Enter", 13, "\r");
      }
      await seen("phone-04-form-sent");
      const said = await evaluate(`document.getElementById("notice").textContent`);
      console.log(`web-run: the login form was filled and sent (the form says: ${said})`);
    }
  }
  let touched = touchAt === undefined;
  const clickAt = opt("--click-canvas");
  let clicked = clickAt === undefined;
  let shot = !screenshot;
  while (Date.now() - started < (seconds + 8) * 1000 && !finished) {
    await new Promise((r) => setTimeout(r, 100));
    if (!clicked && Date.now() - started >= Number(clickAt) * 1000) {
      clicked = true;
      const value = async (expression) =>
        (await send("Runtime.evaluate", { expression, returnByValue: true })).result?.value;
      const at = await value(`(() => {
        const c = document.getElementById("gm-canvas");
        if (!c) return null;
        const r = c.getBoundingClientRect();
        return [r.left + r.width / 2, r.top + r.height / 2];
      })()`);
      if (!at) {
        console.log("web-run: after a click the pointer is held by: nothing (the page has no canvas)");
      } else {
        for (const type of ["mousePressed", "mouseReleased"]) {
          await send("Input.dispatchMouseEvent", { type, x: at[0], y: at[1], button: "left", clickCount: 1 });
        }
        // The browser answers the asking a moment later.
        await new Promise((r) => setTimeout(r, 700));
        const holder = await value(`document.pointerLockElement ? (document.pointerLockElement.id || "an element without an id") : "nothing"`);
        console.log(`web-run: after a click the pointer is held by: ${holder}`);
      }
    }
    if (!touched && reports > 0 && Date.now() - started >= Number(touchAt) * 1000) {
      touched = true;
      const w = mobile ? mobile.width : Number(size.split(",")[0]);
      const h = mobile ? mobile.height : Number(size.split(",")[1]);
      // The stick: landed at a fifth of the width, pushed up, held for four frames and a
      // second at least (a body walks by the clock: at sixty frames a second four are nothing).
      await finger(1, [w * 0.2, h * 0.7], [w * 0.2, h * 0.45], 4, 4, 1000);
      await reported("stick");
      // The look: a swipe across the right half, then back again faster than a frame, as a
      // phone that hitches gets it.
      await finger(2, [w * 0.6, h * 0.5], [w * 0.9, h * 0.5], 8);
      await reported("swipe");
      await finger(3, [w * 0.9, h * 0.5], [w * 0.6, h * 0.5], 0);
      await reported("flick");
      // A tap on the right: the primary.
      await finger(4, [w * 0.75, h * 0.5], [w * 0.75, h * 0.5], 1);
      const seen = (await send("Runtime.evaluate", { expression: `new Promise((resolve) => {
        const c = document.getElementById("gm-canvas");
        if (!c) return resolve("no canvas");
        const said = (box) => resolve(c.width + "x" + c.height + " backing, " + c.clientWidth + "x" + c.clientHeight + " CSS, dpr " + devicePixelRatio + ", device-pixel box " + box);
        try {
          new ResizeObserver((entries) => {
            const b = entries[0].devicePixelContentBoxSize;
            said(b && b[0] ? b[0].inlineSize + "x" + b[0].blockSize : "none");
          }).observe(c, { box: "device-pixel-content-box" });
          setTimeout(() => said("no answer"), 1000);
        } catch (e) { said("error " + e.message); }
      })`, awaitPromise: true, returnByValue: true })).result?.value;
      console.log(`web-run: touched (the canvas is ${seen})`);
      // The phone's keyboard (docs/WEB.md 3.6): the page is told a field of the canvas has
      // the keys and holds "ab"; its box is focused and holds the same; the keyboard
      // corrects the word to "abc", backspaces one and presses Enter; what reaches the
      // client's queue is the text, the key and the key, in order; and when the client
      // says the field is gone the box lets the keyboard go.
      const typed = (await send("Runtime.evaluate", { expression: `(() => {
        const keys = document.getElementById("keys");
        if (!keys) return "no box";
        const fire = (type, init) => keys.dispatchEvent(new (type === "keydown" ? KeyboardEvent : InputEvent)(type, { bubbles: true, ...init }));
        gmStatus("field", "ab");
        const got = [];
        got.push(document.activeElement === keys ? "focused" : "unfocused", keys.value);
        keys.value = "abc"; fire("input", { inputType: "insertText", data: "c" });
        keys.value = "ab"; fire("input", { inputType: "deleteContentBackward" });
        fire("keydown", { key: "Enter" });
        got.push(JSON.stringify(gmTyped));
        gmStatus("no-field", "");
        got.push(document.activeElement === keys ? "still focused" : "let go", keys.value === "" ? "empty" : keys.value);
        return got.join(" ");
      })()`, returnByValue: true })).result?.value;
      console.log(`web-run: keyboard ${typed}`);
      // The way to fullscreen (docs/WEB.md 3.7): beside the picture and not over it, and
      // a tap there makes the picture the whole screen.
      if (mobile) {
        await elements("beside");
        await tap(...(await middle("fullscreen")));
        for (let i = 0; i < 50 && !(await evaluate("!!document.fullscreenElement")); i++) await frames(1);
        await frames(3);
        await elements("fullscreen");
      }
      verdict ??= 0;
    }
    await barsGo();
    while (asked.length && !finished) {
      const [what, ...rest] = asked.shift();
      if (what === "shot") await picture(rest[0]);
      else if (what === "any") await anyPage(rest);
      else await handed(what, rest);
    }
    if (!shot && (Date.now() - started >= shotAt * 1000 || verdict !== null)) {
      shot = true;
      const png = await send("Page.captureScreenshot", { format: "png" });
      if (png.data) writeFileSync(screenshot, Buffer.from(png.data, "base64"));
    }
    if (verdict !== null && shot) break;
  }
  const cacheName = opt("--cache");
  if (cacheName) {
    const expr = `(async () => {
      const cache = await caches.open(${JSON.stringify(cacheName)});
      let entries = 0, bytes = 0;
      for (const request of await cache.keys()) {
        const response = await cache.match(request);
        if (response) { entries++; bytes += (await response.arrayBuffer()).byteLength; }
      }
      return "entries=" + entries + " bytes=" + bytes;
    })()`;
    const held = await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true });
    console.log("GM-CACHE " + (held.result?.value ?? "unreadable"));
  }
  if (verdict === null) {
    // The page's own line says what it told the visitor (no GPU, no hub): a client that was
    // never started logs nothing.
    const line = await send("Runtime.evaluate", {
      expression: `document.getElementById("status")?.textContent || ""`, returnByValue: true,
    }).then((r) => r.result?.value, () => "");
    console.error(`web-run: no GM-DONE within the time (the page says: ${line || "nothing"})`);
  }
  finish(verdict ?? 1);
}
if (args.includes("--hand")) {
  let rest = "";
  process.stdin.on("data", (chunk) => {
    const lines = (rest + chunk).split("\n");
    rest = lines.pop();
    for (const line of lines) if (line.trim()) asked.push(line.trim().split(" "));
  });
}
// Whatever goes wrong on the way ends the browser too.
main().catch((e) => fail(String(e && e.stack ? e.stack : e)));
