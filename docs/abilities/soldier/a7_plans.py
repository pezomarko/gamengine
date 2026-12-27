"""A7 (2026-12-24): the shot plans for a7_shots.py. His place in the arena (north half, in the
sun), as A5's: feet at (0, 526, 0), facing south (yaw 270). The player's three cameras
(SOLDIER-KIT.md 4.3; headless cannot pitch, so each is level at its own height, as A5's):

- Action: the client's (`third_person_camera` at pitch 0): 110 u behind his eye along his look,
  24 u to his right, 12 u up (58 u over his feet), looking where he looks;
- Classic: the client's (`orbit_camera`, 240, pitch 20) sees him from 37 deg above with the frame
  pitched 20 deg down; a level camera cannot, so 200 u behind and 139.4 u up: his centre 30 deg
  under the eye, his whole body in the frame;
- Front: 110 u before him at his eye's height (46), as the body he strikes sees him.

A moment is a stance and how long it has lasted (`tau`, a whole number of 1/60 s frames), with
the ability's own times at 64 Hz or 20 Hz rounded up to ticks (timeline.txt); a7_shots.py turns
it into the frame count the screenshot is taken after. The crowd's stance at frame N is
`shown(N/60 - 1)`: idle before 0, then windup, swing, recover for the ability's times, then idle;
the animator's clock in a stance is one frame ahead (a stance first seen at frame N0 is 1/60 s
old there). So a stance S that is `tau` old is drawn at N = N0(S) - 1 + 60 tau.

    python3 -I a7_plans.py KIND OUT.json [CLIP ...]      KIND: sheets | far | strikes | chain | judge
"""
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a7_fk  # noqa: E402

SUBJECT = (0.0, 526.0, 0.0)
FACING = 270.0
ROOT = 'the checkout-abilities-art'

# The abilities' own times (abilities.toml): a blow's wind-up, active and recovery, a cast's to
# its release.
BLOWS = {'sword': (150, 60, 300), 'sword_2': (120, 60, 280), 'sword_3': (260, 70, 450), 'thrust': (200, 60, 350),
         'shield_bash': (150, 50, 300), 'overhead': (350, 60, 500), 'break_armor': (200, 60, 400),
         'fists': (90, 40, 220), 'fists_2': (80, 40, 260), 'kick': (120, 50, 250), 'knife': (100, 40, 200),
         'drill': (700, 80, 500)}
CASTS = {'illusion_slash': 150}
NAMES = {'sword': 'Sword', 'sword_2': 'Backcut', 'sword_3': 'Downcut', 'thrust': 'Thrust', 'shield_bash': 'Shield Bash',
         'overhead': 'Mighty Strike', 'break_armor': 'Break Armor', 'fists': 'Fists', 'fists_2': 'Hook',
         'illusion_slash': 'Illusion Slash', 'kick': 'Kick', 'knife': 'knife', 'drill': 'Drill'}


def offset(back, right, eye=46.0, subject=SUBJECT, facing=FACING):
    f = (math.cos(math.radians(facing)), math.sin(math.radians(facing)))
    r = (math.sin(math.radians(facing)), -math.cos(math.radians(facing)))
    return [round(subject[0] - f[0] * back + r[0] * right, 3), round(subject[1] - f[1] * back + r[1] * right, 3),
            subject[2], facing, eye]


def around(dist, bearing, eye=46.0, subject=SUBJECT, facing=FACING):
    a = math.radians(facing + bearing)
    x, y = subject[0] + dist * math.cos(a), subject[1] + dist * math.sin(a)
    yaw = math.degrees(math.atan2(subject[1] - y, subject[0] - x))
    return [round(x, 3), round(y, 3), subject[2], round(yaw % 360, 4), eye]


CAMERAS = {'action': offset(110, 24, 58.0), 'classic': offset(200, 0, 139.4), 'front': around(110, 0)}
CLOSE = {'front75': around(75, 0), 'threeq': around(75, 300), 'right': around(75, 270), 'left': around(75, 90),
         'behind': around(75, 160)}


def times(ability, hz):
    if ability in BLOWS:
        return a7_fk.blow_times(BLOWS[ability], hz)
    return (a7_fk.ticks(CASTS[ability], hz) / hz, 0.0, 0.0)


def n0(stance, act):
    """The first frame count at which the crowd shows `stance` (blow or cast)."""
    w, a, r = act
    start = {'windup': 0.0, 'cast': 0.0, 'swing': w, 'recover': w + a, 'after': w + a + r}[stance]
    return int(math.ceil(60.0 * (1.0 + start) - 1e-6))


def frames_at(stance, tau, act):
    k = max(1, int(round(tau * 60.0)))
    return n0(stance, act) - 1 + k


def shown_clip_time(clip, stance, tau, act):
    st = {'after': 'idle'}.get(stance, stance)
    if st == 'idle':
        return None
    return a7_fk.stance_seconds(clip, st, tau, act)


def blow_moments(clip, act):
    """(stance, tau, label, strike?) for a blow: the idle, the first drawn frame, the wind-up at
    quarters, the strike (the swing's first frame), the active part's middle and last frame, the
    recovery at thirds and its last frame, and the idle's fade after it."""
    w, a, r = act
    out = [('windup', 0.0, 'idle before', False), ('windup', 1 / 60, 'first frame', False)]
    nw = max(1, int(round(w * 60)))
    for q in (0.25, 0.5, 0.75):
        k = max(2, int(round(nw * q)))
        if k < nw:
            out.append(('windup', k / 60, f'wind-up {q:.2f}', False))
    out.append(('windup', nw / 60, 'wind-up end', False))
    na = max(1, int(round(a * 60)))
    out.append(('swing', 1 / 60, 'STRIKE', True))
    if na >= 3:
        out.append(('swing', (na // 2) / 60, 'active mid', False))
    if na >= 2:
        out.append(('swing', na / 60, 'active end', False))
    nr = max(1, int(round(r * 60)))
    for q in (0.2, 0.45, 0.7):
        out.append(('recover', max(1, int(round(nr * q))) / 60, f'recovery {q:.2f}', False))
    out.append(('recover', nr / 60, 'recovery end', False))
    out.append(('after', 4 / 60, 'idle +0.07', False))
    out.append(('after', 8 / 60, 'idle +0.13', False))
    return out


def cast_moments(clip, act):
    w = act[0]
    nw = max(1, int(round(w * 60)))
    out = [('cast', 0.0, 'idle before', False), ('cast', 1 / 60, 'first frame', False)]
    for q in (0.25, 0.5, 0.75):
        k = max(2, int(round(nw * q)))
        if k < nw:
            out.append(('cast', k / 60, f'cast {q:.2f}', False))
    out.append(('cast', nw / 60, 'RELEASE', True))
    out.append(('after', 3 / 60, 'idle +0.05', False))
    out.append(('after', 6 / 60, 'idle +0.10', False))
    out.append(('after', 9 / 60, 'idle +0.15', False))
    return out


def tau_frames(stance, tau, act):
    """A moment as the frame count; the idle before is N = 59 (the crowd's t just under 0)."""
    if tau <= 0:
        return 59
    return frames_at(stance, tau, act)


def shot(name, cam, ability, hz, stance, tau, label, strike, props, subject=SUBJECT, facing=FACING, clip=None, bundle=None):
    act = times(ability, hz)
    n = tau_frames(stance, tau, act)
    state = 'cast' if ability in CASTS else 'blow'
    t_anim = (n - 59) / 60.0
    s = {'name': name, 'cam': cam, 'subject': list(subject), 'facing': facing, 't': t_anim, 'frames': n,
         'act': [act[0], act[1], act[2], ability], 'state': state, 'ability': ability, 'rate': hz,
         'stance': stance, 'tau': tau, 'label': label, 'strike': strike, 'clip': clip,
         'prop': props[0], 'off': props[1]}
    if bundle:
        s['bundle'] = bundle
    return s


def own_moments(clip, ts):
    return [('own', t, f'{t:.2f} s', False) for t in ts]


def plans(kind, entries):
    body = a7_fk.Soldier(ROOT)
    plan = []
    for e in entries:
        key, ability, props = e['clip'], e.get('ability', e.get('tag')), e.get('props', ('sword', 'shield'))
        clip = body.clip(key)
        cams = {'sheets': CAMERAS, 'close': CLOSE}.get(kind, CAMERAS)
        if kind in ('sheets', 'close'):
            for cam_name, cam in cams.items():
                for hz in (64, 20):
                    act = times(ability, hz)
                    ms = cast_moments(clip, act) if ability in CASTS else blow_moments(clip, act)
                    for i, (stance, tau, label, strike) in enumerate(ms):
                        plan.append(shot(f'{e["sheet"]}-{cam_name}-{hz}-{i:02d}', cam, ability, hz, stance, tau, label,
                                         strike, props, clip=key))
        elif kind == 'far':
            subj, face = (0.0, 740.0, 0.0), 0.0
            for dist in (320, 960):
                for side, bearing in (('front', 0), ('behind', 180)):
                    cam = around(dist, bearing, 46.0, subj, face)
                    act = times(ability, 64)
                    ms = [('windup', 0.0, 'idle', False), ('windup', 1 / 60, 'first frame', False),
                          ('windup', 2 / 60, '2nd frame', False), ('windup', 3 / 60, '3rd frame', False),
                          ('windup', 5 / 60, '5th frame', False)]
                    if ability in CASTS:
                        ms = [(('cast',) + m[1:]) for m in ms]
                    for i, (stance, tau, label, strike) in enumerate(ms):
                        plan.append(shot(f'far-{dist}-{side}-{e["sheet"]}-{i}', cam, ability, 64, stance, tau, label, strike,
                                         props, subj, face, clip=key))
        elif kind == 'judge':
            # A clip with no row of its own, shown through the judging bundle's scratch rows: a cast
            # keyed by a spare ability (own speed), the stagger (laid over), the shield's guard.
            for cam_name, cam in CAMERAS.items():
                for i, t in enumerate(e['times']):
                    n = 59 + max(0, int(round(t * 60)))
                    st = {'name': f'{e["sheet"]}-{cam_name}-own-{i:02d}', 'cam': cam, 'subject': list(SUBJECT),
                          'facing': FACING, 't': (n - 59) / 60.0, 'frames': n, 'state': e['state'],
                          'act': [0.0, 0.0, 3.0, e['tag']] if e['state'] == 'cast' else None, 'ability': e.get('tag'),
                          'rate': 'own', 'stance': 'own', 'tau': t, 'label': f'{t:.2f} s', 'strike': False,
                          'clip': key, 'prop': props[0], 'off': props[1]}
                    plan.append(st)
        elif kind == 'strikes':
            for cam_name, cam in CAMERAS.items():
                act = times(ability, 64)
                stance = 'cast' if ability in CASTS else 'swing'
                tau = act[0] if ability in CASTS else 1 / 60
                plan.append(shot(f'strike-{cam_name}-{e["sheet"]}', cam, ability, 64, stance, tau,
                                 f'{NAMES.get(ability, ability)} strike', True, props, clip=key))
    return plan


if __name__ == '__main__':
    kind, out = sys.argv[1], sys.argv[2]
    spec = json.load(open(sys.argv[3]))
    p = plans(kind, spec)
    json.dump(p, open(out, 'w'), indent=1)
    print(len(p), 'shots')
