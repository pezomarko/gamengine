"""A7 (2026-12-24): one arm of a clip row keyed through the whole clip on his body (a7_arms.py), and
the keys written out as a row writes them. Read-only on the repository: the row is read from the
worktree's anims.toml (or a TOML file given), the keys go to a JSON file.

    python3 -I a7_pass.py ROOT WORK KEY SIDE OUT.json [--ref carry|library] [--step S] [--ends idle_blade|idle|none]
                                                  [--rows FILE.toml] [--no-sword] [--no-shield] [--rounds N]

SIDE l keys the shield arm (upper_arm_l, forearm_l, hand_l), r the sword arm. `--ref carry`
starts every key from the library's own shield guard (Idle_Shield_Loop's left arm, the clip
`shield_up`'s first frame), `library` from the clip's own arm at that time. `--ends` puts that
clip's own arm (its first frame) on the clip's first and last frame, so that the fades in and
out of it move nothing.
"""
import json
import math
import os
import sys
import time
import tomllib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a7_arms  # noqa: E402
import a7_clash  # noqa: E402
import a7_fk  # noqa: E402
import a7_rows  # noqa: E402

F = a7_fk.F

B = a7_fk.B


def arg(name, default=None):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def strip(row, bones):
    """The row without keys of these bones (a key left with nothing but `at` is dropped)."""
    out = dict(row)
    keys = []
    for k in row.get('pose') or []:
        k2 = {n: v for n, v in k.items() if n not in bones}
        if len(k2) > 1:
            keys.append(k2)
    if keys:
        out['pose'] = keys
    else:
        out.pop('pose', None)
    return out


def with_keys(row, keys):
    """The row with these keys merged (keys: {time: {bone: text}})."""
    out = dict(row)
    pose = {round(k['at'], 4): dict(k) for k in row.get('pose') or []}
    for t, bones in keys.items():
        t = round(t, 4)
        pose.setdefault(t, {'at': t}).update(bones)
    out['pose'] = [pose[t] for t in sorted(pose)]
    return out


SOLVED = 'cache/art-work/A7/solved'


def merged(row, work, key, sides):
    """The row with the solved keys of other arms merged (SOLVED/<key>-<side>.json)."""
    for side in sides:
        path = os.path.join(arg('--solved', SOLVED), f'{key}-{side}.json')
        if os.path.isfile(path):
            got = json.load(open(path))
            row = with_keys(strip(row, set(a7_arms.ARM[side])), {float(t): v for t, v in got['keys'].items()})
    return row


def tip_of(body, rot, off):
    p = body.points(list(rot) + [(0.0, 0.0, 0.0, 1.0)] * 3, tuple(x * body.hips_z for x in off))
    return p['TIP'], p['SHIELD']


def dense(root, work, key, side, out):
    """A key at every frame of the arm: the library's own, but where the prop meets him or the
    other prop, solved and eased into its neighbours; then the keys the eased path does not
    need (the prop's tip within 0.5 u at every frame) left out."""
    rows_file = arg('--rows', os.path.join(root, 'assets/content/anims.toml'))
    table = {c['key']: c for c in tomllib.load(open(rows_file, 'rb'))['clip']}
    body = a7_fk.Soldier(root)
    rows = a7_rows.Rows(root, work)
    bones = a7_arms.ARM[side]
    other = 'l' if side == 'r' else 'r'
    row = merged(strip(table[key], set(bones)), work, key, [other])
    s = a7_arms.Solver(body, rows, row, side, sword='--no-sword' not in sys.argv, shield='--no-shield' not in sys.argv)
    n = len(s.base)
    fps = 30
    lib = {f: [s.base[f][0][B[b]] for b in bones] for f in range(n)}
    keys = dict(lib)
    check = a7_clash.Clash(body)
    spread = int(arg('--spread', '2'))
    fixed = {}
    for rnd in range(int(arg('--rounds', '3')) + 1):
        texts = {f / fps: {b: a7_rows.text_of(q, 1) for b, q in zip(bones, arm)} for f, arm in keys.items()}
        frames = rows.frames(with_keys(row, texts))
        bad = []
        for f in range(n):
            rot, off = frames[f]
            r = check.frame(list(rot) + [(0.0, 0.0, 0.0, 1.0)] * 3, tuple(x * body.hips_z for x in off), s.sword, s.shield)
            summ = a7_clash.summary(r)
            if summ:
                bad.append((f, summ))
        print(f'round {rnd}: {len(bad)} frames meet him or the other prop', flush=True)
        for f, summ in bad:
            print(f'   {f / fps:4.2f}: {summ}')
        if not bad or rnd == int(arg('--rounds', '3')):
            break
        for f, _ in bad:
            arm, c = s.search(f, keys[f], lib[f], steps=(16.0, 8.0, 4.0, 2.0, 1.0))
            fixed[f] = arm
        # Ease each fix into its neighbours: the turn from the library's arm, carried over
        # `spread` frames either side, falling off linearly; where two fixes overlap, the larger.
        deltas = {}
        for f, arm in fixed.items():
            d = [a7_arms.qmul(a7_arms.qconj(l), a) for l, a in zip(lib[f], arm)]
            for g in range(max(0, f - spread), min(n, f + spread + 1)):
                w = 1.0 - abs(g - f) / (spread + 1)
                part = [F.qnorm(tuple(c * w + (1 - w) * i for c, i in zip(q, (0.0, 0.0, 0.0, 1.0)))) for q in d]
                size = sum(a7_rows.qangle(q, (0.0, 0.0, 0.0, 1.0)) for q in part)
                if g not in deltas or size > deltas[g][0]:
                    deltas[g] = (size, part)
        keys = dict(lib)
        for g, (_, part) in deltas.items():
            keys[g] = [F.qnorm(a7_arms.qmul(l, q)) for l, q in zip(lib[g], part)]
        for f, arm in fixed.items():
            keys[f] = arm
    # Leave out the keys the eased path does not need.
    tol = float(arg('--tol', '0.5'))
    full_texts = {f: {b: a7_rows.text_of(q, 1) for b, q in zip(bones, arm)} for f, arm in keys.items()}
    want = [tip_of(body, *fr) for fr in rows.frames(with_keys(row, {f / fps: t for f, t in full_texts.items()}))]
    kept = sorted(keys)
    changed = True
    while changed:
        changed = False
        for f in list(kept[1:-1]):
            trial = [k for k in kept if k != f]
            got = rows.frames(with_keys(row, {k / fps: full_texts[k] for k in trial}))
            lo, hi = trial[trial.index(next(k for k in trial if k > f)) - 1], next(k for k in trial if k > f)
            ok = all(math.dist(tip_of(body, *got[g])[0], want[g][0]) <= tol and
                     math.dist(tip_of(body, *got[g])[1], want[g][1]) <= tol for g in range(lo, hi + 1))
            if ok:
                kept = trial
                changed = True
    # The keys left out must not bring a contact back: where one does, its neighbours return.
    for _ in range(4):
        got = rows.frames(with_keys(row, {k / fps: full_texts[k] for k in kept}))
        back = []
        for f in range(n):
            rot, off = got[f]
            r = check.frame(list(rot) + [(0.0, 0.0, 0.0, 1.0)] * 3, tuple(x * body.hips_z for x in off), s.sword, s.shield)
            if a7_clash.summary(r):
                back.append(f)
        if not back:
            break
        print('keys returned near', [round(f / fps, 2) for f in back])
        kept = sorted(set(kept) | {g for f in back for g in range(max(0, f - 3), min(n, f + 4))})
    texts = {round(f / fps, 4): full_texts[f] for f in kept}
    json.dump({'clip': key, 'side': side, 'ref': 'library, dense', 'fixed': sorted(fixed),
               'keys': {f'{t:.4f}': v for t, v in texts.items()}}, open(out, 'w'), indent=1)
    print('wrote', out, len(texts), 'keys of', n, 'frames; fixed frames', [round(f / fps, 2) for f in sorted(fixed)])


def main():
    root, work, key, side, out = sys.argv[1:6]
    if '--dense' in sys.argv:
        return dense(root, work, key, side, out)
    ref_kind = arg('--ref', 'carry' if side == 'l' else 'library')
    step = float(arg('--step', '0.1'))
    ends = arg('--ends', 'idle_blade')
    rounds = int(arg('--rounds', '3'))
    rows_file = arg('--rows', os.path.join(root, 'assets/content/anims.toml'))
    table = {c['key']: c for c in tomllib.load(open(rows_file, 'rb'))['clip']}
    body = a7_fk.Soldier(root)
    rows = a7_rows.Rows(root, work)
    bones = a7_arms.ARM[side]
    row = strip(table[key], set(bones))
    s = a7_arms.Solver(body, rows, row, side, sword='--no-sword' not in sys.argv, shield='--no-shield' not in sys.argv)
    n = len(s.base)
    fps = 30
    # The reference arm at each frame.
    if ref_kind == 'carry':
        g = body.clip('shield_up').frames[0][0]
        carry = [g[B[b]] for b in bones]
        ref = {f: carry for f in range(n)}
    else:
        ref = {f: [s.base[f][0][B[b]] for b in bones] for f in range(n)}
    fixed_ends = {}
    for which, f in (('--start', 0), ('--end', n - 1)):
        name = arg(which, ends)
        if name != 'none':
            g = body.clip(name).frames[0][0]
            fixed_ends[f] = [g[B[b]] for b in bones]
    stepf = max(1, int(round(step * fps)))
    times = sorted(set(list(range(0, n, stepf)) + [n - 1]))
    keys = {}
    t0 = time.time()
    for f in times:
        if f in fixed_ends:
            keys[f] = fixed_ends[f]
            continue
        arm, c = s.search(f, ref[f], ref[f])
        total, parts = s.cost(f, arm, ref[f], parts=True)
        keys[f] = arm
        print(f'key {f / fps:4.2f}: cost {total:8.2f} ' + ' '.join(f'{k} {v:.1f}' for k, v in parts.items() if v > 0.05),
              f'({time.time() - t0:.0f} s)', flush=True)
    check = a7_clash.Clash(body)
    for rnd in range(rounds + 1):
        texts = {f / fps: {b: a7_rows.text_of(q, 1) for b, q in zip(bones, arm)} for f, arm in keys.items()}
        frames = rows.frames(with_keys(row, texts))
        bad = []
        for f in range(n):
            rot, off = frames[f]
            r = check.frame(list(rot) + [(0.0, 0.0, 0.0, 1.0)] * 3, tuple(x * body.hips_z for x in off), s.sword, s.shield)
            summ = a7_clash.summary(r)
            if summ:
                bad.append((f, summ))
        print(f'round {rnd}: {len(bad)} frames meet him or the other prop', flush=True)
        for f, summ in bad:
            print(f'   {f / fps:4.2f}: {summ}')
        if not bad or rnd == rounds:
            break
        for f, _ in bad:
            if f in keys:
                # A key that is not clear: search again with a stronger push from its own pose.
                arm, c = s.search(f, keys[f], ref[f], steps=(16.0, 8.0, 4.0, 2.0, 1.0))
            else:
                start = [frames[f][0][B[b]] for b in bones]
                arm, c = s.search(f, start, ref[f], steps=(16.0, 8.0, 4.0, 2.0, 1.0))
            keys[f] = arm
    texts = {round(f / fps, 4): {b: a7_rows.text_of(q, 1) for b, q in zip(bones, arm)} for f, arm in sorted(keys.items())}
    json.dump({'clip': key, 'side': side, 'ref': ref_kind, 'keys': {f'{t:.4f}': v for t, v in texts.items()}},
              open(out, 'w'), indent=1)
    print('wrote', out, len(texts), 'keys')


if __name__ == '__main__':
    main()
