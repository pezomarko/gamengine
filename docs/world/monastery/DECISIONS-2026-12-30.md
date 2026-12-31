# Monastery Valley: the start moves into the monastery. Decisions

> **Carried into the repository on 2026-12-30 as it stood at 12:40 CET that day**, with the
> paths of the machine it was written on taken out (board card TB-190, "Monastery 1"). It is
> the record of what Josip ordered and decided on 2026-12-30 and of what was decided in his
> place, **not the contract**: `docs/START.md`, `docs/WORLD.md` 16 and `docs/STORY.md` are,
> and they win. Sections 1 to 13 are the page as it was written before the review; section
> 14 is the later word and says which of their lines no longer hold. The review is
> `REVIEW-2026-12-30.md` beside this page.

Written 2026-12-30 11:10 CET, from the conversation between Josip and the orchestrator of the
same morning; sections 11 and 12 added at 11:25 CET. This page records what was decided before any work began. **Nothing is built,
no card is filed and nothing in the repository is changed yet.** Work starts on Josip's go.

It is written for the team that will do the work and for whoever reads it cold. Where a line
is Josip's it says so; the rest is the orchestrator's, taken as product and architect, and
Josip may turn any of it back.

---

## 1. The goal

Finish the starting zone, Monastery Valley, completely, with four changes that Josip ordered
on 2026-12-30:

> "regarding the starting point, I want it to be in that monastery. I want it to have enough
> quests so it will let player become somewhat familiar of the class he plays. Add some
> glagolic symbols at the monastery structure also. Regarding npcs and questgivers, which are
> linked ot the story, can we also add Toma Akvinski as one of the questgivers. Also I want
> the head of monastery to be Sveti Ćiril."

"Finished completely" keeps the meaning of the order of 2026-12-24 (`docs/HANDOVER-WORLD.md`
1): the valley's nine conditions hold (land, landmarks, the start phase re-placed, places,
people, things to do after the rite, life and death, sound, "it holds"), the switch-over is
applied, and a play session is prepared for Josip (one command and a page of what to look
and listen for).

## 2. The team

| Seat | Who | Does |
|---|---|---|
| Orchestrator, product, architect | Claude Fable, high effort | The amendment to the contracts, the cards, the briefs, the decisions, the merges |
| Developer | one Claude Opus, xhigh effort | The code, the land's tables, the content rows |
| Graphic designer | one Claude Opus, xhigh effort | The Glagolitic stones, the looks of Ćiril, Toma and the monks, the training ground's dressing |
| Tester | one Claude Opus, high effort | The land check, the journeys, the 1080p views, the recount against the nine conditions |

The designer's seat was offered "if needed". It is needed (section 6).

## 3. Josip's seven decisions (2026-12-30)

| # | Question | Decided |
|---|---|---|
| 1 | Who Sveti Ćiril is | The living saint himself, the maker of the people's letters, and the head of the monastery |
| 2 | Who Toma Akvinski is | A learned friar from Aquino, schooled in the pope's church, who left it and takes no side |
| 3 | How much moves to the monastery | **The whole training ground**, not the arrival and the class lessons alone |
| 4 | The Vale's story quests (the boundary stone, the Black Mill and the rest of `docs/story/content/SLICE-QUEENS-VALE.md`) | Left out of this round |
| 5 | Name and place | The built land stays in the north-east and keeps the name "Monastery Valley". The story follows the land |
| 6 | The letter Ć | The words table's charset grows for it ("Increase charset for this") |
| 7 | Merging | The team merges to `main` ("merge it yes"), through green whole-check runs as the earlier world teams did |

Rejected by these answers: an abbot who only bears the saint's name; the saint as a presence
at the altar only; Toma as a man still of the pope's church; the Yard staying in the valley's
heart; renaming the valley "Queen's Vale"; writing the name "Sveti Ciril" in ASCII.

## 4. How each wish sits in the story

The story's contract is `docs/STORY.md`; its present is the winter of 1097.

- **Sveti Ćiril.** The historical Cyril died in Rome in 869. In the story he is alive, kept by
  what the story already names as one way the old knowledge is given: "God's blessing on a
  long and righteous life" (`docs/STORY.md` 4, "The old knowledge"). Rome says he died there
  and shows a tomb; the story calls that Rome's claim. This is the story's own reading and is
  to be written as one, the way `docs/STORY.md` 2 sorts Zvonimir. He is the head of the
  house, gives the newcomer's first task and hears the Rite at the church's altar. The abbot
  the story has today, Dobrovit the Builder (`docs/story/content/PEOPLE.md` 6), becomes his
  prior, who roofs the church.
- **Toma Akvinski.** The historical Aquinas was born in 1225 and was a doctor of the Latin
  church, which Josip's word of 2026-12-26 makes the enemy. In the story he left that church
  and takes no side: the story already names "an old monk who takes no side" as a keeper of
  the old knowledge (`docs/STORY.md` 4). He gives the class quests, each put as a question
  that is answered by a deed. Also the story's own reading, to be written as one.
- **The Glagolitic letters.** The story already has them as the people's own letters: "a word
  written in them holds" (`docs/STORY.md` 4, "The Tongue"), and the quest catalogue already
  pays "one letter" as a reward. So the stones on the monastery need no new canon.
- **The training ground in a monastery.** The story has the Yard as the place "where the
  king's host makes fighters of whoever comes", and says of the valley's monastery that the
  Templars burnt its roof this winter (`docs/story/LAND.md` 3). The king's host therefore
  keeps its training ground inside the monastery's wall. (The orchestrator's.)
- **The valley's place.** `docs/STORY.md` 7 puts the starting valley south of Pomer as
  "Queen's Vale"; that row and `docs/story/LAND.md` 3 are rewritten to the built land: the
  north-east, "Monastery Valley". `docs/STORY.md` 11 already says "the real map decides
  where each land lies".

## 5. What decision 3 means for the land

Measured from `assets/land/valley/` on `origin/main` (51f64814, 2026-12-28).

- **It fits.** The training ground today is the gateway (28 × 16 m), the practice ground
  (79 × 84 m), the range's lane (27 × 84 m) and the three rings (80 × 30 m): about
  110 × 130 m together. The monastery's area is 495 × 465 m (x 2850 to 3345, y 3330 to
  3795 in plan metres). The court is on a slope, so the ground gets a level terrace.
- **The old site is cleared.** The Gateway, the Yard, the range, the rings and the masters'
  shelter in the valley's heart become open ground south of the Green.
- **The Green is no longer on the way.** From the monastery's gate the Dungeon's door is
  about 650 m west in a straight line; the Green is about 1.1 km south. So the smith and
  the market become the first stop after the Rite, not a stop before the Dungeon.
- **Redone because of it:** the land's tables and pins, navigation, the standard views, the
  people's places, the rest places, the journey's recordings, the audit's rows for the
  heart, and the part of the prepared switch-over data that names the Gateway and the Yard
  (`docs/world/switch-over/`).

## 6. The journey as it will be

"Class" is one of the eight bodies (Soldier, Veteran, Brute, Huntress, Sorceress, Elder,
Whelp, Thief) with its starter weapon's kit of six cells: Attack, Guard, Body skill, Second
move, Weapon skill, Signature.

Before the Rite everything happens at the monastery and the Old Quarry:

1. **Arrival** in the monastery's court. Sveti Ćiril gives the first task: a blow on a dummy.
2. **Toma's first three questions**: Attack, Guard, Body skill.
3. **The Sparring Master's trial** in the training ground opens the Second move; Toma's
   fourth question.
4. **The cart track to the Old Quarry and the Dungeon.** The Weapon skill opens at the Gate;
   Toma's fifth question is carried down and answered in the Hall.
5. **The Warden**, then back to the church: **the Rite** before Sveti Ćiril.
6. **The Signature wakes**; Toma's sixth question.

After the Rite, the rest of the valley, as built:

7. The Green (smith, market), the three fights with a lent squad (Orchard Wood, the Captain
   at the Spring, Ridge Wood), the two gates (the Narrows, the West Pass), the City.

So each body has a line of six class quests, one for each cell of its kit: 48 rows on one
mechanism. The seven stages of the ladder (`assets/content/journey.toml`) keep their trials,
what they open and what they pay; the three fights keep their data
(`docs/world/switch-over/valley-part.toml`).

## 7. What the orchestrator decided, unless Josip says no

- **The class quests are required**, not optional. The first journey becomes longer than
  thirty minutes; it is measured with the bot's journey and the number written into
  `docs/START.md`.
- **They pay no coin**, so the economy of `docs/ECONOMY.md` 12.1 is unchanged. Each pays one
  Glagolitic letter, lit in the cloister.
- **No separate quest log.** Givers are marked in the world, the objective line shows the
  current quest and the journey tab lists them.
- **The laws that stay**: no levels, no experience, nobody is asked to kill ten or to bring
  ten of anything, no reward above two silver.
- **The class quests read each cell's name and effect from the content**, because the
  abilities are being changed by Marko's sessions now; their words follow his ledger.
- **The Glagolitic stones**: real letters in the Croatian form, with real texts. The
  letters' names in order round the cloister, the church's door lintel, the altar's front,
  the bell tower, and one slab in the church after the Baška tablet's form.
- **The switch-over is included.** New characters start in the valley and the Town stays as
  a test map. This changes where Marko's sessions land by default.
- **Size lines** move only by the existing rule (`PLAN.md` 2.6: measured, written down,
  nothing cheap left to cut).
- **The small looks decisions left open by the recount of 2026-12-27** (the crane's size, the
  word "tarn", the camps' marks) are taken as product.
- **The charset** grows by č ć š ž đ, capital and small, in the words table's lint and in
  the fonts of the native client and both browser builds.

## 8. What these decisions override

Each is amended in its contract, dated, with what was rejected, when the work starts.

| Written rule | Where | Becomes |
|---|---|---|
| "The journey's stages and numbers do not change, only where they happen" | the order of 2026-12-24 (`docs/HANDOVER-WORLD.md` 1) | Class quests are added; the ladder's own stages and numbers stay |
| Arrival at the Yard's gateway in the valley's heart; the Rite alone at the monastery | `docs/START.md` 2 and 5, `docs/WORLD.md` 16, `docs/world/W6-valley-design.md` | Arrival and training in the monastery |
| "No giver, no log" for what there is to do in the valley | `docs/world/W6-valley-design.md` 0.2, the team's rules page | Givers and a quest table; still no separate log |
| History as the sources give it, to 1097 | `docs/STORY.md` 3, law 1 | Ćiril and Toma enter as the story's own reading, said so in the text |
| The starting valley is south, "Queen's Vale", its abbot Dobrovit | `docs/STORY.md` 7 and 11, `docs/story/LAND.md` 3, `docs/story/content/PEOPLE.md` 6 | North-east, "Monastery Valley", its head Sveti Ćiril, Dobrovit his prior |
| The words table takes printable ASCII only | `docs/WORDS.md`, `docs/STORY.md` 11 | ASCII and č ć š ž đ |
| The valley's ground is the design study's, rule for rule; its woods are seven models at 40 a hectare | `docs/WORLD.md` 16, `assets/land/valley/params.toml` `[trees]`, `docs/CONTENT.md` 14.6d | The ground and the forest of section 11 |

## 9. Carried over from the open board

The valley's open cards at 2026-12-30 10:42, all of which stay in scope:

| Card | What | State |
|---|---|---|
| TB-84 | The switch-over (eight steps) | not started; part of its prepared data is redone (section 5) |
| TB-86 | The valley's closing walls | not started |
| TB-88 | The valley's water, what is left | in QA |
| TB-125 | The shut valley's check: three findings open | fixing |
| TB-94 | The play session for Josip | not started |
| TB-96 | The hand-over at the end | not started |
| TB-54, TB-57, TB-76, TB-141, TB-143, TB-158, TB-159 | Small faults of looks, sound and walls | not started |

Out of scope: the City and the seven blocked-out zones (TB-93), the generator's three small
cures where they do not touch the valley (TB-90), and the Vale's story quests (decision 4).

## 10. How the work is run

- Every piece of work has a card on the board first (team `world`), kept true while it is
  worked. This page is carried into the repository by the first card.
- Each seat works in a worktree of its own from `origin/main`. The checkout
  the main checkout stands far behind `main` and is not worked in.
- Merges go through the whole check, one run at a time under its lock, as
  `docs/HANDOVER-WORLD.md` 7.4 describes. Other sessions use the same machine.
- Nobody has walked the valley yet. Every judgement until the play session is an agent's,
  from pictures, traces, bots and tests.

## 11. The land: smaller in feel, hills, a proper forest (added 2026-12-30 11:25 CET)

Josip, 2026-12-30, after the decisions above:

> "the zone, it feels big and it doesnt have enough hills and really big trees. Also the
> trees are all the same, I want them more randomized, so it looks like proper forest."

### 11.1 What the land is today

Read from the standard views of the recount (2026-12-27) and from `assets/land/valley/` on
`origin/main` (51f64814).

- The valley floor is one smooth lawn: from almost anywhere the far wall is seen 1.5 km
  off, and the mountains rise from the plain along a straight line.
- The woods are five patches at the edges, 9,203 trees. The open floor has 166 oaks (the
  rule `meadow`).
- A wood is four models (`oak`, `oak_b`, `broadleaf`, `broadleaf_b`) on an even grid, about
  11 m apart (40 a hectare), in one colour. A tree differs from the next by its turn and by
  a scale of 0.85 to 1.4.
- The tallest model is 15.3 m at scale 1, and nothing a rule places reaches 20 m.

### 11.2 Josip's five decisions

| # | Question | Decided |
|---|---|---|
| 1 | The size | The outline stays. The valley is made to feel smaller: a start pocket, foothills, forest |
| 2 | Forest or meadow | Forest is the default; the fields, the Green, the farms, the orchard and the terraces are clearings in it |
| 3 | The trees' sizes | Three: ordinary 12 to 20 m; old 25 to 35 m, about a fifth of a wood; a few giants of 40 to 50 m as landmarks |
| 4 | Hills | Rolling ground everywhere and named hills: "you can have more than 8 hills" |
| 5 | When | Together with the monastery move: the land is rebuilt once |

Rejected by these answers: shrinking the zone's outline (it is joined to two neighbour
zones); a meadow valley with more woods; a second rework of the land after the first.

### 11.3 What is built from them (the orchestrator's design)

- **The start pocket.** The monastery, the training ground and the cart track to the Old
  Quarry sit in an enclosed vale of 400 to 500 m, closed by hills and forest. The wide
  valley is first seen on leaving it. The quality is the abbey start of the reference game;
  the place is this world's own.
- **Foothills.** Wooded slopes come in from the mountains' feet and take up the empty
  margins, so no wall rises from a flat plain.
- **Rolling ground** on the whole floor, 3 to 10 m high, so the horizon closes at a few
  hundred metres.
- **Named hills** of 20 to 60 m, more than eight, each with a reason to climb it (a giant
  tree, a shrine, a standing stone, a view). Their number and places are set in the land's
  design. 2026-12-31: after the first look at the bare ground (the hills read as low
  swells) Josip chose the strong hills, all nine: 55 to 110 m over their floors, one side of
  each walked to the top at 23 to 29 degrees, rock on the others (built by board card TB-198,
  `docs/WORLD.md` 16).
- **What does not move:** every place stays level and where it is, apart from the training
  ground (section 5); the stream and its reaches still run downhill; the roads follow the
  new ground.
- **The forest.** Clumps and glades in place of the even grid; saplings, old trees and dead
  trunks; kinds by site (alders at the water, pines high and on rock, oaks on the floor);
  understorey through the whole wood; each tree with its own lean and shift of colour.
- **More kinds of tree.** The art kit the seven trees come from has more than the seven;
  the designer takes what fits and builds the old trees and the giants for their size (a
  small tree drawn three times as large looks coarse).
- **Where the giants stand:** on the Green, in the monastery's court, on hilltops, one in
  the heart of each wood.

### 11.4 What it costs, and the limits it meets

- **The land is rebuilt**: the ground's rules, the pins, the check heights, navigation, the
  54 standard views, the audit's 147 rows. The recount and the measurements of 2026-12-27
  describe a land that will no longer exist and are taken again.
- **Frame time is the tight budget.** On the integrated GPU at 1080p two valley views
  already sit at one 60 Hz frame at p99 (V01 16.7 ms, V06 18.0 ms, measured 2026-12-27).
  The forest is measured before and after, and what is drawn far off is cut to hold it.
- **The scenery pack** holds 126 models under a cap of 128 (`[art] max_scenery_models`):
  the cap moves, by the rule of section 7.
- **A model is stored at most 256 units (8 m) tall** and placed larger. Giants strain this:
  the developer says whether a larger placement holds or the limit grows.
- **A tree's own colour shift** needs a change to how the client draws a tree.

## 12. The order of the work

1. The amendment to the contracts and the cards on the board.
2. The land: the ground (the pocket, the hills, the foothills, the training ground's
   terrace), the training ground moved, the old site cleared. The charset beside it.
3. The forest and the art: the trees, the Glagolitic stones, the looks of Ćiril, Toma and
   the monks. Then one page of before-and-after pictures for Josip, since the look is a
   matter of his eye; he may skip it.
4. The quest table, the 48 class quests, the journey re-placed.
5. The valley's open cards (the walls, the water, the shut valley's check), the
   measurements and the recount taken again.
6. The switch-over, and the play session for Josip.

## 13. Open questions

None at 2026-12-30 11:25. The work waits for Josip's go.

## 14. The review, and the go (added 2026-12-30 12:40 CET)

A reviewer (Claude Fable, max effort) held this page against the repository and wrote
`REVIEW-2026-12-30.md` beside it, with fifty-six cards and
a prompt for the orchestrator (kept outside the repository).
**Where the review disagrees with sections 4 to 7 and 11.3 above, the review is the later
word.** Josip's own orders and decisions, quoted above, stand.

Josip, 2026-12-30, on the review's six open decisions and the orchestrator's
recommendation to take the reviewer's answer on each: "do per your recommendations. Ok
start the prompt". That is the go.

| # | Decision | Taken |
|---|---|---|
| 1 | The class quests | **Offered**, not required: nothing waits for them (this replaces section 7's first point) |
| 2 | Their shape | **Six questions by kit cell**, the same for everybody, each answered with one's own kit; the first three are answered in the Sparring Master's rounds (this replaces "48 rows" of section 6) |
| 3 | Where Sveti Ćiril stands | At the church's altar. Dobrovit the prior greets the newcomer in the court; Toma asks at the training ground |
| 4 | The forest's bounds | 65,536 placed things a zone and one 60 Hz frame at the 99th frame on the integrated GPU stay as the bounds; the scenery pack's cap goes from 128 to 160 |
| 5 | Looks at pictures | Two: the bare ground first, then the forest and the art |
| 6 | The Town after the switch-over | One switch away; the choice at Play kept where both run; Marko's lead told before the default flips |

Taken in Josip's place by the orchestrator, as the review recommends (its section 5); he
may turn any of them back:

| # | Decision | Taken |
|---|---|---|
| 7 | The letters' form | Round for the saint's own letters, the Baška tablet's hand for the brethren's |
| 8 | Toma and the story's neutral monk | He is that monk, gives nothing of the old knowledge in the valley, and is "brother Toma", the house's guest |
| 9 | The story's reach this round | The first act re-placed, the valley's row made true, the other lands left open; the two Vale build sheets get a dated head |
| 10 | The Arena after the Rite | On foot, with words and signposts that say so |
| 11 | Which land the play stack serves | The whole country if the City's places hold; else the first build |
| 12 | The display face | Left as it is |
| 13 | The old worktrees' build output; the stage slots | **Not answered by Josip.** Nothing is removed. The team takes the stage slots 36 to 39, which no session has used |

What the review corrected in this page, so that nobody builds on the old lines:

- Section 4: the line "God's blessing on a long and righteous life" is Josip's sentence
  about the player. Sveti Ćiril is alive because Josip said so on 2026-12-30, and the
  story says that plainly.
- Section 11.3: there is no enclosed vale of 400 to 500 m to build. The monastery's wall
  (495 × 465 m, its court 78 m above the Green) is the start pocket. No hill may hide the
  monastery's tower.
- Section 11.3: rolling ground goes on open natural ground only, and is nothing near ways,
  water, places and placed things.
- Section 11.4: the scenery pack holds 122 models, not 126.
- Section 7: the charset is one line of the words lint and its test; the fonts have the
  letters.
- Section 12: the order of the work is the review's section 6.3 (eight stretches), with
  TB-88 and TB-125 first.

The cards were filed on the board on 2026-12-30 at 12:31 as TB-190 to TB-230 (Monastery 1
to 41), and the fifteen existing cards carry a note.
