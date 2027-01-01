// The loader of the browser client (docs/WEB.md 3.2, 5): pick the build this browser can
// run, collect the options, hand them to the client. No framework, no bundler.

const statusLine = document.getElementById("status");
const stage = document.getElementById("stage");
const view = document.getElementById("view");
const front = document.getElementById("front");
const panel = document.getElementById("panel");
const canvas = document.getElementById("gm-canvas");
const fullscreen = document.getElementById("fullscreen");
const query = new URLSearchParams(location.search);
const field = (id) => document.getElementById(id);
// The build's stamp (index.html's `boot.js?v=`, written by scripts/build-web.sh) goes on
// everything this file fetches: a browser that cached the last build fetches this one
// instead of being told by the zone that it is out of date.
const stamp = new URL(import.meta.url).searchParams.get("v");
const v = stamp ? `?v=${encodeURIComponent(stamp)}` : "";

// The page's words (docs/WEB.md 5): the login's and the page's own sections of the game's
// table, by key, from the JSON the build writes. The one sentence written here is what the
// page says when that file cannot be had; a test of gm-tools holds it to the table.
const NO_WORDS = "The game did not finish loading. Reload the page.";
let words = {};
const T = (key) => words[key] || "";
async function readWords() {
  const r = await fetch(new URL(`./assets/page.en.json${v}`, import.meta.url));
  if (!r.ok) throw new Error(`page.en.json: ${r.status}`);
  words = await r.json();
  for (const el of document.querySelectorAll("[data-w]")) {
    el.textContent = T(el.dataset.w);
    el.hidden = !el.textContent;
  }
}

// The page's line: `passing` words (a refusal of the browser's) go by themselves.
let passing = 0;
function say(text, error = false, pass = false) {
  clearTimeout(passing);
  statusLine.textContent = text;
  statusLine.classList.toggle("error", error);
  if (pass) passing = setTimeout(() => say(""), 5000);
}

// Options a link may set: what a visitor sees, nothing that acts for them. Everything else
// is honoured only where config.json says this is a development site: on a real one a link
// with `connect` would walk a visitor's client into a stranger's zone, one with `script` or
// `travel-to` would play their character for them once they log in, and one with `cache-mb`
// would resize their cache.
const LINK_OPTIONS = ["third-person", "map", "land"];
const DEV_OPTIONS = ["connect", "cert", "user", "password", "character", "register", "name", "zone",
  "build", "team", "seconds", "script", "report", "cache-mb", "vram-mb", "travel-to", "travel-after",
  "ui-script", "air", "texture-tier", "no-scenery", "start", "land-far", "land-cpu", "grown-cover", "route",
  "walk-seconds"];

async function config() {
  try {
    const r = await fetch("config.json", { cache: "no-store" });
    return r.ok ? await r.json() : {};
  } catch {
    return {};
  }
}

// Which build: WebGPU where the browser hands out an adapter, WebGL2 otherwise.
async function pickBuild() {
  if (!query.has("gl") && navigator.gpu) {
    try {
      if (await navigator.gpu.requestAdapter()) return "webgpu";
    } catch { /* fall through to WebGL2 */ }
  }
  if (document.createElement("canvas").getContext("webgl2")) return "webgl";
  return null;
}

// Whether the client runs, whether it has drawn (it asked for the form, or said it has a
// screen), and whether it can take a login (it has a hub and has not died).
let running = false;
let drawn = false;
let takesLogin = false;

// The login screen of a browser is this page's form (docs/CLIENT.md 4.1, mockup 01): the
// browser can fill it and remember it. The client says when it wants it and with what words;
// what is typed is left for the client in `globalThis.gmLogin`, which the client empties.
// The ids are the native login's, so a script that names `login.account` finds it here.
const notice = field("notice");
const account = field("login.account");
const password = field("login.password");
const again = field("login.password_again");
const tabs = [field("login.tab.log_in"), field("login.tab.new_account")];
function tell(text, plain = false) {
  notice.textContent = text;
  notice.classList.toggle("plain", plain);
  // With a keyboard over the page the form scrolls: what it answers is brought into sight.
  if (text && !plain) notice.scrollIntoView({ block: "nearest" });
}
function form(shown, text = "", waiting = false) {
  front.hidden = !shown;
  tell(waiting ? T("ui.login.asking") || T("ui.login.connecting") : text, waiting);
  for (const el of panel.querySelectorAll("input, button")) el.disabled = waiting;
  if (shown && !waiting) {
    (account.value ? password : account).focus();
  } else if (!shown) {
    canvas.focus();
  }
  fitView();
  if (shown && !waiting) tell(text);
}

// The account that logged in here last (docs/CLIENT.md 8: the client keeps its name in this
// browser's settings, and says it once). The login has it filled in, as the native one has;
// a new account is another one, so that tab begins empty, until something is typed.
let lastAccount = "";
function remembered(name) {
  lastAccount = name;
  if (!account.value && !panel.classList.contains("new")) account.value = name;
}

// A new account types its password twice (there is no reset: a typo would lock it away),
// and the browser is told it is a new password, to offer one and to save it.
function registering(on) {
  panel.classList.toggle("new", on);
  tabs.forEach((tab, i) => tab.setAttribute("aria-selected", String(on === (i === 1))));
  password.autocomplete = on ? "new-password" : "current-password";
  field("login.submit").textContent = T(on ? "ui.login.create_account" : "ui.login.log_in");
}
tabs.forEach((tab, i) => tab.addEventListener("click", () => {
  registering(i === 1);
  if (i === 1 && account.value === lastAccount) account.value = "";
  else if (i === 0 && !account.value) account.value = lastAccount;
  tell("");
  (account.value ? password : account).focus();
}));
field("login.show_password").addEventListener("change", (e) => {
  password.type = again.type = e.target.checked ? "text" : "password";
});

// Whether the browser will ask if it may keep this password (docs/WEB.md 3.9): Chromium does,
// of one that was typed and not filled in by itself. Its question stands over the picture's
// top right corner, where the game says what to do, until it is answered, and a page cannot
// take it away: so the game leaves the pointer free that once.
function willAsk() {
  if (coarse || !("PasswordCredential" in globalThis)) return false;
  try {
    return !password.matches(":autofill");
  } catch {
    return false;
  }
}

panel.addEventListener("submit", (e) => {
  e.preventDefault();
  if (!running || !takesLogin) return;
  // A phone's browser keeps a quarter of the height for itself, and the game needs it: the
  // tap that logs in is the gesture fullscreen asks for (docs/WEB.md 3.7). A browser that
  // says no has said it: the strip beside the picture stays, and nothing else is told.
  if (coarse) enterFullscreen(true);
  const register = panel.classList.contains("new");
  // What the form can tell by itself, in the sentences the native login says it in; the
  // rest is the game server's to refuse.
  const fault = !account.value.trim() ? "no_account"
    : [...password.value].length < 8 ? "short_password"
    : register && password.value !== again.value ? "passwords_differ" : "";
  if (fault) {
    tell(T("ui.login_error." + fault));
    return;
  }
  globalThis.gmLogin = { user: account.value.trim(), password: password.value, register, asks: willAsk() };
  // The client takes the password out of `gmLogin` once; the page keeps no copy.
  password.value = "";
  again.value = "";
  form(true, "", true);
});
// The walk around a bare map, for a page that cannot play the game: where it can, the
// button is not shown (it was the one thing on a newcomer's first page that asked for
// nothing, and it led to an empty room; docs/WEB.md 5).
function walkOffline(on) {
  const q = new URLSearchParams(location.search);
  if (on) q.set("offline", "1");
  else for (const key of ["offline", "map"]) q.delete(key);
  running = false;
  location.search = q.toString();
}
field("login.offline").addEventListener("click", () => walkOffline(true));

// What a player reads when the client has given up for a reason of the machine's (it names
// files and devices, and is for whoever reads the console, `GM-ERROR`): one of the table's
// sentences, by what was going on. A reason a player is meant to read comes as `ended`, in
// the table's own sentence.
function sentence(text, build) {
  if (/renderer setup failed/.test(text) && build === "webgl") return T("ui.web.no_draw");
  return T(drawn ? "ui.web.stopped" : "ui.web.download_failed") || NO_WORDS;
}

async function start(options, build) {
  front.hidden = true;
  say(T("ui.web.loading"));
  // A coarse pointer (a phone, a tablet): the client draws for a finger from its first
  // frame, not from the first tap (docs/WEB.md 3.5).
  options.touch = matchMedia("(pointer: coarse)").matches;
  globalThis.gmOptions = options;
  globalThis.gmStatus = (kind, text) => {
    if (kind === "stats") {
      console.log("GM-STATS " + text);
      return;
    }
    if (kind === "say") {
      // A UI script's word for whoever drives the browser (docs/CLIENT.md 9).
      console.log("GM-SAY " + text);
      return;
    }
    if (kind === "done") {
      console.log("GM-DONE " + text);
      running = false;
      say(T("ui.web.ended"));
      return;
    }
    if (kind === "login") {
      drawn = true;
      say("");
      form(true, text);
      return;
    }
    if (kind === "account") {
      remembered(text);
      return;
    }
    if (kind === "login-wait") {
      form(true, "", true);
      return;
    }
    if (kind === "screen") {
      // Logged in: the next time the form is asked for, it is to log in, and it shows no
      // password.
      drawn = true;
      registering(false);
      field("login.show_password").checked = false;
      password.type = again.type = "password";
      form(false);
      return;
    }
    if (kind === "field") {
      keyboardFor(text);
      return;
    }
    if (kind === "no-field") {
      keyboardFor(null);
      return;
    }
    if (kind === "title") {
      // The menu's way back from the offline walk.
      walkOffline(false);
      return;
    }
    if (kind === "fullscreen") {
      const on = !!document.fullscreenElement;
      if (text === "toggle" ? !on : text === "on") enterFullscreen();
      else leaveFullscreen();
      return;
    }
    if (kind === "error" || kind === "ended") {
      console.log("GM-ERROR " + text);
      // The WebGPU build could not get a device after all: once, try the other build on
      // a fresh page (a canvas that had a WebGPU context cannot give a WebGL2 one).
      running = false;
      if (kind === "error" && build === "webgpu" && /renderer setup failed/.test(text)) {
        const retry = new URLSearchParams(location.search);
        retry.set("gl", "1");
        location.search = retry.toString();
        return;
      }
      // Nobody is left to take a login: the form goes, and what it may have left behind.
      takesLogin = false;
      delete globalThis.gmLogin;
      form(false);
      say(kind === "ended" ? text : sentence(text, build), true);
      return;
    }
    // `status`: the client waits for something (a map, a zone) and says so in the table's
    // words, until it says nothing.
    if (!text) drawn = true;
    say(text);
  };
  running = true;
  fullscreen.hidden = false;
  fitView();
  canvas.focus();
  try {
    // The words (docs/WORDS.md 5.3): the wasm carries none. Fetched beside it, with the
    // build's stamp, and handed over before the client starts; without them nothing is
    // started, and the page says so in its own line.
    // The stamp, for the files the client itself fetches from the site (the content's
    // manifest and atlas, the music's bank and streams: WEB.md 5).
    globalThis.gmStamp = stamp || "";
    const fetched = fetch(new URL(`./assets/words.en.gmw${v}`, import.meta.url))
      .then((r) => (r.ok ? r.arrayBuffer() : Promise.reject(new Error(`words.en.gmw: ${r.status}`))));
    const client = await import(`./gm-client-${build}.js${v}`);
    try {
      globalThis.gmWords = new Uint8Array(await fetched);
    } catch (e) {
      console.warn("GM-NOTE no words: " + (e && e.message ? e.message : e));
      globalThis.gmStatus("ended", T("ui.web.download_failed"));
      return;
    }
    console.log(`GM-BUILD ${build} ${stamp || ""}`);
    await client.default({ module_or_path: new URL(`./gm-client-${build}_bg.wasm${v}`, import.meta.url) });
  } catch (e) {
    // wasm-bindgen unwinds out of `main` with an exception once the event loop is running;
    // that one is how winit hands control to the browser, not a failure.
    if (!String(e && e.message).includes("Using exceptions for control flow")) {
      globalThis.gmStatus("error", "the client did not start: " + (e && e.message ? e.message : e));
    }
  }
}

// Closing the tab mid-fight should take a second thought: Ctrl+W is one key from walking.
// Not while the login form is up (nothing is being played), and not in a scripted run.
addEventListener("beforeunload", (e) => {
  if (running && front.hidden && !query.has("script") && !query.has("ui-script")) e.preventDefault();
});

async function readLayout() {
  try {
    const layout = await navigator.keyboard.getLayoutMap();
    globalThis.gmLayout = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"].map((letter) => {
      const printed = layout.get("Key" + letter) || letter;
      return [...printed].length === 1 ? printed : letter;
    }).join("");
  } catch {
    return;
  }
}
if (navigator.keyboard && navigator.keyboard.getLayoutMap) {
  readLayout();
  addEventListener("focus", readLayout);
}

// A phone's keyboard (docs/WEB.md 3.6). The browser shows one only for a field of its own,
// and the canvas has text fields of the client's (a new character's name). So the client
// says which of its fields has the keys and what it holds (`field`, `no-field`) and where
// its fields are (`globalThis.gmFields`, CSS pixels), and the page keeps an invisible text
// box: a finger that lands on a field focuses it, in the gesture, which brings the keyboard
// up (the browser allows it only there; the client's own word comes a frame later and is
// tried too). What the box types is sent to the client as text and keys on
// `globalThis.gmTyped`: the box mirrors the field, and a change of its value is the
// backspaces and the text that turn the old value into the new, so that a word replaced
// whole by the keyboard's correction arrives right. The client says the field's value
// whenever it changes, and the box takes it when it differs (a character the field did not
// take) unless a composition is under way.
const keys = field("keys");
const coarse = matchMedia("(pointer: coarse)").matches;
let fieldValue = null;
let composing = false;
globalThis.gmTyped = [];
globalThis.gmFields = new Float32Array(0);
function fieldUnderFinger(x, y) {
  const r = globalThis.gmFields;
  for (let i = 0; i + 3 < r.length; i += 4) {
    if (x >= r[i] && x <= r[i] + r[i + 2] && y >= r[i + 1] && y <= r[i + 1] + r[i + 3]) return true;
  }
  return false;
}
// A finger on something beside the field, with the keyboard up (the chat's Send): its press
// takes the focus from the box, and two things would lose its release: the picture sinking
// back from under it, and the box taking the focus again, at which the game lets go of every
// finger. Both wait until the finger is off and the game has drawn a frame since.
let pressed = false;
stage.addEventListener("pointerdown", (e) => {
  if (e.pointerType !== "touch" || document.activeElement !== keys) return;
  pressed = !(e.target === canvas && fieldUnderFinger(e.offsetX, e.offsetY));
}, true);
for (const kind of ["pointerup", "pointercancel"]) {
  addEventListener(kind, () => {
    if (!pressed) return;
    requestAnimationFrame(() => requestAnimationFrame(() => {
      pressed = false;
      keyboardFor(fieldValue);
      fitView();
    }));
  }, true);
}
function keyboardFor(value) {
  fieldValue = value;
  if (pressed) return;
  if (value === null) {
    keys.value = "";
    if (document.activeElement === keys) keys.blur();
    return;
  }
  if (!composing && keys.value !== value) keys.value = value;
  if (coarse && document.activeElement !== keys) keys.focus({ preventScroll: true });
}
keys.addEventListener("focus", () => fitView());
keys.addEventListener("blur", () => fitView());
keys.addEventListener("compositionstart", () => { composing = true; });
keys.addEventListener("compositionend", () => { composing = false; });
keys.addEventListener("input", () => {
  if (fieldValue === null) return;
  const was = [...fieldValue];
  const now = [...keys.value];
  let same = 0;
  while (same < was.length && same < now.length && was[same] === now[same]) same++;
  for (let i = same; i < was.length; i++) globalThis.gmTyped.push("kBackspace");
  if (same < now.length) globalThis.gmTyped.push("t" + now.slice(same).join(""));
  fieldValue = keys.value;
});
keys.addEventListener("keydown", (e) => {
  if (e.key === "Enter" || e.key === "Escape" || e.key === "Tab") {
    e.preventDefault();
    globalThis.gmTyped.push("k" + e.key);
  }
});
// A finger on a field, down and up: winit focuses the canvas on the press, which would
// send the keyboard away, so the box takes the focus back in the same gesture.
for (const kind of ["pointerdown", "pointerup"]) {
  canvas.addEventListener(kind, (e) => {
    if (e.pointerType !== "touch") return;
    if (fieldUnderFinger(e.offsetX, e.offsetY)) keys.focus({ preventScroll: true });
  });
}

// The view is the visible viewport: a phone's keyboard shortens it (docs/WEB.md 3.6), so
// the form keeps to what is seen. A field of the game's own is another matter: a picture
// made to fit above the keyboard is drawn at a third of its size, so it stays as it was
// before the keyboard came, and moves up only as far as the field needs. Browsers that
// shrink the layout viewport themselves (`interactive-widget=resizes-content`) agree with
// this; the rest, and every browser in fullscreen, get it from here.
const upright = () => (screen.orientation ? screen.orientation.type.startsWith("portrait") : innerHeight > innerWidth);
const phone = coarse && Math.min(screen.width, screen.height) < 600;
const canFill = !!document.fullscreenEnabled;
const isField = (el) => !!el && panel.contains(el) && el.matches("input:not([type=checkbox])");
// The view as it was when a field of the game's took the keyboard.
let whole = null;
function fitView() {
  if (pressed) return;
  const vv = visualViewport;
  const typing = document.activeElement === keys;
  // Upright, a phone is asked to be turned; on its side the way to fullscreen stands beside
  // the picture. Neither while a keyboard is up: nothing may move under it.
  if (!typing) {
    whole = null;
    const turned = !(phone && upright());
    field("turn").hidden = turned || !front.hidden || !running;
    // (Nor beside a keyboard: what it leaves of the form's height is a line or two.)
    const low = (vv ? vv.height : innerHeight) < 240;
    stage.classList.toggle("strip", coarse && canFill && turned && !low && !document.fullscreenElement && !fullscreen.hidden);
  } else {
    whole ||= { across: innerWidth, w: view.clientWidth, h: view.clientHeight };
  }
  // (A phone turned with the keyboard up is another picture: it takes what is seen.)
  if (typing && whole.across === innerWidth) {
    const [, y, , h] = globalThis.gmFields.length ? globalThis.gmFields : [0, 0, 0, 0];
    const seen = vv ? vv.height : innerHeight;
    // The line under the field (is the name free?) is to be read too.
    const up = Math.max(0, Math.min(y + h + 40 - seen, y - 8));
    Object.assign(view.style, { width: `${whole.w}px`, height: `${whole.h}px`, left: "", top: `${(vv ? vv.offsetTop : 0) - up}px` });
    return;
  }
  const short = vv && (vv.height < innerHeight - 1 || vv.width < innerWidth - 1);
  view.style.width = short ? `${vv.width}px` : "";
  view.style.height = short ? `${vv.height}px` : "";
  view.style.left = short ? `${vv.offsetLeft}px` : "";
  view.style.top = short ? `${vv.offsetTop}px` : "";
  // The keyboard came after the focus: the field it types in is brought back into sight.
  if (isField(document.activeElement)) document.activeElement.scrollIntoView({ block: "center" });
}
if (globalThis.visualViewport) {
  visualViewport.addEventListener("resize", fitView);
  visualViewport.addEventListener("scroll", fitView);
}
for (const kind of ["resize", "fullscreenchange", "orientationchange"]) addEventListener(kind, fitView);
if (screen.orientation) screen.orientation.addEventListener("change", fitView);
// The form's field the keyboard types in is scrolled into the form's view. (Only a field:
// a button that takes the focus must not move from under the finger that is pressing it.)
panel.addEventListener("focusin", (e) => {
  if (isField(e.target)) e.target.scrollIntoView({ block: "center" });
});

// Fullscreen takes the pointer and, where the browser has the Keyboard Lock API (Chromium),
// the keys a tab normally keeps: Ctrl+W, Tab, Esc (leaving is then a long press of Esc).
// On a phone, fullscreen also turns the screen to landscape where the browser allows
// (docs/WEB.md 3.5): the game is wide, and a phone held upright shows little of it.
// The game's menu asks for the same, and for the way back (docs/WEB.md 3.7): the tap on
// its button is a gesture the browser still honours a frame later.
// `quiet`: nobody asked for it by name, so a refusal is not told.
async function enterFullscreen(quiet = false) {
  try {
    if (!document.fullscreenElement) await stage.requestFullscreen({ navigationUI: "hide" });
    if (navigator.keyboard && navigator.keyboard.lock) await navigator.keyboard.lock();
    canvas.focus();
  } catch (e) {
    console.warn("fullscreen refused: " + e.message);
    if (!quiet) say(T("ui.web.fullscreen_refused"), true, true);
    return;
  }
  try {
    if (screen.orientation && screen.orientation.lock && coarse) {
      await screen.orientation.lock("landscape");
    }
  } catch { /* a desktop, or a browser that keeps the orientation to itself */ }
}
async function leaveFullscreen() {
  try {
    if (document.fullscreenElement) await document.exitFullscreen();
  } catch (e) {
    console.warn("leaving fullscreen refused: " + e.message);
    say(T("ui.web.fullscreen_stuck"), true, true);
  }
  canvas.focus();
}
for (const el of [fullscreen, field("turn.go")]) el.addEventListener("click", () => enterFullscreen());
// With a mouse the control stands beside the form, in its corner, and goes with it: in the
// game the corner is the hint's (the place, Esc, Enter), and the game's menu has the
// button. Under a finger it is the strip beside the picture until fullscreen is on (3.7).
if (!coarse) field("corner").prepend(fullscreen);
stage.classList.toggle("finger", phone);
field("turn.go").hidden = !canFill;

(async () => {
  // The words, the build and the site's settings are asked for at once: the words are one
  // more file than the page had, and cost the first frame nothing this way.
  const picking = pickBuild();
  const settings = config();
  try {
    await readWords();
  } catch (e) {
    console.warn("GM-NOTE no words for the page: " + (e && e.message ? e.message : e));
    say(NO_WORDS, true);
    return;
  }
  fullscreen.textContent = T(coarse ? "ui.web.tap_fullscreen" : "ui.web.fullscreen");
  field("turn.go").textContent = T("ui.web.fullscreen");
  registering(false);
  if (typeof WebTransport === "undefined") {
    // Offline play needs no transport; say what is missing only when it is needed.
    console.log("GM-NOTE no WebTransport in this browser");
  }
  const build = await picking;
  if (!build) {
    console.warn("neither WebGPU nor WebGL2");
    say(T("ui.web.no_draw"), true);
    return;
  }
  const cfg = await settings;
  const options = { hub: cfg.hub || "", "hub-cert": cfg.hub_cert_sha256 || "" };
  for (const key of LINK_OPTIONS) if (query.has(key)) options[key] = query.get(key) || "1";
  if (cfg.dev === true) for (const key of DEV_OPTIONS) if (query.has(key)) options[key] = query.get(key) || "1";
  const scripted = options.connect || options.user || query.has("offline") || query.has("map") || query.has("land");
  if (scripted) {
    // No account and no zone named: an offline walk, not the login.
    if (!options.user && !options.connect) options.hub = "";
    // (A scripted login that stops at the characters can still log out, to the form.)
    takesLogin = !!options.hub && typeof WebTransport !== "undefined";
    await start(options, build);
    return;
  }
  // Without a hub, or without a way to reach one, there is only the offline walk.
  if (!options.hub || typeof WebTransport === "undefined") {
    front.hidden = false;
    for (const el of panel.querySelectorAll("input, button")) el.disabled = true;
    tell(options.hub ? `${T("ui.web.no_connect")} ${T("ui.web.offline_only")}` : T("ui.login_error.offline_only"), true);
    return;
  }
  takesLogin = true;
  field("login.offline").hidden = true;
  // The client starts at once, behind the form: it asks for the form when it wants it.
  await start({ ...options, "third-person": options["third-person"] || "1" }, build);
})();
