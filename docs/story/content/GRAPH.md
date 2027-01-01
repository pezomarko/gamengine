# The graph (story content 6, v0)

Every quest of QUESTS.md with what it needs and what it opens, as tables: 225 quests, land by
land. Then the loops, the knots and the dead ends that drawing it out found, and what was
done about each. The fixes are made in QUESTS.md; this file only says what they were.

Status (2026-12-25): v0, the content lead's, second round. Nothing is built. The tables are
made from QUESTS.md by reading each entry's Steps and Next, and are checked by walking them:
section 21 says how, and what came out.

## 1. How to read a table

- **Needs** is hard. The quest cannot be begun, or cannot be finished, until every part is
  met. Parts are joined by commas. Where either of two will do, it says *or*. After the
  semicolon come the needs that are not quests: a skill, a party of twelve, a night, a day
  of the year. *nothing* means it can be begun by anyone who can reach its giver.
- **Led from** is soft. These quests point at this one in their Next line: they tell the
  character it is there. None of them has to be done first.
- **Opens** is the quest's own Next line: what it leads on to. *none* is an end. Section 17
  lists every end and what it leaves in the world.
- A land's own gate is given once, above its tables, and not repeated in each row.
- A row that starts a chain has *nothing* under Needs and a dash under Led from. Section 18
  counts them.

## 2. The gates

What opens a land (`../LAND.md` 1), in this graph's terms.

| Land | Opens when | Which is |
|---|---|---|
| Monastery Valley | the character arrives | the monastery's training ground and the oath are the start (2026-12-30; before: Pomer) |
| Pomer, Quarry Hills | sworn | the oath at the altar of the valley's church (before: Queen's Vale and Quarry Hills, by the oath on the first stone) |
| The Saltmarsh, Mirine | one stone | any one of the five below |
| Perun's Brow, the Unsworn Shore, the Ponor | two stones | any two |
| The Five Churches | five stones and the Five Hands | all five stones below, and all five Hands |
| Gvozd | the calendar | the King's Road opens on a date, for everyone sworn |

**Stones.** A stone counts for a character when that character has walked its line to the
end. Tuga's, the sixth, is inside the Five Churches and opens nothing: it ends act III.

| Stone | Land | Wakes at | The line |
|---|---|---|---|
| Buga's | Monastery Valley | QV-S5 | QV-S1 to S5, braided with the Seal's hunt: S4 needs QV-H3, S5 needs QV-H4 |
| Klukas's | Quarry Hills | QH-S6 | QH-S1 to S6 |
| Lobel's | The Saltmarsh | SM-S4 | SM-S1 to S4; S4 waits for the lowest tide or for SM-H2 |
| Kosenc's | Perun's Brow | PB-S3 | PB-S1 to S3 |
| Muhlo's | The Ponor | PO-S5 | PO-S1 to S5; S5 is for twelve |
| Tuga's | The Five Churches | FC-R3 | the whole of act III |

**The order of stones is free.** Buga's and Klukas's are both open to the sworn, so either
can be a character's first. Whichever stone is walked, its last step opens whatever lands
the new count opens. The Next line of each names the usual ones only.

**Hands.** The Seal QV-H4, the Ford SM-H4, the Pen MI-H5, the Purse US-H5, the Witness
PO-H4. Their order is the chamberlain's (section 14, the first loop).

**Skills.** Two are learned in Pomer and needed far from it.

| Skill | Learned at | Needed by |
|---|---|---|
| The Latin letters | PM-C7 | PM-L4, MI-F2, QV-T1; MI-H1 unless Vladislav walks beside you; PM-L7 reads better with them |
| The people's letters | PM-L1 | PM-L2, PM-L6; a reader for FC-D3 and for the word's way in FC-N1; an Elder has them from the start |

**For twelve.** PM-A4, PO-S5, FC-R1, FC-R2, FC-R3, GV-C1. PB-K5 is for twelve or for every
party that is there. FC-N1 is for many. MI-T2 wants twelve carriers.

**The calendar.** These wait for a time and not for a deed.

| When | Steps |
|---|---|
| By night | QV-H4, MI-H2, the field of FC-N1 and FC-N3, the School of FC-R1 to R5 |
| The tide | SM-T2 at its turn; SM-S4 at the year's lowest, or any low water once SM-H2 is done |
| Once a week | FC-W1 (the relief), FC-N4 |
| A feast of the year | YR-1 to YR-6, each on its own; PM-L6 on any; PB-S4 on the Thunderer's day; MI-T2 and MI-T6 on the night the dead are fed |
| Once on a server | GV-R1 to R6, and the body steps that fall in them: PM-B18, PM-B24, PM-B30, PM-B32, with PM-B28 before and PM-B22 after. On the day of the muster the Watch and the King's Road are open to everyone sworn |

Nothing on the way to Tuga's stone waits for a feast. Section 15 says what had to change
for that to be true.

## 3. Pomer

Opens when: the character arrives.

Pomer has no gate of its own. Several of its quests are walked in other lands, and their
rows say which.

**The court**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PM-C1 The king's bread | nothing | - | PM-K2 |
| PM-C2 The muster | nothing | - | PM-K1 |
| PM-C3 The shield | the Warden put down | - | PM-C4 |
| PM-C4 Seven at a door | PM-C3 or PM-E1 | - | QV-H1, PM-C5 |
| PM-C5 One name at a time | PM-C4, QV-H4; one proof for each of five visits (section 14) | SM-H4, MI-H5, US-H5, PO-H4 | SM-H1, MI-H1, US-H1, PO-H1, FC-W1 |
| PM-C6 The door-keeper's tally | nothing | - | GV-R2 |
| PM-C7 Two pages | nothing | - | PM-L4 |

**The kindreds**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PM-K1 A debt of honour | nothing | PM-C2 | none |
| PM-K2 Twelve empty places | nothing | PM-C1 | FC-N1 |
| PM-K3 A name for the boy | nothing | - | none |
| PM-K4 Ask me once | nothing | - | GV-C2 |
| PM-K5 The twelfth | nothing | - | QH-T7 |
| PM-K6 Stone and chisels | nothing | - | PM-L6 |

**The two liturgies**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PM-L1 The first letter | nothing | - | PM-L2, PM-L6 |
| PM-L2 The branded priest | PM-L1 | - | none |
| PM-L3 One feather | a feather of the Firebird, at the Arena | - | PM-E6 |
| PM-L4 A long answer | PM-C7; the Latin letters | - | PM-E2 |
| PM-L5 The archdeacon's question | nothing | - | none |
| PM-L6 The feast in two tongues | PM-L1; the people's letters; any feast of the year | PM-K6 | FC-D3 |
| PM-L7 His bell | nothing | - | FC-R4 |

**Envoys and strangers**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PM-E1 The paper with the seal | nothing | - | PM-C4 |
| PM-E2 Two hundred bezants | nothing | PM-L4 | none |
| PM-E3 A tenth | MI-H3 | - | none |
| PM-E4 A bout for a secret | nothing | - | GV-R1 |
| PM-E5 To the man | nothing | - | QH-T3 |
| PM-E6 One question | PM-L3; the feather given to Zlata | - | none |

**The Arena**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PM-A1 First sand | nothing | - | PM-A2 |
| PM-A2 Three masters | PM-A1 | - | PM-A4 |
| PM-A3 One brazier | nothing | - | none |
| PM-A4 On one note | PM-A2; twelve sworn | - | FC-R3 |

**The eight bodies**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PM-B1 Soldier: the dusk watch | a Soldier | - | PM-B2 |
| PM-B2 Soldier: the man on your left | PM-B1; a Soldier; Monastery Valley open | QV-T1 | PM-B17, GV-R2 |
| PM-B17 Soldier: a file of ten | PM-B2; a Soldier; the Saltmarsh open | - | PM-B18 |
| PM-B18 Soldier: the third charge | PM-B17, GV-R3; a Soldier; at Gvozd | - | GV-R5 |
| PM-B3 Veteran: before he is asked | a Veteran | - | PM-B4 |
| PM-B4 Veteran: a face he knows | PM-B3; a Veteran; Mirine open | - | PM-B19 |
| PM-B19 Veteran: one who was there | PM-B4, PO-H4; a Veteran | - | PM-B20 |
| PM-B20 Veteran: the same ground | PM-B19, FC-D5; a Veteran; the Five Churches open | - | FC-R3 |
| PM-B5 Brute: strong from work | a Brute | - | PM-B6, PM-F1 |
| PM-B6 Brute: tall family | PM-B5; a Brute; Quarry Hills open | - | PM-B21, QH-T7 |
| PM-B21 Brute: the other end | PM-B6; a Brute; the Unsworn Shore open | - | PM-B22 |
| PM-B22 Brute: the king's stone | PM-B21, GV-R6; a Brute; at Gvozd | - | GV-R7 |
| PM-B7 Huntress: whose are you | a Huntress; Monastery Valley open | - | PM-B8 |
| PM-B8 Huntress: over the ice | PM-B7; a Huntress; Monastery Valley open | - | PM-B23, QV-T3 |
| PM-B23 Huntress: the white hind | PM-B8; a Huntress; Perun's Brow open | - | PM-B24 |
| PM-B24 Huntress: the way down | PM-B23, GV-R3; a Huntress; at Gvozd | - | GV-R4 |
| PM-B9 Sorceress: whom she does not name | a Sorceress | - | PM-B10 |
| PM-B10 Sorceress: the margin | PM-B9; a Sorceress; Monastery Valley open | - | PM-B25, FC-N2 |
| PM-B25 Sorceress: the man who watches | PM-B10; a Sorceress; the Ponor open | - | PM-B26 |
| PM-B26 Sorceress: the door | PM-B25, FC-W2; a Sorceress; the Five Churches open | - | FC-N2 |
| PM-B11 Elder: the cut leaf | a Elder; the Saltmarsh open | - | PM-B27 |
| PM-B27 Elder: nobody named it | PM-B11; a Elder; the Ponor open | - | PM-B12 |
| PM-B12 Elder: the fourth remedy | PM-B27, FC-W2; a Elder; the Five Churches open | - | PM-B28, FC-N2 |
| PM-B28 Elder: the copy | PM-B12; a Elder; before the muster | - | GV-R2 |
| PM-B13 Whelp: taller than he is | a Whelp | - | PM-B14 |
| PM-B14 Whelp: the king's horse | PM-B13; a Whelp | - | PM-B29, FC-W3 |
| PM-B29 Whelp: word for word | PM-B14; a Whelp; Perun's Brow open | - | PM-B30 |
| PM-B30 Whelp: the standard | PM-B29, GV-R3; a Whelp; at Gvozd | - | GV-R5 |
| PM-B15 Thief: if it pays | a Thief | - | PM-B16 |
| PM-B16 Thief: guest-right | PM-B15; a Thief; the Unsworn Shore open | - | PM-B31, US-T1 |
| PM-B31 Thief: half a stick | PM-B16; a Thief; the Unsworn Shore open | - | PM-B32 |
| PM-B32 Thief: for nothing | PM-B31, GV-R4; a Thief; at Gvozd | - | GV-R6 |

**The Undercroft's lowest course (the Mudflood in Pomer)**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PM-F1 What has fallen | PM-B5 or QH-S3; the Warden put down | - | PM-F2 |
| PM-F2 The sealed doorway | PM-F1 | - | PM-F3 |
| PM-F3 Two readers | PM-F2 | - | PM-F4 |
| PM-F4 The table that is laid | PM-F3 | - | PM-F5 |
| PM-F5 Seal it again | PM-F4 | - | QV-F1 |

## 4. Monastery Valley

Opens when: sworn.

**Buga's stone: the feast**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| QV-S1 The boundary mark | nothing | - | QV-S2 |
| QV-S2 The one who is left | QV-S1 | - | QV-S3, QV-H1 |
| QV-S3 Bread and the first cup | QV-S2 | - | QV-S4 |
| QV-S4 The first cup | QV-S3, QV-H3 | - | QV-S5 |
| QV-S5 Buga's day | QV-S4, QV-H4 | - | SM-S1, MI-H1 |

**The Seal**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| QV-H1 Corn that comes back ground | QV-S2 or PM-C4 | - | QV-H2 |
| QV-H2 One at each new moon | QV-H1 | - | QV-H3 |
| QV-H3 The mill at night | QV-H2 | - | QV-S4, QV-H4 |
| QV-H4 The Seal | QV-H3; by night | - | QV-S5, PM-C5 |

**The Vale's troubles**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| QV-T1 Read it first | a reader of Latin (PM-C7), one's own or a friend's | - | PM-B2 |
| QV-T2 The furrow | nothing | - | none |
| QV-T3 Not on his list | nothing | PM-B8 | PB-K3 |
| QV-T4 The third cask | nothing | - | PB-S1, US-T3 |
| QV-T5 The queen's grant | nothing | - | none |
| QV-T6 Two and one | nothing | - | QH-S1 |
| QV-T7 The one who knocks | nothing | - | PB-T2 |

**The Sleeper (the Mudflood in the Vale)**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| QV-F1 Where told not to | nothing | PM-F5 | QV-F2, QV-F3 |
| QV-F2 A rib is a beam | QV-F1 | - | QV-F3 |
| QV-F3 Fill it in | QV-F1 | QV-F2 | QV-F4 |
| QV-F4 Ten thousand | QV-F3, PM-F3, QH-F3, SM-F3, MI-F3, PB-F3, US-F3, PO-F3 | - | none |

## 5. Quarry Hills

Opens when: sworn.

**Klukas's stone: the price**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| QH-S1 The knock at the Door | the kobolds' knock (QV-T6), or three days at the market with a bare face | QV-T6 | QH-S2, QH-J3 |
| QH-S2 The Seven's half | QH-S1 | - | QH-S3 |
| QH-S3 A mark beside the knot | QH-S2; the king's leave | - | QH-S4, PM-F1 |
| QH-S4 A place at table | QH-S3 | - | QH-S5 |
| QH-S5 The word rest | QH-S4 | QH-T6 | QH-S6 |
| QH-S6 The stone comes home | QH-S5 | - | QH-J1, QH-J2 |

**What the Stonefolk decide**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| QH-J1 Three shots | QH-S6 | - | GV-R2 |
| QH-J2 Dargan's hearing | the Outcasts put down | QH-S6, QH-J3 | none |
| QH-J3 To three falls | QH-S1; alone | - | QH-J2 |

**The hills' troubles**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| QH-T1 Eleven under the heap | nothing | - | QH-F1, QH-T8 |
| QH-T2 They aim at the ox | nothing | - | QH-T3 |
| QH-T3 Where the drummer stands | nothing | PM-E5, QH-T2 | PB-K1 |
| QH-T4 Lime | nothing | - | none |
| QH-T5 The worst place | nothing | - | none |
| QH-T6 A better question | nothing | - | QH-S5 |
| QH-T7 Nine sons | nothing | PM-K5, PM-B6 | GV-R2 |
| QH-T8 Quiet | nothing | QH-T1 | none |

**The rib (the Mudflood in the Quarry Hills)**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| QH-F1 Where the quarry stops | nothing | QH-T1 | QH-F2 |
| QH-F2 Not from the head | QH-F1 | - | QH-F3 |
| QH-F3 Courses | QH-F2 | - | QV-F4 |

## 6. The Saltmarsh

Opens when: one stone.

**Lobel's stone: the lowest tide**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| SM-S1 A hand higher | nothing | QV-S5 | SM-S2, SM-H1 |
| SM-S2 Forty names | SM-S1 | - | SM-S3 |
| SM-S3 The Dog-king's Mound | SM-S2 | - | SM-S4, SM-F2 |
| SM-S4 The lowest tide | SM-S3; the year's lowest tide, or the sea-gate shut (SM-H2) | - | PB-S1, US-T1, PO-S1 |

**The Ford**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| SM-H1 Bread on the last stake | SM-S1 or PM-C5 | - | SM-H2 |
| SM-H2 Shut the gate | SM-H1 | - | SM-H3 |
| SM-H3 A pot for a pot | SM-H2 | SM-T2 | SM-H4 |
| SM-H4 The Ford | SM-H3 | - | PM-C5 |

**The marsh's troubles**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| SM-T1 Come tomorrow for salt | nothing | - | none |
| SM-T2 Is the war over | the turn of the tide | - | SM-H3 |
| SM-T3 A sack of nails | nothing | - | none |
| SM-T4 The pots that went out | nothing | - | none |
| SM-T5 What bellows | nothing | - | none |
| SM-T6 His meadow | nothing | - | none |

**The Sunken Court (the Mudflood in the Saltmarsh)**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| SM-F1 Windows for doors | nothing | - | SM-F2 |
| SM-F2 Under the heap | SM-F1, SM-S3 | - | SM-F3 |
| SM-F3 The oldest pan | SM-F2 | - | QV-F4 |

## 7. Mirine

Opens when: one stone.

**The Pen**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| MI-H1 No armed man crosses this line | the Latin letters (PM-C7), or Vladislav beside you | PM-C5, QV-S5 | MI-H2 |
| MI-H2 The watchword | MI-H1; by night | - | MI-H3 |
| MI-H3 The Market of Men | MI-H2 | - | MI-H4, PM-E3 |
| MI-H4 Are you the relief | MI-H3 | - | MI-H5 |
| MI-H5 The Pen | MI-H4 | - | PM-C5 |

**Mirine's troubles**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| MI-T1 The arm of a senator | nothing | - | none |
| MI-T2 Twelve jars | the night the dead are fed; twelve carriers | - | MI-F2 |
| MI-T3 Gold of full weight | nothing | - | none |
| MI-T4 A name for the one who cries | nothing | - | none |
| MI-T5 Eleven and me | nothing | - | FC-D3 |
| MI-T6 Bread on the tombs | the night the dead are fed | - | US-T3 |

**The older walls (the Mudflood in Mirine)**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| MI-F1 Whose wall | nothing | - | MI-F2 |
| MI-F2 In the likeness | MI-F1, PM-C7; the Latin letters | MI-T2 | MI-F3 |
| MI-F3 It is written | MI-F2 | - | QV-F4 |

## 8. Perun's Brow

Opens when: two stones.

**Kosenc's stone: the promise**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PB-S1 The line they walked | nothing | QV-T4, SM-S4 | PB-S2 |
| PB-S2 An acorn | PB-S1; a storm of the kams' drumming | - | PB-S3 |
| PB-S3 Three promises | PB-S2 | PB-T1 | PB-S4, PB-J1, PB-J2, PB-T6 |
| PB-S4 Said exactly | PB-S3; the Thunderer's day | - | none |

**What the Green Court decides**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PB-J1 The foreman's brother | PB-S3 | - | GV-R2 |
| PB-J2 The ones below | PB-S3; a second acorn (PB-S2 again) | - | PB-F2 |

**The Ring**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PB-K1 Nine banks | nothing | QH-T3 | PB-K2, PB-K5 |
| PB-K2 The Breaker's tent | PB-K1 | - | PB-K3 |
| PB-K3 Three standards | PB-K5 | QV-T3, PB-K2 | PB-K4 |
| PB-K4 Wake him or not | PB-K3; the drums of all nine banks silenced | - | PB-F1 |
| PB-K5 The wall-breaker | PB-K1; twelve, or every party there | - | PB-K3 |

**The Brow's troubles**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PB-T1 By the keel | PB-S1 | - | PB-S3 |
| PB-T2 The crossroads | nothing | QV-T7 | US-T9 |
| PB-T3 One egg a year | nothing | - | PB-F1 |
| PB-T4 Fair weather for milk | nothing | - | PB-T7, FC-R1 |
| PB-T5 One denar | nothing | - | none |
| PB-T6 Three flights | PB-S3 | - | none |
| PB-T7 The liar at the stone | PB-T4 | - | FC-R3 |

**The forehead (the Mudflood on the Brow)**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PB-F1 Two hollows | PB-T3 | PB-K4 | PB-F2 |
| PB-F2 The seam | PB-F1, PB-J2 | - | PB-F3 |
| PB-F3 The fourth oak | PB-F2 | - | QV-F4 |

## 9. The Unsworn Shore

Opens when: two stones.

**The Purse**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| US-H1 A Kacic counted that gold | PM-C5, QV-H4, SM-H4, MI-H5; the chamberlain has named Pribigoj | - | US-H2 |
| US-H2 He counted his change twice | US-H1 | - | US-H3 |
| US-H3 Three binders' wages | US-H2 | - | US-H4 |
| US-H4 The hearing | US-H3, MI-H5 or PM-L4 | - | US-H5 |
| US-H5 The Purse | US-H4 | - | PM-C5 |

**The Shore's troubles**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| US-T1 The Wreckers' Lights | nothing | PM-B16, SM-S4 | US-T2, US-T8 |
| US-T2 Cargo | nothing | US-T1 | US-T4 |
| US-T3 A song she has not heard | nothing | QV-T4, MI-T6 | US-F2 |
| US-T4 Three ships | nothing | US-T2 | GV-R2 |
| US-T5 Three knots | nothing | - | US-T7 |
| US-T6 Where each one goes | nothing | - | US-T7 |
| US-T7 A tenth of the salt | a crossing to the Stack (US-T5, US-T6 or the tithe-boat); a sack of Solila's salt | US-T5, US-T6 | none |
| US-T8 The fourth ship | US-T1; a pearl of the reef (US-F2); sea fire from the Greeks' Camp | US-F1 | none |
| US-T9 The upper town | nothing | PB-T2 | none |

**The spine (the Mudflood on the Shore)**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| US-F1 Three stones | nothing | - | US-F2, US-T8 |
| US-F2 A long back | US-F1 | US-T3 | US-F3 |
| US-F3 No head | US-F2 | - | QV-F4 |

## 10. The Ponor

Opens when: two stones.

**Muhlo's stone: the Maze**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PO-S1 Forty planks | nothing | SM-S4 | PO-S2 |
| PO-S2 News of the sky | PO-S1 | - | PO-S3 |
| PO-S3 A mirror | PO-S2 | - | PO-S4 |
| PO-S4 Which way is out | PO-S3 | - | PO-S5 |
| PO-S5 The middle | PO-S4; twelve | - | PO-H2 |

**The Witness**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PO-H1 Two words | PM-C5, QV-H4, SM-H4, MI-H5, US-H5; the chamberlain has named Vitomisl | - | PO-H2 |
| PO-H2 Every link a name | PO-H1, PO-S5 | - | PO-H3 |
| PO-H3 One thing each | PO-H2 | - | PO-H4 |
| PO-H4 The Witness | PO-H3 | - | PM-C5 |

**The Ponor's troubles**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PO-T1 The cold day | nothing | PO-T2 | none |
| PO-T2 Dry feet | nothing | - | PO-T1 |
| PO-T3 Hold out your tongue | nothing | - | none |
| PO-T4 Salt for the blind | Vida's red thread; a block of Solila's salt | - | PO-F1 |
| PO-T5 Bees in winter | nothing | - | none |

**The swallow-hole (the Mudflood in the Ponor)**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| PO-F1 Where it drained | PO-T4 | - | PO-F2 |
| PO-F2 Break it unread | PO-F1 | - | PO-F3 |
| PO-F3 The last stone | PO-F2 | - | QV-F4 |

## 11. Act III: the Five Churches

Opens when: five stones and the Five Hands.

**The Watch**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| FC-W1 The relief | nothing | PM-C5 | FC-W2 |
| FC-W2 A hundred breaths | FC-W1 | - | FC-W3, FC-D1 |
| FC-W3 Bread for the Templars | FC-W2 | PM-B14 | none |

**The five doors, by day**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| FC-D1 The Seal's church | FC-W2, QV-H4; the seal | - | FC-D2 |
| FC-D2 The Ford's church | FC-W2, SM-H4; the sceptre | FC-D1 | FC-D3 |
| FC-D3 The Pen's church | FC-W2, MI-H5; the charter; a reader of the people's letters (PM-L1), or Vladislav (MI-T5) | PM-L6, MI-T5, FC-D2 | FC-D4 |
| FC-D4 The Purse's church | FC-W2, US-H5; the banner | FC-D3 | FC-D5 |
| FC-D5 The Witness's church | FC-W2, PO-H4; the crown's cross | FC-D4 | FC-N1, FC-N3 |

**The field, by night**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| FC-N1 Called home | FC-D1, FC-D2, FC-D3, FC-D4, FC-D5; many; the Widows' Book (PM-K2) for the word's way | PM-K2 | FC-R1 |
| FC-N2 The margin | FC-W2, PM-B10 or FC-R5; a name to read; an Elder's PM-B12 and a Sorceress's PM-B26 come first | PM-B26, PM-B12 | FC-R1, FC-R5 |
| FC-N3 The knuckles | FC-D5; one party at the crossbows | - | FC-N4 |
| FC-N4 The holes | FC-W1; by day, once a week | FC-N3 | none |

**The School and the stone**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| FC-R1 The examination | FC-N1; twelve, sworn, all six elements among them | PB-T4, FC-N2 | FC-R2 |
| FC-R2 The lesson | FC-R1; twelve | - | FC-R3, FC-R5 |
| FC-R3 The people's oath | FC-R2; twelve | PM-A4, PM-B20, PB-T7 | FC-R4 |
| FC-R4 Once | FC-R3 | PM-L7 | GV-C1 |
| FC-R5 The master's chair | FC-R2 | FC-N2 | FC-N2 |

## 12. Act IV: to Gvozd

Opens when: the calendar.

**The crown**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| GV-C1 The descent | FC-R4; twelve | - | GV-C2 |
| GV-C2 Whose crown | GV-C1 | PM-K4 | GV-R1 |

**The road and the mountain**

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| GV-R1 The road north | the calendar | PM-E4, GV-C2 | GV-R2 |
| GV-R2 The muster | the calendar: on that day the Watch and the road are open to everyone sworn | PM-C6, PM-B2, PM-B28, QH-J1, QH-T7, PB-J1, US-T4, GV-R1 | GV-R3 |
| GV-R3 A mile in the fog | GV-R2 | - | GV-R4 |
| GV-R4 The mountain | GV-R3 | PM-B24 | GV-R5 |
| GV-R5 What is kept | GV-R4 | PM-B18, PM-B30 | GV-R6 |
| GV-R6 Twelve in the hall | GV-R5 | PM-B32 | GV-R7 |
| GV-R7 The King's Grave | after the battle; open to those who came late | PM-B22, GV-R6 | none |

## 13. The year

Opens when: its feast.

A ring, not a line: section 14. It can be entered at any feast, so no step needs the one
before it. What a feast kept leaves behind makes the next lighter, and that is all.

| Quest | Needs | Led from | Opens |
|---|---|---|---|
| YR-1 Seven masks | the turn of the year | YR-6 | YR-2 |
| YR-2 The straw woman | the day winter ends | YR-1 | YR-3 |
| YR-3 The green boy | the Green Rider's day | YR-2 | YR-4 |
| YR-4 Over the fire | midsummer night | YR-3 | YR-5 |
| YR-5 An oath-helper | the Thunderer's day | YR-4 | YR-6 |
| YR-6 A place at table | the night the dead are fed | YR-5 | YR-1 |

## 14. The three loops

Followed by their Next lines alone, three sets of quests go round. Each is meant, and none
of them is a knot once it is read rightly. No hard need goes round anywhere in the graph.

**The chamberlain's five visits.** PM-C5 is one entry and five visits. Each visit brings a
Hand's proof and buys the next name.

| Visit | Brings | From | Buys | Which opens |
|---|---|---|---|---|
| first | the seal | QV-H4 | the Ford's name | SM-H1 |
| second | the sceptre | SM-H4 | the Pen's name | MI-H1 |
| third | the charter | MI-H5 | the Purse's name | US-H1 |
| fourth | the banner | US-H5 | the Witness's name | PO-H1 |
| fifth | the crown's cross | PO-H4 | no name: a word to the Tugomirici | FC-W1 |

The Seal's own name comes earlier, from PM-C4. The Ford's hunt and the Pen's can be begun
from their own lands before he names them (SM-S1 leads to SM-H1; MI-H1 needs only the
letters). The Purse's and the Witness's cannot: US-H1 and PO-H1 wait for the name. So the
Hands fall in the chamberlain's order, with the second and third free to change places. A
proof brought out of its turn buys the next name he has not yet given.

**Galdot's two halves.** FC-N2 is asked at the first meeting (FC-W2) and finished when a
name is read. Asked, it leads on to FC-R1 and FC-R5, because he tells then what he knows.
Read, it ends. The name comes from PM-B10 or from FC-R5, so FC-R5 points back at it.

| Half | Needs | Opens |
|---|---|---|
| FC-N2 asked | FC-W2 | FC-R1, FC-R5 |
| FC-N2 read | a name: PM-B10 or FC-R5; for an Elder PM-B12 first; for a Sorceress PM-B26 first | none |

**The year.** YR-1 to YR-6 and round again. It is a ring by design: the last feast leaves
the mask that the first one needs a leader for.

## 15. Knots found, and what was done

A knot is a place where the graph, read strictly, could not be walked, or said two things.
Sixteen were found. Two of them were in quests added this round.

| Knot | What was wrong | What was done |
|---|---|---|
| The naming loop | PM-C5 pointed at four hunts and each hunt pointed back at it. Its text said both that he names the next and that the hunts go in any order. US-H1 and PO-H1 cannot begin unnamed, yet SM-S4 pointed at US-H1. | PM-C5 is five visits, each proof buying one name in his order (section 14). PM-C4 now points at QV-H1, the fifth visit at FC-W1, and SM-S4 at US-T1. |
| Galdot's rest | FC-N2 pointed at FC-R1 and FC-R5 pointed back at FC-N2. A name read early would have shut out the Elder's PM-B12, the Sorceress's PM-B26, and the giver of FC-R5, who is Galdot. | FC-N2 has two halves. He is not read to before PM-B12 or PM-B26. Tugomir asks for the book if Galdot rests. The prayer book can be handed on. FC-R2 points at FC-R5. |
| The archers behind a summer feast | PB-J1 hung on PB-S4, which is kept on the Thunderer's day alone. In a server's first year that day falls after Gvozd, where the archers are wanted. | PB-J1 hangs on PB-S3, with PB-J2 and PB-T6. PB-S4 is an end. |
| The storm and the thunder dragon | The acorn of PB-S2 needed a great storm. Grmalj beaten gives the summit clear weather for a season. One party's win would have shut Kosenc's stone to everyone else. | The kams drum up a storm of their own: PB-S2, the Old Oak and Grmalj in BOSSES.md, the kam in BESTIARY.md. |
| The gate of the Ring | PB-K1 names a gate that only a beast can break. Nothing opened it, and PB-K3 raided past it. | PB-K5, new this round, opens it. PB-K3 now begins with the gate open. |
| The Footing, for Brutes only | PM-F1 had one way in, the Brute's PM-B5. Behind it stand the whole Mudflood line of Pomer and the monk's count, since QV-F4 needs PM-F3. | PM-F1 opens to anyone the Stonefolk count a guest: PM-B5 or QH-S3. QH-S3 points at it. |
| The Widows' Book as a lock | FC-N1 began With the Widows' Book (PM-K2). Read strictly, a quest in Pomer that can be missed would have shut the School. | The book is the word's way. The sword's way stands without it, and FC-N1 says so. |
| The second acorn | PB-J2 asked for an acorn after PB-S3 had put it in the ground. | PB-J2 says the Oak gives another each time the kams are put down. |
| The second stone by another road | Klukas's stone can be a character's first or second, but QH-S6 led nowhere beyond the hills. | A rule, in QUESTS.md's reading notes and in section 2 here: a stone's last step opens what the count opens. |
| A fourth step with the Stonefolk | PM-B5, QH-S3, QH-S6 and QH-J2 gave four steps of standing where the scale has three. | QH-J2 gives one who is kin already Tvrdan's thanks. |
| Calendar words in the year's table | It said QV-T3 and PM-B8 end on the Green Rider's day, and that PB-S3 can be begun only at midsummer or by a guest-word. Read strictly, the Shepherd's leave and Kosenc's stone waited for a date. | Reworded. Neither waits. PB-S3 wants the law-speaker's word (PB-S1), a guest-word (QV-T4), or that one night. |
| Two quests with one name | PM-B27, new this round, had the title and the cure of MI-T4. | Retitled, and paired with it: at the Baths the name is found, at Slapovi it has to be given. |
| The Brute's second step | PM-B5 pointed at the Footing and not at PM-B6. | It points at both. |
| The pearl | US-T8 asks for a pearl of the reef and did not say where one is had. | It names US-F2. |
| The hole and the map | QV-F3 hung on QV-F2, the bone-digger's map. The prior's ruling follows from the boy's hole and not from the map, and a first slice of the Vale leaves the digger out (SLICE-QUEENS-VALE.md). | QV-F3 needs QV-F1 alone, and QV-F1 points at both. |
| The muster in a closed land | GV-R2 is for everyone sworn, and is held at the Watch, which stands in a land that opens only to five stones and five Hands. | GV-R2 says that on that day the Watch and the road are open to everyone sworn. |

## 16. Dead ends found, and what was done

A dead end is a quest with no way in, or one that pointed nowhere while something else read
its proof.

| Where | What was wrong | What was done |
|---|---|---|
| QH-J2 | No step led to the Outcasts, whom it follows. | QH-S6 and QH-J3 lead to it. |
| PB-J2, PB-T6 | Both want the Court's leave, and nothing led from the step that gives it. | PB-S3 leads to both. |
| FC-N3 | It wants the field by night, and nothing led from the step that opens it. | FC-D5 leads to it. |
| FC-R5 | Beyond the lesson-room, and unled. | FC-R2 leads to it, and so does the asking in FC-N2. |
| FC-W1 | Act III had no step leading into it. | The fifth visit of PM-C5. |
| PM-C6 | Its proof is read at the muster, and it pointed nowhere. | It points at GV-R2. |
| PM-L6 | It needs the people's letters, and PM-L1 did not point at it. | PM-L1 points at it. |
| PM-B4, PB-T2, US-T5, US-T6 | Ended in none in the first round. | They lead on: to PM-B19, US-T9 and US-T7. |
| Seven fights with no quest | Kamenjar, Vihor, Grmalj, the Kraken, the Behemoth, Tvrdan's bout, the vampire of Vala. | QH-T8, US-T7, PB-T7, US-T8, PB-K5, QH-J3, US-T9. |

## 17. Ends

The 35 quests whose Next is none, with what each leaves behind. These are ends and not dead
ends: a trouble settled, a choice kept, a right won. Nothing else waits on them.

| Quest | What it leaves |
|---|---|
| PM-K1 A debt of honour | The smith's son drills in the Yard from then on. |
| PM-K3 A name for the boy | The boy has a new name by spring, and which one depends on the door he was sent to. |
| PM-L2 The branded priest | A choice: he is freed and silent, or he stays and teaches. |
| PM-L5 The archdeacon's question | A choice. Naming her teacher costs standing with the old faith, and buys none anywhere. |
| PM-E2 Two hundred bezants | A choice. By the third way the envoy declines in writing, and the kindreds are shown the paper. |
| PM-E3 A tenth | A choice. Taken, her silver stays on the books beside the ledger. |
| PM-E6 One question | One hunt shortened. |
| PM-A3 One brazier | The brazier is lit: every bout on the server is that much further from waking him. |
| QV-T2 The furrow | Mlini's furrow holds for a year. |
| QV-T5 The queen's grant | The widow keeps her field. |
| QV-F4 Ten thousand | The count: ten thousand years, seven times over. |
| QH-J2 Dargan's hearing | A choice the dwarves remember. |
| QH-T4 Lime | The bridge is free. |
| QH-T5 The worst place | The mill stands. |
| QH-T8 Quiet | A quiet season is promised: Kamenjar yields to this character without a fight to the end. |
| SM-T1 Come tomorrow for salt | A choice. Rusa can teach the girl to stop. |
| SM-T3 A sack of nails | A choice. |
| SM-T4 The pots that went out | The road can be walked at dusk. |
| SM-T5 What bellows | A place on a raft when Solila goes out. |
| SM-T6 His meadow | The salt road is known. |
| MI-T1 The arm of a senator | One statue stands still for good. |
| MI-T3 Gold of full weight | A choice. |
| MI-T4 A name for the one who cries | The Baths are quiet. |
| PB-S4 Said exactly | Has sworn in the old form. |
| PB-T5 One denar | A choice. Told the truth, he puts down his spear and the pass is unwatched. |
| PB-T6 Three flights | One ride a season, to any land's landmark. |
| US-T7 A tenth of the salt | The kingdom's tithe is paid for a season: Vihor yields to this character without a fight to the end. |
| US-T8 The fourth ship | The prince's fourth ship, afloat. |
| US-T9 The upper town | A choice. Staked, the upper town opens its doors after dark. |
| PO-T1 The cold day | The cold day is promised: Studen yields to this character without a fight to the end. |
| PO-T3 Hold out your tongue | The mute tongue, for as long as it is kept secret. |
| PO-T5 Bees in winter | The hives winter at the mill. |
| FC-W3 Bread for the Templars | A choice, kept for the character and counted for the server. |
| FC-N4 The holes | The server's count of holes filled. |
| GV-R7 The King's Grave | For one who came late: was there, in the dream. |

## 18. Starts

The 54 quests that need nothing and are led to by nothing: a giver stands in an open place
and asks. The eight bodies' first steps are eight more.

| Land | Starts |
|---|---|
| Pomer | PM-C1, PM-C2, PM-C3, PM-C6, PM-C7, PM-K3, PM-K4, PM-K5, PM-K6, PM-L1, PM-L3, PM-L5, PM-L7, PM-E1, PM-E4, PM-E5, PM-A1, PM-A3 |
| Monastery Valley | QV-S1, QV-T1, QV-T2, QV-T4, QV-T5, QV-T6, QV-T7 |
| Quarry Hills | QH-T1, QH-T2, QH-T4, QH-T5, QH-T6 |
| The Saltmarsh | SM-T1, SM-T2, SM-T3, SM-T4, SM-T5, SM-T6, SM-F1 |
| Mirine | MI-T1, MI-T2, MI-T3, MI-T4, MI-T5, MI-T6, MI-F1 |
| Perun's Brow | PB-T3, PB-T4, PB-T5 |
| The Unsworn Shore | US-T5, US-T6, US-F1 |
| The Ponor | PO-T2, PO-T3, PO-T4, PO-T5 |

## 19. Long reaches

Steps that need, or read, something from far back. None is a knot. Each is a place where a
player can arrive without the thing, so the game should say what is missing.

| Step | Reaches back to | For what |
|---|---|---|
| FC-N1 | PM-K2 | the Widows' Book: the word's way with the Dead Host |
| FC-D3 | PM-L1, or MI-T5 | somebody who reads the people's letters |
| FC-N2 | PM-B10, or FC-R5 | Galdot's name |
| US-H4 | MI-H5, or PM-L4 and so PM-C7 | a writing that voids the Purse's deed |
| US-T8 | US-F2; Mirine | a pearl of the reef; the Greek's sea fire |
| US-T7, PO-T4 | the Saltmarsh | Solila's salt: the pan-master's, SM-T6's block, or SM-S4's measure |
| PO-T4 | Pomer | Vida's red thread |
| PB-S3 | PB-S1, or QV-T4 | a word that lets one into the Grove |
| QH-S1 | QV-T6 | the kobolds' knock; three days at the market will also do |
| PM-E6 | PM-L3, and the Firebird | the lamp lit |
| QV-F4 | PM-F3 and six lands' last Mudflood steps | the monk's seven stones |
| GV-R2 | PM-B2, PM-B17, PM-C6, QH-J1, QH-T7, PB-J1, US-T4 | who stands in the line, and where |
| FC-R3 | PM-B3, PM-B20, PM-A4, PB-T7 | what the Traitor King says, who speaks first, the one bell-note, the dragon's due |
| GV-R5, GV-R6, GV-R7 | PM-B18, PM-B24, PM-B30, PM-B32, PM-B22 | what the eight bodies did on the mountain |

## 20. The spine

The fewest quests that take a character from the oath to Tuga's stone: five stones, five
Hands, and act III. Where either of two will do, the one already on the way is taken.

| Land | Quests on the spine |
|---|---|
| Pomer | 3: PM-C3, PM-C4, PM-C5 |
| Monastery Valley | 9: QV-S1, QV-S2, QV-S3, QV-S4, QV-S5, QV-H1, QV-H2, QV-H3, QV-H4 |
| Quarry Hills | 6: QH-S1, QH-S2, QH-S3, QH-S4, QH-S5, QH-S6 |
| The Saltmarsh | 8: SM-S1, SM-S2, SM-S3, SM-S4, SM-H1, SM-H2, SM-H3, SM-H4 |
| Mirine | 5: MI-H1, MI-H2, MI-H3, MI-H4, MI-H5 |
| Perun's Brow | 3: PB-S1, PB-S2, PB-S3 |
| The Unsworn Shore | 5: US-H1, US-H2, US-H3, US-H4, US-H5 |
| The Ponor | 9: PO-S1, PO-S2, PO-S3, PO-S4, PO-S5, PO-H1, PO-H2, PO-H3, PO-H4 |
| The Five Churches | 11: FC-W1, FC-W2, FC-D1, FC-D2, FC-D3, FC-D4, FC-D5, FC-N1, FC-R1, FC-R2, FC-R3 |
| **To Tuga's stone** | **59 of 225** |
| Through Gvozd, to the King's Grave | 68: with FC-R4, GV-C1, GV-C2, GV-R2 to R7 |

The rest, 157 quests, is what a land has besides: its troubles, the elder peoples' judgements,
the Mudflood's line, the eight bodies, the year. None of it is on the way. A good deal of it is read
later all the same (section 19).

## 21. The walk

The tables were checked by walking them. A walker starts sworn, with nothing done. It takes
any quest whose land is open and whose hard needs are met, marks it done, counts its stones
and Hands, and goes round again until nothing more can be taken. Needs that are not quests
(a night, a feast, a party of twelve) are taken as met.

| Walker | Open to it | Walked | Left over |
|---|---|---|---|
| Soldier | 197 | 197 | 0 |
| Veteran | 197 | 197 | 0 |
| Brute | 197 | 197 | 0 |
| Huntress | 197 | 197 | 0 |
| Sorceress | 197 | 197 | 0 |
| Elder | 197 | 197 | 0 |
| Whelp | 197 | 197 | 0 |
| Thief | 197 | 197 | 0 |

Each body can finish every quest that is open to it: its own four steps and the 193 that are
anybody's. No quest is left that cannot be begun. No hard need goes round in a circle. The
Next lines go round in three places, which are the three loops of section 14.

What the walk does not show: whether a party of twelve can be found, how long a feast is
waited for, and whether a choice made early is regretted late. Those are for play.
