"""Pomer: data for SLICE-POMER.md."""
from ablib import _arc, _st, head, s_arc, s_status, s_area, dmg, cyl, cone, aim, FEET, ring, rows

LAND = dict(title='Pomer', n=15, the='Pomer',
            people_secs=['1. Pomer: the king and the court', '2. Pomer: the twelve kindreds', '3. Pomer: the two clergies',
                         '4. Pomer: envoys and strangers', '5. Pomer: the townspeople'],
            boss_secs=['1. Pomer'],
            map="the king's hall, the bishop's church, the kindreds' halls and the harbour stair, none of which is built")

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. Pomer is the one land that is partly
built: the Yard, the Square, the Smithy, the Market, the Tavern, the Undercroft, the Warden
and the Rite are in the tree, and START.md has that first hour. This sheet is what the city
gives after it. Nothing here opens a land. Most of it is talk: four of its forty quests are
fights.
'''

WALK = '''
What a character does in the city, start to end. Every step is a quest of section 8. All of
it is open to whoever is sworn, and almost none of it is in any order.

1. **The hall.** The steward's grain is going somewhere by night (PM-C1). The ban's summons
   goes round the kindreds' halls, and each head's answer is carried back as it was given
   (PM-C2). The chamberlain sells the traitor's seven one name at a time, a proof for a name
   (PM-C5). The door-keeper has a tally he will not burn alone (PM-C6).
2. **The kindreds.** A belt in pawn at the Smithy (PM-K1). Twelve widows' words, written
   where a plain reader can say them (PM-K2). A boy who wants another name (PM-K3). One
   question to the traitor's daughter (PM-K4). A twelfth oath for a carter (PM-K5). The
   Writer's stone at the bishop's door, and three messages either way (PM-K6).
3. **The two clergies.** An old priest in the bishop's prison (PM-L2). One feather, and two
   who asked for it (PM-L3). What the traitor swore in 1075 (PM-L4). The archdeacon's
   question about a Frostweaver (PM-L5). A lesson read on a feast, in the people's letters
   (PM-L6). Oil for a bell that is not rung (PM-L7).
4. **Envoys and strangers.** A paper with the kingdom's own seal under it (PM-E1). Rome's
   clerk wants an answer in writing (PM-E2). A ship's mark in a slaver's ledger (PM-E3). A
   Norman sells a secret for a bout (PM-E4). A goblin in the stocks counts for his supper
   (PM-E5). A lamp answers one question (PM-E6).
5. **The Arena.** One bout, as it is built (PM-A1). Three masters, each beaten only by his
   own lesson (PM-A2). Live coals across the sand (PM-A3). Twelve blows on one beat
   (PM-A4).
6. **Under the city.** The footing gang goes down past the Warden to a stair whose steps are
   higher than a man (PM-F1). A doorway shut with red clay, and who hears of it first
   (PM-F2). A finger of dripstone for the monk who counts (PM-F3). Behind the seal a table is
   laid, and something is still laying it (PM-F4). The king asks whether it is better shut
   (PM-F5).
7. **Nine steps of seven bodies.** A Soldier stands the dusk watch (PM-B1). A Veteran tells
   the notary what he did (PM-B3), and later what he saw (PM-B19). A Brute carries a block
   up a stair (PM-B5). A Sorceress keeps a name three times (PM-B9). An Elder leaves a book
   to be copied (PM-B28). A Whelp runs a message along the wall (PM-B13) and brings back the
   king's horse (PM-B14). A Thief takes a letter from a table (PM-B15).
'''

PLACE_INTRO = '''
Twenty places that are not built, all inside the wall or under it. The built places keep
their keys, and the table after the rows says what each is in the story. Eight more places
of the city are on earlier sheets, with the halls of the land each kindred keeps.
'''

PLACES = [
 ('pomer', 'Pomer', 'Pomer', "The king's city: white stone and red tile inside a wall, under the Bell Tower."),
 ('counting_room', 'Counting Room', 'the counting room', "The steward's room off the king's hall. Split tallies, and very little silver."),
 ('muster_ground', 'Muster Ground', 'the muster ground', 'Open ground inside the north gate. The ban counts here who will ride.'),
 ('hall_door', 'Hall Door', "the door of the king's hall", "The door of the king's hall. Fewer come to it each month."),
 ('stables', 'Stables', 'the stables', 'By the north gate. Forty horses fit to ride, and the king wants every one.'),
 ('svacici_hall', 'Svacici Hall', 'the hall of the Svacici', "The last king's kindred's hall: few, proud and poor."),
 ('subici_hall', 'Subici Hall', 'the hall of the Subici', 'The richest hall in Pomer. Its carts carry the stone.'),
 ('cudomirici_hall', 'Cudomirici Hall', 'the hall of the Cudomirici', "The hall nearest the Bell Tower. Its priests use the people's letters."),
 ('karinjani_hall', 'Karinjani Hall', 'the hall of the Karinjani', 'A quiet hall. Its head is mostly at the falls.'),
 ('law_bench', 'Law-bench', 'the law-bench', 'A stone bench in the Square. Twelve swear here, or a man has an opinion.'),
 ('side_chapel', 'Side Chapel', 'the side chapel', "A chapel of the bishop's church, lent to the people's rite month by month."),
 ('nuns_house', "Nuns' House", "the nuns' house", 'In the old orchard the city may be named for. The book of women is kept here.'),
 ('bishops_prison', "Bishop's Prison", "the bishop's prison", "A cell under the bishop's church. One old priest has been in it thirty years."),
 ('envoys_house', "Envoy's House", "the envoy's house", "A good house near the hall. The foreign king's bishop waits in it."),
 ('clerks_room', "Clerk's Room", "the clerk's room", "A rented room by the bishop's church. Rome's clerk counts what he is owed."),
 ('harbour_stair', 'Harbour Stair', 'the harbour stair', 'Steps down to the water. Venice buys here, and takes a tenth.'),
 ('the_stocks', 'The Stocks', 'the stocks', 'By the north gate. A goblin sits in them, counting.'),
 ('the_footing', 'The Footing', 'the Footing', 'The lowest course under the Undercroft. It was here before the city.'),
 ('sealed_doorway', 'Sealed Doorway', 'the sealed doorway', 'A doorway in the low course, shut with red clay. The gang has told nobody.'),
 ('sealed_hall', 'Sealed Hall', 'the sealed hall', 'A hall of the first age. A table as high as a house, laid.'),
]

PLACE_NOTE = '''
**The built places, and what each is in the story** (LAND.md 2). The keys are the tree's and
stay. Whether a built name gives way to the story's is the director's to say.

| Built key | Its `name` today | In the story |
|---|---|---|
| `town`, `city` | Town, City | Pomer |
| `gateway`, `yard`, `yard_ring` | Gateway, Training Yard, Sparring Ring | the south gate and the host's training ground |
| `square`, `well` | Square, Well | the old forum; the well is the Spinner's, or Saint Mary's |
| `smithy`, `market`, `tavern` | Smithy, Market, Tavern | the king's smith; the traders the five ways still let through; where a squad is hired |
| `bell_tower`, `altar` | Bell Tower, Altar | the upper stone, straight above the first |
| `dungeon`, `threshold`, `gate`, `hall`, `antechamber`, `warden`, `altar_room` | Dungeon and its rooms | the Undercroft, held shut from outside; the first stone is behind the Warden |
| `arena_gate`, `arena` | Arena Gate, Arena | the east gate, and the ring of stone at the edge of Mirine |
| `north_gate` | North Gate | the gate to the Quarry Hills and the King's Road; the Mogorovici keep it |
| `castle` | Castle | the king's hall stands here, if the map's hill is kept: `kings_hall` (SLICE-QUEENS-VALE.md 3) |
| `storehouse` | Storehouse | the bailiff's, by the Market |

**The twelve kindreds and their halls.** Each kindred has a hall in Pomer, or will. The
Karinjani and the Lapcani are counted as one of the twelve.

| Kindred | Head | Hall | The head's row |
|---|---|---|---|
| Svacici | Zelimir | `svacici_hall` | here |
| Subici | Hvalimir | `subici_hall` | SLICE-QUARRY-HILLS.md 7: he stands in Klesari |
| Kacici | Vojmir | `kacic_hall` | SLICE-UNSWORN-SHORE.md 7 |
| Gusici | Desimir | `desimirs_hall`, the Gusici Hall | SLICE-PERUNS-BROW.md 7 |
| Mogorovici | Mratin; the ban is his kinsman | `north_gate`, which they keep | here |
| Lapcani | Budislav | `lapcani_hall` | SLICE-PONOR.md 7 |
| Karinjani | Prvoslav | `karinjani_hall` | SLICE-PONOR.md 7: he stands at Slapovi |
| Kukari | Dobromisl the judge | `law_bench`, in the Square | SLICE-QUEENS-VALE.md 7 |
| Cudomirici | Cudomir | `cudomirici_hall` | here |
| Tugomirici | Stana; her father keeps the Watch | `tugomirici_hall` | SLICE-FIVE-CHURCHES.md 7 |
| Jamometici | Dobroslava | `jamometici_hall` | SLICE-FIVE-CHURCHES.md 7 |
| Polecici | Ljudogoj | none yet: he is in the Saltmarsh | SLICE-SALTMARSH.md 7 |
| Lasnicici | nobody: one child is left, in the Vale | none | SLICE-QUEENS-VALE.md 7 |
'''

POSTS = [
 ('the Yard', 'dummies', 'dummy 6', 'always', 'as built'),
 ('the Sparring Ring', 'masters', 'yard_master 3', 'always', 'as built; PM-A2: each falls only to his own lesson'),
 ("the Undercroft's Gate", 'gate', 'shieldbearer 1', 'always', 'as built'),
 ("the Undercroft's Hall", 'hall', 'cutthroat 3', 'always', 'as built'),
 ("the doors of the Hall", 'hall_doors', 'sentinel 2', 'always', "BESTIARY.md's post: the row is built, and no built map posts one"),
 ('the Antechamber', 'antechamber', 'venomer 2', 'always', 'as built'),
 ("the Warden's Chamber", 'warden', 'warden 1', 'always', 'as built: the Warden'),
 ('the sealed doorway, two niches', 'niches', 'clay_watchman 2', 'when the seal is broken', 'PM-F4'),
 ('the sealed hall', 'steward', 'sealed_steward 1', 'when the seal is broken', 'PM-F4: the Sealed Steward'),
 ('the Arena', 'bout', 'amik_bout 1', 'when the bout is agreed', 'PM-E4: to three falls'),
 ('the Arena, a post on the sand', 'post', 'dummy 1', 'when twelve are met', 'PM-A4: twelve blows on one beat, three beats running'),
 ('the Arena Gate', 'night_road', 'orko 1', 'night', 'a ride to the Arena and back'),
]

POST_NOTE = '''
The first seven posts are the built town and dungeon, counted from the maps: six dummies,
one shield-bearer, three cutthroats, two venomers, the Warden. The town map places four
`yard_master`; the story names three, Hranimir, Borna and Gojslav. `clay_watchman` is
SLICE-SALTMARSH.md's and `orko` is SLICE-MIRINE.md's. Two fights here are bouts and are not
in BOSSES.md: Amik's, and the three masters'. Nobody dies in either.
'''

CR = {
 'sealed_steward': dict(boss='The Sealed Steward', fights=['fire_blow', 'slam', 'carry', 'table_sweep', 'lamp_light', 'earthshaker'],
                        comments=['goes_to = { on = "a vessel upset", spot = "the vessel", does = "sets it right" }    # it leaves the fight to do it (SLICE-QUARRY-HILLS.md 10)',
                                  'takes = { all = 0, unless = "it is setting a vessel right" }    # its back is the only opening (SLICE-QUARRY-HILLS.md 10)',
                                  'six vessels, and each can be upset once (section 10)']),
 'amik_bout': dict(free=dict(name='Amik the Norman', rank='IV', frame='striker', elems=[], fkeys=['spear', 'shield_bash', 'trample', 'charge'],
                             health=600, might=1.4, new='Rider',
                             line='A Norman knight on a tall horse. He fights as his people ride.',
                             tip='A lane, a turn, a lane. Step off the lane, and strike him in the turn.'),
                   a='Amik', model=None, nomodel='rider, a new rig', body=['rider'], loot=False,
                   comments=['bout = { falls = 3 }                 # nobody dies, and a body that is down is not struck (SLICE-QUARRY-HILLS.md 10)',
                             'rider = "a knight"                   # root the horse and he is on foot (SLICE-QUARRY-HILLS.md 10)',
                             'he is a man of a living nation, and a person (section 7): this is his body for the bout']),
}

ROW_NOTE = '''
`amik_bout` has no entry in BESTIARY.md: he is PEOPLE.md 4's, and this row is what he rides
out as. The Sealed Steward's Fights line gives `overhead`; here the dish he carries is a row
of its own.
'''

ABILITIES = {
 'carry': dict(name='Carry', loads=True,
  line='It lifts a dish the size of a cart. Do not be under where it sets it down.',
  leaves='nothing',
  toml=rows(head('carry', 'Carry', 'A dish the size of a cart, set down where it is looking.', 8000, interrupt='never'),
            s_area(900, cyl(110), aim(700), damage=dmg(30, 'blunt', 250, 80), delay=900, targets=6))),
 'table_sweep': dict(name='Table Sweep', loads=True,
  line="It wipes the table's edge with one arm. Step off the edge.",
  leaves='nothing',
  toml=rows(head('table_sweep', 'Table Sweep', "One arm along the table's edge: a wide arc, and a long way down.", 7000, interrupt='never'),
            s_arc(0, _arc(160, 160, 900, 22, 'blunt', 400, 60, targets=6, parry='false', rec=600)))),
 'lamp_light': dict(name='Lamp', loads=True,
  line='The light in its chest brightens, and a cone is marked. Stand aside, or burn.',
  leaves='nothing',
  toml=rows(head('lamp_light', 'Lamp', 'The light in its chest, let out in a cone. It leaves Burning.', 10000, aspect='fire', interrupt='never'),
            s_area(1000, cone(400, 25), FEET, damage=dmg(20, 'fire', 0, 30), effects=[_st('burn', 6000, 1, 'area')], targets=8, los='true'))),
}

AB_NOTE = '''
`trample` is SLICE-QUARRY-HILLS.md's: it is Amik's lane.
'''

PEOPLE = [
 ('branigoj', 'Branigoj', 'the ban', 'The ban, of the Mogorovici. He holds the land when the king is away.', 'muster_ground'),
 ('domavit', 'Domavit', 'Domavit', 'The palace steward, of the Subici. He wants the hall fed until spring.', 'counting_room'),
 ('borna', 'Borna', 'Borna', 'A sparring master. He wants one pupil in ten to live through the spring.', 'yard_ring'),
 ('ostroslav', 'Ostroslav', 'Ostroslav', "The king's sword-bearer. He carries a plain iron sword from the Yard.", 'kings_hall'),
 ('dragobor', 'Dragobor', 'Dragobor', 'The master of horse. He wants remounts before the snow goes.', 'stables'),
 ('gostimir', 'Gostimir', 'Gostimir', "The door-keeper of the king's hall. He notices who no longer comes.", 'hall_door'),
 ('zelimir', 'Zelimir', 'Zelimir', "Head of the Svacici, the last king's kindred. They are owed by everybody.", 'svacici_hall'),
 ('mratin', 'Mratin', 'Mratin', "Head of the Mogorovici, keeper of the King's Road. The ban is his kinsman.", 'north_gate'),
 ('klaudija', 'Klaudija', 'Klaudija', "The traitor's daughter. She married into the Lapcani as a child, by his wish.", 'lapcani_hall'),
 ('cudomir', 'Cudomir', 'Cudomir', "Head of the Cudomirici. He keeps the priests who use the people's letters.", 'cudomirici_hall'),
 ('zvonigoj', 'Zvonigoj', 'Zvonigoj', 'A boy of nine, named for the traitor. He lives under the table, or on the wall.', 'jamometici_hall', dict(scale=0.6)),
 ('majo', 'Majo', 'the bishop', "The pope's bishop, of the Latin rite. His church is the one the Templars passed by.", 'bishops_church'),
 ('marusa', 'Marusa', 'the abbess', "The abbess. Her house writes down who was left.", 'nuns_house'),
 ('stas', 'Stas', 'Stas', "A priest of the people's rite, in a side chapel by leave renewed each month.", 'side_chapel'),
 ('ulf', 'Ulf', 'Ulf', "The branded priest. Thirty years in the bishop's prison, and very old.", 'bishops_prison'),
 ('mihajlo', 'Mihajlo', 'the envoy', 'A bishop, envoy of the foreign king. He is waiting, and is polite about it.', 'envoys_house'),
 ('donat', 'Donat', 'Donat', "The legate's clerk. He is owed the traitor's yearly promise to Rome.", 'clerks_room'),
 ('hicela', 'Hicela', 'Hicela', 'The Venetian factor. She buys salt, stone and old bone.', 'harbour_stair'),
 ('amik', 'Amik', 'Amik', 'A Norman knight, landless and well armed, from over the water.', 'tavern'),
 ('solmir', 'Solmir', 'the lamp', "A genie in a brass lamp on Zlata's stall. Nobody here can light it.", 'market',
  dict(nomodel='a brass lamp that speaks', prompt='Speak to the lamp')),
 ('skrip', 'Skrip', 'Skrip', 'A goblin in the stocks. He was taken counting carts above Klesari.', 'the_stocks',
  dict(nomodel='a goblin, a small body', scale=0.6)),
 ('the_three', 'The Three', 'the Three', 'Three women at the altar on the night of a Rite. They say what is spun.', 'altar',
  dict(nomodel='three women spinning, one body', prompt='Stand before the Three')),
 ('mila', 'Mila', 'Mila', "The Mender of the lent squad. A lay sister of the abbess's house.", 'threshold'),
 ('janja', 'Janja', 'Janja', "The Frostweaver of the lent squad. A salt-worker's daughter, with a distaff.", 'threshold'),
 ('viseslav', 'Viseslav', 'Viseslav', 'The Blade, for hire. A man of the host, paid by the day.', 'tavern'),
 ('jakov', 'Jakov', 'Jakov', 'The Shade, for hire. He grew up under the custom house.', 'tavern'),
 ('miroslav', 'Miroslav', 'Miroslav', 'The Musketeer, for hire. He sold a field and two oxen for his gun.', 'tavern'),
 ('dobra', 'Dobra', 'Dobra', 'The Shaman, for hire. A woman of the old way, with a hammer wound in briar.', 'tavern'),
]

PEOPLE_ELSEWHERE = {
 'Marko Kovacevic': 'king', 'Hranimir': 'hranimir', 'Gojslav': 'gojslav', 'Trpislav': 'trpislav', 'Milogost': 'cupbearer', 'Tjesimir': 'chamberlain',
 'Ivan': 'notary', 'Hvalimir': 'hvalimir', 'Vojmir': 'vojmir', 'Desimir': 'desimir', 'Budislav': 'budislav', 'Prvoslav': 'prvoslav',
 'Dobromisl': 'judge', 'Stana': 'stana', 'Dobroslava': 'dobroslava', 'Gaudencije': 'gaudencije', 'Drziha': 'writer', 'Zdeslav': 'zdeslav',
 'Vida': 'vida', 'Kremen': 'kremen', 'Vidomira': 'vidomira', 'Godeslav': 'godeslav',
 'Dobrogost': 'storage', 'Kresovit': 'smith', 'Ratigoj': 'weapons', 'Bratoslav': 'armour', 'Radmila': 'supplies', 'Zlata': 'fine', 'Radogost': 'tavern',
}

BUILT_PEOPLE = [
 dict(key='smith', **{'is': 'Kresovit'}, at='smithy', line="Kresovit, the king's smith. He sells parts, and forges them into weapons and armour."),
 dict(key='weapons', **{'is': 'Ratigoj'}, at='market', line='Ratigoj. He sells finished weapons. A spear went through his knee.'),
 dict(key='armour', **{'is': 'Bratoslav'}, at='market', line='Bratoslav. He sells armour, helms and shields, and buys back what has holes in it.'),
 dict(key='supplies', **{'is': 'Radmila'}, at='market', line='Radmila. She sells bandages and shot, and winds bandages while she talks.'),
 dict(key='fine', **{'is': 'Zlata'}, at='market', line='Zlata. She sells rings and the best-made gear in town, and a lamp she cannot sell.'),
 dict(key='storage', **{'is': 'Dobrogost'}, at='storehouse', line='Dobrogost the bailiff. He keeps what you do not want to carry.'),
 dict(key='tavern', **{'is': 'Radogost'}, at='tavern', line="Radogost's house. Hire another player's character for twelve hours, or offer yours."),
]

BUILT_NOTE = '''
Seven of PEOPLE.md 5 are the townspeople the tree has. Their keys and their `name`, which is
the trade a newcomer reads, stay. What is proposed is one word each: a `line` that says who
it is, and a `hello` for the two who have none and give or take a quest.
'''

PEOPLE_NOTE = '''
The lent squad and the four for hire are built as `builds.toml` rows. Their rows here are the
same people standing where they wait, so that they can be asked something (section 10).
Hvalimir and Prvoslav have one row each, in the land they keep; for the muster they are at
home in Pomer. The Three are at the altar only on the night of a character's Rite. Solmir is
a lamp until somebody lights it (PM-L3).
'''

QUESTS = {
 'PM-C1': ('domavit', 'counting_room'),
 'PM-C2': ('branigoj', 'muster_ground'),
 'PM-C5': ('chamberlain', 'kings_hall'),
 'PM-C6': ('gostimir', 'hall_door'),
 'PM-K1': ('zelimir', 'svacici_hall'),
 'PM-K2': ('dobroslava', 'jamometici_hall'),
 'PM-K3': ('zvonigoj', 'jamometici_hall'),
 'PM-K4': ('klaudija', 'lapcani_hall'),
 'PM-K5': ('judge', 'law_bench'),
 'PM-K6': ('cudomir', 'cudomirici_hall'),
 'PM-L2': ('stas', 'side_chapel'),
 'PM-L3': ('marusa', 'nuns_house'),
 'PM-L4': ('majo', 'bishops_church'),
 'PM-L5': ('gaudencije', 'bishops_church'),
 'PM-L6': ('stas', 'side_chapel'),
 'PM-L7': ('zdeslav', 'bell_tower'),
 'PM-E1': ('mihajlo', 'envoys_house'),
 'PM-E2': ('donat', 'clerks_room'),
 'PM-E3': ('hicela', 'harbour_stair'),
 'PM-E4': ('amik', 'tavern'),
 'PM-E5': ('skrip', 'the_stocks'),
 'PM-E6': ('solmir', 'market'),
 'PM-A1': ('hranimir', 'arena_gate'),
 'PM-A2': ('borna', 'yard_ring'),
 'PM-A3': ('dragamuz', 'arena'),
 'PM-A4': ('zdeslav', 'arena'),
 'PM-B1': ('hranimir', 'town_wall'),
 'PM-B3': ('notary', 'kings_hall'),
 'PM-B19': ('notary', 'kings_hall'),
 'PM-B5': ('kremen', 'lowest_stair'),
 'PM-B9': ('vidomira', 'market_room'),
 'PM-B28': ('writer', 'bell_tower'),
 'PM-B13': ('hranimir', 'yard'),
 'PM-B14': ('dragobor', 'stables'),
 'PM-B15': ('gostimir', 'hall_door'),
 'PM-F1': ('kremen', 'lowest_stair'),
 'PM-F2': ('kremen', 'lowest_stair'),
 'PM-F3': ('writer', 'bell_tower'),
 'PM-F4': ('kremen', 'sealed_doorway'),
 'PM-F5': ('king', 'town_wall'),
}

QUEST_NOTE = '''
Twenty-seven more quests have a Pomer number and are done elsewhere: PM-C3, PM-C4, PM-C7 and
PM-L1 on SLICE-QUEENS-VALE.md, and twenty-three of the bodies' steps in the land each is
walked in (GRAPH.md 3). Of those, the five walked at Gvozd are on SLICE-GVOZD.md, and the
four walked in the Vale on SLICE-QUEENS-VALE-REST.md. The nine steps here are a Soldier's first, a
Veteran's first and third, a Brute's first, a Sorceress's first, an Elder's fourth, a
Whelp's first and second and a Thief's first.
'''

BOSSES = [
 dict(name='The Warden', rows=['warden'],
  intro='''Rank V, for one, and built: the last room of the Undercroft, in front of the first stone. His three
blows are rows in the tree.''',
  blows=[
   ('Quake', '`quake`, which is built', 'nothing'),
   ('Stone Throw', '`stone_throw`, which is built', 'nothing'),
   ('Stomp', '`stomp`, which is built', 'nothing'),
  ],
  note='''BOSSES.md asks three lines of him and nothing else: a line said before a blow
(SLICE-QUARRY-HILLS.md 10).'''),
 dict(name='The Sealed Steward', rows=['sealed_steward', 'clay_watchman'],
  intro='''Rank V, for one or a few: a servant of fired clay in a hall of the first age, still laying a table
as high as a house. It works, and fights whoever is in the way of the work.''',
  blows=[
   ('Carry', '`carry` (section 6)', 'nothing'),
   ('Sweep', '`table_sweep` (section 6)', 'nothing'),
   ('Lamp', '`lamp_light` (section 6)', 'nothing'),
   ('A vessel upset', 'nothing', 'a thing set right (section 10): it stops everything and turns its back'),
  ],
  note='''There are six vessels, and its back is the only opening. Two clay watchmen stand in the niches
of the doorway and wake when the seal is broken. It drops no Giant Bone: it is a house, not a
Giant.'''),
]

MATERIAL_NOTE = '''
None is new.
'''

RULE_TOKENS = ['falls_to', 'goes_to', 'takes', 'bout', 'rider', 'steward', 'niches', 'night_road', 'post', 'masters', 'hall_doors']

RULES_NEW = [
 ('A word carried', "the kindreds' answers (PM-C2); the Writer's request and the bishop's reply (PM-K6); the satnik's word along the wall (PM-B13); what the twelve widows would say (PM-K2)",
  'a line taken from one person to another, and a key for how it was given: as it was said, or softened', 'four errands with nothing in the hand'),
 ('A quest come back to', "the chamberlain's list: five proofs, five names (PM-C5)",
  "numbered steps on one quest, each opened by another quest's deed", 'five quests with one name'),
 ('A lesson asked for', 'the three masters (PM-A2)',
  'a creature field: `falls_to`, so that a fall counts only after a held guard, a parry or a kick', 'three bouts that any blow wins'),
 ('A thing set right', 'the six vessels of the sealed hall (PM-F4)',
  'a thing on the map with two states, which a shove upsets, and a row whose `goes_to` is keyed to it', 'the Steward is a big body with a lamp'),
 ('A day of the year', 'the lesson on a feast (PM-L6); the cold anvil struck three times on the first night',
  "posts, givers and quest steps that are there on named days of the world's year", 'the feasts are spoken of and never kept'),
 ('A promise', "silence, three times on three days (PM-B9); one dusk a week at the brazier (PM-A3); a place in the Yard for the smith's son (PM-K1)",
  'a quest that stays open after it is taken, and is kept or broken by what the character does later', 'a promise is a line somebody says'),
 ('A face for a build', 'the seven of the squads: Godeslav, Mila, Janja, Viseslav, Jakov, Miroslav, Dobra',
  'a name and a `role` on a row of `builds.toml`, and a post where it waits when it is not out', 'the squads are kits without names'),
 ('What the wall shows', 'the dusk watch (PM-B1); the king, who looks north (PM-F5)',
  "a place from which each land's mark is seen: which ways are open, and which stones speak", 'the wall is a wall'),
]

RULES_OLD = [
 ('A reading', "the oath in the bishop's chest (PM-L4); the bell's lip (PM-L7); the envoy's paper (PM-E1); the lesson on a feast (PM-L6); the letter Ulf teaches (PM-L2)"),
 ('A choice kept', "the tally (PM-C6); the boy's name (PM-K3); one question (PM-K4, PM-E6); the twelfth oath (PM-K5); the feather (PM-L3); the goblin (PM-E5); who is told (PM-F2); shut or open (PM-F5); the copy (PM-B28); what the Veteran did (PM-B3)"),
 ('A thing carried', "the coals (PM-A3); the block (PM-B5); the finger of dripstone (PM-F3); the oil (PM-L7); the letter (PM-B15); a proof to the chamberlain (PM-C5); the ledger's mark (PM-E3)"),
 ('Night, or a step', 'the short sacks by night (PM-C1); the Three, on the night of a Rite; Hvalimir and Prvoslav at home for the muster (PM-C2); the orko'),
 ('A bout to falls', "Amik (PM-E4); the three masters (PM-A2); the Arena as built (PM-A1)"),
 ('A stake', "Amik's secret against a bout (PM-E4)"),
 ('Two bodies that part', 'Amik and his horse'),
 ('Twelve at once', 'the post in the Arena, three beats running (PM-A4)'),
 ('One that is followed', "the short sacks (PM-C1); the grey's hoof marks (PM-B14)"),
 ('Fog', "the King's Road outside the north gate (PM-B14)"),
 ('A hand unseen', "the letter on the envoy's table (PM-B15)"),
 ('A count to hold through', "the dusk watch, to the board's first stroke (PM-B1)"),
 ('A count the server keeps', "three days of the archdeacon's asking (PM-B9); one dusk a week (PM-A3)"),
 ('A spot a boss walks to', 'the Steward, to a vessel that is upset'),
 ('Blows that do not count', 'the Steward, but for his back'),
 ('A line said before a blow', "the Warden's three lines"),
 ('Men who stand with you', 'the footing gang on the way down (PM-F1); the eleven at the post (PM-A4)'),
 ('A ride', 'the orko by the Arena Gate'),
]

RULE_NOTE = '''
The city asks least of the engine and most of the quest table: thirty-six of its forty quests
have no fight in them. A word carried and a choice kept are most of what it is.
'''

LOOKS = [
 ('A brass lamp that speaks', '`solmir`', 'none'),
 ('A goblin in the stocks', '`skrip`', 'none'),
 ('Three women spinning', '`the_three`', 'none'),
 ('Props', "split tallies, a notched stick, a belt in pawn, a pot of coals, a wooden board and mallet, a jar of oil, a paper with a seal, a ledger, a finger of dripstone, a block with tool marks a hand apart, six great vessels, a dish the size of a cart", 'none'),
 ('The map', "the king's hall with a counting room and a door; the bishop's church with a side chapel and a prison; the nuns' house in an orchard; four kindreds' halls; the harbour stair; the stables, the muster ground and the stocks by the north gate; under the Warden, a stair with steps higher than a man, a doorway and a hall", 'nothing'),
]

CHANGES = [
 ('SLICE-PERUNS-BROW.md, SLICE-UNSWORN-SHORE.md, SLICE-PONOR.md', "one place name on each: Gusici Hall, Kacici Hall, Lapcani Hall", "nine kindreds' halls in one city are named one way; the keys are as they were"),
 ('BESTIARY.md', "Cutthroat and Sentinel, the Post lines: the built Undercroft has three cutthroats in the Hall and none at the Gate, and no built map posts a sentinel", 'the posts here are counted from the maps'),
]

OPEN = '''
Under the Footing are the empire's cisterns, and under those the Deep, which nobody in Pomer
speaks of: nothing is posted there. The year's six feasts are kept in Pomer and the Vale, and
are on SLICE-THE-YEAR.md.
'''
