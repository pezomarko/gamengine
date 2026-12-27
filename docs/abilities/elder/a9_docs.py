"""A9 (2026-12-25): the hand-written parts of a commit of the Elder's clips, for the clips included: the pin
test of the set (crates/gm-tools/src/clips.rs: the keys in order, the abilities' clips, the hold `focus`
and its guard) and MODELS.md 9.1 (a judgement row a clip, the `zap` row, the holds paragraph). Written
from the files as the package began (WORK/base-clips.rs, WORK/base-MODELS.md), so that it can be run
again for each commit.

    python3 -I a9_docs.py ROOT WORK --only KEY,KEY,...
"""
import os
import sys

ORDER = ['idle_focus', 'wand_zap', 'mend_lift', 'purify_wash', 'field_plant', 'field_raise', 'flick_focus', 'ward',
         'ward_jolt']
PINS = {'mend_lift': '            (Some("wand"), "mend", "mend_lift"),\n',
        'purify_wash': '            (Some("wand"), "purify", "purify_wash"),\n',
        'field_plant': '            (Some("wand"), "briar", "field_plant"),\n',
        'field_raise': '            (Some("wand"), "sanctuary", "field_raise"),\n',
        'flick_focus': '            (None, "grass_blow", "flick_focus"),\n'}
ROWS = {
    'idle_focus': '| `idle_focus` | the idle, its upper arms and wrists turned | at ease with a wand (and a book in the other hand) | '
                  '2026-12-25, on the Elder from four cameras: everybody\'s `idle` stood the book\'s lower corner 1.1 u in her left '
                  'thigh and the wand\'s tip in her right; here each upper arm hangs 10 deg less far in and the wrists are turned '
                  'a little, the library\'s breath kept, so that the book clears her by 0.9 u and the wand by 1.2 u in every frame. '
                  'On the move the stride keeps its own arms: in the walk, the jog and the sprint neither prop meets her |',
    'wand_zap': '| `wand_zap` | `zap` with the left arm keyed, the wand pointed a little in and down | the wand\'s casts (in `zap`\'s '
                'place since 2026-12-25) | the wand raised out to her right and forward to point at what she casts at, its tip '
                '1.5 u from `zap`\'s at the strike (the effects\' fallback stands on it); the book held before her left hip, '
                'raised a little at the strike (`zap`\'s free arm swung it behind her in every frame); the wand\'s butt clears '
                'her wrist (in `zap` it grazed it after the strike). On the seven other bodies it meets nobody in any frame |',
    'mend_lift': '| `mend_lift` | `wand_zap`, the book raised | Mend | the wand\'s cast, the book brought up before her chest and '
                 'stood up, its cover to the front, as the wand points: 15 u over its place at ease. From behind, where her body '
                 'hides the wand, the book at her left shoulder tells it from the Wand |',
    'purify_wash': '| `purify_wash` | the quick cast, both arms keyed | Purify | the hands brought together before her chest by '
                   '0.13 s, the wand\'s tip at the book\'s top edge, then both arms swept out and down at the strike: the book '
                   'flat out to her left at her hip, the wand out to her right. The only cast of hers with both arms out, from '
                   'every camera |',
    'field_plant': '| `field_plant` | the quick cast, the right arm and the chest keyed | Briar Patch | the wand raised over her '
                   'right shoulder, its tip 58 u up, then brought down at the strike to point at the ground ahead 35 deg under '
                   'level, the chest leaning 8 deg in; the book kept at her hip |',
    'field_raise': '| `field_raise` | the quick cast, both arms and the chest keyed | Healing Spring | the book raised before her '
                   'face and the wand over it pointing up, then the wand\'s tip lowered toward the aim at the strike while the '
                   'book stays high: told from Briar Patch by the book (at her face, not her hip) before either lands |',
    'flick_focus': '| `flick_focus` | `bolt_r` with the left arm keyed | Thorn Flick, every body\'s bare-handed Grass bolt | the '
                   'right palm thrust out as in `bolt_r`; the left arm held as the carried idle holds it, so that a book in that '
                   'hand stays at her hip (`bolt_r`\'s free arm swung it behind her); on a body with nothing in that hand, the '
                   'hand hangs a little off the thigh |',
    'ward': '| `ward` | the idle, both arms and the legs keyed | the guard with a focus (the hold `focus`, 2026-12-25) | from the '
            'carried idle the book stood up before her chest, its cover to the front, the wand drawn back low at her right; '
            'raised by its strike (0.13 s) and held by drifting, the book rising and sinking 0.8 u; the knees bent and the hips '
            '2 u down with the feet where they stood (the legs solved to them). The procedural shield arm it replaces held the '
            'book edge on beside her shoulder |',
    'ward_jolt': '| `ward_jolt` | `ward`\'s held pose, the left arm keyed | no row yet (laid over the guard on a blocked blow, as '
                 '`shield_jolt`) | the book knocked 3 u back toward her, the elbow bending, and back in 0.17 s |',
}


def arg(name, default=None):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def pin(text, only):
    keys_at = '                "reload_musket",\n'
    assert keys_at in text
    add = ''.join(f'                "{k}",\n' for k in ORDER if k in only)
    text = text.replace(keys_at, keys_at + add)
    if 'idle_focus' in only:
        a = '        assert_eq!(idle(sword, None), "idle_blade");\n'
        assert a in text
        text = text.replace(a, a + '        assert_eq!(idle(set.hold_of("wand"), None), "idle_focus");\n')
    if 'wand_zap' in only:
        a = '            (Some("wand"), "wand", "zap"),\n'
        assert a in text
        text = text.replace(a, '            (Some("wand"), "wand", "wand_zap"),\n')
    at = '            (Some("spear"), "spear", "thrust"),\n'
    assert at in text
    text = text.replace(at, ''.join(PINS[k] for k in ORDER if k in only and k in PINS) + at)
    if 'ward' in only:
        a = '        assert_eq!(set.hold_of("focus"), hold::OTHER);\n'
        assert a in text
        text = text.replace(a, '        assert_ne!(set.hold_of("focus"), hold::OTHER);\n')
        a = '            assert_eq!(set.clip_of(p).unwrap().key, "shield_up");\n        }\n'
        assert a in text
        text = text.replace(a, a + '        // The Elder\'s book: a guard of its own; its parry (she has none) is the procedural one.\n'
                                   '        let p = set\n'
                                   '            .play(anim::GUARD, set.hold_of("focus"), None, None, None)\n'
                                   '            .unwrap();\n'
                                   '        assert_eq!(set.clip_of(p).unwrap().key, "ward");\n')
    return text


def models(text, only):
    at = next(l for l in text.split('\n') if l.startswith('| `reload_musket` |')) + '\n'
    text = text.replace(at, at + ''.join(ROWS[k] + '\n' for k in ORDER if k in only))
    if 'wand_zap' in only:
        a = '| `zap` | `bolt` mirrored, wrist pointed | the wand\'s | the Elder points the wand at what she casts at |\n'
        assert a in text
        text = text.replace(a, '| `zap` | `bolt` mirrored, wrist pointed | no row since 2026-12-25 (the wand\'s casts play '
                               '`wand_zap`) | the Elder points the wand at what she casts at; the free arm swung her book behind '
                               'her hip |\n')
    if 'ward_jolt' in only:
        a = 'struck body\'s; `cut` keyed again) the 56 are 2,276 frames and **141,127 bytes**.\n'
        assert a in text, 'the bytes paragraph'
        text = text.replace(a, 'struck body\'s; `cut` keyed again) the 56 are 2,276 frames and **141,127 bytes**. With\n'
                               'the Elder\'s nine of 2026-12-25 (her casts with the wand and the book, her guard with it,\n'
                               'her idle with both) the 65 are 2,517 frames and **152,626 bytes**.\n')
    if 'ward' in only:
        a = ('- **A hold** is a name and the props that are it: blade, dagger, heavy, spear, staff, wand,\n'
             '  bow, gun, shield.')
        assert a in text, 'the holds paragraph'
        text = text.replace(a, '- **A hold** is a name and the props that are it: blade, dagger, heavy, spear, staff, wand,\n'
                               '  bow, gun, shield, focus (the Elder\'s book, 2026-12-25).')
        a = '  with no row of its own (a focus) keeps the procedural shield arm.'
        assert a in text, 'the focus sentence'
        text = text.replace(a, '  with no row of its own keeps the procedural shield arm (a focus\'s parry; its guard is\n'
                               '  `ward` since 2026-12-25).')
    return text


def main():
    root, work = sys.argv[1], sys.argv[2]
    only = set(arg('--only').split(','))
    pin_path = os.path.join(root, 'crates/gm-tools/src/clips.rs')
    doc_path = os.path.join(root, 'docs/MODELS.md')
    open(pin_path, 'w').write(pin(open(os.path.join(work, 'base-clips.rs')).read(), only))
    open(doc_path, 'w').write(models(open(os.path.join(work, 'base-MODELS.md')).read(), only))
    print('wrote', pin_path, 'and', doc_path, 'for', ', '.join(k for k in ORDER if k in only))


if __name__ == '__main__':
    main()
