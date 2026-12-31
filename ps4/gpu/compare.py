#!/usr/bin/env python3
"""Compares two binary PPM frames (P6, 8 bits), the console's and the PC's (ps4/gpu/README.md).

    ps4/gpu/compare.py A.ppm B.ppm [DIFF.ppm]

Prints the size, the mean and largest difference per channel (0-255), the share of pixels whose
largest channel difference is above 2, 8 and 32, the PSNR, and the largest difference in each
of a 4x4 grid of tiles (where on the picture they differ). DIFF gets |A-B| times 4 as a picture.
Exit 0 when both pictures were read and have the same size (the numbers are the verdict's input,
not the verdict), 1 otherwise. Standard library only (run with python3 -I).
"""
import math
import sys


def read_ppm(path):
    data = open(path, "rb").read()
    fields, pos = [], 0
    while len(fields) < 4:
        while data[pos : pos + 1].isspace():
            pos += 1
        if data[pos : pos + 1] == b"#":
            pos = data.index(b"\n", pos) + 1
            continue
        end = pos
        while not data[end : end + 1].isspace():
            end += 1
        fields.append(data[pos:end])
        pos = end
    if fields[0] != b"P6" or int(fields[3]) != 255:
        raise ValueError(f"{path}: not a P6 PPM of 8 bits")
    w, h = int(fields[1]), int(fields[2])
    pixels = data[pos + 1 : pos + 1 + w * h * 3]
    if len(pixels) != w * h * 3:
        raise ValueError(f"{path}: {len(pixels)} bytes of pixels, {w * h * 3} expected")
    return w, h, pixels


def main():
    if len(sys.argv) < 3:
        print(__doc__.strip().splitlines()[2].strip(), file=sys.stderr)
        return 2
    wa, ha, a = read_ppm(sys.argv[1])
    wb, hb, b = read_ppm(sys.argv[2])
    print(f"A {sys.argv[1]}: {wa}x{ha}")
    print(f"B {sys.argv[2]}: {wb}x{hb}")
    if (wa, ha) != (wb, hb):
        print("different sizes: not compared")
        return 1
    w, h = wa, ha
    n = w * h
    diff = bytes(abs(x - y) for x, y in zip(a, b))
    sums = [sum(diff[c::3]) for c in range(3)]
    maxes = [max(diff[c::3]) for c in range(3)]
    per_pixel = [max(diff[i], diff[i + 1], diff[i + 2]) for i in range(0, 3 * n, 3)]
    sq = sum(d * d for d in diff)
    mse = sq / (3 * n)
    psnr = float("inf") if mse == 0 else 10 * math.log10(255 * 255 / mse)
    print("mean difference R G B: " + " ".join(f"{s / n:.3f}" for s in sums))
    print("largest difference R G B: " + " ".join(str(m) for m in maxes))
    for t in (2, 8, 32):
        k = sum(1 for d in per_pixel if d > t)
        print(f"pixels differing by more than {t}: {k} of {n} ({100 * k / n:.3f} %)")
    print(f"PSNR: {psnr:.2f} dB" if psnr != float("inf") else "PSNR: identical")
    rows = []
    for ty in range(4):
        row = []
        for tx in range(4):
            worst = 0
            for y in range(ty * h // 4, (ty + 1) * h // 4):
                base = y * w
                seg = per_pixel[base + tx * w // 4 : base + (tx + 1) * w // 4]
                worst = max(worst, max(seg))
            row.append(f"{worst:3d}")
        rows.append(" ".join(row))
    print("largest difference by tile (4x4, top row first):")
    for r in rows:
        print("  " + r)
    if len(sys.argv) > 3:
        out = bytes(min(255, d * 4) for d in diff)
        with open(sys.argv[3], "wb") as f:
            f.write(f"P6\n{w} {h}\n255\n".encode() + out)
        print(f"difference x4: {sys.argv[3]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
