# Content: the standard and the pipeline (v1)

Phase 14 (PLAN.md 11.8), first half. Until now "content" was five TOML files of numbers and
verbs: what a thing *does*. Nothing says what a thing *looks like* (a sword is drawn as
nothing; an ability has no icon; the inventory is a list of words), and the only models the
game knows are avatars uploaded by players. This document is the standard every piece of
content follows from here on: items, abilities, creatures, the characters' own looks,
pictures, sounds; how a new one is added (a model, a picture, a row of numbers, a link to an
ability), how it is checked, built and shipped, and what the tool that does it is. It is the
"editor's engine" the director asked for: the editor itself is deliberately a text file and
a command line (10).

Code follows this document; a change to either goes in one commit. v0 was the proposal
(2026-10-03, reviewed in 12.1); the director's decisions are in 11; v1 is what Phase 14
built, with what was measured in 13.

## 1. Principles

1. **One source, in text, in the repository.** A thing is a row in a TOML table under
   `assets/content/`; every number, name and link is in that row, and so is the name of the
   file that holds its look. Nothing lives only in a database, a GUI or a binary. Text is
   what the director, a spreadsheet, a reviewer and an AI can all read and write, and `git`
   is the editor's undo. The engine already works this way for what things do (gm-content);
   this extends the rows with what they look and sound like.
2. **Links by key, checked at build.** A row names other things by their key (`prop =
   "sword"`, `icon = "firebolt"`, `drops = ["core/iron"]`). `gm-tools content check` resolves
   every link and refuses a dangling one; CI runs it, so the repository never holds a
   reference to a thing that is not there.
3. **The same pipeline for every model.** An item in a hand, a creature, an official avatar
   and a player's upload are all one `.glb` in and one `.gmm` out (MODELS.md 5), checked by
   the same strict reader, cached and drawn by the same code. A *kind* says what is checked:
   an avatar fills a frame's envelope, a prop fits a hand, a creature fills its own hitbox.
4. **Never wait for art.** Every look is optional. A template without a model is drawn as
   nothing in the hand; an ability without a picture gets a glyph drawn from its verbs; a
   creature without a model is its frame's mannequin. A client whose bundle is older than
   the zone's content draws what it knows and nothing else; it never refuses to play.
5. **Looks cost no wire and no simulation.** A look is a client-side function of keys the
   client already receives or will receive as two-byte indices (LOOK.md 6). The zone and the
   hub never read a model or a picture; what a thing does is unchanged by what it looks like
   (MODELS.md 1: cosmetic only).
6. **Built, deterministic, measured.** `gm-tools content build` turns the sources into the
   bundle the client loads; the same sources give the same bytes; every bundle file has a
   budget in `budgets.toml`.

## 2. The directory

```
assets/content/
  README.md                   the tables, as now
  VERSION                     the content's version: a number, bumped by whoever changes a table
  abilities.toml  builds.toml  creatures.toml  trials.toml  items.toml   (rows; see 3)
  bodies.toml                 the eight bodies a player picks from (BODIES.md 3.1, 2026-10-19)
  journey.toml                the start phase as data: the starter kit, the stages, what comes after (3.4)
  scenes.toml                 the scenes (SCENES.md 2, 2026-12-26): a row a staged moment the zone plays:
                              its marks, its eye's stands, its timeline of beats; in the pack a zone sends
  fixtures.toml               the kinds of fixture a map places (START.md 5, "Doors", 2026-12-26): a door or a
                              chest; its models (`assets/fixtures/models.toml` has their sizes), its parts with
                              their hinges, what of it is solid, how it moves into each state, the scene `E`
                              starts in a state, the points a scene aims at; in the pack a zone sends
  raid.toml                   a raid's numbers by map (START.md 5): which encounter ends it, the seconds until
                              it closes and when that is said, how long an empty dungeon waits; in the pack
  quests.toml                 the questions (START.md 5, "Toma's questions", 2026-12-30): a row a question,
                              who asks it, its cell, what opens it, its deed, its map, its letter (3.5); in
                              the pack, each carried among the trials as an act
  avatars.toml                the official looks: one row per frame and armour class (3.2)
  sounds.toml                 the sound sets: which patch each beat of an ability plays, and the
                              verbs' sets a row without `sound` is heard by (3, SOUND.md 2.1)
  wear.toml                   what the land wears (16, 2026-12-26): a tile for each kind of ground
                              and each colour of a solid, and the rule for rock and snow
  fx.toml                     the effect recipes and their inks: what each beat of an ability
                              draws, and the verbs' recipes a row without `fx` is drawn by
                              (3, LOOK.md 13.14)
  LICENSES.md                 every file that is not ours: where from, which licence
  models/
    props/<key>.glb           a thing held: sword, dagger, hammer, staff, crossbow, musket
    creatures/<key>.glb       a creature on the standard rig (Phase 17)
    avatars/<key>.glb         the official look of a frame in an armour class (3.2; the row
                              in avatars.toml names the key: striker_mail since 2026-10-13)
    armour/<key>_<avatar>.png an armour's patch on that official avatar's atlas (3.3: cuirass_striker_mail)
    armour/<key>_<frame>.glb  an armour's overlay for that frame's body (3.3: cuirass_striker,
                              robe_striker since 2026-10-13)
  anims.toml                  the shared animation set's clips: what each is made of, which
                              state, hold or ability plays it, which props are which hold
                              (MODELS.md 9.1)
  anims/<key>.gmk             a clip's frames, written by `scripts/art/clips.py` (7)
  icons/<key>.png             32 × 32 pictures that override the baked ones (optional; a
                              key's `/` is `_` in the file name: `status_burn.png`)
  ui/
    skin.toml                 the atlas's plan: the six faces and their sizes, which picture
                              is which piece and its nine-slice insets (LOOK.md 2.5)
    palette.toml              the interface's colours, once: the script draws from it
    *.png                     the skin's pictures (`scripts/dev/skin-gen.py` draws them all)
    *.ttf                     the fonts the tool rasterises (OFL or CC0 only; LICENSES.md)
assets/built/content/         what `gm-tools content build` writes (committed, 5.4)
  manifest.gmc                every entry by key: files, hashes, icon keys, held, fits
  props/<key>.gmm             ingested props
  avatars/<frame>_<armour>.gmm   ingested official avatars
  armour/<key>_<frame>.gmm   ingested armour overlays
  armour/<key>_<avatar>.gmp  the cloth patches (3.3, MODELS.md 5.1)
  ui.gma ui2.gma ui3.gma ui4.gma   the atlases, one per UI scale (LOOK.md 2.2)
  clips.gmk                   the clips of the shared animation set (MODELS.md 9.1)
```

A thing's **key** is its table's id (`sword`, `catalyst/ember`, `warden`); file names are the
key with `/` as `_`. Keys are lowercase ASCII letters, digits, `_` and one `/` for layers.

## 3. The rows

The existing tables keep every field they have. Each gains **look fields**, all optional,
each the key of a file in 2:

| Table | Field | Means |
|---|---|---|
| `[[ability]]` | `icon` | `icons/<icon>.png`; absent: a glyph from the verbs (LOOK.md 3.4) |
| | `gun_melee` | `true` on a melee primary a gun build may hold (the knife held as the weapon, MODES.md 2) |
| | `prop` | the prop drawn in the hand while this ability is the primary and nothing is worn (a sword build with no sword still swings one) |
| | `sound` | the key of its sound set in `sounds.toml` (SOUND.md 2.1, since 2026-12-24): which patch each of its beats plays, at what pitch and gain; absent: the sets of its verbs, `verb/<verb>`, each beat by the verb that makes it, which are today's sound. No row names one yet |
| | `recovery_ms` | how long its script goes on after its last step, the body held in its stance (VOCABULARY.md 6, since 2026-12-28; at most 2000; absent: 0). the staff's six second moves say 500 |
| | `fx` | the key of its effect recipe in `fx.toml` (LOOK.md 13.14, since 2026-12-24): what each of its beats draws, from the row's own reach, arc, radius, times and element; absent: the recipes of its verbs, `verb/<verb>`, each beat by the verb that makes it, which are today's look. One row names one since 2026-12-27: Frost Breath (`chill_wave`), the first skill the director took in hand |
| `[[template]]` (items) | `model` | `models/props/<model>.glb`, drawn in the hand of whoever wears an item of this template; for an armour, `models/armour/<model>_<frame>.glb`, its overlay (3.3) |
| | `icon` | absent: baked from `model` (5.3); absent both: a glyph of the template's kind |
| | `held` | `right` (default), `left`, `either` (the right, or the left beside another: ITEMS.md 2), `two` (both hands, EQUIPMENT.md 3: content v10), `back`: which `prop_*` bone (MODELS.md 2) |
| | `place` | an armour's place on the body (EQUIPMENT.md 5.2, content v10): `chest` (default), `head`, `hands`, `legs`, `feet`, `back`, `shoulders`; a trinket's (5.4): `neck`, `ring` |
| | `guard` | a shield's or a focus's guard ability (GEAR.md 2, 2026-10-16): the key of the guard the thing in the left hand brings to whoever wears it (`shield_wall`, `brace`), in place of the build's |
| | `class` | a chest piece's armour class (GEAR.md 3, 2026-10-16): `cloth`, `leather`, `mail` or `plate`, what the body wearing it is in; a chest piece that names none is cloth; nothing but an armour on the chest may name one |
| `[[material]]` | `status`, `chance`, `duration_ms`, `magnitude` | a catalyst's job (GEAR.md 6, 2026-10-16): on a weapon, its element's status on a blow that lands, at `chance` percent, for `duration_ms`, at `magnitude`; the status must be the element's own (fire burns, water chills, electric shocks, grass weakens, ground slows, air exposes); on an armour, a shield or a cape that status lasts 60% as long on the wearer |
| | `stamina` | a frame's job: the stamina of the blows (a weapon) or of the blocks and the guard (a shield, an armour), percent of the cost, 25–100 |
| | `ward` | a gem's job: an element by name, or `catalyst` for the item's own catalyst's; on an armour, a shield or a cape that element's status lasts half as long on the wearer, on a weapon half again as long on whoever the blow lands on |
| `[[template]]` | `block` | a shield's own block (GEAR.md 7, 2026-10-16): `{ arc, mitigation, stamina_per_hit, stops_projectiles, move_speed_scale }`, the numbers the guard it brings plays in place of the guard ability's; a shield's alone |
| `[[ability]]` | `secondary_of` | a secondary's weapons (BODIES.md 3.6, 2026-10-19): the props whose weapon brings it as its second move (`["staff", "wand"]`), as a primary's `prop` names the weapon that swings it; of several (the staff's six blasts) the build's own when it is one, else the first whose aspect the build holds, else the plain one |
| `[[template]]` | `secondary` | the off hand's second move (BODIES.md 3.4, 2026-10-19): the key of the secondary the thing in the left hand brings over the weapon's own (`shield_bash` on the three shields, `pistol` on the pistol, `mend` on the focus) |
| | `armour`, `ward`, `speed`, `regen` | an armour's base mitigation and weight (BODIES.md 3.7, 2026-10-19): armour and ward added to the wearer's before the caps (the chest whole, the head and the legs a third; within 0.3 of nothing), speed and stamina regen as factors (0.5–1.5; 1 for nothing) |
| `[[body]]` (bodies.toml) | `key`, `name`, `frame`, `floors`, `skill`, `stamina`, `blurb` | a body (BODIES.md 3.1, 2026-10-19): the frame, five floors summing to 25 (each 3..=25), the body skill (an `active` of no aspect, free, active 1), the stamina pool's percent (default 100), the words. No look fields: a body's look is an `[[avatar]]` row naming it (3.2, 2026-10-23), the frame's otherwise |
| `[[ability]]` | `heavy` | a heavy blow (GEAR.md 7, 2026-10-16; the two-handers): blocked, it costs the blocker twice the guard's stamina, and once its windup has passed a stagger does not stop it |
| | `ammo` | the stack a shot draws one of (GEAR.md 7: the bow's `arrow`), by the stack template's key; refused with none carried; a firearm's is `firearm.ammo` |
| | `covers` | an armour: the standard bones (MODELS.md 2) whose part of the body its overlay hides (LOOK.md 6.6) |
| | `look` | an armour: `overlay` (the default) or `patch`, cloth painted into the official avatar's atlas (3.3); a patch covers nothing |
| `[[material]]` | `icon` | for the crafting screens of a later phase; absent: a glyph by layer |
| | `tint` | `[r, g, b]`, multiplies the worn item's texture when this material is its core: a dragonbone sword is pale (LOOK.md 6) |
| | `price` | silver, what the smith sells one of it for (ITEMS.md 6.6); absent: not for sale there |
| `[[forge]]` (items.toml) | `edge`, `fee` | a tier of the forge's fee (ITEMS.md 6.6, 2026-12-24; it was a rule in `gm-content`): a craft whose whole edge is `edge` per mille or less, and above the row before, is forged for `fee` silver. Lowest first; a silver at least and no less than the row before; the last row's `edge` is the cap on a craft, 250, or more. Without a row the content has no forge. The scale the numbers are set against is ECONOMY.md 12.1 |
| `[[creature]]` | `model` | who it is drawn as (3.2, 2026-12-23): the key of an official look, a row of `avatars.toml` or `models/creatures/<model>.glb`; absent: what stands in for its frame |
| | `holds`, `off` | the templates in its right and left hand, drawn and nothing more (its blows are its abilities'); without `holds` the prop of its primary, with `""` nothing |
| | `scale`, `rigid` | `scale`: for a `boss` and nobody else (the pack refuses it on any other row), how large it is against its model, 0.5 to 2 and 1 as made: drawn that large about its feet with what it holds, and hit that large (3.2, since 2026-12-24; in the manifest and not drawn before). `rigid`: `true` for a thing that is no person: since 2026-12-24 its look stands as it was made, reels when it is hit and falls when it is killed, and nothing else (MODELS.md 9.1) |
| | `sheathes` | `true`: out of a fight what it holds rests on its back as a player's does (LOOK.md 6.7; the sparring masters, since 2026-12-24). A lent companion's always does; everybody else of the director's stands ready |
| | `icon` | its portrait; absent: baked from the model |
| `[[build]]` | `model`, `holds`, `off` | as a creature's: a companion lent of the preset, which no hub dresses |
| | `icon` | the archetype's picture on the new-character screen; absent: baked from the frame's avatar or mannequin |
| `[[look]]` (`avatars.toml`, since 2026-12-24) | `model`, `frame` | an official look that no creature's and no preset's row names: `models/creatures/<model>.glb`, ingested for `frame` and listed as a named look (3.2). A trader's: the zone is told who wears it |
| `[[avatar]]` (`avatars.toml`, since 2026-10-13) | `frame`, `armour`, `model` | `models/avatars/<model>.glb`: the official look of that frame in that armour class, worn by every character of the pair that has no model of its own; one row per pair at most |
| | `body` | since 2026-10-23 (3.2): the key of the body (BODIES.md 3.1) whose look this row is, worn by every character of that body before the frame's row; one row per body, a model one row's |

Since content v3 (2026-10-07, MODES.md 11.1) `[[template]]` has a third `kind`, `stack`:
no layers, a `cap` (the most one holder carries, 1–1,000) and an optional `heals`; a
firearm's `ammo` names one. Since 2026-12-25 a stack has its place on the price ladder
(ECONOMY.md 12.2): `lot` of it are sold together for `price` silver (both or neither; a
lot is 1 to the cap, a price a silver at least), which is what a seller of the stack asks
(`ItemContent::worth`) and what `play.sh` hands the supplier a slot. A material's `price`
is checked the same day: a silver at least, and within a layer nothing better is cheaper. A stack has no model or icon yet: a glyph of its kind. Since
content v9 (2026-10-13, ITEMS.md 2) a fourth, `shield`: worn in the left hand (`held =
"left"`), guarding like an armour, its model a prop like a weapon's. Since content v10
(the same evening, EQUIPMENT.md 5.4) a fifth, `trinket`: no model, built round a
catalyst (`layers` without `core` and `frame`), its `place` the neck (an amulet, the
elements taken) or a finger (a ring, the elements dealt).

Order matters where it did before and nowhere new: `abilities.toml` is **append-only**
(stored builds name abilities by their place; README). Items are named by their **key**
everywhere that lasts (the database's `template_id`, `ItemSummary.template`, the hub's
reading to a zone: LOOK.md 6.2), so `items.toml` may be reordered; a template whose items
exist keeps its row, with `retired = true` once nothing new is to be made of it. Indices
exist only inside one zone session, in the pack that zone itself sent (LOOK.md 6.2).

### 3.1 Props

A prop is authored like a glTF avatar (MODELS.md 3: metres, +Y up, facing +Z; one base-colour
texture; triangles) with two differences: it has **no skin** (a skin, if present, is
dropped), and its **grip** is its origin: the hand closes on the origin, the business end
points along +Z (a blade's tip, a barrel's muzzle, a staff's head), the edge or the sight
along +X.

**The props' convention** (2026-12-27; LOOK.md 6.3). Every prop of a hold, as built
(model space: glTF's +Z is +X, its +X is +Y, its +Y is +Z), has **its grip at the origin**
(the middle of the fist that holds it), **its haft along +X** towards the business end (a
blade's point, an axe's head, a muzzle, a staff's head, a bow's upper limb), **its edge
towards +Y** (a blade's edge, an axe's bit, a hammer's face, a gun's sights, a bow's
string) and **its flat across Z** (a shield's face is +Z, its top +X). How it lies in the
hand is not the model's business: that is its hold's row of `grips.toml`. Models from
packs rarely come the right way round, so a **prop's** row of `grips.toml` may carry a
`fit` (until that day an item's row did, and a turn in it also laid what is aimed along
the arm: one model, two meanings):

```toml
[prop.sword]
fit = { turn = [90, 0, 0], scale = 0.36 }   # metres, degrees about X, then Y, then Z; scaled, turned, moved
radius = 0.6
```

`gm-tools content build` applies the fit before quantising, so the `.gmm` is in the
convention and the client does nothing at draw time, and it **refuses a prop that is off
the convention or off its row** (`gm_model::grip::off_convention`): a hafted prop whose
length is not along +X, whose longer end is behind the grip, or whose flat is not across
Z; a palm's point or a second hand's point that is not on the mesh (nothing of it within
reach of the point, or the point off the middle of the haft there) or that gives a radius
the mesh does not have (the mean radius of the cut across the haft there, within a half
and twice). What is aimed (`shape = "stock"`) may be broader across Z (a crossbow's prod);
a board (`shape = "plate"`: a shield, a book) is asked only for its points. Every prop a
hold names has a row, and the build says which has none. **A new weapon is a model in the
convention, its key in a hold's list of anims.toml, and one row.** `gm-tools content look
sword --out x.png` (9) shows the result on a body.

In the first person the same row holds it, in the own body's hands (LOOK.md 6.4); the
`fit_view` an item's row had for it until 2026-12-27 is gone (manifest format 13, clip format
8). `gm-client --offline --prop KEY [--avatar FILE.gmm]` in the first person shows it (`R`
held: the reload).

A prop's vertices are written with `joints = [0, 0, 0, 0]`, `weights = [255, 0, 0, 0]`: the
character pipeline's uniform block (MODELS.md 9: 54 matrices, the scale, a tint, the light)
is uploaded whole for a prop too, with the hand's matrix at index 0 and the other
twenty-three unused; nothing about the block's layout or the shader changes.

A pack's file without a texture (flat colours per material, or `COLOR_0` per vertex, the
way the low-poly packs come) gets a texture made for it: every flat colour becomes an
8 × 8 swatch of a small atlas and the vertices point at their swatch (at most 256 colours;
a file with some textured and some flat primitives is refused: it must be one or the
other).

**Both hands** (content v10, 2026-10-13, EQUIPMENT.md 3): `held = "two"` on a weapon
(the staff; the spear and the bow since content v12, 2026-10-14) says that worn it takes the left hand too (ITEMS.md 2); the manifest carries
it (`HELD_TWO`), and the hold itself (both fists on the grip) is a later phase's: the prop
is drawn in the right fist. Sheathing to the back out of a fight is not a row's doing: it
is the zone's state of the body (LOOK.md 6.7, `Look.sheathed`), and every weapon rests on
`prop_back` the same way; `gm-tools content look KEY --back` shows it. **The off hand** (2026-10-09, LOOK.md 6.5): an ability may carry a `prop` whatever
its slot, and the prop of a build's **guard** ability is drawn in the left hand (`shield_wall`
holds `shield`, ours: `gm-tools content synth shield`, built in hand space already, its face
along +Y). `gm-tools content look KEY --left` is the fitting room for it, and offline
`gm-client --offline --prop KEY --off KEY` holds one in each hand.

### 3.2 Creatures and official avatars

The same `.glb` rules as an upload (MODELS.md 3 and 4): on the standard rig, T-pose, one
texture, the frame's envelope. A creature is checked against the envelope of *its* frame
(creatures are builds, COMPANIONS.md 8.1). Nothing else differs: the ingestion is
`gm_ingest::ingest` as the hub runs it.

**Official avatars** (built 2026-10-13, the first of Phase 17's items): `avatars.toml` holds
`[[avatar]]` rows of `frame` and `model` (and `armour` until 2026-10-17, below); `build`
ingests `models/avatars/<model>.glb` for that frame exactly as the hub would an upload (the
envelope: a Quaternius warrior had to be scaled to put its head pivot in the striker's band
and thinned 10% front to back to stay under 150% of the mannequin's side coverage) and
writes `avatars/<frame>.gmm`, named in the manifest with its hash. A client loads it from the
bundle like a prop, the first time it is asked for (natively a read, in a browser a fetch),
and every body of that frame without a model of its own wears it instead of the mannequin,
whatever it has on: a player's upload still wins, a refused or missing one still falls back.
(The mannequin remained for every frame without a row until 2026-12-23, below.) The look is untinted; auras and
hits tint it as any model. The frame's portrait (5.3) is baked from it, not from the
mannequin. (Until 2026-10-17 a row was a frame *in an armour class*, and the look was
looked up by both: with the class on the worn chest piece since GEAR.md 3, the blade stood
in the selector as the man and entered the town as the mannequin, tinted leather, in a robe
cut for the man; a morning's fix wore the frame's nearest row in every class, and the
afternoon took the class out of the game, GEAR.md 12. The one row is the striker's; its
model key stays `striker_mail`, the file's name, which means the Quaternius hero in
trousers and not a class.) A rigged pack rarely comes on this rig: `scripts/art/glb-retarget.py` renames
nodes, unlinks subtrees and scales a `.glb` per axis with its skin kept consistent (no
Blender), and `scripts/art/blender-quaternius-warrior.py` is the Blender pass that made the
first one (bones renamed, the IK feet and the thighs reparented, the face decimated, the sword
split off as a prop).

**Nobody is a mannequin** (2026-12-23). A body that names no look (a creature, a stall's
keeper, the offline crowd) wears what **stands in for its frame** (`Manifest::stand_in`):
the frame's own row, else the first row of a body of that frame, so the Warden and the
training dummy are the brute, the cutthroat is the whelp and the venomer the sorceress.
`Manifest::avatar_of` ends in it, so what such a body wears is cut and baked for the look
it stands in. The mannequin is left for a model that has not loaded. *Rejected:* three more rows
without a body in `avatars.toml` (a model is one row's).

**The zone names the look** (2026-12-23). The client never guesses who a creature is: a
creature's row and a preset's may name a `model`, which is an official look's key. When a
row of `avatars.toml` has it, that is the look (the cutthroats wore the thief's and the Warden
the veteran's for a day; since 2026-12-24 every creature and the lent Ironclad have models of
their own, the cast: 7.3); otherwise the tool ingests
`models/creatures/<model>.glb` for the row's frame exactly as an avatar, writes
`avatars/<model>.gmm` and lists it as a **named** look (`AvatarEntry.named`): worn by whoever
names it, standing in for no frame, with a portrait like any other. The keys are at the end
of the pack's prop list, and `Look.body` is an index into it (LOOK.md 6.2). A client draws,
in this order: a player's uploaded model, the look named, the body's, what stands in for the
frame, the mannequin while none has loaded. An older bundle without the look falls through
to the next. A preset's `model` is for the companion the zone **lends**: somebody hired is
a character with a face of their own, and is announced without it, drawn as the body they are
(2026-12-24, `driven_look`: until then a hire whose build was the Ironclad's came as the lent
Ironclad, in another man's helm). What `holds` and `off` name is only drawn: the shield in the shield-bearer's
hand is not what blocks.

**A boss is larger than its frame** (2026-12-24, CH-11; the director, 2026-12-23: "bosses
only"). `scale` on a `boss` creature's row (the Warden's: 1.3) is in the pack
(`CreatureDef.scale`, `Derived.scale`) and in the manifest, and means two things that are
kept one. *Drawn:* the client multiplies the body's world matrix by it about the feet
(`Avatars::scaled`, told every frame from the creature's row, `looks::drawn_scale`), so
the body, what it wears and what its hands hold are that much larger, and so is its blob
shadow (`fx::blobs` takes each body's size); what stands over a body stands `(scale - 1) x`
the frame's height higher (the name, the numbers of a heal) and a wound is drawn at the
chest's height times it. *Hit:* the zone's hit capsule is the frame's times `scale` about
the feet (`Capsule::scaled`, in `Player::capsule` and in every rewound capsule of the lag
compensation), so a blade, a bolt and an area find the body where it is drawn. The Warden,
a colossus of 18 by 60 units, is hit as 23.4 by 78. *Not scaled:* the hull it walks in
(a BSP has its hulls: he goes where a colossus goes, and his drawn shoulders stand 7 units
a side outside it), the radius the minds keep bodies apart by, its speed and what its
abilities reach (a `reach` is the ability's, and a number of the fight: COMPANIONS.md 15).
Any other creature with a `scale` is refused by the pack ("only a boss is larger than its
frame"): a size is a claim about the fight, and the common creature makes none.

2026-12-27 (package K11): the second boss, the Captain (`captain`, Monastery Valley's at the
Spring, W6 4.3), is the shield-bearer's look at 1.25, "a head taller than his men". W6 wrote
him a colossus in that look; a named look is ingested for one frame, the first row's that names
it, and the tool refuses it on another ("look `shieldbearer` is another frame's than its own"),
so he is a striker like the shield-bearer and the sentinel. Rejected: the Warden's look (the
colossus's that one fells an hour before, at 1.3: the same man to the eye), the lent
Ironclad's (a friend's face, worn by the watchmen), the frame's stand-in (a player's body). A
cast row of his own (art ask A12) may give him the colossus back, with the valley's measure run
again (COMPANIONS.md 11).

**A trader's look** (2026-12-24). A trader is a character with a player's body, kept by a
bot, so no row of the content says who it is. `[[look]]` rows of `avatars.toml` are
official looks nobody's row names (the five traders': `keeper`, `quartermaster`,
`armourer`, `weaponsmith`, `outfitter`, each a person of 7.3), ingested and listed as named
looks like a creature's. The zone is told who wears which: `gm-server --keeper-look
NAME=LOOK` (once a trader; `scripts/dev/play.sh` passes the five by the names its people
have in that stack's database). A character of that name that the hub hands the zone is
announced in that look (`Look.body`), at its stall and away from it, and so is the figure
drawn at its stall while it is away. Nothing of the character changes, no row of a
database is written, and a zone without the flag draws the trader as the body it is: the
look is the stack's to give, like a game master's hand (`--gm`). *Rejected:* a preset
`trader` with a `model` (the zone knows a companion's preset, not a character's: a stored
build does not name the preset it was made from, and all five would be one preset's one
look anyway); the look in the hub's stall summary (a migration and a protocol byte for
five rows that a flag says).

**The valley's people** (2026-12-26, package G6; study W6 3). Four creatures of
`creatures.toml` stand at the starting valley's posts and are spoken to, made as the smith
is (`npc`, `still`, `sight` 0, a `role` named by `person.<role>` of en.toml, no wares, no
loot): the miller in the weaponsmith's look and empty-handed, the farmer in the keeper's
look with a scythe, the porter in the quartermaster's look and empty-handed (the staff the pack has carries a green orb: a caster's, not a porter's), and the watchman
(two posts) in the Ironclad's look with a spear, at the Ironclad's size (`colossus`). A
look named by a creature's row may still be a `[[look]]` a zone gives a trader: two of the
Green's sellers wear the miller's and the farmer's looks 650 m and more from them. No new
body can be built on the package's machine; a look of each trade's own is an art ask.
*Not tried:* a hood and a robe on the porter, to read as the monastery's (the overlays are cut
for the frame, not for the quartermaster's model). The captain is the valley's boss and comes with its encounters.

**The monastery's people** (2026-12-30, board card TB-215; Josip: "I want the head of
monastery to be Sveti Ćiril", "can we also add Toma Akvinski as one of the questgivers").
Four looks, `[[look]]` rows of `avatars.toml` and rows `cast = true` of `people.toml`, for a
later card to post as the valley's creatures (their rows name these models):

| Look | Frame | Who | Wears | Triangles | Bytes BC1 / ETC2 |
|---|---|---|---|---|---|
| `saint` | caster | Sveti Ćiril, the head of the house: very old and small (the elder's man's size), bald, a white beard | a closed habit of white wool to the ground, a gold hem and gold cuffs | 5,424 | 181,545 / 163,108 |
| `scholar` | striker | brother Toma, the house's guest: old, tall and thin, clean-shaven, his face shown | a closed black habit to the ground, its collar up to the ranger's hood, worn up | 5,153 | 163,106 / 136,695 |
| `monk` | striker | one of the brethren, worn by several: cropped hair, a short beard | a closed habit of undyed brown-grey wool to the ankle, the cowl down | 6,210 | 189,357 / 166,240 |
| `prior` | striker | Dobrovit the prior, the Builder: broad, a grey-brown beard | the brethren's habit belted, hitched to the knee front and back for work, its two sides hanging to the ankle, over hose and boots; sleeves rolled to the forearm, the cowl down, a mason's apron | 6,600 | 194,985 / 171,684 |

*A habit* (reworked the same day). No free pack has a robe, so a habit is ours: a cape
marker with `habit = true` (`people.toml`, its keys documented there) is made by
`blender-body.py`'s `habit_mesh` as one closed cloth from the neck to its hem, fitted to the
body ring by ring round its convex outline, hanging from the chest (or, with `belt`, drawn
in at the waist and hanging from the hips) and flaring below the hips; its skirt is weighted
to each side's thigh and shin and blended across the middle, so that it walks and no leg
comes through it; sleeves on the upper arm and forearm to the wrist (or rolled short of it),
widening to a cuff; a cowl lying on the shoulders and down the back; an apron round the
front. It is made before the skin is cut and counted as clothes, so nothing of the skin is
left under it, and the pipeline drops the legs as ever: under the three long habits there is
nothing but shoes, under the prior's hose and boots, which show below his hem. `build.py
check` lets a habit stand for the legs. A hood worn with it is laid over it below the neck.
The first build was a cape to the heels over a shirt and trousers of its colour with a
scapular down the front: from the front a man in a shirt and trousers with a board of cloth
hung on him (its keys, `lined` and `front`, stay in `blender-body.py`; no row names them).
Built again on the same machine, the venomer, the veteran, the Warden and the sorceress are
the same 18 files, byte for byte, as before any of it.

*Told apart*, each as a black outline 64 pixels high in its idle, beside the 25 looks of the
pack (the outline sheet is kept outside the repository, TB-215): the saint, Toma and the
monk are the pack's only figures without two legs, a gown to the ground or the ankle; among
them the saint the smallest (57 pixels to the soldier's 64), Toma the tallest (65) with the
hood's round head and the hem on the ground, the monk with his feet at the hem; the prior a
belted tunic to the knee over boots. The ingest's bulk cap (150% of the mannequin's
coverage, side on) stands where the monk is (144%), so no habit is told by its width.

*The second form* (2026-12-30, board card TB-238), after the tester's look and a red run of
the whole check:
- **The saint's habit stands 0.5 cm out of his chest, not 2.5** (`margin`). gm-model's test
  that a blow on its path keeps the weapon out of its holder gives every body of the cast every
  weapon; bent over in the idle after the warhammer's slam, the smallest body of the cast took
  the haft's butt 0.45 units into the habit at its chest (a prop keeps its own length, so it
  reaches nearest into the smallest). Now no frame of either warhammer blow crosses his trunk;
  no exemption was added to the test.
- **The prior's outline is his own.** As a belted tunic to the knee over two legs his black
  outline at 64 pixels was the veteran's, near the striker's, told by colour and apron alone. His
  habit is now hitched to the knee front and back and hangs to the ankle at both sides
  (`side_bottom`, a new key of the habit: below the hips each corner of the gown comes down by its
  share of the way to that hem, all of it at the sides, nothing in the middle of the front and the
  back; lined from the hips, since its inside is seen between the legs): a gap from the knees
  down between two long panels, no other figure's. Hanging long at the back only, the back filled
  that gap seen from the front and he read as a monk in a robe; that was not kept.
- **Brother Toma's collar comes up to his hood** (`collar`, the gown's top over the neck's
  joint: 0.09 m for his, 0.03 for the rest). Under a hood worn up the neck's skin is cut, and a
  band of the sky showed round his throat between the hood and the habit.
- **The habit's top ring and the sleeves' first ring keep off the swatch's top edge**, as its seam
  does (at 1.0 the atlas's neighbour bled in as light points on the shoulders' tops). The points
  themselves, of the cloth's colour now, stay: the sleeve begins 4 cm inside the shoulder so that
  no gap opens there, and the arm coming down lifts that end a few centimetres.
- The prior's file grows to 171,684 bytes on a phone, still lighter than the fourteenth body the
  phone's share charges (201,630), so the share stays 5,994,866 of 6,291,456.

*Budgets* (2026-12-30, main a478d352): the phone's characters' share charges the fourteen
heaviest bodies (budgets.toml `first_session_bodies`), the fourteenth `yard_master`'s 201,630
bytes; each of the four is lighter on a phone (at most 170,221), so the share is 5,994,866
of 6,291,456 before and after, and the desktop's 7,489,975. The worn bytes
(`max_wear_bytes`, as `scripts/check-look.sh` counts them): BC1 13,198,966 to 13,926,689 of
16,777,216, ETC2 10,921,225 to 11,557,713. The icon sheets: 2,325,661 to 2,386,253 bytes on a
desktop, 717,704 to 738,190 on a phone.

*For the card that posts them:* nobody of them is armed or stands to fight; with no idle row
of their own (`anims.toml`) they stand in the library's `idle`. Proposed: the saint `idle`
(still), Toma `talk` (he asks), the prior `arms_folded`, the brethren `idle`; Toma might hold
the book (`off = "focus"`, the elder's) as the scholar he is. Heights are the frames': the
saint the elder's man's. The pack has one beard, so the saint's is white, not long.
*(2027-01-01, TB-293: the brethren's look folds its arms when the hand is empty, a row of
`anims.toml` for `model = "monk"`, `hold = "empty"`. And a creature's row may say `kneels =
true`, for a still `npc` alone (the pack refuses it on any other): the zone holds him in the
kneel, `anim::KNEEL`, as a scene holds its cast, and he turns to nobody, where every other
person turns to the player before him (WORLD.md 16, "A person who stands at his post").
Rejected: seating him as the Sparring Master sits, which every client has drawn as the rest
pose since 2026-12-26, LOOK.md 13.15, not as a kneel.)* *(2027-01-02, TB-339: the land's block says the same for one post,
`"pose" "kneel"` or `"pose" "sit"`, WORLD.md 16, "A person who sits".)*

**The bodies' looks** (2026-10-23, BODIES.md 3.1). A row may name a `body` (a key of
`bodies.toml`, of the row's frame): then it is that body's look, ingested as the frame's is
and written as `avatars/<body>.gmm` (`AvatarEntry.body`), and every character of the body
without a model of its own wears it before the frame's row (`Manifest::avatar_of`), which
stays for a character from before the bodies, a bot and a companion. A body has one row, a
frame one row without a body, and a model is one row's (the soldier has no row: the
striker's look, `striker_mail`, is his). The zone tells a client who is which body
(`PlayerEntry.body` and `PlayerInfo.body`, protocol v37, an index into the pack's bodies);
the selector and the creation screen draw a build's `body` the same way. Seven are made
from Quaternius' CC0 base characters by `scripts/art/build.py people` (a row each in
`scripts/art/people.toml`, section 7; LICENSES.md):
the man or the woman with a hairstyle, the beard and the peasant trousers and shoes of
its sex, cut and decimated by `scripts/art/blender-body.py`, packed into one
atlas by `gltf-atlas.py` and scaled to its frame by `glb-retarget.py` (the man's head
pivot is at 1.60 m and the woman's at 1.55; the colossus band wants 1.53–1.79, the
infiltrator's 1.32–1.55, MODELS.md 4), so the brute is a quarter wider and 7% taller than
the soldier, the whelp a tenth shorter and thinner. The woman stands bare in the pack's
top and briefs as the man stands bare in trousers. Each body's hood, robe and helms are
cut for it and its cuirass and trousers baked onto its atlas (3.3): an overlay cut for the
striker sits 11 cm high on the elder.

**A body is never bare** (2026-12-23, BODIES.md 6.8). The eight are dressed people: the
clothes are part of each body's model, carry no numbers, are no items, cannot be taken off
and are not on the wire; the skin they cover is cut out of the mesh, not hidden (cloth
laid over the base's muscles came through at every bend). What is left of the base is the
head, the neck and what skin the clothes show. Nothing changed in the client, the manifest
or the protocol for it: a **patch** paints over the clothes on the body's atlas (the
jerkin over the shirt's texels; the silhouette stays the body's), an **overlay** replaces
what is on the bones it covers (the robe hides the shirt under it) and both are cut and
baked for each body by the pipeline (section 7). A body is about 8,900 triangles on the
one 1024² atlas, repacked: the face in 512² of its own (it had about 340 × 215 of the
whole skin's 1024 × 640), the clothes in 512², the leather (boots, belts, bracers) in
512 × 384, the rest of the head and the bare arms in 256² each, the eyes, the two hair
masks, a cape's swatch and the quiver's texture in 128² each. The soldier is a row like
the other seven and keeps his file names (`striker_mail`, `*_striker`): his is the frame's
own look, and the names are pinned in four crates' tests.

### 3.3 Armour overlays (2026-10-13)

An armour is seen on the body (LOOK.md 6.6): its template's `model` names
`models/armour/<model>_<frame>.glb` for each frame it was made for, a **skinned piece on
the standard rig** (MODELS.md 2 and 3: metres, +Y up, facing +Z, the T-pose, one texture)
cut for that frame's official avatar and sharing its rest pose exactly, so that drawn with
the body's pose it sits where it was cut. It is ingested as an overlay: the pose check and
the rig's rules as a body, the budgets of the **overlay** row of 4, no envelope (it covers
part of a body). `covers` on the row names the bones whose part of the body is hidden
under it. A frame without a file is drawn bare; `build` refuses a model with no file for
any frame or any official avatar. Since 2026-10-23 (the bodies' looks, 3.2) a model may
also name `models/armour/<model>_<avatar key>.glb`, the piece cut for one official avatar
(`OverlayEntry.body`), ingested as an overlay of that look's frame and written as
`armour/<model>_<avatar key>.gmm`; a body wearing that look wears it before the frame's
cut (`Manifest::overlay_of`), as it wears the patches baked for that look. The bodies'
pipeline (3.2) cuts a hood and a robe and binds the three helms for each body it makes. One overlay a place (EQUIPMENT.md 5.2, content v10): the row's `place` says
which, and a body wears up to three at once (the chest, the head, the legs since
EQUIPMENT.md 10.8, 2026-10-14; seven before), drawn in the order of `Place::BODY`. The
ranger set on the striker is the first cut: `cuirass` (the jerkin and its belts),
`hood` and `trousers` (the trousers and the boots in one since EQUIPMENT.md 10.8, which
also retired the pauldrons, the bracers and the boots with their places), made by
`scripts/art/build.py people soldier` (section 7: the soldier's Blender pass exporting each
as its own file); the back's `cape` (2026-10-14) is ours, a cloth plane the same pass hangs from the
shoulders and skins to the chest, the spine and the hips, with a 64² swatch for its
texture (LOOK.md 6.6, LICENSES.md). The overlays and the avatars are fetched a file at a time as they are first
seen, so they are counted apart from the bundle (`budgets.toml [content]
max_wear_bytes`, LOOK.md 8); the bundle's own cap holds the manifest and the atlases
(4), and with them the props until 2026-12-23. The first two are the Fantasy outfits' leather jerkin with its pauldrons and
bracers (the cuirass) and cloth tunic (the robe) on the striker, cut by
`scripts/art/blender-soldier.py` (the same pass that makes the body: one armature,
every part decimated to its budget, each outfit pushed 12 mm out so the body does not
come through) and atlased by `scripts/art/gltf-atlas.py`; `scripts/art/build.py people`
runs the whole pipeline from the packs (section 7). The offline fitting room is `gm-client --offline
--worn KEY` (with `--prop` and `--off` for the hands; `--headless --crowd N` for a
picture). A **rigid piece** (EQUIPMENT.md 10.7, 2026-10-14: the knight pack's helmets and
shoulder plates) is an overlay too, bound whole to one bone by
`scripts/art/blender-rigid-overlay.py` with a swatch texture of its flat colours, since
an overlay must bring its texture. (A helm is 1.4 times as wide as the **skull** since
2026-12-23: it was measured on the head with its hair, and the elder's buns made hers a
bucket. Long hair and buns now show under and beside an open helm.)

**Patches** (2026-10-15, LOOK.md 6.6). An armour row may say `look = "patch"`: its model
is then not an overlay on the body but **pixels on the official avatar's own atlas**, the
way every game before 2010 dressed a crowd cheaply. It is for cloth that stays inside the
body's silhouette (the ranger's jerkin and its belts, `cuirass`; the trousers and boots in
one, `trousers`); what changes the silhouette (the hood, the robe, the helms, the cape)
stays an overlay. A patch `covers` nothing: the cloth is the skin. Its source is
`models/armour/<model>_<avatar key>.png`, one per official avatar it was baked for (3.2:
`cuirass_striker_mail.png`), RGBA at the atlas's size, the alpha the coverage, made by
`scripts/art/blender-bake-patch.py` (Cycles, selected to active: the cut, with the pack's
texture, baked onto the avatar as the repo has it, its UVs already in the atlas; a colour
pass and a coverage pass) and `scripts/art/patch-join.py` (the two joined, the colour pulled
four texels past the edge); `scripts/art/build.py people` runs both. `build` ingests it
as the avatar's atlas is ingested (resampled, mipped in linear light with the coverage
carried, BC1 with the one-bit alpha, `gm_ingest::ingest_patch`) and keeps only the blocks
with cloth in them: `armour/<model>_<avatar key>.gmp` (MODELS.md 5.1), named in the
manifest's `patches` by model, frame and body with its hash, bytes and block count. The
cut (`models/armour/<model>_<frame>.glb`) stays in the sources for the icon, which is
baked from it as an overlay's is, and goes no further. The client composites (LOOK.md
6.6); a body whose atlas the patch was not baked for wears it unseen.

### 3.4 The journey (2026-12-23)

The start phase is a table, not code (START.md 5; the review board's ARCH-13: "there is no
data layer for objectives"). `journey.toml` and four keys of `bodies.toml` are compiled
into the content pack (`ContentPack::stages`, `after`, `start`; `BodyDef::suggested`,
`element`, `mode`, `start`), which the hub, the zones and every client already share: the
creation screen, the journey's map, the objective line, the markers and the hub's rewards
read the one table. None of it is in the built bundle (`manifest.gmc` is the looks).

- **`[[stage]]`**, in the order the stages are walked: `key` (also the `key` of the
  `gm_goal` entity that marks the stage in the map of `zone`), `name`, `place`, `task`,
  `lesson` (what a player reads: plain words, printable ASCII, names 32, places 48, a task
  or a lesson 96 characters at most), `zone` (a map's name), `trial` (the trial of
  `trials.toml` whose pass completes it: of the same map, and of one stage only), `opens`
  (`second`, `spell`, `signature`, `arena`: each by one stage at most) and `reward`
  (`coin` in silver, `kits`, `ammo`: the shot of the firearm in hand filled), paid once by
  the hub.
- **`[[after]]`**: `key`, `name`, `text`, `zone`, `needs` (the trial that lights the
  pointer; none: always).
- **`[start]`**: `make` (the materials of every made starter thing), `purse`, `kits`,
  `fps = { weapon, ammo, rounds }`.
- **`[essence]`**: `fee`, what the smith takes to move an Essence into another weapon of
  its form, in silver (SKILLS.md 4; `ContentPack::essence_fee`, since 2026-12-25: the
  client shows it and the hub asks for it, where both held a constant).
- **A boss's `[creature.loot]`** (`creatures.toml`): `components`, `standard`, `top`, `coin`,
  and since 2026-12-25 `each`: stacks of `items.toml`, one of each to everybody the kill
  pays (ECONOMY.md 9 item 8); a key that is no stack refuses the content.
- **A body** (`bodies.toml`): `element` (none: no element), `mode` (the control style the
  creation screen offers first), `start = { weapon, off, chest, head, legs }` (templates of
  `items.toml`), `suggest` (five attributes; absent: `gm_core::build::suggested_spread` of
  the floors, the creation screen's "suggested spread" moved where the hub can call it).
- **A trial** may name no `encounter` (an act: `arrival`, the first blow a zone reports;
  `rite`, written by the hub's bind alone) and may ask `own` (per mille of the damage dealt
  to the encounter, or the last blow).

`gm-content` refuses a stage whose trial is unknown or of another map, a cell opened twice,
a starter thing or a make `items.toml` does not have, shot or kits past their stack's cap.

Decided by the director on 2026-12-23, on the journey lead's plan:

| Stage | Trial | Opens | Pays once |
|---|---|---|---|
| Arrival | `arrival` | nothing: the Attack, the Guard and the Body skill are there from the start | – |
| The Yard | `yard` | the Second move | 1 silver |
| The Gate | `gate` | the Weapon skill (the weapon's spell), earned before the Hall's pack | – |
| The Hall | `hall` | – | 2 silver, and a refill: the kits up to 3, the shot to a full stack |
| The Antechamber | `antechamber` | – (the cleanse lesson) | – |
| The Warden | `warden` | the rite may be performed | the Warden's loot |
| The Rite | `rite` | the Signature, the arena | – |

Rejected: "the Gate opens the trick" (the trick is the body skill, `locked::TRICK`, and it
is no longer earned); the spell at the Hall (it would arrive after the fight it is for).
A stage's `reward` is `{ coin, kits, ammo }`: `coin` is paid once an account; `kits` is **up to
how many** the character carries after it, not how many are added; `ammo` fills the shot of the
firearm in hand to its stack's cap (ECONOMY.md 9.2 and 12.1, 2026-12-24).
The coin is at the owner's scale since 2026-12-24 (ECONOMY.md 12.1: a reward is 1 to 2
silver); until then the Yard paid 30 silver, the Hall 20, and the purse below was 20.

| Body | Right hand | Left | Element | Offered first |
|---|---|---|---|---|
| Brute | `greataxe` | – | ground | action |
| Veteran | `crossbow` | – | none | action |
| Soldier | `sword` | `shield` | water | action |
| Huntress | `bow` | – | air | action |
| Sorceress | `staff` | – | fire | rpg |
| Elder | `wand` | `focus` | grass | rpg |
| Whelp | `spear` | – | none | action |
| Thief | `dagger` | – | air | action |

Everyone: 3 `kit`, no coin (`purse = 0` since 2026-12-24: nothing is given in coin for making a character, ECONOMY.md 12.1), every made thing of `core/tin` and `frame/oak`; in the FPS
mode a `musket` and 30 `ball` beside it. **No armour** (decided the same day, on the
characters' plan: a body's clothes are part of its model, not items): `chest`, `head` and
`legs` of `start` are read and left empty, so a new character's numbers are a bare body's,
as today. The element is the one the starter weapon's skill needs where it needs one (a
bow's and a dagger's Air), a caster's first spell, else a defence or none. (Until
2026-12-24 this paragraph counted a purse of 20 with the Yard's 30 as "one iron weapon of
another family at the smith (15 + 5 + a fee of 20) and change"; there is no purse now, the
Yard pays 1 silver, and gear is not bought in the first hour: ECONOMY.md 12.1.)

As built on 2026-12-24 (the ladder, SKILLS.md 5): the hub reads `opens` and `reward` from
the pack (`gm_hub::ladder`): a stage's cell opens when its trial and every fought stage's
before it have passed, and its reward is paid once, at the first pass. The fought steps'
trials carry `own = 250` (trials.toml). `start` is the starter kit's to read (not built
here).

### 3.5 The questions (2026-12-30, TB-219)

Brother Toma's six questions (START.md 5, "Toma's questions, the contract") are rows of a table
of their own, `quests.toml`, compiled into `ContentPack::quests` and carried with the pack to the
hub, the zones and every client. A question is not a stage: the seven stages, their order and
their numbers are untouched, and nothing waits for an answer. The table is named for quests so
that the story's (`docs/story/content/SLICE-QUEENS-VALE.md` 8.2) can be rows of it later; of the
story's fields it has `key`, `giver` and `after`, and builds none that only the story needs.

- **`[[quest]]`**, in the order the one who asks asks them: `key`; `giver` (a person's role,
  `creatures.toml` `role`); `cell` (`attack`, `second`, `guard`, `skill` the body skill, `spell`
  the weapon skill, `signature`: `journey.toml`'s and LOOK.md 2.5's names, `gm_core::trial::Cell`);
  `after` (the trial whose pass opens it, a stage's; none: open from the first second);
  `against` (whom the deed is done against: a trial whose creature it must be, `yard` for a
  Sparring Master; none: whoever the cell tells on); `map` (the map its deed is done on);
  `letter` (1 to 6, the cloister's letter an answer lights). Every answer is the asked cell's
  own ability, used by the character's own body so that it tells (START.md 5), and what tells
  is the zone's to judge (TB-220). *(2027-01-01, TB-306: `cell` and `against` are the fields of
  one kind of deed, `letter` is optional; below, under "Brother Toma's six, today".)*
- **An answer is written as a trial's pass.** The loader carries each row among the trials as
  an act of its map (`ContentPack::carry_quests`: key and map, no encounter, nothing asked, as
  `arrival` is), so the hub takes a zone's report of it as it takes any trial of the zone's map
  (`gm-hub` `zones.rs`) and writes one row of `trials`; no stage's trial, so no pay and no turn
  (`ladder.rs`). No migration, no new hub code. Every reader of the trials treats such an act as
  it treats the first blow (no encounter matches it).
- **`map`**: a zone's map name, read against the zone's own as a trial's is. `town` is the
  Town's map and the land's too: the journey's land stack serves the first build from a
  directory called `town` (WORLD.md 16, "The journey on land"), and the switch-over keeps that
  name (`docs/world/switch-over/READY.md` row 7: the Yard's and the first blow's rows stay
  `town`). So one row is answered in the Town and in the valley alike, and the Dungeon's is
  `dungeon`.
- **Refused** (`ContentPack::validate_quests`, with the row and the fault in the sentence): a
  key that is not lower-case letters, digits and `_`, or another question's, or a trial's of
  `trials.toml` (a key is carried by its own act alone); a question not carried; a giver who is
  no person of the pack (`npc` with that role); an opening trial the pack does not have, or, in a
  pack with a journey, one no stage completes; an `against` that is no trial, is a trial of no
  creature, or is of another map than the question's; a map no trial of the pack names; a second
  question of one cell of one giver; a letter outside 1 to 6 or lit by two. The reader
  (`gm-content` `quests.rs`) refuses an unknown cell, a row that names no deed and a field it
  does not know.
- **Brother Toma's six, today** (2026-12-30, the tester's read): one question a cell and a
  letter each. *(2027-01-01, TB-306: the table is any giver's.)* A row names its **kind of
  deed** by that kind's field (`QuestDef::deed`, `gm_core::trial::Deed`): one kind today,
  `cell` with `against` (`Deed::Cell`), so Toma's rows are as they were; a later kind is a field
  of its own in place of `cell` (the table's header says how). `letter` is optional (`None`:
  it lights none). One question a cell is a giver's rule, not the table's; a letter is once in
  the table. The words: `ask` and `do` for every row, `letter` for a row that lights one (the
  words check: `Missing` where it lights one, `Orphan` where it lights none). Rejected: an
  "optional" flag (START.md 5: every quest is optional), and `cell` and `letter` kept required
  with stand-in values for a quest that has neither. *(2027-01-01, TB-307: the kind `speak`.)*
  `speak = ["krsevan", ...]` in place of `cell` (`Deed::Speak`): the persons to greet, each a
  person of the pack (`npc` with that role), none twice and never the giver, at least one.
  Each is a part carried as an act of its own, `<key>_<role>` (`QuestDef::acts`,
  `ContentPack::carry_quests`; `is_quest_act` says a quest's act or a part's), held as a
  quest's key is: carried once, as its act, a key nobody else's. `against` is a cell's
  deed's, and a row that names both `cell` and `speak` is refused. The words of a quest that
  lights no letter add `done` (the line at its answer), and a quest of parts `back` and
  `thanks`; a giver of quests has `person.<role>.done`. *(2027-01-02, TB-308: the kind
  `carry`.)* `carry = "infirmarian"` (`Deed::Carry`): the person a thing goes to, a person of
  the pack and not the giver. Its one part is the thing taken, the act `<key>_taken`
  (`gm_core::trial::TAKEN`, `QuestDef::parts`); `QuestDef::back_to` names whom the quest
  waits for once its parts are in (the giver, or this receiver). One of `cell`, `speak` and
  `carry` a row. *(2027-01-02, TB-309: the kind `take`.)* `take = "<place>"` (`Deed::Take`):
  a place of the land by its key, where `E` takes the thing (the part `<key>_taken`); it goes
  back to the giver. The checker holds the key's shape; the place is the land's `gm_goal` of
  that key (START.md 5). Its words have, beside a row of parts' own, `at` (the place's name),
  `take` (the prompt there) and `taken` (the line at `E`): the words check asks for them. The
  shipped row: brother Krševan's `ringed_stone`, at the Old Quarry.
- **Brother Toma** is a row of `creatures.toml` (`toma`, a person as the porter is, the porter's
  look as a stand-in) so that the giver is somebody of the pack; he is posted nowhere and has no
  words yet: his post, his look and his lines are the card that posts the monastery's people
  (TB-216). 2026-12-31 (TB-216): he wears his own look, the scholar of the cast, and beside him
  are three person rows more, each in a look of the cast's: `ciril` (Sveti Ćiril, the saint, a
  caster's frame as his look has), `prior` (Dobrovit, the prior) and `monk` (the brethren's,
  worn by each of them). Their posts are the valley's (`docs/WORLD.md` 16), their words
  `person.ciril`, `person.prior` and `person.monk`. 2027-01-01 (TB-291): the house's eight
  brethren are eight person rows, each his own role and so his own words (`krsevan`, `stjepan`,
  `gardener`, `cook`, `sacristan`, `infirmarian`, `mason`, `carpenter`), all in the `monk` look
  and told apart by their places and by what they hold: Krševan the book (`off = "focus"`),
  the gardener a scythe, the mason a hammer, the carpenter an axe. The row `monk` and its words
  `person.monk` are gone with the three posts that wore them (the look `monk` stays).
  Rejected: one row for all eight (one role is one line), and looks of their own here (a look
  is a cast row of `people.toml` built and held to the budgets: an art card of its own; this
  one is data). 2027-01-01 (TB-292): the house's guests and the host's recruits, six person
  rows more in looks that are bodies' rows of `avatars.toml`, each in its body's frame (a look
  is one frame's): `pilgrim` (the elder's man) and `pilgrim_widow` (the elder), caster frames,
  and `pilgrim_veteran` (the veteran, a colossus), all empty-handed; `recruit_spear` (the brute, a colossus, a spear), `recruit_sword` (the
  whelp, an infiltrator, a sword) and `recruit_bow` (the huntress, a striker, a bow). A
  newcomer of one of those bodies wears the same look: nothing else is there to wear
  without a new cast row. 2027-01-02 (TB-297): `carter`, a guest at table in the cloister's
  refectory, in the thiefman's look (the man in charcoal with two belts, an infiltrator),
  empty-handed; a body's look no person wore before.
- **Words**: the family `quest` (`ask`, `do`, `letter`), held both ways to the table by the
  words check, and `questsay` and `questions` beside it (WORDS.md 4 and 6).

Rejected: the questions as rows of `trials.toml` (a question's row says what a trial's cannot:
who asks, its cell, its letter), and a hub that knows a second table (the act carries the answer
with no code there). Withdrawn the same day with the contract's first text: a deed of kind
`round` (a Sparring Master's round by its trial and number), because a round can be done without
the cell it is named for (START.md 5, "Rejected and withdrawn").

## 4. Kinds and budgets

**Two files a model** (MODELS.md 5.2, 2026-10-15): `content build` writes the ETC2 variant
beside every prop, avatar and overlay it ingests (`x.gmm` and `x.etc.gmm`; a cutout has
none) and the manifest names both hashes (`etc2` on the entry); a client fetches one kind
for its GPU and checks it as it checks the original. The patches (`.gmp`) are BC1 alone.
The budgets count what one client fetches: the BC1 files, or the variants.

**The bundle and the art (2026-12-23, PLAN.md 2.6).** Two budgets hold what is under
`assets/built/content`. `[content] max_bundle_bytes` in `budgets.toml` is the interface's
part, below; beside it `[content]` caps each atlas (LOOK.md 8), one prop, and what is worn
as a whole, which `check-look.sh` gates. `[art]` is the whole of what a first session streams, for the
desktop (40 MiB) and for the phone (15 MiB), and `gm-tools budget check` gates it on every
pull request, a line a share:

| Share | Files | Desktop | Phone |
|---|---|---|---|
| world | what a first session's maps wear of `world/` (tiles, scenery) and its index, and the maps of `assets/maps/built` but those `[art]` names as not in a first session (4.1) | 12 MiB | 6 MiB |
| characters | `avatars/`, `armour/`, `props/`, `clips.gmk` when there is one | 8 MiB; measured 3,539,744 bytes (7,451,484 on 2026-12-27) | 6 MiB since 2026-12-27, 5 before; 2,519,557 (5,954,205) |
| icons | `icons*.gma` | not set; none yet | not set; none yet |
| interface | everything else: the manifest, `ui.gma` and the largest other atlas | 1.375 MiB (`[content] max_bundle_bytes`); 1,149,418 | the same |

A desktop is charged the BC1 files with every tile's finest level (`*.hi.gmt`); a phone the
ETC2 variants (the original where there is none) without it, and the icons at two texels a
dot. Of `avatars/` and `armour/` a newcomer meets a part (their own body, the three lent
looks, ten people), so the characters' share is charged the heaviest `first_session_bodies`
(14) and the whole wardrobe of the heaviest `first_session_wardrobes` (1), not the
directories: those together are `max_wear_bytes`. Of the world's pack a first session is
charged what its maps wear, and the rest is measured beside it (4.1). Everything else is
charged whole. A share without a number is held by the session's cap, and the check prints
how much that leaves it; a share gets its number by the two keys `max_<share>_bytes_desktop`
and `_phone`, and the caps of a tier may not promise more than its session. What the files
cannot tell (a zone's texture memory, the title's stream, frames) is in `[art]` for the
gates that will measure it. Rejected: everything inside the old caps; one undivided cap
(PLAN.md 2.6).

**The bundle's cap is the interface's (2026-12-23, the acting director).** Before its first
screen a client reads two files of the bundle, `manifest.gmc` and `ui.gma` (the faces are in it;
the words table is no file of the bundle, 5.5): 154,360 bytes. The atlas of its UI scale follows, and until it is there
the screens are drawn with the first; the clips are asked for once frames are drawn, and
props, bodies and what is worn a file at a time. So `max_bundle_bytes` holds the first two
and the largest other atlas, and every other file is charged to its share of `[art]` and
nowhere else. Until then `check-look.sh` had a list of its own that also counted all four
atlases, the props and the clips: 2,618,390 bytes of 2,621,440, so the next prop would have
failed it while the characters' share had megabytes free. Which file is whose is said once, in `Share::of`
(`crates/gm-tools/src/budget/art.rs`); the look gate reads the tool's verdict, and a test
refuses a file of the committed bundle that no share names. Rejected: raising the one cap
again (the next branch meets it again, and art spends what the interface needs); leaving art
counted twice (the smaller of two caps is the only one that holds).

| Kind | Triangles | Texture | `.gmm` bytes | Extent | Rig |
|---|---|---|---|---|---|
| avatar (player upload, official) | ≤ 9,000 | ≤ 1024², BC1 | ≤ 1,572,864 | the frame's envelope | 54 bones, T-pose |
| creature | ≤ 9,000 | ≤ 1024² | ≤ 1,572,864 | its frame's envelope | 54 bones |
| **prop** | **≤ 1,500** | **≤ 256²** | **≤ 131,072** | **≤ 96 u from the grip** (3 m) | none: every vertex on bone 0, weight 255 (LOOK.md 6) |
| **overlay** (3.3) | **≤ 2,500** | **≤ 512²** | **≤ 262,144** | the box of a body | 54 bones, T-pose, the frame it was cut for (`FLAG_OVERLAY`) |
| **patch** (3.3, `.gmp`) | none | the body's atlas, its blocks only | **≤ 393,216** | none | none: the official avatar it was baked for, by key (MODELS.md 5.1) |
| **scenery** (14) | **≤ 1,500** (hero: 3,000) | **≤ 256²** (hero: 512²) | **≤ 196,608** | the format's cube, ±256 u (8 m) | none: every vertex on bone 0 (`FLAG_SCENERY`) |

**The cast is cut under the ceiling on purpose** (2026-12-24, 7.3): the nine people a zone
drives are 5,444 to 6,000 triangles on a 512² atlas, 175 to 210 KB as BC1 and 146 to 191 KB
as ETC2, and the dummy 1,477 triangles on 256², 69 KB. The reason is the characters' share
of `[art]`: with the eight that rows name (every creature's and the lent Ironclad's) it
goes from 4,889,757 to **6,105,621 of 8,388,608** bytes on a desktop and from 3,893,930 to
**4,973,413 of 5,242,880** on a phone, whose share then has 269,467 bytes left (with the
keeper and the quartermaster named too, on rows made for the measure: 6,126,406 and
4,998,618). The phone's share was not raised; the next body will need it. At the eight's weight
(8,900 triangles, 1024²: about 0.5 MB each, 0.4 as ETC2) the six of them a first session
is charged for would have put the phone's at 6.3 MB.

**The men of four bodies (2026-12-27, BODIES.md 6.10)** are four more at a player's own
weight (8,900 triangles, 1024²: they stand on the creation screen and are a player's own
body), so twelve of the heaviest fourteen are that heavy: the characters' share is
7,451,484 of 8,388,608 bytes on a desktop and 5,954,205 on a phone, whose cap went from 5
to **6 MiB** (6,291,456: 337,251 left), inside a session that did not move (13,448,429 of
15,728,640). Everything worn, whole (`avatars/` and `armour/`, which `check-look.sh` holds
to `max_wear_bytes`, 16 MiB): 13,096,470 bytes as BC1, 10,818,180 as ETC2 with the patches.

**The fingers (2026-12-27, MODELS.md 9.2)** moved the characters' share to 7,469,798 bytes on a
desktop and 5,974,694 on a phone (316,762 left; no cap moved): a body has 364 bytes of finger
pivots before compression, and the twelve that wear cut-off gloves have fingers out of them.
The cast is 6,600 triangles, 187 to 229 KB as BC1.

The triangles were raised on **2026-12-23** by the director, for dressed bodies: an avatar and a
creature from 3,500, an overlay from 1,500 (a robe over a 9,000-triangle body needs its folds), a
prop from 1,000 (the first-person guns and the maul). Textures and bytes did not move; what it
costs and what was rejected, a 2048² atlas first, is in MODELS.md 11.

The `.gmm` header's `frame` byte is **255 for a prop** and a flag bit (`FLAG_PROP`, bit 2)
says so; `bone_mask` is 1 and the pivots are zero. The strict reader (MODELS.md 5) accepts a
prop only with that combination, and a zone or hub asked to treat a prop as an avatar refuses
it (the hub's `verify` requires an avatar frame).

The elements' pictures, `icons/elem_<element>.png` (BODIES.md 6.7), are icons of no row
of the items' table: the build takes them when the files are there and the creation screen
draws them by key. Since 2026-12-24 they are written by `icons-gen.py build` from their
masters (section 8.2, a `given` row), without the frames their maker drew.

Pictures: an icon is **32 × 32** dots, RGBA, straight alpha, and is in each atlas at that
atlas's density (LOOK.md 2.2): 32 to 128 texels, baked from its model at that size, or
given as `icons/<key>.png` (32 × 32) with `<key>@2x.png`, `@3x`, `@4x` beside it when
somebody has drawn them (64, 96, 128; a density without a file is the 32 enlarged). The
skin's pictures are what `skin.toml` declares, each ≤ 256² dots, with their finer
pictures beside them the same way.

### 4.1 The world's share: what a first session's maps wear (2026-12-24)

Decided by the architect on 2026-12-24 under Josip's delegation (HANDOVER.md 1.5 named the
question): the world's share of a first session is what that session's maps make a client
fetch of `world/`, as its tier fetches it, with the maps themselves and the pack's index. A
file of the pack that no map of a first session names is not charged to it. The two caps
did not move. Until that day the gate charged every file under `world/` to every first
session, so the land's thirteen tiles, which no map wears yet, took the share over by
829,884 bytes on a desktop and 204,940 on a phone, and every later zone's art would have met
the same line.

**What a client asks for** (gm-client at main 673404b5; the gate follows it):

- **Once a session, before its first map: the pack's index**, `world/world.gmw`
  (`art::fetch_index` in `art.rs`, called by `fetch_map_as` in `app/start.rs`; natively
  `art::pack` reads it). It is the one file of the pack that no map names, and every client
  reads it.
- **Entering a map: its `.bsp` and its `.lit`** (`fetch_map_as`; natively `Bsp::load`). The
  title scene is a map like the others (`app/backdrop.rs`).
- **Its tiles: one for each texture of the map's texture list** (every name the list holds,
  not only those a face wears) **that has no pixels in the map and that the index finds by
  its own name or an older one** (`world::surface` in `world.rs`), once, by the tile's own
  name. A desktop (a GPU with BC) asks for `<tile>.gmt` and `<tile>.hi.gmt`, a phone for
  `<tile>.etc.gmt` alone (ETC2, the base chain: `art::tier`). Natively they are read while
  the map's array is made (`diffuse_array` in `render.rs`, `art::file`); in a browser they
  are asked for behind the first frames, every base chain first (`world_gpu` in
  `render.rs`, `art::stream`).
- **Its scenery: a model for every key a `gm_prop` names, and `stall` and `stall_cart`
  (`scenery::STALLS`) where the map has a `gm_stall_grid`** (`Scenery::set_map` in
  `scenery.rs`). A phone (a GPU that samples ETC2 and not BC: `Reach::PHONE`) does not ask
  for a model that only `tier "detail"` props are of; a stall is never dressing. It takes
  `<key>.etc.gmm` where the pack has one and the BC1 file otherwise (a cutout); a desktop
  takes `<key>.gmm` (`Scenery::ask`). A model once asked for stays for the session.
- **Nothing else under `world/`**: the bundle's client (`content.rs`) names no file of it,
  the page (`web/boot.js`) fetches none, and the browser store's prune once a session
  (`art_store::prune`, from `art::stream`) only deletes. No client draws land yet.

**The gate** (`gm-tools budget check`, `crates/gm-tools/src/budget/art.rs` with
`art/wear.rs`) parses every built map with gm-bsp as the client does and reads what it
names with the functions the client calls: the texture list and its pixels, and the index's
`Pack::find` of gm-model, for the tiles; `Bsp::props` and `Bsp::stall_grids` for the
scenery. The two rules that put them together are the client's (`world::surface`,
`Scenery::set_map`) and are written again in `Wears::of`, because gm-client is a program
that no other crate can call. A test holds the gate's stalls to `scenery::STALLS`; another
reads every built map and finds that what a phone skips by the props' `tier` is exactly the
`detail` models of the scenery table that the map places (the generators write the one from
the other). A tier's share is then the maps not in `maps_not_in_first_session`, what they
wear as the tier fetches it, each file once (a tile or a model that two maps name is
fetched once a session), and the index. Its line names the parts: tiles worn, scenery
placed, the maps and the index, each with its bytes. Beside it a line a tier, "rest of the
world", measures what is in the pack and in no first session, as the tier would fetch it if
it went everywhere (a phone: no `*.hi.gmt`, no `detail` model); its cap is set when the
land's own bytes are known (the generator's report measures them). The `pack` line reads
the index as a client does: an index a client refuses fails it, because such a client
draws no tile at all.

**The self-test** (`budget self-test`) shows the three cases one by one: a tile heavier
than the whole share that no map wears is not charged; a worn tile that takes the share
over its cap is refused, on both tiers; the texture name past `max_textures` is refused.

**Checked against the client** (2026-12-24, main 673404b5): a debug `gm-client --offline
--headless --bench 2` on each of the seven built maps, `--texture-format bc1 --texture-tier
hi` for a desktop and `--texture-format etc2 --texture-tier base` for a phone, asked for the
tiles' files and held the scenery models the gate counts for that map (the town: 46 and 23
files, 30 and 26 models; the North Gate 10 and 5, 3 and 3; the test room none).

**Measured** (main 673404b5): the world's share was 11,138,665 bytes on a desktop (all 34
tiles 5,942,384, all 56 models 3,173,095, the maps 2,017,564, the index 5,622) and
5,926,305 on a phone. By what the title, the town and the dungeon wear it is **9,804,691**
(31 tiles 5,418,056, 38 models 2,363,449) and **5,309,615** (31 tiles 1,354,576, 32 models
1,931,853). The rest of the world is 1,333,974 and 616,690 bytes: three tiles
(`plaster_pale`, `roof_slate` and the arena's `sand`) and 18 models (12 a phone would
fetch): the arena's banners, the next market's goods and bell, the two blocked-out trees and
pieces no map stands yet.

Rejected: raising the two caps (the valley's tiles alone are 2.3 MB, and every zone would
ask again); leaving the gate as it was and keeping the land's art out of the repository
until the land draws (the tiles are made, checked and reviewed now); a list of files exempt
from the share (a second list beside the maps, which already say what they wear); the
scenery table's `detail` rows as a phone's rule for its first session (the client goes by
the props' `tier`; where the two parted, the client's would be the bytes fetched).

## 5. The tool: `gm-tools content`

```
gm-tools content check [DIR] [--built assets/built/content]
    every row, every link, every file, every budget; exit 1 with every violation listed;
    with --built, also rebuild into memory and compare with the committed bundle, byte
    for byte (CI's check, 5.4)
gm-tools content build [DIR] [--out assets/built/content]
    check, ingest, bake, assemble, write the manifest (and remove what is no longer made)
gm-tools content report [DIR]
    a table of everything: props with their triangles, bytes and reach; templates with
    their models and icons (baked or given); abilities with icons, props and sounds; the
    faces' metrics; the atlas
gm-tools content import prop|creature|avatar|icon KEY FILE
    a model (`.gltf` with its .bin and image beside it, or a `.glb`) packed as one `.glb`
    under models/<kind>s/<key>.glb and checked as its kind, or a 32 × 32 picture as
    icons/<key>.png; the row that names the key is the author's to write
gm-tools content synth sword|hammer|musket --out FILE.glb
    one of the tool's own flat-coloured props (7)
gm-tools content atlas [DIR] [--density 1..4] --out FILE.png
    a built atlas as a picture, to look at
gm-tools content look KEY [--dir DIR] --out FILE.png
    the fitting room: a body (`--body KEY`, the soldier without) holding the prop KEY as the
    game has it held, through the client's own player: standing, the guard, its first blow in
    three moments, running, at rest, the parry, a cast, a dash, crouched and creeping, from
    the front and from its right; `--back` on the back, `--clip NAME` twelve moments of a clip
gm-tools content grips --out DIR [--weapons KEY,..] [--bodies KEY,..] [--close | --back | --rest] [--count-only]
    every weapon of the built bundle in the hands of every body, in each stance, from three
    sides, and in counts.tsv the frames in which it goes through its holder or a hand is off
    it (LOOK.md 6.3, 2026-12-27); `--back`: put away, standing and running; `--rest`: at rest on
    the ground from four sides and on the way down to it (6.7, 13.15), of one body alone its
    two hands there too; run `content build` first
```

Still to come (Phase 15, the editor, carries them): `new` (a row written for you), `import csv`
(a spreadsheet's rows into a table), and a fitting room that moves (`look` draws stills;
`gm-client --offline --prop KEY` holds a prop in the own hand and arms the crowd, 9).

### 5.1 `check`

Runs in CI (`scripts/check-content.sh`) and before every `build`. It parses every table
with `gm-content` (so what a thing does is validated as before), then: every look field
names a file that exists; every `.glb` ingests under its kind's budget; every `.png` is the
size its place wants; every font is a file the tool can rasterise and is listed in
`LICENSES.md`; `skin.toml` names every piece the client's toolkit asks for (LOOK.md 2.2);
`abilities.toml` and `items.toml` have not had a row removed or moved (against the built
manifest in the tree); since 2026-12-24 every ability's `sound` names a set of `sounds.toml`,
the table has the six verbs' sets, and every set's beats, fields, patches, places and numbers
are ones SOUND.md 2.1 knows, each refusal a sentence that names its row
(`gm_content::sounds`, whose tests hold every one); and every ability's `fx` names a recipe of
`fx.toml`, the table has the six verbs' recipes, and every recipe's `like`, beats, layers,
shapes, anchors, inks, terms and numbers are ones LOOK.md 13.14 knows, read by the reader the
client draws with (`gm_model::fx`), each refusal a sentence that names its recipe, beat and
layer (`gm_content::fx`, whose tests hold every one). Every violation is listed, then it fails.

`check` also holds the fixtures to what else names them (`gm-tools/src/kinds.rs`, 2026-12-26):
every kind's body, parts and key are models of `assets/fixtures/models.toml`; a door's opening
is the one its leaves were made for, and its leaves hang where the model's hinge is; every
`gm_fixture` of a built map names a kind of the pack, a chest's `encounter` has posts on that
map and its `opens` is a door of it; a raid's `ends` is an encounter of its map.

### 5.2 `build`

For every model: `gm_ingest` by kind (3.1's fit for props), the `.gmm` written by key. For
every icon: the file given, or baked (5.3). Then the atlas (LOOK.md 2.2) and
`manifest.gmc`, a `bitcode` record (the wire's codec, already in the client) read in one
call: **every entry carries its key** — the templates with their model file names and icon
cells, the abilities with their icon cells and prop keys, the props with their files and
SHA-256, the statuses' icon cells, the frames' portrait cells, the font tables, the skin's
pieces. The manifest is the only thing a client parses besides `.gmm` files and the atlas,
and the client looks everything up **by key**, never by position, so a bundle older or newer
than the zone's content resolves what it can and draws nothing for the rest (6).

**The clips** (2026-12-23, MODELS.md 9.1): `anims.toml` is checked (every clip's file, its
marks inside it, every play's state, hold, clip, legs and ability, every held prop a prop
of the bundle, every named ability one of the pack's)
and the clips are packed as `clips.gmk`, named in the manifest with its hash
(`Manifest.clips`, manifest format 7). A client reads it once, after its first frame; a
bundle without it, or a client that cannot read its version, plays the procedural poses.
So its bytes are streamed art: of the characters' share of `[art]` (4), not of
`[content].max_bundle_bytes`, the interface's part.
`gm-tools content report` prints the clips, the play table, and every ability whose own
times stretch the clip it plays past a third or three times its speed.

**The sound sets** (2026-12-24, SOUND.md 2.1, FEEL.md 4): `sounds.toml`, checked (5.1), is
carried in the manifest as it is (`Manifest.sounds`, manifest format 10: a set's key and a line
a beat, its patch, beat, place and stopping beats by name, so that a client plays what it knows
of a newer table), 513 bytes for the six verbs' sets; it is the interface's part of the bundle,
read with the manifest. `content report` prints every line. Since format 11 (2026-12-25, the
Soldier's kit, SOUND.md 2.1) a beat may have several lines, each its own entry in the table's
order, and a line carries its delay (`after_ms`), its reach (`half`, `far`: 0 for every sound's),
the kind of blow it is for (by name) and whether its spread is by the body alone; a client of
format 10 refuses the manifest by its number.

**The format's number** (2026-12-24, the first review's M2) is the record's first field in
every format, and a client reads it before it reads the record (`Manifest::decode`):
`bitcode` writes a record field by field, so a manifest's bytes begin with that number as it
is written by itself (two bytes for a number under 256), and the shortest head of the file
that reads as a number is it. A manifest of another format is refused by its number and the
client's (`manifest format 9; this client reads 10`), whatever else its format changed. Until
then the whole record was read as the client's own format first, which a file of another
format never is, and every such file was "not a manifest": main's manifest of format 9
(15,651 bytes) was, and so is a record with one more table after the sounds. "Resolves what it
can" (above, and 6) holds inside one format; a bundle of another format is refused whole, and
the client's log now says which it is. A format that moved the number from the record's head
would be "not a manifest" to every client before it: it stays the first field.

**The effect recipes** (2026-12-24, LOOK.md 13.14, FEEL.md 4): `fx.toml`, checked (5.1), is
carried in the manifest as it is (`Manifest.inks` and `Manifest.fx`, manifest format 12 since 2026-12-27; it was made as
format 11, the number the Soldier's sound lines took on `main` first): an
ink's key and its three tones in linear light; a recipe's key, its `like` and its beats, each
beat its name, a moment's `lasts` and its layers, a layer its fields in text as the table has
them (a name and a value each, a list's values joined by ` | `). The client reads a layer with
the reader the check read it with (`gm_model::fx::Layer::parse`), so what the check accepts is
what is drawn, and a client draws the layers it can read of a newer table. An ability's entry
carries its `fx` key, and `Manifest.points` the points a layer may stand on (of what a hand
holds: its key, the hand, where in the prop's space, where at rest). The seven recipes of
today's look (23 layers, 14 inks, no point) are 3,295 bytes of the manifest, 19,604 in all;
they are the interface's part of the bundle, read with the manifest. `content report` prints
every layer, every ink and every point. (2026-12-27: Frost Breath's recipe, the first of a
row's own, is 15 layers and the ink `water`; with it the manifest is 31,306 bytes, from
28,542. A layer's field may be a yes or no since then, `again = true`, carried as its word.
2026-12-28: 13 layers, the gathering one mote layer and one glint between the hands; the
manifest is 30,828 bytes.)

### 5.3 Baking icons

An icon baked from a model is **rendered by the tool's own rasteriser**
(`gm_ingest::raster`, the one the coverage rule uses, extended with texture sampling and the
game's half-lambert light), never by a GPU: the same bytes on every machine, no device in
CI. The rule that makes it so is SOUND.md 2's: IEEE basics only (add, multiply, divide,
`sqrt`), integer texel fetches, and tables where a curve is needed (sRGB in and out); no
`powf`, `sin` or anything from the platform's libm, whose last bits differ between
machines. A test pins the icons' hashes as it pins the patches'. The view is orthographic,
the model's longest axis from bottom-left to top-right (as every RPG draws a sword), lit
from the top-left, filling 28 of the 32 dots, on transparent. **A door's key** (2026-12-26; `icon_of_key`,
the keys of `assets/fixtures/models.toml`: 14.8) stands upright, its ring over its bit, lit and
filled the same way: `fixture/<key>` in the icon sheets, from the model and from no hand. A creature's or avatar's
portrait is the head and shoulders from the front, the same way (from the collarbones to
the hair since 2026-12-23: at the HUD's 36 dots the face was too small to tell whose it
was, over a bare chest and the arms of the T-pose). **One portrait a look**
(2026-12-23): `portrait/<model key>` for every row of `avatars.toml`, baked from that
model unless `icons/portrait_<model key>.png` is given, and in `Manifest.portraits` under
the model's key; the four frames' names stay in that list for the face of what stands in
for the frame (3.2), a second name and not a second picture. The HUD shows the face of the
look its own body is drawn in (the body's look, else its frame's). Until
then there was one a frame, so six of the eight bodies had the grey mannequin's face and
the huntress had the striker's, a man's.

**Every face is its own** (2026-12-24, FACE-1). The owner's review showed the Warden with
the brute's face, the sparring master, the smith and the shield-bearer with the soldier's,
and a trader with none: the bundle had had the cast's faces since that morning and the HUD
asked by the body alone, which a creature has not. Now there is **one rule**,
`Manifest::face(Who { look, creature, body, frame })`: the picture a creature's row gives
(`icon`); the look the zone names (`Look.body`); the creature's own model; the look of the
body; what stands in for the frame. It is the order a body is drawn in (3.2), so a face is
the face of what stands there, and a key the bundle does not know falls through to the next
as the drawing does. In the client **one function** says who somebody is
(`app/faces.rs`: `face_of(online, manifest, entity)`, and `face_of_keeper` for a stall whose
keeper may be away), and the one fought, the squad's and the party's rows, the people's
page, a trade's, a stall's and the smith's window, and the tavern's rows all ask it. A
player in an uploaded model of their own has the face of the body they chose (2026-12-25; the
frame stood empty until then, on their own plate for as long as they played): no bundle has
the model's picture, and baking it in the client, which has the rasteriser, is not done.
Where the bundle has no picture at all the frame has the first letter of the name.

**Every look has a portrait**, a trader's too (`[[look]]`), by the build and by no hand: a
new row gets one with the next `content build`. The eight bodies' stay in the skin's
atlas, since creation and the account's characters show them before anything else is
fetched; **a named look's goes to the icon sheets** (8.3), as art met in the world alone.
That took the cast's eight out of the interface's part of the bundle (128,711 bytes of
its densest atlas) and put thirteen into the sheets (the bytes are in 8.3).

**The picture** keeps what stands on a head: where a model has something over the frame
of the picture (the Warden's crest), the picture is taken from further off, 3% of air above
it. It is lit from the front and a little above (`(0.85, 0.4, 0.5)`; the icons' light from
the top left kept a face in its own shade) and exposed a quarter brighter than the
half-lambert light gives, because a head stands at 16 to 52 dots on the interface's dark
ground. A face in shadow is still a face: when the head (the middle half of the upper three
fifths) is darker than 64 of 255 on the mean after that, the whole picture is exposed for it,
twice at the most (the cutthroat's hood, the shield-bearer's barbute).

`gm-tools content faces --out DIR` writes every look of the built bundle as its portrait and
the body it is of, to look at.

### 5.4 What is committed

`assets/built/content/` is committed, like the built maps are: a client runs from a checkout
without the tool, the browser build copies it as it copies maps, and CI checks that
`gm-tools content build` into a temporary directory produces **the same bytes** as the tree
holds (hash for hash), so nobody commits a stale bundle or a hand-edited one. This holds
because ingestion is deterministic already (MODELS.md 5: the hub re-encodes an upload
canonically and believes only bytes that match) and the compressor is `miniz_oxide`, pure
Rust at the version `Cargo.lock` pins: the same input gives the same stream on every
platform. A crate bump that changes the stream shows up as a CI failure, and the bundle is
rebuilt in the same commit.

### 5.5 Names: the words table (2026-12-23)

What a row is *called* is not this directory's any more. `assets/words/en.toml` (docs/WORDS.md)
holds the display name and the one-line description of every ability, item template, material,
body, creature and trial, with every other string a player reads, so that one file renames the
world. `gm_content::words::load_named` is `load_dir` with those names put on the pack; a hub
and a zone serve that, and the pack's shape is unchanged. `load_dir`, the bundle and the tests
read the tables as authored: a row's own `name` and `blurb` are what it falls back to, until
they are stripped. `gm-tools words check` (CI, beside `content check`) fails when a row a
player can see has no words, when words name a row that is not there, and when any string
breaks the lint of docs/WORDS.md 6. A new row needs its `[family.key]` in the words table in
the same change.

## 6. From the sources to the players

- **Zones** read the TOML as today (gm-content) and send the compiled pack after `Welcome`.
  The pack gains nothing but **keys**: the list of prop keys the content names (LOOK.md
  6.2), so that a two-byte index on the wire, valid for that session's pack only, names a
  prop. Looks never travel.
- **The hub** reads `items.toml` as today; a gear reading now also tells the zone the
  **keys** of the templates worn (hub v1.9): strings, so that a hub and a zone on different
  content versions disagree about nothing but what to draw (a key the zone does not know is
  an empty hand).
- **Clients** load the bundle: natively from `assets/built/content/` next to the other
  assets; in a browser from the same path on the site (`scripts/build-web.sh` copies the
  whole directory with the maps, wiping the old copy first: until 2026-10-14 it copied the
  manifest, the atlases and the props only, and the overlays and avatars beside them were
  whatever an earlier hand had left there, which the browser dropped as soon as the manifest's
  hash moved on, so a body wearing the trousers stood on no legs; the browser's HTTP cache is
  the cache: nothing goes through the model store).
  The manifest and the atlas are fetched at start (the screens before the game use them;
  until they arrive the toolkit draws with its built-in font and plain plates: principle 4);
  props are loaded when first seen, one at a time, like avatars, through the same model
  cache, and the official avatars the same way (3.2), **from the bundle and never from the hub**: the cache gets a second source (the
  bundle's directory or URL, by file name, checked against the manifest's hash), and a
  prop the bundle lacks is logged once and never asked for again. The hub holds no
  official content and is not asked for any.
- **Version skew.** A bundle names its content by key and holds the hashes; a zone's pack
  names props by key, and its `Look` indices are of that pack. A client with an older
  bundle lacks some keys and draws those as nothing; a client with a newer bundle than the
  zone has keys the zone never names; an index past the pack's list is `NONE`. None of it is
  an error, and nothing indexes a list without a bounds check (the release profile aborts
  on a panic). The manifest carries the content's git-free **content version** (a number
  in `README.md`, bumped by whoever changes a table) and a client says it in its report, so
  a mismatch can be read off a log.

## 7. Where the models come from: the art pipeline

Since 2026-12-23 every model under `models/` is made by one command from sources named by
address and hash, and the repository holds everything that command needs but the sources
themselves (`scripts/art/`, which the scenery's pipeline and the clips' share). Until then
the eight bodies were made on one machine from a directory nobody else had (`~/model-src`:
the packs, a `parts/` folder filled by hand, a venv, three driver scripts that wrote into a
worktree that no longer exists).

### 7.1 Which sources, and why (2026-10-03, 2026-10-13)

The pipeline is indifferent to the source: anything that is one `.glb` with one texture.
For the first props (Phase 14) three sources were weighed on 2026-10-03:

| Source | Look | Cost | Fit |
|---|---|---|---|
| CC0 packs on itch.io/OpenGameArt (KayKit *Fantasy Weapons*, *Medieval Weapons – Small Low Poly Pack*, *50 Low Poly Swords*, Quaternius *Medieval Weapons* and *Guns*) | stylised low-poly, flat or palette-shaded, 100–800 triangles | none; CC0 needs no attribution, and LICENSES.md names them anyway | in the budget as they are; glTF or GLB offered by most (Quaternius ships FBX/OBJ/Blend, which the tool does not read) |
| A 3D-generation service (Tripo, Meshy: image or text to a textured mesh; free tiers exist) | "realistic" textured meshes, 5–30k triangles, PBR maps | an account the director opens; a decimation to ≤ 1,000 triangles and a bake of the base colour, which the tool does not do yet | the base-colour texture is what this renderer draws (half-lambert, one texture, MODELS.md 9): a scan-like model is flattened to its diffuse anyway |
| Procedural in the tool (a sword from blade, guard, grip and pommel parameters; a texture painted by an image model, Gemini's `gemini-3-pro-image`) | ours, consistent, parametric | code | the mannequin and the sounds were made this way; the look is "programmer's" |
| *(2026-10-13, for the bodies)* Quaternius *RPG Characters* (CC0: warrior, wizard, rogue, ranger, monk, cleric, each rigged, with a weapon mesh and a painted 1024 atlas) and KayKit *Adventurers* (CC0: knight, mage, rogue, barbarian) | Quaternius: human proportions, 1.5k-tri bodies with a 2.7k-tri face; KayKit: chibi, 4.1k-tri bodies | a retarget (the rig's names and hierarchy, the scale into the envelope: `scripts/art/glb-retarget.py`) and a decimation of the face (Blender, headless in Docker) | the KayKit bodies are over the triangle budget and too short in the head for every frame; the Quaternius warrior passed as the striker in mail at 2,946 triangles (3.2) |

**Recommendation**: the CC0 packs for Phase 14 (fetched by a pinned script with SHA-256
checks like `scripts/fetch-ericw-tools.sh`, the chosen files committed under
`models/props/` with their lines in LICENSES.md), because the pipeline, the drawing, the
icons and the screens are the work and a known-good mesh gets them built; and
`fit` plus the kind budget make a generated or commissioned model a drop-in later. What
"realistic" means in this engine is a well-painted 256² texture on a few hundred triangles,
the look of Tales of Pirates and Ether Saga (PLAN.md 1.1: 2–4k hand-painted); not geometry.

### 7.2 The sources: `scripts/art/sources.toml`, `fetch-sources.sh`

One `[[source]]` row a third-party file: `key` (its directory in the cache), `name`, `url`,
`file`, `bytes`, `sha256`, `licence` (an SPDX id: CC0-1.0 or CC-BY only, CONTENT.md 2),
`unpack` (`"zip"`, or `""` for a file used as it is), and how it is got: `itch = <upload
id>` when `url` is an itch.io page (the free download is walked without a browser), `hand
= "<how a person gets it>"` when no script can, neither when `url` is the file; and `mirror`
when this repository keeps a copy (below). Rows are sorted by key;
the scenery's kits and the animation libraries are rows of the same file.

`scripts/art/fetch-sources.sh [KEY ...]` puts each in the cache, **outside the
repository**: `$GM_ART_CACHE/<key>/<file>`, unpacked to `<key>/unpacked/` (default
`~/.cache/gamengine/art`; a machine whose home is small sets the variable). A file already
there with the right size and hash is not fetched again. One that is not there is asked of
the row's `mirror`, then of its origin, and is filed only when it has the pinned size and
hash, wherever it came from. What neither gives, the script asks a person for, with
the page, the file's name and the hash it must have, where to put it, and for a `hand` row
its line: **a download
that cannot be automated is done once by hand** and the script takes it from there.
`--list` says what is present.

**The mirror** (2026-12-25; the owner: "archives we can mirror yes"). The release
[`art-sources-1`](https://github.com/pezomarko/gamengine/releases/tag/art-sources-1) of this
repository, a pre-release and no version of the game, keeps six archives as their author
published them, 470,182,165 bytes: the base characters, the fantasy outfits, the knight, the
medieval weapons and the two animation libraries, which with KayKit's pack (it has a stable
link) is everything the people and the clips are made of. It is why a new machine can make a
person at all: the publisher replaced the upload of *Modular Character Outfits - Fantasy* on
2026-12-13 (new meshes, a repainted peasant texture, the old meshes kept under `Legacy/`
without their textures), so **the file every committed body, robe and patch was cut from is no
longer on its page**. (Repinning to the new upload instead changes every body, robe and patch;
it also brings belts, bracers and kneepads as parts.) The row keeps its origin (`url`), for the
credit and for the day the mirror does not answer.

What is not in it, and why:

| Source | Why it is not mirrored |
|---|---|
| the three MegaKits (fantasy props, medieval village, stylized nature: 415,305,360 bytes) | CC0 like the six, and itch.io's too, but the owner was asked about 470 MB: they wait for his own yes. Fetched from their pages |
| *RPG Characters*' `Warrior.gltf` (the sword) | one file out of a shared folder, with no licence inside it: **by hand**, the one source that still is |
| KayKit's Adventurers, Poly Haven's photographs | their origins have stable links |

**A licence is read again at every repin.** Quaternius has had a second licence since
2026-08-28, the [Quaternius Asset License](https://quaternius.com/license.html): free to use
in a game, but the files themselves may not be passed on, for payment or for nothing. Every
pack above was marked CC0 on his own pages on 2026-12-25 (and in a file of its own archive,
but for the knight's and the weapons', which have none), and CC0 given is not taken back;
a *newer upload* of the same pack may not be CC0. So before a row is repinned to another
file, and before any file is mirrored, whoever does it opens the new archive's licence file
and the pack's page (the "License" line at its right) and writes what they say in the pull
request. A file under the QAL is not mirrored; whether a model made from one may stand in this
open repository, where anybody can take it, is a question for the owner before it is made.

**To mirror another archive** (its licence read, the owner's word had): name the asset by the
row's key, add its row to the release's notes, and give the row its line.

```sh
ln -s "$GM_ART_CACHE/KEY/THE FILE.zip" KEY.zip && gh release upload art-sources-1 KEY.zip
gh release edit art-sources-1 --notes-file NOTES.md     # the notes as they are, with the new row
# sources.toml, in KEY's row:
# mirror = "https://github.com/pezomarko/gamengine/releases/download/art-sources-1/KEY.zip"
```

An asset is never replaced: a repinned file is an asset of a new release, `art-sources-2`,
so that an older commit still finds the bytes its table names.

### 7.3 The command: `scripts/art/build.py`

```
scripts/art/build.py people [KEY ...] [--jobs N] [--verify] [--previews]
scripts/art/build.py props  [KEY ...] [--verify]
scripts/art/build.py check  [--self-test]
```

`people` makes the rows of `scripts/art/people.toml` (all of them by default: the eight a
player may be and, since 2026-12-27, the men of four of them, BODIES.md 6.10; the nine
people of the cast and the dummy, below): it fetches
what is missing, makes a venv of `scripts/art/requirements.txt` in the cache (numpy and
Pillow at the versions that made the committed files), and per row runs

1. Blender (`blender-body.py`): the base body, its hair, its clothes, its markers and the
   armour's cuts on one armature; the skin the clothes cover cut; the head scaled; the
   bones renamed to MODELS.md 2, the prop bones added; decimated, the bare skin and then
   the hair giving way until the person is `[build] triangles`;
2. `gltf-atlas.py`: one texture (every region of `[atlas]`: the row's skin cropped to the
   face, the head and the arms, its clothes in its colour, its hair tinted, its cape's
   swatch);
3. `glb-retarget.py`: scaled to the frame;
4. `gm-tools model ingest --frame F`: the check the hub would make of an upload;
5. the overlays (their own atlas, scaled as the body), the patches (`blender-bake-patch.py`,
   a Cycles bake onto the body's atlas, and `patch-join.py`) and the helms
   (`blender-rigid-overlay.py`, against the skin alone).

`people KEY --look` stops after step 3 and renders the person front, side and back into
its work directory: the way a row is shaped (about 25 s) before its armour is cut (two
minutes).

**The cast (2026-12-24).** A row with `cast = true` is somebody the zone drives: the
sparring master, the smith, the keeper, the quartermaster, the lent Ironclad, the
shield-bearer, the cutthroat, the venomer, the Warden. It is made by the same steps and
differs in four things:

- **It is lighter**, by `[cast]`: 6,600 triangles (6,000 until 2026-12-27: the fingers out of
  their cut-off gloves, MODELS.md 9.2) (every part's ratio times `parts =
  0.55`, so the clothes give way and the face and the hands do not) and a 512 texel atlas,
  the layout of `[atlas]` at half the scale. They are met at fighting distance and never
  on the creation screen, and the characters' share of `[art]` (4) charges a first session
  for its heaviest fourteen bodies: at the eight's weight six more of them would not fit
  a phone's 5 MiB. Measured: 175 to 210 KB a model against the eight's 470 to 530.
- **It is written to `models/creatures/<model>.glb`**, which is where a `model =` of
  `creatures.toml` or `builds.toml` looks for a look no row of `avatars.toml` has (3.2).
  No armour is cut for it: it wears what its model has.
- **It may wear what hides a face or names a rank**, as markers: a `plate` (a
  flat-coloured `.obj` of the knight pack, a helm or the shoulder plates, fitted to what a
  bone moves: `width` times as wide, moved `at`; its materials' colours, times `tint` or
  replaced by name in `paint`, go to a palette of sixteen cells in the atlas, `palette.py`),
  a `crest` of ours (a fin along the top of the helm, one colour), and the ranger's hood
  as a part of the person (`hood_up`: pushed out and cleared from the head as the
  armour's hood is). The ranger's jerkin and trousers are clothes for them (`coat`,
  `hose`), not armour over a shirt.
- **Its colours are the row's**: `tints` (a colour a region of the atlas is multiplied by:
  the leather dyed, a face put in a hood's shadow), `greys` (a region taken towards its own
  grey first: iron) and `images` (another picture for a region: the ranger's brown
  colourway). "The Warden's people hide their faces and wear black iron and rust; friends
  show theirs" is these three fields and a helm.

**A thing** is a `[[thing]]` row: a model the repository already has, bound whole to bones
of a person's skeleton in bands of its height (`blender-thing.py`), so that it is a model
like any other to the client, the animator and the ingest. The Yard's straw dummy is the
scenery's own baked `assets/scenery/src/dummy.glb` (14), its post the hips' and its straw
body the chest's: 1,477 triangles, its own 256 texel texture, 69 KB. Nothing bends inside
a band; what rocks a chest rocks the straw, and what kills a body lays it down.

The files land in `models/avatars/`, `models/armour/` and `models/creatures/`; **a file that comes out as it is
committed is not touched**, so `git status` after a run is exactly what changed. Then
`gm-tools content build` (5.2) and `scripts/art/licenses.py` (7.5), and the change is
committed with what they wrote. Work files go to `$GM_ART_WORK` (a temporary directory by
default), one directory a row with its `log.txt`; nothing else is written anywhere.
`props` makes `scripts/art/props.toml`'s rows the same way: a flat-coloured `.obj` cut
into hand space (`blender-obj-prop.py`), a pack's `.gltf` packed (`gm-tools content
import`), a mesh split off a character (`blender-quaternius-warrior.py`), or one of our own
(`made-prop.py`; `gm-tools content synth`, of which no row is left).

**The props of our own (2026-12-23).** `made-prop.py` models what no pack in the cache has,
from swept and lofted sections with one painted atlas (wood, iron, brass, leather, stone;
256 texels for the guns and the maul, 128 for the other three, which `[content]
max_bundle_bytes`, which counted props that day, had no room for at 256), straight into hand space: the first-person guns (`musket` 994 triangles, `pistol`
814), the smith's `hammer` (288), and what three creatures are to hold, named by the `prop`
of their primary (**not drawn yet**: the zone gives a creature that can be hurt empty hands,
`look_of`, until it names the model and the props itself): the Warden's `maul` (602), the sparring master's `practice_sword` (300) and
the venomers' `thorn_staff` (900). An ability's `prop` has no `fit`, so these are built as
they are held. The `greatsword` is now KayKit's two-handed sword. Beside them two fits
moved: the `greataxe` from 0.9 to 0.75 (its head was as wide as the brute's chest), and the
`staff`, which passed 10 cm beside the fist and now runs through it. Rejected: the plan's
pack meshes for the maul, the hammer and the greatsword (`Hammer_Double`, `Hammer_Small` and
`Sword_Big` are already the warhammer, the mace and the claymore: the same model twice under
two names), a recoloured pack sword for the waster and a recoloured KayKit staff for the
venomers (flat swatches; no thorns). Known: the `mace`, which the shield-bearer holds, is
`Hammer_Small` and looks a hammer. (2026-12-24: the `maul` and the `thorn_staff` are generated
models now, 7.8; `made-prop.py` still knows how to make the two it made, and no row asks it to.)

**The spec.** `people.toml` is the whole of what a person is to the pipeline: `[build]`
(the triangle target, **8,900** since the dressed bodies, 3,450 before: the one number to
change when the ceiling moves, held under `budgets.toml`'s by the check; the hair's share;
the atlas sides; the ratios everybody shares), `[dir]` (directories inside the sources, by
short names: every file is read where its pack has it), `[atlas]` (the regions, and which
are cropped), `[cloth.*]` (the clothes' colourways), `[base.*]` (the man and the woman:
file, skins, beard), `[part.*]` (every piece of the packs by a name: its file for each
base, the meshes and the material taken, its ratio, and for armour how it is laid over
the person), `[marker.*]` (what names a person at a glance: a part worn, a cape of ours
by its numbers and colours, a rigid thing on a bone), `[armour.*]` (each piece: an
overlay, a patch, a helm, the cape), `[cast]` (the cast's numbers) and one `[[person]]`
row a model: key, frame, base, skin and its greying, head, hair and its tint, beard, scale,
clothes, colourway and tint, markers, ratios, the armour cut for it, and for the cast
`cast`, `tints`, `greys`, `images`; and `[[thing]]` rows. A new person is a row (and its row in
`avatars.toml` or `creatures.toml`), the command, a look at the result, a commit; a new
base (the paid tier's Teen or Regular) is a `[base.*]` table and its files under its name
in `[part.*]`, and `base = "..."` in the row. `holds` (the prop in a rendered portrait) is
refused: no portrait is rendered, the bundle bakes a face from the model (5.3).

Measured on the reference machine on 2026-12-23, under the load of a dozen other builds
(load average 40 to 80): the Blender step of one body 5 s; a whole row 91 to 146 s, of
which the two bakes are most; all eight with `--jobs 4` in 213 to 269 s, 4 min 59 s on
the clock from an empty cache with the download (137 MB) and the venv in it; the 22 props
in 26 s.

**The clips** (2026-12-23, MODELS.md 9.1) have a command of their own beside it, because
they are made from another kind of source (a library of motion, not a model):

```
scripts/art/fetch-sources.sh quaternius-ual quaternius-ual2
scripts/art/clips.py [KEY ...]        every [[clip]] of assets/content/anims.toml with a `source`
```

It runs `scripts/art/blender-clips.py` through `blender.sh` once a library (and once more
on the library's root-motion twin, for the strides), retargets each sampled clip to the
standard rig, applies what the clip's row asks for (`cut`, `mirror`, `turn`, `pose`,
`point`, `left_hand`: MODELS.md 9.1; the kick and the bow's draw are keys on the library's
idle) and writes `assets/content/anims/<key>.gmk`; it prints, per clip, the frame where the
right hand is fastest, which is where a blow's `strike` mark is set from. Twelve clips:
about a minute. Run twice on 2026-12-23, through `blender.sh` and before it existed, it
wrote the same twelve files to the byte; the 32 of CH-13 the same, twice. While a row is
tuned, `GM_CLIPS_REUSE=1` with a kept `GM_ART_WORK` reuses Blender's samples of the last
run, so a change of keys is seconds; the committed files are made without it.

### 7.4 The same bytes

`scripts/art/blender.sh` runs Blender 3.3.1 in Docker **by the image's digest**
(`nytimes/blender@sha256:a9def1b9...`, the image the committed files were made with),
never by a tag, without a network, with the scripts and the cache mounted read-only.
Nothing in the steps reads a clock or a random source (the cape's weave is seeded).

What is proven, and where (2026-12-23):

| What | Where | Result |
|---|---|---|
| The eight people: 67 files (8 models, 18 overlays, 24 helms, the cape, 16 patches) | the reference machine, the one that made them; a new venv and a new cache (the base characters and the knight downloaded by the script, the outfits' archive put in by hand, 7.2) | **67 of 67 byte for byte as committed** (`build.py people`, which then wrote nothing; again with `--verify`) |
| The 22 props of that day | the same machine | **22 of 22** (`build.py props --verify`) |
| The 25 props since `made-prop.py` | the same machine | **25 of 25**; its six use the C library's sine, rounded to 0.01 mm, and are not proven on another machine |
| 21 props (all but the sword, whose source is by hand) | a hosted GitHub runner, an empty cache, the image pulled by digest | **21 of 21** (`art.yml`'s job, run once in the pull request that brought the pipeline) |
| 47 tiles and 22 props (all but the sword and the two generated) (2026-12-25) | a hosted GitHub runner, an empty cache (`art.yml`, run 51747397862) | **47 of 47** (their pixels) and **22 of 22** |
| All 21 people (the eight, the cast, the dummy): 80 files (2026-12-25) | the same run, the outfits from the mirror (7.2): the first time a machine other than ours made a person | **every one made** and accepted by the ingest; **32 of 80** byte for byte as committed; on two more runners the same hour 16 of 80 (run 51750578124) and 32 of 80 (run 51752465262) |
| The same 80, the same day | the reference machine (an AMD Ryzen 7 4800U) | **80 of 80** (`build.py people --verify`) |

**Another processor makes the same people with other last bits** (found 2026-12-25, the day
the mirror let another machine try). The first runner's 48 other files have, every one, the
committed one's number of vertices and triangles, and the models' atlases are the same to the
pixel. Two of them differ only in how their header spells a number; in the others positions
are off, mostly by less than a thousandth of a millimetre, and normals with them; in twelve
models and one cut a few edges were also collapsed in another order, so some vertices stand
elsewhere on the same surface. The baked patches differ in 1 to 224 of their 1,048,576 pixels.
It is Blender's own step that parts: its first files (`head.glb`, `body.glb`) differ already,
from the same image by digest and the same sources by hash. It is no chance: the first and the
third runner made the same 80 files, and the second made others (GitHub's runners are not all
one processor; the third was an AMD EPYC 9V45, the other two are not in their logs, and since
that day `art.yml` writes it down). Which instruction it is was not looked for. The ingest's
preview pictures of the 21 bodies, made on the reference machine and on the first runner, are
the same in 13 of them and differ in 1 to 34 of 131,072 pixels in the other eight. So:

- anybody can rebuild the people, the props and the tiles from a fresh clone (BUILDING.md,
  "The art, from a fresh clone"; not the sword without its file by hand, nor the generated
  pieces, 7.8), and gets the same people to the eye;
- **the committed bytes are the reference machine's**, so a person's committed files are made
  there: `people --verify` on another machine reports differences that nobody made;
- `art.yml` holds the tiles and the props to their bytes, and the people to being made: how
  many of their files are the committed ones it says in a warning (7.6).

Not done, and what would close it: a comparison of people that forgives what a processor
does, as `gm-tools map same --light-drift` does for a map's light. Rejected: committing the
runner's files instead (the next runner may be another processor).

(The table is October's bare bodies as the pipeline first reproduced them. The dressed
bodies of BODIES.md 6.8 are this pipeline's own files: a second run, in an empty work
directory, on the reference machine the same evening, gave the same bytes for all 67
(`build.py people --verify`), and that is all that is proven of them.)

Three things had to be found for October's bytes to come out; the first two went with
the bare bodies, and are history:

- the **veteran** was cut a few minutes before the hair was given a share of the budget:
  the committed script could not make the committed veteran. His row says `hair_share = 0`;
- the **soldier**'s robe is the only overlay whose finger joints were folded (the first
  pipeline of 2026-10-13 folded everything; the rest were remade without), and his helms
  were cut against that folded body; `build.py` folds those and only those;
- the **shield**'s arguments had not been kept; they were found again from its bounds and
  normals (`props.toml`).

The image is a third party's and is pinned, not mirrored: if the registry drops it,
`GM_BLENDER=/path/to/blender` runs the official `blender-3.3.1-linux-x64` build instead,
whose bytes are not proven the same either.

### 7.5 The licences

`scripts/art/licenses.py` writes the Models section of `assets/content/LICENSES.md`
between its two `art:` markers: every source (name, licence, address, file, size, hash)
and every file under `models/` with the pack files it is made of and the scripts that made
it, read from the three tables. No row there is written by hand; a source another
pipeline adds to `sources.toml` is credited by running the script.

### 7.6 What checks it

- **Every pull request** (`ci.yml`, job `art`; python only, seconds): `scripts/art/build.py
  check`. The three tables parse and agree (a row's base, parts, regions and armour exist;
  a licence is one the project may ship; the triangle target is under `budgets.toml`'s
  ceiling), every model a row names is committed and **every committed model is a row's**
  (a `.glb` dropped into `models/` without a source fails), `avatars.toml` and
  `people.toml` name the same models with the same frames, the licences' section is what
  the tables give, and the Blender image is named by digest. `--self-test` breaks each in
  memory and proves the check fails, and runs `fetch-sources.sh` on a table and files of its
  own: a mirror that is gone or gives other bytes, an origin that does, a wrong file in the cache.
- **On demand** (`art.yml`, `gh workflow run art --ref BRANCH`; seven to eleven minutes): the
  tiles and the props rebuilt with `--verify`, where one differing byte fails; and every
  person made, where one that cannot be made fails and the number of files that are the
  committed bytes is a warning (7.4: another processor). `--skip-by-hand` leaves out, and says
  so in a warning on the run, what needs a source only a hand can put in the cache (7.2): the
  sword. It is not in every pull request (ten minutes and 900 MB of downloads for a
  change that touches no art) and not in the nightly gates (the tiles' three kits still come
  from itch.io's pages, which change without notice: a red night that is nobody's bug).
- **By hand, after a change to a step or to a person's row**, on the reference machine:
  `scripts/art/build.py people --verify`. Nothing else compares a person's bytes, and the pull
  request that changes one says where it was run and shows the table.

### 7.7 Decided and rejected (2026-12-23)

- One directory for every art pipeline, `scripts/art/`, one manifest and one fetch script
  (the scenery's and the clips' scripts are their own files beside these). The three
  drivers under `scripts/dev/` are gone; the Blender and numpy steps moved with their
  callers (`blender-quaternius-body.py` is `blender-body.py`, `blender-quaternius-hero.py`
  is `blender-soldier.py`).
- Rejected: keeping a `parts/` staging directory (it was the step nobody could repeat;
  the importer gives the same bytes reading each part in place, measured with and without
  the textures beside it); a mutable image tag; fetching inside the build without a hash;
  committing the sources (450 MB beside a bundle of megabytes; since 2026-12-25 six of them
  are assets of a release, 7.2); making the soldier by the bodies' script now (he would
  come out different, and the dressed bodies' package replaces him anyway).

### 7.8 Generated models: `scripts/art/gen3d/` (2026-12-24)

What the free kits do not have (plate, a venomer's staff that is not a toy, a market's
goods, a bell) is made by a generator: a concept picture painted by an image model, turned
into a mesh by an image-to-3D model on a GPU, and brought to the kit's standard in Blender.
It was tried as an experiment on the owner's PC (a GTX 1060 6 GB) with three pieces, one of
each kind, judged in the game's renderer beside kit pieces; 7.8.6 is what was found.

#### 7.8.1 The chain, and whose it is

| Step | Made by | Licence of the maker | What is committed |
|---|---|---|---|
| the concept picture | Google's `gemini-3.1-flash-image` through the Gemini API, from the style and the row's `motif` and `seed` of `scripts/art/gen3d/pieces.toml` (`concept.py`) | Gemini API Additional Terms (2026-03-23): "Google won't claim ownership over that content"; the key is a paid one | the words, the seed, and the picture cut out of its ground at 512 pixels (`concepts/<key>.png`) |
| the raw mesh | TripoSR (Stability AI and Tripo AI), commit `107cefdc`, weights `stabilityai/TripoSR` | MIT, code and weights | nothing: megabytes of a GPU's work, made again from the picture (`generate.sh`) |
| the finished model | `scripts/art/blender-gen3d.py` in the pipelines' Blender (`finish.py`) | ours | the model, where its kind's pipeline reads it |

The models are this project's (CC-BY-SA 4.0 with the content), as the icons are (8).

**Chosen by licence first.** Only a generator whose code and weights both allow commercial
use of what it makes, without a condition this project cannot meet, was a candidate. Read
on 2026-12-24 from each repository's licence file and model card:

| Generator | Code / weights | Stated GPU memory | |
|---|---|---|---|
| TripoSR | MIT / MIT | about 6 GB | **chosen**; measured here: 3,050 MiB |
| TripoSG | MIT / MIT | 8 GB or more | geometry only (no colour); not tried |
| Shap-E | MIT / MIT | not stated | older and blobbier; not tried |
| InstantMesh | Apache-2.0 / Apache-2.0, but it needs Zero123++, whose weights are CC-BY-NC 4.0 | 16 GB and more reported | out: non-commercial weights |
| Stable Fast 3D, SPAR3D | Stability AI Community License | 6 to 10 GB | out: free only under a revenue of one million dollars |
| Hunyuan3D 2, 2mini, 2.1 | Tencent Hunyuan 3D Community License | 6 GB and more | out: "does not apply in the European Union, United Kingdom and South Korea" |
| TRELLIS, TRELLIS.2 | MIT / MIT, but their export goes through `nvdiffrast` and `diffoctreerast`, both non-commercial | 16 and 24 GB | out twice; *2027-01-02: TRELLIS.2 is in, without its export (7.10.1)* |

Two of TripoSR's own dependencies are left out on purpose: `rembg` (its default model since
August 2026 is BRIA's, which is not free for commercial use: `concept.py` cuts the picture
out of its plain ground itself, by a flood from the edge) and `torchmcubes` (MPL-2.0, built
with a compiler: PyMCubes, BSD, does its one function). `pc/shim/` stands in for both, so
the generator's source is used as it is published.

#### 7.8.2 The table: `pieces.toml`

One `[[piece]]` a model; the header of the file is the reference. `key`; `kind`: `plate`
(a flat-coloured `.obj` for a `plate` marker of `people.toml`), `prop` (held in a hand) or
`scenery` (stands in a map); `motif` and `seed` (the picture); `triangles`, `colours`,
`height` (metres), `smooth`; and what a kind needs: a prop's `grip`, `hold` and `girth`, a
plate's `pair`, a scenery piece's `tilt`; `turn`, `vivid`, `light`, `votes`, `back`,
`holes` where the defaults do not do.

#### 7.8.3 The commands

```sh
scripts/art/gen3d/setup.sh user@host        # once: the generator on a machine with an NVIDIA GPU
scripts/art/gen3d/concept.py KEY            # the picture (a Google AI Studio key)
GM_GEN3D_HOST=user@host GM_ART_WORK=DIR scripts/art/gen3d/generate.sh KEY ...
GM_ART_WORK=DIR scripts/art/gen3d/finish.py KEY ...
```

`setup.sh` puts everything under `~/gm-ai` of that machine and nothing anywhere else: a
standalone `uv`, a Python 3.11 of its own (the system's may be too new for the wheels),
torch 2.4.1 for CUDA 12.1 (the last line of builds that still knows a Pascal card),
TripoSR at its pinned commit, its weights (1.68 GB, with the first run), the caches.
8.0 GB in all. No sudo, no system package, no service, no line in a shell profile, nothing
that listens; `rm -r ~/gm-ai` removes it.

`generate.sh` copies the pictures there and runs `pc/gen.py` under `pc/gpu-job.sh`, which
waits while the card is more than 40 % busy or has less than 4 GB free (the machine is
somebody's desktop: his use comes first), takes the one lock the campaign's jobs on that
card share (`flock`), and runs at the lowest priority. The raw meshes come back to
`$GM_ART_WORK/raw/`.

`finish.py` runs `blender-gen3d.py` (through `blender.sh`) and files the results: a
plate's `.obj` and `.mtl` in `scripts/art/gen3d/made/`, a prop's `.glb` in
`models/props/`, a scenery piece's in `assets/scenery/src/`; and for a person to judge,
`<key>_look_front.png` and `_back.png` in the work directory: the raw mesh, its flattened
paint and the finished model side by side.

#### 7.8.4 From a raw mesh to the kit's standard

A raw mesh is 25 to 235 thousand triangles of marching cubes with a colour at every
vertex: lit as the picture was, with crumbs floating beside it, its unseen side guessed
(and guessed dark), and standing as it was pictured. `blender-gen3d.py`:

1. reads the `.ply` itself and turns it to Blender's axes; drops every island under a
   fiftieth of the faces;
2. **flattens the colours**: a palette of the row's `colours` by k-means in Oklab from a
   fixed start, lightness counting a fifth (`light`), so that the lit and the shaded side
   of one paint are one colour; a cell's colour is its members' between the median and the
   upper quartile of lightness, with its chroma times `vivid`; every vertex takes its
   nearest, then twelve times the majority of its neighbours', so that a colour is an area
   with an edge;
3. **paints the unseen side** (`back`): a vertex facing away from the picture's viewer
   keeps its area if it has a colour of its own and is painted plainly; a grey one, which
   only its lightness could place, takes the area of the seen vertex at its mirror image
   that faces as its mirror image does;
4. **stands a scenery piece level**: the generator takes every picture as seen from
   straight in front, so a thing pictured from above (a crate must show what is in it)
   comes out tipped 17 to 38 degrees towards the viewer; it is turned back by the angle
   that stands it on the most of itself, or by the row's `tilt` (a basket's round foot and
   a hanging bell fool the search);
5. makes the low mesh: four rounds of relaxing (the cubes' steps), a collapse to the row's
   `triangles`; scaled to `height`; a prop's origin at `grip` of its length, taken in
   across by `girth` (a generator fattens a shaft) and leaned by `hold` (an ability's prop
   has no `fit`); a plate mirrored to a pair `pair` metres apart;
6. **a prop or a scenery piece**: unwraps the low mesh (smart projection, 256 texels) and
   paints the atlas texel by texel from the nearest point of the raw mesh: its area's flat
   colour, six tenths of the soft gradient its own colour had (smoothed over the surface
   and held to a narrow band: what a painter leaves, without the picture's highlights),
   and the raw mesh's ambient occlusion (Cycles, baked to its vertices): the weave of a
   basket and the gaps between loaves, which 1,400 triangles do not model, are painted in,
   as they are in a hand-painted kit. The `.glb` is written by the scenery pipeline's own
   writer (its container, its PNG);
   **a plate**: every low face takes the colour most of the raw mesh under it has, and the
   `.obj` has a material a colour: what a `plate` marker reads (7.3), so that it lands in
   the person's palette cells like the knight pack's.

Nothing in it reads a clock or a random source.

#### 7.8.5 Where a kind enters its pipeline

- **A plate**: `people.toml`'s `[dir]` has `gen3d = "ours:scripts/art/gen3d/made"` (a
  directory of this repository, no source's) and a `[marker.*]` of `kind = "plate"` names
  `gen3d/<key>.obj`; `build.py people` then makes the person as ever, and its bytes are
  reproduced from the committed `.obj`.
- **A prop**: a row of `props.toml` with `made = "gen3d"`. `build.py props` does not remake
  it (the raw mesh is not in the repository) and says so; `build.py check` holds it to a
  row of `pieces.toml`.
- **A scenery piece**: a row of `scenery.toml` whose `source` is `gen:<key>`, of the kit
  `gen` whose source is `ours:scripts/art/gen3d`; its licence is the content's.
  `scenery.py` has no recipe for it and leaves it alone; `gm-tools art build` ingests it
  and `art check` proves it like any other.

**The same bytes?** The same picture gave the same raw mesh on the owner's PC every time
it was asked (the pauldron three times, the bread basket twice: one SHA-256 each). That
another GPU gives it is not proven and not expected. So a generated model is committed as
made, like a given picture, and is remade only where it was made.

#### 7.8.6 What was found

Judged on 1920x1080 captures of the offline client (the town's sun, the dungeon's
chamber, a court with the kit's stalls; near, and at about twenty metres), each piece
beside the kit piece of its kind; the pictures are under the campaign's `shots/chai/`. One
pair of eyes (the builder's); no second review was made.

| Piece | Kind | Triangles | Bytes (BC1 / ETC2) | Verdict |
|---|---|---|---|---|
| `pauldron` | plate, a pair on the chest bone | 788 the pair | in the person: the Ironclad 206,948 / 187,505 (209,149 / 190,030 with the knight pack's plates) | **holds**: three stepped lames read as plate at twenty metres and close; beside the kit's flat wedges it is the better silhouette. Worn by the Ironclad, the shield-bearer (darkened) and the Warden (half as wide again) |
| `thorn_staff` | prop | 886 | 42,483 / 41,209 (17,612 / 17,635 the one it replaces) | **holds**: gnarled wood and a crystal in three claws beside the kit's staff; its paint is softer than the kit's flat colours |
| `maul` | prop | 886 | 44,808 / 42,542 (28,030 / 25,877) | **holds**: a block of dark iron on a wrapped haft; it had to be taken in to 0.62 across (as generated the head hid the Warden's face) |
| `bread_basket` | scenery, detail | 1,378 | 59,877 / 61,109 | **holds from the front**, on a kit stall's counter and beside a kit barrel |
| `fish_crate`, `cloth_bolts`, `pots`, `cheese` | scenery, detail | 1,378, 1,182, 1,378, 984 | 54,829 / 54,870, 55,910 / 55,204, 57,839 / 57,008, 49,981 / 49,013 | **hold from the front**, the same |
| `bell` | scenery | 1,180 | 52,568 / 53,226 | holds standing in the court; **not judged hung in the tower** |
| `breastplate` | plate | 590 | not shipped | **failed**: bound whole to the chest it stands off the coat like a paunch, the coat's straps come through at the collar, and nothing rigid can bend with a spine. Armour that wraps a body is not this method's |

What it is good for: **rigid things seen from one side or held in a hand**: goods, a
bell, weapons, a plate that sits on a body rather than round it. What it is not good for:
**anything that must fit a body** (a cuirass, greaves, a robe: those need a mesh cut on the
body's own skin, as the outfit pack's are), anything thin (a generator fattens a shaft and
would close a cage or a chain), and anything seen from behind: **the back of every piece
is a guess** (the mirror rule paints it plausibly, not rightly: the far side of the pots
carries a patch of its neighbour's glaze), so a good stands with its front to the buyer
and its back to a seller or a wall. Closer than about two metres the paint is blotchy
where the kit's is drawn, and the silhouettes are lumpier than the kit's planes.

Measured on the GTX 1060 (2026-12-24, the owner at his desktop with 0.7 to 1.6 GB of the
card in use): a piece is 2.2 to 3.0 s of the model and 4.3 to 6.4 s of marching cubes at
256; loading the model 14 to 22 s (164 s the first time, with the download); eight pieces
in one run 78 s on the clock with the copying. Peak 2,379 MiB allocated, 3,050 MiB
reserved, in 32-bit floats: it fits beside a desktop. A concept picture is 11 to 22 s.
The Blender step is 30 to 60 s a piece on the loaded build machine.

The cost in the shares of `[art]`: the five goods are `detail` and no phone fetches them
(the budget's gate now knows the tier: it charged a phone for every model before, and
would have failed the phone's world share by 42,979 bytes); the bell adds 53,226 bytes to
a phone's world (5,871,947 of 6,291,456 with it). The two weapons add 40,239 bytes to a
phone's characters (5,007,045 of 5,242,880) and 41,649 to a desktop's; the three people
are 6,607 bytes lighter as a phone fetches them (6,055 on a desktop) than with the knight
pack's plates.

Decided and rejected. Taken: TripoSR's vertex colours as the only source of colour (no
texture bake of its own, no second model). Rejected: the generator's colours as they come
(a photograph's shading and a black back); per-face flat colours for props and scenery (a
checked cloth cannot be faces); a ray from the low mesh to the raw one (thin parts miss:
the nearest point never does); painting the back by the first thing the viewer saw along
the same line (a crate's far wall came out as fish); levelling by the least height (it
lays an amphora down).

### 7.9 The library of generated pieces: `assets/gen3d/library/` (2026-12-24, GEN-2)

The owner saw what 7.8 made of nine pictures and asked for it in volume: chests, weapons,
goods, furniture, what a forest town needs. The library is 452 pieces in
22 families, made unattended on his GTX 1060 in a night and a morning. **Nothing of it is in
the game**: no content table, no map, no budget names a piece of it. It is a shelf to choose
from, and the page it is judged on is built by `looks.py page`.

The recipe is not 7.8's any more. Its three weak points were the shapes (lumpy, tipped, a
guessed back), the paint (blotchy, taken from the shape generator) and the price of a
picture; each has another answer now, and 7.8 stays as the record of what the Ironclad's
plates and the two weapons were made with.

#### 7.9.1 The chain, and whose it is

| Step | Made by | Licence, as read on 2026-12-24 |
|---|---|---|
| the picture | **FLUX.2 [klein] 4B** (Black Forest Labs, `black-forest-labs/FLUX.2-klein-4B`, in unsloth's 6-bit GGUF) with its text encoder **Qwen3-4B** (Alibaba, `Qwen/Qwen3-4B-GGUF`, 6-bit), run by **stable-diffusion.cpp** (leejet, release `master-1300-43c763e`, the prebuilt Vulkan binary) | the model card: "Open weights available for commercial use under the Apache 2.0 license"; Qwen3-4B: Apache-2.0; the runner: MIT |
| the shape | **TripoSG** (VAST-AI-Research, commit `a2fce335`, weights `VAST-AI/TripoSG`), with DINOv2-large as its eye | the readme: "TripoSG Code & Model Weights: Released under the MIT License (including the released checkpoints ...)"; DINOv2: Apache-2.0 |
| the finished piece | `scripts/art/gen3d/pc/model.py`: ours, on numpy, scipy, Pillow, fast_simplification (MIT), xatlas (MIT), trimesh (MIT), Embree (Apache-2.0) | ours |

**Kept out, though they lie in the same repositories**: TripoSG's `flashvdm` decoder (Tencent's
community licence, which "excludes the European Union, United Kingdom, and South Korea", and
`diso`, CC BY-NC 4.0) and its demo's background remover (BRIA's RMBG-1.4, non-commercial).
Neither is installed nor called. FLUX.3 Image Klein, the painter's successor, is under a
licence with a revenue cap: not used. The pieces are this project's (CC-BY-SA 4.0 with the
content).

**The painter, against the yardstick.** The same ten pieces were painted by klein and by
Gemini (`gemini-3.1-flash-image`, 7.8's). Gemini's are more painterly; klein's have cleaner
outlines, flatter colours and fewer liberties, which is what a shape is made from and what the
kits look like. klein is used for everything: 26 to 32 s a picture on the 1060 and nothing to
pay, against 9 to 14 s and $0.067. Gemini cost this package $0.68 in all (ten pictures: 2,210
tokens in, 11,200 of image, 3,106 of text).

#### 7.9.2 What each step does

1. **The picture** (`paint.py`): the row's `motif` in one style sentence, 512 pixels, four
   steps, one seed. A **variant** (`of` and `change`) is the base's picture repainted by the
   same model in its editing mode ("the same chest of iron"): outline and camera stay.
2. **The cut** (`cut.py`): the ground is a plane fitted to the picture's border, so a slow
   gradient is still ground; what the border reaches is cut away, and enclosed ground (the eye
   of a key) too. A variant is cut to its base's outline.
3. **The shape** (`shape.py`): 20 steps, 1,024 tokens, guidance 7. TripoSG's authors ask for
   8 GB; it runs in **3.0 GB** here because the eye, the transformer and the decoder take turns
   on the card, and because the decoder is asked only round the surface (a 65-cube whole, then
   129 and 257 where a surface is near: 2 to 2.5 million points in the place of 17). What
   comes out is closed, crisp, upright, with its front to the front and a back that is right:
   7.8's `tilt`, `level` and `turn` have no use here.
4. **The finish** (`model.py`): crumbs off, Taubin smoothing, quadric decimation to what the
   piece's size allows (7.9.5), one atlas (xatlas). Then the paint, **which no generator makes**: the camera
   the picture was painted from is found (`find_eye`: 200 views tried, the best four climbed;
   the outlines' overlap plus how the shape's creases lie on the picture's edges), and the
   picture itself is laid on the shape through it. Its light is taken out first (within one
   paint, what of the lightness goes with the way the surface faces). What the picture did not
   see is painted by the shape's own sameness: an unseen point is turned and mirrored (left for
   right, front for back, quarters and twelfths of a turn for a round thing) and takes the paint
   where it lands on a surface that lies and faces as its own; the neighbours have a say, so a
   side is of one piece. What no turn explains takes the paint round it. Ambient occlusion last.
   The atlas is written in 256 colours: BC1 keeps no more, and the file is half as large.

Tried and dropped: **painting a clay model with the painter's editing mode** (four grey views
on one sheet, the picture as the second reference). It keeps the outlines (0.98 overlap) but
its colours wander from view to view (gold planks on one side of the chest, grey on the next),
and a sheet costs 227 s against nothing.

#### 7.9.3 The tables

`assets/gen3d/library/<family>/pieces.toml`: a `[family]` with what its pieces share, and a
`[[piece]]` each: `key`; `motif` and `height` (metres), or `of` and `change`; and where the
family's word does not do: `pose` (how the picture shows it), `kind` (`scenery` stands in a
map, `prop` is held: grip at the origin, length along +Z, the fist at `grip` of its length),
`triangles` and `texture` (where 7.9.5's class does not do), `seed`, `shape_seed`, `flat` (a blade, a sign: seen from its face), `back` (what
the unseen back is: a colour, or `"side"`: as at its sides), `girth`, `unlit`, `vivid`, `ao`,
`smooth`, `beside` (the kit's piece it is pictured with), `shaft`, `neck` and `head` (a staff or
a spear, which TripoSG breaks when it is as thin as it should be: it is pictured and shaped
stout, and the finish draws it out to a shaft of that radius below its neck), and **`grade`** with its `note`: the
builder's judgement, `holds`, `weak` or `failed`. Only what holds or is weak has its files
beside the table: `<key>.glb` and a small `<key>.jpg` of its picture. `sources.json` has the
SHA-256 of every picture and raw mesh; they stay outside the repository.
`scripts/art/build.py check` (CI's art lane) holds the files to the rows and the whole to
40 MB.

#### 7.9.4 The commands

```sh
scripts/art/gen3d/setup.sh user@host && scripts/art/gen3d/setup-library.sh user@host    # once
export GM_GEN3D_HOST=user@host GM_ART_LIBRARY=DIR
scripts/art/gen3d/library.py check                 # the tables
scripts/art/gen3d/library.py start [KEY...]        # the queue there; a running one takes the new plan
scripts/art/gen3d/library.py tend                  # all night: starts it again whenever it can, pulls
scripts/art/gen3d/library.py status | stop | pull
gm-tools map build court.map --out ...             # any sunlit map to look at things in
export GM_CLIENT=.../gm-client GM_TOOLS=.../gm-tools GM_LOOK_MAP=.../court.bsp
scripts/art/gen3d/looks.py shoot                   # pictures from the game's renderer
scripts/art/gen3d/looks.py sheet OUT.jpg KEY...    # to grade by
scripts/art/gen3d/looks.py page DIR                # the catalogue
scripts/art/gen3d/looks.py file                    # what the grades keep, into the repository
```

**The queue** (`pc/run.py`) remembers nothing but files: beside each result lies a stamp of
what it was made from, so it goes on where it stopped and makes again what a changed row
changes. Every job on the card goes through `gpu-job.sh`, which waits for the card, holds the
campaign's lock, and since this package also **watches**: when a program that is not the job's
puts the card to work (a quarter of it, three looks running) or takes a gigabyte of it, the
job is stopped and asked for again later. The machine is its owner's.

**The fitting room**: `gm-client --headless --pieces FILE` (`pieces.rs`) stands loose `.gmm`
files in a map, or puts one in a body's hand, and writes a picture a line of the file, all in
one run: four pictures a piece, half a second a piece on the build machine's iGPU. `gm-tools
gen3d ingest` makes the `.gmm` files without a row in any table.

#### 7.9.5 What a piece may cost

The first hundred pieces had their triangles by family: a potion of 22 cm had 899, a coin 700,
a shield of a metre 697. The owner asked whether a thousand was not excessive for a small
potion, and it was. What a piece may cost goes by **its longest side and how it is seen**,
never nearer than two metres; a weapon is seen in a hand (`CLASSES` in `model.py`):

| Class | Longest side | Steps of triangles | Atlas | Outline to keep |
|---|---|---|---|---|
| tiny | to 0.35 m | 150, 200, 250, 300 | 128² | 0.955 |
| hand | to 0.60 m, and every weapon | 300, 400, 500, 600 | 128² (shields and signs 256²) | 0.97 |
| furniture | to 1.40 m | 400, 500, 650, 800 | 256² | 0.98 |
| large | above | 1,000, 1,250, 1,500 | 256² | 0.98 |

The first step is taken that keeps the outline: from eight sides, the share both the cut and
the full shape cover of what either covers, the worst side. That test is a second of rays, and
on the sixteen pieces it was set by it says what the game's renderer says to within 0.025.

**How the numbers were found**: four pieces a class cut in five steps, each in two or three
atlas sides, 153 models, pictured by the game from two metres and laid side by side.

- **A potion, a pie, a key, a book are the same thing at 200 as at 900** (a potion of 22 cm is
  2,500 pixels of a 1080p screen, a key 500). At 120 the potion's flask is a polygon (outline
  0.91) and the pie's rim a zigzag.
- **What breaks first is what is thin**: a lantern keeps its ring at 500, has a bent one at 300
  (0.955) and none at 120; a sword of iron is itself at 300 and has steps in its edge at 200.
  An axe and a shield would do with 200.
- **A chest's round lid turns to flats at 300** and passes at 500; a barrel would pass at 300.
- **The lumpy floor of the large ones is at 700**, though their outlines still pass there: a
  statue's hands melt into the bowl they hold and her elbow turns square. The cart's wheels want
  1,500, the shrine and the well 1,000.
- **The atlas**: 64² is blurred on everything (a book's corners are gone). 128² cannot be told
  from 256² on the tiny ones, a weapon or a stump; a chest's lock and a shield's lion smear in
  it. 512², which thirty large pieces had, cannot be told from 256² at two metres.
- **The bytes are mostly the atlas's**: 256² is about 28 KB of a file of 40, 128² about 7 of 14.

A first-person view stands nearer than two metres to the weapon in one's own hand. Nothing of
the library is a view model; one that becomes one takes its own `triangles` and `texture`.

#### 7.9.6 What was found

398 of the 452 hold, 51 are weak, 3 failed. 372 have a shape of their own, 80 are repaints of one
(`of`). A finished piece has 489 triangles on the average (the middle one 400) and 49 KB with its
small picture; the whole is 22.1 MB in the repository.

| Family | Pieces | Hold | Weak | Failed | Triangles | KB in git | Shape, s | Finish, s |
|---|---|---|---|---|---|---|---|---|
| axes | 13 | 13 |  |  | 300–599 | 32 | 51 | 9 |
| books and scrolls | 16 | 12 | 4 |  | 148–400 | 22 | 62 | 17 |
| chests and coffers | 19 | 19 |  |  | 150–650 | 50 | 69 | 22 |
| barrels, crates, sacks, baskets | 28 | 26 | 2 |  | 298–792 | 54 | 67 | 24 |
| daggers and knives | 13 | 12 | 1 |  | 200–600 | 28 | 51 | 8 |
| food and drink | 29 | 23 | 6 |  | 147–799 | 26 | 62 | 17 |
| forest | 33 | 27 | 6 |  | 398–1000 | 66 | 62 | 23 |
| furniture | 28 | 25 | 3 |  | 297–1000 | 67 | 60 | 21 |
| wells, carts, camps and yards | 26 | 19 | 7 |  | 399–1500 | 76 | 64 | 23 |
| hammers and maces | 14 | 13 | 1 |  | 300–400 | 30 | 53 | 9 |
| lanterns, braziers, candles | 18 | 18 |  |  | 197–1496 | 53 | 60 | 20 |
| the smith's materials | 24 | 22 | 2 |  | 143–648 | 23 | 64 | 18 |
| spears and polearms | 10 | 9 |  | 1 | 300–572 | 29 | 50 | 6 |
| potions, bottles and kits | 18 | 15 | 3 |  | 147–799 | 25 | 62 | 16 |
| bows, crossbows and guns | 16 | 13 | 1 | 2 | 198–999 | 44 | 55 | 14 |
| shields | 18 | 14 | 4 |  | 292–399 | 38 | 56 | 17 |
| shrines, altars and statues | 26 | 25 | 1 |  | 400–1445 | 77 | 61 | 24 |
| signs and banners | 16 | 15 | 1 |  | 396–1000 | 66 | 55 | 17 |
| staves and wands | 21 | 20 | 1 |  | 299–600 | 36 | 51 | 10 |
| swords | 19 | 19 |  |  | 300–597 | 27 | 51 | 8 |
| tools and keys | 23 | 19 | 4 |  | 149–1000 | 39 | 57 | 15 |
| coins, gems and trophies | 24 | 20 | 4 |  | 150–1248 | 36 | 61 | 19 |

`holds` means: at two metres in the game's renderer it is the thing its row names, from the
front and from behind. `weak` pieces are in the repository with what is wrong with them; what
`failed` has its row and its reason and no files.

- **What the chain does well**: anything stout and closed. Chests, barrels, furniture, stones,
  food, shields, swords, hammers, statues, signs come out right, most the first time, with a back.
- **What it cannot do: thin things.** The shape model works in a cube that the whole thing must
  fit; what is a fiftieth of the length across is a stub or a row of crumbs. Staves and spears
  are got round it (`shaft`: pictured stout, drawn out after); a pitchfork's tines, a crossbow
  and a bow's string are not. A tent's canvas is thin as well: it was torn until the surface was
  taken at level 1 of the model's field (`--level` in `shape.py`), which also mended hafts.
- **Heaps of small things run together** at what they may cost: grapes, scrolls in a pile, a
  rack of bottles, shot and its horn. One of the thing, or a heap painted on a sack, holds.
- **The word is not always the thing**: the painter's sickle was a trowel, its first finger ring
  a bolt, its bandages a cake. A look at the picture before the shape costs nothing: the
  picture is the cheap half (36 s against 60).
- **Bright on the ground's grey is lost**: polished steel and white were cut out with the ground
  until the rows said silver-grey and the cut learnt that a window has an edge all round it.
- **Backs are the painter's weak half**: the turn that explains a side is a guess. A chest and a
  barrel get theirs from their own sides, a board one colour (`back`); a thing with a different
  back (a throne, a pile of logs) is smeared from behind.
- **The time**: a picture 36 s, a repaint 50 to 60, a shape 45.6 s and 13 to carve, on the
  GTX 1060; a finish 15 s of one processor core. A shape is dreamt with 3.0 GB of its memory.

#### 7.9.7 Two proposals: icons from the models, and pictures

**An item's icon drawn from its own model** (`icons.py`): the glb, no GPU, a second or two each,
in the icon sheets' manner (section 8): lit from the upper left, a dark outline with a bright
edge, a long thing from the lower left to the upper right. Beside ten painted icons at 128, 76
and 38 pixels they are plainer (no sweep, no glow) and they are the thing itself: what is in the
bag is what is in the hand. The proposal is to draw the **items** so (weapons, shields, potions,
materials) once the game's items wear models of their own, and to keep the painted ones for
**abilities**, where the sweep says what the thing does. Nothing is wired.

**Ten pictures for their own sake** (`pictures.toml`, painted by the same queue): seven medallions
for the stages on the map, an item, two for a loading screen, in the skin's style (section 8's
prompts, without its Gemini references). They lie in the library's store, not in the repository.

#### 7.9.8 What a 6 GB card can do, and what a 24 GB one would change (2026-12-25)

**The GTX 1060 does everything in this chapter.** Its memory was a matter of taking turns (3.0 GB
at most for the shape, the painter in 6 bits), not of doing less; what it lacks is time. At
1:40 a piece these took a night and a morning, and that is too slow to try three pictures and
three shapes of each thing and keep the best, which is what most of the `weak` ones want.

**A 24 GB card (an RTX 3090)**, in the order of what it is sure to give:

1. *Speed*, with the same programs. Not measured; the card has about eight times the arithmetic
   and none of the 1060's slowness in 16-bit attention, so a guess is ten to twenty seconds a
   piece, and the finish, which is the processor's, becomes the slow half.
2. *The painter whole* and not in 6 bits (its card says 13 GB), larger pictures, and room to
   teach it a style from our own pictures. Neither was tried.
3. *A larger shape model.* TRELLIS.2 (Microsoft, MIT, "at least 24GB") makes the paint of every
   side with the shape and says it handles open and thin surfaces: our two weak halves, the backs
   and the thin things. Not tried either, and there is a catch: as it is shipped it bakes its
   textures with nvdiffrast (and nvdiffrec), whose licence allows "research or evaluation purposes
   only and not ... any direct or indirect monetary gain". Its shapes would have to go through our
   own finish, or that step be written anew, before a piece of it may be in the game.

**What it would not change.** A piece at two metres is 150 to 1,500 triangles and 128 to 256
pixels: most of what a better model adds is cut away again, and what holds today holds already.
Nothing here makes a body that moves: a character needs limbs that bend, a skeleton and our
proportions, and no card gives those (since 2027-01-02 a humanoid does move, and TRELLIS.2 was
tried: 7.10). And somebody has to look: one picture in twenty was not the
thing its words asked for.

### 7.10 Generated creatures: bodies that move (2027-01-02)

**What it is.** A humanoid no kit has, from its words to a body that plays every clip of the game:
`scripts/art/gen3d/creature.sh KEY` for a row of `assets/gen3d/creatures/creatures.toml`. The
director: "do a few test creatures as proof of concept, that it can be done and used in game".
The first are an ogre (colossus), a skeleton (striker) and a goblin (infiltrator); a ghoul (striker)
was then made by the one command, from his words to the game, with no number of his set by hand.

#### 7.10.1 The chain, and whose it is (each licence read on the maker's own page that day)

| Step | Made by | Licence |
|---|---|---|
| the picture (`pod/paint.py`) | FLUX.2 [klein] 4B, whole and not in 6 bits, four steps, 1024 pixels | Apache-2.0, weights and code |
| the shape and its colours (`pod/sculpt.py`) | **TRELLIS.2-4B** (Microsoft, commit `75fbf018`), with CuMesh, FlexGEMM and o-voxel | MIT, weights and code |
| its eye | DINOv3 ViT-L (Meta), from timm's copy, which carries the licence | DINOv3 License: royalty-free; no bar on commercial use, one on military use; whoever passes the weights or something that holds them on passes the licence on. Nothing of it is in a shape |
| the hands | of a body of ours (the brute's, the hunter's, the whelp's) | CC0, Quaternius |
| the finish (`creature.py`) | ours, on numpy, scipy, Pillow, fast_simplification, xatlas, Embree | ours |

**7.8.1's "out twice" for TRELLIS.2 is corrected**: nvdiffrast and nvdiffrec are still NVIDIA's
"research or evaluation purposes only", and its own `.glb` export and its viewers need them, but
the model does not. `pod/setup.sh` installs neither (a stand-in refuses whoever asks for them),
`sculpt.py` reads the colours straight from the model's voxels, and `creature.py` bakes them. Its
repository's background remover (BRIA's RMBG-2.0, non-commercial) is not loaded either: the
pictures come cut (`pc/cut.py`). The memory: "at least 24GB" is its readme's; with its models taking
turns (its own `low_vram`) the card held 5.7 GB at the most.

#### 7.10.2 What each step does, and why so

1. **The figure** (`figure.py`): a body of ours in its T-pose, warped into the row's proportions
   (`build`: trunk, limbs, legs, arms, head, belly), drawn grey from the front. The painter is given it
   as "image 1". *Why:* told in words alone to hold the arms out, it let them hang in five
   pictures of six, and gave men's proportions when the grey figure was a man's. And the figure's own
   joints are known, so they are the first word on where the creature's are.
2. **The solid** (`filled`): the shape as voxels, 1/420 of its height. TRELLIS.2's surface is no body:
   its faces look either way at random, walls lie within walls, and it is open where nobody looks
   (under a loincloth). Inside is what an odd number of walls lies before, by the word of two axes
   of three. *Tried and dropped:* a flood from outside (it runs in at the first open rim); the
   normals' word (Poisson's equation: they have none).
3. **The joints** (`joints_of`): the figure's, drawn to this shape's arm line and crown; each limb's
   middle from its slices; the wrist where the arm falls off to the hand. `KEY/joints.png` shows
   them. A row may overrule any (`joints`).
4. **The hands**: the generator's are cut off at the wrist and a body of the game's put on, as long
   as its own were. *Why:* the game closes five jointed fingers round every haft, measured on
   the mesh (MODELS.md 9.2), and a painter's fingers are four, or six, or one lump.
5. **The weights** (`heat`): what Blender calls automatic weights (Baran and Popovic 2007), solved in
   scipy. *Why not in Blender, as the brief had it:* its solver refuses a mesh in which a part sees no
   bone, and the whole finish is now one program without Docker.
6. **The pose and the size**: the limbs turned straight into the T-pose, the head's joint set at the
   frame's (`tall` down to 0.92 of it: MODELS.md 4's 8%), the depth pressed where the side view is over
   the envelope (`deep`: the ogre's belly, 0.93).
7. **The atlas**: every texel takes what one who looks at that place would see of the raw shape
   (`outermost`), darkened where little sky reaches; the head has 1.7 times its share.

#### 7.10.3 What the first four are

| Creature | Triangles (9,000 at most; the cast 6,600) | `.gmm`, BC1 / ETC2 | Envelope, front / side (50 to 150%) | On the card |
|---|---|---|---|---|
| ogre | 7,999 (1,072 the hands) | 260,440 / 248,249 | 123 / 143% | 29 s the shape |
| skeleton | 7,999 (1,538) | 265,515 / 268,802 | 74 / 78% | 17 s |
| goblin | 7,999 (1,152) | 260,713 / 250,555 | 108 / 131% | 18 s |
| ghoul | 7,999 (1,570) | 288,770 / 289,001 | 85 / 96% | 130 s (the first after a start builds the card's kernels) |

A picture takes 4 s, the finish 45 to 100 s of this machine, no card. One 512 atlas, as the cast's: at
1,024 a face at 1.5 m looked the same and the file was twice as large, which put the phone's characters
over their budget (three of them: 6,654,056 of 6,291,456 bytes; the four at 512: 6,160,320). **Money**: $0.55 for the first session (31 minutes of
an RTX 6000 Ada at $1.09 an hour: the setting up, 34 pictures, 16 shapes), $0.14 for the ghoul by the one
command (9 and a half minutes of an RTX 4090 at $0.89, nearly all of it the setting up).

**What the rig did to them** (judged on 1920 x 1080 pictures of the game's renderer, standing, walking,
striking, and fighting a player in a zone; one pair of eyes): shoulders, elbows, hips and knees bend as
the kits' bodies do, in every clip looked at, and a haft lies in the hand. **What is wrong**:

- *Every weapon but their own.* The game holds every body to every weapon (LOOK.md 6.3: none through a
  head or a trunk). Given all of them, these four had 86 faults of carrying, nearly all the ogre's (his
  belly, his low head) and the goblin's (his big head). A creature holds what its row gives it, so that
  alone is asked of it now: four tests leave the generated out and
  `a_generated_creature_carries_its_own_weapon` holds each to its own. One fault is left: the maul's
  haft goes through the ogre's head at two of his paces.
- *The ogre*: a thigh comes through the loincloth when he strides, and a hole in it shows at the back,
  under the belt; the brute's fingers, made 1.45 times as thick, are still thin on him; his belly is
  pressed by 7% for the envelope, which was written for players' silhouettes.
- *The goblin* is 1.66 m with his ears: no smaller one can be made. A head's joint may be 8% under its
  frame's and the pack gives a `scale` to a boss alone. A true small creature wants that rule widened
  (the director's call, 3.2).
- *The skeleton's* hands are a man's in the colour of bone; his teeth are a blur.
- *The ghoul's* few strands of hair became two little horns: no word that means a thin thing.
- *All*: the faces are soft nearer than about 1.5 m; they walk as the men do, for they play the men's
  clips; 19 to 58% of the skin sees no bone and has its weights from its neighbours (nothing of it was
  seen, and it is the first place to look when a part does not follow).

#### 7.10.4 What is not a humanoid

A wolf and a spider were painted and sculpted in the same run (38 and 29 seconds): the shape is not
what is missing. What is: the rig has one skeleton of 54 bones and every clip, the animator's
stances, the hull, the eye's height and the hand that holds a weapon are a person's. A beast needs a
skeleton of its own in `gm-model` (the wire names none: a creature's look is its model), some ten clips
(stand, walk, run, bite, be hit, fall), an animator that plays them by the same states, and a hull that
is long and low. A licence-clean start for the clips is there: Quaternius' *Ultimate Animated Animals*
(twelve four-legged animals with more than twelve clips each; its maker's page says CC0), whose skeleton
a generated skin could be bound to as these are to ours; which animals they are was not looked up, and
no such source was looked for for a spider. Not built, not priced.

#### 7.10.5 To see them

They are rows of `creatures.toml` and stand on no map. `scripts/dev/creature-yard.sh up`, then `client`:
the dungeon in a scratch copy whose posts are theirs (the ogre at the gate), in a zone of one's own.
For another machine of the network: `up --host` with this one's address, then `push USER@PC`, which
lays a client with that yard's map and certificate in its `~/Downloads/gamengine-creatures/`.
`crates/gm-ai/tests/generated.rs`: each comes for a soldier and strikes him. Their numbers are set by
eye and balanced against nobody.

## 8. Pictures: icons and the skin

Same indifference: a PNG is a PNG. The baked icons (5.3) are the floor for items and
creatures; the skin is LOOK.md 2.5's, drawn by script. Abilities and statuses have no model
to bake from: since 2026-12-24 they have **painted pictures, in sheets of their own**.

### 8.1 What has a picture (2026-12-24)

What a newcomer meets in the first hour, counted from the tables (`abilities.toml`,
`bodies.toml`, `journey.toml`): **71 abilities** (the eight bodies' own skills; 27 attacks:
the starter weapons' blows, the staff's six bolts, the bare hands' nine; 13 second moves; the
three guards; 12 weapon skills; the eight signatures a starter's weapon can wake), six chain
steps that show their first step's picture (`sword_2`, `fists_2`: a cell is the next stage's
in a chain's window), **the 19 statuses** that are ever shown (venom a flat one with a green mark, `mark` in its row) (`cleanse` and `dispel` are
applied at once and never stored), and **the kit and the shot**. 20 abilities have none and
show their kind's glyph (LOOK.md 2.5): the nine blows and five moves of weapons no body starts
with (hammer, axe, mace, katana, claymore, greatsword, warhammer, scythe), the pistol, the
retired backstab and the creatures' four.

### 8.2 The table and the script

`assets/content/icons/PROMPTS.toml` has **one row a picture**: its key (`ab_<ability>`,
`it_<template>`, `status_<name>`, `elem_<element>`), its kind, and one of

- `motif` and `seed`: **painted**. `scripts/art/icons-gen.py paint KEY` sends the image
  model the table names (`gemini-3.1-flash-image`, Google AI Studio) the table's one style
  text, the six element pictures as references (without the frames their maker drew: a
  framed reference makes framed icons) and the row's motif words, with the row's seed, and
  nothing else. What comes back is cut to the largest square whose edge is dark all round
  (a picture on a light ground is refused and the row is painted again with another seed),
  its edge is drawn into the ground's colour, and it is filed as a **master** of 128 pixels,
  `icons/src/<key>.png`. `place = 0.9` on such a row draws what came back at that share
  of the square in its lower right, on its own ground (the bow, whose string would not
  keep out of the upper left corner, where a cell writes its key);
- `shapes`: **flat**, drawn by the script from SVG paths in a 24-unit square
  (`scripts/art/glyphs.py`, the skin's own drawing): the statuses, bone on the cell's dark
  ground, because at the 24 dots of a status a painted picture is mud. The shapes are drawn
  in the table's order: a `cut` takes away what lies under it, and a mark after a cut
  stands in the hole;
- `given = true`: a picture made elsewhere, kept as it came in `icons/src/<key>.png`: the
  six element pictures (made on 2026-10-19 by the same model, before this table; their
  prompts were not kept). The build cuts off the frame its maker drew round it (the largest
  square whose edge and corners are dark) and draws its edge into the ground's colour as a
  painted master's is (`fade`, pixels of the master, 10 unless the row says). These six stay
  in the skin's atlas, not in the icon sheets (8.3), and are the painter's references.

`icons-gen.py build` writes every row at 32, 64, 96 and 128 pixels beside the table
(`<key>.png`, `@2x`, `@3x`, `@4x`): a painted one from its master with **the element's colour
as a rim one dot wide** where the row names an element (the palette's six, LOOK.md 2.5), a
status with a red rim (a harm) or a green one (a boon). `icons-gen.py contact FILE` is the
sheet a person judges: every icon at 64 pixels in a cell's frame, with its key, by kind.

The test of a picture is not how it looks at 512 pixels: **it must read at 38 dots on a
hotbar cell, and two of one kind must not be mistaken for each other there.** One that
fails gets a new seed or other words in the table and `paint KEY` again; a clear flat icon
beats a muddy painted one, so a row may be turned into `shapes`. **To replace one by hand**,
put a 128-pixel PNG at its master's path and `build`: the build does not care who painted
it. Masters, prompts and seeds are committed; what the model returned at 1024 pixels is not.
The pictures are this project's (LICENSES.md).

`abilities.toml` names a picture with `icon = "ab_<key>"`, `items.toml` with `icon =
"it_<key>"`; a status takes `icons/status_<name>.png` when the file is there.

**The polish of 2026-12-24** (after the first sheets were played): twelve painted again,
the bow placed, two statuses drawn again and the six elements unframed, each judged at 38
dots beside its neighbours.

- *Tail Wind* is a white wing with speed lines (it was a spear in ribbons of wind, mistaken
  for *Gust*'s curl). *Pommel Strike* is a sword with the star of the blow at its pommel (it
  read as a mallet). *Block* is two crossed forearms in bracers (it was a hand in a bubble).
  *Knife* is a fist with a bright straight blade; *Stealth* (the spell) a cloud of pale
  smoke with a hooded head's eyes in it; *Stomp* a bright steel boot on yellow cracks: the
  three were too dim.
- The six element blows have a hand of their own each, told apart without colour: a
  burning fist (fire), a cupped hand under a wave (water), a hand flicking a looped vine
  (grass), a pointing finger with a bolt (electric), a rock held overhead (ground), an open
  palm pushing three crescents (air). Before, all six were one open hand throwing a ball.
- The bow is the picture of the first pass at nine tenths of the square, lower right
  (`place`). *Rejected*: two more tries of the painter for a bow that keeps out of the
  upper left corner (one came small and dim, one with its limb in that very corner), and a
  flat bow, which beside seven painted attacks reads as a picture missing.
- `status_weaken` is a sword broken in two (it was a down arrow: the knockdown's arrow
  without its floor); `status_stealth` an eye struck through (it was a hood with a hole
  for the face, which read as an arch).
- The six element pictures lost the frames in their own art (the fire's white one doubled
  a cell's frame; the lightning's faint one is faded out with `fade = 16`).

### 8.3 The sheets

The painted pictures are **art, not interface**: they go to **icon sheets**, `icons.gma`,
`icons2.gma`, `icons3.gma`, `icons4.gma`, one a density, and not to the skin's atlas, which a
client waits for before its first screen. A sheet is the atlas's own format (`GMA2`,
`gm_model::atlas`) with icons alone: rows of 32-dot squares two texels apart, each with its
edge repeated a texel outward, because a sheet's picture is drawn larger and smaller than it
was painted (32 dots in today's cell, 38 in the mockups') through a smooth sampler.
`Manifest.icons` names them (format 9). What stays in the atlas is what must be drawn
before a sheet arrives: the kinds' glyphs, the elements' pictures, the materials', and what
is baked from a model (items, the eight bodies' portraits).

**And the faces of the cast** (2026-12-24, 5.3): the portraits of the named looks, the
creatures', the lent Ironclad's and the five traders', are baked and go here too: they are
met in the world alone, where the sheet has long arrived. Measured: the
atlases of 1 to 4 texels a dot went from 177,370 / 459,796 / 828,850 / 1,208,650 bytes to
164,311 / 415,734 / 745,910 / 1,079,939 with eight portraits fewer, and the sheets from
174,307 / 592,301 / 1,236,015 / 1,952,832 to 197,112 / 671,734 / 1,380,373 / 2,169,809 with
thirteen more (1.8 / 6.1 / 11.1 / 16.7 KB a face): the phone's share of the icons is 671,734
of 1,572,864, the desktop's 2,169,809 of 5,242,880.

The client asks for the sheet of its UI scale after the atlas, on its own
(`Content::want_icons`; **a phone asks for the second whatever its scale**), and the HUD
binds it as a **second texture** beside the atlas's (`Hud::set_icons`): one pipeline, one
draw a layer as before; a quad says which texture it is of in its `u` (two to the right of
the atlas's own). `Hud::icon(key)`, which is what the toolkit's `Ui::icon` and the old HUD's
cells call, looks in the sheet first and in the atlas next, so nothing that draws an icon
knows where it lives; until the sheet is here the call says no and the caller draws its
glyph or its word, as it does for an ability without a picture.

They are charged to `[art]`'s icons' share (`max_icons_bytes_desktop` 5 MiB for the densest
sheet, `max_icons_bytes_phone` 1.5 MiB for the second; `gm-tools budget check`), and the
interface's cap does not move with them (the manifest, which is of the interface, grew 1,425
bytes by their names). Measured with the first 91 pictures: 172,737 / 589,515 / 1,234,269 /
1,948,286 bytes at one to four texels a dot, which is 1.9 / 6.5 / 13.6 / 21.4 KB a picture;
compressed on its own a painted one is 2.1 / 7.2 / 15.1 / 23.7 KB and a flat one 0.5 / 1.2 /
3.3 / 3.8 KB. So the desktop's share holds some 240 pictures and the phone's as many.

**Rejected.** The pictures in the skin's atlas (97 of them did not fit 2048 squared at four
texels a dot, and every client would wait for them before its first screen). A texture
array or a second pipeline for the sheet (one more binding and a branch in the fragment
shader is the whole of it, on WebGL2 too). A per-vertex flag for the texture (four more
bytes a vertex of every quad of the HUD; the `u` has room). Painted statuses (unreadable at
24 dots). Elements told by the motif's colour alone (a rim of the palette's own colour is
the same on every picture, and a colour-blind player still has the motif).

## 9. Looking at content

The fitting room of v1 is the client itself: `gm-client --offline --map
assets/maps/built/town.bsp --prop sword` (CLIENT.md 2) stands the own body in the town
holding the prop of that key from the bundle, and arms the crowd with it (`--crowd N
--crowd-dir DIR`): walk, swing, look in third person (`V`). Change the row's `fit`, run
`gm-tools content build`, run again. Faster, and without a GPU: `gm-tools content look
sword --out sword.png` draws a body holding the prop from the front and from its right (the
CPU rasteriser that bakes the icons), by the row, the stance, the seat and the closed hands
of the game (since 2026-12-27; until then the mannequin, its arms its own poses). The orbiting camera and the animation cycling are
Phase 15's, with the editor.

**Motion** (2026-12-23, MODELS.md 9.1). `gm-tools content look sword --clip slash --out
x.png` draws the same body in twelve moments of a clip instead of the stances: how a
prop sits in a hand that moves as the clip moves it. In the game's renderer, `gm-client
--offline --headless --crowd 8 --crowd-dir DIR --crowd-state NAME[,LAG]` has the crowd play
one motion (`idle`, `walk`, `jog`, `run`, `air`, `blow`, `blow-running`, `cast`, `cast-walking` (2026-12-27: a cast at 174 u/s, the pace a row's `move_scale` of 0.6 leaves a run), `guard`,
`parry`, `hit`, `dash`, `use`, `dead`, `leap` (2027-01-01: with `--crowd-act 0,0,0,leap`, its air and its landing), `sit`, `sit-rise`, `kneel`; `--crowd-looks KEY,KEY,..` says which official look each member is, for the
rows that go by the look, and `--crowd-scales S,S,..` how large each is drawn, a boss's 1.3: the row then stands that much
farther apart), each member `LAG` seconds further into it than the one on its left, so one screenshot
is a strip of the motion on real bodies, read left to right; `--no-clips` draws the procedural poses for the same
moments. A blow and a cast are stretched to a sword's and a bolt's times, as a zone's
would be, or to `--crowd-act W,A,R[,KEY]`: an ability's own wind-up, active and recovery
seconds and its key, so that its own row is what is seen (`--crowd-act 0.7,0.08,0.5,drill`;
for a cast, the seconds to the bolt, nothing, and how long the stance lasts after it).
`--prop KEY` and `--off KEY` put a weapon and a shield in the crowd's hands.

## 10. Why the editor is a text file (deliberately absent)

A GUI editor — import a model, set the numbers, link the abilities, see it — is a product of
its own: forms for every table, a 3D view, undo, a save format, and it has to be kept
working as the tables change. Everything it would do, this standard does with a text
editor and `gm-tools content`: a row is the form; `check` is the validation the form would
do; `look` is the 3D view; `git` is undo and history; `import csv` takes a spreadsheet. The
AI that writes most of this code edits TOML better than it drives a GUI. **The director
wants the editor** (11): it is Phase 15, `gm-tools content edit`, a native-only screen on
the client's own toolkit (LOOK.md 2) over these same files, nothing else changes; this
phase builds what it runs on, and the standard is what makes it a pure addition.

Also absent on purpose: hot reload of a zone's pack (a content change restarts zones and
the hub, as now); per-instance item models (a player-made sword skin: the item row would
carry a model id and the wire a hash, exactly as avatars do — the standard leaves the place
for it, Phase 11's `ItemSummary` and LOOK.md 6's `Look` both extend by a field); animations
as content (MODELS.md 9: the set is shared and procedural; a real set is Phase 15's or
later's); content in the database.

## 11. Proposed numbers and open decisions

Proposed: a prop at 1,000 triangles (1,500 since 2026-12-23, section 4), 256², 128 KiB, 96 u; icons 32 × 32; the atlas and the
bundle budgets in LOOK.md 9; `abilities.toml` and `items.toml` append-only with `retired`;
a content version number in README.md; the built bundle committed and verified by CI.

**Decided by the director, 2026-10-03** (the questions v0 asked, with the answers):

1. **The source of the first models** (7): finished models may be reused — CC0 packs it
   is. The look to aim for is "between Tales of Pirates and Ether Saga": painted low-poly,
   Ether Saga is realistic enough. Counter-Strike 1.6 is the other root: its *standard* is
   taken (world-model weapons of a few hundred triangles with painted textures, and a
   first-person view model, LOOK.md 6.4), never its assets, which are Valve's.
2. **A GUI editor**: yes. It is Phase 15 (PLAN.md 11.8): `gm-tools content edit`, native
   only, on the client's toolkit, over these same files; this phase builds its engine (5).
3. **The gun**: the `musket` ability and template as proposed; the numbers stay the
   director's to tune.
4. **Sources**: CC0 and ours only, until the director says otherwise (LICENSES.md). **Amended
   2026-12-24** (the architect, under the director's delegation, for the music's bank:
   MUSIC.md 4.3): **CC0, CC BY with its attribution, and ours.** A CC BY source is credited
   in LICENSES.md as its licence asks (its authors, the licence, what was changed); the first
   is the bank's choir, built from *VocalSet* (CC BY 4.0). The director's order allowed CC0
   and CC BY; the line above was written before it. Rejected: a licence that asks for more
   (share-alike on the sources, no commercial use), which the official content's CC-BY-SA
   4.0 could not carry.

Still open: nothing in this document.

## 12. Review log

### 12.1 Design review (Gemini 3.1 Pro, 2026-10-03, over this document and LOOK.md v0)

Fourteen findings; nine accepted, four rejected, one in part. The ones on this document:

| # | Finding | Verdict |
|---|---|---|
| 1 | `items.toml` indices as permanent ids: a merge that reorders rows corrupts every character's gear | **Accepted in part.** Items were never named by index anywhere that lasts (the database and `ItemSummary` carry the key); the draft's "append-only" rule for items was unnecessary and is gone (3). Abilities stay by place (an older rule). Indices live only inside one zone session (6) |
| 4 | An older client indexing a longer template list panics | **Accepted.** Every manifest entry carries its key, the client resolves by key, every index is bounds-checked (5.2, 6) |
| 5 | A hub newer than a zone sends an index the zone cannot hold | **Accepted.** The hub sends template keys (6, LOOK.md 6.2) |
| 9 | A floating-point rasteriser is not bit-identical across CPUs | **Accepted in part.** It is, for IEEE basics without libm (SOUND.md 2 proved it between x86-64 and wasm32); 5.3 now states the rule and pins the hashes |
| 10 | zlib output varies across platforms, the byte-for-byte check fails | **Rejected.** `miniz_oxide` is pure Rust at a pinned version; the hub's verification of uploads already relies on canonical re-encoding (MODELS.md 5). Written down in 5.4 |
| 11 | A client missing a bundle prop asks the hub for its hash, with retries | **Accepted.** The bundle is a second source of the model cache; the hub is never asked for official content (6) |
| 14 | `bitcode` for the manifest costs wasm | **Rejected.** It is the wire's codec and already linked (PLAN.md 11.2) |

The findings on LOOK.md are in its 11.1.

### 12.2 Code review (Gemini 3.1 Pro, 2026-10-03, over the phase's diff)

Five findings on the servers and the pipeline (LOOK.md 11.2 has the client's seven):

| # | Finding | Verdict |
|---|---|---|
| 1 | `read_kind` returns a `String` where a `Vec<String>` is wanted | **Rejected.** It compiles: the line is inside the primitive's closure, whose error is a string |
| 2 | The zone measured a body's look *after* writing the reading's templates, so a change never differed and `FromZone::Look` never went out | **Accepted, a real defect**: the look is read before the slot is written. Nobody saw a weapon put on or taken off until they rejoined |
| 3 | `images[0]` on an upload without a textured primitive | **Rejected** (every path to it has a textured primitive, or returned a violation), and hardened anyway: `images.first()` |
| 4 | `pack` of a `.gltf` with images but no `bufferViews` panics | **Accepted.** The array is made when absent |
| 5 | A glyph wider or taller than 255 is truncated to a byte on encode | **Accepted.** `validate` refuses it (the rasteriser clamps to 255 already) |

### 12.3 Found by building it

- A `.gltf` from a pack has its buffers and its texture as files beside it; the standard
  takes one `.glb`, so `import` packs them (buffer views moved into one BIN chunk, images
  as views). KayKit's four weapons came in that way; their 1024² palette texture is
  resampled to the prop's 256 (palette cells are large: nothing is lost).
- A face's glyphs are stored with the coverage the rasteriser gives as alpha, not cut to
  bits. (v1 added: "a pixel face at its design size is crisp either way, and a drawn face
  is smooth at every whole scale". Neither was true on a screen: both were magnified with
  nearest sampling, and the director saw blocks. The faces are rasterised per density
  now, LOOK.md 2.2, 2.3 and 11.4.)
- The small five-by-seven font moved from the client into `gm_model::smallfont` so that
  the tool writes the same dots into the atlas as face 0 and the client's fallback atlas is
  made of them; nothing in the client draws text any other way than through an `Atlas`.
- `det::pow` (the sound's deterministic arithmetic, now `gm_model::det`) replaced `powf`
  in the texture encoder's sRGB curves, so an ingested `.gmm` is the same bytes on every
  machine, which the byte-for-byte check of 5.4 needs; the baked icons use integer
  averaging and texel fetches on top of the rasteriser's IEEE basics.

### 12.4 Code review of the art pipeline (Gemini 3.1 Pro, 2026-12-23, over `scripts/art/`)

Ten findings (the three on portability are one row) on `build.py`, `artspec.py`,
`licenses.py`, `fetch-sources.sh` and `blender.sh`
(section 7); none on the bytes a run makes.

| # | Finding | Verdict |
|---|---|---|
| 1 | `GM_TOOLS` holding a command with arguments is run as one word | **Rejected.** It is a path everywhere in this repository (`play.sh`, the gates) |
| 2 | `stat -c`, `sha256sum` and `/usr/bin/grep` in `fetch-sources.sh` are GNU's and Linux's | **Rejected for now.** The pipeline runs Blender in a Linux container; a Mac is not a machine it builds on |
| 3 | `props` copies into `models/props/` without making the directory | **Accepted** |
| 4 | `check_files` lists a directory that may not exist | **Accepted** |
| 5 | A hidden file (`.DS_Store`) under `models/` fails the check as a model without a row | **Accepted.** Names starting with a dot are not models |
| 6 | A person without hair is credited with `hair/.gltf` | **Accepted** (no row is bald yet; `build.py` already left the hair out) |
| 7 | A relative `GM_ART_WORK` is not a path Docker mounts | **Accepted.** Made absolute in both scripts |
| 8 | A step's log is all its output and then all its errors, not the order they came in | **Accepted.** One stream |

Found by reading it again afterwards, not by the review: a row's work directory kept an
earlier run's files, which could have stood in for a step that wrote nothing; a row now
starts from an empty directory.

## 13. What was measured (2026-10-03, the reference machine)

- **2026-10-13, the official avatar** (3.2): the striker in mail from Quaternius' warrior is
  **415,970 bytes** ingested (2,946 triangles, 3,376 vertices, a 1024² BC1 atlas, 20 bones),
  its source `.glb` 866,940 bytes in the repository; the bundle is **1,629,589 bytes** in 15
  files (content v8: the new sword's `.gmm` is 33,335 bytes, 712 triangles). The offline
  town with sixteen armed bodies, one of them the avatar, on the Radeon iGPU: 495 fps,
  2.97 ms at the 99th percentile, 60 MB RSS.

- The bundle: **114,614 bytes** in 8 files; the atlas 512 × 176, **58,985 bytes**
  (33 pieces, 3 faces of 105 glyphs each, 22 icons: 6 baked from props, 16 portraits of the
  mannequin); props 2,240 (hammer) to 15,830 (crossbow) bytes, 48 to 584 triangles.
  With an atlas per density (LOOK.md 11.4, the same evening): **713,302 bytes** in 11
  files, the atlases 49,641 / 123,997 / 200,633 / 282,595 bytes; the build takes about
  three seconds. With the faces' generic character set (LOOK.md 13.12, 2026-10-08; 308
  characters a face instead of 105): **1,153,054 bytes**, the atlases 82,847 / 207,092 /
  332,624 / 470,976 bytes.
- `gm-tools content build`: the sources to the bundle in about a second in release; the
  rebuild in CI compares hash for hash and found no difference between runs.
- Props drawn: 48 avatars in the town, every one holding the sword, cost **0.006 ms a
  frame** on the Radeon iGPU over the same crowd bare (1.336 → 1.342 ms; 745 fps), and
  0.20 ms on the software GPU (39.16 → 39.36 ms).

## 14. Scenery (2026-12-23)

The things that stand in the maps: barrels, stalls, racks, trees, the portcullis. Not content
in the sense of sections 1 to 6 (no row of the game's tables names one, the hub never sees
one, no manifest entry): official art that a map names by key (`gm_prop`, `"model" "barrel"`)
and the client streams from `assets/built/content/world/scenery/`. It is here because it is
made, checked and committed the way the bundle is.

### 14.1 The files

| What | Where | Made by |
|---|---|---|
| the sources' manifest | `scripts/art/sources.toml` (one `[[source]]` a file: key, url, itch upload, file, bytes, sha256, licence, unpack) | hand; shared by every art pipeline |
| the kits | `$GM_ART_CACHE/<key>/` (never in the repository) | `scripts/art/fetch-sources.sh` |
| the recipes | `scripts/art/scenery.py` (`recipes()`) | hand |
| a model, baked | `assets/scenery/src/<key>.glb` (committed) | `scripts/art/scenery.py` (Blender) |
| the table | `assets/scenery/scenery.toml` (committed) | hand; its measured columns by `gm-tools art build` |
| a model, as the game reads it | `assets/built/content/world/scenery/<key>.gmm` and `<key>.etc.gmm` (committed) | `gm-tools art build` |

`gm-tools content build` and `content check` leave `world/` alone: the bundle's directory
holds it, the bundle does not.

### 14.2 One command

```sh
scripts/art/fetch-sources.sh          # once: the three kits into the cache, by hash
scripts/art/scenery.py                # every model; or: scripts/art/scenery.py barrel cart
```

`scenery.py` checks that the table and the recipes agree (source, hero, mount), runs Blender
(`scripts/art/blender.sh`, the pipelines' one: 3.3.1 in Docker, named by digest, without a
network; four at a time) over `scripts/art/blender-scenery.py`, copies the `.glb` files into `assets/scenery/src`, then
runs `gm-tools art build` and `gm-tools art check --built`. For each model the Blender
script:

1. imports the recipe's kit files (and makes the recipe's own parts: boxes, posts, pointed
   boards, panels, each textured from a rectangle of a kit sheet), keeps or drops materials
   where the recipe says, regrades (a tint, a hue shift), places and joins them;
2. triangulates and, over budget, decimates (collapse) to the recipe's triangles; the faces
   of a `shared` material (a tree's leaf cards) are set aside and kept whole;
3. stands the model on its origin (14.4);
4. unwraps everything to one new atlas (smart projection; `shared` faces keep their own
   coordinates inside a rectangle of the atlas, so every leaf card shows the one picture);
5. bakes: ambient occlusion (48 samples, 1 m, a ground plane under a standing thing), then
   the materials' base colour as an emission (their texture times their vertex colours and
   factor: unlit, so nothing of Blender's lights is in it), then alpha for a cutout; the
   atlas is colour × (1 − k + k × occlusion), k = 0.6, in linear light; texels no face
   covers take the mean colour;
6. writes the `.glb` itself: one mesh, one material, positions in metres, the atlas as a
   PNG it encodes itself, at its final side.

**Metals.** The kits' metal sheets are pale and get their weight from a metalness the game
does not shade with; their base colour is multiplied by (0.56, 0.58, 0.64).

**Why bake occlusion.** The renderer lights a prop with one sample of the map's light and a
half-lambert (no shadow maps in this campaign): without occlusion in the atlas a stall's
underside is as bright as its awning.

**Deterministic.** The same kits and recipes give the same bytes, `.glb` and `.gmm`:
nothing reads a clock or a random source, Cycles' samples come from the scene's fixed seed,
and the container and the PNG are written by the script, not by Blender's exporter.
Measured 2026-12-23: two full runs, 45 `.glb`, 45 `.gmm` and the table, every SHA-256 the
same. The whole command takes about two minutes on the loaded reference machine (65 s of
Blender, the rest the ingestion in a debug `gm-tools`).

Rejected: Blender's glTF exporter (its PNG and its vertex order are its own business:
nothing pins them); baking by ray from the undecimated mesh onto the decimated one (thin
parts miss; the collapse keeps the kit's coordinates well enough, judged on the sheet); a
diffuse bake (a metallic material bakes black).

### 14.3 The kind

`FLAG_SCENERY` in the `.gmm` (MODELS.md 5): rigid, no frame, no rig. `gm-ingest`'s
`ingest_scenery` reads the `.glb` as a prop's is read, with no fit (it is already in metres,
+Y up, its front along +Z, as glTF has it; the game's front is +X), and holds it to its
row's class: 1,500 triangles and a 256² atlas, or 3,000 and 512² for a row marked `hero`;
the atlas square, a power of two, at its final size; 196,608 bytes a file. The limits are
`gm_model::limits::SCENERY_*`; a test compares them with `[art]` of `budgets.toml` once
that section exists. A cutout (the pines, the bush: the kit's leaves are cards) has no ETC2
variant, as everywhere (4): a GPU without BC decodes its BC1 file.

### 14.4 The table

`assets/scenery/scenery.toml`, one table a model, named by its key (`[barrel]`): the shape
`gm-tools map check` reads the keys from (docs/BUILDING.md, "Maps"); the kits' short names
are `[[kit]]` rows. Its header is the reference. A model's space is the map's: units, +Z up, +X its front at yaw 0, +Y its left. `mount` says
where the origin is: `ground` (the middle of the footprint; a tree's is its trunk's foot),
`wall` (on the wall's face at the model's lowest point; the model reaches out along +X),
`drape` (the middle of the top of a block the generator builds; the model hangs below).

Collision and the baked shadow are never the mesh's: `boxes` are hand-fitted boxes in the
model's space, whole units, each `{ solid, mins, maxs }`: a `Collider` of `Map::prop`
(docs/BUILDING.md, "Props") as it is written, `solid` one of `shadowed`, `plain`, `clip`,
`shadow_only` (the generators' `Solid`). `blocks` says whether any box stops a body.

`gm-tools art check` proves, and CI runs it with `--built`:

- every model's table has its `.glb`, every `.glb` a table; keys are plain; at most 176
  models (`[art] max_scenery_models`; 64 until 2026-12-25, 14.6d; 128 until 2026-12-30, 14.6h; 160 until 2027-01-01, 14.6m; 101 since 14.6e, 115 since 14.6f, 121 since 14.6g, 160 since 14.6l, 166 since 14.6n);
- every model is ingested under its row's class; the measured columns (triangles, texture,
  bytes, etc_bytes, cutout, mins, maxs) are what is measured;
- a standing or hanging model's lowest point is at its origin; a hanging one is in front of
  its wall;
- every box is inside the model's bounds (4 units of give across, for thin things), on or
  over the ground, not empty; `blocks` is what the boxes say; colliders of one model touch
  or stand 64 units apart; a `detail` model (dropped on the phone tier) never blocks;
- every source's kit is in `scripts/art/sources.toml` with the row's licence, and
  `LICENSES.md` names the file;
- with `--built`: the committed `.gmm` files are what the sources build, byte for byte.

`gm-tools art look KEY --out x.png` draws one model from six sides with the striker's
mannequin for height and its boxes as outlines; `art sheet --out x.png` every model;
`art report` the table as text with the tiers' totals. All of it with the rasteriser the
previews use (`gm_model::raster`), from the built `.gmm`: what is judged is what is shipped.

### 14.5 The first 45, and what the kits did not have

Quaternius' Fantasy Props, Medieval Village and Stylized Nature MegaKits (CC0; the free
"Standard" tiers). The free tiers have no well, signpost, portcullis, altar, brazier, hay
bale, basket, hammer or bedroll. What was done instead:

| Wanted | Made |
|---|---|
| a well | `well_roof`: posts, windlass, rope, the kit's bucket and a tiled roof piece scaled, over a ring the generator builds of brushes |
| a signpost | `signpost`: a post and four pointed boards made by the recipe, kit wood |
| a portcullis, open and shut | `portcullis`: one bay (64 u) of square bars with points, made by the recipe; raised is the same bay placed higher; `portcullis_chained` adds chains and a lock |
| a brazier | `brazier`: the kit's cauldron on a made stone foot, a bed of coal; the fire is the map's `gm_flame` |
| a hay target | `hay_target`: two bales made by the recipe (the kit's straw strip) and the kit's wooden shield as the mark |
| a hanging sign | `sign_hanging`: the banner's bracket without its cloth, a made board on iron straps |
| an altar, a shrine | brushes (the plan); `altar_cloth` (a cloth, a chalice, four candles, laid over the block) and `shrine_bowl` dress them |
| a bedroll | `bedroll`: the kit bed's mattress, blanket and pillow alone, flattened and regraded |
| a campfire | `campfire_logs`: the nature kit's pebbles in a ring, made logs |
| baskets, a smith's hammer | none: `sack`, `apple_crate` and `tool_rack` (a peg rack with the kit's pickaxe and axe) stand for them |
| a lantern post | `lantern_post`: the kit's wall lantern on a made post and stone foot |
| shed parts | none: the forge's shed is brushes; `chimney` is its kit part |
| overturned tables | `table_tipped`: the table on its side as its own model (a `gm_prop` has a yaw and no roll) |

Against the plan's list (world lead, 3.4): `peg_rack` became `tool_rack`; `candle_stand`
(5,738 triangles of wire, which does not survive 1,500), `shutters`, `chest` and `rock_b`
were left for the next batch; `sack`, `lantern_post`, `table_tipped` and `rubble` were
added for the market, the square and the dungeon's rooms.

### 14.6 Measured (2026-12-23)

45 models, 49,340 triangles in all; five hero (`weapon_stand`, `stall`, `stall_cart`,
`cart`, `well_roof`); three cutout (`pine_a`, `pine_b`, `bush`); seven `detail`.
Desktop: 45 BC1 files, **2,694,504 bytes**. Phone: 38 files (the ETC2 variants, and the
BC1 file of the three cutouts), **2,223,919 bytes**. The plan's estimate was 2.7 MB and
2.1 MB of a world budget of 12 MiB and 6 MiB. As `gm-tools budget check` counts the world's
share today (scenery and five maps, no tiles yet): desktop 3,623,628 of 12,582,912 bytes;
phone 3,465,762 of 6,291,456, where the gate counts all 45 models (2,536,638 bytes: it does
not know the `detail` tier yet). (2026-12-24: it does now: `budget check` reads the table and
charges a phone for no `detail` model, 7.8.6.) The sources in the repository: 45 `.glb`,
8,153,716 bytes. A file is 21,298 (`signpost`, ETC2) to 183,979 bytes (`weapon_stand`);
the file cap is 196,608.

### 14.6a The bare tree, again (2026-12-24)

Seen from close by in the town once the client drew scenery (LOOK.md 16), `tree_bare` at
1,477 triangles was shards: a collapse turns thin limbs into slivers. It is a `hero`
model now (2,955 triangles, a 256 atlas, 127,011 bytes), its bark a notch lighter and
warmer than the kit's charcoal. Its bake found a fault of the pipeline that thin limbs
show and nothing else did: a face smaller than a texel was black, and a texel the bake
reached in part was dark by the part it missed, because the bake leaves alpha 1 over the
whole atlas and the "mean of what is covered" fill never ran. A recipe that says
`fill='near'` bakes white as well (how much of each texel was reached), divides the colour
and the occlusion by it and fills what was reached less than half from the nearest texel
that was. Only the tree says so: the other 44 keep their bytes (their uncovered texels
are black under a margin of 8 or 16 texels, which no face smaller than a texel reads).
A new model should say it. The set is six hero models now; desktop **2,739,900 bytes**,
phone (38 files) **2,267,459**.

### 14.6b Three for the town, and the rubble (2026-12-24, WLD-5b)

The town's own things became models of the pack (LOOK.md 17), and three of them the
pack did not have, all made by recipe of the kits' wood and weapons:

| Model | What | Triangles, atlas | Bytes (ETC2) |
|---|---|---|---|
| `sign_post` | a post of 96 units and a cap | 24, 256 | 9,053 (5,958) |
| `sign_arm` | one pointed board, 40 by 10, on edge, reaching along +X from a post at the origin | 16, 256 | 18,893 (18,179) |
| `rack_long` | the Yard's long rack: a beam, three posts, two rails, and blades, axes and staves leaning on them | 1,477, 256 | 70,631 (68,244) |

A signpost of any number of arms, each its own way, is a post and an arm a place (the
kit-made `signpost` has four at right angles and is the title road's). The `rubble` was
baked again a notch darker (`tint` 0.6: 47,599 bytes): the kit's pale brick stood out
of the dungeon's dark floors. The set is 48 models, six of them hero; desktop
**2,837,448 bytes**, phone (41 files) **2,359,840**.

### 14.6c Two blocked-out trees (2026-12-24, W7)

The generated zones of docs/WORLD.md place trees by rule in their thousands (the first
two: 13,433 pines and 652 broadleaves), opaque and low, because leaf cards pay for every
card behind them and a processor pays most. Two models made by recipe, not from a kit:

| Model | What | Triangles, vertices, atlas | Bytes (ETC2) |
|---|---|---|---|
| `bo_pine` | a six-sided trunk and three uneven seven-sided tiers, the upper two leaning | 48, 108, 64 | 2,367 (2,243) |
| `bo_tree` | an eight-sided trunk and a faceted crown of three rings and an apex, uneven | 62, 152, 64 | 2,276 (2,146) |

Each face is its `tint` over one white stripe of the fantasy kit's cloth sheet (`WHITE`,
`flat()`), so the 64 atlas is two flat colours of the blocked-out palette; no occlusion
(`ao=0`), `fill='near'`, `island_margin=0.16` (at the default 0.012 a crown's edge read
the trunk's brown). Closed (`hull()`) and one-sided: the client culls their backs, and
every texel is opaque, so a pipeline without `discard` can draw them. **Stored at half
size**, because a model reaches at most 256 units from its origin (`MAX_EXTENT`): a map
stands them at twice its rule's scale (a pine of 12 to 20 m at 1.5 to 2.5), and whoever
reads their bounds and boxes in the table doubles them. Boxes: a `shadowed` trunk, which
stops bodies and arrows, and one `shadow_only` crown. Base tier: a phone draws them and
pays 4,389 bytes. The set is 56 models; desktop **3,173,095 bytes**, phone (44 files)
**2,417,455**.

Rejected: the stall's dye for the crown (no map prop carries one, and it replaces only
pure red); a 256 atlas (the same two colours at sixteen times the texels); two crown
boxes as `pine_a` has (a third brush a tree); two tiers, as first drawn (three read more
as a conifer at the same triangles); raising `MAX_EXTENT` (a format change for two
placeholders).

### 14.6d The valley's trees and their far crowns (2026-12-25, W12; amended the same day, W12b)

The starting valley's woods, orchard, stream and edges (its inventory and its land's rules,
working documents kept outside the repository) from the stylized nature kit, seven trees
with a far crown each, a flowering bush and a fern: 16 models. Every tree is made at its
size at scale 1 and **stored at half** of it, as 14.6c's are, so a map stands it at twice its
rule's scale; its far crown is in the same space and is drawn at the same origin, yaw and
scale. The numbers the drawing uses are in LOOK.md 16.8.

| Tree (kit file, cards kept) | Class | Model: triangles, bytes | Far crown: triangles, bytes BC1 / ETC2 | Height, crown across at scale 1 | Trunk box at scale 1 (units, placed) |
|---|---|---|---|---|---|
| `oak` (TwistedTree_1, half) | hero | 2,971, 158,825 | 72, 3,615 / 3,523 | 15.3 m, 11.9 m | 68 × 68, to 152 |
| `oak_b` (TwistedTree_3, half) | hero | 2,975, 160,861 | 72, 3,714 / 3,672 | 14.6 m, 10.2 m | 64 × 60, to 142 |
| `broadleaf` (CommonTree_4, all) | 1,500 | 1,488, 59,107 | 72, 3,531 / 3,217 | 13.3 m, 5.4 m | 48 × 52, to 324 |
| `broadleaf_b` (CommonTree_2, 0.4) | 1,500 | 1,484, 59,156 | 72, 3,587 / 3,451 | 11.6 m, 6.7 m | 54 × 52, to 204 |
| `orchard_tree` (CommonTree_5 at 0.65, 0.6) | 1,500 | 1,488, 56,814 | 72, 3,573 / 3,236 | 4.6 m, 2.8 m | 22 × 20, to 76 |
| `alder` (CommonTree_3, half) | 1,500 | 1,490, 58,866 | 72, 3,715 / 3,597 | 11.4 m, 5.1 m | 38 × 40, to 156 |
| `pine_c` (Pine_4, all) | hero | 2,973, 153,267 | 72, 3,683 / 3,655 | 14.4 m, 8.2 m | 28 × 28, to 186 |
| `bush_flowers` (Bush_Common_Flowers, all) | 1,500 | 1,368, 64,131 | none | 1.6 m, 2.0 m (true size) | none: stops nobody |
| `fern` (Fern_1, all) | `detail` | 288, 7,708 | none | 0.8 m, 2.9 m (true size) | none |

Cutouts have no ETC2 file (14.3): a phone fetches the BC1 file of a tree and the ETC2 file of
a crown, and no fern. The 16 are 857,758 bytes on a desktop and 848,535 on a phone (857,877
and 848,998 as first built, before the mips and the crowns set anew below); no map wears them
yet, so they move no first session's share (`budget check`, by wear). The pack is **72 models
of `[art] max_scenery_models` 128**: 64 until 2026-12-25, when the architect raised it for
these and the valley's inventory, about 113 (a model costs a client bytes only where a map or
a land places it; rejected: 96, which the valley alone would reach). **2026-12-30 (Josip): the
cap goes to 160** for the valley's forest and the monastery's Glagolitic stones, with the first
card that adds a model (the pack has 122; `docs/WORLD.md` 16, "The forest's count", lists the
35 rows this work may add at most).

**What the pipeline gained** (`blender-scenery.py`, `scenery.py`):

- `cards=s`: a tree keeps the share `s` of its leaf cards (a card is the faces of a shared
  material that its corners join), counted by their first face in the kit file's order and
  kept when ⌊(i+1)s⌋ > ⌊is⌋ in thousandths: half keeps every second card through the crown.
  No random source. The twisted trees fit no class with all their cards (2,352 and 2,700
  triangles of cards); `CommonTree_2` could not collapse its bark of 118 loose pieces to 832
  triangles with half its cards and keeps 0.4.
- `crown=dict(tree=KEY, ...)`: a model made from its tree's baked `.glb`, which `scenery.py`
  bakes in a second round after every tree (or copies from `assets/scenery/src` when the tree
  is not being baked). The leaf cards' opaque texels are sampled into points; the points are
  parted into `lumps` by k-means (seeded by the farthest point from the first: no random
  source); each lump is a closed hull of `2 n rings` triangles whose corners lie along fixed
  directions from the lump's middle, each as far out as a percentile of the lump's points in a
  cone about it reach, drawn in by `size`; under them a trunk of `2 trunk` triangles as thick
  as the tree's own where a body passes it. The atlas is painted by casting, for each texel,
  rays from outside the hull inward through the tree's triangles to the first one opaque in the
  tree's own atlas, its colour there, times `gain` (in linear light). Opaque, one-sided, a 64
  atlas, no occlusion bake.
- `weld=True` (2026-12-26, G2): the bark's corners that share a place are made one point
  before the collapse. The kit exports its bark split at every hard edge (`TwistedTree_1`:
  12,768 of its 17,202 edges open, 286 once welded), so a collapse to a quarter of it could
  only shrink each face on its own: from close by a broad tree's trunk was a tangle of dark
  shards with sky between them (the land's views V05, V31, V32). The six broad trees take it;
  `pine_c` keeps nine tenths of its bark, was whole and is not rebuilt, and the bare tree
  (half of its bark) is faceted but whole. Their leaf cards are set aside before the weld and
  are the same cards. The six trees fell by 7 to 11 KB each and their crowns moved by -41 to
  +227 bytes (the crown's trunk and the paint its rays meet; the lumps are the same):
  desktop -53,605 bytes (4,582,082 for 101 models), phone -53,157 (3,682,837). The crowns'
  `size` and `gain` were not measured again. Rejected: welding every decimated model (it would
  rebuild models that are whole and move other seats' bytes); more triangles for the bark
  (it was the split, not the budget).
- `floor=(r, g, b)` on a kit part (2026-12-26, G5): every channel of the part's colour
  darker than it (linear light) is lifted to it, after `hsv` and `tint`. The kit's grass
  sheet runs from yellow-green tips to black at the root, and on the land a tuft at 20 to
  60 m read as a black speck on the meadow (it is lit from the side, the ground from above).
  `grass_tuft` and `reeds` take (0.11, 0.18, 0.045), about two thirds of the meadow tile's
  mean, `grass_tall` (0.11, 0.11, 0.05) and a greener tint (0.8, 1.0, 0.75); the ground
  cover's occlusion is 0.15 instead of 0.6 (the cards' roots baked near black too). The four
  cover models fell by 70 to 590 bytes (desktop -1,203 in all). Rejected: occlusion alone (the black is the
  sheet's, not the bake's: a capture did not change to the eye); a brighter `hsv` value (it
  burns the tips before it lifts the root).

**The crowns, settled by looking** (pictures of the game's renderer and their measurements,
the package's log): four lumps of 16 triangles and a trunk of 8, **72 triangles** each. One
hull of the same triangles (scored first by the overlap of its silhouette with the tree's from
eight sides and above: 0.59 to 0.76) read as a lollipop at 80 to 100 m; four lumps with sky
between them read as the tree's clumps, a pine's tiers, an oak's lobes, at the same overlap.
`size` and `gain` are set per tree so that tree and crown cover the same pixels and give the
same light where one gives way to the other, at seven of the tree's heights (LOOK.md 16.8),
front-lit and back-lit. First set within a tenth from 60 to 100 m (the first crowns were 10 to
28 % lighter: a hull shows the outer, lit leaves and not the branches between), they were
**set anew on 2026-12-25** once the mips kept the leaves' share (below): at seven heights each
crown covers its tree's pixels within 1 % and gives its light within 2 % on the mean of the
two lights, within 2.2 % and 1.6 % at 0.9 and 1.1 of the distance (the switch's scatter), each
light alone 0.955 to 1.057 (a crown is a few percent lighter than its tree when the sun is
behind it; the orchard tree's crown had been 17 % too light). Size and gain: oak 0.926 /
0.788, oak_b 1.045 / 0.772, broadleaf 0.982 / 0.716, broadleaf_b 1.005 / 0.816, orchard_tree
1.014 / 0.793, alder 1.02 / 0.722, pine_c 0.934 / 0.982. The seven crowns, built twice from
empty work directories, are the same bytes.

**Colours.** Leaves graded towards the land's `leaves` tile (15.3; 55 85 36 at its mean): the
twisted trees' autumn red turned to a deep green (`hsv` 0.786 and 0.775), the common trees'
yellow-green darkened and cooled, the alder a notch lighter and greyer so that the stream's
line may read, the orchard's fresher; the common trees' bark graded as the `bark` tile is
(0.92 0.96 1.0, ×0.86, saturation 0.72 on its sRGB, as a linear multiply), so that a trunk and
a log agree; the oaks keep the kit's grey twisted bark. `pine_c` keeps the kit's needles: it
stands with `pine_a` and `pine_b`, whose needles are the kit's, and is the brightest green of
the trees. The crowns' paint averages 42 52 29 (oaks and broadleaves; 44 53 30 as first
built): darker and greyer than the `leaves` tile by the branches the rays meet.

Rejected: a single hull a crown (above); billboards (cutouts again, LOOK.md 16.8); cards kept
at random; growing the kept cards to make up the area (the half-card oaks read full); a 128
atlas for the crowns (at the change a crown is 50 to 110 pixels tall: the 64 atlas's texels
are a pixel or two); vertex colour (the pipeline writes none); crowns for the bush and the
fern (below the switch they are a few pixels; LOOK.md 16.8 ends them with the near band).

Measured in the game: **cut leaves thinned with distance.** `gm-ingest` kept a mip texel
opaque where at least half of it was leaf, at every level, and a kit leaf picture is 23 to 29
% leaf: from about 100 pixels of tree height the cards emptied, and at 300 m a tree was its
branches. **Mended in the ingest on 2026-12-25** (MODELS.md 5: every block of every level of a
cutout keeps its share of opaque texels): at 300 m a broad-leaved tree's crown covered 2.5 to
3.4 times its pixels and covers 0.9 to 1.4 times now, at 600 m 1.5 to 4.3 and 1.05 to 1.4, and
at 40 m the trees are as they were, within 4 % (`W12b-mips-040m-before-after.png` to
`-600m-`). The twelve cutouts were built again: `pine_a` -1, `pine_b` -2, `bush` -67, `oak`
+4, `oak_b` -47, `broadleaf` -20, `broadleaf_b` +17, `orchard_tree` +3, `alder` +11, `pine_c`
+78, `bush_flowers` -39, `fern` +13 bytes. The title stands `pine_a`, `pine_b` and `bush`, and
the town the two pines, so the first session's world share moved by -70 bytes on both tiers;
their views look the same (`W12b-maps-before-after.png`).

### 14.6e The valley's things (2026-12-25, W14)

The starting valley's land gives its landmarks as plain solids (its land's specification and
its corrected tables, working documents kept outside the repository): a mill without a wheel,
a quarry without a crane, a camp of boxes, a rest place with nothing that says "rest here".
These 29 models are what the landmarks need to be read as what they are from where a walker
first sees them, in the order a newcomer meets them on the way from the Gateway to the
church and on the roads out, made by recipe of the kits' own sheets as the town's things are
(14.6b), or from the stylized nature kit's rocks, grass, flowers, pebbles and mushrooms; and
the pines' far crowns made anew (below). The pack is **101 models of `[art]
max_scenery_models` 128**. No code changed: `scenery.py` has the recipes (`valley_things`),
three helpers for them (`beam`, `rod`, `oval`) and three more rectangles of the village kit's
sheets (`ASHLAR`, coursed stone; `ROUGH`, rough stone; `TILES`, its round tiles).

| Place | Model: what | Triangles, atlas | Bytes BC1 / ETC2 | Stops a body |
|---|---|---|---|---|
| a rest place | `shrine`: a pillar of coursed stone 0.8 m square on a step, a niche with a bowl and a candle, a gabled roof of tiles turned slate grey, a stone knob | 1,464, 256 | 58,162 / 57,121 | its pillar |
| | `log_seat`: a log 1.8 m long on two stones, its top 15 units | 274, 128 | 15,688 / 15,535 | no: stepped over |
| | `camp_tripod`: three poles over a camp's fire, a chain, the kit's cauldron at 0.42 | 1,477, 128 | 34,435 / 34,086 | no |
| the mill | `mill_wheel`: 5 m across and 1.2 m wide (W4's), sixteen felloes a rim, eight spokes a side, sixteen paddles, hub and axle; still | 824, 256 | 50,266 / 47,063 | clip |
| | `sluice`: the head race's gate in two posts under a beam and a windlass | 176, 128 | 11,835 / 10,986 | clip |
| the farms | `haystack`: 3.8 m across, a pole to 4 m | 114, 128 | 11,436 / 11,219 | yes |
| | `trough`: planks, 2 m long, the water a hand under its rim | 84, 128 | 8,549 / 7,987 | no: 18 units |
| | `beehives`: three straw skeps on a plank on stones (`detail`) | 282, 128 | 16,543 / 16,660 | no |
| | `vine_row`: four metres of a vineyard's row, stakes, a wire, two leaf masses and bunches; opaque and one-sided in flat colours on a 64 atlas, as 14.6c's trees, because the terraces hold hundreds | 200, 64 | 6,361 / 6,238 | no |
| the monastery | `gate_leaf`: six planks, three iron bands on its face, ledges and a brace behind, 2 by 4.5 m (two side by side close a watch post's gate) | 144, 256 | 28,052 / 23,628 | yes |
| | `well_ring`: an eight-sided kerb of coursed stone under a coping, the water dark in it, between `well_roof`'s posts | 220, 128 | 12,566 / 12,543 | yes |
| the quarry | `crane`: a derrick, a mast 12 m on crossed sleepers, a boom slanting 9.5 m out, a stay, back stays, a cut block slung, a windlass; stored at half (placed at 2) | 328, 256 | 39,986 / 34,730 | its mast |
| | `cut_blocks`: a block 2 by 1 by 1 m and a smaller one | 24, 128 | 8,010 / 6,944 | yes |
| | `spoil_heap`: broken stone 5 m across, 1.8 m high | 302, 128 | 17,681 / 17,920 | yes |
| the watch posts | `beacon`: an iron basket 1.3 m square on legs that raise it over the tower's parapet, split logs laid crosswise on coals | 544, 128 | 18,410 / 18,228 | yes |
| the camps | `tent`: a ridge tent of the kit's cloth, 3 by 2.5 m, the door's flaps tied back, guy ropes | 105, 256 | 33,521 / 28,899 | yes |
| | `palisade`: seven sharpened stakes, 64 units a length | 236, 128 | 13,081 / 13,336 | yes |
| rocks | `rock_small` (0.6 m), `rock_b` (1.4 m), `boulder` (2.9 m), `crag` (5.2 m): the kit's three rocks at four sizes (with `rock_a`, 1.5 m, five) | 244 to 522, 128 or 256 | 13,346 to 43,683 | all but the small one |
| ground cover (`detail`) | `grass_tuft`, `grass_tall`, `flowers`, `reeds` (the kit's cards, cutouts), `pebbles`, `mushrooms` | 155 to 880, 128 or 256 | 5,052 to 22,998 (the cutouts no ETC2) | no |
| the pines | `pine_a_crown`, `pine_b_crown` (new), `pine_c_crown` (made anew) | 56, 64 | 2,310 to 2,583 / 2,287 to 2,402 | no |

**Where they stand** is a table of the land's (the dressing, kept with its corrected tables
outside the repository) that the land's generator reads: a row a thing placed by hand at the
land's places, **each in place of the solids or props that stood for it** (the wheel's, the
crane's, the tents', the haystacks', the beacons' plain volumes, the shrines' pillars and
roofs and their bowls, the wells' kerbs, the gates' leaves, the cut blocks, the hollow's
boulders, the fires' benches): 71 rows; and rules for the strewn things beside the trees'
(the trees' draw and keep): rocks on the slopes, in the woods and the meadows, ground cover
in the meadows, the woods, on the banks and the verges, haystacks on the crop terraces, and
the vineyards' rows parallel to every third terrace's walls: 29,006 things, 25,286 of them
`detail`, which with the land's 21,433 trees is 50,439 of the 65,536 a zone may place by rule.
A script of its own counts the table by place and model and finds none inside a solid, a way,
the water or another thing (and four faults planted in it, each).

**Every light has its thing** (the valley's look, 4.5): the shrine's candle, its `gm_flame`
of 0.5 at the wick (8 units out, 4 right, 46 up, turned with the yaw), where the land's stood
10 over the bowl; the beacon's basket under the watch tower's flame of 2, raised on its legs over the parapet so that it shows from the road (the flame 64 up, where the land's stood 40 up); the camps'
tripods over their fires.

**The pines' far crowns, made** (the architect's answer of 2026-12-25 to W12b: the pine's
four lumps read bulkier than a slim tiered pine and round from 300 m). A hull of directions
from the needles' middle rounds a cone into a pear whatever its rings (four of eight, five of
six were baked and looked at: broad-leaved lollipops on poles); so a conifer's crown is
three stacked seven-sided cones on a leaning six-sided trunk, the blocked-out pine's form
(14.6c), fitted to the pine's needles as its own `.glb` holds them: each tier's foot at a
height of the needles' profile, its radius the 90th percentile of their distance from the
trunk's line there, its middle theirs; painted flat in the needles' colour, no occlusion,
opaque and one-sided, 56 triangles (`conifer_crown`, `PINE_CROWNS`). `pine_a` and `pine_b`,
which the old maps stand at their own size, have crowns in that space, so that the land may
stand them with `pine_c` on the slopes. Set as the broad crowns are (LOOK.md 16.8), at seven
heights, front-lit and back-lit: area within 1.2 % of the tree's at 0.9, 1.0 and 1.1 of the
distance, light 0.975 to 1.01 of it on the mean of the two lights (each light 0.92 to 1.04;
`pine_a` back-lit is the 0.92). Size and gain: `pine_a` 0.956 / 0.951, `pine_b` 1.083 /
0.915, `pine_c` 1.0 / 1.0. **A flat crown's light moves in steps**: its 64 atlas is one
colour a tier, which BC1 stores in 5:6:5, about a tenth of luminance a step at these greens
(`pine_a` at a gain of 0.951 gives 0.979 of its tree's light, at 0.971 1.096); the gains are
the nearest step. `pine_c_crown` went from 3,683 to 2,583 bytes (BC1), 3,655 to 2,402 (ETC2).

**Measured** (`gm-tools art build`, the worktree's tip on its branch): desktop **4,030,783 →
4,635,687 bytes** (+604,904), phone **59 → 81 models, 3,265,920 → 3,735,994** (+470,074;
seven of the new are `detail`, never fetched by a phone). No map wears them yet, so no first
session's share moves (`budget check`, by wear). In the game's renderer the crane reads as
a crane to about 300 m, as a line at 600 m and a speck at 950 m (its members are under a
pixel there), so from the start of the Dungeon Road the road's mark is the quarry, not the
crane.

Rejected: a hulled crown for conifers (above); a second signpost (the town's `sign_post` and
`sign_arm` read on land, seen at the rest places); a bell (the generated `bell` at 2 is in the
belfry); `Clover_1` (lost in the grass at its size) and `Plant_7_Big` (the kit's purple), for
`reeds` and `pebbles`; a crane as the land's volumes drew it, a post and a level arm with a
rope hanging from its end (it read as a gallows); stepping stones (no place of the land
fords the stream), a lean-to (the tents serve both camps), the herb garden's beds (the land's
solids, with ground cover), a dry-stone wall's end and the mill bridge's rails (the land's
walls and parapets are solids that read as walls; see the landmarks' pictures, the package's
log); a fire under the tripod in the model (the fire is the map's flame, as `campfire_logs`'s).

### 14.6f The valley's buildings (2026-12-26, G1)

The starting valley's buildings stood as the land's flat-coloured boxes (white walls, a red
gable) beside its three textured pieces. Each is now a model of the pack standing **over its
box**: the box stays the land's collider and casts the baked shadow, painted `unseen` (the
land's palette key for colliders not drawn); the model is what is drawn. So a building's row
has no boxes and `blocks = false`, and nothing about collision changed. A house's origin is the
box's middle; +X is the box's `len` (the ridge), +Y the side its door is on; its foot is a
plinth of field stone under its floor (0.6 to 1.5 m, under the lowest ground of its footprint),
so that it stands on a slope as the box does. The gate, the arch, the bridge and the Dungeon's
front are one model over several boxes, their origin the opening's (the deck's) middle; a watch
tower's top is its box's top, where the dressing's beacon stands. Which boxes each model stands
over, with its height, yaw (the box's, or that turned half round to put the door to the yard,
the Green or the court) and scale, is a table of the land's kept with its corrected tables
outside the repository (the buildings), in the dressing's form; its `hides` names the boxes'
solids (`part at x y`, a part's name may hold "; "), which stay solid: unlike the dressing's
`replaces`, they are not dropped. The Dungeon's dark mouth is not hidden: the front's opening
shows it.

Made by recipe (`valley_houses`): walls, roofs, doors, windows and timbers as faces and blocks
in the game's axes, textured from the village kit's whole sheets, which repeat across their
edges (plaster, field stone, clay tiles at a fixed size a metre, so stones and tiles keep their
size on an 18 m wall), and from bands of the trim sheets (boards, straw), the land's own tiles'
sources. Thatch is two courses whose straw is shaded band by band down the slope (a course
every 0.8 m read as boards). The models over 8 m high are stored at half and placed at 2; the
byre, the lodge, the butt and the crates are at their own size. No code changed.

| Model | Over | What | Triangles, atlas | Bytes BC1 / ETC2 |
|---|---|---|---|---|
| `cottage` | houses 1 to 8 (10 by 7 m) | plaster on field stone, red tiles, shutters | 1,206, 512 | 144,417 / 129,663 |
| `cottage_b` | the same, beside a `cottage` | field stone, a jettied timber frame, darker tiles | 1,742, 512 | 145,657 / 130,127 |
| `farmhouse` | the farms' houses (12 by 7 m) | field stone, a jettied timber frame, red tiles, two chimneys | 2,342, 512 | 157,251 / 141,618 |
| `byre` | the farms' byres (10 by 6 m) | field stone under thatch, a stable door (at its own size) | 954, 256 | 52,437 / 51,068 |
| `barn` | the farms' barns (18 by 9 m) | dark boards and battens on field stone under thatch, great doors | 1,906, 512 | 140,182 / 122,653 |
| `mill_house` | the mill (12 by 9 m) | field stone, dark boards, thatch; a hoist; the wheel's bearing on -Y (placed half round from its box, the door to the yard) | 1,680, 512 | 142,679 / 125,841 |
| `gatehouse` | the monastery's gate: both towers, their roofs and the beam | two towers of dressed stone, corbelled cornices, slate pyramids, a segmental arch under the head; its origin the opening's middle | 1,128, 512 | 135,388 / 127,343 |
| `watch_tower` | the two passes' towers and parapets | dressed stone gone grey, a parapet on corbels, low merlons (the dressing's beacon shows over them from the road), a shut door to the valley; its top the box's top | 724, 512 | 130,412 / 123,048 |
| `dungeon_front` | the Dungeon's door's front: its piers and the block over the opening | the Dungeon's dark stone (the `dng_block` tile's grade), a round arch of voussoirs dark and pale by turns and a keystone, dark pilasters, a cornice, a crown with a blank tablet; the opening left open onto the land's dark mouth | 298, 512 | 122,656 / 112,262 |
| `mill_bridge` | the mill bridge's deck and parapets | dressed stone, the deck paved with field stone at the deck's walked top, coped parapets, a flat arch of 14 m with voussoirs springing at the water, abutments into the banks | 202, 512 | 123,554 / 117,660 |
| `range_butt` | the Training Yard's butt | three courses of straw bales across its face (to the targets), earth and turf over and behind, posts at its ends (at its own size) | 396, 256 | 40,206 / 38,059 |
| `crate_stack` | the crouch course's crates | four of the village kit's crates in a block whose top is the box's (a crouched jump lands on it; at its own size) | 920, 256 | 48,900 / 46,711 |
| `street_arch` | the arch over the heart's street: its piers and beam | dressed stone, plinths, imposts, a segmental arch with pale voussoirs under the beam, a coping and a raised block; its origin the opening's middle | 202, 512 | 122,937 / 112,660 |
| `porter_lodge` | the porter's lodge (8 by 5 m) | pale plaster on field stone under slate, its door to the court near the gate (at its own size) | 468, 256 | 43,390 / 41,978 |

Measured (`gm-tools art build`, on main merged, whose broad trees were built again the same
day): the 14 models are 1,550,066 bytes on a desktop and 1,420,691 on a phone; desktop
4,582,082 → 6,132,148 bytes, phone 81 → 95 models, 3,682,837 → 5,103,528; the pack is 115
models of 128. No map or land wears them yet, so no first session's share moves. Looked at in
the real client on the valley's generated land, the boxes painted unseen and the models placed
by the table (the package's pictures): a farmstead reads as one from 140 m, two cottages side
by side are not copies, a front at 5 m has its door, shutters, sills and stone course, and the
mill stands with the dressing's wheel against its east wall and its door to the yard; the gate
reads as two towers and an arch from the abbey path (103 m), and the watch towers from their
roads (158 and 196 m); the Dungeon's door from its view (7 m) has its arch over the dark mouth;
the mill bridge is a bridge of stone from the road and from the bank (the bank hides most of
its arch); the Training Yard's butt shows its straw to the archers; from the arrival (V01) the
heart reads as a village round its arch. From 34 m under a tower the beacon's basket is behind
the parapet; the flame stands over it.

A batten or a bar of 5 to 10 cm is under two texels of a hero's atlas: the bake's fill gave
some the colour of the island beside them (the mill's battens took the straw's), so they are 16
and 8 cm. Bands round a tower's corners are on its Y faces only (blocks of two faces
overlapping at a corner left faces in one plane). Rejected: the kit's wall, window and roof
pieces (86 to 4,480 triangles each: a cottage of them is past 3,000); a chimney stack outside a
gable (a body would walk into it: only the box is solid); thatch from the straw's picture alone
(it read as golden boards). Left as boxes, for want of slots (the package's 14): the guest
hall, the infirmary and the monastery's barn (40 by 14 and 36 by 12 m, which a model would
stand over only at a third of its size), the quarry's shelter, the footbridge, the east gate's
and the Gateway's posts, and every wall. The table's rows are meant as places' props
(`gm_prop`), drawn to a prop's reach (LOOK.md 16.3); as a land's instances, the trees' path, a
building would end at seven of its heights, having no far crown.

### 14.6g The monastery whole: the last buildings that were boxes (2026-12-26, G4)

Five of the valley's buildings still stood as boxes after 14.6f: the guest hall, the
infirmary, the monastery's barn, the quarry's shelter and the footbridge; and from inside the
precinct the bell tower (W10 5.9's eleven boxes east of the church) read as a white shaft. They are models now, made
and placed as 14.6f's (their rows in the same table of the land's, kept outside the
repository: the box stays the collider, painted unseen, the model is drawn), in the
monastery's family of the porter's lodge: pale plaster, field stone, slate. **The two halls
stand on a slope the box does not show**: the court is a level area 2.2 m over the guest
hall's floor at its west gable (1.1 m over the infirmary's), and the ground falls 3.8 m
(2.2 m) to their east ends, as the client's land stands a body on it (probed round each
footprint). So each hall's door from the court is in its west gable at the court's level,
its second door where the ground meets its floor, its lower windows only where the ground is
under them, and its plinth reaches under the lowest ground of its footprint (2.6 and 1.7 m).
At 40 m they are stored at a third (a model reaches at most 256 units from its origin) and
placed at 3; their atlas of 512 covers about five times a cottage's surface (a texel twice
as wide), so they are softer close by.

| Model | Over | What | Triangles, atlas | Bytes BC1 / ETC2 |
|---|---|---|---|---|
| `guest_hall` | the guest hall (40 by 14 m) | a storey of field stone (an undercroft where the ground falls) under a string course, a storey of pale plaster, slate, three chimneys; its door from the court in the west gable at the court's level under a small roof, a door to the yard, a cellar door in the east gable | 2,170, 512 | 152,756 / 140,690 |
| `infirmary` | the infirmary (40 by 14 m) | pale plaster on a course of field stone, buttresses of field stone between tall lower windows, slate, two chimneys; doors to the court (its west gable, at the court's level) and to the yard it shares with the guest hall (placed half round from its box); a tall window and a stone cross at its east end | 2,382, 512 | 160,405 / 150,175 |
| `monastery_barn` | the monastery's barn (36 by 12 m) | dark boards and battens on field stone under thatch, eaves 7 m; two threshing floors, each with great doors to the court (placed half round from its box) and a smaller pair opposite, hay doors in the gables, slits for air; at a third | 2,954, 512 | 157,893 / 141,018 |
| `quarry_shelter` | the Old Quarry's shelter (6 by 4 m) | a hut of dark boards and battens on field stone under thatch, its door to the pit, barred openings (at its own size) | 700, 256 | 45,423 / 41,860 |
| `footbridge` | the footbridge's deck and rails, by the east gate | timber: planks across the deck at its walked top, a beam under each side, posts every 2 m with a handrail and a middle rail, two trestles with braces, sills of field stone in the banks; its origin the deck's middle 3 m under its top; at half | 440, 512 | 122,343 / 98,004 |
| `bell_tower` | the bell tower's eleven boxes: its shaft, its belfry's eight piers, the beam and the spire | pale dressed stone on a plinth, string courses, slits, a door to the church; a belfry of corner and middle piers, two openings a face, showing the land's bell on the model's beam; a slate spire to 42 m; its origin the shaft's middle; at a sixth (43 m high) | 550, 512 | 127,673 / 122,911 |

Measured (`gm-tools art build` on main merged): the six are 766,493 bytes on a desktop and
694,658 on a phone; the pack 121 models of 128, desktop 6,898,641 bytes, phone 101 models
5,798,186. No map or land wears them yet. Looked at in the real client on the generated land
with the table's rows placed as props (the package's pictures): from the court each hall shows
its west gable and its door at the court's level; from the south-east the guest hall's
undercroft and cellar door at the ground, and the infirmary's buttresses, chapel window and
cross; the two yard doors stand at the ground; the barn shows its great doors to the court,
the shelter its door to the pit; the footbridge is a timber bridge from the bank and from its
end (its trestles stand where the stream's banks are, mostly in them); the bell tower stands
over the precinct's wall with its bell in the belfry from 110 m. Beyond a prop's reach the
pictures draw nothing where the tower stood (their boxes are painted unseen everywhere): in
the land the box is drawn far, so from the court (430 m) the tower is still its box.

### 14.6h The forest's models: old trees, kinds by site, dead trunks (2026-12-30, board card TB-205)

What the valley's forest (`docs/WORLD.md` 16, "The forest's count") is grown from beside the
trees of 14.6d, short of its giants: two old trees of 25 to 35 m, three more kinds by site,
two dead trunks and a light bush for the understorey, each living tree with its far crown. 13
rows; the pack is **135 models of `[art] max_scenery_models` 160** (128 until this card, 14.4).

| Model (kit file) | Class | Model: triangles, bytes | Far crown: triangles, bytes BC1 / ETC2 | Height, crown across at scale 1 | Trunk box at scale 1 (units, placed) | Stored at |
|---|---|---|---|---|---|---|
| `oak_old` (TwistedTree_1, grown) | hero | 2,990, 167,554 (14.6k) | 104, 4,350 / 4,413 | 27.9 m, 24.6 m | three stacked as it leans, to 192 (14.6k) | a quarter |
| `ash_old` (TwistedTree_2, grown) | hero | 2,990, 162,441 | 104, 4,218 / 3,982 | 30.0 m, 15.6 m | 72 × 80, to 192 | a quarter |
| `birch` (CommonTree_1, 0.45 of its cards) | 1,500 | 1,489, 62,874 | 72, 3,673 / 3,671 | 12.3 m, 7.2 m | 36 × 36, to 160 | half |
| `edge_tree` (TwistedTree_4, 0.55) | hero | 2,976, 160,498 | 72, 3,677 / 3,476 | 13.2 m, 7.9 m | 40 × 42, to 104 | half |
| `fir` (Pine_2, all) | 1,500 | 1,488, 47,414 | 56 (cones), 2,537 / 2,390 | 14.8 m, 11.5 m | 28 × 28, to 160 | half |
| `snag` (DeadTree_5: its trunk and four limbs) | 1,500 | 688, 37,237 (ETC2 35,365) | none | 14.0 m, 7.0 m | 42 × 40, to 192, and a leaning one to its top | half |
| `log_fallen` (DeadTree_5: the lower 8 m of its trunk, lying) | 1,500 | 272, 24,444 (ETC2 21,862) | none | 7.5 m long, 1.5 m high | two along it, 0.7 and 1.0 m high | half |
| `bush_light` (Bush_Common, 0.4 of its cards, a third larger) | 1,500 | 360, 15,819 | none | 1.8 m, 2.1 m | none: stops nobody | true size |

The 13 are 694,632 bytes on a desktop and 689,596 on a phone; no map or land wears them yet,
so no first session's share moves (`budget check`, by wear). The bark at a body's height is a
texel of 16 cm on `oak_old` and 14 cm on `ash_old` (9 cm on the oak of 14.6d): a 512 atlas
over the bark of a tree twice the size.

- **An old tree is a kit tree grown** (`grow` on a part, `blender-scenery.py`): `height` and
  `spread` times the kit file in its own space, but the bole (below `bole` metres, easing back
  over `ease`) thickened by `trunk` only, about its own line, so trunk and roots stay in
  proportion (the oak's 2.1 m becomes 2.5 m, not 4); each leaf card is moved whole, its middle
  where the grown crown puts it, its size times `cards` (1.32 and 1.25: the oak drawn at twice
  its size had cards twice as large, coarse, not old). All their cards kept. **Stored at a
  quarter**: a third would put a tree of 30 m at 320 units, past `MAX_EXTENT`; a quarter holds
  32 m. A land stands them at four times its rule's scale.
- **Their class is hero**: nine a hectare is a hero's weight nine times, but with 34 ordinary
  trees and 1 dead trunk a hectare (WORLD.md 16) a hectare of forest draws about 102,000
  triangles as models where today's wood of 66 trees draws about 145,000 (the trees' mean of
  2,200, LOOK.md 16.8). An old tree keeps its model to 150 m and an ordinary one to about 100
  m, so a view draws about 57,000 of old trees and 70,000 of ordinary ones near the eye,
  against about 137,000 today. At 1,500 a tree of 28 m kept half its cards or had its bark
  collapsed to shards.
- **Kinds by site**: the birch for wet ground beside the alder (the kit's small round tree on
  its clear trunk, its bark graded almost white); the edge tree, whose crown reaches low (the
  kit's leaning twisted tree; hero for its bark, so placed sparingly among the edge's bushes
  and young trees); the fir for the foothills' slopes, darker than the three pines.
- **Dead trunks** (`pieces`, `below`): a dead kit tree's trunk is one piece and each limb
  another once its corners are welded, so a snag is its trunk and the four largest limbs, and
  a fallen trunk the trunk's lower 8 m, broken (its end ragged and open), lying turned so that
  its bent trunk lies flattest (at most 6 cm stored under it). Light because a model with no
  crown is drawn as itself in the crowns' band too.
- **The crowns**, set as 14.6d's are: at the distance its land changes it to its crown (seven
  of its heights, at most 150 m: the old trees at 150 m, where they are 124 to 145 pixels
  tall), each covers its tree's pixels within 1.1 % and gives its light within 1.1 % on the
  mean of a front and a back light. Size and gain: `oak_old` 1.03 / 0.777, `ash_old` 1.022 /
  0.8, `birch` 1.124 / 0.99, `edge_tree` 1.012 / 0.768, `fir` 1.028 / 0.944. The old trees' have
  six lumps (104 triangles): four read as a hat and a lollipop at 150 m. The fir's are three
  cones fitted to its needles (14.6e). The 13, built twice from empty work directories, are the
  same bytes.

Rejected: the oak drawn larger (a trunk of 4 m and shingles for leaves); a third for the old
trees (too large for the format); a willow from the leaning twisted tree (a scrawny lump: it
became the edge tree); the slim dead tree laid down for the fallen trunk (a snake); crowns for
the dead trunks and the bush (13 rows was the card's line).

### 14.6i The valley's giants: a giant oak and the court's lime (2026-12-30, board card TB-206)

The ten trees of 42 to 50 m that a player steers by (the land's table of giants: one in the
monastery's court, one on the Green, the others on hilltops and in the hearts of the woods),
from two models and their far crowns. 4 rows; the pack is **139 models of 160** (the
Glagolitic stones take at most 19 more).

| Model (kit file) | Class | Model: triangles, bytes | Far crown: triangles, bytes BC1 / ETC2 | Height, crown across at scale 1 | Trunk box at scale 1 (units, placed) | Stored at |
|---|---|---|---|---|---|---|
| `oak_giant` (TwistedTree_1, mirrored, grown) | hero | 2,983, 164,824 (14.6k) | 168 (10 lumps), 5,635 / 5,587 | 45.6 m, 29 m | two, to 306 (14.6k) | a sixth |
| `lime_giant` (TwistedTree_3, grown on a short bole) | hero | 2,986, 169,346 (14.6k) | 168 (10 lumps), 5,567 / 5,566 | 41.3 m, 29 m | 156 × 156, to 252 | a sixth |

**The two habits.** The oak is the kit's broad, gnarled, leaning tree (`oak_old`'s), mirrored
and grown taller than broad (2.75 times in height, 2.22 across; `oak_old` is 1.68 and 1.9), so
that the two oaks do not read as one tree at two sizes. The lime (a broad, dense, rounded
crown on a short thick trunk) is the kit's upright tree with the roundest crown: `grow`'s new
key `low` keeps its bole at 1.6 times (4 m) while the crown above it grows 2.79 times. Tried
and rejected for the lime: TwistedTree_5 (a narrow crown on a trunk leaning 24°); the
CommonTrees (7 to 9.4 m and 1,700 to 4,300 triangles: sparse at six times).

**Stored at a sixth**: 45.6 m is 243 units (a fifth would be 292, over 256). A land stands
them at six times the rule's scale: the oak's 0.92 to 1.1 is 42 to 50 m; the Court Lime's
42 m is the lime at 1.02.

**The bole**, which a body stands against, has three new bake options, each only where a
model names it (every other model bakes to the same bytes):

- `bole = {top, keep, texels}`: corners lower than `top` (the model's metres) are collapsed
  last (`keep`), so the oak keeps 189 triangles below 4 m (a first giant baked without it
  kept 33) and the lime 240; the
  faces below `top` are unwrapped apart and given `texels` (3) times the limbs' texels a metre.
- `island_margin` 0.004 (2 texels at 512, 1 at the second level) for 0.012: the bark's
  islands fill 34 % of the atlas's bark half, where they filled 14 %.
- `ao_distance` 0.5 stored metres (3 m), for 1 (6 m of a tree stored at a sixth).

A texel of bark at a body's height is 6.1 cm on the oak and 5.5 cm on the lime (21 cm
without the options); the limbs' are 18 and 17 cm. At arm's length the trunk reads as a
rounded, rooted, grained trunk, dark at its foot, not as bark in relief. The cure is a second
bark texture for the bole, tiling at 1 to 2 cm a texel: 256 × 256 in BC1 with its second
level is 40,960 bytes, once for both giants, but a scenery model has one material today (a
client card). A 1024 atlas instead is 655,360 bytes of texture a giant, 3.3 times the file
cap of 196,608: rejected. (The trees of 14.6d and 14.6h keep the margin of 0.012; 0.004
would sharpen their bark about 1.6 times at no bytes.)

**The box** (oak's: two since 14.6k): one shadowed box round the trunk to 7.9 m. The roots' tips reach at most
0.51 m (oak) and 0.45 m (lime) past it, all at the ground: a body against the box stands with
its feet at most half a metre into a root's flank, where the root is under 0.6 m high.

**The far crowns** have 10 lumps (168 triangles: ten hulls of 16 and a trunk of 8), fitted at
seven heights (319 m and 289 m): area 1.001 and 1.007 of the tree's, light 1.007 and 1.008.
With 6 lumps (104 triangles, the old trees') the oak's crown is a cone on two blobs that has
lost the gap on its left, and the lime's is three blobs in an S. At 1 km (the tree 31 pixels
tall) the ten lumps keep the spread, the gaps and the lean. The crown's trunk takes the new
key `line`: its top is on the bark's own line, up to the first lump above it (a crown of ten
lumps has its lowest corner on a lump at its side, and a trunk drawn to it slanted).

**For the developer.** A giant's near band is its model to seven of its heights, uncapped
(319 m and 289 m at scale 1, times the instance's scale), then its crown to 2.4 km; the crowns
are drawn as every other far crown is. The hero rows have no phone build (`oak_old` has none
either): what a phone draws in a giant's place is the client's rule.

**Bytes**: the 4 rows are 338,858 on a desktop and 10,887 on a phone (the crowns). The pack:
139 models (29 hero), 132,245 triangles; desktop 7,947,460 bytes, phone 119 models 6,842,286.

### 14.6j The monastery's Glagolitic stones (2026-12-30, board card TB-214)

The letters cut on the monastery (docs/WORLD.md 16, "The Glagolitic stones"): the 32 letters
of Sveti Ćiril's alphabet round the cloister, one on each arcade pier, and over the church's
west door *iskoni bě slovo* (John 1,1), both in the round hand; in the church Dobrovit's
sentence on a slab and the tablet's curse on the altar's front, and over the bell tower's door
its date, 1097, in the Baška tablet's hand. What each carries, letter by letter, is the
designer's sheet of 2026-12-30 ("Glagolitic sheet: the monastery's five stones, letter by
letter", kept outside the repository), held letter by letter against its sources by a tester;
the altar's *poreče* is cut with six letters, as every edition prints it (the orchestrator's
decision of the same day). `scripts/art/glagolitic/stones.py --check` holds every text to the
sheet's check string and the script refuses to draw one that is not. 13 rows; the pack is
**152 models of 160**.

| Model | Mount; where | Stone (m); letters | Atlas; a texel on the face | Triangles | Bytes BC1 / ETC2 |
|---|---|---|---|---|---|
| `glag_az`, `glag_buki`, `glag_vidi`, `glag_glagolje`, `glag_dobro`, `glag_jest` | wall; the east arcade's six northern piers, on the face to the garth | 0.85 × 0.75 × 0.06; the letter 0.45 high | 128; 7.6 mm | 10 each | 5,872 to 6,343 / 3,930 to 4,687 |
| `glag_plaques_se`, `_sw`, `_nw`, `_ne` (letters 7–12, 13–20, 21–28, 29–32) | ground, the origin in the garth at the plaques' foot; each plaque on its pier's garth face | the same plaques | 256; 11 mm (`_ne` 7.1 mm) | 60, 80, 80, 40 | 23,055 to 24,416 / 15,350 to 17,650 |
| `glag_lintel` | wall; the church's west front, on the door's head | 5.00 × 0.60 × 0.04; 0.335 from the highest point to the lowest | 256, the face in three strips; 7.4 mm | 14 | 23,513 / 17,383 |
| `glag_slab_altar` | ground, the origin on the dais between them; hero | slab 2.00 × 1.00 × 0.08, a letter's body 9.6 cm; the altar's front 2.00 × 1.016 × 0.04, 10.5 cm | 512; 4.0 mm | 18 | 83,819 / 58,153 |
| `glag_year` | wall; the bell tower's west face, a row of the land's dressing | 2.00 × 0.80 × 0.06; 27.3 cm | 256; 8.1 mm | 10 | 21,234 / 11,993 |

**How a stone is made.** No Blender and no kit: `stones.py` writes each `.glb` itself (the
pipeline's container: one mesh, one material, one-sided, metres in glTF's axes) and paints its
atlas. The stone is a pale dressed limestone, its clouds, mottling, grain and pits a hash of
the texel's place, a darker arris round the face. A letter is a groove, painted, since the
renderer has no relief: its floor at 0.3 of the stone, the wall turned from the light (above)
in shade and the wall facing it lit, from the slope of the softened letter. The round letters
are masks rendered once from the font Shafarik (`round.png`, 400 pixels an em; `--round FONT`
renders them again from the font file, which it holds to its SHA-256; the font is not in the
repository). The Baška letters are the strokes of `baska.py`, this project's drawing of the
tablet's forms, its Latin-type O, I, T and M kept where the tablet has them. The same files
give the same bytes: no clock, no random source, the PNG and the JSON written by the script.
After it, `gm-tools art build` and `art check --built` as for every model.

**Where the stones and the sheet part** (each measured on the font or the tables):

- **The plaques are 0.85 m wide, not the sheet's 0.60.** At the sheet's letter of 0.45 m
  (the capitals' common height in Shafarik), Mislite is 0.75 m wide and seven more capitals
  are 0.61 to 0.68 m: the sheet's plaque holds them only at 0.31 m, as its own drawing does.
  The letter is kept and the plaque widened; a pier's face is 1.00 m.
- **A Baška groove is 0.10 of a letter's body, not 0.085**: 9.6 mm on the slab, where one
  pixel at 1080 lines is 8.5 mm at the sheet's farthest reading distance (6 m). Wider closes
  the box of Črv (0.16 of the body inside).
- **The altar's front covers the cloth's drape.** The church's mends turn the altar's cloth to
  the nave, and its front hangs 0.9 m wide down the altar's west face to 0.72 m under its top,
  over the curse. The front stands 0.04 m proud of the block, over the drape, its top 1.6 cm
  over the altar's top so that the drape's fold is behind it: the cloth shows on the altar's
  top and the curse is whole.

**Rows.** The six letters a newcomer's answers light are a model each, so that a prop's
condition can light one. The other 26 are four models of neighbouring piers: a model reaches
at most 256 units on each axis from its origin, which holds four piers in a line or eight
about a corner; each origin is in the garth, where a prop's light is sampled. The slab and the
altar's front are one model (one 512 atlas for the two faces, where two models would have two).

**The lit letters.** `stones.py --lit DIR` writes `glag_<letter>_lit.glb`: the same plaque
with its groove gilded and a warm glow on the stone round it, 3 mm prouder. Props already
show one of two models in one place by a condition (`open:` and `locked:`, the shut gate and
the open one); a lit letter is that pair, the plain plaque for a character who has not
answered and the gilded one for one who has, once a condition `passed:<quest>` exists (a card
of the developer's). It is 6 rows more (19 for the stones, 158 in the pack) and about 37,000
bytes on a desktop. A second texture of the same model was rejected: a scenery model has one
material, so it would need a texture chosen by instance in the client.

**The lit letters in the pack** (2026-12-31, board card TB-222): six rows `glag_az_lit` to
`glag_jest_lit`, written by `stones.py` with the rest (`--lit DIR` writes the six alone). Each
is its plain twin to the unit: the same positions, normals, UVs and indices, byte for byte in
the `.glb`, and the same stone grain (the twin's seed), since the condition draws one or the
other in the same place and nothing may move when one becomes the other; the first form's 3 mm
proud, made to be drawn over the plain one, is gone. "Lit" is painted, nothing else: the same
groove laid with gold leaf and lit as the plain groove is, its floor a deep gold, the wall turned
from the light brown in shade, the wall facing it bright and at its brightest paler, a leaf's
faint grain, the stone round it barely warmed. No emissive and nothing of the client that a
scenery model does not have: a lit letter is an ordinary wall-mounted model of the pack. Tried
first and not kept: the groove filled with flat gold and the stone warmed round it (a yellow
sticker at 3 m), rubbed places in the leaf (dirt), the light read over a softer groove (a
raised letter). In the cloister's light it reads as gold at 12 m and as a cut letter gilded at
3 m (frames kept outside the repository). The 13 plain stones build to the same bytes.
**Bytes**: the six rows are 38,335 on a desktop and 26,657 on a phone (128 atlas, 10
triangles each). The pack: 158 models of 160 (30 hero), 132,667 triangles; desktop 8,264,118
bytes, phone 138 models 7,066,309. Nothing places them yet, so no first session's share moves
(`budget check`).

**Colliders.** None but the slab's (a shadowed box 3 units thick, from the dais to its top):
a body walks past every plaque, the lintel, the altar's front and the date stone as before.
The church's nav grid loses 6 of its 8,070 nodes to the slab.

**Bytes**: the 13 rows are 260,763 on a desktop and 179,648 on a phone. The pack: 152 models
(30 hero), 132,607 triangles; desktop 8,208,223 bytes, phone 132 models 7,021,934.

### 14.6k The trees after the tester's check: trunk boxes, the giants' bark, the bark's margin (2026-12-30, board card TB-234)

The World 3 tester's check of 14.6h and 14.6i on main a478d352 found two trunks out of their
boxes and the giants' boles a smooth dark skirt at arm's length. Measured from each baked
`.glb`: its bark (the atlas's left half) sampled every 3 cm, in slices of 0.25 m, the trunk the
bark connected to the slice below.

- **Boxes.** A body is 32 × 32 × 56 units and steps 18; a jump with the Leap tops about 218
  units over the ground (WORLD.md), so a body reaches 8.56 m at scale 1 (9.5 m at oak_old's
  smallest scale, 9.3 m at the giant's). An axis-aligned box cannot follow a leaning trunk, so
  each trunk is boxes stacked as it leans, each the union of its slices; a body standing meets
  only the lowest, which holds the root flare and the trunk to its top at the smallest scale.
  - `oak_old`: three shadowed boxes, to 2 m, 4 m and the fork at 6 m (scale 1). On main one box
    left the flare 0.9 m out at the ground and the trunk 1.9 m out at 6 m. A standing body is
    held 0.8 m short of the trunk's bark at its chest where the flare reaches that far at its
    feet; the boxes above hold at most 1.3 m of air beside the leaning trunk.
  - `oak_giant`: two, the roots and the upright bole to 5 m, the leaning bole to 9.6 m (on main
    one to 7.9 m, the bole up to 1.1 m out of it above 5 m and the roots 0.5 m out at the
    ground). At most 1.7 m of air beside the bark, at the Leap's heights.
  - No bark of either trunk is outside a box in any slice to the fork. The scenery rows take any
    number of boxes (the snag and the fallen log have two), and so does a prop the land places by
    its design (`dressing.rs`); **the land's trees by rule do not**: `[trees] models` in the
    valley's `params.toml` gives each model one box (`trunk_u`, five numbers), copied by hand from
    its row, and `trees.rs` makes one solid of it. A card that plants these by rule either takes
    the row's boxes (a list in `trunk_u`, a solid each) or the lowest box only, which stops a
    standing body as the trunk does and leaves the lean to a jump or the Leap.
- **The giants' bark in one material.** Three new opt-in bake keys (`blender-scenery.py`; every
  other model bakes to the same bytes, the snag, the oak and the birch rebuilt to prove it):
  `relief` on a part, its base colour times the height its kit's normal map gives (a Poisson
  solve over the tile, a high pass of an eighth of it, the sign that makes the ridges the base
  colour's lighter parts: the kit lights its bark with that map, the game shades a scenery model
  by its vertex normals alone); `uv_scale` on a part, the kit's own coordinates scaled (half as
  many ridges, so that one spans several texels); `aspect` on a model, the islands packed for the
  rectangle they are laid into (the bark half is twice as tall as wide: packed for a square, a
  giant's bark had 8.1 cm a texel round the trunk and 4.3 cm up it; now 5.9 by 5.7, and the
  lime's 5.2 by 5.1). The giants also take their bark a third lighter and their occlusion at 0.4
  for 0.6. **How far it gets**: from a near-black smooth skirt to a grey trunk with broad ridges,
  lighter at its foot; not bark in relief at arm's length. Doubling the bole's texels as well (to
  3.9 cm, the limbs to 23 cm) changed little and was not kept. A 512 atlas over a bole 4 m across
  cannot hold bark of 1 to 2 cm: at 2 cm the bole alone would need about 210,000 texels, the
  bark half has 131,072.
- **What the client's card would need** for the bark at arm's length: a scenery model with a
  second material, a bark picture that tiles over its bole (256 × 256 BC1 with its second level,
  40,960 bytes, once for both giants), in its own UV set (the bole's faces at 1 to 2 cm a texel,
  repeating) or by a world-space projection on the faces below `bole.top`, multiplied over the
  atlas's colour so that the baked shade and grade stay, faded out by 15 m (beyond it the atlas
  alone is right). The format (`gm-model`'s scenery mesh) carries one atlas and one UV set today.
- **The bark's margin**, tried on `oak_old` alone: `island_margin` 0.004 for 0.012. Its islands
  cover 26.8 % of the bark half (13.7 % on main) and its bark at a body's height is 14.6 cm a
  texel round the trunk and 8.4 cm up it (20.5 and 11.8): 1.4 times as sharp; the file 167,554
  bytes (165,417), its crown 4,350 / 4,413 (4,383 / 4,387), rebuilt because it is painted from the
  tree. At arm's length the trunk is a little more grained and still dark and faceted (12
  triangles at a body's height). For the other trees of 14.6d and 14.6h the same option changes
  every one of their `.glb` and `.gmm` files (every bark texel moves) and each file's bytes by
  about 1 %, the textures' bytes not at all; the seven of 14.6d are placed by the land, so their
  bytes in the first sessions' shares and anything that hashes them move with them. Not rebuilt.
  `aspect` would add 1.4 times round the trunk again, at no bytes.
- **The margin and `aspect` on every tree of 14.6h** (2026-12-30, board card TB-236): decided
  for the trees no land places yet; the seven of 14.6d keep 0.012 and no `aspect` until the
  forest's land moves their bytes. `oak_old`, `ash_old`, `birch`, `edge_tree` and `fir` take
  both; `snag` and `log_fallen` the margin alone (they bake to the whole atlas, so `aspect`
  would repack them unturned for nothing); `bush_light` is leaf cards only. The bark at a body's
  height, a texel round the trunk by up it, before and after: `oak_old` 14.6 × 8.4 cm to
  10.9 × 10.7, `ash_old` 18.2 × 9.7 to 9.6 × 9.1, `birch` 6.0 × 2.8 to 3.5 × 3.3, `edge_tree`
  7.8 × 3.9 to 3.8 × 3.7, `fir` 5.6 × 2.8 to 2.9 × 2.8; the islands cover 27 to 33 % of the bark
  half (12 to 27 % before). Their crowns are rebuilt, being painted from them (`fir_crown` is
  made and did not change), and the oak, rebuilt beside them, came out the same. The 17 built
  files change by +8,942 bytes on a desktop and -2,047 in the phone's own files.

**Bytes**: the pack is desktop 7,965,020 and phone 6,860,004 (7,947,460 and 6,842,286 on
main); no placed model changed, so no first session's share moved (`budget check`).

*With the stones of 14.6j (merged beside this part, 2026-12-30):* this part's numbers were taken on
main before the stones. It adds 17,560 bytes to the desktop's pack and 17,718 to the phone's,
so beside the stones' 8,208,223 and 7,021,934 the pack is 8,225,783 and 7,039,652 by sum;
`gm-tools budget check` prints the line as built. (This part was numbered 14.6j on its branch;
the stones' part has that number.)

### 14.6l The kitchen garden's rows: cabbages and herbs (2027-01-01, board cards TB-285, TB-286)

The owner, after playing the starting zone on 2027-01-01: it "feels empty, can we add some crops
there". Nothing grew in the game: the monastery's herb garden was eight beds of bare soil. The
first two crop models are made by `scenery.py` as `vine_row` is (14.6e): four metres of a row
along the model's Y, opaque and one-sided in flat colours on a 64 atlas, so that the dressing
lays rows end to end every 4 m and a bed of them costs what a vineyard's row does.

| Model: what | Triangles, atlas | Bytes BC1 / ETC2 | Stops a body |
|---|---|---|---|
| `cabbage_row`: seven heads 4/7 m apart, each a pale round head in a rosette of dark outer leaves, 0.25 m high, no two alike | 175, 64 | 6,334 / 6,467 | no |
| `herb_row`: seven clumps 4/7 m apart by turns lavender, sage, marigold, chives, soil between them; a row turned about runs the other way (remade the same day, below) | 265, 128 | 14,592 / 14,354 | no |

- **Not detail.** A crop shows at every tier, on a phone too (the reeds and the hives beside them
  are `detail`; a phone shows neither). The land draws a model without a far crown as itself to
  the adapter's crown band's end (2.4 km on a GPU, 96 m on a CPU adapter): a dressing row has no
  reach of its own.
- **The box is the footprint.** Each row has one `shadow_only` box 120 units along the row, so
  that two rows end to end are 8 units apart to the dressing's check (it samples a footprint
  3 units in and calls things within 6 units "inside another thing"), while the leaves of the
  two end plants meet.
- **No face under a plant.** `hull` takes `open_foot`: a plant stands on a bed and is never seen
  from below, so its triangles go where they are seen (a closed foot was a quarter of them).
  Every other model bakes to the same bytes.
- Rejected: the client's cover models (their land instances are not drawn, CONTENT.md 17) and a
  cover kind for crops (hashed spots, no rows, 60 m at most).

**Bytes**: the pack is 160 models, desktop 8,278,086 and phone 140 models 7,080,420 (main:
158, 8,264,118 and 138 models 7,066,309); nothing a first session's map wears changed (`budget check`).

*The herb row remade (the same day, TB-285).* The tester, close up: the first form's faceted
mounds read as "crumpled faceted blobs that could pass for mossy rocks", its flowers as flat
triangles. Each herb now has a shape of its own, the flowers carried over the leaves: lavender a
low tuft under five upright spikes to 0.55 m, purple over their top third; sage a rosette of
seven pale leaves; marigold a bush with three orange flowers on stalks over it; chives seven
upright blades with two lilac heads (in parsley's place). 265 triangles on a 128 atlas with a
margin of 0.02: on 64 and 0.16 the small faces of five colours baked into each other (the
marigolds' flowers grey, the spikes half green).

### 14.6m The pack's cap at 176 (2027-01-01, board card TB-285)

14.6l filled the pack to its cap of 160. The New Year plan (session A, on the owner's order of
2027-01-01 for crops, monks and buildings that can be entered) needs about thirteen more models:
four more crops (beans on poles, a strip of grain, a sheaf, a scarecrow: TB-285), the builders'
yard's timber stack, stone blocks, scaffold and woodpile (TB-290), and a book, a bookcase and a
lectern for the writing room (TB-297). The architect raised `[art] max_scenery_models` to 176
(in `budgets.toml` and `gm-tools`' `MAX_MODELS` together): the thirteen and three kept back.

- **What a model costs a client that does not meet it: nothing.** A model is fetched where a
  map or a land places it; a land client fetches every model of the land's list when it opens
  the land (the crops 6 to 8 KB each on a desktop and a phone alike; `detail` ones not on a
  phone). The first session's shares move only by what its maps wear (`budget check`).
- A land's instances name a model by one byte: 256 stays the format's end.
- Rejected: folding the sheaf into the grain (a field reads as one from far by its stooks and
  its scarecrow); 192 or more (no card asks for them; the cap moves again by a dated line).

### 14.6n The garden's and the fields' other models (2027-01-01, board card TB-285)

Made as 14.6l's, opaque and one-sided in flat colours; the pack is 166 of 176 (14.6m).

| Model: what | Triangles, atlas | Bytes BC1 / ETC2 | Stops a body |
|---|---|---|---|
| `bean_row`: four metres of runner beans, five A-frames of crossed poles 0.8 m apart, each grown over by two rounded lumps of leaves to 1.7 m, scarlet flowers, the poles' tips over them | 515, 128 | 18,199 / 18,034 | no |
| `grain_strip`: eight metres of standing grain 2 m across and about 1 m high, its sides faceted a metre at a time in two bands (the stalks darker under the gold), its top rising and falling, ears ragged along its edges; strips lie side by side | 280, 64 | 8,461 / 8,533 | no (a body wades through) |
| `sheaf`: a stook of six sheaves tied at the waist, stood leaning together, 1 m high | 150, 64 | 6,119 / 6,288 | no |
| `scarecrow`: a post 1.9 m high, its arms along the model's Y, an old habit, straw at the cuffs, a sackcloth head, a straw hat | 168, 64 | 5,606 / 5,656 | its post (clip) |
| `barrow` (`detail`): a wheelbarrow of planks, its wheel to +X, three cabbages in it | 190, 64 | 6,161 / 6,307 | no |
| `basket` (`detail`): a round wicker basket heaped with herbs and marigolds | 38, 64 | 2,370 / 2,383 | no |

- The bean row's first form (one cone of leaves a frame, a ridge pole) read as a hedge of
  cypresses, and its thin ridge pole baked green on a 64 atlas: two rounded lumps a frame, no
  ridge, a 128 atlas with a small margin.
- The grain strip is eight metres, not four, so that a field of a hectare (board cards TB-288,
  TB-289) is about 625 of them, not 1,250.
- Not detail: the four crops show on a phone; the barrow and the basket are the yard's small
  things (as a bucket or a sack are).

**Bytes**: the pack is 166 models, desktop 8,331,960 and phone 144 models 7,125,641.

### 14.6o The builders' yard at the church (2027-01-02, board card TB-290)

The story has the Templars burn the church's roof this winter and the prior set the brethren
building; the mason and the carpenter stand before the west front. Two models by `scenery.py`
for their yard, of the kits' sheets (timber, bark, planks, stone) rather than flat colours: a
yard's timber reads by its grain. The crane and the cut stone are the Old Quarry's (14.6e).

| Model: what | Triangles, atlas | Bytes BC1 / ETC2 | Stops a body |
|---|---|---|---|
| `timber_stack`: squared beams 5 m long along the model's Y, five, four and three in three layers on three dark bearers, two boards on top, fresh sawn (paler than old wood), their sawn ends darker; 0.96 m high | 492, 128 | 18,453 / 18,180 | its box (shadowed) |
| `scaffold`: a mason's scaffold against a wall, two rows of pole standards 1.4 m apart along 6 m of it (the model's Y), ledgers, putlogs into the wall and a deck of three planks at 2, 4 and 6 m, a rail over each deck, braces zigzag across its face (+X), a ladder to the first deck at its +Y end, two dressed blocks on that deck, a mortar tub with a hoe before its middle bay; the wall 0.9 m behind the origin; 7 m high | 808, 256 | 49,065 / 48,854 | one clip over its poles and decks to its top, the monastery's cap over that (WORLD.md 16) |

- Not detail: both show on a phone.
- Rejected: a new model for the cut stone (the quarry's `cut_blocks` is the same stone, and
  the yard's stone comes from there); a flat-coloured scaffold (poles of one colour on a 64
  atlas read as pipes).

- Seen end on, beams of one tone read as a pile of ashlar (the first bake, orange, as bricks):
  each sawn end is its own thin face a shade darker.

**Bytes**: the pack is 168 models of 176, desktop 8,399,478 and phone 146 models 7,192,675.

### 14.6p The court's firewood (2027-01-02, board card TB-290)

The outer court's buildings read as used from outside by what stands at their doors: the
kits' barrels, sacks, crates and benches, and firewood, which no model was.

| Model: what | Triangles, atlas | Bytes BC1 / ETC2 | Stops a body |
|---|---|---|---|
| `woodpile`: split logs stacked against a wall, 2.3 m along the model's Y and 1.25 m high on two log rails, seven courses of log ends to the front (+X) and the back, each a hexagon of the timber sheet in one of four tones, a post at each corner, a cover of two boards sloping to the front; its back 0.45 m behind the origin | 828, 128 | 23,982 / 23,397 | its box to the cover (shadowed) |

- The log ends are faces proud of a dark core, not logs: a stack of 88 round logs was over
  the 1,500 triangles.
- Rejected: stacks of `log_seat` (a campfire's seat on two stones reads as a seat).

**Bytes**: the pack is 169 models of 176, desktop 8,423,460 and phone 147 models 7,216,072.

### 14.6q The wayside cross (2027-01-02, board card TB-290)

| Model: what | Triangles, atlas | Bytes BC1 / ETC2 | Stops a body |
|---|---|---|---|
| `wayside_cross`: a cross of pale dressed stone on two square steps (1.3 and 0.9 m) and a socket stone, its shaft 0.24 m square to 3.3 m, its arms 1.2 m across at 2.45 m along the model's Y, so that it faces +X | 60, 128 | 9,287 / 8,505 | its steps and its shaft (shadowed); the monastery's cap over the shaft (WORLD.md 16) |

- Rejected: the `shrine` (the valley's rest places' sign: a cross on the way is not a rest
  place) and a wooden crucifix under a small roof (a roof is a top a body stands on).

**Bytes**: the pack is 170 models of 176, desktop 8,432,747 and phone 148 models 7,224,577.

### 14.6r The writing room's models: a lectern, a writing desk, a bookcase, books (2027-01-02, board card TB-297)

Made as 14.6l's, opaque and one-sided in flat colours (dark and warm wood, parchment, six
leathers); the pack is 170 of 176 (14.6m). Placed in the cloister's piece only (its writing room
and library), so the land's instances do not change.

| Model: what | Triangles, atlas | Bytes BC1 / ETC2 | Stops a body |
|---|---|---|---|
| `lectern`: a reading stand 1.2 m high, a cross foot and a post, its board sloped down to the reader (+X) with a lip, a book open on it | 96, 64 | 3,563 / 3,586 | its post and foot |
| `writing_desk`: a scriptorium's desk for one, its top sloped down to the writer (+X), a ledge with an inkhorn and a quill, a book open on it; its stool before it | 212, 64 | 5,909 / 5,963 | the desk (the stool only shadows) |
| `bookcase`: a press 1.2 m wide, 0.36 m deep and 2.2 m high, five rows of books on its shelves, about a hundred, their spines to +X, a gap here and there | 1,152, 128 | 30,973 / 30,626 | the press |
| `books` (`detail`): three books lying one on another and a fourth open beside them | 108, 64 | 3,958 / 4,046 | no |

- A bookcase's rows end on a count of books (the next that would not fit), never on a width
  left over; the books' widths, heights, depths and leathers run by turns from short tables, so
  that two rows differ and the model is the same bytes each time.
- Rejected: presses and desks as brushes of the piece's table (a press of shelves and a hundred
  books is hundreds of brushes, and the bake pays for every face); one model of a shelf's row of
  books set into brush presses (more rows to place, and the same triangles).

**Bytes**: the pack is 170 models, desktop 8,376,363 and phone 147 models 7,165,816. With 14.6o to 14.6q merged beside them (2027-01-02), 174 of 176, desktop 8,477,150 and
phone 151 models 7,264,752.

### 14.6s The grain and the scarecrow remade (2027-01-02, board card TB-329)

The tester of TB-285's tip, with somebody who was not told: the grain strip read as "one
solid, flat yellow wall with a few spikes; looks like a box, not wheat", from 10 m as "flat
yellow slabs at different heights", and from the walk beside bed 8 it stood over a body's eye;
the scarecrow as "a thin dark post with a small round head, no arms".

| Model: what | Triangles, atlas | Bytes BC1 / ETC2 | Stops a body |
|---|---|---|---|
| `grain_strip`: eight metres along the model's Y, 2 m across, four rows of tufts 0.44 m apart, each tuft three thin stalks leaning out from its foot, two under a ripe ear, 0.65 to 0.85 m high, no two tufts alike, the soil between them | 1,080, 128 | 43,023 / 43,756 | no (its box the footprint) |
| `scarecrow`: a post 2 m high and a crossbar 1.7 m wide, an old coat of faded brown to the knees with a blue patch, sleeves 0.2 m thick along the bar, straw at the cuffs, a sackcloth head, a broad straw hat; 2.2 m | 180, 64 | 5,963 / 6,033 | its post (clip, to 2 m) |

- The grain is on a 128 atlas with a small margin: three colours of many thin faces bleed on 64
  (14.6l's trap). Its sides and top are gone: from far a field reads by its gold and its
  stooks, from near by its stalks.
- Rejected: fruit on the orchard's trees (the orchestrator, the same day: `orchard_tree` has 12
  triangles to spare of its 1,500, a hero's budget is not for a model that stands a thousand
  times, and the story's present is the winter before Lent).

**Bytes**: the pack is 170 models of 176, desktop 8,467,666 and phone 148 models 7,260,177.

### 14.6t The body of a field of grain (2027-01-02, board card TB-288)

The house's fields (WORLD.md 16) want standing grain over hectares, and the real strip is
1,080 triangles for 8 by 2 m (67 a square metre: a hectare about 675,000). So a field's
standing part is a cheaper stand, laid by the land's fields rule, inside a band of the real
strip on every edge a body comes to.

| Model: what | Triangles, atlas | Bytes BC1 / ETC2 | Stops a body |
|---|---|---|---|
| `grain_stand`: 8 m along the model's Y and 4 m across, four rows along it 1 m apart, each a ridge of stalks 0.7 m across at its foot leaning in to a ragged crest 0.7 to 0.88 m high, eight ears over each crest, the field's soil seen in the 0.3 m between the rows; no straight side, no face under it | 232, 128 | 11,536 / 11,479 | no (its box the footprint, 4 units in from its edges so that stands side by side do not meet) |

- 7.25 triangles a square metre, a ninth of the strip's. The land lays the real strip along
  every edge of a field's standing part, the stands inside it. Its first form (TB-288's first
  commit: a mass 0.6 m high with a ridged top, side walls under a fringe of ears and ears over
  its top, 152 triangles) read, to the card's tester, as "a raised slab with a straight brown
  side wall, like a thick plate laid on the ground" from 5 to 13 m, and inside it as "a yellow
  floor with cones"; in rows with soil between, from inside and from 2 to 13 m it reads as rows
  of grain, faceted; from 30 m on as the field's body (frames kept outside the repository).
- Rejected: one-sided fins of stalks (seen from both sides: twice the triangles, and the TB-329
  strip's first form, "a flat yellow wall"); a `_crown` far model for the strip (a model gives
  way to its crown at seven of its heights, 6 m for grain).

**Bytes**: the pack is 171 models of 176, desktop 8,479,202 and phone 149 models 7,271,656.

### 14.7 Review (Gemini 3.1 Pro, 2026-12-23, over the pipeline and the tools)

Three findings. Taken: `rewrite` could overwrite a box's own `mins` if a box were laid out
over several lines (nothing after a model's `boxes` is a column now, and `art build` fails
if a model's columns could not be written). Not taken: `fetch-sources.sh` asks a file's
size with GNU's `stat` (true; the script is the one shared with the characters' pipeline,
kept the same in both, and every machine that runs it is Linux). Not taken: "Blender's `image.pixels` are linear, so the
atlas is linearised twice and comes out too dark": the bake targets are 8-bit sRGB images,
whose `pixels` are the stored values; measured on `crate`, the atlas's mean is
(108, 73, 39) against the source band's (145, 99, 56), the occlusion's darkening and not a
second curve, which would give (72, 32, 10) before any occlusion.

### 14.8 The fixtures' models: what opens (2026-12-25, ART-3)

A dungeon of doors and chests needs things with moving parts, and nothing in the pack has one:
its door is one mesh, and so is every chest of the generated library (pull request 200). A
**fixture** is drawn as a *body* (what never moves) and *parts* (each rigid, each turning or
sliding about its own origin); a key is a part that stands alone. Every one of them is a rigid
model of its own, of the ordinary scenery class (14.3: 1,500 triangles, a 256 atlas, never
`hero`), so neither the model format nor the renderer learns anything new. What a fixture *does*
is not here: its states, how far a part goes and how fast, what is solid when.

| What | Where |
|---|---|
| the table | `assets/fixtures/models.toml` (its header is the reference) |
| a model, baked | `assets/fixtures/src/<key>.glb` |
| the recipes | `scripts/art/fixtures.py`; what they are painted from: `scripts/art/fixtures/` (`pictures.toml` has the words, seeds and hashes) |
| as the game reads it | `assets/built/content/world/fixtures/<key>.gmm` and `.etc.gmm` |

```sh
PY=$GM_ART_CACHE/venv-*/bin/python      # numpy and Pillow of scripts/art/requirements.txt
$PY scripts/art/fixtures.py             # every model, or the keys named; --check compares
gm-tools fixtures build                 # the .gmm files and the table's measured columns
gm-tools fixtures check --built assets/built/content/world
gm-tools fixtures look chest_plain --angle 0,45,105 --out x.png
```

**The space.** The map's: units, +X the front, +Y the left, +Z up, every part shut. A part's
origin is **on its hinge**, and the hinge is an axis of its own space: `y` for a lid (its origin
the outer back edge of the rim, everything of it at x >= 0 and z >= 0), `z` for a leaf (its
origin the foot of a round hanging post of half its thickness). Opening is clockwise seen from the
axis's positive end, looking back at the origin. A key's origin is the middle of its ring, its
shaft along +X, its bit down. `fixtures check` proves each of these on the models, with the
class's limits, the sources, the credits and the measured columns; `cargo test -p gm-tools` proves
the committed files byte for byte and the way things turn.

| Model | Triangles | Atlas | Bytes, desktop / phone | |
|---|---|---|---|---|
| `chest_plain`, `chest_plain_lid` | 556, 550 | 256, 256 | 19,878, 20,553 / 17,462, 17,588 | the library's `chest`; 25 deep, 39 long, 28 high shut |
| `chest_warden`, `chest_warden_lid` | 556, 550 | 256, 256 | 18,882, 19,631 / 16,020, 16,341 | the same faces in black boards, blood red iron and gold |
| `door_dungeon_leaf` | 730 | 256 | 21,662 / 14,875 | 96 wide with its post, 160 high, 8 thick, the same on both faces: two shut a mouth of 192, one of them turned half round |
| `door_warden_leaf` | 730 | 256 | 22,628 / 17,855 | the same faces in the Warden's colours |
| `door_dungeon_posts` | 64 | 256 | 17,234 / 16,029 | two posts of 32 that narrow the broad stair's 256 to 192 |
| `key_brass` | 262 | 128 | 5,763 / 5,130 | the library's `key_iron`, 15 units long |
| `key_skull` | 300 | 128 | 16,227 / 16,367 | the library's `key_skull` in bone and red, 16 long |

Nine models, 4,298 triangles, **162,458 bytes on a desktop and 137,667 on a phone**, of the
458,752 of `[art] max_fixtures_bytes`. They are charged to the world's share whole, on either
tier: no map names a model of them, but the dungeon, which a first session goes down to, has one of
each. (The share on 2026-12-25 with them: desktop 9,969,122 of 12,582,912, phone 5,449,255 of
6,291,456.) They do not count among `max_scenery_models`.

**How they are made: clean faces, painted from the generated picture.** The first try cut the
generated chest open with solid booleans (its raw mesh is closed, 592,720 triangles, and takes
them well) and decimated the halves. It opened, and at 700 and 500 triangles its rims were ragged, a slit
showed at the hinge, and the back, which no picture shows, was blotched: a scene's eye is two
metres off. So the chest is built of boxes, an arch and hoops to the generated one's own measures, and its
**paint is lifted off the generated picture**: the camera the picture was painted from is known
(7.9's `find_eye`), so a flat patch of it (the side's boards, the arch's, the lock) can be taken
off square and laid on a face. The iron is painted by the script in the picture's own colour.
A repaint of the picture is then the same chest in other colours with no new shape: the
Warden's cost one picture. A door's leaf needs no camera: the painter was asked for it flat from
the front.

**Judged** in the game's renderer inside `dungeon.bsp` at 1920x1080: closed, half open and open,
from two metres and from ten, and the doors hung in all four of the dungeon's mouths. Rays from
seventy-two sides at five angles of the lid look for a back met before a front (backs are not
drawn, so that is a hole one sees through): this found every round bar inside out, which the
pictures had not shown; what is left on the chest is slivers, under two rays in ten thousand, and
on a leaf, the posts and the skull none.

Rejected: `gate_dungeon`, the library's only door (a closed lump with an arch of its own, 3.2 m
high, for mouths of 6 by 5 m); `chest_open` of the library as the opened state (another chest: the
lid would jump); one mesh with a skeleton (a format change for a hinge); the leaf at another scale
for the broad stair (a scale is uniform: 213 high in a mouth of 160); a leaf of 128 there (open, it lies on
the stair's torches); a grey iron key (16 cm of dark iron, a smudge at two metres on the Gate's floor); the
library's `chest_gold` for the Warden (it reads as a present).

## 15. The world's tiles (2026-12-24, the start-phase campaign, WLD-2a)

What the faces of a map wear. Until this section a map's textures were twenty-one patterns
drawn by `gm-tools wad make`, 64 texels a side in a 256-colour palette, carried inside the
`.bsp` and stretched over 64 units each: half a texel a centimetre under bodies with
1024-texel atlases. Now a face names a **tile**, and the client draws the tile from a pack
it reads beside the bundle. Like scenery (14) this is official art a map names by key, not
content: no row of the game's tables names a tile and the hub never sees one.

### 15.1 The files

| What | Where | Made by |
|---|---|---|
| a tile's picture: 512×512 PNG, the source of everything below | `assets/textures/src/<name>.png` | `scripts/art/build.py textures` (15.3) |
| the table: a row a tile (`name`, `span`, `source`, `from`, `licence`, `pixels_sha256`), then `[[alias]]` rows | `assets/textures/textures.toml` | the same script; never edited by hand |
| the stand-ins and the palette | `assets/textures/base.wad`, `palette.lmp` | `gm-tools wad make` |
| the pack: four files a tile and the index | `assets/built/content/world/<name>.gmt`, `.hi.gmt`, `.etc.gmt`, `.hi.etc.gmt`, `world.gmw` | `gm-tools art build` |

- **A name** is a BSP texture name: 1 to 15 of `a-z`, `0-9`, `_`; `sky*`, `clip`, `skip`
  and `trigger` are the compilers' and no tile takes one.
- **The span** is the world units one repeat covers: 64, 128, 192 or 256. It is also the
  side of the tile's stand-in in the WAD, which is how the compilers and the editor know
  it: a texture drawn at scale 1 covers a unit a texel of its stand-in, so `uv = s /
  miptex.width` stays the client's whole rule and a lightmap's luxel stays 16 units.
- **An alias** is a name maps used before there were tiles, with the tile it wears
  (`wall_brick` is `brick_red`). The WAD has a stand-in under the old name and the pack's
  index maps it, so a map that still says `wall_brick` compiles and is dressed. New maps
  use tiles' own names; the generators' surface tables (`town.rs` `surf`, `dungeon.rs`
  `tex`) are the one place each map's choices are written.

`.gmt` (`gm_model::worldpack::Tile`): `GMT1`, the format (1 BC1, 2 ETC2, as models'), the
number of levels, the first level's side, then the levels' 4×4 blocks, largest first, each
half the side of the one before, down to one block. `<name>.gmt` is the **base chain**, 256
a side down to 4 (43,696 bytes); `<name>.hi.gmt` is the one level above it, 512 a side
(131,080 bytes). The `.etc.` files are the same in ETC2. The mips are made in linear light
and encoded by the code that makes models' atlases (`gm_ingest::texture`).

`world.gmw` (`worldpack::Pack`): `GMW1`, the tiles sorted by name, each with its span, its
average colour (sRGB) and the size and SHA-256 of its four files; then the aliases.

### 15.2 What a client draws

A map's texture is drawn from (`gm-client` `world::surface`), in this order:

1. **the map's own pixels**, where the `.bsp` carries them: a map that embeds its textures
   is drawn as it was made, whatever the pack holds. The array is 64 a side, RGBA, as it
   always was. Only `test_room` is such a map (15.4);
2. **a tile of the pack**, by the name or by an alias;
3. a plain blue, for a `sky*` name of a map that says nothing of its air;
4. the magenta checkerboard, with a warning in the log.

A map that wears tiles gets its texture array at the **tier's** side in the **GPU's own
format** (`render::ArrayPlan`):

| Client | Side | Format | Reads |
|---|---|---|---|
| a GPU with BC | 512 | BC1 | `<name>.hi.gmt` over `<name>.gmt` |
| a GPU with ETC2 and no BC | 512 | ETC2 | the `.etc.` pair |
| a GPU with neither, or `--texture-format rgba` | 256 | RGBA8, decoded on the CPU | `<name>.gmt` |
| a CPU adapter (the gates' software GPU, a browser's) | 256 | RGBA8, decoded on the CPU (it samples a compressed texel through a decoder: 15.6) | the base chain alone |
| a phone or a tablet (the page's coarse pointer; `--touch`) | 256 | by its GPU, as above | the base chain alone, always: its art budget is counted without the level above |
| the player's "the world's detail: low" | 256 | by the GPU | the base chain alone |

"The world's detail" in the settings (`world_detail`: by the device, low, high) is the
player's word and holds from the next map that is built; "high" gives a CPU adapter the
512 level too, and never a phone. A browser reads the same files by the same rules, from
the site and behind the frames (WEB.md 4.1): the base chains first, each tile's average
colour until then, and the array is looked at from its second level until every tile's
first has come.

Every layer is first its tile's average colour at every level, then each level of its
files that is there: a file that is missing leaves a flat colour, not a hole.
`--texture-tier base|hi` (the page's `texture-tier`) forces the side, for the gates.
`art::progress()` is what an interface shows of it: files and bytes asked for and here.

### 15.3 Where the pictures come from

`scripts/art/textures.py`, run as `scripts/art/build.py textures` (with `--verify` in the
on-demand `art` workflow): a recipe a tile, from a base-colour sheet of the village kit
(cut, graded, low frequencies flattened so that it repeats without blotches across a
square) or, for the land's straw, bark and leaves, of the fantasy props and stylized
nature kits (15.7), from a photograph of Poly Haven's painted over (a median, a mode, an
unsharp mask, fuller colour: grain gone, shapes kept), or drawn by the script. The archives are rows of
`scripts/art/sources.toml`; the credits are `assets/content/LICENSES.md`, "The world's
tiles"; everything is CC0. `--verify` compares pixels, not file bytes (a PNG's bytes
depend on the zlib that wrote it), and the table's `pixels_sha256` is what `gm-tools art
check` holds each committed picture to.

The direction (LOOK.md 15): one painted family. The kit's own sheets are what its props
are textured with, so the ground, the wall and the barrel on it belong together, and they
sit with the bodies. A photograph goes through the paint filter or is not used.

### 15.4 Maps

`gm-tools map build` compiles a game map with `qbsp -notex`: the `.bsp` carries each
texture's name and size and no pixels. A map whose `worldspawn` says `"gm_embed_textures"
"1"` keeps the stand-ins inside it and is drawn from them: `test_room`, the fixture every
renderer test and `scripts/check-perf.sh` load by itself. `light` reads a texture's colour
for its bounce from the pixels when they are there.

### 15.5 What checks it

- `gm-tools art check` (every pull request, CI's `assets` job, with `--built`): the table
  (names, spans, licences, aliases), every picture against its hash, no picture without a
  row, every source credited; with `--built`, the pack built again from the pictures and
  compared with the committed files byte for byte.
- `gm-tools` tests: the committed `base.wad` is what `wad make` writes.
- `gm-tools budget check`: the tiles a first session's maps wear in the world's share of
  each tier, the rest of the pack on a line of its own (4.1), the number of tiles against
  `[art] max_textures`, and the index as a client reads it.
- `scripts/art/build.py textures --verify` (the `art` workflow, on demand): the pictures
  are what the archives make.

### 15.6 Measured, decided, rejected

**The pack as built** (2026-12-24): 33 tiles. A tile's four files are 43,696 bytes (the
base chain) and 131,080 (the level above it), in each format: 349,552 bytes a tile and
11.5 MB in the repository, beside 5.9 MB of pictures and a 1.7 MB WAD. A desktop is
charged 5,767,608 bytes of it (33 × 174,776: BC1, both files) and a phone 1,441,968
(33 × 43,696: ETC2, the base chain); the index is 5.4 KB. `gm-tools budget check` after
it: the world's share is 10,520,891 bytes of a desktop's 12,582,912 and 6,037,385 of a
phone's 6,291,456 (the maps 2,053,312 and the scenery the rest): a quarter of a megabyte
is left on the phone, which is six tiles. The town wears 23 tiles: 4.0 MB of texture
memory on a GPU with BC1 against `[art] max_zone_texture_vram_desktop`'s 8 MiB.

**Frames and memory, by difference** (the development machine under a dozen builders,
load 28 to 36 for these rows: every figure is two or three times a quiet machine's, so
each is two clients run turn about, five times, the median of a run's median frames, and
the differences are what to read; main is 258ffa2 on its own maps, headless):

| | Main | This | Peak RSS, main → this |
|---|---|---|---|
| iGPU, 1920×1080, town | 1.00 ms | 1.12 | 126.8 → 130.5 MB |
| dungeon | 1.01 | 0.77 | 124.5 → 127.3 |
| arena | 0.69 | 0.67 | 123.6 → 124.8 |
| town with 48 bodies | 2.73 | 2.86 | |
| software GPU, 1280×720, town (`[art] max_software_frame_ms_720p` is 40) | 24.8 | 23.4 | 191.7 → 218.7 MB |
| dungeon | 21.7 | 22.1 | 184.7 → 201.4 |
| arena | 9.6 | 9.5 | 182.6 → 189.8 |
| test room (what `check-perf.sh` renders) | 10.6 | 10.4 | 180.2 → 180.6 |

On a GPU the tiles cost a tenth of a millisecond in the town or nothing, and 3 to 4 MB.
On the software GPU a frame costs what it did, because of the two things below (the
tiles decoded, and the air by vertex there: LOOK.md 14.6); with the air by pixel the
town's frame was 30.1 ms in the same sitting.

**A CPU adapter is given the tiles decoded.** lavapipe has BC1 and samples it a texel at
a time through a decoder: at 720p the town took 52.6 ms a frame from BC1 at 256 a side,
42.2 from the same levels decoded to RGBA8 (the stand-ins of main: 41.3), and the dungeon
56.9 and 45.3. So `render::diffuse_array` uploads RGBA8 where the adapter is a CPU, at the
cost of memory (the town's peak RSS on the software GPU 194 MB from BC1, 224 MB decoded;
`[art] max_rss_bytes_desktop` is 320 MiB). The tier there is the base chain: the level
above it cost another 2 to 5 ms and nobody looks at a software GPU's picture.

**Decided otherwise than planned** (the plan: `campaign/leads/world.md` 3.2):

- **33 tiles, not 34**, and not the same ones: no grass, doors, windows or grate (nothing
  in a map wears one yet); three cloths (the town's banners and awnings needed them).
- **The dungeon's rough rock is the kit's**, the courses at the foot of its trim sheet,
  and not a photograph: the painted slates of Poly Haven read as a photograph beside the
  kit's flagstones. Two photographs remain (bare ground, iron).
- **The palette is not recomputed.** It was to be a median cut of the tiles; the stand-ins
  are for the editor and the compilers, and a new palette would have changed `palette.lmp`
  under the one map that is drawn through it.
- **The pixels are taken out of a map after `light`**, not by `qbsp -notex`: `light`
  reads each texture's colour for the light it bounces, and without them it warned of
  every texture and bounced grey.
- **A map's own pixels win over the pack** (15.2), where the plan had the pack first. A
  map that embeds its textures is then a whole thing by itself: the test room is drawn
  exactly as before this section (64 a side, through the palette), and
  `scripts/check-perf.sh`'s memory did not move (180.3 MB against main's 180.5).
- **The level above the base chain is a file of its own** holding that level alone, so a
  desktop reads two files a tile and a phone one, and nothing is stored twice.

**Sixty-four names** (2026-12-24, the architect, under Josip's delegation): `[art]`'s
`max_textures` went from 48 to 64 names in the pack. The pack has 34 tiles, 47 with the
land's thirteen (`world/valley-tiles`), and the valley's dressing and the City want more.
One map's array stays 32 (`max_zone_textures`) and the memory lines stay, so nothing a
client holds for a map grows; what every client reads more is the index, 150 bytes and the
name a tile (5,622 bytes with 34 tiles, 7,665 with 47), which the world's share of a first
session carries (4.1).

**The index holds 64** (2026-12-24, the architect, under Josip's delegation):
`gm_model::worldpack::MAX_TILES`, to which the client's index (`Pack::decode`) and the
textures table (`Table::problems`, read by `wad make`, `art build` and `art check`) are held,
went from 48 to 64 in the package after the cap's, and gm-model's
`the_index_holds_what_the_art_budget_names` ties it to `max_textures` as
`scenery_limits_match_the_art_budget` ties the scenery's limits: the two move together or the
tests fail. The count is a u16 on disk, so the format did not move and an index written
before reads as it did. Nothing a client holds is sized by the constant: a map's array has a
layer for each name of the map's own texture list (`array_layers`, at most
`max_zone_textures`), the reader's lists take the count the file gives, and the older names
an index may carry stay four a tile (now 256). A map that wears what it wore holds what it
held; each browser build's wasm grew by one byte (the reader's bound takes a second byte to
write: WebGPU 2,065,700, WebGL 4,046,107 on `main` at 21997202), its packed size moved by
brotli's noise (+117 and +449 bytes; `SIZES_ONLY=1 scripts/check-web.sh`), and the native
client did not move (11,868,832 bytes). Rejected: keeping the
constant apart from the cap with a note on the gate's `pack` line ("(an index holds 48)"
until this change), which let the textures line pass a pack whose index a client refuses.

**Not done**: a second, larger-scale layer over the big ground planes against repetition (LOOK.md
15.4: not needed at these spans); normal maps (the kit has them; the renderer has no
light to use them with); the arena's own choice of tiles (its package's).

### 15.7 The land's thirteen (2026-12-24, team World's W9)

The starting valley wants grounds the town never had ("a forest needs tiles that do not
exist yet": the director's order; the rows are team World's look and inventory, W4 2.2).
Thirteen rows of `TILES` follow `grass`, so the pack is 47 tiles of 48 (`worldpack::MAX_TILES`,
`[art] max_textures`). The average is the one the pack's index holds (`world.gmw`, linear
light, as sRGB); the flat colour is W4 5.2's for that ground, what a blocked-out zone wears.
The direction is the picture's axis a mark runs along: on a floor qbsp lays the picture's x
along the world's x and its y along y; on a wall its y is up.

| Tile | Span | From | The recipe | Average | Flat colour | Direction |
|---|---|---|---|---|---|---|
| `meadow` | 256 | drawn | `grass`'s blades in fresher tones over a greener ground, a few clover and buttercups | 107 128 61 | `bo_grass` 112 140 72 | none |
| `field_soil` | 256 | Farm Soil | painted; a furrow every 32 texels (half a metre): a trough and a crest | 104 70 41 | `bo_field` 196 176 104 | furrows along x |
| `field_crop` | 256 | Farm Soil | `field_soil` under a row of green-gold strokes every 64 texels (a metre), on every other crest | 120 109 51 | `bo_field` | rows along x |
| `earth_road` | 128 | Stony Dirt Path | painted pale at the photograph's own 1k (the stones kept); two ruts at a quarter and three quarters (2 m apart: a cart's wheels), packed smooth by a median over 7 and 9 texels; a grassy crown, a few tufts at the edges | 162 142 111 | `bo_road` 176 156 120 | ruts along x; one repeat across (4 m) is one road |
| `mud` | 256 | Brown Mud | painted, darker and fuller than `dirt`, wetter patches | 78 56 33 | none | none |
| `forest_floor` | 256 | Forest Leaves 02 | painted, flattened to 4 % of its low frequencies, dulled toward olive | 96 83 43 | `bo_forest` 76 82 50 | none |
| `rock` | 256 | Rock Face | painted at 1k (the cracks kept), flattened over 14 texels, a cool grey | 136 129 123 | `bo_rock` 138 134 128 | its streaks along y: upright on a face |
| `scree` | 256 | Rocky Trail | painted at 1k (the stones kept), greyed toward `rock` | 153 142 131 | `bo_quarry` 186 180 168 | none |
| `gravel` | 192 | River Small Rocks | painted at 1k, browner and finer than `scree` | 137 120 99 | `bo_quarry` | none |
| `stone_rough` | 192 | village, `T_RockTrim` | the dungeon's rough courses (`rock_rows`) in a warm grey | 135 128 119 | `bo_stone` 140 140 144 | courses along x |
| `thatch` | 192 | props, `T_Trim_Props` | the straw strip, its twine left out, on end as each course's ground; fine straws drawn over it in its own tones; eight courses, a shadow under each, the butts above it pale | 143 118 69 | `bo_thatch` 150 128 80 | straws along y, courses along x (as `roof_tile`'s) |
| `bark` | 128 | nature, `Bark_NormalTree` | the trees' own bark, a notch duller and browner | 103 75 64 | `bo_trunk` 92 72 56 | grooves along y |
| `leaves` | 256 | nature, `Leaves_NormalTree_C` | the leaf cluster stamped 460 times at random turns and sizes over a dark green, the deeper the darker, recoloured to a summer crown, flattened over 24 texels | 55 85 36 | `bo_canopy` 60 84 44 | none |

Meadow, the road, the forest floor, rock, thatch, bark and leaves lie within 20 of their
flat colours in every channel (the forest floor's red 20 over: its litter). `stone_rough` is
warmer than `bo_stone` (blue 25 under). `scree` is 33 to 38 darker than `bo_quarry` and
within 15 of `bo_rock`; `gravel` is browner and darker still. The two fields are far below
`bo_field`: a ploughed strip is brown and a growing one green-gold, and the flat colour is a
field seen from afar at harvest (a grade of `field_crop`, W4 says, not a tile). Mud has no
flat colour.

**Measured.** A tile's four files are 349,552 bytes as before: the thirteen add 2,272,088
bytes to a desktop's world share (BC1, both levels), 568,048 to a phone's (ETC2, the base
chain) and 2,043 to the index (5,622 → 7,665). The pack is now 8,214,472 bytes on a desktop
and 2,053,712 on a phone; `base.wad` grows from 1,749,636 to 2,637,292 bytes (60 stand-ins),
and the repository by 4.5 MB of pack files and 4.7 MB of pictures. No map wears them yet,
so they are in no first session (4.1): `gm-tools budget check` counts them in "the rest of
the world" (3,606,062 bytes on a desktop and 1,184,738 on a phone with them, measured and
not capped until the land's own bytes are known) and a first session's world share moves
only by the index's 2,043 bytes (9,806,734 of 12,582,912 on a desktop, 5,311,658 of
6,291,456 on a phone). Counted as the gate counted until that day, the whole pack to every
first session, they would have taken the share over by 829,884 and 204,940 bytes: that is
why the count was changed first. 47 of 64 names (15.6; the index holds 48,
`worldpack::MAX_TILES`), 56 of 64 models. Built twice, the 189 files of the pack are the
same bytes, and so is the WAD.

**Looked at.** The release client of the day (offline, headless, 1920×1080, on a discrete
GPU) drew each tile on the town as it is built, from a scratch installation whose pack lends
a new tile to a name the town wears at the same span: the Yard's earth (256) for the grounds,
its cobbles (128) for the road, the Arena Road's worn way (128, one road wide) for the road
laid along a road, the Square's paving (192) for gravel, the Yard's wall (192) for rough
stone, the roofs (192) for thatch, the plastered and timbered storeys (256, 128) for rock,
leaves and bark. The pinned Blender drew each tile on a 4 by 4 patch beside a 1.75 m figure
from 2 m and from 30 m at a body's eye, and the pairs that will lie side by side, from the
BC1 level a desktop samples, decoded (unlit; Cycles' samples in place of the client's mips
and anisotropy). What was seen: no seam at native pixels on any of them; meadow and grass
two clear greens, the pasture lighter; the road a cart road with its crown, from 2 m to
35 m; scree grey and gravel brown; the crag lighter at its scree foot; furrows and rows that
read at walking pace and become a brown and a green-gold from afar. Pale flakes and dark marks
of the rock face, and darker streaks the stamps' order left in the leaves, laid a lattice over
a face of 4 by 4 repeats seen from 30 m: both were flattened harder until it went.

**Decided.**

- `gravel` is a tile of its own and not folded into `scree`: side by side they are two
  grounds (a stream bed's brown and rounded, spoil's grey and angular). A zone's 32 layers
  choose which they wear; the valley may leave it out.
- `rock` is Poly Haven's rock face, the fallback W4 named: the nature kit's rock sheet is an
  atlas of painted facets for its rock models, islands with smeared gutters between them and
  one large island of moss, which repeated as a face across 2 by 2 tiles, greyed or not.
- A stony photograph is painted at its own 1,024 and fitted after (`earth(..., stones=True)`):
  at 512 the paint's median takes the pebbles. Every new photograph is fitted wrapped
  (`fit_wrapped`), its edges resampled from the other side; measured, that changes little
  (the step across the edge against the median step inside: 1.26 → 1.20 for brown mud,
  1.01 → 1.00 for farm soil) and is kept because it is the right operation.
- `grass` is now `blades()` called with its own numbers and seeds; its pixels and the other
  33 tiles' are what they were (`textures.py --verify`).

**Rejected.** The kit's rock sheet (above). The rough band at the top of `T_RockTrim` for
`stone_rough`: smaller, more irregular stones, but an atlas region with smeared corners.
The straw strip alone for `thatch`: it read as bamboo blinds and carried its twine binding as
crosses. Ruts blurred (out of focus) or painted by a mode filter (blocks). The leaves and the
rock as they first came (the lattice).

**Not done.** The land's blending of two tiles a triangle and its projection on steep
slopes (the land renderer's: hand-over notes in W9's report; done 2026-12-26, 16 and
WORLD.md 8); a harvest grade of `field_crop`; the valley's choice of its 32 layers (16: the
land's array holds the tiles its table names).

### 15.8 Snow and a stream's water (2026-12-26, G2)

The valley's wear table (LOOK.md 15.5) found two grounds the pack lacked. Plaster
(`plaster_warm`), roofs (`roof_tile`, `roof_slate`), coursed stone (`stone_wall`, which the
church and cloister pieces wear) and planks (`wood_plank`) were there already. Both new
tiles are drawn by `textures.py`, so they need no source. The pack is 49 tiles of 64.

| Tile | Span | The recipe | Average | Flat colour | Direction |
|---|---|---|---|---|---|
| `snow` | 256 | a cool white in soft drifts at three sizes (128, 64, 32 texels), each drift's hollow shaded blue-grey away from the light and its crest lit, a fine grain; flattened over 160 texels, keeping 0.6 | 229 235 244 | `bo_snow` 236 238 240 | none |
| `water` | 128 | teal water with darker drifts, soft ripples every 24 texels along x in a dark and a light tone, 64 pale glints on their crests; flattened over 64 texels, keeping 0.4; opaque | 61 97 110 | `bo_water` 64 104 132 | ripples along x: laid along the flow |

**Measured.** A tile's four files are 349,552 bytes. The two add 349,552 bytes to the pack on
a desktop (8,214,472 → 8,564,024, BC1, both levels) and 87,392 on a phone (2,053,712 →
2,141,104, ETC2, the base chain); the index grows by 309 bytes (7,665 → 7,974) and
`base.wad` by 108,944 (2,637,292 → 2,746,236, 62 stand-ins). No map wears them yet, so a
first session's share moves by the index's 309 bytes. **Looked at**: the release client
drew both on the town lent under names it wears at the same span (the Yard's earth for snow,
the cobbles for water), offline, headless, 1920x1080: the snow reads as snow, with its
drifts and blue hollows under the town's lightmap. A mock of a stream 6 m wide, the water
laid along the flow and lighter where shallow, reads as running water and not as paint.

Rejected: snow with many short wind strokes (it read as scratches); water with hundreds of
glints (it read as rain on glass); a cut-stone, a plaster or a plank tile of the
valley's own (the pack's serve, and the church beside the land wears them).

### 15.9 The country's grounds (2026-12-26, G3)

The country's wear table (LOOK.md 15.6) found four grounds the pack lacked: a moor's
heather, a salt marsh, a reed bed and a chalk cliff's face. Every other kind of the City,
Quarry Hills and the six outer zones wears a tile the pack has, tinted. The four came in two
groups (heather and marsh, then reeds and chalk). The pack is 53 tiles of 64.

| Tile | Span | The recipe | Average | Flat colour | Direction |
|---|---|---|---|---|---|
| `heather` | 256 | dark peat under low bushes (a speckle at 12 texels, seven in ten set) of fine strokes 2 to 4 texels long in olive, rust and a grey-green, purple bloom in three tones over half of them in drifts of 128; flattened over 96 texels, keeping 0.5 | 101 81 75 | `bo_moor` 120 100 112 | none |
| `marsh` | 256 | Poly Haven's brown mud, painted and greyed, under grey-green mats (purslane silver, cord grass olive) cut by two thin winding creeks with dark banks and a sheen of water, a few pans that catch the sky, sea lavender dotted; flattened over 96 texels, keeping 0.5 | 104 110 94 | `bo_marsh` 112 128 108 | none |
| `reeds` | 256 | dense stems 14 to 36 texels long bowed one way, straw and green in drifts of 128, brown heads dotted, dark water deep between; flattened over 96 texels, keeping 0.5 | 139 139 85 | `bo_reeds` 150 150 96 | stems along y: one wind over a bed |
| `chalk` | 256 | Poly Haven's rock face, painted with its cracks kept, made a soft cream white; beds level along x every 40 to 90 texels, a line of small grey flints along every other bed, grey-green stains run down; flattened over 120 texels, keeping 0.6 | 209 206 194 | `bo_chalk` 226 224 214 | beds along x: level on a face |

**Measured.** Each pair adds 349,552 bytes to the pack on a desktop (8,564,024 → 8,913,576
→ 9,263,128, BC1, both levels) and 87,392 on a phone (2,141,104 → 2,228,496 → 2,315,888,
ETC2, the base chain); the index grows by 312 and 310 bytes (7,974 → 8,286 → 8,596) and
`base.wad` by 174,224 twice (2,746,236 → 3,094,684, 66 stand-ins). No map wears them yet: a
first session's share moves by the index alone, the rest of the world by the four tiles.
**Looked at**: the release client drew each on the town lent under a name it wears
(offline, headless, 1920x1080): heather on the Yard's earth reads as low flowering growth
over peat, purple and olive, and not as gravel; marsh in the masters' rings as grey-green
growth with dark water in it; reeds on the Yard's earth as a bed of tall straw and green
stems; chalk on the Yard's wall (whose stone is 192 units, so drawn three quarters its
size) as a white face with its flints in level lines. A mock of the six zones'
ground (the reference country, the zones' air) showed the moor's slope brown-violet to the
Standing Stones and the marsh grey-green and flat to the sea.

Rejected: heather with its bushes in large clumps and wide gaps (the gaps read as puddles);
creeks drawn straight between knots (they read as paths) or pale (they read as roads); a
marsh tile at 8 m (its creeks repeated as a pattern from the road: it is worn at 12 m).

### 15.10 The downs' turf (2026-12-27, G10)

The downs (`bo_downs`: Sea Cliffs' open ground, and under its chalk faces) wore the meadow
tinted up to (1.9, 1.5, 1.45), which came out yellow; the pack's rough `grass`, tried at
the most tint in place of it, came out darker and blotched (G9). They have a tile of their
own. The pack is 54 tiles of 64; the country wears 30 of a land's 32.

| Tile | Span | The recipe | Average | Flat colour | Direction |
|---|---|---|---|---|---|
| `turf` | 192 | grass grazed short over a pale grey-green ground lighter and darker in drifts of 128: blades 4 to 10 texels in three tones (`short_blades`, the ink run past each end), thyme, bird's-foot, eyebright and a few chalk specks dotted a texel wide; flattened over 96 texels, keeping 0.6 | 142 154 102 | `bo_downs` 150 160 96 | none |

**Measured.** The pack grows by 174,776 bytes on a desktop (9,263,128 → 9,437,904, BC1,
both levels) and 43,696 on a phone (2,315,888 → 2,359,584, ETC2, the base chain); the
index by 154 (8,596 → 8,750); `base.wad` by 49,032 (3,094,684 → 3,143,716, 67 stand-ins).
**Looked at** on the release client from three of Sea Cliffs' views (the arrival, the
Beacon road, the downs' edge from River Mouth): the downs read as short pale turf, greyer
and lighter than the fields and meadows beside them, with no pattern at 6 m.

Rejected: the meadow paler still by its tint (a yellower green, not a grey one); the
meadow's own blades (too long for grazed turf).

**The camps' worn ground (2026-12-27, G10).** `bo_clearing` (the valley's two camps'
clearings and Old Forest's Charcoal Clearing, no other ground) wore the meadow tinted
lighter, which read as a bright glade with flowers in it, not as ground a camp or the
burners have trampled. It wears a tile of its own at 6 m; the pack is 55 tiles of 64, the
country wears 31 of a land's 32 (one left).

| Tile | Span | The recipe | Average | Flat colour | Direction |
|---|---|---|---|---|---|
| `worn_turf` | 192 | bare brown earth mottled at 32 texels and dotted with grit, under patches of dull olive turf grazed short (blades 3 to 9 texels in three tones, `short_blades`) over three fifths of it in patches of 40 texels; no flowers; flattened over 96 texels, keeping 0.6 | 117 105 73 | `bo_clearing` 124 132 78 | none |

Measured: the pack grows by 174,776 bytes on a desktop (9,437,904 → 9,612,680) and 43,696
on a phone (2,359,584 → 2,403,280), the index by 159 (8,750 → 8,909), `base.wad` by 49,032
(3,143,716 → 3,192,748). Looked at on the release client in both camps as Designer 1
dressed them (from the Orchard Wood camp's edge and between its standards, and Ridge
Wood's floor) and over the Charcoal Clearing (F01): trampled ground, turf and bare earth
in patches, duller than the wood's edge.

## 16. What the land wears (2026-12-26, the client track, K3)

A land's tiles name a paint of its palette for every cell of ground (its kind) and two for
every solid (its walls and its roof: WORLD.md 14). Until this section each was drawn in its
paint, flat. `assets/content/wear.toml` says what each wears; the native client draws it
(WORLD.md 8, "The land wears its tiles"). Like the world's tiles (15) it is a look and not a
rule of the game: no zone reads it, nothing is sent, and the land's files, its generator and
its pins do not change with it. Its values are the valley's designer's (kept outside the
repository: "What the valley wears", G2), with the pair's own rows beside them.

- **`[[ground]]`**: `kind`, a paint's key (`bo_grass`); `tile`, a tile of the pack by its
  own name (15.1), or `colour`, a flat sRGB colour; `metres`, what one repeat covers (by
  default the tile's span); `tint`, three factors in linear light on the tile's colour (1);
  `macro_m` and `macro_k`, the same tile read again at that repeat, its luminance over its
  mean to that power, held to 0.5 to 1.5, times the colour (none; 1.25), which breaks a
  short repeat's lattice; `soft`, how soft its edge is against another kind (0.12; a
  field's 0.06). Its **flat colour** is the tile's average times the tint, or the colour:
  what the ground wears far off. And (2026-12-26, the country's table, G3): `under`, another
  ground row a cell of this kind wears in its place (the generator's rock and snow cells
  wear the grass under them); `steep`, a wear the steep rule lays over this kind in the
  rule's rock's place (a quarry's pale cut faces; chalk), whose `strata` says how strongly
  the bands show on it (1; chalk 0.5); `keep`, a steep face of this kind keeps its own tile
  (the kinds cut by hand or by water: a bank, a bed, mud), wherever any of a pixel's four
  cells is one.
- **`[[solid]]`**: `colour`, a paint's key; `walls` and `roof`, each a wear as above, with
  `turn`, the picture a quarter turned (a plank's boards upright on a wall).
- **`[rule]`**: `open`, the kinds that are open ground (the grass, the hills), drawn in
  their own wear below a line and in the ground row `high` above it (`high_from_m` over
  `high_over_m`, moved by `high_noise_m`); `wet`, the kinds darker low down (the flats),
  times `wet_tint` under `wet_from_m` over the sea and their own from `wet_to_m`;
  `rock`, the ground row the steep takes, from `rock_from_deg` over `rock_over_deg` (moved
  by `rock_noise_deg`), banded every `strata_m` of height; `snow`, the row the high takes,
  from `snow_from_m` over `snow_over_m` (moved by `snow_noise_m`), off faces steeper than
  `snow_off_from_deg` over `snow_off_over_deg`. A `[[land]]` row (`name`, a land's
  directory name) replaces the heights and slopes it names for that land. A land's name is
  its directory's, as a zone names it (WORLD.md 8); a copy of a land under another name
  takes the general rule, and when a land's own row matters the manifest should say the
  name (the review's RV4, F6: none does today).

A paint the table does not name is drawn as before, in its paint, and so is a wear whose tile
the pack lacks. **`gm-tools content check`** refuses with a sentence: a tile that is not a row
of `assets/textures/textures.toml` (an older name too: the table names tiles by their own), a
key that no land's palette (`assets/land/*/palette.csv`) has, a key named twice, a wear with
both a tile and a colour or neither, a repeat or a macro outside 0.25 to 256 m, a tint or a
macro's power outside 0 to 4, a softness outside 0.01 to 1, a flat colour with a repeat, tint,
macro or turn, a rule that names no ground row, or whose numbers make no slope, height or
noise, and a land whose palette (or the lands' together, as the first build is one land)
would wear more tiles than its array holds (32: the review's RV4, 2026-12-26; the country
wears 25 today). The native client takes the table in when it is built: its build script reads it with
gm-content and writes it encoded (bitcode), and the client decodes those bytes, so it links no
TOML reader (2026-12-26: with the reader linked the client grew by 248,160 bytes more).

**Not drawn yet of the designers' tables** (each its package): a way in its own frame from
its per-node distance (the road wears its outer ground, `dirt`, until then); a field's rows
along the contour; a wood's edge from its weight over 3 by 3 cells (a softer edge stands in);
a kept kind's own tile projected along the three axes on its steep face, and the banks'
(from above until then); the sea's tint by its depth (it wants the bed's height under each
pixel of water: with the water's own part); the rows of the six outer zones' kinds, which
no land's palette has yet (peat, a beck's bed, charcoal, reeds, chalk, the woods' shells,
brick, white plaster, the lamp, the flag);
a cottage's plinth of dry stone; the stream as a ribbon of the water tile (15.8).

Rejected: the TOML read by the client at run time (the reader's bytes, above); the table in
the bundle's manifest (a format change and a content version for a
table only the native land reads; it moves there with the land's browser build); the wear in
the land's files (one table serves the pair and the valley, whose palettes share their keys);
a wear read from the palettes' `tile when dressed` column (prose for people; some rows name
two tiles).

2026-12-27, G14: two ground rows for the Training Yard's worn ground (WORLD.md 16, LOOK.md
15.5): `bo_trodden` the yard's `dirt` darker, `bo_yardturf` the camps' `worn_turf`; no tile
more (the country still wears 31 of 32).

2026-12-27, G16: two ground rows for the six zones' open land (WORLD.md 17): `bo_lakegrass`,
Lake Country's, the meadow tinted deeper (0.72, 0.95, 0.62); `bo_saltgrass`, Salt Marsh's dry
land, the meadow tinted greyer and paler (1.6, 1.3, 2.0; at 1.25 to 1.5 it stayed the meadow's
green); both in the rule's open kinds (rough above 370 m) and each a cover row (section 17); no
tile more.

## 17. The ground cover a client grows (2026-12-26, the client track, K8)

`assets/content/cover.toml` says what grows on a kind of ground round the eye (WORLD.md 8,
"Ground cover grown round the eye"): the models it grows (the pack's detail scenery, each
with its scale's range), and for each kind its models' shares of the count, its things a
square metre at the feet (to `feet_m`, 8 m), at `mid_m` (30 m) and where it is gone. The
values are the designer's (G5, "Ground cover grown round the eye: what grows where", kept
outside the repository); the scales are the land's strewn rules' of that day. Read by
gm-content (`cover`), encoded at build time by gm-client's build script as the wear table
is, and held by `gm-tools content check` to the lands' palettes and to the pack's scenery
(a model of tier `detail`). `on` is the switch: false while the land strews the same models
(the generator's commit takes them out of its rules; then it turns true). Rocks, haystacks,
vine rows and reeds at a bank stay placed by the land. Rejected: the table in the bundle's
manifest (as for the wear table, the native land alone reads it). 2026-12-26, G9: `on` is
true, the valley's three rules of ground cover having left the land (WORLD.md 8, "The switch
turned"); the table is not in the bundle, which did not change.
Later that night (G9): the values tuned by pictures (WORLD.md 8, "The table tuned by
pictures"): every ground kind of the palettes a row or named bare in the table, `feet` equal
to `at_30`.
2026-12-27, G10: the downs grow a tuft here and there, flints and a few flowers at a third of
the density (0.1 a square metre), on their new turf (15.10): a tuft is 0.6 to 0.9 m high and
stood as long grass on grazed ground.
The same day: the camps' clearings and the Charcoal Clearing grow half the tufts they had
(0.05 a square metre, tufts and stones), on their worn turf (15.10).
The same day, G14: the Yard's thin turf along its walls grows tufts and stones at 0.04 a
square metre; its hard-trodden earth is bare (no row).
