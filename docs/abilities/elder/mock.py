"""A8 (2026-12-25): the Elder kit's sound file. Writes kit_wav.toml (what the game's dumps of her reel must contain,
run by run, cue by cue, in order: ELDER-KIT.md 5.4) and renders it as a mock (audio/A8/kit-mock.wav), mixed as
the mixer mixes (a voice played at its pitch's step through the samples with linear interpolation, the
distance's gain 1/(1 + d/256), a stop's 8 ms fade, the soft clip past 0.7) without the pan and the voice limit,
from the game's own renders of its 37 patches (audio/AP7a/patches/float/, the client's by-hand test) and hers
(audio/A8/float/, render_patches.py). Prints each group's loudest 50 ms and peak. Plays nothing.

    python3 -I mock.py gamengine-teams/audio > mock_levels.txt
"""
import math
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RATE = 22050
AUDIO = sys.argv[1]
GAME = os.path.join(AUDIO, 'AP7a', 'patches', 'float')
MINE = os.path.join(AUDIO, 'A8', 'float')
CUES = []      # (run, group, at, after, patch, pitch, gain, dist, stop, what)
_t = [0.0]


def read(name):
    for d in (MINE, GAME):
        p = os.path.join(d, name + '.wav')
        if os.path.exists(p):
            b = open(p, 'rb').read()
            i = 12
            while i + 8 <= len(b):
                tag, size = b[i:i + 4], struct.unpack('<I', b[i + 4:i + 8])[0]
                if tag == b'data':
                    body = b[i + 8:i + 8 + size]
                    return list(struct.unpack(f'<{len(body) // 4}f', body))
                i += 8 + size + (size & 1)
    raise SystemExit(f'no patch {name}')


def cue(run, group, after, patch, pitch, gain, dist=0, stop=None, what=''):
    CUES.append(dict(run=run, group=group, at=round(_t[0] + after, 3), after=round(after, 3), patch=patch, pitch=pitch,
                     gain=gain, dist=dist, stop=None if stop is None else round(_t[0] + stop, 3), what=what))


def next_group(gap):
    last = max((c['at'] for c in CUES), default=0.0)
    _t[0] = round(last + gap, 3)


def build():
    R = 'reel (Classic, the practice ground, 20 Hz)'
    # 1. the Wand at the middle dummy, 140 u ahead
    g = 'Wand at the dummy'
    cue(R, g, 0.00, 'cast', 2.00, 0.22, 0, stop=0.15, what='the charge (3 ticks, ends on the release)')
    cue(R, g, 0.15, 'blunt_swing', 1.85, 0.55, 0, what='the release at the tip')
    cue(R, g, 0.15, 'launch', 1.40, 0.20, 0, what='its layer')
    cue(R, g, 0.22, 'blunt_hit', 1.25, 0.75, 140, what='the orb on the dummy (70 ms of flight)')
    # 2. Mend on Mirko, 80 u away, after two wand bolts on him (his health 8 down)
    next_group(1.0)
    g = 'Mend on Mirko, and his heals'
    for k, t0 in enumerate((0.0, 0.8)):
        cue(R, g, t0, 'cast', 2.00, 0.22, 0, stop=t0 + 0.15, what=f'wand bolt {k + 1} at him: charge')
        cue(R, g, t0 + 0.15, 'blunt_swing', 1.85, 0.55, 0, what='release')
        cue(R, g, t0 + 0.19, 'blunt_hit', 1.25, 0.75, 80, what='on him')
    cue(R, g, 2.00, 'cast', 2.00, 0.28, 0, stop=2.15, what='Mend: the charge')
    cue(R, g, 2.15, 'boon_land', 1.45, 0.50, 0, what='Mend: the release')
    cue(R, g, 2.20, 'heal_rise', 1.00, 0.85, 80, what='the bloom on him (50 ms of flight)')
    cue(R, g, 3.00, 'heal_rise', 1.30, 0.28, 80, what='a Regen pulse: +5 (the zone\'s whole second: 0 to 1 s after the landing)')
    cue(R, g, 4.00, 'heal_rise', 1.30, 0.28, 80, what='a Regen pulse: +3, whole again; no more pulses')
    # 3. Briar Patch under the dummies; she stands on its rim (140 u from the middle dummy): in it
    next_group(1.0)
    g = 'Briar Patch under the dummies (the mock keeps pulses 1 to 3 and the end)'
    cue(R, g, 0.00, 'grass_charge', 1.13, 0.55, 0, stop=0.30, what='the charge (6 ticks)')
    cue(R, g, 0.30, 'thorn_burst', 1.00, 0.95, 140, what='the strike at the aim, with its first pulse')
    for k in range(3):
        t0 = 0.30 + k
        if k > 0:   # the strike is the first pulse: no pulse line on the release tick (3.5)
            cue(R, g, t0, 'grass_hit', 0.80, 0.30, 140, what=f'pulse {k + 1}: the crackle at the field')
        for j, d in enumerate((140, 180, 180)):   # vary 0.06: the game spreads the three by whose and how many
            cue(R, g, t0, 'grass_hit', round(1.15 * (1 + 0.06 * (j - 1)), 3), 0.50, d, what='a dummy pricked (the nearest three)')
        cue(R, g, t0, 'hurt', 1.00, 0.45, 0, what='her own hurt from a pulse (proposed 0.45: harm over time, 3.5)')
        cue(R, g, t0 + 0.35, 'heal_rise', 1.30, 0.28, 0, what='her own Regen pulse: +1 (the zone\'s second, 7 ticks later)')
    cue(R, g, 3.60, 'grass_wither', 1.00, 0.50, 140, what='[in the reel: 10.30 s] the end: the thorns wither')
    # 4. Healing Spring under Mirko (80 u; she is in it too), Mirko 8 down again
    next_group(1.0)
    g = 'Healing Spring under Mirko (the mock keeps pulses 1 to 3 and the end)'
    cue(R, g, 0.00, 'cast', 1.00, 0.32, 0, stop=0.30, what='the charge (6 ticks)')
    cue(R, g, 0.30, 'heal_rise', 0.75, 0.95, 80, what='the strike: the spring wells up')
    cue(R, g, 0.30, 'spring_bubble', 0.90, 0.55, 80, what='its layer')
    for k in range(1, 3):   # the strike is the first pulse
        cue(R, g, 0.30 + k, 'spring_bubble', 1.00, 0.30, 80, what=f'pulse {k + 1}')
    cue(R, g, 1.00, 'heal_rise', 1.30, 0.28, 80, what='Mirko: +4')
    cue(R, g, 2.00, 'heal_rise', 1.30, 0.28, 80, what='Mirko: +4, whole')
    cue(R, g, 3.60, 'boon_end', 0.90, 0.45, 80, what='[in the reel: 10.30 s] the end')
    # 5. Thorn Flick at the middle dummy (the wand taken off)
    next_group(1.0)
    g = 'Thorn Flick at the dummy'
    cue(R, g, 0.00, 'grass_charge', 3.40, 0.30, 0, stop=0.10, what='the charge (2 ticks)')
    cue(R, g, 0.10, 'grass_hit', 1.70, 0.40, 0, what='the release: a snap at the palm')
    cue(R, g, 0.18, 'grass_hit', 1.00, 0.80, 140, what='the thorn on the dummy (78 ms)')
    # the guard: at the Sparring Master
    G = 'reel-guard (Classic, the Sparring Master, 20 Hz)'
    next_group(1.0)
    g = 'Block held against the master; a Mend cut by his blow'
    cue(G, g, 0.00, 'page_flutter', 1.00, 0.30, 0, what='the book raised (open)')
    for k, t0 in enumerate((0.70, 3.20)):
        cue(G, g, t0 - 0.70, 'swing', 1.00, 1.00, 48, what=f'his Drill {k + 1}: its swing (today\'s, at his strike in the reel)')
        cue(G, g, t0, 'book_block', 0.90, 0.85, 0, what='blocked on the book (blunt) [the beat comes with the new cues]')
    cue(G, g, 4.20, 'cast', 2.00, 0.28, 0, stop=4.40, what='Mend pressed in his wind-up: the charge')
    cue(G, g, 4.40, 'boon_end', 1.60, 0.30, 0, what='the cut: his blow lands inside her cast (on_damage)')
    cue(G, g, 4.40, 'hurt', 1.00, 1.00, 0, what='her hurt (today\'s)')
    # Purify in Action, in the arena (64 Hz), on Chill
    A = 'reel-action (Action, the arena, 64 Hz)'
    next_group(1.0)
    g = 'Purify on Chill'
    cue(A, g, 0.00, 'cast', 1.48, 0.28, 0, stop=0.203, what='the charge at the book (13 ticks)')
    cue(A, g, 0.203, 'cleanse_lift', 0.80, 0.85, 0, what='the release: the wash')
    cue(A, g, 0.203, 'heal_rise', 0.80, 0.50, 0, what='its layer')
    cue(A, g, 0.203, 'cleanse_lift', 1.00, 0.70, 0, what='Chill lifted off her (status/cleanse mark)')
    cue(A, g, 0.90, 'heal_rise', 1.30, 0.28, 0, what='her Regen pulse: +2 (Ice Shard had hurt her)')
    # First Person
    F = 'reel-fps (First Person, the practice ground, 20 Hz)'
    next_group(1.0)
    g = 'First Person: the Wand, Mend at a foe, the knife'
    cue(F, g, 0.00, 'cast', 2.00, 0.22, 0, stop=0.15, what='Wand: charge')
    cue(F, g, 0.15, 'blunt_swing', 1.85, 0.55, 0, what='release')
    cue(F, g, 0.22, 'blunt_hit', 1.25, 0.75, 140, what='on the dummy')
    cue(F, g, 1.00, 'cast', 2.00, 0.28, 0, stop=1.15, what='Mend: charge')
    cue(F, g, 1.15, 'boon_land', 1.45, 0.50, 0, what='release')
    cue(F, g, 1.24, 'heal_rise', 1.00, 0.85, 140, what='the bloom on the dummy (Mend heals what it hits)')
    cue(F, g, 2.00, 'slash_swing', 1.40, 0.40, 0, what='the knife: its swing (SOLDIER-KIT.md 1.12), a miss at 140 u')


def toml_val(v):
    if v is None:
        return None
    if isinstance(v, str):
        return '"' + v.replace('"', '\\"') + '"'
    return repr(v)


def write_toml():
    lines = ['# What the Elder kit\'s sound files must contain, run by run, in order (ELDER-KIT.md 5.4), written by mock.py.',
             '#   run     which reel script\'s dump (reel.conf); group: the beats of one ability',
             '#   at      seconds in the mock (audio/A8/kit-mock.wav: the reel\'s gaps shortened, the fields\' pulses cut to three)',
             '#   after   seconds after the group\'s key press in the real reel at its zone\'s rate, quantised to a frame in a dump',
             '#   patch, pitch, gain: the set\'s (sounds.toml); dist: units from the listener (her body), gain x 1/(1 + d/256);',
             '#   stop: seconds in the mock when the voice is stopped (an 8 ms fade)', '']
    for c in CUES:
        lines.append('[[cue]]')
        for k in ('run', 'group', 'at', 'after', 'patch', 'pitch', 'gain', 'dist', 'stop', 'what'):
            v = toml_val(c[k])
            if v is not None:
                lines.append(f'{k} = {v}')
        lines.append('')
    open(os.path.join(HERE, 'kit_wav.toml'), 'w').write('\n'.join(lines))


def render():
    end = max(c['at'] for c in CUES) + 1.5
    out = [0.0] * int(end * RATE)
    bank = {}
    for c in CUES:
        x = bank.setdefault(c['patch'], read(c['patch']))
        g = c['gain'] / (1 + c['dist'] / 256)
        start = int(round(c['at'] * RATE))
        n = int(len(x) / c['pitch'])
        stop = None if c['stop'] is None else int(round(c['stop'] * RATE)) - start
        fade = int(0.008 * RATE)
        for i in range(n):
            if start + i >= len(out):
                break
            pos = i * c['pitch']
            j = int(pos)
            if j + 1 >= len(x):
                break
            v = x[j] + (x[j + 1] - x[j]) * (pos - j)
            if stop is not None and i >= stop:
                k = i - stop
                if k >= fade:
                    break
                v *= 1 - k / fade
            out[start + i] += g * v
    clipped = [v if abs(v) <= 0.7 else math.copysign(0.7 + 0.3 * math.tanh((abs(v) - 0.7) / 0.3), v) for v in out]
    path = os.path.join(AUDIO, 'A8', 'kit-mock.wav')
    body = b''.join(struct.pack('<h', max(-32767, min(32767, int(round(v * 32767))))) for v in clipped)
    fmt = struct.pack('<HHIIHH', 1, 1, RATE, RATE * 2, 2, 16)
    open(path, 'wb').write(b'RIFF' + struct.pack('<I', 36 + len(body)) + b'WAVEfmt ' + struct.pack('<I', 16) + fmt +
                           b'data' + struct.pack('<I', len(body)) + body)
    print(f'{path}: {len(clipped) / RATE:.1f} s, {len(CUES)} cues')
    groups = []
    for c in CUES:
        if not groups or groups[-1][0] != c['group']:
            groups.append([c['group'], c['at'], c['at']])
        groups[-1][2] = max(groups[-1][2], c['at'])
    w = int(0.05 * RATE)
    for name, a, b in groups:
        s0, s1 = int(a * RATE), min(int((b + 0.5) * RATE), len(clipped))
        seg = clipped[s0:s1]
        best = max(math.sqrt(sum(v * v for v in seg[i:i + w]) / w) for i in range(0, max(1, len(seg) - w), w // 2))
        pk = max(abs(v) for v in seg)
        print(f'  {name:75s} {a:6.2f} to {b:6.2f} s  loudest 50 ms {20 * math.log10(best):6.1f} dB, peak {pk:.2f}'
              + ('  (past 0.7: the soft clip)' if max(abs(v) for v in out[s0:s1]) > 0.7 else ''))


build()
write_toml()
render()
