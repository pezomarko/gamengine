# RA5: review of "the effects are content" (`skills/fx-recipes`) before it is merged

Reviewer seat of team Abilities, 2026-12-25. Checkout:
`the checkout-review-abilities-2`, detached at fb74af6d. Range read:
`2f80db40..fb74af6d` (eight commits, 23 files, +6909 -366).

Status: FINISHED 2026-12-25 03:42 (started 02:50). The checkout was clean at the start
(`git status --short` printed nothing), was fetched once and detached at fb74af6d, and is
clean again: nothing was committed, fetched after that or switched. Every patch in
`patches/` applies alone to the clean checkout with `git apply` (checked with
`git apply --check`); after a run: `git checkout -- .` and remove the patch's new file.

## Judgement

**Merge.** Nothing found must be fixed before it. What the pull request claims holds where
it was checked here, by means of my own:

- **Nothing changes look, for a client that reads the bundle of its own build.**
  Seventeen frames at 1920x1080 (the gate's fight in the town with 48 bodies at frames 1,
  13, 40, 61, 100, 120, 121 and 240; the arena with 16 and 48; the town with 16; each kind
  of effect alone) are the same bytes by a client built here from an archive of 2f80db40
  and by the client of fb74af6d; the pin's numbers are the old code's (the pin of the
  first commit passes on the code of 2f80db40, and its numbers are the same at the tip);
  and the one path neither the pin nor the frames go through, the online frame telling
  the effects what each body acts, draws the same vertices to the bit for every one of the
  97 rows of the shipped content (R1).
- **The manifest's reader is robust.** Every one of the 19,604 prefixes of the committed
  manifest is refused; of 156,832 copies with one bit turned 17,394 are refused and 139,438
  are read and drawn, every beat of every recipe, without a panic in a build that checks
  overflow; a `like` that comes back ends; nothing divides by nothing.
- **The interpreter costs the processor 12 microseconds a frame more** than the code it
  replaced for the gate's 48 bodies (65 to 77 microseconds for the abilities' effects),
  which is 0.8% of the line of 1.5 ms and far under what the frame bench can see.
- The gate's change does what it says (the maker's harness, run here on the tip: the good
  run passes, the six scenarios with a failed run exit 1).

What is wrong is at the edges, and none of it is live with today's table:

| | Finding | Mark | Shown by |
|---|---|---|---|
| M1 | a client that reads no manifest draws nothing of a fight | a decision taken (architect, answer 6), shown here with its cost; the browser's cure FIX SOON | a picture at 1920x1080; `ra5_c1` |
| B1 | nothing bounds what one beat may draw: one recipe the check passes ends the client | FIX SOON (before a kit's table ships) | the real client: `Buffer size 469762048 is greater than the maximum buffer size`; `ra5_c3`, the check's test |
| G1 | the gate's proof that the fight was drawn is passed by the rings alone | FIX SOON (one line; before the gate's fight names a kit's recipes) | the gate's own lines over a stub: exit 0; the real client's bench line |
| B2 | a size by a bolt's speed is checked at 256 and drawn at 900 to 20,000 | FIX SOON (before a kit writes one) | `ra5_c4`: 320,000 units for the musket's |
| N1 to N12 | twelve notes | note | each by its test or its lines |

For the orchestrator: M1's cure is the web track's (the build's stamp on the manifest), B1,
B2 and G1 belong in the brief of this track's next package, which makes the first kit's
table live and lets the gate's fight act it.

## Findings

(most costly first. Paths are under
`` at fb74af6d unless they begin
with a slash; `patches/` is
`docs/abilities/review/RA5/patches/`; logs are in
`logs/RA5/`; pictures in
`gamengine-teams/captures/RA5/`. The tests named `ra5_...` are in
`patches/RA5-client-tests.patch` (run: `RA5_FORMAT10=FILE cargo test -p gm-client --locked
ra5 -- --nocapture --test-threads 1`, FILE being `git show
2f80db40:assets/built/content/manifest.gmc`) and `patches/RA5-content-check-tests.patch`
(`cargo test -p gm-content --locked ra5 -- --nocapture`). All of them pass: each asserts
the fault it shows. Their output is in `ra5-tests-final.log`.)

### M1. A client that reads no manifest draws nothing of a fight: no wedge, no slash, no bolt, no area, no spark  [a decision taken, shown here with its cost; the cure for the browser is FIX SOON]

- **What.** Before this pull request the effects were code and did not depend on the
  bundle. From it on, `Effects::know(self.content.manifest.as_ref(), pack)`
  (`crates/gm-client/src/app/online.rs:1305`) with no manifest gives `Book::default()`
  (`crates/gm-client/src/fx/recipes.rs:162-166`), `Book::find` then finds no look
  (`recipes.rs:342-356`), and every beat of every ability is silent to the eye: the wedge
  that says where a blow lands, the slash, another body's bolt and one's own, an area and its
  burst, the spark. The rings, the light on a struck body and the numbers stay (code).
  The pull request says so in one sentence (FEEL.md 9, AP8's item 6, `docs/FEEL.md:624`;
  LOOK.md 13.14, `docs/LOOK.md:1810`), the architect confirmed it (the maker's report,
  answer 6; the sound's sets made the same choice, `docs/FEEL.md:505`), and two of its tests
  assert it. What the proofs of "nothing changes look" cannot show is this case: the pin's
  stage was moved from `Effects::default()` to `Effects::shipped()`
  (`crates/gm-client/src/fx/pin.rs:50`), and the captures were taken with each client over
  its own bundle.
- **How it shows.**
  - The picture, 1920x1080, the gate's fight (48 bodies, `--crowd-fx all`, frame 40, the
    software GPU), both clients over a manifest they refuse:
    `gamengine-teams/captures/RA5/C1-manifest-refused-before-left-after-right.png`
    (left: the client of 2f80db40 over the manifest of fb74af6d; right: the client of
    fb74af6d over the manifest of 2f80db40; the whole frames beside it:
    `base-manifest11.png`, `tip-manifest10.png`). 803,057 of 2,073,600 pixels differ. The
    bench lines: `fx_tris_avg=17635.9` (before, manifest refused) against
    `fx_tris_avg=10776.0` (after, manifest refused: the rings). Logs
    `cap-base-manifest11.log`, `cap-tip-manifest10.log`.
  - `ra5_c1_a_client_without_a_manifest_draws_no_ability`: vertices of [wedge, slash,
    another's bolt, own bolt, area, spark and burst] over a short fight as the online
    frame asks for it: `[1980, 8304, 294, 786, 10080, 9654]` with the manifest of this
    commit, `[0, 0, 0, 0, 0, 0]` with the manifest of 2f80db40 and with none.
- **How a client gets there.**
  1. *A manifest of another format.* This pull request moves the format from 10 to 11.
     Each client refuses the other's manifest, and both say `not a manifest`
     (`ManifestError::Decode`), not `manifest format 10; this client reads 11`: the lists
     are appended and a field is added inside `AbilityEntry`, so the other format does not
     decode at all (logs above; the test in `crates/gm-model/src/manifest.rs:686` that
     shows the `Version` sentence encodes today's shape with yesterday's number, which no
     real manifest is: note N7). In a browser the manifest is fetched from a fixed address
     with a plain `fetch` (`crates/gm-client/src/content.rs:212-227`,
     `crates/gm-client/src/web/mod.rs:48`): it carries no stamp, and it is not part of the
     stamp either (`scripts/build-web.sh:49` hashes the wasm, the glue, the loader, the
     words, the page and the faces). WEB.md 5 (`docs/WEB.md:647-657`) says what follows
     where a server does not tell the browser otherwise: "the files under it are cached by
     heuristics (a file not changed in three days is kept for hours)", and "only the stamp
     is required of the server". **The project's own stacks are safe today**: `play.sh web`
     sends `Cache-Control: no-cache` with every file (`scripts/dev/play.sh:590-597`) and the
     public stack serves the page through it (`docs/BUILDING.md:621`). A site served any
     other way pairs the new client with the old manifest for as long as the browser keeps
     it.
  2. *A fetch that fails once.* `Content::fetch` turns an error into "no bundle"
     (`content.rs:219-222`) and does not ask again: the whole session.
  3. *A site without the bundle* (a 404).
  In all three the client is already poorer and visibly so (mannequins for the official
  avatars, glyphs for the icons, no ability's sound since AP5: the right half of the
  picture): what this pull request adds is that the fight itself is not drawn, and the
  wedge is not decoration: it is the place the blow lands (`crates/gm-client/src/fx.rs:7-9`).
- **The smallest cure** (the decision "no code stands in for a missing table" can stand):
  (a) the build's stamp on the manifest's address and the manifest in the stamp, as the
  wasm and the words have it, so that WEB.md's rule covers the one file every effect and
  every sound now hangs on (a few lines in `build-web.sh`, `boot.js` and `Content::fetch`:
  not this pull request's files); (b) ask again when the fetch failed; (c) a case in the
  pin with no book that says in the file what is not drawn, so that the next reader of the
  pin sees the exception. Not asked of the architect yet, should the telegraph be held
  dearer than the rule: the verbs' recipes kept in the client as data (the 3.3 KB of the
  table's records), read by the same reader when no manifest is.

### B1. Nothing bounds what one beat may draw: one recipe the check passes ends the client  [FIX SOON, before a kit's table ships]

- **What.** The manifest's reader bounds each list at 4,096 (`MAX_ENTRIES`,
  `crates/gm-model/src/manifest.rs:383-388`): a beat may have 4,096 layers, a layer 64
  copies (`MAX_COPIES`, `crates/gm-model/src/fx.rs:1012`). Neither the reader
  (`Layer::parse`), nor the check (`crates/gm-content/src/fx.rs`), nor the book
  (`recipes.rs:191-233`) counts what a beat's layers come to, and the renderer's one buffer
  for the effects grows to the next power of two of whatever the frame made
  (`crates/gm-client/src/render.rs:1682-1690`) with no cap, where the device's limit is
  256 MiB (`render.rs:144-146`: wgpu's downlevel limits). Until this pull request the most
  a frame could draw was fixed by the code (18,124 triangles for the gate's 48 bodies).
- **How it shows.**
  - `ra5_c3_one_recipe_may_draw_a_million_triangles_a_body`: the committed manifest with
    `verb/melee_arc`'s wind-up made of 4,096 glints of 64 copies is 177,848 bytes larger, is
    read (`Manifest::decode` and `Book::new`, 5 ms), and one body winding up draws
    1,048,576 triangles, 88,080,384 bytes of vertices, a frame.
  - The check passes the same table:
    `ra5_the_check_passes_a_beat_of_a_million_triangles` (4,096 layers, 1,048,576
    triangles a body a frame, no problem said).
  - The real client over that manifest (`target/debug/gm-client --map
    assets/maps/built/town.bsp --bench 6 --crowd 48 --headless --software --crowd-fx wedge
    --size 320x240`, the manifest in a copy of `assets/`): it ends with
    `wgpu error: Validation Error ... In Device::create_buffer, label = 'effect vertices'
    Buffer size 469762048 is greater than the maximum buffer size (268435456)`, exit 101
    (`heavy-recipe-real-client.log`; a release client aborts: `panic = "abort"`).
- **What it costs.** Not a player today: such a table is written by nobody by accident, a
  damaged manifest does not come to it (C0: the most one beat drew of 139,438 damaged
  manifests is 1,452 vertices, the committed one's own most), and whoever can serve a
  hostile manifest serves the client too. What it costs is the line: a kit's beat is priced
  only when the gate's fight acts it (LOOK.md 13.14's last sentence of the measurements),
  and nothing else says what a beat comes to.
- **The smallest cure.** A count in the reader: what a layer draws at most is known from
  its shape and its `n` (a sector or a band 96 triangles at 7.5 degrees, a wall 48, a glint
  4 a copy, a streak 2, a tongue 1 or 2 a copy); hold a beat to a number of triangles in
  the check (a line of `budgets.toml`, said by `content report`), let the book leave out
  the layers past it, and let the renderer draw what fits its buffer instead of asking for
  one the device refuses.

### G1. The gate's proof that the fight was drawn is passed by the rings alone  [FIX SOON: one line, before the gate's fight names a kit's recipes]

- **What.** `scripts/check-look.sh:231` holds that the fight half of the effects' pair drew
  a fight by `atleast "$(field "$fx" fx_tris_avg)" 1000`. Until this pull request the
  fight's effects were code and were always drawn. Now they are drawn only where the
  bench's client read the recipes: without them "the fight draws its rings alone"
  (LOOK.md 13.14), and for the gate's 48 bodies the rings are ten times the floor. The
  gate then prints three OKs (the calm half drew nothing, the fight drew "at least 1000",
  the cost is within 1.5 ms) for a pair that priced no effect of any ability, and its cost
  reads lower than the true one.
- **How it shows.**
  - `patches/G1-gate-harness-ra5.sh` (AP8's copy of RA1's harness: the gate's own lines
    1-80 and 145-237 verbatim over a stub client; one scenario added, S7, whose fight
    prints the real client's line for a fight with no recipe): S0 passes, S1 to S6 exit 1
    as the maker says, and S7 reads `OK: the fight's effects, triangles a frame 10776.0 at
    least 1000`, `OK: milliseconds a frame the effects of 48 bodies in a fight add 0.341
    within 1.5`, `exit status: 0` (`g1-gate-harness.log`).
  - The real client, the gate's arguments, 40 frames, `--software`: `fx_tris_avg=17635.9`
    over its own bundle, `fx_tris_avg=10776.0` over a manifest it refuses
    (`cap-tip-manifest11.log`, `cap-tip-manifest10.log`).
  - `ra5_c2_the_gates_floor_is_passed_by_the_rings_alone` (48 bodies, 240 frames: 16,495.2
    triangles a frame with the recipes, 9,624.0 with none, 9,624.0 for `--crowd-fx rings`).
- **When it would bite.** Not today: the same gate's first step (`content check --built`)
  and the pin fail first if the bundle or the reader is broken. It bites when the gate's
  fight names a kit's recipes (the architect's answer 3): `--crowd-fx all,slash=KEY` with
  a key the bundle has not is a warning in the log and the verb's recipe on the screen
  (`crates/gm-client/src/fx.rs:1975-1978`), and a kit's beat of which no layer is read
  draws nothing; the floor of 1,000 sees neither, and the line of 1.5 ms is then held by a
  number that is not the kit's.
- **The smallest cure.** The fight is the frame's number alone, so its triangles are a
  constant of the bundle: hold `fx_tris_avg` against what the rings draw (a third run
  `--crowd-fx rings`, or the constant) plus a margin, or to the count the gate printed
  last (17,647.2); and make an unknown `KIND=KEY` an error of the client, not a warning.

### B2. A size that is a multiple of a bolt's speed is checked at 256 and drawn at 900 to 20,000  [FIX SOON, before a kit writes one]

- **What.** The reader holds a size to 0..4096 units by `Term::bounds(ROW_MOST)`, every
  number of the row taken at 256 (`crates/gm-model/src/fx.rs:1005-1012`, `1209-1215`). A
  blow's reach, an area's radius and the times are under 256 in `abilities.toml`; a bolt's
  speed is 900, 1,500, 1,800, 2,000, 2,400 and 20,000 (the musket's). So the range of a
  term of `speed` is not held: the check passes it and the client draws it 3.5 to 78 times
  over the bound.
- **How it shows.** `ra5_c4_...`: `r = "16 x speed"` in a `travel` is read (the bound sees
  4,096) and is drawn 28,800 units wide for the Firebolt's speed and 320,000 for the
  musket's: a glint over the whole frame while the bolt flies. The check passes it
  (`ra5_the_check_passes_what_is_drawn_out_of_range_or_not_at_all`, first line). The
  verbs' own trail is safe (`0.07 x speed limit 14 96`), and neither kit's draft writes a
  term of the speed without a limit.
- **The smallest cure.** The bound's most by the unit (the speed at the content's own most,
  or at 32,768), or a term of `speed` refused without `limit`.

### Notes

- **N1. Beats and shapes the check reads and nothing draws.** `ra5_c6_...`: a recipe's
  `recovery` is never drawn (vertices in [idle, windup, swing, recovery, recovery]:
  `[0, 12, 0, 0, 0]`); LOOK.md 13.14 says a recovery's layers are "drawn anew each frame"
  (`docs/LOOK.md:1722-1724`), and it is on neither list of what nothing makes yet
  (`docs/FEEL.md:632-635`; the maker's hand-over). The check also passes, without a word
  (`ra5_the_check_passes_what_is_drawn_out_of_range_or_not_at_all`): a release's layer on
  a body, a `trail` in a beat where no bolt flies (it draws nothing: `recipes.rs:603-611`),
  a ring whose `r0` is over its `r` and a band whose foot is over its top (nothing:
  `crates/gm-client/src/fx.rs:130`, `173`). And the one that costs a player: a row that
  names a recipe draws its beats by that recipe alone ("a beat a recipe has no layers for
  draws nothing"), so a blow's row whose recipe has no `windup` and no `like` has no wedge,
  and a bolt's row whose recipe has no `travel` flies unseen (`recipes.rs:344-355`; in
  `ra5_c6` the swing draws nothing, the recipe having no `strike`); the check says nothing
  of either. A beat of a row's verbs that its recipe leaves silent should be said by `content
  check`, at least as a line of its report.
- **N2. A point past the sixty-fourth.** The table may have any number of `[[point]]`s; the
  book keeps 64 (`recipes.rs:260`) and counts a point's place in a byte
  (`recipes.rs:213`: `2 + position as u8`). `ra5_c5_...`: a layer on point 66 of 70 is
  drawn at the body's feet; on point 254 of 300 the book's making panics in a build that
  checks overflow (`attempt to add with overflow`) and wraps to a palm in a release. The
  check passes both. Cure: the check refuses a sixty-fifth point.
- **N3. The strike tests count what is not made.** `app/online/strike.rs:390, 561, 692,
  909` build `Effects::default()` and read `slashed` and `sparked`. Since the recipes,
  effects without a book make no slash and no spark, and the counters are raised all the
  same (`crates/gm-client/src/fx.rs:1060-1063`, `1320-1323`: after `moment`, whether or
  not it made one). `ra5_c7_...`: slashed 1, sparked 2, moments made 0, vertices 0. The
  tests still hold the frame a blow is asked on; they no longer hold that it is drawn.
  Cure: count in `moment` where one is pushed, and give the strike tests the shipped book.
- **N4. `along`, `limit`, `flicker`.** `ra5_p1_along_and_limit`: `along` is honoured for a
  band's `z` alone, is read on any term, and lets a ramp with no span through the refusal
  "this beat has no time of its own" (`crates/gm-model/src/fx.rs:474-476`): `r = "0 -> 50
  along"` in `stands` is read and runs in 0.02 s. A term that runs `along` is not held to
  its `limit` nor bent by its curve (`Term::along`, `gm-model/src/fx.rs:400-405`), while
  its bound is taken with the limit: `z = "0 -> 5000 along limit 0 10"` is read and is
  5,000. `flicker` is read on any term and honoured on a tongue's height.
- **N5. Terms that are no number.** `ra5_c10_...`: of 200,000 terms at random 16,396 are
  read; none of them takes a finite value out of the range it was read for, for rows whose
  numbers are within 256 (the bound's arithmetic is sound there); 180 take no number at
  all at some time: a loop of 3e38 a second (`t * rate` overflows, `fract` of it is not a
  number) and a factor so large that the row's number overflows under a `limit` that hides
  it from the bound. The interpreter draws such a layer without a panic (its vertices are
  no numbers; the count of segments is held, `crates/gm-client/src/fx.rs:133`); only
  absurd numbers get there. Cure: refuse a rate over some hundreds, and a bound that is
  not finite before its limit.
- **N6. `like` past four.** `ra5_c9_...`: a recipe that names itself and two that name each
  other end (four steps, `recipes.rs:240-251`). A chain of six gives its first recipe the
  last one's beats when the manifest lists them from the last, and not when from the
  first (the book merges in the manifest's order). The check refuses such a chain, so a
  checked manifest has none.
- **N7. The sentence for another format is never said.** Both ways the other format is
  `not a manifest` (M1); `manifest.rs:686`'s test cannot fail the way a real older or
  newer manifest does. And the manifest has no check of its own bytes: 89% of the copies
  with one bit turned are read (C0), so a damaged manifest is drawn as it reads (a
  recipe's key off by a letter is that verb's look gone). Both were so before this pull
  request; what hangs on the manifest is more now.
- **N8. A shield's point while sheathed.** `Avatars::points` reads a left hand's point at
  the back whenever the body is sheathed (`crates/gm-client/src/avatars.rs:497-502`);
  the draw keeps a shield and a focus on the arm (`on_arm`, `avatars.rs:794-799`). A
  layer on a shield's point (the Soldier's draft has `at = "boss"`) of a sheathed body
  would stand over the shoulder. Not live (no recipe of the table stands on a pose);
  `points` has no test, as its maker says.
- **N9. The numbers of the documents.** The pin holds 854,094 vertices (the sum of its
  fifteen counts), not the 854,502 of `docs/FEEL.md:601` and `docs/LOOK.md:1835`.
- **N10. Two copies of the aspects' colours.** `aspect/*` in `fx.toml` and
  `ASPECT_COLOURS` (`avatars.rs:46`, the ring at a body's feet) are the same six today,
  each written by hand; nothing holds them together.
- **N11. `spawn` is one place.** The anchor is 16 forward, 4 right, 2 down of the eye
  (`gm-model/src/fx.rs:811`); two rows of `abilities.toml` let their bolts go from 20
  forward. LOOK.md says "where its bolts begin".
- **N12. What the pair cannot price.** `Avatars::push` now keeps every drawn body's pose
  every frame (`avatars.rs:773-775`: some 500 bytes a body) for points no recipe of the
  table uses; both halves of the gate's pair pay it, so the pair cannot see it. It is a
  copy of 24 KB a frame for 48 bodies: nothing to act on.

## What was found sound

- **The same bytes.** `frames-base-against-tip.log`: frames 1, 13, 61, 100, 120, 121 and
  240, and frame 40 (`cap-base-manifest10.log`, `cap-tip-manifest11.log`), of the gate's
  fight (`--map assets/maps/built/town.bsp --crowd 48 --crowd-fx all --size 1920x1080
  --headless --software`) by `target/debug/gm-client` of an archive of 2f80db40 and of
  fb74af6d: `cmp` finds no difference, and `fx_tris_avg` is the same to the decimal
  (17,647.2 at 120 and 240 frames, the gate's number). Load 33 to 46. Nine more
  (`frames-base-against-tip-more.log`, load 17 to 49): the arena with 16 bodies at frame
  100 and with 48 at 77, the town with 16 at 180, and the town's 48 with one kind alone at
  frame 100 (`wedge`, `slash`, `bolt`, `area`, `hit`, `rings`): the same bytes each.
- **The pin is the old code's.** The pin of 5318a6e2 (its stage of before the recipes)
  passes on the code of 2f80db40 (`pin-of-5318a6e2-on-the-code-of-2f80db40.log`), and its
  fifteen numbers are the same at fb74af6d (compared as text).
- **The online frame's own path (R1).** `ra5_r1_every_shipped_row_is_drawn_the_same_told_and_untold`:
  for each of the 97 rows of `assets/content` (34 blows, 63 casts), a body acting it draws
  the same vertices to the bit when the frame tells the effects what it acts (`acting`,
  `hit_of`, `bolt_of`, `acted`, as `online.rs` calls them) and when it does not (the pin's
  way): its wind-up or cast, its strike, the word of its hit, its bolt, its area and burst.
  Read beside it: `online.rs`'s four call sites against the code of 2f80db40 (the own
  bolt's ink by its damage, another's amber at 3 units, the area's burst as `impact` or
  `release`, both of which the area's recipe has).
- **`fx.toml` against the code of 2f80db40**, line by line: every layer's place, size,
  alpha and order, and the order of the moments (slashes, sparks, bursts) in `draw`. Two
  places where the table differs from the code show nothing a row can reach or a frame
  can show: a rim's inner radius is held at 0 (the code drew it inside out for an area
  under 1.5 units, which no row has; the pin's smallest area was made 2 units for it), and
  a layer whose fade is 0 is left out (the code pushed its vertices with no alpha).
- **A damaged or newer manifest (C0, C9, C11).** No panic, no loop without an end, no
  division by nothing (every span is held to 0.02 s, every count of copies to 1..64, a
  step to 7.5 or 15, a sweep's segments by the row's arc); a prefix is always refused;
  what a length says is held by the bytes that follow it (4,096 x 1,024 empty layers are
  2,098,970 bytes of manifest and 100 MB of lists, decoded in 37 ms: a factor of 48, not a
  length taken on its word). A layer of a newer table is left out and the rest drawn (the
  pull request's own test).
- **What a frame pays (C8).** `c8-cpu-time.log`: the processor's time to build one frame's
  vertices of the gate's fight (48 bodies, my own crowd's layout, 16,495.2 triangles), test
  builds at `opt-level 3` without debug assertions, the code of 2f80db40 and the recipes
  turn about, three rounds, the least of nine runs of 2,400 frames, load 26 to 34:
  151.1, 153.5, 148.6 microseconds for the code and 163.0, 162.7, 164.8 for the recipes;
  the rings alone 86.2, 87.2, 86.1 and 86.3, 85.4, 87.3. So the abilities' effects cost
  65 microseconds a frame before and 77 after: 12 more, 0.012 ms. Read beside it: nothing
  is parsed or looked up by name in a frame (terms are read once into `Book`; a beat is
  found by two indexings), and the verbs' path allocates nothing a frame (the mesh keeps
  its room; `acts` is cleared, not dropped; `posing` is empty). The frame bench's own
  claim (0.81 against 0.83 ms within rounds that differ by 0.6 to 1.1) could not have seen
  this either way; the vertices being the same bytes, the GPU's part is the same by
  construction.
- **The gate's change.** `g1-gate-harness.log`: S0 passes with the numbers it had, S1 to
  S6 (a failed fight run, three of five, a calm run that says nothing, every run failed,
  one of five) exit 1 with their FAIL lines. Read: a run that failed after its line, a
  line without a number, a pair count under `PAIRS`.
- **The committed bundle.** `target/debug/gm-tools content check --built
  assets/built/content`: exit 0, "version 61 ... 7 effect recipes in 14 inks ... the
  committed bundle in assets/built/content is what the sources build"
  (`content-check-built.log`).
- **The kits' drafts read.** `GM_FX_CHECK=FILE cargo test -p gm-content -- --ignored
  a_kit_s_recipes_read` on both drafts: the Sorceress's 73 layers 6,856 bytes, the
  Soldier's 75 layers 8,453 bytes, as the report says.
- **The online frame, for real.** A zone of the tip (`target/debug/gm-server`, the arena,
  no hub), fifteen duelists (`gm-bot`), and the windowed client by script (`--connect
  --script fight --third-person --seconds 20 --report --size 1920x1080`) on a display of
  its own (slot 36: `:136`, port 26722), the software GPU, no sound (a settings file with
  `mute = true`, and `--sound-dump`: no device is opened): the client of fb74af6d reports
  `fx_frames=827 fx_tris_avg=4524.4 fx_tris_max=5470`, the client of 2f80db40 against the
  same zone `fx_frames=985 fx_tris_avg=4672.4 fx_tris_max=5976` (two fights, not one: like
  amounts, not the same numbers), and a foe's wedge is on the tip's picture
  (`online-arena-tip-crop.png`, `online-arena-tip-left-base-right.png`; `online-run.log`,
  `patches/online.sh`). The Xvfb, the zone and the bots were ended by their pids.
- **The tests as delivered.** `cargo test -p gm-model -p gm-content -p gm-tools -p
  gm-client --locked` on the clean checkout: gm-client 395 passed and 4 ignored,
  gm-content 46 and 2 passed and 2 ignored, gm-model 105, gm-tools 103, exit 0, load 19 to
  35 (`tests-four-crates.log`): the maker's numbers.
- No path of this machine in the lines the range adds (`git diff 2f80db40..fb74af6d | grep
  '^+.*\(USER\|/home/\)'`: nothing).

## What was not read or run

- The two browser builds: not built, no page opened; the sizes were not measured again.
- The whole stack on a stage (a hub, three zones, the journey): not run. The online frame
  was run against one zone without a hub (above), for twenty seconds a client; no picture
  of it was compared, two fights being two fights.
- `check-look.sh --gate-fps` on the iGPU, the frame bench of the maker (`bench.sh`), the
  lint lines (fmt, clippy, machete), `check-budgets.sh`: not run.
- `Avatars::points` against a drawn prop (it needs the GPU's characters): read only (N8).
- The primitives of the two kits (commit ae12694d) were read and their tests run; no
  picture of a kit's recipe was taken or judged.
- The designers' pages and the map of their layers (`fx-as-content-map.tsv`): not checked
  line by line.

## Working log

- 02:50 checkout clean, detached at fb74af6d. Load 35, 52 GB available.
- 02:58 the PR's own tests pass here as delivered (`cargo test -p gm-model fx`: 7; `-p
  gm-content fx`: 10 and 1 ignored; `-p gm-client fx`: 30, the pin among them; load 18 to
  24; `tests-as-delivered.log`).
- 03:02 read, whole: the three contract diffs, `gm-model/src/fx.rs`, `manifest.rs`'s diff,
  `fx/recipes.rs`, `fx.rs` (the effects and the crowd), `fx/pin.rs` and its one amendment,
  `gm-content/src/fx.rs`, the diffs of `online.rs`, `view.rs`, `frame.rs`, `avatars.rs`,
  `gm-tools/src/content.rs`, `check-look.sh`, `fx.toml` line by line against the code of
  2f80db40. Candidates C0 to C11, P1, R1 written down; each became a finding, a note or a
  line of "sound" above.
- 03:08 the first seven tests run (C0 took 148 s); the client built (dev, 19 s, load 23)
  and run headless over its own bundle and over the manifest of 2f80db40.
- 03:10 an archive of 2f80db40 unpacked into the scratchpad and its client built there
  (31 s); the four captures; the picture of M1.
- 03:13 R1; 03:16 C8 (two test builds at opt-level 3: 47 s and 35 s; load 26 to 46).
- 03:20 seven more frames, base against tip: the same bytes. `content check --built`: 0.
- 03:24 the pin of 5318a6e2 on the code of 2f80db40: passes.
- 03:26 the real client over the heavy recipe: wgpu's validation error (66 s).
- 03:27 the gate's harness with S7. The checkout cleaned; both patches apply.
- 03:30 the four crates' tests on the clean checkout: all pass (107 s).
- 03:33 the online run on slot 36's display (41 s); nothing of mine left running.
- 03:37 every test of the review once more from the patches on the clean checkout
  (`ra5-tests-final.log`: 13 passed and the timing ignored; 2 passed); the checkout clean.
- 03:40 nine more frames, base against tip: the same bytes.
- 03:41 the scratch trees and both `target/` folders removed (the copy of 2f80db40 in
  the scratchpad, 3.1 GB; the checkout's `target/`, 5.2 GB: as it was found, with none);
  `git status --short` prints nothing, HEAD is fb74af6d, nothing stashed.
- The maker's report was read at 03:12, after C0 to C8 were written down and the first
  seven tests had run.

## For whoever sits here next

- The code before, to run beside the tip without switching the checkout: `git archive
  2f80db40 | tar -x -C DIR`, then `cargo build -p gm-client --locked` in `DIR` (31 s with
  the shared sccache). `patches/C8-base-2f80db40-harness.patch` applies there with `patch
  -p1`; `patches/C8-cpu-time.sh` builds both test binaries at `opt-level 3` and runs the
  timing turn about (its two paths are written into it).
- A client over another manifest without touching `assets/`: a directory with an `assets/`
  of links to the checkout's, `built/content/` a real directory of links with its own
  `manifest.gmc`, and the client started from that directory (`install_root` takes the
  current directory when it has `assets/maps`). The native client has no `--assets` flag.
- zsh does not split a variable into words: `"$1" --map ...` in a function, not `$A`.
- The debug client draws a frame of the town on the software GPU in 60 ms: forty frames
  and a screenshot are 2.5 s, so a frame-by-frame comparison of two clients is cheap.
- The online frame without a hub: `patches/online.sh` (a zone, fifteen bots, the windowed
  client under an Xvfb of the slot's display, `--settings` with `mute = true` and
  `--sound-dump`, which opens no device); it ends its three processes by their pids.
