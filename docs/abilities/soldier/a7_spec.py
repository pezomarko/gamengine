"""A7 (2026-12-24): the Soldier's rows of anims.toml as data (a7_write.py writes them). Each clip row:
its comment, its source, cut, marks, its own keys, and which arms are solved on his body
(WORK/solved/<key>-<side>.json, a7_pass.py). Round 1: the draft's rows without their SOLVE places.
"""

SECTION_TITLE = ': sword and shield, keyed on his own skeleton ----'
SECTION_COMMENT = '''
His kit's blows, the shield's moves, the struck body's (SOLDIER-KIT.md 1, 2.4; MODELS.md 9.1). Keyed
on his own skeleton (the bundle's striker.gmm) and looked at on his body in the client with the
sword and the shield in hand. The library's mannequin holds nothing in its left hand, so in every
clip his shield arm is keyed (the shield carried before him and kept out of the blade's way, never
flat, never through him); where a clip begins or ends on his armed idle, its arm is the idle's own.
'''

CLIPS = [
    {'key': 'sword_cut', 'new': True, 'source': ['ual2:Sword_Regular_A', 'ual2:Sword_Regular_A_Rec'], 'strike': 0.20, 'rest': 0.33, 'solved': ['l'],
     'comment': 'The Sword: the slash, his shield arm keyed.'},
    {'key': 'cut', 'source': 'ual1:Sword_Attack', 'cut': [0.13, 1.53], 'strike': 0.27, 'rest': 0.37, 'solved': ['l']},
    {'key': 'backcut', 'new': True, 'source': ['ual2:Sword_Regular_B', 'ual2:Sword_Regular_B_Rec'], 'strike': 0.20, 'rest': 0.30, 'solved': ['l', 'r'],
     'cut': [[0.0, 0.3667]] + [[round((12 + 2 * k) / 30, 4), round((13 + 2 * k) / 30, 4)] for k in range(18)],
     'comment': 'The Backcut (sword_2): the library\'s backhand.'},
    {'key': 'round_cut', 'new': True, 'source': 'ual2:Sword_Regular_C', 'cut': [0.23, 2.00], 'strike': 0.37, 'rest': 0.47, 'solved': ['l', 'r'],
     'comment': 'Break Armor: the library\'s Sword_Regular_C without its first low sweep.'},
    {'key': 'wave_cut', 'new': True, 'source': ['ual2:Sword_Regular_A', 'ual2:Sword_Regular_A_Rec'], 'strike': 0.27, 'solved': ['l'],
     'comment': 'Illusion Slash: the Sword\'s cut, its strike where the blade crosses his front.'},
    {'key': 'mighty', 'new': True, 'source': 'ual2:Sword_Heavy_Combo', 'cut': [[2.10, 2.73], [3.40, 4.33]], 'strike': 0.47, 'rest': 0.57, 'solved': ['l'],
     'comment': 'Mighty Strike: the smash.'},
    {'key': 'lunge', 'new': True, 'source': 'ual1:Punch_Cross', 'strike': 0.20, 'rest': 0.30, 'solved': ['k', 'l'],
     'comment': 'The Thrust: the cross punch, keyed.'},
    {'key': 'bash_drawn', 'new': True, 'source': 'ual2:Shield_OneShot', 'strike': 0.13, 'rest': 0.27, 'solved': ['k'],
     'comment': 'The Shield Bash: the shield cocked and driven.'},
    {'key': 'shield_jolt', 'new': True, 'source': 'ual2:Idle_Shield_Loop', 'cut': [0.0, 0.20], 'solved': ['k'],
     'comment': 'A blow blocked on the Shield Wall.'},
    {'key': 'guard_broken', 'new': True, 'source': 'ual2:Idle_Shield_Break', 'solved': ['r'],
     'comment': 'A guard broken: the library\'s own.'},
    {'key': 'punch_drawn', 'new': True, 'source': 'ual1:Punch_Cross', 'strike': 0.20, 'rest': 0.30, 'solved': ['k', 'l'],
     'comment': 'The Fists: the cross punch with a draw-back.'},
    {'key': 'hook', 'new': True, 'source': ['ual2:Melee_Hook', 'ual2:Melee_Hook_Rec'], 'strike': 0.23, 'rest': 0.30, 'solved': ['l'],
     'comment': 'The Hook: the library\'s hook.'},
    {'key': 'hit_heavy', 'new': True, 'source': 'ual1:Idle_Loop', 'cut': [0.0, 0.42], 'solved': ['k'],
     'comment': 'The heavy flinch.'},
    {'key': 'fall', 'new': True, 'source': 'ual2:Hit_Knockback', 'cut': [0.07, 0.83], 'solved': ['l', 'r'],
     'comment': 'The knockdown\'s fall.'},
    {'key': 'get_up', 'new': True, 'source': 'ual2:LayToIdle', 'cut': [0.0, 1.53], 'solved': ['l', 'r'],
     'comment': 'Getting up.'},
    {'key': 'shot_kick', 'new': True, 'source': 'ual1:Pistol_Idle_Loop', 'cut': [0.0, 0.25], 'point': {'on': 'along', 'at': 0.0}, 'solved': ['k'],
     'comment': 'The musket\'s kick.'},
    {'key': 'reload_musket', 'new': True, 'source': ['ual1:Pistol_Idle_Loop', 'ual1:Pistol_Idle_Loop'], 'cut': [0.0, 2.80], 'point': {'on': 'along', 'at': 0.0}, 'solved': ['k'],
     'comment': 'The musket\'s reload.'},
]

# (ability, state, old clip, new clip): an ability's own row that already exists.
PLAY_CHANGES = [
    ('sword_2', 'blow', 'cut', 'backcut'),
    ('overhead', 'blow', 'smash', 'mighty'),
    ('thrust', 'blow', 'stab', 'lunge'),
    ('shield_bash', 'blow', 'bash', 'bash_drawn'),
    ('fists', 'blow', 'punch', 'punch_drawn'),
    ('fists_2', 'blow', 'punch', 'hook'),
    ('sword_3', 'blow', 'smash', 'cut'),
]

PLAY_COMMENT = '''
The Soldier's abilities' own clips that are not the hold's (SOLDIER-KIT.md 1).
'''

PLAYS = [
    {'state': 'blow', 'ability': 'sword', 'clip': 'sword_cut'},
    {'state': 'blow', 'ability': 'break_armor', 'clip': 'round_cut'},
    {'state': 'cast', 'ability': 'illusion_slash', 'clip': 'wave_cut'},
    {'state': 'down', 'clip': 'fall',
     'comment': 'Knocked down: the library\'s knockback fall, played once and held lying; the getting up waits for an\nexit clip of the stance (the coder\'s), until then the fade into the next stance.'},
]
