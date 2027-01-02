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

The plan is `gm-tools land picture` of the built land (the ground's kinds shaded by the sun,
the water, the solids in their paints, the trees' crowns, the pieces, the places): the zone
whole at 2 m a pixel, and windows of two tiles by two at 0.5 and 0.25 m a pixel as the view
closes in, each drawn once (about 2.5 s) and kept under `target/editor/plans/` by the land's
hash. Its frame is the tiles' (`x0 = column * side`, `y0 = row * side`), so the page registers
it without a word from the drawer.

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
  target/editor/lands`), muted unless the wrapper was started with `--sound`. The first time
  there is no character: the client shows the login, the owner makes an account and a
  character and arrives at the Gateway; the client writes the character's name into the
  slot's settings, and the next Play sets it down where he pointed.

What the first tester found, cured 2027-01-02 (the same day): a picture request is capped
in the server (at most 16 tiles at a fine scale, 400 at 2 m and coarser, 4,096 by 4,096
pixels; a whole land at 0.0625 m a pixel had eaten 2.6 GB), and the land's lock is not held
while a picture is drawn; the first start builds the land by itself (about 12 s) and says so;
a second start on a taken port says the editor runs already; a bad spot request is refused and
the spot stays; the hub's colour codes are stripped from the job's log. Play's client signs in
by itself when the page was given the password (kept in memory for this start only, never
written) and the slot's settings remember the account and the character (the client's own
`--user`, `--password`, `--character`); "Close client" asks the client to end first, and Play
waits, saying so, while the hub still holds a just-closed character as playing (up to a
minute). The wrapper stops the slot's stack whole when it ends (Ctrl+C, a closed terminal),
and a start that finds a half stack (its Postgres up, its hub down) stops it and says so.
On the page: a thing or a built instance under the click wins over the area that holds it (an
area answers at its edge, or when nothing else is there); a job's result comes first in plain
words with the whole log folded under it, a running job shows its elapsed time and what it
takes; a north arrow, a scale bar, the pieces' names at every scale, the newcomers' arrival
marked; the picked panel says in a sentence what a thing is, whose, where in metres and which
way it faces, the row's cells folded under it; every time shown is the machine's local time.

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

## 6. What is not done yet (the slices after the second)

- The ground: fields and crops, ways, level pads, trees and clearings, as the tables allow
  (`params.toml [fields]`, `[levels]`, `[roads]`, `clearings.csv`).
- The hand-over: the patch (`git diff -- assets/land/ZONE`) with a list in plain words of what
  changed (which thing, where), and "bring in the newest main" that keeps the edits (the patch
  out, the checkout moved, the patch applied again; a conflict said in words with the thing's
  name, never a half-applied table).
- Heights sculpted by hand: the ground comes from the generator; it would need a hand-made
  layer the generator adds after `relief.rs` (the land teams' code). The insides of rooms: the
  pieces' tables (`church.csv`, `cloister.csv`, ...) in each piece's own frame.
- A `gm-tools land plan` that reads only the window's tiles: today a window's picture costs
  about 2.5 s, nearly all of it the reading of every tile of the land.

## 7. The writer's proof

`cargo test -p gm-editor`: every table and every places file of every land under
`assets/land/`, read and written back, is the same bytes; one cell changed changes one line
and no other; rows and blocks added and removed leave the rest standing; a thing set, deleted
and put back leaves its file the original bytes and the journal empty; the lists name the
pack's models with their bounds, the content's creatures with their names and the words'
places; the server refuses a request without the token, with another host or from another
origin.
