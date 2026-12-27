# Working documents of the abilities work (carried on 2026-12-27)

These are the working documents of the team that built the abilities' clips, effects,
feel and sounds between 2026-12-24 and 2026-12-27. They were kept outside the repository
and are carried here as they stood, for whoever goes on with that work. The way in is
`docs/HANDOVER-ABILITIES.md`; the contract stays `docs/FEEL.md` and wins over every page
here. Nothing in this folder is read by a build or a check.

**They are drafts, each of its own day.** A page says at its top which `main` it was read
against. Numbers in them (rows, bytes, clips) are that day's: the hand-over has today's.

## What is here

| File | What it is | Made by |
|---|---|---|
| `AUDIT.md`, `audit.toml` | The audit of every ability (97 rows on 2026-12-24): clip, effect, sound on use, sound on hit, telegraph, status visual; today's state and the target. `audit.toml` is the source, `AUDIT.md` the page made from it. `docs/FEEL.md` 7 names it. | package A2 |
| `KITS.md` | The eight bodies' kits and the order to close them in, and why. | A2 |
| `IDENTITY.md`, `identity.toml`, `identity_today.toml` | The identity table: colour, shape language and timbre for six elements and three physical kinds, as proposed and as the game had it. | A2 |
| `CLIP-GAPS.md` | What the free clip libraries lack for the kits. | A2 |
| `CATALOGUE.md` | **A proposal, nothing of it is built**: 37 new abilities, a first batch of 13, three rule changes for the owner. | A3 |
| `A1-machinery-study.md` | How the six verbs, the clips, the effects and the cues work today, and the build plan the packages followed. | A1 |
| `SORCERESS-KIT.md`, `sorceress/` | Her kit beat by beat (39 beats), and its data: the clips as drafted and as built, the effect recipes, the sound sets and patches, the reel scripts. | A4, A5 |
| `SOLDIER-KIT.md`, `soldier/` | His kit beat by beat: the blow half of the standard. Same data. | A6, A7 |
| `ELDER-KIT.md`, `elder/` | The Elder's kit. Same data, and `NOTES.md`. | A8, A9 |
| `review/RA1`, `RA2`, `RA3`, `RA5` | Four cold reviews of the work as merged: every finding with its place, its proof and its cure. The hand-over lists which are still open. | reviewer seat |
| `tools/` | The scripts that made `audit.toml` and `AUDIT.md` and checked the catalogue. Run from the repository's root. **Not run since they were moved here.** | A2, A3 |
| `soldier/*.py`, `*.sh`, `elder/*.py`, `*.sh` | The designers' own scripts for keying clips on the rig: a clip's specification, the arms solved against the rig, every frame checked for a weapon passing through its holder, the rows written into `assets/content/anims.toml`, the looking and the sheets. `CLIPS-AS-BUILT.md` section 0 in each folder says how they were run. **They name folders of the machine they ran on (now `cache/...`) and were not run since they were moved here**: read them as the method. | A7, A9 |
| `AP9/` | The scripts the first kit's effects were run and looked at with (the stage runs, the telegraph measured against what the zone catches, the sheets): the package that ended before its report (`docs/HANDOVER-ABILITIES.md` 6.1). Same warning. | AP9 |

In each body's folder: `clips.toml` (the clips' keys as built), `CLIPS-AS-BUILT.md` (what
was baked and what was corrected after looking), `recipes.toml` (the designer's effect
recipes, in the designer's own notation), `fx-as-content.toml` (the same in the form
`assets/content/fx.toml` reads, where a coder has carried them), `sound_sets.toml` or
`sounds.toml` and `patches.toml` (the sets and the patches as designed), `identity_kit.toml`,
`kit_wav.toml` and `reel*.ui`, `reel.conf` (the scripts a reel of the kit is recorded
with: `docs/HANDOVER-ABILITIES.md` 9.1).

## Paths in these pages

Every path of the machine they were written on is taken out. What is left reads:

- `docs/abilities/...`: a file in this folder.
- a path without a prefix (`crates/...`, `assets/...`, `scripts/...`): the repository.
- `gamengine-teams/...`: the team's working folder, **kept outside the repository** (its
  reports, briefs, pictures under `captures/`, sound files under `audio/`). Pictures and
  sound are not carried: the hand-over says how each is made again.
- `logs/...`, `cache/...`: the packages' logs and the tools' cache on that machine; not
  carried.
- `the checkout`, `the checkout-NAME`: the repository's checkout or one of its worktrees on
  that machine.
- `scratch/...`, `HOME/...`, `USER`: a temporary folder, the home folder and the user of
  that machine.
