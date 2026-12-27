"""A9 (2026-12-25): the shot plans for a9_shots.py. Her place in the arena (north half, in the sun), as A5's
and A7's: feet at (0, 526, 0), facing south (yaw 270). The cameras (headless cannot pitch, so each is
level at its own height, as A5's and A7's):

- action: the client's Action camera (pitch 0): 110 u behind her eye along her look, 24 u to her right,
  12 u up (58 u over her feet), looking where she looks: her back;
- classic: Classic's (`orbit_camera`, 240, pitch 20) seen from a level camera 200 u behind and 139.4 u up;
- front: 110 u before her at the eye's height (46), as the body she casts at sees her;
- side: 110 u off her left (the book's side), at the eye's height.

A moment is a stance and how long it has lasted (`tau`, a whole number of 1/60 s frames), with the
ability's own times at 64 Hz or 20 Hz rounded up to ticks (ELDER-KIT.md timeline.txt). A cast's stance
ends at its release (a projectile's or an area's script ends at its step), so the game shows the clip to
its strike and then the 0.12 s fade into the idle; the follow-through row shows the clip after the strike
at its own speed (a cast with a `recover` as long as the clip's tail: what `after`, AP13, will play).

    python3 -I a9_plans.py KIND OUT.json      KIND: casts | guard | idle | jolt | strikes | far | bodies
"""
import json
import math
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'soldier'))
import a7_fk  # noqa: E402
import a7_plans as P  # noqa: E402

SUBJECT = (0.0, 526.0, 0.0)
FACING = 270.0
# The casts' times to the release (abilities.toml), their clips and the clip's own tail after the strike.
CASTS = {'wand': (120, 'wand_zap'), 'mend': (150, 'mend_lift'), 'purify': (200, 'purify_wash'),
         'briar': (300, 'field_plant'), 'sanctuary': (300, 'field_raise'), 'grass_blow': (100, 'flick_focus')}
TAIL = {'wand_zap': 0.2667, 'mend_lift': 0.2667, 'purify_wash': 0.4333, 'field_plant': 0.40, 'field_raise': 0.50,
        'flick_focus': 0.90}
NAMES = {'wand': 'Wand', 'mend': 'Mend', 'purify': 'Purify', 'briar': 'Briar Patch', 'sanctuary': 'Healing Spring',
         'grass_blow': 'Thorn Flick'}
CAMERAS = {'action': P.offset(110, 24, 58.0, SUBJECT, FACING), 'classic': P.offset(200, 0, 139.4, SUBJECT, FACING),
           'front': P.around(110, 0, 46.0, SUBJECT, FACING), 'side': P.around(110, 90, 46.0, SUBJECT, FACING)}
BODIES = ['elder', 'striker', 'brute', 'veteran', 'huntress', 'sorceress', 'whelp', 'thief']


def cast_secs(ability, hz):
    return a7_fk.ticks(CASTS[ability][0], hz) / hz


def shot(name, cam, state, frames, label, mark=False, act=None, prop='wand', off='focus', model='elder', **kw):
    s = {'name': name, 'cam': cam, 'subject': list(SUBJECT), 'facing': FACING, 'frames': frames,
         't': (frames - 59) / 60.0, 'state': state, 'label': label, 'strike': mark, 'act': act, 'prop': prop,
         'off': off, 'model': model}
    s.update(kw)
    return s


def cast_rows(ability, cam_name, cam, prop='wand', off='focus'):
    """Shots of one cast from one camera: rows 64 Hz and 20 Hz as the game plays it, and the
    follow-through at the clip's own speed."""
    clip = CASTS[ability][1]
    out = []
    for hz in (64, 20):
        w = cast_secs(ability, hz)
        act = [w, 0.0, 0.0, ability]
        nw = max(1, int(round(w * 60)))
        ms = [(0, 'idle'), (1, 'first frame')]
        for q in (0.25, 0.5, 0.75):
            k = max(2, int(round(nw * q)))
            if k < nw:
                ms.append((k, f'cast {q:.2f}'))
        ms.append((nw, 'RELEASE'))
        for k in (3, 6, 9):
            ms.append((nw + k, f'idle +{k / 60:.2f}'))
        for i, (k, label) in enumerate(ms):
            frames = 59 if k == 0 else 59 + k
            out.append(shot(f'{clip}-{cam_name}-{hz}-{i:02d}', cam, 'cast', frames, f'{label}\n{k / 60 * 1000:.0f} ms',
                            label == 'RELEASE', act, prop, off, rate=hz, clip=clip, ability=ability, tau=k / 60))
    # The follow-through: the cast at 64 Hz with its stance kept past the release for the clip's tail.
    w = cast_secs(ability, 64)
    tail = TAIL[clip]
    act = [w, 0.0, tail + 0.05, ability]
    nw = max(1, int(round(w * 60)))
    nt = int(round(tail * 60))
    for i, q in enumerate((0.0, 0.2, 0.4, 0.6, 0.8, 1.0)):
        k = nw + int(round(nt * q))
        out.append(shot(f'{clip}-{cam_name}-own-{i:02d}', cam, 'cast', 59 + k,
                        f'strike +{(k - nw) / 60:.2f} s\n(own speed)', q == 0.0, act, prop, off, rate='own', clip=clip,
                        ability=ability, tau=k / 60))
    return out


def plans(kind):
    plan = []
    if kind == 'casts':
        for ability in CASTS:
            for cam_name, cam in CAMERAS.items():
                plan += cast_rows(ability, cam_name, cam, prop=None if ability == 'grass_blow' else 'wand', off='focus')
    elif kind == 'guard':
        for cam_name, cam in CAMERAS.items():
            for i, k in enumerate((0, 1, 2, 4, 6, 8, 18, 36, 60, 90, 120)):
                plan.append(shot(f'ward-{cam_name}-own-{i:02d}', cam, 'guard', 59 if k == 0 else 59 + k,
                                 f'{"idle" if k == 0 else "guard"}\n{k / 60 * 1000:.0f} ms', k == 8, None, clip='ward',
                                 rate='own', tau=k / 60))
    elif kind == 'jolt':
        # ward_jolt has no row yet: shown through a scratch table's guard row, at its own speed.
        for cam_name, cam in CAMERAS.items():
            for i, k in enumerate((1, 2, 4, 6, 8, 10)):
                plan.append(shot(f'wardjolt-{cam_name}-own-{i:02d}', cam, 'guard', 59 + k, f'{k / 60 * 1000:.0f} ms',
                                 k == 2, None, clip='ward_jolt', rate='own', tau=k / 60))
    elif kind == 'idle':
        for cam_name, cam in CAMERAS.items():
            for i, k in enumerate((0, 30, 60, 90, 120, 150)):
                plan.append(shot(f'idlefocus-{cam_name}-own-{i:02d}', cam, 'idle', 59 + k, f'{k / 60:.2f} s', False, None,
                                 clip='idle_focus', rate='own', tau=k / 60))
            for i, (st, k) in enumerate((('walk', 30), ('walk', 45), ('jog', 30), ('jog', 40), ('run', 30), ('run', 38))):
                plan.append(shot(f'idlefocus-{cam_name}-move-{i:02d}', cam, st, 59 + k, f'{st}\n{k / 60:.2f} s', False, None,
                                 clip='idle_focus', rate='move', tau=k / 60))
    elif kind == 'strikes':
        for ability in CASTS:
            clip = CASTS[ability][1]
            w = cast_secs(ability, 64)
            nw = max(1, int(round(w * 60)))
            for cam_name, cam in CAMERAS.items():
                plan.append(shot(f'strike-{cam_name}-{clip}', cam, 'cast', 59 + nw, f'{NAMES[ability]}', True,
                                 [w, 0.0, 0.0, ability], None if ability == 'grass_blow' else 'wand', clip=clip,
                                 ability=ability, rate=64, tau=nw / 60))
        for cam_name, cam in CAMERAS.items():
            plan.append(shot(f'strike-{cam_name}-ward', cam, 'guard', 59 + 30, 'Block', True, None, clip='ward', rate='own',
                             tau=0.5))
    elif kind == 'far':
        subj, face = (0.0, 740.0, 0.0), 0.0
        for dist in (320, 960):
            for side, bearing in (('front', 0), ('behind', 180)):
                cam = P.around(dist, bearing, 46.0, subj, face)
                for ability in CASTS:
                    clip = CASTS[ability][1]
                    w = cast_secs(ability, 64)
                    nw = max(1, int(round(w * 60)))
                    for i, (k, label) in enumerate(((0, 'idle'), (1, 'first frame'), (2, '2nd frame'), (3, '3rd frame'),
                                                    (nw, 'release'))):
                        s = shot(f'far-{dist}-{side}-{clip}-{i}', cam, 'cast', 59 if k == 0 else 59 + k, label, k == nw,
                                 [w, 0.0, 0.0, ability], None if ability == 'grass_blow' else 'wand', clip=clip,
                                 ability=ability, rate=64, tau=k / 60)
                        s['subject'], s['facing'] = list(subj), face
                        plan.append(s)
    elif kind == 'frames':
        # Every frame of every clip at the clip's own speed (a cast whose wind-up is the clip's strike, its
        # stance kept to the clip's end; the guard raised and then drifting at half speed), from the front
        # three quarters on her left and from her right: each frame the pipeline wrote, drawn.
        cams = {'fl': P.around(100, 35, 46.0, SUBJECT, FACING), 'r': P.around(100, 270, 46.0, SUBJECT, FACING)}
        strikes = {'wand_zap': 0.20, 'mend_lift': 0.20, 'purify_wash': 0.2667, 'field_plant': 0.40, 'field_raise': 0.40,
                   'flick_focus': 0.20}
        frames_of = {'wand_zap': 15, 'mend_lift': 15, 'purify_wash': 22, 'field_plant': 25, 'field_raise': 28,
                     'flick_focus': 34}
        ability_of = {v[1]: k for k, v in CASTS.items()}
        for clip, n in frames_of.items():
            w = strikes[clip]
            act = [w, 0.0, (n - 1) / 30 - w + 0.1, ability_of[clip]]
            prop = None if clip == 'flick_focus' else 'wand'
            for cam_name, cam in cams.items():
                for f in range(n):
                    k = int(round(f * 2))          # 60 a second, the clip at 30
                    plan.append(shot(f'frames-{clip}-{cam_name}-{f:02d}', cam, 'cast', 59 + max(k, 1) if f else 59 + 1,
                                     f'{clip}\nframe {f} ({f / 30:.2f} s)', abs(f / 30 - w) < 1e-6, act, prop, 'focus',
                                     clip=clip, ability=ability_of[clip], rate='frames', tau=max(k, 1) / 60))
        for cam_name, cam in cams.items():
            for f in range(20):
                s, k = 4, 0
                if f <= s:
                    k = f * 2
                else:
                    k = s * 2 + (f - s) * 4
                plan.append(shot(f'frames-ward-{cam_name}-{f:02d}', cam, 'guard', 59 + max(k, 1), f'ward\nframe {f}', f == 4,
                                 None, clip='ward', rate='frames', tau=max(k, 1) / 60))
            for f in range(0, 76, 3):
                plan.append(shot(f'frames-idlefocus-{cam_name}-{f:02d}', cam, 'idle', 59 + f * 2 + 1, f'idle_focus\nframe {f}',
                                 False, None, clip='idle_focus', rate='frames', tau=(f * 2 + 1) / 60))
    elif kind == 'bodies':
        w = cast_secs('wand', 64)
        nw = int(round(w * 60))
        for body in BODIES:
            for cam_name, cam in (('threeq', P.around(100, 315, 46.0, SUBJECT, FACING)),
                                  ('right', P.around(100, 270, 46.0, SUBJECT, FACING)),
                                  ('action', CAMERAS['action'])):
                for k, label in ((0, 'idle'), (nw, 'release')):
                    plan.append(shot(f'body-{body}-{cam_name}-{k:02d}', cam, 'cast', 59 if k == 0 else 59 + k,
                                     f'{body}\n{label}', k == nw, [w, 0.0, 0.0, 'wand'], prop='wand',
                                     off='focus' if body == 'elder' else None, model=body, clip='wand_zap', rate=64,
                                     tau=k / 60))
    return plan


if __name__ == '__main__':
    kind, out = sys.argv[1], sys.argv[2]
    p = plans(kind)
    json.dump(p, open(out, 'w'), indent=1)
    print(len(p), 'shots')
