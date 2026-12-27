"""A8 (2026-12-25): the Elder kit's patches (patches.toml) rendered to the game's own bits by AP7a's f32 port
(../AP7a/f32_port.py: gm-model sound.rs emulated in f32, operation by operation), written as WAV files for the
ear (never played here) and measured: length, bytes in 16 bits (natively) and as floats (a browser), RMS and
peak, the 16-bit change against the patch's RMS (AP7a's floor: at least 70 dB under), a brightness (crossings a
second), and the running total of the sound memory against the 2 MiB cap.

    python3 -I render_patches.py patches.toml gamengine-teams/audio/A8 > render_patches.txt
"""
import math
import os
import struct
import sys
sys.dont_write_bytecode = True   # leave no cache in the other seats' folders
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'AP7a'))
import f32_port as P  # noqa: E402

RATE = 22050
CAP = 2 * 1024 * 1024
NATIVE_37 = 758_626          # the 37 patches natively in 16 bits (AP7a report 3)
FLOAT_37 = 1_517_252         # the same as floats in a browser
AIR_FLOAT = 951_896          # the land's air as floats (C3; the A6 brief), 475,948 in 16 bits


def wav(path, samples, bits):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if bits == 16:
        body = b''.join(struct.pack('<h', q) for q in samples)
        fmt = struct.pack('<HHIIHH', 1, 1, RATE, RATE * 2, 2, 16)
    else:
        body = b''.join(struct.pack('<f', v) for v in samples)
        fmt = struct.pack('<HHIIHH', 3, 1, RATE, RATE * 4, 4, 32)
    data = b'RIFF' + struct.pack('<I', 4 + 8 + len(fmt) + 8 + len(body)) + b'WAVE' + b'fmt ' + \
        struct.pack('<I', len(fmt)) + fmt + b'data' + struct.pack('<I', len(body)) + body
    open(path, 'wb').write(data)


def held(v):
    """mixer::hold: the nearest of 65,535 steps, clipped at the ends (AP7a commit 4)."""
    return max(-32767, min(32767, int(math.floor(v * 32767 + 0.5)) if v >= 0 else -int(math.floor(-v * 32767 + 0.5))))


def db(x):
    return 20 * math.log10(x) if x > 0 else -999


def main():
    table = tomllib.load(open(sys.argv[1], 'rb'))['patch']
    out = sys.argv[2]
    total16 = 0
    print(f'{"patch":14s} {"samples":>7s} {"ms":>6s} {"16-bit B":>9s} {"float B":>8s} {"RMS dBFS":>8s} {"peak":>6s} '
          f'{"16-bit under RMS":>16s} {"crossings/s":>11s}')
    for patch in table:
        x = P.render(patch)
        q = [held(v) for v in x]
        n = len(x)
        rms = math.sqrt(sum(v * v for v in x) / n)
        err = math.sqrt(sum((v - qq / 32767) ** 2 for v, qq in zip(x, q)) / n)
        cross = sum(1 for a, b in zip(x, x[1:]) if (a < 0) != (b < 0)) / (n / RATE)
        wav(os.path.join(out, 'float', patch['name'] + '.wav'), x, 32)
        wav(os.path.join(out, '16bit', patch['name'] + '.wav'), q, 16)
        total16 += 2 * n
        under = db(rms) - db(err)
        flag = '' if under >= 70 else '  BELOW THE 70 dB FLOOR'
        print(f'{patch["name"]:14s} {n:7d} {1000 * n / RATE:6.1f} {2 * n:9d} {4 * n:8d} {db(rms):8.1f} {max(abs(v) for v in x):6.3f} '
              f'{under:13.1f} dB {cross:11.0f}{flag}')
    print(f'\nher {len(table)} patches: {total16:,} bytes in 16 bits, {2 * total16:,} as floats')
    native = NATIVE_37 + total16
    print(f'natively (16 bits): the 37 of today and the first two kits {NATIVE_37:,} + hers = {native:,} '
          f'({native / CAP:.1%} of 2 MiB); with the land\'s air in 16 bits ({AIR_FLOAT // 2:,}) {native + AIR_FLOAT // 2:,} '
          f'({(native + AIR_FLOAT // 2) / CAP:.1%}); left {CAP - native - AIR_FLOAT // 2:,}')
    browser = FLOAT_37 + 2 * total16
    print(f'in a browser (floats): {FLOAT_37:,} + hers {2 * total16:,} = {browser:,} ({browser / CAP:.1%}); with the air '
          f'{browser + AIR_FLOAT:,} ({(browser + AIR_FLOAT) / CAP:.1%})')


main()
