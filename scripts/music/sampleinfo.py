"""Measure what a sample is: length, level, and its pitch as sung or played (not as its
file name says: the libraries' octave numbers do not agree with each other).

    python -I sampleinfo.py DIR [--fmin HZ --fmax HZ] [--json OUT]

The pitch is YIN (the cumulative mean normalised difference, first dip under a threshold,
parabolic refinement) on frames of the steady part, and the median over them.
"""

from __future__ import annotations

import json
import os
import sys

import numpy as np
import soundfile as sf

NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]


def note_name(midi: int) -> str:
    return f"{NAMES[midi % 12]}{midi // 12 - 1}"


def hz_to_midi(hz: float) -> float:
    return 69.0 + 12.0 * np.log2(hz / 440.0)


def midi_to_hz(m: float) -> float:
    return 440.0 * 2.0 ** ((m - 69.0) / 12.0)


def yin_f0(x: np.ndarray, sr: int, fmin: float, fmax: float, thresh: float = 0.15):
    """One frame's pitch in Hz and its aperiodicity (0 perfectly periodic), or (0, 1)."""
    n = len(x)
    tau_max = min(int(sr / fmin), n // 2 - 1)
    tau_min = max(int(sr / fmax), 2)
    w = n - tau_max
    # Difference function by FFT: d(tau) = r0(0) + r_tau(0) - 2 r(tau).
    fsize = 1 << int(np.ceil(np.log2(n + w)))
    X = np.fft.rfft(x, fsize)
    Y = np.fft.rfft(x[:w][::-1], fsize)
    corr = np.fft.irfft(X * Y, fsize)[w - 1:w - 1 + tau_max + 1]
    cs = np.concatenate(([0.0], np.cumsum(x * x)))
    e0 = cs[w] - cs[0]
    etau = cs[np.arange(tau_max + 1) + w] - cs[np.arange(tau_max + 1)]
    d = e0 + etau - 2.0 * corr
    d[0] = 0.0
    cmnd = np.ones_like(d)
    running = np.cumsum(d[1:])
    cmnd[1:] = d[1:] * np.arange(1, tau_max + 1) / np.maximum(running, 1e-20)
    tau = None
    for t in range(tau_min, tau_max):
        if cmnd[t] < thresh and cmnd[t] <= cmnd[t + 1] and cmnd[t] <= cmnd[t - 1]:
            tau = t
            break
    if tau is None:
        tau = int(np.argmin(cmnd[tau_min:tau_max])) + tau_min
        if cmnd[tau] > 0.5:
            return 0.0, 1.0
    a, b, c = cmnd[tau - 1], cmnd[tau], cmnd[tau + 1]
    denom = a - 2 * b + c
    shift = 0.5 * (a - c) / denom if abs(denom) > 1e-12 else 0.0
    return sr / (tau + shift), float(cmnd[tau])


def analyse(path: str, fmin: float, fmax: float) -> dict:
    data, sr = sf.read(path, always_2d=True, dtype="float64")
    info = sf.info(path)
    mono = data.mean(axis=1)
    n = len(mono)
    peak = float(np.max(np.abs(data))) if n else 0.0
    # Envelope in 10 ms hops: where the sound starts, and where it is steady.
    hop = sr // 100
    frames = n // hop
    env = np.sqrt(np.mean(mono[:frames * hop].reshape(frames, hop) ** 2, axis=1) + 1e-20)
    top = float(env.max())
    loud = np.nonzero(env > top * 0.1)[0]
    onset = int(loud[0]) * hop if len(loud) else 0
    end = (int(loud[-1]) + 1) * hop if len(loud) else n
    # Pitch on frames between 25% and 60% of the loud span (past the attack; for a
    # plucked string, before it has died away).
    frame = 8192 if fmin < 60 else 4096
    a = onset + int(0.25 * (end - onset))
    b = max(a + frame + 1, onset + int(0.60 * (end - onset)))
    f0s, aps = [], []
    for start in range(a, min(b, n - frame), max(frame // 2, 1)):
        seg = mono[start:start + frame]
        if np.sqrt(np.mean(seg ** 2)) < top * 0.02:
            continue
        f0, ap = yin_f0(seg, sr, fmin, fmax)
        if f0 > 0:
            f0s.append(f0)
            aps.append(ap)
    out = {
        "file": os.path.basename(path),
        "sr": sr,
        "channels": info.channels,
        "subtype": info.subtype,
        "seconds": round(n / sr, 3),
        "peak_db": round(20 * np.log10(peak + 1e-20), 2),
        "rms_db": round(20 * np.log10(np.sqrt(np.mean(mono ** 2)) + 1e-20), 2),
        "onset_s": round(onset / sr, 3),
        "loud_end_s": round(end / sr, 3),
    }
    if f0s:
        f0 = float(np.median(f0s))
        m = hz_to_midi(f0)
        cents = [1200 * np.log2(f / f0) for f in f0s]
        out.update({
            "f0": round(f0, 3),
            "midi": int(round(m)),
            "note": note_name(int(round(m))),
            "cents": round(100 * (m - round(m)), 1),
            "wobble_cents": round(float(np.std(cents)), 1),
            "aperiodicity": round(float(np.median(aps)), 3),
        })
    return out


def main(argv):
    d = argv[1]
    fmin = float(argv[argv.index("--fmin") + 1]) if "--fmin" in argv else 40.0
    fmax = float(argv[argv.index("--fmax") + 1]) if "--fmax" in argv else 2500.0
    rows = []
    for name in sorted(os.listdir(d)):
        if name.lower().endswith((".wav", ".flac")):
            rows.append(analyse(os.path.join(d, name), fmin, fmax))
    for r in rows:
        print(f"{r['file']:44s} {r['sr']:6d} {r['channels']}ch {r['subtype']:7s} {r['seconds']:7.2f}s "
              f"peak {r['peak_db']:6.1f} rms {r['rms_db']:6.1f} on {r['onset_s']:5.2f} "
              f"{r.get('note', '?'):4s} {r.get('cents', 0):+6.1f}c f0 {r.get('f0', 0):8.2f} "
              f"wob {r.get('wobble_cents', 0):5.1f} ap {r.get('aperiodicity', 1):.2f}")
    if "--json" in argv:
        with open(argv[argv.index("--json") + 1], "w") as f:
            json.dump(rows, f, indent=1)


if __name__ == "__main__":
    main(sys.argv)
