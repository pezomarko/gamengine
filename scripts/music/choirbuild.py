"""Cut the long tones of VocalSet (CC BY 4.0) into single held notes and measure each:
who sings, which vowel, how loud, which pitch, how steady. The sampler builds its choir
from the table this writes.

    python -I choirbuild.py LONG_TONES_DIR OUT.json
"""

from __future__ import annotations

import json
import os
import re
import sys

import numpy as np
import soundfile as sf

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sampleinfo import hz_to_midi, note_name, yin_f0  # noqa: E402


def segments(path):
    x, sr = sf.read(path, always_2d=True, dtype="float64")
    x = x.mean(axis=1)
    frame, hop = 2048, 512
    n = (len(x) - frame) // hop
    f0 = np.zeros(n)
    ap = np.ones(n)
    rms = np.zeros(n)
    for i in range(n):
        seg = x[i * hop:i * hop + frame]
        rms[i] = np.sqrt(np.mean(seg ** 2))
    top = np.percentile(rms, 95)
    for i in range(n):
        if rms[i] > top * 0.08:
            f0[i], ap[i] = yin_f0(x[i * hop:i * hop + frame], sr, 70.0, 1200.0)
    voiced = (f0 > 0) & (ap < 0.2)
    # Runs of voiced frames whose pitch stays within 80 cents of the run's median.
    out = []
    i = 0
    while i < n:
        if not voiced[i]:
            i += 1
            continue
        j = i
        while j + 1 < n and voiced[j + 1] and abs(1200 * np.log2(f0[j + 1] / f0[j])) < 60:
            j += 1
        if (j - i) * hop / sr >= 1.2:
            a, b = i + int(0.25 * sr / hop), j - int(0.25 * sr / hop)   # past the onset, before the release
            if b - a > int(0.8 * sr / hop):
                med = float(np.median(f0[a:b]))
                cents = 1200 * np.log2(f0[a:b] / med)
                out.append({
                    "start": int(a * hop), "end": int(b * hop + frame),
                    "f0": round(med, 2), "midi": int(round(hz_to_midi(med))),
                    "note": note_name(int(round(hz_to_midi(med)))),
                    "wobble_cents": round(float(np.std(cents)), 1),
                    "drift_cents": round(float(cents[-1] - cents[0]), 1),
                    "rms_db": round(float(20 * np.log10(np.sqrt(np.mean(x[a * hop:b * hop] ** 2)) + 1e-12)), 1),
                    "seconds": round((b - a) * hop / sr, 2),
                })
        i = j + 1
    return sr, out


def main(argv):
    d, dest = argv[1], argv[2]
    rows = []
    for name in sorted(os.listdir(d)):
        m = re.fullmatch(r"([fm])(\d+)_long_(straight|pp)_([aou])\.wav", name)
        if not m:
            continue
        sr, segs = segments(os.path.join(d, name))
        for s in segs:
            s.update({"file": name, "sr": sr, "sex": m.group(1), "singer": m.group(1) + m.group(2),
                      "technique": m.group(3), "vowel": m.group(4)})
            rows.append(s)
        print(f"{name:26s} " + "  ".join(f"{s['note']}{s['f0'] and ''} {s['seconds']:.1f}s wob {s['wobble_cents']:.0f}c {s['rms_db']:.0f}dB" for s in segs))
    with open(dest, "w") as f:
        json.dump(rows, f, indent=1)
    print(f"{len(rows)} held notes from {len({r['file'] for r in rows})} files")


if __name__ == "__main__":
    main(sys.argv)
