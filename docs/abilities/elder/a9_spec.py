"""A9 (2026-12-25): the Elder's rows of anims.toml as data (a9_write.py writes them). Each clip row: its
comment, its source, cut, mirror, point, marks; its keys and its turn come from the solved files
(WORK/solved/<key>.json, a9_keys.py). The play rows and the hold. ELDER-KIT.md 1, 1.3, 8.2; the draft's
rows are drafts/abilities/elder/clips.toml (A8).
"""

SECTION = "# ---- The Elder's kit (2026-12-25): the wand and the book, keyed on her own skeleton ----"
END = "# ---- the end of the Elder's kit ----"
SECTION_COMMENT = '''
Her casts, her guard with the book and her carried idle (ELDER-KIT.md 1, 1.3; MODELS.md 9.1). Keyed on
her own skeleton (the bundle's elder.gmm) with the wand and the book as built, and looked at on her body
in the client. The library's mannequin holds nothing in its left hand: its free arm swung her book behind
her hip in every cast, and at ease the book's corner stood in her thigh. So her left arm is keyed in
every clip, the book held where each cast shows it (lowered for the Wand, Thorn Flick and Briar Patch,
raised to the chest for Mend, together with the wand and then flung out for Purify, before the face for
Healing Spring, stood up before her for the Block); where a clip begins or ends on her carried idle, its
arms are that idle's.
'''

CAST3 = ['ual1:Spell_Simple_Enter', 'ual1:Spell_Simple_Shoot', 'ual1:Spell_Simple_Exit']

CLIPS = [
    {'key': 'idle_focus', 'source': 'ual1:Idle_Loop', 'loop': True,
     'comment': 'At ease with the wand and the book: the idle, its upper arms turned in as everybody\'s are\n'
                '(`idle`), but less, and the wrists turned, so that the book\'s lower corner clears her left\n'
                'thigh and the wand\'s tip her right (in `idle` both stood in them).'},
    {'key': 'wand_zap', 'source': CAST3, 'cut': [0.37, 0.83], 'mirror': True, 'strike': 0.20,
     'point': {'on': 'across', 'at': 0.20, 'to': [1.0, 0.1, -0.1]},
     'comment': 'The Wand, and every cast with a wand that has no row of its own: `zap` (the quick bolt mirrored, the\n'
                'wrist turned so that the wand points at what it is cast at, a little in and down so that its\n'
                'butt clears her wrist) with the book held before her left hip, never swung behind her.'},
    {'key': 'mend_lift', 'source': CAST3, 'cut': [0.37, 0.83], 'mirror': True, 'strike': 0.20,
     'point': {'on': 'across', 'at': 0.20, 'to': [1.0, 0.1, -0.1]},
     'comment': 'Mend: the Wand\'s cast, the book brought up before her chest as the wand points, its cover toward\n'
                'the one she mends.'},
    {'key': 'purify_wash', 'source': CAST3, 'cut': [0.37, 1.07], 'mirror': True, 'strike': 0.2667,
     'comment': 'Purify: both hands brought together before her chest, the wand\'s tip to the book\'s far edge;\n'
                'at the strike both arms swept out and down, the wash leaving her.'},
    {'key': 'field_plant', 'source': CAST3, 'cut': [0.37, 1.17], 'mirror': True, 'strike': 0.40,
     'comment': 'Briar Patch: the wand raised over her right shoulder and brought down at the strike to point at\n'
                'the ground ahead, her chest leaning in; the book kept at her hip.'},
    {'key': 'field_raise', 'source': CAST3, 'cut': [0.37, 1.27], 'mirror': True, 'strike': 0.40,
     'comment': 'Healing Spring: the book raised before her face and the wand over it; at the strike the wand\'s\n'
                'tip lowered toward the aim while the book stays high.'},
    {'key': 'flick_focus', 'source': CAST3, 'cut': [0.37, 1.47], 'mirror': True, 'strike': 0.20,
     'comment': 'Thorn Flick, the bare hands\' Grass bolt: `bolt_r` (the right palm thrust out) with the left arm\n'
                'held as the carried idle holds it, so that a book in that hand stays at her hip.'},
    {'key': 'ward', 'source': 'ual1:Idle_Loop', 'cut': [0.0, 0.6333], 'strike': 0.1333, 'rest': 0.6333,
     'comment': 'The Block with the book: from the carried idle the book stood up before her chest, its cover to\n'
                'the front, the wand drawn back low at her right hip, the knees a little bent; raised by the\n'
                'strike and held by drifting through the rest of the clip (the book rises and sinks 0.8 u).'},
    {'key': 'ward_jolt', 'source': 'ual1:Idle_Loop', 'cut': [0.1333, 0.30],
     'comment': 'A blow taken on the book (no row yet: laid over the guard\'s clip on a blocked blow, as the\n'
                'Soldier\'s `shield_jolt`): the book knocked 3 u back toward her and back again.'},
]

# The hold the guard is chosen by (MODELS.md 9.1: a guard goes by the left hand's hold).
HOLD = ('focus', ['focus'])

# (state, hold, old clip, new clip): a hold's row that exists, changed in place.
PLAY_CHANGES = [('cast', 'wand', 'zap', 'wand_zap')]

PLAY_COMMENT = '''
The Elder's own rows (ELDER-KIT.md 1): at ease with the wand, her abilities' own casts, the guard with
the book. (The stride keeps its own arms: in the walk, the jog and the sprint neither prop meets her.)
'''

PLAYS = [
    {'state': 'idle', 'hold': 'wand', 'clip': 'idle_focus'},
    {'state': 'cast', 'ability': 'mend', 'clip': 'mend_lift'},
    {'state': 'cast', 'ability': 'purify', 'clip': 'purify_wash'},
    {'state': 'cast', 'ability': 'briar', 'clip': 'field_plant'},
    {'state': 'cast', 'ability': 'sanctuary', 'clip': 'field_raise'},
    {'state': 'cast', 'ability': 'grass_blow', 'clip': 'flick_focus'},
    {'state': 'guard', 'hold': 'focus', 'clip': 'ward'},
]
