"""The rest of Queen's Vale: data for SLICE-QUEENS-VALE-REST.md."""
from ablib import _arc, _st, head, s_arc, s_status, s_area, dmg, cyl, cone, aim, FEET, ring, rows
from paths import CONTENT

LAND = dict(title="Queen's Vale", n=18, the="the rest of the Queen's Vale", quests_of='QV',
            heading="The rest of the Queen's Vale: a second sheet",
            scope="This sheet is what SLICE-QUEENS-VALE.md, the Vale's smallest set, left out.",
            people_secs=["6. Queen's Vale"], boss_secs=["2. Queen's Vale"], bosses_elsewhere=['The Seal', 'Sadron'],
            map='an island, a spring, a mine, an estate and a hall of ribs, of which nothing is built')

SHEET_NOTE = '''
**Waits for** is as SLICE-QUEENS-VALE.md 1 has it. That sheet is the Vale's smallest set:
eighteen quests, two fights and seventeen posts. This one is everything else that
BESTIARY.md, BOSSES.md, PEOPLE.md and QUESTS.md put in the Vale: ten quests, the dragon's
fight, the hail, and the posts the first sheet left empty. With it, every one of the 225
quests is on a sheet.
'''

WALK = '''
What a character does in the rest of the Vale. Each step is a quest of section 8 or a fight
of section 5.

1. **The furrow.** Three houses of Mlini are sick, and a pale woman was seen on the road.
   That night twin oxen draw a furrow round the village. Walk beside the plough. She walks
   outside the line. Keep the sick, who follow her, off the team, and do not strike her
   (QV-T2).
2. **The third cask.** A satyr is in the cellarer's third cask and will not come out. Sit
   down, drink one cup with him and hear the song to its end. It is long. He climbs out by
   himself, and says where a guest may cross the Grove's edge (QV-T4).
3. **The queen's grant.** A widow holds a field by the old queen's gift, and the estate's
   steward says there is no gift. Read the epitaph in the queen's church. Then find her
   mark on a stone sunk in the field's hedge (QV-T5).
4. **Two and one.** Something knocks in the Old Lead Mine. A miner's child teaches the
   code. Go in with one candle and answer. The kobold Zrna trades a knock for it: the knock
   the Dwarf Door answers to (QV-T6).
5. **A rib is a beam.** A bone-digger has a map of nine digs along the Sleeper. Guard his
   cart to the harbour stair by night. Or take the map to the abbot, who will have every
   hole filled. Or to the monk, who wants one look first (QV-F2).
6. **Ten thousand.** The monk has counted the dripstone under his island. He wants a ringed
   stone from the oldest place of each of seven lands, and counts each while you wait
   (QV-F4).
7. **Four steps of three bodies.** A Soldier finds the man who should stand on his left, at
   Ratimir's fire (PM-B2). A Huntress answers the Vila of the Spring (PM-B7), then follows
   four wolves the Shepherd did not count, without killing one (PM-B8). A Sorceress traces a
   prayer book with a name in its margin to the abbot's shelf (PM-B10).
8. **The dragon, unpaid.** Whoever comes to the Sleeper's ribs without the first cup of the
   feast fights Trnovita there (section 5). Whoever carried it does not (QV-S4).
9. **The hail.** On Buga's day the Ala comes for the grapes. Hold the rows. With the cup
   paid, the dragon comes at the half (QV-S5; section 5).
'''

PLACE_INTRO = '''
Eighteen places, none built. The first sheet has the Vale itself, the monastery, Mlini,
Buga's stone, the clearing, the Black Mill, the Jaw, the Sleeper, the hawthorn hill and the
king's hall. LAND.md names four more, and they are here: the Queen's Island, the Robbers'
Wood, the Old Lead Mine and the Spring. `woods_edge` is SLICE-THE-YEAR.md's.
'''

PLACES = [
 ('queens_island', "Queen's Island", "the Queen's Island", "The river island. The old queen's church stands beside the monastery."),
 ('queens_church', "Queen's Church", "the old queen's church", 'Her tomb is here. The stone calls her mother of orphans, keeper of widows.'),
 ('island_wall', 'Ruined Wall', "the island's ruined wall", 'An old wall at the head of the island. Leave its flat stones where they lie.'),
 ('monastery_cellar', 'Monastery Cellar', "the monastery's cellar", 'Three great casks and a smell of must. The third one sings.'),
 ('writing_room', 'Writing Room', 'the writing room', 'One desk and two scripts. A monk counts the rings in stones here.'),
 ('dripstone_cave', 'Dripstone Cave', 'the cave under the island', 'Under the island. The dripstone has rings, and he has counted them twice.'),
 ('bee_yard', 'Bee-yard', "the monastery's bee-yard", 'Straw hives in rows behind the monastery. Something has been at them.'),
 ('the_spring', 'The Spring', 'the Spring', 'The river comes out of the rock here, above the monastery. She asks first.'),
 ('robbers_wood', "Robbers' Wood", "the Robbers' Wood", 'Oak and beech south of the road. The men in it had fields once.'),
 ('estate_house', 'Estate House', 'the estate house', "The Subici's house above the Vale. The debt roll is kept here."),
 ('widows_field', "Widow's Field", "the widow's field", "A field held by the old queen's gift. A stone is sunk in its hedge."),
 ('vineyards', 'Vineyards', 'the vineyards', 'Rows of vines on the south slope. At harvest the vine-dressers are in them.'),
 ('mill_road', 'Mill Road', 'the mill road', "From Mlini to the Black Mill's bridge. Nobody walks it after dark."),
 ('mill_ponds', 'Mill-ponds', 'the mill-ponds', 'Still water above each mill. After rain, something stands up in it.'),
 ('sleepers_foot', "Sleeper's Foot", 'the foot of the Sleeper', 'The low end of the long hill. A covered cart stands here by night.'),
 ('sleepers_ribs', "Sleeper's Ribs", 'the ribs of the Sleeper', 'Under the hawthorn hill. Great ribs stand like pillars. She is coiled in them.'),
 ('old_lead_mine', 'Old Lead Mine', 'the Old Lead Mine', "Worked out in the empire's day. Something knocks in the rock."),
 ('lower_galleries', 'Lower Galleries', 'the lower galleries', 'Below the last timber. What lives here hunts by sound. Walk softly.'),
]

POSTS = [
 ('the road round Mlini', 'pale_woman', 'plague_maiden 1', 'one night of the winter', 'QV-T2: kept out, and not struck'),
 ("the island's ruined wall", 'flat_stones', 'old_serpent 2', 'any', 'QV-T5 passes them: one under each flat stone'),
 ('the Old Lead Mine, the adit', 'adit', 'bat_swarm 2', 'any', 'they scatter from fire and from a roar'),
 ('the upper level', 'knockers', 'kobold 4', 'any', 'QV-T6: they need not be fought'),
 ('the side workings', 'webs', 'cave_spider 2', 'any', 'a web closes a gallery'),
 ('the lower galleries', 'lower', 'cave_folk 5', 'any', 'they hunt by sound'),
 ('the deepest level', 'deepest', 'cave_stalker 2', 'any', 'they drop on the last in line'),
 ('the mill-ponds', 'ponds', 'drowned 3', 'after rain', 'fought on dry ground'),
 ('the mill road', 'cry', 'screamer 1', 'night', 'stand by a lamp and let it come'),
 ('the same, nearer the mill', 'night_wolf', 'vukodlak 1', 'night', 'by day he is a man with a trade'),
 ('the night road, between Mlini and the monastery', 'night_ride', 'orko 1', 'night', 'a ride, and no fight'),
 ("the Black Mill's wheel-house", 'wheel_house', 'gilded 1', 'any', 'one at each place the Faithless mean to keep'),
 ("Buga's stone", 'pumice', 'scraper 1, cutthroat 3', 'night, until QV-S1 is done', 'the name beside the knot, half gone'),
 ("the Lasnicici's vineyard", 'wild_vines', 'thorn_elemental 1', 'until the vineyard is pruned', 'beside the stone'),
 ("the monastery's bee-yard", 'hives', 'bear 1', 'any', 'no quest'),
 ("the Sleeper's ribs, the paper nests", 'paper_nests', 'rib_wasp 3', 'any', 'the nest sends more until it is smoked'),
 ("the Robbers' Wood, by the pay-chest", 'pay_night', 'paymaster 1, robber 4', 'pay night', 'fell him, or kick the chest over'),
 ('one door of Mlini', 'knock', 'vampire 1', 'night', 'QV-T7: he is whole again at his grave until it is staked'),
 ('a door in Mlini', 'milk', 'wizard 1', 'high summer', 'a ragged scholar asks for milk'),
 ('the river ice, then the track north', 'uncounted', 'wolf 4', 'for a Huntress on PM-B8', 'followed, and not one killed'),
 ("the Sleeper's ribs", 'thorn_dragon', 'thorn_dragon 1, thorn_dragon_claw 2, thorn_dragon_tail 1', 'unless QV-S4 is done', 'Trnovita'),
 ('over the vineyards', 'hail_beast', 'ala 1, ala_cloud 1', "Buga's day, and any harvest left unguarded", 'the Ala: QV-S5'),
 ('the same, at the half', 'hail_beast#2', 'thorn_dragon 1', 'if the cup was paid', "on the people's side: the fight becomes hers"),
]

POST_NOTE = '''
`old_serpent`, `cave_spider` and `cave_stalker` are rows of SLICE-PONOR.md; `kobold`,
`cave_folk`, `rib_wasp` and `paymaster` of SLICE-QUARRY-HILLS.md; `drowned` and `gilded` of
SLICE-SALTMARSH.md; `screamer` and `orko` of SLICE-MIRINE.md; `vukodlak`, `thorn_elemental`,
`bear` and `wizard` of SLICE-PERUNS-BROW.md; `scraper` of SLICE-PONOR.md. The wolf, the
robbers and the one who knocks are the first sheet's. It wrote his row (its 4.4) and left
his post for when he is built: the post is here, `knock`. Each post is where BESTIARY.md
puts the kind in the Vale. The sick of Mlini, the plough-team and the vine-dressers are
people and beasts that do not fight. As with captives on the earlier sheets, they have no
row: each is a look (section 11). The bone-digger's cart meets the first sheet's posts on
its road and needs none of its own. The satyr that BESTIARY.md puts in the monastery's
cellar is Silvan, who is a person (section 7).
'''

CR = {
 'plague_maiden': dict(comments=['bars = "the furrow"                  # a line she cannot cross, once it is closed (section 10)',
                                 'leads = "the sick"                   # they follow her from door to door (SLICE-PERUNS-BROW.md 10)',
                                 'she is kept off the plough-team, and not struck, until the furrow closes (QV-T2)']),
 'bat_swarm': dict(fights=['bite', 'air_blow', 'murk'],
                   comments=['scatters_on = ["burn", "stagger"]    # from fire and from a roar (SLICE-SALTMARSH.md 10)',
                             'takes = { slash = 0, pierce = 0 }    # do not swing at them (SLICE-QUARRY-HILLS.md 10)']),
 'thorn_dragon': dict(src='trnovita', name='Trnovita', a='Trnovita', boss='Trnovita', aspects=['grass', 'air'], health=6000, model=None, body=['a dragon whole'], still=True,
                      nomodel='a dragon, the rig of SLICE-MIRINE.md 11',
                      fights=['bite', 'grass_blow', 'gust', 'breath_grass', 'thorn_fall', 'entangle'],
                      loot=dict(components=4, standard=['core/steel', 'frame/ironwood', 'catalyst/umbra', 'gem/garnet'],
                                top=['core/giantbone', 'frame/whalebone', 'catalyst/umbra', 'gem/opal'], coin=5),
                      comments=['yields = { at = 0.25 }               # a dragon is beaten, not killed',
                                'the row to talk to is `trnovita` (SLICE-QUEENS-VALE.md 7): one dragon, two rows, as Ratimir is',
                                "BESTIARY.md gives her grass. The wings' Gust is air's: this body has both",
                                "BOSSES.md gives a great dragon's top list only: the standard list here is a step below it"]),
 'thorn_dragon_claw': dict(src='trnovita', name="Trnovita's Claw", a='a claw of Trnovita', boss=True, loot=False, health=6000, model=None, body=['a dragon whole'],
                           nomodel="a dragon's foreleg", fights=['claw', 'grass_blow', 'briar_burst', 'briar'],
                           line='A foreleg of the thorn dragon, among the ribs.',
                           tip='When the foot lifts, step back. Cut a rooted friend free before you strike.'),
 'thorn_dragon_tail': dict(src='trnovita', name="Trnovita's Tail", a='the tail of Trnovita', boss=True, loot=False, health=6000, model=None, body=['a dragon whole'],
                           nomodel="a dragon's tail", fights=['grass_blow', 'briar_burst', 'tail_sweep'],
                           line='The tail of the thorn dragon. It guards her back.',
                           tip='When the tail coils, do not stand behind her.'),
 'ala': dict(boss='The Ala', health=6000, model=None, body=['a jaw of cloud'], nomodel='a jaw of cloud, let down from a storm: a new rig (section 11)',
             fights=['bite', 'air_blow', 'the_mouth', 'gust'],
             comments=['weak_spot = { after = "the_mouth", for_ms = 4000 }    # it can be hurt only while it is down (SLICE-QUARRY-HILLS.md 10)',
                       'this row is the jaw, the one body that can be reached, and it carries the table']),
 'ala_cloud': dict(src='ala', name='Hail Cloud', a='the hail cloud', boss=True, loot=False, health=6000, model=None, body=['a storm front'], still=True,
                   nomodel='a storm front over a whole slope: a new rig (section 11)',
                   fights=['air_blow', 'gust', 'hail', 'great_wind'],
                   line='The body of the Ala, over the vines. Nothing you carry reaches it.',
                   tip='Do not shoot at the cloud. Watch where it darkens, and leave the rings.',
                   comments=['perch = { takes = 0 }                # it never lands (SLICE-QUARRY-HILLS.md 10)']),
}

ROW_NOTE = '''
Trnovita has two keys. `trnovita` is the row one talks to, on the first sheet, and it is
BESTIARY.md's key. The fight is `thorn_dragon` with its claw and its tail: every great
dragon's four bodies in three rows. The Ala is two rows: the cloud, which is never hurt, and
the jaw. `bat_swarm` is posted at the mine's mouth because BESTIARY.md posts it on the roof
of any cave with a way to the sky, and no other sheet has one.
'''

ABILITIES = {
 'thorn_fall': dict(name='Thorn Fall', loads=True,
  line='She shakes the ribs and hawthorn comes down. Rings are marked. Get out of the rings.',
  leaves='the several rings: today one ring to a cast',
  toml=ring('thorn_fall', 'Thorn Fall', 'Hawthorn shaken down from the ribs on a marked ring. The cuts bleed.', 'grass', 'grass', 16, 150, 1300, 14000,
            _st('bleed', 8000, 1, 'area'), interrupt='never')),
 'the_mouth': dict(name='The Mouth', loads=True,
  line='The cloud lowers a jaw along one row. Leave the row, then strike the jaw while it is down.',
  leaves="the lane drawn first, which is the client's",
  toml=rows(head('the_mouth', 'The Mouth', 'A jaw let down along one row of vines: three bites down a lane.\nIt is Exposed afterwards, and that is when it can be hurt.', 18000, interrupt='never'),
            '[[ability.step]]\nmove_self = { charge = { speed = 700, duration_ms = 1200, stop_on_hit = false } }',
            s_arc(300, _arc(90, 120, 0, 12, 'pierce', 200, 40, targets=6, parry='false', rec=0, hs=20, hh=48)),
            s_arc(700, _arc(90, 120, 0, 12, 'pierce', 200, 40, targets=6, parry='false', rec=0, hs=20, hh=48)),
            s_arc(1100, _arc(90, 120, 0, 12, 'pierce', 200, 40, targets=6, parry='false', rec=0, hs=20, hh=48)),
            s_status(1300, _st('expose', 4000, 1, 'actor', stacks=False)))),
}

AB_NOTE = '''
`breath_grass` is Trnovita's row of `dragon_breath`, and with it the six dragons have their
six rows. `fever` is the Plague Maiden's. Coil is not a blow: a rib is a thing on the map.
'''

PEOPLE = [
 ('krsevan', 'Krsevan', 'brother Krsevan', 'The monk who counts the years. He has counted the dripstone twice.', 'writing_room'),
 ('budimir', 'Budimir', 'the steward', 'Steward of the Subici estate. He wants the runaways back alive.', 'estate_house'),
 ('vojislav', 'Vojislav', 'the bone-digger', 'A bone-digger from Vala with a covered cart. He sells what the hill holds.', 'sleepers_foot'),
 ('silvan', 'Silvan', 'the satyr', 'A satyr in the third cask. He was a god here once, and prefers the cask.', 'monastery_cellar',
  dict(nomodel='a satyr: horns and hooves on a built body', prompt='Sit down with the satyr')),
 ('zrna', 'Zrna', 'the kobold Zrna', 'A kobold of the Old Lead Mine. It speaks in knocks.', 'old_lead_mine',
  dict(nomodel='a kobold: a small body with a candle on its cap', scale=0.6, prompt='Answer the knocking')),
 ('widow', 'Widow of Mlini', 'the widow', "She holds a field by the old queen's gift. The steward says there is no gift.", 'queens_island',
  dict(free=True, hello='My field has a stone in its hedge. He says a stone is not a charter.', **{'from': 'QUESTS.md, QV-T5'})),
 ('miners_child', "Miner's Child", "the miner's child", 'A child who can follow the knocking in the Old Lead Mine.', 'old_lead_mine',
  dict(free=True, scale=0.75, hello='Listen. There. Three slow. That one is not for us.', **{'from': 'QUESTS.md, QV-T6'})),
 ('stojan', 'Stojan', 'Stojan', "The man who should stand on your left. He is at Ratimir's fire, with his reasons.", 'burners_clearing',
  dict(free=True, hello='Hranimir sent you. I know what he said. I had a field before I had a shield.', **{'from': 'QUESTS.md, PM-B2'})),
]

PEOPLE_ELSEWHERE = {'Dobrovit': 'abbot', 'Stjepan': 'cellarer', 'Duje': 'duje', 'Ljudevit': 'reeve', 'Dobrila': 'dobrila', 'Tiha': 'tiha',
                    'Mislav': 'mislav', 'Stanimir': 'miller', 'Ratimir': 'ratimir', 'The Vila of the Spring': 'spring_vila',
                    'The Wolf Shepherd': 'wolf_shepherd', 'Trnovita': 'trnovita'}

PEOPLE_NOTE = '''
With these five, every person PEOPLE.md lists has a row. Three more are in no section of it:
the widow and the miner's child, whom QUESTS.md names by what they are, and the man on the
Soldier's left. QUESTS.md says only that the gap has a name. The name here, Stojan, is this
sheet's. He stands in the Yard, on the left, after PM-B2 or after Gvozd. With `the_spring` a
place, the Vila of the Spring stands there, and the Wolf Shepherd at `woods_edge`: the first
sheet had them at the monastery and the clearing for want of both.
'''

QUESTS = {
 'QV-T2': ('reeve', 'mlini'),
 'QV-T4': ('cellarer', 'monastery_cellar'),
 'QV-T5': ('widow', 'queens_island'),
 'QV-T6': ('miners_child', 'old_lead_mine'),
 'QV-F2': ('vojislav', 'sleepers_foot'),
 'QV-F4': ('krsevan', 'writing_room'),
 'PM-B2': ('hranimir', 'yard_ring'),
 'PM-B7': ('spring_vila', 'the_spring'),
 'PM-B8': ('wolf_shepherd', 'woods_edge'),
 'PM-B10': ('vidomira', 'market_room'),
}

QUEST_NOTE = '''
Four are steps of three bodies: a Soldier's second, a Huntress's first and second and a
Sorceress's second (GRAPH.md 3). PM-B2 and PM-B10 are given in Pomer and done here. On
PM-B10 the trail is the supplier in the Market, who is built (`supplies`), then brother
Krsevan, then the abbot's shelf. QV-F4 is seven steps, each opened by another land's last
Mudflood quest. QV-F2 ends at Pomer's harbour stair (SLICE-POMER.md 3).
'''

def QUEST_AFTER():
    """The first sheet's quest rows, where the whole game's are wider than the slice's."""
    import sys, re, tomllib
    import sheetlib
    txt = open(CONTENT + 'SLICE-QUEENS-VALE.md', encoding='utf-8').read()
    rows_ = {}
    for blk in re.findall(r'```toml\n(.*?)```', txt, re.S):
        try: t = tomllib.loads(blk)
        except Exception: continue
        if isinstance(t.get('quest'), list):
            for q in t['quest']: rows_[q['key']] = q
    qk = sheetlib.qk
    def nd(n): return ', '.join(' or '.join('`%s`' % x for x in alt) for alt in n) or 'nothing'
    def op(o): return ', '.join('`%s`' % x for x in o) or 'none'
    out = []
    for qid in sheetlib.Q:
        k = qk(qid)
        if k not in rows_: continue
        needs = [[qk(x) for x in alt] for alt in sheetlib.N.get(qid, [])]
        opens = [qk(x) for x in sheetlib.Q[qid]['next']]
        q = rows_[k]
        if q.get('needs', []) != needs or q.get('opens', []) != opens:
            out.append('| `%s` | %s | %s | %s | %s |' % (k, nd(q.get('needs', [])), nd(needs) if q.get('needs', []) != needs else 'the same', op(q.get('opens', [])), op(opens)))
    assert len(out) == 10, len(out)
    return '''### 8.4 The first sheet's rows, in the whole game

SLICE-QUEENS-VALE.md 8 keeps its eighteen rows to the slice: a need or an opening outside it
is left off. With every quest on a sheet, these ten rows are wider. The other eight are the
same in the slice and in the whole game.

| Row | `needs` on the first sheet | In the whole game | `opens` on the first sheet | In the whole game |
|---|---|---|---|---|
%s

`qv_s5` has the slice's objective on the first sheet,
"Keep the feast at the stone while they come to pull it up". In the whole game it is
QUESTS.md's, "Keep the feast at the stone while the hail comes": the men come first, and the
hail after (section 5.2).
''' % '\n'.join(out)

BOSSES = [
 dict(name='Trnovita', rows=['thorn_dragon', 'thorn_dragon_claw', 'thorn_dragon_tail'],
  intro='''Rank VII, for many, a great dragon: head, two claws and tail, among the ribs of the Sleeper. She
does not fight a character who carried her the first cup (QV-S4). That one she talks to, and
gives a thorn.''',
  blows=[
   ('Briar Breath', '`breath_grass` (section 6): a marked cone that roots', 'the blade that frees a rooted friend: today the root runs its time'),
   ('Thorn Fall', '`thorn_fall` (section 6)', 'the several rings: today one ring to a cast'),
   ('Coil', 'nothing', 'cover that crumbles (SLICE-PONOR.md 10), and a room that turns (SLICE-QUARRY-HILLS.md 10): a rib is a pillar with a count on it, and its shadow is struck when it falls'),
  ],
  note='''The rest is every great dragon's: `claw`, `tail_sweep` and `gust`. Each rib that falls makes the
room smaller, which is the map's. Beaten, she yields and sleeps, and a summer in which she
was beaten is a summer the Ala finds the Vale open.'''),
 dict(name='The Ala', rows=['ala', 'ala_cloud', 'thorn_dragon'],
  intro='''Rank VII, for many, an event: over the vineyards on Buga's day (QV-S5), and at any harvest the
dragon does not guard. Two bodies: `ala_cloud`, which nothing reaches, and `ala`, the jaw,
which can be hurt only while it is down. It is fought from the ground, a party to each block
of vines.''',
  blows=[
   ('Hail', '`hail` (SLICE-PERUNS-BROW.md 6), from the cloud', 'rows that are counted (section 10): hail on a row of vines kills the row'),
   ('The Mouth', '`the_mouth` (section 6): a lane along one row, and the jaw is Exposed after it', 'blows that do not count (SLICE-QUARRY-HILLS.md 10), so that it is hurt at no other time'),
   ('Wind', '`great_wind` (SLICE-PERUNS-BROW.md 6)', "the wall to hold on to, which is the map's"),
  ],
  note='''The count that matters is rows saved, and the vine-dressers are in the rows. For those who paid
the cup, `thorn_dragon` comes at the half on the people's side, and the fight is hers. The
first sheet kept the feast against men who came to pull up the stone (SLICE-QUEENS-VALE.md 4).
This is the feast as QUESTS.md has it.'''),
]

MATERIAL_NOTE = '''
None is new. Trnovita's top core is `core/giantbone`, whose row is SLICE-QUEENS-VALE.md 9.
The Ala's table is BOSSES.md's, and every piece of it is in `items.toml` today.
'''

RULE_TOKENS = ['bars', 'leads', 'scatters_on', 'takes', 'yields', 'weak_spot', 'perch', 'pale_woman', 'hail_beast', 'trnovita']

RULES_NEW = [
 ('A furrow', 'the plough round Mlini (QV-T2)', 'a line that a walked body leaves behind it, which one named row cannot cross; closed on its own start, it holds for a year', 'she is one more thing to kill, and cannot be killed'),
 ('A sickness that passes', '`fever`: the sick of Mlini', 'an ability field: `spreads = { radius, every_ms }`, so that it goes to whoever stands close', 'standing close to the sick costs nothing'),
 ('A knock', "the miner's child and Zrna (QV-T6); the Dwarf Door (QH-S1)", 'a spot that takes a count of presses with a pause in it, and something behind it that answers the right one', 'the knock is a line of words'),
 ('A trail read', 'the four wolves over the ice (PM-B8); the three kills (QV-T3)', 'marks on the ground that a character with the deed or the body sees, laid from a kill to a den', 'the wolves are found by walking about'),
 ('Asked again', 'the one question: at the Spring (PM-B7), on the Brow (PM-B23) and at Gvozd (PM-B24)', 'a kept choice that is asked for again, on every visit and by others who were told; a different answer is a deed, and shuts a place', 'she asks once, like anybody'),
 ('Rows that are counted', 'the vines under the hail (the Ala; QV-S5)', "still bodies on the people's side with health of their own, which only the weather strikes; the proof is how many stand", 'the Ala is a boss in a field'),
 ('Help at the half', 'Trnovita, for those who paid the cup (the Ala)', "a post on the people's side that arrives when a named body is at half, for whoever has the deed", 'the cup buys a talk and nothing more'),
]

RULES_OLD = [
 ('A cart that is walked', 'the plough-team (QV-T2); the bone-digger\'s cart (QV-F2)'),
 ('A hand that may not strike', 'the pale woman is not struck (QV-T2); not one wolf killed (PM-B8)'),
 ('A fight without an edge', 'the sick, pushed off the team and not cut (QV-T2)'),
 ('Captives', 'the sick of Mlini; the vine-dressers in the rows'),
 ('One that is followed', 'the pale woman, by the sick; the four wolves, up to the Ridge Camp (PM-B8)'),
 ('A thing that ends a watch', 'the furrow, closed (QV-T2)'),
 ('A day of the year', "one night of the winter (QV-T2); Buga's day and the harvest (the Ala); high summer, for the scholar at the door"),
 ('A reading', "the queen's epitaph and her mark in the hedge (QV-T5); the satyr's song, heard to its end (QV-T4); the margin (PM-B10)"),
 ('A choice kept', 'the map: the digger, the abbot or the monk (QV-F2); the man on the left, brought back or left (PM-B2)'),
 ('A quest come back to', 'seven stones, one from each land\'s last Mudflood step (QV-F4)'),
 ('A thing carried', 'one candle (QV-T6); the map (QV-F2); the prayer book (PM-B10); a ringed stone (QV-F4)'),
 ('One who does not strike first', 'the kobolds, for one who knocks two and one; the scholar at the door'),
 ('A word to an enemy', 'the scholar, given milk: he leads the hail past this vineyard'),
 ('Weather', 'the hail; rain, for the mill-ponds'),
 ('Night, or a step', 'the screamer, the night wolf and the night ride; Trnovita, who does not fight one who paid the cup'),
 ('Enemies that yield', 'Trnovita, at a quarter; the robbers, when the pay-chest is overturned'),
 ('Cover that crumbles', 'the ribs, which are the pillars of her hall'),
 ('A room that turns', 'Coil: a rib leans, and its shadow is struck'),
 ('Blows that do not count', 'the Ala, but for its jaw while it is down; the bats'),
 ('A perch', 'the hail cloud, which never lands; the cave-stalkers on the roof'),
 ('Men who stand with you', 'the dragon, at the half'),
 ('One that scatters', 'the bats, from fire and from a roar'),
 ('A taking that wakes', 'a flat stone lifted on the island wall'),
 ('A ride', 'the night ride between Mlini and the monastery'),
 ('A nest', 'the paper nests in the ribs'),
 ('A light that weakens', 'the screamer on the mill road'),
 ('`mends`', 'the night wolf, unless thorn holds him'),
 ('`rises`', 'the drowned, unless they are fought on dry ground; the one who knocks, until his grave is staked'),
 ('A sense', 'the cave-folk in the lower galleries, who hunt by sound'),
 ('A blow turned back', 'the Gilded at the wheel-house'),
 ('A neighbour covered', 'why the man on the left matters (PM-B2, then PM-B18)'),
 ('Hidden names', "a Kept's name, found in a margin (PM-B10)"),
]

RULE_NOTE = '''
The Vale's rest asks for seven things, and five of them are small. The furrow and the
counted rows are the two that make a night and a harvest into something to do.
'''

LOOKS = [
 ('A plough and twin oxen', 'the furrow (QV-T2)', 'none'),
 ('The sick of Mlini', 'QV-T2', 'the built townspeople'),
 ('Vines in rows, in blocks, and vine-dressers', 'the Ala; QV-S5', 'none'),
 ('A pillar of bone that can fall', "Coil: the ribs of Trnovita's hall", 'none'),
 ('Props', "a cask with a satyr in it, and a cup; the queen's epitaph; a boundary stone sunk in a hedge; one candle; a covered cart and a map of nine digs; seven ringed stones; a prayer book with a name in its margin; a pay-chest; a bowl of milk", 'none'),
 ('The map', 'an island with a church, a monastery and a ruined wall; a spring; a cellar; a mine on four levels; an estate house; a hall of ribs under a hill; vineyards in blocks', 'nothing'),
]

CHANGES = [
 ('SLICE-PONOR.md', '`evil_eye` has its row and a post there, with the pack at the approach to the Maze', 'BESTIARY.md posts it with any large pack of cave-folk, and no sheet had it'),
 ('SLICE-QUARRY-HILLS.md, SLICE-POMER.md, SLICE-THE-YEAR.md', 'the notes that said the rest of the Vale was on no sheet', 'it is on this one'),
]

OPEN = '''
The first sheet's QV-S5 keeps the feast against cutthroats, and says so. The Ala here is the
same day as QUESTS.md has it, and the two do not need to be chosen between: the men come
first, and the hail after.
'''
