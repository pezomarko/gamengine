# Working documents of the World goal (carried on 2026-12-27)

These are working documents of the team that built the open country between 2026-12-24
and 2026-12-27: three cold reviews with their harness files, two audits of the land
against the order, the valley's design study, the switch-over's files and one patch. They were kept outside the
repository and are carried here for whoever goes on with that work, because the cards of
the open work (World 1 to World 19, TB-78 to TB-96) name them. The way in is
`docs/HANDOVER-WORLD.md`; the contract stays `docs/WORLD.md` and wins over every page here.

**Nothing in this folder is read by a build or a check.** The `.rs` files are not part of
any crate, the `.py` files are run by nobody, the `.toml` file is a paste and the `.patch`
file is not applied.

**They are drafts, each of its own hour of 2026-12-27.** A page says at its top which
commit it was read or made against. `main` moved on through that day
(`docs/HANDOVER-WORLD.md` 3): the hand-over has the state at the day's end.

## What is here

| File | What it is |
|---|---|
| `review/RV13/REVIEW.md` | Cold review, 11:10 to 12:00: a gate that opens by the journey, the browser's wait, the City's row houses, the world's edge mountains. Two findings of the first rank (the shut leaves were solids for everybody; a jump with the Leap went over the walls and piers), both cured the same day by RV14's reading; one of the second rank still open (no check holds a land with a gate); five of the third, of which 7 is in the card World 13. |
| `review/RV13/patches/rv13_gate_probe.rs` | Harness: a standing hull swept across both gateways with nobody's bar set (finding 1). Appended to a file of `crates/gm-server` (the review names `src/zone/rest.rs`); needs built lands in `GM_TEST_LANDS`. |
| `review/RV13/patches/rv13_gate_ways.rs` | Harness: the ways round and over a gate, five test modules (the ways, the route, the way out, whose skill, a newcomer; finding 2). Appended to the same file; needs a built land with the two `gm_gate` rows in `GM_TEST_LAND`; `RV13_SLOT` names the active pressed. |
| `review/RV13/patches/rv13_mountains_near.rs` | Harness: how near the mountains' new walkable ground lies to ground the land check's flood reaches. Appended to `crates/gm-tools/src/land/valley/tests.rs`; builds the country twice. |
| `review/RV13/patches/rv13_rest_beyond_gate.py` | A script over the land's tables: the points of the valley's outline whose nearest rest place lies outside it. Its first lines name its four arguments (files under `assets/land/`). |
| `review/RV14/REVIEW.md` | Cold review, 13:25 to 14:35: a dash that follows the ground on land, navigation tiles built off the tick's thread, a squad lent in the valley. Nothing of the first rank; two of the second (the valley open on foot at two places; a squad held by an idle commander); six of the third. Findings 2, 3 and 4 are the card World 8. |
| `review/RV14/patches/rv14_held.rs`, `rv14_stuck.rs`, `rv14_more.rs` | Harness, each a file of its own for `crates/gm-land/tests/`: the held move on shapes, slopes and the valley's real ground; the places where it stood still; an old client against a new zone, and zone against prediction to the bit. |
| `review/RV14/patches/rv14_ring_addition.rs`, `rv14_corner_addition.rs`, `rv14_flood_addition.rs`, `rv14_leap_addition.rs` | Harness, appended in this order to a copy of `crates/gm-land/tests/ways_out.rs`: the ring of trials made wider, the south-west corner, the flood of where a body stands with both gates shut and the mover on its ways, the Leap at the walls beside the gates. `GM_TEST_LAND`; `RV14_AT`, `RV14_OUT`, `RV14_BLOCK`, `RV14_TRIES`. |
| `review/RV14/patches/rv14_lend_line.rs` | Harness: the line of `--lend-most` (findings 3 and 4). Lines for the inside of the tests module of `crates/gm-server/src/zone/lend.rs`. The card World 8 asks for these as tests. |
| `review/RV15/REVIEW.md` | Cold review, 14:50 to about 15:25, **cut short**: the air-climb cure on land, in part. The walk gate and the land check's flood were not opened (the card World 14). Three findings of the second rank, two of the third: the card World 2. Answered 2026-12-27 (board card TB-79; docs/WORLD.md 4, "What the cure took from a body"): findings 1 to 3 cured, 5 measured as one link, 4 left to the owner. |
| `review/RV15/patches/rv15_walk.rs` | Harness, a file of its own for `crates/gm-land/tests/`, written against the branch that holds the cure (`world/no-air-climb`, not on `main` on 2026-12-27). Tests 1, 2, 3, 6 and 7 make their own lands; `rv15_4`, `rv15_5` and `rv15_8` are ignored, need a built country in `GM_TEST_LAND` (grid by `RV15_STEP`) and **were never run**. |
| `review/RV16/REVIEW.md` | Cold review, 16:55 to 17:24, of what RV15 did not open (the card World 14): the world walk gate and the land check's flood of the shut valley, read on `main` 45422458. Three findings of the first rank: a stop of 2.4 s at every border passes the gate's stall line and a freeze of the zone is not seen; eight corrections a leg of any size pass as no loss of position; the flood is green on a land with no gate's row. Four of the second (the legs skip the Great Square on each City visit: run; the flood's body has no jump and no Leap; bars of any height; the walls' rule stops at 17 m). Only the gate's cut code and the walker's harness were run; all of the flood was read. Its findings are the cards TB-124 and TB-125. |
| `review/RV16/patches/rv16_walker.rs` | Harness, a file of its own for `crates/gm-bot/tests/`: gm-bot's walker on the gate's eight legs with a body that goes where the walker faces (no mover, no land). Ignored; needs `RV16_LEGS`, a directory of the gate's `leg-N.txt` files. Prints and judges nothing. |
| `audit/VALLEY-2026-12-27.md` | Monastery Valley held against the order, row by row, with the view that showed each: 147 rows; 116 stood, 30 in part, 1 not, on the morning of 2026-12-27. The card World 15 recounts it. |
| `audit/COUNTRY-2026-12-27.md` | The City and the seven blocked-out zones held against the order: 108 rows; 94 stood, 14 in part, none missing, the same morning. The card World 16 recounts it. |
| `switch-over/READY.md` | The switch-over's checklist, 56 lines, each with its state at the wrap-up of 2026-12-27 and where its data or code is. Read it first of the four. |
| `switch-over/PEOPLE-AND-COORDINATES.md` | Every person of the play stack and every coordinate a gate's script names, in today's Town and on the land, from the land's own tables. |
| `switch-over/NOTES.md` | What packages and reviews found after the checklist was written; the gates' hinges and swings; the gate rows a test land was built with. |
| `switch-over/make-switch-over-patch.py` | Writes the switch-over's data change (five files) from any checkout into a folder, and fails when `main` has drifted from a text it expects. `python3 -I docs/world/switch-over/make-switch-over-patch.py CHECKOUT OUT`. |
| `switch-over/valley-part.toml` | The valley's three stages, their trials and their words: three pastes for `journey.toml`, `trials.toml` and `en.toml`. Not on `main`. |
| `audit/COUNTRY-views.csv` | The country audit's own views table, 96 views (id, name, eye, yaw, what the view must show), so that the audit's frames can be taken again. Forty-six of them are rows of the land's tables (`assets/land/six/views.csv`, and the City's `C01..C07` of `assets/land/pair/views.csv` as `Y01..Y07`); **the other fifty have their eyes in no table of the land**. Line ends made LF; otherwise as it stood. |
| `W6-valley-design.md` | The valley's design study of 2026-12-24 (1,146 lines as written): the journey re-placed, places and signposts, people, the three stages after the Rite, life and death, sound, the asks E1 to E20 and A1 to A15, and the switch-over's checklist (its 8.2) that `switch-over/READY.md` answers line by line. **A proposal of its day**: its head says what was decided otherwise since. |
| `monastery/DECISIONS-2026-12-30.md` | Carried on 2026-12-30, of another day than the rest of this folder: what Josip ordered and decided that day for the starting valley (the start and the whole training ground in the monastery, Toma's questions, Sveti Ćiril, Glagolitic letters, the letters č ć đ š ž, hills and a forest), and what was decided in his place. Its section 14 is the later word. The contracts amended from it: `docs/START.md` 2, 3.3, 4, 5 and 8.3, `docs/WORLD.md` 16. |
| `monastery/REVIEW-2026-12-30.md` | The review of that page against `main` 51f64814, with the evidence by file and line, the tests and tables that go red by design, where each budget line stands, and the work cut into fifty-six cards (forty-one new, filed as TB-190 to TB-230) with their order. |
| `patches/glacis-2026-12-27.patch` | The valley's pass walls made lighter by a glacis (the card World 9): a ditch before the wall where its line climbs, in the generator and `assets/land/valley/params.toml`. Made on the branch `world/valley-walls-and-small-cures`. With it 31 shots at 64 ticks a second still got out (30 at the Narrows' west climb, one at the West Pass), and it was left out of the branch. Its maker's note: after it the pinned rock counts in `crates/gm-tools/src/land/check.rs` move (the glacis moves 1 to 4 rocks). `git apply --check` passes on `main` a4d26e88 and on that branch as it stood on 2026-12-27 at 16:00; it was not built or run again here. |

## The harness files

A file under `review/*/patches/` is what a reviewer ran once: copied into the crate its
first lines name (or appended to the file they name) for one command, and taken out by the
same command. They are carried byte for byte. To use one:

- copy it where its first lines say, in a worktree of your own; never commit it into a
  crate as it is (its own words "not for the repository" mean that). The card that names
  it says what to turn into a test that judges;
- it was written against the commit its review names. `main` has moved: a harness may need
  a name changed before it builds. None was built again for this hand-over;
- most print and judge nothing: read the review beside the output;
- the ones marked `#[ignore]` need a built land: `GM_TEST_LAND` is the land's directory as
  an absolute path (a test runs in its crate's directory), made by `gm-tools land build
  country --out DIR`.

## Paths and names in these pages

Every path of the machine they were written on is taken out. What is left reads:

- `docs/world/...`: a file in this folder. A path without a prefix (`crates/...`,
  `assets/...`, `scripts/...`): the repository.
- "the package's log", "log 04", `01-synthetic.log`: a log of the package or the review
  that wrote the page. Not carried.
- A view's id (`V14`, `H02`): a row of a views table of the land (`assets/land/valley/`,
  `six/`, `pair/`, each `views.csv`), where the page's head says so; the picture itself is
  not carried, and the head says how a view is taken again.
- `K12`, `G18`, `RV14` and their like: the packages' keys (K a coder's, G a designer's, RV
  a review). `W6` is the valley's design study, `docs/world/W6-valley-design.md`;
  `docs/WORLD.md` 16 is its contract. `W3`, `W4` and `W5` are the studies before it (the
  drawn plan's data, the look, the test pair), not carried. "The orchestrator" and "the
  architect" are the session that ran the team and decided in the owner's place.
- "run 8", "run 9" in RV14: the day's eighth and ninth runs to `main`, pull requests 436
  and 445 (the team's fifteenth and sixteenth: `docs/HANDOVER-WORLD.md` 3).
- A commit of a branch named `world/...`: most reached `main` inside a run's merge. The
  branches that did not are listed in `docs/HANDOVER-WORLD.md` 4.

Not carried: the packages' reports and briefs, the orchestrator's log, every picture and
every log; the audits' own scripts, the valley audit's own eyes (its N, M, W, X and P
frames) and the country audit's table of crossings.
