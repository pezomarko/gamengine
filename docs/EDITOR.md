# The land editor (`gm-editor`)

A zone of the land changed by hand: seen from above in a browser page on this machine, its
things picked and read from the zone's own tables, the land built from those tables, checked,
and played on a stage slot of its own. For one person at this machine who knows the game as a
player and not its tables. Written 2027-01-02 (board card TB-357); the land itself is
`docs/WORLD.md`, its generator WORLD.md 15 and 16.

```sh
scripts/dev/land-editor.sh                 # builds what is missing, starts the editor, opens the page
scripts/dev/land-editor.sh --slot 53 --zone valley --sound --no-browser
```

## 1. What it is

- **Opened**: a zone (Monastery Valley first: its inputs `assets/land/valley/`).
- **Looked at and changed**: a place inside it, whatever the screen frames.
- **Saved**: a row of the zone's own tables (one thing: a scenery instance, a person, a field,
  a level pad), written so that the file's other rows, their order, their quoting and its
  comments do not move. A hand edit is then the same kind of change the land teams make, and
  a diff stays small.
- **Built**: the whole land (`gm-tools land build first`, about 12 s): nothing smaller is
  needed.
- **Never**: a commit, a push, a pin, a change of the counts in `check.rs`. A hand edit moves
  the land's hash; proving that is the land teams' work through the whole check.

## 2. What the page shows, and where it comes from

The plan is `gm-tools land plan` of the built land, a window of tiles drawn as `land picture`
draws the whole (the ground's kinds shaded by the sun, the water, the solids in their paints,
the trees' crowns, the pieces, the places) from the window's tiles and one tile round them
alone (`crates/gm-tools/src/land/plan.rs`): the zone whole at 2 m a pixel, and windows of two
tiles by two at 0.5 and 0.25 m a pixel as the view closes in, each drawn once and kept under
`target/editor/plans/` by the land's hash. Its frame is the tiles' (`x0 = column * side`, `y0 =
row * side`), so the page registers it without a word from the drawer. Measured on this
machine: a window of two tiles by two at 0.25 m a pixel (2,048 by 2,048) in 0.4 s where `land
picture`, reading all 1,482 tiles of the first build for it, took 2.6 s; the pixels are the
whole land's but for a scattered dither of single pixels (1,095 of 4.2 million on that window)
whose seed follows the tiles' order.

Over it, from the built land through `gm-land`: the zones' lines, the pieces' bounds, the
ground under any point (height, kind, zone) and every instance the generator placed. From the
tables themselves, each with its file and line: `dressing.csv` (scenery), `buildings.csv`,
`boxes.csv` (the solids, drawn, not changed), `areas.csv`, `clearings.csv` (outlines and
circles), `hills.csv`, `giants.csv`, `fixed-points.csv`, the pieces' tables where they carry a
place, and the blocks of `entities.map.txt` that have an origin: the people (`gm_creature`),
the spawns, the props, the signs, the goals, the areas, the lights. Tables the generator does
not read (`people.csv`, `spawns.csv`, `signposts.csv`, `views.csv`, ...: copies for people) are
not things. The people's truth is `entities.map.txt` alone; `params.toml [people]` and
`people.csv` are copies the editor does not update, and a hand-over says so.

A click picks the nearest point within 12 pixels, else the smallest box, area or outline
that holds it. When no row is there (a crop on a bed, a rock, a tree: most of what the
plan shows is placed by a rule), the answer comes from the built land: the nearest instance,
its model and place, and the words "made by a rule, not a row" with the rules of
`params.toml` and `dressing-rules.toml` that name its model, so that no click is dead.

## 3. The local program

`crates/gm-editor`: Rust, no dependency that is not in the workspace already (`gm-land`,
`gm-bsp`, `serde_json`, `anyhow`); one page of plain HTML and JavaScript embedded in the
binary; an HTTP/1.1 server of its own on the loopback. It serves one person and refuses
everything that is not that person's page: the `Host` must be its address, an `Origin`, when
a browser sends one, must be that address too, and every request must carry the token it
made at its start and printed in the page's URL (any page open in the same browser can send
requests to 127.0.0.1, and this program writes files and runs builds). No request names a
path or a command: the actions are fixed, and a table is named only from the list the editor
itself read. Nothing of it is compiled into the client.

The page's port is 28000 plus the slot, outside the slot's own twenty (26000 + 20 S to 26019
+ 20 S, the stack's and its Postgres').

## 4. Build, Check, Play

- **Build**: `gm-tools land build first --out target/editor/land` from the checkout's tables;
  the land read again; the plans drawn anew (the hash changed).
- **Check**: `gm-tools land check` on that directory (about two minutes on a loaded machine:
  so a button of its own, not part of every Build); its `FAULT` lines listed, and marked on the
  plan where a line carries a place (`(X, Y m)`).
- **Play**: `scripts/dev/land-stack.sh start --slot S --journey --land target/editor/lands/town
  --people 0` (`town` a link to the built land, as the owner's play stack names it; a stack
  that runs another build of the land is stopped and started again: a zone reads its land
  once); the character set down at the chosen spot with `land-stack.sh place` (the hub's
  `--place`: the character must be out of the game, so the client is closed first); the
  client opened on the slot's settings (`gm-client --settings SLOT/settings.toml --lands-dir
  target/editor/lands`), muted unless the wrapper was started with `--sound`, signed in as
  the editor's own account and character (section 4's last paragraph).

What the first tester found, cured 2027-01-02 (the same day): a picture request is capped
in the server (at most 16 tiles at a fine scale, 400 at 2 m and coarser, 4,096 by 4,096
pixels; a whole land at 0.0625 m a pixel had eaten 2.6 GB), and the land's lock is not held
while a picture is drawn; the first start builds the land by itself (about 12 s) and says so;
a second start on a taken port says the editor runs already; a bad spot request is refused and
the spot stays; the hub's colour codes are stripped from the job's log. Nobody types a
password: the editor makes an account of its own on the slot's hub the first time Play runs
(gm-bot's `--register`, as the stack makes its people's accounts, the password through the
environment), `editor-SLOT@editor.local` with a random password it draws, kept in
`editor-account` in the slot's directory (mode 600, beside the stack's own secrets), never
shown on the page, in the job's log or in a terminal; its character is "Editor", a player's
soldier in the action style. Play places that character and signs the client in as it (the
client's own `--user`, `--password`, `--character`; the throwaway passes as an argument, which
is acceptable for a value that exists only for a stack on this machine). An account he made
by hand on a slot is left alone. "Close client" asks the client to end first, and Play waits,
saying so, while the hub still holds a just-closed character as playing (up to a minute). The wrapper stops the slot's stack whole when it ends (Ctrl+C, a closed terminal),
and a start that finds a half stack (its Postgres up, its hub down) stops it and says so.
Where Play set him down (2027-01-02, the tester's P1): a spot a body cannot stand on (among
the crop rows, in the water, in a wall) was placed by the hub all the same, the page said
"placed", and the zone moved the body to the nearest rest place on arrival (WORLD.md 5): he
stood at the court's well and did not know why. Now Play tests the spot against the built land
first and writes its doubt into the job's log (the same words as a thing's warnings), then,
once the client is open, reads the zone's own log for this arrival (the zone logs every
arrival on land with the place it left, `left`, which is the spot Play placed, the place it
stands, `at`, and how it chose it) for up to a minute, and the job's result says it: "you
stand where you pointed", or "the game set you down at X, Y m, N m from the spot you pointed
at: a body cannot stand there, so the zone put you at the nearest rest place". The test the
zone makes (its player hull against the land's collision) is the server's code and is not
repeated in the editor: the editor reads the zone's answer instead.

On the page: a thing or a built instance under the click wins over the area that holds it (an
area answers at its edge, or when nothing else is there); a job's result comes first in plain
words with the whole log folded under it, a running job shows its elapsed time and what it
takes; a north arrow, a scale bar, the pieces' names at every scale, the newcomers' arrival
marked; the picked panel says in a sentence what a thing is, whose, where in metres and which
way it faces, the row's cells folded under it; every time shown is the machine's local time.

What the tester found on slice 2, cured the same day: a second start of the wrapper while
the first runs stopped the first one's stack (its stop was armed before the editor had its
page): the stop is armed only once the editor has bound its port, and a refused start prints
the words and stops nothing. A table changed outside the editor while it runs (a hand edit,
a `git checkout`) was written over: every save first compares the file's bytes with what the
editor last read or wrote and refuses otherwise ("changed outside the editor: press Reload"),
and a write goes to a file beside the table and is renamed over it, so that a crash never
leaves a cut table. A thing's id is its line, which shifts when a row above it goes (a second
tab): every change carries the thing's name and place as the page had them, and the server
refuses the change when the line holds another thing now. A move or an add answers with
warnings from the built land where the thing now stands (outside every zone or in another,
in the water, inside a solid that is drawn, inside a piece, on another thing): said at the
change as a warning he may overrule, since no check covers a person's place; a thing put on
a piece (the church) is told the piece stands there and to put it beside it. A yaw is brought
into 0 to 360, and a word in the yaw box is refused. A thing has one name everywhere (the
content's name for a person), and a turn is logged as a turn.

## 5. Changing things (slice 2, 2027-01-02)

A row of `dressing.csv` or `buildings.csv`, or a `gm_creature` block of `entities.map.txt`,
is what the editor changes; everything else is shown and read (`boxes.csv` rows are named
by place in the dressing's `replaces` and `hides`, so they stay where the land teams put
them). A picked thing is dragged to its new place (or "Move" and a click), turned by a yaw,
deleted; "Add" places a model of the pack (`assets/scenery/scenery.toml`) as a new row at the
end of `dressing.csv`, its foot on the built land's ground, `stands_on` ground, a note that
says it came from the editor, or a creature of the content (`assets/content/creatures.toml`)
as a new block at the end of the places, 16 units over the ground as the valley posts its
people, its encounter the creature's key (`key#N` for another post of it). A moved thing's
foot follows the ground, keeping its old height over it. Only the changed cells of the line
are written anew; the line's other cells keep their text and quoting.

Every write goes into the journal (`target/editor/journal.json`: when, which file, the lines
before and after, and the change in words), which outlives a restart. The way back: "Discard
its changes" puts one thing's lines back as they were before the editor first touched them
(walking its changes back through the journal; a thing the editor added goes), a deleted
thing is put back from the changes list, and "Discard all" asks first, writes the patch of
everything that goes to `target/editor/discarded-DATE.patch`, then runs `git checkout --
assets/land/ZONE`. Never `git stash`: its stack is shared by every worktree of a clone.

On the plan a thing of the dressing, a building or a prop is drawn as its model's footprint
(the bounds of scenery.toml, turned by its yaw, scaled) with a tick for its front, and its
plain name beside it when the view is close: a person by the name the content gives it
(`Prior Dobrovit`), a sign, a goal or an area by the place's name in the words table; the
keys stay in the picked panel. The header says the zone's name, how many changes the journal
holds and whether the land was built since the last one, and git's count of changed lines.

The people's copies (`params.toml [people]`, `people.csv`) are not updated: the hand-over
lists every person moved, added or deleted so that the land teams can bring them up.

## 6. The ground (slice 3, 2027-01-02)

The valley keeps its fields, its level pads and its ways in `params.toml` as arrays of inline
tables, one item a line (`  { key = "grain", rect_m = [2956, 3677, 3027, 3786], kind =
"bo_field", why = "..." },`), and a road's own line as one `points_m = [[...]]` line of its
section. The editor reads that file line for line (`params.rs`: only items written one a
line, the rest left as it is) and writes one value of one item anew, the line's other text
and comment kept, so that no TOML writer moves the file's comments. On the plan: the fields'
plots (rectangles, filled), their rows of crops, their things (a scarecrow, a cart, a
haystack: points with a yaw) and their ways, the level pads of the monastery and the farms
(and the heart's, put in the land's frame by `[frame] heart`), the roads of W10's own
(`[roads.X] points_m`), and the clearings of `clearings.csv` (outlines and circles). A ground
item is dragged as a whole (every geometry it has shifted by the same metres), its values
(`rect_m`, `at_m`, `yaw`, `line_m`, `points_m`, `kind`, `model`, `key`, `level_m`, ...)
written by hand in the panel and applied, deleted, and added: a plot (20 by 20 m about the
click, `bo_field` or the kind named), a thing of the fields (a model of the pack, in the plot
under the click), a short way of the fields, a level pad (16 by 16 m at the ground's height to
half a metre), a clearing (a glade of 20 m). The journal and the way back are the same as for
the rows. Numbers are written whole when they are, else to two decimals; a shift of an item
is written in the item's own precision (section 4, the third round).

Not a thing of the plan: the trees (by rule: `[forest]`, `[scatter]`, `trees.csv` counts), the
strewn things (`dressing-rules.toml`), the things of `[things.*]` (the walls, the gates, the
yards: boxes the land teams shape), the people's copies. A road that is not W10's own
(`road.qhE`, `road.eastN`: the plan's drawn curves) is read from `world-curves.json`, not from
these tables, and is not changed here.

What the tester's third round found (2027-01-02), cured the same day: a value typed by hand
in a ground item's panel is brought into the form the table's reader reads back, or refused
with words that say what is wanted: a word is quoted by the editor (he types `bo_grass`, the
file gets `kind = "bo_grass"`; the panel shows words without their quotes), a number is checked
(`level_m = high` is refused: "a number of metres"), a list is counted (`rect_m` four numbers
west, south, east, north; `at_m` two), a rectangle inside out or empty is refused, points come
two numbers each and two at least; what the item holds now decides what the key is (a yaw
written as `"along:stream"` stays a word). After every write the thing must still be found at
its line; if it is not, the write is taken back and said (`"wide"` for a rectangle). A move of
a plot, a pad, a way or a clearing is written in the item's own precision (the finest decimals
its numbers have, at most two): a drag's centimetres on a table of whole metres shift nothing
and dirty no number (3340 stays 3340, never 3339.99), a shift of nothing writes nothing, and a
value is replaced in its own place on the line, so aligning spaces (`key = "green",  box`)
stay; a nested table on the item's line (`swathes = { rect_m = [...], along = "y" }`) shifts
its geometry with the item's, by the same rule (the tester's G4: the swathes had stayed behind).
A thing is not in the way of itself: its own built instance (where its row stood when the land
was built) and the solids its row `replaces` or `hides` are left out of its warnings (a shrine
turned in place had been told it stood inside its own pillar and on its own instance). A set of
a pad or a plot answers with warnings too: a pad's level more than 5 m from the
ground under its middle ("a cliff, unless that is wanted"), a plot laid across a drawn solid 5 m
long or more (a wall, a house; a haystack's own collider in its field is not one; a pad is
not told: it stands under buildings by design), which the land's check does not see. A person
moved is tested at its
foot on the new ground (its row's z may be an old ground's), and a person set down within
three quarters of a metre of another person is told so. Every change through the API must
carry `was` (the thing's name and place as the page had them) and is refused without it: a
line number alone names no thing.

## 7. The hand-over (slice 4, 2027-01-02)

"Hand over" writes a folder (`--handover DIR`, default `target/editor/handover/`, a dated
folder a hand-over) with three forms of his changes: `CHANGES.md`, the journal's lines in
plain words (which thing, where, when), the commit they were made on, and the notes the land
teams need (the people's copies not updated; the pinned counts moving); `land.patch`, git's
diff of the zone's folder; and `journal.json`, the journal itself, which `gm-editor replay
JOURNAL --root CHECKOUT` applies by content on a newer tree whose tables the land teams
changed meanwhile: a changed line is found by its old text and written anew, an added row is
appended (an added item of `params.toml` to its array), a deleted row is found and taken out.
Every change is found first and only then are the files written, each read through its own
reader before it is written; a line not found any more is said by the thing's name and
nothing is written: never a half-applied table. The editor commits nothing, pushes nothing,
makes no pin and changes no count: proving a hand-over is the land teams' work.

"Newest main" brings the checkout to `origin/main` with the changes kept: `git fetch origin
main`; then the newest main must hold the editor's crate (`crates/gm-editor`), its wrapper
(`scripts/dev/land-editor.sh`) and the zone's folder, else it is refused in plain words ("the
newest main does not hold the editor yet") and nothing moves (2027-01-02: before this guard a
press while the editor was not yet merged took the crate and the wrapper out from under the
checkout, and the next start found nothing to run); then the hand-over folder is written
(nothing of his is lost), the zone's folder put back, the checkout moved (`git checkout
--detach origin/main`), the journal replayed on the new tables; when a change cannot be placed,
the checkout goes back to where it was and the journal is replayed there, and the words name
the things that met the land teams' changes. The programs are then of the old commit: the
wrapper, started again, builds the six anew when the checkout is at another commit than its
last build (`target/editor/built-at`). Rejected 2027-01-02: staying on the editor's branch and
merging `origin/main` into it, so that the button works before the merge too; it would leave
a merge commit of his own in his checkout (a commit nobody else has, named in every hand-over
as the one the changes were made on), and a conflict between the branch and `main` would be
his to resolve, at the keyboard, in a checkout he does not read. The guard costs one refusal
until the editor is on `main`, and nothing after.

## 8. What is not done yet
- Heights sculpted by hand: the ground comes from the generator; it would need a hand-made
  layer the generator adds after `relief.rs` (the land teams' code). The insides of rooms: the
  pieces' tables (`church.csv`, `cloister.csv`, ...) in each piece's own frame.

## 9. The writer's proof

`cargo test -p gm-editor`: every table and every places file of every land under
`assets/land/`, read and written back, is the same bytes, and the valley's `params.toml` too;
one cell changed changes one line and no other, and one value of one item of `params.toml`
likewise, its comment kept; rows, blocks and items added and removed leave the rest standing;
a thing set, deleted and put back leaves its file the original bytes and the journal empty; a
plot shifted and a clearing shifted change one line each and are put back; the lists name the
pack's models with their bounds, the content's creatures with their names and the words'
places; a journal of three changes is replayed by content on tables the land teams changed
meanwhile (a row added at their end, a block added), and on tables where one changed line is
gone it writes nothing and names the thing; the server refuses a request without the token,
with another host or from another origin.
