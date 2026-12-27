"""The year: data for SLICE-THE-YEAR.md."""
from ablib import _arc, _st, head, s_arc, s_status, s_area, dmg, cyl, cone, aim, FEET, ring, rows

LAND = dict(title='The year', n=17, the='the year', people_secs=[], boss_secs=[],
            scope='This sheet is the whole ring of six feasts.',
            map='seven small places in Pomer and the Vale; the rest are on other sheets')

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. The year is not a land. It is six feasts
in a ring, kept in Pomer and the Queen's Vale, which every sworn character can reach. A
feast is open for its own days, every year, before Gvozd and after it, and a character who
arrives between feasts begins with the next.

| Feast | Quest | Kept at | By the calendar on the wall |
|---|---|---|---|
| The turn of the year | YR-1 | the well, then five doors: Smithy, Tavern, Market, hall, side chapel | a night of the Twelve Days |
| The day winter ends | YR-2 | the Market to the river, by the south gate | a day in March |
| The Green Rider's day | YR-3 | the bounds of Mlini | 23 April |
| Midsummer | YR-4 | the hill above the Spring, and the water meadow | 24 June |
| The Thunderer's day | YR-5 | the law-bench, and a boundary in the Vale | 20 July |
| The night the dead are fed | YR-6 | the graves on the Vale road | the night of 1 November |

The days are a reading of the calendar, and the director's to set (INDEX.md 7, question 14).
'''

WALK = '''
What a character does in a year. Every step is a quest of section 8, and the sixth leads
back to the first.

1. **Seven masks.** The smith strikes the cold anvil three times and the singers set out
   from the well. The seventh mask has a fever: put it on and take the sack. Sing at five
   doors and count the masks at each. At the third there are eight. Do not speak to the
   eighth, and do not lift its mask (YR-1).
2. **The straw woman.** Carry her on a pole from the Market to the river, with the children
   behind. She grows heavier, and rimes come out of the ditches. Whoever carries cannot
   strike. Throw her in, walk back, and do not look round (YR-2).
3. **The green boy.** Walk a boy sewn into branches round the bounds of Mlini, with the
   flocks behind him. The Shepherd's wolves walk beside the round with their mouths shut,
   while no iron is drawn. Turn the men of the Wood with fists, a kick, a staff, a shout
   (YR-3).
4. **Over the fire.** Jump the midsummer fire hand in hand with another. Then go down and
   watch the vilas dance, from outside the ring of darker grass (YR-4).
5. **An oath-helper.** Two neighbours dispute a boundary stone. Walk the boundary first.
   Swear for the one who is right, on a raised weapon, under a dry storm, or refuse them
   both (YR-5).
6. **A place at table.** Carry a loaf to each grave with nobody left to bake for it. Tonight
   a restless one is not burnt: walk it home, let it stand at its own table while a candle
   lasts, and walk it back. Keep the dog-heads off the graves until cock-crow (YR-6).

Three things run through it. The well-woman's red thread takes a knot for each feast kept.
A feast kept as it should be leaves one small thing that nobody gave, and it makes the next
feast lighter. And several quests on other sheets fall on a feast day (section 8.1).
'''

PLACE_INTRO = '''
Seven places, none built. The rest of what the feasts use is built or on an earlier sheet.
The well, the Market, the Smithy, the Tavern and the Dungeon's door are in the tree (`well`,
`market`, `smithy`, `tavern`, `threshold`), and so is the south gate, as `gateway`. The
law-bench, the side chapel and the nuns' house are SLICE-POMER.md's (`law_bench`,
`side_chapel`, `nuns_house`). Mlini and the king's hall are SLICE-QUEENS-VALE.md's (`mlini`,
`kings_hall`). The Spring is SLICE-QUEENS-VALE-REST.md's (`the_spring`).
'''

PLACES = [
 ('river_bank', 'River Bank', 'the river bank', 'Outside the south gate. The straw woman goes into the water here.'),
 ('mlinis_bounds', "Mlini's Bounds", 'the bounds of Mlini', "The marks round Mlini's fields. They are walked once a year."),
 ('woods_edge', "Wood's Edge", "the edge of the Robbers' Wood", 'Where the fields stop. One day a year the wolves come this far, mouths shut.'),
 ('fire_hill', 'Fire Hill', 'the hill above the Spring', 'A bare hill above the Spring. The midsummer fire is lit on it.'),
 ('water_meadow', 'Water Meadow', 'the water meadow', 'Wet grass below the Spring. A ring of darker grass shows where they dance.'),
 ('boundary_stone', 'Boundary Stone', 'the boundary stone', 'A stone between two fields in the Vale. Its old bed is under the turf.'),
 ('road_graves', 'Graves by the Road', 'the graves on the Vale road', 'Graves beside the Vale road. Bread and wine go out to them before dark.'),
]

POSTS = [
 ('the ditches by the road to the river', 'rimes', 'rime_elemental 4', 'the day winter ends', 'YR-2: kept off whoever carries'),
 ("the wood's edge", 'shut_mouths', 'shepherds_wolf 6', "the Green Rider's day", 'YR-3: beside the round, while no iron is drawn'),
 ('the bounds of Mlini, at three of the marks', 'sheep_thieves', 'robber 4, robber_bowman 2', "the Green Rider's day", 'YR-3: turned with fists, a kick, a staff, a shout'),
 ('the water meadow', 'dance', 'vila 7', 'midsummer night', 'YR-4: watched from outside the ring'),
 ('the graves on the Vale road', 'diggers', 'psoglav_digger 4', 'the night the dead are fed', 'YR-6: kept off until cock-crow'),
 ('the same', 'fed', 'restless 1', 'the night the dead are fed', 'YR-6: walked home, and back'),
]

POST_NOTE = '''
`rime_elemental` and `shepherds_wolf` are SLICE-PERUNS-BROW.md's, `psoglav_digger` is
SLICE-QUARRY-HILLS.md's, and the robbers and the restless are SLICE-QUEENS-VALE.md's. The
six other singers, the children with torches, the green boy, the flocks and the two
neighbours are people who do not fight. As with captives on the earlier sheets, they have
no row: each is a look on a built townsperson (section 11).
'''

CR = {
 'vila': dict(aspects=['water', 'grass'], health=3000, might=2.2, fights=['water_blow', 'chill_wave', 'fairy_ring', 'entangle'],
              comments=['dances = { on = "midsummer night" }  # then, and only then, they may be watched (section 10)',
                        'the ring is `fairy_ring`: step in and you dance until dawn',
                        "BESTIARY.md gives a vila her kind's element; these are the Spring's"]),
}

ROW_NOTE = '''
`vila` is the kind that Ildina is one of (`dark_vila`, SLICE-PERUNS-BROW.md 4). BESTIARY.md
gives the kind no Fights line: the row has the Spring's water and the ring. Nobody is asked
to fight seven of them.
'''

ABILITIES = {}

AB_NOTE = ''

PEOPLE = [
 ('eighth_mask', 'The Eighth Mask', 'the eighth mask', 'A masked singer nobody brought. It knows a verse the others were not taught.', 'market',
  dict(free=True, hello='', **{'from': 'QUESTS.md, YR-1'}, prompt='Lift its mask')),
]

PEOPLE_NOTE = '''
The six who give the feasts have rows already. On its day each stands where the feast begins:
the ban at the law-bench, the Shepherd at the wood's edge. The eighth mask is a person row so
that `E` works on it, which is the thing not to do. It has no first line.
'''

QUESTS = {
 'YR-1': ('vida', 'well'),
 'YR-2': ('janja', 'threshold'),
 'YR-3': ('wolf_shepherd', 'woods_edge'),
 'YR-4': ('dobra', 'tavern'),
 'YR-5': ('branigoj', 'law_bench'),
 'YR-6': ('marusa', 'nuns_house'),
}

QUEST_NOTE = '''
**Quests on other sheets that a feast touches.** They are not part of the ring.

| Feast | Quest | What the feast does | Its sheet |
|---|---|---|---|
| The turn of the year | QV-T7 | nobody opens to a lone knock | SLICE-QUEENS-VALE.md |
| The day winter ends | PO-T1 | the mills at the falls stand still | SLICE-PONOR.md |
| The Green Rider's day | QV-T3 | the Shepherd reads his list aloud | SLICE-QUEENS-VALE.md |
| Midsummer | PB-S3 | the Vila's test can be begun | SLICE-PERUNS-BROW.md |
| The Thunderer's day | PB-S4 | the old priest pours milk at Kosenc's stone | SLICE-PERUNS-BROW.md |
| The night the dead are fed | MI-T2, MI-T6 | the Greeks feed theirs | SLICE-MIRINE.md |
| The night the dead are fed | FC-N1 | a name read on the field counts double | SLICE-FIVE-CHURCHES.md |
| Any feast | PM-L6 | the lesson is read in the people's letters | SLICE-POMER.md |
'''

BOSSES = []

MATERIAL_NOTE = '''
None. The thread, the twist of straw, the twig in bud, the dry sprig, the cold coal, the ear
of corn and the mask are quest things. The thread, six times knotted, is a named thing
against the ill look, and that is all it does.
'''

RULE_TOKENS = ['dances', 'rimes', 'shut_mouths', 'sheep_thieves', 'dance', 'diggers', 'fed']

RULES_NEW = [
 ('A mask', "the seven masks (YR-1); the mask left at the nuns' table (YR-6)", "a worn thing that takes the name off its wearer, and a post whose bodies the wearer can count", 'the singers are a walk between doors'),
 ('One not to be spoken to', 'the eighth mask (YR-1); whoever calls on the way back from the river (YR-2), or from inside the ring (YR-4)', "an `E`, a turn or a step that breaks the quest's promise", 'there is nothing to refuse'),
 ('A thread that takes knots', 'the red thread (YR-1 to YR-6)', 'a named thing with a count on it, one for each feast kept; at six it turns the ill look aside', 'six feasts with nothing to show for them'),
 ('The thing nobody gave', 'the twist of straw, the twig in bud, the dry sprig, the cold coal, the ear of corn, the mask', 'a thing left on the map when a feast is kept as it should be, which changes one step of the next feast', 'each feast stands alone'),
 ('A weight that grows', 'the straw woman (YR-2)', 'a carried thing that slows its carrier more the further it has come', 'she is a pole with straw on it'),
 ('A fight without an edge', "the men of the Wood on the Green Rider's day (YR-3)", 'a quest state in which a slash or a pierce breaks the promise; fists, a kick, a staff and a shout count', 'a hungry man dies on a feast day'),
 ('Hand in hand', 'the midsummer fire (YR-4)', 'a thing two characters clear together, a cleanse for both, and a bond between them for a year', 'one jumps, and nothing is sworn'),
 ('A truth set for the year', "the stone's old bed (YR-5)", 'a fact the server draws once a year, which looking finds; the bolt falls nearest whoever swears against it', 'the right neighbour is the same one every year'),
 ('One that is fed', 'the restless, on the night the dead are fed (YR-6)', 'a second answer on a row, good for one night: fed, it walks home and back, and lies still till the year turns', 'it is burnt on its own feast'),
]

RULES_OLD = [
 ('A day of the year', 'all six feasts'),
 ('A promise', 'do not speak to it (YR-1); do not look round (YR-2); draw no iron (YR-3); do not step in (YR-4)'),
 ('A thing carried', 'the sack; the straw woman on her pole; the basket of loaves'),
 ('A hand that may not strike', 'whoever carries the straw woman (YR-2); the whole round, while the wolves walk beside it (YR-3)'),
 ('A walk that fails on turning', 'the way back from the river (YR-2)'),
 ('One who does not strike first', "the Shepherd's wolves, while no iron is drawn (YR-3)"),
 ('One that keeps off fire', "the rimes, kept off with the children's torches (YR-2)"),
 ('Captives', 'the singers; the children; the green boy and the flocks'),
 ('Enemies that yield', 'the men of the Wood, turned and not killed (YR-3)'),
 ('One that is followed', 'the green boy, from mark to mark (YR-3); the restless, walked home and back (YR-6)'),
 ('A count to hold through', 'the graves, until cock-crow; a candle at the table (YR-6)'),
 ('A choice kept', 'whom to swear for, or neither (YR-5)'),
 ('An oath under the guard', "an oath-helper's word on a raised weapon (YR-5): the stone's rite in small"),
 ('Weather', 'the dry storm over the Square (YR-5); the frost that gathers on the straw woman (YR-2)'),
 ('A lure', 'whoever calls from inside the ring (YR-4)'),
 ('Night, or a step', 'the first night; midsummer night; the night the dead are fed'),
]

RULE_NOTE = '''
Every feast is a promise and a thing not to do. The year asks for one new row and no new
blow. It asks for a calendar, and for a world that leaves something behind.
'''

LOOKS = [
 ('Seven masks, and an eighth', 'the singers of YR-1: a bear, a horse, an eagle, a straw woman, a spinner, a smith, one with empty hands', 'the built townspeople, bare-faced'),
 ('A coat of green branches', 'the green boy (YR-3)', 'a built townsperson at a child\'s size'),
 ('A flock', 'the sheep of Mlini (YR-3)', 'none'),
 ('Props', "the red thread; a sack; a straw woman in a white shift, on a pole; children's torches; a fire to jump; a ring of darker grass; a boundary stone and its bed under the turf; a basket of loaves; a candle; the six things nobody gave", 'none'),
 ('The map', 'a bank outside the south gate; marks round a village; a wood\'s edge; a bare hill; a wet meadow; a stone between two fields; graves beside a road', 'nothing'),
]

CHANGES = []

OPEN = '''
The feasts have an order and no dates of their own in the content: the days above are a
reading.
'''
