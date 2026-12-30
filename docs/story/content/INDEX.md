# Index (story content 5, v0)

The counts, what has to be newly made, the smallest slice that plays, where the content
departs from the chapters, and the questions left for the director. It indexes the seventeen
files beside it: BESTIARY.md, BOSSES.md, PEOPLE.md and QUESTS.md, the second round's two,
GRAPH.md and SLICE-QUEENS-VALE.md, and the third round's eleven build sheets: one for each
other land, and three more for Gvozd, the year and the rest of the Vale.

Status (2026-12-25): v0, the content lead's, brought up to date after the third round
(section 13). Nothing is built beyond the seven creatures, the Warden and the townspeople's
stalls that the game already has. Counts were taken by script from the files as they
stand; where a count is a reading and not a tally, it says so.

How to read it: sections 1 and 2 are numbers. Section 3 is the build list. Section 4 is one
land, end to end. Sections 5 to 9 are for the director. Section 10 is the echo names.
Section 11 is what the second round changed. Section 12 is what is still unfinished.
Section 13 is what the third round made: a build sheet for every land.

## 1. The eighteen files

| File | What | Entries | Words | Game strings |
|---|---|---|---|---|
| BESTIARY.md | creatures, by host | 166 | 26,900 | 331 |
| BOSSES.md | bosses and events, by land | 55 | 18,600 | 134 |
| PEOPLE.md | people to talk to, by place | 128 | 11,800 | 289 |
| QUESTS.md | quests, in chains, by land | 225 | 34,100 | 676 |
| GRAPH.md | what each quest needs and what it opens | 225 rows | 7,800 | none |
| SLICE-QUEENS-VALE.md | one land as rows to type: the Vale's smallest set | 59 rows, and 2 that can wait | 11,900 | 268, by key |
| SLICE-QUARRY-HILLS.md | The Quarry Hills, whole, as rows to type | 78 rows | 15,400 | 362, by key |
| SLICE-SALTMARSH.md | The Saltmarsh, whole, as rows to type | 59 rows | 12,200 | 289, by key |
| SLICE-MIRINE.md | Mirine, whole, as rows to type | 55 rows | 12,100 | 253, by key |
| SLICE-PERUNS-BROW.md | Perun's Brow, whole, as rows to type | 79 rows | 15,300 | 362, by key |
| SLICE-UNSWORN-SHORE.md | The Unsworn Shore, whole, as rows to type | 58 rows | 12,600 | 276, by key |
| SLICE-PONOR.md | The Ponor, whole, as rows to type | 68 rows | 14,800 | 330, by key |
| SLICE-FIVE-CHURCHES.md | The Five Churches, whole, as rows to type | 48 rows | 10,900 | 250, by key |
| SLICE-POMER.md | Pomer, whole, as rows to type | 73 rows | 13,100 | 383, by key |
| SLICE-GVOZD.md | Gvozd, whole, as rows to type | 16 rows | 4,900 | 86, by key |
| SLICE-THE-YEAR.md | The year, whole, as rows to type | 8 rows | 4,400 | 54, by key |
| SLICE-QUEENS-VALE-REST.md | The rest of Monastery Valley, whole, as rows to type | 29 rows | 9,300 | 170, by key |
| INDEX.md | this | | | none |

Every game string of the first four (1,418 of them) is in straight double quotes and has
been checked against the words table's rules: printable ASCII, no exclamation mark, none of
the banned words, 90 characters at most, objectives 64 at most. The longest is 90. Since
the second round they are also held to the lint's eight shapes, by a port of the repo's own
lint code. The twelve sheets' 3,083 are checked under their keys, with each key's own limit
(each sheet's section 12). Most of them are the same strings again, as rows. A sheet's
entries are its creature, ability, people and quest rows; its places are among its strings.

## 2. Counts

### Creatures by host and rank

| Host | I | II | III | IV | V | VI | VII | All |
|---|---|---|---|---|---|---|---|---|
| The Faithless (*Nevjernici*) | 2 | 2 | 3 | 2 | 2 | 5 | 2 | 18 |
| The Khagan's Horde | 2 | 2 | 2 | 2 | 1 | 2 | 2 | 13 |
| Nav | 2 | 2 | 2 | 2 | 3 | 2 | 3 | 16 |
| The Pit | 1 | 2 | 1 | 1 | 2 | 1 | 1 | 9 |
| Dragonkind | 1 | 2 | 2 | 1 | 1 | 1 | 6 | 14 |
| The Green Court | 2 | 1 | 1 | 1 | 3 | 1 | 2 | 11 |
| The Stonefolk | 1 | 1 | 2 | 1 | 1 | 1 | 1 | 8 |
| The Tower and the East | 1 | 1 | 2 | 2 | 2 | 1 | 1 | 10 |
| The Deep | 2 | 1 | 2 | 1 | 1 | 3 | 1 | 11 |
| The Marsh-kin | 2 | 2 | 2 | 1 | 2 | 1 | 1 | 11 |
| The Elements | 1 | 2 | 2 | 1 | 2 | 1 | 1 | 10 |
| The Tide | 1 | 2 | 1 | 2 | 2 | 1 | 1 | 10 |
| Beasts | 4 | 4 | 2 | 2 | | | | 12 |
| Men of no host | 2 | | | 1 | | | | 3 |
| The Buried (new, for the Mudflood) | 1 | 2 | 2 | 1 | 1 | 1 | | 8 |
| The Yard (no rank) | | | | | | | | 2 |
| **All** | 25 | 26 | 26 | 21 | 23 | 21 | 22 | **166** |

By body: striker 50, caster 42, colossus 42, infiltrator 29, and 3 that are several bodies
(the wolf rider, the Dead Host, the Ninety-nine). Seven of the 166 exist in the game today.

### Creatures by land (where they are posted)

A creature posted in two lands counts in both.

| Land | Creatures posted | Bosses | People | Quests |
|---|---|---|---|---|
| Pomer | 12 | 2 | 57 | 67 |
| Monastery Valley | 36 | 4 | 17 | 20 |
| Quarry Hills | 31 | 5 | 9 | 20 |
| The Saltmarsh | 21 | 5 | 8 | 17 |
| Mirine | 24 | 6 | 7 | 14 |
| Perun's Brow | 39 | 8 | 11 | 21 |
| The Unsworn Shore | 19 | 6 | 8 | 17 |
| The Ponor | 32 | 11 | 6 | 17 |
| The Five Churches | 11 | 7 | 5 | 17 |
| Gvozd | | 1 | | 9 |
| The year, in Pomer and the Vale | | | | 6 |
| **All** | | **55** | **128** | **225** |

The posted counts are the first round's, with the three posts the second added: a screamer
in the Baths of Mirine, a restless one on its Street of Tombs, and the scrapers in the Sump.

### Bosses

By rank: V 9, VI 23, VII 22, and the battle at Gvozd, which has none. By size: one 3, one
or a few 7, a few 5, several 17, twelve (a rota) 9, many 13, everyone sworn 1.

Of the 55, 37 can end otherwise than by a kill: a word read, a debt paid, a writ, a mirror,
a promise, a refusal, a thing herded or left asleep. Eighteen are fights to the end. The
six great dragons, the Old Oak, the Vila, the Firebird, Tvrdan and the Lame One are never
killed.

### People

Pomer 57: court 14, kindreds 13, clergies 8, envoys and strangers 9, townspeople 13, of
whom four are the companions for hire, named in the second round. The lands 71. Of the
128, 26 are not human: a genie, a goblin, four dwarves, a gnome, a kobold,
an orc, two vilas, an elf, a satyr, a centaur, a dragon, a lizard-woman, a water-man, a
siren, a sea giant of the short kin, a bull-head, the Serpent King, the Three, a Kept, two
ghosts and a drowned captain. Ten are foreigners: Hungarian, Roman, Venetian, Norman, three
Greeks, a Varangian, a Saracen, a Frank.

### Quests

| Kind | Quests that have it |
|---|---|
| choose | 60 |
| find | 42 |
| carry | 36 |
| fight (one named post or boss) | 36 |
| promise | 22 |
| hold | 22 |
| bargain | 21 |
| read | 19 |
| hear | 18 |
| learn (how one creature is beaten) | 15 |
| escort | 10 |

A quest may have two kinds. Rewards: 76 give nothing but the next step; 24 give standing;
27 pay by a boss's own table; 13 pay silver, never more than two; the rest give a named
thing or a right. One quest costs two silver (PB-S3).

By the graph (GRAPH.md): 59 quests are the spine from the oath to Tuga's stone, and 68
through Gvozd. 54 quests are starts, which need nothing and are led to by nothing. 35 are
ends. Each of the eight bodies can walk the 197 quests open to it, and none is left over.

## 3. What must be newly made

Cheapest first in each table. The count is the number of entries that need the thing.

### Bodies

The bestiary's last line for each creature says what must be made, in nine words.

| Body | Creatures | What it is |
|---|---|---|
| nothing | 7 | exists today |
| re-dress | 60 | an existing human body with new clothes, head or colour |
| small body | 8 | the human body at child size: kobold, gnome, imp, homunculus, sprite |
| four legs | 24 | one rig for wolf, boar, bear, hound, horse, lion; the first new rig to make |
| big body | 22 | the Warden's scale and above: ogre, troll, golem, short kin |
| wings | 18 | a flyer that lands: harpy, wyvern, griffin, gargoyle; needs flight |
| shapeless | 14 | elementals, fog, swarm, mud: a shader and a volume, not a rig |
| serpent | 11 | a body with no legs: viper, naga, hydra's necks, sea serpent |
| rider | 3 | two bodies that part: wolf rider, guard rider |
| many legs | 2 | spider, bukavac |

**The first slice of bodies:** what exists, re-dresses and one four-legged rig cover 90 of
the 166 creatures (74 without the new rig). The counts above overlap where a creature needs
two things, such as four legs with wings.

### Abilities

Twenty-seven new abilities, each defined in one line in BESTIARY.md's header. The count is
of creature entries that name the ability in their own Fights line; bosses add to it.

| Ability | Entries | Ability | Entries |
|---|---|---|---|
| `bite` | 25 | `raise_dead` | 2 |
| `claw` | 11 | `burrow` | 2 |
| `swoop` | 8 | `stone_gaze` | 2 |
| `grasp` | 7 | `horn_call` | 2 |
| `howl` | 6 | `hail` | 1, and the Ala |
| `rise_again` (passive, with a condition) | 5 | `unsaying` | 1, and three bosses |
| `snare` | 5 | `blood_drink` | 1 |
| `trample` | 5 | `night_weight` | 1 |
| `tail_sweep` | 5 | `fever` | 1 |
| `murk` | 5 | `sea_fire` | 1 |
| `thunderbolt` | 4 | `hot_chain` | 1 |
| `screech` | 4 | `fairy_ring` | 1 |
| `dragon_breath` | the six great dragons | `ill_look` | 1 |
| | | `siren_song` | 1 |

**The first slice of abilities:** `bite`, `claw`, `howl`, `grasp` and `rise_again` are named
by 41 creatures. `rise_again` is the one that carries the story: the curse is that nothing stays
down, and each creature's condition for staying down is its answer.

**What writing the rows found** (SLICE-QUEENS-VALE.md 6). The first land needs nine of the
twenty-seven. Seven can be written today in the engine's own verbs: `bite`, `claw` (a
chain, so three rows), `grasp`, `murk`, `unsaying`, `howl` and `horn_call`. The last two
lack the call itself, which wants a verb. `raise_dead` wants a verb and cannot be written
yet. `rise_again` is not an ability: it is a field of the creature's row. The Seal's
flour is `murk`, which section 4 had left out.

**What writing all of them found** (each sheet's section 6, and section 13 here). The
twelve sheets hold 72 ability rows, and all but `raise_dead` load today. `dragon_breath` is six
rows, one for each element, since an elemental blow needs its element on the body.

### Rules the fights and quests lean on

None exists today. Ordered roughly by how many entries need each. The last nine rows are
the second round's.

| Rule | Needed by |
|---|---|
| A quest table: giver, objective, steps, a proof written to the character's books | all 225 quests |
| A choice kept on the books, and people who speak to it later | 60 quests |
| Standing with a group, in four steps | 24 quests; REALM.md's 9 groups, and 3 places: a farm, the highland farms, Slapovi |
| A named thing that is carried and can be spilt, put out or dropped | 36 quests, 13 bosses |
| A creature that is not killed: it yields, leaves, sleeps or is paid | 37 bosses, at least 6 creatures |
| Several bodies that are one creature (heads, claws, arms, feet) | 11 bosses |
| Reading: the Latin letters and the people's letters as things a character has | 19 quests, 14 bosses |
| A rota: twelve sworn characters, no companions | 9 bosses |
| Squad orders that change a fight (hold, do not strike, take nothing) | 5 quests; every boss has a line for the squad leader |
| Lamps and light: put out, relit, followed | 8 bosses, 9 creatures |
| The world's state seen by all: stones speaking, standards hung, holes filled | 18 quests |
| The year's feasts as dates on which things happen | 6 feasts: the ring of 6 quests; 4 more that wait for one (PM-L6, PB-S4, MI-T2, MI-T6); others that a feast touches |
| A fight whose strength is set by what was done before it | at least 6 bosses: Oniksa, the Khagan, Zeravac, the Ford, Hogar, Ogrim |
| An event that happens once on a server, and a dream that replays it | Gvozd |
| A promise watched afterwards: kept or broken by what is done, or not done | 22 quests; plainest in YR-2, YR-3 and YR-4 |
| A thing that gathers a knot for each feast kept, and tokens nobody gave | the year (YR-1 to YR-6) |
| A quest asked at one time and finished at another | FC-N2 |
| A thing handed from one character to another | the prayer book (PM-B10, FC-N2) |
| A guard that covers a neighbour | PM-B17, PM-B18 |
| One thing carried by two | PM-B21 |
| A bond between two characters for a year | YR-4 |
| A name chosen out of a book for a grave that has none | PM-B27 |
| What the lands' rows cannot say | 129 things on twelve sheets, each in its section 10; section 13 lists them |

### Materials

Two new ids, and only two.

| Id | Name | Why it is not an existing one | Dropped by |
|---|---|---|---|
| `core/giantbone` | Giant Bone | Dragonbone is the light top core. Giant Bone is the heavy one: slower, harder to break. It comes only from a fight in or on a Giant, so that the Mudflood has a material and a moral weight: the bone-diggers, the dwarves and the abbot disagree about whether it should be used at all. | 8 bosses: the Seal, Trnovita, the Golem, Kamenjar, the Titan, the Khagan, the Sea Giant, the Bone Dragon. Top list only. |
| `gem/pearl` | Pearl | The three existing gems are of the land. The Tide has nothing of its own to give, and four of its fights are among the hardest. | 4 bosses: the Ford, the Marsh Hydra, the Sea Giant, the Kraken. |

Named things that are not materials (a thorn of Trnovita's hawthorn, a firebird's feather,
the Spinner's clew, an acorn of the Old Oak, the honey-cake, the Widows' Book, the Yard's
ribbon, a knotted rope, the five proofs) are quest things: none is worn, none adds power.

### Places

Places the chapters name are in LAND.md. These are the ones the content added, or made
into rooms. The count is of entries in the four files that name the place.

| Place | Land | What it is | Entries |
|---|---|---|---|
| The Footing | Pomer | the sealed hall under the Undercroft's lowest course | 9 |
| The law-bench, the stocks | Pomer | in the Square and by the north gate | 9 |
| The kindreds' halls, the nuns' house, the bishop's prison | Pomer | LAND.md lists the halls as still to build | 17 |
| The Jaw | Monastery Valley | the Sleeper's skull, under the Black Mill | 4 |
| The hawthorn hill and its ribs | Monastery Valley | where Trnovita lies | 4 |
| The Ribs and the red cut | Quarry Hills | the Giant under the hills, and the diggers' way to it | 7 |
| The Nameless Barrow | Quarry Hills | Klukas's own, forgotten with his stone | 4 |
| The Powder Hall | Quarry Hills | the outcasts' store in the Under-Quarry | 2 |
| The sea-gate | The Saltmarsh | at the bar; shut, it turns the tide in the Ford's hall | 7 |
| The Pot Hall | The Saltmarsh | the Sunken Court's flooded store-room | 4 |
| The Market of Men | Mirine | in the Cistern | 10 |
| The Eye, the Tarn | Perun's Brow | the two sockets under the Brow; the Ring stands in one | 4 |
| The Roots | Perun's Brow | under the Old Oak, where the seam is | 6 |
| The white house | The Unsworn Shore | the Binder's, above the Brass Caves | 4 |
| The Stack | The Unsworn Shore | LAND.md's landmark, made the wind dragon's nest; the tithe is left on its ledge | 9 |
| The upper town | The Unsworn Shore | the prince's hall in Vala, with his father under the threshold stone | 3 |
| The Statue Garden | The Ponor | above the Maze | 7 |
| The Chain Hall | The Ponor | on the Pit's stair | 3 |
| The Sump | The Ponor | where the mud drained | 6 |
| The Knuckles | The Five Churches | the five mounds the churches stand on | 4 |
| The King's Grave | Gvozd | the mountain, afterwards | 2 |

The places most entries need, which should be built first in each land: the Black Mill
(15), the Sleeper (15), the Maze (26), the School (23), the Ring (23), the Watch (21), the
Arena (16), the Causeway (15), the High Street (14), the Sunken Court (13).

Since the third round every place a quest, a person or a post stands at is a words row on
its land's sheet: 187 rows, and the built places keep their keys (SLICE-POMER.md 3).

## 4. The smallest set that makes one land playable: Monastery Valley

SLICE-QUEENS-VALE.md is this section as rows to type: creature rows, ability rows, words,
posts and a proposed quest row, each checked against the loader's rules and the words
lint. This is the list. Writing the sheet changed it in seven places, each marked **new**,
and took the rules from six to eighteen.

It can be played by one sworn character with a lent squad, from the Warden to a speaking
stone, and it shows every kind of thing the game has: a custom to restore, a traitor to
hunt, a creature that is paid and not fought, a thing that stands again, and the Mudflood.

**Places (7, and one in Pomer).** The monastery; Mlini with Dobrila's house and the
churchyard; the vineyard with Buga's stone; the charcoal-burners' clearing; the Black Mill
(grinding room, loft, cellar, the Jaw); the long hill; the hawthorn hill, as far as the
dragon's head. In Pomer the king's hall, which the game does not have yet. **New.**

**People (18).** In the Vale, twelve: Dobrovit (the prior since 2026-12-30), Dobrila, the child Tiha, brother Duje,
brother Stjepan, Ljudevit the reeve, Stanimir the miller by day, Ratimir, the Wolf
Shepherd, the boy Mislav, the Vila of the Spring, and Trnovita to talk to. In Pomer, six:
the cupbearer, the chamberlain, the Writer, and three who are **new**: Trpislav the
shield-bearer, Ivan the notary and Dobromisl the judge.

**Creatures (12).** Existing: `cutthroat`, `sentinel`, `venomer`. Re-dressed: `lookout`,
`robber`, `robber_bowman`, `robber_chief`, `restless`, `mud_man`. Many legs: `bone_louse`.
Four legs: `wolf`, `boar`. 56 bodies at 17 posts.

**Bosses (2, in 3 rows).** The Seal is a man and a wolf, and the table has one shape to a
row: `hand_seal_miller` in the grinding room and `hand_seal` in the Jaw. **New.** Sadron
(`kept`: a re-dress with no shadow). Trnovita is met to talk to and is not fought in this
slice. The Ala is left for the second.

**New abilities (9).** `bite`, `claw`, `howl`, `grasp`, `rise_again`, `horn_call`,
`unsaying`, `raise_dead`, and `murk` for the miller's flour. **New.**

**Quests (18).** From Pomer: PM-C3, the shield, which PM-C4 needs (**new**); PM-C4, which
names the Seal; PM-L1, the people's letters; PM-C7, the Latin letters, which QV-T1 needs
(**new**). The stone: QV-S1 to S5. S5's hail is left out, and the feast is held against
hirelings who come to pull the stone up (**new**). The Hand: QV-H1 to H4. Troubles: QV-T1
(read it first), QV-T3 (the Shepherd's wolves), QV-T7 (the one who knocks: this adds
`vampire` and `blood_drink`, and can wait). The Sleeper: QV-F1 and QV-F3.

**Rules (18).** The quest table; a deed on the books; people who talk; a reading; `rises`;
a choice kept; a thing carried; night, or a step; and ten more. The sheet's section 10 has
all eighteen, in the order to build them, each with what the slice is without it.

**What it leaves out and still holds together.** The Kuga's furrow, the satyr, the kobold,
the queen's grant, the bone-digger, the dragon's fight, the hail.

## 5. Where the content departs from the chapters, and the gaps it filled

Departures. Each is a decision, and each can be reversed by renaming.

1. **Vampire and vukodlak are two creatures.** HOSTS.md says the vukodlak is both, as the
   word always meant. Two answers play better than one: the *kudlak* knocks and is staked
   at his grave; the *vukodlak* is a wolf whose wounds close in the dark. The Seal is the
   second. In HOSTS.md since 2026-12-25.
2. **Local words changed.** Wyvern is *šarkanj*, and *pozoj* is kept for Kamenjar. Hydra
   is *troglav* and *sedmoglava*, because *aždaja* came with the Ottomans. Firebird is
   *ognjena ptica*; *žar-ptica* is the Rus' word and is not used. Centaur is
   *kitovras*, the old church books' own centaur. Kobold is *malić* and gnome *macić*. In
   HOSTS.md since 2026-12-25.
3. **Borrowed creatures given a local body.** Gremlin is a Homunculus; efreet an Ifrit;
   the evil eye is an eye on a pole carried by a blind elder of the cave-folk; the
   tree-warden is a Walking Oak; a lich is a Kept, the pupil a class of the Black School
   left behind, with no shadow, ended by reading his scraped-out name. In HOSTS.md since
   2026-12-25, but for the Walking Oak, which it had already.
4. **The bone dragon is not a dragon's bones.** It is a Giant's hand with a dragon's skull
   set on it, so that the one apex that turns on a Giant is the School's work, not a Giant.
   In HOSTS.md since 2026-12-25.
5. **Rota fights take twelve sworn characters and no companions.** The chapters say twelve.
   That the squads stay outside is mine.
6. **The gold shows.** The Faithless turn gold by rank: a ring, a hand, a tongue, a face.
   From rank IV a parried blow wounds them. Both come from one line of the oath, and the
   chapters do not say either.
7. **Dragons are beaten, not killed, and each is owed something.** HOSTS.md says they keep
   accounts. The debts are mine: the first cup, quiet, the brazier's fire, the cold day,
   the tithe, the liar at the stone.
8. **The titan is a third of a Giant's size,** so that it fits a street.
9. **The year is a ring, begun at the turn of the year.** CAMPAIGN.md 7 lists that feast
   last. The content begins with it, because it is the game's first night.
10. **The Hands are named in an order.** The chapters give five and no order. The
    chamberlain names them one at a time: the Seal, the Ford, the Pen, the Purse, the
    Witness. The second and third can change places (GRAPH.md 14).
11. **Any stone can be a character's first.** LAND.md 1 opens lands by a count of stones.
    Klukas's can come before Buga's, and a stone's last step opens what the count opens.
12. **The storm on the Brow can be the kams' own.** So that one party's win over the
    thunder dragon, which clears the summit for a season, shuts nobody else out of
    Kosenc's stone.
13. **The Seal is two rows,** one for each shape. And in a first slice his land's feast is
    held against hirelings, until the hail-beast is built.

Gaps filled. The chapters were silent, and something had to be there.

1. **Who the Five Hands were.** Names, kindreds, deeds and prices: Stanimir of the
   Lasnicici, Drzivoj of the Polecici, Sudislav of the Kukari, Pribigoj of the Kacici,
   Vitomisl of the Lapcani. Each ran to his own kindred's land. When a proof is brought,
   somebody chooses whether that kindred's head is told before the hall is (PM-C5).
2. **Seven at a door.** The five Hands, the Voice and the Warden went in together in 1089.
   The cupbearer saw six. The chamberlain has the list.
3. **The people's oath.** Its five lines, one from each church, and its close (QUESTS.md,
   FC-D1 to D5 and FC-R3). The chapters say that it is spoken. They do not say what it says.
4. **What the Seven promised the dwarves.** Three notches on a split tally: the makers'
   mark beside the knot, a line the people would not quarry below, a place at table on
   every stone's feast.
5. **The Vila's three promises,** and that the third costs two real silver.
6. **What each proof is:** the seal, the sceptre, the charter, the banner, the crown's
   cross. The traitor keeps the sword.
7. **The court's names,** the captain of the Yard (Hranimir) and his two masters (Borna,
   Gojslav), the townspeople, the lent three.
8. **The king's reason for wearing the traitor's crown:** once, so that it is spent.
9. **What is carried off Gvozd,** and that the crown may be carried so that the people
   hand it north on terms.
10. **A count of years.** A monk of the Vale counts ten thousand by seven stones, against
    a Greek chaplain's 6,605.
11. **The four companions for hire:** Viseslav the Blade, Jakov the Shade, Miroslav the
    Musketeer and Dobra the Shaman.
12. **What each body's line is about.** Four steps each. Six of the eight lines end on
    Gvozd or beside it, and none of them moves the end.
13. **What each feast asks,** and a thread that takes a knot for each one kept.
14. **Where each trace of the Mudflood is,** as a place. LAND.md has them in a third
    column since 2026-12-25.

**What the chapters now say.** On 2026-12-25, by the director's order, five chapters were
brought in step. Each change is a dated line there or an entry in the chapter's Rejected
section, and each chapter's status says so.

| Chapter | What changed |
|---|---|
| HOSTS.md | The vampire and the werewolf are two creatures: *kudlak* and *vukodlak*. Six local words changed in the tables. Five borrowed bodies follow the content: the lich, the bone dragon, the gremlin, the efreet, the evil eye. The Buried has a paragraph and a table of six ranks. Rule 5 points at the echo names. Three Rejected entries. |
| LAND.md | Section 1 says which Hand is in which land. The Mudflood's table has a third column: where the content put each trace. |
| REALM.md | The marten-skin tax is out, with a Rejected entry. A paragraph under the kindreds names the five Hands' kindreds. A line under the band names the seven companions. |
| CAMPAIGN.md | The table of Hands has a column for the man and his kindred, and a line on the five proofs. The year has a line: a ring, begun with the masked singers. |
| COSMOLOGY.md | Two dated lines: the first age lies under the Crown, the Trunk and the way to the Roots; the Buried is a host that stands in no power's favour. |

## 6. Where the chapters and the dossier disagree

1. **How many stones open the Five Churches.** LAND.md 1 said all six in one place and
   five in another. Ruled: five, with Tuga's inside.
2. **A proof is the character's; a stone speaks for all.** CAMPAIGN.md 1 has both rules,
   and LAND.md 1 opens lands by stones. Read here as: each character walks a stone's line
   once, the stone speaks for the server from the first time, and the last step can be
   done again.
3. **The Horde** is on the dossier's list of names not to use for a faction, and HOSTS.md
   uses it. Kept, as the chapter has it.
4. **Obri as giants** is Czech and Rus' usage in the dossier, not the people's. The word
   is given to the Varangian.
5. **The marten-skin tax** in REALM.md was of the thirteenth century by the dossier. No
   quest used it. It was taken out on 2026-12-25.
6. **The last king** is hindsight. The chapters' prose uses it freely. No person in the
   content says it, and none should.
7. **The dossier's Zvonimir** is still the legend's good king in chapters 01 and 07 of the
   research. The content follows the director's ruling and not the dossier.
8. **Two scales of buried building.** FLOOD.md has Giants of fifty metres and also buried
   houses whose upper windows serve as doors, which is a man's house. Both are used: the
   Sunken Court at a man's scale, the Footing at a Giant's (a step higher than a man, a
   table as high as a house).
9. **The health cap and the four bodies** against an apex the size of a street. Solved on
   paper by several bodies of 6,000 at most. The engine needs a large hull and flight.
10. **Standing again.** The engine's 120 seconds against a world with reasons. Every boss
    entry gives the reason. The time is the engine's to set.
11. **The Tavern.** In the game the Tavern hires out other players' characters
    (`assets/words/en.toml`, `person.tavern`). REALM.md 7 says it hires out sworn fighters
    for a day, and PEOPLE.md now names four who are for hire there. Question 16.
12. **Monastery Valley.** The words table has a place of that name beyond the West Pass,
    and no Queen's Vale. Question 17. Answered on 2026-12-30 (Josip): they are one land,
    the built name stands, and the story follows the land (`../../STORY.md` 7).
13. **A pack is one fight already.** The engine pulls every creature of an encounter
    together. BESTIARY.md's `howl` calls a pack in, which is only news for a second
    post. The sheet says what a howl does today and what verb the call wants.

## 7. Questions for the director

1. The people's oath is the centre of act III and I wrote it. Is it yours to rewrite?
2. Do rota fights leave the squads outside?
3. Are the two new material ids accepted, and is Giant Bone the heavy top core?
4. Five kindreds have a Hand among their kin. REALM.md gives the Jamometici as the kindred
   that swore, and their men are the Dead Host. Is five more too many to shame?
5. Does the Arena stand at Mirine, entered from Pomer's Arena Gate? The content assumes so.
6. Are the four words for standing (stranger, guest, sworn, kin) the ones for the words
   table?
7. How much may a server remember? The content counts stones, standards, holes filled,
   what was done about the lost Templars and what was carried off Gvozd.
8. Gvozd happens once on a server, on the calendar. Is the dream at the King's Grave enough
   for those who come after?
9. The Thunderer. The old priest and the bishop agree that an oath is heard and differ on
   who listens. Is that as far as the old faith should be let to speak, now that God the
   Creator made everything?
10. Queen Jelena writes to her daughter from the north and is never seen. May she appear in
    the next book?
11. The frank things: a goblin in the stocks, the unfree on the Subici estate, forty people
    in a corsair's hold, a market in a cistern. Is that the level meant?
12. May a quest cost coin? One does.
13. Several commoners carry names the Chronicle has for dukes and kings: Borna, Mislav,
    Ljudevit, Ratimir, Zdeslav, Vladislav, Svetoslav, Muncimir, Slavac. The lexicon gives
    them as names of the age. Should any be kept for the Chronicle alone? Vojnomir is the
    duke himself, as a ghost.
14. The six feasts have no dates in the content, only an order. By the calendar on the
    wall they would fall in the Twelve Days at the turn of the year, on a day in March, on
    23 April, 24 June and 20 July, and on the night of 1 November. Does a server's year run
    by that calendar?
15. May a character walk Klukas's stone before Buga's? The graph allows it.
16. The Tavern hires out other players' characters. Are Viseslav, Jakov, Miroslav and Dobra
    the house's own four, there when no player's character is offered?
17. Is the Queen's Vale the atlas's Monastery Valley? **Answered 2026-12-30: yes, and it is
    called Monastery Valley.**
18. A quest family in the words table: a name of 34, an objective of 64, two lines of 90.
    Are those the limits? (The name was 28 until the third round: four titles are longer.)
19. One boss with two shapes is two rows on the sheet. Is that the way, or should a row be
    able to change its shape?
20. Two of the chapter edits are in COSMOLOGY.md, as dated lines. Are they welcome there?
21. PM-B27 lets a player choose a name for an unmarked grave, out of a book. The content
    assumes that is a list, and that a player never types a name into the world. Is that
    right?

The third round's, from writing the sheets:

22. The built maps have their own names: Town, City, Dungeon, Castle, North Gate. The story
    has Pomer, the Undercroft, the king's hall. The sheets keep the built keys and say what
    each is (SLICE-POMER.md 3, SLICE-QUARRY-HILLS.md 3). Do the built names give way, or
    stand beside the story's?
23. The Saltmarsh's posts stand at high water or at low. Is a tide a time of the server's
    day, twice daily, or a state somebody sets?
24. Hvalimir and Prvoslav each keep a land and have a hall in Pomer, and a row stands at one
    post. Where is each, and when? The sheets put them in their lands, and at home for the
    muster (PM-C2).
25. The seven built townspeople are named for their trades. The Pomer sheet leaves that and
    proposes a line that says who each is, and a greeting for the Storekeeper and the
    Tavern, which have none. Should the name over the head be the person's instead?
26. The lent squad and the four for hire are builds. The Pomer sheet gives each a row to
    stand as a person where it waits, so that it can be asked something. Is a build let to
    be a person too? (Question 16 asks whose the four are.)
27. A body holds two elements, and an ability with an element needs it on the body: that is
    the loader's rule, and twelve bestiary entries were changed to keep it. The Thirteenth
    has six elements in BESTIARY.md and none on his row: his shadows carry them. Is that
    right, or may a boss hold more?
28. The six great dragons are one rig in four bodies and one table, with the land's own
    catalyst. Is one table for six right?
29. 52 rows on the sheets have no entry in BESTIARY.md. Most are second bodies of one
    creature (a claw, a tail, a foot), a named one of a kind, or a person's body for one
    fight. Eight people's rows have none in PEOPLE.md: most are givers QUESTS.md has by
    trade and not by name. Should each have an entry, or is the sheet's row enough? (Section
    13 lists them.)
30. The Ring of the Horde has nine banks, and the Causeway must have thirty-six stones for
    US-F2 to be counted. Are those the map's numbers?
31. The built row `sentinel` is posted on no built map, and the town map has four
    `yard_master` where the story names three masters. The Pomer sheet posts two sentinels
    at the Hall's doors and three masters. Is that the dungeon and the Yard as meant?
32. The man who should stand on a Soldier's left has no name in QUESTS.md, which says only
    that he has one. SLICE-QUEENS-VALE-REST.md calls him Stojan. Is the name welcome?
33. On Buga's day the Vale's first sheet has men who come to pull up the stone, and
    QUESTS.md has the hail. The second sheet keeps both: the men first, the hail after. Is
    that the day?
34. The year's sheet posts seven vilas on the water meadow at midsummer, to be watched and
    never fought, and gives the eighth mask a person's row so that speaking to it can be the
    thing not to do. Is a row the right form for a body that is only ever looked at?

## 8. What was added for the Mudflood

The frame is FLOOD.md's. No living true Giant is anywhere in the content, and no person
explains or guesses what the first age did: asked, each says one of five short things
(PEOPLE.md, What everyone says). The genie says the same. The one wall that told it was
chiselled off, and the cast of it has run.

- **BESTIARY.md.** A new host of eight, the Buried: bone louse, mud-man, rib wasp, clay
  watchman, bone borer, marrow worm, the Sealed Steward, the Ninety-nine. The rule that
  every giant alive is short kin, four or five metres. The titan as a thing made in a
  Giant's image, with a Giant's tooth for a heart.
- **BOSSES.md.** Fifteen fights in or on a Giant or a buried house, listed in its section
  11: the Jaw, the Sleeper's ribs, the Ribs, the Eye, the Causeway, the Sunken Court, the
  Footing, the Maze, the Sump, the Knuckles, the High Street. The apex that turns on a
  Giant is the Bone Dragon, which is a hand and a skull, and is not a Giant.
- **PEOPLE.md.** Three bone-diggers (Vojislav, Draga, Desa the diver); the monk who counts
  the years (Krsevan) and the Greek chaplain who disputes it (Nikifor); Stonefolk who mine
  the old footings (Kremen's gang); the child who digs where told not to (Mislav); a tall
  family of the old blood (Stanislav); a sea giant of the short kin (the Reef-keeper).
- **QUESTS.md.** One chain in each land on its trace, and one in Pomer: the Footing
  (PM-F), the Sleeper (QV-F), the rib (QH-F), the Sunken Court (SM-F), the older walls
  (MI-F), the forehead (PB-F), the spine (US-F), the swallow-hole (PO-F), the Knuckles
  (FC-N3, FC-N4). Twenty-nine quests. A thread runs through all of them: the monk's seven
  ringed stones, one from each land, which count ten thousand years (QV-F4).
- **A material.** `core/giantbone`, argued in section 3.
- **Places.** The Jaw, the Ribs, the Eye and the Tarn, the Roots and the seam, the Sump,
  the Knuckles, the Footing. The Brow is a forehead with two sockets; the Causeway is a
  spine with no head, and nobody knows where the head went.

## 9. What was changed for the five overturned points and the four rulings

1. **Zvonimir is the traitor and the enemy.** The Faithless are his men. The Five Hands
   are five who set their hands to his bargain, each for a price. Nemir the Voice spoke
   it. The Warden opened the vault for them. His shade, the Traitor King, was moved out of
   Nav and is of the Faithless, rank VII, the last fight of act III: answered by twelve
   with the people's oath, then fought and put down. The Dead Host is his retinue. The bell
   is his, and unrung since 1089. Everyone in PEOPLE.md says the people killed him, and
   says so without shame. His daughter, his cupbearer, his chamberlain and his widows are
   people, and so is the foreign king's envoy.
2. **The last king is Petar Svacic,** 1093 to 1097. The other spelling appears once, as a
   spelling the books have (PEOPLE.md).
3. **God the Creator made everything.** No creature's lore says that it made itself or is
   older than the Making. Where the elder peoples speak of their age they speak of coming
   through the mud: the Court's four oaks, the first planted in it; the dwarves' count of
   its courses.
4. **The vileness stays unknown.** See section 8. The plural of vila is vilas throughout.
5. **Echo names.** Twenty-four, in section 10.

The rulings: the Hands are the Seal, the Ford, the Pen, the Purse and the Witness in every
file. The Traitor King is of the Faithless. The Faithless are *Nevjernici*. The Five
Churches open on five stones and five Hands. The captain of the Yard is Hranimir; nobody
on the people's side is called Radovan.

## 10. The echo names

Each is a name that a player of the old games will hear, on a character that is this
world's own. None has the original's spelling, words, look or place.

| Here | Echoes | Who it is here | File |
|---|---|---|---|
| Rangaros | Ragnaros | a fire-spirit bound in brass, who bought the Purse | BOSSES |
| Sadron | Sandro | the Kept under the Black Mill, who sold the Seal a face | BOSSES |
| Keltuzar | Kel'Thuzad | the Kept who examines at the School's door | BOSSES |
| Galdot | Gauldoth | the Kept who talks, and wants his name read | PEOPLE |
| Ogrim | Orgrim | the ogre of the Ridge Camp, at his cauldron | BOSSES |
| Hogar | Hogger | the Dog-king on his mound of dug-up dead | BOSSES |
| Goras (*Goraš*) | Garrosh | the tudun called the Loud | BOSSES |
| Kilgar | Kilgor | the tudun called the Flayer | BOSSES |
| Kraghak | Crag Hack | the tudun called the Breaker, who keeps a giant's hammer | BOSSES |
| Dargan | Dagran | chief of the outcast dwarves, who sold powder to anybody | BOSSES |
| Zeron | Xeron | the Pit's keeper of those who signed | BOSSES |
| Manorot | Mannoroth | a prince of the Pit, who witnesses its bargains | BOSSES |
| Ildina | Illidan | the vila who went under in anger, and can be walked up | BOSSES |
| Oniksa | Onyxia | the black mother of the white newts, who counts them | BOSSES |
| Karn | Cairne | a bull-head who keeps the Maze's door and has never seen the sky | PEOPLE |
| Solmir | Solmyr | a genie in a lamp nobody can light | PEOPLE |
| Medivoj | Medivh | a storm-scholar who left the School by the door | PEOPLE |
| Tral | Thrall | an orc who left the Horde and will not fight it | PEOPLE |
| Janja | Jaina | the lent Frostweaver, a salt-worker's daughter | PEOPLE |
| Vidomira | Vidomina | a woman who came out of the School, and tripped the one who did not | PEOPLE |
| Varjak | Waerjak | the Greek envoy's Varangian guard | PEOPLE |
| Lotar | Lothar | a Frankish toll-keeper, dead three hundred years, still at the pass | PEOPLE |
| Alerija | Alleria | an elf, a tracker of the Green Court | PEOPLE |
| Gelun | Gelu | captain of the Vila's archers, a cutter's lost son | PEOPLE |

Names that may look like echoes and are not. Silvan is the old woodland god of this coast.
Kitovras is the centaur of the old church books. Amik is the Norman count who took a king of
the people prisoner in 1075. Ljutica is the lexicon's, and the people's word for a viper.
Jaga is the lexicon's pet form of Agatha, and keeps a tavern. Nemir, Tvrdan and the six
dragons are the chapters' own.

## 11. The second round (2026-12-25)

Eight pieces, in the director's order.

1. **BESTIARY.md re-read against the other three.** 38 corrections in it, 7 in QUESTS.md,
   3 in BOSSES.md. The larger ones: the Horde's years (beaten by the Seven five hundred
   years ago, broken by the Franks three hundred); Mirine dead five hundred years
   everywhere; the Nameless Barrow as Klukas's own; the restless walk and do not knock,
   since the one who knocks is the vampire; the goblins sling stones at the oxen in both
   files; every creature has one of the four bodies or is an event.
2. **Seven quests for what had none.** QH-J3 (Tvrdan's bout), QH-T8 (Kamenjar: quiet),
   PB-K5 (the Behemoth: killed or loosed), PB-T7 (Grmalj: the liar promised), US-T7
   (Vihor: a tenth of the salt), US-T8 (the Kraken and the fourth ship), US-T9 (the
   vampire of Vala's upper town).
3. **The eight bodies, four steps each.** Sixteen new steps, PM-B17 to PM-B32. Four
   companions named.
4. **The year.** Six quests in a ring, YR-1 to YR-6, begun with seven masks on the first
   night. A thread takes a knot for each feast kept.
5. **GRAPH.md.** All 225 quests as tables of what each needs, what leads to it and what it
   opens. Sixteen knots and nine dead ends found, and fixed in QUESTS.md. Checked by
   walking it as each of the eight bodies.
6. **SLICE-QUEENS-VALE.md.** Section 4 as rows. It found three things the list had missed
   and one more knot.
7. **Five chapters brought in step.** Section 5 has the table.
8. **This file.**

**What each piece changed, by file.**

| Piece | File | What |
|---|---|---|
| 1 | BESTIARY.md, QUESTS.md, BOSSES.md | 38, 7 and 3 corrections, listed below |
| 2 | QUESTS.md | seven quests, nine Next lines, the tables |
| 2 | BOSSES.md | six fights name the quest that leads to them: Tvrdan's bout, Kamenjar, Grmalj, the Behemoth, the Kraken, Vihor |
| 2 | PEOPLE.md | Ljutovid's secret, Kalinik's secret, Miloslav |
| 2 | BESTIARY.md | the vampire's post: the old prince of Vala |
| 3 | QUESTS.md | sixteen steps, the bodies' introduction and table of order, nine Next lines |
| 3 | PEOPLE.md | four companions; a line more for Tugomir, Kosmat, Dragomir, Desimir and the Reef-keeper |
| 3 | BOSSES.md | the Traitor King's roles; the eight bodies at Gvozd |
| 4 | QUESTS.md | section 11, the year; the year's table |
| 4 | PEOPLE.md | Vida, who gives the thread |
| 4 | BESTIARY.md | the restless's other answer; the rime's post |
| 5 | GRAPH.md | new |
| 5 | QUESTS.md | the fixes, each named in GRAPH.md 15 and 16 |
| 5 | BOSSES.md, BESTIARY.md | the kams' own storm: the Old Oak, Grmalj, the kam |
| 6 | SLICE-QUEENS-VALE.md | new |
| 6 | QUESTS.md, GRAPH.md | QV-F3 needs QV-F1 alone |
| 6 | BESTIARY.md, BOSSES.md | what `murk` is; the Seal and Sadron point at their rows |
| 7 | five chapters | section 5 has the table |
| 8 | INDEX.md; BOSSES.md, PEOPLE.md | this file; a dated line in the status of the other two |

**The first piece's corrections, each.** BESTIARY.md says this file lists them.

In BESTIARY.md, 38 replacements:

- The training dummy: a colossus standing still, as the game has it.
- The Horde's years, in its header, the Khagan and the lore: beaten by the Seven five
  hundred years ago, broken by the Franks three hundred, the Khagan asleep five hundred.
- The wolf rider: two bodies, a striker on a striker. Its wolves were cubs stolen from the
  Shepherd, ears cropped, out of the pens of the Ridge Camp. The wolf's lore and look agree.
- The kam: on the summit in a storm, turning the lightning on the Old Oak.
- The Pen and the legion's dead: five hundred years, as the Titan has it.
- The Gilded: the High Street of Mirine, before the Prefect's House.
- The scraper: also in the Sump.
- The restless: it walks home and does not knock. One is on the Street of Tombs.
- The barrow-dead: the Nameless Barrow is Klukas's, and he rises when his goods are lifted.
- The screamer: also in the Baths of Mirine.
- The Kept's tip, and the bone dragon's.
- The guard rider: horse and man are one body.
- Orko: an infiltrator, also met at the Hanging Bridge.
- The Three Heads: its fight is named.
- The Shepherd's wolf: by the Shepherd's leave or the Court's.
- The ifrit: Rangaros is their lord, of rank VI. The table of ranks says so too.
- The cave-folk: also on the ledges of the Mouth. They trade salt, quietly.
- The marsh wyvern: a broken hull beside the captain's.
- The Thorn: the Lasnicici's vineyard, beside Buga's stone.
- The corsair: three ships under an old duke's name.
- The shark: also the low gaps of the Causeway.
- The clay watchman: also the buried roof under the Dog-king's Mound.
- The bone louse: any hole dug in the Sleeper.
- The marrow worm: the hollow of the great rib. Its far end is reached only in a quiet
  season.
- The status line, and the sentence above the list of new abilities.

In QUESTS.md, 7: QV-S1 (a scraper has been at the stone); QH-T2 twice and QH-S6 (slingers
and stones, not bowmen); PO-T3 (the ox); MI-H2 (five hundred years); PB-K3 (the Shepherd's
own wolves hold Kilgar's pack off).

In BOSSES.md, 3: Kamenjar's proof (the far end of the marrow gallery); the Outcasts
(closing their shop is no part of the price); Rangaros's header (rank VI, the lord of his
kind).

Later pieces touched BESTIARY.md five times more: the vampire's post (the old prince of
Vala), the restless's other answer and the rime's post (the year), the kam's post again
(a storm of their own drumming), and the definition of `murk`.

## 12. Unfinished

- **Numbers.** Health and might are given for the 166 creatures. Bosses have ranks, bodies
  and drops, and no numbers for their blows beyond the sheets' first guesses.
- **The engine's own tools were not run.** The rows and strings were checked by a port of
  the loader's rules and of the lint, since no tool is built in this tree and nothing under
  `assets/` was to be changed. `gm-tools words check` on a copy would be the real test.
- **The words table.** The strings of twelve sheets are rows now: 3,083 of them. None is in
  `assets/words/en.toml`.
- **Every quest is on a sheet.** All 225, each once.
- **129 things rows cannot say** (the sheets' section 10; section 13 has the list). Until
  the first three exist there is nobody to ask and nothing to prove. Many of the rest are
  one field on a row.
- **Thirty-five ends.** Each leaves something in the world (GRAPH.md 17). Some of them
  could lead on, and nobody has asked which should.
- **STORY.md and the dossier** were not mine to touch. STORY.md 8 has no row for the
  Buried. The dossier still has the legend's good Zvonimir in its chapters 01 and 07.
- **The next book.** Jelena, the terms of the twelve, and the crown going north are set
  down as ends and not begun.

## 13. The third round (2026-12-25)

Eight build sheets, one for each land after the Vale, in the director's order and in the
Vale sheet's format. Then three more, which the order did not ask for and the unfinished
list did: Gvozd, the year and the rest of the Vale. One generator wrote them from one
registry: a row is written once, on the first sheet that needs it, and every later sheet
names it by its key. Each sheet has the land's walk, its places, where each body stands, the
creature rows, each boss blow by blow, the new abilities, the people, the quests with their
graph, the materials, what rows cannot say, the new looks, how it was checked and what it
changed elsewhere.

### The sheets

| Sheet | Places | Kinds posted | Creature rows | Bosses | Ability rows | People rows | Quests | New rules | Strings | Bodies at posts |
|---|---|---|---|---|---|---|---|---|---|---|
| SLICE-QUEENS-VALE.md | 10 | 12 | 13 | 2 | 11 | 18 | 18 | 18 | 268 | 56 at 17 |
| SLICE-QUARRY-HILLS.md | 20 | 38 | 34 | 5 | 11 | 12 | 21 | 20 | 362 | 111 at 36 |
| SLICE-SALTMARSH.md | 16 | 27 | 25 | 5 | 4 | 11 | 19 | 12 | 289 | 121 at 31 |
| SLICE-MIRINE.md | 14 | 29 | 22 | 6 | 9 | 9 | 15 | 14 | 253 | 134 at 36 |
| SLICE-PERUNS-BROW.md | 16 | 51 | 37 | 8 | 7 | 12 | 23 | 8 | 362 | 157 at 44 |
| SLICE-UNSWORN-SHORE.md | 19 | 27 | 18 | 6 | 11 | 9 | 20 | 11 | 276 | 70 at 25 |
| SLICE-PONOR.md | 21 | 36 | 29 | 11 | 8 | 11 | 20 | 7 | 330 | 203 at 37 |
| SLICE-FIVE-CHURCHES.md | 19 | 18 | 15 | 7 | 4 | 9 | 20 | 9 | 250 | 77 at 11 |
| SLICE-POMER.md | 20 | 11 | 2 | 2 | 3 | 28 | 40 | 8 | 383 | 24 at 12 |
| SLICE-GVOZD.md | 7 | 8 | 2 | 1 | 0 | 1 | 13 | 6 | 86 | 51 at 4 |
| SLICE-THE-YEAR.md | 7 | 7 | 1 | 0 | 0 | 1 | 6 | 9 | 54 | 28 at 6 |
| SLICE-QUEENS-VALE-REST.md | 18 | 27 | 7 | 2 | 4 | 8 | 10 | 7 | 170 | 52 at 23 |
| **All** | **187** | | **205** | **55** | **72** | **129** | **225** | **129** | **3,083** | **1084 at 282** |

A kind posted on two sheets counts on both, and its row is on the first. The Vale's line is
the second round's sheet, which is its smallest set. Of BESTIARY.md's 166 creatures, 166 are
on a sheet: as a row, as a built row, or under other keys (the three tuduns by name, the
drake by element, the Vila of the Brow as a person and a test, Trnovita's fight as
`thorn_dragon`, the Dead Host and the Ninety-nine as posts of other kinds). 52 rows more
have no entry there. Of PEOPLE.md's 128, 128 have a row or are built. Of the 225 quests, 225
are on a sheet. Of the 55 fights, 55.

### What the round changed in the other files

| File | What | Which sheet found it |
|---|---|---|
| BESTIARY.md | twelve entries, for the loader's rule that a body must have the element of every ability it holds. A second element for four: `goblin_slinger`, `imp`, `gnome`, `pale_archer`. `homunculus` is fire or water by its flask, and `lizard_skulker` grass and air. One ability changed in six: `scraper`, `barrow_dead`, `cave_stalker`, `lizard_spear`, `marsh_wyvern`, `sea_witch` | SLICE-QUARRY-HILLS.md |
| BESTIARY.md | one heading: the dragon's young are named Dragon's Young, since the lint bans a word that was in the old name | SLICE-PONOR.md |
| BESTIARY.md | the Post lines of the cutthroat and the sentinel: the built Undercroft as its map has it | SLICE-POMER.md |
| QUESTS.md | QV-T5: the old queen's epitaph reads mother of orphans, keeper of widows, as the research verified | the director's correction |
| SLICE-QUEENS-VALE.md | the proposed limit of a quest's name is 34, not 28 | SLICE-QUARRY-HILLS.md |
| GRAPH.md | made again, and identical | SLICE-QUARRY-HILLS.md |
| BOSSES.md, PEOPLE.md | nothing |  |

### What writing the rows found

- **The element rule.** The loader refuses a body that holds an ability of an element it has
  not got. The second round's check did not look, and twelve entries broke it.
- **One element to a dragon.** Six great dragons, six elements, one to a land: Trnovita
  grass, Kamenjar ground, Zeravac fire, Grmalj electric, Vihor air, Studen water. A drake
  takes its land's dragon's element, so `drake` is three rows.
- **Names the tree has.** Three ability names were already those of built rows under other
  keys (Hook, Frost Breath, Sweep), and one creature's name held a word the lint bans. They
  are Flaying Hook, Rime Breath, Table Sweep and Dragon's Young now.
- **One creature, several bodies.** A great dragon is a head, two claws and a tail; the
  Titan a foot, a head and three hoops; the Kraken eight arms of two kinds; the Bone Dragon
  a skull and two wings. Each body is a row of 6,000 at most, and the first carries the
  table.
- **A table that is the fight's.** Where no one body is the boss (the Kraken, the Dead
  Host), the table is paid by the fight and is written as a comment on a row.
- **Rooms that are not kills.** The five doors of the Five Churches, the Vila's test and the
  Firebird have no body to put down. Each is a rule, or three.
- **The built town.** Its maps were counted: six dummies, four masters, one shield-bearer,
  three cutthroats, two venomers, the Warden. BESTIARY.md's posts were brought in step.
- **The city is talk.** Thirty-six of Pomer's forty quests have no fight. A word carried and
  a choice kept are most of what it needs.
- **One who talks and fights is two rows.** Ratimir and `robber_chief`, the miller and the
  Seal, Trnovita and `thorn_dragon`. A row is a person or an enemy. A body that can be both
  waits for the rule that it does not strike first.
- **A day is not a land.** Gvozd and the six feasts have three creature rows and two people
  of their own, and fifteen rules. What they need is a calendar, and a world that keeps what
  was done on a day.

### The rules, by the sheet that first needs each

129 things a row cannot say, each with the smallest form that would do and what the land is
without it, in its sheet's section 10. A later sheet that needs one says where.

- **SLICE-QUEENS-VALE.md** (18). The quest table; A deed on the books; People who talk; A
  reading; `rises`; A choice kept; A thing carried; Night, or a step; `call`; A way that
  opens on a clear; Lamps; `raise`; Enemies that yield; One who does not strike first; Fire
  that bursts a cloud; One that follows a light; A louse that holds on; One ability taken.
- **SLICE-QUARRY-HILLS.md** (20). A bout to falls; A spot a boss walks to; A hand on a
  staggered body; `mends`; Blows that do not count; A count to hold through; A cart that is
  walked; A blow that leaves a body; Two bodies that part; A perch; A taking that wakes; One
  that sleeps; Ground that does something; A trap; A mark that a blow breaks; A thing kicked
  back; A room that turns; A nest; A bare face; A line said before a blow.
- **SLICE-SALTMARSH.md** (12). Water that rises and falls; A haul by several hands; A table
  paid without a death; Men who stand with you; Captives; A hand unseen; One that scatters;
  One that keeps off fire; Rafts; A stake; Breath; A thing that ends a watch.
- **SLICE-MIRINE.md** (14). A word to an enemy; A warning for a reader; A sentence on who
  strikes; A rank; A blow that is shared; A boss one climbs; A count the server keeps;
  Ground that can be cooled; A carrier; A weak side; A fixed round of blows; A light that
  weakens; Under a roof; A ride.
- **SLICE-PERUNS-BROW.md** (8). A walk that fails on turning; A hand that may not strike; A
  third side; Weather; Strength set before the fight; One that is followed; Chains that are
  cut; A pull.
- **SLICE-UNSWORN-SHORE.md** (11). Guest-right; A rule named and kept; A coat an element
  puts out; A blow turned back; One that runs; A body carried off; A hold; A table that is
  the fight's; An engine worked by hand; A lure; A slow turn.
- **SLICE-PONOR.md** (7). A third layer; Cover that crumbles; One that roams; Staggered
  together; A gift that is a debt; A thread laid; A sense.
- **SLICE-FIVE-CHURCHES.md** (9). A question; Said back; Hidden names; A shade of your own;
  A blow taught first; An oath under the guard; Twelve at once; Heard by all; Fog.
- **SLICE-POMER.md** (8). A word carried; A quest come back to; A lesson asked for; A thing
  set right; A day of the year; A promise; A face for a build; What the wall shows.
- **SLICE-GVOZD.md** (6). Once on a server; A dream that replays; A charge; A quest nobody
  gives; A neighbour covered; The line read.
- **SLICE-THE-YEAR.md** (9). A mask; One not to be spoken to; A thread that takes knots; The
  thing nobody gave; A weight that grows; A fight without an edge; Hand in hand; A truth set
  for the year; One that is fed.
- **SLICE-QUEENS-VALE-REST.md** (7). A furrow; A sickness that passes; A knock; A trail
  read; Asked again; Rows that are counted; Help at the half.

### The rules that most sheets need

A rule is counted for a sheet when the sheet's section 10 names it, as new or as needed
there too. 46 of the 129 are needed on one sheet only, 37 on two and eleven on three. These
35 are needed on four or more, and are the order to build in: each line is worth more lands
than the one below it.

| Rule | First on | Sheets | Which |
|---|---|---|---|
| The quest table | SLICE-QUEENS-VALE.md | 12 | all |
| A deed on the books | SLICE-QUEENS-VALE.md | 12 | all |
| People who talk | SLICE-QUEENS-VALE.md | 12 | all |
| A choice kept | SLICE-QUEENS-VALE.md | 12 | all |
| A thing carried | SLICE-QUEENS-VALE.md | 12 | all |
| Night, or a step | SLICE-QUEENS-VALE.md | 12 | all |
| A count to hold through | SLICE-QUARRY-HILLS.md | 10 | Quarry Hills, Saltmarsh, Mirine, the Brow, the Shore, the Ponor, Five Churches, Pomer, Gvozd, the year |
| Enemies that yield | SLICE-QUEENS-VALE.md | 9 | the Vale, Quarry Hills, Saltmarsh, Mirine, the Brow, the Shore, the Ponor, the year, the Vale's rest |
| A reading | SLICE-QUEENS-VALE.md | 8 | the Vale, Saltmarsh, Mirine, the Brow, the Ponor, Five Churches, Pomer, the Vale's rest |
| `rises` | SLICE-QUEENS-VALE.md | 8 | the Vale, Quarry Hills, Saltmarsh, Mirine, the Shore, the Ponor, Five Churches, the Vale's rest |
| Blows that do not count | SLICE-QUARRY-HILLS.md | 8 | Quarry Hills, Saltmarsh, Mirine, the Brow, the Shore, Five Churches, Pomer, the Vale's rest |
| `call` | SLICE-QUEENS-VALE.md | 7 | the Vale, Quarry Hills, Saltmarsh, Mirine, the Brow, the Ponor, Five Churches |
| Lamps | SLICE-QUEENS-VALE.md | 7 | the Vale, Saltmarsh, Mirine, the Brow, the Shore, the Ponor, Five Churches |
| One who does not strike first | SLICE-QUEENS-VALE.md | 7 | the Vale, Quarry Hills, Saltmarsh, Mirine, the Brow, the year, the Vale's rest |
| A spot a boss walks to | SLICE-QUARRY-HILLS.md | 7 | Quarry Hills, Saltmarsh, Mirine, the Brow, the Shore, the Ponor, Pomer |
| A hand unseen | SLICE-SALTMARSH.md | 7 | Saltmarsh, Mirine, the Brow, the Shore, the Ponor, Pomer, Gvozd |
| One that follows a light | SLICE-QUEENS-VALE.md | 6 | the Vale, Quarry Hills, Saltmarsh, the Brow, the Ponor, Gvozd |
| Men who stand with you | SLICE-SALTMARSH.md | 6 | Saltmarsh, the Brow, Five Churches, Pomer, Gvozd, the Vale's rest |
| A count the server keeps | SLICE-MIRINE.md | 6 | Mirine, the Brow, the Ponor, Five Churches, Pomer, Gvozd |
| A hand that may not strike | SLICE-PERUNS-BROW.md | 6 | the Brow, the Shore, the Ponor, Five Churches, the year, the Vale's rest |
| Two bodies that part | SLICE-QUARRY-HILLS.md | 5 | Quarry Hills, the Brow, the Ponor, Five Churches, Pomer |
| A perch | SLICE-QUARRY-HILLS.md | 5 | Quarry Hills, Saltmarsh, the Shore, the Ponor, the Vale's rest |
| Ground that does something | SLICE-QUARRY-HILLS.md | 5 | Quarry Hills, Saltmarsh, Mirine, the Ponor, Five Churches |
| A room that turns | SLICE-QUARRY-HILLS.md | 5 | Quarry Hills, the Brow, the Ponor, Five Churches, the Vale's rest |
| A word to an enemy | SLICE-MIRINE.md | 5 | Mirine, the Brow, the Shore, the Ponor, the Vale's rest |
| A ride | SLICE-MIRINE.md | 5 | Mirine, the Brow, the Shore, Pomer, the Vale's rest |
| One that is followed | SLICE-PERUNS-BROW.md | 5 | the Brow, Five Churches, Pomer, the year, the Vale's rest |
| `mends` | SLICE-QUARRY-HILLS.md | 4 | Quarry Hills, the Brow, the Ponor, the Vale's rest |
| A cart that is walked | SLICE-QUARRY-HILLS.md | 4 | Quarry Hills, Saltmarsh, Mirine, the Vale's rest |
| A line said before a blow | SLICE-QUARRY-HILLS.md | 4 | Quarry Hills, the Ponor, Five Churches, Pomer |
| A table paid without a death | SLICE-SALTMARSH.md | 4 | Saltmarsh, Mirine, the Brow, the Shore |
| Captives | SLICE-SALTMARSH.md | 4 | Saltmarsh, Mirine, the year, the Vale's rest |
| A thing that ends a watch | SLICE-SALTMARSH.md | 4 | Saltmarsh, the Ponor, Five Churches, the Vale's rest |
| Weather | SLICE-PERUNS-BROW.md | 4 | the Brow, Five Churches, the year, the Vale's rest |
| A day of the year | SLICE-POMER.md | 4 | Pomer, Gvozd, the year, the Vale's rest |

### The ability rows, by sheet

- **SLICE-QUEENS-VALE.md** (11). `bite`, `claw`, `claw_2`, `claw_3`, `howl`, `horn_call`,
  `grasp`, `unsaying`, `murk`, `blood_drink`, `raise_dead`.
- **SLICE-QUARRY-HILLS.md** (11). `swoop`, `trample`, `thunderbolt`, `great_blow`, `roar`,
  `burrow`, `rockfall`, `breath_ground`, `tail_sweep`, `stone_gaze`, `keg`.
- **SLICE-SALTMARSH.md** (4). `midges`, `snare`, `spit`, `night_weight`.
- **SLICE-MIRINE.md** (9). `screech`, `sea_fire`, `forfeit`, `exile`, `javelins`,
  `the_tenth`, `breath_fire`, `vent`, `ember_rain`.
- **SLICE-PERUNS-BROW.md** (7). `fairy_ring`, `hail`, `great_wind`, `breath_electric`,
  `toss`, `flaying_hook`, `tribute`.
- **SLICE-UNSWORN-SHORE.md** (11). `siren_song`, `three_knots`, `twin_blades`, `hood`,
  `brand`, `furnace`, `hot_coin`, `golden_hand`, `anchor`, `breath_air`, `downdraft`.
- **SLICE-PONOR.md** (8). `ill_look`, `spines`, `three_rows`, `breath_water`, `ice_fall`,
  `hot_chain`, `burning_seal`, `crown_cold`.
- **SLICE-FIVE-CHURCHES.md** (4). `rake`, `binding_word`, `foreign_sword`, `the_name`.
- **SLICE-POMER.md** (3). `carry`, `table_sweep`, `lamp_light`.
- **SLICE-QUEENS-VALE-REST.md** (4). `fever`, `breath_grass`, `thorn_fall`, `the_mouth`.

`core/giantbone` is a row on the Vale's sheet and `gem/pearl` on the Saltmarsh's. No other
material is new.

### Rows with no entry in BESTIARY.md

`hand_seal_miller`, `tall_son`, `kamenjar_claw`, `outcast_leader`, `outcast_shot`,
`outcast_cutter`, `levy_man`, `hydra_old_head`, `bukavac_hind`, `titan_foot`, `titan_hoops`,
`zeravac_claw`, `zeravac_tail`, `black_dog`, `white_dog`, `cutter`, `white_hind`,
`oak_root`, `drake_electric`, `grmalj_claw`, `grmalj_tail`, `behemoth_foot`, `tudun_goras`,
`tudun_kilgar`, `tudun_kraghak`, `rangaros`, `sea_serpent_coil`, `kraken_hold`, `drake_air`,
`vihor_claw`, `vihor_tail`, `drake_water`, `studen_claw`, `studen_tail`, `ice_dam`,
`chained`, `witness_face`, `host_captain`, `bone_wing`, `keltuzar`, `shadow_fire`,
`shadow_water`, `shadow_grass`, `shadow_electric`, `shadow_ground`, `shadow_air`,
`amik_bout`, `stripper`, `thorn_dragon`, `thorn_dragon_claw`, `thorn_dragon_tail`,
`ala_cloud`.

### People rows with no entry in PEOPLE.md

`dargan` (BOSSES.md 3, the Outcasts), `old_salter` (QUESTS.md, SM-T5), `salt_carter`
(QUESTS.md, SM-T6), `vila_of_gvozd` (QUESTS.md, PM-B24), `eighth_mask` (QUESTS.md, YR-1),
`widow` (QUESTS.md, QV-T5), `miners_child` (QUESTS.md, QV-T6), `stojan` (QUESTS.md, PM-B2).
Each is somebody QUESTS.md or BOSSES.md has and PEOPLE.md has not, and the sheet that needs
them to speak wrote the row. The place named is where each was found.

### The whole, read back

After the last sheet every TOML block was read back out of the twelve published sheets, 115
blocks, and the union was checked as one set of tables against the tree's own: 205 creature
rows and 129 people, 72 ability rows, 225 quest rows, 187 places, 282 posts with 1,084
bodies, and 3,083 strings under their keys. No key is there twice. Every ability a body
holds exists, sits in a slot it may sit in, and has its element on the body. Every model
named is built, and every piece of loot is in `items.toml`. Every giver is a person, every
quest's place a place, and every need and opening a quest. Every posted kind has a row,
every row that is not a person is posted somewhere, and every row has its words. No finding.

One thing it found is by design, and every sheet says it now. `opens` is a quest's own Next
line and holds nothing shut. In the whole graph a quest opens another 230 times, and 90 of
those are no need of the other; of 176 needs, 36 are of a quest whose Next does not name the
one that needs it. And the Vale's first sheet keeps its eighteen rows to the slice, so ten
of them are narrower than the whole game's: SLICE-QUEENS-VALE-REST.md 8.4 has those ten.

The posts were then read against BESTIARY.md's Post lines, both ways. Two posts it names
were on no sheet and are there now: the paymaster on the Ridge road (SLICE-QUARRY-HILLS.md)
and the one who knocks, at his door in Mlini (SLICE-QUEENS-VALE-REST.md). Seventeen times a
kind stood in a land its Post line did not name. Each was its quest's own, so the sheets
stand, and fifteen Post lines name those lands now.

