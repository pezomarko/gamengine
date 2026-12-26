"""The Five Churches: data for SLICE-FIVE-CHURCHES.md."""
from ablib import _arc, _st, head, s_arc, s_status, s_area, dmg, cyl, cone, aim, FEET, ring, rows

LAND = dict(title='The Five Churches', n=14, the='the Five Churches', people_secs=['13. The Five Churches'], boss_secs=['9. The Five Churches (act III)'],
            map='a map of the field, of which nothing is built')

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. The field opens when five stones speak
and the Five Hands are dead. This is act III, and its last fight is the Traitor King.
'''

WALK = '''
What a character does in the land, start to end. Every step is a quest of section 8. The
land opens on five stones woken and the Five Hands dead. Almost all of it is for twelve.

1. **The Watch.** Ride north with the weekly relief. The captain of the Watch looks at the
   five proofs and counts the stones that speak. Stand one night on the wall (FC-W1). Walk
   to the Assembly Mound and back by the bell: a hundred breaths, and a second bell that is
   not the watchman's (FC-W2). A lost column of the pope's Templars asks the way (FC-W3).
2. **The five doors.** Each proof opens one church, by day, and none of the five is a kill.
   Cross between the strokes of a seal (FC-D1). Step where a shade with a lantern steps
   (FC-D2). Read one line aloud while the rest keep the script off the reader (FC-D3).
   Overturn a counting table before the count is done (FC-D4). Stand under a look for a
   hundred breaths and strike nothing (FC-D5).
3. **The night.** The traitor's retinue musters round the Mound. Call its twelve captains
   home by name, from the Widows' Book, or cut them down until dawn (FC-N1). A Kept who
   talks wants his name read to him (FC-N2). Some nights a hand lifts out of the five
   mounds with a dragon's skull on it (FC-N3). The holes are filled by day (FC-N4).
4. **The School.** Its door is a Kept who examines twelve, element by element (FC-R1).
   Inside, the Voice says the people's oath backwards, and the School keeps one of the
   twelve (FC-R2). Beyond the lesson-room is the master's chair, and the book of names
   (FC-R5).
5. **The stone.** Twelve stand at twelve marks round Tuga's stone. Each speaks the people's
   oath on their own weapon, holding the guard through the curse that answers. Then iron
   bites, and at the end all twelve strike on one bell-note (FC-R3). The bell in Pomer rings
   once. Water is carried north from the well, and the stone is washed (FC-R4).
6. **Three bodies' steps.** A Veteran stands at dusk on the peg where he stood (PM-B20). A
   Sorceress brings her teacher to the man she left at the door (PM-B26). An Elder writes
   the fourth remedy back into the book (PM-B12).
'''

PLACE_INTRO = '''
Sixteen places of the field and four in Pomer. Nothing of this land is in the words table.
The Bell Tower and the king's hall are there already, or on an earlier sheet.
'''

PLACES = [
 ('five_churches', 'Five Churches', 'the Five Churches', 'A grey field under the mountain wall. Five roofless churches, and fog.'),
 ('the_watch', 'The Watch', 'the Watch', "The king's watch at the field's edge, relieved every week for what it hears."),
 ('kings_road', "King's Road", "the King's Road", 'The road north, straight across the field and up into the Gvozd.'),
 ('the_field', 'The Field', 'the field', 'The grey field by night. The fires of a camp nobody pitched give no heat.'),
 ('assembly_mound', 'Assembly Mound', 'the Assembly Mound', 'Where the people met, and killed a king. A man sits here who throws no shadow.'),
 ('tugas_stone', "Tuga's Stone", "Tuga's stone", 'A stone of the Seven. The traitor died against it, cursing, and has not left.'),
 ('seals_church', "Seal's Church", "the Seal's church", 'The first church. A seal the size of a millstone falls on its nave.'),
 ('fords_church', "Ford's Church", "the Ford's church", 'The second church, flooded to the knee. A shade with a lantern shows a ford.'),
 ('pens_church', "Pen's Church", "the Pen's church", 'The third church. Letters run over its walls and write on whoever stands still.'),
 ('purses_church', "Purse's Church", "the Purse's church", 'The fourth church. Gold counts itself out on the ground, and each heap is hot.'),
 ('witness_church', "Witness's Church", "the Witness's church", 'The fifth church. Twelve stone seats, and one shade who watches.'),
 ('the_knuckles', 'The Knuckles', 'the Knuckles', 'Five low mounds in a row under the five churches. Somebody has been digging.'),
 ('school_door', "School's Door", "the School's door", 'By day the School has no door. By night its door is a Kept, who examines.'),
 ('lesson_room', 'Lesson-room', 'the lesson-room', "The Voice at his lectern, saying the people's oath backwards."),
 ('masters_chair', "Master's Chair", "the master's chair", 'Nothing sits in it. Twelve lamps throw twelve shadows round it.'),
 ('tugomirici_hall', 'Tugomirici Hall', 'the hall of the Tugomirici', "A hall in Pomer. It sends the Watch its relief each week."),
 ('jamometici_hall', 'Jamometici Hall', 'the hall of the Jamometici', 'A hall in Pomer with twelve empty places.'),
 ('market_room', 'Room over the Market', 'the room over the Market', 'A room in Pomer. A woman lives here who came out of the School.'),
 ('town_wall', 'Town Wall', 'the wall', 'The wall of Pomer. The king walks it at dusk, and looks north.'),
]

POSTS = [
 ("the King's Road by the Watch", 'road', 'guard_rider 2, living_fog 1', 'night', 'FC-W1: what the Watch hears'),
 ('the field', 'fog', 'living_fog 2, wisp 5', 'always', 'FC-W2: stay within reach'),
 ("the Purse's church", 'gilded_shades', 'gilded 4', 'with the banner', 'FC-D4'),
 ('the field round the Mound, the ranks', 'host', 'skeleton 24, guard_rider 4', 'night', 'FC-N1: ranks in waves, riders in lanes'),
 ('the same, the captains', 'captains', 'host_captain 12', 'night', 'FC-N1'),
 ('over the five mounds', 'hand', 'bone_dragon 1, bone_wing 2', 'some nights, once the five doors are open', 'FC-N3'),
 ("the School's door", 'examiner', 'keltuzar 1', 'night', 'FC-R1: twelve, sworn, no squads'),
 ('the lesson-room', 'lesson', 'nemir 1', 'after FC-R1', 'FC-R2'),
 ("the master's chair", 'chair', 'thirteenth 1, shadow_fire 2, shadow_water 2, shadow_grass 2, shadow_electric 2, shadow_ground 2, shadow_air 2', 'after FC-R2', 'FC-R5'),
 ("Tuga's stone", 'traitor', 'traitor_king 1', 'when the five doors are open', 'FC-R3'),
 ('the same, his Call', 'the_call', 'guard_rider 4', 'when he lifts a hand to the north', 'FC-R3'),
]

POST_NOTE = '''
`wisp` and `gilded` are SLICE-SALTMARSH.md's and `skeleton` is SLICE-MIRINE.md's. Four of the
five churches have no body in them: what is there is a rule (section 5.1). The Templars of
FC-W3 are the pope's host, which has ranks and no creature row yet (`../ENEMY.md` 8), and
are not posted. The shade the twelfth fights in the lesson-room is made from that
character, and has no row (section 10).
'''

_SH = {'fire': ('Fire Shadow', 'a fire shadow', ['fire_blow', 'firebolt', 'fireball'], 'with fire'),
       'water': ('Frost Shadow', 'a frost shadow', ['water_blow', 'ice_shard', 'frost_nova'], 'with frost'),
       'grass': ('Thorn Shadow', 'a thorn shadow', ['grass_blow', 'thorn', 'entangle'], 'with thorn'),
       'electric': ('Storm Shadow', 'a storm shadow', ['electric_blow', 'spark', 'thunderclap'], 'with thunder'),
       'ground': ('Stone Shadow', 'a stone shadow', ['ground_blow', 'stone_throw', 'quake'], 'with stone'),
       'air': ('Wind Shadow', 'a wind shadow', ['air_blow', 'shadow_dart', 'gust'], 'with wind')}

CR = {
 'guard_rider': dict(comments=['rider = "a dead guardsman"           # root the horse and he is on foot, and slow (SLICE-QUARRY-HILLS.md 10)']),
 'living_fog': dict(comments=['weak_spot = "its heart"              # it can be hit only there (SLICE-QUARRY-HILLS.md 10)',
                              'scatters_on = ["gust", "tail_wind"]   # wind blows it thin (SLICE-SALTMARSH.md 10)']),
 'host_captain': dict(free=dict(name='Captain of the Host', rank='V', frame='striker', elems=['water', 'ground'],
                                fkeys=['greatsword', 'shield_bash', 'overhead', 'will_of_steel', 'chill_wave'], health=1500, might=1.8,
                                new='Re-dress', line="A captain of the traitor's retinue, eight years dead. His widow lives in Pomer.",
                                tip='Cut down, he stands again before dawn. Hold him still, and read him home.'),
                      a='a captain of the Host', boss=True, loot=False,
                      comments=['rises = { before = "dawn" }          # cut down, he musters again (SLICE-QUEENS-VALE.md 10)',
                                'home_on = "his name read, and his widow\'s words"    # he lies down for a week',
                                "the table is the fight's, paid by the last captain down or home (SLICE-UNSWORN-SHORE.md 10):",
                                'loot = { components = 4, standard = ["core/iron", "frame/ash", "catalyst/rime", "gem/quartz"],',
                                '         top = ["core/steel", "frame/ironwood", "catalyst/rime", "gem/opal"], coin = 5 }']),
 'keltuzar': dict(src='kept', name='Keltuzar', a='Keltuzar', boss=True, fights=['staff', 'ice_shard', 'unsaying', 'overhead', 'frost_nova', 'chill_wave'],
                  loot=dict(components=3, standard=['core/bronze', 'frame/yew', 'catalyst/rime'], top=['core/steel', 'frame/yew', 'catalyst/rime'], coin=3),
                  line='The Kept at the door of the School. He examines whoever would go in.',
                  tip='He names an element. Strike him with it before he finishes the sentence.',
                  comments=['asks = ["fire", "water", "grass", "electric", "ground", "air"]    # the Question, all six (section 10)',
                            'rises = { after_s = 10, unless_read = "the page in his sleeve" }    # stagger him and take it (SLICE-QUARRY-HILLS.md 10)',
                            "`kept` is Sadron's row (SLICE-QUEENS-VALE.md 4): this is the same kind under his own key"]),
 'nemir': dict(a='Nemir the Voice', boss='Nemir', fights=['wand', 'gust', 'unsaying', 'binding_word', 'seal_of_silence', 'whirlwind'],
               comments=['said_back = { within_s = 6, cuts = true }    # another who has the ability uses it, and it is said back (section 10)',
                         'keeps = "one of the twelve"          # at his last tenth he points, and that one fights their own shade (section 10)']),
 'thirteenth': dict(name='The Thirteenth', a='the Thirteenth', boss=True, aspects=[], health=6000, might=2.5, model=None,
                    nomodel='nothing sits in the chair: a body made of shadows (section 11)', body=['a body made of shadows'], still=True,
                    fights=['wand', 'staff_sweep', 'unsaying', 'murk', 'seal_of_silence', 'whirlwind'],
                    loot=dict(components=4, standard=['core/bronze', 'frame/yew', 'catalyst/umbra', 'gem/garnet'],
                              top=['core/steel', 'frame/ironwood', 'catalyst/umbra', 'gem/opal'], coin=5),
                    comments=['teaches = true                       # each blow is shown once, slowly, with its answer, and does no harm (section 10)',
                              'BESTIARY.md gives him all six elements, and a row holds two: the six are his shadows, two to each',
                              "BOSSES.md: the catalyst is that of the last lamp put out. `catalyst/umbra` stands for it here"]),
 'bone_dragon': dict(name='Bone Dragon', a='the Bone Dragon', boss='The Bone Dragon', health=6000, model=None, still=True,
                     nomodel="a dragon's skull on a thumb of bone, a new rig (section 11)", body=['a hand of bone with a skull'],
                     fights=['bite', 'ground_blow', 'breath_water', 'swoop', 'murk'],
                     comments=['the Shadow is `swoop`, or `breath_water` with `murk`: cold fog, Chilled and blind',
                               'grounded_by = "the great crossbows"  # the Watch\'s two, on the Mound (SLICE-UNSWORN-SHORE.md 10)',
                               'the skull is struck last: when both wings are broken']),
 'bone_wing': dict(src='bone_dragon', name='Wing of Bone', a='a wing of the Bone Dragon', boss=True, loot=False, health=6000, model=None,
                   nomodel='two fingers of a Giant, a new rig (section 11)', body=['a hand of bone with a skull'],
                   fights=['ground_blow', 'slam', 'rake'],
                   line='Two fingers of a Giant, made into a wing. On the ground its knuckles are open.',
                   tip='Break the joints while it is down. Both wings within a count, or it rises on one.',
                   comments=['weak_spot = { when = "on the ground" }    # the joints (SLICE-QUARRY-HILLS.md 10)',
                             'falls_with = "the other wing, within a count"    # together, or it rises on the one (SLICE-PONOR.md 10)']),
 'traitor_king': dict(a='the Traitor King', boss='The Traitor King', fights=['sword', 'shield_bash', 'foreign_sword', 'the_name', 'thunderclap', 'quake'],
                      comments=['takes = { all = 0, until = "twelve have spoken the oath" }    # no blade bites while the name is on the people (SLICE-QUARRY-HILLS.md 10)',
                                'ends_on = { blows = 12, within_ms = 3000, on = "a bell-note" }    # at his last tenth: all twelve at once (section 10)',
                                'the Call is the post `the_call`, and the Bargain is a gift that is a debt (SLICE-PONOR.md 10)']),
}
for _el, (_n, _a, _f, _w) in _SH.items():
    CR['shadow_' + _el] = dict(free=dict(name=_n, rank='IV', frame='caster', elems=[_el], fkeys=_f, health=500, might=1.3, new='Shapeless',
                                         line='A shadow thrown by one of the twelve lamps. It strikes %s.' % _w,
                                         tip='Put out its lamp and it is gone. So is the light that wall was read by.'),
                               a=_a, model=None, nomodel='a shadow on a wall (section 11)', body=['a body made of shadows'],
                               comments=['lamp = true                          # put out its lamp and it is gone (SLICE-QUEENS-VALE.md 10)'])

ROW_NOTE = '''
Seven rows have no entry in BESTIARY.md: `host_captain`, the twelve named captains BOSSES.md
gives the Dead Host, and the six shadows of the master's chair, two bodies to each. The Host's
ranks are `skeleton`, as BESTIARY.md posts them now. Keltuzar has his own key, since
`kept` is Sadron's row. The Thirteenth's own row has no element, because a row holds two and
he has six: his shadows carry them. The Bone Dragon is three bodies of 6,000 in two rows: the
skull, which carries the table, and two of `bone_wing`.
'''

ABILITIES = {
 'binding_word': dict(name='Binding Word', loads=True,
  line='He says the bargain, word by word. Each word binds one of you. The free unbind them.',
  leaves='the unbinding: today it runs its time. It should end when the oath is said at his lectern',
  toml=rows(head('binding_word', 'Binding Word', 'A word of the bargain binds one of you: Rooted and Silenced.', 9000),
            s_area(700, cyl(70), aim(900), damage=dmg(2, 'blunt'), effects=[_st('root', 8000, 0, 'area'), _st('silence', 8000, 0, 'area')], delay=600))),
 'foreign_sword': dict(name='Foreign Sword', loads=True,
  line='The sword rises. Parry it, or be cut by your own weapon.',
  leaves='a blow turned back (SLICE-UNSWORN-SHORE.md 10): today a failed parry is only a hit',
  toml=rows(head('foreign_sword', 'Foreign Sword', 'The sword he took from a foreign hand, raised for one great cut. It can be parried.', 14000, interrupt='never'),
            s_arc(0, _arc(150, 90, 1000, 38, 'slash', 200, 80, targets=3, parry='true', rec=800, hs=80)))),
 'the_name': dict(name='The Name', loads=True,
  line='He says the name he called the people. A wave comes from the stone. Hold your guard.',
  leaves='the weakening of the wave by each body it passes',
  toml=rows(head('the_name', 'The Name', 'The curse: a wave from the stone, down a wide lane.', 12000, interrupt='never'),
            s_area(1200, cone(500, 30), FEET, damage=dmg(24, 'blunt', 300, 70), effects=[_st('weaken', 5000, 0.3, 'area')], targets=12, los='true'))),
 'rake': dict(name='Rake', loads=True,
  line='A finger-tip drags a marked line. Get off the line.',
  leaves='the length of the line: today it reaches as far as a blow can',
  toml=rows(head('rake', 'Rake', 'A finger-tip dragged along the ground: one long cut straight ahead.', 9000, interrupt='never'),
            s_arc(0, _arc(160, 30, 900, 26, 'slash', 150, 60, targets=6, parry='false', rec=600)))),
}

AB_NOTE = '''
`unsaying` is SLICE-QUEENS-VALE.md's, and is the School's whole art: Keltuzar's Question
unanswered, Nemir's lesson and the Thirteenth's all use it.
'''

PEOPLE = [
 ('tugomir', 'Tugomir', 'Tugomir', "Head of the Tugomirici, captain of the Watch. His kindred keeps Tuga's stone.", 'the_watch'),
 ('tvrdoslav', 'Tvrdoslav', 'Tvrdoslav', 'The watchman with the bell. He rings it every hundred breaths, in the fog.', 'assembly_mound'),
 ('galdot', 'Galdot', 'Galdot', 'A Kept who talks. He sits on the Mound by day, and throws no shadow.', 'assembly_mound'),
 ('gilem', 'Gilem', 'Gilem', 'A Templar lost in the fog, with a starving horse. He was at the sack of Pomer.', 'kings_road'),
 ('hrvatin', 'Hrvatin', 'Hrvatin', 'A farmer of the north road, at the roadside by the Watch. He has one hand.', 'the_watch'),
 ('stana', 'Stana', 'Stana', 'Of the Tugomirici, keeper of their hall. She sends the Watch its relief each week.', 'tugomirici_hall'),
 ('dobroslava', 'Dobroslava', 'Dobroslava', 'A widow of the Jamometici. Her hall has twelve empty places.', 'jamometici_hall'),
 ('vidomira', 'Vidomira', 'Vidomira', 'A woman who came out of the School. One of eleven, from a class of twelve.', 'market_room'),
 ('zdeslav', 'Zdeslav', 'Zdeslav', 'The bell-ringer. He strikes a wooden board for the hours, and oils the bell.', 'bell_tower'),
]

PEOPLE_NOTE = '''
Stana and Dobroslava are PEOPLE.md 2's, Zdeslav is PEOPLE.md 3's and Vidomira PEOPLE.md 4's:
all four stand in Pomer. Tvrdoslav stands at the Mound's edge. Hrvatin gives no quest: he is
what the Templars did (FC-W3). The king gives FC-R3 from the wall at dusk; his row is
SLICE-PONOR.md's.
'''

QUESTS = {
 'PM-B20': ('tugomir', 'the_watch'),
 'PM-B26': ('vidomira', 'market_room'),
 'PM-B12': ('galdot', 'assembly_mound'),
 'FC-W1': ('stana', 'tugomirici_hall'),
 'FC-W2': ('tvrdoslav', 'assembly_mound'),
 'FC-W3': ('gilem', 'kings_road'),
 'FC-D1': ('tugomir', 'the_watch'),
 'FC-D2': ('tugomir', 'the_watch'),
 'FC-D3': ('tugomir', 'the_watch'),
 'FC-D4': ('tugomir', 'the_watch'),
 'FC-D5': ('tugomir', 'the_watch'),
 'FC-N1': ('dobroslava', 'jamometici_hall'),
 'FC-N2': ('galdot', 'assembly_mound'),
 'FC-N3': ('tugomir', 'the_watch'),
 'FC-N4': ('tugomir', 'the_watch'),
 'FC-R1': ('tugomir', 'the_watch'),
 'FC-R2': ('tugomir', 'the_watch'),
 'FC-R3': ('king', 'town_wall'),
 'FC-R4': ('zdeslav', 'bell_tower'),
 'FC-R5': ('galdot', 'assembly_mound'),
}

QUEST_NOTE = '''
PM-B20 is a Veteran's fourth step, PM-B26 a Sorceress's fourth and PM-B12 an Elder's third;
all three are done here (GRAPH.md 3). FC-W1, FC-N1, FC-R3, FC-R4 and PM-B26 are given in
Pomer.
'''

BOSSES = [
 dict(name='The five doors', rooms=True, rows=['gilded'],
  intro='''Five rooms of rank V, by day, for one or a few, and none is a kill. BOSSES.md prints no blow in
bold: each room has one rule. Only the Purse's church has bodies in it.''',
  blows=[
   ("The Seal's church", 'nothing', 'a trap (SLICE-QUARRY-HILLS.md 10) that falls in a fixed round (SLICE-MIRINE.md 10), and a thing lifted between strokes'),
   ("The Ford's church", 'nothing', 'one that is followed (SLICE-PERUNS-BROW.md 10): the shade with the lantern; off his line there is no bottom'),
   ("The Pen's church", 'nothing', 'a reading (SLICE-QUEENS-VALE.md 10) held through a count, and script that Silences whoever stands still'),
   ("The Purse's church", '`gilded` at `gilded_shades`', 'a count that ends in fire, and a thing that ends a watch (SLICE-SALTMARSH.md 10): the table overturned'),
   ("The Witness's church", 'nothing', 'a blow turned back (SLICE-UNSWORN-SHORE.md 10) and a hand that may not strike (SLICE-PERUNS-BROW.md 10), for a hundred breaths'),
  ],
  note='''Each door opens to its proof, which is a thing carried, and shuts behind whoever goes in.'''),
 dict(name='The Dead Host', rows=['host_captain', 'skeleton', 'guard_rider'],
  intro='''Rank VII, for many, an apex: a battle round the Mound in the fog. BOSSES.md prints no blow in bold.
Its bodies are the posts `host` and `captains`.''',
  blows=[
   ('Ranks in waves', '`skeleton` at `host`', 'waves: a post that sends its bodies by eights (`call`, SLICE-QUEENS-VALE.md 10)'),
   ('Riders in lanes', '`guard_rider` with `trample`', 'nothing'),
   ('A captain cut down', '`host_captain`', '`rises` (SLICE-QUEENS-VALE.md 10): he stands again before dawn'),
   ('A captain called home', 'nothing', 'a reading over a held body (SLICE-QUARRY-HILLS.md 10): his name and his widow\'s words, and a week at home'),
  ],
  note='''When all twelve are down or home at once the fires go out, and the table is paid: a table that
is the fight's (SLICE-UNSWORN-SHORE.md 10). The Watch's bell is where the line is.'''),
 dict(name='Keltuzar', rows=['keltuzar'],
  intro='''Rank VI, for twelve, sworn, no squads: one body at the School's door, by night.''',
  blows=[
   ('Question', '`unsaying` (SLICE-QUEENS-VALE.md 6), cast when no answer comes', 'a question (section 10): an element named, and a count'),
   ('Rod', '`overhead`, which is built', 'nothing'),
   ('Frost', '`frost_nova`, which is built', 'nothing'),
  ],
  note='''He stands again unless the page is read, and the page is in his sleeve: a hand on a staggered
body (SLICE-QUARRY-HILLS.md 10).'''),
 dict(name='Nemir', rows=['nemir'],
  intro='''Rank VII, for twelve: one body of 6,000 at a lectern. BOSSES.md prints one blow in bold and three
strands of the Knot in italics.''',
  blows=[
   ('Unsaying', '`unsaying` (SLICE-QUEENS-VALE.md 6)', 'said back (section 10)'),
   ('Homeland', 'nothing', 'a room that turns (SLICE-QUARRY-HILLS.md 10): marked ground is gone until the chant is broken'),
   ('Family', '`seal_of_silence`, which is built', 'hidden names (section 10)'),
   ('God', '`binding_word` (section 6)', 'the unbinding: the oath said at the knot-stone of his lectern'),
  ],
  note='''At his last tenth the School keeps one, who fights a shade of their own (section 10) while the
eleven finish him.'''),
 dict(name='The Thirteenth', rows=['thirteenth'] + ['shadow_' + e for e in _SH],
  intro='''Rank VII, for twelve, beyond the lesson: a chair with nothing in it, twelve lamps and twelve
shadows. BOSSES.md prints no blow in bold: there are twelve lessons, and they are the shadows'.''',
  blows=[
   ('A lesson shown', 'nothing', 'a blow taught first (section 10): once, slowly, with its answer on the wall in light'),
   ('A lesson used', "each shadow's three blows, in its element", 'the order, which is any'),
   ('A lamp put out', 'nothing', 'lamps (SLICE-QUEENS-VALE.md 10): its shadow is gone, and so is the light that wall was read by'),
  ],
  note='''The book of names lies on the seat. Whoever holds it casts no shadow until it is put down.'''),
 dict(name='The Bone Dragon', rows=['bone_dragon', 'bone_wing'],
  intro='''Rank VII, for many, the apex that turns on a Giant: a skull and two wings, each a body of 6,000.''',
  blows=[
   ('Shadow', '`swoop` (SLICE-QUARRY-HILLS.md 6), or `breath_water` with `murk`', 'the shadow on the field, which is the client\'s'),
   ('Rake', '`rake` (section 6)', 'the marked line'),
  ],
  note='''The two great crossbows are engines worked by hand (SLICE-UNSWORN-SHORE.md 10): one party serves
them and nothing else. On the ground the joints are weak places, and both wings break within a
count or it rises on the one (SLICE-PONOR.md 10).'''),
 dict(name='The Traitor King', rows=['traitor_king', 'guard_rider'],
  intro='''Rank VII, for twelve, the last of act III: one body of 6,000 against Tuga's stone. BOSSES.md prints
his blows inside the account of the oath and of the king.''',
  blows=[
   ('The Name', '`the_name` (section 6)', 'an oath under the guard (section 10): the speaker holds through it'),
   ('The Sword', '`foreign_sword` (section 6)', 'a blow turned back (SLICE-UNSWORN-SHORE.md 10)'),
   ('The Call', 'the post `the_call`', '`call` (SLICE-QUEENS-VALE.md 10)'),
   ('The Bargain', 'nothing', 'a gift that is a debt (SLICE-PONOR.md 10): stay in the ring of gold, and you fight for him'),
  ],
  note='''Until twelve have spoken, no blade bites. At his last tenth he begins the curse again, and all
twelve strike within one breath, on a bell-note: twelve at once (section 10). Then the bell in
Pomer rings, and is heard by all (section 10).'''),
]

MATERIAL_NOTE = '''
None is new. The Bone Dragon's top core is `core/giantbone` (SLICE-QUEENS-VALE.md 9): a
finger joint.
'''

RULE_TOKENS = ['asks', 'said_back', 'keeps', 'teaches', 'ends_on', 'home_on', 'falls_with', 'grounded_by', 'lamp', 'rider', 'weak_spot', 'scatters_on',
               'rises', 'takes', 'call',
               'host', 'captains', 'the_call', 'gilded_shades']

RULES_NEW = [
 ('A question', 'Keltuzar, who asks for each of the six elements', 'a tell that names an element, and a count: a blow of that element answers it; unanswered, that element is taken from all', 'he is a Kept with frost'),
 ('Said back', "Nemir's Unsaying", 'an ability taken from one comes back when another who has it uses it within a count, and that cuts him', 'what he takes is gone, and twelve are twelve ones'),
 ('Hidden names', "Nemir's second strand", 'a state of a room: no name is shown, and no ability lands on a friend', 'the strand is one more silence'),
 ('A shade of your own', 'the twelfth, whom the School keeps (FC-R2)', "an enemy body made from one character's own build, fought alone", 'the School keeps nobody'),
 ('A blow taught first', 'the Thirteenth, twelve lessons', 'a flag on a row: the first cast of each ability is slow, harmless and shows its answer', 'he is twelve shadows and a chair'),
 ('An oath under the guard', "the oath of twelve at Tuga's stone (FC-R3); the Veteran on his peg (PM-B20)", 'a held reading that the guard does not break, and a blow taken does', 'the oath is said in peace, or not at all'),
 ('Twelve at once', 'the last blow on the Traitor King', 'an ending that wants blows from a set number of characters within one breath, on a sound', 'he is worn down like anything else'),
 ('Heard by all', 'the bell in Pomer, once (FC-R4)', 'a sound and a line sent to every character in the land', 'the kingdom does not know'),
 ('Fog', "the field, always (FC-W2); the King's Road", "a volume where nothing is seen beyond reach and friends' marks are gone: a bell is the only bearing, and one bell lies", 'a grey field'),
]

RULES_OLD = [
 ('A reading', "the line in the people's letters (FC-D3); a captain's name and his widow's words (FC-N1); Galdot's name (FC-N2); the fourth remedy written back (PM-B12)"),
 ('A choice kept', 'what the lost column is told (FC-W3); Galdot read to, or kept talking (FC-N2)'),
 ('A thing carried', "the five proofs: the seal, the sceptre, the charter, the banner, the crown's cross; the Widows' Book; the book of names; water from the well (FC-R4)"),
 ('Night, or a step', "the Host; the School's door; the Bone Dragon; each church to its proof"),
 ('`rises`', 'a captain cut down, before dawn; Keltuzar, until his page is read'),
 ('`call`', "the Traitor King's Call; the Host's waves"),
 ('Lamps', "the twelve lamps of the master's chair"),
 ('One ability taken', "Keltuzar's Question unanswered; Nemir's Unsaying"),
 ('A hand on a staggered body', "the page in Keltuzar's sleeve; a captain held still for the reader"),
 ('Blows that do not count', 'the Traitor King until twelve have spoken; the living fog but for its heart; the wings but for their joints'),
 ('A count to hold through', "a hundred breaths under the watcher (FC-D5); the reader in the Pen's church (FC-D3); one night on the wall (FC-W1)"),
 ('A trap', 'the falling seal (FC-D1)'),
 ('A fixed round of blows', "the seal's pattern of rings"),
 ('One that is followed', 'the shade with the lantern (FC-D2); Vidomira, who follows the nearer bell (PM-B26)'),
 ('Ground that does something', "the Ford's church off the line; the script that writes on who stands still; the hot heaps"),
 ('A thing that ends a watch', 'the counting table overturned (FC-D4)'),
 ('A blow turned back', "the Witness's church; the Foreign Sword"),
 ('A hand that may not strike', "the Witness's church (FC-D5)"),
 ('A room that turns', "Nemir's first strand: the ground gone"),
 ('A gift that is a debt', "the Traitor King's Bargain"),
 ('Two bodies that part', 'the guard riders'),
 ('One that scatters', 'the living fog, blown thin'),
 ('An engine worked by hand', "the Watch's two great crossbows (FC-N3)"),
 ('Staggered together', 'the two wings, broken within a count'),
 ("A table that is the fight's", 'the Dead Host'),
 ('A count the server keeps', 'the holes filled, each a night longer (FC-N4); a captain home for a week'),
 ('Weather', 'the fog, which does not lift'),
 ('Men who stand with you', 'the relief on the wall; the Watch at the bell'),
 ('A line said before a blow', 'the curse, which says what you did (PM-B20)'),
]

RULE_NOTE = '''
An oath under the guard is this land's rule, and the book's: guard and word together is the
first lesson of the Yard and the last fight of act III. Three fights here are for twelve
sworn characters and no squads, which the quest table has to be able to say.
'''

LOOKS = [
 ('Props', "a hand-bell, pegs with black cloth, the Widows' Book, a prayer book with a name in its margin, two great crossbows, twelve lamps, a book of names, a lectern with a knot-stone, a seal the size of a millstone, a counting table", 'none'),
 ('The map', 'a field in fog with a road across it, a mound, a stone, five roofless churches on five low mounds, a watch-post with a wall, a school that is there only by night', 'nothing'),
]

CHANGES = []

OPEN = '''
The King's Road north is the closed way: it opens on the calendar, and what is on it is
Gvozd's, on SLICE-GVOZD.md.
'''
