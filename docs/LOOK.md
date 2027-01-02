# The look: props in hands, the skin, the screens as grids, the hotbar (v1)

Phase 14 (PLAN.md 11.8), second half; CONTENT.md is the first. The game plays but looks
like its test harness: a grey mannequin with empty hands, panels of flat colour, lists of
words in a five-by-seven font, three bars and no sign of what a body can do or when it can
do it again. This is the contract for what changes: a weapon drawn in the hand of whoever
wears or swings one, a toolkit that draws pictures, the screens of ITEMS.md 6 and PARTY.md 8
redone as grids of icons with tooltips and drag, and a HUD with a portrait, the party and a
hotbar whose cells show their cooldowns — the menus of Ether Saga Odyssey, measured in
kilobytes.

Code follows this document; a change to either goes in one commit. v0 was the proposal
(2026-10-03, reviewed in 11.1); the director's decisions are in 9; v1 is what Phase 14
built (11.2: found by running it; 12: measured). The same evening the director played it
and three things changed (11.4): an atlas per UI scale and drawn faces instead of one
atlas of dots magnified (2.2, 2.3), the grip (6.3), two pixels a dot at 1080 lines
(CLIENT.md 3). Then, having played it in a browser, the fight had to be seen: section 13
(the wedge a swing hits and its slash, bolts, areas, sparks, names over bodies; protocol
v9).

## 1. Principles

1. **Everything the toolkit draws is still quads into one atlas, in one draw call.** The
   HUD of Phase 7 draws rectangles and glyphs as quads into a font atlas (`hud.rs`). The
   atlas becomes RGBA and holds the skin, the icons and two real fonts beside the old
   glyphs (CONTENT.md 5.2); a picture is a quad with other texture coordinates. No new
   pipeline, no second texture, no text rasteriser in the client.
2. **Never wait for art** (CONTENT.md 1.4). Until the atlas is loaded, and on a machine
   whose bundle is missing, the toolkit draws exactly what it draws today. Every piece of
   the skin has a plain fallback (a plate, a line, a glyph); a missing icon is a glyph.
3. **The rules of the screens do not change** (ITEMS.md 6): a thing is picked by what it
   is, nothing is picked once it is gone, nothing is said the hub did not say, a screen
   takes only the answer it waits for. Icons, tooltips and drag are new ways of pointing at
   a thing and acting on it, not new rules. Every action a drag does, a button does too, so
   a UI script and a keyboard reach everything.
4. **The sim and the wire carry keys, never looks** (CONTENT.md 1.5). A body's `Look` is
   two indices; the client finds the files.
5. **Measured.** The hotbar and the panels cost a fraction of a frame on the iGPU; a prop is
   one more draw call for a body that holds something; the browser build stays under its
   megabyte or the director raises it knowingly (9).

## 2. The toolkit, second version (`ui.rs`, `hud.rs`, `font.rs`)

### 2.1 Primitives

`Canvas` keeps `size`, `rect` and `text` and gains:

| Call | Draws |
|---|---|
| `image(rect, piece, tint)` | a piece of the atlas stretched to `rect`, times `tint` (white = as painted) |
| `frame(rect, piece)` | a **nine-slice**: the piece's corners unscaled (a texel a pixel at the atlas's own scale), its edges stretched one way, its middle both ways; insets come from the atlas's piece table |
| `wedge(centre, radius, from, to, colour)` | a filled circular sector in sixteenths of a turn, as a fan of triangles: the cooldown sweep |
| `layer(n)` | everything after this goes to layer `n` (0 plates and wells, 1 bodies drawn into the screen (5), 2 pictures and text, 3 the tooltip and the dragged icon, 4 the cursor, unused); the HUD issues one draw per layer in order. The game's own HUD (3) stays on layer 0 in call order, so a screen's plates cover it as they covered the bars before there were layers |
| `text_in` a face | `FaceId::Small` (the built-in five-by-seven: what there is before a bundle) and the skin's six (2.3); a face not in the atlas falls back to `Small`. A screen names a `ui::Style`, not a face (2.5) |

An icon drawn in a slot or a portrait is recorded as `Seen { kind: Image, text: <icon key>
}` (`item/sword`, `portrait/striker_mail`), so a test or a script asks `expect image
item/sword` the way it asks for a label.

### 2.2 The atlases (`ui.gma`, `ui2.gma`, `ui3.gma`, `ui4.gma`)

**One atlas per density**: texels a dot, 1 to 4, the UI's scales (CLIENT.md 3). The client
draws with the atlas of its scale, so **a texel is a pixel and nothing is magnified**: a
glyph is rasterised from its outline at the size it is seen at, an icon is baked at 64
pixels for a scale of two and not at 32 and doubled, a frame's hairline is a pixel or two
whatever the scale. (v1 had one atlas of dots drawn two to four times larger with nearest
sampling, which is what "ultra low res" was: 11.4.)

Each is written by `gm-tools content build` (CONTENT.md 5.2) and read in one call with
`miniz_oxide` (already linked): `GMA2`, the **density**, `w`, `h` (each ≤ 2048), the **piece
table** (name hash, rect, nine-slice insets), the **glyph tables** (per face: the line
height and the ascent; char → cell, bearing, advance), the **icon table** (key hash →
cell, `32 × density` square), then the RGBA8 texels, one zlib stream whose inflation is
bounded by `w × h × 4` (the atlas has its own reader and its own bound, not the `.gmm`
reader's 2 MiB). **What a layout counts with is in dots and is the same in every one of
them**: a face's line height and ascent, and a glyph's advance, written in quarters of a
dot; cells, bearings and insets are texels. A screen is therefore laid out the same at
every scale and with whichever atlas, and a test of the tool holds the four to that
(`the_atlases_differ_in_texels_and_in_nothing_a_layout_counts`).

The manifest lists them (`atlases`: density, file, hash, bytes). The client reads `ui.gma`
at start and asks every frame for the atlas of the scale it draws at
(`Content::want_atlas`): a change of scale (the window, the setting) reads the other file
once (in a browser: fetches it), and until it is here the HUD draws with what it has, the
same layout, coarser. A scale without an atlas takes the densest one under it. The
sampler magnifies with nearest (a nine-slice's middle, a thinner atlas standing in) and
minifies with linear (a panel that had to give way to a small window). Nothing is drawn at
a part of the scale any more (2026-12-23): small print is a face of its own (2.3).

The five-by-seven glyphs of `font.rs` are copied into each too (a dot a square of the
density), so the client draws with one texture whether an atlas loaded or not: the
**built-in fallback atlas is made as RGBA8 at start** from the same glyph bitmaps (white,
the dot as alpha), at density 1.

**The icon sheets** (2026-12-24, CONTENT.md 8): the painted pictures of abilities, statuses
and the things used with a key are not in these atlases but in `icons.gma` .. `icons4.gma`,
the same format with icons alone, fetched after the atlas and bound as the HUD's second
texture (`Hud::set_icons`); `Hud::icon` looks there first. The atlas keeps what is drawn
before a sheet arrives: the kinds' glyphs, the elements, the materials, what is baked.

The pieces the toolkit asks for, by name, are the skin's (2.5: 100 of them; `skin.toml` maps
each to a picture and its insets in dots, and the tool refuses a piece its list does not
know, and a list entry the skin lacks). A missing piece draws its fallback (a flat plate
or a line in the palette's colours): what is drawn before the bundle is here.

A piece is `name.png` at one texel a dot, and may have `name@2x.png`, `name@3x.png` and
`name@4x.png` beside it: the same piece drawn finer, each exactly that many times the
first one's size (the tool refuses another size). A density without a file of its own is
the first picture enlarged, each texel a square: for a piece of straight lines counted in
dots that is no loss, so since 2026-12-23 only the pieces with a slope or a curve have the
three finer files. A nine-slice's middle is stretched, so nothing in a middle may vary
along the way it is stretched (v1's grain became squares the size of a fingernail).

### 2.3 Fonts

**Six faces** (2026-12-23; two until then: Text at 15.5 and Title at 20, both with all 308
characters) rasterised by the tool from the font files in `assets/content/ui/` (OFL or CC0
only, named in LICENSES.md), **once per density from the outlines**, with the coverage the
rasteriser gives as alpha. `skin.toml` gives each its height in dots from the top of its
ascenders to the bottom of its descenders (Fira Sans: 1.2 em, so 13.2 is an em of 11 dots,
22 px at 1080p, where a dot is two pixels). The tool's `FACES` gives each its id in the
atlas and **what it is rasterised for: as few characters as the strings it carries allow**,
because a glyph is paid for in all four atlases. Measured by `gm-tools content report
--atlas` (each atlas assembled again without the face; bytes at 1 / 2 / 3 / 4 texels a dot;
the atlases whole are 162,438 / 410,637 / 731,659 / 1,067,461, under their caps of 262,144 /
524,288 / 917,504 / 1,310,720; they were 141,823 / 378,887 / 689,707 / 995,058 with two faces):

| `ui::Style` | `FaceId` (atlas id) | Font, `skin.toml` size | px at 1080p | Line / capitals (dots) | Characters | Bytes in the atlases |
|---|---|---|---|---|---|---|
| `Small` | `Caption` (3) | Fira Sans Medium 10.8 | 18 | 9 / 7 | 118: `Words` | 5,763 / 13,070 / 20,193 / 27,668 |
| `Text` | `Text` (1) | Fira Sans Medium 13.2 | 22 | 11 / 8 | 308: `All` | 17,416 / 39,612 / 60,569 / 84,328 |
| `Head` | `Head` (4) | Fira Sans Medium 16.8 | 28 | 14 / 10 | 118: `Words` | 9,956 / 21,453 / 30,966 / 44,627 |
| `Big` | `Big` (5) | Fira Sans Medium 24 | 40 | 19 / 14 | 88: `Fixed` | 11,927 / 24,910 / 37,396 / 50,463 |
| `Title` | `Title` (2) | Gamengine Title 20 | 35 | 19 / 14 | 88: `Fixed` | 11,384 / 26,840 / 41,144 / 58,369 |
| `Display` | `Display` (6) | Gamengine Title 34 | 60 | 31 / 23 | 70: `Headline` | 17,287 / 39,730 / 62,298 / 88,324 |

- `All` (the text face alone: what a person may type, and what another tongue needs):
  printable ASCII; of the Latin-1 Supplement the signs `¡ § « ° ± · » ¿` and everything
  from `À` to `ÿ` (`×` and `÷` among them); Latin Extended-A whole, `Ā` to `ž`; and the
  typographic marks `– — ‘ ’ “ ” … ‹ › • − → €` (13.12).
- `Words` (the game's own words and people's names: captions, key caps, names): printable
  ASCII, Gaj's ten letters (all a name may hold beyond ASCII, CLIENT.md 7) and the marks
  the game writes, `° · × – — ‘ ’ “ ” … • − →`. A tongue with other letters adds them to
  `charset`.
- `Fixed` (a title, a name on a banner, a number over a body): letters, Gaj's, digits, the
  space and `. , ! ? ' - : & ( ) / + % × −`.
- `Headline`: letters, digits, the space and `. , ! ? ' - :`.

A character the font has no glyph for is left out of that face rather than baked as the
font's box (the title font lacks `→`), and the client draws what a face lacks as `?`: so
**chat and anything typed is drawn in `Text`**, and a name from data never in `Title` or
`Display`. The metrics are made for layouts and are the same at every density: the
**ascent** is the height of the face's capitals to the nearest dot (the baseline lies that
far under the line's top, and an accent stands over the line), the **line** is that and the
descent, an **advance** is the outline's own to the nearest quarter of a dot (the pen runs
in quarters and each glyph lands on a whole pixel). The client knows nothing of TrueType.
The scale rule is CLIENT.md 3's (whole dots, 1 to 4 by the frame or the setting); every
face is drawn at the whole scale, so a texel is a pixel: the least text on any screen is
`Small`, 18 px at 1080p.

**The title face** is "Gamengine Title" (`gm_title.ttf`): MedievalSharp with a small `w`
that reads. MedievalSharp's own is the uncial one, a `u` with a second bowl: at the Title
and the Display size "Town" read as "Toun", "Bow" as "Bou", "How do you play?" as "Hou do
you play?", "Show me the way" as "Shou me the uay", "New character" as "Neu character"
(rendered and looked at on 2026-12-23; "Who are you?" and "The Warden" read, their `W`
being the capital). `scripts/dev/title-face.py` (fontTools) gives the small `w` the
capital's own construction, two of the font's small `v` crossed, and renames the font,
"MedievalSharp" being a reserved font name of its licence (LICENSES.md). Rejected: sending
each misreading string to the head face (the place the game opens in is "Town": the title
face would have been the exception on its own screens); Almendra Bold, Macondo, IM Fell
English SC, New Rocker and Metamorphous (rendered beside it: the first four read, but each
changes the look the mockups are drawn in; Metamorphous's `d` is uncial and misreads). The
rule stays: **fixed strings only** (stages, places, a window's or a card's title), never a
name from data, which is `Head` (`ui.heading`, a name over a body, is in the head face).

The words of the game's own HUD are in these faces too when the atlas has them: its lines
in `Text` (`Hud::print`, `Hud::label`), its small print (a key's cap, a count, a bar's
label and numbers, a name over a body, the corner hint) in `Caption` (`Hud::small`), the
own name in `Head`, a number over a body in `Big`, `Head` or `Text` by whose it is. The
five-by-seven face remains what is drawn without a bundle.

### 2.4 Widgets

Kept: label, button, field, list, check, slider, paragraph. New:

- **Grid** of **slots**: `n` columns of 36-dot cells (a 32-dot icon with a 2-dot rim); a
  slot holds a thing by id (an item, a listing, an offer), its icon, a corner mark (`worn`,
  `new`, `taken back`, a stack count later) and, under a stall's cell, its price. Hover
  shows the tooltip; a press picks; a press that moves four dots with the button down starts
  a **drag**. A grid whose things do not fit is scrolled in rows: by the wheel and the keys
  as lists are today (CLIENT.md 3), and by a **scrollbar** at its right edge (`scroll_rail`,
  `scroll_knob`: a drag on the knob, a click on the rail), which lists get too, so a
  machine without a wheel reaches everything.
- **Tooltip**: after 150 ms of hover over a slot, the item in full as 6.1 of ITEMS.md puts
  under the list today (what it is, its budget, everything it does, what is worn in its
  place, what it is made of), in a `tooltip` frame beside the pointer, inside the frame.
  Over a hotbar cell: the ability's name, cost, cooldown and what it does (the pack's
  words). Over a party frame: the member's name and state.
- **Drag**: the icon follows the pointer on layer 3 (`cursor_drag`); a **drop target** is
  any slot or panel that says it takes the thing (the weapon slot takes a weapon, the trade
  pane takes an unworn item, the storage grid takes an item, the stall grid at one's own
  stall opens the price page); a drop elsewhere is nothing. The drop does exactly what the
  button for it does (`Wear`, `Offer`, `Store`, `Take`, `Sell`), through the same code,
  with the same gate (one change a second, ITEMS.md 5).
- **Paperdoll**: a rect that a body is drawn into (5): the own frame, armour tint or model,
  the held prop, idle, turning as the pointer drags across it.
- **Portrait**: a 32-dot icon from the manifest (CONTENT.md 5.3: the look the body is
  drawn in, head and shoulders) in a `portrait_frame`. **Whose it is, one function says**
  (`app/faces.rs` `face_of`, 2026-12-24): the HUD's plates and rows and every window about
  somebody ask it; none picks a face itself.
- **A window about somebody** (`Ui::window_of`, 2026-12-24) has their face in its bar
  before the title: a stall's, the smith's, a trade's. **A list of people** (`Ui::row_faces`
  before the list, `face_list_height` high) begins each row with a head of 16 dots, or the
  first letter of the name where the bundle has none: the people's page, the tavern.
- **Bar** with a track piece and a tinted fill, numbers inside. (The HUD's own bars have
  their label before and their numbers after the track since 2026-12-23: never on the fill.)

### 2.5 The skin (2026-12-23)

**The rule: wood holds your things, paper is the game speaking.** Dark oak windows and
plates with a bronze line for tools (bars, the hotbar, the bag, the character); parchment
with ink for what the game tells (a tracker, a prompt, a card, the map). The contract is
the mockups (`campaign/specs/ui-mockups/`, 2026-12-23): everything is flat and counted in
dots, lines one dot wide, no curve, no gradient along a stretched middle.

**The palette** is one table, `assets/content/ui/palette.toml` (54 colours with what each
is for). `scripts/dev/skin-gen.py` draws the pieces from it and writes it as the client's
constants (`ui/theme/palette.rs`, in linear light: the HUD's shader multiplies in linear
light and the surface is sRGB, so a colour of the table and a piece painted in it are the
same pixel); `ui/theme.rs` names the roles (`TEXT` is bone, `FAINT` dim, `FOCUS` gold,
`WARN` the red of a loss, `PLATE`, `WELL`, `PICKED`, `HEALTH`, `STAMINA`, `MANA`, `SHINE`)
and two tests hold it: `the_theme_is_the_palette`, and `every_ink_reads_on_its_ground`,
which computes WCAG's contrast of every ink on every shade of its ground and refuses one
under 4.5 to 1:

| Ink (`ui::Ink`) | On wood | oak `#241a14` | well `#15100d` | button `#35271d` | picked row `#3a2c1f` | a plate over white | On paper | paper `#eadfc4` | inset `#dccfae` |
|---|---|---|---|---|---|---|---|---|---|
| `Bone` | `#f4ecdb` | 14.5 | 16.1 | 12.2 | 11.5 | 13.3 | `#2a2018` | 12.0 | 10.3 |
| `Dim` | `#c2b49c` | 8.4 | 9.3 | 7.1 | 6.6 | 7.7 | `#5a4b39` | 6.3 | 5.4 |
| `Off` | `#a39480` | 5.8 | 6.4 | 4.9 | 4.6 | 5.3 | `#625340` | 5.6 | 4.8 |
| `Gold` | `#f3cf6a` | 11.3 | 12.5 | 9.6 | 8.9 | 10.4 | `#9a2a1f` (the red ink) | 5.8 | 5.0 |
| `Good` | `#7cc25e` | 7.9 | 8.8 | 6.7 | 6.2 | 7.3 | `#296427` | 5.4 | 4.6 |
| `Bad` | `#ee7060` | 5.8 | 6.4 | 4.9 | 4.6 | 5.3 | `#9a2a1f` | 5.8 | 5.0 |

Three colours differ from the mockups' `mock.css` for this: `bad` (`#e5604f` was 3.9 on the
picked row and 4.2 on a button), the green ink (`#2c6a2a` was 4.2 on the inset) and the
lead button when off (`#8f7b4c` held ink at 3.9; now `#a38d58`, 4.9). A plate is `#1b1410`
at 94%: nothing informational stands on a see-through ground (the old `hud::SHADE`, black
at 55%, is gone). The words on a piece stand on the piece: a key cap on wood is paper and
carries ink, the open tab, the picked segment and the lead button carry ink, a button
carries bone even on a card (`theme::ground_on`).

**The pieces** (100; names are what the toolkit asks for):

- wood: `window` (a dark line, a bronze line, a dark bronze line, the lit upper edge),
  `window_bar`, `tab`, `tab_on`, `plate`, `well`, `tooltip` and its pointer `tooltip_tip`
  (`_right`, `_down`, `_left`), `toast`, `tag`, `tag_ally`, `tag_foe`, `chip_good`, `chip_bad`, `row_on`;
- buttons and choices: `button`, `button_hot`, `button_down`, `button_off`, the one lead
  button of a screen `button_lead` (`_hot`, `_down`, `_off`: gold with a darker foot, ink
  words), `focus_ring`, `seg`, `seg_on` (on a card `seg_paper` and `seg_on_paper`: there the
  picked one is the dark one, so that it stands out from its ground as on wood), `step`, `step_on`, `step_done`, `keycap` (paper,
  ink, a two-dot foot: a key is drawn as a key) and `keycap_dark` (the same on paper),
  `field`, `field_focus`, `check_off`, `check_on` (and `_paper` of both), `pip`, `pip_on`,
  `slider_rail`, `slider_knob`, `scroll_rail`, `scroll_knob` (and `_paper` of both);
- bars: `bar_track`, `bar_track_paper`, `bar_fill` (white, tinted), `bar_tick`;
- cells, slots, portraits: `cell`, `cell_locked`, `cell_next` (gold line: the next to be
  earned), `cell_new` (gold halo), `slot`, `slot_hot`, `slot_picked`, `slot_worn`,
  `slot_off`, `slot_ghost_<place>` (six silhouettes, gm-content's `Place`) and `slot_ghost_<layer>` (four:
  the parts of a craft, `core`, `frame`, `catalyst`, `gem`),
  `portrait_frame`, `portrait_foe`;
- paper: `paper`, `paper_inset`, `stud` (a card's four corner studs), `row_on_paper`;
- the journey's map (white, tinted by the client; 2026-12-24): `tick` (16 dots, larger than
  `mark_done`), `medal_cut` (what lies outside a round of 44 dots, laid in the card's colour
  over a square picture's corners), `medal_ring`, `medal_halo` (a second line, 48 across);
- marks: `lock`, `mark_done`, `mark_here` (white, tinted), `card_done` and `card_dead` (32 dots,
  white, tinted: a card's head, CLIENT.md 4.8), `mark_new`, `mark_taken`,
  `mark_worn`, `waypoint`, `edge_arrow` (`_down`, `_left`, `_up`), `ring_self` (solid),
  `ring_ally` (dashed), `ring_foe` (double: shape as well as colour), `coin_gold`,
  `coin_silver`, `cursor`, `cursor_drag`.

The old skin's `panel`, `panel_title`, `bar_frame`, `hotbar_cell` and `hotbar_key` are gone
(their call sites ask for `window`, `window_bar`, `bar_track`, `cell`, `keycap`). All 88
together cost 8,079 / 15,876 / 23,044 / 36,264 bytes in the four atlases (measured as the
faces are, 2.3); the three rings alone were 16 KB over the four atlases at 32 dots and are 24.

**The glyphs of kinds** are icons, not pieces (`icons/kind_<kind>.png`, key `kind/<kind>`;
gm-tools `KINDS`: attack, second, guard, skill, spell, signature, item): what a cell shows
of an ability or a thing that has no picture of its own, a bone mark on the cell's own
ground. The same script draws them; the icon sheets to come may repaint them.

**To change the skin**: edit `palette.toml` or `scripts/dev/skin-gen.py`, then

```sh
scripts/dev/skin-gen.py            # Pillow: the pieces, skin.toml, the kinds, ui/theme/palette.rs
scripts/dev/title-face.py          # fontTools: only when the title font's source changes
cargo run -q -p gm-tools -- content build
cargo run -q -p gm-tools -- content report --atlas    # what each face and the pieces cost
cargo test -p gm-client theme                          # the palette held, every contrast computed
```

No picture of the skin is edited by hand: the PNGs are the script's output, and the script
removes a PNG in `assets/content/ui/` that it did not write.

**Rejected.** Fractional UI scales (a hairline of 1.5 px, two more atlases; the type scale
gives the sizes between). Keeping the old piece names as second names of the new pictures
(a leftover is a thing to explain). A fill with its lit edge painted in (a tinted picture
can only darken: the body of a bar would be off its palette colour; the edge is `SHINE`
laid over, white at 22%). The pieces at four drawn densities each (a flat piece enlarged is
the same picture: 178 files where there would be 352). A dimmer ink for a row that is off
(`OFF_DIM`: anything under `off` is below 4.5 to 1; it is `off` now). The title and big
faces with every ASCII sign (the 19 signs no title holds, and rings of 32 dots where 24
do, were 67 KB over the four atlases).

UI scripts (CLIENT.md 9) gain `hover NAME` (the pointer there), `drag NAME TARGET` (a
press on the first, the pointer moved a quarter of the way a frame, let go on the second:
real input is still the gate's xdotool) and `expect image KEY`.

A grid draws every slot of its holder (24 for the inventory, 60 for the storage, 12 for a
stall, six and twelve in a trade), the empty ones as wells. A cell is found by a script as
its row was (`sword  slash +2.0%  worn`; a listing adds its price), and the `Seen` of the
picked thing's words under the grid stays, so every script and test of Phases 11 and 12
runs unchanged.

## 3. The HUD in the game

**As built 2026-12-24 (the start-phase campaign, UI-06; `app/hud_view/`).** The HUD is a frame
of the toolkit of its own (`Ui` on the HUD's canvas, 2.4's kit), drawn before the screens'
frame and on one layer (`Hud::one_layer`; the same canvas type as the screens', so the toolkit is compiled once): a window's plate covers every word of it. What it says is
read from the zone's state once a frame into `HudFacts` (`facts.rs`) and drawn from there by
pieces that know nothing of the connection, so a test lays the same HUD out on a recorder at
every size of `ui::tests::SIZES`. Everything a player can read is on the frame's record,
which the app puts in front of the screens' (CLIENT.md 9): `hud.hp`, `hud.st`, `hud.mp`,
`hud.squad.<n>`, `hud.party.<n>`, `hud.status.<key>`, `hud.cell.<n>` (an ability's cell by
its place, from one), `hud.item.<cap>` (`hud.item.f`), `hud.target`, `hud.target.status.<key>`,
`hud.tracker`, `hud.goal`, `hud.ammo`. Every word is the table's (`[ui.hud]`, `[pool]`, `[role]`,
`[order]`, `[status.*]`, `[stage.*]`, `[place.*]`, `[cell.*]`, `[cellstate]`, `[binding]`):
no English literal is in `hud_view`. `HudPlaces` (`layout.rs`) says where everything stands;
`build_hud` returns it, the app keeps the last one (`App::hud_kept`), and the lanes of what
the game says (`notice.rs`: banner, lesson, prompt, toast, the corner's and the chat's
plates) are moved by it to where the HUD leaves them room (`HudPlaces::lanes`: the toasts
under the tracker's foot, the lesson over the statuses' row, no corner plate where the bar
reaches it).

On a phone's page the way to fullscreen is a strip beside the picture (WEB.md 3.7), so the
HUD has the whole of its frame, always. (Until 2026-12-24 it was a bar across the frame's
top, and the HUD began under it: `HudView::top`, gone.) The hurt edge is three thin bands, the widest a
twenty-fifth of the frame's height, drawn under the plates: it covered the squad's rows
when it was a ninth of the frame.

The frame's margin is 10 dots. A frame under 760 dots wide (1280 x 720 at scale 2) is
**narrow**: no portraits on the squad and the one fought, no "shrugs off", no corner plate,
the cells 56 dots apart in place of 60 (as wide as a cell's name plate: at 52, until
2026-12-24, "Flame Burst" lost its last letter under the next plate), the one fought between the own plate and the tracker
in place of the middle. A finger's frame has no key caps, small print in the text face
(the toolkit's rule), and round buttons (MODES.md 5.6).

What was here until then (bars with the numbers on the fill, the squad as "1 Ironclad tank
follow", the objective as one dim line top centre, names of abilities inside cells without
a picture, a status as a 24-dot square with a sweep) is in the history of this file.

### 3.1 Top left: the own body, the squad

One `plate` of 218 by 68 dots: the portrait of the body's look (`face_of`) in a
52-dot `portrait_frame`; the name in the largest of head, text and small print that leaves
its row's end free; the body's name after it in small print (`body.<key>.name`); at the
row's end the binding's mark, "Unbound" as ink on gold and "Bound" in dim (from the zone's
`Journey`; a preset, which has no journey, has none); then health, stamina and mana, each
a `Ui::meter` with its label before it (`HP`, `ST`, `MP`) and its numbers after it in one
column, never on the fill. Mana shows from the first second. A name too long for its place
in small print ends in dots, here, in the squad's rows and on the one fought (2026-12-25;
one of 24 letters ran in under "Unbound").

**A bar rises evenly** (2027-01-01, `hud_view/glide.rs`). What is drawn of HP, ST and MP, and
of the health in the squad's rows, over the bodies and on the one fought, follows the value:
upward over about 0.3 s, never above it and never back, since the zone's word is in whole
points (a point of MP is a ninth of a young character's bar); downward at once. The numbers
are the drawn ones. A seated body pays for nothing, so its ST and MP wait out a forecast put
right by up to two points instead of falling back. What the hand can pay for is asked of the
value, not of the picture.

Under it, touching it, the squad's plate: a row a companion with its portrait (28 dots;
the look it is drawn in: a lent Ironclad's helm, a hired Brute's own face), its name from the table (`companion.<preset>.name`) and its role in a word
(`role.*`: Vanguard, Healer, Striker, Scout), under them what it does now, and its health as a
thin bar. In a narrow frame a row has no portrait and is one line: what it does at its end,
the role left out where that needs the room. **No digit stands before a name**: "1
Ironclad" read as a key. The party's other people follow as rows of the same shape (a
face while they are here, a name; "Away" for one who is not; no bar: the wire has no whole
for a person's health, and in a narrow frame the row is as high as its name).
On the record a row says the table's sentence (`squad.row`: "Mender, Healer, heals you").

**What a companion does is what the zone says it does** (2026-12-24, HUD-2). Until then the
row's end was the word of its standing order, which is "follow" whatever happens, so all three
were "at your side" while they fought the Warden a room away. `SquadEntry::doing` (PROTOCOL.md
48) carries what the companion's own mind decided this moment, and the row words it, the first
that holds:

| The zone and the snapshot | The row (`order.*`) |
|---|---|
| its health is 0 | "Down", in red |
| `Fight(id)` | "fights the Warden", "fights a venomer" (`creature.<key>.a`) |
| a healer who is mending nobody else, while there is venom on the player | "this one needs the shrine" (2026-12-25: no companion takes it off) |
| `Heal(id)`: a heal is on its way, or she is finding a clear line for one | "heals Ironclad", "heals you", "heals itself" |
| `Spent`: somebody is wounded and there is no MP for it, in a fight (v48) | "out of MP, cannot heal" |
| `Rests`: the same with no fight on (v48) | "sits to get MP back" |
| `Wait(id)`: it would fight this one and holds back, its commander opens that fight | "waits for your first blow" |
| `Holds(id)`: the same once that fight is on, whoever struck first (v48) | "holds the line for you" |
| `Hold`, `Move` | "holding here", "on the way" |
| `Follow`, within 8 m (once there, until 10) | "at your side" |
| `Follow`, further | "follows you, 23 m" |

Before the first snapshot that has it, a row says nothing of what it does. *Rejected:* a client
that reads it from the blows it sees (`Hit`): it cannot tell a companion that holds back from
one with nothing to do, and one on its way to a fight says nothing until its first blow lands;
"coming, 23 m" for a follower: in a passage its place is 11 m behind, and it stands there.

### 3.2 Bottom centre: the hotbar

`app::hotbar` makes the cells and `--report` prints them (`hotbar=LMB:sword:ready:1.00,...`:
key, ability, state, how ready; `items=F:kit:3,...`; `item_refused=`), as before. Each is
drawn by `Ui::cell`: a 44-dot box with the ability's picture (the manifest's `icon`; the
glyph of its kind, `kind/<kind>`, until it has one or its sheet has arrived), the cap of
its key over the upper left corner (the action map's, for this style and platform; none
under a finger), and **the name whole under it on a plate**, two lines at most, from the
table (`ability.<key>.name`; never the key: `knife_han` was a key cut to the cell). A test
wraps every ability's name of the table at the narrowest pitch, in small print and in a
finger's text face. The kind follows from the slot: the weapon's blow `attack`, its second
move `second`, the guard `guard`, the body's skill `skill`, the weapon's spell `spell`, the
Essence's form `signature`, a stack `item`.

States, read from the own predicted mover as before: **ready**; **cooling** (the picture
shaded from the top by what is left, the seconds in the middle when more than one);
**unaffordable** and **silenced** (dimmed; a red bar across a silenced one); **active**
(a gold rim). A chain's stage is a numeral bottom right.

**Locked cells are on the bar, in their places** (START.md 7.3). The second move while
`Worn.locked` has `SECOND`, the weapon's spell while it has `SPELL` (where the weapon in hand
brings one), the signature until the Essence has woken, and until the ladder gives the
body's skill from the start (J4) that one too. The skills not earned stand after the ones
that are, with the keys they will have. **One rule for all of them** (2026-12-24, HUD-2):

- the **name plate** says what any cell's says, in the dim ink: the ability that will sit
  there, whole, in two lines where it needs them ("Shield Bash", "Illusion Slash"); the
  cell's own name (`cell.<slot>.name`) only where nobody knows the ability yet (the
  signature, whose form is chosen at the Rite). Earning it changes no word of it;
- the **box** has the ability's picture dark, a padlock (`IconState::Locked`), and on its
  foot, on a dark band, where it opens ("The Yard", "The Gate", "The Rite":
  `journey.toml`'s `opens`, worded by `place.<stage>.the`; without its article where that
  does not fit the box; nothing where neither does, and the tip has it);
- the first of them on the journey is lit (`cell_next`, the place in gold).

(Until then the place took the second line of the name plate, so a name of two lines gave way
to the cell's own name, and that, a dot too wide itself, to "Locked": "Shield Bash / the
Yard" beside "Locked / the Gate" though the hub had named the spell. *Rejected:* a third line
on the plate: the bar would stand 12 dots higher in every frame for three cells.)
`--report` has them
too (`2:kick:locked:0.00`). For four seconds after `FromZone::Unlocked` the cell it names is
lit (`cell_new`). With a free pointer resting on a cell (the Classic style, a finger held)
a tip stands over it: the name, what it is, the table's line, its rules in plain numbers
(`describe::rules_line`); for a locked one "Earned at the Gate:" and the stage's task.

**The item cells** stand after the abilities, 10 dots further: the four of ITEMS.md 6.1 on
`F`, `8`, `9`, `0`, **each drawn only while something is set on it** (the kit on `F` for a new
character: "Bandage", `×3`); dim with none carried; shaded while the use runs. A press that
uses nothing says why on a plate over them for a second. A finger's `Hot(n)` is the `n`th
cell shown; a locked one does nothing.

### 3.3 Above the hotbar: statuses

The own statuses as chips from the bar's left end, over the key caps: the status's picture
(20 dots; it brings its own red or green rim), its name from the table (`status.<key>.name`:
"Slowed"), the whole seconds it still lasts, the stacks as `×2`; a harm's chip in the red
line and a boon's in the green (`chip_bad`, `chip_good`). Several of one effect are one chip
with their number and the time of the longest (2026-12-25, B-51: five "Bleeding" in a row);
one that does not pass by itself says what takes it off in place of a time ("Venom ×2 to the
shrine"). A row that would pass the bar's
right end goes on above.

### 3.4 Top middle: the one fought

A plate for **a target the player chose** (the Classic style's) **or the body the own hand
hit or that hit the own body in the last 8 s** (`HudState::fought`, forgotten with all else of
a zone at the next one's Welcome, where the same number is another body:
`HudState::in_another_zone` names what stays, which is the character's; while the own hand is at
one, another's blow does not take the plate); never "the nearest hurt creature", which is
what was here before. Its face (36 dots, the foe's frame; a wide frame): of what stands
there, a creature's own, a trader's own, a person's body's (`face_of`; until 2026-12-24 a
creature had its frame's face, so the Warden was the Brute); its name from the
table (`creature.<key>.name`), its health as numbers beside the name and a bar under it
(a creature's whole is the pack's; a stranger's health is not on the wire and has no bar),
its elements as pictures with the name of a single one, "Weak to" and (a wide frame) "Shrugs
off" with the elements' pictures: `Aspects::mult_against`, the matrix's own word.

**What is on it** (2026-12-27). The director: "Any status effect on enemy needs to show in HUD
so with target being selected, you see all buffs and debuffs on it, small indicators are
enough." Under the health of the one selected or fought, friend, foe or neither (under the line
of what it is, where it has one), stands a row of small indicators, one for every status the
zone says the body has (`RenderEntity::status`), harms first and then boons: the status's
picture of 3.3 (18 dots, 3 between them), whose own red or green rim says which it is, and no
word. As many as there are: a row that would pass the plate's right end goes on under it, and
the plate is as much higher. Under an indicator stand the whole seconds it still lasts, **where
the client knows them**: the zone sends that a body has a status, not for how long, so the
client keeps, for every body the own hand hits, the harmful statuses its kit's moves put on whom
they strike and the longest any of them lasts (`kit_puts`, `HudState::put`), and counts down
from the blow. (The pulses of a burn are words of the own hand too, and a word that may be one,
`a_pulse`, does not begin again a time that is counted already, `HudState::put_by`: until this
day it did, and a burn stood at its first second until it was gone. So a blow that lands on a
pulse's tick, one in ten in the town while the body burns, does not begin again what is there.)
A status of somebody else's, a boon, or one whose time is over while the zone still says it is
there has no number. With a free pointer resting on an indicator (the Classic style, a finger
held) a tip stands beside it, the bar's cells' own way: the name, "Harmful effect" or "Helpful
effect" with the time left, and what it does to who has it (`status.<key>.foe`: "Slower with
each layer; the third freezes it."). It hangs under the row's seconds and covers none of the
row. On the record each is `hud.target.status.<key>`. Fingers have the row too: the banner,
which hangs under this plate, is moved down by it where the plate has grown into its place
(`HudPlaces::lanes`), under fingers and at a desk alike.

(From 2026-12-26 until then it was the harmful ones only, three at the most, as lines of small
print, "Burning 4 s · Fire damage every second.", after Josip's "with duration and quick
description"; nothing for one who is no foe, and nothing under fingers. What each does is the
tip's now.) Open, for the wire does not say it (PROTOCOL.md, the 24 bits of `status`): the time
of somebody else's status and of any boon, and how many layers there are. And the time is the
kit's longest, not the move's that struck: the zone's word of a blow does not name the move.

**One who is no foe** (3.7) is told and not weighed: the bronze frame, no elements and no
"Weak to", and under the name what it is: what a townsman does (`person.<role>.line`), a
person's body, a companion's role with its health in green. Somebody the zone draws in a look
(a trader) is not called by the body behind it (`seen_body`): a line of its own for them is
not written yet. One that cannot be hurt has no health there or over its head.

### 3.5 Top right: the tracker, and the way

On `paper`, 200 dots wide, as high as its content (measured by `tracker_height`, which a
debug build holds to what is drawn; not by `Ui::dry_run`, which compiles the toolkit's
drawing again for the canvas that draws nothing): the stage's name in the
title face and "Stage n of N" (counted from `journey.toml`; on a row of its own under the one
name too long to share, "The Antechamber", which until 2026-12-25 was set in another face
instead); the task (`stage.<key>.do`, with
the place before it when it is done elsewhere); during the stage's own fight **the own
part** (below); "Earns" with the picture and the table's line (`stage.<key>.gives`, the
ability it opens for this body and this weapon filled in; the cell's name alone where that
is not known yet; no picture where it is coin or the way on; no such row where the line is empty: nothing is earned at the arrival, what
one has one came with); under a rule, where the objective is and how far in metres, or "Here",
and the journey map's key. While a window stands over any of it the paper is not drawn (its
last line looked out from under the inventory's edge until 2026-12-25), and keeps its place:
what hangs under it, a toast, a finger's *Menu*, does not move. Under a card on paper, which
dims the whole frame, it stays. The stage is the first of the journey whose trial the zone's
`Journey` does not hold (`ContentPack::current_stage`); before the zone has said, the stage
the kit's locks point at, as the old line read them. After the last stage the paper goes on with
the steps of `[[after]]` (`hud_view/after.rs`; START.md 5, since 2026-12-25), and past those
says `stage.after.do`.
The first stage (`arrival`: strike a dummy) is taken as done once the own hand has landed a
blow on a dummy in this sitting, whatever the zone has said: the blow is its whole rule, and a zone
without the ladder (before J4) never says it.

**The own part** (START.md 5; as it is since 2026-12-25, package J18). Only while the
stage's own fight is on, and **the zone's word alone** (`FromZone::Part`, held in
`HudState::part`; the client counts nothing). Four states (`ShareFacts`):

- Nothing of the player's counts yet: one sentence, no number and no bar, of what would
  count for the body he is (`TakingPart::role`): a tank reads "Strike, or take their blows
  on your guard, and the fight is yours", a healer of his wounded, the others of their own blows.
- Something does, and not enough: how far he is, by the way he is nearest to (`Own::by`). By
  the share: "Your part 4%", a bar of the whole with a mark where the stage is his, "A tenth
  makes it yours."; by his acts: "5 of 8", a bar of those, "8 make it yours."
- Enough so far, by his share alone: "Enough so far. Stay in the fight." A share falls again as
  his squad works on (100% after his first blow, 3% at the end of a fight he left): it is no
  promise.
- It is his whatever comes, by his acts: "Your part 31%" with its bar, and the sentence that says so by the one or two
  things most of the part is made of ("you healed your side and took their blows"); or, by his
  acts, "You healed 9 times. That makes it yours." In the Antechamber, while there is venom on
  him, the sentence is the shrine's.

A part is never rounded up to what is asked (9.9 is "9%"), and one that is not nothing is 1% at
the least. The sentences are `gm_words::part`'s, which the zone and the result card say too.
(For a day what the trial asks was never drawn, and a player had a green tick at 3%: B-7,
B-25.) Between fights nothing is said of a part. Once the Antechamber's fight is won and the wash is left (`over`), the task
is `stage.antechamber.do_2` and the way leads to the nearest shrine.
Until then the tracker drew the threshold ("0% of your party's work, or the last blow, makes
it yours") under the part of the *last* verdict, which stood there until the zone was left:
the review build's player read it through the whole of the Warden's fight. The client had no
arm for `FromZone::Part` at all.

**The shrine at work** (2026-12-25, B-11; `app/shrine.rs`): while there is venom on the own body
the water in the map's bowls (`shrine_bowl`, by a `gm_shrine`) shines and motes rise off it;
when the venom goes, a ring of that light climbs the body and what was in him goes up off him,
green and then clear, for the second the zone keeps the stage's card back. Drawn of what a
fire and a blast are drawn of (`fx.rs`), every frame, kept nowhere.

**What stands in the way** (2026-12-26; START.md 5, "Doors"; `hud_view/doors.rs`). While a shut
door lies before the room of one's own stage, that door is the task and the mark of the way
stands on it: "The door to the Hall is locked. Its key lies in the Gate's chest." while that
room's guards stand; "Open the chest." with the mark on the chest once they are down; "Open the
door to the Hall." once the raid holds the key. Which door it is follows from the journey (the
first shut one whose room is an earlier stage's), not from the map. One whose journey is walked
is shown the two that can be done and is sent to no fight. The washing of the venom goes before
all of it.

**The raid's key** is a chip under the task: its picture (24 dots; `fixture/key_brass`,
`fixture/key_skull`, baked from the models: CONTENT.md 5.3), its name, and "the raid's". It
lands in gold for half a second, on the first frame the HUD is drawn with it (after a scene, for
who watched one), and goes over a third of a second with its door. Under it, in the red ink, the
clock from the Warden's fall: "The Dungeon closes in 2:41."

**Until 2026-12-25** a room was shut to one body, and its edge was drawn to him alone as a pale
sheet (`fx::ward`) with "The Hall is shut to you until the Gate is yours." under the task. The
owner asked for real doors in its place; the sheet has no caller and goes with the rest of that
line.

**The way.** The objective's place is the map's `gm_goal` of the stage's key, else `to:<the
stage's zone>` (`Bsp::goals`, read once a map: `HudMarks`). While it is in the frame: the
skin's `waypoint` over it and a plate with the place and the metres. While it is not: a
plate at the edge of the side it is on, with a chevron (behind the camera: the side it is
on). Nothing where it is **here**, and the tracker, the journey's map and my character's window
say "Here" by the same answer (`GoalFacts::here`): where `E` is pressed at it (a door or a chest,
the altar, the shrine, the forge, a way out) from where `E` works, by the rule the prompt itself
goes by; at a place, within three metres. (Until 2026-12-27 it was three metres of the mark for
all of them. A door answers from 72 units of its middle, and the marks of the altar and of the
town's ways out stand a step beside the thing: there it said "Here", and `E` did nothing.) (The
third place START.md 5 names, the first creature of
the stage's encounter, a client cannot find: the zone does not say which creature is of
which encounter.) `HudState::way_to` holds a stage whose way was asked for (`App::lead_to`,
CLIENT.md 4.5.2): the tracker and the way are then that stage's until it is passed. Since
2026-12-24 the screens ask it for the present stage only, which clears it. The tracker's
paper opens the journey's map under a finger, and under the Classic style's free pointer.

**The way is a man where the stage is one** (2026-12-25, YARD-2). A stage whose trial names a
creature (`TrialDef::creature`: the Yard's Sparring Master) has its mark over the head of the
nearest of them in sight, and over the one who teaches the own body while he does, with his name
on the plate; the map's `gm_goal` only until one is in sight. (Three men of one name stood in
one picture and the mark hung in the air between two of them.)

**The teacher** (2026-12-25; START.md 5; `hud_view/teacher.rs`). What the Sparring Master says
stands on paper over his head (`hud_speech`): what he asks for until it is done, anything else
for five seconds, and it is a line of the chat's log. It lies over his name's plate, clear of the
plates that stand still, and the names keep off it. While his round is on the tracker's task is
the round's, in the keys of the hands ("Turn one of his blows: hold X when he swings."), and in
place of the own part, which is the whole in a fight that is one's own alone, "Round 2 of 3". Why
a guard failed floats up over the own head as a hurt does, in the same face: "Early", "Late",
"Mid-swing", "Face him" (in the first person under the aim). No sound is new.

### 3.6 Kept, and not the HUD's

The hurt edge, the sight of First Person and Action (MODES.md 15.3; none in the Classic style),
the combo's count, the gun's scope and magazine (13, MODES.md 3.8; the magazine on a plate
bottom right with "Reloading" beside it, and under fingers, whose buttons that corner is, at
the end of the row over the bar). The
zone's lines, the prompt at a usable thing, banners, cards and the corner's plates are
`notice.rs`'s (CLIENT.md): the HUD keeps their places clear. The corner is a plate with its keys as key caps,
what stands in reach is the prompt lane's, and the chat log has a plate (CLIENT.md 4.7).

### 3.7 Whose side a body is on, and what keeps clear of what (2026-12-24, HUD-2)

**One function says friend, foe or neither** (`hud_view/side.rs`, `side_of`), and the plate
over a head, the frame and the bar of the one fought and the ring at its feet are all coloured
by it:

| Side | Who | Plate and frame | Bar | Ring when chosen |
|---|---|---|---|---|
| friend | the own squad, party and team, the party's companions | blue line; bronze frame | green | the squad's, dashed blue |
| foe | a creature that fights (a dummy too: it is there to be hit), another team's, and whoever the own body has exchanged a blow with in the last 8 s | dark; red frame | red | double red |
| neither | the smith and everybody else the content marks `npc`, a stranger, a stranger's companion | dark; bronze frame | none: nobody's health is known, or there is none to lose | one thin pale line |

(Until then the plate, the frame and the ring each had a rule of its own: a creature was a foe on
the plate whoever it was, so the smith had the red rule of an enemy, and a stranger one clicked
had the red frame.)

**A name does not go under a plate.** The HUD's plates that stand still (the own body's, the
squad's, the statuses' chips, the one fought's, the tracker, the bar, the magazine's, a finger's
buttons) and what the
screens laid over the HUD in the frame before (what the game says, the chat's log, the windows) are listed
before the first name is placed (`clear.rs`, `plates`). A name whose head is behind one of them is
moved off it by the least that will do (it stops at the plate's edge), and one that would have to
go further than 60 dots is not drawn: the plate it would lie under names who is fought, and the
body is still there to see. The way's mark and its words move as one, up to 110 dots; behind
that they are the plate at the frame's edge, which itself stands beside whatever is at that
edge: a finger's *Menu* and *Sit*, a toast, a long squad (and is not drawn where a window leaves
it no place); the names keep clear of that one too. The numbers in the air are not moved:
they last a second and belong to a wound.

**A phone's frame has a few names, not all of them** (2026-12-25; a finger's frame under 950 dots wide, `few_tags`). It is
780 dots across where a desk's is 960 and more, and the playtest's picture of the Yard was ten
plates at once, each five times as wide as the dummy it named. There the one picked has its name,
however far it is, and of the rest the three nearest within eight metres; in the small face as it
is (every other small print under fingers is in the text's), without the element's picture, which
the plate of the one fought tells. A name that finds no room over its head is left out: moved
beside it or under it, as a desk's is, it lay on the body it named. And the way's mark stands
without its words: the tracker says where and how far, a hand's breadth away.

## 4. The screens as grids

Every page keeps its name, its buttons and its words (so every UI script of the gates still
runs), and shows its things in grids instead of rows:

| Page | Grid(s) | Besides |
|---|---|---|
| inventory | the 24 slots, 6 × 4, in the **bag** panel | the purse as two coins with numbers (gold, silver: PLAN.md 5.1 as corrected); the picked thing's words under the grid (three lines) and the tooltip on hover; **Wear**/**Take off**, **Sell**, **Store**, **Storage**, **Equipment**, **Close**. Beside it, shown or hidden on its own (EQUIPMENT.md 4, 2026-10-13), the **equipment** panel: the body in the open (5, `paperdoll_open`) between two columns of places (`armour` left; `weapon`, `off` right), the name and the class line over it, what is worn in words under it, **Take off**, **Bag**, **Close**; `O` opens it alone as the screen `equipment`. A drag onto a place wears, a worn thing dragged into the grid comes off |
| storage | the 60 slots, 8 across, scrolled | **Take**, **Back** (a drag between storage and inventory is Phase 15's: the two are pages, not one screen) |
| stall | the keeper's 12 listings, 6 × 2, the price under each cell | the buyer's purse, the picked thing's words and price, **Buy** / **Take back**; a listing is picked, never dragged |
| price | two fields: gold, silver | **List it**, the whole said back in words |
| trade | what you give (six slots) and what they give (six), each with its coin and `accepted` on its header line, marks on their cells (`new`, `taken back`, a dim struck cell for what is gone), the carried things in two rows of six under them | a drag from the carried into your offer offers, one back takes back; **Offer**, **Take back**, **Set coin**, **Accept**, **Cancel**; the 3 s lock and the `changed` word exactly as PARTY.md 6 |
| tavern, people | rows, as PARTY.md 8 (each with a face since 2026-12-24) | skinned |
| menu, settings, login, characters, new character | skinned panels and widgets | as CLIENT.md 4 |

The tallest panel is now the trade's: `ui::PANEL_HIGH` is 360 units (300 before), so a
window of 720 lines holds scale 2 exactly and one of 600 falls to scale 1 (CLIENT.md 3).
An empty equip slot says what goes in it whole (`weapon`, `armour`), in small print when
the word is wider than the slot.

A grid cell is found by `ui.find` by the words its row had, so `click "sword  slash
+2.0%"` still picks it, and the equipment's slots are found as `weapon: sword`,
`armour: nothing`, `head: hood` and so on by the twelve place names (EQUIPMENT.md 5).

## 5. Bodies drawn into a screen

The paperdoll is the game's own character renderer drawing into a rectangle of the
screen: after the world's pass and the HUD's layer 0, **a second render pass** with the
colour attachment loaded and **the depth cleared** draws the own body (its model or
mannequin, its armour tint, what it holds, idle, lit flat) with `set_viewport` and
`set_scissor` to the panel's rect and a camera of its own (`Renderer::render_with_doll`);
the viewport and the scissor are **set back to the whole frame** before the
HUD's layers 1–4 close the frame. The pass exists only in frames that have a paperdoll,
so the game's frame cost does not move. The doll's draws ride in the same block buffer as
the world's (`Characters::prepare_with_dolls`), after them.
The selector of CLIENT.md 4.2 and the equipment window draw the same body **in the open**
(`Ui::paperdoll_open`, `Paperdoll.open`): no well, what is behind the screen showing
through; on the selector its props are those of the templates worn (`template_prop`),
since no zone has sent a prop list.

**The body faces its camera** (2026-12-23, `app/doll.rs`, one view for every doll). It
rests at a yaw of 28 degrees (`DOLL_YAW`): the front, turned so that the weapon arm comes
nearer, on the left of the screen. It turns slowly by itself, once in 20 s
(`DOLL_TURN_S`, the speed gathered over the first second; from the three quarters through
the full front, so that the face is seen first and for five seconds), until it is dragged: a drag
takes over at once and the body stays where it is left, until another body is shown or
the screen is opened again. `Drag to turn` stands in small print under the selector's
body until it was done once. The camera stands 150 u in front at 31 u up, looking level
through a lens of 30 degrees (`DOLL_ZOOM` = the game's 75 divided by 2.5): 80 u of height
in view, and from further back when the rectangle is so narrow that 52 u of width would
not fit. *Rejected:* the camera of 2026-10-09 (46 u away with the game's 75 degrees),
which drew the near leg wide. The light stays flat (a key and a rim light of the doll's
own come with the stage it will stand on). *Why it is dated:* from Phase 14 until this
day the body was turned by 180 degrees, its back to the camera; the grey mannequin has no
face, so nobody saw it until the bodies got heads on 2026-10-23.

**Before the game it sways** (2026-12-25; creation and the characters, CLIENT.md 4.2; the
equipment window's body turns as above). Whoever took his time over the texts looked at a
cloak. It goes between 28 and -20 degrees, to and fro once in 14 s (`SWAY`, `SWAY_S`), and
shows its back only to a drag, which takes over and stays, as before. Until a body's own
model is here (a browser fetches it) nobody stands there (`Content::look_to_come`): what
stands in for its frame is somebody else (a Huntress on the list of characters was the
Soldier with her bow).

## 6. Props in hands

### 6.1 What is held

A body holds **one prop**, chosen by the zone and sent as an index (4): the `model` of the
weapon it wears (ITEMS.md 2) if it wears one, else nothing. Until 2026-10-13 a bare hand
held the `prop` of the primary ability (CONTENT.md 3), so a blade with no sword to its name
held one; the director tested it ("he still holds the sword even though inventory shows
no sword") and since then **what is not in the inventory is not in the hand**: a player
holds and wears what the hub's gear reading names (6.2) and nothing else, bots included
(the arena's duelists fight bare-handed until something hands them swords). The ability's
`prop` is drawn in one place only: the gun mode's hand (6.4: a firearm is no item yet).
The selector draws the same (CLIENT.md 4.2): the hub's list says what is worn. A stall's
keeper is drawn as who it is since 2026-12-23: its body, what it wears, and its weapon on
its back (it held nothing and stood as its frame before).

**A body the director drives has no hub to dress it**, so its row does (2026-12-23): a
creature holds what its `holds` and `off` name, else the prop of its primary; a companion
lent by the zone what its preset's name. Until then only somebody nothing could hurt (the
smith) held anything: the shield-bearer had no shield and the lent squad stood
empty-handed. A hired character, whose build is no preset's, holds its primary's prop: the
zone is not told what it wears. None of them is ever sheathed.

### 6.2 On the wire (protocol v8, hub v1.9)

- The pack (`FromZone::Content`) carries **`props: Vec<String>`**: the keys of every
  `ability.prop` and `template.model` in the content, in order of first appearance. A zone
  reads `items.toml` for these names (it reads the abilities already); it never reads a
  model. The list and the indices into it are **of that session**: a client holds the pack
  the zone sent and every `Look` it gets from that zone indexes that pack (a zone restarts
  to change content, and its clients reconnect and get the new pack).
- `PlayerEntry` (the `Players` message) gains **`look: Look { held: u16, worn: u16 }`**:
  indices into `props` (`NONE = u16::MAX`; an index past the list is read as `NONE`);
  `worn` was always `NONE` until 2026-10-13 and is the armour overlay since (6.6).
  **`FromZone::Look { id, look }`**, appended at the end of the enum (ITEMS.md's lesson),
  when a body's look changes.
- **`Look.body: u16`** (2026-12-23, PROTOCOL.md's last section): the key of the official
  look the body's row names, by the same list, whose tail holds those keys; `NONE` for a
  character and for a row that names none (CONTENT.md 3.2).
- `GearReading` (hub → zone) gains **`templates: [String; 2]`** (three since hub protocol
  13: weapon, off hand, armour), the **keys** of the templates worn by place (empty when
  nothing is worn): a hub and a zone on different
  content versions then disagree about nothing but what to draw; the zone maps a key it
  knows to its `model` key, then to the prop index, and one it does not know to an empty
  hand. One more reading when wear changes is one `Look` to everybody who has the body
  (nothing on the snapshot).
- Companions and creatures: their `Look` is computed by the zone from their build.

### 6.3 Drawing

A prop `.gmm` (CONTENT.md 4) has every vertex on bone 0 with weight 255. It is drawn by the
character pipeline unchanged: one more `CharacterDraw` with a uniform block of the usual
layout (54 matrices, scale, tint, light: MODELS.md 9) in which matrix 0 is **the wearer's
skinning matrix of `prop_r` times the translation to that bone's pivot times the grip**
(MODELS.md 2: `prop_r` follows `hand_r`; `gm_model::pose::prop_attach`) and the other
fifty-three are unused, the prop's own position
scale, the material `tint` of the item's core (CONTENT.md 3; white for a bare prop) and the
wearer's light. A custom avatar that carries a `prop_r` bone places the grip where its hand is; one
that does not gets the frame's pivot. The prop is in the model cache like any model, keyed by
the manifest's hash for its file; a prop not yet loaded is not drawn (never a stand-in: an
empty hand is correct for a moment).

**On the palm, and the hand closed on it** (2026-12-27, MODELS.md 9.2): the pivot is inside
the hand, so a haft is moved out of it to lie on the palm (`hand::Hands::attach`, whose `seat`
is the one place that knows how deep the palm is), and the fingers close round it, whatever
the body and the haft. Until then the haft ran through the flesh between four straight
fingers.

**The grip** (`gm_model::pose::grip_right`): a prop is held **in the fist, across the
forearm**, not as the arm's continuation. Its business end (+X of hand space) points ahead
of a hanging arm and is tipped 12° towards the elbow, so a sword at rest is level with its
tip a little raised; its edge follows the knuckles. (v1 laid the blade on along the arm:
a sword pointing at the ground like a walking stick. The director, playing it: "it should
be perpendicular to the arm, like held in hand": 11.4.)

**A grip for each weapon** (2026-12-27; the director: "many weapons are improperly held,
not grabbed by hand and moving through head when running ... fix this properly ...
something reusable, must work perfectly, fit all bodies, fit different weapons"). Until
that day there was the one grip, and a turn in an item's `fit` laid what is not swung
some other way (a spear, a crossbow and a musket along the arm, in open palms; a staff 20°
off). Now:

- **Every prop's model is in one convention** (CONTENT.md 3.1): the grip at the origin,
  the haft along +X towards the business end, the edge towards +Y, the flat across Z. A
  file that comes otherwise is brought into it by its prop's own row, and the build
  refuses a prop that is off it.
- **`assets/content/grips.toml`** is the table (`gm_content::grips`, carried to every
  client in `clips.gmk` as `gm_model::grip::Grip` rows, one a prop). **A hold's row**
  says how the convention's axes lie in the fist (`turn` about the palm's normal, `roll`
  about the haft: a haft runs through the fist, a gun's bore along the knuckles over the
  fist that holds its stock), which hand is the weapon's own (a **bow is the left
  hand's**, the right draws), in which states of a clip the second hand is on the haft,
  the second hand's way with a long haft (`second`: how far apart the hands are by the
  body's own shoulders, the leading palm under the haft, its slide down in a blow:
  EQUIPMENT.md 3), and the hold's **stance**. **A prop's row** says only what is that prop's own: where
  the palm sits along its haft, the haft's radius there (what the fist closes round),
  the second hand's point and the radius there (for a prop of a hold that spreads the
  hands, the furthest up the haft a hand may hold, below the head). Every prop of a hold
  has a row; a body has none.
- **A stance** is where a hold's weapon is while nothing is done with it: one a hold,
  laid over the arms **whatever the legs play** (standing, walking, running, in the air,
  dashing: any stride that exists or comes later), so no hold needs an idle or a run of
  its own. The palm's place is measured from the shoulder of the arm that holds in
  lengths of that arm, the weapon's direction in the body's own frame (where it faces and
  its up, not its trunk's, which leans and turns in a stride: what stands upright stays
  upright), and the arm is bent to it on each body (`gm_model::grip::carry`). What is
  held in two hands is the body's and not one arm's: its place is measured from the
  middle of the two shoulders. A body broader than the ordinary holds what it carries
  further out by as much as its trunk stands out of its skeleton (`grip::Hull`,
  measured on its own mesh when it is loaded: a plated chest, a pair of pauldrons), so
  the same numbers serve a girl and the Warden. A blade is low at the ready; a great
  weapon is at the port, across before the body in both hands, its head beyond the left
  shoulder; a spear is at the low port; a staff stands upright at the side in one hand;
  a bow is low at the left side, its limbs fore and aft; a long gun is at the hip in
  both hands, the trunk turned; a pistol is before the chest; a shield is before the
  left side. A hold has a second
  stance in the same terms, its **guard**, held in the guard and the parry: a blade
  across before the chest, a haft as a bar across the body in both hands, a shield
  raised, a bow upright before its shoulder; while the off hand holds something the
  guard is that hand's, and the other keeps the clip's arm. Where a stance is of two
  hands and the second cannot reach with the shoulders as they stand (a broad body, short
  arms), the trunk is turned, the other shoulder brought forward, until it can. A look's
  own row (a smith's folded arms) and an ability's are not overlaid. The stances and what they
  cure are in the table below.
- **The second hand** (EQUIPMENT.md 5.3) is brought to its point on the haft by its own
  reach, on the pose that is drawn, in every frame (`gm_model::grip::second_hand`): in
  the stance, and in the wind-up, the blow, the recovery and the guard of what is held in
  two. **What has a long haft is carried in a mixed grip** (the owner, 2026-12-27, after
  he played: "hammers and axes are held wrongly, both hands from upper side"): the hands
  apart by the breadth of the body's shoulders, the rear palm over the haft near the butt,
  the leading palm under it, as a felling axe or a sledge is carried; in a blow the
  leading hand slides down to the rear one and goes back up after.
- **Drawn through one function**: `Grip::attach` (the skinning matrix of the hand's prop
  bone, the translation to its pivot, the fist's grip above, the row's lay, and out of
  the palm's flesh by the seat of a haft of the row's radius: `hand::Hands::seat`,
  MODELS.md 9.2) for the world's bodies, the screens before the game and the paperdoll,
  which are the same road (`Avatars::push`), for the grip sheet and the fitting room.
  The seat enters the grips in one place, `grip::Rig::seat`, which the attachment and the
  second hand's reach both go through. The fingers close round the row's radius
  (`InHand::of` and `InHand::both` in the client: the first hand's at the palm, the
  second's at its point while it is on the haft; a bow in the left hand). What hangs
  from the arm (a shield, a book) has no haft and no seat.
- **Put away** (6.7) a prop lies by its row's `back`: which way up, how far over, how it is
  rolled. Nothing of a body is in it.

| Hold (props) | In the fist | Its stance | The fault of 25 December it cures |
|---|---|---|---|
| blade (sword, katana, axe, mace, hammer, practice sword) | the haft through the fist, the edge to the knuckles (the axe's bit was to the wrist: its model is turned) | low at the ready before the hip, the point forward and up | "the sword upright behind an open palm": the forearm is not raised any more; the open palm is the hands' own package |
| dagger | as a blade | low at the side, the point forward | |
| wand | as a blade | before the hip on the move; standing, its bearer's own idle | |
| heavy (greatsword, claymore) | as a blade; the second hand below the first on the hilt | at the port: across before the body in both hands, the right at the hip, the point beyond the left shoulder and no higher, its flat to the front | "the left hand flat against the chest, not on it": on the hilt |
| hafted (greataxe, warhammer, scythe, maul; 2026-12-27) | as a blade, the rear fist near the butt (the great axe's and the maul's are set back on their hafts); the leading hand up the haft by the breadth of the body's shoulders, no further than under the head, its palm UNDER the haft where the rear palm is over it | at the port: across before the body, the rear hand at the right hip, the leading hand before the left side, the head beyond the left shoulder and no higher, its flat to the front; to guard, the bar raised before the chest | "the double head end-on to the viewer": its flat faces the viewer; "both hands from upper side" (27 December): a mixed grip, the hands apart |
| spear | through the fist as every haft (it lay along the arm in open palms), held in its rear third; the leading hand as a hafted weapon's: apart by the shoulders, its palm under the shaft | the low port: the right hand before the hip, the point forward, up and across, both hands on. (Its thrust is one hand's: the clip is a punch, and a second hand brought to the shaft in it took the shaft through the trunk; a thrust of two hands wants a clip of its own) | "both hands open beside the shaft, the shaft across the face": in the fists, below the face |
| staff (staff, thorn staff) | through the fist (it stood 20 degrees off: the staff's clips' hand keys took the turn); in its guard the leading hand as a hafted weapon's | upright at the right side in one hand, its head beside and above the head | "its head stands beside or before the face": beside, an arm's breadth out |
| bow | the left hand's, its string to the wrist's side | low at the left side, the limbs fore and aft, the string up and turned in: it runs between the arm and the body, the belly outward (a quarter of the way in: flat to the body it ran through a slim body's waist in a stride) | "its lower limb and the string go through the thigh and the boot": clear of the leg; "bow string is on the wrong side of arm" (27 December): between the arm and the body |
| gun (crossbow, musket) | the crossbow's handle in the fist under the bore; the musket's stock through the fist behind its lock; the second hand under the fore-end, its palm beneath it (`second = { palm = "beneath" }`: brought 45° round from where the forearm lays it) | at the hip in both hands, the bore forward, the trunk turned, also while it is shot | "the crossbow before the eyes", "the stock ends in two open palms" |
| pistol | its handle in the fist, the bore over the knuckles | before the chest, level, also while it is shot | |
| shield (shield, buckler, tower shield) | the left grip | before the left side, its face forward | |
| focus (the book) | the left grip | before the left hip on the move; standing, its bearer's own idle | |

A test draws every prop of a hold on every body of the bundle through every stride
(standing, walking, jogging, sprinting, in the air, dashing) and in its guard and its
parry, standing and striding, and finds the line of its haft outside the body's head (a ball round the head's own vertices, and two units) and
outside its trunk (`gm_model::grip`'s tests). What it does not look at: an arm or a leg
(a tower shield before a running knee), the breadth of a head off the haft's line (an
axe's blade), and any frame of an attack or a cast: those are the clips' own (a cast
with a shield on the arm still lifts the shield overhead, as before).

The animation set gains one thing: in the **cast** stance the arms are raised from where
they hang (a turn about the shoulders' axis) instead of swept round from the T-pose, so
that what a fist holds across the forearm stands up (a staff raised) and what lies along
it points where the arm does (a crossbow levelled); the arms look the same as before. The
swing, the windup and the rest move the arm as they did and the prop follows the hand:
the windup carries a blade back over the shoulder and the swing brings it across. (The
crossbow's bolt already leaves `spawn.weapon` = 16 u ahead of the hand, VOCABULARY.md; the
musket's the same.) A long gun in one hand is a compromise until a two-handed hold exists
(its muzzle is near the ground at rest and a little high when levelled).
`gm-tools content look KEY --out x.png` draws a body holding a prop as the game has it held, in
thirteen moments from the front and from its right: the fitting room on paper (CONTENT.md 9).

**The grip sheet and its count** (2026-12-27; the director: weapons "not grabbed by hand and
moving through head when running and such"). `gm-tools content grips --out DIR` draws every
weapon in the hands of every body of `bodies.toml`: idle, guard, the wind-up, the strike and
the recovery of its primary, four moments of a run, and at rest; from the front, the side and
behind, at 1920 x 1080 (`--close`: the holding hand near; `--back`: on the back). The bodies
are the bundle's and move by the client's own road (`Animator::advance_motion` with the set's
rows, `rest::Rest`, the attaches above), so what is wrong there is wrong in the game. Beside
the sheets it writes `counts.tsv`, a line for each body, weapon and stance (the drawn ones, a
walk, every ability of the weapon, its primary while running, the reload, the back), of 60
frames a second: in how many the weapon is **more than 3 cm under the skin** of the head or of
the trunk, and in how many a hand that should be on it is not, the pivot in the middle of the
palm (`prop_r`, `prop_l`) **more than 6 cm** from the middle of the haft. Nothing in it names a
body or a weapon: the bodies are the table's, the weapons those of `[holds]` and of the
templates, what stands beside a shield is what a body starts with, and which weapons want the
second hand is said by the content (a hold whose idle row is a `carry`: always but at rest and
in a reload; another with `held = "two"`: in its hold's guard and in a blow; and whatever
has a second point, in an ability's row that says `two`, from a fade's length into it: Frost
Breath's staff, 2026-12-27). It does not see
whether fingers close, and takes a quiver for part of the trunk.

**The ceilings** (`grips::ceilings` in `gm-tools`) hold the count, weapon by weapon, under what
it was on the day it was made, and a weapon without a line there to nothing at all: lower the
numbers when a grip is mended, never raise them. **`content check` and `content build` run the
count** since the evening of 2026-12-27 (`grips::check`, on the bundle as it was just built; 2.3 to 3.6 s
of the check's 57) and refuse a bundle over them, so a prop, a body, a clip or a row that breaks a
grip breaks CI; the build writes the bundle first, for `content grips` to show what is wrong.

**Crouched** (the same day): the squat is laid before the stance. After it, as it was, the arms the
squat hangs over the knees took the weapon out of the stance's hands: a musketeer crouched and
still pointed the musket to the side. `content look` found it.

### 6.4 The view model (first person)

Counter-Strike's root (the director, 2026-10-03): in the FPS viewport the own body is not
drawn, and what it holds is drawn as a **view model** in view space
(`Avatars::view_model`, `avatars/view.rs`), with a bob read from the own travel (a figure of
eight a stride of 64 units long) and a kick on a launch or a swing (the own predicted
actions: back 4 units and up 14°, decaying over a sixth of a second). It is drawn in the
world pass with the world's depth: a weapon can clip into a wall one is pressed against (the
near plane is 4 units). Third person shows the prop in the hand as everybody sees it.

**In the own body's hands** (2026-12-27; until then the prop alone was drawn, afloat, and each
thing that is aimed had a `fit_view` of its own in items.toml: the field, its place in the
manifest and `pose::view_fit` are gone). The view model is the own body, with its skin, its
sleeves and its gloves, what it wears laid over it, and of it only the arms that hold: the
upper arm with the shoulder's cap, the forearm, the hand. The hold is the weapon's row (6.3)
solved on that body by the same solver, `gm_model::grip::in_view`: the same lay in the fist,
the same seat on the palm, the same fingers round the row's radius, the second hand on its
point. What differs from the world is one stance more, a hold's `view` in grips.toml, in the
terms of the others: how the arm is bent and where the weapon points when it is held up
before the eyes. A hold without one has `Stance::VIEW` (the haft along the look and a little up,
the forearm to it from below and outside); heavy, spear, bow, gun and pistol have their own.
**A new weapon, a new body and a new hold need no number for the first person.**

- **Where**: the view puts the fist, and nothing else, at a place of the frame: 1.37 lengths of
  the body's own arm out, 0.58 to the right (to the left for a bow, which is the left hand's),
  0.53 under the eye (26, 11 and 10 units for the soldier), turned 8° inward and tipped 4° up.
  In lengths of the arm, so that a boy's fist and a brute's stand in the same place of the
  frame and the ends of their arms stay out of it.
- **A blow and a reload** move the weapon (below, and 13.3), and the arm goes after it with its
  shoulder where it was, drawn along by as much as the weapon is out of reach
  (`grip::in_view_at`). Moved whole, the body swung its elbow and the cut of its sleeve through
  the frame.
- **Not there yet**: what the off hand holds (a shield, a book) is not shown, nor an empty
  hand. The bow's string is not drawn back.

A test holds it (`avatars::view::tests`): every body of the bundle with every weapon of the
table, at rest and through a blow, has the second hand within a unit of the haft and its
shoulders under the frame's edge.

**The hand in the gun mode** (MODES.md 3.7): the view model is the weapon switched to,
`1 2 3`, read from the own mover and the manifest (the ability in hand, its `prop`) the
frame the key is pressed; the zone tells everyone the same hand with a `Look` when it
changes (6.2: the musket, the pistol, the knife's dagger), so a stranger's body holds
what the gunner switched to.

**The reload** (MODES.md 3.2): while the firearm in hand is being reloaded (the own
predicted mover's reload, 0 to 1 over its `reload_ms`), the view model is brought down
4.5 units, 3 nearer and 3 to the left, tipped 24° and rolled 40° over towards the off
hand, worked at it with a bob of nine cycles a reload, eased in and out over the first and
last 22% of it. The stranger sees the `RELOAD` stance (13.3). Offline, `--prop KEY` in
the first person is the fitting room of the view model: the prop in the view with the
stride's bob; `R` held works a reload over and over.

### 6.5 The off hand (2026-10-09)

The director: the colossus wants "an oversized sword ... and also shield, so it looks a bit
more appropriate" (MATRIX.md 16). A body holds a second prop in its **left hand**: the
`prop` of its build's **guard** ability (CONTENT.md 3.1; `shield_wall` holds `shield`), else
nothing; a worn item does not reach the off hand yet (a shield item is a template with
`held = "left"` for a later phase). On the wire it is **`Look.off`** (protocol v17, section
29 there), chosen by the zone with `held` and sent in the same `Look` (First Person's:
below). It is drawn as `held` is (6.3), by the wearer's skinning matrix of **`prop_l`** at
that bone's pivot times **the left grip** (`gm_model::pose::grip_left`, `prop_attach_left`;
since 2026-12-27 through its prop's row, 6.3: `Grip::attach`):
the right grip mirrored through the body's plane, which is not a rotation, so it is the
right grip turned half round about the business end instead; a shield's face (+Z of its
model, the back of the fist's side) then stands out of the back of the hand, and the
guard stance, which already raises the left forearm across the chest, raises the shield in
front. The fitting room draws it: `gm-tools content look shield --left`.

**Worn there** (2026-10-13, ITEMS.md 2): the item worn in the off hand, its template's
`model` as the right hand's does (a shield, a second sword), else `NONE` (6.1: the guard's
prop went with the primary's the same day; a shield wall raises a shield when one is
worn). The zone reads it from the reading's second template.

**In First Person too** (2026-12-27; until then a gun build's was `NONE`, and its helm, its
jerkin and its trousers were told to nobody either): what is worn is seen in every control
style, and only `held` is of the style's own making (6.4). The left hand is empty while what
is in the right needs both: a long gun (a firearm that is the primary), or a weapon whose
template says `held = "two"` (the bow, the staff). The pistol worn there is a weapon of its
own and no companion of another: it is seen in the hand while it is the weapon in hand, and
else not at all, beside the knife neither (`gm_content::worn::left_beside`). On the stage before the game (CLIENT.md
4.2) no zone has dressed the body: the client asks the same of the bundle's manifest for the
weapon in its right hand (`front/stage.rs` `left_beside`, held to the zone's by a test).

### 6.6 The armour overlay (2026-10-13)

(Three body places since 2026-10-14, EQUIPMENT.md 10.8: the chest, the head, the legs;
`Look.worn` is three.) It is seen in every control style, First Person's bodies as well
(6.5).

The director: "We need mechanism to not only equip sword, but also armor so it's visible
... weapon is separate model and equipable", and the games he named do it the way every
modular character does: the weapon is a rigid thing on a socket of the hand (6.3, the
`prop_r` and `prop_l` bones are those sockets), and the armour is **a skinned piece on the
same skeleton**, drawn with the body's pose, that replaces the part of the body it covers
(Skyrim's armour meshes, WoW's geosets, Unity's and Unreal's modular characters with one
rig and a mesh per slot). Here:

- An armour template's `model` is its **overlay** (CONTENT.md 3.3): `models/armour/<model>_
  <frame>.glb`, a body's file on the standard rig in the T-pose, made for one frame's
  body, ingested as an overlay (`gm_ingest::ingest_overlay`: the pose check, an overlay's
  budgets of 2,500 triangles (1,500 until 2026-12-23), a 512² texture and 262,144 bytes, no envelope) to
  `armour/<model>_<frame>.gmm`, `FLAG_OVERLAY` set (MODELS.md 5), named in the manifest by
  model and frame.
- On the wire it is **`Look.worn`** (6.2: since protocol v20 an array of seven, one a
  body place in the order chest, head, hands, legs, feet, back, shoulders, EQUIPMENT.md
  5.2; each the index of that armour template's model in the pack's `props`, `NONE` for
  nothing), set by the zone from the reading's templates of those places. Companions
  and creatures wear nothing.
- The client draws each as **a further `CharacterDraw`** with the body's `world`,
  `pose`, tint and light and the overlay's own pivots (which are the body's: the file
  was made on it), after the body, and the body's mask is the union of what they
  `cover`; a body of another frame than an overlay was made for wears that one not
  (the bundle has none for it), and a player's own model of that frame wears it as the
  official avatar does (the envelope keeps the bodies alike). The first cut of the
  other places is the ranger's: the hood, the pauldrons, the bracers, the trousers and
  the boots (`scripts/art/build.py people`, CONTENT.md 7), the cuirass the jerkin alone.
- **What it covers is not drawn** (`covers` in the row: the standard bones whose part of
  the body is under it, `TemplateEntry.covers` as a mask). The body's draw carries the
  mask in the block's spare number (`scale.w`, 24 bits, exact in a float); the vertex
  shader marks a vertex whose first joint is in it, flat across the triangle from the
  provoking vertex, and the fragment shader discards the triangle whole: nothing is
  stretched or torn at the edge, and the hero's chest does not come through his jerkin.
  The mannequin, whose segments the overlay was not cut for, is drawn whole under it.
- The icon of an armour is baked from its overlay (CONTENT.md 5.3), the first frame's.

Offline, `gm-client --offline --worn KEY[,KEY...]` puts the overlays on the own body and
the crowd's strikers (headless too: the fitting room of the overlays), beside `--prop`
and `--off`.

**The patch** (2026-10-15; CONTENT.md 3.3, MODELS.md 5.1). An overlay a piece costs a
texture and a draw call a piece, and a cloth cut for another body let the skin through
wherever a bone it did not hide bent away under it (the hips under a lifted jerkin,
2026-10-14). Cloth that stays inside the body's silhouette is now a **patch**: pixels in
the official avatar's own atlas, as WoW painted a shirt on in 2004 and GoldSrc's
bodygroups swapped a skin. The cuirass and the trousers are patches; the hood, the robe,
the helms and the cape, which change the silhouette, stay overlays. The zone sends the
same `Look.worn`; the client, finding the template's `patch` flag in the manifest, loads
the patch of that model for the **official avatar the body wears** (its body's look, else
its frame's, CONTENT.md 3.2; the frame's in its class until 2026-10-17, the frame's alone
until the bodies' looks of 2026-10-23)
(`Content::patch`, `armour/<model>_<avatar>.gmp`) into the avatars' registry
(`Avatars::add_patch`), and `Body.patches` carries the ids, one a place, beside
`Body.worn`. A body drawn as that official avatar is drawn as the **composite** of its
atlas and its patches (`Avatars::dressed`): the avatar's BC1 chain, read for it
(`Content::atlas`, `Avatars::keep_atlas`), copied, the patches laid in
(`gm_model::patch::composite`, the legs first and the chest last so the jerkin's hem
lies over the waistband), uploaded as a slot of its own that shares the body's buffers
(`Characters::add_composite`), one composite per body and outfit, made one a frame at
the end of the frame, the body in its plain atlas until then, forgotten after 900 frames
unworn. **The atlas is on the CPU only while outfits are made from it** (2026-12-27):
0.7 MB a body, read from the bundle again (a browser: from its own cache) for a body's
first patch, one file a frame and composed in a later one, and let go 900 frames after
the last outfit made from it. Every look comes to the GPU by one function on both roads,
the disk's and the browser's (`Avatars::add_body`, called by `Content` alone), which
also knows its key and whether it is a thing (`rigid`); until then the browser's road
kept neither, and in a browser no jerkin was ever seen on a body. `check-look.sh`
dresses its character and looks for it. One draw, one texture, and no clipping: the
cloth is the skin. A player's own model wears a patch unseen (it was not baked for that
atlas), as PLAN.md 3.1 has it: the look is decoupled from the function, the class is in
the gait and the ring. The mannequin wears it unseen too. The fitting room of a patch is
the official avatar: `gm-client --offline --crowd 10 --crowd-only 9 --worn cuirass,trousers`
(member 9 of a crowd of ten is the striker in mail, alone at the middle of its row, where
the crowd's recipes frame member 5), `--crowd-turn 180` for its back; a patch is baked
once from the sources (`scripts/art/build.py people`), not at every build.

**The body under the armour is the frame's** (2026-10-17). Since the chest piece said the
class (GEAR.md 3), a blade in a cuirass was a striker in leather, and the official look was
looked up by frame *and* class: the only row was the striker in mail, so he walked out of the
selector (which drew his build's class) as the mannequin, tinted leather, with the robe's
overlay standing off a body it was not cut for. A morning's fix wore the frame's nearest row
in every class; the same afternoon the class left the game (GEAR.md 12, MATRIX.md 18): one
official avatar a frame, worn whatever the body has on, the mannequin one grey
(`MANNEQUIN_TINT`) for a frame without a row, the gait's weight 0 for everyone, one portrait
a frame.

**The back** (2026-10-14, EQUIPMENT.md 5.3): the `cape` is the first overlay that is
ours and not a pack's: a cloth plane hung from the shoulder line down the back to the
knees, as far out as the body's back is at each height and never nearer than the row
above, its edges brought a little forward round the sides, skinned by height to `chest`,
`spine` and `hips`, two-sided, 192 triangles, with a 64² swatch (red cloth, a gold hem)
for its texture (`cape_mesh` in `scripts/art/blender-soldier.py`,
`scripts/art/cape-swatch.py`). It covers nothing. The sheathed weapon (6.7) lies over
it: `prop_back` is further out than the cape.

### 6.7 The sheathed weapon (2026-10-14)

Out of a fight the right hand's weapon is **sheathed on the back** (EQUIPMENT.md 5.3,
step 6 of its plan; until then "a weapon is always held" was a known limit). The zone
decides: an RPG body that has neither dealt nor taken damage nor begun a swing or a cast
(`Player.acting`) for the fight lock's ten seconds (`GEAR_AFTER_FIGHT`, ITEMS.md 5: the one
timer the body keeps, and the one that lets gear change) has its weapon on its back; the
tick it does any of those it is in the fist again. On the wire it is **`Look.sheathed`**
(protocol v21, PROTOCOL.md 33), sent as every look is: on the change, when the body holds
something, and in the roster; a gun build's is never set (its hand is 6.4's). The pass
costs the tick loop one look at each session's body.

**Where it lies: stations on the body's own back** (`gm_model::stow`, 2026-12-27; the owner:
"many weapons are improperly held ... fix this properly", something that fits all bodies and
all weapons). Until then a thing hung at one fixed place off the bone `prop_back`, the same on
every body, and went through broad backs, ran heads through with a crossbow's butt and stood in
the ground under a sitting body. Now:

- **A row says how a thing lies** (`back` in `grips.toml`, on a hold or on one prop): `way`
  "down" (slung, the grip over the shoulder of its own hand, the business end down to the other
  hip: blades, hammers, axes, guns), "up" (slung, the business end up over that shoulder, its
  middle on the middle of the back: spear, staves, bow, scythe) or "flat" (on the middle of the
  back, top up, face out: shields and the book); `lean` from the upright (32 degrees); `roll`
  about its own haft (the crossbow's prod lies along the back).
- **A body has a back** (`stow::Back`, measured once from its mesh: the rearmost skin of trunk,
  shoulders, seat and head in every square of 2 units, posed with the body; what it wears has
  one too). A thing is laid against it as a plank against a wall: out until nothing of the back
  is in it, and tipped (to a slope of 0.35) to lie along it. So a head that turns in a run, a
  pauldron and a cape push it off and go through nothing. The off hand's thing is laid on the
  first one, over the other shoulder.
- **The ground**: a thing whose lower end would stand in the ground is leaned further over (to
  50 degrees), then drawn up along itself, and only then laid across, by the least that clears it.
  A sitting body's shield stands on the ground behind it, off the arm that is leaned on.
- **All of it is a function of the pose of the frame**: nothing is kept, and it has no jump, for
  the same solve holds standing, running, sitting down and sitting.

A new weapon needs its row, a new body nothing. The test
`nothing_put_away_is_in_the_ground_the_head_or_the_trunk` (gm-tools) holds it on every body of the
bundle with arms and every weapon, standing, running, going down, at rest and getting up; the
pictures are `gm-tools content grips --back` and `--rest`.

The own first-person view shows no view model while the own weapon is sheathed. The
selector's body keeps its weapon in its hand (CLIENT.md 4.2: a showcase); the paperdoll
of the equipment window draws the look as the zone says it. Out of a fight nothing is animated:
the weapon is in one place or the other, and the swing that brings it out is the swing itself.
**Sitting down it is**: the hand takes what it holds up past the shoulder and lays it on the back
(`stow::Way`, 13.15). Fitting rooms: `gm-tools content look KEY --back` on the mannequin, and
offline `gm-client --offline --prop KEY --sheathed` (own body and crowd, `--headless` for a
picture).

**A shield stays on the arm** (2026-12-24, CH-11; the director, of the owner's stack: "a
shield with legs"). Flat on the back a shield was all the camera behind a Soldier saw of
him, in his first second and at the forge. Since then what the manifest calls a shield
(`Avatars::flat`: the shields, and the focus) is not moved when the weapon is sheathed:
it is drawn in the left hand as in a fight, and with the arm hanging at the side out of
one it hangs there, edge on to the camera behind. The weapon goes to the back as before,
and the stance is still the empty hand's (the hold is the right hand's). *Rejected:* a
smaller shield on the back (it is the same shield in the hand a moment later, and at any
size that still reads as a shield it hides the back it is on); at the hip (the rig has
one bone for the back and none at the hip). **On the ground it does go to the back**
(2026-12-27): on the arm that lies on the knee it hid the sitting body from its left.

**The director's bodies that rest** (2026-12-24, CH-11). A lent companion and a creature
whose row says `sheathes = true` (the sparring masters) carry theirs as a player does:
on the back until the body swings, casts or is hit, in the hands for the fight lock's ten
seconds after. The zone judges them by the same rule (`sheathed_now`) ten times a second,
announces them at ease (`directed_look`: a body the pass has not judged stands at ease)
and sends `FromZone::Look` when it changes. Before, a squad stood armed at the dungeon's
door beside a player who was not, and a master waited for his pupil with his sword up.
Every other creature stands ready, as before: the Warden's people are never at ease.
With the weapon on the back the hand is empty, so the body plays the idle of an empty
hand, or its look's own (MODELS.md 9.1).

### 6.8 The blows: the weapon leads (2026-12-27)

The owner, of the attacks after the grips were remade: "moving through head when running
and such. Fix this properly"; and "something reusable, must work perfectly, fit all bodies,
fit different weapons". The attacks played clips written for a hand, not for a weapon: a
great weapon's blow was a one-handed sword's with the other hand drawn after it, a spear's
thrust was a punch.

- **A blow is a path of the weapon** (`[blow.NAME]` of `grips.toml`, `gm_model::blow::Blow`):
  moment by moment where its grip is and where its haft and its edge point, in the terms
  of a hold's stance (6.3: the body's own frame, lengths of its own arm), how the trunk is
  turned and leaned under it, and how far the leading hand has slid down the haft. A row
  of `anims.toml` names the path its stance goes by (`path`). On each body, each frame,
  the trunk is stood as the path says, the weapon is placed, and **both arms are solved
  onto it** by the solver the stances have (`blow::lead`: `grip::carry`, then
  `grip::second_hand`). The clip of the row gives the hips and the legs, nothing above
  them: a trunk that turned as a clip liked took the head into the weapon's way.
- **Its moments are counted in the blow's own parts, not in seconds**: 0 its start, 1 the
  end of the wind-up (the clip's `strike`), 2 the end of the active part (the clip's
  `rest`), 3 its end. The clip under it is stretched over the same marks by the ability's
  own times (`Act`), so the weapon cuts on the server's ticks whatever a path's keys are:
  no clip's length or mark was changed for the paths, and the phase is read from the
  clip's own seconds (`anim::phase`). From the wind-up into the swing and from the swing
  into the recovery the path goes on without a fade.
- **A path begins and ends where the weapon is carried**: at its hold's own stance, which
  no path writes. A great sword leaves its port and comes back to it, a staff leaves
  upright at the side.
- **One path a kind of blow**, for every prop of every length on every body; a new weapon
  needs no clip:

| Path | What it is | Who plays it |
|---|---|---|
| `overhead` | lifted upright before the right shoulder, raised before the brow with the point laid back over the head and the trunk wound, down the middle to before the right hip. The hands stay before the body all the way (a small body's head stands higher than its hands reach clear over; a broad body's other hand does not reach a hilt beside the ear), the flat to the front until the cut begins, the butt outside the right hip from port to port | great sword, claymore; great axe, war hammer, maul |
| `sweep` | drawn back to the right with the trunk wound, swept level from right to left about the rear hand, which stays by the right hip, the edge leading | staff; scythe |
| `thrust` | the shaft drawn back beside the right ribs, the left side leading, and driven level through the leading hand, which the rear hand comes up to, on a lunge | spear |
| `pommel` | the fist cocked by its own shoulder, the blade up and back past the outside of the head, the butt driven forward with the shoulder behind it | the Pommel, with any blade |
| `slam` | the overhead's rise, and the head on the ground at the moment the ground is struck | the hammers' Slam |

  The one-handed cuts (`slash`, `sword_cut`, `backcut`, `cut`, `mighty`, `jab`, `stab`,
  `lunge`) keep their clips: those were recorded with a weapon in that hand.
- **What is held keeps out of its holder** (`blow::keep_clear`), in every frame of
  everything that is not lying down: clips, paths, stances and the fades between them. A
  prop's **outline** (how far it stands off its haft, in eight stretches along it:
  `blow::Outline`, measured from its model when the bundle is built; no row writes it) is
  held against the body's **head and trunk** (`blow::Flesh`: the hips, the spine, the
  chest and the head as columns in the boxes of the body's own mesh, with what hangs on
  the trunk beyond the shoulders: a breastplate, pauldrons, a skirt). What would go
  through is turned about the fist, or moved out with it, by as little as takes it out;
  where a stance or a path places a weapon it is cleared before the second hand's reach is
  judged, so the two do not pull against each other. A clip written for another weapon,
  a longer blade, a broader body: none asks for a number.
- **The other arm.** On a path of two hands the second hand is on the haft from a fade's
  length after the blow begins. On a path of one hand, what the off hand holds stays where
  it is carried (a shield), and an empty one is a fist before its own side of the chest.
- **A shot kicks** (`kick` of a hold's row: gun, pistol): the stance of what is aimed is
  knocked back along its bore and tipped up at the moment the bolt leaves, and let home
  over a third of a second; the arms go with it. (The stance held through the shot since
  the grips were remade, and the kick was gone from the third person.)
- **A cast with a shield on the arm** goes by the shield's rows (as a guard does): the
  other hand casts, whatever it holds, and the shield stays where it is carried. The
  library's cast is the left arm's, and lifted the shield overhead.

Tests: `grip::tests::a_blow_on_its_path_keeps_the_weapon_out_of_its_holder_and_both_hands_on_it`
(the 24 armed bodies of the bundle, every blow on a path: no haft runs inside the head or
more than a graze inside the trunk, and the second palm is within 3 cm of the haft); the
count of `gm-tools content grips`, which asks for the second hand beat by beat.

### 6.9 The pose bench (2026-12-27; 2026-12-28: nothing he does is lost, the hand along the weapon; movements of his own, who plays them, the legs; what it says is what the game and its build do; its own scale, numbers that scroll; a weapon's own carry; a film beside the bodies; how fast and how hard a skill is; his whole body, filmed; 2026-12-29: a guard by hand, on the whole body, with grip points of its own; a movement by hand, in keys; what two reviewers found; every action by name, a weapon's own walk, jog, parry and fall; a filmed take on its line and as the weapon's own; every body: hands that do not turn over, the sheet of twelve, the weapon moved out; 2026-12-30: the hands change sides and never move the weapon, which way each lies on it, the weapon rolled about itself)

The owner, who corrects grips, carries, guards and blows himself: "you need to setup some UI
or something for me to make it easy, I can't just adjust numbers, well maybe, if they
instantly reflect changes." `gm-pose --pose` is that: a window of the native client's own
code, offline, with three bodies in a row that hold the same weapon in the same moment (one row
serves every body, so a large, a slight and a small one are seen together), the numbers
of `assets/content/grips.toml` that hold it there, and the `[[play]]` rows of `anims.toml` that
say who plays which movement. `crates/gm-client/src/pose/`.

- **By name** (2026-12-29; `pose/actions.rs`, `pose/list.rs`, `pose/scroll.rs`). The owner: "first menu
  list are weapons, submenus are skills for it ... not only skill name, but any action". The left column
  is that menu: *1. Pick a weapon*, then *2. What the Staff does*: `staff_stand`, `staff_walk`,
  `staff_jog`, `staff_sprint`, `staff_guard`, `staff_parry`, `staff_air`, its strikes
  (`greataxe_greataxe`), the skills it can use (`greataxe_kick`), and everything else the game plays
  (`staff_dash`, `_stagger`, `_down`, `_dead`, `_command`, `_use`, `_sit`; `_reload` of a gun). A name
  is the file's in `my-moves/` that a weapon's own one has. A few letters find a line of any weapon, the
  picked one's first (Ctrl+F; Up, Down and Enter).
  - *Where the list comes from*: the states that a row of `anims.toml` may name
    (`gm_content::plays::STATES`), a stride for every speed the table has one for, and the skills of
    `abilities.toml` that go with the weapon or with any (not what empty hands and creatures strike
    with). A test holds it to the rows of the table and to what the build acts when it counts.
  - *Whose it is* stands on the line: *everybody's*, *every staff's*, *4 weapons'*, *the Spear's own*,
    by the game's own choice of row. What he made his own has a gold mark and under it *not saved yet*,
    *not in the game yet*, or of a skill that others have too *the game cannot play this per weapon
    yet*.
  - *Every line can be the weapon's own* on the whole body (*Make it the Staff's own*, then *A guard by
    hand* and *A movement by hand* below). A walk, a jog, a sprint, a body in the air, a dash and a
    command pose are one round of what the game draws on the middle body, under **one key that holds for
    all of it, wherever the cursor stands**: a back is straightened once. *Key here* makes a second. A
    parry (the 0.55 s of its window and of a miss), a fall, a death have an end and are keys from start
    to end.
  - *The other strides are the game's until he asks*: *Give it to walk and sprint too* lays the same
    keys over those two rounds, at the same share of the stride, each a file of its own; one step of
    Undo.
  - *A wand and a book are carried by the body's own pose while it stands*: their stand has no numbers
    and says where they begin, with the button that goes there.
  - *The screen*: the list at the left, one large body (*All three* beside the views), its numbers at
    the right with the picked joint first, the time line below; at the top the name of what is on the
    bench, Undo, Redo, and *Save staff_jog* with what is not saved beside it. Nothing lies over the body
    but the points and the name of the one under the pointer: what a point ran into is said at the
    right. The four tabs, *Hold ‹ ›*, *Weapon ‹ ›* and *For* are gone; *Standing, Running* is left on a
    guard, a blow and a cast, which are done in both. The side of a pose is scrolled where the window
    has not the height for it (1920 by 1080), and says so.
  - *The file* is as before; one that goes round though its name does not say so has `loop = true`.
- **A program of its own** (2026-12-28): `cargo build --release -p gm-client --features pose
  --bin gm-pose`. It is the client's source with the bench in it; the players' client is built
  without the feature and has none of it, not a byte (asked for `--pose`, it names `gm-pose`).
  The tests have it whatever the features are.
- **How it is started.** `gm-pose --pose` sets the tables of the repo (or the bundle) it
  stands in; `--grips FILE.toml` another, `--anims FILE.toml` who plays what beside it (without:
  the one of the same name, `my-grips.toml` and `my-anims.toml`; where there is none yet, the
  game's own is read and the file is written with the first change to it). The bodies, the weapons and the clips are the built
  content's, the times of the blows `abilities.toml`'s. For the owner's PC:
  `scripts/dev/play.sh pose` ships the bench with both tables (there:
  `~/Downloads/gamengine-pose/pose`), `scripts/dev/play.sh pose-back` brings his tables back
  and prints how they differ from the repo's and how to take them (`--aside`: a pair that was
  put aside there). What he has worked on there is not shipped over: a ship
  touches no table and nothing an open bench reads (it lies in `new/` until the launcher,
  started with no bench open, puts it in the place of `bundle/`), and the launcher alone
  decides about the table: one nobody has saved into is renewed from the shipped one, a
  worked-on one is kept, or put aside under a name with the time after `pose --fresh`. Before
  it ships, `play.sh` asks the client itself (`--pose-check`: no window; whether it has the
  bench and whether the content beside it fits, the build's count with it: every table of the
  content is shipped). **A table has one bench**: the launcher starts no second on one that is
  open and says so. A table named there (`pose --grips NAME`) is looked for where the launcher
  was called, then beside it; one that a bench put beside (`my-grips.mine-1.toml`) and that was
  saved later is named at the start. `pose-back` asks what is there first: a table that is
  there and does not come is an error and nothing is said of taking the other; the last line
  takes both.
- **The grip in the fist** has the weapon's own numbers (its `[prop.KEY]` row) over those of
  every weapon of the hold, and says which are which. The weapon's: *Hand along the weapon*
  (`palm`) and *Second hand along the weapon* (`second`), both in centimetres from the butt
  towards the head over the whole length, and *Thickness in the hand* (`radius`, as a
  diameter). The hold's: *Hands apart* (`second.apart`, where the hold spreads the hands: the
  second hand's own number is then the farthest it goes), *Turned in the palm*, *Rolled in the
  fist*. A hand that is moved leaves the other where it is on the haft: the table counts
  `second` from the palm, so both numbers of that row change. `gm-tools content build` holds
  the points to the weapon's mesh: a hand put where the haft is more than twice, or less than
  half, as thick as the row says is refused there. **The bench says so in the frame it is set**,
  in red as long as it stands and again at Save, by the same rule (`gm_model::grip::off_mesh`),
  and *As thick as it is there* takes the thickness from the weapon's own mesh, under both hands.
- **What is set**: the grip in the fist (a hold's `turn`, `roll`), the carry (`stance`), the
  guard, or a movement's moments (`[blow.NAME]`), for the hold and the weapon picked at the top.
- **Whose a carry and a guard are** (`pose/whose.rs`, 2026-12-28). A hold has one of each and
  every weapon of the hold has it; the owner turned the scythe's edge over and read "the game's
  build refuses this: Greataxe, 44 frames in the trunk", of a weapon he was not looking at
  ("like wtf? very unintuitive"). So: **a weapon can have its own** (`[prop.KEY]`'s `stance`
  and `guard`, in the place of its hold's; `gm_content::grips::Grips::grip` lays them, and
  nothing after it knows the difference, a grip being a weapon's already). Over the numbers of
  a carry and a guard stand *As the others* and *Scythe alone*, with the weapons that share
  it by name. *Scythe alone* takes what is on the screen for the scythe, and what was changed
  of the hold's and not saved goes with it: the others have the file's again. *As the others*
  takes its own away. Where the build takes the weapon that is looked at and refuses another
  for the same carry, the line says that (*The game's build would take the Scythe like this, but
  not the Greataxe, which has the same carry: …*) and under the numbers stand the two ways
  out, *Scythe alone* and *Show Greataxe*. A hold of one weapon has nothing to choose.
- **A player** is who plays a movement: an ability (its script says whether it is a blow or a
  cast), or a hold's plain blow, cast or guard, which is what every ability without a row of
  its own goes by. Who plays a movement of the owner's is picked from a list in the game's own
  names, the weapon's own first, then what any weapon can, then those of other hands and
  creatures, each with what it plays today; what is written narrows it. The bench asks the
  game's own choice (`anim::row_of`), on rows resolved by the code that builds the content (`gm_content::plays`).
- **A recorded movement is seen** as the game plays it, on the same time line, and has no
  numbers here. **New from this** begins a movement of the owner's own as a copy of what is on
  the screen: a carry or a guard (one moment), a movement of the table (its moments), or a
  recorded one, measured on the middle body (`pose/copy.rs`; the free arm is not copied): at
  0.5, 1, 1.5, 2 and 2.5, and then, as long as the weapon's tip is over 8 cm off at some
  instant the game shows, at the middle of the stretch it is off in, to 30 moments at the most.
  The screen says how far the tip is off at the worst instant on each of the three bodies,
  standing or running as they are shown, and for how long it is over 10 cm: looked at 1,920
  times a second, and more finely where either weapon jumps (one that is kept out of a body goes
  from one side of it to the other in an instant, the copy's in another one). Measured
  2026-12-28 on the 46 copies the game shows, standing, at 98 instants each: 7 cm at the median
  on the middle body (13 to 17 with five moments); 31 stay within 10 cm. The others are the fast
  cuts, where a solver of another arm draws a moment otherwise: Break Armor on the sword's three
  bodies is 219, 194 and 188 cm off at its worst, and over 10 cm for 0.28, 0.07 and 0.09 s of
  its 0.67. He names it, in any letters the
  screen has: the bench makes the key (a to z), and where the key cannot say the name the row
  keeps it (`name = "Čudna oluja"`, which the game does not read). A name another movement has
  gets a number. **A rename moves no key** of what is saved, so nobody's tie hangs on it. Ctrl+S,
  or a press beside the field, takes the name that is being written.
  What was looked at plays it at once; a copy of a carry or a guard is given to somebody from
  the list that opens. *Rename*, *Take away* (whoever played it plays what the game has it
  play); a movement the game came with keeps its name and its place in a copy of the table.
- **A film beside the bodies** (2026-12-28; `pose/take.rs`, `film.rs`, `filmed.rs`). The owner
  films his own blows: "I wanted to see side by side, me vs animation". A **take** is a folder in
  `takes/` beside the tables: `take.toml` and `frames/0001.jpg` and on, upright, every frame of
  the movement. `take.toml` (format 1): `format`, `name`, `like` (the movement of the table it is
  of), `fps`, `frames`, `moments` (the frames, from 0, of the blow's parts 0, 1, 2, 3), `faces`
  (the way he faces in the picture: `"right"`, `"left"`, `"camera"`, `"away"`, or degrees from the
  camera, 90 being right), `show` (may be left out: the `[prop.KEY]` it is shown with first), and
  `[blow]`, a row as `grips.toml` has them (`two`, `keys`). How a clip becomes a take is not the
  bench's business. *Filmed takes* at the top lists them by name, and is there only where there
  are any (looked for every two seconds: one may be copied there while the bench is open).
  Opening one takes its weapon in hand, turns to who plays `like` there, and makes a movement
  exactly as *New from this* would, with the take's moments in the place of the copied ones: the
  weapon that is looked at plays it, on the legs it had, and no other weapon does until it is
  given it. No file changes before Save, and one Undo takes the opening back. A take whose
  movement is there already (by its name) opens that one as he left it.
  The film stands at the right of the bodies: the frame of the time line's moment, straight
  between the four frames of `moments`, which is the clip stretched as the game stretches it. So
  Play, a scrub and a step move both. *Seen as filmed* (C) turns the bodies to the side the camera
  saw; opening does it too. *Filmed* and *The game's* (G) put the game's own `like`, as the
  content has it whatever his table made of it, on the three bodies in the same moment and back;
  a changed number puts his back, and the lanes and the numbers are his all the while. (One in the
  other's place, and not both at once: with the film there is room for three bodies, and six
  would each be half as large.) *Close* puts the film away; it is gone too while something else
  is looked at. A wrong take (no frames, one missing, a text that cannot be read, no such `like`,
  moments out of order, a row the table's rules refuse) is said in red with its folder's name when
  the list opens, and a frame that is no picture in the film's place; a `show` there is no weapon
  for is said, and the take opens. Frames are decoded one at a time as they are come to and the
  last 24 kept (`zune-jpeg`, MIT, Apache-2.0 or Zlib; the bench's program alone has it).
  `scripts/dev/play.sh pose-take DIR` copies one take beside his tables; a ship leaves them.
- **His whole body, filmed** (2026-12-28, evening; `pose/whole.rs`, `acted.rs`, `hands.rs`, `stage.rs`).
  Of the takes above the owner said: "hand positions twirl when my weapon moves because only weapon
  tracking without body on different body animations really can only lead to chaos". So a take has his
  body in it: `take.toml` of the format 2, his movement as a clip of the game (`clip.gmk`) and the film's
  pictures of the same stretch (docs/BUILDING.md, "filmed takes", has the format). The clip is read out of
  the folder as the take is opened: no build, no table, no row of `anims.toml`.
  - Under *Filmed takes* it stands before the others, the newest first, as *whole body and weapon*.
    Opened, **one body** plays it, large, with the take's weapon in its hands, and the film stands beside
    it in the same second. The bars say whose movement that is, and that nothing of it is in the game.
    None of the buttons that set a table's rows is there; *Close the take* brings them back.
  - The time line is the clip's seconds. *Play*, *Loop* and the speeds go from the one gold mark to the
    other: they stand where the film has him begin and end, are dragged, or put where one stands
    (*Starts here*, *Ends here*), and *As the film was read* puts them back. They are kept in the take's
    folder (`marks.toml`), at once.
  - *The game's* (G) puts on the body what the game plays of that skill today, by the game's own rows and
    times, at its own speed from the start mark. A skill the game has not says so.
  - **How the weapon is held is the take's too.** The owner has his right hand before the left on the great
    axe; the game's `hafted` weapons have the left before the right. The bench lays the weapon into the
    hands as he had it (`hands`, `both`), and says that the game does otherwise.
  - **His movement is the clip's and not the animator's.** Played through `Animator` as a clip of a
    two-handed blow, the greataxe film's left hand turned by 110 to 180 degrees within a sixtieth of a second,
    three times on the Brute and over ten times on the Sorceress (`grip::second_hand` chooses in every frame
    which way round it lies on the haft),
    and the right one shook by up to 77 while the axe was behind the back (`blow::keep_clear`). So the pose
    is sampled, and only the left hand is brought the rest of the way to the haft, smoothly
    (`hands::both_on`). The price: **the weapon may go through the body**, and the panel says so.
  - **What the game lacks for such a clip**, before one can be built in: a word of a clip on which hand is
    before the other, and from when to when both are on it (`second` is the weapon's, for all it does); a
    second hand that keeps the side it is on through a clip; a second hand in a cast (`two` has the blow's
    states); a way out of the body that does not change sides from one frame to the next.
- **One moment is a pose**: come to at its time and held to the moment 2 (`gm-content` makes the
  second key; between two moments of the same numbers a weapon stands still). A second moment
  put in makes the end of the hold a moment too, and nothing moves for it.
- **Who plays what is a row of `anims.toml`**: *Plays* gives the player that is looked at
  another movement or its recorded one, *Give it back* what the game has it play. An ability's
  row counts whatever is held; one that goes by its hold's gets a row of its own, and loses it
  when it says nothing more. A recorded movement without both its marks cannot time a path: the
  row then takes the plain cast's (blow's, block's) and keeps the old one's legs.
- **What the game never shows is said**, in the list at the left and once it is picked: an
  ability is asked for the stance the zone gives a body in every tick of it
  (`gm_core::sim::script_stances`, held to the zone by a test). Where a dash has the body (Bull
  Rush, Dash) or the cast is over before a body is about half on its way to it (Blink, Harden,
  Leap, the guns: a tick), the time line is bright nowhere. A hold's plain guard or cast that
  the left arm's own goes before (a shield, a book: `anim::row_of`) says with what it is not
  seen.
- **Legs**: under any of them, whose hips and legs: the recorded movement's own, *planted* (the
  idle's), or any other's, stepped through or picked. That is the row's `legs`: the hips and the
  legs and nothing else; the arms, the trunk and the head stay with the movement (without one,
  with the recorded). One that strikes strikes with the ability, another is played on through
  the blow's parts. On the move they are the stride's.
- **The time line is the ability's own**, in the game's seconds: moment 1 is where its wind-up
  ends or its spell leaves, 2 where it is through. A cast is let go a tick after its last step:
  the dark part of the line is never seen in the game, and the screen says so. A blow's
  times can be set (the next point); a cast's are not set here.
- **How fast and how hard a blow is** (2026-12-28; `pose/skills.rs`, `speed.rs`). The owner, of
  his filmed overhead at the greataxe's 0.31, 0.09 and 0.50 s: "it's way sped up, can I fine tune
  that because heavy weapons seem off like that", and then "adjust speeds, adjust DPSs … rough
  estimates and then after doing simulations at some later points, we will fine tune". Over a
  blow's numbers stand *Moments* and *Speed*. The second turns the panel over: *Wind-up*,
  *Cut*, *After*, *Damage* (the hit's base amount) and *Cooldown* of the skill whose blow is
  looked at, by its name (*Greataxe's own strike*) and with the weapons that have their own. The
  times go in the server's steps, 1/64 s. The bodies, the time line and the build's count go by
  them in the same frame; the moment that is looked at stays. A hold's plain blow is no skill and
  has none.
  - With a film beside the bodies its own three times stand under the numbers, *As filmed* sets
    them (the nearest steps), and *Towards the film* any share of the way. The film
    goes by the blow's parts as before, so that with *As filmed* it and the bodies go at one
    speed through the wind-up and the cut. Not through a long way back: the game plays a recovery
    no slower than its clip was recorded (`anim::clip_seconds`; 1.00 s for `smash_two`), then the
    body stands until the skill is over. The panel says so where it is so.
  - **The fight in a line**: *Greataxe: 54 blows a minute, 8.1 damage a second -> 22 blows a
    minute, 3.3 damage a second*, the game's and his. The time between two blows is the zone's own
    (`sim::mover`), held to it by a test that strikes with every weapon's strike: the cooldown
    runs from the press; nothing begins while a script runs, and a step takes the press before it
    ends the script, so the next blow begins at the later of the cooldown and one step after the
    blow's end. A chain's next blow begins as soon as the cut before it is through, and the whole
    chain is counted. One target, hit every time, struck again at once; without elements, gear,
    crits, misses, stamina, statuses. A cooldown shorter than the blow is said in red. *Keep the
    damage a second* sets the damage that gives the game's at the times that are set. *Every
    weapon's strike* lists the primaries with both.
  - Save writes what is not the game's, and only that, into a **third table beside the two**,
    `my-skills.toml`, under `abilities.toml`'s own names (`[greataxe]`, `windup_ms = 968`): in the
    one save with them. **Only the bench reads it**: `abilities.toml` is not written, and what is
    wanted goes into it by hand (`pose-back` prints each number beside the game's). A ship leaves
    it, `--fresh` puts it aside with the others. A slower blow has more frames in which a weapon
    can be in its holder, and the count's ceilings are in frames: the bench says of its count *at
    your times*.
- **What the build says is what the bench says** (`pose/verdict.rs`). `gm-tools content build`
  counts the frames in which a weapon goes through its holder or a hand is off it, for every
  weapon on the twelve bodies, standing and running, in every stance, and refuses a table over
  its ceilings (6.3). That count is `gm_content::held` and the bench runs the same code on the
  rows as they are: at the start, and a quarter of a second after the last change, beside the
  frames on half the cores, the weapon on the screen first, and only what a change touches
  anew. A line under the time line has the word, always: *Checking* until it is back, *The
  game's build would take it*, or in red *The game's build refuses this: Sword, 4,445 frames in the
  trunk*, of a carry, a guard or a movement, on the screen or not. A hand beside its weapon and
  a row that cannot be read are refused there too. Save writes at once, and the word stands
  in the line over what was saved: that line is good news only when the build would take it. A test holds the two to each other,
  frame for frame, on tables dragged at random; so did 100 tables put through the build itself.
- **What the build does not look at is said beside it** (`pose/beside.rs`, 2026-12-28). The
  build acts with a weapon the abilities that are its own (`prop`, and its second moves), the
  first of them alone on the run, and every guard standing: not Whirlwind, Fireball or Tiger
  Roar, nor Frost Breath on the run. Whatever plays a movement that is not the game's own there
  and is not in the build's count is counted after it by the same code, on the twelve bodies,
  standing and running: an ability with every weapon the game has it with (one of no weapon with
  all of them), a hold's plain blow, cast and guard with the hold's, and an ability that is
  looked at with a weapon that is not its own with that hold's too. Over three frames of one
  weapon it is said behind the build's word, in red: *The build does not check
  Whirlwind. Greatsword, 25 frames in the head and 71 in the trunk (most: the Whelp, standing)*;
  the same at Save. *The game's build would take it* is green only when neither count has
  anything, no lane of a carry or a guard is coloured, and nothing is said in red under it.
  Not counted: an ability in whose place the game draws a dash (Bull Rush), a movement nobody
  plays, and a recorded movement whose hold's grip was changed.
- **A check that breaks is said** (`pose/watched.rs`): the shipped program ends at a panic on
  any thread, so a counting thread that panics tells why and stands still instead. The line says
  in red that the check did not finish, at Save too, and nothing more is checked until the bench
  is started again; the tables are saved as ever.
- **A change is seen in the frame it is made in.** Every picture is solved anew from the
  start of what the bodies do, by the game's own animator, clips and solver
  (`Animator::advance_motion`), in a few long steps: nothing is played up to the moment and
  nothing is kept, so there is nothing to wait for. A test holds the picture to the game's own
  frames.
- **The words are plain**, and what the table keeps as vectors is set as angles: *Points up*
  goes all the way round (0 ahead, 90 up, 180 behind: a blow laid back over the head passes
  the upright without a leap), *Points outward* leaves that plane, *Edge turned* rolls the
  weapon about its haft. *Fist forward*, *outward* and *up* are hundredths of the arm. An
  edge the row leaves out stays the wrist's until it is asked for (in a blow it is then
  written at every moment, as the table wants it), and is handed back by *To the wrist*, saved
  or not.
- **The time line** counts a blow in its moments 0 to 3 (6.8), so that the short cut has as
  much room as the long rise; it is darker where the game has let the blow go. A moment is
  picked by a press, moved by a drag, put in where the cursor stands with the numbers the path
  has there, and taken out. **The cursor is what is set** (2026-12-29): between two moments the
  panel says *At 1.62, between moments 4 and 5* with the path's numbers there, no moment is lit, and a change
  makes a moment at the cursor and is that one's; the others stay as they were, and one Undo
  takes it back. *Take out* is off there. At the two ends, where the weapon is carried, a change
  is refused and says where the carry is set. A pose of one moment is that moment wherever the
  cursor is in it. It is played once or in a loop, at full, half and quarter speed.
- **Under it a lane a body** is a guide to where on the time line the numbers would have the
  weapon in that body's head or trunk (or nearer to them than it is kept). It is no verdict, and
  red only for a weapon that the build refuses: a blow's and a cast's weapon is moved out by the
  game (`blow::keep_clear`), a carry's and a guard's is not. A line under the lanes says both,
  and by how much at the cursor. A moment put in changes the way just before and after it a
  little (a path's speeds go by its neighbours); an edge taken in hand in a blow is the middle
  body's, and the other two turn to it: the screen says both.
- **What is pressed stays where it is**: no button, name or field moves with the camera. The
  picture has a part of the window to itself, and nothing of it is behind a panel or a button.
  A fixed view (front, side, three-quarter, top) frames the three bodies with their weapons at
  the widest moment of what they do; it does so anew for another weapon, movement or body, and
  not while a number is pulled. The view that is on is lit; *The hand* is one of the five
  and is on until another is pressed, which holds the whole again (2026-12-29; it had stayed on
  behind *Quarter* and cut the heads and the feet off).
- **The screen is laid out for 960 dots by 540 and is drawn at the largest whole scale that
  gives it them** (`panel::scale_of`, `panel::begin`; 2026-12-28): two pixels a dot on 1920 by
  1080 and in a window on 2560 by 1440. (Until then the toolkit chose, by the frame's height
  alone as for the game's HUD: that window had three pixels a dot, 853 dots by 461, and the
  last numbers of a moment lay under the time line with the buttons that put a moment in.) The
  window opens as large as the screen has room for, unless `--size` asks for one. *Add here*
  and *Take out* stand over a moment's numbers, always in sight. Numbers that are higher than
  their place are scrolled: by the wheel over them, by the bar at their right, and by the key
  that lights another one; a press where one of them lies out of sight is not its own.
- **A guard by hand** (2026-12-29; `pose/posing.rs`, `pose/joints.rs`, `pose/points.rs`). The
  sliders of a guard place the weapon; the back came from a clip that eight weapons share, and
  nothing here set it. *Make it the Staff's own* begins one from what is
  seen: one body, large, with nineteen points. A pale one bends the body
  where it is, a blue one is pulled and its limb follows; Shift turns it round, Ctrl goes slower,
  Esc before it is let go puts it back. One drag is one step of Undo. The picked joint has three
  numbers besides, which arrow keys and fields set as any other.
  - *What follows what* is a fixed order and no general solver. Everything is solved from the pose
    at the press. The feet stay where they stand (hips that ask too much of straight legs sink), the
    head goes on looking where it looks, the weapon goes along with the shoulders and keeps its
    direction, the left hand stays on it. The right hand and the weapon's end lead the weapon; it
    stops at the last place both arms reach. The left hand slides along it, or is let go of it.
    A limb is `gm_model::reach`: an elbow stays on its side.
  - *Where the hands hold it is the pose's own* (`reach::Places`; `pose/joints.rs`, `slid`). The
    grip in the fist has one place a hand for all a weapon does; a guard with the staff across the
    body wants them wide. So the panel has a row a hand (*Right hand: cm from its foot*) with a
    slider, a field and *As the weapon's: 75 cm*, and beside each fist stands a green point, on the
    weapon: dragged, the hand slides and the arm follows, and the weapon and the other hand stay
    where they are. (A point and no key: it is seen, and Alt with a drag moves the window on many
    desktops. The left hand's own point slides it as before.) The hand goes where the pointer goes
    however slantwise the weapon is seen. Limits, each said at the point with what to do: the
    weapon's end and a straight arm (not the other hand: *The hands on the weapon*); and a hand inside the weapon's head, or on what is too thin for it,
    is told so by the weapon's mesh. *Begin from standing* leaves the hands where they hold it.
  - *It says what stops it, at the point*: a back that bends no farther, both arms at their end, a
    foot off the floor and by how much, a left hand short of the weapon, with a button that brings the
    weapon nearer; and under the picture on
    which of all the bodies that hand does not reach.
  - *Whose it is*: that weapon's alone; the others of the hold keep everybody's. The sliders of
    everybody's guard are gone while it stands, with a sentence why. *Begin from standing* puts the
    standing trunk and legs under the weapon as it is held, *Reset* gives a joint what it had when
    the pose began (or was opened), *As everybody's* takes the pose away, after asking.
  - *The file* is `my-moves/staff_guard.toml` beside his tables, one a pose (`pose/posed.rs`): the
    weapon, what it does, a clip of the game under it (`game:idle`: he goes on breathing), and how
    each bone is turned away from that clip, a turn vector in degrees. Without a key it is the clip
    exactly (`gm_model::keyed`). `[hold]` has `both`, and `left` and `right` where the pose has a hand
    at a place of its own, units along the weapon from its model's origin; without one the hand is
    where the weapon's grip has it, and moves with that. Save writes it by itself, no table is
    touched. A file that was changed meanwhile goes beside it (`.other-1`), one that is taken away
    is put aside (`.taken-away-1`), one this bench cannot read is named and left. `play.sh pose`
    leaves the folder alone, `--fresh` puts it aside, `pose-back` brings it.
  - *Played, it goes round with its clip* (2.5 s for `idle`). It is one key, a diamond at the start of
    the time line and at its end; a point dragged elsewhere on it makes a second, and the body sways
    between them. (Until 2026-12-29 it was cut at 2 s: 8 degrees and up to 7 cm in one frame.)
  - *The game does not play it.* The bench says so in the place of the build's word. On the run
    everybody's is shown. Not here yet: the walk and the run, toes and fingers, a pose for every
    body of its own.
- **The hands on the weapon** (2026-12-30; `pose/joints.rs`, `Tied::seen` and `stored`;
  `gm_model::reach::Places`, `turn_over`). The owner, on the staff's blow: "left hand is always above the
  right one, and limit doesn't allow to switch places"; and of the way round that the bench told him
  (left hand free, slide past, on it again): "it brings the weapon back closer and looks even more
  broken". It did: a left hand that was put on where the weapon's grip has it was short of that, and the
  bench let the weapon come to it, 12 to 25 cm on a staff held 25 cm farther out.
  - *Nothing that is done with the hands moves the weapon*, at any key or between them: a hand slid, both
    changed, one put on, let go or turned over. No key is written by it either. The keys keep the body and
    the weapon as they have them, and the hands are laid on the weapon when a frame is drawn, on every
    body by its own arms. Where an arm does not reach its place the hand is as near to it along the
    weapon as it comes, the screen says at how many centimetres, and has the cures as buttons: *Bring the
    weapon nearer* (at that key, because he asks for it) and *Hold it here*.
  - *They pass each other.* A hand slid onto the other one, by its green point, its number or a step of
    it, lands past it, 5.6 cm from it. It stops only where
    the weapon ends or its arm does, and says which. *Hands change places* gives each the other's.
    *Left hand on it* lays the hand on where its palm is nearest to the weapon, and never beyond its end; *As the weapon's: N cm*
    is the way back.
  - *Which way a hand lies on it*: a switch a hand, *Left thumb*, *To its head* or *To its foot*, and in words
    on which side the palm is at the cursor. A hand has two ways: the other two would have the wrist
    reach round the haft. It holds all through the movement, half of the turn is the forearm's, and it
    goes round the way that wrings the arm less. What is aimed (a gun) has one way, and no switch.
  - *On the body where it was set the weapon stays, whatever its arms reach.* On another body it still
    comes nearer where the left arm does not reach it anywhere: a palm off the haft on eleven bodies
    helps nobody. Hands crossed over by the button and then turned over, on every weapon of two, a guard,
    a blow and a jog, twelve bodies: no hand turns over, and the left palm is within 1 cm on every body
    but where it was set (there up to 6 cm off, in the greataxe's blow, and said).
  - *In the file* `[hold]` has `taken` (where the keys have the leading hand, if it was slid from there),
    `left_over` and `right_over` (180 or -180) and `stays` (that body). A file without them is read,
    written and drawn as before, to the byte; an older bench refuses one that has them, and leaves it.
  - A pose that the bench made before, with its weapon drawn nearer by an arm that is short, keeps that at
    its keys once a hand is moved; between them the weapon can be up to 2.3 cm from where it swayed.
- **The weapon rolls about itself** (2026-12-30; `Key::roll`, `Track::roll`). "There is no roll for the
  staff, can't rotate it." With the hands' numbers stands *Rolled about itself*, in degrees, with
  *−90°*, *+90°* and *+360°*; and on the weapon a violet ring, dragged across it. The
  weapon turns in the fists and no bone moves. (Shift with the weapon's end turns the fists with it, as
  before.)
  - *A key holds it* like a bone, eased as they are, and it is not wrapped: 0 and 360 on two keys are one
    whole turn, up to ten either way. What goes round does not spin back to its start: a whole turn is
    where it began. Over a film it is a correction on top of nothing, since a film's own roll is in the
    hand.
  - *Whose it is* stands under it: this action's own, on top of the weapon's *Rolled in the fist*.
  - A left hand that holds the weapon beside the line it rolls about (a crossbow's and a musket's
    fore-end) goes round with it, and the screen says that a wrist follows only some 45 degrees of that,
    with *Left hand free* beside it. On a haft both fists stay.
  - *In the file* it is `roll` of a `[[key]]`, only where it is not 0.
  - Not in the game: a clip has no bone for it. Whoever plays own movements there needs the curve beside
    the clip (`Track::rolls`, a number a frame) added to the grip's `roll` before the prop is drawn, and
    the hands laid on by `Tied::seen`'s rules, or baked for each body.
  - Not here: numbers for a wrist.
- **A movement by hand** (2026-12-29; `gm_model::keyed::Track`, `pose/keying.rs`,
  `pose/timeline.rs`). With a blow or a skill picked, *Make it the Staff's own* begins
  a movement of the whole body in keys: the points of *A guard by hand*, on a time line in seconds.
  - *A key is the whole body at a second*, a diamond (hollow: it changes nothing). A point that is
    dragged changes the key at the cursor, or makes one there and says so; there is no button to
    record. Keys stand on sixtieths of a second. *Key here*, *Take out*, a diamond dragged in time
    (a frame from its neighbours), *Copy pose* and *Paste* (in any of a weapon's own), *Mirror body
    and legs* (the weapon stays before the shoulders, in the hands that hold it). Every one is a step
    of Undo.
  - *Where it begins.* *The game's movement*: what the bench shows of the skill on the middle body is
    taken as a clip (120 frames a second, so that a cut of 60 ms has its way) and lies beside the
    pose's file; the keys are corrections over it, set at its own moments and changing nothing at
    first. A corrected key changes nothing before the key before it nor after the key after it.
    *Standing*: nothing lies under the keys, two of them stand at the start and the end, and between
    keys the body goes through and does not stop (a cubic that never swings beyond a key; there a
    key's pace hangs on its neighbours, so a change is felt a little into the next stretch). Work is
    thrown away only after a question.
  - *How it goes on from a key*: smooth, straight, hold. Over a clip smooth is slow at both ends.
  - *The skill's time*: two gold marks, where the wind-up ends and where the cut is over (a cast has
    the first alone). Play stretches the parts to the skill's own times by the game's own function
    (`anim::clip_seconds`), and the line under it says both.
  - *The keys on either side are seen dim*, the one before blue, the one after amber, round the body and
    never over it; a switch and O put them off.
  - *The left hand* follows the movement under the keys: it comes to the haft, slides on it and leaves
    it as the game has it. *Left hand on it* and each hand's place are one setting for all of it.
  - *The file*: `[[key]]` has `t` and `ease`, the head `base` (`game:KEY`, `file:NAME.gmk` beside it, or
    `none` with `long`), `strike` and `rest`. A file of one key is written and read as before.
- **A filmed take on its line** (2026-12-29; `pose/shelf.rs`). The owner: "take a few shots, import from
  phone, let me check manually, re shoot, assigne all movements to skills".
  - *By its own words*: a take's `weapon` and `skill` are a line of the list, and under `greataxe_greataxe`
    stands *1 take, 28 Dec 21:04: whole body* (or *3 takes, last ...*, or *weapon only*). A press opens
    the newest; an opened take has the others of its line at the right. The two folders of one film (the
    weapon's path and, with `-body`, the whole body) are one take, and the body goes first.
  - *Given*: a take whose words name no line stands under the weapons as *Filmed, not given to an action
    yet*, with *Give it to ...*: the list then asks for the weapon and the line. An opened take has the
    same button. What was given is `my-takes.toml` beside the tables (`[[take]]`: `film`, `weapon`,
    `action`), written at once; no file of a take is written, renamed or moved. A file the bench cannot
    read is left as it is, and said.
  - *What cannot be*: a take of the weapon alone has no body: it opens on the game's body as before, and
    says so and what helps (film it once more). What goes round (a stand, a guard, a stride) cannot be
    a film, which has an end; a blow, a cast, a skill, a parry, a fall can. The reason stands under the
    button.
- **From the film** (2026-12-29; `pose/filming.rs`, `pose/extremes.rs`, `Clip::cut`). *Make it the
  Greataxe's own* on an opened take of the whole body.
  - *The film stays whole under the keys*: the clip's own frames from mark to mark, to the byte, with his
    hands where they were on the weapon and from when to when both were on it. Without a key it is the
    take exactly (a test, on every body). Cut down to eight plain keys it would miss the film by 33 to 47
    cm: so the keys are corrections, and one changes nothing before the key before it nor after the key
    after it. (Where a hand turns over within a frame of the film it is steadied: *On every body*.)
  - *Beside it* stands the film, in step, and by a switch over it the body as he was filmed (*Ghost*: green
    behind the corrected one, only where the two differ; *Beside*) or what the game plays today (*Game*, or
    G), at the same moment of the skill. *Hide* puts the film away.
  - *Whose it is* is said at the right for the cursor's place: the film as it was; a key of his and how many
    centimetres it is from the film, and at what; or the way to or from one. *This pose as the film has it*
    empties a key.
  - *Hollow diamonds where to look*: up to eight, where the pose is farthest from what lies between the
    others (ten points of the body, and half of the way of the weapon's end). They change nothing.
    *Propose keys* finds them anew at any time and leaves every key of his, and those beside it, up to
    which it reaches; it is there over the game's movements too.
  - *Orange arrows*: there a hand (or the hand with the weapon) turns by more than 30 degrees within one
    sixtieth of a second of the movement, beyond what the weapon (of a free hand: its own forearm) swings
    there. The pointer or the cursor on one says which and by how much, and what cures it. The game's own
    pages have them too.
  - *Its time*: the gold marks begin where the weapon comes to half its greatest pace and where it falls
    under it again. That is a guess, and it says so; *It cuts from here*, *To here* or a drag put them right.
    Play stretches wind-up and cut to the skill's times, so a blow filmed slowly plays at the game's pace,
    and the line says both (*wind-up filmed 1.93 s, played 0.31*). It warns of a pose that is played for
    less than two frames. What comes after the cut the game plays at most twice as fast (`RECOVER_MOST`):
    what is over before it is shown is said in seconds, and *Let it end where the game leaves it* cuts it
    off.
  - *Another take, or another cut*: *Use this take instead* leaves his keys, each at its share of the
    wind-up, the cut and the rest, and says how far each is from the new film. Of the same film they stay at
    their pictures, and the marks too. *Begin anew* and a take over keys that came of no film throw them
    away: that is asked first, with how many. Every one is a step of Undo.
  - *The file* has `film` (the take's folder) and `film_from` (the second of it that is the first here), and
    `[hold]` `when` (pairs of seconds: the left hand is on it). The movement lies beside it as ever: a take
    that is gone takes the film away and nothing else. An older bench refuses such a file and leaves it.
- **On every body** (2026-12-29; `gm_model::steady`, `pose/hands.rs`, `pose/every.rs`, `pose/sheet.rs`,
  `pose/clear.rs`). A movement is set on one body and there are twelve.
  - *No hand turns over.* The game's solver (6.3) finds anew in each frame how the second hand lies on a
    haft: it turns over within one frame, by 110 to 180 degrees in the blows of the staff, the greataxe,
    the scythe and the great swords, and it turns the thumb from one end of the haft to the other as the
    hand slides. What an own movement is begun from (the game's or a film's cut) is steadied once, for the
    whole of it: which end the left thumb points to is chosen for as long as that hand is on the weapon,
    as it comes and as it goes; the roll of a hand about the haft is the cheapest way through all the
    frames (`slowly`: near the movement's own roll where the forearm lies across the haft, at most 12
    degrees in a sixtieth of a second), and the elbow and the forearm's twist follow by the same rule. A
    free hand is held to its own forearm. The weapon, its direction and both palms' places on it stay;
    only its roll in the right fist changes, and least of all while it cuts. Frames outside of such a
    stretch, and the first and the last, are left to the byte. The other bodies get the same turns, and the
    left hand is brought to the haft as before.
  - Measured on every weapon's own guard, blow and jog, on every body: no hand turns more than 30 degrees
    in a sixtieth of a second beyond the swing of the weapon, the left palm is within 3 cm of its place (a test);
    on the staff's blow 180 degrees became 22. What is still quick is an elbow that opens as its arm
    goes nearly straight (up to 64 degrees in a frame, 187 of 82,000 frames), and the arm in the four frames
    of a cut, where the weapon itself turns 60 degrees a frame.
  - *The game's own pages stay as the game plays them*, with the orange marks, and the words at *Make it the
    Staff's own* say that the game does this and that the weapon's own is cured. A file from before this has
    the turn in the movement beside it and is drawn as it was: *Let the hands turn slowly* cures it and
    leaves his keys. The panel and the file say where it was done (`[hold]` `left_steadied`,
    `right_steadied`, pairs of seconds).
  - *All bodies*, beside *One body* and *Three*: every body in a cell at the cursor's moment, with its worst
    numbers over the whole movement and their seconds: how deep the weapon is in its skin (head and trunk,
    `blow::inside`; the parts are boxes with rounded sides, so a guide and not the mesh), how far the left
    palm is off the weapon, how far a foot is off the floor (of a held pose the worse one, of a movement the
    lower). At its name, how deep it is in this very moment. A press makes that body the large one.
  - *The lane* under the time line, red where the weapon is in any body and the deeper the stronger, amber
    where a left palm is off it. The pointer on it says which bodies and how far; a press goes there, on the
    body that has the worst of it.
  - *Move the weapon out of the body* finds one push for the whole movement and all bodies at once: the
    hands' place and the weapon's turn, as the shoulders see them, at a few seconds about each stretch where
    the weapon is in a body (one for a held pose or a round), coming and going in 0.2 s; at most 30 cm and 46
    degrees. It is laid **over** his keys as keys of the bench's own, the small green diamonds over the line:
    his are not touched. It says how far the weapon goes and at which second, in which bodies it still is and
    why. A green key is pressed, dragged (where no key of his stands) or taken out with Del; *Take that out*
    takes all of them away, *Move it out anew* finds them again after he changed something. One step of Undo.
  - In the file they are `[[aside]]` with `t`, `ease`, `move` and `[aside.turn]`, behind the keys and under a
    line that says that they are the bench's. An older bench refuses a file with them, or with a steadied
    stretch, and leaves it alone.
  - Not done: a correction that holds for one body alone. What the common push leaves is named.
- **What goes round closes** (2026-12-29). A guard, a carry and a stride are played on their own round:
  the breath's 2.5 s, a stride at the length of each body's legs, a guard's drift and breath together
  (10 s). (All were cut at 2 s: 5 degrees standing, 85 running.) Of a weapon's own the key at the start
  is the end's too and the last goes on into it; where what lies under the keys does not close, the
  bench names the bone and by how much. What does not go round rests 0.4 s before it begins again,
  and says so.
- **Undo turns the bench to the row it changes and names it.** A number put back to what the
  file has, as near as its field shows it, is the file's row again.
- **Save writes the changed rows into the two tables and nothing else**: over the numbers' own
  places in the text, so that every other byte, the comments too, stays (`pose/write.rs`, by
  a reader of its own that knows where each value stands, `pose/toml.rs`: the players' client
  links no TOML reader). A field a row has not yet is put into it, one that was given back is taken
  out, a row the file has not is written behind the others. A number is written with four
  decimals at the most. No content is built and no version moves: `gm-tools content build`
  is what brings the numbers into the game.
- **The two tables are one save** (`pose/pair.rs`). Both new texts are on the disk, read back,
  before either table is touched: in one file, `NAME.saving`, with what they take the place of,
  and each beside its table. Then both take their places, the movements first, or who plays
  them where a movement goes. Where the second cannot, the first goes back and *Not saved* says
  that both are as they were (or, where a folder does not let the begun save go either, that the
  next start writes it); where the bench ends between the two, its next start finishes the save
  and says so. Where it cannot yet, the bench does not open on half a pair, and says why. A pair that an older bench left broken by a rename keeps its tie.
- **Nothing is lost** (`pose/table.rs`). Before a new text takes the old file's place it is
  read back: where its rows are not the bench's, or gm-content's rules refuse them, the old
  file stays and the bench says which rows could not be saved. A table that is gone is written
  anew; one that somebody else changed meanwhile is left, and the bench's goes beside it
  (`NAME.mine-1.toml`), where the bench goes on; where that is so of either table, both go, as a
  pair. A link is written through. Tables that do not fit each other or the content open: a row
  that is missing is taken from the game's own, a movement that is gone is played as recorded,
  and what cannot be shown is named and left as it is. Closing asks
  whenever something is unsaved. A table with the edge at some moments only (the bench of
  2026-12-27 could write one) opens with the edge left to the wrist.
- **What two reviewers found** (2026-12-29; `pose/answer.rs`, `pose/witness.rs`, the end of
  `pose/whose.rs`; the tests are `pose/fixes_tests.rs`). Beside what stands above of the cursor
  and the views:
  - *Whose a new movement will be* is said before *Make it*. A skill has one movement for every
    weapon that has it (6.8's rows know a skill or a hold, never one weapon), and it says so by
    name: *EVERY weapon will play it, not the Greataxe alone: Kick is one skill whatever is
    held*. Where a hold's plain blow is looked at, a switch stands on *The Greataxe alone*: the
    movement is given to that weapon's own strike, and the others keep the hold's.
  - *Save is answered at its button*, until the next change: *Saved here. Not in the game yet*,
    and what has to happen: the tables are brought by `play.sh pose-back`, speed and damage are
    put into `abilities.toml` by hand, a pose of the whole body is played by no game yet. A
    refusal of the build's is a second line and does not take the first back.
  - *Show me* stands at the end of the build's line while it is red: the weapon, the body and the
    stance that are named first are put on the bench, the cursor where it is worst. A stance the
    bench has no page of (sitting down, getting up, walking, reloading, the weapon on the back)
    is acted by the count's own code in the carry's place, on the rows as they are, so that the
    carry's numbers move it; *Back to the carry* leaves it. A refusal of other weapons alone
    begins *This is not about the Staff*.
  - A stride says over the carry's numbers that they are the standing one's too.
  - Not done: a recorded movement is still copied with up to 30 moments (the kick has 29).
- **A field that is written in** has its number picked by the click that enters it: what is typed
  stands in its place, and a second click puts the caret between the digits. It takes digits, a point or a comma and a minus, and says so of
  anything else; Ctrl+S, Ctrl+Z, Ctrl+Y, Up, Down and Page Up and Down leave it, its number
  taken first. What is written into a field is one step for Undo.

| Key | What it does |
|---|---|
| Space | play, stop |
| Left, Right; with Shift | a frame back, on; the moment before, the next |
| Up, Down; with Shift | the lit number by a step; by ten |
| Page Up, Page Down | the number before, the next |
| N, Delete | a moment put in at the cursor; the one the cursor stands on taken out |
| Ctrl+Z, Ctrl+Y | undo, redo (a drag is one step) |
| X, held | the bodies as the file has them |
| Ctrl+S | save |
| 1, 2, 3; with Shift | another body in that place |
| W, R | the next weapon of the hold; running or standing, on a guard, a blow, a cast |
| Ctrl+F | find a weapon's action by its name |
| F, S, Q, T, H | from the front, the side, three-quarter, the top; near the hand |
| C, G | beside a film: the bodies seen as he was filmed; the game's own movement or his (on a movement from a film: the game's beside it) |
| I, O | on a take of his whole body: it starts here, it ends here |
| drag, wheel, middle button | turn the bodies, nearer, shift |
| drag a point; with Shift, with Ctrl | on a pose by hand: bend or pull it; turn it round; slower |
| Esc, the right button | with a point in the hand: put it back |

The bodies turn each where it stands, and the camera stays before the row: from the side
three bodies in a row would hide one another. Rejected: a camera round the row (that is why);
sliders over the vectors' own numbers (three that must be turned together to turn one thing);
the bench behind a flag of the players' client (312,000 bytes of it, and 76,000 left under the
gate, 2026-12-28); a copy of the solver that skips the animator (the bench would then show what the game does
not). Not here yet: a hold's `view` (6.4: how it is held up into the first person), which the
bench reads and keeps but does not set.

Release builds, 2026-12-28: the players' client 13,920,056 bytes (14,228,976 with the bench in it
the day before), `gm-pose` 16,141,888 (14,466,736 before it had the build's count and the reader of the
content's tables; 16,460,344 with the film beside the bodies, 211,376 of them its own, the JPEG
decoder among them), which no gate counts. A frame of a take is read and decoded in 1.9 ms, 4.6 at the most, on four
threads of the dev box, and the bench draws as many frames a second with it as without. The browser builds hold none of it. The build's word on
all 25 weapons takes 2 to 3 s on 8 threads of the dev box, on one hold's under a second; the bench
goes on meanwhile. Tests: `pose::tests`, `pose::truth`, `pose::pair`,
`pose::takes_tests`, `pose::posing_tests`, `pose::hands_tests`, `pose::actions_tests`.

## 7. The purse: silver and gold

The director dropped copper (2026-10-03). The ledger's integer is **silver**; **100 silver =
1 gold**; every number in the database, the wire and the tests keeps its value (what was
30 copper is 30 silver). No migration divides anything: there is no live economy, the only
databases are test ones and the director's play stack, which are wiped (`start --fresh`);
a database from before Phase 14 is not carried over, and HUB.md says so. ECONOMY.md 2 and
12 are rewritten to the director's scale (2026-10-03: "top gear tens of gold; fully crafted
with top stones, near a hundred"): a meal 1 s, standard gear 20–50 s, a boss component
1–5 g, a top item 10–30 g, one fully crafted with a boss shard and top gems 60–100 g, a
12 h hire 50 s – 2 g, a carry 2–10 g; the cap on a single coin grant 5 g. ("Infuse and
imbue with stones" is, in this economy, the deterministic crafting of ECONOMY.md 4 and the
two gem sockets: no casino, PLAN.md 0.) The screens show two coins (`coin_gold`,
`coin_silver`) with numbers, gold in threes; the price fields are two. `--grant-coin`,
`--sell-at`, `--trade-for`, `--list-for-hire` take silver. PLAN.md 0 and 5.1 are corrected.

## 8. Budgets and acceptance (PLAN.md 11.8 Phase 14)

`budgets.toml` `[content]` and `[look]`:

| Number | Proposed | Why |
|---|---|---|
| `max_bundle_bytes` | 1,441,792 (2026-12-23; 2.5 MiB for the props and the clips too until then) | the interface's part of the bundle as one client fetches it: the manifest, `ui.gma` and the largest other atlas; measured 1,149,418, and 1,242,436 with the skin's six faces (2.3). The art of the bundle is `[art]`'s alone (CONTENT.md 4) |
| `max_prop_gmm_bytes` | 131,072 | CONTENT.md 4 |
| `max_atlas_bytes_1` to `_4` (2026-12-23) | 262,144 / 524,288 / 917,504 / 1,310,720 | one atlas at one to four texels a dot, in place of the single `max_atlas_bytes` (917,504 at the end, 524,288 here at first), which gated only the finest and was removed the same day: a client fetches `ui.gma` before the first screen and the one of its scale after; measured 130,586 / 339,166 / 606,322 / 863,359. The skin and the faces; icon sheets of their own (`icons*.gma`) are art (`[art]`, CONTENT.md 4) |
| `max_webgpu_wasm_bytes` (WEB.md 9) | 3,145,728 | raised from 1 MiB, then from 2 MiB on 2026-12-24, by the director (WEB.md 9); the phase reports what it added |
| `max_native_added_bytes` | 262,144 | the native client |
| `max_page_ms` | 0.8 | inventory with the paperdoll, a frame on the iGPU (today 0.36–0.47 ms for a page) |
| `max_hud_ms` | 0.15 | the hotbar, statuses, portrait and party frames, a frame on the iGPU |
| `max_prop_draw_ms` | 0.5 | 100 bodies holding props in the town over the same scene without (the avatars gate's scene); the real GPU's number (`check-look.sh --gate-fps`): the software GPU pays per triangle, and the 712-triangle sword of 2026-10-13 costs it 13 ms over 48 bodies, reported there and not gated |
| `max_fx_draw_ms` (2026-12-24) | 1.5 | the effects of 48 bodies in a fight (`--crowd-fx all`) over the same bodies with none (`--crowd-fx none`), the town at 1920×1080, on the reference iGPU (`check-look.sh --gate-fps`; on the build machine `WGPU_POWER_PREF=low`, whose default adapter is the GTX 1070 Ti): measured 0.84 ms there, and room for the first kit's recipes (13.6). The software GPU's cost is reported, not gated: it is fill, 5 ms near the camera |
| `min_fps` | 60 | the avatars gate with every body armed |

`scripts/check-look.sh [--desktop] [--browser] [--gate-fps]`: (1) `gm-tools content check
--built`: the tables and their looks, and the bundle rebuilt and compared with the
committed one byte for byte; the interface's part of the bundle by `gm-tools budget
check`'s verdict, with a self-check that one byte over the cap fails and that clips do not
count; every atlas's and every prop's bytes against `[content]`; (2) the unit tests of the format, the ingestion, the baked icons, the looks,
the grids and the scripts; (3) the offline town with 48 synthetic avatars, all holding the
sword, against the same crowd bare: the prop draw cost (`--gate-fps`: on the real GPU, with
the fps budget); and (since 2026-12-24) the same crowd in a fight (`--crowd-fx all`, 13.6)
against it with none of the fight's effects (`--crowd-fx none`: the same bodies), at
1920×1080, five pairs (of 240 frames on the software GPU, 1,200 on a GPU, whose frames are ten
times shorter) and the middle of the differences: the effects' cost, printed with the
triangles and bytes a frame of the fight drew and uploaded (`--gate-fps`: against
`max_fx_draw_ms`); a fight that drew nothing, or a calm half that drew something, fails;
(4) `--desktop`: own Xvfb, own hub and town, a walker with a hammer build;
a character made by script, handed a sword and a cuirass; by UI script it opens the
inventory (a grid of pictures: `expect image item/sword`), **drags the sword onto the weapon
slot** and the zone answers `worn`, hovers for a tooltip; its last `--report` line says the
hotbar's first cell is the sword, that two bodies hold something and two props loaded; a
screenshot at every step is kept with `KEEP`; (5) `--browser`: the same by the WebGPU build
in headless Chromium, with the wasm's bytes against WEB.md 9's cap.

## 9. Proposed numbers and open decisions

Proposed: 36-dot cells, 32-dot icons, 24-dot status icons, 150 ms to a tooltip, four dots to
a drag, the paperdoll's camera, four party frames, sixteenths of a turn for the wedge, the
faces and their sizes (2.3), the grip's 12° and the fits of the staff, the crossbow and
the musket (6.3), two pixels a dot from 600 to 1300 lines (CLIENT.md 3), every budget in 8.

**Decided by the director, 2026-10-03:**

1. **The browser's megabyte may be doubled or tripled** "as long as it runs smoothly on a
   100 Mbps connection". The WebGPU cap becomes **2 MiB** (`max_webgpu_wasm_bytes`
   2,097,152; packed 786,432): at 100 Mbps two raw megabytes are 0.17 s and the packed
   file under 0.07 s, and the WebGL2 build, which is already 3 MiB, loads today in 142–292
   ms to the first frame on loopback (WEB.md 9). The byte hunt is no longer the gate of the
   phase; the phase still reports what it added. WEB.md 9 and `budgets.toml` carry the new
   number with this reason.
2. **Drag and drop is a must, and keyboard shortcuts stay a must**: every drag has a
   button and a key (principle 3), as proposed.
3. **The purse's scale** (7): top gear is tens of gold, and fully crafted with top
   components it nears a hundred; ECONOMY.md 12's scale is rewritten to that.

Open still (small; the implementation picks and says so): where the weapon rests out of a
fight (v1 holds it always); which two faces (Fira Sans Medium and MedievalSharp, both OFL,
named in LICENSES.md: v1's pixel face was part of what read as low resolution, 11.4);
the party frames' reach (v1: members present in the zone). (The marks on a body, flat
boxes since Phases 3 and 6 that the director had to ask about, were decided the same
evening: "nametags would work", 13.4, and a ring for the aspects.)

## 10. Deliberately absent

Tooltips on the HUD's own cells (the hotbar, the party frames): the HUD has no pointer in
the game; a key that shows the hotbar's words is Phase 15's. Armour drawn on the body
(Phase 16: avatars per frame and class, CONTENT.md 3.2); minimaps
(PLAN.md 0: none, ever); a quest log, an experience bar (no levels); (names over bodies
were absent in v1, with a cube for the side: the director asked what the cube was and
took names instead, 13.4); a cursor theme in the browser
(the page's cursor is the browser's outside pointer lock); animations for holding a prop
(the shared set moves the hand; a real set is later work); dropping an item on the ground
(ECONOMY.md 3 has `ground`, no screen yet); a crafting screen (its grid is this toolkit's,
the phase is later).

## 11. Review log

### 11.1 Design review (Gemini 3.1 Pro, 2026-10-03, over CONTENT.md and this document, v0)

Fourteen findings in all (CONTENT.md 12.1 has the seven on that document). On this one:

| # | Finding | Verdict |
|---|---|---|
| 2 | Reading the stored copper as silver multiplies every balance by 100; migrate by dividing | **Rejected.** No live economy exists; test and play databases are wiped. Written down in 7 so nobody carries a pre-14 database forward |
| 3 | A block of one matrix does not fit a pipeline that binds 24 | **Accepted** (wording): the block is uploaded whole with the hand's matrix at index 0 (6.3, CONTENT.md 3.1) |
| 6 | An RGBA8 pipeline with an R8 fallback atlas fails validation or draws blocks | **Accepted** (wording): the fallback is made as RGBA8 at start (2.2) |
| 7 | A props list "by first appearance" shifts indices when a model changes; old packs draw the wrong weapon | **Rejected.** The pack and the `Look` indices are of one zone session; a zone restarts to change content and its clients get the new pack (6.2). The alternative (template and ability indices on the wire, the client resolves) was weighed and costs the client the worn-or-bare rule for nothing |
| 8 | HUD layers after the paperdoll inherit its viewport and scissor | **Accepted** (wording): set back to the whole frame (5) |
| 12 | A 1024² RGBA8 atlas is 4 MiB and the `.gmm` reader's inflation bound is 2 MiB | **Accepted.** The atlas's reader bounds inflation by `w × h × 4` (2.2) |
| 13 | Grids scroll but there is no scrollbar: no wheel, no reach | **Accepted.** `scroll_rail`/`scroll_knob` on grids and lists (2.2, 2.4) |

### 11.2 Code review (Gemini 3.1 Pro, 2026-10-03, over the phase's diff with this document)

Twelve findings over the two halves of the diff (CONTENT.md 12.3 has the five on the
servers and the pipeline); on the client:

| # | Finding | Verdict |
|---|---|---|
| 1 | `Some(a)` moves the mutable reference before `a.avatars.doll` | **Rejected.** It compiles and runs (a reborrow); the gate's desktop run draws the doll |
| 2 | `drop_slot` starts no drag: a worn thing cannot be dragged off the equip panel | **Accepted.** A press on what the slot holds starts a drag out of it (2.4) |
| 3 | A cuirass dropped on the weapon slot asks the zone to wear it there | **Accepted.** A drop counts only for the slot's place; the zone would have refused it anyway |
| 4 | The browser waits for the manifest and the atlas before the first frame, against "never wait for art" | **Rejected.** They are fetched beside the map, which the page already waits for (61 KB against a 400 KB map); a site without a bundle (404) starts at once with the built-in font. The principle is about a missing or late *model*, which is still drawn as nothing |
| 5 | No tooltips on the hotbar's cells and the party frames (2.4) | **Accepted as a gap**, written down in 10: the HUD is not a `Ui` screen (no pointer in the game) and a tooltip there needs the pointer's own rules; Phase 15 |
| 6 | The seconds left are not drawn on a cooling cell (3.2) | **Accepted.** Drawn when a second or more is left |
| 7 | The HUD's portrait is not recorded as a `Seen` image | **Rejected.** The HUD is not a screen and records nothing; scripts read the hotbar from `--report` (3.2) |

### 11.3 Found by running it

- **The HUD's ink drew over a screen's plates.** The first HUD used the layers as the screens
  do (plates 0, ink 2); a screen's panel on layer 0 is drawn after the HUD's plates but
  before the HUD's ink, so the bars' numbers and the hotbar's keys floated over the
  inventory. The game's HUD now stays on layer 0 in call order (2.1); the layers are the
  screens', for the paperdoll between their plates and their ink.
- **A view model pushed too early.** The online frame decides what is drawn, and the
  avatars' frame begins after it, clearing the draws: the first view model vanished and
  something else was seen in its place. The decision is kept (`ViewModel`) and pushed once
  the frame has begun.
- **Props never arrived in the browser.** The fetches landed in an inbox that nothing
  polled: `Content::poll` runs every frame now, one prop a frame, as the avatars' loader
  does (the desktop reads a prop the moment it is first asked for).
- **A grid picked listings by the wrong id.** A stall's cells took the item's id from the
  thing they were made of; the pick is the listing's (ITEMS.md 6). Nothing could be bought
  until it was.
- **An empty list dropped the pick.** The grid wrote `NONE` back while the hub had not yet
  answered, and the first answer's first thing was no longer picked as a list's first row
  always was; the pick is left alone while the list is unknown or empty.
- A name as long as a name gets, with the dearest coin beside it, did not fit the trade's
  header at the smallest window: the name is shortened on purpose (`Abcdefghijkl.. gives`)
  rather than cut, which the tidiness test refuses.
- The trade window is the tallest panel now: `PANEL_HIGH` 360.

### 11.4 Found by the director playing it (2026-10-03, the evening of the commit)

"The game is barely playable but the new UI is ultra low res, did you take screenshots?
What are those colours below characters and boxes above them? Having the sword as an
extension of the arm is wrong, it should be perpendicular to the arm, like held in hand."

- **The screenshots were taken at 1280 × 720 only, and judged against the document**
  (which asked for dots, magnified). At 1920 × 1080 the scale was 3: a 12-dot pixel face
  36 pixels high in blocks of nine pixels, 32-dot icons as 96-pixel mosaics, the skin's
  grain as squares, the inventory 1,020 × 940 pixels of a 1,080-line frame. Looking at the
  frame the director sees, and not at the one the gate uses, is the lesson. What changed:
  an atlas per density drawn at that density (2.2), outline faces (2.3), the skin drawn
  per density without grain, **two pixels a dot from 600 to 1,300 lines** (CLIENT.md 3: the
  inventory at 1080 lines is 680 × 620), the HUD's own words in the text face, names
  shown whole (the hotbar's, the equip slots'). The gate now fails unless the atlas in
  use has the density of the UI's scale (`ui_scale` and `atlas_density` in `--report`).
- **The sword was the arm's continuation** because 6.3 said "the blade on along the arm":
  written without picturing a hand. The grip is a fist's now, the fits lay the crossbow,
  the musket and the staff, the cast stance raises the arms from the hang (6.3), and
  `gm-tools content look` shows any prop in every stance, which is how the grip was
  chosen this time.
- **The marks on a body were not understood**: the plate under the feet is the body's
  aspects (MODELS.md 9: an avatar may look like anything, so its element must be read at
  a glance), the cube over the head its side. Nothing was changed; what they should be is
  the director's call (9).
- **Gates that had been failing since the commit**, found by running all of them again:
  two of this gate's test counts asked for more tests than the filters match (`-p gm-model
  prop`: one, not three; `-p gm-ingest --test ingest prop`: three, not five); the screens'
  gate looked for the font's tests in the client (they moved to `gm_model::smallfont` with
  the font); the party gate's desktop character was given 50 silver for a hire that costs
  150 (the purse was cut with the copper, the price was not). All three count and pay
  what is there now, and the tool's three new tests are counted too. The phase's report
  said the gates passed; these parts of them had not been run again after their last edit.

### 11.5 Code review of 11.4's change (Gemini 3.1 Pro, 2026-10-03, over its diff)

| # | Finding | Verdict |
|---|---|---|
| 1 | In the browser the fetched atlas lands in a one-place inbox: two fetches that land between two frames (the scale changed twice while the page was hidden) and the later one asked for is lost, never asked for again | **Accepted.** The inbox is a list and every arrival is read; the one of the density asked for last is kept |
| 2 | A glyph's cell is written with its sides as bytes: over 255 texels at density 4 it is truncated | **Rejected.** `validate` refuses such a glyph on both sides and the tool refuses to make one ("a smaller face") |
| 3 | The grip's matrix may be a mirror | **Rejected.** Its determinant is +1; a test says so now |
| 4, 5 | The width and the pen lose the fractions of the quarter-dot advances | **Rejected.** Both are sums in quarters converted to pixels at the end; only the glyph's quad is put on a whole pixel |
| 6 | The atlas reader slices without checking its position | **Rejected.** `Reader::bytes` checks the end with `checked_add` against the buffer and returns an error |

## 12. What was measured (2026-10-03, the reference machine)

- Pages, uncapped, the Radeon iGPU, by `--report` while a UI script holds each (whole
  frames, the town behind): the game with the skinned HUD, portrait and hotbar **0.42 ms**
  (0.36–0.37 before the phase), the inventory with its grid, tooltip and paperdoll pass
  **0.54 ms**, the storage 0.53, the menu 0.61; `[look].max_page_ms` 0.8 and `max_hud_ms`
  0.15 hold.
- Props: 48 synthetic avatars in the town, all armed, **+0.006 ms** a frame over the same
  crowd bare on the iGPU (1.336 → 1.342 ms, 745 fps), +0.20 ms on the software GPU
  (`[look].max_prop_draw_ms` 0.5).
- The gate's desktop run: the inventory open, the sword dragged and worn, the tooltip and
  the report in 12–14 s of a software-GPU client; five screenshots in `KEEP`.
- Sizes: WebGPU wasm **1,104,519 bytes (374,635 packed)**, +95,054 over Phase 13 (WEB.md 9:
  the cap is 2 MiB now); WebGL2 3,094,152 (946,533); the native client **9,747,456 bytes**, +135,856 (`ci/baselines/gm-client-size`
  updated); the bundle 114,614 bytes.
- Tests: 380 in the workspace (367 before); the client's 86 cover the grids, the drag, the
  tooltip, the scale rule and the scripts' new verbs.
- After 11.4 (the same evening): the four atlases **49,641 / 123,997 / 200,633 / 282,595
  bytes** (512 × 180, 512 × 632, 512 × 1,364, 1,024 × 1,220), the bundle **713,302 bytes**
  in 11 files; WebGPU wasm **1,112,187 bytes (376,460 packed)**, +7,668; WebGL2 3,103,848
  (948,678), +9,696; the native client **9,757,712 bytes**, +10,256 (baseline updated).
  The gate's desktop run at 1280 × 720 draws at two pixels a dot with the atlas of two
  texels a dot; the browser's (a 600-line page) at one with one. By eye at 1920 × 1080 on
  the software GPU: the game, the inventory with a tooltip, at scale 2 and (chosen) 3.
  Not measured again: the pages' frame cost on the iGPU (the quads are the same number;
  the texture is larger; no display was logged in). The prop cost on the software GPU
  read anything from −0.13 to 1.45 ms in single pairs of runs with the play stack and
  other sessions loading the machine (a difference of two 37 ms frames); over seven
  pairs the middle was **0.30 ms** for the sword (0.20 in the phase: a blade across the
  arm covers a few more pixels than one along it), and the gate now takes the middle of
  five pairs instead of one (with three it still read 0.53 once, the play stack's bots
  fighting beside it).

## 13. Seeing the fight (2026-10-03, after the director played in the browser)

"Animations and effects are poor and non-existent: using a skill just moves the arm a bit
and the damage area is guesswork. If we have a sword and swing it, either the sword or the
blast arc should do the damage, and both should be observable by the player to be able to
aim." And of the marks on a body: "nametags would work."

What a blow hits was always exact in the zone (a wedge of a reach and an arc at the
instant the windup ends, VOCABULARY.md 5.1) and never drawn. This section draws it.

### 13.1 Principles

1. **What is drawn is what does the damage.** The wedge on the floor and the slash in the
   air are made from the same numbers `melee_hit_point` tests with: the reach and the arc
   of the ability the body is acting, at the place and the facing it had. Nothing is
   decided here: the zone alone says who was hit.
2. **Everybody's blows, not only the own.** A snapshot says which ability a stance belongs
   to (protocol v9, PROTOCOL.md 21: one byte with a script's stance), and every client has
   the pack, so an enemy's windup shows where it will land as exactly as the own.
3. **The own body acts at once.** Its stance in a swing or a cast, the wedge and the slash
   come from its own prediction (`script_anim`, the rule the zone uses), not from the
   zone's word of it a round trip later; a bolt flies from the hand the frame it is let go.
4. **Effects are triangles, made every frame.** Coloured, unlit, see-through, in the
   world; one draw call after the bodies, blended, tested against the depth and not
   written to it (`fx.rs`, the entities' shader). No textures, no particles kept.

### 13.2 What is drawn (`fx::Effects`)

(Since 2027-01-01 a wind-up draws nothing and a blow's slash is a swath behind the weapon itself, by
the blow's kind: 13.14, "The blows". The table's first two rows are of before.)

(Since 2026-12-24 the rows of this table that are an ability's, the wedge, the slash, the
bolt, the area with its burst and the spark, are drawn by the recipes of the verbs, 13.14:
the table is what those recipes draw, unchanged to the bit. The light on a struck body, the
numbers, the bullet's mark and the rings stay code.)

| When | What |
|---|---|
| a body winds up a swing | **the wedge on the floor** at its feet: outline, a faint fill, and a brighter fill running out to the reach as the windup runs out |
| the swing lands (the stance turns to `swing`) | **the slash**: the wedge lit, and at chest height a band standing at the reach and a flat ribbon inside it, sweeping from the right edge of the arc to the left in the active time (never under 0.10 s: a sword's 45 ms would be three frames), bright at its leading edge, gone 0.24 s after |
| a bolt in flight | a streak along its way, never longer than it has flown (13.8), and a bright head in a halo five times its radius (seen end-on by whoever shot it); the own bolts in their damage's colour (the aspects' colours; steel for a blow), from the hand at once and to the end of the flight (13.8), the zone's alone for everybody else's |
| an area | since 2027-01-01 nothing on the floor: dust and sparks that rise along its edge, in the colour of harm or help, and run out to it when it appears (13.14); until then a disc of its radius with a rim and a ring, and a wall on its edge for 0.35 s |
| the zone says a blow took health from a body (any body since 2026-12-24; until then a body whose health the frame knew, the own, the party's, the squad's, a creature's, as its health dropped) | the body lit for 0.14 s; the own: a spark at its chest, the frame's edge red for a third of a second, and the number lost (13.8) |
| the zone says the own hand landed | the number dealt, in gold over the body hit (13.8) |
| the zone says the own hand's Regen gave another body health back | the number, in green over the body healed (13.8) |
| the zone says another's hand landed on another body, or another's Regen gave one health back (since v32) | a small, pale number where it landed or over the head, and the spark (13.13); nothing for a block |
| the zone says the own hand landed, since v13 | the number and a spark **where the blow landed** (13.11), not over the head |
| a bullet meets the world | a dark mark on the surface for twenty seconds (13.11, MODES.md 10.2) |
| always | nothing of its elements at a body's feet since 2027-01-01 (until then a ring in their colours; the HUD says them) |

Colours: the own swing warm white, a friend's blue, anybody else's orange-red.

**When the zone's words are shown** (2026-12-24, FEEL.md 3.5). What the zone says of a blow
or a healing is kept with the zone's tick as reckoned at its arrival (FEEL.md 3.5, since
2026-12-25) and shown, spark, light
and number together, by the first frame whose render tick has reached that tick, a blow
of another's hand no sooner than its striker's drawn strike: on the drawn blow, once. The
own hand's is shown as its word comes, a bolt's when the drawn bolt gets there (13.8). A
body's health dropping shows nothing of its own: every loss is told as a word. Until then
every word was shown as it came, a render delay before its drawn blow, and a body whose
health the frame knew showed a second spark and its light when its health dropped.

### 13.3 Stances and the view model

- **Every stance has its own time to be reached** (`gm_model::anim::fade_secs`): 70 ms
  into a windup, 50 into a swing, 160 out into the recovery, 120 elsewhere. At the single
  120 ms of before, a sword's 90 ms windup and 45 ms swing never reached their poses: that
  was "moves the arm a bit". The swing's pose is straighter and the body turns further
  into it.
- **The own stance is predicted**: while the own script runs, `script_anim` of it; when
  it is over here and not yet there, what the feet do; dead, staggered, guarding,
  dashing and commanding stay the zone's word.
- **The view model is carried across the view** by the own stance (drawn back to the
  right in the windup, cut across to the left, let go), and stands twice as far from the
  eye as before (26 units): at 14 it filled half the frame in a swing.
- **A hit holds the pose** (2026-12-24, FEEL.md 3.6): when a blow lands, the striker's pose
  and the struck body's stop for the row's `hit_stop` (2 or 3 ticks at 64 Hz, 1 or 2 in the
  20 Hz town), the own striker's from its drawn strike, another's and the struck body's
  from the frame its word is shown; the view model stops with the own body. What never
  holds: the camera, the effects (a slash runs on across its arc, a spark and a number fly
  as before), the sound, every other body, and a thing (the dummy plays no clip).
- **The struck body flinches** after its hold (FEEL.md 3.6): the library's hit, a nod of the
  head and the chest, over whatever it was doing, for a third of a second, harder (the set's
  `hit_heavy`, when it has one) under a heavy blow or a shove from in front; nothing under a
  blow its guard took part of, on a thing, on the ground.
- **The camera jolts** for heavy blows given and taken (FEEL.md 3.6): a turn of the view by
  a degree or two that falls back in a tenth of a second, never of its place; the box on
  the settings page turns it off.

### 13.4 Names over bodies

A name over every body in sight within 900 units whose head a ray from the camera reaches
(no names through walls), in small print with a shade: blue for the own side (team, squad,
party), orange for a creature, red for another team, white otherwise; under it a thin bar
of its health where the frame knows the health and its whole (the squad's, a creature's).
The cube over the head is gone.

**2026-12-24 (UI-06, `hud_view/world.rs`).** A name is small print in bone on a plate
(`tag`; the own side's in the blue line, `tag_ally`; since 2026-12-25 a foe's in the red line, `tag_foe`): the side is the plate's line and the
ring at the feet, not the colour of the words. Before the name: the picture of the body's
element where it has one. Under it the health, where known. The name is the table's for a
creature and a townsman (`creature.<key>.name`, `person.<role>.name`) and for a companion
(`companion.<preset>.name`). **No two plates cross**: tags are laid out nearest first, and
one that would lie on a nearer plate (or on the way's mark and its words, 3.5) is lifted
over it; they are drawn farthest first. A row of stalls reads as a stack, where it was a
smear ("Weaponsmith Armour Outfitter" over one another, seen on the live town).

- **A stall** has one tag, over its counter, with a coin before its keeper's name
  (`Online::stalls`); the body of a keeper who stands at it has none of its own. (The wire
  has no trade for a stall: the keepers the stage and the cloud post are named for theirs,
  "Weapon Seller Mara".)
- **The world's signs** (`Bsp::signs`, read once a map): each board of a signpost within
  20 m (640 u) and in sight says its place in gold, from the table by the key the map
  names (`place.smithy.name`; a board that names nothing the table has says nothing), with
  a chevron of the way its arm points as the frame sees it (left, right, away, back). The
  boards of one post stack. In sight: nothing in the ray's way but what stands within 40 u
  of the board itself (its own post).
- **The practice ground's racks** (2026-12-25, CLIENT.md 4.5.3) have their name over them the same
  way, "Weapon Rack", from thirty metres: racks side by side have one, over their middle.
- **Rings by shape** (`fx::side_ring`, START.md 7.1: colour is never the only sign): a
  companion of the own squad a dashed blue line, the body whose plate the HUD shows (3.4) two
  red lines, one chosen that is no foe one thin pale line. **The own body has none since
  2027-01-02** (the director: unnecessary; the view is round it; it was one whole gold line).
  It is the only ring at a body's feet: **the ring
  of a body's elements inside it went on 2027-01-01** (the director: the HUD has them).
- **The element beside a name over a head** (2027-01-01, the director: it overflowed its plate)
  is a dot more than the name's capitals, on the name's line, inside the plate's rim at every
  size of the HUD; until then it was 12 dots whatever the letters were.
- **A body found dead lies** (2027-01-01, the director: the dungeon's dead fell again each time
  one came back to them). Only a death that comes over a body in sight is a fall; one first drawn
  dead, or back in sight after a frame or more without it, is in the last pose of its death at once.
- **A body is drawn as itself or not at all** (2027-01-01, the director: the training dummy was
  the Sorceress for the first second in the town). What stands in for a frame (CONTENT.md 3.2)
  is for who has no look, or one that cannot be had; a body whose look the zone has not said, or
  whose look a browser is still fetching, is not in the scene until it is here
  (`looks::not_itself_yet`).
- **The numbers** (13.8): what the own hand dealt in `Style::Big`, with "Weak!" or
  "Resisted" after it in small print where the blow's element met its match in the body it
  landed on: the zone's word (`FromZone::Hit::matchup`, PROTOCOL.md 48; until 2026-12-24
  the client guessed it from the element of the ability the own body was last seen acting,
  so a bolt still in the air when another spell began was read as that one, and a sword's
  blow a second after a spell was "Weak!"). "Blocked" and the minus sign are the table's.

`--report` has `hud_ms`: the mean time a frame the client spent reading the HUD's facts and
laying it out since the last report (the CPU's part of `[look].max_hud_ms`).

### 13.5 Proposed numbers, and what is not done

Proposed: every time and size in 13.2 and 13.3; 900 units for a name; the colours.

Not done, and worth saying: **no ability has a picture or a sound of its own yet** (the
effects are by verb: a swing, a bolt, an area); a cast shows nothing before its bolt or
its area (a glow at the hands, a mark where an area will fall); a hit on a stranger
whose health the wire does not carry shows nothing (PROTOCOL.md 5 sends health for the
own party and creatures only: the open question of SOUND.md 9, bytes on the wire); a
replay draws no wedges; the stances are still six poses blended, not animation (Phase 16
is the body's look); nothing was measured on the real GPU (13.6).

**2026-12-23: the stances are clips where the set has one** (MODELS.md 9.1): idle, the
stride (walk, jog, sprint by the ground covered), the air, a one-handed blade's blow, the
fists', the cast and the death are authored motion from a CC0 library, stretched to the
ability's own ticks, so the wedge, the slash and the body's arm tell one time. Since CH-13
(the same day) so are the blows of every starter weapon (a two-hander's smash in two
hands, the spear's thrust, the dagger's stab, the bow's draw, what is aimed), the quick
bolt and the wand's, the kick, the shield's bash, the thrown knife, the guard and the
parry of a weapon and of a shield, the armed idles, and the sparring master's drill and
the Warden's maul by rows of their own; a body that moves under a blow strides. The poses
of 13.3 remain under every state the set plays no clip for (the dash, the knockdown, the
reload, the command, sitting, an empty-handed guard) and on a client without the bundle's
clips.

### 13.6 Measured, and found by running it

- The acting ability costs **one byte with a script's stance**: a delta that starts a
  swing is at most 5 bytes over the same delta without it (the test of the codec).
- Sizes: WebGPU wasm **1,136,246 bytes (383,589 packed)**, +24,059; WebGL2 3,128,065
  (956,743); the native client **9,798,240 bytes**, +40,528 (baseline updated). **393
  tests** in the workspace (385 before). The gates of the look, the screens, the items,
  the party and the sound pass with their desktop clients, the look's and the web's with
  the browser; the published page was opened in headless Chromium at 1920 × 1080 on the
  restarted play stack (60 fps, WebGPU, a fight by script).
- Not measured then: what the effects cost a frame (no display was logged in). They were
  called one draw call of a few hundred triangles; it is one draw call, but counted from
  the code (2026-12-24) every body with an element draws 216 triangles of its own in it
  each frame (its ring 192, its shadow 24), so twenty bodies are 4,320 before any blow.
  Measured since 2026-12-24 by the effects' bench below.
- By eye, on the software GPU at 1920 × 1080 and 1280 × 720, on a private stack: the
  wedge, the slash and the names in third person; the swing across the view in first
  person; a firebolt's head at its end. A bolt in flight was not caught by the captures
  (a tenth of a second apart); the unit tests hold its geometry.
- **A horizontal ribbon is nearly invisible from behind**: the first slash was a flat
  sector at chest height, edge-on to a camera behind the shoulder. The band standing at
  the reach is what reads, from every side.
- **A bolt seen end-on is a dot**: the first streak was a few pixels to its own shooter.
  The head got its halo and the tracer from the hand.
- The view model at 14 units filled the lower half of the frame once it moved.

**The effects' bench (2026-12-24, FEEL.md 8).** Nothing could measure the effects: the offline
client, which every frame-time gate runs, drew none, and nothing turned them off. Now
`gm-client --crowd N --crowd-fx KINDS` (BUILDING.md, "Client flags") makes the offline crowd
fight, through the code the online frame draws a fight with (`fx::crowd::CrowdFight`: the
zone's word of a blow, `Effects::seen_hit`, then each body's `fighter`, its bolt's
`projectile`, its area's `area`, the rings, `draw` and `end`), its shadows the frame's as
always. Each member's round lasts two seconds and is a function of the frame's number and the
member's index alone (37 frames apart, so no two of a crowd under 120 are at one moment): the
sword's blow (a wind-up of 150 ms, 60 active, a recovery of 300: its wedge, then its slash), a
cast of 0.2 s and its bolt for 0.4 s at 1,200 units a second across the crowd, an area of
radius 128 under it for 0.6 s with its burst (a foe's hurts, a friend's helps), and a blow
landing on it (its spark, its light; its number is the HUD's, which no bench draws). The
first member is the one fought (two red lines at its feet), the next three friends the squad
(dashes): one ring of each side a fight has but the own body's. The kinds are `rings`,
`shadow`, `wedge`, `slash`, `bolt`, `area` and `hit`, any of them, `all` or `none`, and the
bodies are the same whichever are drawn (they take the fight's stances, standing), so each
kind is priced against `none` by difference. A frame drawn twice (a bench's first, while its
crowd's models load) draws the same; one begun at any frame draws what it would have drawn
there, with a round of the fight behind it, so the first frame is one of a fight under way
and every round draws what the round before drew: a bench's means are a round's, whatever
its length (`fx::crowd`'s tests). A member draws, a frame on average, 192 triangles of ring,
24 of shadow, 5.5 of wedge, 23.8 of slash, 2.0 of bolt, 110.0 of area and burst and 1.9 of
spark: 359 a body, a third of it the areas, and the crowd's four side rings 408 more
(counted by the bench's `fx_tris_avg` over a round, one kind at a time: the kinds add up to
`all`, 6,154.4 for 16 bodies and 17,647.2 for 48).

What a frame's effects come to is counted where they go to the renderer (`Avatars::
effects_made`, after the shadows): the triangles of its one draw of them and the bytes it
uploads (28 a vertex), a frame's mean and its most, on the `bench:` line (`fx_frames=
fx_tris_avg= fx_tris_max= fx_bytes_avg= fx_bytes_max= crowd_fx=`) and since the last line on
`--report`'s (`fx_*`, online too). Without the flag the offline crowd draws what it drew
(its round of stances by the clock, its shadows), and what an online frame draws through
`fx.rs` is pinned by a test to its vertices' bits before the bench came
(`the_online_frame_draws_what_it_drew`; taken again 2026-12-24 when a slash came to be made
a frame old, so that the strike's frame draws its blade: FEEL.md 3.2 and 9).

**The effects' cost, measured (2026-12-24).** A kind's frame (`bench: frame_ms_avg`) against
the same round's `none`, the middle of five rounds: the town from its start at 1920×1080, the
gate's scene, with the synthetic avatars of `gm-tools model synth --count 48 --ingest --side
256`; headless, `gm-client --map assets/maps/built/town.bsp --bench F --no-vsync --crowd N
--crowd-dir DIR --headless --size 1920x1080 --crowd-fx KIND`, 240 frames a run on the software
GPU (`--software`: llvmpipe, LLVM 20.1.2, on the 32 threads of the build machine's Ryzen 9
9950X), 1,200 on the GTX 1070 Ti (wgpu's default adapter there, NVIDIA 580.159.03) and on the
Ryzen's own iGPU (RADV Raphael, Mesa 25.2.8, chosen by `WGPU_POWER_PREF=low`). The client of
7985ecc8 (of ac3f52a3, the same fight with a kind's start, for the software GPU's second pass
and the first frames). The machine was never quiet (other agents' builds, a stage, a sampler): the
one-minute load at the runs' start was 2.3 to 9 on the GPUs and 5 to 20 on the software GPU,
whose single kinds of 48 bodies are not resolved from its noise (about ±0.7 ms: "~"). The
triangles and the bytes uploaded are a frame's mean (its most), over a round.

| 16 bodies | triangles | bytes uploaded | software GPU | GTX 1070 Ti | iGPU |
|---|---|---|---|---|---|
| none: the frame | 0 | 0 | 11.78 ms | 0.321 ms | 1.427 ms |
| rings | 3,480 | 292,320 | +0.42 | +0.068 | +0.062 |
| shadow | 384 | 32,256 | ~ | +0.035 | +0.052 |
| wedge | 88 (152) | 7,392 | ~ | +0.016 | +0.013 |
| slash | 381 (532) | 31,987 | ~ | +0.028 | +0.042 |
| bolt | 32 (40) | 2,666 | ~ | +0.009 | +0.013 |
| area | 1,760 (2,016) | 147,840 | +0.85 | +0.123 | +0.288 |
| hit | 30 (48) | 2,509 | ~ | +0.009 | +0.008 |
| all | 6,154 (6,472) | 516,970 (543,648) | +1.98 | +0.214 | +0.436 |

| 48 bodies | triangles | bytes uploaded | software GPU | GTX 1070 Ti | iGPU |
|---|---|---|---|---|---|
| none: the frame | 0 | 0 | 24.59 ms | 0.429 ms | 1.809 ms |
| rings | 9,624 | 808,416 | +0.80 | +0.164 | +0.180 |
| shadow | 1,152 | 96,768 | ~ | +0.072 | +0.150 |
| wedge | 264 (304) | 22,176 | ~ | +0.008 | +0.032 |
| slash | 1,142 (1,448) | 95,962 | ~ | +0.028 | +0.086 |
| bolt | 95 (120) | 7,997 | ~ | +0.007 | +0.041 |
| area | 5,280 (5,760) | 443,520 | +1.19 | +0.206 | +0.480 |
| hit | 90 (128) | 7,526 | ~ | +0.009 | +0.018 |
| all | 17,647 (18,124) | 1,482,365 (1,522,416) | +3.67 | +0.490 | +0.787 |

`all` ran from 0.420 to 0.564 ms over its five pairs on the 1070 Ti and from 0.267 to 1.532 on
the iGPU; ten more pairs of 6,000 frames on the iGPU (load 1.0 to 4.4) gave 0.838 (0.753 to
1.107) for 48 bodies and 0.461 for 16; a first pass on the software GPU 4.44 and 2.92 (load 7
to 17). The kinds add up to `all` within the noise on every GPU.

*Where the cost is.* (1) **Fill**, for the GPU's own part, on every GPU: the same 17,647
triangles a frame drawn near the camera and some 36 times smaller on the screen (the arena
from `--start -1250,0,40,0`, the crowd from 160 units out with `--crowd-at -1250,0,40,0` and
from 960 with `--crowd-at -450,0,40,0`, seven pairs) cost the software GPU 5.12 ms near and
0.21 far; the iGPU's wait for the GPU 0.59 near and 0.12 far (0.84 and 0.38 in all); the 1070
Ti's 0.15 and 0.03 (0.43 and 0.31). The study's guess holds: on the software GPU the cost is
large blended shapes near the camera, not triangles. The areas are a third of the triangles
and most of the pixels, the dearest kind on every GPU. (2) **The processor**, building every
vertex anew each frame (a sine and a cosine at the corners of every segment of a ring) and
copying it for the upload: by `bench: cpu_ms_avg`'s difference 0.21 to 0.32 ms of the 48
bodies' cost on the GPUs, the same near or far, two thirds of it on the 1070 Ti; about 5 ns
a vertex (the rings: 28,872 vertices, 0.15 ms, and nearly nothing of the GPU's). On a 2014
processor, three or so times slower a thread, that part would be about three times as long
(an estimate: the director's PC was not run). (3) **The upload** as such, 1.48 MB a frame for
48 bodies: its copy is in the processor's part, and no GPU here shows a cost that follows the
bytes apart from the vertices. (4) **Triangles** as such are cheap: 17,647 of them far off cost
the software GPU 0.2 ms.

So for what comes: a telegraph in its true shape is cheaper than today's area for a cone (a
cone of 60 or 70 degrees is drawn today as a disc of its length, five or six times its
surface) and dearer where a footprint lies under a cast before its area lands (a floor shape
more, for the cast's time); a mark on every body is processor time (30 triangles on each of
48 bodies is 4,320 vertices, some 0.02 ms here); a large blended wall or dome near the camera
is what the iGPU and the software GPU pay for most, the burst's wall being today's.

*First frames* (asked after the tester saw frames of 150 to 220 ms on a stage when an area first
appeared, the software GPU, a loaded machine). A kind begins at frame 120 (`--crowd-fx
shadow,area@120` and its like, 48 bodies, 1920×1080, five runs each), and the bench line says
its first frame against the middle of the 30 after it (`fx_first_ms`, `fx_after_ms`). Once
any effect has been drawn, the first frame of an area (with its burst, which begins with it),
of a slash or of a bolt costs nothing over the frames after it: −0.9 to −0.2 ms on the
software GPU, −0.04 to +0.03 on the 1070 Ti, −0.12 to +0.01 on the iGPU (a first frame draws
less: its burst's wall and its running ring start from nothing); the windowed client on a
display of its own the same, within 3 ms. Two costs are paid once. The first draw with the
effects' pipeline in a process, on the software GPU: 22.9 ms over its frame (22.6 to 24.6)
with Mesa's shader cache empty, 3 ms with it warm, for llvmpipe compiles a pipeline's
fragment shader when it is first drawn with, not when wgpu makes it; the GPUs compile it at
the making (0.01 to 0.13 ms). And the effects' buffer growing past its 6,144 vertices
(`render.rs`, `render_with_doll`): 0.09 to 0.13 ms on the 1070 Ti, nothing measurable on the
iGPU or the software GPU. Neither is 150 ms, and in a zone the effects' pipeline is drawn
with from the first frame that shows a body's shadow or a fire. What made the stage's frames
was not found here; any pipeline first drawn with on the software GPU pays the compile, and
the box at the head of another's bolt (`app/online.rs`, `other_projectile`) is drawn with the
entities' pipeline, which a town may not have used before.

*The line* (2026-12-24, for the architect to fix: FEEL.md 9). `[look] max_fx_draw_ms` 1.5,
held by `check-look.sh --gate-fps` on the reference iGPU (on the build machine
`WGPU_POWER_PREF=low scripts/check-look.sh --gate-fps`): today's 0.84 ms, and room for the
first kit's recipes. By its designer's count of the busiest fight of 16 bodies (a draft
nobody has reviewed) they lay some 60 % more on the floor (footprints and a circle under
casts, a cone in its true shape) and draw some 40 % more triangles in small pieces (glows at
the hands, marks, the teeth of a foe's shapes): by today's costs a kind, about 0.3 ms of fill
and 0.1 of processor, 1.2 ms in all, with the gate's own noise between (its five pairs on a
loaded machine: some 0.2 ms either way). Rejected: 1.0 (today and its noise; the first kit
would not fit), 2.0 (two kits' worth: a line that would hold nothing for long), a cap of
triangles beside it (the cost is fill and the processor's vertices, not triangles drawn).
The gate itself held it on 2026-12-24, on the code this line came with
(`WGPU_POWER_PREF=low scripts/check-look.sh --gate-fps`, load 2.4 to 4.5): 0.799 ms (0.781 to
0.858 over its five pairs), the fight's 17,647 triangles and the calm half's none, beside the
props' 0.115 ms and 719 fps.

### 13.7 Code review (Gemini 3.1 Pro, 2026-10-03, over the change's diff and `fx.rs`)

| # | Finding | Verdict |
|---|---|---|
| 1 | A projectile's `def` is looked up in the own kit, and should be looked up in the pack | **Rejected.** A projectile's `def` is the index into its owner's kit (PROTOCOL.md 5; the zone writes the kit slot), unlike `acting`, which is the pack's; the lookup is made only for the own bolts, whose kit the client has |
| 2 | The hit flash's tint is vector arithmetic that does not compile | **Rejected.** The tint is three floats; it compiles and the frame shows it |

No design review was asked for before the code this time (the director was waiting on a
playable build): the design is this section, written with the code.

### 13.8 Numbers over bodies, and where a bolt begins (2026-10-06, the director's second look)

"Let's make damage dealt appear over characters, something like it does in Tales of
Pirates. Also RMB animations start from the camera or behind the character (in third
person view) and not from the character."

**The numbers.** What a blow did floats up from over the body's head in the title face
and fades: 1.1 s, quick at first and slowing (the ease of `1 - (1 - t)²` over 44 scale
units of screen), gone over the last 0.35 s, a shade behind for any wall.

| Which | Where it is known | Colour, size |
|---|---|---|
| what the own hand dealt | the zone's word of it: `FromZone::Hit { target, amount, absorbed }` to the attacker (PROTOCOL.md 22) | gold, the largest (1.4 × the UI scale) |
| what the own body lost | the zone's `Hit` on the own body, on the drawn blow (since 2026-12-24, FEEL.md 3.5; until then the own health, which every snapshot carries) | red `-n`, the scale |
| what the own body got back | the own health going up from a living body (a respawn is not a healing) | green `+n`, the scale |
| what the own hand gave another body back (a Regen's pulse) | the zone's word of it: `FromZone::Healed { target, amount }` to the healer (PROTOCOL.md 22) | green `+n`, the largest |
| a blow of the own hand all taken by a block | `amount` 0 with `absorbed` over 0 | grey `blocked`, small |
| what another's hand dealt another body (since v32, 13.13) | the same `Hit`, now to everyone, with `attacker` | pale gold at 0.7 alpha, the smallest (0.7 × the scale) |
| what another's Regen gave another body (since v32, 13.13) | the same `Healed`, now to everyone, with `source` | pale green `+n` at 0.7 alpha, the smallest |

Until v32 a blow by somebody else on somebody else showed its spark and nothing more: what
was dealt was told only to the one who dealt it, and the snapshot's health of a party member
or a creature is not sent for the others, so a number from it would show for some bodies and
not for others. The message went to the attacker because the health of a stranger (an
enemy team, a sparring bot) is not on the wire at all (13.5): without it, no number would
ever show over the body one is fighting. A healing was told the same way and for the same
reason: a mender's dart lands on a teammate who is in no party, whose health the wire does
not carry; the number is one a pulse (four a second) for the Regen's time. Since v32 both
messages go to everyone in the zone (13.13). The own hurts came from the own health and not
from a message, so that what is lost to a burn or a fall shows the same as a blow; since
2026-12-24 they come from the message, on the drawn blow (FEEL.md 3.5), and still show the
same, since every loss of health is told as a `Hit`, a burn's pulse too.

In the first person the own head is not in the frame: the own numbers rise from under the
aim instead (100 scale units under the dot, up 40). In the third person the own numbers
start at the head itself; another's, over its name.

**Where a bolt begins.** A bolt's streak was drawn 96 units long behind its head from the
first frame, whatever it had flown: a bolt just let go from the hand was a line running
back through the shooter, in the third person to the camera behind the shoulder, in the
first from the eye. It was the streak, not the spawn: the zone spawned at the weapon's
offset all along. Now the streak is never longer than the bolt has flown since it was
first seen (`Effects::bolts`, by the entity's id; the own tracer from where it was let
go), so it starts as a head at the hand and grows a tail. The own tracer also leaves from
where the zone will spawn the bolt (`Origin::Weapon`'s offset in the body's yaw frame, as
`resolve_origin`), not from a point in front of the eye. (In First Person the zone lets it go
from the eye since 2026-12-25, and it is drawn from the weapon to the point under the sight:
MODES.md 15.2.)

**The own bolt is one bolt** (2026-12-24). Until then the own tracer flew for 0.16 s and the
zone's bolt took over. The two were on one line to a fifth of a unit, and not in one time: the
zone steps a new bolt forward by what its shooter's view was behind (PROTOCOL.md 7.4), and the
client draws the world a delay in the past. The owner threw Illusion Slash in the town (20
ticks a second, 480 units in 0.4 s): the tracer flew 190 units and went out; at 0.11 s a second
bolt stood at 360, hung there for 0.1 s, flew to 480 and hung again. With 125 ms of round trip
nothing was drawn for a tenth of a second, then a bolt that hung at 480 for 0.28 s. "It doesn't
move linearly", he said. Now the client draws its own bolt alone, from the hand at its own pace
for the whole of its life, until the first wall or body in its picture that stops it
(`fx::Tracer`). The zone's bolt of the same shot (the client tick on its record) is not drawn
beside it: it says which way the shot truly went (its spread, or a target seen elsewhere), to
which the drawn line eases over 0.1 s, and where it ended. One the zone says nothing of for
0.6 s goes out. Rejected: easing the drawn bolt onto the zone's own time (it would speed up or
slow down in the middle of its way, by the 98 units the two were apart in that cast). The zone's
word of a hit comes before the drawn bolt is there (at 300 units in the town by a tenth of a
second): the number and its spark wait for the bolt.

Seen on the software GPU at 1920 × 1080 on a private stack (`look.sh` in the session's
scratchpad: Xvfb, the fight script, two sparring bots): `50` and `67` in gold over
the bodies hit, `-26` in red over the own head and under the aim in the first person,
and in the same frames another's crossbow bolt trailing its streak from in front of the
shooter. The own ice shard's launch was not caught by a capture (a sixth of a second);
the unit test holds that its streak begins at the hand.

### 13.9 A body runs the way it goes (2026-10-06, the same evening)

"Check if A/S/D can rotate the model so it appears to run to a side in the non-FPS view,
since otherwise it looks like walking forward but moving sideways."

The body was drawn facing where it looked in every stance, so a side-step was a body
running ahead and sliding across. There are no side-step poses (Phase 16 is the body's
look), and none are needed for this: **a body running or in the air is drawn facing its
way of travel** (`app::facing`), turned toward it at 720°/s rather than snapped, and in
every other stance — winding up, swinging, casting, guarding, standing — facing where it
looks, which is where its blow lands. Backing off keeps the eyes on whom it backs off
from: the travel turns the body only within 100° of the look; further back is a
backpedal. The rule is the same for every body: the own from its prediction's velocity,
the others from the velocity the two snapshots around the render time give. The facing is
the drawing's alone — the wedge, the slash, the aim and the ring of aspects stay on the
look, as before.

Seen on the software GPU at 1920 × 1080 (`strafe.sh` in the session's scratchpad: a key
held with `xdotool`): A in profile to the left, D to the right, W away, S a backpedal,
idle on the look.

The RPG mode is the exception (MODES.md 5.1, 10.3; 2026-10-08): its camera orbits a body
that does not turn with it, so an RPG body (snapshot flag `RPG`, v15) is drawn standing as
it was left, facing its last travel or the target it last turned to, and runs facing its
travel whichever way, S included; it turns to its look only for an action, where the zone
fires.

**A turn is meant** (2026-12-24; `app/facing.rs`). The owner, after the strollers walked: "they
stutter a bit, erratic micro turning of character is present". A running body was turned to its
measured travel at once, at 720°/s, and the measure is of places told to a quarter of a unit
(PROTOCOL.md 7.3): a stroller was drawn turning and turning back 450 times a minute where the
zone had it turn six times. So:

- **who goes the way it looks is drawn by its look**, which is told to a tenth of a degree:
  travel within 6° of the look is straight ahead, and further round the body is drawn 6° short of
  its travel, so that nothing jumps at the line. The travel is read over 180 ms
  (`ClientState::travel`), not over a tick;
- **a turn is the calmer the less there is left of it**: 0.35 s for the last degrees, 0.05 s past
  twelve of them, 720°/s at most as before. An acting stance is turned to its look as quickly as
  ever: that is where the blow lands;
- **who has struck, cast or guarded faces on for 0.3 s** before it is turned to a side-step: in a
  fight a blow follows on a blow, and a duelist was swung to its travel and back between any two;
- a side-step begins within 100° of the look, as before, and is held to 125°: who circles somebody
  has its travel a little past square to its look, now over the line and now under it;
- a runner that covers no ground for a moment (the zone had no frame of its player that tick) goes
  on as it went instead of turning to its look and back;
- **a run that breaks off for a moment is drawn running on** (`Facing::stance`): 0.12 s of
  standing, which a step to the left after one to the right has in it, and 0.25 s of falling, which
  is a step of a stair (18 u: 0.21 s). The legs were let go and taken up again each time. A jump,
  which rises, is drawn at once.

- **the own body is drawn going where it is steered** (`facing::Course`), and by its velocity only
  once the two have been more than 20° apart for 0.4 s, which is a slide along a wall. A touch of
  a corner or a shoulder turns the velocity for 0.1 to 0.3 s, and the body was swung to the wall
  and back; and a side-step is one from the frame the key is down. The slide is believed bit by
  bit, the whole of it after another 0.8 s, and let go of over 0.4 (2026-12-25): believed at
  once, the body swung 20 to 30 degrees along the wall and back where the slide ended half a
  second later. Tried on the frames of twelve runs before it was written: 9.7 twitches a minute
  as it was, 1.5 so, none of them over 3 degrees; the price is that 5.2 % of the running frames
  are drawn more than 45° off the way the body truly goes, where it was 4.1 %.

Rejected: sending the travel's yaw (a byte and a half a body a tick for what the client can read);
a plain low-pass of the yaw (it trails a fighter's turn); turning the view's own turn and the
side-step apart (a runner along a wall was drawn wagging as the view swept). How it is measured is
CLIENT.md 9.2.

Measured on a quiet laptop of four cores and the software GPU at 480 × 270, 24 to 49 frames a
second, three runs a scene: main as the owner played it on 2026-12-24 (7222bbe), with the rules
above (d7782c42), main the next morning (701756d9), and that with the eased slide and the squads'
new way of following (COMPANIONS.md 4.1):

| Twitches a minute, drawn (told) | 7222bbe | d7782c42 | 701756d9 | with what follows |
|---|---|---|---|---|
| Town strollers | 609.7 (0.3) in 929 s | 0.3 (0.0) in 1225 s | 0.5 (0.0) in 1227 s | 0.5 (0.0) in 1464 s |
| Sellers going to their stalls | 14.2 (2.2) in 216 s | 2.5 (1.7) in 214 s | 2.5 (3.1) in 213 s | 2.5 (1.7) in 213 s |
| Sparring masters at ease | 0.0 (0.0) in 103 s | 0.0 (0.0) in 103 s | 0.0 (0.0) in 103 s | 0.0 (0.0) in 103 s |
| Arena duelists | 574.6 (399.0), 25.0 breaks in 220 s | 89.5 (87.5), 0.3 breaks in 216 s | 79.1 (60.3) in 224 s | 78.2 (58.6), 0.3 breaks in 229 s |
| Lent companions behind a walking commander | 225.9 (114.0) in 173 s | 38.9 (68.1) in 173 s | 37.1 (65.5) in 173 s | see below |
| Own body, Action, running a circle | 37.0 (0.0) in 131 s | 11.5 (0.0) in 136 s | 12.7 (0.0) in 137 s | 0.9 (0.0) in 136 s |
| Own body, Classic, keys, a circle | 33.0 (0.0) in 131 s | 10.5 (0.0) in 137 s | 11.8 (0.0) in 137 s | 2.7 (0.0) in 136 s |
| Own body, Classic, clicks | 5.8 (0.0) in 62 s | 2.9 (0.0) in 62 s | 8.7 (0.0) in 62 s | 7.7 (0.0) in 62 s |
| Own body, Action, lines and stops | 3.1 (0.0) in 19 s | 6.2 (0.0) in 19 s | 6.3 (0.0) in 19 s | 6.3 (0.0) in 19 s |
| Own body, Classic, lines and stops | 0.0 (0.0) in 19 s | 0.0 (0.0) in 19 s | 0.0 (0.0) in 19 s | 0.0 (0.0) in 19 s |
| Another player, Action, lines | – | 12.0 (12.0), 3.0 breaks in 20 s | 9.0 (3.0), 3.0 breaks in 20 s | 9.0 (3.0) in 20 s |
| Another player, Classic, lines | – | 0.0 (0.0) in 20 s | 0.0 (0.0) in 20 s | 0.0 (0.0) in 20 s |
| Another player, First Person, lines | – | 6.1 (0.0) in 20 s | 6.2 (0.0) in 20 s | 6.1 (0.0) in 20 s |

The strides broke 25 times a minute on the first duelists, and since then once or twice in a whole
run of all scenes. *As told* are the twitches in what the zone said of the look. (The first version
of this table had the own body's circles at 2.6 and 5.4 a minute with d7782c42: one run a scene,
and a lucky one. In the open the own body has hardly any on every build; at a touch of a wall or
a shoulder it had 1.8, then 0.5, and has 0.1 now.)

The squad's walk is a hard one: about the dungeon's first room, half a second this way and half a
second that, with a stop. It was measured again on a second quiet machine, 701756d9 beside the new
way of following, four walks each at 37 and 36 frames a second: by the zone's own records, from the
player's first step to his last, his three companions turned back 256 times and 126; drawn, 35.0
and 24.2 a minute. Half of it is gone, not all: what is left is mostly somebody stepping out of the
player's way and looking his way again.

**Which of them are honest** (`walks.py --why`). A twitch is somebody's own when the look the zone
told turned back too (a duelist's eyes on a foe who dodges), or when the body turned to its aim for
a blow or a cast and back; what is left is only the drawing's. Of the duelists' 79 a minute 40 are
the look's, 27 a blow's or a cast's (a Classic caster who runs from his foe turns right round for
each), and 12 the drawing's; those were 170 on the first build. Rules tried on the frames for the
last twelve (a side-step believed after 0.1 to 0.25 s, a slower turn, a longer facing on) gained
two of them at best and turned a fighter later: not taken.

### 13.10 The gun in the hand (2026-10-07, the director played the gun mode)

"FPS mode, for example when I take musket, musket is oriented wrong and gun has no model
at all, both need reload animation of some kind. Knife also needs model, maybe then it
will be and feel a bit more like CS 1.6."

Three faults, one cause each:

- **The musket lay across the view.** The view model put the prop's +X along the look
  (6.4), which is where a blade's tip is after its fit; the musket's fit lays it along the
  arm for the third person (6.3), so its muzzle was +Y, to the left. The `fit_view` the
  manifest had carried since Phase 14 is now applied (6.4): the crossbow and the musket
  turned back, the pistol nearer.
- **The pistol and the knife showed the musket.** A body's `Look` was the worn weapon's
  model, else the primary's prop, and nothing changed it when the gun mode's hand changed
  (MODES.md 3.7: the mover's `held`). The zone now reads the hand (`look_of`: in the gun
  mode the ability in hand, whatever is worn) and says a `Look` when it changes, once a
  switch (`crates/gm-server/tests/items.rs`: the watcher hears the pistol, the knife, the
  musket again, once each); the own view model reads the hand from the predicted mover
  the same frame. The pistol has a model of its own (`gm-tools content synth pistol`, since 2026-12-23 `scripts/art/made-prop.py pistol`:
  a flintlock, 17 KB of glb, 1.0 KB of gmm); the knife is the dagger the content already
  had. The carbine is still drawn as the musket.
- **No reload to see.** The view model is lowered, rolled over and worked while the own
  reload runs (6.4); the stranger had the `RELOAD` stance already.

Seen on the software GPU at 1920 × 1080, offline and on a private play stack with a
musketeer driven by `xdotool` (the session's scratchpad `vm/`): the musket along the look
with its lock under the eye, the pistol on `2`, the dagger on `3`, "reloading" with the
pistol dropped to the frame's corner and the musket dipped and rolled; the captures are in
`~/.local/share/gamengine/play/shots/2026-10-07-gun/`. Sizes and counts: WebGPU wasm
1,237,363 (+9,801 over 15c's 1,227,562; the cap 2 MiB), the bundle 7 props and 23 baked
icons (the pistol's among them), `content check` reproduces it; the two tests of
`items.rs` pass against the test database, the workspace's unit tests as before.

### 13.11 Where the blow landed, and the bullet's mark (2026-10-07, the director played the gun)

The director: "our hit animation highlight is misleading since it's always centering no
matter where we hit", and "black marks on hit, bullet marks are a must". Since protocol
v13 the zone says **where** a blow landed (`FromZone::Hit.at`: the point of the hull a bolt
or a blade met, the body's centre for an area or a pulse), and the gold number of 13.8 and
a spark are drawn there, not over the head: a headshot shows at the head, a shot in the
leg at the leg. The own hurts stay where they were (the frame's red edge, the number from
the own health). A **bullet's mark**: a bolt at 10,000 u/s or more that meets the world
leaves a dark disc of 3.5 units on the surface, 0.6 off it, for twenty seconds, the last
four fading; 160 at most. Nothing marks a body yet: blood is the body's look (Phase 17).
The effects table of 13 gains two rows by this.


### 13.13 The others' numbers (2026-10-21, the director fought in the arena and the dungeon)

"We need to see other players' damages and heals; right now, when fighting in the arena or
the dungeon, I see numbers for the damage I deal myself, nothing for what others deal.
Theirs should be smaller, less noticeable numbers than ours."

The zone tells **everyone in the zone** each `Hit` and each `Healed`, with whose hand it was
(`attacker`, `source`; PROTOCOL.md 22, v32). The client sorts them by its own id:

| Whose | Shown as |
|---|---|
| the own hand's | as before: gold, the largest, where it landed; green `+n` the largest over the head; grey `blocked` |
| on the own body | the red `-n`, the frame's red edge and the body lit, on the drawn blow (since 2026-12-24, FEEL.md 3.5; the own health drew them until then); the green `+n` is the own health's |
| another's on another | `Blow::Seen`: the number alone in a pale gold at 0.7 alpha, 0.7 × the scale, where it landed, with the spark; a blow all blocked says nothing. `Blow::SeenHealed`: pale green `+n`, the same size, over the head |

A number a hit for everyone in the zone: an arena of ten bodies at some blows a second
each is some tens of small reliable messages a second a client, of no account beside the
snapshots. The spark of a stranger's hit, which was never seen (its health is not on the
wire), comes with the message now; since 2026-12-24 the stranger is lit by it too, and
every one of these is shown on the drawn blow, not as the message comes (FEEL.md 3.5).

### 13.14 The rite is played (2026-12-25, RITE-2)

Three seconds between the hub's answer and its banner (START.md 3.2), made of what there was:
no clip, no effect recipe and no sound is new. Since 2026-12-26 it is the row `rite` of the
scenes' table, played by the zone and drawn by the scenes' player (docs/SCENES.md 2.4, 5): the
times, the eye, the light and the name below are that row's numbers, taken from the client's
own act of main a45ea720 (`act.rs`, gone), and its films before and after are the proof.

| Seconds | What is seen |
|---|---|
| 0 to 0.22 | out of the dark: the card is gone, the eye has changed its place behind it, two bars come in (a tenth of the frame each) |
| 0 | he is on his mark, 112 units before the stone and turned to it; his party's witnesses and his squad stand in ranks beside him |
| 0.1 | he kneels (`anim::KNEEL`, said by the zone); nobody else does |
| 0.25 to 1.1 | the altar's fires rise to some 50 units in the colour of his first element (candle light without one); a light stands on the stone; 22 points of light, each on a thread in that colour, go over from it to his hands |
| 1.1 | the Signature by its name in the title's face, half as large again as a card's headline (90 px), alone, three quarters down; a flash in his hands and a disc on the floor; the chime |
| 2.5 | he gets up |
| 2.78 to 3 | into the dark, and back to the own eye with the HUD, the banner and the cell lit |

**The eye** is the first of eight places round the two that sees the man's head and the altar's top
past every wall with nobody before them: 58 degrees off straight behind him, 136 units out from
the point it looks at (45% of the way from him to the stone, 27 over the floor) and 62 over the
floor, drawn in to three quarters of that, the lens closing from 1.15 to 1.3. Where a place is
too narrow for all eight the rite is seen from his own eyes. First Person is
seen from outside for it: one sees the man one has bound. No ring lies at anybody's feet: the
rings are the HUD's. **The altar** is the prop nearest to
`gm_altar` whose model's name begins with `altar`; its fires are the `gm_flame`s within five
metres, and where the map has none (the dungeon's altar) the two candles on the cloth.

**A foe's plate** (13.4) has the red line of its frame and its ring (`tag_foe`, from
`scripts/dev/skin-gen.py`), since the same day: in the Arena friend and foe were told apart by the
blue line's absence alone (B-35).

**The kneel has a name** (2026-12-25, SIT-1): it is the stance `anim::KNEEL`, the pose every
sitting body had until that day (knees up, the hands before them), to the pixel. The owner found
it right here and not for resting (13.15). **The zone says it** (since 2026-12-26): the rite's row
poses the bound man with the stance `kneel`, so whoever looks on sees him kneel as he does
himself, and a scene that wants somebody on his knees names the stance. Whoever sits down at an
altar by himself rests (13.15), whichever way he is turned. (Until then no zone said it: the
client drew the kneel of whoever sat before an altar turned to its stone, within 25 degrees,
and of the own squad while the own act was played. That special case went with the act.)

### 13.15 A body at rest (2026-12-25, SIT-1)

The owner: "resting sit should look better, similar to pirate king online, the more relaxed pose,
1 foot forward, other bent, opposite arm resting on bent knee and the other arm behind the back,
like leaning on it". Built to the pose of that game's sitting men: **the left leg stretched ahead
on its heel, the right one bent with the knee up, the left hand lying on that knee, the right arm
out behind with its palm on the ground, the back leaning on it**, the head level. (Until then a
body sat with both knees up and its hands before them: now the kneel, 13.14.)

**The hands changed places on 2026-12-27** (the owner: "right hand should be leaned on behind back
and the left hand should be resting on right knee"); until then the left hand was the planted one
and the right one hung over its own knee. The legs are as they were, but for the right one: its foot
stands further ahead (0.38 of a leg, was 0.17) and its knee less out, and the chest is turned 24
degrees to the arm it leans on (was 14), the left shoulder coming forward. Without these the left
arm went through the chest on its way across: on the Brute 140 of the 167 vertices of the upper arm
by the elbow, now none.

- **It is solved, not posed** (`gm_model::rest`). `Fit` is measured once a model from its own
  joints and mesh: how far the skin stands off the joint at the seat, the sole, the heel, the palm
  and the knee (the hand is let down on it until the two skins meet). The pose then puts each of them on the floor and bends the limbs to reach
  (two-bone reaches), leaning the back until the arm just gets to the ground. On the eight bodies
  the four are within 0.2 units of it, by a test on the shipped meshes. A table of angles could do
  that for one body.
- **The floor it has** (`avatars::ground_under`): a trace under each of the four, kept while the
  body stays. On a slope or a step (to 16 units) the heel and the hand go to their own floor.
- **Down in 0.7 s, up in the 0.5 the mover takes.** The feet stay where they stood, the hand goes
  back for the ground, the seat comes down behind the heels, the one leg slides out; the same way
  up. The rest itself still begins after three seconds (SKILLS.md 2). So that others see it, the
  zone says `anim::RISE` for as long as a body gets up (PROTOCOL.md 56): until then it said `SIT`
  and the body stood up in one frame's fade when it was over.
- **It lives**: it breathes on the planted hand; now and then the head turns to something, stays
  on it and comes back, and the stretched foot rolls. Two slow waves of no common period, each
  body in its own time, so a squad that sat down together does not nod together.
- **What it held is on its back** while it is down (6.7), whatever the zone says of it: a gunman's
  gun is never sheathed and a fighter's blade not for ten seconds, and an axe in the hand on the
  knee stood across its bearer's face. A shield and a book go there too (2026-12-27; until then a
  shield stayed on the left arm and hid the body from that side). The own hands of First Person
  keep theirs.
- **It puts it there itself** (`Rest::put_away`, 2026-12-27; until then the thing was in the hand
  in one frame and on the back in the next). In the first half of the way down the hand takes it
  out before the shoulder, up past it and down behind (`stow::Way`), the arm bent to it all the
  way (`grip::hold_at`), lets go and comes down to the ground; a shield goes round the arm it hangs
  on. Getting up it is the same way back. Over every body of the bundle nothing goes through the
  trunk or the head on it.
- **The hands**: the planted one is flat on the ground (`HandShape::Open`), the one on the knee
  limp (`Relaxed`).
- **Cloth lies on the ground** (2026-12-27). A coat's tail and a cape hang stiff from the hips, for
  the rig has no bone for them, and went into the ground under a sitting body. What of a body on
  the ground hangs below it is laid along it, as far behind as it was below, in the characters'
  vertex shader (`CharacterDraw::ground`; `rest::Ground::lain` is the same on the processor).
- **It stays turned the way it sat down** (`app::facing`), whatever its player looks at: the camera
  goes round it, and he sees his own face. Until then a body on the ground swung round with the
  view. Up again, it turns to where he looks.
- **First Person** draws no body of one's own, sitting or standing; everybody else's is this one.

A clip row for the stance `sit` would go before all of this,
as before every procedural pose (MODELS.md 9.1). **A squad still gets up and goes round** a commander
who sits and turns his view (its places lie by the way he looks), and one of it may sit down as he
gets up. Both have a fix of a few lines in `companion.rs`, tried and taken out again the same day:
it changed the course of every raid from its first rest on (as many were cleared), which wants a
measure of its own.

*Rejected:* a table of angles for the eight bodies (it is right on one height of floor and one
length of arm, and every new body needs another); a clip (the planted hand would slide on a body
of other proportions, and the floor is not in it); a word on the wire for "this one performs the
rite" (whoever kneels is known by where he sits and what he faces); the weapon laid on the ground
beside the body (nobody's hand would put it there).

**Looking at it**: `gm-tools content pose sit --out F.png` draws the eight bodies on their own
meshes from four sides on a line that is the ground, and prints how far each part of them is over
it (`kneel` for 13.14's; `--moments 9` the way down; `--slope 15`; `--mirrored`; `--back
greatsword`; `--looks KEY,KEY`). In the game's renderer: `--crowd-state sit`, `sit-rise` (down for
three seconds, then up), `kneel` (CONTENT.md 9).

### 13.12 The font's character set (2026-10-08, the co-owner played in the browser)

The inventory read `kit ?3` and `kit ?3 of 5`. The game writes `kit ×3 of 5` (the item
rows of `gm-content`, the bag), but the faces were rasterised for printable ASCII and
Gaj's ten letters only, so the `×` was not in the atlas and the HUD drew its `?`. The
decision: the set is generic, not Croatian (2.3): ASCII, the Latin-1 Supplement's letters
and signs, Latin Extended-A whole, and the typographic marks, 308 characters in each face;
a character the font lacks is left out rather than baked as its box; and a test of the
tool holds both faces to that and to the `×`, the dashes, the quotes and an accented
letter of another tongue (`the_faces_hold_the_signs_the_game_writes_and_nothing_the_font_lacks`).
The atlases grew with the glyphs, 82,847 / 207,092 / 332,624 / 470,976 bytes at one to
four texels a dot, and `max_atlas_bytes` was 512 KiB (8 has the caps of today). The five-by-seven face
(CLIENT.md 3) is unchanged: it is what is drawn before the bundle loads, and keeps its `?`.

### 13.14 Effect recipes (2026-12-24, FEEL.md 4)

What an ability's beats draw is content: `assets/content/fx.toml` (CONTENT.md 3 and 5.1), read
by one reader for the check and for the client (`gm_model::fx`), carried in the bundle's
manifest (CONTENT.md 5.2), drawn by an interpreter over the shapes of 13.1 (`fx.rs`,
`fx/recipes.rs`). An ability's row names its recipe with `fx`; a row that names none is drawn
by `verb/<verb>`, the recipe of the verb that makes each beat (a blow's wind-up and strike the
melee arc's, a bolt's flight the projectile's, an area's the area's; a hit the first verb's of
what its striker last acted, the melee arc's where that is not known). Those recipes are what
13.2 drew before the table, to the bit: 13.2's effects are data and no special case in code.
(Since 2027-01-01 a blow is the exception: "The blows" below.)
A beat a recipe has no layers for draws nothing; `like` names the recipe whose beats it has
where it names none of its own (at most four, one after another).

**A recipe** is a key and a sub-table a beat; **a beat** is its layers, drawn in order (one
draw call, no sorting: what is drawn later lies over what was drawn before). The beats are the
sound's eighteen (SOUND.md 2.1: the same moment by the same name, so that a look and a sound of
one beat are made by one rule on one tick) and `stands`, an area on the floor while it is
there, which has a look and no sound. A wind-up, a recovery, a cast, a bolt's `travel`, a
`mark`, a guard `open` and `stands` last as long as what they dress: their layers are drawn
anew each frame from what is there, and their clock is the time the thing has lasted. The
others are moments: made on their tick, they stay for the beat's `lasts` (seconds, or seconds
and one of the row's times: a slash's `0.24 + sweep`), where they were made. A telegraph before
a strike needs no beat of its own: it is the floor's layers of `windup` or `cast`.

**A layer** is one shape, anchored, in one or two tones of an ink:

| Field | Means |
|---|---|
| `shape` | `sector` (a flat piece of ring: `arc`, `r`, `r0` or `width`, `sweep`, `taper`); `band` (standing on an arc: `arc`, `r`, `z` its foot and top, `sweep`, `taper`); `edges` (the two straight sides of the row's arc, on the floor: `r`, `width`); `wall` (standing on a circle: `r`, `height`); `glint` (a diamond facing the eye: `r`); `trail` (a bolt's streak back along its way, never longer than it has flown: `length`, `half`); `rays` (`n` streaks out from a point in the plane facing the eye: `r`, `half`, `from` or `length`, `turn`); for the kits (below): `tongue`, `ring`; and `particles` (`n` of them flying out of the anchor, each its own way and for its own life: the table below; since 2026-12-27); and `emblem` (a picture facing the eye, see-through, that flashes: `picture`, `r`, `out`, `ahead`, `height`, `flash`: "Will of Steel" below; since 2026-12-28); and `tint` (no triangles: the body is drawn in the ink; "Tiger Roar and Primal Rage" below); and `link` (jagged bolts from the striker to the struck: "The staff's five spells" below; since 2026-12-31); and `crescent` and `knife` ("The blades' skills" below; since 2026-12-31); and `ghost` (the body's outline: "The body's skills and the guards" below; since 2026-12-31); and `arrow` ("The shots" below; since 2027-01-01) |
| `at` | where it stands: `feet`, `chest`, `over` (66 units up), `eye` (46 up: where the zone measures an arc from), `spawn` (where its bolts begin) of the acting body, in the beats of a body, and on its pose `palm_l`, `palm_r`, `hands` (between the two palms) and a point of the table; `bolt` (a bolt's place, in `travel`); `impact` (where a bolt ended or an area lies: `stands`, `release`, `impact`, `impact_body`); `hit` (where a blow landed: `hit`, `caught`). A `release` is an area landing at its place or a bolt leaving a body: its layers may stand on either, and each is drawn by the moment that has it (the body's is made for an area that goes out from the body itself, since 2026-12-28: below, "An area let go by the body") |
| `off` | how far from its anchor it stands, in the body's frame: forward, left, up |
| `ink` | an ink's key, with `.C`, `.M`, `.E` for its tone (the main one without); two for the shape's two edges (a sector's inner and outer, a band's foot and top, a streak's tail and head). An ink may be chosen by what is drawn: `side` (whose it is: `side/own`, `side/ally`, `side/foe`), `intent` (an area that hurts or helps: `intent/harm`, `intent/help`), `aspect` (the colour a damage was drawn in before the identity: `aspect/<element>`, `aspect/steel` for a blow, `aspect/unknown` where the ability is not known), `element` (the identity's ink of the damage: its element's, its kind's for a blow) |
| `alpha` | how much it covers, 0 to 1; two for the two edges |
| `fade` | its strength over the beat, a term from 0 to 1: times both alphas |
| `for` | `own`, `ally`, `foe`: the sides it is drawn for; all without. (Whose a thing is, is the pattern of a rim, never a colour: FEEL.md 5; `side` is the inks of before that rule) |
| `lift` | how far over its anchor it lies, and how far over that (`[0.7, 0.1]`): floor shapes lie a hair over each other |
| `arc` | `row`: the row's own arc about the body's facing; `round`: all round. An area has an arc and a reach of its own too (2026-12-27): its cone's whole angle and length about the way the zone cast it (the area's own yaw on the wire), a disc's 360 degrees and radius; so `arc = "row"` and the unit `reach` are read in `stands`, `release` and `impact` as in a blow's beats, and nowhere else |
| `sweep` | the share of the arc covered, from its right edge to its left: a term from 0 to 1 |
| `taper` | along a swept arc, from its tail (0) to its leading edge (1): the alphas times `lo + hi · u²` |

**A term** is a size, a fade or a sweep, as the kits write one (SORCERESS-KIT.md 0.6):
`[C +] A [-> B] [lin|in|out] [over SPAN] [after SPAN] [loop RATE] [limit LO HI]`. `A` and `B`
are numbers, or `[k x] UNIT [least F]`: so many times one of the row's own numbers (`reach`,
`radius`, `speed`, and its times in seconds `windup`, `active`, `cast` and `sweep`, the active
time and a tenth of a second at least: a blade passes in no less), taken as no less than `F`
first. A recipe never repeats a row's shape, reach, arc, radius or element: it scales by them.
With `->` the value goes from `A` to `B` by the curve (`lin` evenly, `in` slow then fast, `out`
fast then slow) over the span, beginning `after`; a span is seconds or one of the row's times;
without `over` it is the beat's own time (a wind-up's ramps run over the wind-up, a cast's over
the cast, a moment's over its `lasts`); `loop` runs it round and round, so many times a second.
The arithmetic is fixed to the order of its operations (`gm_model::fx::Term::at`): `p` is the
curve of `((t − after) / over)` held to 0..1 (a span no shorter than 0.02 s), or the fraction
of `t · RATE`; the value is `A · (1 − p) + B · p`, a side that is 0 left out; then `C` is
added; then the whole is held within `limit`. An alpha at a vertex is `(taper · fade) · alpha`,
held to 0..1. That order is today's code's: the verbs' recipes are drawn to the bit of 13.2.

**What the two kits need** (SORCERESS-KIT.md 6 #2 to #4, SOLDIER-KIT.md 6 #1 and #3), each
triangles of the same kind in the same draw, each held by a test of its geometry
(`fx/recipes.rs`):

- `tongue`, a flame: one triangle facing the eye, its base `half` either side of its anchor in
  its first colour, its apex `height` up in its second, `lean` degrees out from its anchor,
  over a `dark` copy a quarter larger in its ink's edge tone (two triangles); `flicker` on its
  height is the kit's: a fifth either way, ten times a second, no two copies in step.
- `ring`: `n` streaks end to end at `r`, facing the eye, `skip` the pieces left out (a blunt
  hit's ring, a mark's broken ring).
- `step = 15` on a sector or a band: half the triangles of 7.5, for the circles of 64 units
  and more.
- a band made the blow's own: `sweeps = "left"` (from its left edge), a `z` that runs `along`
  the arc from the edge the sweep begins at (a blade's way that rises or falls), `tip` (it
  thins to a point over so many degrees at each end).
- copies: a glint or a tongue stands `n` times round its anchor, `out` units from it, in the
  plane facing the eye or on the floor (`round`), the first turned by `turn`, going round at
  `spin` turns a second.
- `flare`, a curve: up to the first value over the first quarter of the span, then on to the
  second (the kits write "12 -> 4 flare" without saying where it begins; this reading is from
  nothing).
- **anchors on the pose** (MODELS.md 9): `palm_l` and `palm_r` are the `prop_l` and `prop_r`
  pivots as posed; a **point** is a row of the table (`[[point]]`: a key, the hand, where it is
  in the space of what that hand holds, where it rests in the body's frame), so that a staff's
  head or a blade's tip is content beside the recipes that stand on it. The frame keeps each
  body's pose as it draws it (`Avatars::push`), and once the bodies are posed asks for the
  points of those whose beats stand on them (`Effects::posing`, `Avatars::points`) and draws
  those layers (`Effects::posed`): the glow is where the hand is in the frame that draws the
  hand. A body no pose is drawn for (the own one in the first person, one out of the models'
  reach) has its points at rest. A moment keeps the points it was made on. `hands`
  (2026-12-28) is the middle between the two palms as posed, at rest the middle of their two
  rests: where both hands hold one thing out, on whichever body holds it.
- **An area let go by the body** (2026-12-28; `AreaEffect::from_the_body`: its origin is the
  body's feet, its eyes or its weapon, as a cone's and a stomp's are, and not a point aimed
  at or a bolt's end). Its `release` is made twice, at the place and by the body that let it
  go (`Effects::released`), and each draws the layers that stand on it: so a breath can
  leave from `hands`, on the pose that body had in that frame, and stays where it left while
  the body moves on. The zone still measures the area from the feet, so a layer that starts
  ahead of them has its `reach` shortened by as much (`Place::afoot`): the far end of what
  is drawn is the far end of what hits, on the floor plan, whatever the body's arms. An area
  whose body the frame was not told is drawn from the hands at rest over where it lies.
- **At once** (2026-12-28). The own body's area of that kind is released on the frame its
  own prediction resolves the step (`App::own_areas`, `Effects::let_go`), where the drawn
  body stands and the way it faces, as its stance and its bolts are (13.1, point 3); until
  then it waited for the zone's area, 0.13 to 0.17 s after the wind-up ended on a local
  stage. The zone's area of it, when it comes, releases nothing again (it is known by the
  body and the ability; an early release nothing came for within a second is forgotten).
  A cast the zone stopped before that tick (a stagger: the script is gone at a reconcile
  with the zone not yet past the step) takes the early release away (`not_let_go`). An area
  with a delay, or one placed away from the body, waits for the zone as before.
- **A cast is drawn to its release** (2026-12-28): `cast` runs to the tick everything has
  left the body (`build::script_release`), not through a row's `recovery_ms`, in which the
  body holds its pose and gathers nothing. The cast's sound (`sound/sets.rs`) the same.

**Particles** (2026-12-27; `gm_model::fx::Layer::particle`, `fx/particles.rs`). The
director, of the first skill he took in hand: "Some real particles and animation, like 120
degree [cone] out of ice particles, going out defined range and dissapearing", and of what
lay there before: "the ground showing that circle, and pie chart, needs to be removed, any
skill that we take and finish, will end up with proper vfx instead of ground trigonometry".
So what is flung, flies and is gone is a shape of the recipes like the others, and the next
skill writes rows:

| Field | Means |
|---|---|
| `n` | how many, 1 to 96 a layer (`MAX_PARTICLES`); a beat that needs more writes another layer |
| `each` | `mote` (a diamond facing the eye, `r` across and `length` long, turning `spin` turns a second: a crystal, a spark, a flake; 12 vertices), `shard` (a thin diamond lying along its way, `length` long and `r` either side of its waist, the first colour at its tail and the second at its head, never longer than it is far out, so that it grows out of its anchor: 6 vertices), `puff` (a six-sided round of radius `r` facing the eye, the first colour in its middle and the second at its rim: mist, smoke, dust; 18 vertices), and since 2026-12-28 `spike` (stands in the ground: `r` either side at its foot, its tip `out` less `fall` up its way, one half in the shade, the first colour at the foot; 6 vertices) and `bolt` (a streak `length` long broken at its joints, with a fork, in another shape every 0.1 s: lightning; two layers of one `seed`, a wide and a thin, are one arc with an edge; 72 vertices) and `arrow` (`length` long, `r` either side: the shaft and its head in the first colour, two crossed vanes in the second; whose `out` runs down to 0 comes in to where its way begins and stands stuck as it fell; 21 vertices) And `vine` (2026-12-28): a stalk as long as `out` says, `r` either side at its foot and thinning to its end, that winds once round its way every `length` units at the distances `coil` gives, from its foot to where it has wound once, half of them the other way round, with four leaves in the second colour; 108 vertices |
| `arc` | `row`: its way lies inside the row's arc about the facing (a blow's, an area's cone); `round`: all round. Each particle has a part of the arc of its own and its lot's place inside it, so 5 fill it as evenly as 96, and those born one after another leave ways apart |
| `pitch` | `[least, most]` degrees its way rises over the level (since 2026-12-28 up to 135: past 90 it leans back over the anchor, so what stands on a disc leans in) |
| `base` | (2026-12-28) how far from the anchor, on the level, its way begins, by the moment it is born: `0 -> radius over 0.3` with `born = 0.3` is a ring that runs outward |
| `spread` | (2026-12-28) `disc`: they begin all over the round inside `base`, evenly, the middle first; `rim` (without it): at `base` itself |
| `born` | they are born one after another over so long (seconds, or of the row's times: `0.7 x cast`); without it all at once |
| `life` | how long each lives; the layer's terms run over the particle's OWN life, not the beat's |
| `again` | `true`: born again every `born`, each round on other ways: a stream, for a beat that lasts (a wind-up, a cast, `stands`) |
| `sudden` | (2027-01-01) `true`, of a `stands`: gone at once when what it stood for is over, when all else thins or sinks over the `ends`: a warning |
| `after`, `every` | (2026-12-28) seconds before the first is born; and with `again` the seconds from one round to the next where that is more than `born`: a burst and a wait |
| `coil` | (2026-12-28) a `vine`'s two distances from its way: `[17, 9]` winds round a leg, `[0, 5]` waves |
| `sway` | (2026-12-29) `[degrees, times a second]`: how far its way swings to and fro about its foot |
| `toward` | (2026-12-28) `[from, to]` degrees left of the facing: the ways of all go there, wherever on the `base` each begins (rain on a slant, a volley) |
| `out` | how far along its way it is (`13 -> reach out over 0.3`: at the reach's end 0.3 s after it was born) |
| `fall` | how far it has sunk under its way (`0 -> 30 in`: it drops as it dies) |
| `r`, `length`, `fade`, `alpha`, `ink` | its size and strength over its life, and its two colours |
| `vary` | `[far, large, long]`: the shares by which each flies less far, is smaller and lives shorter than the layer says, by its lot; none flies farther than `out`, so what is seen never passes what hits |
| `seed` | what the lots are drawn by: the same seed is the same frame on every machine |

Nothing of a particle is kept from one frame to the next. Where it is at the beat's time
`t` is arithmetic on whole numbers mixed (`lot(seed, k, round, i)`, the `lowbias32`
finisher) and the layer's terms: it is born at `born · (k + lot) / n`, lives
`life · (1 − vary · lot)`, and its place is `anchor + way · out − up · fall`. So a frame can
be tested (the reader's test pins one particle to the bit, the client's the first shard of
a frame), a moment costs no memory, and the browser build draws it with the code the
desktop draws it with: the same triangles in the effects' one draw, no texture, no
instancing, no pipeline of its own (WebGL2 and WebGPU by construction; clippy holds both
lines; not looked at in a browser). A shard lies along where it was 0.03 s ago
(`PARTICLE_LAG`), so one that falls points down its way.

**Frost Breath's recipe** (2026-12-27, `chill_wave`; the first row with an `fx` of its own).
The cone is the row's: 70 degrees and 200 units ("if it's 70 even better": it stays the
row's 35 either side, not 120), and the recipe writes neither number: every layer of the
release has `arc = "row"` and an `out` in shares of `reach`, and the tests draw it for rows
of 40 and 110 degrees, 120 and 256 units.
- *wind-up* (`cast`, as long as the row's cast): 28 motes are drawn in from 32 units round
  the middle between the hands (`hands`) and a pale glint grows there, on any body. (Until
  2026-12-28 14 round each palm.)
- *release* (a moment of 0.75 s, by the body that breathes, from `hands` as its pose has
  them in that frame, about the way it was cast; until 2026-12-28 from the place, 40 units
  up and 13 forward, which was the Sorceress's): 96 shards and 24 long ones leave
  over 0.14 s and are at the cone's end 0.3 s after they were born, then gone in 0.12 s;
  behind them 96 puffs of pale mist over 36 of blue and a dense white core of 18, growing
  to 0.15 of the reach and thinning to nothing by 0.75 s; 40 crystals that turn and sink,
  and 14 that fall to the floor and melt. A glint where it leaves.
- *hit* (0.45 s on each body struck, by what its striker last acted): 14 shards burst from
  it, 6 puffs, a glint.
- nothing else: the recipe has no `stands` and no `impact`, so nothing lies on the floor at
  any beat, for any side. The inks are the identity's Water (`water`: main 70,145,250, core
  215,240,255, edge 20,50,140); nothing is red.

Looked at on the stage at 1920x1080 in Classic, from behind as the caster, from the side
and as the one struck through a second client (`/mnt/nvme/gm-build/campaign/shots/FB/fb-fx/final`),
and changed four times for what was seen: the shards of the first draft (16 units) were
specks from Classic's camera (now 34 and 56); the mist was forty blue hexagons one could
count (now three layers, pale over blue, each puff a seventh as strong); ways drawn by lot
alone left gaps and clumps with few particles (each now has its own part of the arc); and a
long shard's tail stood out of the caster's back at its birth (a shard now grows out of its
anchor).

**Flame Burst's recipe** (2026-12-28, `flame_burst`; the second row finished, built as the
breath is: `hands`, `arc = "row"`, `out` in shares of `reach`, no `stands`, no `impact`). What
makes it fire and not ice in another colour: it is hot at the hands and dark at its end, and
its layers rise (`fall` below nothing) where the ice sinks.
- *wind-up*: 10 puffs of flame grow between the hands and 24 embers are drawn in to them.
- *release* (0.85 s): from the back, 16 puffs of dark smoke, 36 of deep red, 52 of orange and
  28 of pale core, which end at 0.8, 0.84, 0.86 and 0.6 of the reach; 60 licks and 16 long
  ones, hot at the root and gone at the tip, at the cone's end 0.3 s after they were born; 48
  embers that rise 34 units and die. The flame is out by about 0.6 s, the smoke by 0.85 s.
- *hit* (0.5 s): 7 puffs, 10 licks, 8 embers, a glint.
- the inks are the identity's Fire (`fire`) and a dark `smoke`. 3,408 vertices of particles
  at most, under the breath's 3,432; its cost in time was not measured.
Looked at on the stage at 1920x1080 in Classic, 4 m to the right of a dummy
(`/mnt/nvme/gm-build/campaign/shots/FLAME`), and changed for what was seen: licks drawn as the
ice's shards are (clear tail, opaque head) read as orange blades, so their colours were turned
about; the red puffs faded to pink over the floor, so they are the ink's dark edge.

**The staff's four others** (2026-12-28, one package; rows `gust`, `static`, `briar_burst`,
`stomp`). Two are cones from `hands`; two lie where the area does (`impact`, by the row's
`radius`), so that they stay there when the caster walks on. No `stands`, nothing on the floor.
- *Gust* (0.6 s): wind is seen by what it carries. 94 long streaks, nearly clear, at the cone's
  end in 0.2 s; slivers turning as eddies; dust and 22 leaves tumbling. Nothing glows or sinks.
- *Static Shock* (0.5 s): 16 forked `bolt`s from the hands, violet under a thin core nearly
  white, struck three times in 0.3 s, each time in another shape; sparks at their ends.
  A crackle of 8 on each body struck.
- *Thorn Ring* (0.7 s): 168 `spike`s over the disc from the middle out, up in 0.15 s and sunk by
  0.7, green with dark tips; clods, a little dust, leaves.
- *Earth Pulse* (0.7 s; the key `stomp`): two fronts of dust, 0.14 s apart, run from the feet to
  the radius in 0.3 s; behind each a ring of stones heaves up and sinks; chunks hop.
Their releases have 2,556, 2,976, 2,424 and 3,432 vertices of particles at most; the cost in
time was not measured. Looked at on the stage at 1920x1080 in Classic
(`/mnt/nvme/gm-build/campaign/shots/FOUR`) and changed for what was seen: the wind's streaks
read as needles of ice until they were made fewer and clearer; the lightning as a net until its
arcs were fewer and thinner; the stones as ice until they were squat and dark.

**Will of Steel: the emblem** (2026-12-28; the director: "just like icon of armor or shield semi
translucent emerging from char, growing big and a flash or two"). `shape = "emblem"` is what
stands for an ability shown large over the body that used it: `picture` (`shield`; `tiger`
and `boot` below; `seal`, 2026-12-31), `r` half its height, `out` how far it stands from its anchor toward the eye, `height` how far
it has risen, `flash` the seconds at which it goes near white (four at most, each up in 0.03 s and
gone in 0.13), the first ink its field and the second its rim and boss. The effects have no
texture, so a picture is a flat mesh (`fx/emblem.rs`, 252 vertices), drawn to the outline of the
icon `ab_will_of_steel` and not from the icon's file. An eye nearer than twice `r` sees it thinner,
one within `r` not at all: in the first person the own shield covers nothing.
- The row `will_of_steel`: from 8 units high at the chest to 86 (a body and a half) in 0.6 s, the
  field 0.45 and the rim 0.65, flashes at 0.35 and 0.6 s, gone by 1 s; 16 pale motes rise round the
  body. Nothing on the floor.
- An ability that lands on its caster alone has a `release` since then (`Effects::on_himself`):
  layers on the body, which go with it as it walks. The own body's is made on the predicted tick;
  another's by the one tick of its cast, so a frame that samples none of that tick shows none.
  (Quickening has its own since 2026-12-29, below.)

**Three blows** (2026-12-28; the director: the slam "with the earth pulse like, just not ground,
more neutral blow, and make the epicenter around the point where weapon hits the ground"; Arrow
Rain "needs to shoot arrow into the air and like a second later rain of arrows hit the ground";
"scythe whirlwind needs some spinning scythe animation"). Nothing of them lies on the floor.
- *Ground Slam* (`slam`, 0.8 s): where the head lands, 44 units ahead of the feet, a white flash and
  a puff, then two rings of pale dust and pressed air out to the row's 56 in 0.25 s, 0.12 s apart;
  grey chips and sparks hop. The inks are `chalk` and `spark`: no element.
- *Arrow Rain* (`arrow_rain`): ten arrows go up from the bow as it lets go (layers at `palm_l`: a
  body that casts what is laid where it aims makes a `release` of its own at the end of its
  wind-up, `Effects::fighter`, and needs its row's `recovery_ms` for it). From the area's place, a
  second later, arrows fall over the whole round for the row's four seconds, 70 to 78 degrees
  steep and from the caster's side: 12 a second, and 16 more with each of the five ticks. Each
  stands stuck half a second. The recipe's times are written out, not the row's: a test of
  gm-content holds the two together.
- *Whirlwind* (`whirlwind`): a crescent of pale steel at the blade's height, 43 units up, that goes
  round with it (`turn = 194`: the clip holds the blade out ahead and the row's `spin` turns the
  body) and fades in 0.2 s; a fainter one of air from the blade's end out to the row's 96; sparks,
  a little dust. The row's active part went from 90 to 240 ms for it, the recovery from 450 to 300,
  and its hold on a contact from 40 ms to none: it stopped the turn behind its trail.
Seen on the stage at 1920x1080 on the Sorceress in the Classic style.

**Earthshaker and Entangle** (2026-12-28; the director: "similar to ground slam but with more swoosh,
VFX, jump swing hit ground and bigger impact radius"; "similar to thorn ring, just vines instead of
spikes"). Nothing of them lies on the floor.
- *The swath* (`shape = "swath"`, `at = "tip"`): the air a weapon's head has swept. The frame keeps
  where the pose had the body's `palm_r` and `tip` (the far end of what the right hand holds, by the
  weapon's own length: a third point beside the palms) for 0.6 s, and draws a sheet through those
  places by a smooth way: `life` how long a place stays, `from` where on the haft the sheet begins
  (0 the hand, 1 the head), `half` how wide its soft outer edge is. So it follows whatever the clip
  does with whatever is held, where Whirlwind's crescent is a fixed arc. It stands in the beats of a
  body whose pose is drawn; a body without one has none.
- *Earthshaker* (`earthshaker`, 1.2 s): two swaths behind the head from the crouch to the ground;
  where it lands, 44 units ahead of the feet, a white flash, a column of dust and stones, and three
  fronts out to the row's 200, all there by 0.4 s: chalk, then broken earth, then dust; chips hop over
  the disc; a small burst on each struck body. The own camera nods once, by the nod of a heavy blow
  (`JOLT_GIVEN`): an own area that is brought down before the body and knocks down gives it.
- *Entangle* (`entangle`, 1.45 s): 42 vines up all over the row's disc in 0.3 s, knee to waist high,
  winding and leaning in, soil and leaves thrown; sunk back after a second.
- *What holds a body* (`status/root`; the mechanism is told below): five vines round the legs, grown
  in 0.3 s, held for as long as the zone says the body is rooted, withered in 0.3 s. Whoever rooted
  it: Thorn Ring's second shows them too, and a root ended early ends them.

**The body's skills and the guards** (2026-12-31). Nothing of them lies on the floor.
- *Dash*: two pale outlines of the body stay where it set off and 74 units on, and fade in 0.45 s;
  a streak of dust runs along the way. *Leap*: a ring of dust puffs where it takes off, a wider one
  with chips where it lands. *Bull Rush* (`charge`, clip `bull_rush` over the sprint's legs): dust
  and streaks of speed behind the body, a heavy burst on whom it meets.
- *Mighty Strike* (`overhead`): the way of the weapon's tip as a broad bright ribbon, and Ground
  Slam's burst, smaller and pale, where it lands. *Kick*: a burst at the foot, dust, a streak of
  dust the way the struck one goes. *Shield Bash*: the shield's face lights and streaks run ahead.
- *Bellow* (clip `bellow`): three rings of pushed air at the height of the chest, 0.17 s apart, to
  the row's radius. **`status/taunt`**: `picture = "wrath"`, the emblem's sixth, an angry flame over
  the head as long as it lasts, whatever put it there.
- *Shield Wall*, *Block* and *Parry* draw nothing while they are held. `caught` is a blow the guard
  stopped, `hit` a bolt it stopped, `parried` a blow turned aside (with the row's arc for the
  answer's trail); a miss draws nothing. What a guard stopped is told by the hit's `absorbed`;
  another's parry by its answer landing within 0.35 s of the stance. Nothing new is on the wire.
- **What carries a body** (`fx/moves.rs`) has `release` where it sets off, `mark` while it is
  carried, `pulse` at each 74 units of its way and `ends` where it stops or lands. Another's Dash
  and Bull Rush are told apart by their speed: the wire names no skill for that stance.
- **`shape = "ghost"`** (`fx/ghost.rs`): the outline of the body as it stood when its beat was made,
  the inside in the first ink and the edge in the second.

**Quickening, Briar Patch and Healing Spring** (2026-12-29; the director: "quickening we can do
just those shoes with wings icon, similar will of steel, Briar patch and healing spring also need
improvements, similar to the entangle"). Nothing of them lies on the floor.
- *Quickening* (`haste`, 1 s): `picture = "boot"`, the emblem's third, after the icon `ab_haste`: a
  pale gold boot with a white wing and three streaks behind its heel, out of the chest as the
  shield, at its times and flashes; pale streaks and motes rise round the feet.
- *Briar Patch* (`briar`): 46 thorny canes over the row's disc in 0.3 s, knee height, browner and
  darker than Entangle's vines, few leaves, and short thorns between them; they sway as long as the
  patch lies. At each pulse thorns flick up and leaves hop; a foe it hurts has a green-brown burst
  at the legs; in 0.4 s after it all has sunk. 5,514 vertices in its fullest frame, more than a
  breath's 3,600: it is a thicket that stands and not a moment (chosen, not measured on a slow
  machine).
- *Healing Spring* (`sanctuary`): water that wells up in the middle to the knee, round drops and
  no shards (which read as ice), a thin mist over the disc, motes over it and along its edge; at
  each pulse a ripple of drops runs out to the edge; gone in 0.4 s.
- **An area that lies a while** has beats of its own: `stands` as before, whose particles may live
  as long as it does (`life = 30`, the most there is, means that; `sway = [degrees, times a second]`
  swings them about their foot), a `pulse` at each of the row's pulses after the first (the first is
  its `release`), counted from when it was first seen, and an `ends`, for whose `lasts` what stood is
  drawn on, thinner and, what grows out of the ground, sinking. The times are the row's
  and the zone's; the recipe writes none twice. An area keeps the recipe it was first seen with:
  another's is known by what its caster last acted, so one who comes later may see another's.
- **`status/regen`**: a few green motes up the body as long as it mends, whatever mends it;
  **`status/cleanse`** (its beat `caught`): a white glint on a body of the caster's side that lost a
  bane at a pulse of an area that cleanses (Purify's too). A bane that ran out by itself at that
  very moment shows it as well: the wire does not say why it went.
- **`each = "briar"`**: a vine's stalk with seven thorns and three leaves (87 vertices).

**The staff's five spells and what they leave** (2026-12-31). Nothing of them lies on the floor.
- *Fireball* (`fireball`): flames run together to a ball over the staff's head for the cast; the
  ball flies with a tail of flames, embers and a thin smoke; it bursts in flames thrown out through
  the whole of the row's radius, embers that fall and one smoke that rises.
- *Frost Nova* (`frost_nova`): the staff is struck down and crystals of ice shoot up round the body,
  the ring running out to the row's radius in 0.3 s, over a low cold mist; they stand about a second
  and shatter from the inside out.
- *Thunderclap* (`thunderclap`): the staff goes up, a bolt comes down out of the sky on its head, the
  body flashes white, and an arc leaps from the caster's chest to each foe struck; with nobody near
  it is the bolt and a short crown of arcs.
- *Harden* (`fortify`): slabs of rock rise round the body, close in on it and crumble to dust.
- *Blink* (`blink`): the body comes apart in pale violet motes where it left, a thin streak runs
  along its way, and motes rush together where it stands now. Both ends are its `release`: the
  layers at `impact` are where it left (`reach` is how far it went), the body's go with the body.
  The jump of the body as drawn tells it (`fx/blink.rs`), once its ability is known.
- *What they leave*, whoever laid it: `status/burn` (a few small flames and a rare ember),
  `status/chill` (ice about the feet, a pale rime, a slow falling sparkle), `status/fortify` (a
  little stone dust and a chip now and then). `status/shock` lasts one tick, too short for a
  `mark`: its twitch of sparks is its `ends`.
- **New in the table**: `each = "crystal"` (a faceted prism with a point, grown out of where its way
  begins; 33 vertices) and `each = "slab"` (a rough block; 18), both lit by their faces and drawn
  far to near; and `shape = "link"` (`n` jagged bolts from the chest of whoever struck to what was
  struck: `half`, `seed`; in the beats that have a striker).

**Healing and support: Mend, Purify, Dispel, Seal of Silence** (2026-12-31; the director: "any skill
that we take and finish, will end up with proper vfx instead of ground trigonometry", "Some real
particles and animation"). Nothing of them lies on the floor.
- *Mend* (`mend`): green-gold grains gather in the lifted hand; a soft orb with a tail leaves it, goes
  over to the friend on an arc at 800 u/s shedding grains, and bursts on him into grains that rise
  over his head. Kept, the light goes up out of the hand and comes down over the caster (`release`).
  Where it goes is VOCABULARY.md 5.2, "A gift".
- *Purify* (`purify`): drops are drawn up round the feet; a ring of water stands up to the waist in
  0.2 s, white at its top, tips over and runs out as drops to the row's radius, gone in 0.9 s. A
  deeper blue than the spring's, round drops: shards read as Frost Nova's ice (seen on the second film).
- *Dispel* (`dispel`): a violet-white bolt with a short tail, a flash on whom it meets; then each boon
  it took breaks off him as gold shards (`caught`, one burst a boon, four at most, each turned
  from the last), or, with none to take, a dull grey puff (`impact_body`).
- *Seal of Silence* (`seal_of_silence`): `picture = "seal"`, the emblem's fourth (`fx/seal.rs`): a pale
  violet round of wax with a mouth sewn shut. It stands over the spot, 84 u high, drops in 0.2 s
  and breaks 0.36 s after the strike into its pieces and a ring of motes that runs out to the row's radius
  and falls.
- **`status/silence`**: the seal, 21 u high, over the head of whoever is silenced, whatever
  silenced him, from the moment the large one breaks to the end of the status; then it breaks too.
- **What comes to a body by a bolt that is no blow** (`fx/gift.rs`). The zone sends no word of a hit
  for either bolt. So the body nearest where the bolt ended (84 u) shows its beat, which goes with it;
  what a body lost is read from its own statuses, up to 0.3 s before the bolt ended or 0.6 s after;
  and another's gift that no bolt followed within 0.12 s of its cast was his own. A boon that runs out by
  itself in that time breaks as if it had been taken.

**The blades' skills** (2026-12-31, one package; rows `illusion_slash`, `break_armor`, `pommel`,
`shadow_slash`, `vanish`, `slip`, `throwing_knife`). Each names a recipe of its own key, in one
block at the end of `fx.toml`. Nothing of them lies on the floor; no wedge, no rim.
- *Illusion Slash*: the blade's own swath, and out of it a pale crescent 84 units wide that flies,
  a violet, fainter one a little behind it (its illusion); each it passes gets a slash of light and
  sparks.
- *Break Armor*: a light gathers on the point in the turn, the white swath goes round, and before
  whom it lands on a steel shield stands out, flashes at 0.16 s, cracks and flies to pieces.
- *Pommel Strike*: a blunt white knock with chalk at the head of whom it hits, and four stars that
  go round over it for 0.75 s.
- *Shadow Slash*: violet and black motes run into the crouched body, the cut leaves a black
  crescent with a violet edge that hangs 0.5 s, black shards and smoke burst out of whom it hits.
- *Stealth* (`vanish`): a dark smoke out of the ground swallows the body and stands 1.2 s where it
  was thrown. *Fade* (`slip`): the same, a third of it and half as long, drawn out to his left; the
  step is the smoke's alone.
- *Throwing Knife*: a knife end over end with a short glint behind it; it stands in whom it hits
  for a second, the way it came, and goes with him; one that ends in a wall is a knife there too.
- **`shape = "crescent"`** (`fx/blade.rs`): a thin moon bulging the way its anchor goes: `r` half
  its span, `half` its thickness, `length` how far behind its anchor, `turn` its roll about its
  way, `lean` how far its bulge tips out of it, `sweep` the share there is from its right horn.
- **`shape = "knife"`**: `length`, `half`, `spin` turns a second; without `spin` it is stuck.
- **`apart`** of an emblem's shield: 0 whole, 0.1 cracked, 1 flown.
- **`thin`** of a `tint`: how much of the player's own body is left out, a sieve one sees through;
  nobody else's body is ever thinned by it.
- **`status/expose`**: a small cracked shield in rust over the bearer's name (over the head on
  oneself, who has no name there), whoever laid it; it falls to pieces as the status ends.
  **`status/stealth`**: on himself alone, a pale figure one sees through and a thin smoke; to
  others nothing at all, and a brief shimmer as it breaks, for whoever has the body in sight then.
  Who may see a hidden body is the zone's to say, as before (MATRIX.md); inside that distance
  it is drawn as any other.
- **The way a hit came** is known to its recipe (from the striker, level). A row that lands on its caster alone may leave layers where it was let go
  (`at = "impact"` in its `release`).
At most 1,800 vertices (Stealth's smoke), by the test `no_blade_s_effect_is_over_the_line`.

**The plain bolts of air, lightning, grass and of no element** (2027-01-01; rows `shadow_dart`,
`spark`, `thorn`, `wand`, the empty hand's `air_blow`, `electric_blow`, `grass_blow`, `force_blow`, and
the venomer's `venom_thorn`). Each is a thing seen flying, by its own outline, and quick: nothing of
one is in the air half a second after it struck. The empty hand's are the same at six tenths, out of
the right palm.
- *Shadow Dart*: a long dark needle with a pale edge, a thin violet line of moved air behind it for
  0.1 s; on what it strikes a ring of dark motes closes and splinters fall inward on a pale flash, where
  every other bolt bursts outward.
- *Spark*: no thing but a line, a jagged one from where it was let go to where it is, bent anew every
  0.045 s and gone 0.1 s after it struck; it forks on in three behind whom it hits.
- *Thorn*: a green thorn, point first, that sheds two leaves; it goes to splinters.
- *Wand*: a pale mote with a short tail and a soft pop, the least of all.
- *Venom Thorn*: the thorn in a sick yellow under a violet smoke, dripping; it splashes.
- **`each = "thorn"`** (`fx/thorn.rs`, 54 vertices): a rose's thorn, round at its foot and bent to a point, one
  side in the shade; `length` is how far its point is bent up, `spin` rolls it about its way.
- **`impact` of a plain bolt** (`fx/broken.rs`): a row whose recipe names one draws it where its bolt met
  a wall or the ground, in place of the common dust: the own bolt's where its drawn flight ended,
  another's where it was last seen, unless a body was in its way (that body's `hit` shows it). Its
  frame looks back the way the bolt came, so `toward = [-80, 80]` is off the wall. A bolt that lays an
  area is as before (the area makes the `impact`), and so is a bullet.
- **`link` in a `travel`** (`fx/arc.rs`): `n` jagged lines from where the bolt was let go to where it is;
  `stays` as a trail's. Nearer to the eye than 170 units it is drawn thinner and less bent by as much. The own
  one's foot goes with the far end of what the right hand holds (the empty hand's: the palm); another's, and the
  own in First Person, stands where the bolt was let go.

**Deadeye, Venom Bolt, Venom Cloud, War Standard, Tail Wind, Sweep** (2026-12-31). Nothing of
them lies on the floor.
- *Deadeye* (`deadeye`): while the aim is held a gold point at the bolt's tip draws light in and
  throws a cross; then a straight tracer from the weapon to what it hits, which hangs in the air a
  quarter of a second, and a white spark with splinters of steel.
- *Venom Bolt* (`venom_bolt`): green gathers at the tip; the bolt trails green smoke and drops that
  fall all along its way after it has struck; a green splash.
- *Venom Cloud* (`poison_cloud`): an arrow with a green tail is shot in a low bow to where the cloud
  will lie and lands with the area's first pulse. The cloud stands over the row's disc: violet low,
  green over it, paler along the rim; it turns, sways, swells at each pulse, and is gone in 0.4 s.
- *War Standard* (`war_standard`): the spear's butt is driven in (clip `plant_spear`); the icon's
  banner (`picture = "banner"`, the emblem's fifth, `fx/banner.rs`) rises over the body and flashes twice; a wave of pale
  gold runs out to the radius at the height of the waist.
- *Tail Wind* (`tail_wind`): streaks wind up round the body, then break outward to the radius.
- *Sweep* (`staff_sweep`; clip `low_sweep`): the staff's end draws a swath low through the arc; dust.
- **`status/bleed`** (dark drops now and then), **`status/slow`** (a grey-blue drag round the shins),
  **`status/haste`** (wind round the ankles), on whoever bears them. A status's recipe may have a
  `hit`: a pulse of that harm on a body draws it, where Bleed, Burn or Venom alone can have made the
  pulse, else (two of them on one body, or one without a `hit`) the plain spark; never the `hit` of
  what laid the harm (`Effects::hit_by_pulse`), which until then each pulse drew again.
- **What a bolt leaves in the air** (`fx/wake.rs`; `travel` only): a particle layer with
  `behind = true` is born where the bolt was at that moment and lives on there when the bolt has
  ended; a `trail` with `stays = SECONDS` fades where it was drawn last.
  A trail nearer the eye than 120 units is narrower by the square of the share, a hair beside the
  eye (`FxMesh::trail_line`, in flight and as it stays; a bullet's line was so before). A thorn
  thrown from beside the eye at whom it looks at lay across a third of the view as a pale green
  fan for four frames: the join's film of two venomers. By the test
  `a_trail_is_narrow_near_the_eye`.
- **What carries an area**: a row with an area where its caster aims and a `delay_ms`, whose recipe
  has a `travel`, is shot there: it flies from the hands to the place in those `delay_ms`, the own one
  from the frame of its own prediction, and `release` and `stands` begin as it lands. An `arrow` of
  a `travel` with `out = 0` lies along its flight.
- **`swirl`** (degrees over a particle's life, up to 1,440 either way): its place turns about its
  anchor as it goes. **`each = "wisp"`**: a ribbon along the way it came in the last 0.16 s, thin at
  its tail (36 vertices): wind.

**The blows** (2027-01-01; rows `sword`, `sword_2`, `sword_3`, `thrust`, and every blow whose row
names no recipe, a creature's too). Nothing of them lies on the floor and nothing is drawn at the
wind-up: the body's clip is the wind-up. The wedge, its lit strike and the arc at the chest (13.2)
are gone.
- **By its kind.** A blow without a recipe of its own is drawn by `blow/<kind>`, the kind of its
  row's first blow (`Book::common`): `blow/slash`, `blow/pierce`, `blow/blunt`; one of an element,
  and one of a row the client does not know, falls dully (`verb/melee_arc` is `like = "blow/blunt"`).
  A word of harm nobody's blow is known for (a pulse) is the plain spark, as before.
- *Slash*: a crescent behind the blade for 0.15 s, white where the blade is, steel behind it, dark
  at its point; on whom it meets a thin bright cut along the blade's way, shards on that way, a flash
  the size of a hand. *Pierce*: a narrow leaf of light along the blade, sharp at its point; a hard
  star where it went in and shards out of the far side. *Blunt*: pushed air, broad and pale; a dull
  burst, dust and a few chunks that do not fly far.
- *The sword's three*: the slash as it is; the back cut, broader and its cut longer; the last stays
  longer, broader and hotter, a cut half as long again, twice the shards, sparks, a white flash.
  *Thrust*: the pierce as it is.
- **An empty hand** has no head for a `swath` to follow: a layer with `hand = "bare"` is drawn then
  and only then, in the air before the body, and the swath is not.
- **`shape = "cut"`** (`fx/cut.rs`; `hit` only): a line lying across whom a blow met, along the way
  the blade went as the eye saw it (`swath::way_of_the_blade`: the fastest of it in the last 0.22 s),
  two tones, 12 vertices; `turn` its own angle about the eye instead. Particles with `way = "blade"`
  fly that way. (A hit the zone names the blow of, `Effects::hit_by`, looks two frames farther
  back: the word comes a round trip after the strike, and at 8 frames a second the blade's way
  was no longer within 0.22 s and the cut lay level; the join of 2027-01-01, by the test
  `a_hit_is_of_the_blow_the_zone_names_and_keeps_its_blade_s_way`. Each pace is taken over a
  thirtieth of a second at least: at eighty frames a second the pose jumps in one frame where a
  strike's clip begins, faster than the sweep after it, and `sword_2`'s cut stood upright on the
  struck in the join's first films; by the test `a_swath_lies_behind_the_head`.)
- **A `swath`'s**: `lead` (seconds before the strike its tail begins, as far back as the weapon went
  the same way), `narrows` (its inner side draws up to the head as it ages), `cools` (the share of
  its life in which its head colour goes from white to the main tone, then to the edge), `pointed` (it
  grows from a point at the head).
- **Near the eye** a blow's hit is drawn smaller and before the body it is on (`Book::near`: whole
  from 150 units on), and in the first person the swath goes along the weapon in view, thinner and
  fainter (`Effects::in_view`).
- **The long and heavy blades** (2027-01-01; rows `katana`, `claymore`, `greatsword`, `scythe`, `axe`,
  `greataxe`): one family with the sword, told apart by weight. *Katana*: a hair of light, gone
  first, and the longest thin cut. *Claymore*: a broad ribbon, a deep cut, dust low about the shins of
  whom it meets. *Greatsword*: broader, white the longest, a flash, splinters and sparks. *Scythe*: one
  long thin crescent off the blade's point. *Axe* and *greataxe*: a short thick ribbon off the bit
  alone, and a chop: a short deep cut, a dull burst and chunks under it.
- **A blade that is not at the end of its haft**: a `swath` stands `at` any `[[point]]` of what the
  right hand holds, and `root` names the point its inner side is swept from in place of the palm
  (an axe's toe and heel). The frame keeps the way of each such pair (`Effects::swung`,
  `Book::sweepers`), in the first person too.
- **`slim`** (a `swath`'s): the most it is broad across its way, as the eye sees it (its band's two
  halves and what of its depth lies across), of how far its head has come from its tail across the
  line of sight; its depth is never more than that share either. Without it a blade just begun to
  move shows its whole length lit, a white sheet. (Since the join of 2027-01-01 the way is measured
  as the eye sees it and the band counts: `sword_3` from behind goes away from the eye before it
  comes across, and by the way gone in the world it was a white fan beside the dummy's head for two
  frames, then a flat pale sheet. A blade that goes straight from the eye is a slim streak.) **`keen`**:
  the share of its depth beside the head that carries the head's light; further in is a thin sheet.
  `sword_3` has both since, and `blow/slash` and `sword_2` have `slim = 0.4` since the join (on
  film the slash lost a broad bright start at the hilt and the backhand its white flag).
At most 800 vertices a blow, its hit too, at 60, 120 and 144 frames a second, and each half gone
within 0.35 s, by the test `a_blow_lies_on_no_floor_and_is_soon_gone`. And of the whole table
(the join of 2027-01-01): no recipe of any row draws a flat shape at the feet or at a place under
the height of a hand (`sector`, `edges`, `wall` or `band` with `at = "feet"` or `"impact"` and a
`lift` under 4), by the test `no_recipe_draws_on_the_floor` of gm-tools on the built bundle.
Whirlwind's ring turns at the height of the blade and Parry's at the chest; nothing else is left.

**The short blades, the spear and the fists** (2027-01-01; rows `dagger`, `dagger_2`, `dagger_3`,
`knife`, `knife_hands`, `spear`, `fists`, `fists_2`): like their kind's (above), small and quick.
- *The dagger*: the first, and the knives, a crescent and a cut about two thirds of the sword's,
  gone sooner; the second, a stab, a short leaf of light and a small star; the third, on a clip of
  its own (`rise_stab`, MODELS.md 9.1), a leaf of light straight up the blade's way, one tall cut,
  and shards, dust and chips that go up from under whom it met as they are thrown.
- *The spear*: a thin leaf at its point and one thin line on from it, along the way the body faces, to
  the reach of its row; a longer flat star and shards that go straight on, half as far again as a
  sword's thrust.
- *The fists*: no trail. A little pushed air off the knuckles (the right hand's, in both clips: the
  cross and the hook; the hook's goes across with it) and a small hammer's thud, with little dust. They
  need no `hand = "bare"`: a gun build strikes them with the hand that holds the gun. In the first
  person, where no fist is drawn, those sparks are as much smaller as the hit is (`Effects::posed`).

**The blunt weapons' blows** (2027-01-01; rows `staff`, `mace`, `hammer`, `hammer_sweep`,
`warhammer`, and the creatures' `maul` and `drill`): each `like = "blow/blunt"`, each with its own
beats, in the air.
- *Staff*: the lightest: a thin pale trail, a small thud. *Mace*: a short trail, a hard round burst
  and five four-pointed stars over whom it staggers. *Hammer*: a broad dull trail, a heavy burst,
  four chunks, dust kicked out about the feet. *Hammer Sweep*: a long ribbon through the whole
  sweep, a small thud on each body it meets, thrown the way the head went. *Warhammer*: the heaviest
  of the basic blows, Ground Slam's burst made small and grey, with chunks and dust.
- *Maul* and *Drill* tell at the wind-up: a glow in the ink of a foe's harm (`intent/harm`) grows at
  the weapon's head and motes are drawn to it, for the whole wind-up; the drill's has a gleam too,
  so that it teaches. Then the blow.
- **A swath's `swells`**: the units of the head's way from where it begins over which it grows from a
  point to its whole breadth. A broad trail else begins with a square end.
- A four-pointed star is two layers of `mote` with one seed, `r` and `length` the other way about.

**The bolts of fire, water and ground** (2027-01-01; rows `firebolt`, `ice_shard`, `stone_throw`,
the empty hand's `fire_blow`, `water_blow`, `ground_blow`, and a creature's `hurled_stone`). Nothing
of them lies on the floor; each bursts in half a second on a body (`hit`) and on a wall or the
ground (`impact`).
- *Firebolt*: embers and tongues run to the staff's head; a ball of fire with a tail of flames and
  sparks; a puff of flame that flies on the way the bolt came.
- *Ice Shard*: needles of ice run together; one faceted shard, point first, in a cold mist;
  splinters that fall.
- *Stone Throw*: gravel and dust gather to a stone that tumbles as it flies and breaks into chips,
  lumps and pale dust.
- *The blows*: the same three, about 0.6 of the size, out of the open palm.
- *Hurled Stone*: for its 0.7 s dust and pebbles rise over the creature's head, above its name,
  and grow into a rock half a body wide: the warning. It comes down to the hand as it is let go,
  flies slowly with dust behind it, and bursts wide.
- **New in the table**: `each = "rock"` (a lump of twenty flat faces, its corners broken off by its
  seed; at most 42 vertices) and `each = "chip"` (a small one of eight faces; 12): both tumble the
  way they fly by `spin`, are lit by their faces and drawn far to near (`fx/rock.rs`).
- **`clear = 50`** (units; of particles): none of the layer is drawn so near the eye, and at half
  as far again it is whole: in First Person a spark the own bolt left a hand before the eye was as
  large as the staff's head.
- **Whose look another's bolt, an area and a blow have**: the zone says which ability made
  each (PROTOCOL.md 68), whatever its owner does by then (`fx/owned.rs`, `Effects::hit_by`).
At most 1,284 vertices at once (Hurled Stone on a wall), by the test
`the_bolts_of_fire_water_and_ground_are_light_and_soon_gone`.

**The shots: Bow, Volley, Crossbow, Musket, Carbine, Pistol** (2027-01-01). Nothing of them lies on
the floor; no streak, no halo.
- *Bow* (`bow`): slivers of air snap off the string; an arrow with a steel head and three pale vanes
  lies along its way as it rises and drops, a short thin line of air behind it. It stands in whom it
  hits for most of a second and goes with him; in a wall or the ground it quivers 1.5 s, then fades.
- *Volley* (`volley`): three such, a little shorter, half the air behind each. They are drawn 8 units
  apart from the first frame (`Effects::lane`): the zone's own fan is 2 degrees wide, and they lay on
  each other. Where each flies and lands is the zone's.
- *Crossbow* (`crossbow`): a short thick bolt with rust-red vanes, a hard thin line behind it, a kick
  of slivers forward at the bow, a harder spark and a knock of dust where it hits.
- *Musket* (`musket`): a star and a tongue of flame with sparks at the muzzle, gone in 0.1 s; the
  smoke rolls forward and hangs, thinning for 1.2 s; a pale hair of a line for 0.1 s; a spark and
  dust where the ball ends. *Carbine*: six tenths of it, its smoke gone in 0.6 s. *Pistol*: a small
  star, a wisp, next to no line.
- **A bolt's `release`** (`fx/shot.rs`): the moment a body lets it go, at `tip` or a palm, in that
  frame's pose, staying there in the air; its forward is the shot's way, up and down with it.
- **In the First Person** it is at the weapon in the view: 0.55 of the size, its flash on the muzzle
  for the 0.1 s of the kick, its smoke turned 17 degrees outward, and nothing within 1.4 degrees of
  the line of the look (half of it at 3). With the scope up none of it is drawn.
- **`shape = "arrow"`** (`fx/arrow.rs`, 36 vertices): `length` from nock to point, `half` the
  shaft's half width, `width` how far its vanes stand out, `sway` [degrees, times a second] its
  quiver when stuck. In a body its point stands at the skin and not at the hull (`to_the_body`).
- **A ball's `impact`** is drawn where the zone says it met the world (`FromZone::Impact`, which
  names no ability: the last gun seen to shoot draws it). Another's ball is over before a frame has
  it: its line is drawn from the hands to where it ended, as its blow or that word comes.
- **Another's shot is read from what the zone told between two frames** (`shots_between`): it is an
  act of one tick, and at 30 frames a second half of them fell between two. Whose its blow is the
  zone says (`FromZone::Hit`).
- **A ball's spark** is on the body's skin and not at its hull, and smaller within 220 units of the
  eye (to 0.3): one shot at arm's length filled the view.
At most 594 vertices (the musket's flash and smoke); a bolt with its end at most 312, by the test
`no_shot_is_over_the_line`.

**Quake, Tremor and the common area; what the first half left weak** (2027-01-01). Nothing of them
lies on the floor; the place a player is choosing keeps its marker until he lets go.
- *Quake* and *Tremor* (`quake`; `tremor` is `like` it: the radius and the wait are the row's).
  The warning is their `stands`: a curtain of dust and sparks in the colour of harm all along the
  edge, there within 0.15 s and climbing to a man's chest by the end, chips of rock lifting under
  it, and a thinner haze with pebbles over the whole round. When the row's `delay_ms` is over it is
  gone in one frame and the ground bursts inside the same round (`ends`: Earth Pulse's rocks, stones
  thrown over a man's head, dust). The client strikes at the delay itself, when the harm is told: the
  zone's word that the area is gone comes about 0.25 s later and would have shown it late.
- *`verb/area_effect`* (an area whose row the client does not know: every row that lays one has
  its own look now): the same language, smaller: dust and sparks rising along the edge while it
  stands, thrown out to the row's radius at its `release` and its `impact`.
- *Venom Cloud* is a cloud to the chest and the head, of `billow`s; *Fireball*'s smoke the same.
  *Harden* breaks into `stone`s that turn in the air. *Throwing Knife* leaves a long glint behind it;
  *Kick* a burst at the foot, a wider one with chips on whom it meets, and rolling dust along the
  way he is driven. *Chill* puts a cold blue over the whole body and ice to its knees. *War
  Standard*'s banner stands 3 s. *Purify*'s wave stands to the chest and tips over from there. *Seal
  of Silence* forms over the caster, comes down on the spot and breaks 0.07 s after it is let go,
  with the numbers. *Dispel* has a wave of its own over whom it strips.
- *Leap* has a clip of its own (`leap`, MODELS.md): the client plays it from the leap's first tick in
  the air and a third of a second past the landing (`Effects::leaping`), for the picture alone.
- **New words**: `each = "stone"` (a chip turning over by `spin`, each side lit by the way it faces;
  18 vertices) and `each = "billow"` (a ball of smoke lit from above, its crown in the first colour
  and its foot in the second; 54); `delay`, the row's own wait, as a length of time in a term;
  `sudden = true` of a `stands`: gone at once when what it stood for is over. An area one of whose
  layers is `sudden` is a warning: its `ends` is made as its `delay` is over (`Effects::over`).

**Tiger Roar and Primal Rage** (2026-12-28; the director: "just need that tiger head emerge the
same way shield does for will of steel"; "some red color on caster, like caster is raging, fire
comes out of him, stance is something like just raising weapon straight up above the head").
Nothing of them lies on the floor.
- *Tiger Roar* (`tiger_roar`, 1 s): `picture = "tiger"`, the emblem's second (`fx/emblem.rs`, drawn
  as a flat mesh after the icon `ab_tiger_roar`): out of the chest at the 200 ms, up and `ahead` (a
  field of the emblem since then: units the way the body faces; `out` stays toward the eye), to 80
  units high in 0.45 s, flashes at 0.25 and 0.5, gone by 1 s. It turns its face to whoever looks, as
  the shield does, and whitens half as much in a flash: a head is known by what is dark in it. An
  area whose release has an emblem goes with the body that let it go. A ring of pressed air, 30
  units up, is at the row's radius in 0.3 s.
- **`caught`, an area's beat for whom its status lands on.** The roar does no damage, so no hit says
  whom it struck. A body near an area just let go that gets one of the statuses the area lays shows
  the recipe's `caught`, once (`Effects::caught`): here a small amber burst.
- *Primal Rage* (`primal_rage`): a few embers while the weapon goes up; at 300 ms, where the row's
  statuses land, a red flash, flames from the feet to over the head, embers thrown out (0.7 s).
  What is put on oneself after a wind-up is let go as the wind-up ends, for every body the same
  (`Effects::fighter`).
- **`status/<key>`: what a status looks like on whoever carries it** (`Effects::carries`). A recipe
  of that name is drawn by the zone's own word of the body's statuses (the mask every client
  has; no wire number moved), not by the cast: its `mark` while the status is there, its `ends`
  once as it goes. A key that names no status fails the build. The first is `status/fury`: thin
  flames and embers off the body for its 12 s (552 vertices at the most, for eight may rage at
  once) and a `tint`.
- **`shape = "tint"`** draws nothing: the body itself takes the ink, `alpha` and `fade` as much of
  it. A channel at a quarter of its light leaves the body's as it is, over it lights it, under it
  takes from it, and a lit channel is given a little of its own besides, for a black cloth times
  anything stays black (`CharacterDraw::glow`). What it holds in its hands keeps its colours.
- **`each = "flame"`**: a tongue along its way, broad near its foot, its heart in the first colour
  and its edge in the second (12 vertices). Shards of ice in the fire's ink read as icicles.
Seen on the stage at 1920x1080 on the Sorceress in the Classic style, from behind and from ahead,
with the greataxe and the axe.

What it costs: a frame of the release is 3,432 vertices at most (1,144 triangles; the
tests hold 3,600), a hit 204, the wind-up 360. Measured on 2026-12-27
with this package's release client (the reference iGPU by `WGPU_POWER_PREF=low`, headless,
the town at 1920×1080, 48 bodies, 1,200 frames a run, five rounds with the kinds in turn;
the medians of the rounds' differences from the calm crowd), on a machine four builders
were compiling on (a load of 10 to 20), where the gate's own fight read 3.3 ms against the
0.83 of the quiet day of 2026-12-25 (below): only the proportions are worth reading. All 48 bodies
breathing once in two seconds (18 breaths in the air at a time; 12,007 triangles a frame,
12,796 at most) cost 3.5 ms a frame, 2.0 of it the CPU's and 1.3 the GPU's; the same 48
areas as today's disc and ring (5,280 triangles) 1.2 ms; the gate's whole fight 3.3 ms
(17,617 triangles), and that fight with the breath as its area and its hit 5.5 ms (24,909
triangles). So one breath in the air is about 0.2 ms at that load, and a twentieth of a
millisecond by the quiet day's proportion (an estimate, not a measurement). Before the
frame's work was spared (a layer whose particles have all lived is passed over, a puff's
six corners from one sine, the place a moment ago for a shard alone) the same runs read 4.5
ms for the breath where the fight read 2.6. The gate's line (`[look] max_fx_draw_ms`) was
not run: its fight acts the verbs' recipes, which are drawn as before to the bit (the pins
hold), and the machine was not quiet; a fight whose areas are all this breath would stand
at about 1.4 ms of its 1.5 by the same proportion (an estimate).

What was not in it on 2026-12-27 and is since 2026-12-28 (the joined branch). The breath
left from a height written in the recipe: it leaves from between the hands of the body that
casts (`hands`, above). One's own cone was drawn when the zone's area arrived, 0.13 to 0.17
s after the wind-up: it is released on the predicted tick ("At once", above). The gathering
would have run on through a script made longer than its step: the row has such a script now
(`recovery_ms = 500`, the body held in the pose while the breath thins) and the cast is
drawn to its release. Looked at on the stage at 1920x1080 in Classic, 4 m to the right of a
dummy and facing forward (`/mnt/nvme/gm-build/campaign/shots/FB/fb-join`): the body turns
without a step, the staff comes out level in both hands with the frost gathering between
them, the cone leaves the hands 0.44 s after the press's frame, is at the dummy by 0.55 s
and gone by 1.05 s; the pose is held to 0.94 s and let go in 0.2 s. From a Brute's hands and
a Whelp's the same (bodies made Water for the capture only). As another client sees it, the
cone leaves the caster's hands in the frame the zone's area is first shown.

What is still not in it. The glint where the breath leaves is one pale rhombus about the
hands for 0.1 s, and reads as a flat shape from Classic's camera. The cone drawn is the
row's angle from the hands, so it lies inside the zone's cone from the feet by the hands'
distance (some 13 units a side at the far end with the arms out 19): what is seen hits, and
a body at the very edge of the zone's cone is hit a little outside what is seen. The early
release is the own body's only: another body's breath is drawn when the zone shows its
area, as its bolts are.

Not built, and what each waits for: the telegraphs' own shapes (teeth and dashes on a rim,
the straight sides as standing bands, a line and a lane on the floor, a cone's true
footprint, the aim's twin; the next package), a strip through a blade's last instants (it
asks the animator for the clip a moment ago: with the hold of a pose), marks on a body
(statuses), a mark left on the surface a bolt met (its facing is known for one's own bolt
alone), and of what is flung: particles that bounce or lie where they land (they would need
the floor under them), and ones lit or textured.

**The inks** are rows of the same table (`[[ink]]`): a key and three tones, `core`, `main` and
`edge` (IDENTITY: C the hottest point, M the main ink, E the dark edge), written in sRGB 0 to
255 and converted once to linear light before a vertex (the frame is an sRGB surface, so the
effects blend in linear light: written as they stood, the colours of 13.2 drew pale;
`gm_model::fx::linear`, by the arithmetic every machine agrees on, so that the manifest's
bytes are the same everywhere). `light = "linear"` says the numbers are what a vertex takes
already: the colours of 13.2 are written so (`side/*`, `intent/*`, `aspect/*`, `spark`), and
stay what they were until a kit's recipe names the identity's inks instead.

**How it is drawn** (`fx/recipes.rs`). The client reads the manifest's recipes once (`Book`),
with the reader the check read them with, leaves out a layer it cannot read (a newer table's
shape or field, an ink the manifest has not) and draws the rest; a client without a manifest
knows no recipe and draws no ability's beat, as it draws no prop (CONTENT.md 1.4). The frame
tells the effects what each body acts (`Effects::acting`: the pack's ability of its sample's
`acting`, the own kit's slot of its predicted script, with its cast's seconds) before it hands
the body over (`fighter`), so that a wind-up, a strike and a cast are drawn by that row's
recipe; a bolt and an area say whose they are (`By`, `area`'s `of`): the own kit's slot the
zone names, and for another body's **what its owner was last told to act, where that row names
a recipe of its own** (`Effects::bolt_of`, `acted`; the wire names no ability with a bolt or
an area, PROTOCOL.md 5, and the sound infers the same, SOUND.md 3). So everybody's bolts and
areas are drawn in their element where a recipe says so; a bolt of a row that names none is
the amber one of 13.2 at 3 units, as before, whoever shot it but oneself. The word of a hit is
drawn by the `hit` of what its striker last acted (`hit_of`). The interpreter (`Book::draw`)
is the code it replaced, operation for operation, with a term where a number stood. The
vertices keep their order: a lasting beat is drawn when the frame hands its thing over, as
before; the moments are drawn after them by what they stand on, a body's (the slashes), a
hit's (the sparks), a place's (the bursts), each in the order they were made. A lasting beat
of a body faces the eye of the frame before where a layer of it faces the eye at all (none of
the verbs' does): the frame's eye is told with `draw`, after the bodies.

**What holds it.** `fx/pin.rs`, committed before the effects were touched: for each effect of
13.2 (the wedge of each side and of every shape of blow, crouched and at a boss's size; the
slash through its life, one no frame drew, two at once; another body's bolt and one's own of
every kind of damage and size, from the hand, bent by the zone's word, ended on a body; areas
of every size of rim with their bursts; the spark; the light; the rings, the marks, the
shadows, a room's edge, the numbers) the vertices over its life at even and uneven frame
times, 854,502 in all, hashed by their bits on `main` 673404b5; the stage it asks through
follows the effects' interface and its fifteen cases did not move. The bench's own pin of an
online frame (13.6, `the_online_frame_draws_what_it_drew`) holds too. `gm_model::fx`'s test
evaluates every expression of 13.2 as the code had it and as a term, and compares the bits.
`a_row_that_names_a_recipe_is_drawn_by_it` (test content: a Sword and a Firebolt with recipes
of their own beside a Hammer with none): another body's blow and one's own, a cast from its
first frame, its bolt in fire's ink at the row's size by its owner's last cast, the word of
its hit, each drawn by its recipe and nothing of the verb's; the Hammer as before.

**The bench draws by the recipes** (13.6; review RA1, B2). The offline crowd's fight reads the
bundle's manifest and acts through the same entry points, so what `--crowd-fx` draws, and
what `[look] max_fx_draw_ms` prices, is what the interpreter draws: the verbs' recipes, the
same picture as before to the byte (13.6's captures, base and tip). A kind may name the
recipe it is drawn by, `--crowd-fx all,slash=KEY,bolt=KEY,area=KEY,hit=KEY` (`wedge` and
`slash` are one blow's): the crowd then acts that recipe's beats, and a kit's recipes are
priced by the gate's own pair. Without a manifest the fight draws its rings alone. The set of
kinds is sixteen bits wide and says so when it is outgrown (it was eight: an eighth kind
would have made `all` none in a release build).

Measured on 2026-12-25 (main c957f651 and the package's dddbc554; the reference iGPU by
`WGPU_POWER_PREF=low`, 48 bodies, the town at 1920×1080, 1,200 frames a run, the code before
and the recipes turn about in every round; the medians of the rounds' differences). At a load
of 4 to 7, six rounds: the effects cost 0.81 ms a frame drawn by the code before and 0.83 ms
by the recipes (0.80 and 0.81 by the frames' medians; 0.22 and 0.23 of it on the CPU), with
the same 17,647 triangles a frame (18,124 at most) and the same 1,482,365 bytes of vertices:
the same cost, within what the rounds differ by (0.6 to 1.1 ms). The gate read 0.827. With
the first two kits' drafts in a bundle of their own and all 48 acting them (not in the
repository): the Sorceress's staff, Fireball and its burst 0.79 ms (17,346 triangles); the
Soldier's downcut and heavy hit with her Firebolt and Seal of Silence 1.04 ms (16,818
triangles: fewer than today's and dearer, by what they cover: the Seal's walls stand 96
units high round its whole disc). The same five runs at a load of 34 to 81, five rounds:
1.09 and 1.03 ms, and 1.19 and 1.83 ms for the kits: the second over the line, on a machine
no frame time is worth much on. A kit's recipes are held by the line only when the gate's
fight acts them: the kinds' recipes are the gate's to name when a kit goes live.

**What the check refuses** (`gm_content::fx`, CONTENT.md 5.1), each in a sentence that names
its recipe, its beat and its layer: an unknown recipe (a row's `fx`, a `like`), shape, ink,
anchor (and one the beat's thing has not), curve, unit (and one the beat's row has not), field
(and one the shape does not take), an anchor that is no point of the table; a number out of
its range (an alpha or a fade outside 0..1, a size outside 0..4096 units, a lift or an `off`
beyond 256, `lasts` not over 0 or over 30 s, more than 64 copies, a step that is neither 7.5
nor 15); a ramp with no span in a beat that has no time of its own; a moment without `lasts`, a
lasting beat with one; a `like` that comes back to itself; a verb without its recipe. Of
particles (2026-12-27): more than 96 in a layer, a `shard` without its `length`, `again`
without `born`, a `born` or a `life` that changes over time or is out of 0..30 s (a life
under 0.02 s), a `pitch` beyond 90 degrees or the wrong way round, a `vary` outside 0..1,
an `each` that is no kind; and `arc = "row"` or `reach` in a beat whose thing has neither (a
cast, a bolt's flight, a hit).

### 13.16 A fire by day (2026-12-27, G21)

The valley's audit found that "by day no flame reads" and that a campfire from the road at 30 m
was "a few logs in the grass". Those pictures were headless frames, and a headless frame drew no
fire at all (HANDOVER 1.7). What the windowed client drew was seven orange glints of 4 to 6 cm
(a campfire's, 12 to 20 cm across for its `gm_flame` of 1.6) at an alpha of 0.55, and its embers,
all within 50 m and nothing past it: a speck by day at 30 m, and nothing from 150 m.

What holds (`fx/fire.rs`; `App::fires` gathers the beds as before and the headless frame now
draws the same fires):
- **A flame of its own shape** over every `gm_flame`, and over a campfire's bed that has none
  on it: five orange tongues and a pale heart of two, each a kite facing the eye, widest a
  third of the way up, solid at its foot, soft at its sides and gone at its tip, licking and
  swaying by the clock. Its height is by what burns: 10.5 s x min(s, 2) units for a fire of
  size s, a candle's 8 cm, a torch's 33 cm, a brazier's 65 cm, a campfire's 84 cm, a beacon's
  1.3 m.
- **A thread of smoke** that rises at about a metre a second, leans with a light wind, grows
  and thins as it goes: a candle's 0.9 m and faint, a torch's 3.8 m, a campfire's 9.6 m, a
  beacon's 15 m, pale grey to near white, the puffs round and soft. Past 50 m its puffs are up
  to half again as wide, so that a thread is not lost under a pixel. A forge's flame has none
  (its smoke goes up the chimney). Coals in a bowl smoke little (amended the same day, after
  the review of V21: the Dungeon's door's braziers stood in broad grey sheets across the wall
  behind them, cut straight where the puffs went into it): a flame with no campfire's bed
  under it (a brazier, a torch, a candle) smokes under half as high, its puffs under half as
  wide and half as thick; and every puff thins out as the eye comes within 10 m of it and is
  gone at 2 m, so that smoke never covers what stands behind it. By day it is what the eye finds first: from the quarry road
  at 150 m the campfire's flame is a few pixels and its smoke a white thread over the grass.
  *Amended 2026-12-27 (G23):* a beacon smoked as a brazier, for nothing told them apart; the
  land's dressing table does (a beacon's `gm_flame` is 2, the six zones' 4; a brazier's 1 to
  1.4, a torch's 1), so a flame of 2 or more smokes in full as a campfire of its size, the
  watch posts' signal seen from far. And the app gathers the beds by the same `fire::beds`
  as a frame drawn without it. Rejected: a key of its own on the flame (new map data for
  what its size already says).
- **How far:** a candle's fire is drawn to 44 m, a torch's to 125 m, a campfire's to 250 m, a
  beacon's to 350 m (4000 s^1.5 units), fading out over the last quarter; the coals' glints and
  the embers stay within 50 m.
- **What it costs:** a campfire past 50 m is 134 triangles (14 of flame, 15 puffs of 8), 210
  with its coals and embers near; all in the frame's one batch of effects, no draw call and no
  texture of its own.
- **By night** it cannot blow out to white: every colour is unlit and blended, and none is
  white (the heart is 1.0, 0.86, 0.46). The valley has no night yet. The land's `light`
  entities (250 at a campfire) are read by nothing on the land's ground, which is not baked; a
  piece's lights are baked into its own lightmap only.

Rejected: tongues as plain triangles (a crown of spikes on the Dungeon's braziers), smoke in the
coals' grey at a third of its alpha (lost against the grey walls from 30 m), and a flame by the
square of its size at 13.5 (a beacon's 1.7 m stood over the door's braziers like a bonfire).

## 14. The air of a map (2026-12-23, the start-phase campaign, WLD-1)

Until now a map was drawn as its textures times its lightmap and nothing else: a sky that
was one flat colour, no distance, bodies that stood on nothing and were lit from a
direction the map knew nothing of. This section is the first of the new world's look that
a player sees. The direction it serves (decided by the director, 2026-12-23): **painted
low-poly from one family; sky, fog and baked light carry the mood; silhouettes before
detail.** The textures and the props of that direction come after this (WLD-2a, WLD-4,
WLD-5); the air comes first because it is the largest surface of every frame.

### 14.1 What is drawn

- **Sky.** A face whose texture's name begins `sky` is drawn by the map's air and not by
  its texture: the horizon's colour rising to the zenith's (`pow(up, 0.45)`: most of the
  change is low, where the eye is), the sun as a disc in a glow where the bake put it, and
  a grain of less than one step of the screen's eight bits, so the slow gradient shows no
  bands. The sky's brushes may be any shape: a face is shaded by the direction it is seen
  in, not by where it is. A map without the sky keys draws its sky faces as before.
- **Fog.** `1 - exp(-density * distance)` towards the fog's colour: per fragment on the
  world, per vertex on bodies, props in hands, boxes and effects (a shadow far off fades
  with the ground it lies on). Not on sky faces.
- **The sun on bodies.** The character shader's key light, fixed at "high, a little front
  and left" since MODELS.md 9, is the pass's: in the world, the direction of the sun the
  lightmap was baked with (never lower than half way up: a body lit from the horizon is a
  black shape from the other side), and the side it does not reach takes a fifth of
  the sky's hue. Its brightness and colour stay what they were, the baked light under the
  body's feet (`light_at`): that already has the sun's colour in the sun and the dome's
  in the shade. The paperdoll's pass has its own light (`Renderer::doll_light`: a key, its
  colour, a fill, a rim with its exponent), which is today's unchanged until whoever
  draws the doll sets it.
- **Shadows.** Under every body that is drawn (players, creatures, companions, the
  offline crowd) a soft dark disc on the ground below its feet: 32 units to its rim, 0.66
  dark in the middle and 0.85 of that out to 16 units (a first version fell off evenly from
  the middle and was not seen beside a foot), fainter the higher the body is over the ground and gone at
  96 units (a jump is read by its shadow). Its rim follows the ground within a step (20
  units up or down), so on a stair it lies over the treads and neither floats past an edge
  nor sinks into a riser; where the ground under a point of the rim is further off than
  that (a ledge, a wall) the shadow ends there. Beyond 1,400 units from the eye it lies
  flat (one trace a body instead of nine). The paperdoll's bodies have a flat one at their
  feet. It is drawn first among the effects: the ring of a body's side lies over it.
- **Fires.** A `gm_flame` burns as a forge and a campfire do (13.1: glints and embers,
  nothing kept): a torch's (size 1) a third of a campfire's across and a tongue, not a bed
  of coals. The glow on the walls is the `light` entity the generator writes beside it.
  Offline the map's fires burn too.
  (2026-12-25, playtest C-4, "the sparks are hard yellow squares": an ember was a `streak` four
  units long and four across, and a ribbon ends square, so what hung in the air was a tile. It
  was so in every build, native, WebGPU and WebGL2 alike, and had nothing to do with textures or
  blending: the effects have no texture, only triangles with a colour at each corner. An ember is
  two `glint`s now, a glow and a hotter middle that fade to nothing at their edges. The rays of a
  blow's spark and the edge of a blade's sweep are the same square ribbon's: the effects'
  recipes'.)
- **Anisotropy.** The world's textures are sampled with 8 taps of it on a GPU and 1 on a
  CPU adapter.

### 14.2 What a map says (`worldspawn`; `gm_bsp::Atmosphere`, BUILDING.md "Maps")

| Key | Value | What it does | Without it |
|---|---|---|---|
| `gm_sky_zenith`, `gm_sky_horizon` | `"r g b"`, sRGB bytes | the sky's two colours; both or neither | sky faces are drawn by their texture |
| `_sunlight`, `_sunlight_mangle` | ericw-tools' own | the baked sun; its direction is the drawn sun's and the bodies' key | no sun drawn; bodies keep the old key |
| `gm_sun_color` | `"r g b"` | the drawn sun's disc and glow | `_sunlight_color`, else white |
| `gm_fog_density` | per world unit | the fog; 0.00006 is a seventh at 2,800 units, 0.0011 is half at 630 | no fog |
| `gm_fog_color` | `"r g b"` | its colour; under a sky, a notch darker than the horizon | mid grey |

The colour script of the maps there are (the generators' `Air`): the town, a clear
afternoon, zenith 58 112 190, horizon 232 200 160, sun 255 226 178, a haze of 196 172 142
at 0.00006; the dungeon, no sky, fog 5 5 8 at 0.0011, so that a far wall is a glow and not a
surface; the arena, a little dark dust, 96 86 72 at 0.00008, under no sky until its roof was opened
(2026-12-24, BUILDING.md "The arena"): now an evening, zenith 52 88 158, horizon 240 184 130,
sun 255 210 150, and the same dust, much darker than the horizon, because it is a place
people fight in. Two rules came out of
looking at the first values (14.4): under a sky the fog is a notch darker than the horizon,
not the horizon's own colour (a pale fog doubles the light of every dark wall a street
away); and a hall people fight in gets little fog and a dark one. A room can have fog
of its own (`gm_area`'s `fog_density`, `fog_color`: 14.7).

### 14.3 The code, and the backends

Every pass that draws into the world shares one uniform block (`globals.wgsl`, compiled
before the world's, the characters' and the entities' shaders; `render.rs` `Globals`, 240
bytes): the view-projection, the lightmap's scale, the fog, the eye, the sun, the sky's two
colours and the bodies' key, fill and rim. The eye is not passed in: it is the point the
view-projection's clip-space `(0, 0, 1, 0)` comes from, so `Renderer::render` kept its
signature. The air rides on the map's mesh (`WorldMesh::air`, from `Bsp::atmosphere()`), so
`Renderer::new` and `set_world` kept theirs. A sky face is marked in the high bit of its
vertices' `layer` (`world::SKY_FLAG`), which the array's layer index never reaches.

The sky's two colours are blended as the screen stores them (their square roots, nearly),
not as light: half way between a blue and a warm white is then a pale blue, as a painter
mixes them. Blended as light they pass through mauve (seen in the first capture).

Nothing here is a backend's own: one uniform block, no new texture, no new pass, no
feature beyond `downlevel_webgl2_defaults`. What differs by backend is what was there
before: anisotropy is the sampler's `anisotropy_clamp`, which wgpu drops where a WebGL2
context has no `EXT_texture_filter_anisotropic`; a CPU adapter (lavapipe, a browser's
software GPU when it reports one) gets 1 by the client's own choice.

### 14.4 Looked at, and measured (2026-12-23)

Looked at on 1080p captures of the release client, main beside this, the same maps: the
town from its arrival corner and at the smithy, the dungeon's entry and the Warden's hall,
the arena, the test room, a crowd in the town and in the dungeon, one at 1280×720, the
vocabulary's court; and by UI script in the windowed client on the software GPU, the own
body on a flight of steps, at the top and in the air, and a torch's flame. What the first
captures showed, and what was changed for it:

- The town's sky was mauve half way up. The two colours are blended as the screen stores
  them now (14.3). The bodies were lavender: the fill takes a fifth of the sky's hue as
  the eye sees it, not three tenths of its light.
- The shadows were drawn and not seen: a quarter of the light beside a foot. They hold
  0.85 of their middle out to half their radius now, and are 0.66 dark there.
- The arena was mist: pale dust at 0.0003 made half the far wall's colour fog. And in the
  town every dark wall a street away was washed out, because fog of the horizon's own pale
  colour doubles the light of a dark surface long before it tints a bright one. The two
  rules of 14.2 came of that, and the values there.
- Then the town was built to its plan, with longer views, and 0.0001 was too much in
  it: the shadow at the foot of the Yard's wall, 42 of 255 without fog, was 83 from where
  a new player arrives, and the smithy's dark inside, 28, was 63 from the square. At
  0.00006 they are 71 and 53, and the far gate still stands in a haze. Any fog lifts a
  dark thing seen across a sunny yard; a map that wants its far shadows deep goes lower.
- On a flight of steps the shadow lies over the treads; it does not float past the edge
  of the platform, and it fades as the body jumps. It is still a modest thing seen from
  eye height across a square: it grounds a body, it does not announce it.
- No bands in the town's sky at 1080p with the contrast stretched.
- A torch's flame is a small yellow tongue: there, and no more than that.

Measured, headless, on the development machine while a dozen other builds ran on it (load
average 20 to 65, so every figure is two or three times a quiet machine's and the
differences are what to read). "Main" is the client built from main as this branch last
merged it (0a64916), in the same tree, on the same map files; the two were run turn about,
five or seven times each, and the figure is the median of a run's median frames. Two
sittings each.

| Median frame, ms | Main | This |
|---|---|---|
| iGPU (RADV Renoir), 1920×1080, town | 0.81, 0.93 | 0.85, 0.99 |
| dungeon | 0.82, 0.88 | 0.84, 0.86 |
| arena | 1.14, 0.98 | 1.16, 1.02 |
| test room (no air keys) | 1.14, 1.01 | 1.37, 0.96 |
| town with 48 bodies | 6.96, 5.01 | 8.01, 5.33 |
| dungeon with 16 bodies | 2.31, 2.33 | 2.76, 2.68 |
| Software GPU (lavapipe), 1280×720, town | 33.7, 32.5 | 38.2, 37.2 |
| dungeon | 18.3, 27.8 | 17.5, 28.7 |
| arena | 15.8, 30.5 | 17.0, 31.9 |
| test room (what the gate renders) | 7.5, 27.2 | 8.1, 27.3 |
| town with 48 bodies | 117.6, 159.3 | 115.0, 162.0 |
| dungeon with 16 bodies | 78.6, 48.9 | 84.8, 48.2 |

Read: on a GPU the bare maps cost what they did, within the noise; the town on the software
GPU is about an eighth dearer (the sky's and the fog's arithmetic on every pixel of an open
square; anisotropy is 1 there); bodies cost 0.3 to 1 ms more on the iGPU for a crowd of 48
and about 0.4 ms for 16 in the dungeon, which is the shadows' traces on a busy processor.
On a quieter hour (load 8 to 15) this client alone drew the town in 0.79 ms on the iGPU
and 9.0 ms on the software GPU, the test room in 6.5 ms there.

A third sitting after the town built to its plan merged, against main's client of that
hour (2d34e37) on the new town, load 22 to 34: on the iGPU the town 0.60 → 0.64 ms, the
dungeon 0.36 → 0.42, the arena 0.40 → 0.45, the test room 0.38 → 0.39, the town with 48
bodies 4.14 → 4.86, the dungeon with 16 bodies 1.21 → 1.39; on the software GPU the town
32.8 → 40.0 ms, the dungeon 27.0 → 27.2, the arena 28.8 → 30.1. `[art]`'s
`max_software_frame_ms_720p` is 40 for the town without bodies: this machine was never
quiet enough to say what the new town costs against it (the old one took 9.0 ms on its
quietest hour), and the sky and the fog are an eighth to a fifth of whatever it is.

The shadows alone, the same client with and without the call that lays them (built for
the measurement, on that quieter hour, the crowd then drawn as mannequins): on the iGPU the town
with 48 bodies 1.85 → 1.99 ms, with 100 bodies 3.79 → 3.80, the dungeon with 16 bodies
0.67 → 0.85; on the software GPU the town with 48 bodies 25.1 → 26.7 ms, the dungeon with
16 the same (21.3). Nine traces and 72 vertices a body within 1,400 units.

Peak RSS, one run each: the town at 1080p on the iGPU 123.6 MB on main and 123.7 MB on
this; on the software GPU at 720p 180.0 and 184.0 MB (runs of one client differ by more);
`scripts/check-perf.sh --software` 168.6 and 171.4 MB of the 200 MiB it allows, and
180.1 MB once main's later work was merged (main's own client of that hour: 178.9 to 179.5
MB by the gate's command, this 180.0 to 180.2). Size (CI's
`sizes` job, this against main): the native client +17,904 bytes, the WebGPU wasm +13,506,
the WebGL2 wasm +11,461.

Both browser builds draw it (`scripts/build-web.sh`, the page's offline walk in headless
Chromium, the town at 1920×1080): WebGL2 on Chromium's software GPU (ANGLE on SwiftShader,
which reports a CPU adapter, so anisotropy 1) at 192 ms a frame; WebGPU on the iGPU at the
display's 60 with a 99th percentile of 32 ms. Main's browser frames were not measured
beside them; the browser gates' own budgets run on GitHub.

Through a zone (`scripts/dev/stage.sh journey`, the arrival, the panels and the dungeon):
the player and the squad of three stand on their shadows inside their rings; the doll
on the equipment panel has a flat one under it. On the creation screen the body stands on
a floor too dark to show one.

### 14.5 Not done, and rejected

- **A sun shadow map** (bodies into a depth map, four taps in the world shader, applied
  where the lightmap is sunlit). Built as an experiment before this section and measured:
  nothing on the iGPU, the software GPU's frame times two to three with a crowd. The disc
  under the feet and the props' baked shadows (BUILDING.md, "Props") carry the grounding.
  Decided by the director, 2026-12-23: not in this campaign.
- **Textured flames, smoke, clouds**: effects are still coloured triangles (13.1). A torch's
  flame reads as a small yellow tongue and no more.
- **A dither on the fog**: the grain is on the sky alone. The dungeon's dark fog over dark
  walls showed no bands at 1080p; if a map with a long pale gradient on walls does, the
  same grain goes into the world's fragment.

### 14.6 The plain air: an adapter that is a CPU (2026-12-24)

On a GPU the air costs nothing that can be measured (14.4). On a rasteriser that runs on
the processor every pixel of every wall pays for a distance, an exponent and a third
interpolated vector, and every pixel of sky for a sine and three powers. (The night the
air merged the nightly lane's browser gate read 161 ms a frame where it had read 92, and
the phone page lost a swipe between frames; the next night's run, with the air in it, read
92 again: most of that was the runner. What is the air's is measured below, in one tree.)

So the air has two ways of being worked out, chosen when the renderer is made
(`render::AirChoice`; `--air auto|full|plain`, the page's `air`; the default is by the
adapter):

| | Full: a GPU | Plain: a CPU adapter |
|---|---|---|
| fog on the world | by pixel, from its place | by vertex, blended between (the compiler cuts a face to 240 units at most) |
| the sky | by pixel: the gradient, a grain against bands, the sun's disc and glow | by pixel: the two colours by height, two roots; no sun, no grain |
| fog on bodies, props, boxes, effects | by vertex | the same |
| the bodies' key from the sun, the fill from the sky | yes | the same (by vertex already) |
| shadows under bodies | yes | the same |
| anisotropy | 8 | 1 |
| tiles (CONTENT.md 15) | 512 a side, in the GPU's format | 256 a side, decoded |

A phone has a GPU and gets the full air: it is the adapter's kind that decides, not the
size of the screen. Measured:

One client, the two ways turn about (`--air full`, `--air plain`; the page's `air`), the
machine under a dozen other builds, so the differences are what to read:

| | By pixel | By vertex | |
|---|---|---|---|
| Chromium's software GL (WebGL2 build, the offline walk, 1280×720), town | 99, 49, 59 ms | 82, 43, 52 | 11 to 17 % less |
| arena | 79, 59, 42, 43 | 57, 49, 36, 36 | 14 to 28 % |
| dungeon | 48, 45, 45 | 46, 40, 35 | 4 to 23 % |
| lavapipe (native, headless, 1280×720), town | 35.8 | 31.7 | 12 % |
| dungeon, arena, test room | 33.8, 30.0, 15.1 | 33.0, 30.8, 13.5 | nothing |
| the iGPU, 1920×1080, town | 1.31 | 1.22 | nothing a run does not vary by |

(Each figure a run's mean frame in the browser and its median natively; the browser's
runs are three sittings at different loads, read across.) About a seventh of a software
frame in the browser, an eighth on lavapipe in the town: at the edge of what is worth a
second path, and it is kept because it costs a CPU adapter's picture only the sun's disc
and the grain.

### 14.7 A room's own air (2026-12-24)

A `gm_area` that says `fog_density` (and `fog_color`; BUILDING.md, "The vocabulary") is a
room with fog of its own: `gm_bsp::RoomFog`, the area's box and its fog. While the eye is
inside the box the map is seen through that fog and not the worldspawn's
(`Renderer::air_at`, called each frame with the eye): the density and the colour move
there with a time constant of a quarter of a second, so a doorway is walked through and
not switched at; a still picture (the headless client) is in its room's air at once. It is
the eye's room that decides, not the body's, and the whole view takes it: a room seen
through a door from outside is in the outside's fog. The sky, the sun and the light on
bodies stay the map's. The first room with such fog that holds the eye wins.

The dungeon's Antechamber is the one today: a green haze, 14 30 12 at 0.0012 (0.002 at
first: below), in a map whose own fog is 5 5 8 at 0.0007.

Looked at on 1080p captures of the release client beside main's (2026-12-24): from inside
the Antechamber the far end is in the haze, greener and dimmer, and the room has a depth
it did not have; the Hall and a view into the Antechamber from the Hall's side of its
door are as they were, the eye being outside the box. Looking back from inside at the door
to the Warden's Chamber, 600 units off, the door stays a shape and the red room beyond
it is veiled: at 0.002 the haze takes about seven tenths of what lies that far. If the way
on should read through it, the room's density is the number to lower (about 0.0012 leaves
half), in the dungeon's generator (`HAZE`).

The director's word on it (2026-12-24): the way on must read through the haze. It is
0.0012 since. Looked at from the room's entry and from its middle looking back: the far
end and the alcove are plain from the entry, still green and still deeper than the map's
own air; from the middle the Chamber's red brick shows through its door, where it was a
dark green shape.

### 14.8 The far plane, the depth and the sky on land (2026-12-24, WORLD.md 8)

A map is what this section says: its sky is its `sky*` faces, its far plane 8,192 units,
its depth 0 at the near plane and 1 at the far one, and its pictures are the same to the
byte as before land was drawn (15 captures on three adapters). Land (`--land DIR`, the
native client) has its own of each, asked of `render::Depth` by every pipeline, clear and
projection: a far plane of 160,000 units (96,000 on an adapter that is a CPU), the depth
reversed (1 at the near plane, 0 at the far one, greater is nearer: an f32 keeps two faces
a hand apart at 5 km, where a map's range holds them 250 units apart), and the sky as one
triangle over the frame at the far depth, drawn after everything solid and before the
effects, by the same function as a map's sky (the two colours, the grain, the sun's disc
and glow; the plain air's sky has no sun and no grain, 14.6). Two rules are land's own.
The fog closes on its own colour over the last fifth before the far plane, by the distance
from the eye; and the sky is the fog's colour at the horizon and below it, and its own
from 7 degrees up. So the far edge of the land is never a line against the sky, and a
mountain past the far plane is not there rather than cut. On land the fog is worked out
at every vertex on every adapter: a cell of ground is 4 to 32 m and the fog changes by 1
in 80,000 a unit. Under a sky the rule of 14.2 stands (the fog a notch darker than the
horizon): the band between them is that notch. Since 2026-12-26 the far plane is 1.8 times
the range the land is drawn in detail to, and on a GPU a last ring of coarse tiles is drawn
out to it, fogged into the horizon (WORLD.md 8): the mountains behind the City stood at 5 km
as a fog-coloured band over the haze that ended in an upright edge, and they now run on and
sink into it.

**A piece, water and trees on land (2026-12-25, WORLD.md 8).** A piece of a land (the North
Gate) is a map, and is drawn as this section says a map is: its own tiles, its own baked
light, the plain air on an adapter that is a CPU; only its sky is the land's, and its fog
is the land's at its distance (the density a map's fog needs for the same share there, so
that a gatehouse four kilometres off fades with the wall it stands in). Water is a flat
paint lit as level ground (falling water since G21: 15.8).
A tree by rule is a scenery model (16) drawn by the land: lit by the land's sun and dome on its normals and not by a light read at its foot, fogged as
the land is, in instances of 20 bytes, and in bands by distance: the model, then its
crown `<key>_crown` through a pipeline without `discard`, then nothing (the bands and what
they cost: WORLD.md 8).

**A piece in the land's air (2026-12-27, G21).** A piece standing on a land (the church,
the cloister, the smithy, the gates) is fogged by the land's rule (15.5, "The far faces"): the
same share of fog at its distance and the same colour as before, and its lightness kept half
by the ratio, as the ground's, the solids' and the trees' (`shader.wgsl` `land_air`, chosen
by the piece's block, `params.w` 1, which only `render.rs` `prepare_pieces` sets). A church
and the hill it stands on, or the North Gate and the land's wall beside it, now keep the same
difference of light and shade over the kilometres: from 1 km north of the City the gate stood
as a pale ghost in the haze beside its own dark wall, and now stands as dark as the wall. A map
drawn alone is drawn as before, to the byte (the Town's frame before and after is the same
file). Rejected: the flag as the sign of the piece's fog density (it worked, but a sign that
means something else is a rule nobody can read in the block).

### 14.9 Each zone's air (2026-12-26, G3)

The nine zones' sky, fog and light are a table (the light table, a working document kept
outside the repository, with its page and one mock picture a zone), in the keys a zone's
air already carries (WORLD.md 2.4). Chosen so that nine lands read as nine and neighbours as
neighbours: the valley as it is, the City and Quarry Hills warm, High Moor grey and flat, Old
Forest dim and green, Lake Country blue and misty, Salt Marsh hazy, River Mouth golden, Sea
Cliffs clear and bright.

- **The sun's direction is the country's** (WORLD.md 2.4: the pieces are baked with it);
  what differs by zone is the sun's strength and colour, the dome's and the least light.
  The valley and the City keep the bake's numbers, so their pieces and the land agree.
- **The land's light is the zone's (as built 2026-12-26, package K8).** Each zone's sun,
  dome and least light (`_sunlight*`, `light`, `_minlight_color`) are worked out as the
  one light was (`land.rs` `Light::of`), the direction the world's, and blended at the eye
  by the air's weights (`Airs::light_at`); the bounce follows from the blend. The ground,
  the solids, the water and the trees take it from the land's block; a body on land takes
  it at its feet, and on a piece the piece's lightmap as before. A zone that says no light
  takes the world's. A baked piece keeps its bake: the North Gate's Quarry Hills air still
  carries the bake's numbers (the pair's generator has not written its row), so nothing
  moves there; the West Gate is still a box, so its piece's step against the land, a fifth
  darker 159 m outside it (K07), is to be seen when the piece comes.
- **The change runs over 400 m**, from 200 m before a line to 200 m past it (as the client
  blends the air now), 256 m across the City's wall; the ground changes where its kinds are
  drawn, not at the line. As built (K8): a zone's band is its air's `gm_air_band` in metres,
  400 where it says none; about a point the band of a zone is the narrower of its own and
  that of the zone holding the point, so a 256 m band holds on both sides of the wall and
  every weight is a half on the line. The City's air does not say 256 yet: a line of the
  pair's generator.

Rejected: a sun's direction by zone (the bake); a fog start (at these densities the fog is
about a twentieth at 100 m, and a start of 200 m read the same); height fog for now; a longer
band at Old Forest's lines (its trees stand 12 to 500 m off them). Rejected in K8: the light
blended per pixel by where a thing stands (a second blend in every shader for a change
the eye walks through in 41 s), and the City's band by its key in the client.

**The valley's fog thinned (2026-12-27, G10; the architect's decision).** The valley's row
of the light table no longer stands "as today": its fog is 0.000007 a unit, not 0.000012
(a tenth at 470 m, half at 3.1 km, Sea Cliffs' density), its colour and every light kept.
The mountain walls round the valley stand 1.2 to 2.2 km from where a newcomer walks. At
0.000012 the fog took 37 to 54 % of them, and they read as one grey a notch under the
horizon (15.5, "The walls round the valley"). At 0.000007 their middle is 16 levels darker
from the Gateway, and their bands and snow show at 2 km. The constant is the valley
generator's (its air, tied to the words of `[zone] sky_and_light`), which says it, and the
light table's row is changed with it.

Looked at before and after from the downs across the valley (toward a wood that stands
astride the trees' 2.4 km reach) and from the Gateway down the road: no edge of the trees'
reach and no line of the land's pieces shows. The City's green and the North Gate's side,
taken on both lands, are the same to the pixel.

Rejected: the fog's colour made bluer, since the fog stands under the horizon by a notch
(14.2) and a colour of its own wanted a new sky; a density between the two, since 0.000007
showed no edge.

## 15. What the world wears (2026-12-24, the start-phase campaign, WLD-2a)

The faces of the maps wear tiles (CONTENT.md 15 is the contract: the files, the pack, what
a client draws and how it is checked). This section is the look.

### 15.1 One painted family

The bodies are Quaternius's and so are the things that stand in the maps (CONTENT.md 14),
and the village kit those come from has base-colour sheets of its own: stone courses,
uneven stones, red brick, plaster, round roof tiles, wood, a trim sheet. They are painted
with soft strokes, pale edges and flat values, and the kit's props are textured with them.
So the ground, the wall and the barrel against it are one hand, and they sit with the
bodies. Twenty-four of the thirty-three tiles are cut from those sheets: graded (cooled
and darkened for the dungeon, warmed for the town), turned, their low frequencies taken
out where a tile covers a square and would blotch, or composed (a half-timbered panel is
the kit's dark wood over its plaster; planks are its grain cut into four boards).

What the kit has no sheet for is bare ground and iron. Those are two photographs of Poly
Haven's put through a paint filter (a median and a mode filter to lose the grain, an
unsharp mask to keep the shapes, the colour fuller and then graded): a photograph as it
is, under painted bodies, was looked at in the plan's experiment and rejected. Five tiles
are drawn by the script: coals, three cloths, a pane of warm glass.

The land (2026-12-24, CONTENT.md 15.7) keeps the rule and widens the family to the other
two kits the props come from: rough dry-stone courses from the village kit's trim sheet,
thatch from the fantasy props kit's straw strip (the straw the Yard's hay targets are made
of), bark and leaves from the stylized nature kit's own bark and leaf cluster, so that a
log or a hedge and the kit's trees beside it agree. No kit has a sheet of open ground, so
the fields, a cart road, mud, a wood's floor, rock, scree and gravel are seven more of Poly
Haven's photographs through the paint filter, the stony ones painted at their own size
first so that the stones keep their shapes. The nature kit's rock sheet, the obvious source
for crags, is an atlas of its rock models' facets and does not tile; a rock face's
photograph is used instead. The pasture beside the existing rough grass is drawn by the
script with the same strokes in fresher colours. Of the 47 tiles, 28 are cut from the kits'
sheets, 12 come from 9 photographs and 7 are drawn.

### 15.2 Size

A tile is 512 texels a side on a GPU and covers 64 to 256 units (1.6 to 6.5 m): 2 to 8
texels a unit, where the patterns it replaces had one texel a unit from 64-texel squares.
At 1080p a wall three metres off shows about six pixels a unit, so the tile is magnified
by one and a half to three there and is one to one from six to eleven metres, where the
raised camera looks. Cobbles and their worn way are 128 units a repeat (a stone is a
foot's length to a forearm's); courses of stone and brick 192; plaster, earth and sand 256.

### 15.3 The maps' choices

The town (`town.rs` `surf`) and the dungeon (`dungeon.rs` `tex`) each have one table of
which surface wears which tile, and nothing else in a generator names one.

- **The town**: cobbled roads with a worn way down the middle, the Square paved in
  dressed stone, the Yard packed earth with pale sand in the masters' rings; the Yard's
  wall and the Bell Tower in the kit's stone with a dressed coping; houses in warm
  plaster and half-timber on stone plinths with red brick here and there and round red
  tiles over all; the Dungeon Gate in cooled blocks (the dungeon's own stone, so that it
  is read as its mouth) and the Arena Gate in brick; cloth cream with a red band.
- **The dungeon**, by the director's word (2026-12-23): worn flagstones on every floor
  and tread through the whole descent, and the cracked ground with fire in its joints
  round the Warden's dais and nowhere else. The rooms differ by their walls: rough
  courses in the camp and the Chamber, dressed blocks at the Gate, pale ashlar in the
  Hall, dark green-black courses in the Antechamber and the altar's room.
- The arena, the vocabulary's court and the test room still say the old names and wear
  what those stand for (CONTENT.md 15.1, aliases); the arena's own table is its package's.

### 15.4 Looked at (2026-12-24)

On 1080p captures of the release client, main beside this, with the sky and the fog of
section 14 (`campaign/shots/wld2a/contact-sheet.jpg` on the build machine), and from the
raised camera in the windowed client:

- **The Yard from where a newcomer arrives**: packed earth, the masters' rings pale on it,
  the wall in courses of stone with its coping, the gate's banners cream and red, round
  tiles on the roofs behind. The first version of the earth was a strong brown with dark
  holes that repeated every 256 units; it was flattened, paled and dulled until the
  ground is a ground and not a pattern. From the raised camera a few specks still repeat.
- **The Square**: dressed paving that reads as paving from eye height and from above;
  the tower's stone and the half-timbered houses round it are one family.
- **A market street**: the same, with the Arena Gate in brick at its end. Brick and roof
  tiles are both orange-red and sit close together there: the brick was dulled once and
  could take more.
- **The Dungeon Gate**: cooled blocks in a warm town; it reads as the mouth of another
  place. The road's cobbles were a body's width a stone at 192 units a repeat and are 128.
- **The Hall**: flagstones, pale ashlar, the pillars in darker courses. Nothing is a
  checkerboard of 64-unit squares any more, which is most of the difference.
- **The Warden's Chamber**: rough courses under red light, the far door a glow, and the
  ground round the dais burning in its joints: an accent, as asked. It is strong; if it
  fights the Warden for the eye it is the tile's `where` threshold to lower.
- **Repetition** on the big planes was the known risk. At these spans and with the low
  frequencies taken out, the paving and the cobbles show none from either camera; the
  earth shows its specks from above. A second, larger layer is not needed yet.
- **On the software GPU and in a browser today** the tiles are 256 a side: softer at the
  feet, the same from three metres.

### 15.5 What the land wears (2026-12-26, G2)

The starting valley's ground and solids are flat colours until a package draws them with
tiles. What each kind and each solid's paint wears is a table, "what wears what" (the wear
table, a working document kept outside the repository, with its page and pictures). Its
numbers were chosen on pictures, not guessed. A software mock drew the pack's own tiles
(mips, an 8x anisotropic footprint, the land's light and fog, FOV 75) on the first build's
real heights and kinds from the standard views, and on made-up scenes. Its flat-colour
version matched the client's captures. What holds:

- **Ground repeats every 8 m** (gravel and paving every 6 m), with a second sample of the
  same tile at 42 m as a light multiplier (61 m for rock, 90 m for snow). At 6 m the
  meadow's rows showed in the distance; at 12 m its strokes were coarse at the feet. The
  second sample breaks the 8 m lattice seen from the raised camera.
- **Rock comes from steepness, snow from height**, both with noise: rock from 34 to 42
  degrees, projected on three planes, banded every 20 m of height (the valley's walls are 48
  to 60 degrees and were one grey sheet); snow from 830 to 890 m, none on faces steeper
  than about 50 degrees. That ends the comb-edged snow line.
- **Areas meet through their nodes**: each node's kind interpolated across the 4 m cell,
  then height-blended with noise at 3 m. **A way cannot be drawn from 4 m nodes**: it needs
  the per-node distance of WORLD.md 16.
- **Solids keep the spans the town and the pieces use** (coursed stone, roofs and thatch 6 m,
  plaster 8 m), so that a land wall and the church beside it agree. Two exceptions:
  - dry stone at 3 m: at 6 m one course was 2 m high;
  - planks at 2 m, upright: at 4 m a board was 1 m wide.
- **Two tiles were missing**: snow and a stream's water (CONTENT.md 15.8). Plaster, roofs,
  coursed stone and planks were already in the pack.

Rejected: rock and snow from the generator's cells (a 4 m staircase at every line); rock
from above (smeared down the faces); one tile a kind with no second sample (a lattice from
the raised camera); quarry floors in dry stone (a wall's courses on a floor: scree is
used).

**Looked at on the real land (2026-12-26, G5).** The first build seen whole in the release
client, 37 views and a newcomer's walk, moved five values of the table:

- **The rock's light is banded over 120 m of height, not 20.** The bands take the rock's
  colour from 0.5 to 1.5 of itself (the client's), and at 20 m every wall of the valley,
  half of most frames, read as a contour map: level stripes a few metres apart all round.
  At 120 m they are a few broad sweeps of light on a face; none at all (0) left the walls
  one flat grey past the tiles' reach, as before them.
- **Gravel and the riverbed repeat every 3 m, scree and the quarry's floor every 5 m**: at
  6 and 8 m their stones were 15 to 30 cm across at the feet, beside the grass's painted
  strokes.
- **The verge is tinted (1.2, 1.05, 1.2)**: at the rough ground's (1.45, 1.08, 1.6) every
  road had a yellow strip like spilled hay along both edges.
- **A yard's dirt is a little warmer, with the 42 m second sample**: the Yard and the mill's
  yard were one flat tile over 100 m.

Rejected: the strata at 400 m (as flat as none) and at 0 (above).

**The walls round the valley (2026-12-27, G10).** From the Gateway, the Green and the
stream the walls filled a third of the frame as one pale grey, 8 to 13 levels in 255
across them, with a white rim on the crest. What makes them so (the page "The valley's
mountain walls", kept outside the repository):
- They stand 1.2 to 2.2 km off, past the tiles' reach, so they are the rock's flat colour.
  The valley's fog takes 37 % of it at 1.2 km and 54 % at 2 km.
- They are curtains of 60 to 78 degrees, each holding one bearing for a kilometre, which
  the land's sun lights almost alike.
- The snow came off faces steeper than 46 to 56 degrees, so it lay only on the crest.

Three values of the table move:
- **The rock is darker and a little cooler** (tint 0.55, 0.57, 0.62), so a wall stands as
  a mass under the pale horizon.
- **Its bands are at their strongest (2) over 90 m of height**, which reads from 500 m to
  2 km as level cliff bands.
- **Snow lies from 780 to 860 m with 120 m of noise, off faces steeper than 60 to 66
  degrees**, so it comes down the walls' upper faces in broken tongues.

The wall's middle went from 161 to 153 from the Gateway and from 155 to 144 from the
stream, its spread from 9 to 11 and from 13 to 19 levels. The bands and the tongues show
at 1.3 km. At 2 km the fog leaves no more than about 20 levels between black rock and the
grey the wall was.

Rejected:
- a darker rock still (0.45): a smoother wall, its bands weaker, since they scale the rock;
- bands at 80 m: finer lines, nearer the contour map;
- the generator's rock cells wearing scree under the rule (a foot to the walls): both
  walls' feet looked at stand in woods, and nothing showed.

The rest is not the table's, and is asked of the generator and the client:
- relief on the faces, a foot of talus cones and a skyline of peaks;
- the far ring's normals from the full heights, and a bearing term for snow.

The valley's fog is thinned to 0.000007 since the same day (14.9), which shows the bands
and the snow at 2 km.

**The walls' skyline (2026-12-27, G13).** The crest of the walls on the north and the east
was one smooth ramp with a white rim. The generator gives it peaks and saddles (WORLD.md 16,
"The mountains round the valley"): from the Gateway, the Green and the stream the crest now
stands as a row of summits and notches, the snow over each summit and down into each notch,
and from the abbey path and the west road single peaks stand over the ridge. The same day
the faces got buttresses and gullies down them (WORLD.md 16): from the Gateway, the Green and
the abbey path the north wall (it looks south, the sun in the west-south-west) shows ribs of
light and shade down its upper half with snow down the gullies; the east wall (it looks west,
its ribs' sides lit alike) shows them by its snow and its bent bands. Still read as curtains:
the faces' lower third (the relief grows in over 350 m of height, so that no gully is a way
up), and the east wall near to (8-face). Finer relief would add little until the client draws
the far ring's normals from the full heights: now they are smoothed over 64 m.

**The far faces (2026-12-27, G20).** From the Green, the Dungeon Road, the cart track, the
gorge's rim, High Moor and the downs every steep face still read as one flat grey (or the
zone's olive) with level bands. What holds, step by step:
- **The table.** The rock is warm at G10's lightness (tint 0.60, 0.565, 0.51 against 0.55,
  0.57, 0.62; the same luminance): under the warm sun a lit face reads as stone, and the
  dome's blue cools the shade. Its strata are at 1 over 110 m (2 over 90 m drew level stripes
  across every wall), its macro at 96 m (61 m was a fine mottle from 100 m on), and snow comes
  in over 140 m with 200 m of noise (80 and 120: a ruled line from afar). Rejected: a lighter
  warm rock (0.66, 0.62, 0.56), which lost the walls' mass against the horizon.
- **The beds follow the rock, and the runnels run down it** (`land.wgsl` `beds`). The beds'
  height is folded by two slow noises of the land (600 m and 2 km, up to two and a half beds
  together), and their light is broken along the face every 400 m: they dip, bend and stop,
  and a level stripe is rare. They are at the row's strength (the rule's rock 1.6) to 1 km and
  fall to two fifths of it by 3.5 km, a broad variation and not lines. Over them runnels,
  lighter ribs and darker gullies down the fall line (24 m across, 180 m long, 0.6 to 1.4 of
  the light), read along the axis the face looks least: from the Green and the downs a wall
  reads as rock, and 30 m from a face they are soft streaks under the tile. Rejected: the
  beds at 1.0 (folded, they did not show), runnels at 0.6 (lost under the fog at 2 km).
- **A far macro, and darker as it steepens.** Where the tiles are not read every wall was
  the rock's one flat colour. Now the rock's light is varied by three octaves of 700 m (about
  0.7 to 1.3) and its warmth by a noise of 1.5 km (from a cool grey to a warm ochre), in the
  land's frame and worked out at the vertices (no cost to a pixel): two walls, or two
  buttresses of one, are not the same grey, and the near tiles wear the same variation. A
  face is darker as it steepens past 42 degrees (1.12 to 0.82 of its light by 78): ledges and
  slabs catch the light and hold scree, sheer faces do not.
- **The air keeps contrast** (`land.wgsl` `fogged`, for the ground, the solids, the water and
  the trees alike). The fog's share is the zone's as before, and a colour goes to the fog's
  colour by it, so that the far is cooler (or greener, or greyer) as the zone's air is and is
  the fog's colour at the edge of what is drawn: nothing is drawn that is not there. Its
  lightness goes half of that way and half by the ratio (the two logarithms mixed by the
  share), so that a lit face and a shaded one, or a pale tower and the dark wall behind it,
  keep more of their difference over the kilometres. The monastery's tower against the north
  wall, in CIE L* (tower against what stands behind it): from the terraces (V18) +3.2 on the
  base, +4.3 after the steps above, +7.5 now; from the cart track (V37, the gate's tower)
  +2.2, +4.3, +8.7. From the abbey path (V26) the tower stands behind the path's trees, before
  and after. Rejected: the lightness wholly by the ratio (the far woods went black), a denser
  or a bluer fog (the valley's density and every zone's colour are the light table's and stay).
  A piece (a map, 14.8) kept the map's fog: at 1.5 km its pale faces differed from the land's
  by about 1 %, its darkest by up to a fifth. Since G21 it takes the same rule (below).
- **The snow line by slope and bearing.** Snow lies lower on what faces north and on what is
  gentle, higher on what faces the sun and is steep (by up to 80 m and 50 m, on top of the
  rule's height and its noise): the two sides of a rib or a gully hold it to different
  heights, so its edge follows the faces and not a level line, and the valley's north wall,
  which faces the sun, keeps it on its crest and in its gullies rather than as a cap with an
  even hem. Rejected: 120 m by bearing (the north wall from the valley lost most of its snow).
- **The far ground lit by the full heights** (WORLD.md 8, "The relief"). Past 256 m the ground
  is lit at the pixel by the normal of the full heights across 16 m, not by the coarse step's
  vertices (one light every 32 m, smoothed over 64 m): from the Green and the Dungeon Road the
  north wall's buttresses and gullies stand in light and shade down the whole face, and the
  east wall's ribs show from the downs. Rock and snow are laid by the same slope, so the far
  ring wears them as the near ground does. A gully's floor is darker and a rib's crest lighter
  by how far it lies under or over the ground 16 m about it (to 12 m: 0.7 to 1.1 of its light),
  from 768 m on and none within 256 m: near to, a cut's notch read as a dark patch with an
  edge. Rejected: hollows at full from 64 m (that patch), and at 6 m of depth (the same).

**The meadow at the feet (2026-12-27, G10).** The meadow's blades were 12 to 34 cm long
and 8 cm wide at its 8 m repeat, high in contrast, and at a body's height the bottom third
of every outdoor frame was a field of yellow matchsticks. The tile is drawn again with
short fine blades instead: 9 to 24 cm long, 3 to 6 cm wide, twice as many, the palest tone
fewer and less yellow. The spread of its luminance falls from 22.6 to 15.5 in 255. The
whole is graded back to the old tile's mean (103.6, 125.6, 59.0), so the far ground and
every kind that wears the meadow tinted (the rough, the verge, the hills, the garden, the
clearing) keep their colours. At 20 to 100 m the meadow reads as before, with no rows and
no noise. The pack's sizes do not move (a tile is a fixed size in BC1 and ETC2).

Rejected: the meadow at 6 m (G5: the gain was small, and its rows showed from the raised
camera); a second, finer tile blended near the eye (a pass the drawing does not have).

**The yards' edges (2026-12-27, G10).** The Training Yard (110 by 88 m) and the mill's yard
were one dirt to their very walls. The grown cover leaves a yard bare by its rule, so their
edges are placed things of the dressing (`dressing.csv`, 231 rows):
- tall grass (`reeds` at 0.4 to 0.85, 0.5 to 1 m high) in a band along the inside foot of
  the Yard's wall, a tuft every 0.7 to 1.5 m and 0.7 to 1 m off the wall's line, a second
  smaller one or a stone now and then further out;
- bare runs of 2 to 5 m, one start in eight; more in three of the corners;
- the same at the foot of the mill's two dry walls (not the door's, not the wheel's) and
  along its yard's west and south edges;
- none on the Gateway, the gap to the rings, the crouch course, the range's butt, the
  rack, the mill's cart, sacks and miller, or within 5 m of the bridge path's line.

The rows were drawn once by a script kept outside the repository, by the rule above; the
land's check holds every footprint off the walls, the ways, the water and each other. The
middle stays worn: the ground under it is one kind, and a worn middle beside grassy edges
would want a kind of its own, or a ring of the yard's kind by the distance to its wall.
That is the generator's, and so is a rule of the dressing "along a wall's foot", which
would put these rows back into a line of the rules.

Rejected: tufts of the cover's own models (the client hides the land's instances of
them); ferns, which read black at the wall's foot; single tufts every 3 to 6 m (from the
Gateway they read as litter, not as growth).

**The Yard's worn ground (2026-12-27, G14).** The worn middle that paragraph asked for: the
generator gives the heart's packed earth a hard-trodden kind on the lines people walk and
the ground they train on, and a thin turf inside the walls where nobody goes (WORLD.md 16,
"The Yard's ground worn by use"). No new tile: the trodden earth wears the yard's `dirt`
darker and browner (tint 0.7, 0.62, 0.53 against the yard's 1.05, 1.0, 0.9), the turf the
camps' `worn_turf` at 6 m with a softer edge (0.2), and grows a few tufts and stones (0.04 a
square metre); the trodden earth grows nothing. Looked at from the arrival (north, north-east,
east, south, west), from the Yard's north-east corner and from under the arch looking back:
from the arrival a darker band runs from the feet to the north gap, the forks to the dummies
and the rack leave it either side, and the ground under the newcomer (where the lines meet
by the spawns) is the darkest; the yard's paler dust lies between. The near ground is 19 %
darker on the trodden earth (luma 118 to 95 at the frame's foot). The turf shows from
inside a corner as grass and bare earth in patches; from the arrival the far walls' turf
lies under the weeds at their foot and hardly shows. Rejected: the trodden tint at 0.78,
0.7, 0.6 (15 % darker: the band read only where one knew it).

### 15.6 What the country wears (2026-12-26, G3)

The wear table of 15.5 widened to every kind and paint the City, Quarry Hills and the six
outer zones name (a working document kept outside the repository, with its page and
pictures). A zone differs by a few kinds and by its air, not by a set of tiles of its own:
63 rows, 37 the valley's unchanged, 12 of the 22 new ones on a tile the valley already wears.

- **The whole country wears 31 tiles**, one under a map's 32 (`max_zone_textures`), so one
  array can hold the land a 5 km view crosses. Four are new: `heather` (High Moor),
  `marsh` (Salt Marsh), `reeds` (the lake's and the tarn's beds), `chalk` (Sea Cliffs'
  faces). The rest reuse what is there: the moor's rough is the valley's, the downs the
  meadow made pale and yellow, the hills it made grey-green, peat the mud made dark brown.
- **The steep rule's tile is the kind's under it**: chalk on Sea Cliffs' faces (its cells
  `bo_chalk`), rock made paler on a quarry's cut faces, rock elsewhere; a kind cut by hand
  or water (peat, the beck's bed, a ditch, a channel's bank or bed) keeps its own tile when
  steep (the mock drew the peat cuts' 1.2 m faces as crags).
- **Sand is wet low down** (darker and cooler under 0.5 m over the sea), so the tidal flats
  read as a shore and not as a yard; **the sea** is the stream's water at 16 m, light over
  the wading strip.
- **The Standing Stones and the Dead Oak** (`bo_bone`) wear pale rock, not coursed stone.

Since 2026-12-27 (G10, CONTENT.md 15.10) the downs wear a pale short turf of their own:
the meadow tinted could only come out yellow. The same day the camps' clearings and the
Charcoal Clearing (`bo_clearing`) wear a worn turf over bare earth: the meadow made lighter
read as a glade, not as ground a camp has trampled.

Rejected: a tile for every kind the palettes name (the peat, the beck's stones, the downs,
the hills are tints of the valley's; each new tile is 175 KB on a desktop); coals on the
charcoal hearths (fire in their gaps: the hearths are cold); a sand of its own for the flats.

**Taken in (2026-12-26, G7).** The six zones' own kinds have their rows since their palette
came (`bo_peat`, `bo_beckbed`, `bo_charcoal`, `bo_reeds`, `bo_chalk`; the solids `bo_brick`,
`bo_white`, `bo_flag`); the lamp stays its paint, flat. One change from the table: the
Lighthouse wears the pale plaster at the most tint the drawing holds (2), not the warm
plaster at 1.25 to 1.38, which came out beige beside the flat white it replaced; the warm
plaster cannot reach white under that cap. The country wears 29 tiles of 32, the six zones 25.

### 15.7 The Warden's people's colours (2026-12-27, G11)

What their camps wear (START.md 9: black iron and rust): their standard is a rust cloth with
black edges and black tails on a sooted pole, its spike and bar black iron, and their fires burn
in black-iron braziers (WORLD.md 16, "The fighting places dressed"). Rust is the cloth because it
carries: against the woods' greens and trunks a rust field shows at 50 m between the trees and as
a mark at 100 m on open ground, where a black field (the first trial, 1.1 m wide) vanished at
both; at 20 m the camp is black iron and rust either way. The tents stay the kit's canvas.
Rejected: a black field (above); a dyed tent (the tent is the camps' alone, but a new canvas is a
model changed for what the standards already say).

### 15.8 Falling water (2026-12-27, G21)

The Spring's fall, the mill's weir and race, the Narrows' weir and the stream's steps were
flat blue strips: a fall was a quad of the water's paint under the upper body's edge, lit as
an upright face (WORLD.md 8, 14.8). The land's files already tell every fall apart (the
client finds them a tile at a time, `land/water.rs` `falls_in`), so nothing was added to them.
What holds (`land.rs` meshes, `land.wgsl` `falling`, `vs_spray`, `fs_spray`):

- **Falling water is water steeper than 14 degrees**, by the slope of its own face: the face
  now leans out as far as its foot stands from its lip (a straight sheet down a sloping cliff),
  and its normal says so. It is white by how steep it is: from about 60 degrees a fall in
  full, gentler faces (the stream's long steps in the Spring's hollow) rapids with a quarter
  of the white. Rejected: every face upright with a level normal, as it was (the stream's long
  steps came out as white wedges: a face that runs 10 m out over a 1 m step is not a fall).
- **Down the face**, streaks of white run down at 6 to 8 m a second over dark glassy water
  (two noises stretched along the fall, 20 and 10 units across, by how far round the body's
  outline the face is, so that neighbouring faces run on); more of it is white as the water
  goes down, most of it 10 m under the lip or at the foot of a lower fall, dark threads left
  between. White water is lit as level ground is, whichever way the fall faces. Rejected: the
  white by the share of the way down alone (a 1 m weir and a 30 m fall alike), and white over
  the whole lower half (a white board, no water in it).
- **The pool broken at its foot**: a band of the lower water's surface out from the foot (half
  the fall's height, 1.5 to 7 m), 3 cm over it, and a wing either end half as wide, fading to
  nothing; it boils white by two noises, the white thinning out with the distance from the
  foot to the water's own colour at its edge, so that the band has no edge on the pool. Where
  two falls meet, one's band covers the other's wing. The white is never more than the band's
  cover times the boil (amended the same day, after the review of V29: the band at the foot of
  the stream's rapid was a hard white rectangle), and rapids break the pool a third as much
  as a fall.
- **Spray at the foot**: crossed sheets at points along the foot (one to 6 m of fall, one
  sheet along it and one across), as wide as the band and as high as six tenths of the fall
  (2 to 12 m), seen through, thickest low in the middle and gone at every edge, rising and
  billowing, lit as level ground and fogged as the land is. None over a step under a metre or
  over rapids; drawn to 1 km, after the sky and everything solid (`Drawn::draw_sky`), a draw
  for each tile that holds spray in view.
- **What it costs**: a fall's face two triangles as before, its band and wings six, its spray
  four triangles a point; the solids' pipeline the same (water is told apart by the last byte
  of its normal, a fall's length in half metres in its paint's last byte, which water wears no
  tile in). The block has the seconds since the land was opened (an hour round). Still water
  is drawn as it was.

### 15.9 Water that reads as water (2026-12-27, G23)

Running and standing water was one opaque colour from bank to bank, and where it met the
ground the edge was a knife's line along its outline's straight runs (WORLD.md 8: "no wave,
no reflection, no colour by depth"). A valley body's outline is its level's contour on the
4 m cells (WORLD.md 2.3), so the bank is where the depth comes to nothing. What holds
(`land.rs` meshes and `Drawn::beds`, `land/water.rs` `Shores`, `land.wgsl` `fs_water`):

- **The bank.** Water is seen through: a run of its own in each tile's solid mesh (the
  surfaces, then the white at the falls' feet), drawn after everything solid and the sky,
  over what is there and into the depth (`Drawn::draw_sky`, a draw for each tile with water
  in view); a fall's face stays with the solids. Its own colour is as much as the water
  between the eye and the bed holds: `1 - exp(-2.4 × path)`, the path the depth in metres
  over the view's slant (bent by the surface: halfway to straight down), and nothing at all
  where the bed comes up to the level, so the bank has no line; the line wavers by 5 cm by a
  slow noise. The depth is the level over the bed the ground is drawn with: a tile that
  draws water keeps its nodes' heights (the ground vertices' own, 8.5 KB a tile), and within
  1 km of the eye they are in a picture of 16-bit texels, 64 tiles' blocks (0.5 MB), read by
  the same two triangles a cell as the ground's. Past 1 km, or with no slot free, the water
  is drawn as deep (as it was).
- **The wet ground beside it** is darker and a little cooler (0.56, 0.58, 0.63 of its
  colour): a ground vertex of the two finest steps says how wet it is in the top three
  bits of its paint's last byte (the steep rule's entry kept in the four below it: the
  table has eight), in full in the water and at its edge, less as it lies farther from the
  nearest shore (to 3 m) and higher over that shore's level (dry from 0.8 m). The bed
  seen through shallow water is wet ground too.
- **Running water runs** (the stream's reaches, the race, the head reach, the rivers and
  brooks, by their keys): each such body flows from the highest body above it whose outline
  comes within 16 m to the highest below it, and a water vertex carries its velocity (the
  run of the bank nearest it, a bank across the way passed over, signed the way the body
  flows) in the place a solid's tile repeats go. Its speed is 0.35 m/s plus 12 times its
  fall over that way, held to 0.3 to 1.6, times 4.5 m over its width (0.7 to 1.5): about
  2 m/s in the Spring's steep 4 m channel, 0.8 by the mill, 0.35 in the City's river.
  Lighter threads ride on it, faster as it is faster: a noise read three times a metre and
  a half apart up the flow and averaged, in two phases each carried along for two seconds
  and faded into the other, so that no line shears where the speed changes; a thread is
  where the surface is ridged and gives back more of the sky, white only in fast water. The
  rapids' and the falls' white (15.8) is kept.
- **Still water** (the mill's pond, the fishpond, the Spring's pool, the lake, the sea) has
  a slow ripple. Every surface gives back the sky by the angle it is seen at (Schlick's
  0.02 to 1: pale and nearly all sky at a glancing look, deep looking down), the sky's own
  two colours and its haze by the ripple's slope, and the sun in glints off the ripple; the
  ripple and the threads fade where a pixel covers more than 20 cm of the surface, where
  they would only shimmer. No reflection pass, no second draw of the world.
- **The stream's steps follow the bed.** A weir's foot stands out as far as a straight
  sheet must to clear the bed's ramp (15.8; WORLD.md 8, K8), so a 1 to 2 m step of the stream
  hung a sheet up to 20 m long, nearly level, opaque, over the reach below it and its banks:
  the long flat facets by which the stream stepped down. A step no higher than 3 m whose
  foot stands out is now drawn in strips of at most 1.5 m out from the edge (at most 16):
  each strip's water a 19 cm film over the lowest ground across it, between the two levels
  and never rising, so the water runs down the ramp and the banks, higher than the film,
  hide its sides. A strip gentler than 14 degrees is running water (seen through, running
  out from the edge at 1.5 m a second, 15.9 above); a steeper one falls, its streaks running
  on from strip to strip; the white at the foot is as it was. A higher fall (the Spring's)
  and an upright weir are one face as before. Falling water's glassy part between the
  streaks gives back four tenths of the pale sky (an opaque dark plate among the new water
  read as a board). Nothing was added to the land's files: the client already asks the
  ground about every fall (`falls_in`).
- **Amended the same day, after the orchestrator's review of the steps' frames.** The mill's
  pond at a glancing look was a near-white sheet under a mid-blue sky: the sky given back is
  now the sky's own colour at the mirrored view's height (not the haze at the horizon's foot),
  and never more than 0.65 of what is seen, so the water's own colour stays in it. The
  Spring's fall had lost its streaks to the sky on its glassy part: that is 0.15 now, and only
  between the streaks; the lip breaks white in tufts over its first metre; each spray sheet
  reaches 1.5 m past its share of the foot, wider than the fall. A step's strips showed as
  plates where the bank is low: each strip holds only as much of the edge's width as the
  ground under its height allows about its lowest point (looked for in 16 steps across), all
  of them are seen through, and a strip fades to nothing where it stands 0.45 to 0.8 m over
  the ground under it. Still open: a few upright faces of the old kind beside a sill in the
  Spring's steep reach (V29), where a reach's cut edge runs on over its bank.
- Rejected: the threads by a noise turned to the flow (read 100 km from the land's origin,
  a turn of the way by a hair moved it a cell: pixel noise); the speed carried along without
  phases (the lines sheared into knots within a minute where the speed changes); a white
  thread over every flow (the pond's race read as foam).
- Rejected: the water's colour by a depth carried in its vertices (an outline's corners
  are all on the contour, depth nothing: the water would need cutting into the 4 m cells,
  some 200,000 for the lake); a copy of the frame's depth to read the bed by (a second
  target, and WebGL2 cannot sample the depth it draws into); new land data (none needed:
  the heights and the outlines say it all).

## 16. Scenery drawn (2026-12-24, the start-phase campaign, WLD-5)

The maps have stood their props since the town and the dungeon were built to their plans
(`gm_prop`, BUILDING.md "Props"; the models and their table, CONTENT.md 14), and no client
drew one: a player saw the boxes that make a crate solid, in a plain texture. This section
is the client drawing them.

### 16.1 What is drawn

- **Every `gm_prop` of the map**, as its model of the world's pack
  (`<assets>/built/content/world/scenery/<key>.gmm`), where the map stands it: its foot at
  the entity's origin, its front (+X) turned by `angle`, scaled by `scale`. After the world
  and before the bodies, in the world's pass, opaque, into the depth.
- **Never waited for.** A prop whose model has not arrived (a browser fetches them) or
  which the pack lacks is not drawn; the lack is logged once.
- **`when`.** A prop with `when "open:<zone>"` is drawn while the character may travel
  there, one with `locked:<zone>` while it may not: the Arena Gate's raised portcullis and
  its chained one stand in the same place. What is open is `Renderer::scenery.open`, set
  from the journey the zone sends (`Journey::bound`: the arena asks for the rite). Until a
  zone has said, nothing is open: offline, behind the front screens and for a new
  character the gate is chained.
- **`tier "detail"`** (dressing a place reads without: sacks, rubble, a bucket): from
  3,072 units on a GPU, 384 on a processor, never on a phone (16.3).
- **Signs.** A signpost's boards are part of the map or of its model; the words on them
  are the interface's (`gm_sign`), not drawn here.

### 16.2 How a prop is lit

A prop takes **the map's own baked light where it stands, read once when the map is
loaded**, under **the pass's key light**, the bodies' own arithmetic:

- *The light.* Fourteen points in two rings about the prop's foot (24 and 56 units out,
  12 up), each cast straight down to the ground it finds; points in the rock are left
  out; the darkest third of what the rest read is dropped and the mean of the others,
  doubled as the lightmap is (`lightmap_scale`), is the prop's light, no brighter than a
  body may be (1.6). Rings and not the point under the prop, because under the prop lies
  its own baked shadow (its `shadowed` box); the darkest third dropped, because that is
  where the shadow falls and where a wall's foot is dirtied by the bake. **No floor**: a
  body is never darker than 0.35 so that a silhouette stays readable; a crate in the
  dungeon's dark is as dark as the floor it stands on.
- *The key.* `0.45 × fill + 0.55 × wrap² × key` with `wrap = 0.5 + 0.5 n·key_dir`
  (characters.rs): the direction of the baked sun in a map that has one, the old "high,
  a little front and left" in one that has not. A cloth, a leaf, an awning is one layer
  seen from both sides: the side away from the normal is shaded with the normal turned.
- *The atlas* already holds each model's own occlusion (CONTENT.md 14.2): the underside of
  a table is dark by its paint.
- *Fog* per vertex, as on bodies.
- *Shadows.* A prop's shadow on the ground is the map's (its `shadowed` and `shadow_only`
  boxes, baked): the client draws none, and a body's disc lies over it as over any
  ground.

Rejected: the lightmap's texel under the prop (its own shadow: every solid prop would be
dark); a light per vertex (fourteen casts a prop at load are nothing, some thousands a
prop are a hitch on a zone change, and a prop is small beside a lightmap's 16 units a
texel); a light grid (ericw-tools writes one into a BSPX lump the crouched hull's merge
refuses, BUILDING.md); a light that follows the frame (nothing moves a prop, and the
lightmap does not change).

### 16.3 How it is culled

Every frame, for every prop, in this order (a few hundred tests of a few numbers each):

1. **The eye's leaf.** When the map is loaded each leaf gets a row of bits, a bit a
   prop: set when the leaf's PVS holds any leaf the prop stands in (five heights over
   its foot up to 240 units, and a ring at the lowest: a pine shows over a roof though
   its foot is behind the house). The eye's leaf is found in the client's own copy of
   the world's tree. From the rock (leaf 0) everything is seen, as the world is.
2. **`when`** (16.1).
3. **Reach**: how far the adapter is asked to draw it from.

   | Adapter | A prop | A `detail` prop |
   |---|---|---|
   | a GPU that samples BC | 8,192 units (the far plane) | 3,072 |
   | a GPU that samples ETC2 and not BC (a phone) | 4,096 | never |
   | a processor playing the GPU (lavapipe, a browser's software GL) | 10 times its own radius, at least 768 and at most 3,072 | 384 |

   The plan's rule for a processor was a flat 1,024 units. By size instead, because the
   processor's cost is triangles and a thing's worth is its silhouette: a barrel is gone
   at 24 m, a tree stays across a square. (A first setting, 16 radii and at least 1,024,
   drew 20,080 triangles of props from the Yard's arrival, against the world's own 13,113;
   16.6.) A prop with a `when` is outside this rule and drawn from as far as the
   adapter draws anything: it says how the world stands, and on a processor the Arena
   Gate read as open from the market, 1,200 units off, with its barred grille cut.
4. **The view**: the ball that holds the model against the six planes.

What is left is written to the instance buffer (when it differs from the last frame's)
in the order of the map's models, so each model is one run of it.

### 16.4 The code, and the backends

`scenery.rs`, `scenery.wgsl` (after `globals.wgsl`, as every world shader). One pipeline
(and its two-sided twin: the kits' models are all two-sided), two vertex buffers: the
model's `.gmm` vertices as they are (the bones unread), and the instances, 64 bytes
each: three rows of the matrix that takes a stored vertex to the world (the prop's turn
and place times the model's size along each axis, so the model needs no uniform of its
own) and the light. One `draw_indexed` a model with its run of the buffer bound from its
start: no first instance, which not every backend has. Nothing a backend lacks: instanced
arrays are WebGL2's own; no new texture format (an atlas goes up as BC1, as ETC2, or
decoded without its largest level, by `Characters::upload_chain`, the bodies' path).

`Renderer::new`, `set_world`, `render` and `render_with_doll` kept their signatures:
`Renderer::scenery` is public, `scenery.prepare` reads the eye and the planes out of the
view-projection, and the load sites say `scenery.set_map(&gpu, &bsp, base)` after the
world is set (`app/window.rs` twice, `headless.rs`). Natively a model is read when the
map is set; in a browser it is fetched (`<key>.etc.gmm` where the GPU wants ETC2, then
`<key>.gmm` when the site has no such file: a cutout has no variant) and goes on the GPU
one a frame. The files are not named in the bundle's manifest, so a fetched one is held
to the strict reader alone and not to a hash; the world's own manifest (the texture
pack's) is where that belongs.

`--no-scenery` draws none (what the props cost is measured by difference); a bench ends
with `scenery: props= models= instances= triangles= draws=` (the map's props, the pack's
models on the GPU, and what the last frame drew).

### 16.5 The maps

Both generators wrote, while nothing drew a prop, a seen brush where a solid model stood
(the dungeon its row's own boxes in a texture; the town a core in each solid model) and
small brushes for what has no box (a torch's arm, a bowl's coals, a bedroll). With the
models drawn these showed through every open thing, a rack's frame, a table's legs, a
cart's bed, so both have `SCENERY_IS_DRAWN` on now and the town and the dungeon were
generated and compiled again (the pinned tools, one thread): the boxes and the cores are
the same brushes in `trigger`, solid and shadowing as before and unseen; the dungeon's
small stand-ins, which were to see and never to stop anybody, are gone. `map check`
finds the same nav graph in each as in main's map (the town 3,916 nodes from 137 spawns,
the dungeon 2,819 from 10) and `gm-ai`'s map tests pass on them. The town is 859,664 +
419,264 bytes (main's 861,692 + 424,988), the dungeon 311,968 + 273,476 (371,812 +
282,800). The arena, the vocabulary's ground and the test room were compiled again in
the same sitting and came out byte for byte main's.

What is still made of brushes in the town is the town's own choice and stays so until
its generator places the models: the well and its roof, the signposts, the market's
stalls, the anvil, the long rack, the fence of the range, the lanterns (BUILDING.md,
"The town"). The pack has `well_roof`, `signpost`, `stall`, `anvil_log`, `fence`,
`lantern` and `lantern_post` for them (CONTENT.md 14.5).

`gm-tools map gen-props` writes a court with every model of the table in rows, each
with its row's colliders, the hanging ones on a wall and the altar's cloth on its
block: not a game map and not committed; `map build` it to look at the whole pack in
the client or to bench it.

### 16.6 Looked at, and measured (2026-12-24)

Looked at on 1080p captures of the release client: offline on the iGPU, main's maps
without props beside this (`/mnt/nvme/gm-build/campaign/shots/wld5/textured/`:
`before/`, `after/`, `pairs/`, five sheets; a few on the software GPU,
`after-software/`), and in a stage with the town's people in it, which draws on the
software GPU (`online/`: the Yard, the Square, the market's street and a stall's
counter, the smithy, the Dungeon Gate). The same views before the world had its tiles
are one directory up, with the court of all 45 (`props/`). The views: the town from the
Yard's arrival, the racks, the Yard's north side, the Square, the tavern's table, the
market, the lane with the cart, the smithy, both gates and the altar; the dungeon's
camp, gate, Hall from both ends, shrine, the Warden's Chamber and its altar.

- The racks' weapon stands were wooden blocks and are stands with two swords and an
  axe leaning in them; the cart was a floating slab and is a cart on its shafts; the
  Hall's cover was two plain boxes and is two tables on their sides; the Arena Gate's
  mouth was open and dark and is barred, chained and locked; the Dungeon Gate has its
  portcullis up in its mouth and its braziers. The camp has barrels, a stack of crates,
  sacks, bedrolls and a ring of stones; both altars their cloth, chalice and candles.
- **Lit**: a prop in the Hall is as dim as the Hall, the camp's by the fire warm, the
  Yard's in the sun bright, the tree in the tavern's corner in the house's shade and
  nearly black against the pale paving there. Pale things (the rubble at a pillar's
  foot, a sack) stand out of a dark floor more than the floor's own stones do: their
  paint is pale, and their light is the mean of a ring 56 units wide, not their own
  spot's.
- **Nothing floats or sinks** in the views taken, and nothing faces away from where a
  body comes from.
- **Fog**: the Hall's far crates take the wall's tint behind them on the GPU (the
  world's fog by pixel) and on the software GPU (by vertex, LOOK.md 14.6), side by side
  in `fog-hall-software-before-after-gpu.png`. A prop's fog is by vertex on both: its
  triangles are small.
- **Shadows**: the solid props' baked shadows lie where they did (the boxes are the
  same): a soft patch under the cart, the crates and the racks. Props of the `detail`
  tier and the hanging ones cast none. Beside a body's disc: not judged, no capture has
  a body standing at a prop's foot in a dark room.
- **The bare tree** from close by was shards and black slivers; it was baked again
  (CONTENT.md 14.6a) and reads as a dead tree, a crude one at arm's length.
- **A stall** reads as a stall with its seller behind the counter, and is the town's
  own brushes: posts, a plain cloth and a plain counter (16.5).

Counted (the `scenery:` line), on a GPU and, after the comma, on the software GPU:

| View | Props drawn of the map's | Their triangles |
|---|---|---|
| town, the Yard's arrival | 35 of 44, 8 | 44,723, 17,439 |
| town, the Square | 18, 2 | 20,801, 4,449 |
| town, the market's street | 5, 5 | 5,647, 5,647 |
| town, the Dungeon Gate | 9, 9 | 8,503, 8,503 |
| dungeon, the Hall | 14 of 55, 5 | 15,158, 4,694 |
| dungeon, the Hall from its far end | 35, 7 | 33,563, 8,107 |
| dungeon, the camp | 14, 8 | 12,962, 8,986 |
| the court of all 45 | 41 to 44, 14 to 16 | 46,148 to 50,074, 15,328 to 18,413 |

The town's 44 props are 52,972 triangles in all, of 19 models; the dungeon's 55 are
56,599, of 15.

**The frame, by difference.** Headless with the release client, turn about, "main"
being this client with `--no-scenery` on main's maps (their boxes drawn as brushes:
what main draws): the median of each run's median frame, 600 frames a run on the iGPU
with the camera sweeping 200 degrees from the view named, 150 on the software GPU. The
quiet sitting was before the world had its tiles (the scenery's code the same but for
the gate's reach, 16.3); the machine was never quiet again that day, and the sittings
on the tiled maps are given for what they are.

| Median frame, ms | Main | This |
|---|---|---|
| iGPU (RADV Renoir), 1920×1080, quiet machine (load 3), 7 runs: town | 0.510 | 0.571 |
| dungeon | 0.422 | 0.474 |
| town with 48 bodies | 1.762 | 1.913 |
| the court of all 45 (against the court without) | 0.428 | 0.651 |
| the same on the tiled maps under load 360 to 430, 5 runs: town | 3.564 | 4.056 |
| dungeon | 3.473 | 3.622 |
| town with 48 bodies | 7.162 | 6.535 |
| Software GPU (lavapipe), 1280×720, quiet (load 3 to 14), 3 to 4 runs: town | 11.3 to 17.2 | 14.4 to 15.2 |
| dungeon | 8.3 to 8.8 | 9.5 to 10.1 |
| the court | 7.0 to 7.3 | 11.3 to 12.1 |
| the same on the tiled maps under load 135 to 180, 4 runs: town | 52.1 | 62.5 |
| dungeon | 51.6 | 52.3 |
| the court | 39.4 | 55.0 |

Read: on the iGPU the props of a view cost 0.05 to 0.06 ms in either map, 0.15 ms with
a crowd of 48 in the town, and all 45 models at once 0.22 ms; under load the difference
is lost in the noise. On the software GPU the town's frame is about 3 ms dearer by the
quiet runs paired (15.0 against 12.0; `[art]`'s `max_software_frame_ms_720p` is 40),
the dungeon's 1.2 ms, the court's 4.6 ms: a quarter more in the town, a fifth under
load (10 ms of 52, where main's own frame is past 40 for the load). With 48 bodies the
software frame is 100 to 120 ms quiet either way and the props are not seen in it. A
first reach for the processor (16 radii, at least 1,024 units) measured the town at
40.3 against 53.0 under load 55 to 90: that sitting says little of either number, and
the reach was cut on the count of triangles alone (20,080 from the arrival, then
14,775; 17,439 with the gates' grilles drawn from afar).

**The browser builds** (the town offline from the Square, 1280×720, 24 s a run, three
runs each way turn about, `?no-scenery=1` against none, on this branch's maps, where
"without" draws neither boxes nor props; load 135 to 180):

| Mean frame, ms | Without | With |
|---|---|---|
| WebGL2 on Chromium's software GL | 415.3, 430.0, 415.5 | 389.9, 539.1, 569.8 |
| WebGPU on the iGPU, held to the display's rate | 17.6, 18.8, 18.1 | 19.4, 18.8, 17.9 |

Both draw the props (`textured/web/`: the tree, the tavern's table, the Arena Gate's
grille across the Square): 5 draws more a frame on the software GL (the processor's
reach), 15 more on WebGPU. The WebGPU page runs at the display's rate either way. The
software GL at two frames a second on a loaded machine is a third slower with the
props in two runs of three and faster in one: a cost of the order the desktop's
software GPU shows, not measured better than that.

**Bytes** (CI's `sizes` job, this branch merged into main 9f68916 against main
9f68916): the native client 11,069,672 against 11,020,584 (+49,088); the WebGPU wasm
1,715,593 against 1,684,468 (+31,125; packed +10,409); the WebGL2 wasm 3,699,624
against 3,667,434 (+32,190; packed +8,570, of a cap of 4,194,304); the page's
JavaScript +14 bytes a build. The pack's weight is CONTENT.md 14's and did not change
but for the tree (14.6a): the town's 19 models are 1,239,569 bytes on a desktop
(1,175,731 where the ETC2 files are taken), the dungeon's 15 are 714,565 (673,401).

### 16.7 Not done, and rejected

- **A prop's own shadow.** A solid prop shadows by its collision boxes, baked into the
  lightmap: a box's shadow under a cart, none under a `detail` prop or a hanging one. A
  disc under each, as the bodies have, was not drawn: under a crate it would lie on the
  baked shadow, and a bench against a wall wants none.
- **Light across a prop.** One colour a prop: a fence half in a house's shade is all the
  mean of both. A second sample for the far end of a long one, or the light by vertex,
  when one is seen to be wrong; the lightmap is read once at load and never again, so a
  light that changes (there is none in a map yet) would not reach a prop.
- **Levels of detail and impostors.** 1,500 triangles a prop and the reach are the whole
  of it; the software reach is cut by triangles counted, not by a second mesh.
- **The gate's other zones.** `when "open:<zone>"` is honoured for any zone, and the only
  zone the client knows open is the arena (`Journey::bound`, START.md 5). Offline, in a
  replay and before the zone has said, the locked state is drawn.
- **A sign's words.** A `gm_sign` is an entity of the interface (its `text` a key of the
  words) and draws nothing here; the town's signposts are brushes, and when its
  generator places `signpost` and `sign_hanging` they are props like the rest.
- **The models' hash.** A fetched model is held to the strict reader and its size, not
  to a hash: the files are not in the bundle's manifest (16.4).
- **Sorting by depth** was rejected: cutouts discard, nothing blends, and the draw order
  is the pack's key order so the instance buffer is written once a frame in one pass.
- **One buffer for every model's vertices** (a single bind, base vertices) was rejected:
  WebGL2 has no base vertex without an extension, and 19 binds a frame cost nothing
  measurable (16.6).

### 16.8 What a distant tree becomes (2026-12-25, W12; amended the same day, W12b)

A tree of the valley (CONTENT.md 14.6d) is drawn in three bands, by the distance from the
eye to the instance's foot, the same instance (origin, yaw, scale) in each (this amends
16.7's rejection of levels of detail, for trees only; confirmed by the architect on
2026-12-25):

| Band | A GPU that samples BC | A phone (ETC2) | A processor playing the GPU | What is drawn |
|---|---|---|---|---|
| Near | to **7 × the instance's height** (its row's `maxs` z × its scale; the oak at scale 1: 107 m), at most 150 m | to 40 m | to 24 m (768 units) | the tree's model, a cutout |
| Middle | from there to 2.4 km | 40 to 128 m (4,096) | 24 to 96 m (3,072) | its far crown, `<key>_crown`: opaque, one-sided, through a pipeline without `discard` |
| Far | beyond 2.4 km | beyond 128 m | beyond 96 m | the wood's canopy shell, made by the generator: not drawn inside the middle band |

A GPU's middle band was 600 m (W4's); the architect set it to 2.4 km on 2026-12-25, when the
land's drawing of trees measured that a GPU hardly notices the band's length (inside the
pair's densest wood the integrated GPU took 1.09 ms against 1.02) and that at 600 m a wood a
kilometre off is a thin strip of floor. The bush and the fern have no crown: they end with the
near band (the bush at the trees' near distance on each adapter, the fern at its `detail`
reach).

**Decided on 2026-12-30, not built (board cards TB-204, TB-211): the bands when the valley is
forest by default.** `docs/WORLD.md` 16, "The forest's count", has the count and the measured
frame the forest starts from. The table above stands until the forest's first rough cut is
measured; then, by that measure and not before: the middle band is shortened where a wood's
canopy shell can stand in for its crowns; the understorey gets a light bush; and a giant of
40 to 50 m has a near band of its own (seven of its heights, about 315 m, with no cap of
150 m) and a crown of more than 72 triangles beyond it. Built 2026-12-31 (board card TB-261),
the giant's near band only: on a GPU a model whose key ends in `_giant` gives way to its crown
at seven of its heights with no 150 m cap (`Bands`, `Shape::cap`; a CPU keeps its own band);
its crown, of 168 triangles, is the pack's `oak_giant_crown` and `lime_giant_crown` at the
giant's true size. It adds 192 bytes to the native client and 207 and 192 to the WebGPU and
WebGL browser builds' wasm (their packed sizes 352 and 499 bytes smaller); at most ten
giants' 3,000 triangles each are drawn farther.

At seven heights every tree is about 100 pixels tall on a 1920×1080 frame, whatever its size,
and there each crown is set to cover its tree's pixels and give its light (CONTENT.md 14.6d:
within 1 % and 2 % on the mean of a front and a back light, within 2.2 % and 1.6 % at the
scatter's ends). Since 2026-12-25 a cutout keeps its leaves' share at every mip level
(MODELS.md 5), so a model no longer thins to its branches beyond the switch: at 300 m a
broad-leaved tree's crown covered 2.5 to 3.4 times its pixels and covers 0.9 to 1.4 times now,
which matters where a model is drawn far: in a map, which draws every model to its far plane
and switches nothing, and for scenery that has no crown. At the switch itself the trees look
as they did. **The change still shows on a pair side by side**: a ragged outline with sky
through it gives way to faceted lumps with straight edges and flat planes of light, and a
crown's trunk is one straight pole where an oak's twists and forks
(`W12b-switch-7h-after-new-crowns.png`); a single tree at 100 pixels, walked towards, is the
change to watch for. A switch scattered by a tenth from tree to tree (a hash of the instance)
keeps a wood from changing along a line.

**The pines' crowns are cones** (2026-12-25, W14; CONTENT.md 14.6e): `pine_a`, `pine_b` and
`pine_c` give way to three stacked cones fitted to their needles, not to lumps (four lumps of
a pine read as stacked blobs, bulkier than the tree and round from 300 m); at seven heights a
pine's crown covers its pixels within 1.2 % and gives its light within 2.5 % on the mean of a
front and a back light (`W14-switch-pines-7h-cones.png`). What still shows side by side is a
crisp outline of three tiers for a ragged one, and one flat green a tier: a flat crown's light
moves in BC1's steps of about a tenth, so it is set to the nearest step.

What a view draws (a closed wood of one tree per 120 m², the 107.5° of 16:9, the trees' mean
2,200 triangles a model and 72 a crown, the edge band's bushes not counted, the middle band at
600 m): on a GPU 78 models and 2,720 crowns, about **370,000 triangles**; on a phone 12 models
and 115 crowns, about 36,000; on a processor 4 to 5 models and 67 crowns, about 15,000.
Measured on captures (`scenery:` line): inside a wood at eye height, 60 instances and 87,760
triangles in 96 m; a wood of 96 × 192 m from a ridge 300 m off, 371 instances and 468,576
triangles with models, 214,560 with the trees as crowns, of which the edge band's 253 bushes
are about 207,000.

The canopy shell's colour: the crowns' paint averages 42 52 29 (sRGB) over the oaks and
broadleaves since they were set anew (44 53 30 before), lit as a crown is.

Rejected: billboards (cutouts again, a picture a tree and an angle); W4's near band of
150 m on a GPU (until the mips kept the leaves' share, at 150 m the broadleaves kept half
their pixels and the switch was a tree's branches turning into a crown; and inside a wood of
the designer's pine the integrated GPU took 3.28 ms with it against 2.49 at seven heights,
as the land's drawing measured); a fade between the two (blending, or a dither through
`discard`, which the middle band is there to avoid).

### 16.9 Doors and chests (2026-12-26)

`gm-client/src/fixtures.rs` and `app/doors.rs`. A `gm_fixture` (START.md 5, "Doors") is drawn by
the scenery's own pipeline: a rigid model a body and a part, at any matrix
(`Scenery::thing(model, matrix, light)`), one draw a model whatever stands how. The kind's row
says the parts and where each hangs; how far each is open is `gm_core::fixture::Fixtures::part`
at the tick the frame shows, so everybody sees one lid at one angle, and a client that arrives
later sees it at rest. A fixture's light is the map's about its foot, read once, as a prop's.
The scenes' player puts a key in the air by the same call.

**A state is told by light and by the leaves, not by a second model** (the designer's boards). A
chest that may be opened has a standing light over its lid (10 wide, 96 high, breathing over two
seconds, three glints rising in it), gold, the Warden's blood red; the lock of a door whose key
the raid holds shines once a second in the key's colour. Both are drawn from the states alone,
of `FxMesh`'s wall and glint. A guarded chest and an open one have none.

**Rejected**: a light of the fixture's own in the room (the map's light is baked); a door that
hides the room behind it from the potentially visible set (the leaves hide it by their depth;
what it would save is not measured).

## 17. The town's models (2026-12-24, the start-phase campaign, WLD-5b)

The first sheet with tiles, sky, people and props in one frame (16.6) showed what was
still a diagram: the town's own things, built of brushes before any client drew a model:
the well's roof, the signposts, the lanterns, the anvil, the long rack, the range's
fence; and the market's stalls, bare frames under a flat cloth, which are not the map's
at all but the client's, drawn for each stall a keeper opens.

### 17.1 What is a model now

| Thing | Model of the pack | Placed |
|---|---|---|
| the well's roof, windlass and bucket | `well_roof` | at the origin, turned a quarter, 1.45 times the pack's size: its posts stand where the well's did, 46 units either side. The ring of stone and the water are the map's still |
| a signpost | `sign_post` and a `sign_arm` a place it names (17.4) | four posts, nine arms |
| a lantern in a corner of the Square | `lantern_post` | three, 1.3 times, the lamp towards the well; the map's fire burns in the lamp (43 out, 96 up) where it burnt on top of the post |
| the tavern's sign, the smithy's | `sign_hanging` | 70 over the ground, out from the wall |
| the anvil | `anvil_log` | before the shed, its horn to the south |
| the smith's tools | `tool_rack`, twice | on the shed's back wall over the workbench (a `detail` model: not on a phone) |
| the Yard's long rack | `rack_long` | 180 units, its weapons to the south, between the two `weapon_stand`s |
| the range's fence | `fence`, eight lengths | 1.625 times: 104 units a length, 44 high as the fence was |
| a keeper's stall | `stall`, every third `stall_cart` | by the client, where a stall is open (17.3) |

Three models are new to the pack (CONTENT.md 14.6b): `sign_post`, `sign_arm`,
`rack_long`. What is brushes still: the well's ring, the hearth and the quench trough,
the range's butts and straw, the altar, the houses' awnings, the Yard's banners.

### 17.2 Nothing moved

A thing that became a model is built by the generator all the same, of the brushes it
was, with every face `trigger` (`unseen(..)` in `town/places.rs` and `town/yard.rs`,
which is `props::core_texture`): solid and shadowing as before, and not drawn. The
town's source has the same 4,213 faces on the same planes in the same order as before,
506 of them retextured, but for one brush: the anvil's log was a brush of the world and
is a detail now, because an unseen brush of the world cuts the floor it stands on and
leaves a hole. `map check` finds the nav graph it found on main, 3,916 nodes from 137
spawns; no spawn, tile, mark or light was added or taken away (the three lanterns' fires
moved into their lamps).

So the models fit the brushes and not the other way: a model is scaled to stand where
the brush stood (the well's posts, the fence's height), and where it does not fill the
brush a body meets what it does not see. One place does: **the anvil's iron** is 72
units long with its horn and the model 30; a body walking past it north or south is
stopped 15 and 27 units before the anvil it sees, at the knee. Cut to the model's length
the grid gained three nodes (3,919), so it was left.

### 17.3 A keeper's stall

The zone tells every open stall (`StallEntry`: its tile, the way its keeper faces); the
client drew a counter, four posts and a cloth of boxes for each. It is the pack's model
now (`avatars::stall_stand`, an `Extra` of `scenery.rs`): 1.15 times the pack's size, so
that the counter is at a body's waist, its middle 34 units before the keeper, facing
the buyer. Nothing of it is solid, as nothing of the boxes was: a tile is clear overhead
and the keeper walks to its middle.

- **Not five copies.** Two stalls of three are `stall`, whose two banners take the
  colour the stall's number gives (the six the boxes' cloth had); the third is
  `stall_cart`. The dye is the shader's: the banners are the one pure red of the stall's
  atlas (in linear light nothing else of it is past nine tenths red over green), and an
  instance with a dye has that red replaced, its folds kept. By trade it is not: a
  `StallEntry` says who keeps the stall and not what it sells.
- **The boxes are kept** for where the model is not drawn: before it has arrived (a
  browser fetches it), and on a processor beyond the model's reach (16.3: 768 units for
  a thing of its size), where a stall of 1,496 triangles would cost what the adapter
  has least of and a stall of 84 says as well that somebody sells there.
- **The counter's top is free**: a board of 66 units by 30, 32 over the tile's ground,
  its middle 34 units before the keeper (the cart's the same height, 127 long). A good
  shown on a stall stands there.
- **Its light** is its tile's: the light of every tile of a map's `gm_stall_grid`s is
  read when the map is loaded, as a prop's is.

`--stalls N` (headless, offline) opens N stalls on the market's first tiles, to look
at a market street and to measure it; with `--stall-boxes` they are the boxes.

### 17.4 A signpost, and where its words go

A signpost is a `sign_post` (96 units and a cap) and one `sign_arm` for each `gm_sign`
at it, in the entities' order: a pointed board 40 units long and 10 high, on edge, 1.6
thick, from 2 units off the post's axis the way the sign's `angle` points, its foot
`80 - 12 i` units over the ground for the post's `i`th sign (`places::arm_foot`). So the
words of the `i`th `gm_sign` at a post belong on a rectangle of 40 by 10 whose middle is
22 units from the post along `angle` and `85 - 12 i` up, read from either side. The
entity and its keys are what they were (`origin` at the post, `text`, `angle`).

### 17.5 A tall thing's light

A prop took the light of the ground within 56 units of its foot (16.2), and the tree in
the tavern's corner, its foot in the house's shade and its crown over it, stood nearly
black against the pale paving. A model that a ball of more than 96 units holds (the
trees) takes the light of rings 56, 112 and 176 units out instead, the darkest third
dropped as before. Nothing else changed: a crate in the dark is dark.

### 17.6 Looked at, and measured (2026-12-24)

Looked at on 1080p captures (`/mnt/nvme/gm-build/campaign/shots/wld5b/`): a stage with
the town's people, main's town with the stalls as boxes beside this
(`sheet-online-1.png`, `sheet-online-2.png`; the stage draws on the software GPU, so a
stall beyond 768 units is boxes in both), and offline on the iGPU with eight stalls open
(`sheet-offline-1..3.png`): the market's street from the Square, a stall's counter with
its seller, the well, a signpost, the anvil, the smith's tools, the rack, the range, a
lantern, the tavern's sign, the Yard's arrival, the Square.

- **The market** was frames under a flat cloth and is stalls: a counter of planks at
  the seller's waist, a canopy over it, banners in the stall's colour, every third a
  cart. A seller stands behind each, and nothing is on a counter yet.
- **The well** has a tiled roof, a windlass and a bucket over the same ring; **a
  signpost** is a post with pointed boards that lie where its signs point; **the anvil**
  is an anvil on a log where a grey slab on a block was; **the rack** holds blades, axes
  and staves between its two stands; **the fence** is a fence.
- **Lit** as the rest: the anvil and the tools in the shed's shade are dim, the tools
  nearly lost against the wall; the stalls take their tiles' light.
- **Weak**: the stalls are small on tiles of 128 (2 m of counter, as the pack made
  them for bodies of this size); the canopies are all the kit's brown; the lantern is a
  dark cage until its flame is drawn (offline captures have none); on the software GPU
  the far end of the market is boxes still.

Counted (the `scenery:` line; eight stalls open; props drawn and their triangles):

| View | Main, GPU | This, GPU | Main, software | This, software |
|---|---|---|---|---|
| the Yard's arrival | 35, 44,723 | 72, 74,383 | 8, 17,439 | 13, 19,076 |
| the Square | 18, 20,801 | 36, 34,938 | 2, 4,449 | 11, 6,249 |
| the market's street | 5, 5,647 | 14, 23,469 | 5, 5,647 | 13, 21,973 |

The town has 75 props of 28 models, 66,367 triangles in all (44 of 19, 52,972), and
the two stalls' models besides. Eight stalls are 16,345 triangles where they were 672
of boxes: three carts of 2,955 and five stalls of 1,496.

**The frame, by difference**: this client both ways, turn about, main being main's
town with `--stall-boxes`; eight stalls; the median of each run's median frame. The
machine was at load 130 to 150 throughout (main's arrival took 97 ms on the software
GPU where the quiet sitting of 16.6 had 12, on the maps before their tiles), and no
quiet sitting was to be had.

| Median frame, ms | Main | This | Paired |
|---|---|---|---|
| Software GPU (lavapipe), 1280×720, 4 runs: the market's street | 92.0 | 111.7 | +20.6 |
| the Square | 71.7 | 84.0 | +9.7 |
| the Yard's arrival | 97.1 | 101.6 | +3.7 |
| iGPU (RADV Renoir), 1920×1080, 5 runs: the market's street | 3.65 | 3.91 | |
| the Square | 2.80 | 2.30 | |
| the Yard's arrival | 2.90 | 3.33 | |

Read: on a processor the market's street, the heaviest view the town has, is a fifth
dearer with eight stalls of models in reach; the Square a seventh; the arrival hardly.
By the quiet sitting's measure of the town (12 ms a frame, 16.6) a fifth is two to
three milliseconds of a budget of 40, but that is reckoned, not measured: the town was
not measured quiet on the tiled maps, before or after. On the iGPU the runs differ
among themselves by more than the two towns do. If a gate ever says the market is too
dear on a processor, the carts are the first to go: three of them are more than half
the stalls' triangles.

**Bytes.** The clients (CI's `sizes` job, this branch merged into main aba66fa against
main aba66fa): native 11,085,800 against 11,063,112 (+22,688); the WebGPU wasm
1,706,814 against 1,697,571 (+9,243; packed +2,623); the WebGL2 wasm 3,685,565 against
3,676,068 (+9,497; packed +1,597); the page's JavaScript the same. Streamed: the pack
is 48 models, 2,837,448 bytes on a desktop (2,739,900) and 2,359,840 in the 41 files a
phone may take (2,267,459). The town streams 30 models where it streamed 19:
2,040,099 bytes on a desktop (1,239,569), 1,697,951 on a phone (1,175,731; a phone no
longer fetches the models it never draws, which were 157,797 of that), 303,258 and
273,779 of it the two stalls. The town's map is 846,944 + 386,564 bytes (857,628 +
418,292: an unseen face has no lightmap). `[art]`'s world share on a phone:
**6,049,053 of 6,291,456** (main 6,000,997): 242,403 left where 290,459 were. (Both
on main aba66fa; with the title's map and its tile, which merged after, the share is
6,179,496: **111,960 left**.)

### 17.7 Not done, and rejected

- **A stall by its trade.** The colour is the stall's number's, as the boxes' cloth
  was: what a stall sells is not in `StallEntry`. A weapon seller's blue wants a field
  there (the wire's), or the hub's kind of keeper.
- **Goods on the counter**: another's work; the counter's top is left free and 17.3
  says where it is.
- **The stall's cloth** is the kit's brown under any dye: only the two banners take the
  colour. A dyed canopy wants the cloth marked in the model (a vertex's spare byte), not
  guessed from its colour: the canopy's brown is too near the wood's.
- **The anvil's iron** is longer than the anvil (17.2).
- **The lantern's lamp is unlit glass**: the pack's lantern has no glow of its own; the
  map's flame burns in it and lights the ground as before.
- **The range's butts and straw** are brushes still: `hay_target` is two bales and a
  shield, half the height of what stops an arrow there.
- **Words on the hanging signs**: the tavern's and the smithy's boards have no `gm_sign`.
- **A stall's shadow**: none, as the boxes had none; a prop the map does not place is in
  no lightmap.
- Rejected: **the pack's own `signpost`** for the town (four arms at right angles: the
  town's signposts have one, two and four arms that point where the places are, and the
  words would not lie on the boards); **cutting collision to the models** (the anvil:
  the nav graph moved); **stalls as models at any distance on a processor** (17.6).
