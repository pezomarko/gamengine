# Web: the browser client

Status: v1 (Phase 8). This document is the contract for the browser build: what the browser
client is, how it reaches a zone and the hub, what it stores, what it costs, and what it
deliberately lacks. PLAN.md 1.2 ("browser build comes free": rendering does, networking does
not), 2.1 (QUIC natively, WebTransport in the browser, one protocol), 2.8 (the browser is a
priority on-ramp) and 11.8 Phase 8 (**a browser client joins the same zone as native clients**)
are binding. When the code and this document disagree, the document wins. Section 12 records
the reviews and what running it found.

## 1. Principles

1. **One client.** The browser client is `gm-client` compiled for `wasm32-unknown-unknown`: the
   same prediction, interpolation, renderer, HUD and viewports. What differs is only what a
   browser forbids: sockets, threads, files, blocking.
2. **One protocol.** A WebTransport session carries the same bytes as a QUIC connection:
   PROTOCOL.md's datagrams as WebTransport datagrams, the control stream as one bidirectional
   stream, the hub's one-request-per-stream as bidirectional streams. No message knows which
   transport carries it; a zone treats both kinds of client alike.
3. **Nothing new on the server but a listener.** Zones and the hub gain a WebTransport listener
   next to the QUIC one. Native clients, bots and zone ↔ hub links stay on plain QUIC.
4. **Measured in megabytes here too.** The download is budgeted and gated like the native
   binary. A feature that only some browsers need is not paid for by the others.
5. **No web stack.** No JavaScript framework, no bundler, no npm. One HTML page, one loader
   script, the `wasm-bindgen` glue, the `.wasm`.

## 2. Transport

### 2.1 WebTransport beside QUIC

- `gm-server --web-listen ADDR` and `gm-hub --web-listen ADDR` open a second UDP port with an
  HTTP/3 WebTransport endpoint (`wtransport` 0.7, which runs on the same `quinn` the QUIC
  endpoint uses). Without the flag nothing changes. The session path is ignored.
- **[CORRECTED]** PLAN.md 2.1 and 11.2 named `wtransport` as the *browser* transport. It is the
  *server* side (and a native test client); in the browser the transport is the browser's own
  `WebTransport` object. There is no Rust QUIC stack in the `.wasm`. The client binds the
  handful of calls it needs itself (`crates/gm-client/src/web/wt.rs`): web-sys keeps
  `WebTransport` behind an unstable-API flag, and the session, a reader and a writer are
  fifteen declarations.
- A second port, not ALPN dispatch on the first: the two endpoints need different certificates
  (2.2) with different lifetimes. One port serving both is possible later and is not built.
- Server side, one type hides the difference: `gm_net::link::Link` is `Quic(quinn::Connection)`
  or `Web(wtransport::Connection)` with `send_datagram`, `read_datagram`, `accept_bi`,
  `open_uni`, `close`, `closed`, `rtt`, `stats`. A WebTransport stream is a QUIC stream after
  its header, which `wtransport` reads and writes, so the stream halves deref to the `quinn`
  streams they are and the framing code is shared. Two calls do differ and are methods of the
  halves: `stop` and `reset` carry an application error code, which on a WebTransport stream
  must be mapped into the range HTTP/3 reserves for it (a raw code reaches the browser as a
  protocol error). The zone's tick loop, its sessions and the hub's request handler take a
  `Link` and are otherwise unchanged.
- **Transport parameters** on the zone's WebTransport endpoint are those of PROTOCOL.md 1 (the
  fixed 64 KiB congestion window, 10 s idle timeout, 2 s keep-alive, the 4 KiB datagram send
  buffer) with one difference: eight unidirectional and eight bidirectional streams, because
  HTTP/3 itself opens three unidirectional streams (control and the two QPACK streams) and the
  session's CONNECT takes a bidirectional one. With PROTOCOL.md 1's zero unidirectional streams
  a session never establishes (found by the first loopback test). The hub's WebTransport
  endpoint keeps Cubic (model downloads). The browser's own congestion controller governs what
  the browser sends (inputs, 6.6 KB/s) and cannot be configured; the client asks for
  `congestionControl: "low-latency"`, which is a hint.
- **One session per connection.** The client opens its session with `allowPooling: false`
  (budgets, statistics and the fixed window are per connection; a pinned certificate forbids
  pooling anyway) and `requireUnreliable: true` (no fallback to a transport without
  datagrams).
- **Datagram size.** A WebTransport datagram costs the HTTP/3 quarter-stream-id varint (one
  byte for a connection's first session) on top of the QUIC datagram frame.
  `MAX_DATAGRAM_PAYLOAD` (1,100 bytes) stays under the 1,200-byte initial MTU with it. The
  server refuses a session whose `max_datagram_size` is under 1,100.
- **Order and loss** are those of QUIC datagrams: unordered, unreliable, never retransmitted.
  PROTOCOL.md 4 to 7 hold unchanged. In the browser incoming datagrams queue in the session's
  `datagrams.readable`; the client sets the queue to 16 datagrams (the property is
  `incomingMaxBufferedDatagrams` in Chromium, where it defaults to **one**, and
  `incomingHighWaterMark` in the specification: both are set), the outgoing queue to 16 as
  well (`outgoingHighWaterMark`, one by default: a page drawing fewer frames than the zone
  ticks writes two or more input datagrams in one frame, and the browser kept only the
  last, so the zone starved on every other tick, 2026-10-16), and `incomingMaxAge` /
  `outgoingMaxAge` to 250 ms. When a queue is full the browser drops the oldest. The
  client's own queue between its reader task and the frame is bounded the same way (32
  snapshots, oldest out): reader tasks run in a hidden tab, frames do not.
- **Handshake** is PROTOCOL.md 8: the client opens one bidirectional stream, sends `Hello`,
  reads `Welcome` or `Reject`.
- **Refusing and kicking.** A connection closed in the same instant as its last message can
  take the unread message with it, and a browser discards what a stream had queued when the
  session errors. So after `Reject` the zone finishes the stream and gives the client up to
  one second to hang up before it closes; after `Kick` it closes half a second later (a zone
  that stops: as soon as everybody has hung up, half a second at most). Both
  hold for QUIC clients too. `wtransport` closes a session with a QUIC close, so a page sees
  its session end without a code: the reason a player reads is the `Reject` or `Kick` text.
- **A client that sends nothing leaves.** A QUIC connection stays alive on keep-alives alone,
  and a browser's network stack answers them whether or not the page runs. So the zone kicks
  a session that has sent no input datagram for two minutes (`INPUT_IDLE_SECS`; a ghost waiting for
  another zone's claim is exempt; ten seconds until 2026-12-25, 3.3). A session that has not sent its *first* input yet has as long
  (`FIRST_INPUT_SECS`): a browser fetches the zone's map after `Welcome` and predicts nothing
  until it has it. This is the rule for a hidden tab (3.3) and equally for a frozen native
  client (a window dragged by its title bar for ten seconds on some systems, a debugger).
- **Origin.** The WebTransport endpoint accepts a browser's session only from an `Origin` in
  `--web-origin` (repeatable; compared without case and without a trailing slash; without the
  flag any origin, with a warning at start). A session without the header is a native program
  (`gm-bot --web`) and is let in: it could have sent any `Origin` it liked, so refusing it
  would protect nothing. This is not authentication; the token is. It stops other sites'
  pages from using a visitor's browser as a client.
- **Nothing waits for ever.** The browser client gives the connect and the handshake 10 s
  each, a hub request 15 s, a map 45 s, a model 120 s, a `Bye` half a second; a reader
  dropped before its stream ended cancels the stream; a session whose reliable messages
  nobody drains (4,096 queued) is given up.

### 2.2 Certificates

A browser accepts a WebTransport server in two ways, and both are supported:

1. **A certificate chain to a public root** for a DNS name (production):
   `--web-cert PEM --web-key PEM`, and `--web-url https://zone-a.example.org:4443` for the
   address to advertise.
2. **A pinned hash** (`serverCertificateHashes`; development): the browser accepts a
   self-signed certificate whose SHA-256 it was given, if the certificate is ECDSA P-256 and
   valid for at most 14 days. Without `--web-cert` the process generates one valid for 13 days
   (starting an hour ago, for clocks that run behind) and advertises its hash. **Such a
   process must be restarted within 13 days.** Rotation without a restart is not built.

A pinned hash does not make the *page* servable from anywhere: WebTransport needs a secure
context, so the page itself must come from `https://` or from `http://localhost`. A LAN
party by IP address therefore needs a real certificate for the page's host or a tunnel;
pinned hashes are for development on one machine and for zones behind a properly served page.
`scripts/dev/cloud.sh` was the second case for friends over the internet from 2026-10-08:
the play stack of `scripts/dev/play.sh` on the cheapest Hetzner Cloud server (static musl
binaries, the browser build), the page at a real name over https (Caddy, Let's Encrypt), the
hub's and the zones' endpoints on their pinned certificates.

**The public instance uses the first way since 2026-12-23.** The pinned certificates of the
stack started on 2026-10-23 ended on 2026-11-05 and nobody restarted it: for seven weeks the
page loaded and no browser reached the hub. Now `play.sh start --public NAME` gives the hub
and every zone `--web-cert`/`--web-key` (the certificate Caddy already holds for the page's
name: one name, the ports tell the endpoints apart), `--web-url https://NAME:PORT` and
`--web-origin https://NAME`; `config.json` carries `"hub_cert_sha256": null` and a ticket's
`web.cert_sha256` is `None`. The processes still read the certificate at start only
(`wtransport` takes an identity when the endpoint is built; a reload is not built), so the
server copies Caddy's renewed certificate every night and restarts the stack when it has
changed, about once in sixty days, at 03:40 UTC (docs/BUILDING.md "The public instance").
Let's Encrypt's lifetime today is ninety days, renewed by Caddy with thirty left; if the
lifetime shortens, the nightly look still finds each renewal within a day. Rejected: keeping
the pinned certificates with a restart every twelve days (a restart every twelve days for
nothing, and a missed one is the same silent death); a second name for each endpoint (one
certificate and one name do).

A `--lan` stack and a stack of one machine keep their pinned certificates: thirteen days,
then `play.sh stop` and `start`. `play.sh status` says how many days they have left, and in
capitals when they have ended (2026-12-23). The https page a `--lan` stack serves by
address has a certificate of the script's own, thirty days: `play.sh web` keeps it while
it names the address and has two weeks left, and makes a new one otherwise (the browser
asks once more). Until 2026-12-23 the check was one pipeline whose answer was grep's, so
the end date was never looked at and the LAN's page served a certificate that had ended
on 2026-11-02.

The QUIC endpoint's certificate is unchanged (long-lived, self-signed, pinned by DER).

### 2.3 What a ticket carries

Protocol v4 and hub v1.4:

- `ZoneHello` gains `web: Option<WebAddr>`, `WebAddr { url: String, cert_sha256:
  Option<[u8; 32]> }` (`None` for the hash means "a publicly trusted certificate").
- `ZoneTicket` and `FromZone::TravelTicket` (`Control::TravelTicket` then) gain `web: Option<WebAddr>`.
- A browser client that receives a ticket without `web` says "this zone has no web listener"
  and stays where it is (a travel) or fails (an entry).

The hub's own web address is not discovered: the page is configured with it (`config.json`
next to the page: `{"hub": "https://…", "hub_cert_sha256": "hex" | null, "dev": bool}`,
fetched with `cache: "no-store"`). `gm-hub --web-info-out FILE` and `gm-server --web-info-out
FILE` write `{"url", "cert_sha256"}` at start, for whoever assembles that file: with a
pinned certificate the hash changes at every restart.

## 3. The browser client

### 3.1 Build

`scripts/build-web.sh`: `cargo build -p gm-client --target wasm32-unknown-unknown --profile
web` (the release profile with `opt-level = "z"`, made for size since 2027-01-01: 9; `"s"`
before), `wasm-bindgen --target web`, `wasm-opt -Oz`, twice (3.2), and the page with its
assets into `target/web/`:

```
index.html  boot.js  config.json
gm-client-webgpu.js  gm-client-webgpu_bg.wasm
gm-client-webgl.js   gm-client-webgl_bg.wasm
assets/maps/*.bsp *.lit   assets/textures/palette.lmp
```

The two tools are fetched pinned and hash-checked by `scripts/fetch-web-tools.sh` into
`tools/web/`, as ericw-tools is; the wasm-bindgen CLI's version must equal the crate's in
`Cargo.lock`, and the script refuses to run when they differ. Any static file server serves
the directory.

### 3.2 WebGPU, and the WebGL2 answer

Two builds, chosen by the loader, because the cost is not symmetric: on WebGPU `wgpu` is a
thin binding to the browser (no `wgpu-core`, no `naga`: the browser compiles the WGSL); for
WebGL2 it links its GLES backend and the shader translator. Measured: **0.90 MB against
2.89 MB** of `.wasm`, 0.30 MB against 0.87 MB compressed (9). `boot.js` asks `navigator.gpu`
for an adapter; if it gets one it loads the WebGPU build, otherwise the WebGL2 build (which
draws through WebGL2 only); with neither it says so and stops. If the WebGPU build then fails
to get a device after all, the page reloads once with `?gl=1`: a canvas that has had a WebGPU
context cannot give a WebGL2 one, so the retry needs a fresh page.

The renderer stays inside `downlevel_defaults` (PLAN.md 11.2), and on the GL backend asks for
`downlevel_webgl2_defaults` (no storage buffers, no compute: asking WebGL2 for more fails the
request). A WebGPU canvas has no sRGB surface format; frames are drawn through an sRGB *view*
format of it, so both builds and the native client produce the same colours. BC1 atlases
upload compressed where `texture-compression-bc` or `WEBGL_compressed_texture_s3tc` exists
and are decoded on the CPU elsewhere, as on native.

**What an upload costs the WebGL2 build's memory (2027-01-02, TB-344).** On the GL backend
`wgpu` copies every `write_texture` and `write_buffer` into a staging buffer, which WebGL2
(it maps no buffer) keeps as bytes in the module's own memory until the submission's fence
reads as signalled, and WebGL2 signals a sync object only between tasks. So what one task
uploaded was held at once: the start at the Gateway (the land, every piece within reach,
the avatars) about 30 MB, let go two frames later, and a module's memory never shrinks. A
piece's share is mostly its texture array's first fill, 349,504 bytes a layer (256 a side
with its levels down to 4, decoded on a CPU adapter), with its lightmap and vertices: the
porter's lodge (17 layers) 6.1 MB, the barn (10) 3.9 MB, where the WebGPU build, whose
`writeTexture` reads the bytes straight from the module's memory, pays about 0.1 MB. A
browser fetches every piece, nearest first, wherever the eye is (WORLD.md 8), so the Green
paid for the monastery's too. The WebGL2 build now asks for `GlFenceBehavior::AutoFinish`:
a submission counts as done at its own submit, and its staging goes there. That is safe
here because WebGL takes the bytes during the submit (`texSubImage*`, `bufferSubData`) and
the browser client reads nothing back from the GPU (no `map_async`, no
`on_submitted_work_done`, no copy of a texture to a buffer in the code it compiles; the two
read-backs, `shot.rs` and `headless.rs`, are native-only). It also makes the land's submit
every 32 tiles let its vertices go, as it was written to. And each piece's uploads are
submitted as soon as it is made (`Renderer::add_piece`, every build: a desktop makes one
empty submit more a piece when it arrives on a land, seven on the country's today), so no
two pieces' staging is held together. Measured with the check's land pages (part 4d, the
software GPU, the WebGL2 build; before on main 902e7721, after with the change): at the
Gateway main 62,193,664 to 56,819,712 bytes, with the porter's lodge as a piece 68,091,904
to 57,212,928, with the barn too 72,679,424 to 57,671,680 (each twice, the same); on the
Green 55,967,744 to 54,984,704, 59,375,616 and 59,703,296 (two runs) to 55,115,776, and
61,341,696 to 55,443,456; the Great Square 56,688,640 before and after. A room of the
lodge's size now costs the WebGL2 build what it holds, 0.4 to 0.5 MB. Rejected: one texture
array for every piece (no less memory once the staging goes, and more code); textures made
coarser for WebGL2 alone (the picture changes).

### 3.3 What a browser forbids, and what stands in

| Native | Browser |
|---|---|
| a tokio runtime on a thread drives quinn; channels to the render thread | the page's event loop drives `WebTransport`; `wasm-bindgen-futures` tasks push into the queue the frame drains |
| `std::time::Instant` | `web_time::Instant` (`performance.now()`); the std clock compiles for wasm and panics when called, so `scripts/check-web.sh` greps for it |
| `std::thread::sleep` frame cap | none: `requestAnimationFrame` paces the frame (control flow `Wait`, each redraw asks for the next) |
| `pollster::block_on` for the GPU device | the device is requested in a task; the frame that finds it builds the renderer |
| the hub login blocks before the window opens | the login is awaited before the event loop starts |
| `std::fs` for maps and the palette | `fetch` from the page's origin; a map is checked against `Welcome.map_hash` as on native |
| a land's directory read by two threads (WORLD.md 8) | its files fetched one by one under their hashes (`assets/lands/NAME/`: `country`, or what `LANDS` names to `build-web.sh`), the threads' jobs done on the frame within 2 ms (2026-12-26, WORLD.md 8, "The land in a browser") |
| a zone's map is loaded between two frames | the fetch takes many frames: what the zone sent after `Welcome` waits in a backlog (snapshots are dropped, they would be stale) until the map is in |
| four loader threads, a directory with a disk cap | async fetches (at most four in flight), the Cache API with a byte cap (4) |
| closing the connection waits up to a second for the zone's answer | `Bye` is written and the session closed behind it; nothing in a page may block |
| flags on the command line | the query string, same names; a form on the page for the login |
| `Q` quits | nothing: closing the tab is the browser's |
| a panic aborts the process | a panic aborts the module: the hook first writes why to the page's status line |

The simulation runs in fixed ticks from an accumulator as on native, so a 60 Hz display runs
64 Hz ticks correctly. **A hidden tab stops** (`requestAnimationFrame` is not called): the
client sends no input, the zone lives the body's ticks itself (below) and after two minutes kicks the session (2.1).
On becoming visible again within that time the client drops its accumulator, takes the body
where the newest snapshot has it and numbers its next frame from the zone's clock (PROTOCOL.md 7.1); after it, it shows the kick.

**Two minutes, and what the body does meanwhile** (2026-12-25). It was ten seconds, and the
playtester who looked something up in another tab for a quarter of a minute (12.5 s: still in;
14.6 s: out) was back at the list of characters with a red line. The other tab is where a player of
a browser's game looks things up and answers a message. So the zone gives a silent client whose line
is alive two minutes; whose line is gone is still dropped after ten seconds (the transport's idle
timeout), and the reason stays the zone's own sentence. The body is in the world all the while and
**can be hurt, and killed, like any other**. It could not always: a body lived by its client's
frames, so without them a dash's untouchable moment, a raised guard or a leap lasted as long as
the silence did. From 2026-12-25 the zone ended them by hand after two seconds of silence
(`Zone::quiet`, `QUIET_SECS`), and what was done to the body, a venom, a chill, stayed and
waited for its frames; so did its cooldowns, which is what the director saw on 2026-12-28
("cooldown on browser only counts down while focus is on that tab"). **Since that day a
silent body lives on in the zone's time** (PROTOCOL.md 4): after eight ticks (an eighth of
a second in a fight's zone, 0.4 s in the town) the zone lives its ticks with idle frames, so a dash ends when it ends, a raised guard is let
go, a leap lands, a cast runs out, a venom and a chill run out and a cooldown passes, and
the tab shown again has the cell ready and the body where everybody saw it. `Zone::quiet`
is gone. Seen in headless Chromium (`web-run.mjs`: `say page hidden SECS` puts another tab
in front, `say key CODE` holds a real key): Tiger Roar's 15 s over when the tab is shown
after 17, the key taken at once; shown after 9 the cell says 3; a leap whose tab is hidden
in the air lands before a second client's eyes a second later. Rejected: a line kept alive by the page from a
worker (it would send frames of a player who is not there, and the body of one who closed his
laptop would stand for good), and a body nobody can hurt while its page is hidden (a way out of
every fight).

### 3.4 Keys the browser keeps for itself

`Ctrl+W` closes a tab and cannot be prevented by a page, and natively the crouch is on
`Ctrl` (every mode's since 2026-10-22, MODES.md 12; the action mode's guard was, until
then) while `W` runs forward. So in a browser Shift and Ctrl trade places (the director's
word of 2026-10-22, after a held `Ctrl+W` closed his tab: the page's question before
unloading has "Leave" focused, and his next Space left): Shift crouches in every mode, and
Space after it is the action mode's crouch-jump; Ctrl does what Shift does natively, the gun
mode's walk, the action mode's first ability, the RPG mode's guard (the rows of
`Platform::Browser` in the action map, `keys.rs`, MODES.md 13, since 2026-12-23;
`SHIFT_CROUCHES` in `app/input.rs` before; the RPG hotbar's guard cell and the Keys page
name the key from the same rows). A `W` pressed
while Ctrl is held for one of those still closes the tab, and `Ctrl+Tab`, the RPG mode's
guard with its next enemy, changes tabs. Also: the FPS mode's crouch is on `X` beside the
crouch's key, and the action mode's guard is on `X` alone, on every platform (`C` until
2026-10-22, when `C` became the character sheet's key, MATRIX.md 23); the page asks before
unloading while the client runs (`beforeunload`); and the page's "fullscreen" control
requests fullscreen and,
where the browser has it (Chromium), the Keyboard Lock API, under which `Ctrl+W`, `Tab` and
`Esc` reach the game (leaving fullscreen is then a long press of `Esc`). A browser gives the
pointer only to a click: the first click on the canvas takes it, `Esc` releases it (the
browser's rule), the next click takes it again. That `Esc` never reaches the page, so the
client asks every frame whether it still has the pointer, and takes losing it for the key:
the menu opens, or the chat line is dropped (CLIENT.md 6). Browsers apply the system's mouse
acceleration under pointer lock unless asked not to; the client does not ask, so aim feel
differs slightly from native. Listed in 10. The page asks for the pointer itself
(`web::ask_for_pointer`, since Phase 11; winit's own asking left a refusal in the console as
an uncaught rejection): a browser that says no has answered, and the next click asks again.

### 3.5 Fingers (2026-10-08)

The director opened the LAN page on a phone (a Galaxy S23, Firefox) and it ran: the form,
the hub, the town, the WebGL2 build. Nothing answered a tap, because the client listened to
the mouse only and winit reports a finger apart (`WindowEvent::Touch`, a phase and a
position per finger). Now `touch.rs` follows each finger from where it landed and the app
treats what it did as it treats the mouse and the keys (MODES.md 5.6 has the controls):

- **A screen up**: the finger is the pointer. Down is the press of a click, moving drags
  (a list, a slider, the paperdoll), lifting is the release; two quick presses on one
  spot are a double click. One finger at a time; a second one there is nothing.
- **The RPG mode**: a tap on a body targets it, on the target it is the primary, on the
  ground a walk there (5.5 as it is); a drag turns the orbit camera (the right button's
  drag), a long press on the target is the secondary (the right tap), two fingers moving
  apart or together are the wheel (120 to 400 u).
- **The action and gun modes**: the left 45 % of the frame is a stick around where the
  finger landed (56 dots to the rim, a dead zone of an eighth; the keys are taken first
  when any is down); on the right a drag looks and a tap is the primary, held for 0.12 s
  (a tick at least: one shot, one blow). A drag turns by 3 mouse counts a CSS pixel: a
  swipe across a phone's width is half a turn at the default sensitivity.
- **Buttons on the HUD**, drawn from the first finger seen: `menu` top right (Escape:
  the menu, or the target let go first in the RPG mode), and bottom right `jump` with the
  secondary (its own name; `Scope` in the gun mode) in the action and gun modes, the
  secondary alone in the RPG mode, and `Use` above them while a forge, the smith or a stall is in reach (ITEMS.md 6.6); every
  cell of the hotbar is a button for its key (`1`–`8`, Shift, C, the mouse buttons), held
  while the finger is, the item cells too (LOOK.md 3.2: `F`, `8`, `9`, `0`, a tap uses
  the cell's stack; a phone has no `F`). The look's pointer lock is never asked for by a finger, nor by a
  screen going down once a finger has been seen: Chrome on a phone granted it to the tap
  that left the character screen and took it back at the next touch, and losing the lock
  is Escape (3.4), so every tap in the game opened the menu until a refused asking broke
  the chain (found 2026-10-08).
- **The scale**: with `ui_scale` 0 a touch screen is drawn at the device's pixel ratio
  rounded, at least 2 and at most 4 (`ui::touch_scale`): an S23 at 2.625 asks for 3, and
  gets it in fullscreen (2340 by 1080 device pixels: the tallest panel, 360 units, is the
  whole height), 2 with the browser's bars (CLIENT.md 3's fit rule). A dot is then a
  device pixel ratio, so a 40-dot cell is 4 to 7 mm under a finger. **From the first
  frame** (2026-10-08 night): the page says whether its pointer is coarse
  (`gmOptions.touch`, `matchMedia("(pointer: coarse)")`, `Options::touch`,
  `Fingers::expecting`), and the client counts that as a finger seen; before, the finger
  was seen at the first tap, so the director's characters in fullscreen were tiny (the
  window's scale, 2 at best) until he tapped, and the screen jumped to 3. The phone step
  of `check-web.sh` reads the first report, before any finger: `touch=1`, `ui_scale=3`.

**The canvas was drawn at a third of its pixels.** winit sets the canvas's CSS size and
never its backing size (`width`/`height`), and the client configured its surface from
`inner_size`, which the browser reported in CSS pixels: on a phone of 2.625 device pixels
a CSS pixel the arena was rendered at 892 by 412 and stretched, and a finger, which winit
reports in device pixels, landed at 2.6 times its place, outside the frame (the gate's
stick became a look). Now the surface is the canvas's client size times
`devicePixelRatio` (`web::canvas_device_size`, `app::frame_size`), which configuring the
surface writes on the canvas: 2342 by 1082 in the gate, crisp on any display scaled over
100 % (a 4K desktop at 150 % had the same stretch).

The page (5) keeps a finger on the canvas for the game: `touch-action: none`, no
selection, no tap highlight, no overscroll and `viewport-fit=cover`; with a coarse pointer
the fullscreen control is finger-sized (3.7) and the form fits what the browser's bars leave
(3.8); and fullscreen locks the orientation to landscape where the browser allows it. The **phone step of `scripts/check-web.sh`** runs the WebGL2 build offline in
headless Chromium as an S23 held sideways (`web-run.mjs --mobile`: 892 by 412 CSS pixels
at 2.625, touch emulation on) and plays the fingers (`--touch 4`: the stick pushed forward
and held, a swipe across the right, the same swipe back within one frame, a tap), reading
the client's report after each: `touch=1`, `ui_scale=3`, the body 64 units on or more, the
camera 53° to the right and 53° back (268 CSS pixels at `LOOK_GAIN` and the default
sensitivity). The screenshot is `browser-phone.png` under `KEEP`. What a phone cannot do yet
is listed in 10.

*2026-12-24:* the fingers are paced by the frames the page draws, and the run ends when they
are done. Until then they waited for Chromium's answer to every event, some three frames
each, inside a run of 16 s: at 4 frames a second (the software GPU, once the air of
its air) the stick alone took 9.4 s and the run was over before the swipe, and the
"90 to 50" of the faster runs was a swipe cut short. Rejected: a longer run, which the next
slower scene would outgrow. `PHONE_ONLY=1` runs this step alone, `PHONE_THROTTLE=N` on a
slower processor.

### 3.6 The phone's keyboard, and the keyboard over the page (2026-10-08, evening)

The director played the cloud page (2.2) on his phone in fullscreen and stopped at the new
character: its name is a field of the canvas, and a phone shows a keyboard only for a field
of the browser's own, so nothing came up; and at the login form the keyboard that did come
up covered the fields, so he typed blind. Two things, both in the page:

- **The box.** The page keeps an invisible text box (`#keys`, a pixel wide, transparent).
  The client tells the page which of its text fields has the keys and what it holds
  (`gmStatus("field", value)` whenever either changes, `no-field` when none has them;
  `app::page_keyboard`, `UiState::typing_in`) and leaves where its fields are, in CSS
  pixels, in `globalThis.gmFields` (while a finger has been seen and a screen is up). On a
  coarse pointer a finger that lands on a field focuses the box *in the gesture*, down and
  up (winit focuses the canvas on the press, which would send the keyboard away; a browser
  brings a keyboard up for a programmatic focus only in a gesture, Firefox apart), and the
  client's word a frame later tries the same. The box mirrors the field: what the keyboard
  types changes the box's value, and the page sends the client the backspaces and the text
  that turn the old value into the new (`globalThis.gmTyped`: `t` and a text, `k` and a
  key's name; `web::take_typed` empties it each frame into the same `ui_text` and `ui_key`
  a keyboard of the window's reaches), so a word a phone's correction replaces whole
  arrives right; Enter, Escape and Tab are keys. When the field's value differs from the
  box's (a character the field did not take: a space in a name, a letter in an amount) the
  box takes the field's, unless a composition is under way. `no-field` empties the box and
  lets the keyboard go. A mouse never focuses the box: the canvas keeps its keyboard.
  A finger on anything beside the field (2026-12-25, the chat's Send) takes the focus from
  the box by its press; until it is off, and for two frames after, the page moves neither the
  view nor the focus. (Either lost its release: the button sank from under the finger, or the
  canvas lost the focus, at which the client lets go of every finger.)
- **The view.** The stage holds a `#view`, and everything is placed in that. When the
  visual viewport is shorter than the window (a keyboard up) the page sizes the view to it
  (`visualViewport` resize and scroll, `fitView`), and the form, centred in the view with
  `max-height: 100%` and a scroll of its own, stays above the keyboard with its focused
  field scrolled into view. **A field of the canvas is another matter (2026-12-24).** Until
  then the canvas shrank with the view, so the client's UI was fitted into what was left:
  the name's step of creation was drawn at scale 1 of a phone's 3, its letters a millimetre
  high, for as long as one typed. Now the view keeps the size it had when the box took the
  focus, the keyboard lies over its lower part, and the view is moved up only as far as the
  field (the client says its place first in `gmFields`) and 40 pixels under it need: the
  line that says whether the name is free is read while typing. A phone turned with its
  keyboard up is a new picture and takes what is seen. The viewport also asks the browser for the same
  (`interactive-widget=resizes-content`, Chromium 108+; Firefox's default); the view is
  sized by the page because a browser sizes a fullscreen element to the screen whatever it
  is told, and fullscreen is where the director met it.

The phone step of `check-web.sh` (3.5) also probes the box: told of a field holding `ab`
the box is focused with that value, a correction to `abc`, a backspace and Enter reach
`gmTyped` as `tc`, `kBackspace`, `kEnter`, and `no-field` lets it go, emptied
(`web-run: keyboard ...`). The page grew by 4,428 bytes (9, `max_js_bytes`).

### 3.7 Fullscreen: by the login's tap, beside the picture, from the menu (2026-12-24)

The director asked for the fullscreen control to be "more invasive" on a phone, and for a
way to switch in the game (2026-10-08): a phone's browser bars take a quarter to a third of
the height and a small control top left was missed. It became a bar across the top, and as
the screens grew the bar lay over them: over *New character* and *Log out* of the
characters, the steps and every heading of creation, the three styles' heads (a tap on
*Action* went fullscreen and picked nothing), the title, the tabs and the purse of every
window, and in the game over the portrait, the name and the health until the HUD was moved
under it. Three things replace it:

- **The tap that logs in asks for fullscreen** (*Log in*, *Create account*: the form's
  `submit` on a coarse pointer). It is the gesture a browser wants, every player makes it
  once, and what comes after it is the game. A browser that says no is not argued with: no
  message, and the strip stays. Nothing else takes fullscreen by itself: who leaves it (a
  swipe, the menu) has left it.
- **Until then, and after leaving it, the control is a strip down the right edge**
  (`#stage.strip`, 48 px wide, the whole height, "Tap here for fullscreen" along it),
  **beside the picture and never over it**: `#view`, and the canvas in it, end where it
  begins. Along the side, because a phone on its side has width to spare and no height: a
  bar of 48 px over the canvas would have left an S23 with its browser's bars 232 of 360
  pixels, under what the panels need at scale 2. Rejected: a bar that each screen makes
  room for (nineteen screens that know of a page's button), and a small icon in a corner
  (it was missed once already).
- **A phone held upright** gets a card over the game, *Turn your phone on its side*, with a
  button that goes fullscreen and turns the picture by itself where the browser lets a page
  lock the orientation (Chromium and Firefox on Android). The login form works upright, where
  a phone's keyboard leaves it room, and says under itself how the game is held. A browser
  without fullscreen (Safari on an iPhone) is shown neither strip nor button.

The game's menu has a **Fullscreen** / **Leave fullscreen** button in a browser
(`Offers::page_fullscreen`, `MenuAction::PageFullscreen`): the client tells the page
(`gmStatus("fullscreen", "toggle")`, also `on` and `off`), and the page enters or leaves
as its own control does (`enterFullscreen`, `leaveFullscreen`), which the browser allows
because the tap that pressed the button, a frame before, is still a gesture. The button's
label follows `document.fullscreenElement` (`web::fullscreen_on`). Natively the menu keeps
its fullscreen setting. Before the game (the characters) the way back is the phone's own
(back, or a swipe), as it was.

### 3.8 The first session, walked at a phone's size (2026-12-24)

Nobody had walked it since the screens were rebuilt. `scripts/dev/stage.sh web --phone`
does: the page as a Galaxy S23 on its side (780 by 360 CSS pixels at 3, 80 of them the
browser's until the page is fullscreen), a new account, creation, the town, every window
from the menu and back, the phone turned upright, fullscreen left and taken again
(`scripts/dev/journey/phone.ui`, 25 pictures). **Everything after the page's first byte is a
finger's**: a UI script asks for it (`say finger tap` and `where #id`, `say finger type
WORDS`, `say finger stick X Y SECS`, `say page keyboard N`; `scripts/web-run.mjs` has the
list) and the driver plays the browser's own touch events and keyboard, so that a widget no
finger reaches stops the run. The driver looks at what lies on top where the finger lands: the
run fails when that is the page's and not the game's, and when the form's button wants a
second tap. `web-run.mjs --hand` takes the same lines from its standard input, for a fight.

What it found, beside the bar (3.7) and the keyboard (3.6), and what stands now:

- **"Create account" took two taps**, and with the browser's bars up "Log in" was out of
  sight and four taps did nothing: whatever took the focus was scrolled to the form's middle,
  the button too, from under the finger that was pressing it. Only a field is scrolled now;
  and on a low frame the form is two columns with the button beside "Show the password", so
  that both kinds of login are whole in 280 pixels. The wordmark stands beside it.
- **A tip stayed after the finger had gone**, over the neighbours of what was tapped, and
  **the buttons were three to five millimetres high**: CLIENT.md 3, "Under fingers", and the
  menu's two columns (CLIENT.md 4.5). The settings were drawn at scale 2 of 3, because they
  asked for 404 dots of height and needed 300.
- **Words for a keyboard**: "you aim with the mouse", "Your keys change with the style",
  "Mouse speed", the key caps "bar bar bar bar" and an empty one on the gear's Inventory
  button (CLIENT.md 4.3).
- **In Classic, a phone's own style, a tap at a far enemy walked** to the ground behind it,
  and a tap over a slow frame did nothing: MODES.md 5.6.

Not seen by an emulation, and tried on no real phone: the camera's hole, a real keyboard's
height, an iPhone.

### 3.9 The page as somebody new played it (2026-12-25)

Somebody who had never seen the game played this page, at a desk and then on a phone's frame with
fingers alone (the campaign's `PLAY-C.md`). What of it was the page's or the phone's frame, and
what stands now:

- **Two boxes over each other on the way in.** The client told the page "Loading the game..."
  while the zone's map came, and the page's line lay over the canvas's own "Entering the Town..."
  and its Cancel. The page says it only when no screen of the client's does (a travel between
  zones, a link straight into one).
- **The form was empty on a second visit**, though the browser's `gamengine.settings` held the
  account's name. The client says it once, with the first asking for the form
  (`gmStatus("account", NAME)`), and the page fills it in with the cursor in the password, as the
  native login does. *New account* empties a name that was filled in and *Log in* brings it back.
- **A second window** is told what is so, and can take the character over: CLIENT.md 4.2.
- **A refusal lay under the button.** In the low form the line had a row of its own between the
  fields and the button, which moved from the right column to the left to make room, and with a
  keyboard over the page the row had no height (`min-height: 0` in a grid that may not grow), so
  the red words were half behind it. The line takes the last line's place under the button, which
  stays where the finger pressed it; every row is as high as what is in it; and the words are
  scrolled into what the keyboard leaves.
- **"Walk around offline" was a trap**: one of three buttons on the first page, the one that asked
  for nothing, and it led into a bare test room with no way back. It is on the page only where the
  page cannot play the game (no game server set up, a browser without WebTransport), and the menu
  of the offline walk has **Back to the title**. A link with `?offline=1` works as ever.
- **Upright, the page did not say what game it is**: the wordmark and the pitch were left out of
  every narrow frame. They stand over the window where the frame is 600 pixels high or more,
  which is how a link sent to a phone is opened.
- **The browser's "Save password?"** opens over the picture's top right corner a second or two after
  the login, which is the stage's card in the game, and stays there through every click and key
  until it is answered (Chromium 150, a real window; the page can neither close it nor know of it).
  At the characters the pointer is free to answer it; who pressed Play first had the pointer taken by
  the game and could not. So the form says whether the browser is about to ask (Chromium, a
  password typed and not filled in by itself: `gmLogin.asks`), and the game then leaves the pointer
  free on that one entry: the first click on the picture takes it, as after an Escape, and the lesson
  for a free pointer ("Click once, then move the mouse to look around.") says so to a newcomer.
- **On a small tablet** (1024 by 768 at 2) the screens before the game were drawn at the ratio's 2, their
  small print 9 CSS pixels high over a frame half empty. They are drawn one larger where every panel
  of theirs fits at it (`ui::front_scale`: 640 by 360 dots), which is a tablet's frame and no phone's.
- On the phone's frame: MODES.md 5.6 (Menu and Sit), LOOK.md 3.7 (a few names), CLIENT.md 4.3
  (what a thing does, when it is pressed).

## 4. The model cache without a filesystem

**What a phone fetches and holds** (MODELS.md 5.2, 2026-10-15): the WebGPU build reads the
adapter's `texture-compression-bc` and `texture-compression-etc2` features and the WebGL2
build its extensions; a phone, which has ETC2 and not BC, fetches each model's ETC2 variant
(the same bytes as the BC1 file, near enough) and holds it compressed, 0.7 MB for a 1024²
atlas with its mips, where it held 5.3 MB of RGBA8 (4 MB without the largest level) before.
The store's entries are judged by `stands_for`: a BC1 file always stands for its id, a
variant when its header names the id.

MODELS.md 8 holds, with the Cache API in place of the directory
(`crates/gm-client/src/web/store.rs`; the state machine above it, `cache.rs`, is shared with
the native client):

- A model is stored as a `Response` under `https://gm-cache.invalid/<hex id>/<bytes>` in the
  cache `gm-models-v1` of the page's origin. The size is in the key because enumerating a
  cache yields requests, not responses: the index (`id`, bytes, last use) is rebuilt at start
  from the keys alone.
- **The cap is ours, not the browser's**: `cache-mb` (default 128 in the browser, clamped to
  16 MiB – 2 GiB). Room is made
  before a write, least recently used first, the own avatar last; the size is reserved before
  the write so that four concurrent loads cannot each find room for one file. "Last use" is a
  counter in memory: within a session the order is exact, across sessions everything found at
  start is equally old.
- An entry being written is not evicted from under its write, and a write whose entry left
  the index meanwhile (a takedown) is deleted whatever the index says: nothing sits in the
  cache uncounted.
- **One tab.** Each tab keeps its own index over the origin's cache, so two tabs of one
  browser can together hold twice the cap. Not handled (a Web Lock and a re-enumeration
  before evicting would); listed in 10.
- If the browser refuses the cache or a write (quota, a private window), the session runs
  with models in memory only and says so once. If the browser evicted an entry behind the
  index's back, the read misses, the entry is forgotten and the model is fetched again.
- The hash is checked before parsing, on every read from the cache and every download; a
  revoked model is deleted and never stored again in the session.
- Downloads are `ModelGet` on hub streams (2.1), at most four in flight, with the native
  back-off and a 120 s limit each. Parsing (inflate, the strict reader) runs on the main
  thread, **at most one model per frame**.
- The GPU cap (`vram-mb`) is unchanged.

### 4.1 The world's tiles (2026-12-24)

The faces of a map wear tiles (CONTENT.md 15), and a browser gets them from the site,
`assets/built/content/world/`, behind the frames (`gm-client` `art.rs`, `web/art_store.rs`):

- **Before a map is built** only the pack's index is fetched (`world.gmw`, 5.5 KB, once a
  session): which of the map's textures are tiles, and each one's average colour. The
  first frame is drawn in those colours and waits for no tile.
- **Then the map's files are streamed**, four in flight: every tile's base chain
  (`<name>.gmt`, 256 a side, 43,696 bytes) and after all of those, where the device draws
  it, the level above (`<name>.hi.gmt`, 512 a side, 131,080 bytes). The format is the
  GPU's: BC1 where it has BC, ETC2 where it has ETC2 and no BC (`.etc.` files), BC1
  decoded on the CPU where it has neither or is a CPU. A file's address carries the start
  of its hash (`?v=`), so a browser's own HTTP cache never answers with an older file.
- **Each file is held to the SHA-256 the index gives it**, whether it came from the site
  or from the store, before it is read. One that fails is left out: its faces keep their
  colour and the log says which.
- **A file goes on the GPU the frame after it comes and is kept nowhere else.** While the
  level above the base chain is on its way the array is looked at from its second level,
  a whole 256 array; when every tile of the map has its first level the view moves to it.
  So a surface is never sharp in the distance and flat at the feet.
- **The store** is the Cache API's `gm-art-v1`, beside the models' `gm-models-v1`: a file
  under `https://gm-cache.invalid/art/<file>/<sha256>`. A second visit reads every tile
  from it and fetches none. There is no cap to keep (the whole pack in both formats is
  11.5 MB; `[art] max_store_bytes_*` are 24 and 64 MiB); once a session the entries that
  are no file of this pack are removed. A browser that refuses the cache or a write costs
  the next visit a fetch and nothing else. Offline pages have this store too (the models'
  needs a hub).
- **The tier**: a phone or a tablet (the page's coarse pointer) is never sent the level
  above, whatever the settings say, because that is what its art budget is counted on
  (CONTENT.md 4); a CPU adapter is not either unless the player asks ("the world's
  detail: high"); "low" keeps anything to the base chain. The page's `texture-tier` forces
  it for the gates.
- **What an interface shows** is `art::progress()`: files and bytes the map in front
  asked for and those that are here. The report line carries them (`art_wanted`,
  `art_here`, `art_hi`, `art_wanted_bytes`, `art_here_bytes`, and `art_net_bytes`, this
  session's bytes of tiles over the network), and `scripts/check-web.sh` holds them: all
  of a map's files come; the phone page gets none of the level above; a second visit to
  the town with the same profile fetches nothing and its first frame is inside the
  budget.

Run in headless Chromium (2026-12-24, `scripts/web-run.mjs`, the town's offline walk; the
machine was at a load of 320 to 370 with fourteen other builds, so the times are of that
hour and the bytes and counts are what to read):

| | Files | Bytes | Over the network | First frame |
|---|---|---|---|---|
| WebGL2 on the software GPU, first visit (256, decoded) | 22 | 961,312 | 917,616 by the report at 20 s (21 files), the rest after | 3,402 ms |
| the same, second visit, the same profile | 22 | 961,312 | 0 | 2,268 ms |
| WebGPU on the iGPU, a desktop (512, BC1) | 44, 22 of them the level above | 3,845,072 | 3,845,072 | 2,932 ms |
| WebGPU on the iGPU, as a phone (`--mobile`: 256, BC1) | 22, none of the level above | 961,312 | 961,312 | 3,618 ms |

Before this section the page fetched the 22 base chains one after another before the map
was built, and nothing was drawn until the last had come; now the first frame waits for
5.5 KB. A page served without the tiles' files draws the town whole in its average
colours and lightmaps, and says in the log which files did not come.

### 4.2 The music's bank (2026-12-25, MUSIC.md 15)

The music's bank (`assets/music/music.gmb`, 1,950,828 bytes) and its streams
(`assets/built/music/<name>.gms`: eleven, 9,545 bytes, since 2026-12-26; nine, 6,885,
until then) are fetched once, by every client, **behind a
first session's files**: not before the event loop with the map and the content, but on the
first frame in a zone after the person's gesture has made the sound's context (5 of
SOUND.md), when the map, its tiles' first frames and the content are in; never while "No
music" is ticked. On the front screens a browser asks only its own cache for them (a
cache-only request, `only-if-cached`, that never goes to the network: decided 2026-12-25 on
review RA4's S4), so the title's piece plays on every visit after the first and a first
visit's front screens are silent. They are fetched under the build's stamp (5), and a fetch
that fails is asked again after 2, 4, 8, 16 and 32 s (a file the site does not have, a 404,
is not). The music is silent until they have come, and then the place's piece begins at its
first tick. They become the browser's own audio buffers (the bank's 975,189 samples as `f32`,
3,900,756 bytes). The 1,950,828 bytes fetched are let go, and so, once the buffers are made,
are the bank's 16-bit samples (1,950,378 bytes; since 2026-12-25, package M3: until then they
stayed in the wasm's memory beside the buffers): the ledger that takes voices reads only
what was measured of each note when the bank was read (its rate, length, loop and levels:
MUSIC.md 6.3), and `Bank::let_go_samples` keeps that. The transport's brotli is what packs
them. `scripts/build-web.sh`
copies them to the site; a site that does not have them plays without music and says so
once in the log (`music: none`).

### 4.3 The recorded sounds (2027-01-02, SOUND.md 2.3)

The abilities' recorded sounds (`assets/samples/samples.gsb`, 1,951,590 bytes) are fetched as
the music's bank is (4.2): under the build's stamp, once the person's gesture has made the
sound's context, from the browser's own cache on the front screens and from the site only from
the first frame in a zone, asked again after 2, 4 and 8 s; whether or not "No music" is ticked.
The browser decodes them (`decodeAudioData`) into its own audio buffers, 36,714,240 bytes of
`f32` at 48,000 Hz, outside the wasm's memory; the bytes fetched are let go then. Until they are
there, and on a site without them, the patches play.

## 5. The page

`index.html` holds a stage with a canvas (`role="application"`, labelled with the game's
name), the title and the login (two tabs, Log in and New account, which asks for the
password a second time), a status line and a fullscreen control; fullscreen takes the stage,
so the form and the status line are there when the client asks for them. A page may be
zoomed by its reader: `user-scalable=no` is gone (2026-12-24), and a finger on the canvas is
still the game's (`touch-action: none`, 3.5). `boot.js` picks the build (3.2), reads `config.json` and the query
string, leaves the options in `globalThis.gmOptions` and imports the build; the client
reports to the page through `globalThis.gmStatus(kind, text)` (`status`, `error`, `ended`,
`stats`, `done`, since Phase 10 `login`, `login-wait`, `screen` and `say`, and since 3.6 `field` and
`no-field`, the text field of the canvas that has the keys, and since 3.7 `fullscreen`); and what the client leaves for
the page (`globalThis.gmFields`) and the page for the client (`gmLogin`, `gmTyped`, and since
2026-12-26 `gmLayout`: the 26 letters printed on the places `KeyA` to `KeyZ`, MODES.md 13).

**The page is the title and the login of the game, the same picture in HTML** (mockup 01,
2026-12-24): the wordmark and the pitch on the left over the shaded scene, the window on
the right. What it takes from the game's own data, by `gm-tools web --out target/web/assets`
in `scripts/build-web.sh`:

- **Its colours** are `assets/content/ui/palette.toml`'s, written once as CSS variables in
  the page's `:root`; a test of gm-tools holds each to the palette and the page to no other
  colour.
- **Its two faces** are the game's (`skin.toml`'s `text` and `display`), cut to the
  characters those faces are rasterised for in the atlas (`content::charset`: 308 for the
  text face, 70 for the wordmark's) and written as `assets/fonts/gm-text.ttf` and
  `gm-title.ttf`. The subsetter is gm-tools' own (`web.rs`, no tool to install): the wanted
  glyphs and the parts of composite ones, renumbered, a `cmap` of its own, the `name` and
  `OS/2` tables whole (who made the face and under which licence travels with it), no
  hinting programs and none of `GPOS`, `GSUB`, `hdmx` (the atlas neither hints nor kerns, so
  the page's text is set as the canvas's). A letter outside the set has no glyph and falls to
  the browser's sans-serif. Sizes in 9.
- **Its words** are the words table's: `assets/page.en.json` holds the sections `ui.login`,
  `ui.login_error` and `ui.web` and `game.name` by key; an element says its key
  (`data-w="ui.login.account"`), `boot.js` fills it before anything is shown (`T(key)` for
  what it says itself), and an element whose key the table lacks stays hidden, so a line
  the native login gains is the page's with no list to keep. One sentence is written in
  `boot.js`, for the JSON that did not come; a test of gm-tools holds it, every key the
  page names and the absence of any other sentence.
- **Its ids** are the native login's (CLIENT.md 4.1): `login.tab.log_in`,
  `login.tab.new_account`, `login.account`, `login.password`, `login.password_again`,
  `login.show_password`, `login.submit`, and `login.offline` for the walk without a server
  (2026-12-25: hidden wherever the page can play the game; the walk's menu leads back to the
  form, `gmStatus("title")`, and the walk, before the title scene's gate as natively, says what
  it is: CLIENT.md 2).
  `scripts/web-run.mjs --login` fills the form by them.

**What went wrong is said in the table's words**, on a paper card, and is of two kinds
(2026-12-24). `gmStatus("ended", ...)` carries a sentence of the table and the page shows it as
it comes: the zone's own when it refused the character or put it out, "This page is out of
date. Reload it to play.", `ui.web.disconnected` for a line that was lost. `gmStatus("error",
...)` carries a reason of the machine's (a file's name, a device, a panic's place), and the page
picks the sentence: `ui.web.no_draw` when neither build can draw, `ui.web.download_failed`
before the client's first frame and `ui.web.stopped` after it. Both go to the console as
`GM-ERROR ...`, where the gates read them. (Until then there was `error` alone, and the page
knew an old client and a lost line by patterns in the machine's words.) What the client waits
for (a map, a zone) it says in the table's words too: "Loading the game...", until it says
nothing. The form checks what it can by itself in the native login's sentences (no
name, a short password, two passwords that differ): the browser's own bubbles are off
(`novalidate`). The line under the fields is the game server's last refusal, as the client
worded it.

**The fullscreen control keeps off the game's corner hint** (2026-12-24: it stood on it,
bottom right). With a mouse it is a button in the corner of
the title, and goes with the form: in the game the Esc menu has Fullscreen (3.7), and every
edge of the frame is the HUD's. Under a finger it is the strip beside the picture until
fullscreen is on (3.7). A refusal of the browser's ("This browser refused fullscreen.")
goes by itself after five seconds.

**The form is the client's login screen** (CLIENT.md 4.1), so that the browser can fill and
remember what goes into it. The client starts at once, behind the form, and says when it
wants it: `login` shows the form with the text as its notice (the hub's last refusal, in
words); `login-wait` switches it off while the hub is asked; `screen` hides it, because the
canvas has a screen of its own (the characters, a new character, the game); `account` says, once,
whose name to fill in (3.9); and `title` is the offline walk's way back to the form. On submit the
page leaves `{ user, password, register }` in `globalThis.gmLogin` and empties its password
field; the client takes the object on its next frame and deletes it. A client that died
takes no login: the form goes with the error. Everything after the login is drawn on the
canvas. The page asks before it is left (`beforeunload`) only while something is played:
not at the login form, and not in a scripted run. `say` carries a UI script's word to whoever drives the
browser (`GM-SAY ...` on the console, CLIENT.md 9).

A link may set what a visitor *sees* and nothing that acts for them: `third-person` (offline only since 2026-10-07: in a zone the mode is the camera, MODES.md 2),
`map` (the offline map) and `gl` (force the WebGL2 build). **Only on a
site whose `config.json` says `"dev": true`** a link may also carry the rest of the native
flags: `connect=https://host:port&cert=<hex>` (a zone directly, without a hub), a login
(`user`, `password`, `character`, `register`, `zone`), `name`, `build`, `team`, `seconds`, `report`
(a line of statistics a second), `walk-seconds` (offline: the run ends after so many seconds
of the body's walk, a frame counting for an eighth of one at most; 8, step 4d), `script=fight` (a scripted player: it walks at the nearest
enemy and attacks, side-stepping a wall it stands against, twice as long each time a step led
back to it: until 2026-12-26 it went to and fro behind its own base's wall, 1 night in 60), `travel-to` / `travel-after`, `cache-mb`, `vram-mb`, and `ui-script` (the
text of a script that clicks through the screens, CLIENT.md 9). On a real site a
link with `connect` would walk a visitor's client into a stranger's zone, one with `script`
or `travel-to` would play their character for them once they log in, one with `cache-mb`
would resize their cache. With neither a connection nor a login the client plays offline on
`map`, as native does. A map's name, from a link or from a zone's `Welcome`, is letters,
digits, `_` and `-` only on every platform: it becomes a URL here and a file name natively.

The password is sent to the hub over the WebTransport session (TLS 1.3). The page's form
field is emptied on submit and the client deletes the password from `gmLogin` (or, on a
development site, from the options object) as it reads it and clears its own copy once the
hub has answered; the session id lives in memory only, so a reload logs in again. The
client's settings (CLIENT.md 8) are one `localStorage` entry, `gamengine.settings`: the last
email and character, the mouse, the size of text; never a password.

**A new build reaches every browser** (2026-10-06): `scripts/build-web.sh` writes the
build's stamp (twelve hex digits of the wasm's, the glue's, the loader's, the page's, the
words', the faces', and since 2026-12-25 the content's manifest and atlas's and the music's
bank and streams' hash) on the page's `<script src="boot.js?v=...">` and on its two faces'
URLs, and `boot.js` carries it to the module it imports, to the wasm it hands `init`
(`module_or_path`) and to the words it fetches, and leaves it in `globalThis.gmStamp` for the
files the client fetches itself under it (`web::stamped`): the content's `manifest.gmc` and
`ui.gma` (a cached manifest of another format is refused, and a fight is drawn without an
effect: review of pull request 237) and the music's bank and streams (review RA4's S6).
Those that carry a hash of their own keep it instead (the zone's map, the tiles, the props). A browser revalidates the page itself
on every visit; the files under it are cached by heuristics (a file not changed in three
days is kept for hours) and would otherwise be an old client against a new zone, which is
`Reject("This page is out of date. Reload it to play.")` and a ticket spent for nothing
(the character is "still in a zone" for the hub's transit sweep, a minute). Only the stamp
is required of the server; the play stack's servers (`scripts/dev/play.sh web`) also send
`Cache-Control: no-cache`, so that a `build-web.sh` without a changed stamp is seen too.
The zone's map is fetched as `assets/maps/NAME.bsp?v=<the hash the zone told>` (and the
`.lit` the same): a browser that cached last build's map under the plain name — the
director met it on 2026-10-06, the town rebuilt with its trainer and dummy, "this site's
copy of the zone's map is another build" from the LAN — has nothing under the stamped one.
The page's first map (the title scene behind the login, CLIENT.md 2; the `map` link option,
offline) has no hash and is fetched plain. Should its two files be of two builds, or one not
be read, both are asked for once more under a name nothing has cached (2026-12-24: the title
scene changes with the art, and a `.lit` of another build stopped the page).

## 6. Security notes

- The page's origin, the hub and the zones may be three different hosts. WebTransport has no
  CORS; the `Origin` check of 2.1 is the server's only word on who may embed a client.
- Everything a zone or the hub receives from a browser is what it receives from a native
  client, and is trusted exactly as little. Rate limits are per IP and per session as before.
- `serverCertificateHashes` pins exactly one certificate; a zone address or hash arriving in a
  ticket comes from the hub over an authenticated session.
- A zone can send a client anywhere with a `TravelTicket`; that was so before. The zone a
  client is in is one the hub gave it a ticket for, which is why `connect=` is a development
  option (5).
- The `.wasm` is public, as the native client's source is (PLAN.md 8).

## 7. Tests and tools without a browser

- `gm_net::link` tests: a WebTransport session carries framed messages and datagrams both
  ways; a wrong certificate hash is refused.
- `crates/gm-server/tests/loopback.rs`: a QUIC bot and a WebTransport bot in one zone over
  real UDP, both with their snapshots and each seeing the other.
- `crates/gm-server/tests/handoff.rs`: after the native round trip, a WebTransport session to
  the hub's web listener registers, creates a character, gets a ticket that names the zone's
  web listener (and one without for a zone that has none) and plays in the zone through it.
- `gm-bot --web URL [--web-cert HEX]` is the same bot on a zone's web listener.

## 8. Acceptance (PLAN.md 11.8 Phase 8)

`scripts/check-web.sh`:

1. Greps the code the browser build compiles for the std clock (3.3).
2. Builds both `.wasm` and gates their sizes (9).
3. Runs the transport tests of 7.
4. `--browser`: an arena zone with `--web-listen`, 15 native duelist bots, and headless
   Chromium (`scripts/web-run.mjs`: the DevTools protocol over Node's own WebSocket, no npm)
   running the page with `script=fight` for 40 s, once per build. Passes when the build drew
   through the API it is for, the zone saw a WebTransport session, the client counted at
   least 55 snapshots a second, had no more unexplained corrections than the netcode budget
   allows, dealt and took damage (the zone's "session at leave" line; with neither, the gate says
   MET NOBODY and where the fighter stood), stayed inside `[net]`
   in both directions as the zone's QUIC statistics count UDP bytes, inside the memory and
   first-frame budgets, and held the frame rate. `--software` runs Chromium on SwiftShader
   (what CI has) and reports the frame rate without gating it. (Chrome 159 gives WebGL2 on
   SwiftShader only when asked: `--enable-unsafe-swiftshader`, passed by `web-run.mjs` since
   2026-12-23. A player's Chrome 159 without a usable GPU has no WebGL2, and the page tells
   them so.)
4d. `--browser` also opens the country's Gateway offline on each build (WORLD.md 8, "The
   land in a browser"; review RV7, finding 8: nothing held that path) and runs the body 100 m
   north: it passes when the build drew through its API, the first frame with the land under
   the body came within `max_first_frame_ms` (measured 703 and 806 ms on the integrated GPU,
   758 and 806 on SwiftShader, 2026-12-27), no tile was left out of the world, no land's file
   failed to come and the run ended where it was sent. About 35 s for both builds;
   `LAND_ONLY=1` runs these pages alone. The site must carry `country` (`build-web.sh` does).
   *2027-01-01:* the run is 16 s of the body's time (`walk-seconds=16`), not of the wall's. The
   client makes at most eight ticks a frame, an eighth of a second (PROTOCOL.md 7.1), so under 8
   frames a second a body covers 40 units a frame and no more: at the 4.1 fps of GitHub's
   software GPU 16 s of the wall are 8 s of walk, and the run, which takes 10, ended 633 units
   short with nothing in its way (main c6c8e70d; the night before, at 5.0 fps, it just arrived).
   The walk's seconds count each frame for its own time and for an eighth of a second at most:
   from 8 fps up they are the wall's, and a body that is held, falls, or walks slower than its
   ticks is as short of the line as before. Shown on SwiftShader: at 2 to 5 fps the body
   arrives and the step is green; with a wall before the body (started 628 units to the west) it
   is red on both builds. A page too slow to walk its 16 s in the 100 s it has is red with a line
   that says so (0.8 fps: 9 s), and one that stops drawing is ended by `web-run.mjs`. Rejected: a
   lower line (it would let a held body pass on a fast machine), and more seconds of the wall
   (the next slower scene outgrows them, 3.5, and a fast machine would forgive a body held for
   as long).
5. `--browser --hub` (needs `GM_TEST_DATABASE_URL`): a hub with a web listener, a town of 48
   bots wearing uploaded avatars and an arena, the browser logging in through the page's
   `config.json` with a 16 MiB cache against 20.0 MB of models (18.3 before the ceiling of
   2026-12-23, which is what section 9 measured). Passes when all 48 models
   were fetched, drawn and none failed, the cache never exceeded its cap, a second visit with
   the same browser profile took at least 20 models from the cache, and a travel to the arena
   ended there on a WebTransport session.

## 9. Budgets and what was measured (`budgets.toml [web]`)

Measured on the development machine (Ryzen 7 4800U, Radeon Vega iGPU, Chromium 150 headless
with `--enable-unsafe-webgpu --enable-features=Vulkan --use-angle=vulkan`, which gives the
page the real GPU; WebGL2 through ANGLE on the same GPU):

| What | Budget | Measured |
|---|---|---|
| `gm-client-webgpu_bg.wasm` | 1 MiB; 2 MiB from Phase 14 (below); **3 MiB from 2026-12-24** (below); **3.25 MiB from 2026-12-27** (below) | 905,937 bytes then; 1,703,993 on 2026-12-24 (CI, with the tiles' stream: 4.1); 3,146,913 on 2026-12-27; 2,941,399 on 2027-01-01 at `opt-level = "z"` (3,527,498 at `"s"`: below) |
| the same, brotli -q 11 | 384 KiB; 768 KiB from Phase 14; **1 MiB from 2026-12-24**; **1.0625 MiB from 2026-12-27** (below) | 298,756 bytes then; 1,053,413 on 2026-12-27; 1,045,506 on 2027-01-01 at `"z"` (1,161,057 at `"s"`) |
| `gm-client-webgl_bg.wasm` | 3.25 MiB; **4 MiB from 2026-12-23** (below); **5 MiB from 2026-12-25** (below); **5.25 MiB from 2026-12-27** (below) | 2,899,339 bytes then; 3,687,651 on 2026-12-24 (CI); 5,245,418 on 2026-12-27; 4,604,086 on 2027-01-01 at `"z"` (5,490,201 at `"s"`) |
| the same, brotli -q 11 | 1 MiB; **1.25 MiB from 2026-12-23**; **1.5 MiB from 2026-12-25**; **1.625 MiB from 2026-12-27** (below) | 871,977 bytes then; 1,585,677 on 2026-12-27; 1,544,053 on 2027-01-01 at `"z"` (1,719,674 at `"s"`) |
| JavaScript: glue + loader + page | 176 KiB; **256 KiB from 2026-12-23** | 111 KB (WebGPU), 166 KB (WebGL2), uncompressed |
| navigation to the first frame, loopback | 3 s | 142–192 ms (WebGPU), 258–292 ms (WebGL2) |
| wasm linear memory, 8v8 arena | 64 MiB | 3.3 MiB (WebGPU), 4.5 MiB (WebGL2) |
| wasm linear memory, the town with 48 avatars | 64 MiB | 8.6–9.3 MiB |
| the browser's cache, 48 avatars (18.3 MB) under a 16 MiB cap | 16,777,216 | 16,715,540 (44 models), read back entry by entry; the client's own count agrees to the byte |
| models from the cache on the next visit | 20 | 32–37 of 48 |
| frame rate, arena with 15 bots | 55 fps | 60.0 (the display's rate; p99 17.6–17.9 ms) |
| frame rate, the town with 48 avatars | 55 fps | 60.0 (p99 18.2–18.6 ms) |
| snapshots per second | 55 | 64 (0 gaps) |
| zone → browser, UDP bytes per second | `[net]` 30,720 | 7,000–8,700 |
| browser → zone, UDP bytes per second | `[net]` 30,720 | 6,600–6,700 |

The browser sends 6.6 KB/s where a native client sends 5.5: HTTP/3 datagram framing and
Chromium's acknowledgement pattern, counted by the zone's QUIC statistics.

The whole first download of the WebGPU build, compressed, was 299 KB of `.wasm`, about
25 KB of JavaScript and HTML, and the arena's 0.4 MB map with its lightmaps (2026-10).
On 2026-12-24 the `.wasm` is 558 KB compressed (1,122,924 for WebGL2), a map is 0.4 to
1.3 MB, and before the first frame the world's art is the pack's index alone, 5.5 KB;
behind it come the tiles the map wears (4.1): 0.96 MB for the town on a phone or a
software GPU, 3.8 MB on a desktop GPU, none of it on a second visit. The stream and its
store added 19,525 bytes to the WebGPU `.wasm` and 20,217 to the WebGL2 one (CI's `sizes`
job against main the same day).

**The megabyte, raised (2026-10-03).** With 39,111 bytes left after Phase 13 and a phase of
screens ahead (LOOK.md), the director allowed the WebGPU build "double or triple, as long
as it runs smoothly on a 100 Mbps connection". The cap is **2 MiB** raw and **768 KiB**
packed: at 100 Mbps the raw file is 0.17 s and the packed one under 0.07 s, under the
map that comes with it, and the WebGL2 build at 2.9 MiB already reaches its first frame in
258–292 ms on loopback. The WebGL2 caps do not move. Every phase still reports what it
added: Phase 14 measured **1,104,519 bytes (374,635 packed)** for WebGPU, +95,054 over
Phase 13 (the atlas and its faces, grids, drags and tooltips, the hotbar, props, the
paperdoll pass, the bundle), and 3,094,152 (946,533 packed) for WebGL2. The page now also
fetches the content bundle (`assets/built/content/`: the manifest and the thinnest atlas
at start, 2 KB and 50 KB, then the atlas of the UI's scale, 124 to 283 KB, once per
scale; a prop of 2–16 KB when first seen), copied by `scripts/build-web.sh`. With the
atlases per density (LOOK.md 2.2 and 11.4) the builds are **1,112,187 bytes (376,460
packed)** and 3,103,848 (948,678); with the fight's effects and protocol v9 (LOOK.md 13)
**1,136,246 (383,589 packed)** and 3,128,065 (956,743); with the fingers and the
canvas's device pixels (3.5, 2026-10-08) **1,249,355 (421,092 packed)**, +12,000 over the
1,237,363 before it, and 3,240,891 (991,920). The page's JavaScript (glue, loader, page)
is 184,786 bytes with the phone's keyboard (3.6), 170,358 before it; `max_js_bytes` 192 KiB.

**The WebGL2 build and the page, raised (2026-12-23).** Main measured 3,464,316 bytes for
WebGL2 (cap then 3,538,944), 1,062,541 packed (1,114,112) and 185,123 of JavaScript
(196,608), and the start phase's screens do not fit in that. The director raised the three
once, to **4 MiB**, **1.25 MiB** and **256 KiB**, with the native client's cap (PLAN.md 2.6);
the WebGPU caps stay (1,471,360 of 2,097,152, 492,324 packed of 786,432). Every client pull
request reports what it adds to both builds. The art a browser streams is not in these
numbers: `budgets.toml [art]`, CONTENT.md 4.

**The browser build made for size: `opt-level = "z"` (2027-01-01, card TB-314).** The
skills pass (pull request 590) put `main` over three of the four lines at `"s"`: on 321584eeb
WebGPU 3,522,809 raw (line 3,407,872) and 1,160,175 packed (1,114,112), WebGL2 5,487,737
raw (5,505,024, 17,287 under) and 1,719,180 packed (1,703,936), so the sizes step failed on
`main` alone. Of the WebGPU build's +159,301 bytes over c6c8e70d, 97% was the pass's own
code (the client's effects module, +107 KB, and effects inlined into the scene step); no
library came or grew. At `"z"` (every crate, stripped as shipped) `main` f4179687d measured
WebGPU 2,940,487 raw / 1,043,690 packed and WebGL2 4,602,537 / 1,543,350, and 19512bbb
2,941,399 / 1,045,506 and 4,604,086 / 1,544,053: all four under their lines, with no line
moved. What it costs, measured in headless Chromium by turns (`"s"`, `"z"`, three times
each, a run under the GPU's lock with the machine's load written beside it; the numbers are
the package's log, kept outside the repository): on the real GPU no frame (the land's three
pages, the arena with 15 bots and a phone's page on a processor slowed four times all hold
60 fps, the mean frame 16.67 ms and vsync-bound, the worst p99 within its own repeats'
spread); where the processor is the limit, the software GPU's WebGL2 land pages, about 5% of
the frame (29.2 to 30.6 ms mean; one view varies 5 to 15% between repeats); the wasm's own
work, about a millisecond of a 16.7 ms frame, is 0.1 to 0.2 ms slower (the tiles' meshing
+9% on the real GPU, 0.80 to 0.87 ms, and +25 to 30% on software, 0.71 to 0.92 ms; the HUD
+13 to 18%, 0.15 to 0.17 ms); the first frame +10% on the
software WebGPU build (777 to 858 ms) and faster on the slowed processor (827 to 696 ms: less
wasm to compile). The real GPU gave headless Chromium no WebGPU adapter on the measuring
machine, so there every page measured the WebGL2 build, and the WebGPU build was measured on
the software GPU only. The builds carry no wasm SIMD, so `"z"` gives up inlining and
unrolling, not vector code. Rejected: moving three lines (the rule of 2026-12-27 moves a
packed line only with nothing cheap left to cut, and this was cheap); a diet of the pass's
code (its two new general sorts and a little text: 2 to 3 KB packed, far short of the 46 KB
over); single crates kept at `"s"` (gm-land alone, or gm-land, gm-core, gm-model and gm-bsp:
neither gave the meshing or the first frame back, because the final crate's level governs
the fat-LTO pass that optimizes all the code again). It is one line to take back.

**The WebGL2 build's raw line, moved by 256 KiB (2026-12-27, the evening).** Main 365225f7
stood at about 5,234,970 of 5,242,880 raw bytes in the WebGL2 build (the merged tree's
measure less the sound's own), 7,900 under the line, after the day's work on the hands and
the blows. The valley's sound (SOUND.md 3.3: the
mill's wheel, the falls, the bell and the stream heard where they are, the one condition of
the starting valley that was wholly missing: +10,446 raw, +4,361 packed) put the run's
merged tree at 5,245,418, 2,538 over. Nothing cheap is left to cut, and the valley's water
and walls are still to come. Josip's architect, under his delegation and by the day's rule
(a raw line crossed by a run's merged tree, with nothing cheap to cut, moves once in that
run by 262,144 bytes), moved the line to **5,505,024** (5.25 MiB). The other three lines
stay: WebGL2 packed 1,640,264 of 1,703,936; WebGPU 3,282,382 of 3,407,872 raw and 1,082,181
of 1,114,112 packed. Rejected: holding the sound back; trimming other code inside a sound
package; a larger raise once.

**The WebGPU build's raw line, moved by 256 KiB (2026-12-27).** The same day the WebGPU
build stood at 3,138,879 of 3,145,728 with the journey on land in the client (stages in
parts, a gate that opens by the journey, a place that says its name, a person who speaks:
what the valley needs before it takes over the start of the game). The far faces of rock
(the land's shader and a relief texture a tile, so that the mountains that close the world
read as rock from afar: +4,916 bytes) put the run's merged tree at 3,146,913, 1,185 over.
Nothing cheap is left to cut, and a fire seen by day and falling water are still to come.
Josip's architect, under his delegation and by the day's rule (a line crossed by a run's
merged tree, with nothing cheap to cut, moves once in that run: a packed line by 131,072
bytes, a raw line by 262,144), moved the raw line to **3,407,872** (3.25 MiB). The WebGPU
packed line stays (1,035,041 of 1,048,576), and both WebGL2 lines (5,110,433 of 5,242,880;
1,593,497 packed of 1,703,936). Rejected: holding the far faces back (the valley is the
zone ordered finished, and its walls were its worst look); a larger raise once.

**The WebGPU build's packed line, moved by 64 KiB (2026-12-27).** Main 0705b5ca measured
1,045,379 packed bytes, 3,197 under the megabyte; the hands that close round what they hold
(MODELS.md 9.2: the fingers' bones, their solver, the measuring of a body's hands) add 8,034
packed and 23,103 raw. The line is **1,114,112** (1.0625 MiB). First tried: a plain list for
the solved hands in place of a hash map, 8,500 raw bytes and 675 packed.

**The WebGL2 build's packed line, moved by 128 KiB (2026-12-27).** Since the raise below the
land came to both browser builds for good (drawn, walked, played online, its waiting said to
the player), and the packed WebGL2 build stood at 1,561,480 of 1,572,864 on main e707df16,
then 1,565,826 with a browser's waiting made honest. The effects drawn by recipes, held back
since 2026-12-25 and counted in that raise at +20,821, measure +18,374 packed today: the
merged tree is 1,585,677, 12,813 over. Nothing cheap is left to cut (the browser diet below
took what no browser player reaches), and the journey on land in the client is still to
come. Josip's architect, under his delegation and by the rule written down that morning (a
packed line crossed by a run's merged tree, with nothing cheap to cut, moves by 131,072 bytes
in that run and no further), moved the line to **1,703,936** (1.625 MiB). The raw WebGL2 line
(5,085,092 of 5,242,880) and both WebGPU lines (3,112,624 of 3,145,728; 1,024,266 packed of
1,048,576) stay. Rejected: holding the recipes back again (the abilities' work is handed
over that day and builds on them); a larger raise once (a line that is far away is no line).

**The WebGL2 build, raised again (2026-12-25).** Main measured 4,050,148 bytes for WebGL2
(1,256,588 packed) on 9f4b85e5: 144,156 and 54,132 under its lines. The music's player
(+51,644, +18,153 packed), the effects' recipes (+65,891, +20,821) and the land drawn in a
browser (+118,981, about +36,000 in a trial build) do not fit in that, and the order of
2026-12-24 asks for every ability's look and sound and for the world in both browser builds.
Josip's architect, under his delegation, raised the two lines to **5 MiB** and **1.5 MiB**
packed, with the native client's cap (PLAN.md 2.6 has what was rejected). The WebGPU build's
lines and the page's stay.

**The WebGPU build, raised (2026-12-24).** A day later the WebGPU caps followed. With the
notices and the HUD the build measured 1,789,960 bytes of 2,097,152, and the inventory, the
character window, the cards, the journey map and the teaching prompts were still to come at
25 to 90 KiB each. The director raised the two once, to **3 MiB** and **1 MiB** packed, rather
than have each screen's builder trade readability for bytes. What a phone downloads is the
packed number; every client pull request still reports what it adds to both builds.

**The browser diet (2026-12-23).** What no browser player can reach left both browser builds;
the native client keeps all of it. Measured on one tree, step by step, bytes of the `.wasm`
after `wasm-opt` (packed: brotli -q 11):

| Step | WebGPU | packed | WebGL2 | packed |
|---|---|---|---|---|
| before | 1,471,991 | 492,404 | 3,464,940 | 1,063,189 |
| the game master's page (GM.md 4), and with it most of the build editor only it opened | −23,090 | −8,431 | −23,035 | −9,519 |
| what was left of that editor: the presets' row | −1,501 | −1,136 | −1,546 | −632 |
| the fitting rooms and the crowd (`--prop`, `--off`, `--worn`, `--sheathed`, `--crowd`) | −8,292 | −2,899 | −8,792 | −2,919 |
| the bench's branches, the window's title line | −2,682 | −1,082 | −2,453 | −224 |
| **after** | **1,436,426** | **478,856** | **3,429,114** | **1,049,895** |

The JavaScript did not change (112,366 and 165,550 bytes of glue). The title line was a string
of statistics made every second, which a browser only ever got as the canvas's `alt`. Not
taken out: the report line (`report=1`), because
`check-web.sh` and the other browser gates read their numbers from it in the build that ships;
the UI script (CLIENT.md 9), for the same reason; and the offline walk, which the page offers.

**The page in the game's faces and words (2026-12-24, section 5).** Measured on the build of
that day:

| What | Bytes | brotli -q 11 |
|---|---|---|
| `assets/fonts/gm-text.ttf` (308 characters, 337 glyphs; the whole face is 457,248) | 21,996 | 11,145 |
| `assets/fonts/gm-title.ttf` (70 characters, 71 glyphs; the whole face is 147,352) | 13,896 | 8,941 |
| `assets/page.en.json` (the page's words) | 3,066 | 891 |
| `boot.js` + `index.html` (in `max_js_bytes`) | 31,919, from 20,789 | |

(The same evening the loader and the page grew to 37,812 for a phone, 3.6 to 3.8: 150,178
bytes of JavaScript with the WebGPU glue and 203,362 with the WebGL2 one.)

Three requests more at start (the JSON before anything is shown, a face each when its first
letter is drawn), 38,958 bytes as they lie. With the glue the JavaScript is 144,285 bytes
(WebGPU) and 197,469 (WebGL2) of the 262,144 allowed. Hinting kept would have cost the text
face its `fpgm`, `prep` and `cvt` and the programs in every glyph; the canvas draws the same
outlines unhinted.

### 9.1 The stages before the first frame (2026-12-24)

The sixth deploy read 36 and 42 seconds on "entering town" in a browser on a CPU adapter,
against 1.5 and 2.2 on a GPU. That was the build before the tiles' stream (4.1), on a
machine at a load of 140 to 420. What it is now, and where it goes:

- On the nightly lane's runner (quiet; Chromium's software GL): **612 ms** from navigation
  to the town's first frame on a first visit (23 files of tiles, 1,005,008 bytes, behind
  it), **283 ms** on the second.
- The client marks the end of each stage (`marks.rs`) and the report line carries them:
  `marks=wasm:..,map:..,content:..,mesh:..,gpu:..,pipelines:..,world_gpu:..,renderer:..,
  scenery:..,window:..,first_frame:..`, milliseconds from navigation; entering a zone adds
  `welcome`, `zone_map`, `zone_mesh`, `zone_world`, `zone_scenery`, `in_zone`.
  `scripts/check-web.sh` prints them beside the town's first frame, which it holds to
  `[web] max_town_first_frame_ms` (2,000) on both visits.

The town's offline walk on the development machine at a load of 160 (two runs each; every
figure several times a quiet machine's; a stage's own time, ms):

| Stage | WebGL2, software GPU | WebGL2, iGPU | WebGPU, iGPU |
|---|---|---|---|
| until the wasm runs | 938, 694 | 1,633, 945 | 860, 2,444 |
| the map and the pack's index | 284, 170 | 189, 175 | 224, 206 |
| the content bundle | 253, 290 | 225, 190 | 295, 186 |
| the map's mesh and lightmaps | 74, 60 | 81, 94 | 73, 54 |
| the adapter and the device | 1,543, 2,001 | 730, 577 | 990, 667 |
| shaders and pipelines | 912, 1,042 | 1,037, 433 | 70, 103 |
| the world on the GPU (the tiles' array in its average colours, the lightmaps) | 66, 101 | 44, 30 | 71, 147 |
| scenery (19 models) | 71, 56 | 38, 25 | 62, 89 |
| the rest of the window | 37, 50 | 60, 26 | 45, 51 |
| the first frame itself | 324, 302 | 314, 259 | 41, 19 |
| **navigation to the first frame** | **4,503, 4,766** | 4,352, 2,757 | 2,732, 3,966 |

What a CPU adapter pays more than a GPU is the browser's own: making the device (1.5 to 2
seconds there against 0.6 to 1) and the first frame through freshly compiled shaders
(0.3 s; WebGPU 0.03). What is the world's (the mesh, the array, the scenery) is under a
quarter of a second on either, and nothing on that path was found to cut: the tiles are
not fetched, decoded or uploaded before the first frame since 4.1, and a CPU adapter is
sent the base chain alone. Without scenery (`no-scenery=1`) the software run is 3,902 and
3,916 ms: about 0.6 s less, of which 0.06 is the stage itself and the rest the first
frame's draw.

## 10. Deliberately absent

- The game master's page and its build editor (since 2026-12-23, 9): a game master uses the
  native client. The fitting rooms, the crowd and the bench, which are flags of a command line.
- On a phone (3.5): the chat line (it is not a field of the toolkit, so the keyboard box of
  3.6 does not reach it; the stall's prices are fields, and type since 3.6); the hotbar
  past eight cells; a second stick for the camera in the gun
  mode (the right drag is the look there, and a tap the shot); the look's sensitivity for
  fingers as a setting of its own (the gain is a number in `touch.rs`); iOS, where
  Safari has no fullscreen on a phone and WebTransport only since 2025 (untried).
- Rotation of pinned certificates without a restart (2.2); one UDP port for both transports.
- Two tabs sharing one cap, and a last-use order that survives a reload (4).
- Threads (`SharedArrayBuffer`, which needs cross-origin isolation headers on every host) and
  therefore off-thread model parsing.
- A layout of a phone's own (3.5, 3.8: the screens are the desktop's, with a finger's reach
  and larger buttons); a list scrolled by dragging its rows (its bar is dragged); the place of
  a phone's camera hole (`viewport-fit=cover` draws under it; untried on a real one since the
  screens were rebuilt); ASTC atlases.
- `unadjustedMovement` under pointer lock (raw mouse input, 3.4).
- Model upload from the browser (still `gm-tools model upload`). (The inventory, the trade
  window and sound, absent in v1, came with Phases 11, 12 and 13: 14, 15, 16.)
- A service worker / offline install; saved logins.
- Safari- and Firefox-specific testing: the gate runs Chromium. The client needs WebTransport
  with datagrams and either WebGPU or WebGL2; a browser without them gets a sentence saying
  what is missing.
- A scripted player that fights well: `script=fight` exists to prove damage flows both ways
  (it lands a handful of hits in 40 s against duelists that block and strafe), not to win.

## 11. Changes to other contracts

- PROTOCOL.md v4: `TravelTicket.web`; section 1 names WebTransport as a second carrier; the
  input-idle kick and the grace after `Reject` and `Kick`.
- HUB.md v1.4: `ZoneHello.web`, `ZoneTicket.web`, `--web-listen` and the certificate flags.
- MODELS.md 8: the browser's cache (4 above).
- PLAN.md 2.1, 11.2: `wtransport` is the server side [CORRECTED]; 2.8 gains the two builds.

## 12. Review log

Google AI Studio answered every request of this session with HTTP 402 ("prepayment credits
are depleted"), so the two reviews were done by independent reviewers of another kind: fresh
agents with no access to the author's reasoning, given the document or the diff and asked for
defects. The director asked for Gemini; it should be run over this document and the diff once
the account has credit again.

### 12.1 Design review (before coding)

Fifteen findings; thirteen accepted, two accepted in part.

| # | Finding | Verdict |
|---|---|---|
| 1 | A hidden tab is never disconnected: keep-alives are answered by the browser's network stack, and reader tasks run without frames, so the client's queue grows without bound | **Accepted.** The zone kicks after 10 s without input (both transports); the client's snapshot queue is bounded, oldest out (2.1, 3.3) |
| 2 | The datagram queue is named `incomingMaxBufferedDatagrams` in Chromium and defaults to one; the draft gave no number | **Accepted.** Both names set, 16 datagrams, 250 ms (2.1) |
| 3 | A pinned hash does not make the page servable by IP: WebTransport needs a secure context | **Accepted.** Stated in 2.2; the "LAN by IP" claim is gone |
| 4 | `downlevel_defaults` cannot be requested on WebGL2; a WebGPU canvas is not sRGB | **Accepted.** WebGL2 limits on the GL backend, an sRGB view format (3.2) |
| 5 | `Reject` and `Kick` can be lost when the close follows at once; the close code never reaches the page | **Accepted.** Finish, then a grace before closing (2.1) |
| 6 | PROTOCOL.md 1's zero unidirectional streams cannot carry HTTP/3; session options unspecified | **Accepted.** Already found by the first test; options in 2.1 |
| 7 | `stop`/`reset` through the deref send raw QUIC codes on WebTransport streams | **Accepted.** Methods of the halves with the mapping (2.1) |
| 8 | web-sys needs an unstable-API flag for WebTransport; no Keyboard binding; `gm-hub-proto` pulls quinn, rand and ed25519 into the wasm | **Accepted.** Own bindings, Keyboard Lock in `boot.js`, target-gated dependencies: the wasm tree has no QUIC, no RNG, no tokio |
| 9 | `std::time::Instant` panics at run time on wasm; after a panic callbacks re-enter a dead module; `NetClient::close` blocks | **Accepted.** `web_time`, a grep gate, a panic hook that tells the page, a non-blocking close |
| 10 | No recovery when the WebGPU build gets no device; the "WebGL" build carried both backends | **Accepted.** Reload once with `?gl=1`; the second build draws through WebGL2 only |
| 11 | A `connect=` link works on the production origin | **Accepted.** Development sites only, and the same for a login in a link (5) |
| 12 | The hub's hash in `config.json` goes stale at every restart | **Accepted.** `--web-info-out`, `no-store` (2.3) |
| 13 | Rebuilding the cache index needs a `match()` per entry | **Accepted.** The size is in the key (4) |
| 14 | Keyboard Lock only in fullscreen with a long-press exit; pointer re-lock needs a gesture; no `unadjustedMovement` | **In part.** Documented (3.4, 10); the client keeps winit's pointer lock |
| 15 | The page cannot measure its UDP bytes | **In part.** The gate reads the zone's QUIC statistics for the session; the page's own counters (payload bytes) are reported beside them |

Checked by the reviewer and found right: drop-oldest in the browser's datagram queue; the
rules of `serverCertificateHashes`; no pooling with pinned certificates and one session per
connection in `wtransport`; the datagram overhead inside 1,200 bytes; clean FINs on streams;
`wgpu` without `wgpu-core` and `naga` on WebGPU; `bitcode` on wasm32; synthetic responses in
the Cache API.

### 12.2 Code review (after coding)

Thirteen findings; eleven accepted and fixed, one accepted as the intended behaviour, one
rejected for now.

| # | Finding | Verdict |
|---|---|---|
| 1 | The idle kick fires on a browser still fetching the zone's map (no input before `Content`, which waits behind the fetch); the kick then waits behind the fetch too | **Fixed.** 60 s for the first input, 10 s after it; a disconnect in the backlog is shown at once (2.1) |
| 2 | A link on a production site could carry `script`, `travel-to`, `seconds`, `cache-mb`: a visitor who then logs in has their character played, moved, or their cache resized | **Fixed.** Links set only what is seen; the rest is for development sites; the cap is clamped (5) |
| 3 | `check-web.sh`: an empty value passed every `check_max`; `--hub` without `--browser` ran nothing and passed; failures inside the hub run were swallowed; the clock grep missed the crates the client links; a renamed test module would "pass" with zero tests; the cache cap was checked against the client's own counter | **Fixed**, each: non-numbers fail, the flag combination is refused, the hub run fails the script, the grep covers the linked crates (and `now_secs` no longer exists on wasm), a test run must run tests, and the cache is read back entry by entry through the DevTools protocol |
| 4 | A `close()` during the connect left the session open (the zone kept the body); several early returns dropped the session without closing it; a stalled `Bye` held the close up | **Fixed.** Every way out closes; `closing` is checked after each step; the `Bye` has half a second |
| 5 | A takedown or an eviction during a cache write left an entry the index did not know: uncounted, and served again next session | **Fixed.** Entries being written are not evicted; a write whose entry is gone is deleted (4) |
| 6 | `Welcome.map` went unvalidated into a URL (and natively into a path) | **Fixed** on both platforms (5) |
| 7 | A travel ticket with an unusable address closed the old connection first (native behaviour changed by the refactor) | **Fixed.** The ticket is followed only if this platform can reach the zone |
| 8 | The password stayed in the page's options object and its form field | **Fixed** (5) |
| 9 | Two tabs can hold twice the cap; the last-use order is lost at a reload, so the first eviction of a session is arbitrary and can take the own avatar before it is pinned | **Rejected for now.** Stated in 4 and 10; the cost is a refetch, never the cap of one tab |
| 10 | No cap on queued reliable messages; no timeout on the handshake, the hub's requests, a map | **Fixed** (2.1) |
| 11 | A timed-out or oversized download was dropped but not cancelled: the hub kept sending | **Fixed.** A reader dropped unfinished cancels its stream |
| 12 | The origin allow-list compared raw strings; a session without `Origin` was refused, so bots could not use a restricted listener | **Fixed** (2.1) |
| 13 | A native client whose event loop stalls for 10 s is now kicked where keep-alives used to carry it | **Accepted as intended**: the rule is the same for every client (2.1, PROTOCOL.md 1) |

Checked by the reviewer and found right: the loader's in-flight count under rationed
decoding; no `RefCell` borrow across an await; the bounded snapshot queue; lengths bounded
before reads; the WebTransport error-code mapping; ghosts exempt from the idle kick; the
grace periods not usable as a slow-loris lever; native `Welcome` and map-load ordering
unchanged; `C` free as a key.

### 12.3 Found by running it

- A WebTransport session never established with the zone's transport parameters: zero
  unidirectional streams (2.1).
- `wasm-opt --all-features` emitted an import encoding browsers do not ship ("invalid import
  kind"); the build names the features Rust's wasm target uses.
- The scripted player landed nothing in three runs of about twenty. It was swinging from 120
  units with weapons that reach 72, and aiming bolts at where a strafing duelist had been.
  With the reach, the bolt's speed and its wind-up taken from the content it lands 2 to 11
  hits in 40 s (ten runs, none without).
- On Chromium's software GPU the WebGL2 build runs at 41 fps, and the zone then sends that
  client 19.6 KB/s instead of 8.4 (still inside `[net]`); the WebGPU build on the same
  software GPU holds 60 fps and 8.3 KB/s. Not investigated further: a client slower than the
  tick rate is a client on a machine without a GPU.

### 12.4 Review by Gemini 3.1 Pro, after the fact (2026-10-03)

The Gemini account had no credit when this phase was written (12.1 and 12.2 are an
independent agent's); with credit back, Gemini 3.1 Pro read this document and the whole
commit, asked for what the earlier reviews missed. 3 findings.

1. High, *evicting a model from the GPU revokes it from the browser's cache for the
   session*: **wrong**. `Loader::remove` (which revokes) is reached only from the cache's
   `refuse`, that is a takedown or a model that does not decode; a GPU eviction removes the
   entry and the slot and leaves the store alone.
2. High, *`refuse` does not await `send.finish()`, so the FIN is never sent*: **wrong**.
   `SendHalf` dereferences to `quinn::SendStream`, whose `finish` is synchronous in quinn
   0.11 (it was a future in 0.10).
3. Low, *the control messages queued before the session was live are not counted in
   `tx_bytes` when they are flushed*: **accepted**, fixed.

Its verdict on the earlier reviews: sound.

## 13. Changes in Phase 10 (the screens, docs/CLIENT.md)

- The page's form is the client's login screen (5): `gmStatus` gained `login`, `login-wait`,
  `screen` and `say`; what is typed travels in `globalThis.gmLogin`. A new account types its
  password twice. Fullscreen takes the stage, so the form is there in fullscreen too.
- A link may no longer set `zone` on a production site; `ui-script` is a development option.
- The browser speaks the players' messages to the hub (HUB.md 3.8) and no longer links the
  codec of the hub's whole protocol: 89 KB less. With the screens the WebGPU build is
  **967,052 bytes (324,017 packed)**, the WebGL2 build **2,956,609 (896,912 packed)**; the
  glue, loader and page are 116 KB and 170 KB. The budgets of 9 are unchanged.
- Losing the pointer lock is the Escape key (3.4). A hub session that closed by itself is
  opened again by the next request. After a map download that was cancelled or failed, the
  next entry fetches the map again (it used to play on the one still loaded).
- The gates serve the page from a directory of their own: `target/web/config.json` is no
  longer rewritten by a test run.
- `scripts/web-run.mjs --login EMAIL --password PW [--register]` fills the form by the
  browser's own input events; the driver ends the browser on every way out.

## 14. Changes in Phase 11 (possessions, docs/ITEMS.md)

- The browser shows the inventory, the storage and a stall (ITEMS.md 6) and asks the hub
  for them in the players' messages (`PlayerRequest::Econ`, HUB.md 3.9): the WebGPU build
  is **1,005,086 bytes (335,607 packed)**, the WebGL2 build **2,993,885 (908,530
  packed)**, 38 KB more than Phase 10. The budgets of 9 are unchanged; the megabyte has
  43,490 bytes left.
- **The WebGL2 build drew no town.** The map was black, with the bodies, the stalls and the
  HUD in place: wgpu's GL backend cannot be told what a texture will be viewed as and
  guesses from its layer count (one layer: a plain texture; six: a cube; a larger multiple
  of six: a cube array), and the town has twelve textures where the arena has seven. The
  client said so in the browser's console and played on, and no gate had looked at the
  town in that build since Phase 8. The world's texture array now never has such a count
  (`render::array_layers`), and the three gates that run a browser (`check-web.sh`,
  `check-screens.sh`, `check-items.sh`) fail when the client logs an error, when the
  browser reports a rendering error of its own (`scripts/web-run.mjs` now listens to the
  browser's log as well as the page's console), and on an uncaught exception.
- **The pointer is asked for by the page itself.** winit asked the browser for the pointer
  and let a refusal (no person's click behind the asking: a page that entered the game by
  itself, an entry that took longer than a click lasts) fall into the console as an
  uncaught rejection, on every such entry. The page now asks (`web::ask_for_pointer`) and
  takes the refusal as the answer it is; the next click on the canvas asks again (3.4).
  The gate through the hub clicks the canvas twenty seconds in and asks the browser who
  holds the pointer (`web-run.mjs --click-canvas`): until now no gate had.

## 15. Changes in Phase 12 (people together, docs/PARTY.md)

- The browser shows the people, the trade window and the tavern (PARTY.md 8) and speaks the
  party's messages of protocol v7. **The build got smaller with three screens more**: the
  control stream's one enum, `Control`, carried the code to write a zone's messages and to
  read a client's own; split into `FromClient` and `FromZone` (PROTOCOL.md 19) the WebGPU
  build lost **62,834 bytes**, and dropping the whole-message `{:?}` formats of the client's
  logging **27,741** more. With the screens in it the WebGPU build is **977,242 bytes
  (332,973 packed)**, 27,844 less than Phase 11's, the WebGL2 build **2,972,499 (906,803
  packed)**. The budgets of 9 are unchanged; the megabyte has **71,334 bytes** left.
- `twiggy top` on a build with `CARGO_PROFILE_WEB_STRIP=false CARGO_PROFILE_WEB_DEBUG=0` is how
  the bytes were found: the one codec was 83 KB of the build.
- A trade window polls the hub once a second through the players' messages (`TradeView`);
  nothing else of this phase touches the page, the transport or the cache.

## 16. Changes in Phase 13 (sound, docs/SOUND.md)

- The browser plays through its own Web Audio nodes (SOUND.md 5): one `AudioContext` made
  by the handler of the first `pointerdown` or `keydown` on the page (the click that takes
  the pointer, 3.4, usually), the twenty patches as `AudioBuffer`s, a pool of 32 gain and
  panner chains, a source node per cue. Nothing of the native mixer is compiled in. Headless
  Chromium gives the context a fake output: it runs after the gate's click, and the gate
  reads the page's `sound:` line out of `GM-DONE` (cues started, the context's state, the
  hash of every patch rendered, which must equal the native build's).
- **Measured**: the WebGPU build is **1,009,465 bytes** (345,287 packed; +32,223 for the
  phase; 977,242 before), the WebGL2 build **3,003,328** (918,847 packed; +30,829). `kira`
  would have cost +62,142 of wasm with no sound made (SOUND.md 1). The budgets of 9 are
  unchanged; the megabyte has **39,111 bytes** left. The web-sys bindings for the audio
  nodes cost mostly in the glue (the WebGPU build's grew 6,267 bytes, to 110,616); what the
  phase added to the wasm is the synthesis, the cue rules and the graph. Two things of it
  were found with `twiggy` and removed: a stable sort to pick the eight nearest cues (≈7.5 KB
  of sort machinery, now a selection) and a second hash map of fed ticks.

## 17. The words beside the wasm (2026-12-24, docs/WORDS.md 5.3)

The client's strings are not in the wasm: `scripts/build-web.sh` writes
`assets/words.en.gmw` (`gm-tools words build`) and counts it into the build's stamp;
`boot.js` fetches it with that stamp while the module loads, leaves the bytes in
`globalThis.gmWords`, and the client installs them before its first frame. A page that cannot
fetch the file does not start the client and says so in its status line; a client that finds
no words, or words of another build, tells the page "This page is out of date. Reload it to
play." and draws nothing. One more request at start; what it weighs and what the two wasm
builds gained is in the pull request and in `budgets.toml`'s notes when a cap is next moved.
