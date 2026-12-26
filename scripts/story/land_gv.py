"""Gvozd: data for SLICE-GVOZD.md."""
from ablib import _arc, _st, head, s_arc, s_status, s_area, dmg, cyl, cone, aim, FEET, ring, rows

LAND = dict(title='Gvozd', n=16, the='Gvozd', people_secs=[], boss_secs=['10. Gvozd (act IV)'],
            map='a road to a river, a wooded mountain and a grave, of which nothing is built')

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. This is act IV. Since 2026-12-26 the day at
Gvozd is behind the book (`../CAMPAIGN.md` 6): it was the spring of 1097, King Petar's, and it
is walked as the dream at the King's Grave (GV-R7). The crown (GV-C2) and the road north
(GV-R1) are the present, King Marko's. The rows stand as they were written for the day, and
their order is still to be re-cut. Nothing on this sheet changes how the day ended. GV-C1,
the descent for the crown, is on SLICE-PONOR.md, where it is done.
'''

WALK = '''
What a character does, start to end. Every step is a quest of section 8.

1. **The crown.** It has been brought up from the Pit. Carry it to the traitor's daughter,
   the one living person who saw it on his head. She names it. Then carry it to the king,
   who sends it north unworn (GV-C2).
2. **The road north.** Ride to where the road meets the river. The foreign king's host is on
   the far bank. A herald rides over with terms. Carry them to the king as they were given
   (GV-R1).
3. **The muster.** At the Watch. What the server did is standing in the line: the lands whose
   stones speak, the dwarves' guns, the Vila's archers, nine tall sons, three crews from
   Vala, and the gaps. Choose where to stand (GV-R2).
4. **A mile in the fog.** A lame man walks at the king's stirrup and offers him the day.
   Everyone hears the king refuse. Then he offers each of the sworn one small thing (GV-R3).
   The night before, a Huntress is asked the one question again, by a lady who has never
   met the people, and is shown a way down (PM-B24).
5. **The mountain.** Three charges come up the slope in lanes as wide as the road. Stand in
   the gaps the trees leave. Between them, carry the wounded back and keep the king's flank
   (GV-R4). A Soldier keeps his shield over the man on his left (PM-B18). A Whelp ties the
   standard to his own spear (PM-B30). At the third charge the king falls.
6. **What is kept.** In the rout, one thing can be carried off: the king's body, his banner,
   a wounded man, or his last word (GV-R5). A Thief reaches the king's ring before the strippers
   do (PM-B32).
7. **After.** The heads of the twelve kindreds hear every sworn person once (GV-R6). A Brute
   carries the gravestone up, with whoever will take a corner (PM-B22). Those who sleep at
   the King's Grave dream the day: steps 3 to 6 are walked there (GV-R7).
'''

PLACE_INTRO = '''
Seven places, none built. The Watch and the King's Road are SLICE-FIVE-CHURCHES.md's; the
halls and the gate are Pomer's.
'''

PLACES = [
 ('gvozd', 'Gvozd', 'Gvozd', "A wooded mountain in the north. The King's Road climbs it out of the fog."),
 ('the_river', 'The River', 'the river', "Where the King's Road meets the river. A host is camped on the far bank."),
 ('the_slope', 'The Slope', 'the slope', 'The south slope of Gvozd. The trees leave gaps as wide as the road.'),
 ('wood_of_gvozd', 'Wood of Gvozd', 'the wood of Gvozd', 'The wood on the mountain. Its lady has never met the people.'),
 ('hinds_way', "Hinds' Way", "the hinds' way", 'A deer path down the north face. No horse can follow it.'),
 ('mountains_foot', "Mountain's Foot", "the mountain's foot", "Where the dwarves' cart stops. No cart goes up that slope."),
 ('kings_grave', "King's Grave", "the King's Grave", 'The mountain, afterwards. Who sleeps beside the grave dreams the day.'),
]

POSTS = [
 ("the King's Road, the last mile", 'stirrup', 'lame_one 1', 'on the day, in the fog', 'GV-R3: he offers, and is not fought'),
 ('the line, at the Watch and on the slope', 'line', 'levy_man 12, dwarf_shot 6, elf 6, tall_son 9, corsair 6', 'on the day; each kind if the server earned it', "GV-R2, GV-R4: on the people's side"),
 ('the slope, in the rout', 'strippers', 'stripper 6', 'after the third charge', 'PM-B32: they run with what they take'),
 ('over the slope', 'ring_of_birds', 'vulture 5', 'after the third charge', 'a ring in the sky over a fight that is over'),
]

POST_NOTE = '''
The foreign host has no post and no row. BOSSES.md: its men are soldiers and people, and
none of them is in the bestiary. The three charges are lanes on the slope (section 10), and
nobody is asked to kill a number of anything. `lame_one` is SLICE-PONOR.md's, `levy_man` is
SLICE-SALTMARSH.md's, `dwarf_shot` and `tall_son` are SLICE-QUARRY-HILLS.md's, `elf` is
SLICE-PERUNS-BROW.md's and `corsair` is SLICE-UNSWORN-SHORE.md's. The herald of GV-R1, the
lame man's offers and the foreign sergeant of PM-B32 are in the quests' own words.
'''

CR = {
 'stripper': dict(free=dict(name='Stripper', rank='I', frame='infiltrator', elems=['air'], fkeys=['dagger', 'kick', 'slip'], health=50, might=1.0,
                            new='Re-dress',
                            line='A man who works a field after the battle. Rings first, then boots.',
                            tip='He runs with what he has taken. Reach him before the trees.'),
                  a='a stripper',
                  comments=['runs = { with = "what he took", to = "the trees" }    # he fights only where the path ends (SLICE-UNSWORN-SHORE.md 10)']),
 'vulture': dict(comments=['prefers = "the badly hurt"            # bind your wounds and it goes (SLICE-QUEENS-VALE.md 10)']),
}

ROW_NOTE = '''
`stripper` has no entry in BESTIARY.md: PM-B32 names the trade. The vulture is posted here
because BESTIARY.md posts it wherever something is dying, and no other sheet has one.
'''

ABILITIES = {}

AB_NOTE = '''
A charge is not a blow of anybody's: it is ground (section 10).
'''

PEOPLE = [
 ('vila_of_gvozd', 'Vila of Gvozd', 'the lady of the wood', 'The lady of the wood on Gvozd. She has never met the people.', 'wood_of_gvozd',
  dict(free=True, hello='You smell of the Spring and of the Brow. They let you pass. One question, then.', **{'from': 'QUESTS.md, PM-B24'},
       nomodel='a vila, as the Vila of the Spring is', prompt='Answer the lady of the wood')),
]

PEOPLE_NOTE = '''
Everybody else here has a row already. The king, the ban, Mratin, Klaudija, Trpislav and
Hranimir are Pomer's, and on this day they stand where the quest says: at the Watch, on the
road, on the slope. The king of that day is Petar, who has no row: in the dream his quests
begin by themselves. Kosmat stays in Klesari. The lady of the wood is in no section of
PEOPLE.md: her first line is PM-B24's.
'''

QUESTS = {
 'GV-C2': ('klaudija', 'lapcani_hall'),
 'GV-R1': ('mratin', 'north_gate'),
 'GV-R2': ('branigoj', 'the_watch'),
 'GV-R3': (None, 'kings_road'),
 'GV-R4': (None, 'the_slope'),
 'GV-R5': (None, 'the_slope'),
 'GV-R6': ('branigoj', 'kings_hall'),
 'GV-R7': ('trpislav', 'kings_grave'),
 'PM-B18': ('hranimir', 'the_slope'),
 'PM-B22': ('kosmat', 'klesari'),
 'PM-B24': ('vila_of_gvozd', 'wood_of_gvozd'),
 'PM-B30': (None, 'the_slope'),
 'PM-B32': ('trpislav', 'the_slope'),
}

QUEST_NOTE = '''
Five are the last steps of five bodies: a Soldier's, a Brute's, a Huntress's, a Whelp's and a
Thief's (GRAPH.md 3). The Elder's last, PM-B28, is done in Pomer before the muster and is on
SLICE-POMER.md. Nobody gives GV-R5: it begins for everyone on the slope when the king falls.
Nobody gives GV-R3, GV-R4 or PM-B30 either: they are the dead king's, in the dream.
'''

BOSSES = [
 dict(name='The battle at Gvozd', rooms=True, rows=['lame_one'],
  intro='''An event, for everyone sworn, once, on the calendar. It has no rank, no table and no blow in
bold. The battle is lost and the king dies, and nothing a player does moves that. These are its
parts as things to build.''',
  blows=[
   ('The muster', 'the post `line`', 'strength set before the fight (SLICE-PERUNS-BROW.md 10): each kind stands there if the server earned it'),
   ('The road', '`lame_one` at `stirrup`', 'heard by all (SLICE-FIVE-CHURCHES.md 10), and a gift that is a debt (SLICE-PONOR.md 10): one small thing, offered to each'),
   ('The mountain', 'nothing', 'a charge (section 10): three, in lanes as wide as the road'),
   ('The king falls', 'nothing', 'once on a server (section 10): at the third charge, wherever the players are'),
   ('What is kept', 'nothing', 'a choice kept (SLICE-QUEENS-VALE.md 10), for good, and a quest nobody gives (section 10)'),
   ('The dream', 'nothing', 'a dream that replays (section 10): the day, walked again at the grave'),
  ],
  note='''No holder, no mender, no striker: a line, and who stands next to whom. It drops nothing and
does not stand again.'''),
]

MATERIAL_NOTE = '''
None. Nothing drops at Gvozd.
'''

RULE_TOKENS = ['runs', 'prefers', 'once', 'line', 'stirrup', 'strippers', 'ring_of_birds']

RULES_NEW = [
 ('Once on a server', "the battle; the King's Road, which opens on its day; the king, who falls", 'an event with a date and a fixed end, which runs one time: `once`', 'the last stand is a fight that is there every evening'),
 ('A dream that replays', "the King's Grave (GV-R7)", 'a place where one who sleeps walks a copy of a finished event, alone, and may choose in it', 'whoever comes late has missed the book'),
 ('A charge', 'the three charges up the slope (GV-R4)', 'lanes drawn on ground that run on a count, with nothing in them to kill; trees are the cover', 'the host has to be a kind of creature, and it must not be'),
 ('A quest nobody gives', 'what is kept (GV-R5)', 'a quest that an event begins, for everyone there', 'a dead king hands out a quest'),
 ('A neighbour covered', 'the man on the left (PM-B18); the standard on a spear (PM-B30)', "a guard that takes a marked blow meant for the body beside it", 'a line is bodies standing close'),
 ('The line read', 'the muster at the Watch (GV-R2)', 'a post whose bodies are there or not by what the server did, and a place in it that a character takes', 'act II leaves nothing to look at'),
]

RULES_OLD = [
 ('A choice kept', "where to stand (GV-R2); the small thing refused, or not (GV-R3); what is carried off (GV-R5); the ring sold or laid on the table (PM-B32); the lady's question (PM-B24)"),
 ('A thing carried', 'the crown (GV-C2); the banner; the standard on a spear (PM-B30); the ring (PM-B32)'),
 ('A word carried', "the herald's terms, as they were given (GV-R1); the king's last word (GV-R5)"),
 ('A day of the year', "the road's day"),
 ('Fog', 'the last mile (GV-R3)'),
 ('Heard by all', "the king's refusal on the road"),
 ('A gift that is a debt', 'the one small thing the lame man offers (GV-R3)'),
 ('Men who stand with you', 'the whole line'),
 ('Strength set before the fight', "the line at the muster: guns, archers, tall sons, crews"),
 ('A count the server keeps', 'what Pomer is afterwards: the choices added up; the Knot, if enough are sworn (GV-R6)'),
 ('A count to hold through', 'each charge; the standard through the third (PM-B30)'),
 ('A haul by several hands', 'the gravestone, with whoever will take a corner (PM-B22); the wounded carried back'),
 ('A thread laid', 'three cut twigs at each turn of the deer path (PM-B24)'),
 ('A hand unseen', "the king's ring, before the strippers (PM-B32)"),
 ('One that runs', 'a stripper with the ring'),
 ('One that follows a light', 'the vultures, which come only for the badly hurt'),
 ('Night, or a step', 'the night before the battle (PM-B24); the grave, afterwards'),
 ('A rank', 'the line'),
]

RULE_NOTE = '''
The whole of this sheet is one event and what is left after it. It asks for no new blow and no
new body but a man with a knife. What it asks for is a server that remembers.
'''

LOOKS = [
 ('Props', "the crown; a cushion; a standard and a broken pole; the king's ring; a gravestone with the Knot on it and no crown; three cut twigs; a bridge of boats half built", 'none'),
 ('The map', "a road straight to a river, with a camp on the far bank; a wooded slope whose trees leave gaps as wide as the road; a deer path down the north face; a grave", 'nothing'),
]

CHANGES = []

OPEN = '''
The present begins where GV-R6 ends: the people have chosen.
'''
