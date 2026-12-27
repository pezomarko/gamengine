"""Render the Soldier kit's new patches with the port of the game's synthesiser, count their bytes,
measure them, and render the kit's mock sound file (A6, team Abilities, designer seat, 2026-12-24).
Sound is judged from files: this writes WAVs and numbers and plays nothing.

    python3 -I synth_check.py patches.toml ../sorceress/patches.toml gamengine-teams/audio/A6 > synth_check.txt
    python3 -I synth_check.py patches.toml ../sorceress/patches.toml gamengine-teams/audio/A6 kit_wav.toml > mock_levels.txt

The port is the Sorceress kit's (../sorceress/synth_check.py, A4: it follows crates/gm-client/src/
sound/synth.rs at 01c8fb99 line by line, with a part's `start`), copied here unchanged between
`RATE` and `main`. Python's sin/exp/pow are not gm_model::det's, so the samples differ from the
game's in their last bits; the sound is the same. A pitch is played as the mixer plays it: a step
through the rendered samples with linear interpolation (mixer.rs), so a pitch below 1 is longer.
"""
import math, struct, sys, os, tomllib, cmath

RATE = 22050
TAU = 2 * math.pi

class XorShift:
    def __init__(self, s): self.s = s & 0xffffffff
    def next(self):
        x = self.s
        x ^= (x << 13) & 0xffffffff
        x ^= x >> 17
        x ^= (x << 5) & 0xffffffff
        self.s = x
        return (x / 0xffffffff) * 2.0 - 1.0

def seed(name, part):
    h = 0x811c9dc5
    for b in list(name.encode()) + [part & 0xff]:
        h ^= b
        h = (h * 0x01000193) & 0xffffffff
    return h | 1

def saw_table(lowest):
    harm = max(1, min(400, int(6000.0 / max(lowest, 20.0))))
    t = []
    for i in range(2048):
        ph = i / 2048
        s = 0.0
        for n in range(1, harm + 1):
            s += (-1.0 if n % 2 == 0 else 1.0) * math.sin(TAU * ph * n) / n
        t.append(s * (2 / math.pi))
    return t

def part_ms(p):
    return p.get('start', 0.0) + p['attack'] + p.get('hold', 0.0) + p['decay']

def rnd(x):
    # Rust's f32::round: half away from zero (Python's round() goes to even).
    return int(math.floor(x + 0.5)) if x >= 0 else -int(math.floor(-x + 0.5))

def render(patch):
    secs = max(part_ms(p) for p in patch['parts']) / 1000.0
    n = rnd(secs * RATE)
    out = [0.0] * n
    for i, p in enumerate(patch['parts']):
        render_part(patch['name'], p, seed(patch['name'], i), out)
    peak = max(abs(v) for v in out) or 1.0
    k = 0.8 * patch['level'] / peak
    return [v * k for v in out]

def render_part(name, p, sd, out):
    start = rnd(p.get('start', 0.0) / 1000.0 * RATE)
    total = rnd((p['attack'] + p.get('hold', 0.0) + p['decay']) / 1000.0 * RATE)
    total = min(total, len(out) - start)
    if total <= 0:
        return
    src = p['source']
    freq = float(p.get('freq', 0.0))
    noise = XorShift(sd)
    table = saw_table(min(freq, p.get('sweep_to', freq))) if src == 'saw' else None
    phase = 0.0
    low = band = 0.0
    attack = max(p['attack'] / 1000.0 * RATE, 1.0)
    hold = p.get('hold', 0.0) / 1000.0 * RATE
    decay = max(p['decay'] / 1000.0 * RATE, 1.0)
    fall = math.exp(-6.9078 / decay)
    level = 1.0
    sweep = (p['sweep_to'] / freq) ** (1.0 / total) if 'sweep_to' in p and freq > 0 else 1.0
    filt = p.get('filter')
    if filt:
        mode, f0, f1, q = filt
        csweep = (f1 / f0) ** (1.0 / total)
        cutoff = float(f0)
    vib = p.get('vibrato')
    gain = p.get('gain', 1.0)
    for i in range(total):
        f = freq
        if vib:
            f *= 1.0 + vib[1] * math.sin(i / RATE * vib[0] * TAU)
        if src == 'noise':
            v = noise.next()
        elif src == 'sine':
            v = math.sin(phase * TAU)
        elif src == 'triangle':
            v = 1.0 - 4.0 * abs(phase - 0.5)
        else:
            x = phase * 2048
            j = int(x) % 2048
            fr = x - math.floor(x)
            v = table[j] * (1 - fr) + table[(j + 1) % 2048] * fr
        phase += f / RATE
        if phase >= 1.0:
            phase -= 1.0
        freq *= sweep
        if i < attack:
            env = i / attack
        elif i < attack + hold:
            env = 1.0
        else:
            level *= fall
            env = level
        s = v * env * gain
        if filt:
            fc = min(max(cutoff, 20.0), RATE / 6.0)
            fk = 2.0 * math.sin(math.pi * fc / RATE)
            low += fk * band
            high = s - low - q * band
            band += fk * high
            s = {'low': low, 'band': band, 'high': high}[mode]
            cutoff *= csweep
        out[start + i] += s

def fft(a):
    n = len(a)
    a = list(a)
    j = 0
    for i in range(1, n):
        bit = n >> 1
        while j & bit:
            j ^= bit
            bit >>= 1
        j ^= bit
        if i < j:
            a[i], a[j] = a[j], a[i]
    size = 2
    while size <= n:
        w = cmath.exp(-2j * math.pi / size)
        for s in range(0, n, size):
            wk = 1
            for k in range(size // 2):
                u = a[s + k]; t = wk * a[s + k + size // 2]
                a[s + k] = u + t; a[s + k + size // 2] = u - t
                wk *= w
        size *= 2
    return a

def bands(x):
    n = 1
    while n < len(x):
        n *= 2
    spec = fft([complex(v, 0) for v in x] + [0j] * (n - len(x)))
    edges = [(0, 250), (250, 1000), (1000, 3000), (3000, RATE / 2), (150, RATE / 2)]
    e = [0.0] * 5
    num = den = 0.0
    for k in range(1, n // 2):
        f = k * RATE / n
        p = abs(spec[k]) ** 2
        num += f * p; den += p
        for b, (lo, hi) in enumerate(edges):
            if lo <= f < hi:
                e[b] += p
    tot = sum(e[:4]) or 1.0
    return [v / tot for v in e], (num / den if den else 0.0)

def envelope(x, ms=10):
    w = int(RATE * ms / 1000)
    return [math.sqrt(sum(v * v for v in x[i:i + w]) / max(1, len(x[i:i + w]))) for i in range(0, len(x), w)]

def wav(path, x):
    pcm = b''.join(struct.pack('<h', max(-32767, min(32767, int(round(v * 32767))))) for v in x)
    with open(path, 'wb') as f:
        f.write(b'RIFF' + struct.pack('<I', 36 + len(pcm)) + b'WAVEfmt ' + struct.pack('<IHHIIHH', 16, 1, 1, RATE, RATE * 2, 2, 16)
                + b'data' + struct.pack('<I', len(pcm)) + pcm)

# Today's patches the kit plays (synth.rs 206-414), in the same terms, for the mock below.
TODAY = [
    {'name': 'cast', 'level': 0.5, 'parts': [{'source': 'sine', 'freq': 330, 'sweep_to': 1320, 'vibrato': [9, 0.03], 'attack': 30, 'hold': 100, 'decay': 170}]},
    {'name': 'dash', 'level': 0.5, 'parts': [{'source': 'noise', 'attack': 20, 'hold': 60, 'decay': 170, 'filter': ['band', 500, 2500, 0.5]}]},
    {'name': 'burst', 'level': 1.0, 'parts': [{'source': 'sine', 'freq': 60, 'attack': 5, 'hold': 60, 'decay': 330},
                                               {'source': 'noise', 'attack': 5, 'hold': 40, 'decay': 200, 'gain': 0.5, 'filter': ['low', 300, 150, 0.9]}]},
    {'name': 'parry', 'level': 0.7, 'parts': [{'source': 'sine', 'freq': 1320, 'attack': 0.5, 'hold': 2, 'decay': 180, 'gain': 0.5},
                                               {'source': 'sine', 'freq': 1980, 'attack': 0.5, 'hold': 2, 'decay': 140, 'gain': 0.35},
                                               {'source': 'sine', 'freq': 3564, 'attack': 0.5, 'hold': 1, 'decay': 90, 'gain': 0.25},
                                               {'source': 'sine', 'freq': 5412, 'attack': 0.5, 'hold': 1, 'decay': 50, 'gain': 0.15},
                                               {'source': 'noise', 'attack': 0.5, 'hold': 2, 'decay': 15, 'gain': 0.6, 'filter': ['high', 3000, 3000, 1.0]}]},
    # Added by the second agent (2026-12-24) for the revised kit_wav.toml: synth.rs 244-266, 345-352.
    {'name': 'swing', 'level': 0.5, 'parts': [{'source': 'noise', 'attack': 10, 'hold': 30, 'decay': 120, 'filter': ['band', 800, 3000, 0.4]}]},
    {'name': 'hit', 'level': 0.8, 'parts': [{'source': 'sine', 'freq': 110, 'sweep_to': 70, 'attack': 1, 'hold': 10, 'decay': 100},
                                             {'source': 'noise', 'attack': 1, 'hold': 6, 'decay': 50, 'gain': 0.7, 'filter': ['low', 2500, 800, 0.9]}]},
    {'name': 'hurt', 'level': 0.7, 'parts': [{'source': 'saw', 'freq': 110, 'vibrato': [14, 0.06], 'attack': 5, 'hold': 25, 'decay': 120, 'filter': ['low', 1500, 800, 0.8]}]},
]


SIXTEEN = lambda x: [max(-32767, min(32767, int(round(v * 32767)))) / 32767 for v in x]


def pitched(x, p):
    out = []
    pos = 0.0
    n = len(x)
    while pos < n - 1:
        i = int(pos)
        f = pos - i
        out.append(x[i] * (1 - f) + x[i + 1] * f)
        pos += p
    return out


def db(v):
    return 20 * math.log10(max(v, 1e-9))


def describe(name, x, extra=''):
    b, cen = bands(x)
    env = envelope(x, 10)
    loud = max(range(len(env)), key=lambda i: env[i]) * 10
    rms = math.sqrt(sum(v * v for v in x) / max(1, len(x)))
    print(f'  {name:28s} {len(x) / RATE * 1000:6.0f} ms  loudest at {loud:4d} ms  <250 {b[0]:.2f}  250-1k {b[1]:.2f}  1-3k {b[2]:.2f}  >3k {b[3]:.2f}  centroid {cen:6.0f} Hz  rms {db(rms):6.1f} dB{extra}')


def main():
    mine = tomllib.load(open(sys.argv[1], 'rb'))['patch']
    hers = {p['name']: p for p in tomllib.load(open(sys.argv[2], 'rb'))['patch']}
    outdir = sys.argv[3]
    os.makedirs(outdir, exist_ok=True)
    today = {p['name']: p for p in TODAY}
    extra_today = [
        {'name': 'land', 'level': 0.6, 'parts': [{'source': 'sine', 'freq': 140, 'sweep_to': 40, 'attack': 2, 'hold': 8, 'decay': 110},
                                                  {'source': 'noise', 'attack': 1, 'hold': 4, 'decay': 60, 'gain': 0.4, 'filter': ['low', 1800, 500, 1.0]}]},
        {'name': 'launch', 'level': 0.4, 'parts': [{'source': 'sine', 'freq': 600, 'sweep_to': 2400, 'attack': 2, 'hold': 18, 'decay': 80}]},
        {'name': 'click', 'level': 0.2, 'parts': [{'source': 'noise', 'attack': 0.5, 'hold': 2.5, 'decay': 12, 'filter': ['high', 2500, 2500, 0.8]}]},
        {'name': 'death', 'level': 1.0, 'parts': [{'source': 'saw', 'freq': 220, 'sweep_to': 55, 'attack': 10, 'hold': 90, 'decay': 500, 'filter': ['low', 1800, 400, 0.8]},
                                                   {'source': 'noise', 'attack': 10, 'hold': 100, 'decay': 300, 'gain': 0.3, 'filter': ['low', 800, 300, 1.0]}]},
        {'name': 'stagger', 'level': 1.0, 'parts': [{'source': 'sine', 'freq': 90, 'sweep_to': 50, 'attack': 1, 'hold': 20, 'decay': 160},
                                                     {'source': 'noise', 'attack': 1, 'hold': 10, 'decay': 90, 'gain': 0.8, 'filter': ['low', 3000, 600, 0.7]}]},
    ]
    for p in extra_today:
        today[p['name']] = p
    bank = {}
    for p in list(today.values()) + list(hers.values()) + mine:
        bank[p['name']] = render(p)
    if len(sys.argv) > 4:
        return mock(bank, sys.argv[4], outdir)
    print('The new patches (SOLDIER-KIT.md 3): rendered by the port, measured; energy by band (fractions), the spectral')
    print('centroid, and the bytes natively (16 bits) and in a browser (floats). WAVs in ' + outdir + '.\n')
    total16 = totalf = 0
    for p in mine:
        x = bank[p['name']]
        wav(os.path.join(outdir, p['name'] + '.wav'), x)
        n = len(x)
        total16 += 2 * n
        totalf += 4 * n
        q = SIXTEEN(x)
        err = math.sqrt(sum((a - b) ** 2 for a, b in zip(x, q)) / n)
        peak = max(abs(v) for v in x)
        describe(p['name'], x, f'  {n} samples: {2 * n} B (16 bits), {4 * n} B (floats); 16 bits {db(peak) - db(err):.0f} dB under its peak')
    print(f'\n  the eight: {total16 // 2} samples, {total16} bytes in 16 bits, {totalf} as floats\n')
    print('As his sound sets play them (a pitch is a step through the samples: lower is longer and darker):')
    uses = [('slash_swing', 1.00, 'the Sword'), ('slash_swing', 1.12, 'the Backcut'), ('slash_swing', 0.70, 'the Downcut'),
            ('slash_swing', 0.62, 'Mighty Strike'), ('slash_swing', 0.85, 'Break Armor'), ('slash_swing', 1.55, 'the Thrust'),
            ('slash_swing', 1.40, 'the knife'), ('slash_hit', 1.00, 'the Sword\'s bite'), ('slash_hit', 0.62, 'the Downcut\'s'),
            ('slash_hit', 0.55, 'Mighty Strike\'s'), ('pierce_hit', 1.00, 'the Thrust'), ('pierce_hit', 0.85, 'the musket ball'),
            ('blunt_swing', 0.85, 'the Shield Bash'), ('blunt_hit', 0.85, 'the bash\'s hit'), ('shield_wood', 1.10, 'a slash blocked'),
            ('shield_iron', 1.00, 'a slash blocked'), ('shield_wood', 0.85, 'a blunt blow blocked'), ('gunshot', 1.00, 'the musket'),
            ('gunshot', 1.60, 'the Carbine'), ('dash', 0.62, 'the Downcut\'s heave'), ('dash', 0.55, 'Mighty Strike\'s heave'),
            ('parry', 1.00, 'today\'s parry, beside the shield'), ('crack', 1.00, 'the armour broken'), ('ram', 1.00, 'a ramrod stroke')]
    for name, p, what in uses:
        describe(f'{name} at {p:.2f}', pitched(bank[name], p), f'  ({what})')


def mock(bank, cue_file, outdir):
    cues = tomllib.load(open(cue_file, 'rb'))['cue']
    end = max(c['at'] + len(bank[c['patch']]) / RATE / c.get('pitch', 1.0) for c in cues) + 0.5
    out = [0.0] * int(end * RATE)
    for c in cues:
        x = pitched(bank[c['patch']], c.get('pitch', 1.0))
        g = c.get('gain', 1.0) / (1 + c.get('dist', 0) / 256)
        s = int(c['at'] * RATE)
        stop = int(c['stop'] * RATE) if 'stop' in c else None
        for i, v in enumerate(x):
            j = s + i
            if j >= len(out):
                break
            k = 1.0
            if stop is not None and j >= stop:
                k = max(0.0, 1 - (j - stop) / (0.008 * RATE))
                if k == 0.0:
                    break
            out[j] += v * g * k
    # the mixer's soft clip past 0.7 (mixer.rs 297-307)
    def clip(v):
        a = abs(v)
        if a <= 0.7:
            return v
        return math.copysign(0.7 + 0.3 * math.tanh((a - 0.7) / 0.3), v)
    out = [clip(v) for v in out]
    wav(os.path.join(outdir, 'kit-mock.wav'), out)
    print(f'The mock of the kit\'s sound file ({len(out) / RATE:.1f} s) in {outdir}/kit-mock.wav, and each group\'s loudest 50 ms:')
    groups = {}
    for c in cues:
        groups.setdefault(c['group'], []).append(c)
    for gname, cs in groups.items():
        a = min(c['at'] for c in cs)
        b = max(c['at'] + len(bank[c['patch']]) / RATE / c.get('pitch', 1.0) for c in cs)
        seg = out[int(a * RATE):int(b * RATE)]
        w = int(0.05 * RATE)
        best = max((math.sqrt(sum(v * v for v in seg[i:i + w]) / w) for i in range(0, max(1, len(seg) - w), w // 2)), default=0)
        pk = max((abs(v) for v in seg), default=0.0)
        print(f'  {gname:40s} {a:6.2f} to {b:6.2f} s  loudest 50 ms {db(best):6.1f} dB, peak {pk:.2f}' + ('  (past 0.7: the soft clip)' if pk > 0.7 else ''))
        for c in cs:
            x = pitched(bank[c['patch']], c.get('pitch', 1.0))
            g = c.get('gain', 1.0) / (1 + c.get('dist', 0) / 256)
            s = int(c['at'] * RATE)
            seg2 = out[s:s + len(x)]
            peak50 = max((math.sqrt(sum(v * v for v in seg2[i:i + w]) / w) for i in range(0, max(1, len(seg2) - w), w // 2)), default=0)
            print(f'      {c["at"]:6.2f} {c["patch"]:12s} {c.get("pitch", 1.0):4.2f} x{g:4.2f}  {c["what"]}')


if __name__ == '__main__':
    main()
