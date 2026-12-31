# The client's screens

Status: v1 (Phase 10), as built. This document is the contract for what a person sees and
touches between starting the client and playing, and while playing when the game itself is
not what they are looking at: the screens, the toolkit they are drawn with, who gets a key
press, the chat line, and the settings. PLAN.md 3.3 (**archetype first, math later**), 2.6
and 2.7 (budgets, gates), 2.8 (one client for the desktop and the browser) and 6 (small
numbers, nothing a scammer can dress up) are binding. When the code and this document
disagree, the document wins. Section 12 records the reviews and what running it found.
The inventory, the storage and a stall (Phase 11) are ITEMS.md 6, and the people, a trade
and the tavern (Phase 12) are PARTY.md 8: more screens of this toolkit, under the rules of
this document.

Until Phase 10 the client was started by a command line that named the account, the
password, the character and the zone, and it ended when its connection did. That is how
gates and bots start it and it stays. What is new is everything a person needs who has none
of that.

## 1. Principles

1. **One client.** The screens are drawn by the client's own renderer with the HUD's
   primitives: no toolkit library, no web view, no second code path for the browser. What a
   browser does better than a canvas (filling in and remembering a password) stays the
   page's (4.1).
2. **The screens drive the same requests the command line did.** A command line that names
   a character is the screens on **autopilot**: the same state machine (`front/`) taking
   the same steps in the same order, with nobody clicking. A gate that enters by command
   line tests what a person clicks through.
3. **The server decides, the screen shows.** A screen never assumes a request worked. Every
   list on a screen is what the hub or the zone last said; every button that changes
   something waits for the answer and shows a refusal in words a person can act on.
4. **Nothing blocks a frame.** A request to the hub is sent behind the frame's back
   (`hub.rs`: `Hub::call` returns a `Pending` answer) and picked up by a later frame; the
   screen says that it is waiting. Leaving a zone does not wait for the goodbye either.
5. **A person can always get out.** Every screen has a way back; a connection that ends
   returns to the screen before it, with the reason, instead of ending the program.
6. **Measured.** The screens have a size budget on both targets and a frame cost (10).

## 2. Starting

The client talks to one hub. Where it is comes from the command line (`--hub ADDR
--hub-cert FILE`), else from the person's settings (8), else from what the build ships
beside the program (`client.toml`, the settings' format: `hub` and `hub_cert`), else, in a
browser, from the page's `config.json` (WEB.md 5).

| Started with | It does |
|---|---|
| a hub (from any of the above) and nothing else | shows the login screen (4.1) |
| a hub, a user and a password, no character | logs in by itself, then shows the characters (4.2): from there a person chooses |
| a hub, a user, a password and a character | **autopilot**: logs in (registers with `--register`), creates the character if it is new and a build is named, enters the zone named (or the default, 7), plays; a refusal anywhere ends the program with the reason, as before |
| `--connect ADDR` | joins that zone directly, as before; ends when the connection ends |
| a zone that runs on a land (the native client, 2026-12-25; docs/WORLD.md 8) | nothing is asked of whoever starts the client: the zone's welcome names its land and gives the land's hash, the client finds a directory of that name under `--lands-dir DIR` (by default `target/land` beside the build), as it finds a map's file under `--maps-dir`, holds the land whole and plays on it as on a map: the own body predicted on the land's collider, the other bodies, the fight's effects and cues, the HUD; a banner and the corner's line say the land's zone the body stands in (4.7). A land of that name with another hash is another build of it: a person is taken back to the characters and reads the old copy's sentence, a run nobody sits at ends, and the log names both hashes |
| `--land DIR` (the native client; docs/WORLD.md 8, BUILDING.md "Land") | walks a land's directory offline in place of a map: it means `--offline` (and is refused together with `--connect` or `--hub`: a zone's land is found by its name), `--start X,Y,Z,YAW` is the body's origin and without it the body stands at the land's first spawn; everything an offline run has works on it (the three styles' cameras, UI scripts, `--headless`, `--screenshot`, `--bench`, `--report`, which also says the body's place a second: `at=X,Y,Z speed=N on_ground=1`); `--land-far UNITS`, `--land-cell PIXELS` and `--land-trees MODEL,CROWN[,HEIGHTS]` are for measuring; a land's pieces, water and trees are drawn (WORLD.md 8), `--no-scenery` leaves the trees out with the props; headless, the body falls from its start until it stands |
| `--offline`, or a scripted run (`--bench`, `--seconds`, `--script`, `--replay`, `--crowd`, `--start`) | walks the map offline, or does what the script says, as before: such a run does not read the person's settings at all (they would send it to a login screen, and a ticked "fullscreen" would change what a benchmark measures) unless it names a file with `--settings` |
| no hub to talk to, started by a person | a screen that says so (none named; or the one named cannot be found, or its certificate cannot be read), names the settings file a hub goes into, and offers **Walk around offline** and **Quit**. No other first page offers the walk (2026-12-25: a page that had a hub did, and a visitor stood in a dark room without a word). The walk says what it is for as long as it lasts, where a lesson stands in the game (`ui.offline.walk`, `notice::walk`), and its menu has **Back to the title** (`menu.title`); a run of a command line's or a script's has neither |

The window opens at once in every case, and what is behind the screens while no zone is
played is the **backdrop** (`app/backdrop.rs`, 2026-12-24). A person's screens (the login, or
the one that says there is no hub) stand in front of the **title scene**, `title.bsp`: the
road at dusk outside the Yard's gate (BUILDING.md, "The title scene"). It is seen through the
cameras the map names, and each screen says which (`front::Screen::view`): the login
`gm_camera title`, a walk up the road and back, 40 s each way, eased at both ends; the
characters, a new body and the way in `creation`, the styles `creation_style` and the name
`creation_name`: these stand still and look at `gm_stage creation`, each so that the stage is
under the body its screen draws. From one to the other the eye travels in 1.8 s. The map's fires burn;
no body of the world is drawn (the selector's is the paperdoll's pass, 4.2). When a zone is
left the scene is loaded again. A run that names a map (`--map`, the page's `map`) has that
map behind its screens, and a measured one (`--bench`, `--seconds` and the others of the
table) the test room, as before; a map without cameras turns about its start, 4° a second.

A client started from somewhere else than its build's directory (a menu entry, a file
manager) finds what the build ships (`assets/maps`, the palette, `client.toml`) beside the
program: the working directory first, then the program's own directory and the two above
it (`install_root`). A person's run writes its log to `client.log` beside the settings, for
when there is no terminal to read it in. On the PS4 (2.2) what the build ships is in the
folder the program was put in for the port's loader (`/data/gm-port/client`), else in the
package (`/app0`).

### 2.1 The frame (2026-10-15)

The client is `crates/gm-client/src/app/`, one file a concern, and a frame is a sequence
of named steps, each a function a reader can hold whole (CONTRIBUTING.md: clippy's
hundred lines are the ceiling; a step that is longer says why). Until 2026-10-15 it was
one `app.rs` of 7,116 lines whose `frame` was 941 lines and `online_frame` 1,387, and
`App` had 96 fields.

| File | What it holds |
|---|---|
| `mod.rs` | `App` and its parts by concern (`View`, `Offline`, `Scene`, `World`, `Screens`, `Pointer`, `Session`, `Clock`, `Prefs`; `Web` in a browser), the constants, the winit handler |
| `console.rs` | the PS4's loop and window in winit's place (2.2) |
| `start.rs` | `run` (the settings, the hub, what the client starts with, the run's end) and `run_web` (the page's options) |
| `frame.rs` | `frame`: what arrived, the pointer, the look, the scene, the surface acquired, the scene staged, the HUD, the screens (`Actions`), the present, the clock, the title, the run's end |
| `doll.rs` | the bodies drawn into a screen (`Doll`, LOOK.md 5): their camera, their turn and their sway (`DollSpin`), what the selector's and the equipment window's hold and wear |
| `online.rs` | the zone connection: its events (a handler a message), the travel ticket, the prediction (`Predicted`), where the frame is seen from (`Seen`), the others in sight, what is heard, the stalls, the own stance, launches, marks and view |
| `view.rs` | the offline `Sim`, the re-aim, the facings, the script's fight (the third person's eye is `src/camera.rs`, MODES.md 14) |
| `input.rs` | the keys, the mouse, the fingers, the RPG mode's picks; which key is what it asks the action map (`keys.rs`, 6.1) |
| `hud_view/` | the HUD of a frame, a function a part (COMPANIONS.md 6, LOOK.md 3) |
| `sheet_view.rs` | my character's window in the app (4.5.1): what it is shown of the zone's body, its keys, and the asks of a change of build sent to the zone |
| `looks.rs` | what a body holds and wears, as slots of the renderer (LOOK.md 6) |
| `window.rs` | the surface, the renderer, the fitting rooms, the pointer grab, the map switch, and natively the switch to a land and back to a map (`switch_land`, WORLD.md 8) |
| `screens.rs` | opening and acting on the screens, the settings kept, the UI script, the page (a browser) |
| `report.rs` | the `--report` line |

A step re-borrows the connection it needs (`self.online.as_mut()`); nothing is held across
a call. The screens are drawn with the renderer and the toolkit's memory taken out of
`App` and put back after, so the screens' functions can ask the client what they need.
The refactor changed no behaviour: the client's tests, the screens gate (desktop, and
the WebGL2 build in the browser), the look and the items gates, clippy native and wasm
pass; the release binary is 10,149,608 bytes (3,248 over main's 10,146,360), the WebGPU
wasm 1,344,799 bytes, and the headless town bench (`--crowd 12 --bench 600`) 0.52 to
0.56 ms a frame on the box (0.57 before).

### 2.2 On the PS4 (2026-12-31, docs/PS4.md 9)

A third platform beside the desktop and the browser, the same client: `gm-client` built for
the console (`target_vendor = "sony"`, a FreeBSD of its own) with the PS4 port's tools. What
differs is the platform under it, and nothing of it is in a desktop or browser build:

- **The window and the frame loop** (`app/console.rs`). winit's types (its events, keys,
  mouse buttons, cursors) are the client's on the console too, but not its event loop, which
  would look for X11 or Wayland: the console has no window system, only the TV's one plane.
  So the console has an `ActiveEventLoop` and a `Window` of its own, with the names and the
  few calls the client makes of winit's (`exit`; the size, always 1920x1080 at a pixel a
  pixel, the focus, the cursor's calls, which do nothing), and a loop that hands the client
  the events it already understands: the frame (`RedrawRequested`), the system's menu (the PS
  button's) coming over the game and going (`Focused`), and the end (`CloseRequested`). The
  surface is the port's kit's, made from the screen (`gm_ps4::system::Screen`); the frames
  are paced by its presenter: a person's run presents by Mailbox, which the kit flips at the
  TV's refresh, a benchmark by Immediate (uncapped, as on the desktop). The first frame's
  line in the log has the start's marks (`marks=`).
- **The pad** is the console's (MODES.md 18, `pad::ps4`), read by every run a person plays;
  **Options, L3 and R3 held for 2 s** end the client (the PS button's "Close application" is
  the system's, and always works). **Typing** is the console's keyboard on the screen (3).
- **A USB keyboard and mouse** (`app/console_usb.rs`, `hid.rs`), looked for from the second
  frame on, each at most every 5 s while none opens (a failure said once): the keyboard's keys
  (USB usages, as the console reports them held) are the desktop's keys by their place, so the
  action table, the screens and the Controls page take them as on the desktop, and the caps go
  back to the keyboard's when it is used; the console reports what is held, so the strokes and
  a held key's repeat (from 0.5 s, 30 a second) are made from frame to frame; what a key types
  is a US layout's, into the field that has the keyboard (the keyboard on the screen comes up
  for a pad's hands only). The mouse looks while the pointer is held and moves the pad's drawn
  pointer while it is free (the console has no pointer of its own); its buttons and wheel are
  the desktop's. winit's key and mouse events cannot be made outside winit, so the loop calls
  the client's own steps (`App::key_input`, `mouse_press`, `wheel`), which winit's events reach
  on the desktop.
- **The sound** is the console's main output (SOUND.md 4).
- **Files.** The settings (8), the run's log (`client.log`), the model cache and Mesa's
  shader cache (`shaders/`: without it every start compiles the pipelines again) are under
  `/data/gamengine`, the one folder of the console's that lasts; what the build ships is read
  where the program is (2). There is no clipboard: Ctrl+V pastes nothing.
- **Starting** is a person's start as on a PC (2): without arguments, with no hub named in
  the settings file, the screen that says there is none and offers the offline walk. A hub
  named there is stage 4's of the port (online).

The `unsafe` the console's libraries need is all in the `gm-ps4` crate (empty on every other
target); `gm-client` keeps `forbid(unsafe_code)`. Every wait for the GPU outside the frame's own
pacing is bounded (`render::GPU_WAIT`, 30 s: a picture read back, a headless frame), on every
platform: a run nobody watches ends in words rather than waiting for ever (no frame of the
gates' software GPU comes near it).

## 3. The toolkit

`gm-client/src/ui/` (one file, `ui.rs`, until 2026-12-23; the split is listed at the end of
this section). Immediate mode: a screen is a function that runs every frame, lays
its widgets out and learns at once what was clicked. Nothing is kept between frames but the
focus, the scroll positions, the carets and the widget the button went down on.

- **Font** (`gm_model::smallfont`, re-exported by `font.rs`). The HUD's 5×7 dot font,
  extended from capitals to **printable ASCII** and the ten letters `č ć đ š ž Č Ć Đ Š Ž`,
  with an eighth row for what hangs below the line (`g j p q y , ; |`): 104 glyphs, any
  two at least two dots apart. Anything else is drawn as `?`, and cannot be typed into a
  field that is shown to others. Text is shown as written. Since Phase 14 (LOOK.md 2.3)
  it is face 0 of the bundle's atlases and the client's fallback; the screens' words and
  the HUD's are in the text face (Fira Sans Medium, a line of 12 dots) and the titles in
  the title face (MedievalSharp, 19) when the bundle has loaded, measured per glyph, else
  in this one. Those two faces hold a generic set of 308 characters (LOOK.md 2.3: ASCII,
  the Latin-1 Supplement's letters and signs, Latin Extended-A, the typographic marks),
  so a stack's `kit ×3 of 5` and a name in any Latin tongue read as written there.
- **Scale.** One whole-number scale for HUD and screens: 1 below 600 pixels of height, 2
  below 1300, 3 below 1900, 4 from there (a line of text is then 2 to 3 hundredths of the
  frame's height; until the director played at 1080 lines it was 3 from 1000, and the
  inventory filled the frame: LOOK.md 11.4), and never so large that the widest and the
  tallest panel (340 by 360 units since Phase 14's trade window, LOOK.md 4; 300 before)
  would not fit the window. The setting `ui_scale` (1 to 4; 0, the default: by the
  window) chooses one instead, and gives way the same. On a touch screen (WEB.md 3.5,
  since 2026-10-08) the default is the device's pixel ratio rounded, 2 to 4, because a
  finger is wider than a mouse; the fit rule applies to it too. The smallest window is
  640×360.
  The bundle has an atlas made for each scale and the client draws with that one (LOOK.md
  2.2): a dot is 1 to 4 pixels, a texel always one.
- **Widgets.** A panel (a plate with a title), a label, a paragraph (wrapped at words), a
  button (also one that is off: drawn faint, takes no click and no focus; one that is off
  for a reason says the reason beside the pointer once the pointer has rested on it for
  the tooltip's 150 ms, and for two seconds after a press on it, a tap on a phone, so
  that a click on a grey button never looks like a click that did nothing), a row of buttons
  as wide as their words, a text field (one line; optionally shown as stars; a maximum in
  characters and in bytes; left, right, home, end, backspace, delete, and with Ctrl a word at
  a time; `Ctrl+A` or a double click picks all of it, and what is typed, pasted or taken off
  next takes its place; no part of it can be picked), a list
  (rows of columns, one selected; wheel, arrows, Page Up and Down, Home, End; a click
  picks, a double click or Enter activates; a selection made by the screen itself is
  scrolled into view), a checkbox, a slider, a choice (one of a few, in a row). A widget
  is identified by its **id** (below, since 2026-12-23; by its label before). Since Phase 11: a list may have **no row
  picked** (`ui::NONE`: none is lit, the arrows start from an end, nothing can be
  activated), which is what a screen shows when the thing that was picked is gone; a field
  for a **number** (digits only, and a paste with anything else in it is not taken:
  `12.50` is not 1250); a line in several colours (an amount of coin, a colour a unit).
  Since Phase 12: a list whose rows are **marked** (`list_marked`: a row in the colour of
  what is new, or struck through; the trade window's offers, PARTY.md 6).
- **Focus.** One widget has the keyboard. `Tab` and `Shift+Tab` move it, a click moves it.
  `Enter` presses the button that has the keyboard, and only when none has it the
  screen's main one; `Escape` is the screen's way back. A key held down does not press
  `Enter` or `Escape` again, and with `Ctrl` held a key types nothing.
- **Pointer.** While a screen is up the pointer is free and drawn by the system; mouse look
  is off. A click is a press and a release on the same widget, in one frame or in many; a
  double click is two presses on the same row of a list or the same thing of a grid (not
  one on a button and one on the row that came up under it). The game takes the pointer back by itself only while
  its window has the keyboard.
- **Paste.** `Ctrl+V` and `Shift+Insert` put the clipboard's text where typing would go (a
  password manager's password is not typed by hand): the desktop only (the `arboard`
  crate; X11, and Wayland compositors with the data-control protocol). The clipboard is
  read on a thread of its own (its owner may take seconds to answer) and typed by the
  frame that finds it. In a browser the password goes into the page's own form (4.1),
  where the browser pastes. Nothing is ever copied *out*.
- **What it records.** Everything a frame showed (labels, buttons that are on, fields with
  their values unless secret, rows, boxes, sliders) is kept with its rectangle until the
  next frame: a UI script (9) finds a button by its text, and a test asks what a screen
  said. A button that is off for a reason is kept as a label, `Wear it (off: ...)`, so
  that no script finds it and a test reads why it is off. So is every text that had no room to be drawn whole: a test asks that there is
  none. The cells of a list that were cut to their column are recorded apart (a long name
  in the characters' list may be cut; a price may not, and the screens of ITEMS.md 6 are
  tested for none).

**Ids (2026-12-23).** Every widget one can click or type into takes an id as its first
argument: `ui.button(id!("menu.back"), r, "Resume")`. An id is `<screen>.<part>[.<thing>]`
in lower-case ASCII letters, digits and `_`; `id!` refuses another shape when the client is
built. `Id::of("create.body", key)` makes one of several by a key or a word
(`create.body.elder`: the part is lower-cased, anything else becomes `_`), `Id::n("hud.cell",
2)` the nth (`hud.cell.2`); both take an id or its text as the base. The focus, the carets,
the scroll positions, the hover clock and the widget the button went down on are kept under
the id, so two widgets with the same words are two widgets, and changing the words (a
rename, another language) changes nothing a script or a test addresses.

What is one of several gets its id from what it is, not where it stands: the options of a
`choice` are `<id>.<option>`; the rows of a list are `<id>.<key>` when the screen names them
first (`ui.row_keys(zones.iter().map(|z| z.id.as_str()))` before the list:
`travel.row.arena`), and the cells of a grid `<id>.<key>` by `SlotThing::key`
(`bag.item.sword`: an item's template); a second thing of one key is `<id>.<key>.2`, and
without keys rows and cells are `<id>.<n>`. A grid and a drop slot keep their `name` as
well: it is what a drag is from and onto and what the cell says. Something drawn by hand
(a cell of the HUD, a mark on a map) is put on record with `ui.saw(Seen { .. })`.

Two widgets with one id in a frame are a mistake: `UiState::duplicate_ids` names them and
`tidy` fails every screen's layout test on it. The ids of the screens that existed follow
the scheme by screen: `login.tab.log_in`, `login.tab.new_account`, `login.account`,
`login.password`, `login.password_again`, `login.show_password`, `login.submit`,
`login.quit`; `roster.character.<name>`, `roster.play`, `roster.new_character`,
`roster.log_out`, `roster.quit`; `create.body.<key>`, `create.next`, `create.back`,
`create.log_out`, `create.style.<action|rpg|fps>`, `create.name`, `create.begin`;
`front.cancel`; `build.points.<attr>.plus`,
`build.element.<name>`, `build.mode.<mode>`, `build.suggest`, `build.reset`; `menu.back`,
`menu.inventory`, `menu.travel`, ...; `travel.row.<zone>`, `travel.go`, `travel.back`;
`settings.*`; `bag.item.<template>`, `bag.place.<place>`, `bag.quick.<key>`, `bag.wear`,
`bag.sell`, `bag.store`; `storage.item.*`, `stall.item.*`, `price.gold`; `people.row.<name>`,
`people.invite`; `trade.*`, `tavern.*`, `smithy.*`, `forge.*`, `gm.*`. `dump` in a UI
script (9) prints the ids of the screen it is on, and a script line that asked by an id and
gave up says which ids there were.

**What a frame showed** is one record, `UiState::seen`: for each widget and each text its
`kind`, its `id` (none for a plain text), its `text` as drawn, its `rect`, the `style` and
the `ground` it was drawn in and on, whether it is `off` and whether it is `picked`. UI
scripts, the layout tests and the words' lint read this and nothing else. A button that is
off for a reason is a label `Wear (off: ...)` with the button's id; one that is off and
silent is recorded with the kind `Off`, found by its id only.

**Styles, inks, grounds (2026-12-23).** A new screen names what a text is, not a face or a
colour: `ui.text(Style::Head, Ink::Gold, x, y, "Vesna")`, `ui.measure(style, text)`,
`ui.line_of(style)`. The styles are `Small`, `Text`, `Head`, `Big`, `Title`, `Display`; the
inks `Bone`, `Dim`, `Off`, `Gold`, `Good`, `Bad`; the grounds `Wood` (a panel, `ui.plate`)
and `Paper` (`ui.paper`: where the game speaks). `ui/theme.rs` maps them to what the bundle
has. Since the skin (LOOK.md 2.3 and 2.5, the same evening) each style is a face of its
own, drawn at the whole scale (`Small` 18 px at 1080p, `Text` 22, `Head` 28, `Big` 40,
`Title` 35 and `Display` 60 in the title face, for fixed strings only); an ink is a colour
of the palette **by its ground** (bone on wood is ink on paper, gold on wood the red ink),
every pair at 4.5 to 1 or better; `paper` and `plate` are pieces of the skin, flat without
a bundle. The words on a piece stand on the piece (`theme::ground_on`: a key cap on wood is
paper). The older calls (`label`, `ink`, `paragraph` with a colour) stay until each screen
is redone; `small` draws in the small face and `heading` (a name over a body) in the head
face.

**The kit (2026-12-23, `ui/kit.rs`, `ui/tips.rs`, `ui/measure.rs`, `ui/layout.rs`).** What the
redesigned screens are made of, on top of the widgets above:

- **Layout.** `Row::new(area, gap)` hands out cells from the left (`take(w)`) and the right
  (`take_right(w)`), then `rest()`, `split(n)` or `weights(&[2.0, 1.0])`; `Column` gains
  `take_bottom(h)` and `rows(n, h)`; `Grid::new(area, cols, (w, h), gap).cell(i)`;
  `Rect::{cut_top, cut_bottom, cut_left, cut_right, centre_in}`. `ui.dry_run(|ui| ..)` runs a
  piece of a screen without drawing it and says how far right and down it reached (no
  input reaches it, nothing it does is kept): a window is sized by its content. The
  frame's own canvas measures (`Canvas::measure`): the same code draws and measures, so
  a screen is compiled once. `ui.window_rect((w, h))` is the window, in the middle of the
  frame, whose room inside is that large.
- **Window.** `ui.window(&id, rect, (style, title), tabs, &mut tab)` draws the frame, the
  bar, the tabs (`<id>.tab.<key>`) and the close button (`<id>.close`), takes Escape, and
  hands back the room inside and whether it was closed. `ui.tabs`, `ui.inset`, `ui.dim()`
  (behind a card) and `ui.dots(a, b, step, colour)` (a dotted path) stand alone too.
- **A key's picture is a promise (2026-12-25).** A key drawn on a thing does that thing for as
  long as it is on the screen. So the place that draws it is the place that hears it, and a
  screen cannot have the one without the other:
  - **The kit's buttons hear the cap they are given**: `ui.button_key`, `ui.button_lead_key`,
    `ui.button_row`. Pressed by the key they are pressed, with the click's sound; off, they
    are not. A card's `lead` and `plain` are these. Nothing is left for the screen to do.
  - **On a thing of one's own** `ui.keycap_on(&id, x, y, cap)` draws the cap and says whether
    its key was pressed (a row of the skills, a cell of the inventory's bar: both are picked).
  - **`ui.keycap_told(x, y, cap)` is a key in a sentence or in a list of keys** ("You still had
    bandages. `F` uses one.", the page of the controls): it promises nothing here and nobody
    hears it, so it is never drawn on a thing that is pressed.
  - **The HUD's caps are the game's**, which has the keys while they are on the screen: a cell's,
    `ui.keycap_for(x, y, action, style, platform)`, `ui.keycap_in_game` in the notices' lanes.

  A press arrives by the name on the cap (`UiInput::caps`; `keys::pressed_cap`: the letter
  the key types, where it types one, so what is printed on it, whatever the layout; in a
  browser the cap shows that letter too, MODES.md 13). Enter is
  the button's that Tab went to before it is the lead's. **While a text field has the keyboard
  a letter is the field's**, and then no button has one drawn on it. Under a finger nothing
  has: it has no keys. The word of a cap comes
  from the action map (`keys::cap`, `keys::ENTER`, `keys::ESCAPE`): a screen never writes a
  key's name.

  `ui::tests::tidy`, which every screen's test calls on every frame it draws, fails on a cap
  on (or stuck to) a thing that is pressed when nobody hears its key (`dead_caps`). Until that
  day a cap was a picture: `J` on the result's card, `C` on the death's and the letters beside
  the menu's rows did nothing, and three players in a row pressed them. *Rejected:* a list of
  the keys each screen answers, beside its buttons (that is what there was: two lists, and the
  one a player sees was the wrong one).
- **Icons and cells.** `ui.icon(rect, key, kind, IconState::{Ready, Off, Locked, New})`: the
  picture, or the glyph of its kind (`kind/<kind>` in the atlas: `attack`, `second`,
  `guard`, `skill`, `spell`, `signature`, `item`), or a flat mark; never the name as text.
  `ui.cell(&id, x, y, side, &CellView { .. })` is the hotbar's cell: icon, key cap, count,
  cooldown, a note on the box's foot under the padlock (where a locked one is earned;
  `ui.cell_note_fits(side, words)` says whether it does), and the name whole on a plate under it (two lines
  at most, locked or not: LOOK.md 3.2 has the rule); `ui.cell_height(side)` is the room it
  takes. `ui.spot(&id, r, words, picked)` is the pressing half alone of a thing a screen
  draws itself (a medallion of the journey's map): on the record, reached by the pointer, a
  finger, Tab and Enter; it draws nothing and says whether it is under the pointer, pressed,
  or has the keyboard.
- **Controls.** `ui.stepper(&id, rect, value, minus_off, plus_off) -> -1 | 0 | 1`
  (`<id>.minus`, `<id>.plus`, each off for a reason); `ui.segmented(&id, rect, &[(key,
  words)], &mut picked)`; `ui.pips(rect, n, of)`; `ui.meter(rect, label, part, value, fill,
  tick)` with the label and the value beside the bar, never on the fill; `ui.rows(&id,
  rect, n, row_h, &mut selected)` hands back the rows in view to draw into (wheel, arrows,
  Enter); `ui.scrolled(&id, rect, content_h, |ui, view| ..)` draws content taller than its
  place, cut to it; `ui.scroll(&id, rect, content_h)` alone is the offset with its bar.
- **Tips.** `ui.tip_on(&id, subject, Side::Right, || lines)` shows an opaque tip beside its
  subject (on the named side, else the opposite, else under or over; slid to stay in the
  frame, never over the subject) once the pointer or a held finger has rested there 150 ms,
  and while the widget has the keyboard; `ui.tip_for(subject, side, lines)` shows one now.
  The older tooltips at the pointer (a grid's, an off button's) stay until their screens
  are redone.
- **Under fingers** (`Ui::touch`, 2026-12-24, WEB.md 3.5). A finger is 40 to 50 dots wide
  and the kit's buttons are 19 high, so three things differ, and no screen has to know:
  `ui.button_height()` is 7 dots more and a list's row 10; a finger that lands **beside** a
  thing to press, within 12 dots, presses it (`touch::aimed`: the nearest one, by the last
  frame's record; one that landed on something presses that, and a press stays where it was
  aimed until the finger has moved further than a tap does); and **no tip outlives the
  finger**: once it lifts nothing is under the pointer any more (a tip stayed over the
  neighbours of whatever was tapped last, until the next tap), a tap's focus raises none, and
  a held finger's is there while it is held. On a thing that is off the tip stays until the
  next touch: it is the reason. `ui.pressed_on(&id, rect, words)` is a press anywhere on what
  a screen drew itself (creation's cards, `create.card.<style>`). Rejected: a second layout for
  every screen (nineteen screens twice); a larger scale (the panels are as high as the phone).
- **The keyboard reaches everything.** A `picture_box`, a `grid` and a `drop_slot` are in
  the Tab order: Enter picks a picture; in a grid the arrows move the pick from thing to
  thing and Enter acts on it as a double click does; a slot with the keyboard says what is
  in it, and Enter picks one that can be picked (`pick_slot`).
- **A pad on the screens** (2026-12-31, MODES.md 18; `pad::Hands::screens`). Every screen is
  worked with a pad alone but for typing, by the focus and by a pointer. The d-pad is the
  arrows, a held direction repeating after 0.4 s every 0.08 s; an arrow that no widget takes
  moves the focus to the nearest thing that way (`UiInput::roam`: in the same row or column
  or within 45 degrees, by the gap between the edges, a step across counted twice), and a
  list gives its Up and Down away at its ends; a keyboard's arrows never move the focus. L1
  and R1 are Shift+Tab and Tab, Cross is Enter, Circle and Options are Escape, the touch pad
  is the journey's key. The left stick moves a pointer of the pad's own (its whole push
  crosses the frame's height in about a second, a small one slowly), drawn by the client
  over the screens (`App::pad_pointer`: an arrow; the PS4 has no system pointer) while the
  system's is hidden; once it moved, Cross is the left button where it is, down and up with
  Cross, so a drag is a drag; the d-pad, L1 or R1 give Cross back to the focus. The right
  stick scrolls. While the pad is named, the caps on the screens' things to press are its
  controls: Enter's drawn as Cross, Escape's as Circle, a letter's as none (MODES.md 18). **The hook of typing** (`pad::Typing`): when a text field, or the chat's line,
  takes the keyboard the hook is told its id, its label and what it holds (nothing of a
  secret), and told again when none has it; what it hands back takes the field's text. On
  the desktop the keyboard types and the hook answers nothing; on the PS4 (2.2) it is
  answered by the console's keyboard on the screen (the system's IME dialog, `pad::ps4`):
  it comes up over the game when a field takes the keyboard while the pad was the hands'
  last (a keyboard used last types itself), titled with the field's label and holding its
  text (a secret's dots, empty), an email's keys for the account's name; the line the player
  confirms takes the field's text, a cancel leaves it as it was; while it is up the system
  has the pad and the game reads it at rest; it is closed when the field gives up the
  keyboard.

Every piece is drawn with the skin's piece of its name (`window`, `window_bar`, `tab`,
`tab_on`, `paper_inset`, `keycap`, `keycap_dark`, `cell`, `cell_next`, `cell_new`,
`cell_locked`, `seg`, `seg_on`, `plate`, `paper`, `bar_track`, `bar_track_paper`, `row_on`,
`row_on_paper`, `scroll_rail`, `scroll_knob`, `tooltip`; the pictures `pip`, `pip_on`,
`bar_fill`, `bar_tick`, `lock` at their own size in dots, never stretched), else flat (a
canvas without a bundle: the tests'). **The words on a piece stand on the piece**: a key cap,
the open tab and the picked segment are paper wherever they stand and carry ink
(`theme::ground_on(piece)`), a cell, its name plate and a tip are wood on a card. On a touch
device `Style::Small` is drawn in the text face (`Ui::touch`, set by the app from the first
finger seen): a screen asks for `Small` and gets what the device reads.
`GM_UI_GALLERY=1` on a native client started without a hub shows every piece in every state
on both grounds (`ui/gallery.rs`): the page the skin is judged on.

**What the layout tests hold a screen to.** `tidy` at seven sizes (640×360, 1024×600,
1280×720, 1366×768, 1560×720 which is a phone's 780×360 dots, 1920×1080, 3840×2160):
inside its panel and the frame, a button's words inside the button, no two clickable
things overlapping, no id twice. On `Recorder::with_bundle` (the committed atlas: the real
faces and the real pieces) `tidy` knows the skin: its panels are the windows, cards and
plates drawn, a button's words are measured in the real face, and **every text is held to
4.5:1 against what is really under it** (the piece's own colour; the brightest sky under a
plate that is not opaque). A redesigned screen's test uses `with_bundle`; a screen still in
the old flat stand-ins does not, and is not measured.

**Clipping and fitting (2026-12-24).** `ui.clipped(rect, |ui| ..)` cuts what is drawn to a
rectangle: the canvas cuts each quad and its texels on the way in (no scissor, no second
draw call), the pointer does not reach what is cut away, and the record holds only what
can be seen, so a script cannot click what a player cannot see. `ui.scrolled(&id, rect,
content_h, |ui, view| ..)` is `scroll` and `clipped` together: `view` is where the whole
content lies in the frame, and one draws all of it from there. The keyboard's focus does
not scroll a thing into sight by itself (`rows` does, for rows). `ui.fit_window(need_w, need_h)`,
first in a screen, steps the frame's scale down until a window of that many dots fits (a
620-dot window in a 1024×768 frame is drawn at one pixel a dot): `scale_for` knows one
width for every screen.

**Where the code is (2026-12-23).** The files that had grown past what a reader holds were
split by what they do (CONTRIBUTING.md), with no change of behaviour and every module path
kept (`crate::ui::Rect`, `crate::menu::Chat`, `crate::front::frame_name` as before):

| Module | Its files |
|---|---|
| `ui/` | `mod.rs` (the canvas, the colours, the state, a frame's start and end, focus), `layout.rs` (scale, `Rect`, `Column`), `text.rs`, `widgets.rs` (panel, buttons, choice, picture box, checkbox, slider, portrait, bar, paperdoll), `fields.rs`, `lists.rs`, `grid.rs` (slots, drag and drop), `tests.rs` (the recorder, `tidy`) |
| `front/` | `mod.rs` (the screens' state and frame), `words.rs` (refusals in words, what a build is called), `session.rs` (what is asked of the hub and what it answers), `stage.rs` (the layout the body's screens share, what a body arrives with), `login.rs` (the title and the login), `roster.rs` (the characters), `create.rs`, `style.rs`, `name.rs` (creation's three steps), `tests.rs` with `tests/creation.rs` and `tests/layout.rs` |
| `character/` | my character's window (4.5.1): `window.rs` (the frame, what it is shown), `me.rs`, `gear.rs`, `skills.rs`, `journey.rs` (its tabs), `link.rs` (the live build's travel to the zone); and the game master's build editor (the native client's alone since creation places no points): `editor.rs`, `kit.rs` (the kit's lists), `describe.rs` (rules and abilities in words), `shared.rs` (what the three share); `tests.rs` |
| `bag/` | `mod.rs` (state, the frame, what the pages share), `items.rs` (names, coin, tooltips), `asks.rs` (the hub's answers), `inventory.rs`, `storage.rs` (and the price), `stall.rs`, `tests.rs` |
| `menu/` | `mod.rs`, `pages.rs` (main, keys, travel, settings), `title.rs`, `chat.rs`, `tests.rs` |
| `people/` | `mod.rs`, `social.rs`, `page.rs`, `trade.rs` (what a trade does), `trade_view.rs` (how it is drawn), `tavern.rs`, `answers.rs`, `tests.rs` |
| `smithy/` | `mod.rs` (what the two screens share), `shop.rs`, `forge.rs` (what the forge does), `forge_view.rs` (how it is drawn), `tests.rs` |
| `rack.rs` | the practice ground's weapon rack (4.5.3), its window; `app/rack_view.rs`: where the racks are, what is asked of the zone and what is said of its answers |
| `goods.rs` | an item's words and tip, a server's sentence in the table's words, a window's rectangle round its content |
| `app/hud_view/` | LOOK.md 3: `mod.rs` (the HUD's frame of the toolkit, `build_hud`), `facts.rs` (what it says, read from the zone's state), `state.rs` (what it keeps of a zone: the journey, the one fought, the own part), `cells.rs` (what the hotbar holds), `layout.rs` (where everything stands, the lanes' anchors, a finger's controls), `own.rs` (the own plate, the squad, statuses), `bar.rs` (the hotbar drawn), `foe.rs` (the one fought), `tracker.rs` (the objective and the way), `order.rs` (the rooms shut to the character: the prediction's walls, what is said at one, the enemies on their way back), `world.rs` (tags, signs, numbers, the scope), `sight.rs` (the sight of First Person and Action), `fingers.rs` (touch controls), `tests.rs`, `kit_tests.rs` |
| `notice.rs` | the queue and the five lanes (4.7), with `notice/layout.rs` (where the lanes stand), `draw.rs` (a function a lane), `demo.rs` (`GM_NOTICE_DEMO`), `tests.rs` |
| `app/faces.rs` | whose face a screen shows (CONTENT.md 5.3): `face_of` an entity, `face_of_keeper` of a stall; nothing else picks a portrait |
| `app/shrine.rs` | the shrine at work (LOOK.md 3.5): the bowl that shines while there is venom on the own body, and the second in which the venom is seen to go |
| `cards.rs` | the cards (4.8): who holds the slot and the pieces they share, with `cards/result.rs`, `later.rs`, `pay.rs`, `death.rs`, `rite.rs`, `unlock.rs` (the banner of a new skill, and its block on a card), `tests.rs`; their facts are made in `app/moments.rs` |
| `app/screens.rs` | also what a frame draws of the screens (`screens_frame` to `menu_screen`), which was in `app/frame.rs` |
| `quests.rs` | brother Toma's questions (START.md 5, TB-221): where each stands for the character (answered, later, empty, open), what he says at `E` (`Toma`), the line under the objective (`todo`), the mark's rule (`waits`), the lines at an answer (`lit`); the empty cell by `gm-core`'s `Sheet::cell_abilities`, the zone's rule |

## 4. Screens

### 4.1 The title and the login

Rebuilt 2026-12-24 on the kit and the skin (START.md 7.3, UI-08; `front/login.rs`). Over the
scene behind the screens (2: the title map's road once `title.bsp` is in, any map until
then) stand a card on paper, left, and a window on wood, right.

- **The card** is the game speaking: its name in the display face and what it is in two
  sentences (`ui.login.pitch`, `pitch_more`). The name is drawn as a mark and is on record
  as the picture `wordmark`, not as a word: the working title is a banned word everywhere
  else (WORDS.md 6). The mockup has the title on the scene itself; it is on paper because a
  sky is no ground for words (the 4.5 to 1 rule holds with no exception on this screen).
- **The window** has two tabs, **Log in** and **New account** (`login.tab.log_in`,
  `login.tab.new_account`; Escape leaves the second). Fields: **Account name**
  (`login.account`), **Password** (`login.password`) and, for a new account, **Password
  again** (`login.password_again`: there is no reset by mail, and a typo would lock the
  account away) with a line that says what a name is made of. A box: **Show the password**.
  The button that leads on (`login.submit`: Log in, or Create account) is lit from the first
  frame; Enter presses it. Under it, on both tabs, the line that a lost password stays lost.
- **What is wrong is a sentence under the fields**, from the words table
  (`ui.login_error.*`), never a toast: no name typed; a new name that breaks the hub's rule
  (said before it is sent, HUB.md 4; a login's is only looked up); a password under 8
  characters; two passwords that differ; wrong name or password; the name is taken; too many
  tries; **banned, with the reason and the day it ends** (ANTICHEAT.md 6), or for good; the
  game server does not answer; it had a problem. Two lines are kept for it, so the button
  does not jump. While the hub is being asked the line says so and the button is off.
- **Quit** stands under the window where the frame has the room (the desktop only).

The account name of the last successful login is remembered in the settings; a password
never is, and it is cleared from memory when the hub has answered.

Not built: the mockup's "Settings" beside Quit (the settings are the menu's, 4.6, and the
menu is not up before the game), and its line about who is playing (the hub is not asked
anything before the login).

**In a browser** the login screen is the page's own form (`web/index.html`: account name,
password, "new account", which asks for the password twice like the desktop's), so that
the browser can fill and remember them, and nothing of this screen is drawn on the canvas.
The client runs
behind it from the start and tells the page what it wants through `gmStatus`: `login`
(show the form, with this notice), `login-wait` (the hub is being asked: the form is off),
`screen` (hide it: the canvas has a screen of its own). What is typed is left for the
client in `globalThis.gmLogin`, which the client empties on its next frame; the page keeps
no copy. No screen in a browser has a Quit button: the tab is closed by the browser. The
notice the page shows is the same sentence of the same table.

### 4.2 The stage, and the account's characters

**The stage** (`front/stage.rs`, 2026-12-24; it took the place of the selector of
2026-10-09, `showcase.rs`) is what creation's first step and the characters share: a body
in the middle of the frame, in the open over the scene (the paperdoll of LOOK.md 5,
`paperdoll_open`: the body as the zone draws it, idle, facing the viewer at three quarters
and swaying a little until it is dragged, its back never shown before (2026-12-25), with a
word about dragging on a plate at its feet until somebody has); left of it **a card on
paper** that says who it is; right of it **a panel on wood** that says what it is made of;
**a strip at the top** on a plate that says where one is; **a strip at the bottom** on a
plate with the row of faces to pick from and the button that leads on. The card and the
panel are as tall as what they say, measured by a dry run before they are drawn, and say
as much as the frame has room for: second lines are the first to go
(`stage::most_that_fits`), so a 640 by 360-dot frame holds every body. Every word stands
on a plate, a panel or paper: none on the scene.

**The characters** (`front/roster.rs`; the screen is `characters`). The one picked stands on
the stage with the model and the things the hub's list names (HUB.md 3.9).

- **The card**: its name (in the head face: a name is a person's, and the title faces lack
  letters), its body and control style (`Elder, Classic`), **Unbound** or **Bound** with the
  line that says what that means (START.md 3.1), the stage it stands at with what to do
  there (`Stage 2 of 7: The Yard`; the count is the pack's `stages`, never a literal; "The
  journey is walked." after the last), where it was last (`Last seen in the Town.`, or that
  it is not in the world yet), how long it was played, and what is in its hands.
- **The panel**: the journey's stages in their order, the ones behind it ticked, the one it
  stands at marked.
- **The strip at the top**: "Your characters"; **New character** (`roster.new_character`;
  off with its reason when the account has its ten), **Log out** (`roster.log_out`), **Quit**
  (the desktop only).
- **The strip at the bottom**: the characters' faces with their names
  (`roster.character.<name>`; a click picks, the arrows go round the ends), **Play**
  (`roster.play`; also Enter), and a line for what is being asked and for a refusal.

The one played last is shown first. An account with no characters goes to 4.3 at once.

Play asks the hub to enter with no zone named (7): where the character was if that zone is
open to it, otherwise the start zone. A refusal (nowhere is open, a place that asks for a
stage, banned meanwhile) is said in the strip, in a sentence of the words table. A character
that a zone has not finished putting away is refused as busy: the entry is asked for again
every second, twenty times, and the screen says what it waits for.

**A character that another window or device is playing** (2026-12-25; HUB.md 3, `PlayHere`). The
list says who is in a zone, and one that is there without this client having just left it is being
played: its card says "In the game now, in another window.", the strip "Another window or device
is playing Aldric. Close the game there, or play here instead.", and the button that leads on
reads **Play here instead** (the same `roster.play`). Pressed, the other window is sent back to
its characters with the reason, and the entry is asked for until its zone has let go. Where the
list was older than the other window, Play is refused three times over two seconds, the time
a window that was just closed needs, and then the same is said. Until then a second tab waited
twenty seconds on "Your character is still leaving its last place..." and was told to try again in
a moment, of a character that stood in the Yard. "Still leaving" is said only of a zone this
client has left itself.

After a zone, the list is asked for again every second until no character is listed as
being in one (the zone's last save), behind the screen: buttons stay on meanwhile, the one
that was shown stays shown, and a click on Play is made as soon as the list has come.

**Where to begin (2026-12-27, HUB.md 3.12; the screen `begin`).** Play, and Begin on a new
character, ask the hub for its zones before the way in. Where more than one zone that is open
to all plays the map of the journey's first stage (the valley on the land beside today's Town),
a card on wood asks "Where do you begin?": a row a place, its name on a button (`begin.place.N`)
and its line of the words table under it (`place.<zone>`), in the hub's order, and Back
(`begin.back`, Escape) to the characters. The place the character was last in has the keyboard
(one that has been nowhere: the first); the arrows go from one to the next, Enter and a click
begin there, and the entry names that zone. With one such place, with a hub that does not
answer the list, on a command line that names the character, and for a character last seen in
a zone that is none of them (a dungeon it lost its line in) no card is shown and the entry
names no zone, as before. In the game a zone goes by its map's name wherever the journey's
tables are read (a stage's `zone`), so the journey reads the same in both places; the Travel
card and the menu's bar know the zone by its id.

*2026-12-27, later.* The card's line under a place is its own (`ui.begin.line.<zone>`), the
valley's and the Town's written as a pair for one about to begin there; a zone without one
shows `place.<zone>.line`, and the places' own lines stay for the screens that use them.
Rejected: the places' own lines on the card ("beyond the West Pass" is written from outside
the valley, and the two read unevenly). The Dungeon's stairs (the door to `town`) name the place
the traveller goes home to: the client keeps the id of the last zone it played that plays the
first stage's map, across travel, and says "Back to {place}" with that place's `the` form
("Back to Monastery Valley"); without one (a character that came in inside the Dungeon) the
words are "Back to the Town" as before. No wire or hub change.

Rejected (2026-12-24): the selector's panels of 2026-10-09 (`STR 17  blows x1.28`, the
kit's rows with `a swing of 72 u`, the ribbon `striker  |  water  |  action mode`): the
review's top finding was that the first screens speak the engine's language (UX-01, CA-18).
What a build comes to in numbers is the character window's (4.5).

### 4.3 A new character: three steps

Creation is identity (START.md 3): the body, the control style, the name. One screen state,
`Screen::Create(step)`, three steps, each a screen of its own for a script (`create body`,
`create style`, `create name`); the strip at the top shows the three with the one being
taken lit (`ui.steps`, `create.steps.<n>`). One that is done is a button back to it, as Back is,
and one to come has no frame and is off (2026-12-25: a player pressed "1 Who are you?" to take
another body, nothing happened, and he began with the wrong one for good). **Next** and **Back** keep everything chosen; Escape is
Back. Points and elements are not asked for: the character starts with its body's suggested
spread and element and may change them freely until the rite (4.5). The body shown always
wears what the picked body starts with in the picked style, made again on every change of
either (`Front::dress`), so nothing of another choice stays in its hands.

**1. Who are you?** (`front/create.rs`.) Valid as it opens: a body is picked and **Next**
(`create.next`; also Enter) is lit. The stage of 4.2 with the bodies' faces in the row
(`create.body.<key>`; a face's tip says who it is in a line; the arrows go round the ends;
a click gives the keyboard back to Next). The card: the body's name in the display face,
who it is in plain words (the blurb: sex, age and build, frankly), **what it starts with**
(its weapon and what its left hand holds, read from `BodyDef::start`, by the table's names
with the item's own line under each; its body skill), and its suggested element (or that it
has none to begin with), with what one does for this body (`body.<key>.element`, held to the
content by a test: who casts, and what). In a low frame the card gives up, in this order, the
display face, the lines of what is held, half of its gaps and the element's line, and only
then the skill's: "Fade" alone tells nobody what is taken for good, and at 1280×720 every
body's says what it does. The panel:
the five attributes by their names with **five pips and a word** each (weak, low, fair,
good, great: from the body's floors, 3 is one pip, 4 two, 5 and 6 three, 7 and 8 four, 9
five), what each is for where there is room, what the body is good and weak at
(`body.<key>.good`, `weak`), the word that the thirty points are placed for it and may be
moved, and how it fights best. **No number, no frame, no group, no control
style on this step.** Where the card has no room for what each thing does (a phone's), a row
that has a line keeps a question at its end and is pressed for it (`create.about.weapon`, `.off`,
`.skill`, `.element`, 2026-12-25): the line comes in the place of who the body is, which has been read; a
second press, or another body, puts the card back. Under the faces: the body and the name are for good, and what the Rite
is that ends the changing of the rest (nothing above it on the step names the Rite: three
people read "until the Rite" four times before a word said what it was, 2026-12-25). The button at the
left is **Back** to the characters, or **Log out** for an account that has none.

**A woman or a man** (2026-12-27; BODIES.md 6.10). Four of the eight have a man, who is a
body of his own to everything behind this screen. Over the body on the stage of those
four is a switch (`create.form.woman`, `create.form.man`), the woman first; the others
have none. The row keeps its eight faces: the cell of such a body (`create.body.<her
key>` whoever is picked) shows the face and the name of the one picked, and is as wide as
the wider of the two names, so the row does not move when the switch is pressed. Another
face is that body's woman, and the arrows go from face to face. (The switch is drawn after
the body, which takes a press to be turned: a press on the switch is the switch's.)

**2. How do you play?** (`front/style.rs`.) One choice of three (`create.style.action`,
`.rpg`, `.fps`; the arrows move it) across the top of three cards, the one picked edged in
gold; the body's own style is picked as the step opens and its card says "Suggested for
this body". Each card: one sentence (`style.<mode>.line`; under fingers `line_touch` where the style has
one, because nobody aims a phone with a mouse, and `line_keys` with the keyboard alone, MODES.md
13.1), four rows of what the hands of **this body** do,
each with its keys as key caps from the action map (`keys::inputs`: a browser's Ctrl and Shift
show by themselves, and nothing here writes a key's name): how to walk, a dash on Space for
the body that has one, its own skill by name, the weapon in its hand on First Person's `1` and
a scope where that has one. The words of a card's rows stand in one column beside the keys,
long ones on two lines, and in a card with no room for that (1280×720) all of them under their
keys. Under fingers the rows are sentences and have no caps
(`ui.create_style.touch_*`: "bar" and "second" are names of nothing a player has seen). And
what this body holds in that style: in First Person the firearm and its shot (`ContentPack::start`), in the hand when
the body's own weapon is none that shoots, in the inventory beside one that does
(`stage::Arrival`, the rule of the hub's grant, `gm-hub/src/starter.rs`: a weapon's model
that a firearm or a shooting blow holds). **On a touch device Classic is first and picked,
says that it is the easiest on a phone, and the other two that they are best with a mouse and
a keyboard.** The whole card picks its style, not its head alone. Under the cards:
any will do, the Yard lets one switch until the rite. Not built: the mockup's still at the
top of each card (a clip's place): there are no stills yet, and an empty frame says nothing.

**3. Your name.** (`front/name.rs`.) A window, the body beside it as it will arrive, with
the name over it as it is typed. The field has the keyboard (`create.name`). The name is
held to the hub's own rule as it is typed (`gm_hub_proto::names::check_name`: said at once,
in a sentence) and, 400 ms after the last letter, asked about at the hub (`NameFree`, 7: by
the trimmed name, never the same name twice; an answer about a name since changed is
dropped; a hub that is busy is not asked about that name again). `Enter` before the answer is
there is kept until it is: free, and the character is made; taken, and that is said; a letter
more, and the press is forgotten. The line under the field
says "Checking...", "Vesna is free." or why not; and when a letter found no room (24 bytes:
`č ć đ š ž` count for two), that no more fits and why, until the name changes. Until
2026-12-27 the field only stopped, at 19 letters of a name the hint had promised 24. Under
it: **what you begin as** (the face,
the name, body and style) and **what you arrive with** (what is held, what is carried, the
bandages, the shot, the purse: `stage::Arrival` again, so the card cannot promise what the
grant does not give; a test holds it to the table of the hub's own test); the purse stands
under the skin's coin, not under an item's picture. Under the buttons: that one begins unbound,
and what that is (the word stands beside the name from the first second in the world). **Begin** (`create.begin`; also Enter)
is the gold button, and gold says "go": it is off, with why beside it, while there is no
name, while the name is no name by the rule, while the hub is being asked and when the name
is taken; it is lit for a name the hub called free, and for one it would not say anything
about (it was busy: Begin asks in earnest). (As first merged, 2026-12-24, it was lit from the
first frame and a press was refused under the field: the review's first follow-up.) It sends
`CreateCharacter` with `BuildChoice::Body`: the body's key, the style, the body's suggested
attributes and element, no skill slotted (the hub refuses a custom build and a slotted one
at creation). **On the hub's `Character` the entry is asked for at once** and the screen is
4.4's until the body is in the world: the list of characters is not shown on the way, and
an account's first character never sees it. A refused name is said under the field and goes
when the name is changed; a refused entry shows the characters, with the reason.

The bodies are asked for again every second while they are missing (a request can be
lost); the first step says so and Next is off meanwhile.

Rejected: the points' screen after the body (2026-10-19 to 2026-12-24: thirty points and
the elements placed for good before the first step; START.md 3); a name on the first step
(a newcomer was asked what to be called before seeing who); showing the list after Create
(one more screen between a new player and the world). Not built: the mockup's "Suggest one"
beside the field (the game has no list of names).

### 4.4 Entering

"Entering the Town...", on a plate (the place by its name with its article; "Looking for a
way in..." until the hub has named it: a new character is on its way before that), and
**Cancel** (also Escape), which hangs up and shows the characters. The screen steps aside when the body is in the zone: the content,
the map and the first snapshot of the own body are here (until 2026-12-24 the content was
enough, and the frames until the snapshot were drawn from the map's origin). A zone that refuses, or a map
this client does not have, brings the characters back with the reason: the zone's own
sentence, "This copy of the game is out of date. Download the new one to play.", or, when
nobody answered, "The game server did not answer. Try again."

**The first view faces the way the body faces** (2026-12-24). Wherever the zone puts the
own body down, a login, a travel, a reconnect or a respawn, the view starts at that body's
yaw, taken from the first snapshot of it or from the snapshot in which it is alive again
(`ClientState::take_placed_yaw`, `App::face_as_placed`); after that it is the player's. The
action and the gun modes start level; the RPG camera starts behind the body, 20°
down on a map just loaded (it was level, below its own range of 5° to 80°, and at the Yard's
gateway the body then hid the arch), steeper where a wall stands behind it (MODES.md 14.5), and
keeps the player's own tilt after a respawn. Before, the view started
at the map's `info_player_start` angle: 30 in the town, whose first spawns face 90, so a new
character looked at the gateway's wall and not up the line from the Yard to the Dungeon Gate
(START.md 8.3).

- **No input frame is sent before that first snapshot.** The zone turns a body by its
  frames, so a frame sent earlier, with the old view in it, was what the snapshot then said.
- Rejected: a yaw in `Welcome` or `Content` (a protocol change for what the snapshot says
  already).
- Known limit: snapshots are datagrams. When the one of the respawn's own tick is lost, the
  next already holds the player's frames, and the view stays as it was.

### 4.5 In the game

The HUD as before, and:

- **Escape** opens the **menu** (2026-12-24, mockup 16): a window, its rows in groups with
  a rule between. *Resume*; then what the character has, each row with the cap of the key
  that does the same from the game (`keys::cap`: none under fingers) and that presses the
  row here too (3, "A key's picture is a promise"): *My character* (what
  `C` opens, `keys::screen_key`), *Inventory*, *Journey* (the map, 4.5.2), *People*,
  *Travel*, and natively *Game master* for
  one; then *Settings*, *Controls*, and in a browser *Fullscreen*; then *Change character*
  and, natively, *Quit game*. A row that cannot work is not drawn (a client that joined a
  zone directly has no hub to ask: no character's rows, no travel, nothing to leave to),
  so no row is ever grey. The bar says where this is. While it is up the body stands (the
  frames sent to the zone hold no keys) and can be hit: there is no pause in a shared
  world, and the menu says so. A replay and an offline walk have the menu too: it is where
  Quit and the settings are. **Under fingers** its rows are 40 dots high in two columns, the
  game's windows and Travel at the right, the rest at the left (they were 21 dots high, 4
  apart: 3.8 mm on a Galaxy S23), and one row more, *Say something* (`menu.chat`, 2026-12-25): it
  opens the chat line, which a keyboard opens with Enter; beside the line stand *Send* and
  *Close* (`chat.send`, `chat.close`), a phone's keyboard having no Escape. In a browser's offline
  walk the menu has *Back to the title* (`menu.title`, WEB.md 3.9). The rows are words on the left of a button and its key on
  the right; the equipment and the character's page are `O` and `K` until "my character"
  is one window (they were rows of the menu until 2026-12-24).
- **Travel**, and `E` at a signpost or a door: 4.7.
- **Controls** (the Keys page) says what the keys do: nothing else tells a new player. It
  is the action map's page (6.1, `keys::PAGE`) in the table's words (`ui.controls`): the
  keys of the style the character plays (the bar says "Control style: Classic", and
  follows a change of style made while the page is up) on what the hands are on (a
  keyboard, a browser's keyboard where Shift and Ctrl trade places, or fingers once one
  has been seen), grouped Moving, Fighting, Windows, People, each key drawn as a key cap,
  in two columns where the frame is 620 dots wide (else one); one key is one line, so
  Space says what it does for this body (`Offers::dash`); under fingers a line is a sentence
  and has no cap (`ui.fingers`); a key that cannot be
  pressed there is not listed, and `G` is listed for a game master only (and never in a
  browser, which has no such page). The
  window's close button and Escape go back to the menu. **`F1`** opens it from the game, from
  any window (which gives way) and from the menu, and puts it away again; opened from the
  game it closes to the game. Where the menu cannot open (before the game, over a card, in the
  chat's line) it does nothing. (Until 2026-12-23 it was one list
  of 24 rows for everybody; until 2026-12-24 lines of text on a panel.) **With a pad**
  (2026-12-31, MODES.md 18) the page lists the pad's controls once the pad was the hands'
  last (its face buttons and d-pad drawn as their pictures), and has its look speed (1 to
  10) and its invert under the windows' and the people's lines; with no pad plugged in, or
  the keyboard used last, it is as it was.
  **The style's own switch** (2026-12-26; Josip: "In menu,controls should be able to
  switch control style. When out of combat"): at the foot of the page, beside the lock's
  box (MODES.md 16) where the page has two columns and under it in one, the three styles
  side by side with the one played picked (`keys.style.<style>`). A click on another asks
  the zone for the build as it is in that style, the way my character's window asks
  (`BuildLink::change`, MATRIX.md 25): the keys, the camera and the hands follow when the
  zone has taken it. Where it cannot be changed the reason stands in its place: in a
  fight ("out of combat" is the ten seconds of MATRIX.md 25), while an answer is waited
  for, and after the rite, which binds the style with the rest of the build ("The Rite
  bound your control style."). Where nobody can be asked (an offline walk, a zone without
  a hub) there is neither.
- **Enter** opens the chat line (5).
- **I** opens the inventory (ITEMS.md 6.1; under its grid the item bar's four cells, LOOK.md
  3.2, arranged by drag) and **E** the stall the body stands at (ITEMS.md 6): screens like
  the menu's, with the body standing while one is up.
- **C**, **O** and **K** open **my character** (4.5.1) on its build, its gear and its
  skills. (`X` holds the guard and the crouch `C` held; since 2026-10-22 Ctrl crouches in
  every mode, Shift in a browser, MODES.md 12.) Until 2026-12-24 they opened three
  things: a sheet of sixteen rows beside the equipment (`C`), the equipment's panel
  (`O`), both drawn by the inventory's screen, and a page that read the build and never
  changed it (`K`, MATRIX.md 20); the git history of this bullet has their words.
- **J** opens the journey's map (4.5.2).
- **P** opens the people (PARTY.md 8): the party, who asks something, who else is here;
  from it the trade window (which also comes up by itself when the zone opens a trade)
  and the tavern. Under the squad the HUD shows the party's other members, with the
  health the wire carries for those who are here.
- Bottom right while nothing else is there, in a frame wide enough for it: where this is
  and the two keys nothing else tells of, each drawn as a key (`Town [Esc] Menu [Enter]
  Chat`). What stands in reach is the prompt lane's (4.7); until 2026-12-24 both were two
  lines of words in that corner (`town  Esc menu  Enter chat`, `Keeper's stall  E look`).

**Leave** hangs up on the zone (which saves the character through the hub) and shows 4.2
again. **Quit** logs out of the hub and ends the program. Closing the window is Quit.

When the zone's connection ends by itself (a kick, the zone stopped, the network), a client
with a person at it shows 4.2 with the reason (`net::Ended`: what the zone said, as it said it;
for the transport's own reasons, which are the log's, "You lost the connection to the game.
Press Play to go back in."); when the hub says the session is no longer
valid, 4.1. A client on autopilot or `--connect` ends, as before. While a zone is played
the client asks the hub something every ten minutes, so that the session (which lives a
day past its last use, 7) is still there when the zone is left.

### 4.5.1 My character (2026-12-24)

One window (`character/`, id `sheet`, screen name `character`), 620 by 352 dots, with four
tabs; `C` opens it on the build, `O` on the gear, `K` on the skills; a tab's own key closes
it, another's turns to its tab, Escape or its button closes it. The bar says whose it is
(`ui.me.subtitle`: body, control style, Unbound or Bound). It replaces the K page, the C
sheet and the O panel of the inventory's screen.

**Build** (`sheet.tab.me`, `me.rs`). A strip of paper says what is free ("Points, elements
and control style are yours to change, out of a fight, until the Rite."), the line under it
where the build is bound (the altar, after the Warden; the body and the name are for good
already). Five attributes: the name, the points between a minus and a plus
(`sheet.points.<str|agi|con|int|spr>.minus/.plus`), a bar with the body's base marked
(`Ui::meter`'s tick; no attribute goes under it, and the minus says so), and the numbers the
attribute moves, of Weapon damage, Spell damage, Weapon defence, Spell defence, Dodge,
Speed and Poise. Which ones it moves is asked of `gm-core` (the rows of
`describe::build_rows` that differ between the attribute at its least and at its most):
the client holds no table of effects. A plus or a minus with the pointer or the keyboard on
it says beside it what the point would change, every number as `build.preview` writes it
(`Health 86 → 90`), and "What it comes to" (the three pools) shows the same arrow.
"Suggested" places the thirty as the body suggests (where the character began), "Reset
points" puts them all back in hand. Six elements (`sheet.element.<name>`: none, one or
two; a third says "Two elements at most"), with the words of the one pointed at in the box
under them, and of one the build holds what it is on this character's own bar, by the names of
what is made of it, or that nothing there uses it; three control styles (`sheet.style.<action|rpg|fps>`). Every number is shown
once and has a tip that says what it means.

**The live build** (`link.rs`, START.md 3.1, MATRIX.md 25). While the character is unbound,
alive and out of a fight, a press changes what the page shows at once (the numbers are the
build's as `Build::of_body` makes it, by the code the zone runs) and is asked of the zone:
`FromClient::Respec(BuildChoice::Body)` with the body's own key and no ability. The zone
takes one ask of the kind in a second and answers each once, so asks go one at a time, not
sooner than 1.1 s after the last; presses that come faster are gathered into the next.
`RespecResult(Ok)` is "Build saved." under the strip; `BuildApplied` makes the zone's
build the page's (the sheet is compiled then and again at the `Worn` that follows a change
of style, the prediction rearmed by ability each time, and an open inventory asks for its
list again). A refusal puts the page back on the zone's build and is said under the strip
in red, as the zone said it (a sentence of the table, `said.build_*`), until the next press; where the answer finds the window closed, the
refusal is a notice (`App::toast`, 4.7). "No answer yet" is
pending, not refused: the controls are off ("Wait for the answer to your last change.")
until the build arrives. A body that is down wears what the zone took when it stands up.
The page never offers what the zone would refuse: for fifteen seconds after the own body
gave or took a blow (the zone's fight lock is ten, and an encounter stays engaged fifteen
after the last blow) every control is off and says "Not during a fight."; a refusal for a
fight the client did not see (its squad's) holds them five seconds. Bound: the same page
with no control drawn, the strip "Bound at the Rite. This build is yours for good." (the
wire carries no date of the Rite). In the Arena the line under the strip says that a change
is worn there and not kept.

**Gear** (`gear.rs`). The body from the front in a well (`Ui::paperdoll_open`), its six
places at its sides (`sheet.place.<weapon|off|armour|head|legs|accessory>`: `pick_slot`s
with the skin's ghosts), the six again as a list with what is worn in each
(`sheet.worn.<n>`), the picked place's thing in the table's words, and for a hand what it
brings to the bar with its locks. **There is one pick**: a press on a place (a click, a
finger, Enter with the keyboard on it) picks its line and hands the list the keyboard, as a
press on the line does, and the picked line's place is lit; the place's own words, open
beside it, close with the press until the pointer comes back, for they lie over the name of
what is picked. With a two-hander in the main hand the off hand's place shows it again, dim
("Both hands"), and is the main hand's: a press on it picks the two-hander, and both places are
lit; the off hand's own line stays, empty. (Until 2026-12-27 the pick was the list's alone, and
Take off took the sword of who had pressed the shield.) Take off (`sheet.take_off`) and the
inventory's button with its key in it (`sheet.inventory`, the kit's `button_key`). What is
carried and worn is the inventory's (`bag`): it exists,
unseen, whenever the window is up, asks the hub, and every Wear and TakeOff goes through
it (`Bag::frame_with`'s `beside`: the inventory draws its own window, then hands the
window beside it `GearFacts` and takes back `GearEvents`; a wear or a take-off waits its
turn in the inventory's line, `bag/wants.rs`, and a thing on its way is shown in its
place and said to be on its way). With the inventory's window up
(`I`) the two stand side by side where the frame is wide enough (910 dots: 1080p). Where it
is not (a 640-dot frame) **one of them is shown whole, the one asked for last**, and only the
gear's places stand beside the inventory: on the Gear tab the window is as wide as the
inventory leaves it and is the well alone, for a drag from the grid (what is worn, what it
does and Take off are the inventory's own there, and so is the pick: a press on a place
picks its thing in the grid, `GearEvents::picked`); any other tab puts the inventory's window
away; the inventory opened over another tab turns the window to the gear
(`MyCharacter::place`; until 2026-12-24 the window was cut at the inventory's left edge, the
Build tab's elements and control styles with it, and so was its close button). (The canvas's
layers are the frame's, so two windows cannot overlap.) Escape closes the inventory's
window first. For the same reason the chat log gives way to every window (since 2026-12-25;
to this one alone until then, and at 1280×720 its words stood in the smith's shop, the
people's page, a trade, the controls, the settings and the travel card): the windows are drawn
first and tell the toolkit where they stand, and the log has what they leave of its room
(`Ui::free_of_windows`): the rows under a window's foot (five at 1080p), or, where there is
none, the column left of it if that is 150 dots wide; where neither is, or a card dims the
frame, it is not drawn (`App::chat_screen`).

**Skills** (`skills.rs`). Every cell of the bar in its order (`sheet.skill.<n>`), as the
HUD reads it (`hud_view::shown_cells`: the same cells, locks and stages as the bar's): the key's cap in the style played, the picture, the
name, the cell's own name (Attack, Second move, Guard, Body skill, Weapon skill,
Signature, Item), and when it is back (`describe::cooldown`, from the hub's pack at
`describe::RATE`); a cell not earned yet with "Earned at the Yard". The picked one: where
it comes from, the table's line, the rules line (`describe::rules_line`), its key.

**Journey** (`journey.rs`). The pack's stages in the order they are walked
(`sheet.stage.<n>`): done, now, later, by the zone's `Journey` as the HUD keeps it
(`o.hud.journey`, `o.hud.struck`: one reading for the tracker and the tab); what each asks
and gives (`stage.<key>.name`, `.do`, `.gives`, with the ability these hands would get: the
table's lines the tracker says); on the row of the stage the tracker is on, how far its
place is (`hud_view::way_now`, past "here"; nothing for one this raid can no longer give, whose
task under the list is then the tracker's, START.md 5); for the picked stage what makes it one's own, in
words and never in the trial's number (`stagecard.part_how`; where the trial asks for the
wash, `stagecard.wash`), only where the trial asks for a part; "Show the way"
(`sheet.way`): the window closes on the world and
the game says which marker to follow (`App::lead_to`); and the map's button (`sheet.map`).
What is said of a stage (done, now or later; what it gives; why the way to it is not shown)
comes from `journey_map::Walk`, which the map reads too. Changed 2026-12-24 with the map:
the way is shown to the stage the character stands at and to no other (until then it led to
any later stage, and the objective's line then named what could not be done yet); a done
one's button says it is done, a later one's which stage opens it.

Brother Toma's questions (2026-12-31, TB-221; START.md 5) are a page of this tab: the button
`sheet.questions` at the right of the foot ("Toma's questions"; on the page, "Stages") turns
the list to the six, `sheet.question.<n>` in the table's order, each with its cell's name
over where it stands (answered with its letter, open with its `do` line, later with the
stage, empty), as `quests.rs` works it out from the same sheet and journey the HUD reads.
The tab opens on the stages at every opening of the window (`MyCharacter::questions`). Since
then the foot has the picked stage's line on a row of its own across the tab and the rule
line beside the buttons.

Rejected: the mockup's words where the table has others (Toughness, Mind, "Back to her
beginning", "melee damage": WORDS.md 2); a number on both a row and the totals (WORDS.md
3.5: never twice on a screen); "one more: +20%" inline (the table's `build.preview` in a
tip holds every number a point moves, and a row has room for two); a controls-on page
that lets the zone refuse in a fight (the brief: never offer what will be refused).

### 4.5.2 The journey's map (2026-12-24)

`J` (`journey_map.rs`, screen name `journey`, mockup 14): a card on paper across the frame,
the way from the arrival to the Rite as one descent, and the picked stage in words. It is
opened by its key, the menu's row, the tab above, and by the objective's paper itself: a
finger on it (`touch::Button::Journey`), or a click on it with the Classic style's free
pointer. `App::open_journey_map(stage)` is the one way in; a card that names a stage hands it
the stage's key. `J` again, Escape and *Close* put it away. Every other window gives way to
it, the HUD's plates and the chat log are not drawn under it, and the world goes on.

**The way.** A medallion a stage (`journey.stage.<key>`), in the pack's order, from their
number alone: `path.rs` has no position of any stage and the data has none. In a frame of 840
by 470 dots or more the stages fall from the top left to the bottom right, more gently over
the description's corner; in a smaller one (1280×720, 1600×900, a phone) they stand in two
rows, the second walked back: on a shorter or narrower descent the box of the picked one
lies on the words of its neighbours. In it the face of whoever is met there (the bundle's portrait of the
creature: `medal::MET`, a picture's choice and nothing more; a stage without one shows the
ability its pass opens, else the glyph of its kind); round it a ring: green and ticked when
done, red in a gold halo where the character stands, dark with a padlock over a dimmed face
when another comes first. Under it the name and what it gives. Between them a green line
where the way was walked, red dots to the present stage, brown ones from there on. The picked one
stands in a box, narrow round the medallion on the descent, where the name of the stage
before reaches in. Where the way passes from one place of the world into another a dotted line says so ("Town", "Dungeon":
the stages' `zone`). A plate says "You are here" over the present stage, or "Your next stage"
when that is in another place than the character. *After the Rite* (`journey.after`) is a box
at the end, dim until the build is bound: the pack's `after` rows, in the table's words.

**The picked one** (as it opens: the stage asked for, else the one the character stands at,
else, with all done, what comes after): "Stage 3 of 7 · Now", "· Done" or "· Opens after the
Gate.", in two lines where one would run under the face; its name, its task
(`stage.<key>.do`), its face; what it gives, with the ability
these hands would get and that ability's line; how it is won (`stage.<key>.win`: true of
every body and naming no key; under it, where the trial asks for an own part, the sentence
the tracker says of taking part); and where. **Where** is the map's word (`gm_goal`, never a
coordinate): the stage's own mark in this map with how far, or "Here"; for a stage this raid
can no longer give (START.md 5) the way out with how far ("Town · 72 m"), its task then being
the tracker's ("The Hall fell without your part. ...") and its *To win it* when the dungeon is
new, without how it is earned; else the place of the
world it is in and how far the way there is (the mark `to:<zone>`); else, in a map with
neither, that Travel takes one there. The Rite is at an altar: the altar of the map one
stands in counts, whatever place the pack names. With the Antechamber's fight won and its wash
left (`HudState::part_of`, `over`) the task is that act (`stage.<key>.do_2`) and the place is
the shrine, on the map and under the marker as in the objective. Small print goes first where
a frame has no room for all of it, so what a stage asks for besides its fight is said in how
it is won and not in the small print.

**Show me the way** (`journey.way`, the lead button, Enter): the map goes, the objective and
the gold marker are that stage's, and a line says what to follow ("Follow the gold marker to
the Dungeon."). In a map with no mark for the way it opens the card of the ways out (4.7) on
that place. It is off for a stage that is done and for one that another comes before, and says
which; for what comes after the Rite it is *Travel*, off until bound.

**The keyboard alone**: the arrows walk the way, each to the neighbour that lies its way
(down goes on and up goes back where none does), Enter is the picked one's button, Tab reaches
every medallion, the box and *Close*, Escape closes.

Rejected: the mockup's glyphs in the medallions (they were placeholders; the faces say whom
one will meet, which is what a newcomer cannot know); a way shown to a stage that is shut (the
objective's line would name what cannot be done, and the room is closed to the character);
"You are here" at the Gate while one stands in the town; positions of the stages in the data
(a new stage would need a hand to place it); the card over a drawn HUD (at 1080p its plates
stuck out round the edges).

### 4.5.3 The weapon rack (2026-12-25)

`E` at a rack of the practice ground (`rack.rs`, `app/rack_view.rs`, screen name `rack`; START.md
3.3): the prompt "Try a weapon" stands wherever the zone lends (`control::is_rack`, a stall's
reach less a step, 88 units of its 120, inside a `gm_area` with `practice`): whoever is offered the rack is still
in its reach when the ask arrives. `E` asks the zone what hangs there (`PracticeAsk::Look`)
and the window opens on the answer; in a fight, or too far off, the zone's sentence is a toast.

**The shelf** (`rack.thing.<template>`): every weapon and off-hand piece the content has, six
across, its picture in a slot and its name under it, all of it in sight at once: a list that has
to be scrolled is no use to a finger, which has no wheel. What the hands cannot take now hangs
last and dim. The arrows go from thing to thing, a press picks, Enter or a second press takes.
**The picked one**: its picture and name, which hand it takes, its line, and every move it puts
on the bar with the move's picture (its own, else the weapon's: `goods::ability_picture`), name,
cell and sentence; the panel is as high as the wordiest thing needs, whichever is picked. For a thing of
another control style the inventory's sentence stands there instead ("First Person has no use for
Greataxe. It takes bows and guns.") and the way to it: *Change control style* (`rack.style`, `C`),
my character's window. **Take it** (`rack.take`, the lead button) lends it and the window goes: the
thing is in the hands, its moves are on the bar, its Signature with them. **Put it back**
(`rack.back`) ends the practice; off, with its reason, while nothing is lent. Escape closes the
window and changes nothing.

**While something is lent** "Practice" stands in gold by the own name, in the place of "Unbound" or
"Bound" (`hud.mark`). **It is said once each**, as a toast: when a thing is taken ("What you try stays
here."), when it is put back, and when the practice ends by itself, with why: one walked out of
the ground, died or travels, or changed to a control style that does not hold it
(`Practice::told`, tested); the hands' own "In hand now" is not said beside it. My character's gear
says whose moves the bar has then ("What the rack's Bow brings"). The lesson `teach.rack` says it once beside a rack (4.10).

**A rack reads as a thing to use from across the ground** (playtest C-36: walked past three times
and taken for scenery): its name stands over it from 30 metres as a signpost's does over its
boards (`HudMarks::racks`: racks side by side are one, a rack outside a practice ground has none),
and the journey's map says of Arrival and of the Yard what else is there (`stage.<key>.also`).

*Rejected:* taking at the first click with the window left open (what it brings is told before
it is taken, and the hands are looked at in the world, not behind a window); the own weapon as a
thing on the shelf (the rack has its like, which brings the same moves with every cell open); a
switch for the Signature (START.md 3.3).

A press on the prompt of the thing in reach, by a finger or by the Classic style's free pointer,
does what the prompt says (`App::on_prompt`): at a rack, a stall, a shrine, a door.

**A prompt that would be refused says so** (2026-12-26; `Prompt::why_not`). At a chest or a door
(START.md 5, "Doors") what `E` would be answered is known here from the fixture's state: the key
and the words are dim, and the zone's own sentence stands under them on the same plate ("Its
guards still stand.", "Locked. Its key lies in the Gate's chest."; one function each,
`gm_words::fixture`). `E` is sent all the same and the zone answers. What only the zone knows (a
blow two seconds ago, a mate who is not at the door) is its line in a toast.

**A stage its raid can no longer give** (2026-12-26; START.md 5, "Doors"; `Online::stage_gone`,
`hud_view/doors.rs`). When the room of the stage the tracker is on is down in this raid and the
stage is not the character's (the chest its creatures guarded is no longer `guarded`, the zone
tells no part of that fight, and it was down when this client first knew the place or has been
for five seconds), the tracker's task says so in place of what the stage asks ("The Warden fell
without your part. This raid cannot give you this stage."; "... fell before you came ..." for a
guest), its note says when the dungeon is new, no door is named as a step, and its mark in the
world and at the frame's edge is the way out (the map's goal `to:<zone>`). The altar's refusal
(`App::rite_missing`) says the same of the stage that is missing ("... The Rite waits for you in
a new Dungeon."), and the result card of a fight that did not pass ends with "This raid cannot
give it any more." and that note. Until 2026-12-26 the tracker went on saying "Kill the Warden."
beside his body and the altar "The Warden still lives".

### 4.6 Settings

A window (2026-12-24). *Volume*: 0 to 100% in steps of ten between a minus and a plus,
said as "70%" (a volume written by hand lands on the steps), and a box, *No sound*
(SOUND.md 3.2). *Mouse speed*: 1 to 10 between a minus and a plus, the ten steps of
`SENSITIVITY_RANGE` (0.01 to 0.20 degrees per count; a sensitivity written by hand is said
as the nearest step and stays what it was until a step is taken), and a box, *Invert mouse
up and down*, and a box, *Camera jolt on heavy blows* (on to begin with: FEEL.md 3.6); for who
plays the Classic style one more, *Classic: keep striking the picked enemy* (off to begin with:
MODES.md 5.7). A
minus or a plus at its end is off and says so. *Text size*: one of four
side by side, *Fits the window* or *Small*, *Medium*, *Large* (the scales 1 to 3; a file
that says 4 is shown as the largest; a size the window has no room for gives way, 3).
*World detail*: one of three side by side, *Fits the device*, *Low* or *High*: how fine
the maps' surfaces are drawn (`world_detail`; CONTENT.md 15.2); it holds from the next
place entered, and a phone is drawn at the low one whatever it says.
*Fullscreen*, a box (not in a browser: there it is a row of the menu, which asks the
page). Applied at once and saved within a second. Every button pressed on any screen
clicks (SOUND.md 3). The window's close button and Escape go back to the menu.

Rejected: the toolkit's slider for the two numbers (it prints its value itself, as
`0.07` and `70.00`: asked of the kit, `progress/toolkit-asks.md`); a switch of control
style here (the style is a build change of the character's window, live for an unbound
character since PR 118, and not a setting of the program).

### 4.7 The ways out: travel, the signpost, the doors

**A door is a door** (2026-12-25, the director; a player was asked twice at the Dungeon's
gate, and the barred stairs inside it did not answer at all). `E` at one goes through it
(`FromClient::Travel` at once, no card), and when the zone lets nobody through it says why
in a toast ("The Arena opens after the Warden or the Rite."). A door is a `gm_travel` of the
map, within its radius ("Enter the Dungeon", "Enter the Arena"), and a way out that is only
marked, a `gm_goal` `to:<zone>`, where the map has no `gm_travel` to that zone: the stairs
the Dungeon is entered by, "Back to the Town", from the mark at their foot up to the bars
(`Bsp::door_at`: within 3 m of the mark, or within 10 m and in none of the map's places).

**The list of places** is one card on paper (mockup 17) for two ways in: *Travel* in the
menu, and `E` at a signpost (a post the map's `gm_sign` boards hang on, within the stall's
reach: the corner says "Read the sign"). Opening asks the hub two things: the zones
(`ListZones`) and the account's characters (`Characters`), whose journey says what this
one has passed.

- **Rows**, a zone each (`travel.row.<zone>`): the place's name and what it is for, both
  from the words table (`place.<zone>`); at the right "You are here", "Your next stage",
  "Full", or who is there ("7 players", "Nobody there"). A row is 40 dots high (a
  name and two lines of small print), under a finger 48.
- **A lock is what the hub enforces.** A zone asks for trials (`ZoneSummary::requires`)
  and the hub lets in a character that has passed any one of them (`Hub::gate`). The card
  applies the same rule to the same two lists, so a row is locked exactly when the hub
  would refuse; it reads no second source (the journey's table says what the arena
  `needs`; the two agree since the rite alone opens it, 2026-12-24). A locked
  row is dim, with a padlock and when it opens, in the stages' names: "Opens after the
  Rite.", and for a zone that asked for either of two "Opens after the Warden or the
  Rite." (`ui.travel.lock_stage`, the names joined; three would read "a, b or c"). A trial the journey has no stage for is
  "Locked" and never shown as its key. Until the hub has said what the character passed,
  a zone that asks for anything is locked.
- **What is picked as it opens**: the place of the journey's next stage when that is not
  here; else the zone it was opened for (the journey's card names one); else the first
  place one can go to. Never a row
  that is shut (here, locked, full, not from a browser); none at all when every row is, and
  the panel beside then says "Pick a place to go to." (it was an empty box until 2026-12-25).
- **Beside the list**: the picked place's name and line, why it is shut if it is, and two
  buttons: *Go* (Enter, a double click on the row) and *Close* (*Back* when it was opened
  from the menu; Escape). Go is off for a shut place and for none, and says the same
  sentence the row does.
- **Going**: Go asks the zone being played (`FromClient::Travel`) and the card stays,
  saying "Travelling to the Dungeon..."; when the place changes under it, it closes. **A
  refusal is said in the card** (`FromZone::TravelRefused` goes to `Travel::refused`
  while a card waits for it; only with no card does it go to the HUD's lines), as the zone
  says it: the zone words what the hub answered (gm-server `zone/words.rs` `travel`:
  `said.travel_full`, `_locked_stage`, `_same`, `_no_browser`, `_closed`). Go is on again
  after one.

Not built: a picture of the place and the walk to it ("140 m on foot") of the mockup
(there is no picture and no route in the data); a mark of its own for each place (the
skin has a padlock and the "here" mark; the others have none); the doors of the dungeon
and the arena back to the town (their maps have no `gm_travel`).

### 4.7 What the game says: five lanes (2026-12-24)

Until now everything the game told a player while playing was a line in one stack at the top
middle (`Online::say`: `yard: engaged`, `loot (warden): core/iron`, `trial passed: ...`), in
the order it happened, each for nine seconds, cut to the frame. `notice.rs` replaces it: a
notice is `{ lane, priority, id, ttl, payload }`, and a lane is a place on the screen with
its own life (START.md 13, mockups 05 to 07):

| Lane | Where | Shows | Life |
|---|---|---|---|
| card | the middle, the world dimmed | a card its owner draws in the slot (the trial's result, death, the rite) | until answered |
| banner | first in the toasts' lane, top right under the tracker (since 2026-12-26, below); under fingers, who have no such lane, the upper middle | one at a time, four waiting: an unlock, a stage done, the place's name on arrival | 5 s; a place's name 3 s, an unlock 8 s |
| teaching | over the hotbar | one lesson, its keys drawn as keys | until done, or 20 s |
| prompt | under the aim, right of the own body in third person | the thing in reach: its key, its name, what the key does | while in reach |
| toast | the right edge, under the tracker | three lines: bought, loot, a refusal with its reason, a heal from another | 5 s |

The rules, each held by a test of `notice/tests.rs`:

- **A notice waits for its lane.** Among those waiting the higher priority is first, equals
  in the order they came; nothing cuts what is up, least of all a card. Past the lane's line
  (four banners, eight toasts) the least urgent, latest one is dropped: the chat log has it.
- **The same id is not said twice.** A toast said again while it is up is counted (`×2`),
  takes the newest words and stays its five seconds again; a banner or a card that is up or
  waiting stays as it is.
- **A lane's clock runs only while the lane is drawn.** With a window up (the menu, the
  bag, a page) only a card is drawn; under a card, only the card; before the body is in the
  world (4.4: the first snapshot) nothing. What was not drawn has its whole time when it is.
- **What is about the place goes with it** (2026-12-27). Whoever says a notice says whether it
  is about the place one is in (`Notice::local`, `App::toast_here`: who killed you and when you
  get up, a room that fills again, why a key, an order or a door did nothing here, who asks to
  trade, the place's name) or about the player (bought, earned, what is in the hands, the way
  to go). At the next zone's Welcome the first kind goes, up or waiting, with the line over the
  bar (`Notices::in_another_zone`, beside `HudState::in_another_zone`); the chat log keeps it.
  Until then "You get up in 3 s." was still read in the Town by one who stood there whole. A
  line of the zone's own (`Notices::echo`) stays its five seconds: "You are taken to the Town."
  is read on arrival. Who killed you and when you get up goes in the same zone too, up or
  waiting, as the body gets up (`Moments::rises`): with a window up the lane's clock stands, and
  it came up whole when the window was shut, long after.
- **What happened is in the chat log too** (5), once, as the game's own line
  (`Chat::told`): a toast and a banner when they are said, a card by the line its owner
  gives it. A prompt is of the moment and is not; nor is a lesson (4.10), which is no event
  and stood beside its own copy in the log. The other way round, a line the zone itself says in the chat (an
  answer, a refusal: `ChatFrom` from nobody) is a toast as well (`Notices::echo`: the log
  has it already, as the zone said it).
- **Words.** A notice is a sentence of the words table or a server's own, which
  is one of the table as well (WORDS.md 5.4); `{k.action}` in either is
  filled from the action map for the style played and what the hands are on (`App::toast`,
  the lesson's lane), and a lesson's and the corner's keys are drawn as key caps.

**The news is a toast, top right** (2026-12-26). Josip: "The center of screen messages
about progress in dungeon or quest should be a toast in right upper corner". Where a frame
has a lane of toasts (every one but a phone's), the banner that is up is drawn as the first
of them (`notice/draw.rs`, `news`): a toast's plate at the top of the lane against its right
edge, the kind of news, the name and the key in the first ink, then the sentence and what
is done and next, wrapped where the lane ends. The toasts hang under it. It says as much as
the toasts that are up leave it room for: all of it, or the kind, the name and the key, or
the name and the key (the chat's log has the whole line; in a frame as low as 1280×720 a
third toast of two rows has no room under it for the news's seconds). It is still the
banner lane's notice: one at a time, its own seconds, withdrawn by its id, and on the
record as `notice.banner` with all its words, so a script that waits for one finds it. The
picture of a new skill and its key cap are not drawn in a toast; a result's card has them.
**Not changed: the cards** (a stage's result, death, the rite), which stand in the middle
until answered. Under fingers nothing changed.

**The count** (2026-12-26). Josip: "Also i want to have a damage dealt and healing done i
can sve for fight or full dungeon. This can be toggled in menu,settings". Read as "see",
and kept in the log too. `Settings::meter` (a box on the Settings page beside the
keyboard's, "Count damage and healing", off to begin with, not under fingers) shows a plate
on the foot of the toasts' lane, which then ends over it (`notice.meter`):

```
Fight  1240 dealt  310 healed
Town   58700 dealt  11200 healed
```

The first row is the fight that goes on, or the last one fought; the second the whole stay
in the zone, under the zone's name. A fight is the blows of the own hand, the blows on the
own body and the healings of the own hand with less than eight seconds between them (the
eight seconds the HUD's plate keeps whom one fought); the next begins at nothing. Dealt is
what `FromZone::Hit` says the own hand took off somebody's health; healed is what
`FromZone::Healed` says it gave back, to the own body too (a rest is no healing). As a
fight ends, and as the zone is left, the sums are said in a toast and so in the chat's log:
"Fight over: 1240 damage dealt, 310 healed.", "Dungeon, in all: 58700 damage dealt, 11200
healed." (`app/tally.rs`). The count is kept whether or not it is shown, so switching it on
in a fight shows the fight. Open: the squad's part and the party's are not counted; nothing
is written to a file.

Where the lanes stand is a `HudLayout`, in pixels: `HudLayout::of(size, scale, touch)`
places them as the mockups do (the banner 75 dots from the top, in the frame's middle;
toasts 150 dots down against the right edge, as wide as the banner's room leaves them (234
dots at 1080p, 218 at 1440p, never over 300; a longer line wraps); the lesson
standing 98 dots over the foot; the prompt at 61% across and 59% down, 50% across in first
person), and the HUD moves an anchor by writing its field. A phone has its buttons at the
right edge: no toasts there (the chat plate has the line) and no corner plate.

**A low frame** (under 760 dots wide or 440 high: 1280×720 is 640 by 360) has no room for
the mockup's places once everything speaks at once (its 720p proofs have the prompt over
the lesson), so there the lanes share the frame by rule, and a test holds them clear of
each other and of the mockups' plates at all eight sizes: the banner hangs under the own
plate, as near the frame's middle as the tracker's column lets it (between the two plates
there is no room for the widest under 768 dots); toasts keep to the tracker's column (190 dots) from 152 dots down
to the lesson's top, and one that would pass that foot is not drawn (the chat plate has its
line); the chat plate stands over the lesson's strip in the left column, two rows while its
line is closed; the prompt keeps between the chat plate and the toasts' column and never
under the lesson; the lesson has the frame's width to itself. While a lesson is up there the
chat plate folds away (`Chat::folds`), unless the line is open or a person has spoken in the
last twelve seconds: the game's own lines can wait, somebody who speaks cannot. Where the
HUD lifts the strip over the statuses' row, the prompt, the log and the toasts' foot rise by
as much (`HudPlaces::lanes`; "Read the sign" had lain on the strip on a phone).

The chat plate itself is drawn in the room these lanes give it once the HUD has moved them
(`App::lanes_at`, `HudPlaces::lanes`): beside the hotbar, as wide as the bar's first name
leaves it (down to 150 dots, under which it stands over the bar). Until 2026-12-24 it was
drawn in the mockup's 215 dots whatever the bar did, and at 2560×1440 (853 dots) lay on the
first cell's name. With the line open the log reaches up to the squad's plate, or to the own
one with no squad, and no further (`HudLayout::chat_top`; until 2026-12-25 it lay over the
squad, whose state is what one looks at in a fight). On a phone the squad reaches down into
the closed log's room: that starts under it, and takes the lesson's strip while there is no
lesson (`HudLayout::log_under_squad`).

**What goes where today.** Toasts: a refusal of the zone's (an order, a build, a report,
a wearing; a travel only when no card asked for it: 4.6 says it in the card), the zone's
own lines in the chat, something bought, forged or worn whose window is no longer up, what
a fight gave (`loot.*`), what is in the hands after a change of gear, an invitation to a
party and a request to trade (`said.party_invited`, `said.trade_asks`: chat lines with a
literal `P` until now), the game master's grant, a stage passed again, a role's trial. A
banner: the name of where one newly comes to (the place of the journey one stands at, by the
map's `gm_area`: a new character reads "The Yard"; else the zone's), the first blow, a skill
unlocked. On land (2026-12-25, WORLD.md 8) the zone that is named is the land's own, the
one the body stands in, and not the process that runs the land: its name is said when the
body has walked four metres past the zone's line, once on entering (on the line it is
where it was), and the corner's line and `game.zone` say the same place. A card: a
stage's result, the own death, the rite (4.8). The prompt: the shrine,
the forge, the smith, a signpost or a door (4.6), a stall (`use.*`, `person.*`), a
campfire with the key that sits. **An encounter's state is not said at all** (`yard:
engaged` was the most printed line of the old stack and told a player nothing). The
ledger's own words for a trial (`Standing`'s and `Failure`'s) go to the program's log and
not to the screen: its card says them in words (4.8). What a window says of its
own button (the inventory's, the smith's, the people's notes) stays in the window.

On the record (3): `notice.prompt`, `notice.teach`, `notice.banner`, `notice.toast.0` to
`.2` and `notice.corner`, each with the whole line as its text, and `game.zone`, the name of
the zone the body is in, whether or not a plate says it (9). `GM_NOTICE_DEMO=1` on a desktop
client fills every lane from the words table once the body is in the world: the page the
lanes are judged on, as `GM_UI_GALLERY` is the kit's.

Rejected: toasts over an open window (a window says its own answers where the button was
pressed, and a refusal is never only a toast: START.md 13); a notice that cuts in (a banner
replaced after one second is read by nobody); the lanes on the HUD's own canvas calls (they
would not be on the record: no script and no words' lint would see them); clocks on the
wall's time (a banner would run out behind the bag).

**1440p (2026-12-24, the owner's screens).** 2560×1440 is 853 dots at scale 3, between the
two layouts: the banner hung left of the middle there (its own 460 dots' room, between the
margin and the tracker, had the middle elsewhere) and the chat's plate stood on the first
cell's name. The banner is now placed by the frame's middle in every frame and only slid
where the tracker stands in its way, the chat's plate ends where seven cells begin, and
2560×1440 is one of the sizes every screen's layout test runs at (`ui::tests::SIZES`).

### 4.8 The cards, and the banner of an unlock (2026-12-24)

What the game says at its moments (START.md 7.3, mockups 07, 08, 09 and 18), on paper.
`cards.rs` holds the cards that are up or wait for the card lane, `app/moments.rs` makes
their facts of the zone's messages and carries out what they ask, and each card is a file
that draws facts and decides nothing: **a number on a card is the zone's** (`TrialResult`,
`Death`, `RiteCard`), never the HUD's.

| The zone says | The player gets |
|---|---|
| `Journey` with `arrival` new in it, after a blow | a banner: "Your first blow", and the way to the Yard (it is no fight and has no verdict) |
| `TrialResult`, a stage's first pass, fought alone, that opens a cell | the unlock's banner says all of it: the skill, its key, its line, what was paid, what is next (the Yard) |
| `TrialResult`, any other first pass | the result card, with the unlock on it when one follows |
| `TrialResult`, a stage passed before | a toast: done again, and that it pays nothing |
| `TrialResult`, not passed, of a stage not passed before | the result card: why, what to do, when it can be fought again |
| `TrialResult` of a role's trial (COMPANIONS.md 11) | a toast, to the bound only: a newcomer who felled the Warden is not told of four tests nobody spoke of |
| `Death` | the death card; in a zone the journey has no stage in (the arena), where one is back in the fight in three seconds, a toast |
| `Rite(Ok)` after `E` at a `gm_altar` | the rite's card (`Rite(Err)`: said on the card that asked, else a toast), then the rite's scene (`Scene`, 4.11; below), and at its gift `Bound` and `Unlocked` as one banner. A card that is not `ready` is a toast that names what is missing (`gm_words::order::rite_waits`), one with nothing left to do a toast too |
| `RiteLate` | the card goes and a toast says that the answer is still to come: "Not yet" could not keep its promise any more. `Bound` raises its banner whenever it comes |

- **A card takes the pointer and the keys**, stands alone over a darker world (windows and
  the chat's plate wait under it) and waits itself while the chat's line is open. It is
  answered by its buttons, by Enter and by Escape, and by nothing in its first half second:
  the blow that won the fight is not an answer.
- **A result waits for calm** (`cards/later.rs`). A squad runs on into the next room, and a
  card that took the keys there killed its reader: it comes when no encounter one is in goes
  on, the body stands and nothing was struck either way for 2.5 s. While another fight goes on
  a banner has the news, once, and once more with the skill when the unlock's word comes: it is
  good for that fight. The card takes the banner's place when it comes, so nothing is said
  twice in a row; in the moment after a last blow nothing is said that the card says at once.
- **Every pass says what it paid**, in words and numbers with the things' pictures
  (`cards/pay.rs`): the coin, the bandages, the shot, from `TrialResult::reward`, which is
  what went into the inventory. **Where it paid none it says why**: the stage pays no coin,
  the bandages were full, it was passed before, or the account's coin went to another
  character, in the zone's own sentence (`Trial::detail`, ECONOMY.md 9.2). What the fight
  itself gave (`Loot`) stands there too.
  Those things have the inventory's own pictures, and a line says what they are for
  (`stagecard.dropped_for`): three bare names told nobody what he had won.
- **What counted** is said without its threshold, in the sentences the tracker and the zone
  say it in (`gm_words::part`): by what most of the own work was ("This fight counts for you:
  you struck them."), that the last blow was one's own, or that the venom was washed off
  where the stage asks for that. Where the share alone would not have done, the acts that did
  (`TrialResult::acts`): "You healed 9 times. That makes it yours."; and where nothing did, how
  much he has and how much is enough. These lines stay over the table. **"Who did what"** unfolds one table, the player's row first,
  always, on a band of its own, at nothing as well: what each did in points of health (damage,
  guarding, healing, and helping where anybody helped: `TrialResult::side`), which are all of
  his work, and his part of the whole, a column that adds up to 100% and says of the player
  what the tile above says. Where his own blows wounded his own side (they do, by the game's
  rule: `TrialResult::own_side`) a line under his row says so and by how much; it is no work.
  (Until 2026-12-25 the player was not in it, and a line under it
  split his own 3% into another hundred: two sets of percentages of which nobody could know
  what they were of.) It replaces the lower half, so nothing moves under the pointer.
  "Journey" puts the card away and opens the map on its stage.
- **Not passed says why and what now**, by the zone's facts: the squad had won it before one
  was in it (`NotThere`) or did the work while one stood by (`OwnShare`), what would have
  counted for this body's role (`TrialResult::role`), and when its keepers stand again
  (`TrialResult::back`, counted down while the card is read; never the creatures' own number
  of the pack). A part under half a per cent is no number: "0%" read as an insult. **"Try
  again"** is the gold button when they stand there or are back within a minute, else "Go
  on". A stage that is won and waits for its wash has no card: the tracker says what is left,
  and the card comes with the pass, at the shrine.
- **The death card**: how one died in a sentence, up to three last blows (a log the client
  keeps itself of the `Hit`s, the ticks of one bleed being one row), what to try (the zone's
  `Advice` by its code, then the creature's own `tip`; "a guard stops that" in the words of the
  guard the body has, as the Sparring Master asks it: who blocks holds, who parries taps just
  before the blow, who has none reads the lesson's "Step back"; the bandage by the key of the
  cell it is in, as the lesson names it). **An advice is given only where it is true of the
  blow that killed**, which the content is asked, not the creature: a blow no parry turns is
  said to be one, "leave the marked ground" only of an area that marks it before it lands, a
  creature's `tip_<status>` in place of its `tip` only when that effect was the last blow.
  Where no ability is known to be the blow's it has to be true of all the killer's that can
  be (`death::blows_of`), else the `tip` or the default stands alone. Then where one gets up
  and when. "Get up" is off, with its reason, until the zone's timer is over or while a fight holds its
  dead; Close puts the card away before. "Change my build" is there while unbound. The zone
  does not say which ability a blow was of: it is one the zone's snapshots had its body
  acting in the two seconds before (the newest of them, when the `Hit` comes; the picture is a
  render delay and a frame behind), and for the killing blow the one that can have dealt what
  the zone says it was (how it was delivered and its kind of damage). Where none fits no name
  is given. The list is filled as a `Hit` comes, whenever its spark and number are drawn: the
  `Death` may be the next word.
- **The rite's card**: the hub's copy of the build in plain words, the form the Essence
  takes in which weapon (one of a kind, four at most to choose from), what cannot be
  undone, and a box to tick. "Bind this build" is off until it is ticked and never pressed
  by Enter from where the keyboard starts, which is "Not yet"; "Not yet" asks for nothing.
  A refusal is said on the card and clears the box. The card of one who bound without an
  Essence and comes to wake it speaks of the weapon alone (its build is fixed: it was
  asked "I have played this build, and I keep it" again), and one with nothing to wake (a gun)
  says nothing of a weapon it would stay in. Until then his signature's cell names the altar,
  not the Rite he has performed.

- **The rite's scene** (2026-12-26; START.md 3.2, LOOK.md 13.14, 4.11 here): the zone plays the
  row `rite` and says so (`Scene`) before `Bound`. What `Bound` and the `Unlocked` after it have
  to tell, the unlock's banner and the lit cell, **waits in the scene that is watched and is
  told at its `gift`** (the row's last moment), or as soon as it is watched no more: he looked
  away, a blow ended it, the zone was left (`after_the_scene`, `app/moments/scene.rs`). With no
  scene watched as `Bound` comes (the zone showed none: the word came late and he had gone from
  the altar, somebody fought), they are told at once. Results and news wait as for any scene
  (`Now::Busy`). On the record the screen is `scene`, and the name is its one line. Until
  2026-12-26 the client played the three seconds alone (`act.rs`, the screen `act`).
- **What other weapons wake** (`rite.others`, 2026-12-25): a small button in the form's box puts
  the table of `RiteCard::others` in the build's place, as high as it, so that nothing moves under
  the pointer; pressed again it is the build. The form's name has "Ready again after 30 s, hit or
  miss" beside it, by the pack's cooldown.

On the record: the screen's name is `result`, `death` or `rite` (the rite's scene: `scene`), and the ids are
`result.go`, `.who`, `.journey`, `death.up`, `.build`, `.close`, `rite.bind`, `.not_yet`,
`.tick`, `.others`, `.weapon.<template>`.

Rejected: the mockups' "a quarter of the damage" (the rule is that one took part); a card
for the Yard (nobody fought beside one: a banner says it while one plays on); a number for
the threshold on the card of a fight that did not count (it read as an insult: "0% of your
party's work"); the ability last seen as the one that killed (a slow frame saw a cutthroat
at the stab after the cut that killed: "Rising Stab, 4 Slash damage").

Read by Gemini 3.1 Pro (2026-12-24, the code alone): five findings, three taken: a stage
fought again and passed before its first result was shown kept the failure's card and hung
the skill on it (`Later::wait`, `raise_result`: the last result of a stage is the one that
stands); an Essence awake already could have been asked into another weapon
(`rite::Facts::choice`). Not taken: that leaving a zone should clear the banners too (they
are of the player, not of the zone: 4.7), and that a refill's size may pass a stack's cap
(the hub caps it).

### 4.10 The lessons (2026-12-24)

What a newcomer is told while playing: one sentence with its key, the first time a thing
matters, one at a time, in the teaching lane (4.7), and never again for that character
(START.md 7.3). There is no tutorial mode, no window and no stop: a lesson is a strip of
paper over the hotbar, and the game goes on under it.

`teach.rs` is a table, `LESSONS`: a row a lesson, with its kind, what makes it due, what ends
it and its rows of the words table (`[teach.*]`; a row for each style and for a finger where
the hands differ). What they are judged by is `Facts`, read from the client's state each frame
(`app/lessons.rs`): kinds of things (a creature that only stands, one that fights and how far
it sees), the bar's cells, the pools, the journey. **Nothing names a place of a map**, and a
test holds the rows to it: a new town is taught by the same table.

**Which one is up** (2026-12-25; the first that was due in a newcomer's order until then, and
the lessons he needed first came last). A lesson has a moment, and **of those whose moment is
now, the one whose moment passes soonest is said**; the table stands in that order: what cannot
wait, what the hands need for anything at all, what a fight brings with it and takes away
again, what is as true in a minute.

| Lesson | Kind | Due | The act that ends it | Says (Action, a keyboard) |
|---|---|---|---|---|
| `kit` (urgent) | fight | in a fight, under 60% health, a kit on the bar | the kit was used | You are hurt. `F` to use a Bandage. It gives health (HP) back. |
| `guard` (urgent, the hands') | fight | a creature near swings at the body, or a fight beside one that sees it | a blow taken on the guard; a parry that turned one; read, with no guard | Hold `X` to guard, or step out of the red shape before the blow lands. / Tap `X` to guard just before the blow lands, ... |
| `look` (the hands') | fight | the first frame | a hand turned the view 8° (the view turns by itself as well: to another style's height, to whoever taunts); in Classic a drag of 24 dots or any turn of the wheel, whatever the camera could do with it | Move the mouse to look around. (Fingers: Drag on the right half of the screen to look around.) |
| `move` (the hands') | fight | the first frame | walked 3 m | `W A S D` to walk. `Space` to jump. (to dash, for the body with Dash. Fingers: Drag on the left half of the screen to walk.) |
| `attack` (the hands') | fight | a creature that only stands within 25 m, else the nearest enemy; at the Arrival (on the journey, no blow struck) a dummy alone, since the Sparring Master refuses whoever has not struck one (2026-12-31, TB-240) | the own hand landed a blow in this style | Walk up to a training dummy. `LMB` (left mouse button) to attack it. (Aim at it, for what shoots; the scope, for a gun that has one and an aim over 8 m off; after a blow that met only the air: That missed. Go right up to a training dummy, then `LMB` again. Classic: Click a training dummy to pick it. Each click after that is a blow.; with somebody picked: Click it again: you walk up and strike. Every click is one blow.) |
| `own_side`, `own_side_again` | fight | a blow of his wounded one of his own; the second, the third such blow of one fight | read | That was Mender. Your blows wound your own side. |
| `weak` | fight | a blow's number said "Weak!" or "Resisted" | read | "Weak!": your element hurts this enemy more. The icons at the top say which. |
| `reload` | fight | First Person: the gun reloads | read | The gun reloads itself after its last shot. ... |
| `cleanse` | fight | a harmful effect with over 3 s to go, a shrine within 30 m | washed there; read | You are Bleeding. Go to the shrine and press `E` to wash it off. |
| `harm` | fight | the same with no shrine near | read | You are Bleeding. The red plate over the bar says for how long. |
| `stamina` | fight | under 30% | read | The yellow bar is stamina (ST). It fills again when you pause. |
| `body_skill`, `second`, `weapon_skill`, `signature` | fight | the cell is open and an enemy (a dummy is one) within 12 m, 25 m for what is aimed; the first after the first blow | it was used | `RMB` to try Shield Bash, your second move. Use it up close. (The second sentence is by what the ability does in the content, `How::of`: up close, out in front of you, at an enemy, at the one to heal, at your side, all round you, on you alone, no aim; in Classic by whom one has picked as well: Then click where your side stands. / It goes to the one you picked. What does the own side good has its moment when one of it is wounded within 25 m.) |
| `next_target` | fight | Classic: two that fight see the body | the key chose one | `Tab` picks the next enemy in sight. |
| `rest` | peace | health under 85%, nobody near who fights | sat down; a bandage used while it stands | You are hurt. `Z` to sit until it heals, or `F` for a Bandage. |
| `mana` | peace | under 60% | sat down; read | The blue bar is mana (MP). `Z` to sit down: it fills only then. |
| `rack` | peace | since the first blow, within 10 m of a rack that lends (4.5.3) | its window was open; read | `E` at the rack to try any weapon. What you try stays here. |
| `objective` | peace | a goal over 8 m off has stood 3 s since the first blow, and he has not gone toward it | came 6 m nearer to it, or had the way shown on the journey's map; read; at the goal | What to do next is at the top right. The gold marker shows where. |
| `build` | peace | a stage that opened something was passed, unbound, he stands | my character's window was open on the build | You are unbound: until the Rite, `C` changes your points and elements. |
| `altar` | peace | only the Rite is left, and an altar is within 30 m | the altar was asked (`E`); read | `E` at the altar begins the Rite. No hurry. |
| `journey_map` | peace | the same, once `J` opens the map | the map was open | `J` opens your journey: every stage and what it gives. |

- **What is done is done**: every frame every lesson's act is looked for, before its moment,
  behind a window, while another lesson stands, and it is struck off; no other act ends it. The
  journey's map opened by its button is the map opened. (A test does every act early, and every
  act but its own.)
- **In a fight only what is about it is said** (`Kind`). A fight is (`App::in_a_fight`): blows
  traded with somebody who fights, or one swung at the body, in the last four seconds; an
  encounter the body is in that goes on; a squad that fights. One of the other kind that stands
  when a fight begins steps back at once, whatever it had been up for, and is there again after
  it. (Until 2026-12-25 only the blows of the last four seconds were a fight: in the pause of
  one the build's lesson came up under a mace.)
- **The hands' own** (`look`, `move`, `attack`, `guard`) are had for each control style by
  itself (the marks `look.action`, `look.classic`, `look.first`): who changes his style is
  taught the new one from its first step, once, and what stood for the old one goes.
- "Read" is ten seconds of the strip on the screen, with nothing to do. Every lesson leaves
  after twenty (`TEACH_SECS`). The clocks run from the player's first touch on; they stand
  while a window or a card covers the lane, and when nothing was touched for a minute. (Five
  seconds until 2026-12-25: who reads touches nothing, so the strip stayed until he turned the
  camera, and nothing else was said behind it.)
- **The walk and the first blow are not had by their twenty seconds**: they come back fifteen
  seconds later until they are done; the guard twice more, and never by a guard that was up
  and turned nothing. Filmed as a newcomer plays it (a frame a second, 2026-12-24): he walks to
  three metres from the dummy, where the tracker says "Here", strikes the air, and the only
  sentence with the key was gone for good after twenty seconds.
- Peace is a second without a fight; one that is neither urgent nor the hands' waits for a
  second without a banner too: a lesson that did not flashed up between two blows, and the
  body skill's stood under "Your first blow".
- A lesson is up a second at least, and a second passes between two. One whose moment goes
  before it was up five seconds comes back with the next such moment.
- The urgent two take the lane from the others, the bandage from the guard; the guard's is
  over with its fight: it had hidden the second move's from a Sorceress who stood still beside
  the beaten master.
- **What the stages prove is not taught again** (2026-12-25: a character of nineteen minutes,
  logged in from another machine, beat the master and was told to move the mouse). As a
  character comes in, the journey the zone sends (the hub's word, the same everywhere) is
  held against the table: a first blow landed proves `look`, `move` and `attack`; a stage that
  is a fight proves `guard`, `body_skill` and `objective` too; a cell on the bar while one more
  stage was passed proves that cell's; a stage of the dungeon passed, the squad's card. It is
  proved for the style the character has now, unless this machine knows another style of his:
  the hub knows no other, and one taken here is new to him. The first lesson waits up to three
  seconds for that word. Everything else (the bars, the number's word, the build, the journey's
  map) no stage proves: it is said once on each machine. Rejected: the marks on the hub, for
  that remainder alone.
- **What each character has had here** is the settings' `taught` (8), by the character's name,
  thirty characters, in the browser's store too; a server that began again is noticed (the
  journey says no blow was ever landed, the marks have the attack's) and the marks of that name
  are dropped. A client that plays by itself (a script without the hub, `--autopilot`) has
  no lessons.
- A sentence draws a key as the bar does, `LMB` (`words::cap`; WORDS.md 2.14). It said "Left
  click" until 2026-12-25: one key, two names.

**The squad's card** (`cards/squad.rs`, 2026-12-25; a sentence of the strip until then, which
told a player nothing he asked: who are they, do I pay them, can I lose them, are they
players). The first time a character stands somewhere with companions the zone lends it, in
peace and with the place's name read: the three by face, name and role, what each does
(`companion.*.line`), and four sentences (one of them that his blows wound them too). Once a character (the mark `squad`); one who left
with the card up meets it again. It says that they cost nothing, and not "until the Rite": the
door lends them to the bound as well (COMPANIONS.md 3.2). Whom a player hired he knows. A
script that walks into the dungeon with a new character answers it (`wait screen squad`, `key
Enter`) or has the mark.

**A locked cell's key says where it is earned** (`Notices::answer_press`, 2026-12-25; nothing
happened at all until then): "Illusion Slash is earned at the Gate.", two and a half seconds
on a dark plate in the lesson's place, for a key, a mouse button and a finger, one press one
line: the next press's takes its place, and the lesson behind it waits with its clock. The
press goes no further (in Classic it had armed a cast that the next click could not do).
Rejected: a toast, which hangs at the frame's edge and is not drawn on a phone.

Rejected: the guard's lesson in one sentence for all ("Hold X to guard" is true of a shield
and a focus alone: every other weapon a body begins with parries, a tap of 150 ms); a lesson
that repeats the tracker on the way to the next zone, the unlock's banner or the prompt at a
thing; a lesson's line in the chat log; the marks on the hub (START.md 7.3: the client's); a
score for each lesson in place of the order of the table (nobody could say beforehand which
comes); a creature that sees the body as a fight (the Yard's masters see everyone who walks by).
An outside review of the table (Gemini 3.1 Pro, 2026-12-24, ten findings) gave the bandage
its place before the guard, the end of `cleanse` by the thing done, `stamina` and `mana` that
stay readable while the bar fills, and three sentences; not taken: a rest lesson for one who
sat before he was hurt, a shorter scope sentence (it fits), a lesson ended by the fight's end.

`rack` (2026-12-25): beside a weapon rack that lends (ten metres), in peace, with the first blow
struck; it ends when the rack's window opens (4.5.3), or read.

Waiting for what they teach: `teach.styles`.

### 4.11 A scene watched (2026-12-26)

A scene (docs/SCENES.md) is the zone's: it picks a cast, holds it, puts it on marks behind a
short dark and plays a row of the scene table. What this client shows of one in whose cast
its own body is, is the player's (`scene/`, `app/moments/scene.rs`): **a function of the
row, what the zone said at its start (`FromZone::Scene`) and the time**, so that a slow
frame skips pictures and never a beat, and the bench (BUILDING.md) plays the same code on a
stepped clock.

- **Its time** is the tick the world is shown at (`Shown`, a double) less the staging's
  tick: the pictures are in step with the bodies. Before 0 it is the lead: the dark comes
  down over the view he had at the call (the camera stays where it was then), and his body
  is drawn where it stood. **The two cuts are made in a whole dark however the frames
  fall**: the first frame from the staging on and the first past the end are black (a
  row's dark is whole at those two moments alone; at twelve frames a second the scene's
  first frame was otherwise seen at 0.58 dark: measured on a stage, 2026-12-26).
- **At the call** the keys held are let go, every window and the chat's line are shut, a
  card that is up waits under the scene (`card_up` is false while one watches) and results
  wait as they do for a fight (`around` is busy).
- **While one watches**: the world from the shot's eye (chosen once a shot by
  `gm_core::scene::stand`, against the map, the cast as the zone placed it and every other
  living body that is drawn; where no stand sees the scene, from his own eyes), the lens
  the shot's, a First Person body drawn whole; the two bars, the dark, the row's words; the
  row's effects, cues and things in the air; the own body on its mark in the row's stance
  (`place_at`, `stance`: the zone's functions); **no HUD, no rings, no names**; and of the
  other bodies only the cast and living creatures (`others = "hidden"`, the row's default:
  other parties' players and companions and every dead body are not drawn). The frames sent
  are neutral and carry the mark's yaw.
- **The way out** stands in the lower bar's right end from the row's `leave_from` (0.6 s
  from the call) on: the cap `Space` and "Look away" on a keyboard, a button "Look away"
  under a finger. `Space` or `Esc` leaves (the hint teaches the key that does one thing
  everywhere: in a browser's tab `Esc` also drops the pointer lock); in a browser a lost pointer lock is `Esc` already (4.5), so it leaves and opens
  no menu; under a finger the menu's button (a phone's `Esc`) IS that button for as long as
  one watches, and the sticks and the other buttons are away. A press before `leave_from`
  does nothing: the finger that pressed `E` does not throw the scene away. Leaving is the
  client's at once (the eye from behind the body as the scene has turned it, the HUD and
  the windows back) and is told to the zone (`FromClient::SceneLeave`); the body keeps its
  mark, the frames stay neutral, and a line says why he does not walk ("Your party is
  still watching.") until the zone's `SceneEnd`. What waited for the scene's gift (the
  rite's banner, 4.8) is told to him then.
- **The end.** `SceneEnd { Done }` comes about a tenth of a second before the picture has
  run out (the world is shown that far behind): it frees the keys, and the picture closes
  by its own clock, into its own dark. Any other ending (`AllLeft`, `Danger`, `Cut`,
  `Empty`) ends the picture with it. A word of the end that never comes holds nobody: two
  seconds past the row's length the client lets go by itself. The style's camera starts
  anew behind the closing dark (`Rig::forget`), looking the way the body faces.
- **Where words stand** is the beat's (`high`, a share of the screen's height; 0.73 where
  the row says nothing): a door's name stands over its open mouth, at 0.30.
- The screen's name for a script is `scene` (`wait screen scene`); the way out is `#scene.leave`.

Not here: a setting to skip scenes already seen (the zone plays the row's `again`); a clip
by key over a stance (no row has one); a sound at a place (the mixer's one public call
plays at the listener, as the rite's chime does). The words: `scene.leave_key` (the
hint's key, a `{k.NAME}` token), `scene.leave` (the word beside it and on the button: the one
row to change for another word), `scene.held`.

Rejected: a new button for fingers (`touch::Button::Skip`: the menu's button is Escape on a
phone already, and one variant less in the action map); a fade of the words by their own
alpha (the toolkit's inks are whole: going, a sentence dims in two steps); ending the
picture at the zone's `Done` (it cut the closing dark in half: the spec's review, B9).

## 5. Chat

`Enter` opens a line at the bottom left; `Enter` sends it, `Escape` drops it. The log stands
on a plate of its own there (since 2026-12-24, mockup 05: 10 dots from the left and 12 from
the foot, 215 wide; in a frame under 760 dots wide or 440 high over the lesson's strip, 128
dots up and 200 wide, two rows while the line is closed: 4.7), in the small face. A message
is shown whole or not at all (its first row says whose it is); the newest alone, where even
it has no room, as far as it goes. While the
line is open the keys are text and the body stands. A line is 1 to 200 characters after
trimming. The field takes what the font can draw; whatever else another client sends is
drawn as `?`, and the zone relays nothing that cannot be seen (a control character, a
zero-width or a directional mark).

The log shows `name: text` for 12 seconds per line, the last 8 rows, and the last 30 while
the line is open (fewer where the frame has no room for them). A line of the zone itself (a
refusal, a notice) and one of the game on this side of the wire (everything the lanes of
4.7 show: `Voice::Game`, which is not "the zone's last word" a page may show beside its
button) are marked `* ` and drawn in another colour (the dim ink since 2026-12-24; the
warning's red until then, when every such line was a refusal): no name can begin with a star (7), and a long line's later rows are
indented, so nothing a person types can look like a line of the zone or of somebody else.
One message takes four rows at most.

`/ignore NAME` stops showing that player's lines (kept in the settings, matched the way
names are kept apart, 7; only what a player can be called is taken); `/unignore NAME`
undoes it; `/ignore` alone lists them. Speech cannot be reported (ANTICHEAT.md 5): not
hearing somebody is what there is.

The zone (PROTOCOL.md 8) **checks what it relays**, in the connection's own task before
the zone's thread sees it. An **account** may say **5 lines in 10 seconds** (a bucket of
5, one back every 2 s; its characters share it, and a connection that comes back finds
it as it left it); a line over that, and a line that is not one, is answered to its
sender alone and not relayed. Thirty refusals that are not yet forgotten (one is, every
ten seconds) end the connection ("flooding the chat"): somebody who overruns a line now
and then never gets there. The zone as a whole relays at most 10 lines a second (a burst
of 30) and tells a sender whose line that cost; chat is the one thing a slow receiver's
queue drops, from half full. Chat goes to everybody
in the zone, as before.

**Channels (Phase 12, PARTY.md 5).** `/p TEXT` says a line to the party, `/w NAME TEXT`
whispers to one character anywhere in the game, `/r TEXT` answers whoever whispered last
(`/r ` turns into `/w NAME ` on the line as it is typed, so that whom it goes to is seen
before it is sent);
`/invite NAME` and `/leave` are the page's buttons as words. A line that begins with `/`
and is none of these is not sent, and the line says what there is. A party's line is shown
`[party] Ana: text`, a whisper `[whisper] Ana: text`, one's own as it went out `[to Bojan]
text`, each in a colour of its own; a name cannot begin with a bracket (7), so nothing
said aloud looks like one. They are chat: the same account's five lines in ten seconds,
the same checks, in the same task. They go through the hub to wherever the hearers play,
and are not counted against the zone's ten lines a second. `/ignore` holds for all of it:
an ignored name's lines and whispers are not shown, its invitation is declined by the
client, its request to trade is not shown.

**A whisper goes on** (2026-12-26). Josip: "In chat when whispering someone, then want to
continu conversation, the hitting enter again, it will open that whisper again. So i dont
need to write /w Iva or similar every time i wanna wisper. Returning to normal chat, i
should hit /s". After a whisper of one's own (by `/w` or by `/r`) the chat's key opens the
line with `/w NAME ` on it (`Chat::open_line`): what is typed goes to the same character,
and the name can still be typed over. `/s` ends it: `/s ` is taken off the line as it is
typed and the line is everybody's again, `/s TEXT` says the text aloud, and `/s` alone is
answered "You speak to everybody again." Another character's chat begins with nobody.
**A command is never whispered** (2026-12-27: `/s` was, behind the name that stands there
already, and so was every other). What stands behind `/w NAME ` and begins with `/` is taken as
if it stood alone: `/s `, `/p `, `/w ` and `/r ` begin the line anew as they are typed, and on
Enter every command is that command, an unknown one is answered as ever, and nothing of it is
sent to NAME. All but `/s` and another whisper leave the talk as it was. A `/` further inside
the text is text. The name is read as it stands over the head, space and all, where this
client knows it (PARTY.md 5), and a whisper that reached nobody is not the talk that goes on.

## 6. Who gets a key

Decided once per frame, in this order:

1. A text field with the focus (a screen's, or the chat line): text and editing keys are
   its; `Escape` and `Enter` are the screen's.
2. A screen (login, characters, new character, entering, the menu and its pages, the
   screen for no hub): `Tab`, arrows, `Enter`, `Escape`; the game gets nothing, keys that
   were held are let go, and the frames sent to the zone hold no keys.
3. The game, as before (`W A S D`, the mouse, `1`–`4`, `F9` to report, and the rest
   of the Keys page), plus `Enter` and `Escape`, and since Phase 11 `I` and `E`, and since
   Phase 12 `P`, and since 2026-10-06 `K`, which open a screen. They are keys only here:
   under rules 1 and 2 they are letters. (`Tab` for the tactical view was removed on 2026-10-06, COMPANIONS.md 6; `V` on 2026-10-07: the camera is the mode's, MODES.md 2. `Space` dodges in the action mode while the kit's dash is ready, `R` reloads in the gun mode; in the RPG mode the pointer is free, a click targets or walks, `Tab` cycles, `1`–`6` are the kit, the right button held turns the camera, MODES.md 5.5.)

**A pad** (2026-12-31, MODES.md 18) follows the same order: while a screen or the chat's
line has the keys its controls are the screens' (3, "A pad on the screens"), else the game's,
whose actions it holds beside the keys (`Input::holds` answers for both). A key, the mouse or
a finger used after it gives the words and the caps back to the keyboard.

### 6.1 The action map (2026-12-23)

Which key of rule 3 does what is one table, `keys.rs` (MODES.md 13 prints it and says who
reads it): `Action`, `TABLE` (a control does an action in some styles on some platforms),
`keys::cap(action, style, platform)` for the label of a key cap, `keys::actions(input,
style, platform)` for the input code, `keys::screen_key(action)` for the screen an action
opens, `keys::page(style, platform, gm)` for the Keys page. The keys of rules 1 and 2 are
the toolkit's own and are not in it. A UI script's key names (9) are names of screens'
keys, not of places on a keyboard, and stay as they are.

`Q` no longer quits (it is a letter one types): Quit
is in the menu, and closing the window still works. In benchmarks nothing changes: no
screen is up, so rule 3 is all there is.

**In a browser** `Escape` gives the pointer back to the browser and never reaches the
page: losing the pointer is what `Escape` is there, so it opens the menu or drops the chat
line (the client asks the browser every frame whether it still has the pointer). The next
click on the canvas takes the pointer again.

## 7. Hub and protocol

The zone protocol stays **v5**; the hub is **v1.6** (HUB.md).

- **The players' messages** (`gm_hub_proto::player`, HUB.md 3.8): the nine requests a
  player's client makes and their answers, as enums of their own. They are the hub's own
  requests in another encoding (a stream that speaks them begins with an empty frame and
  their version); a client that speaks them does not carry the codec of everything a zone
  and a moderator can say, which the browser build paid 89 KB for. The hub answers every
  stream with its own version first: a client of another build is told *that*, in words,
  whatever else changed.
- `Content { session }` answers the content pack a zone would send and the presets'
  **blurbs** (`assets/content/builds.toml`, one per preset, at most 160 characters), so
  that 4.3 can show archetypes before any zone is entered. The blurbs are not in the pack:
  the pack is what zones send, and it did not change.
- `CharacterSummary.last_zone`: the zone the saved position belongs to.
- `Enter` with an empty zone name means: where the character was, if that zone is up, has
  room, asks for nothing the character lacks and can be reached by this client; else the
  hub's `--start-zone ID`; else the zone called `town`; else the first by name. A zone
  named outright that is full answers `Full`.
- A zone tells the hub how many it takes (`ZoneHello.max_players`); the hub counts who is
  there from its own database. A ticket nobody has used yet holds no seat (somebody could
  hold them all with tickets): two that race for the last seat are told apart at the
  zone's door. `ZoneSummary` says how many a zone takes, whether a browser can reach it,
  and what it asks for.
- A zone that will not have a character after claiming it (full after all, a client that
  left during the handshake) gives it back at once (`Release`): the character is offline
  again as it came, where it last stood is untouched, and it can enter elsewhere. A
  ticket nobody arrives with is forgotten when it has run out.
- **Sessions** live a day past their last use (they used to end a day after the login),
  thirty days at most, eight to an account. Logging out ends the account's characters'
  play only when it was the account's last session. An unknown email costs the hub the
  same password hash as a known one.
- **Names** (`gm_hub_proto::names`): two characters or more and 24 bytes at most,
  beginning with a letter, made of letters (ASCII and `č ć đ š ž`), digits, and single
  spaces, hyphens and apostrophes between them; and neither one of the game's own voices
  (zone, system, admin, moderator, gm, staff, ...) nor one of those as a word of its own
  or with a number behind it (`Zone 2`, `GM Bob`). Unique by **skeleton**: small letters
  without their marks, `i I l L 1` as one letter, `0 O o` as one, nothing between the
  letters. `AIdric` cannot be made beside `Aldric`. Migration `0007_names.sql` adds the
  column and keys the names from before it.
- Chat is checked and limited by the zone (5).

## 8. Settings

One file, `settings.toml`, in the user's configuration directory
(`$XDG_CONFIG_HOME/gamengine/`, `%APPDATA%\gamengine\`, `~/.config/gamengine/`; on the PS4
`/data/gamengine/`, 2.2); in a browser, one `localStorage` entry. Flat `key = value` lines, read and written by the
client itself:

| Key | What |
|---|---|
| `hub`, `hub_cert` | the hub's `host:port` and the file its certificate is in (the desktop) |
| `email`, `character` | the last successful login and the character played last: remembered only when a person went through the screens |
| `sensitivity`, `invert`, `fullscreen`, `ui_scale`, `world_detail` | 4.6 (`third_person` is read and dropped since 2026-10-07: the camera is the character's mode's, MODES.md 2) |
| `volume`, `mute` | the sound (4.6, SOUND.md 3.2): 0 to 100 (70 to begin with), and off altogether |
| `music`, `no_music` | the music's own volume (MUSIC.md 10.2): 0 to 100 (70 to begin with, its gain `(music / 100)^2` under the master), and the "No music" box (nothing read, the bank not fetched); on the page beside the sound's: the two volumes on one row, the two boxes on the row below (since 2026-12-26, so that the music adds no height to the page, which under fingers is as high as it may be with the Classic style's box; rejected: a row of its own, 2026-12-25, which that box left no room for) |
| `jolt` | the camera's jolt for heavy blows given and taken (4.6, FEEL.md 3.6): `true` to begin with, `false` turns it off |
| `keep_striking` | the Classic style: one click on an enemy has the character go on striking it (4.6, MODES.md 5.7): `false` to begin with |
| `keyboard_only` | the keyboard alone, for who has no mouse: the arrows turn the view and `1` and `2` are the mouse's buttons (4.6, MODES.md 13.1): `false` to begin with |
| `target_lock` | the lock: `Tab` holds the view, and the body with it, on the enemy in front, and `Tab` lets it go; the box is on the Controls page (MODES.md 16): `false` to begin with |
| `meter` | the count: damage dealt and healing done by the own hand, in the fight and in the stay, on the HUD and said as each ends (4.7): `false` to begin with |
| `homing` | the weapon's homing upgrade as a switch of the player's own, for testing: the first move's bolts follow whom they were let go at (MODES.md 17): `false` to begin with |
| `spare` | no friendly fire: the own blows, bolts, areas and harmful statuses do nothing to the own side (MATRIX.md 26): `false` to begin with |
| `pad_look`, `pad_invert`, `pad_dead_zone` | a game pad (MODES.md 18): its look's speed, 1 to 10 (5 to begin with: 180 degrees a second at the whole push), its up and down the other way (`false`), and how much of a stick's travel is rest, in hundredths (12; 0 to 40, this file alone); the first two on the Controls page while a pad is played (4.5) |
| `ignored` | the players not heard (5), comma separated; their lines make no sound either |
| `taught` | the lessons each character has had here (4.10), the hands' by control style: `Ana: look.action move.action weak; Brann: look.classic` |

No password, no session. A value is a text in double quotes (`\"` and `\\` inside), in
single quotes, or a bare word, and may be followed by a `#` comment. A line whose key this
build does not know is kept as it stands and written back; a file that does not parse is
left alone and the defaults are used (and nothing is written over it). A change is saved
within a second (written beside the file and renamed), and a run that changed nothing
leaves the file alone; of two clients running at once, the one that saves last is the one
whose settings stay. A command-line option wins over the file. `--settings FILE` names
another file: a gate gives each run its own, and a scripted run reads none without it (2).

## 9. UI scripts

`--ui-script FILE` (a browser: the page option `ui-script` holding the text, honoured on a
`"dev": true` site only) feeds the screens what a person would do, one line at a time,
through the same entry points as real events:

```
wait screen characters        until that screen is up
field "Account name"          give the field with that label the keyboard (a click on it); #login.account is its id
type someone@example.com      characters, as if typed
key Enter                     Enter | Escape | Tab | BackTab | Backspace | Delete | Left | Right | Up | Down | Home | End | PageUp | PageDown
                              | I | O | E | P | K | C | G (the game's own keys that open a screen; G natively only, GM.md 4)
                              | F (the first item cell, the kit's, MODES.md 11.3: pressed for one frame of the game, as a person's key is)
click "New character"         the button, row, box or grid cell with that text
dclick "Aldric"               the same, twice
hover "sword  slash +2.0%"    the pointer over it, and left there (a tooltip after 150 ms)
drag "sword  slash +2.0%" weapon   a press on the first, moved over frames, let go on the second (LOOK.md 2.4)
drag "kit ×3  heals 30, used with F" "bar 8"   the same onto a cell of the item bar (ITEMS.md 6.1)
expect "Aldric"               some text on the screen contains it
expect image item/sword       a picture by its key was drawn (an icon in a slot, a portrait)
say at the characters         print `ui-script: at the characters`
where "Play"                  print `ui-script: where X Y Play`: its middle, in pixels
sleep 2
quit                          print `ui-script: ok` and end the program
```

Since 2026-12-23 a widget is addressed by its id (3) wherever a line takes what to act on,
and the words on it are free to change:

```
click #menu.travel            the widget of that id (it must be on)
dclick #travel.row.arena   field #login.account   hover #bag.item.sword   where #menu.quit
drag #bag.item.sword #bag.place.weapon
wait #travel.go               until it is drawn and on
expect #travel.go             it is drawn (on or off)
expect #bag.sell off          it is drawn and off          (`on`: drawn and on)
expect #settings.no_sound picked   a ticked box, the lit option, the selected row
expect #travel.row.arena says "8 playing"   its words contain this (a name, a number: not copy)
expect no #menu.game_master   nothing of that id is drawn
dump                          print `ui-script: dump #id kind state "words"` for every widget drawn
```

The text forms above stay for what has no id of its own or is told by its words: a
player's name in a list, a line of chat, a price.

What the game says while it is played is on the record by its lane (4.7), and so is where
the body is: `expect #game.zone says "Town"` is how a script knows the body is in the world
and in which zone (until 2026-12-24: `expect "Town · Esc"`, the corner's words, which a
narrow frame no longer draws), `expect #notice.prompt says "Keeper's stall"` that it stands
at the stall, `expect #notice.toast.0 says "..."` what the newest toast says.

(The desktop client has more, for pictures and for the game itself: 9.1.)

Screens are named `login`, `characters`, `create body`, `create style`, `create name`
(`new character` and `new build` until 2026-12-24), `entering`, `game`, `chat`,
`menu`, `travel`, `settings`, `keys`, `title`, `inventory`, `character` (my character's
window, 4.5.1; `inventory` while the inventory's window is up beside it; `equipment` and `sheet` were the
inventory's two panels until 2026-12-24), `storage`, `price`, `stall` (ITEMS.md 6),
`rack` (4.5.3), and `people`, `trade`, `tavern` (PARTY.md 8). A line that waits (`wait`, `expect`, `click`,
`where`) gives up after 30 seconds (longer than the screens themselves keep trying): the
script then fails with its line and what the screen showed instead, and the client exits
with an error. After every line the script lets two drawn frames pass, so that the next
line acts on the screen the last one made (a frame that drew nothing, under a covered
window, does not count). `click`, `field` and `where` find what is *called* that: a
button of that name, a field, a box or a slider with that label, a row whose first cells
are that; never something that merely contains it, and never a button that is off. A
script's click is a press and a release in one frame: what is clicked cannot go away
between them. `say` and `where` are for whoever runs the client from outside and sends it
real input (`xdotool`, a browser's debugging port): they say when the screen is ready and
where to click; in a browser they are printed as `GM-SAY`.

A UI script stays in the production browser build: it is honoured on development sites
only, and it does nothing a person at the keyboard cannot.

### 9.1 Pictures, and the game under the screens (2026-12-23, the desktop client)

Whoever changes a screen, a map or a model has to *see* it as a player would, and until
now a capture was a grab of the X display timed by `sleep`: it landed a screen early or
late unless five seconds stood around every step. The desktop client's scripts have what
that takes (`script::stage`; `scripts/dev/stage.sh` runs them on a stack and a display of
one's own, BUILDING.md "A stage per slot"):

```
shot 21-inventory             the next frame presented, written to DIR/21-inventory.png (--shots DIR)
shots 40 11-firebolt          40 frames presented in a row, the first the one in which the line before
                              took effect: DIR/11-firebolt-01.png to -40.png, DIR/11-firebolt.frames.tsv
wait stance "Sparring Master" windup    until that body (`front`, `me`, or the nearest of that name) is
                              drawn in that stance (VOCABULARY.md 14's names; `recovery` is `recover`)
wait status front burn 5      until it has that status (MATRIX.md 8's names); given up on after 5 s
wait bolt                     until an own bolt is drawn in the air (each gives up after 30 s by default)
press 1 0                     a key of the game put down now and let go after so long, while the script
                              goes on (`press W`: until `release W`); a burst can run during it
release W                     let go
repeat 30 [i] ... end         the lines between, 30 times, `{i}` in them the round (01 to 30: as many
                              digits as 30 has); a repeat inside another names its own counter
wait frames 3                 so many drawn frames
wait gone "entering"          until nothing on the screen says it (gives up like expect)
pointer 4 4                   the pointer there, in pixels: off whatever it lit up
look 270 10                   the view turned: yaw, and pitch (0 when left out), in degrees
look at "Training Dummy" 20   the view turned to the nearest body of that name (`front`), and a pitch
fixture chest_gate ready      a door or a chest of the map put into a state by its key: a game master's
                              word (GM.md), which the zone takes from nobody else
go to gm_rack 70              a walk straight at the nearest thing of that class of the map, or at a body
                              by its name, until it is 70 units away: round nothing, gives up after 30 s;
                              `gm_fixture:door_hall`: the one of that key (`look at` takes both too)
hold W 1.5                    a key of the game held so long: W A S D Space Shift Ctrl X R Z 0-9,
                              and Mouse1 Mouse2 (in the RPG mode a click where the pointer is)
towards -2208 80448 20        the view kept turned at that place of the world (x and y, in units) until the
                              own body is within 48 units of it; given up on after 20 s (30 when left out)
step the inventory            a name for the lines that follow: printed as `ui-script: step ...`,
                              and said by a failure (`ui-script line 41 (step "the inventory"): ...`)
wait moved 150 20             until the own body stands 150 units from where it stood when the line
                              began; given up on after 20 s (30 when left out)
pad plug                      a pad of the script's own in the machine's place, at rest (MODES.md 18);
pad down cross   pad up cross   `pad unplug` pulls it out; a button down and up (cross circle square
pad stick left 0 -1           triangle l1 r1 l2 r2 l3 r3 options touchpad up down left right); a stick at
pad trigger r2 1              x and y, -1 to 1, y down (all the way up here); a trigger's travel
```

**A pad in a script** (2026-12-31): the `pad` lines move a pad that stands in for the machine's
(`pad::Fake`), read by the frame as a real one is: what its controls do is what a person's do.
A run under `--ui-script` reads none of the machine's pads (one left on a desk would play in a
gate) unless it is started with `--pad`, which `scripts/check-pad.sh --desktop` does for a
virtual DualShock 4 made through `/dev/uinput`. Nothing of it is in the browser builds.

**`shot`** keeps the frame the window showed, world and interface: the surface's own
texture is copied to a buffer after the frame's passes were submitted and before it is
presented, then written while the script waits (no line after a `shot` runs before its
file is whole; it is written beside its name and renamed). The frame is the first one
drawn after the lines before it took effect (the two frames every line is followed by),
and not before every model the frame asked for is on the GPU (the cache's pending count,
waited for at most 20 s). The name is of letters, digits, `-`, `_` and `.`: a file of
`--shots DIR` and nowhere else. A `shot` without `--shots`, and a picture that cannot be
written, end the run in an error. The file is a PNG whose pixels are stored, not packed
(6,222,418 bytes at 1920×1080: no codec is linked for it; `stage.sh` packs them after the
run): its two checksums are 40 lines of `shot.rs`.

The surface must allow the copy (`COPY_SRC` among its usages, four bytes a pixel): it is
asked for only under `--shots`, and a surface that cannot give it ends the start in
words (`--shots: this surface cannot be read back`), not the first picture in a black
frame. Lavapipe (`--software`, what every gate and `stage.sh` use) gives it; the hardware
drivers were not tried (2026-12-23), so the fallback for one that refuses is the old one,
a grab of the display when `ui-script: shot NAME` is printed after the frame.

**How deterministic** (measured 2026-12-23, load average 24 to 31, the software GPU at
9 to 12 frames a second): ten runs of the journey's twelve panels for one character,
120 of 120 pictures of the screen asked for; the stats, keys, menu, settings and
inventory panels, the HUD's frame and the hotbar had not one pixel different in any of
the ten. What differs between two runs is what moves by the clock: strollers and a
breathing body behind a panel (0.07 to 1.67% of a frame), the backdrop of the screens
before the game, which turns (a third of the frame). An offline run (`--offline`, no
zone, nothing that moves) is the same to the byte: ten runs of four pictures at load
average 54, forty files of four hashes.

**`shots N NAME`** (2026-12-24, the reel of FEEL.md 8) keeps N frames in a row (1 to 120),
one after the other with none between, as the window presented them: the first is the
frame in which the line before it took effect (it is not rested before, so `press 1 0` or
a `look` and the burst after it show their first frame; not `hold 1 0`, which ends only once
a tick has read its key, a frame after the frame that drew it), and it waits for no model (a
column says how many were still loading). Each frame is copied out of the surface as a
`shot`'s is and left on the GPU until the last; nothing is read back or written while the
burst lasts, so its frames come at the pace they would have come at. A frame of
1920×1080 keeps 8,294,400 bytes there, and a burst keeps 1 GiB at most (120 frames of
1080p; a larger window, fewer): more is refused in words. Then the frames are read back
(the GPU waited for once) and written on a thread of their own while the game goes on, as
`NAME-01.png` and on (as many digits as N has, two at least), each told as a `shot`'s is
(`ui-script: shot NAME-01`, so `stage.sh` packs and checks them), with `NAME.frames.tsv`
beside them: for each picture its frame number (the frames presented before it, the
number the sound's trace gives too), when it began (seconds since the client started),
the render tick the other bodies were drawn at (with its part of a tick, to three places:
where between two samples the frame was drawn; a whole tick only from 2026-12-24's merge of
the shown tick until the first review's R3, held as a double since 2026-12-25), the own
body's predicted tick, where its
sound begins in the dumped WAV (samples and seconds, with `--sound-dump`) and the models
still loading. The script's next line runs once every file is whole. A burst has no
`.seen.tsv`.

**The sound's trace** (2026-12-24, FEEL.md 8): `--sound-trace FILE` writes a line for every
voice the mixer starts, tabs between: `frame` (the frames presented before it, as a burst's
table numbers them), `run_s` (when that frame began), `sample` and `wav_s` (where the voice
begins in the `--sound-dump` WAV: its first sample at 22,050 Hz, and in seconds; `-`
without a dump), `rule` (what made it, SOUND.md 3: `stance` another body's stance turned,
`parry-met`, `landing`, `step`, `bolt-made`, `bolt-gone`, `area-made`, `own-shot`,
`own-area`, `own-strike`, `own-bolt-end`, `own-stagger`, `own-death`, `own-landing`,
`own-step`, `word-hit`, `word-hurt`, `word-parried` the zone's word of a blow shown,
`screen`, and `quiet`: every voice stopped, a zone entered or left, so that a voice sent
before it and not yet rendered never sounds; its `sample` and `wav_s` are where it falls),
`stop`: a voice a beat of its own stopped (SOUND.md 2.1), faded from that sample over 8 ms,
`patch`, `pitch`, `left` and `right` (its gain in each ear, written so that
they read back to the bit), `whose` (`own`, `body`, `bolt`, `area`, `screen`) and `id`
(the entity), where (`x y z`, `-` at the listener), and `voice` (its name, which a `stop`
line gives: `-` for a voice no beat stops; since 2026-12-24). With a dump the place is exact: the
dump takes the queue at the start of the next block it renders, so the voice's first
sample is the one the trace names (a test renders a dump and finds every traced patch
there, to the sample, the sample before it silent). On a run's own files, `GM_TRACE_CHECK=FILE.wav,FILE.tsv
cargo test -p gm-client -- --ignored the_trace_renders_its_dump_again --nocapture` renders
the traced voices again through the mixer and compares the dump to the bit, a voice under
another's tail too (the Firebolt of FEEL.md 8: 8 voices, 119,895 samples, none differ),
and prints `trace check: N voices, N quiet, N samples, N differ`; without the variable it
fails (until 2026-12-24 it passed, having compared nothing: report T3, 1.2). Nothing about when or what a cue
plays changed for it: the cue tests and the twenty patch hashes stand.

**Not under `--headless`** (2026-12-25, the first review's R6): a headless run draws its
pictures through no window, so it has no sound and no screens for a script to play. Given
`--ui-script`, `--sound-dump` or `--sound-trace` with it, the client names the flag and ends
with status 2 before it draws anything (`--sound-dump does nothing with --headless, ...`).
Until then it drew its pictures, dropped the flag without a word and ended with 0, and a
recipe for a reel or a kit's WAV written that way made neither. Rejected: sound and scripts
in the headless run, which is the bench's loop and has none of the frame that makes them
(the screens, the sound's scene, the script's runner are the window's). A reel and a WAV
are made in a window, on a stage slot (docs/BUILDING.md, "A stage per slot").

**Waiting on the game** (2026-12-24): `wait stance`, `wait status` and `wait bolt` read what
the frame before drew: every other body at the render tick (its stance, its statuses, how
far it is), the own body as drawn (its stance from the prediction, CLIENT.md's own rule)
and the own bolts drawn in the air (the effects' own count: `Effects::bolts_drawn`).
`front` is the target chosen in the Classic style, else the nearest body within 30 degrees
of the view and 2,000 units; a name is a body's as a player reads it (`Training Dummy`),
the nearest of that name. The line after a wait runs in the frame the wait was met in (it
is not rested before), so that a press or a burst follows the game's moment at once. A
wait that gives up says where its body stood (its stance, its statuses, how far) and the
bodies drawn. Natively `dump` also says the own body (`dump own STANCE statuses=...
bolts=N tick=T`) and every body drawn (`dump body ID "NAME" STANCE statuses=... 208u`,
`front` after the one in front), and since 2026-12-25 where each stands, to a hundredth of
a unit: `dump place own X Y Z` (the own body's origin as predicted) and `dump place ID X Y
Z` (where the frame drew that body): what two clients say of each other can be laid side
by side.

**`towards X Y`** (2026-12-25, the walk on land of docs/WORLD.md 8) is a walker's eye on a
landmark: every frame the view's yaw is turned at the place from where the own body stands
(the prediction's origin in a zone, the local walk's offline; the pitch stays as the last
`look` left it), until the body is within 48 units of it. Between `press W` and `release W`
a list of such lines is a walk from place to place that keeps to its line whatever a frame
takes: a walk of `look` and `sleep` drifts by the frames each line rests (two a line: 70
units a leg at 25 frames a second), which 130 legs of a walk of 2.5 km do not forgive. A
body that does not get there (a wall, a wrong place) ends the script in words that say
where it stood and how far off.

**No key of the game goes up unread** (2026-12-24): a key a `hold` or a `press` put down is
let go only once a step of the game has read it (a tick of the zone's prediction, a step
of the offline walk), or 30 s past its time when nothing reads the keys: a hold of no time
was missed by a button read as held at 20 ticks a second. `press` and `release` run in the
frame the line before them ended, and the line after them in theirs; a press's key goes up
on time whatever the lines wait for (a burst, a picture). After a `shot` or a `shots` no
line runs in its frame: it waits for the files, as every line does (since 2026-12-24,
review RA1's R1: a `press` after a burst put its key down in the burst's first frame, and
a second burst replaced the first unreported).

**`look` and `hold`** are the game's side of a script: rule 3 of section 6, which the
screens' commands never reached (`key` is a screen's key). `hold` puts the key into the
same set the keyboard does (`App::hold_key`, the fingers' way), so the body walks, dodges
and strikes by the zone's own rules, and is let go when a screen takes the keyboard. A
mouse button held is the game's button with the pointer the game's (no first click to
take it); in the RPG mode it is the click at the pointer (a target, a walk). A walk's end
is a few units different from run to run (a frame's worth): a place that must be exact is
`gm-hub --place`'s.

**Not in the browser builds.** All of it is `cfg(not(target_arch = "wasm32"))`: both
`.wasm` files are the size they were to the byte (1,471,360 and 3,464,316 before
packing, built before and after on one machine; 21 and 26 of their bytes differ, all in
12 KB of the data near the end, where the line numbers of the panics' places are: lines
moved in files both builds share). The reel's lines (the burst, the trace, the waits, the
press, the loop: 2026-12-24) left both the size they were to the byte (1,893,870 and
3,872,876 on main cd0c1f6f, with and without them) and with the same functions; none of
their words is in either file, and what differs is constants and the panics' line numbers
(the burst's first build had moved two bytes into the browser's path of `run_script`,
rewritten as it was).
A page's pictures are its driver's: `say shot NAME`, and `scripts/web-run.mjs --shots
DIR` takes one when it reads the line (a `sleep` before and after: the page does not
wait). Chromium's software GPU paints WebGL into such a picture and leaves a WebGPU
canvas white: the WebGPU build is pictured on the machine's GPU. The desktop client
grew by 37,304 bytes (10,390,792 to 10,428,096, measured on main 76f3ba0);
`Options::shots` and `Screens::shot` are the only state.

**The record beside a picture (2026-12-24).** A `shot NAME` also leaves `NAME.seen.tsv`: the
frame's record as a table, a line for everything the interface drew (`kind id x y w h style
ground off picked text`, pixels, tabs between, the text last). Two tools read a picture by
it. `scripts/dev/contrast-probe.py SHOT.png...` takes, inside each rectangle that holds
words, the commonest colour for the ground and the colour furthest from it that enough
pixels have for the ink, and gives WCAG's contrast of the two: a line for every text under
4.5 to 1 and an error if there is one. It sees what the layout tests' own measure cannot
(`ui/tests.rs` judges a text against the piece under it): words over the world, over a
picture, a piece drawn in a colour nobody meant, a glyph too thin to read (a minus sign of
eight pixels was found so). `scripts/dev/screens-run.sh --slot S --out DIR` runs the journey
at 1920x1080 and 1280x720, lays every mockup of the plan beside the picture that shows its
screen (`scripts/dev/screens/map.conf` says which; `DIR/side/`, a sheet a size) and runs
the probe over those pictures; `--strict` fails while a mockup has no picture or a text is
under 4.5 to 1. Whoever builds a screen adds its `shot` to the journey and its name to the
map in the same pull request.

Rejected: a codec for the PNGs (a dependency in the client for a tool's output); the
frame drawn a second time into a texture of its own (the effects of a frame are uploaded
and forgotten by the first draw: the second would not be the frame shown); a `shot` that
waits a fixed time (what the old captures did); conditionals in scripts (a journey that
meets a refusal should fail, with the refusal in its words).

### 9.2 How a walk looks, in numbers (2026-12-24)

A twitch of two degrees is not on a picture, and whoever says a walk is smooth should be able
to show it. A build with the `trace` feature (`cargo build --release -p gm-client --features
trace`) writes to the file `GM_TRACE_BODIES` names, frame by frame, where every body is drawn,
the yaw the zone told and the yaw drawn, its stance, its stride's phase and speed, and every
snapshot's record of it as it came (`trace.rs`). `scripts/dev/walks.py FILE` reads from it, a
line a body: **twitches a minute** (a turn of more than half a degree taken back within 300 ms,
drawn and as told; `--why` sorts them: whose look turned back too, who turned for a blow or a
cast, and which only the drawing made), **breaks of the stride a minute** (the phase more than
a tenth off the pace round it), **changes of stance a minute at one steady speed**, and how far
the drawn speed strays from the true one. A client that is shipped has none of it: the
functions are empty there, compiled and checked all the same.

## 10. Budgets and acceptance (PLAN.md 11.8 Phase 10)

`budgets.toml`: the browser builds inside WEB.md's budgets, the desktop client inside its
14 MiB cap (12 until 2026-12-25, 10 until 2026-12-23, PLAN.md 2.6), and `[screens]` for the gate below.

`scripts/check-screens.sh`:

1. **Tests**, no display needed: the toolkit (every widget; `tidy`: at 640×360, 1024×600,
   1366×768, 1920×1080 and 3840×2160 every screen is inside its panel and the frame, every
   button's words inside the button, no two clickable things overlap), the screens against
   a scripted hub (every refusal in words, a ban with its end, a session that ended, a zone
   that refuses, an entry tried again, a slow hub), the menu and the chat, UI scripts, the
   settings file, the font, names, the players' messages. With a database: what the screens
   lean on at the hub and in a zone (`gm-server/tests/screens.rs`), and the chat limits
   (`loopback.rs`).
2. **`--desktop`**: the windowed client on a display of its own (Xvfb, the software GPU),
   started from another directory with a settings file that names only the hub. By UI
   script: New account, New character (an archetype picked from the list), Play; in the
   town a bot's line is seen and the script's line is heard by the bot; the menu's pages;
   Travel to the arena, back to the town, to the arena again (each map loaded both ways);
   Leave; the character is listed as being in the arena; then rounds of Play and Leave; the
   settings file has the email, the character and the box that was ticked, and no password.
   **By real input** (`xdotool`): the email is filled in from the settings, the password
   is pasted from the clipboard with Ctrl+V, Enter logs in, a click plays, Escape opens the
   menu, a click on Quit ends the program. Then a client with no hub named anywhere: the
   screen that says so, the offline walk with its sentence, the menu, back to the title, Quit.
3. **`--browser`**: both builds in headless Chromium: the page's form filled by the
   browser's own input events (a click into the field, text, Tab, text, Enter), then the
   canvas screens by UI script: a character, the town, chat both ways with a bot, the
   arena through the menu, Leave, the list.
4. Every earlier gate green: they start the client by command line and so run the
   autopilot.

Measured on the reference machine (Ryzen 7 4800U, Renoir iGPU):

| What | Measured |
|---|---|
| A frame with nothing up, in the town (uncapped, 1280×720) | 0.34–0.35 ms |
| The same with the menu / the settings / the keys page up | 0.36–0.38 / 0.38–0.40 / 0.39–0.40 ms |
| The characters / the new character screen over the backdrop | 0.36–0.37 / 0.39–0.42 ms |
| From the program's start to standing in the town, by script (software GPU) | 0.5–0.6 s (2.6 s with the CPU oversubscribed 2.5 times) |
| One round of Play and Leave, by script | 121–154 ms (577 ms oversubscribed) |
| What 20, 60 and 150 rounds add to the client's RSS | 2.9 MB each: nothing per round; threads 45 before, 44 after |
| Desktop client | 9,474,384 bytes (9,168,512 before; the clipboard is 294,856 of it) |
| Browser, WebGPU build | 967,052 bytes, 324,017 packed (938,472 before the screens; 1,044,174 with them and the hub's whole codec) |
| Browser, WebGL2 build | 2,956,609 bytes, 896,912 packed |
| Tests in the workspace | 310 (266 before) |

## 11. Deliberately absent

- The inventory, what is worn, the storage and a stall came in Phase 11 (ITEMS.md 6); the
  people, parties, the party's line and whispers, a trade between two players and the
  tavern in Phase 12 (PARTY.md 8). Crafting and friends have no screen yet. Sound: Phase
  13.
- The point-buy editor and the model browser (PLAN.md 3.3's "Build & Model Browser"); a
  tutorial; key rebinding; a gamepad; localisation (the screens are in English).
- Deleting or renaming a character (the hub has no such request yet).
- Password reset, email verification, two-factor login, "stay logged in".
- Text selection and copying, an input method editor, right-to-left text, any script
  beyond the font of 3. Paste in a browser's canvas fields (a name, a chat line).
- Logging in again without leaving the zone when a session ended under a player: the zone
  is played on, and the login is asked for when it is left.
- More than one hub, a server browser. A scoreboard and a player list.
- Ending an account's other sessions from one client ("log out everywhere"); a session
  ends by its own logout, by thirty days, by a ban, or by the ninth login.
- Leaving or quitting in the middle of a fight costs nothing yet (open decision, 12).
- Whether Chrome offers to save a password typed into the page's form was not tried by
  hand (the form is sent without a navigation).

## 12. Proposed numbers and review log

Proposed, for the director: the scale rule of 3; 200 characters, 5 lines in 10 seconds and
30 refusals of chat; the zone's 10 lines a second; 12 seconds and 8 rows of log; the rules
for names and what counts as one name; the reserved words; ten minutes between the
client's words to the hub; twenty tries, a second apart, for an entry and for the list; the
fields of the settings; the start zone rule; that `Q` no longer quits; that a browser logs
in on the page's form and not on the canvas; that sessions slide.

Open decision: **combat logging**. Leave and Quit are instant and free: a body about to
die can be taken out of the world by its player. The usual answers (the body stays for
some seconds after the client left; leaving is refused while in a fight) change what a
fight is, so they are the director's.

Open decision: **how many of an account's characters may play at once**. Nothing limits
it today (ten clients, ten characters). It bears on a zone's seats, on chat (the account's
bucket is shared for that reason), and on what a party is.

### 12.1 Design review (before the code)

An independent agent reviewed the v1 draft (Google AI Studio answered HTTP 402 "prepayment
credits are depleted" on 2026-10-02; the review should be repeated there when it has
credit). Fourteen findings:

| # | Finding | Verdict |
|---|---|---|
| 1 | A character can be wedged: a zone that claims it and then refuses the join leaves it "in" that zone; a full zone is found out only by the zone | **Accepted.** The zone gives the character back on every refusal after the claim and when a client leaves mid-handshake; the hub counts a zone's room itself and answers `Full`; the client retries `Busy` and refreshes the list |
| 2 | A browser's login is a dead end: wrong password reloads the page, the form's zone field acts for a link | **Accepted.** The page-form protocol of 4.1; no Quit in a browser; `zone` is a development option |
| 3 | A desktop client without a terminal: relative asset paths, no hub named, errors nobody reads | **Accepted.** `install_root`, `client.toml`, the screen for no hub, `client.log` |
| 4 | In a browser Escape never reaches the page | **Accepted.** Losing the pointer lock is Escape (6) |
| 5 | Passwords: the font's set is too small for them, and nobody types a manager's password | **Accepted.** A password field takes any character and can be shown; paste on the desktop |
| 6 | Sessions end a day after the login, in the middle of play; logging out of one client kicks the other | **Accepted.** Sliding sessions, the client's word every ten minutes, the logout rule. **Not done:** logging in again without leaving the zone (11) |
| 7 | Chat can be made to look like somebody else's line or the zone's; names can imitate | **Accepted.** The zone's mark and colour, indented rows, four rows a message, names by skeleton, reserved words, `/ignore`, glyphs two dots apart |
| 8 | The chat limit sits behind the zone's queue, where a flood has already cost | **Accepted.** Checked in the connection's task; a zone ceiling; droppable fan-out; the kick. **Not done:** a limit per character across connections (one character has one connection), chat in the swarm gate |
| 9 | Dead ends: Play on a character whose zone is gone, travel to a zone that will refuse, the eleventh character | **Accepted.** The entry's fallbacks, the travel list's reasons, New character off at ten |
| 10 | The browser build's budget: the screens will not fit beside the hub's whole codec | **Accepted.** Measured 1,044,174 bytes with the screens; the players' messages brought it to 954,894. **Rejected in part:** compiling UI scripts out of the production build (9) |
| 11 | The gate tests the script, not the input: a real key and a real click never happen | **Accepted.** The run by real input, the browser's form by the browser's own events, rounds of Play and Leave, both maps both ways, layout assertions at five sizes |
| 12 | One scale for every window is wrong at the ends | **Accepted.** Four steps, a setting, a smallest window |
| 13 | The menu only exists in a zone; a new player is never told the keys | **Accepted.** The menu everywhere, the Keys page |
| 14 | Blurbs in the pack bump the protocol for words; an unverified address reads like a verified one; login timing tells which emails exist; Leave blocks a frame for up to a second; leaving mid-fight is free | **Accepted:** blurbs beside the pack (no bump), the line on the form, the decoy hash, the goodbye said off the frame. **Open:** combat logging (above) |

### 12.2 Found by running it

- A script's line acted on the frame before the last line's effect (text typed into the
  field that had the focus a frame earlier): two frames of rest after every line.
- Button words wider than their buttons, a title wider than its panel, a paragraph cut
  off: buttons are sized by their words, and `tidy` asserts the layout at five sizes.
- `g j p q y` without descenders read as capitals: the eighth row.
- **A click swallowed by a button that went grey for a moment.** The list asked for again
  behind the characters screen switched Play off for the length of each request; a click
  that began while it was on and ended while it was off did nothing (one run in six of the
  gate; a person would have clicked again and never known why). The background request
  no longer switches anything off; the entry is made when the list has come. The same
  request used to pull a person off the new-character screen: only the first list after a
  login chooses the screen now.
- A script's click two frames long lost the same race against a travel in flight: script
  clicks are one frame, and the corner of the game screen names the zone, which is also
  what tells a script (and a person) that the travel is over.
- Real keys reached nobody under a display with no window manager until the window was
  given the keyboard: the gate does that, as a window manager would.
- Settings were written at a clean exit only, and in a browser never: saved within a
  second of a change now.
- **A re-entry refused as "logged out".** The browser gate through the hub came back a
  few seconds after its first visit and the zone would not have it: the zone had been made
  to remember a kick for a character it had no body for, so as to refuse a client still on
  its way in. A new entry is not that client. The memory went; a body the hub does not
  have here is found out by its first save instead, which the hub refuses.
- **A logout that beat its own last save.** A client that quits hangs up on the zone and
  logs out of the hub in one breath, and the hub's kick could reach the zone before the
  zone's save of the character reached the hub: with the zone answering such a kick by
  giving the character back, the save then found it gone, and the last position and
  minutes were lost. The zone now knows which characters' leaving saves are on their way,
  and leaves those alone.

### 12.3 Code review (after the code)

Three independent agents, each with one part of the diff and none of the author's
conclusions (Google AI Studio still answered HTTP 402). 23 findings on the client, 5 and a
list of smaller ones on the hub and the zones, 13 on the page and the gate.

**The client**

| # | Finding | Verdict |
|---|---|---|
| 1 | In a browser, after a map download was cancelled or failed, the next entry into that zone played on the map that was still loaded | **Fixed.** A map's hash travels with the map: what is loaded is what `switch_map` loaded |
| 2 | Enter took the screen's main action before the button with the keyboard saw it (Tab to Log out, Enter: the character played; Tab to Back, Enter: a character was made) | **Fixed**, on every screen; tested |
| 3 | A double click on Travel travelled: the list came up under the second press | **Fixed.** A double click is two presses on one row |
| 4 | No way out of the new character screen when the archetypes never arrived; no Log out for an empty account | **Fixed.** Asked for again every second; Log out |
| 5 | The size-of-text slider moved under the hand that set it, and its keys did nothing | **Fixed.** A choice of five |
| 6 | A person's settings changed scripted runs (a ticked "fullscreen" in the frame-rate gate) | **Fixed.** Such a run reads no settings it does not name |
| 7 | A session that ended left a queued entry and a parked list request behind, which then threw out the next login | **Fixed**; tested with a slow hub |
| 8 | The character picked by the screen could be below the rows shown | **Fixed.** Scrolled into view |
| 9 | Ctrl+letter typed the letter (Ctrl+A into a password); keys without a place on the keyboard's map lost their text | **Fixed** |
| 10 | The pointer was taken for a window that did not have the keyboard | **Fixed.** By itself only when focused |
| 11 | Two holes left in the swallowed-click fix: the archetypes' request greyed the buttons too; the frame of an answer drew nothing | **Fixed.** Two actions a frame |
| 12 | On autopilot, Cancel while entering ended the program | **Fixed.** Whoever cancels takes over |
| 13 | A held Enter or Escape repeated (the line it opened closed again; a refused login was sent again) | **Fixed** |
| 14 | Half-size HUD text at scale 1 was half a dot | **Fixed** |
| 15 | A notice cut in mid-sentence, unseen by the tests | **Fixed.** Two lines; what is cut is recorded and asserted on |
| 16 | The settings file: a byte-order mark, a comment after a value and single quotes each lost the hub; unknown keys were dropped; `/ignore a,b` came back as two names | **Fixed.** Two clients saving at once: the last one's stay (8) |
| 17 | The command line's password was never cleared; a browser kept a refused one | **Fixed.** Not done: zeroing memory. **Rejected:** hiding a shown password from a failed script's report (a script is a developer's, and the report is what the screen showed) |
| 18 | A person was still thrown out of the program by a zone naming a bad map, a hub certificate that could not be read, a hub name that did not resolve | **Fixed.** Said on a screen |
| 19 | The clipboard could block a frame for seconds; Quit could wait ten seconds on a hub that does not answer | **Fixed.** A thread; two seconds |
| 20 | The browser's line to the hub reused a session that had closed by itself | **Fixed** |
| 21 | Between two zones an open chat line was invisible and kept the keys; Leave was off | **Fixed** |
| 22 | `click Play` clicked the row of a character called Player while the button was off; rest frames counted frames that drew nothing; the script's patience equalled the screen's | **Fixed.** Keys before text within one frame: left as it is |
| 23 | Cancel during a slow connect sent no goodbye: the zone kept the body ten seconds | **Fixed** |

**The hub and the zones**

| # | Finding | Verdict |
|---|---|---|
| 1 | A ticket nobody used held a seat for good; seven accounts could fill a town with them | **Fixed.** A seat is a character that is there; transits are swept when their ticket has run out, and on a ban. **Open:** a cap on an account's characters at play (above) |
| 2 | Giving a character back by a leaving save wrote the refusing zone as where it last stood, and was itself refused when the build was the reason | **Fixed.** `Release`; the build is checked at `Enter`; a claim that fails after its commit gives the character back |
| 3 | The chat limit was per connection: reconnecting refilled it | **Fixed.** Per account, kept a minute |
| 4 | Refusals never decayed (an honest player kicked hours in); lines that were not lines were not counted | **Fixed** |
| 5 | Sliding sessions had no end, no bound per account, and were swept on every request | **Fixed.** Thirty days, eight, once a minute |
| low | Entry with no zone named used the heartbeat's count and answered `NotFound` when everything was full; a zone could say it takes nobody; a browser could be handed to a zone it cannot reach; a one-letter marked name passed; `Zone 2` and `GM Bob` passed; the migration lower-cased by the database's language; nothing told a zone or a tool of another build so; the room count had no index; streams could ask nothing for ever; chat was dropped only from a full queue; a full zone refused a character that was only replacing itself | **Fixed**, each. Names from before the rule are keyed, not re-judged |
| tests | `last_zone` was never asserted positively; the release was checked by location only; a comment said the hub gives a transit up by itself | **Fixed** |

**The page and the gate**

| # | Finding | Verdict |
|---|---|---|
| 1 | The gates wrote their test hub into `target/web/config.json` and an interrupted run left it there (it had) | **Fixed.** Each run serves a directory of its own |
| 2 | A failed run could end without a FAIL line (a pipeline that found nothing) | **Fixed** |
| 3 | Fullscreen hid the login form and the status line | **Fixed.** The stage is what goes fullscreen |
| 4 | The browser driver left browsers behind and could hang for ever | **Fixed.** Errors end the browser, a watchdog, a `timeout` around it |
| 5 | On a Wayland desktop the "display of its own" was the person's | **Fixed** |
| 6 | Start-up by sleeps, no liveness checks; a kept directory's old files passed for new | **Fixed** |
| 7 | "Leave site?" at the login form | **Fixed** |
| 8 | A client that died left a live form that took a password | **Fixed** |
| 9 | A new account in a browser typed its password once | **Fixed** |
| 10 | Weak checks (a word the row itself contained; the word "password" instead of the password; a missing stamp skipped its bound) and no look at threads | **Fixed** |
| 11 | The bot's "every 3 seconds" was 9.6 in a 20 Hz zone | **Fixed** |
| 12 | (as the client's 20) | **Fixed** |
| 13 | Smaller: the display number raced, clients outside the cleanup, a logout with no form handler on development pages, `"dev": "false"` taken for true, a pointer given late | **Fixed** |

### 12.4 Review by Gemini 3.1 Pro, after the fact (2026-10-03)

The Gemini account had no credit when this phase was written (12.1 and 12.3 are independent
agents'); with credit back, Gemini 3.1 Pro read this document and the whole commit, asked for
what the earlier reviews missed. 2 findings.

1. High, *a character whose last stay a zone has not yet given back counts against that
   zone's room, so on a full zone its `Enter` is answered `Full` (not retried) before
   `begin_enter` could answer `Busy` (retried)*: **accepted, fixed**. The asking character is
   left out of the count (`zone_population(zone, except)`), for `Enter` and for a handoff
   alike.
2. Low, *a paste longer than a field holds is sieved: a character that does not fit is
   skipped and smaller ones after it are still taken*: **accepted, fixed**. The first that does
   not fit ends the paste.

Its verdict on the earlier reviews: sound overall.

### 12.x The selector (2026-10-09): Gemini's review of the 1080p captures

Two reviews (`gemini-3.8-flash --search` and `gemini-3.1-pro-preview`) of the captures
of 4.2, 4.3 and the editor with their source, findings only. Accepted: the blurb moved
from under the body to under the name (both asked); brackets round the tab shown
replaced by a gold edge (both); the derived stats pruned of what the buys already say
(health, speed, ward) and the points and kit tallies dropped from the selector (flash 4,
pro 1 in part); Create and Play wider than the other buttons (flash 5); off rows dimmer
than faint cells (flash 7; pro 4 asked the opposite, lighter: the dimmer wins, an off row
must read as off before it is read); the ability's numbers on their own line, what it
does under them (pro 10); the 360-unit frame no longer cuts the derived rows or the
blurb (flash 8: the blurb left the body's column, the attributes panel is sized to its
rows). Rejected: "the action game" as engine jargon (flash 1: the modes are the game's
own words, MODES.md; it reads `action mode` now); dropping `u` and `u/s` and the
multipliers for "Movement 240" (flash 3: the game is measured in units everywhere and
the character's page says the same); the lock reason on a line of its own and in a
panel of its own (flash 6, pro 5: it is on the one line there is, in the warning's
colour, before the words); hiding the arrows when the tabs are there (flash 10: the
director asked for arrows); hiding the attributes under 800 units (pro 6: they fit); the
editor's columns, aspects grid, dynamic aspect cost and a larger face for its headers
(flash 9, pro 7–9: the editor is another change).

**2026-12-23, reversed:** the rejection above of "dropping `u` and `u/s` and the multipliers"
no longer stands. Marko, on the start phase: "many things are machine language still". The
build's numbers are named and written as docs/WORDS.md 2.3 and 3.5 say (signed percents
against a baseline of 10 in the attribute, lengths in words or metres), and "action mode" is
the control style "Action" (docs/WORDS.md 2.8).
