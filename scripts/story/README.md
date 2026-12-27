# The story's generators (2026-12-26)

Fourteen files under `docs/story/content/` are written by a script and not by hand: the
quest graph, the twelve build sheets and the index. These are the scripts, and the checks
that were run on what they wrote. They are the content lead's working tools from the three
rounds of 2026-12-24 and 2026-12-25, published as they were run. One thing was changed for
this folder: every path is counted from the script's own place (`paths.py`). They are not
engine code and follow none of its rules for size.

Python 3.11 or later, and nothing to install. Run them from anywhere:
`python3 scripts/story/graph_gen.py`.

## 1. What writes what

| File | Written by | From |
|---|---|---|
| `GRAPH.md` | `graph_gen.py` | `QUESTS.md` (read by `qparse.py`), the hard needs in `graph_data.py`, the walk in `graph_sim.py` |
| `SLICE-QUEENS-VALE.md` | `slice_gen.py` | `slice_data.py`, `QUESTS.md`, `graph_data.py` |
| the eleven other `SLICE-*.md` | `sheet.py CODE`, or `sheet.py ALL` | one `land_*.py` each, `ablib.py`, `sheetlib.py`; `BESTIARY.md`, `BOSSES.md` and `PEOPLE.md` (read by `bparse.py`), `QUESTS.md` |
| `INDEX.md` | `index_r3.py` | `INDEX-before-round-3.md`, which is the index as the second round left it, and the counts of the sheets |

The codes are QH, SM, MI, PB, US, PO, FC, PM, GV, YR and QR (the rest of Queen's Vale). A
row is written once, on the first sheet that needs it, so `sheet.py PO` reads every land
before the Ponor and writes the Ponor's sheet alone. The order for all of it is
`graph_gen.py`, `slice_gen.py`, `sheet.py ALL`, `index_r3.py`.

To change a generated file, change its data or its script and run it. A change made in the
file itself is lost at the next run. That holds for `INDEX.md` too: its sections 1 to 11
are in `INDEX-before-round-3.md`, and 12 and 13 are in `index_r3.py`. `BESTIARY.md`,
`BOSSES.md`, `PEOPLE.md` and `QUESTS.md` are written by hand and are what the rest reads.

## 2. What they read of the game

`assets/content/abilities.toml`, `creatures.toml` and `items.toml`, and
`assets/words/en.toml` and `lint.toml`, as they stand in the tree. A row is called built,
a name taken or a word banned by what those say on the day. So the same script can write a
different sheet, or stop, after the tables change.

`slice_check.py` is a port of the loader's rules for ability and creature rows, and
`wordlint.py` of the words lint. They are not the tools. The field names and the list of
built models in `slice_check.py` are as they stood on 2026-12-25 and do not follow the
engine. `gm-tools words check` and the loader are the real test, and were not run.

## 3. The checks

A generator stops, and writes nothing, when its own check finds an error (`--force` writes
anyway). These read what was written:

| Script | What it does | Its answer |
|---|---|---|
| `verify.py SLICE-*.md` | every TOML block parses, tables are even, lines are short | problems, by sheet |
| `audit_r3.py` | reads every block back out of the twelve sheets and checks the union as one set of tables against the tree's | problems; and the needs that no opening mirrors, which is by design (`INDEX.md` 13) |
| `stats_r3.py` | builds every sheet without writing and counts | errors by sheet, and the counts `INDEX.md` prints |
| `check_bestiary.py`, `check_quests.py`, `counts.py` | the shape of each entry in the hand-written files, and their counts | problems |
| `graph_sim.py` | walks the graph as each of the eight bodies | what is left over, and the loops |
| `wordlint.py FILE` | lints every quoted string of a file | strings with problems |
| `postcheck.py`, `postcheck2.py`, `postcheck3.py`, `givercheck.py` | read the posts and the givers of the sheets against `BESTIARY.md` and `QUESTS.md` | lines to look at, not errors: each was read and judged by hand |
| `cands.py CODE` | lists what a land's sheet has to cover | a list |

`_r3` in a name is the third round.

## 4. How this folder was checked

- **On the tree the files were made on** (`fe39ec61`, 2026-12-25): the four generators were
  run on a copy of it, and all fourteen generated files came out as they are committed, byte
  for byte. Every check ran, and none reported an error.
- **On `main` of 2026-12-26** (`37d9c515`): the graph, the eleven sheets and the index came
  out byte for byte again, with no error. `slice_gen.py` stops with five errors, which are
  one: the words table has a row `person.miller` now (the valley's, commit `2fd7d565`), and
  the Vale's sheet proposes that key for Stanimir. One of the two has to take another key.

## Rejected

- **The round's edit scripts.** Eleven scripts changed the hand-written files once, in the
  second round. Their work is in those files and they cannot be run again, so they are not
  here.
- **A package, a test runner, a lint for these.** They are thirty-six scripts that write
  fourteen files.
  If the sheets become rows in `assets/`, the checks worth keeping belong in `gm-tools`.
