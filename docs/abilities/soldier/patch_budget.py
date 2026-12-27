"""The sound memory with his kit's patches (A6, 2026-12-24): today's twenty sized from synth.rs itself
(her kit's patch_budget2.py's reading, reused), the land's air in place of today's three loops (C3:
951,896 bytes as floats, the architect's answer), her nine (../sorceress/patches.toml) and his eight
(patches.toml); each counted natively in 16 bits (two bytes a sample: the architect's answer to C3)
and in a browser as floats (four), against the cap of 2 MiB (budgets.toml [sound] max_patch_bytes),
which holds natively. Read-only on the repository.

    python3 -I patch_budget.py SYNTH_RS ../sorceress/patches.toml patches.toml > patch_budget.txt
"""
import os
import re
import sys
import tomllib

RATE = 22050
CAP = 2 * 1024 * 1024
AIR_FLOATS = 951896     # C3's thirteen patches, as floats; 475,948 in 16 bits


def rnd(x):
    return int(x + 0.5)


def today(path):
    src = open(path).read()
    block = src[src.index('pub static PATCHES'):src.index('/// A small, fast, seedable noise.')]
    starts = [(m.start(), m.group(1), m.group(2)) for m in re.finditer(r'\b(one|looped)\(\s*"([a-z_]+)"', block)]
    out = []
    for i, (pos, kind, name) in enumerate(starts):
        end = starts[i + 1][0] if i + 1 < len(starts) else len(block)
        body = block[pos:end]
        parts = body.count('Part::new(')
        envs = [tuple(float(v) for v in m) for m in re.findall(r'\.env\(\s*([\d.]+),\s*([\d.]+),\s*([\d.]+)\s*\)', body)]
        if kind == 'looped':
            samples = rnd(4.0 * RATE)
            samples -= samples // 10
        else:
            lengths = [sum(e) for e in envs] + [102.0] * (parts - len(envs))
            samples = rnd(max(lengths) / 1000 * RATE)
        out.append((name, kind, samples))
    return out


def new(path):
    out = []
    for p in tomllib.load(open(path, 'rb'))['patch']:
        ms = max(q.get('start', 0.0) + q['attack'] + q.get('hold', 0.0) + q['decay'] for q in p['parts'])
        out.append((p['name'], 'new', rnd(ms / 1000 * RATE), ms))
    return out


def main():
    t = today(sys.argv[1])
    hers = new(sys.argv[2])
    mine = new(sys.argv[3])
    one = [r for r in t if r[1] == 'one']
    loops = [r for r in t if r[1] == 'looped']
    s_one = sum(r[2] for r in one)
    s_loop = sum(r[2] for r in loops)
    print(f'Today ({len(t)} patches from synth.rs): {len(one)} one-shots {s_one:,} samples ({s_one * 4:,} B as floats), '
          f'{len(loops)} loops {s_loop:,} samples ({s_loop * 4:,} B); all {4 * (s_one + s_loop):,} B as floats (SOUND.md 2: 1,228,060)')
    print(f'The land\'s air (C3) in place of the three loops: {AIR_FLOATS:,} B as floats, {AIR_FLOATS // 2:,} in 16 bits\n')
    s_her = sum(r[2] for r in hers)
    print(f'Her kit\'s nine: {s_her:,} samples, {2 * s_her:,} B in 16 bits, {4 * s_her:,} as floats')
    print(f'His kit\'s eight:')
    for name, _, n, ms in mine:
        print(f'  {name:12s} {ms:6.1f} ms {n:6d} samples {2 * n:7,d} B (16 bits) {4 * n:7,d} B (floats)')
    s_me = sum(r[2] for r in mine)
    print(f'  all: {s_me:,} samples, {2 * s_me:,} B in 16 bits, {4 * s_me:,} as floats; every one under 600 ms: '
          f'{all(r[3] <= 600 for r in mine)}\n')
    rows = [
        ('today\'s seventeen one-shots', 2 * s_one, 4 * s_one),
        ('the land\'s air (C3), for today\'s three loops', AIR_FLOATS // 2, AIR_FLOATS),
        ('the Sorceress\'s nine', 2 * s_her, 4 * s_her),
        ('the Soldier\'s eight', 2 * s_me, 4 * s_me),
    ]
    run16 = runf = 0
    print(f'{"":52s} {"16 bits":>12s} {"running":>12s} {"floats":>12s} {"running":>12s}')
    for what, b16, bf in rows:
        run16 += b16
        runf += bf
        print(f'  {what:50s} {b16:12,d} {run16:12,d} {bf:12,d} {runf:12,d}')
    print(f'\n  natively (16 bits) {run16:,} of {CAP:,} ({run16 / CAP * 100:.1f} %); {CAP - run16:,} left for the six bodies after him '
          f'and all else ({(CAP - run16) / 2 / RATE:.1f} s of one-shot sound)')
    print(f'  in a browser (floats) {runf:,} ({runf / CAP * 100:.1f} % of the same 2 MiB; the browser keeps its own audio memory)')
    print(f'  his share of what was left after her kit: {2 * s_me / (CAP - run16 + 2 * s_me) * 100:.1f} % (16 bits)')


if __name__ == '__main__':
    main()
